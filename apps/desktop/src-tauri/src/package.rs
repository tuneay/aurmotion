//! The project package (D0: `veri-mimarisi.md` §2, §3; ADR 0090): a folder `<name>.aurmotion`
//! with `manifest.json` (the compatibility check), `project.sqlite` (the operation log, its
//! snapshots, the named versions and the undo history; WAL), `assets/ab/cd/<BLAKE3>` (the
//! document's files by content) and `cache/` (frame hashes; deletable).
//!
//! The package keeps what the editor accepted and nothing else: a record is saved only after
//! the accept pipeline logged it (ADR 0073), in one transaction with the state hash it led to
//! and the history it changed. Opening replays the records after the newest snapshot that
//! reads back (`atelier_doc::replay`) and checks the state hash; a damaged snapshot is named
//! and an older one is used. After a crash SQLite's WAL leaves the last committed record: the
//! package opens at the last consistent state. A package of an older format or schema opens
//! and is brought up to date (ADR 0094): its log replays to the state it recorded, then the
//! migration is its next record and the manifest says the current format and schema.

use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::Instant;

use atelier_doc::{Document, Record, ReplayError, Snapshot, StateHash, Uuid, Value, replay};
use atelier_engine::apply::hooks;
use atelier_render::{FrameHash, RenderRecord};
use rusqlite::{Connection, ErrorCode, OpenFlags, OptionalExtension, params};

use crate::edit::{Editor, Entry, Resume};
use crate::suggest::{Stored, SuggestionBranch};

/// The package folder's extension: the file name users see (`Lansman Filmi.aurmotion`).
pub const EXTENSION: &str = "aurmotion";

/// The package format this build writes: the folder's layout, `project.sqlite`'s tables and
/// the history entry's shape. Format 2 (ADR 0094): an entry's write may remove what it wrote
/// to (its `new` absent), so a node removed and a version gone back to are in the history.
/// Format 3 (ADR 0098): a suggestion branch's row says what became of it (`status`) and keeps
/// its words (`meta`); its records and the main state it forked from are rows of `record` and
/// `snapshot` under its id.
pub const FORMAT: i64 = 3;

/// The formats this build reads; an older one is brought up to [`FORMAT`] as it opens. A
/// package of another format is refused, not guessed at.
pub const FORMATS: [i64; 3] = [1, 2, 3];

/// `PRAGMA application_id`: the four bytes `ATLR` in the database header, so a stray SQLite
/// file is not taken for a project.
pub const APPLICATION_ID: i64 = 0x4154_4C52;

/// A snapshot is written once this many records have come since the last one; opening
/// replays at most this many. Chosen by measurement (ADR 0090): the worst replay stays well
/// under the panel budget while a snapshot costs less than its records.
pub const SNAPSHOT_EVERY: i64 = 128;

/// The settings every connection to `project.sqlite` runs with, in this order: one writer
/// holds the file (a second window is refused, and WAL keeps its index in memory), the write-
/// ahead log, every commit synced before it returns, and the tables' references enforced.
const PRAGMAS: [(&str, &str); 4] = [
    ("locking_mode", "exclusive"),
    ("journal_mode", "wal"),
    ("synchronous", "2"),
    ("foreign_keys", "1"),
];

/// The tables. Format 3 added `branch.status` and `branch.meta` ([`UPGRADE_3`]); the rest is
/// format 1's.
const SCHEMA: &str = "
CREATE TABLE branch (
    id TEXT PRIMARY KEY NOT NULL,
    document TEXT NOT NULL,
    parent TEXT REFERENCES branch (id),
    fork INTEGER,
    name TEXT NOT NULL,
    status TEXT CHECK (status IN ('open', 'accepted', 'partial', 'rejected')),
    meta BLOB
) STRICT;
CREATE TABLE record (
    branch TEXT NOT NULL REFERENCES branch (id),
    seq INTEGER NOT NULL CHECK (seq >= 1),
    op_id TEXT NOT NULL UNIQUE,
    body BLOB NOT NULL,
    state BLOB NOT NULL CHECK (length(state) = 32),
    PRIMARY KEY (branch, seq)
) STRICT, WITHOUT ROWID;
CREATE TABLE snapshot (
    branch TEXT NOT NULL REFERENCES branch (id),
    seq INTEGER NOT NULL CHECK (seq >= 0),
    canonical BLOB NOT NULL,
    state BLOB NOT NULL CHECK (length(state) = 32),
    PRIMARY KEY (branch, seq)
) STRICT;
CREATE TABLE version (
    branch TEXT NOT NULL REFERENCES branch (id),
    name TEXT NOT NULL,
    seq INTEGER NOT NULL CHECK (seq >= 0),
    state BLOB NOT NULL CHECK (length(state) = 32),
    made INTEGER NOT NULL,
    PRIMARY KEY (branch, name)
) STRICT;
CREATE TABLE history (
    branch TEXT NOT NULL REFERENCES branch (id),
    stack TEXT NOT NULL CHECK (stack IN ('undo', 'redo')),
    pos INTEGER NOT NULL CHECK (pos >= 0),
    entry BLOB NOT NULL,
    PRIMARY KEY (branch, stack, pos)
) STRICT, WITHOUT ROWID;
";

/// Suggestion branches passed over as a package opened: each one's title and why.
pub type Passed = Vec<(String, String)>;

/// A suggestion branch's row: id, fork, name, status, meta.
type BranchRow = (String, i64, String, Option<String>, Option<Vec<u8>>);

/// What format 3 adds to an older package's tables (ADR 0098): the main branch has neither,
/// a suggestion branch both.
const UPGRADE_3: &str = "
ALTER TABLE branch ADD COLUMN status TEXT CHECK (status IN ('open', 'accepted', 'partial', 'rejected'));
ALTER TABLE branch ADD COLUMN meta BLOB;
";

/// Why a package did not open, save or write. Each says what happened in a sentence and keeps
/// the details (paths, codes, SQLite's words) behind it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackageError {
    /// What happened and what to do, in Turkish.
    pub text: String,
    /// Paths, sequence numbers, the engine's and SQLite's own words.
    pub detail: String,
}

impl PackageError {
    fn new(text: impl Into<String>, detail: impl Into<String>) -> PackageError {
        PackageError {
            text: text.into(),
            detail: detail.into(),
        }
    }

    fn io(what: &str, path: &Path, e: &std::io::Error) -> PackageError {
        PackageError::new(
            format!(
                "Paket {what}: dosya sistemi izin vermedi. Yerini, iznini ve boş alanı denetle."
            ),
            format!("{}: {e}", path.display()),
        )
    }

    fn db(what: &str, path: &Path, e: &rusqlite::Error) -> PackageError {
        if e.sqlite_error_code() == Some(ErrorCode::DatabaseBusy) {
            return PackageError::new(
                "Paket başka bir pencerede açık. Oradaki pencereyi kapatıp yeniden aç.",
                format!("{}: {e}", path.display()),
            );
        }
        if e.sqlite_error_code() == Some(ErrorCode::DiskFull) {
            return PackageError::new(
                format!(
                    "Paket {what}: disk dolu. Yer açınca sonraki düzenleme eksikleri de yazar."
                ),
                format!("{}: {e}", path.display()),
            );
        }
        PackageError::new(
            format!("Paket {what}: veritabanı hatası. Ayrıntıyı kopyalayıp bildir."),
            format!("{}: {e}", path.display()),
        )
    }
}

/// Whether `path` is a package folder: a directory with the extension or a manifest.
#[must_use]
pub fn is_package(path: &Path) -> bool {
    path.is_dir()
        && (path.extension().is_some_and(|e| e == EXTENSION)
            || path.join("manifest.json").is_file())
}

/// `manifest.json`: what a reader checks before it opens anything else.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Manifest {
    /// The package format ([`FORMAT`]).
    pub format: i64,
    /// The document schema the package's states are in.
    pub schema: i64,
    /// The engine that last wrote the package (`atelier_render::ENGINE`); a note, the frame
    /// hashes in `cache/` carry their own key.
    pub engine: String,
}

impl Manifest {
    fn current() -> Manifest {
        Manifest {
            format: FORMAT,
            schema: atelier_doc::SCHEMA,
            engine: atelier_render::ENGINE.to_owned(),
        }
    }

    fn to_bytes(&self) -> Vec<u8> {
        let value = Value::Object(BTreeMap::from([
            ("engine".to_owned(), Value::String(self.engine.clone())),
            ("format".to_owned(), Value::Int(self.format)),
            ("schema".to_owned(), Value::Int(self.schema)),
        ]));
        let mut bytes = atelier_doc::encode_pretty(&value).into_bytes();
        bytes.push(b'\n');
        bytes
    }

    fn read(dir: &Path) -> Result<Manifest, PackageError> {
        let path = dir.join("manifest.json");
        let bytes = std::fs::read(&path).map_err(|e| {
            PackageError::new(
                "Bu klasör bir proje paketi değil: manifest.json yok ya da okunamıyor.",
                format!("{}: {e}", path.display()),
            )
        })?;
        let bad = |why: String| {
            PackageError::new(
                "Paketin manifest.json dosyası bozuk; paket açılmadı.",
                format!("{}: {why}", path.display()),
            )
        };
        let value = atelier_doc::parse(&bytes).map_err(|e| bad(e.to_string()))?;
        let int = |key: &str| {
            value
                .get(key)
                .and_then(Value::as_int)
                .ok_or_else(|| bad(format!("`{key}` is not an integer")))
        };
        let manifest = Manifest {
            format: int("format")?,
            schema: int("schema")?,
            engine: value
                .get("engine")
                .and_then(Value::as_str)
                .ok_or_else(|| bad("`engine` is not a string".into()))?
                .to_owned(),
        };
        if !FORMATS.contains(&manifest.format) {
            return Err(PackageError::new(
                format!(
                    "Paket {} biçiminde; bu sürüm en çok {FORMAT} biçimini açar. Paketi yazan sürümle aç.",
                    manifest.format
                ),
                format!("{}: format {}", path.display(), manifest.format),
            ));
        }
        if !atelier_doc::SCHEMAS.contains(&manifest.schema) {
            return Err(PackageError::new(
                format!(
                    "Paketin belgesi şema {} ile yazılmış; bu motor en çok şema {}'yi açar.",
                    manifest.schema,
                    atelier_doc::SCHEMA
                ),
                format!(
                    "{}: schema {}, engine {}",
                    path.display(),
                    manifest.schema,
                    manifest.engine
                ),
            ));
        }
        Ok(manifest)
    }

