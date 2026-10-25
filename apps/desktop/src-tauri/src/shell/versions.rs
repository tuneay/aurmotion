//! The version tree, before and after, and the hash report (ADR 0094): the package's versions
//! named and listed, one of them (or the last change's state before) beside the current state
//! on the sheet with the curtain between them, going back to one as a record, and a state's
//! hash report written to a file after every frame is rendered again and checked against the
//! hashes the proofs measured.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use atelier_doc::StateHash;
use serde_json::json;

use super::{Shell, Uploaded, with};
use crate::bridge::{CompareView, ProblemView, ReportView, VersionView};
use crate::engine::Report;
use crate::{dialog, telemetry};

/// A hash report asked for: the state it is of and the file it goes to.
pub(super) struct Reporting {
    pub(super) state: StateHash,
    pub(super) path: PathBuf,
    pub(super) started: f64,
}

/// Writes `bytes` to `path` through a temporary file beside it and a rename.
fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension(format!("tmp-{}", std::process::id()));
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path)
}

impl Shell {
    /// Names the current state a version of the package: `name`, or the next `sürüm N`.
    pub(super) fn name_version(&mut self, name: Option<&str>) {
        let Some(film) = &mut self.film else {
            return;
        };
        match film.session.name_version(name) {
            Ok(v) => {
                telemetry::event("version", json!({ "name": v.name, "seq": v.seq }));
                self.projection.error = None;
            }
            Err(e) => self.projection.error = Some(ProblemView::new(e.text, e.detail)),
        }
        self.dirty = true;
    }

    /// Puts a named version beside the current state: its state replays from the log, its
    /// frame on the sheet comes first, then every frame of both is hashed.
    pub(super) fn compare_version(&mut self, name: &str) {
        let Some(film) = &mut self.film else {
            return;
        };
        match film.session.compare_version(name) {
            Ok(ms) => {
                telemetry::event("version_open", json!({ "name": name, "state_at_ms": ms }));
                film.compare_asked = Some(Self::now());
                film.compare_uploaded = None;
                self.projection.error = None;
            }
            Err(e) => self.projection.error = Some(ProblemView::new(e.text, e.detail)),
        }
        self.dirty = true;
    }

    /// Puts the last change's state before beside the current one.
    pub(super) fn compare_last(&mut self) {
        if let Some(film) = &mut self.film
            && film.session.compare_last()
        {
            film.compare_asked = Some(Self::now());
            film.compare_uploaded = None;
            self.dirty = true;
        }
    }

    /// Takes the earlier state off the sheet.
    pub(super) fn close_compare(&mut self) {
        if let Some(film) = &mut self.film {
            film.session.close_compare();
            film.compare_uploaded = None;
            film.compare_asked = None;
            self.dirty = true;
        }
    }

    /// Goes back to a named version: one record, one history entry; the proof follows.
    pub(super) fn restore_version(&mut self, name: &str) {
        let name = name.to_owned();
        self.edit(move |s, _| s.restore(&name));
    }

    /// Puts the earlier state's frame on the sheet beside the current one if it is cached;
    /// until it is, its side shows the sheet's ground.
    pub(super) fn upload_compare(&mut self, frame: i64) {
        let Some(film) = &mut self.film else {
            return;
        };
        let Some(before) = film.session.compare.as_ref().map(|c| c.before) else {
            film.compare_uploaded = None;
            return;
        };
        if film
            .compare_uploaded
            .as_ref()
            .is_some_and(|u| u.n == frame && u.state == before)
        {
            return;
        }
        let Some(cached) = self.cache.get(before, frame) else {
            return;
        };
        if let Ok(texture) =
            self.engine
                .device_gpu()
                .texture_rgba16(cached.width, cached.height, &cached.texels)
        {
            if let Some(asked) = film.compare_asked.take() {
                telemetry::event(
                    "version_frame",
                    json!({ "ms": (Self::now() - asked) * 1e3, "frame": frame }),
                );
            }
            film.compare_uploaded = Some(Uploaded {
                state: before,
                n: frame,
                texture,
                cached: Arc::clone(cached),
            });
            self.dirty = true;
        }
    }

    /// The comparison as the panels see it.
    pub(super) fn compare_view(&self) -> Option<CompareView> {
        let film = self.film.as_ref()?;
        let s = &film.session;
        let c = s.compare.as_ref()?;
        let proof = s.compare_proof();
        let (done, total) = [c.before, s.state]
            .iter()
            .filter_map(|st| s.hashes.get(st))
            .fold((0, 0), |(d, n), h| {
                (d + h.done(), n + h.frames.clone().count())
            });
        let frame = film.shown();
        let hash = |st: &StateHash| s.hashes.get(st).and_then(|h| h.hashes.get(&frame));
        Some(CompareView {
            label: c.label.clone(),
            state: c.before.to_hex(),
            version: c.version,
            branch: c.branch,
            split: c.split,
            done,
            total,
            changed: proof.as_ref().map(|p| p.changed),
            unchanged: proof.as_ref().map(|p| p.unchanged),
            frame_equal: hash(&c.before).zip(hash(&s.state)).map(|(a, b)| a == b),
        })
    }

    /// What the curtain's note says about the frame on the sheet.
    pub(super) fn compare_note(&self) -> String {
        let Some(view) = self.compare_view() else {
            return String::new();
        };
        let frame = self.film.as_ref().map_or(0, super::OpenFilm::shown);
        match view.frame_equal {
            Some(true) => format!("kare {frame} · hash eşit"),
            Some(false) => format!("kare {frame} · değişti"),
            None => format!("kare {frame} · hash bekleniyor"),
        }
    }

