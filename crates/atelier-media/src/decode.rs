//! Our files read back by decoders that are not ours (ADR 0040, ADR 0057): FFmpeg's libavcodec
//! decodes, ffprobe reads the container and the stream. The quality gates measure through these;
//! nothing here touches a frame on its way out.

use std::collections::BTreeMap;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, Stdio};
use std::thread::JoinHandle;

use crate::encode::Ffmpeg;
use crate::ycbcr::{Layout, Planes};
use crate::{MediaCode, MediaError};

impl Ffmpeg {
    /// The ffprobe beside this FFmpeg: in the same directory, or on the `PATH` with it.
    #[must_use]
    pub fn ffprobe(&self) -> PathBuf {
        match self.program.parent() {
            Some(dir) if !dir.as_os_str().is_empty() => dir.join("ffprobe"),
            _ => PathBuf::from("ffprobe"),
        }
    }

    /// Decodes `file` from first frame to last and stops at the first error: libavcodec with
    /// `-xerror -err_detect explode`, so a damaged packet fails instead of being concealed.
    ///
    /// # Errors
    ///
    /// [`MediaCode::Decoder`]: FFmpeg failed or said anything at all.
    pub fn decode_strictly(&self, file: &Path) -> Result<(), MediaError> {
        let (_, said) = run(
            &self.program,
            &[
                "-hide_banner",
                "-nostdin",
                "-v",
                "error",
                "-xerror",
                "-err_detect",
                "explode",
                "-i",
                &path(file)?,
                "-f",
                "null",
                "-",
            ],
        )?;
        if said.is_empty() {
            Ok(())
        } else {
            Err(MediaError::new(
                MediaCode::Decoder,
                format!("{}: {}", file.display(), said.trim()),
            ))
        }
    }

    /// What ffprobe reads of the first video stream (every frame counted) and of its first
    /// frame.
    ///
    /// # Errors
    ///
    /// [`MediaCode::Decoder`]: ffprobe failed.
    pub fn probe(&self, file: &Path) -> Result<Probe, MediaError> {
        let file = path(file)?;
        let (stream, _) = run(
            &self.ffprobe(),
            &[
                "-v",
                "error",
                "-count_frames",
                "-select_streams",
                "v:0",
                "-show_entries",
                "stream=codec_name,profile,pix_fmt,width,height,r_frame_rate,time_base,\
                 nb_read_frames,color_range,color_space,color_transfer,color_primaries,\
                 chroma_location,field_order",
                "-of",
                "default=noprint_wrappers=1",
                &file,
            ],
        )?;
        let (first, _) = run(
            &self.ffprobe(),
            &[
                "-v",
                "error",
                "-select_streams",
                "v:0",
                "-read_intervals",
                "%+#1",
                "-show_entries",
                "frame=color_range,color_space,color_transfer,color_primaries",
                "-of",
                "default=noprint_wrappers=1",
                &file,
            ],
        )?;
        let (times, _) = run(
            &self.ffprobe(),
            &[
                "-v",
                "error",
                "-select_streams",
                "v:0",
                "-show_entries",
                "frame=best_effort_timestamp",
                "-of",
                "csv=p=0",
                &file,
            ],
        )?;
        let timestamps = times
            .lines()
            .map(|l| {
                l.trim().trim_end_matches(',').parse::<i64>().map_err(|_| {
                    MediaError::new(MediaCode::Decoder, format!("ffprobe timestamp {l:?}"))
                })
            })
            .collect::<Result<_, _>>()?;
        Ok(Probe {
            stream: pairs(&stream),
            first_frame: pairs(&first),
            timestamps,
        })
    }

    /// Decodes `file` frame by frame into `layout`, the stream's own samples, so no conversion
    /// stands between the decoder and the caller.
    ///
    /// # Errors
    ///
    /// [`MediaCode::Decoder`]: FFmpeg would not start.
    pub fn decoder(&self, file: &Path, layout: Layout) -> Result<Decoder, MediaError> {
        let mut child = Command::new(&self.program)
            .args([
                "-hide_banner",
                "-nostdin",
                "-v",
                "error",
                "-i",
                &path(file)?,
                "-f",
                "rawvideo",
                "-pix_fmt",
                layout.pix_fmt(),
                "-",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| MediaError::new(MediaCode::Decoder, format!("{}: {e}", self.version)))?;
        let stdout = child.stdout.take();
        let stderr = child.stderr.take().map(|mut pipe| {
            std::thread::spawn(move || {
                let mut text = String::new();
                let _ = pipe.read_to_string(&mut text);
                text
            })
        });
        Ok(Decoder {
            child,
            stdout,
            stderr,
            layout,
            size: None,
        })
    }
}

/// What ffprobe read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Probe {
    /// The stream's entries: `codec_name`, `nb_read_frames`, `color_transfer`…
    pub stream: BTreeMap<String, String>,
    /// The first frame's color entries.
    pub first_frame: BTreeMap<String, String>,
    /// Every frame's presentation time, in the stream's `time_base`, in output order.
    pub timestamps: Vec<i64>,
}