    fn write(&self, dir: &Path) -> Result<(), PackageError> {
        let path = dir.join("manifest.json");
        write_atomic(&path, &self.to_bytes()).map_err(|e| PackageError::io("yazılamadı", &path, &e))
    }
}

/// Writes `bytes` to `path` through a temporary file beside it and a rename, synced, so a crash
/// leaves the old file or the new one.
fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension(format!("tmp-{}", std::process::id()));
    {
        let mut file = std::fs::File::create(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
    }
    std::fs::rename(&tmp, path)
}

/// Where the asset with `hash` lives in the package at `dir`: `assets/ab/cd/<hash>`.
#[must_use]
pub fn asset_path(dir: &Path, hash: &str) -> PathBuf {
    let head = |r: std::ops::Range<usize>| hash.get(r).unwrap_or("__");
    dir.join("assets")
        .join(head(0..2))
        .join(head(2..4))
        .join(hash)
}

/// Stores `bytes` under their BLAKE3 in the package at `dir` and returns the hash. A file
/// already there is the same bytes (its name is their hash) and is left as it is.
///
/// # Errors
///
/// The file could not be written.
pub fn store_asset(dir: &Path, bytes: &[u8]) -> Result<String, PackageError> {
    let hash = blake3::hash(bytes).to_hex().to_string();
    let path = asset_path(dir, &hash);
    if path.is_file() {
        return Ok(hash);
    }
    let parent = path.parent().unwrap_or(dir);
    std::fs::create_dir_all(parent)
        .map_err(|e| PackageError::io("varlığı yazamadı", parent, &e))?;
    write_atomic(&path, bytes).map_err(|e| PackageError::io("varlığı yazamadı", &path, &e))?;
    Ok(hash)
}

/// Reads the asset with `hash` from the package at `dir` and checks its bytes against it.
///
/// # Errors
///
/// No such file (`Ok(None)` is never returned for a damaged one): `Err` names a file whose
/// bytes no longer hash to its name.
pub fn read_asset(dir: &Path, hash: &str) -> Result<Option<Vec<u8>>, PackageError> {
    let path = asset_path(dir, hash);
    let Ok(bytes) = std::fs::read(&path) else {
        return Ok(None);
    };
    let actual = blake3::hash(&bytes).to_hex().to_string();
    if actual != hash {
        return Err(PackageError::new(
            format!(
                "Paketteki bir varlık bozuk: assets/{}/{}/{}… baytları adıyla tutmuyor.",
                &hash[..2.min(hash.len())],
                hash.get(2..4).unwrap_or(""),
                hash.get(..12).unwrap_or(hash)
            ),
            format!("{}: BLAKE3 {actual}", path.display()),
        ));
    }
    Ok(Some(bytes))
}

/// A named version: a point of a branch's log by its `seq` and the state hash there
/// (`veri-mimarisi.md` §3.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Version {
    /// The name the user gave it.
    pub name: String,
    /// The last record it includes.
    pub seq: i64,
    /// The state there.
    pub state: StateHash,
}

/// How an open went: which snapshot it replayed from, how many records, the snapshots it found
/// damaged and passed over, and how long it took.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OpenStats {
    /// The snapshot replayed from.
    pub snapshot: i64,
    /// Records replayed after it.
    pub replayed: usize,
    /// Damaged snapshots passed over: their `seq` and why.
    pub damaged: Vec<(i64, String)>,
    /// The history could not be read and was left empty: why.
    pub history: Option<String>,
    /// The schema the log was in when it was migrated as it opened.
    pub migrated: Option<i64>,
    /// The format the package was in when it was brought up to date as it opened.
    pub upgraded: Option<i64>,
    /// Suggestion branches that did not replay to the states they recorded and were passed
    /// over: their title and why. The main branch's log is the document; a suggestion is not.
    pub branches_passed: Passed,
    /// Reading, replaying and bringing up to date, milliseconds.
    pub ms: f64,
}

/// A package opened: the package, the editor resumed on its main branch and how it went.
pub struct Loaded {
    /// The package, ready to save the editor's next records.
    pub package: Package,
    /// The main branch, replayed, with its history.
    pub editor: Editor,
    /// The head state's document.
    pub document: Document,
    /// The suggestion branches, in the order they came (ADR 0098).
    pub branches: Vec<SuggestionBranch>,
    /// How the open went.
    pub stats: OpenStats,
}

impl std::fmt::Debug for Loaded {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Loaded")
            .field("dir", &self.package.dir)
            .field("seq", &self.editor.seq())
            .field("stats", &self.stats)
            .finish_non_exhaustive()
    }
}

/// What a commit wrote.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Commit {
    /// Records written.
    pub records: usize,
    /// Whether a snapshot was written.
    pub snapshot: bool,
    /// History rows written.
    pub history: usize,
}

/// An open package: its folder and the connection that holds `project.sqlite`.
pub struct Package {
    dir: PathBuf,
    db: Connection,
    /// The main branch's id.
    branch: String,
    /// The last `seq` the log holds.
    written: i64,
    /// The newest snapshot's `seq`.
    snapshot: i64,
    /// Frame hashes, `cache/frames.sqlite`; `None` when the cache could not be opened.
    frames: Option<FrameStore>,
}

/// Opens (and with `create`, makes) `project.sqlite` in `dir` with [`PRAGMAS`].
fn connect(dir: &Path, create: bool) -> Result<Connection, PackageError> {
    let path = dir.join("project.sqlite");
    let mut flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    if create {
        flags |= OpenFlags::SQLITE_OPEN_CREATE;
    } else if !path.is_file() {
        return Err(PackageError::new(
            "Paketin project.sqlite dosyası yok; paket açılmadı.",
            format!("{}: missing", path.display()),
        ));
    }
    let db = Connection::open_with_flags(&path, flags)
        .map_err(|e| PackageError::db("açılamadı", &path, &e))?;
    configure(&db).map_err(|e| PackageError::db("açılamadı", &path, &e))?;
    Ok(db)
}

/// Applies [`PRAGMAS`] and takes the file: the first write lock is held until the connection
/// closes, so a second window cannot write the same log.
fn configure(db: &Connection) -> rusqlite::Result<()> {
    db.busy_timeout(std::time::Duration::ZERO)?;
    for (name, value) in PRAGMAS {
        db.pragma_update_and_check(None, name, value, |_| Ok(()))
            .or_else(|e| match e {
                // These two answer nothing.
                rusqlite::Error::QueryReturnedNoRows => Ok(()),
                e => Err(e),
            })?;
    }
    db.execute_batch("BEGIN EXCLUSIVE; COMMIT;")
}

/// A pragma's value as SQLite reports it now.
fn pragma(db: &Connection, name: &str) -> rusqlite::Result<String> {
    db.query_row(&format!("PRAGMA {name}"), [], |r| {
        r.get::<_, rusqlite::types::Value>(0).map(|v| match v {
            rusqlite::types::Value::Integer(i) => i.to_string(),
            rusqlite::types::Value::Text(t) => t,
            other => format!("{other:?}"),
        })
    })
}

fn hash_blob(hash: &StateHash) -> &[u8] {
    &hash.0
}

fn blob_hash(bytes: &[u8]) -> Option<StateHash> {
    <[u8; 32]>::try_from(bytes).ok().map(StateHash)
}

fn hex_hash(text: &str) -> Option<StateHash> {
    if text.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(text.get(2 * i..2 * i + 2)?, 16).ok()?;
    }
    Some(StateHash(out))
}

/// A history entry as canonical JSON: its label, its writes (path, the value before, absent
/// when there was none, the value after, absent when the entry removed it; format 2) and the
/// states before and after.
fn entry_bytes(entry: &Entry) -> Vec<u8> {
    let writes = entry
        .writes
        .iter()
        .map(|(path, old, new)| {
            let mut w =
                BTreeMap::from([("path".to_owned(), Value::String(path.as_str().to_owned()))]);
            if let Some(old) = old {
                w.insert("old".to_owned(), old.clone());
            }
            if let Some(new) = new {
                w.insert("new".to_owned(), new.clone());
            }
            Value::Object(w)
        })
        .collect();
    atelier_doc::encode(&Value::Object(BTreeMap::from([
        ("label".to_owned(), Value::String(entry.label.clone())),
        ("writes".to_owned(), Value::Array(writes)),
        ("before".to_owned(), Value::String(entry.before.to_hex())),
        ("after".to_owned(), Value::String(entry.after.to_hex())),
    ])))
}

fn read_entry(bytes: &[u8]) -> Result<Entry, String> {
    let value = atelier_doc::parse(bytes).map_err(|e| e.to_string())?;
    let text = |v: &Value, key: &str| {
        v.get(key)
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| format!("`{key}` is not a string"))
    };
    let hash = |key: &str| {
        text(&value, key).and_then(|t| hex_hash(&t).ok_or_else(|| format!("`{key}` is not a hash")))
    };
    let Some(Value::Array(writes)) = value.get("writes") else {
        return Err("`writes` is not a list".into());
    };
    let writes = writes
        .iter()
        .map(|w| {
            let path = atelier_doc::Path::new(text(w, "path")?).map_err(|e| e.detail)?;
            Ok((path, w.get("old").cloned(), w.get("new").cloned()))
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok(Entry {
        label: text(&value, "label")?,
        writes,
        before: hash("before")?,
        after: hash("after")?,
    })
}

fn record_bytes(record: &Record) -> Result<Vec<u8>, String> {
    atelier_doc::to_value(record)
        .map(|v| atelier_doc::encode(&v))
        .map_err(|e| format!("{e:?}"))
}

/// Wall-clock milliseconds, for a version's note of when it was named; nothing reads it back
/// into a state or a frame.
fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(0))
}