    /// The package's versions as the panels list them, newest first.
    pub(super) fn versions_view(&self) -> Vec<VersionView> {
        let Some(film) = &self.film else {
            return Vec::new();
        };
        let s = &film.session;
        s.versions
            .iter()
            .rev()
            .map(|v| VersionView {
                name: v.name.clone(),
                seq: v.seq,
                state: v.state.to_hex(),
                current: v.state == s.state,
            })
            .collect()
    }

    /// Asks where the current state's hash report goes.
    pub(super) fn prompt_report(&mut self) {
        let Some(film) = &self.film else {
            return;
        };
        let stem = film
            .paths
            .0
            .file_stem()
            .map_or_else(|| "film".into(), |s| s.to_string_lossy().into_owned());
        let directory = film.paths.0.parent().map(Path::to_path_buf);
        dialog::save(
            &self.ns_window,
            &format!("{stem}.hash-report.json"),
            directory.as_deref(),
            "Hash raporu: bu durumun bütün karelerinin hash'i ve render kaydı",
            |path| {
                if let Some(path) = path {
                    with(|s| s.start_report(path));
                }
            },
        );
    }

    /// Renders every frame of the current state again for its hash report, between the frames
    /// the sheet wants.
    pub(super) fn start_report(&mut self, path: PathBuf) {
        let Some(film) = &self.film else {
            return;
        };
        let s = &film.session;
        self.engine
            .want_report(s.state, Arc::clone(&s.doc), s.frames.clone());
        let total = usize::try_from(s.frames.end - s.frames.start).unwrap_or(0);
        self.projection.report = ReportView::Writing { done: 0, total };
        self.reporting = Some(Reporting {
            state: s.state,
            path,
            started: Self::now(),
        });
        self.dirty = true;
    }

    /// The engine's word on the report: its progress, or the report, which is checked against
    /// the hashes the proofs measured and written.
    pub(super) fn report_reply(&mut self, generation: u64, report: Report) {
        if self
            .film
            .as_ref()
            .is_none_or(|f| f.session.generation != generation)
        {
            return;
        }
        match report {
            Report::Progress { state, done, total } => {
                if self.reporting.as_ref().is_some_and(|r| r.state == state) {
                    self.projection.report = ReportView::Writing { done, total };
                }
            }
            Report::Failed(state, why) => {
                if self.reporting.as_ref().is_some_and(|r| r.state == state) {
                    telemetry::event("hash_report_failed", json!({ "why": why }));
                    self.reporting = None;
                    self.projection.report = ReportView::None;
                    self.projection.error = Some(ProblemView::new(
                        "Hash raporu yazılamadı: bir kare çizilemedi. Ayrıntıyı kopyalayıp bildir.",
                        why,
                    ));
                }
            }
            Report::Done(report) => self.write_report(&report),
        }
        self.dirty = true;
    }

    fn write_report(&mut self, report: &atelier_engine::HashReport) {
        let Some(reporting) = self.reporting.take() else {
            return;
        };
        match self.checked(&reporting, report) {
            Ok(checked) => {
                let frames = report.hashes.len();
                telemetry::event(
                    "hash_report",
                    json!({
                        "path": reporting.path.display().to_string(),
                        "frames": frames,
                        "checked": checked,
                        "ms": (Self::now() - reporting.started) * 1e3,
                    }),
                );
                self.projection.report = ReportView::Written {
                    path: reporting.path.display().to_string(),
                    frames,
                    checked,
                };
                self.projection.error = None;
            }
            Err(problem) => {
                telemetry::event(
                    "hash_report_failed",
                    json!({ "why": problem.text, "detail": problem.detail }),
                );
                self.projection.report = ReportView::None;
                self.projection.error = Some(problem);
            }
        }
    }

    /// Checks the report and writes it: it is of the state asked for, and where a proof
    /// measured a frame of that state already the report's second render gives the same hash,
    /// or the render is not deterministic and nothing is written. Returns how many frames were
    /// checked that way.
    fn checked(
        &self,
        reporting: &Reporting,
        report: &atelier_engine::HashReport,
    ) -> Result<usize, ProblemView> {
        if report.document != reporting.state.to_hex() {
            return Err(ProblemView::new(
                "Hash raporu yazılmadı: rapor başka bir durumun.",
                format!("{} ≠ {}", report.document, reporting.state.to_hex()),
            ));
        }
        let known = self
            .film
            .as_ref()
            .and_then(|f| f.session.hashes.get(&reporting.state));
        let mut checked = 0;
        for (i, hash) in report.hashes.iter().enumerate() {
            let n = report.frames[0] + i64::try_from(i).unwrap_or(0);
            if let Some(k) = known.and_then(|k| k.hashes.get(&n)) {
                if k != hash {
                    return Err(ProblemView::new(
                        format!("Hash raporu yazılmadı: kare {n} iki render'da farklı hash verdi."),
                        format!("kare {n}: kanıt {k}, rapor {hash}"),
                    ));
                }
                checked += 1;
            }
        }
        let json = report
            .to_json()
            .map_err(|e| ProblemView::new("Hash raporu kodlanamadı.", e.to_string()))?;
        write_atomic(&reporting.path, (json + "\n").as_bytes()).map_err(|e| {
            ProblemView::new(
                "Hash raporu dosyaya yazılamadı. Yerini ve iznini denetle.",
                format!("{}: {e}", reporting.path.display()),
            )
        })?;
        Ok(checked)
    }
}
