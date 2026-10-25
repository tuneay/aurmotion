//! Crash recovery of the project package (A7.2, ADR 0090), with real files and real processes:
//! a child process opens a package and writes records as the editor does, one commit each,
//! and is killed (SIGKILL) while it writes; the package opens at the last consistent state,
//! whose state hash is the one the same edits give in memory, and whose frames hash the same
//! as that state's. The write-ahead log the killed child left is also cut at arbitrary bytes,
//! as a torn write would leave it: every cut opens at a prefix of the log. Renders frames:
//! needs a GPU.
//!
//! The measurement behind `SNAPSHOT_EVERY` and the write path is `measure`, ignored by
//! default: `cargo test --release -p atelier-desktop --test package -- --ignored --nocapture`.

#![expect(
    clippy::unwrap_used,
    reason = "test helpers run outside #[test] fns; a panic is a test failure"
)]

use std::io::{BufRead as _, BufReader, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

use atelier_desktop::edit::Editor;
use atelier_desktop::package::{Package, SNAPSHOT_EVERY};
use atelier_doc::{Document, PropValue, StateHash, Value};
use atelier_engine::render_frame;
use atelier_render::{Assets, Renderer};

const FIRST: &[u8] =
    include_bytes!("../../../../crates/atelier-engine/tests/frames/first-frame.json");
const SPARKLE: &[u8] = include_bytes!("../../../../crates/atelier-engine/tests/frames/sparkle.svg");
const M2: &[u8] = include_bytes!("../../../../spec/ornekler/03-m2-0001-54-67.json");

/// The child's switch: the package it writes to.
const CHILD: &str = "ATELIER_PACKAGE_CHILD";

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("atelier-crash-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn px(v: i64) -> Value {
    atelier_doc::to_value(&PropValue::Px(v)).unwrap()
}

/// The edit that makes record `seq`: the mark's size, a value no earlier state had; every
/// fifth record undoes the one before (a record too). The same in the child and in memory.
fn step(editor: &mut Editor, path: &str) {
    let seq = editor.seq() + 1;
    let now = f64::from(u32::try_from(seq).unwrap());
    if seq % 5 == 0 && editor.can_undo() {
        editor.undo().unwrap();
    } else {
        editor.set("size", path, px(1000 + seq), now).unwrap();
    }
}

/// The state the same edits reach in memory after `seq` records.
fn reference(doc: &Document, seq: i64) -> (StateHash, Document) {
    let mut editor = Editor::open(doc).unwrap();
    while editor.seq() < seq {
        step(&mut editor, "nodes/mark/props/size");
    }
    (editor.state_hash(), editor.document().unwrap())
}

/// The child: opens the package and writes a record a commit, saying each `seq` once it is
/// committed, until it is killed. Without the switch it does nothing.
#[test]
fn child_writes_until_killed() {
    let Some(dir) = std::env::var_os(CHILD) else {
        return;
    };
    let loaded = Package::open(Path::new(&dir)).unwrap();
    let (mut package, mut editor) = (loaded.package, loaded.editor);
    let mut out = std::io::stdout().lock();
    for _ in 0..100_000 {
        step(&mut editor, "nodes/mark/props/size");
        package.commit(&mut editor).unwrap();
        writeln!(out, "{}", editor.seq()).unwrap();
        out.flush().unwrap();
    }
}

/// Starts the child on `dir`, reads `lines` committed `seq`s and kills it at once; returns the
/// last `seq` it said.
fn kill_after(dir: &Path, lines: usize) -> i64 {
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "child_writes_until_killed",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(CHILD, dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut said = 0;
    let mut reader = BufReader::new(child.stdout.take().unwrap());
    let mut line = String::new();
    let mut seen = 0;
    while seen < lines {
        line.clear();
        assert!(
            reader.read_line(&mut line).unwrap() > 0,
            "the child stopped early"
        );
        if let Ok(seq) = line.trim().parse::<i64>() {
            said = seq;
            seen += 1;
        }
    }
    child.kill().unwrap();
    let _ = child.wait();
    said
}

/// Copies a package folder, files only.
fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_file() {
            std::fs::copy(entry.path(), to.join(entry.file_name())).unwrap();
        }
    }
}