impl Package {
    /// Makes a package at `dir` from an editor opened on a document: its first state is the
    /// snapshot at `seq` 0, then every record it holds and its history; `assets` are copied in
    /// by content. The folder is built beside `dir` and renamed into place, so a crash leaves
    /// no half package.
    ///
    /// # Errors
    ///
    /// `dir` exists, a file could not be read or written, or the editor did not start at
    /// `seq` 0 (a package is saved elsewhere with [`Package::save_as`]).
    pub fn create(
        dir: &Path,
        editor: &mut Editor,
        assets: &[PathBuf],
    ) -> Result<Package, PackageError> {
        if dir.exists() {
            return Err(PackageError::new(
                "Bu adla bir paket var; başka bir ad seç.",
                format!("{}: exists", dir.display()),
            ));
        }
        if editor.base().seq != 0 {
            return Err(PackageError::new(
                "Bu belge zaten bir paketten açıldı; Farklı kaydet ile kopyala.",
                format!("base seq {}", editor.base().seq),
            ));
        }
        let tmp = building(dir);
        let result = (|| {
            std::fs::create_dir_all(tmp.join("assets"))
                .map_err(|e| PackageError::io("oluşturulamadı", &tmp, &e))?;
            std::fs::create_dir_all(tmp.join("cache"))
                .map_err(|e| PackageError::io("oluşturulamadı", &tmp, &e))?;
            for path in assets {
                let bytes = std::fs::read(path)
                    .map_err(|e| PackageError::io("varlığı okuyamadı", path, &e))?;
                store_asset(&tmp, &bytes)?;
            }
            Manifest::current().write(&tmp)?;
            let db = connect(&tmp, true)?;
            let path = tmp.join("project.sqlite");
            let fail = |e: rusqlite::Error| PackageError::db("oluşturulamadı", &path, &e);
            db.execute_batch(SCHEMA).map_err(fail)?;
            db.pragma_update(None, "application_id", APPLICATION_ID)
                .map_err(fail)?;
            db.pragma_update(None, "user_version", FORMAT)
                .map_err(fail)?;
            let (document, branch) = editor.ids();
            let branch = branch.as_str().to_owned();
            db.execute(
                "INSERT INTO branch (id, document, parent, fork, name) VALUES (?1, ?2, NULL, NULL, 'main')",
                params![branch, document.as_str()],
            )
            .map_err(fail)?;
            let base = editor.base();
            db.execute(
                "INSERT INTO snapshot (branch, seq, canonical, state) VALUES (?1, 0, ?2, ?3)",
                params![branch, base.canonical, hash_blob(&base.hash)],
            )
            .map_err(fail)?;
            let mut package = Package {
                dir: tmp.clone(),
                db,
                branch,
                written: 0,
                snapshot: 0,
                frames: None,
            };
            package.commit(editor)?;
            Ok(())
        })();
        if let Err(e) = result {
            let _ = std::fs::remove_dir_all(&tmp);
            return Err(e);
        }
        std::fs::rename(&tmp, dir).map_err(|e| PackageError::io("yerine konamadı", dir, &e))?;
        let db = connect(dir, false)?;
        let mut package = Package {
            dir: dir.to_owned(),
            db,
            branch: editor.ids().1.as_str().to_owned(),
            written: editor.seq(),
            snapshot: 0,
            frames: FrameStore::open(dir),
        };
        package.snapshot = package.newest_snapshot()?;
        Ok(package)
    }