impl Probe {
    /// A stream entry, or the empty string.
    #[must_use]
    pub fn get(&self, key: &str) -> &str {
        self.stream.get(key).map_or("", String::as_str)
    }
}

/// FFmpeg decoding one file to raw planes.
#[derive(Debug)]
pub struct Decoder {
    child: Child,
    stdout: Option<ChildStdout>,
    stderr: Option<JoinHandle<String>>,
    layout: Layout,
    size: Option<(u32, u32)>,
}

impl Decoder {
    /// Sets the frame size; the raw stream does not carry it.
    #[must_use]
    pub fn sized(mut self, width: u32, height: u32) -> Decoder {
        self.size = Some((width, height));
        self
    }

    /// The next frame, or `None` after the last.
    ///
    /// # Errors
    ///
    /// [`MediaCode::Size`]: no size was set. [`MediaCode::Decoder`]: FFmpeg failed, or the
    /// stream ended inside a frame.
    pub fn next_frame(&mut self) -> Result<Option<Planes>, MediaError> {
        let (width, height) = self
            .size
            .ok_or_else(|| MediaError::new(MediaCode::Size, "the decoder needs the frame size"))?;
        let (cw, ch) = self.layout.chroma_size(width, height);
        let (luma, chroma) = (width as usize * height as usize, cw as usize * ch as usize);
        let bytes = if self.layout.bits() > 8 { 2 } else { 1 };
        let mut raw = vec![0u8; (luma + 2 * chroma) * bytes];
        let Some(stdout) = self.stdout.as_mut() else {
            return Ok(None);
        };
        let mut filled = 0;
        while filled < raw.len() {
            match stdout.read(&mut raw[filled..]) {
                Ok(0) => break,
                Ok(n) => filled += n,
                Err(e) => return Err(MediaError::new(MediaCode::Decoder, e.to_string())),
            }
        }
        if filled == 0 {
            self.stdout = None;
            self.wait()?;
            return Ok(None);
        }
        if filled < raw.len() {
            return Err(MediaError::new(
                MediaCode::Decoder,
                format!("the stream ended {filled} bytes into a frame"),
            ));
        }
        let samples: Vec<u16> = if bytes == 2 {
            raw.as_chunks::<2>()
                .0
                .iter()
                .map(|&b| u16::from_le_bytes(b))
                .collect()
        } else {
            raw.iter().map(|&b| u16::from(b)).collect()
        };
        let (y, rest) = samples.split_at(luma);
        let (cb, cr) = rest.split_at(chroma);
        Ok(Some(Planes {
            layout: self.layout,
            width,
            height,
            y: y.to_vec(),
            cb: cb.to_vec(),
            cr: cr.to_vec(),
        }))
    }

    fn wait(&mut self) -> Result<(), MediaError> {
        let status = self
            .child
            .wait()
            .map_err(|e| MediaError::new(MediaCode::Decoder, e.to_string()))?;
        let said = self
            .stderr
            .take()
            .and_then(|h| h.join().ok())
            .unwrap_or_default();
        if status.success() && said.is_empty() {
            Ok(())
        } else {
            Err(MediaError::new(
                MediaCode::Decoder,
                format!("ffmpeg {status}: {}", said.trim()),
            ))
        }
    }
}

impl Drop for Decoder {
    fn drop(&mut self) {
        if self.stdout.take().is_some() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

fn path(file: &Path) -> Result<String, MediaError> {
    file.to_str()
        .map(str::to_owned)
        .ok_or_else(|| MediaError::new(MediaCode::Io, format!("{}: not UTF-8", file.display())))
}

/// Runs `program`; its standard output and standard error.
fn run(program: &Path, args: &[&str]) -> Result<(String, String), MediaError> {
    let out = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| MediaError::new(MediaCode::Decoder, format!("{}: {e}", program.display())))?;
    let said = String::from_utf8_lossy(&out.stderr).into_owned();
    if !out.status.success() {
        return Err(MediaError::new(
            MediaCode::Decoder,
            format!("{} {}: {}", program.display(), out.status, said.trim()),
        ));
    }
    Ok((String::from_utf8_lossy(&out.stdout).into_owned(), said))
}

fn pairs(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|l| l.split_once('='))
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .collect()
}