fn hashes(doc: &Document, frames: &[i64], assets: &Assets, renderer: &mut Renderer) -> Vec<String> {
    frames
        .iter()
        .map(|&n| {
            render_frame(doc, n, assets, renderer)
                .unwrap()
                .frame
                .hash()
                .to_string()
        })
        .collect()
}

#[test]
fn a_package_killed_while_it_writes_opens_at_the_last_consistent_state() {
    let root = temp("kill");
    let dir = root.join("film.aurmotion");
    let svg = root.join("sparkle.svg");
    std::fs::write(&svg, SPARKLE).unwrap();
    let doc = atelier_doc::parse_document(FIRST).unwrap();
    let mut editor = Editor::open(&doc).unwrap();
    drop(Package::create(&dir, &mut editor, &[svg]).unwrap());
    let mut renderer = Renderer::new().unwrap();
    let mut assets = Assets::new();
    assets.insert(SPARKLE.to_vec());
    // Kill points across the first snapshot (SNAPSHOT_EVERY) and well past it; each child
    // resumes where the last one was killed.
    let points = [1, 2, 9, 120, 15, 300];
    let mut last = 0;
    for (round, lines) in points.into_iter().enumerate() {
        let said = kill_after(&dir, lines);
        assert!(said > last, "round {round}: the child wrote");
        // The log the kill left, cut as a torn write leaves it: every cut opens at a prefix.
        let wal = dir.join("project.sqlite-wal");
        let wal_len = std::fs::metadata(&wal).map_or(0, |m| m.len());
        if round == 3 && wal_len > 0 {
            for cut in [wal_len / 7, wal_len / 3, wal_len / 2, wal_len - 1] {
                let torn = root.join(format!("torn-{cut}.aurmotion"));
                copy(&dir, &torn);
                std::fs::OpenOptions::new()
                    .write(true)
                    .open(torn.join("project.sqlite-wal"))
                    .unwrap()
                    .set_len(cut)
                    .unwrap();
                let opened = Package::open(&torn).unwrap();
                let seq = opened.editor.seq();
                assert!(seq <= said + 1, "cut {cut}: seq {seq} past the log");
                assert_eq!(
                    opened.editor.state_hash(),
                    reference(&doc, seq).0,
                    "cut {cut}: seq {seq}"
                );
                println!("torn log {cut}/{wal_len} bytes: opens at seq {seq} of {said}");
            }
        }
        let loaded = Package::open(&dir).unwrap();
        let seq = loaded.editor.seq();
        // A committed record survives the kill; at most the one being written is gone or in.
        assert!(
            seq == said || seq == said + 1,
            "round {round}: said {said}, opened at {seq}"
        );
        let (state, expected) = reference(&doc, seq);
        assert_eq!(
            loaded.editor.state_hash(),
            state,
            "round {round}: seq {seq}"
        );
        println!(
            "round {round}: killed after seq {said}; opened at {seq} from snapshot {} ({} replayed, {:.1} ms)",
            loaded.stats.snapshot, loaded.stats.replayed, loaded.stats.ms
        );
        if round + 1 == points.len() {
            // The recovered state's frames are the in-memory state's, bit for bit.
            let frames = [0, 29, 59];
            let got = hashes(&loaded.document, &frames, &assets, &mut renderer);
            assert_eq!(got, hashes(&expected, &frames, &assets, &mut renderer));
            println!("frame hashes {frames:?} equal: {}", got.join(" "));
            assert!(seq > SNAPSHOT_EVERY && loaded.stats.snapshot >= SNAPSHOT_EVERY);
        }
        last = seq;
    }
}

/// Percentile of sorted samples.
fn pct(sorted: &[f64], p: f64) -> f64 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "an index into a short list"
    )]
    let i = ((sorted.len() - 1) as f64 * p).round() as usize;
    sorted[i]
}