    /// Opens the package at `dir`: the manifest is checked, the main branch is replayed from
    /// the newest snapshot that reads back and its state hash is checked against the log's;
    /// the history comes back with it.
    ///
    /// # Errors
    ///
    /// Not a package, another format or schema, the file is held by another window, no
    /// snapshot reads back, a record is missing or no longer passes the pipeline, or the
    /// replayed state is not the one the log recorded.
    #[expect(
        clippy::too_many_lines,
        reason = "the open's checks, one after another"
    )]
    pub fn open(dir: &Path) -> Result<Loaded, PackageError> {
        let started = Instant::now();
        let manifest = Manifest::read(dir)?;
        let db = connect(dir, false)?;
        let path = dir.join("project.sqlite");
        let fail = |e: rusqlite::Error| PackageError::db("okunamadı", &path, &e);
        let app: i64 = db
            .query_row("PRAGMA application_id", [], |r| r.get(0))
            .map_err(fail)?;
        let version: i64 = db
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .map_err(fail)?;
        if app != APPLICATION_ID || !FORMATS.contains(&version) {
            return Err(PackageError::new(
                "Paketin project.sqlite dosyası bir proje veritabanı değil ya da başka bir biçimde.",
                format!(
                    "{}: application_id {app:#x}, user_version {version}",
                    path.display()
                ),
            ));
        }
        let (branch, document): (String, String) = db
            .query_row(
                "SELECT id, document FROM branch WHERE parent IS NULL AND name = 'main'",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .map_err(fail)?;
        let ids = (
            Uuid::new(document.clone()).map_err(|e| {
                PackageError::new(
                    "Paketin belge kimliği bozuk.",
                    format!("{document}: {}", e.detail),
                )
            })?,
            Uuid::new(branch.clone()).map_err(|e| {
                PackageError::new(
                    "Paketin dal kimliği bozuk.",
                    format!("{branch}: {}", e.detail),
                )
            })?,
        );
        let head: i64 = db
            .query_row(
                "SELECT coalesce(max(seq), 0) FROM record WHERE branch = ?1",
                [&branch],
                |r| r.get(0),
            )
            .map_err(fail)?;
        let snapshots: Vec<i64> = {
            let mut q = db
                .prepare(
                    "SELECT seq FROM snapshot WHERE branch = ?1 AND seq <= ?2 ORDER BY seq DESC",
                )
                .map_err(fail)?;
            q.query_map(params![branch, head], |r| r.get(0))
                .map_err(fail)?
                .collect::<rusqlite::Result<_>>()
                .map_err(fail)?
        };
        let mut damaged = Vec::new();
        let mut resumed = None;
        for seq in snapshots {
            let (canonical, state): (Vec<u8>, Vec<u8>) = db
                .query_row(
                    "SELECT canonical, state FROM snapshot WHERE branch = ?1 AND seq = ?2",
                    params![branch, seq],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .map_err(fail)?;
            let Some(hash) = blob_hash(&state) else {
                damaged.push((seq, "its state hash is not 32 bytes".into()));
                continue;
            };
            let (records, states) = read_records(&db, &path, &branch, &ids, seq, head)?;
            if seq > 0 {
                let logged: Option<Vec<u8>> = db
                    .query_row(
                        "SELECT state FROM record WHERE branch = ?1 AND seq = ?2",
                        params![branch, seq],
                        |r| r.get(0),
                    )
                    .optional()
                    .map_err(fail)?;
                if logged.as_deref() != Some(&hash.0[..]) {
                    damaged.push((seq, "its state hash is not the log's at that seq".into()));
                    continue;
                }
            }
            let snapshot = Snapshot {
                seq,
                canonical,
                hash,
            };
            match replay(Some(&snapshot), &records, hooks()) {
                Ok(branch) => {
                    let expected = states.last().copied().unwrap_or(snapshot.hash);
                    let reached = branch.state().map(atelier_doc::State::hash);
                    if reached != Some(expected) {
                        return Err(PackageError::new(
                            format!(
                                "Paketin günlüğü kayıt {head}'de başka bir duruma varıyor; paket açılmadı. Ayrıntıyı kopyalayıp bildir."
                            ),
                            format!(
                                "{}: replayed from snapshot {seq}, state {} where the log says {}",
                                path.display(),
                                reached.map_or_else(String::new, |h| h.to_hex()),
                                expected.to_hex()
                            ),
                        ));
                    }
                    resumed = Some((snapshot, branch, states, records.len()));
                    break;
                }
                Err(ReplayError::Snapshot(why)) => damaged.push((seq, why)),
                Err(ReplayError::Gap { expected, found }) => {
                    return Err(PackageError::new(
                        format!("Paketin günlüğünde kayıt {expected} eksik; paket açılmadı."),
                        format!("{}: expected seq {expected}, found {found}", path.display()),
                    ));
                }
                Err(ReplayError::Rejected { seq, rejection }) => {
                    return Err(PackageError::new(
                        format!(
                            "Paketin {seq}. kaydı bu motorun kabul hattından geçmiyor; paket açılmadı."
                        ),
                        format!(
                            "{}: seq {seq}: {} {:?}",
                            path.display(),
                            rejection.code.as_str(),
                            rejection.issues
                        ),
                    ));
                }
            }
        }
        let Some((snapshot, replayed, states, count)) = resumed else {
            let names: Vec<String> = damaged.iter().map(|(s, _)| s.to_string()).collect();
            return Err(PackageError::new(
                format!(
                    "Paketin anlık görüntüleri okunamıyor ({}); paket açılmadı.",
                    names.join(", ")
                ),
                format!(
                    "{}: {}",
                    path.display(),
                    damaged
                        .iter()
                        .map(|(s, w)| format!("snapshot {s}: {w}"))
                        .collect::<Vec<_>>()
                        .join("; ")
                ),
            ));
        };
        let (undo, redo, history) = match read_history(&db, &branch) {
            Ok((undo, redo)) => (undo, redo, None),
            Err(why) => (Vec::new(), Vec::new(), Some(why)),
        };
        let snapshot_seq = snapshot.seq;
        let mut editor = Editor::resume(
            Resume {
                base: snapshot,
                branch: replayed,
                states,
                document_id: ids.0,
                branch_id: ids.1,
            },
            undo,
            redo,
        );
        if history.is_some() {
            // The rows that did not read are rewritten from the empty history.
            editor.mark_history_unsaved();
        }
        // The log reached the state it recorded; an older schema is migrated now, as the
        // log's next record (`spec/05` §3.4): writing is only in the current schema.
        let schema = editor.schema();
        let migrated = editor
            .migrate()
            .map_err(|e| {
                PackageError::new(
                    format!(
                        "Paketin belgesi şema {schema}'den {}'ye göçürülemedi; paket açılmadı.",
                        atelier_doc::SCHEMA
                    ),
                    e.words(),
                )
            })?
            .then_some(schema);
        let document = editor
            .document()
            .map_err(|e| PackageError::new("Paketin son durumu bir belge değil.", e))?;
        let mut package = Package {
            dir: dir.to_owned(),
            db,
            branch,
            written: head,
            snapshot: snapshot_seq,
            frames: FrameStore::open(dir),
        };
        if !damaged.is_empty() || history.is_some() {
            // A fresh snapshot at the head: the next open does not pass over the damaged one.
            package.write_snapshot(&editor)?;
        }
        if !damaged.is_empty() || history.is_some() || migrated.is_some() {
            package.commit(&mut editor)?;
        }
        let upgraded = (version != FORMAT).then_some(version);
        if upgraded.is_some() || manifest.format != FORMAT || manifest.schema != atelier_doc::SCHEMA
        {
            // The log first, then the database's tables and format in one transaction, then
            // the manifest: an open that stops in between finds an older manifest over a newer
            // log, which it reads.
            let added: i64 = package
                .db
                .query_row(
                    "SELECT count(*) FROM pragma_table_info('branch') WHERE name = 'status'",
                    [],
                    |r| r.get(0),
                )
                .map_err(|e| PackageError::db("okunamadı", &path, &e))?;
            let tables = if added == 0 { UPGRADE_3 } else { "" };
            package
                .db
                .execute_batch(&format!(
                    "BEGIN; {tables} PRAGMA user_version = {FORMAT}; COMMIT;"
                ))
                .map_err(|e| PackageError::db("yazılamadı", &path, &e))?;
            Manifest::current().write(dir)?;
        }
        let (branches, passed) = package.branches()?;
        Ok(Loaded {
            package,
            editor,
            document,
            branches,
            stats: OpenStats {
                branches_passed: passed,
                snapshot: snapshot_seq,
                replayed: count,
                damaged,
                history,
                migrated,
                upgraded,
                ms: started.elapsed().as_secs_f64() * 1e3,
            },
        })
    }

    /// The package's folder.
    #[must_use]
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// The last `seq` the package holds.
    #[must_use]
    pub fn written(&self) -> i64 {
        self.written
    }

    /// The newest snapshot's `seq`.
    #[must_use]
    pub fn snapshot_seq(&self) -> i64 {
        self.snapshot
    }

    fn newest_snapshot(&self) -> Result<i64, PackageError> {
        self.db
            .query_row(
                "SELECT coalesce(max(seq), 0) FROM snapshot WHERE branch = ?1",
                [&self.branch],
                |r| r.get(0),
            )
            .map_err(|e| PackageError::db("okunamadı", &self.dir, &e))
    }

    fn write_snapshot(&mut self, editor: &Editor) -> Result<(), PackageError> {
        let Some(snapshot) = editor.snapshot() else {
            return Ok(());
        };
        self.db
            .execute(
                "INSERT OR REPLACE INTO snapshot (branch, seq, canonical, state) VALUES (?1, ?2, ?3, ?4)",
                params![self.branch, snapshot.seq, snapshot.canonical, hash_blob(&snapshot.hash)],
            )
            .map_err(|e| PackageError::db("yazılamadı", &self.dir, &e))?;
        self.snapshot = snapshot.seq;
        Ok(())
    }

    /// Saves what the editor has that the package does not: every record after the last one
    /// written with the state it led to, the history from the first entry that changed, and a
    /// snapshot once [`SNAPSHOT_EVERY`] records have come since the last; one transaction. A
    /// commit that fails leaves the package as it was; the next one writes what this did not.
    ///
    /// # Errors
    ///
    /// SQLite refused the transaction (a full disk, a removed volume).
    pub fn commit(&mut self, editor: &mut Editor) -> Result<Commit, PackageError> {
        let path = self.dir.join("project.sqlite");
        let fail = |e: rusqlite::Error| PackageError::db("yazılamadı", &path, &e);
        let tx = self.db.transaction().map_err(fail)?;
        let mut done = Commit::default();
        for (record, state) in editor.records().iter().zip(editor.states()) {
            if record.seq <= self.written {
                continue;
            }
            let body = record_bytes(record).map_err(|e| {
                PackageError::new(
                    "Bir kayıt yazılamadı: kodlanamıyor.",
                    format!("seq {}: {e}", record.seq),
                )
            })?;
            tx.execute(
                "INSERT INTO record (branch, seq, op_id, body, state) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    self.branch,
                    record.seq,
                    record.proposal.op_id.as_str(),
                    body,
                    hash_blob(state)
                ],
            )
            .map_err(fail)?;
            done.records += 1;
        }
        let (undo_from, redo_from) = editor.dirty();
        for (stack, from, entries) in [
            ("undo", undo_from, editor.history()),
            ("redo", redo_from, editor.redo_entries()),
        ] {
            let from_i = i64::try_from(from).unwrap_or(i64::MAX);
            tx.execute(
                "DELETE FROM history WHERE branch = ?1 AND stack = ?2 AND pos >= ?3",
                params![self.branch, stack, from_i],
            )
            .map_err(fail)?;
            for (pos, entry) in entries.iter().enumerate().skip(from) {
                tx.execute(
                    "INSERT INTO history (branch, stack, pos, entry) VALUES (?1, ?2, ?3, ?4)",
                    params![
                        self.branch,
                        stack,
                        i64::try_from(pos).unwrap_or(i64::MAX),
                        entry_bytes(entry)
                    ],
                )
                .map_err(fail)?;
                done.history += 1;
            }
        }
        let snapshot = editor
            .snapshot()
            .filter(|s| s.seq - self.snapshot >= SNAPSHOT_EVERY);
        if let Some(s) = &snapshot {
            tx.execute(
                "INSERT INTO snapshot (branch, seq, canonical, state) VALUES (?1, ?2, ?3, ?4)",
                params![self.branch, s.seq, s.canonical, hash_blob(&s.hash)],
            )
            .map_err(fail)?;
            done.snapshot = true;
        }
        tx.commit().map_err(fail)?;
        self.written = editor.seq();
        if let Some(s) = snapshot {
            self.snapshot = s.seq;
        }
        editor.saved();
        Ok(done)
    }

    /// Names the state at `seq` (a version of the main branch); a name already given moves.
    ///
    /// # Errors
    ///
    /// `seq` is not in the log, or SQLite refused the write.
    pub fn name_version(&mut self, name: &str, seq: i64) -> Result<Version, PackageError> {
        let path = self.dir.join("project.sqlite");
        let fail = |e: rusqlite::Error| PackageError::db("yazılamadı", &path, &e);
        let state: Option<Vec<u8>> = if seq == 0 {
            self.db
                .query_row(
                    "SELECT state FROM snapshot WHERE branch = ?1 AND seq = 0",
                    [&self.branch],
                    |r| r.get(0),
                )
                .optional()
                .map_err(fail)?
        } else {
            self.db
                .query_row(
                    "SELECT state FROM record WHERE branch = ?1 AND seq = ?2",
                    params![self.branch, seq],
                    |r| r.get(0),
                )
                .optional()
                .map_err(fail)?
        };
        let Some(state) = state.as_deref().and_then(blob_hash) else {
            return Err(PackageError::new(
                format!("Sürüm adlandırılamadı: günlükte kayıt {seq} yok."),
                format!("seq {seq}, written {}", self.written),
            ));
        };
        self.db
            .execute(
                "INSERT OR REPLACE INTO version (branch, name, seq, state, made) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![self.branch, name, seq, hash_blob(&state), now_ms()],
            )
            .map_err(fail)?;
        Ok(Version {
            name: name.to_owned(),
            seq,
            state,
        })
    }

    /// The main branch's named versions, by `seq`.
    ///
    /// # Errors
    ///
    /// SQLite could not read them.
    pub fn versions(&self) -> Result<Vec<Version>, PackageError> {
        let fail = |e: rusqlite::Error| PackageError::db("okunamadı", &self.dir, &e);
        let mut q = self
            .db
            .prepare("SELECT name, seq, state FROM version WHERE branch = ?1 ORDER BY seq, name")
            .map_err(fail)?;
        let rows = q
            .query_map([&self.branch], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, Vec<u8>>(2)?,
                ))
            })
            .map_err(fail)?;
        let mut out = Vec::new();
        for row in rows {
            let (name, seq, state) = row.map_err(fail)?;
            if let Some(state) = blob_hash(&state) {
                out.push(Version { name, seq, state });
            }
        }
        Ok(out)
    }

    /// The state at `seq` of the main branch: the nearest snapshot at or before it and the
    /// records up to it, replayed and checked against the log.
    ///
    /// # Errors
    ///
    /// `seq` is past the log, or the replay did not reach the logged state.
    pub fn state_at(&self, seq: i64) -> Result<Snapshot, PackageError> {
        let path = self.dir.join("project.sqlite");
        let fail = |e: rusqlite::Error| PackageError::db("okunamadı", &path, &e);
        if seq < 0 || seq > self.written {
            return Err(PackageError::new(
                format!("Günlükte kayıt {seq} yok."),
                format!("seq {seq}, written {}", self.written),
            ));
        }
        let (base, canonical, state): (i64, Vec<u8>, Vec<u8>) = self
            .db
            .query_row(
                "SELECT seq, canonical, state FROM snapshot WHERE branch = ?1 AND seq <= ?2 ORDER BY seq DESC LIMIT 1",
                params![self.branch, seq],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .map_err(fail)?;
        let hash = blob_hash(&state).ok_or_else(|| {
            PackageError::new(
                format!("Anlık görüntü {base} bozuk."),
                format!("seq {base}: state"),
            )
        })?;
        let (records, states) = read_records_unchecked(&self.db, &path, &self.branch, base, seq)?;
        let snapshot = Snapshot {
            seq: base,
            canonical,
            hash,
        };
        let branch = replay(Some(&snapshot), &records, hooks()).map_err(|e| {
            PackageError::new(
                format!("Kayıt {seq}'deki durum yeniden kurulamadı."),
                format!("{}: {e:?}", path.display()),
            )
        })?;
        let reached = branch.snapshot().ok_or_else(|| {
            PackageError::new(format!("Kayıt {seq}'deki durum yok."), String::new())
        })?;
        if reached.hash != states.last().copied().unwrap_or(hash) {
            return Err(PackageError::new(
                format!("Kayıt {seq}'deki durum günlüktekiyle tutmuyor."),
                format!("{}: {}", path.display(), reached.hash.to_hex()),
            ));
        }
        Ok(reached)
    }

    /// Copies the package to `dir`, a new package: `project.sqlite` as one consistent copy
    /// (`VACUUM INTO`), the assets and the manifest; the cache is not copied. Built beside
    /// `dir` and renamed into place. The copy is returned open; this one is closed by dropping.
    ///
    /// # Errors
    ///
    /// `dir` exists or a file could not be written.
    pub fn save_as(&self, dir: &Path) -> Result<Package, PackageError> {
        if dir.exists() {
            return Err(PackageError::new(
                "Bu adla bir paket var; başka bir ad seç.",
                format!("{}: exists", dir.display()),
            ));
        }
        let tmp = building(dir);
        let result = (|| {
            std::fs::create_dir_all(tmp.join("cache"))
                .map_err(|e| PackageError::io("kopyalanamadı", &tmp, &e))?;
            copy_tree(&self.dir.join("assets"), &tmp.join("assets"))
                .map_err(|e| PackageError::io("kopyalanamadı", &tmp, &e))?;
            Manifest::current().write(&tmp)?;
            let target = tmp.join("project.sqlite");
            self.db
                .execute("VACUUM INTO ?1", [target.to_string_lossy()])
                .map_err(|e| PackageError::db("kopyalanamadı", &target, &e))?;
            Ok(())
        })();
        if let Err(e) = result {
            let _ = std::fs::remove_dir_all(&tmp);
            return Err(e);
        }
        std::fs::rename(&tmp, dir).map_err(|e| PackageError::io("yerine konamadı", dir, &e))?;
        let db = connect(dir, false)?;
        Ok(Package {
            dir: dir.to_owned(),
            db,
            branch: self.branch.clone(),
            written: self.written,
            snapshot: self.snapshot,
            frames: FrameStore::open(dir),
        })
    }

    /// Writes a suggestion branch (ADR 0098) in one transaction: its row (parent the main
    /// branch, `fork` the main `seq` it forked from, `name` its title, `status`, `meta`), the
    /// main state there as its snapshot and its records with the state after each. A branch
    /// the package has already gets its status and words: its records never change.
    ///
    /// # Errors
    ///
    /// SQLite refused the transaction; the package is as it was.
    pub fn put_branch(&mut self, s: &SuggestionBranch) -> Result<(), PackageError> {
        let path = self.dir.join("project.sqlite");
        let fail = |e: rusqlite::Error| PackageError::db("yazılamadı", &path, &e);
        let status = s.decision.status(s.pieces.len());
        let meta = serde_json::to_vec(&s.meta())
            .map_err(|e| PackageError::new("Öneri yazılamadı: kodlanamıyor.", e.to_string()))?;
        let tx = self.db.transaction().map_err(fail)?;
        let known: bool = tx
            .query_row(
                "SELECT count(*) FROM branch WHERE id = ?1",
                [s.id.as_str()],
                |r| r.get::<_, i64>(0),
            )
            .map_err(fail)?
            > 0;
        if known {
            tx.execute(
                "UPDATE branch SET status = ?2, meta = ?3 WHERE id = ?1",
                params![s.id.as_str(), status, meta],
            )
            .map_err(fail)?;
        } else {
            let document: String = tx
                .query_row(
                    "SELECT document FROM branch WHERE id = ?1",
                    [&self.branch],
                    |r| r.get(0),
                )
                .map_err(fail)?;
            tx.execute(
                "INSERT INTO branch (id, document, parent, fork, name, status, meta) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![s.id.as_str(), document, self.branch, s.fork, s.title, status, meta],
            )
            .map_err(fail)?;
            tx.execute(
                "INSERT INTO snapshot (branch, seq, canonical, state) VALUES (?1, ?2, ?3, ?4)",
                params![
                    s.id.as_str(),
                    s.base.seq,
                    s.base.canonical,
                    hash_blob(&s.base.hash)
                ],
            )
            .map_err(fail)?;
            for piece in &s.pieces {
                let body = record_bytes(&piece.record)
                    .map_err(|e| PackageError::new("Öneri yazılamadı: kodlanamıyor.", e))?;
                tx.execute(
                    "INSERT INTO record (branch, seq, op_id, body, state) VALUES (?1, ?2, ?3, ?4, ?5)",
                    params![
                        s.id.as_str(),
                        piece.record.seq,
                        piece.record.proposal.op_id.as_str(),
                        body,
                        hash_blob(&piece.state)
                    ],
                )
                .map_err(fail)?;
            }
        }
        tx.commit().map_err(fail)
    }

    /// The suggestion branches, in the order they were written, each replayed on the state it
    /// forked from and checked against the states it recorded; one that does not hold is passed
    /// over with its title and why.
    ///
    /// # Errors
    ///
    /// SQLite could not read the rows.
    pub fn branches(&self) -> Result<(Vec<SuggestionBranch>, Passed), PackageError> {
        let path = self.dir.join("project.sqlite");
        let fail = |e: rusqlite::Error| PackageError::db("okunamadı", &path, &e);
        let rows: Vec<BranchRow> = {
            let mut q = self
                .db
                .prepare(
                    "SELECT id, coalesce(fork, 0), name, status, meta FROM branch WHERE parent IS NOT NULL ORDER BY rowid",
                )
                .map_err(fail)?;
            q.query_map([], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
            })
            .map_err(fail)?
            .collect::<rusqlite::Result<_>>()
            .map_err(fail)?
        };
        let mut out = Vec::new();
        let mut passed = Vec::new();
        for (id, fork, name, status, meta) in rows {
            let read = || -> Result<SuggestionBranch, String> {
                let meta: serde_json::Value =
                    serde_json::from_slice(meta.as_deref().unwrap_or(b"null"))
                        .map_err(|e| e.to_string())?;
                let (title, frame, origin, labels, decision) =
                    Stored::words(&meta, status.as_deref().unwrap_or(""))?;
                let (canonical, state): (Vec<u8>, Vec<u8>) = self
                    .db
                    .query_row(
                        "SELECT canonical, state FROM snapshot WHERE branch = ?1 AND seq = ?2",
                        params![id, fork],
                        |r| Ok((r.get(0)?, r.get(1)?)),
                    )
                    .map_err(|e| e.to_string())?;
                let hash = blob_hash(&state).ok_or("its snapshot's hash is not 32 bytes")?;
                let (records, states) =
                    read_records_unchecked(&self.db, &path, &id, fork, i64::MAX)
                        .map_err(|e| e.detail)?;
                let uuid = Uuid::new(id.clone()).map_err(|e| e.detail)?;
                if records.iter().any(|r| r.proposal.branch_id != uuid) {
                    return Err("a record names another branch".into());
                }
                SuggestionBranch::restore(Stored {
                    id: uuid,
                    base: Snapshot {
                        seq: fork,
                        canonical,
                        hash,
                    },
                    records,
                    states,
                    title,
                    frame,
                    origin,
                    labels,
                    decision,
                })
            };
            match read() {
                Ok(s) => out.push(s),
                Err(why) => passed.push((name, why)),
            }
        }
        Ok((out, passed))
    }

    /// The settings the connection runs with now, for the test that holds them fixed.
    ///
    /// # Errors
    ///
    /// SQLite could not report one.
    pub fn settings(&self) -> rusqlite::Result<Vec<(String, String)>> {
        [
            "locking_mode",
            "journal_mode",
            "synchronous",
            "foreign_keys",
            "application_id",
            "user_version",
        ]
        .iter()
        .map(|name| Ok(((*name).to_owned(), pragma(&self.db, name)?)))
        .collect()
    }

    /// The frame hashes the cache holds for `state` under `key`.
    #[must_use]
    pub fn frame_hashes(&self, key: &str, state: StateHash) -> BTreeMap<i64, FrameHash> {
        self.frames
            .as_ref()
            .map(|f| f.get(key, state))
            .unwrap_or_default()
    }

    /// Notes a frame hash for the cache; written by [`Package::flush_frames`].
    pub fn note_frame(&mut self, key: &str, state: StateHash, frame: i64, hash: FrameHash) {
        if let Some(f) = &mut self.frames {
            f.pending.push((key.to_owned(), state, frame, hash));
        }
    }

    /// Writes the noted frame hashes. A cache that cannot be written is dropped for this
    /// session: it holds only what a render gives again.
    pub fn flush_frames(&mut self) {
        if let Some(f) = &mut self.frames
            && f.flush().is_err()
        {
            self.frames = None;
        }
    }
}

/// The folder a new package is built in before it is renamed to `dir`.
fn building(dir: &Path) -> PathBuf {
    let name = dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    dir.with_file_name(format!(".{name}.building-{}", std::process::id()))
}

fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    let Ok(entries) = std::fs::read_dir(from) else {
        return Ok(());
    };
    for entry in entries {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

/// The records of `branch` in `(after, upto]`, checked row by row: the row's `seq` and op id
/// are the body's, and the body names this document and branch.
fn read_records(
    db: &Connection,
    path: &Path,
    branch: &str,
    ids: &(Uuid, Uuid),
    after: i64,
    upto: i64,
) -> Result<(Vec<Record>, Vec<StateHash>), PackageError> {
    let (records, states) = read_records_unchecked(db, path, branch, after, upto)?;
    for r in &records {
        if r.proposal.document_id != ids.0 || r.proposal.branch_id != ids.1 {
            return Err(PackageError::new(
                format!(
                    "Paketin {}. kaydı başka bir belgenin; paket açılmadı.",
                    r.seq
                ),
                format!(
                    "{}: seq {} names document {} branch {}",
                    path.display(),
                    r.seq,
                    r.proposal.document_id.as_str(),
                    r.proposal.branch_id.as_str()
                ),
            ));
        }
    }
    Ok((records, states))
}

fn read_records_unchecked(
    db: &Connection,
    path: &Path,
    branch: &str,
    after: i64,
    upto: i64,
) -> Result<(Vec<Record>, Vec<StateHash>), PackageError> {
    let fail = |e: rusqlite::Error| PackageError::db("okunamadı", path, &e);
    let mut q = db
        .prepare("SELECT seq, op_id, body, state FROM record WHERE branch = ?1 AND seq > ?2 AND seq <= ?3 ORDER BY seq")
        .map_err(fail)?;
    let rows = q
        .query_map(params![branch, after, upto], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Vec<u8>>(2)?,
                r.get::<_, Vec<u8>>(3)?,
            ))
        })
        .map_err(fail)?;
    let mut records = Vec::new();
    let mut states = Vec::new();
    for row in rows {
        let (seq, op_id, body, state) = row.map_err(fail)?;
        let damaged = |why: String| {
            PackageError::new(
                format!("Paketin {seq}. kaydı okunamıyor; paket açılmadı."),
                format!("{}: seq {seq}: {why}", path.display()),
            )
        };
        let record = atelier_doc::parse_record(&body).map_err(|e| damaged(format!("{e:?}")))?;
        if record.seq != seq || record.proposal.op_id.as_str() != op_id {
            return Err(damaged("the row's seq or op id is not the body's".into()));
        }
        let state =
            blob_hash(&state).ok_or_else(|| damaged("the state hash is not 32 bytes".into()))?;
        records.push(record);
        states.push(state);
    }
    Ok((records, states))
}