/// What `SNAPSHOT_EVERY` is chosen from, and what the write path costs: per document, the
/// accept pipeline's cost per record (what a replay pays), a record's and a snapshot's size,
/// the open time for snapshots every 32 to 1024 records, and each commit's time in a scrub.
#[test]
#[ignore = "a measurement; run with --release --ignored --nocapture"]
fn measure() {
    let root = temp("measure");
    for (name, bytes, path) in [
        ("first-frame", FIRST, "nodes/mark/props/size"),
        ("03-m2", M2, "nodes/s18_mark/props/size"),
    ] {
        let doc = atelier_doc::parse_document(bytes).unwrap();
        let dir = root.join(format!("{name}.aurmotion"));
        let mut editor = Editor::open(&doc).unwrap();
        let mut package = Package::create(&dir, &mut editor, &[]).unwrap();
        let mut commits = Vec::new();
        let mut accepts = Vec::new();
        let n = 2048;
        for _ in 0..n {
            let t = Instant::now();
            step(&mut editor, path);
            accepts.push(t.elapsed().as_secs_f64() * 1e3);
            let t = Instant::now();
            package.commit(&mut editor).unwrap();
            commits.push(t.elapsed().as_secs_f64() * 1e3);
        }
        accepts.sort_by(f64::total_cmp);
        commits.sort_by(f64::total_cmp);
        let canonical = editor.snapshot().unwrap().canonical.len();
        // The head: the migration of a schema 1 document, then the edits.
        let head = editor.seq();
        drop(package);
        let db = rusqlite_size(&dir);
        println!(
            "{name}: canonical {canonical} B; accept p50 {:.3} ms p95 {:.3}; commit p50 {:.3} ms p95 {:.3} p99 {:.3} max {:.3}; {n} records: project.sqlite {} KB",
            pct(&accepts, 0.5),
            pct(&accepts, 0.95),
            pct(&commits, 0.5),
            pct(&commits, 0.95),
            pct(&commits, 0.99),
            commits[commits.len() - 1],
            db / 1024
        );
        // Opening with the newest snapshot `k` records behind the head: what N buys.
        for behind in [0, 31, 127, 255, 511, 1023] {
            let copy = root.join(format!("{name}-{behind}.aurmotion"));
            let _ = std::fs::remove_dir_all(&copy);
            copy_dir(&dir, &copy);
            let c = sql(&copy);
            c.execute("DELETE FROM snapshot WHERE seq > 0", []).unwrap();
            drop(c);
            // A snapshot exactly `behind` records back, from a replay.
            let loaded = Package::open(&copy).unwrap();
            let at = loaded.package.state_at(head - behind).unwrap();
            drop(loaded);
            let c = sql(&copy);
            c.execute(
                "INSERT INTO snapshot (branch, seq, canonical, state) SELECT id, ?1, ?2, ?3 FROM branch",
                rusqlite::params![at.seq, at.canonical, &at.hash.0[..]],
            )
            .unwrap();
            drop(c);
            let mut ms = Vec::new();
            for _ in 0..5 {
                let loaded = Package::open(&copy).unwrap();
                assert_eq!(loaded.stats.replayed, usize::try_from(behind).unwrap());
                ms.push(loaded.stats.ms);
            }
            ms.sort_by(f64::total_cmp);
            println!(
                "{name}: open with the snapshot {behind} records back: p50 {:.1} ms",
                pct(&ms, 0.5)
            );
        }
    }
}

fn sql(dir: &Path) -> rusqlite::Connection {
    rusqlite::Connection::open(dir.join("project.sqlite")).unwrap()
}

fn rusqlite_size(dir: &Path) -> u64 {
    ["project.sqlite", "project.sqlite-wal"]
        .iter()
        .filter_map(|f| std::fs::metadata(dir.join(f)).ok())
        .map(|m| m.len())
        .sum()
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).unwrap();
        }
    }
}