/// The undo and redo stacks, each in order; positions must run from 0 without a gap.
fn read_history(db: &Connection, branch: &str) -> Result<(Vec<Entry>, Vec<Entry>), String> {
    let mut q = db
        .prepare("SELECT stack, pos, entry FROM history WHERE branch = ?1 ORDER BY stack, pos")
        .map_err(|e| e.to_string())?;
    let rows = q
        .query_map([branch], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, Vec<u8>>(2)?,
            ))
        })
        .map_err(|e| e.to_string())?;
    let (mut undo, mut redo) = (Vec::new(), Vec::new());
    for row in rows {
        let (stack, pos, bytes) = row.map_err(|e| e.to_string())?;
        let list: &mut Vec<Entry> = if stack == "undo" {
            &mut undo
        } else {
            &mut redo
        };
        if usize::try_from(pos).ok() != Some(list.len()) {
            return Err(format!("{stack} position {pos} out of order"));
        }
        list.push(read_entry(&bytes).map_err(|e| format!("{stack} {pos}: {e}"))?);
    }
    Ok((undo, redo))
}

/// The key frame hashes are kept under: the build of the engine (the running executable's
/// BLAKE3) and the render's determinism constants (`RenderRecord` without the fonts, which
/// belong to the frame). A hash measured by another build or on another GPU, driver or system
/// is under another key and is not read (ADR 0090).
#[must_use]
pub fn render_key(record: &RenderRecord, build: &str) -> String {
    let mut constants = record.clone();
    constants.fonts.clear();
    let json = constants.to_json().unwrap_or_default();
    let mut hasher = blake3::Hasher::new_derive_key("atelier 2026-10-25 render key v1");
    hasher.update(build.as_bytes());
    hasher.update(&[0]);
    hasher.update(json.as_bytes());
    hasher.finalize().to_hex().to_string()
}

/// `cache/frames.sqlite`: frame hashes by render key, state and frame. A cache: it is rebuilt
/// when it does not open, and nothing is lost but renders.
struct FrameStore {
    db: Connection,
    pending: Vec<(String, StateHash, i64, FrameHash)>,
}

impl FrameStore {
    const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS frame (
        render TEXT NOT NULL,
        state BLOB NOT NULL,
        frame INTEGER NOT NULL,
        hash BLOB NOT NULL CHECK (length(hash) = 32),
        PRIMARY KEY (render, state, frame)
    ) STRICT, WITHOUT ROWID;";

    fn open(dir: &Path) -> Option<FrameStore> {
        let cache = dir.join("cache");
        let path = cache.join("frames.sqlite");
        let attempt = || -> rusqlite::Result<Connection> {
            let db = Connection::open(&path)?;
            db.busy_timeout(std::time::Duration::ZERO)?;
            db.pragma_update_and_check(None, "journal_mode", "wal", |_| Ok(()))?;
            db.pragma_update(None, "synchronous", "1")?;
            db.execute_batch(Self::SCHEMA)?;
            let ok: String = db.query_row("PRAGMA quick_check", [], |r| r.get(0))?;
            if ok == "ok" {
                Ok(db)
            } else {
                Err(rusqlite::Error::InvalidQuery)
            }
        };
        std::fs::create_dir_all(&cache).ok()?;
        let db = attempt().ok().or_else(|| {
            for suffix in ["", "-wal", "-shm"] {
                let _ = std::fs::remove_file(cache.join(format!("frames.sqlite{suffix}")));
            }
            attempt().ok()
        })?;
        Some(FrameStore {
            db,
            pending: Vec::new(),
        })
    }

    fn get(&self, key: &str, state: StateHash) -> BTreeMap<i64, FrameHash> {
        let Ok(mut q) = self
            .db
            .prepare("SELECT frame, hash FROM frame WHERE render = ?1 AND state = ?2")
        else {
            return BTreeMap::new();
        };
        let Ok(rows) = q.query_map(params![key, hash_blob(&state)], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, Vec<u8>>(1)?))
        }) else {
            return BTreeMap::new();
        };
        rows.flatten()
            .filter_map(|(n, h)| {
                <[u8; 32]>::try_from(h.as_slice())
                    .ok()
                    .map(|h| (n, FrameHash(h)))
            })
            .collect()
    }

    fn flush(&mut self) -> rusqlite::Result<()> {
        if self.pending.is_empty() {
            return Ok(());
        }
        let tx = self.db.transaction()?;
        for (key, state, frame, hash) in &self.pending {
            tx.execute(
                "INSERT OR REPLACE INTO frame (render, state, frame, hash) VALUES (?1, ?2, ?3, ?4)",
                params![key, hash_blob(state), frame, &hash.0[..]],
            )?;
        }
        tx.commit()?;
        self.pending.clear();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use atelier_doc::PropValue;
    use std::sync::atomic::{AtomicUsize, Ordering};

    const FIRST: &[u8] =
        include_bytes!("../../../../crates/atelier-engine/tests/frames/first-frame.json");
    const SPARKLE: &[u8] =
        include_bytes!("../../../../crates/atelier-engine/tests/frames/sparkle.svg");
    const TEXT: &[u8] =
        include_bytes!("../../../../crates/atelier-engine/tests/frames/text-frame.json");

    /// A fresh folder under the system's temporary directory for one test.
    fn temp(name: &str) -> PathBuf {
        static N: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "atelier-package-{name}-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn px(v: i64) -> Value {
        atelier_doc::to_value(&PropValue::Px(v)).unwrap()
    }

    fn editor() -> Editor {
        Editor::open(&atelier_doc::parse_document(FIRST).unwrap()).unwrap()
    }

    /// `n` size edits a second apart: `n` records and `n` entries. Each value is one no state
    /// had before (the log's `seq` only grows).
    fn edit(editor: &mut Editor, package: Option<&mut Package>, n: i64, from: f64) {
        let mut package = package;
        for i in 0..n {
            let at = from + f64::from(u32::try_from(i).unwrap());
            editor
                .set(
                    "mark: size",
                    "nodes/mark/props/size",
                    px(1000 + editor.seq()),
                    at,
                )
                .unwrap();
            if let Some(p) = package.as_deref_mut() {
                p.commit(editor).unwrap();
            }
        }
    }

    fn sql(dir: &Path) -> Connection {
        Connection::open(dir.join("project.sqlite")).unwrap()
    }

    #[test]
    fn a_package_reopens_at_the_same_state_with_its_history() {
        let root = temp("reopen");
        let dir = root.join("film.aurmotion");
        let asset = root.join("sparkle.svg");
        std::fs::write(&asset, SPARKLE).unwrap();
        let mut e = editor();
        let first = e.state_hash();
        // Two edits before the package exists, then the package, then more.
        edit(&mut e, None, 2, 0.0);
        let mut package = Package::create(&dir, &mut e, std::slice::from_ref(&asset)).unwrap();
        // The migration and two edits.
        assert_eq!(package.written(), 3);
        edit(&mut e, Some(&mut package), 3, 10.0);
        e.undo().unwrap();
        package.commit(&mut e).unwrap();
        let (seq, state, undo, redo) = (
            e.seq(),
            e.state_hash(),
            e.history().to_vec(),
            e.redo_entries().to_vec(),
        );
        assert_eq!((seq, undo.len(), redo.len()), (7, 4, 1));
        drop(package);

        let loaded = Package::open(&dir).unwrap();
        let mut e = loaded.editor;
        assert_eq!(e.seq(), seq);
        assert_eq!(
            e.state_hash(),
            state,
            "the state hash after replay is the one logged"
        );
        assert_eq!(e.history(), undo.as_slice());
        assert_eq!(e.redo_entries(), redo.as_slice());
        assert_eq!(loaded.stats.snapshot, 0);
        assert_eq!(loaded.stats.replayed, 7);
        let mut package = loaded.package;
        // Redo and undo work after the reopen, and new edits are new records: their op ids
        // follow the logged ones without meeting them.
        e.redo().unwrap();
        edit(&mut e, Some(&mut package), 1, 100.0);
        assert_eq!(e.seq(), 9);
        for _ in 0..6 {
            e.undo().unwrap();
        }
        package.commit(&mut e).unwrap();
        assert_eq!(e.state_hash(), first, "back to the document's first state");
        assert_eq!(
            read_asset(&dir, &blake3::hash(SPARKLE).to_hex())
                .unwrap()
                .unwrap(),
            SPARKLE
        );
        drop(package);
        let again = Package::open(&dir).unwrap();
        assert_eq!(again.editor.state_hash(), first);
        assert_eq!(again.editor.seq(), 15);
        assert_eq!(again.editor.history().len(), 0);
        assert_eq!(again.editor.redo_entries().len(), 6);
    }

    #[test]
    fn the_settings_are_fixed_and_a_second_window_is_refused() {
        let root = temp("settings");
        let dir = root.join("a.aurmotion");
        let package = Package::create(&dir, &mut editor(), &[]).unwrap();
        let settings: BTreeMap<String, String> = package.settings().unwrap().into_iter().collect();
        assert_eq!(settings["locking_mode"], "exclusive");
        assert_eq!(settings["journal_mode"], "wal");
        assert_eq!(settings["synchronous"], "2", "FULL: every commit synced");
        assert_eq!(settings["foreign_keys"], "1");
        assert_eq!(settings["application_id"], APPLICATION_ID.to_string());
        assert_eq!(settings["user_version"], FORMAT.to_string());
        let second = Package::open(&dir).unwrap_err();
        assert!(second.text.contains("başka bir pencerede"), "{second:?}");
        drop(package);
        assert!(Package::open(&dir).is_ok());
        let manifest = std::fs::read_to_string(dir.join("manifest.json")).unwrap();
        assert!(manifest.contains("\"format\": 3"), "{manifest}");
    }

    #[test]
    fn a_damaged_snapshot_is_named_and_an_older_one_is_used() {
        let root = temp("snapshot");
        let dir = root.join("a.aurmotion");
        let mut e = editor();
        let mut package = Package::create(&dir, &mut e, &[]).unwrap();
        edit(&mut e, Some(&mut package), SNAPSHOT_EVERY + 3, 0.0);
        assert_eq!(package.snapshot_seq(), SNAPSHOT_EVERY);
        let state = e.state_hash();
        drop(package);
        sql(&dir)
            .execute(
                "UPDATE snapshot SET canonical = x'7b7d' WHERE seq = ?1",
                [SNAPSHOT_EVERY],
            )
            .unwrap();
        let loaded = Package::open(&dir).unwrap();
        assert_eq!(loaded.editor.state_hash(), state);
        assert_eq!(loaded.stats.snapshot, 0, "replayed from the first state");
        assert_eq!(loaded.stats.damaged.len(), 1);
        assert_eq!(loaded.stats.damaged[0].0, SNAPSHOT_EVERY);
        drop(loaded);
        // The open wrote a fresh snapshot at the head: the next one starts there.
        let again = Package::open(&dir).unwrap();
        assert_eq!(again.stats.snapshot, SNAPSHOT_EVERY + 4);
        assert_eq!(again.stats.damaged.len(), 0);
        drop(again);
        sql(&dir)
            .execute("UPDATE snapshot SET state = zeroblob(32)", [])
            .unwrap();
        let err = Package::open(&dir).unwrap_err();
        assert!(err.text.contains("anlık görüntüleri okunamıyor"), "{err:?}");
        assert!(
            err.text.contains(&format!("{}", SNAPSHOT_EVERY + 4)) && err.text.contains('0'),
            "{err:?}"
        );
    }

    #[test]
    fn a_missing_or_altered_record_stops_the_open_and_says_which() {
        let root = temp("records");
        let dir = root.join("a.aurmotion");
        let mut e = editor();
        let mut package = Package::create(&dir, &mut e, &[]).unwrap();
        edit(&mut e, Some(&mut package), 4, 0.0);
        drop(package);
        sql(&dir)
            .execute("UPDATE record SET state = zeroblob(32) WHERE seq = 5", [])
            .unwrap();
        let err = Package::open(&dir).unwrap_err();
        assert!(err.text.contains("başka bir duruma"), "{err:?}");
        sql(&dir)
            .execute("DELETE FROM record WHERE seq = 2", [])
            .unwrap();
        let err = Package::open(&dir).unwrap_err();
        assert!(err.text.contains("kayıt 2 eksik"), "{err:?}");
    }

    #[test]
    fn the_manifest_is_checked_first() {
        let root = temp("manifest");
        let dir = root.join("a.aurmotion");
        drop(Package::create(&dir, &mut editor(), &[]).unwrap());
        let path = dir.join("manifest.json");
        let good = std::fs::read_to_string(&path).unwrap();
        let later = FORMAT + 1;
        std::fs::write(
            &path,
            good.replace(
                &format!("\"format\": {FORMAT}"),
                &format!("\"format\": {later}"),
            ),
        )
        .unwrap();
        assert!(
            Package::open(&dir)
                .unwrap_err()
                .text
                .contains(&format!("{later} biçiminde"))
        );
        let schema = format!("\"schema\": {}", atelier_doc::SCHEMA);
        std::fs::write(&path, good.replace(&schema, "\"schema\": 99")).unwrap();
        assert!(Package::open(&dir).unwrap_err().text.contains("şema 99"));
        std::fs::remove_file(&path).unwrap();
        assert!(
            Package::open(&dir)
                .unwrap_err()
                .text
                .contains("proje paketi değil")
        );
        assert!(!is_package(&root.join("nothing")));
    }

    /// Writes the manifest, the database's format and its tables as a build before format 2
    /// and schema 2 left them.
    fn age(dir: &Path, schema: i64) {
        std::fs::write(
            dir.join("manifest.json"),
            format!(
                "{{\n  \"engine\": \"atelier-render 0.0.0\",\n  \"format\": 1,\n  \"schema\": {schema}\n}}\n"
            ),
        )
        .unwrap();
        let db = sql(dir);
        db.pragma_update(None, "user_version", 1).unwrap();
        db.execute_batch(
            "ALTER TABLE branch DROP COLUMN meta; ALTER TABLE branch DROP COLUMN status;",
        )
        .unwrap();
    }

    #[test]
    fn a_schema_1_package_opens_migrated_and_its_log_reaches_the_same_state() {
        let root = temp("schema-1");
        let dir = root.join("eski.aurmotion");
        // A package as the builds before schema 2 wrote it: a schema 1 document, its records
        // at schema 1, format 1.
        let doc = atelier_doc::parse_document(FIRST).unwrap();
        let mut e = Editor::unmigrated(&doc).unwrap();
        assert_eq!(e.schema(), 1);
        edit(&mut e, None, 3, 0.0);
        assert!(e.records().iter().all(|r| r.proposal.schema_ver == 1));
        let head = e.state_hash();
        let canonical = String::from_utf8(e.snapshot().unwrap().canonical).unwrap();
        let undo = e.history().to_vec();
        drop(Package::create(&dir, &mut e, &[]).unwrap());
        age(&dir, 1);

        let loaded = Package::open(&dir).unwrap();
        assert_eq!(loaded.stats.migrated, Some(1));
        assert_eq!(loaded.stats.upgraded, Some(1));
        let e = &loaded.editor;
        // The log replayed to the state it recorded (the open checks it), then the migration.
        assert_eq!(e.states()[2], head);
        assert_eq!(e.seq(), 4);
        assert!(matches!(
            e.records()[3].proposal.op,
            atelier_doc::Op::MigrateSchema(_)
        ));
        assert_eq!(
            String::from_utf8(e.snapshot().unwrap().canonical).unwrap(),
            canonical.replace(r#""schema":1"#, r#""schema":2"#),
            "only the version byte changed"
        );
        assert_eq!(e.history(), undo.as_slice(), "the history comes with it");
        let manifest = std::fs::read_to_string(dir.join("manifest.json")).unwrap();
        assert!(
            manifest.contains(&format!("\"format\": {FORMAT}"))
                && manifest.contains("\"schema\": 2"),
            "{manifest}"
        );
        let mut e = loaded.editor;
        let mut package = loaded.package;
        // An undo after the migration is a schema 2 record.
        e.undo().unwrap();
        package.commit(&mut e).unwrap();
        assert_eq!(e.records().last().unwrap().proposal.schema_ver, 2);
        let state = e.state_hash();
        drop(package);
        let again = Package::open(&dir).unwrap();
        assert_eq!((again.stats.migrated, again.stats.upgraded), (None, None));
        assert_eq!(again.editor.state_hash(), state);
        assert_eq!(again.editor.seq(), 5);
    }

    #[test]
    fn a_format_1_package_of_schema_2_is_brought_up_to_the_current_format() {
        let root = temp("format-1");
        let dir = root.join("a.aurmotion");
        let mut e = editor();
        let mut package = Package::create(&dir, &mut e, &[]).unwrap();
        edit(&mut e, Some(&mut package), 2, 0.0);
        let state = e.state_hash();
        drop(package);
        age(&dir, 2);
        let loaded = Package::open(&dir).unwrap();
        assert_eq!(
            (loaded.stats.migrated, loaded.stats.upgraded),
            (None, Some(1))
        );
        assert_eq!(loaded.editor.state_hash(), state);
        assert_eq!(
            loaded.package.settings().unwrap()[5],
            ("user_version".to_owned(), FORMAT.to_string())
        );
    }

    fn suggestion(main: &Editor, ordinal: u64) -> SuggestionBranch {
        let set = |path: &str, v: i64| {
            atelier_doc::Op::Set(atelier_doc::Set {
                path: atelier_doc::Path::new(path).unwrap(),
                value: px(v),
            })
        };
        SuggestionBranch::new(
            main,
            crate::suggest::Origin::Director {
                ask: "işaret sağa".into(),
                reading: "işaret 20 px sağa, 10 px büyük".into(),
                actor: "editor@1".into(),
                alternative: false,
                cost: crate::brain::Cost {
                    calls: 3,
                    usd: 0.42,
                    ..crate::brain::Cost::default()
                },
            },
            "işaret sağa",
            12,
            vec![
                ("x".into(), set("nodes/mark/props/x", 660)),
                ("boyut".into(), set("nodes/mark/props/size", 250)),
            ],
            ordinal,
        )
        .unwrap()
    }

    #[test]
    fn a_suggestion_branch_is_kept_with_its_records_and_what_became_of_it() {
        let root = temp("branch");
        let dir = root.join("a.aurmotion");
        let mut e = editor();
        let mut package = Package::create(&dir, &mut e, &[]).unwrap();
        edit(&mut e, Some(&mut package), 1, 0.0);
        let mut s = suggestion(&e, 0);
        let rejected = suggestion(&e, 1);
        package.put_branch(&s).unwrap();
        let mut gone = rejected.clone();
        gone.decision = crate::suggest::Decision::Rejected;
        package.put_branch(&gone).unwrap();
        // Part of it is taken: the main branch's records, and the branch's decision.
        s.take(&mut e, &[1]).unwrap();
        package.commit(&mut e).unwrap();
        package.put_branch(&s).unwrap();
        let state = e.state_hash();
        drop(package);

        let loaded = Package::open(&dir).unwrap();
        assert_eq!(loaded.editor.state_hash(), state);
        assert_eq!(loaded.stats.branches_passed, Passed::new());
        assert_eq!(loaded.branches.len(), 2, "in the order they came");
        let back = &loaded.branches[0];
        assert_eq!(
            back,
            &SuggestionBranch {
                over: None,
                ..s.clone()
            }
        );
        assert_eq!(back.decision.status(2), "partial");
        assert_eq!(
            loaded.branches[1].decision,
            crate::suggest::Decision::Rejected
        );
        let last = loaded.editor.records().last().unwrap();
        assert_eq!(last.proposal.actor.id.as_str(), "editor@1");
        assert_eq!(
            last.seq,
            s.fork + 1,
            "the main log: the migration and the edit, then the change taken"
        );
        let fork_at = s.fork;
        drop(loaded);
        // The branch's rows: its fork's state, its records, under its own id.
        let db = sql(&dir);
        let (status, fork): (String, i64) = db
            .query_row(
                "SELECT status, fork FROM branch WHERE id = ?1",
                [s.id.as_str()],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!((status.as_str(), fork), ("partial", fork_at));
        let records: i64 = db
            .query_row(
                "SELECT count(*) FROM record WHERE branch = ?1",
                [s.id.as_str()],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(records, 2);
    }

    #[test]
    fn a_suggestion_branch_that_does_not_replay_is_passed_over_by_name() {
        let root = temp("branch-damaged");
        let dir = root.join("a.aurmotion");
        let mut e = editor();
        let mut package = Package::create(&dir, &mut e, &[]).unwrap();
        let s = suggestion(&e, 0);
        package.put_branch(&s).unwrap();
        drop(package);
        sql(&dir)
            .execute(
                "UPDATE record SET state = zeroblob(32) WHERE branch = ?1 AND seq = 2",
                [s.id.as_str()],
            )
            .unwrap();
        let loaded = Package::open(&dir).unwrap();
        assert_eq!(loaded.branches.len(), 0);
        assert_eq!(loaded.stats.branches_passed.len(), 1);
        assert_eq!(loaded.stats.branches_passed[0].0, "işaret sağa");
        assert_eq!(
            loaded.editor.state_hash(),
            e.state_hash(),
            "the main log opens"
        );
    }

    #[test]
    fn a_format_2_package_is_brought_up_to_format_3_and_takes_suggestions() {
        let root = temp("format-2");
        let dir = root.join("a.aurmotion");
        let mut e = editor();
        let mut package = Package::create(&dir, &mut e, &[]).unwrap();
        edit(&mut e, Some(&mut package), 2, 0.0);
        drop(package);
        // As A7.3's build wrote it: format 2, the branch table without status and meta.
        let manifest = std::fs::read_to_string(dir.join("manifest.json")).unwrap();
        std::fs::write(
            dir.join("manifest.json"),
            manifest.replace(&format!("\"format\": {FORMAT}"), "\"format\": 2"),
        )
        .unwrap();
        let db = sql(&dir);
        db.execute_batch(
            "ALTER TABLE branch DROP COLUMN meta; ALTER TABLE branch DROP COLUMN status; PRAGMA user_version = 2;",
        )
        .unwrap();
        drop(db);
        let mut loaded = Package::open(&dir).unwrap();
        assert_eq!(loaded.stats.upgraded, Some(2));
        assert_eq!(loaded.editor.state_hash(), e.state_hash());
        let s = suggestion(&loaded.editor, 0);
        loaded.package.put_branch(&s).unwrap();
        let manifest = std::fs::read_to_string(dir.join("manifest.json")).unwrap();
        assert!(manifest.contains("\"format\": 3"), "{manifest}");
        drop(loaded);
        let again = Package::open(&dir).unwrap();
        assert_eq!(again.stats.upgraded, None);
        assert_eq!(again.branches.len(), 1);
    }

    #[test]
    fn a_write_that_removes_is_kept_in_the_history() {
        let root = temp("removal");
        let dir = root.join("a.aurmotion");
        let mut e = Editor::open(&atelier_doc::parse_document(TEXT).unwrap()).unwrap();
        let mut package = Package::create(&dir, &mut e, &[]).unwrap();
        let before = e.value().unwrap().clone();
        let node = atelier_doc::parse(
            br#"{"kind":"layer","parent":"film","order":"c","use":"text@1","text_role":"read",
            "timing":{"mode":"fixed","duration":{"ms":3000}},
            "props":{"text":{"text":"Not"},"style":{"token":"type.line"},"color":{"token":"color.ink"},
            "align":{"enum":"start"},"x":{"px":100},"y":{"px":600}},"motions":{},"keyframes":{}}"#,
        )
        .unwrap();
        e.insert("metin", "note", node).unwrap();
        e.replace("geri dön", &before).unwrap();
        package.commit(&mut e).unwrap();
        let history = e.history().to_vec();
        assert!(
            history[1]
                .writes
                .iter()
                .any(|(p, old, new)| p.as_str() == "nodes/note" && old.is_some() && new.is_none())
        );
        drop(package);
        let mut loaded = Package::open(&dir).unwrap();
        assert_eq!(loaded.editor.history(), history.as_slice());
        // Its undo brings the node back.
        let change = loaded.editor.undo().unwrap();
        assert!(change.document.nodes.contains_key("note"));
    }

    #[test]
    fn a_history_that_does_not_read_opens_empty_and_is_rewritten() {
        let root = temp("history");
        let dir = root.join("a.aurmotion");
        let mut e = editor();
        let mut package = Package::create(&dir, &mut e, &[]).unwrap();
        edit(&mut e, Some(&mut package), 3, 0.0);
        let state = e.state_hash();
        drop(package);
        sql(&dir)
            .execute("UPDATE history SET entry = x'00' WHERE pos = 1", [])
            .unwrap();
        let loaded = Package::open(&dir).unwrap();
        assert!(loaded.stats.history.is_some());
        assert_eq!(
            loaded.editor.state_hash(),
            state,
            "the log is the truth; the history is not"
        );
        assert_eq!(loaded.editor.history().len(), 0);
        drop(loaded);
        let again = Package::open(&dir).unwrap();
        assert!(again.stats.history.is_none());
    }

    #[test]
    fn versions_name_a_seq_and_its_state() {
        let root = temp("versions");
        let dir = root.join("a.aurmotion");
        let mut e = editor();
        let first = e.state_hash();
        let mut package = Package::create(&dir, &mut e, &[]).unwrap();
        edit(&mut e, Some(&mut package), 5, 0.0);
        let at3 = e.states()[2];
        let v = package.name_version("müşteriye giden", 3).unwrap();
        assert_eq!(v.state, at3);
        package.name_version("ilk", 0).unwrap();
        assert!(package.name_version("yok", 9).is_err());
        let names: Vec<(String, i64)> = package
            .versions()
            .unwrap()
            .into_iter()
            .map(|v| (v.name, v.seq))
            .collect();
        assert_eq!(
            names,
            vec![("ilk".to_owned(), 0), ("müşteriye giden".to_owned(), 3)]
        );
        assert_eq!(package.state_at(3).unwrap().hash, at3);
        assert_eq!(
            package.state_at(1).unwrap().hash,
            first,
            "after the migration"
        );
        assert!(package.state_at(7).is_err());
        // Save as: a new package with the same log, history and versions.
        let copy = package.save_as(&root.join("b.aurmotion")).unwrap();
        assert_eq!(copy.versions().unwrap().len(), 2);
        drop(copy);
        let loaded = Package::open(&root.join("b.aurmotion")).unwrap();
        assert_eq!(loaded.editor.state_hash(), e.state_hash());
        assert_eq!(loaded.editor.history(), e.history());
        assert!(
            package.save_as(&root.join("b.aurmotion")).is_err(),
            "never over a package"
        );
    }

    #[test]
    fn assets_are_stored_by_content_and_a_damaged_one_is_named() {
        let root = temp("assets");
        let hash = store_asset(&root, SPARKLE).unwrap();
        assert_eq!(hash, blake3::hash(SPARKLE).to_hex().to_string());
        let path = asset_path(&root, &hash);
        assert!(path.ends_with(format!("assets/{}/{}/{hash}", &hash[..2], &hash[2..4])));
        assert_eq!(
            store_asset(&root, SPARKLE).unwrap(),
            hash,
            "a second copy is the same file"
        );
        assert_eq!(read_asset(&root, &hash).unwrap().unwrap(), SPARKLE);
        assert_eq!(read_asset(&root, &"0".repeat(64)).unwrap(), None);
        let mut bad = SPARKLE.to_vec();
        bad[10] ^= 1;
        std::fs::write(&path, bad).unwrap();
        let err = read_asset(&root, &hash).unwrap_err();
        assert!(
            err.text.contains("bozuk") && err.text.contains(&hash[..12]),
            "{err:?}"
        );
    }

    #[test]
    fn frame_hashes_are_kept_by_render_key_and_state() {
        let root = temp("frames");
        let dir = root.join("a.aurmotion");
        let mut e = editor();
        let state = e.state_hash();
        let mut package = Package::create(&dir, &mut e, &[]).unwrap();
        package.note_frame("k1", state, 3, FrameHash([7; 32]));
        package.note_frame("k1", state, 4, FrameHash([8; 32]));
        package.flush_frames();
        assert_eq!(package.frame_hashes("k1", state).len(), 2);
        assert!(
            package.frame_hashes("k2", state).is_empty(),
            "another build or GPU: not read"
        );
        drop(package);
        // The cache is deletable: a package without it opens and makes a new one.
        std::fs::remove_dir_all(dir.join("cache")).unwrap();
        let loaded = Package::open(&dir).unwrap();
        assert!(loaded.package.frame_hashes("k1", state).is_empty());
        // A corrupt cache file is replaced.
        drop(loaded);
        std::fs::write(dir.join("cache/frames.sqlite"), b"not a database").unwrap();
        let loaded = Package::open(&dir).unwrap();
        assert!(loaded.package.frames.is_some());
    }
}
