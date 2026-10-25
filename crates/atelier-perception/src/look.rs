//! Look metrics (A3.2, ADR 0083): P6's measurements of the references (ADR 0048,
//! `references/_tools/measure_look.py`), ported to a picture of ours so the two read in the
//! same units: clipped highlights (light ramps), flat and plastic light (gradients without
//! grain, and the grain's σ), and depth separation (blurred edges).
//!
//! A picture is coded R'G'B' (a render's 16-bit codes, or a decoded video's samples); light is
//! the BT.1886 EOTF of it (γ 2.4, Lw 1, Lb 0) and luma the limited-range BT.709 8-bit code,
//! as P6 reads them (ADR 0048 §1). Where P6 picks at most 12 patches a frame, balanced by level,
//! for a film's statistics, this reads every patch of the picture: the per-patch measure is
//! P6's, the count is the picture's.
//!
//! The reference values the metrics are read against (ADR 0049): no light ramp reaches clipping
//! in 0001 (19 ramps) or 0006 (195); 0007's live window light does (22, shoulder ratio median
//! 1.19), the counter-example. Delivered grain σ 0.49–1.17 codes, source 0.70–3.8. Blurred
//! edges (10–90 % width 4–16 px) 13.4 % in 0001, 9.8 % in 0007, 13.6 % in 0006.

use atelier_doc::Rational;

use crate::agent::{Critique, Evidence, Level, Measure, MeasureUnit, Suggestion, description, id};

/// BT.709's luma weights.
const KR: f64 = 0.2126;
const KB: f64 = 0.0722;
const KG: f64 = 1.0 - KR - KB;

/// P6's overview height: one overview pixel is 1/270 of the picture's height.
pub const OVERVIEW_H: u32 = 270;
/// A grain patch's side in native pixels.
pub const PATCH: usize = 64;
/// `R'G'B'` at or above this is clipped: half a code below full scale.
pub const CLIP: f64 = 0.998;
/// The light levels a ramp is read at: it rises from below the first to above the third; its
/// shoulder ratio is the slope from the third to the fourth over the slope from the first to
/// the second.
pub const RAMP_LEVELS: [f64; 4] = [0.35, 0.6, 0.85, 0.97];
/// The steepest rise per overview pixel that is still light, not an edge.
pub const RAMP_MAX_STEP: f64 = 0.05;
/// ADR 0049: a ramp that reaches clipping with a shoulder ratio at least this is a clipped
/// highlight (a filmic roll-off is under 1).
pub const CLIPPED_SHOULDER: f64 = 0.9;
/// A patch whose residual σ is under this many luma codes is clean: no texture.
pub const CLEAN_SIGMA: f64 = 0.15;
/// A patch whose fitted surface spans at least this many codes is a gradient.
pub const GRADED_RANGE: f64 = 2.0;
/// Luma codes at or above this are near legal white: texture there is not counted as grain.
pub const NEAR_WHITE: f64 = 230.0;
/// An overview luma step of at least this many codes is a strong edge.
pub const EDGE_NEAR: f64 = 16.0;
/// An edge profile's least height, codes.
pub const EDGE_AMP: f64 = 24.0;
/// An edge profile's half window, 1080p pixels.
pub const EDGE_HALF: f64 = 24.0;
/// An edge whose 10–90 % width is at least this many 1080p pixels is blurred (P6's class
/// `blurred_4_16` and wider).
pub const BLURRED_PX: f64 = 4.0;
/// `GRS-03`: gradients without grain over more than this share of the frame warn, thousandths.
pub const PLASTIC_PERMILLE: i64 = 300;
/// ADR 0049's source range of grain σ, luma codes: below it the light reads plastic.
pub const GRAIN_SOURCE: (f64, f64) = (0.70, 3.8);

/// A picture: coded R'G'B' per pixel, rows top to bottom, and its luma.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    /// Width in pixels.
    pub width: usize,
    /// Height in pixels.
    pub height: usize,
    /// Coded R'G'B', unclamped.
    pub rgb: Vec<[f64; 3]>,
    /// Limited-range 8-bit luma code: `16 + 219 · Y'`.
    pub luma: Vec<f64>,
}

impl Picture {
    /// A picture of coded R'G'B'; its luma by BT.709's weights.
    #[must_use]
    pub fn from_rgb(width: usize, height: usize, rgb: Vec<[f64; 3]>) -> Picture {
        let luma = rgb
            .iter()
            .map(|c| 16.0 + 219.0 * (KR * c[0] + KG * c[1] + KB * c[2]))
            .collect();
        Picture {
            width,
            height,
            rgb,
            luma,
        }
    }

    /// A render's frame: interleaved 16-bit sRGB codes (`atelier_render::Frame::rgb16`).
    #[must_use]
    pub fn from_rgb16(width: usize, height: usize, rgb16: &[u16]) -> Picture {
        let rgb = rgb16
            .as_chunks::<3>()
            .0
            .iter()
            .map(|p| p.map(|v| f64::from(v) / 65535.0))
            .collect();
        Picture::from_rgb(width, height, rgb)
    }
}

/// The BT.1886 EOTF, Lw 1, Lb 0.
fn eotf(v: f64) -> f64 {
    if v <= 0.0 {
        0.0
    } else if v >= 1.0 {
        1.0
    } else {
        v.powf(2.4)
    }
}

/// One light ramp along a line of the overview.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ramp {
    /// It reaches `R'G'B'` [`CLIP`].
    pub clip: bool,
    /// Its peak, linear.
    pub peak: f64,
    /// The slope from 0.85 to 0.97 over the slope from 0.35 to 0.60; `None` if it stops under
    /// 0.97.
    pub shoulder: Option<f64>,
    /// From 0.35 to the top level it reaches, overview pixels.
    pub span: f64,
}

/// How a patch's residual reads (P6's classes).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatchClass {
    /// No texture left after the fit.
    Clean,
    /// Texture wider than 4 px, or steps: quantization, hairlines, soft detail.
    Structured,
    /// Fine texture within 5 codes of legal white.
    NearWhite,
    /// Fine texture within one patch of a strong edge.
    NearEdge,
    /// Fine texture that decorrelates within 4 px, away from both: grain.
    Grain,
}

/// One analysed patch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Patch {
    /// Its top-left corner, native pixels.
    pub at: (usize, usize),
    /// Its mean luma code.
    pub mean: f64,
    /// The residual's σ after a quadratic surface, luma codes.
    pub sigma: f64,
    /// Its overview surface spans at least [`GRADED_RANGE`] codes.
    pub graded: bool,
    /// How its residual reads.
    pub class: PatchClass,
}

/// The picture's look.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    /// The picture's size.
    pub size: (usize, usize),
    /// Every light ramp of the overview, along every second row and column, both ways.
    pub ramps: Vec<Ramp>,
    /// Every patch the overview's quadratic fit explains.
    pub patches: Vec<Patch>,
    /// Every clean step edge along every 8th row and column (1080p scale): 10–90 % and
    /// 25–75 % widths, 1080p pixels.
    pub edges: Vec<(f64, f64)>,
}

impl Look {
    /// ADR 0049's clipped highlights: ramps that reach clipping with a shoulder ratio of at
    /// least [`CLIPPED_SHOULDER`].
    #[must_use]
    pub fn clipped(&self) -> usize {
        self.ramps
            .iter()
            .filter(|r| r.clip && r.shoulder.is_some_and(|s| s >= CLIPPED_SHOULDER))
            .count()
    }

    /// The share of the picture that is a gradient without grain (`GRS-03`).
    #[must_use]
    pub fn plastic(&self) -> f64 {
        let plain = self
            .patches
            .iter()
            .filter(|p| p.graded && p.class == PatchClass::Clean)
            .count();
        #[expect(clippy::cast_precision_loss, reason = "pixel counts far below 2^53")]
        let share = (plain * PATCH * PATCH) as f64 / (self.size.0 * self.size.1).max(1) as f64;
        share
    }

    /// The median grain σ of the graded grain patches, luma codes.
    #[must_use]
    pub fn grain(&self) -> Option<f64> {
        let mut s: Vec<f64> = self
            .patches
            .iter()
            .filter(|p| p.graded && p.class == PatchClass::Grain)
            .map(|p| p.sigma)
            .collect();
        median(&mut s)
    }

    /// The share of edges that are blurred: depth separation, if the picture has edges.
    #[must_use]
    pub fn blurred(&self) -> Option<f64> {
        if self.edges.is_empty() {
            return None;
        }
        let n = self.edges.iter().filter(|(w, _)| *w >= BLURRED_PX).count();
        #[expect(clippy::cast_precision_loss, reason = "edge counts far below 2^53")]
        let share = n as f64 / self.edges.len() as f64;
        Some(share)
    }
}

fn median(v: &mut [f64]) -> Option<f64> {
    if v.is_empty() {
        return None;
    }
    v.sort_by(f64::total_cmp);
    let n = v.len();
    // P6's quantile: linear interpolation between order statistics.
    #[expect(clippy::cast_precision_loss, reason = "short lists")]
    let at = 0.5 * (n - 1) as f64;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "an index"
    )]
    let lo = at.floor() as usize;
    let hi = (lo + 1).min(n - 1);
    #[expect(clippy::cast_precision_loss, reason = "an index")]
    let f = at - lo as f64;
    Some(v[lo] + (v[hi] - v[lo]) * f)
}

/// P6's measurements of one picture.
#[must_use]
pub fn measure(p: &Picture) -> Look {
    let (w, h) = (p.width, p.height);
    #[expect(clippy::cast_precision_loss, reason = "picture sides")]
    let (wf, hf) = (w as f64, h as f64);
    let ov_h = OVERVIEW_H as usize;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a positive overview width"
    )]
    let ov_w = ((f64::from(OVERVIEW_H) * wf / hf / 2.0).round() as usize * 2).max(2);
    let ov_rgb: [Vec<f64>; 3] = [0, 1, 2].map(|c| {
        let plane: Vec<f64> = p.rgb.iter().map(|px| px[c]).collect();
        area(&plane, (w, h), (ov_w, ov_h))
    });
    let ov_luma = area(&p.luma, (w, h), (ov_w, ov_h));
    // Highlights: the largest channel, smoothed by a 5 × 5 box.
    let vprime: Vec<f64> = (0..ov_w * ov_h)
        .map(|i| ov_rgb[0][i].max(ov_rgb[1][i]).max(ov_rgb[2][i]).min(1.0))
        .collect();
    let smooth = box_blur(&vprime, ov_w, ov_h, 2);
    let mut ramps = Vec::new();
    for j in (0..ov_h).step_by(2) {
        let line: Vec<f64> = smooth[j * ov_w..(j + 1) * ov_w].to_vec();
        ramps.extend(highlight_ramps(&line));
        ramps.extend(highlight_ramps(
            &line.iter().rev().copied().collect::<Vec<_>>(),
        ));
    }
    for i in (0..ov_w).step_by(2) {
        let line: Vec<f64> = (0..ov_h).map(|j| smooth[j * ov_w + i]).collect();
        ramps.extend(highlight_ramps(&line));
        ramps.extend(highlight_ramps(
            &line.iter().rev().copied().collect::<Vec<_>>(),
        ));
    }
    let patches = patches(p, &ov_luma, ov_w);
    // Edges along every 8th line at 1080p scale.
    let scale = hf / 1080.0;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a small positive step"
    )]
    let step = ((8.0 * scale).round() as usize).max(1);
    let mut edges = Vec::new();
    for y in (step / 2..h).step_by(step) {
        edges.extend(edge_widths(&p.luma[y * w..(y + 1) * w], scale));
    }
    for x in (step / 2..w).step_by(step) {
        let line: Vec<f64> = (0..h).map(|y| p.luma[y * w + x]).collect();
        edges.extend(edge_widths(&line, scale));
    }
    Look {
        size: (w, h),
        ramps,
        patches,
        edges,
    }
}

/// Area resampling (each output pixel the exact coverage-weighted mean of the input), as
/// FFmpeg's `area` scaler makes P6's overview; separable.
fn area(src: &[f64], (width, height): (usize, usize), (ow, oh): (usize, usize)) -> Vec<f64> {
    let resample = |line: &[f64], out: usize| -> Vec<f64> {
        #[expect(clippy::cast_precision_loss, reason = "picture sides")]
        let ratio = line.len() as f64 / out as f64;
        (0..out)
            .map(|o| {
                #[expect(clippy::cast_precision_loss, reason = "picture sides")]
                let (a, b) = (o as f64 * ratio, (o + 1) as f64 * ratio);
                let mut sum = 0.0;
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "an index"
                )]
                let (first, last) = (a.floor() as usize, (b.ceil() as usize).min(line.len()));
                for (i, v) in line.iter().enumerate().take(last).skip(first) {
                    #[expect(clippy::cast_precision_loss, reason = "an index")]
                    let cover = (b.min(i as f64 + 1.0) - a.max(i as f64)).max(0.0);
                    sum += v * cover;
                }
                sum / ratio
            })
            .collect()
    };
    let rows: Vec<f64> = (0..height)
        .flat_map(|j| resample(&src[j * width..(j + 1) * width], ow))
        .collect();
    let mut out = vec![0.0; ow * oh];
    for i in 0..ow {
        let col: Vec<f64> = (0..height).map(|j| rows[j * ow + i]).collect();
        for (j, v) in resample(&col, oh).into_iter().enumerate() {
            out[j * ow + i] = v;
        }
    }
    out
}

/// Separable box mean of radius `r`, edges clamped.
fn box_blur(vals: &[f64], width: usize, height: usize, radius: usize) -> Vec<f64> {
    let blur = |line: &[f64]| -> Vec<f64> {
        let n = line.len();
        let at = |i: isize| {
            line[i
                .clamp(0, isize::try_from(n).unwrap_or(isize::MAX) - 1)
                .unsigned_abs()]
        };
        #[expect(clippy::cast_precision_loss, reason = "a small radius")]
        let k = (2 * radius + 1) as f64;
        (0..n)
            .map(|i| {
                let i = isize::try_from(i).unwrap_or(0);
                let radius = isize::try_from(radius).unwrap_or(0);
                (-radius..=radius).map(|d| at(i + d)).sum::<f64>() / k
            })
            .collect()
    };
    let rows: Vec<f64> = (0..height)
        .flat_map(|j| blur(&vals[j * width..(j + 1) * width]))
        .collect();
    let mut out = vec![0.0; width * height];
    for i in 0..width {
        let col: Vec<f64> = (0..height).map(|j| rows[j * width + i]).collect();
        for (j, v) in blur(&col).into_iter().enumerate() {
            out[j * width + i] = v;
        }
    }
    out
}

/// P6's smooth rises from below 0.35 to above 0.85 linear along one overview line.
#[must_use]
pub fn highlight_ramps(line: &[f64]) -> Vec<Ramp> {
    let lin: Vec<f64> = line.iter().map(|&v| eotf(v)).collect();
    let len = lin.len();
    let mut out = Vec::new();
    let mut i = 0;
    while i + 1 < len {
        let (mut j, mut top) = (i, lin[i]);
        while j + 1 < len && lin[j + 1] >= top - 0.002 {
            j += 1;
            top = top.max(lin[j]);
        }
        if lin[i] <= RAMP_LEVELS[0] && top >= RAMP_LEVELS[2] {
            let cross = |t: f64| {
                (i + 1..=j)
                    .find(|&k| lin[k - 1] < t && t <= lin[k])
                    .map(|k| {
                        #[expect(clippy::cast_precision_loss, reason = "an index")]
                        let at = (k - 1) as f64 + (t - lin[k - 1]) / (lin[k] - lin[k - 1]);
                        at
                    })
            };
            let crossings: Vec<Option<f64>> = RAMP_LEVELS.iter().map(|&t| cross(t)).collect();
            let hi = crossings[3].or(crossings[2]);
            let steep = (i..j).map(|k| lin[k + 1] - lin[k]).fold(f64::MIN, f64::max);
            if let (Some(c0), Some(hi)) = (crossings[0], hi)
                && hi - c0 >= 8.0
                && steep <= RAMP_MAX_STEP
            {
                let clip = line[i..=j].iter().fold(f64::MIN, |a, &b| a.max(b)) >= CLIP;
                let shoulder = match (crossings[0], crossings[1], crossings[2], crossings[3]) {
                    (Some(l35), Some(l60), Some(l85), Some(l97)) if l97 > l85 && l60 > l35 => {
                        Some(((0.97 - 0.85) / (l97 - l85)) / ((0.6 - 0.35) / (l60 - l35)))
                    }
                    _ => None,
                };
                out.push(Ramp {
                    clip,
                    peak: top,
                    shoulder,
                    span: hi - c0,
                });
            }
        }
        i = j.max(i + 1);
    }
    out
}

/// P6's orthogonal quadratic basis on an `n × n` grid: 1, u, v, u² − c, v² − c, uv.
struct Basis {
    n: usize,
    cols: Vec<Vec<f64>>,
    norms: Vec<f64>,
}

impl Basis {
    fn new(n: usize) -> Basis {
        #[expect(clippy::cast_precision_loss, reason = "a small grid")]
        let h = (n as f64 - 1.0) / 2.0;
        #[expect(clippy::cast_precision_loss, reason = "a small grid")]
        let us: Vec<f64> = (0..n).map(|i| i as f64 - h).collect();
        #[expect(clippy::cast_precision_loss, reason = "a small grid")]
        let c = us.iter().map(|u| u * u).sum::<f64>() / n as f64;
        let grid = |f: &dyn Fn(f64, f64) -> f64| -> Vec<f64> {
            us.iter()
                .flat_map(|&v| us.iter().map(move |&u| (u, v)))
                .map(|(u, v)| f(u, v))
                .collect()
        };
        let cols = vec![
            grid(&|_, _| 1.0),
            grid(&|u, _| u),
            grid(&|_, v| v),
            grid(&|u, _| u * u - c),
            grid(&|_, v| v * v - c),
            grid(&|u, v| u * v),
        ];
        let norms = cols
            .iter()
            .map(|col| col.iter().map(|x| x * x).sum())
            .collect();
        Basis { n, cols, norms }
    }

    /// Coefficients, trend and residual of the fit.
    fn fit(&self, vals: &[f64]) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
        let coefs: Vec<f64> = self
            .cols
            .iter()
            .zip(&self.norms)
            .map(|(col, nrm)| col.iter().zip(vals).map(|(a, b)| a * b).sum::<f64>() / nrm)
            .collect();
        let mut trend = vec![0.0; vals.len()];
        for (co, col) in coefs.iter().zip(&self.cols) {
            for (t, x) in trend.iter_mut().zip(col) {
                *t += co * x;
            }
        }
        let resid = vals.iter().zip(&trend).map(|(v, t)| v - t).collect();
        (coefs, trend, resid)
    }
}

fn block(plane: &[f64], stride: usize, (x0, y0): (usize, usize), n: usize) -> Vec<f64> {
    (0..n)
        .flat_map(|j| {
            plane[(y0 + j) * stride + x0..(y0 + j) * stride + x0 + n]
                .iter()
                .copied()
        })
        .collect()
}

/// Every patch the overview's fit explains, analysed at full resolution (P6's
/// `select_patches` without the 12-a-frame cap, then `full_res_patches`).
fn patches(p: &Picture, ov_luma: &[f64], ov_w: usize) -> Vec<Patch> {
    let (w, h) = (p.width, p.height);
    let ov_h = OVERVIEW_H as usize;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "a small positive block side"
    )]
    let ovb = ((PATCH as f64 * f64::from(OVERVIEW_H) / h as f64).round() as usize).max(2);
    let (ov_basis, basis) = (Basis::new(ovb), Basis::new(PATCH));
    let strong: Vec<bool> = (0..ov_luma.len())
        .map(|i| {
            let right = i + 1 < ov_luma.len() && (ov_luma[i + 1] - ov_luma[i]).abs() >= EDGE_NEAR;
            let down =
                i + ov_w < ov_luma.len() && (ov_luma[i + ov_w] - ov_luma[i]).abs() >= EDGE_NEAR;
            right || down
        })
        .collect();
    let mut out = Vec::new();
    for py in (0..=h.saturating_sub(PATCH)).step_by(PATCH) {
        for px in (0..=w.saturating_sub(PATCH)).step_by(PATCH) {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                clippy::cast_precision_loss,
                reason = "overview coordinates"
            )]
            let (ox, oy) = (
                (px as f64 * f64::from(OVERVIEW_H) / h as f64).round() as usize,
                (py as f64 * f64::from(OVERVIEW_H) / h as f64).round() as usize,
            );
            if ox + ovb > ov_w || oy + ovb > ov_h {
                continue;
            }
            let (_, trend, resid) = ov_basis.fit(&block(ov_luma, ov_w, (ox, oy), ovb));
            #[expect(clippy::cast_precision_loss, reason = "a small block")]
            let rms = (resid.iter().map(|r| r * r).sum::<f64>() / resid.len() as f64).sqrt();
            if rms > 0.75 || resid.iter().any(|r| r.abs() > 3.0) {
                continue;
            }
            let range = trend.iter().fold(f64::MIN, |a, &b| a.max(b))
                - trend.iter().fold(f64::MAX, |a, &b| a.min(b));
            let (x0, x1) = (ox.saturating_sub(ovb), (ox + 2 * ovb).min(ov_w));
            let near = (oy.saturating_sub(ovb)..(oy + 2 * ovb).min(ov_h))
                .any(|r| strong[r * ov_w + x0..r * ov_w + x1].iter().any(|&s| s));
            if let Some(patch) = analyse(
                &block(&p.luma, w, (px, py), PATCH),
                &basis,
                (px, py),
                range >= GRADED_RANGE,
                near,
            ) {
                out.push(patch);
            }
        }
    }
    out
}

/// One patch at full resolution: P6's `analyse_patch`, its structure rejection and `classify`.
fn analyse(
    vals: &[f64],
    basis: &Basis,
    at: (usize, usize),
    graded: bool,
    near: bool,
) -> Option<Patch> {
    let n = basis.n;
    let (coefs, _, resid) = basis.fit(vals);
    #[expect(clippy::cast_precision_loss, reason = "a patch's pixel count")]
    let dof = (n * n - coefs.len()) as f64;
    let var = resid.iter().map(|r| r * r).sum::<f64>() / dof;
    let sigma = var.sqrt();
    // The residual's 8 × 8 block means: content the fit left.
    let means: Vec<f64> = (0..n)
        .step_by(8)
        .flat_map(|by| (0..n).step_by(8).map(move |bx| (by, bx)))
        .map(|(by, bx)| {
            (0..8)
                .map(|j| {
                    resid[(by + j) * n + bx..(by + j) * n + bx + 8]
                        .iter()
                        .sum::<f64>()
                })
                .sum::<f64>()
                / 64.0
        })
        .collect();
    #[expect(clippy::cast_precision_loss, reason = "a short list")]
    let m = means.iter().sum::<f64>() / means.len() as f64;
    #[expect(clippy::cast_precision_loss, reason = "a short list")]
    let structure =
        (means.iter().map(|x| (x - m).powi(2)).sum::<f64>() / means.len() as f64).sqrt();
    if structure > 0.5 + 0.4 * sigma {
        return None;
    }
    let class = if sigma < CLEAN_SIGMA {
        PatchClass::Clean
    } else {
        // The autocorrelation at 4 px, along rows and down columns.
        let lag = 4;
        let rows: f64 = (0..n)
            .map(|j| {
                (0..n - lag)
                    .map(|i| resid[j * n + i] * resid[j * n + i + lag])
                    .sum::<f64>()
            })
            .sum();
        let cols: f64 = (0..n * (n - lag))
            .map(|i| resid[i] * resid[i + lag * n])
            .sum();
        #[expect(clippy::cast_precision_loss, reason = "a patch's pixel count")]
        let norm = (n * (n - lag)) as f64 * var;
        if (rows / norm).max(cols / norm) >= 0.5 {
            PatchClass::Structured
        } else if coefs[0] >= NEAR_WHITE {
            PatchClass::NearWhite
        } else if near {
            PatchClass::NearEdge
        } else {
            PatchClass::Grain
        }
    };
    Some(Patch {
        at,
        mean: coefs[0],
        sigma,
        graded,
        class,
    })
}

/// P6's 10–90 % and 25–75 % widths of clean step edges along a line of luma codes, in 1080p
/// pixels.
#[must_use]
pub fn edge_widths(line: &[f64], scale: f64) -> Vec<(f64, f64)> {
    let lin = |y: f64| eotf((y - 16.0) / 219.0);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a small positive half window"
    )]
    let half = (EDGE_HALF * scale).round() as usize;
    let len = line.len();
    if len < 2 * half + 6 {
        return Vec::new();
    }
    let diffs: Vec<f64> = (0..len - 4).map(|i| line[i + 4] - line[i]).collect();
    let mut out = Vec::new();
    let mut pos = half;
    while pos + half + 1 < len {
        let i = pos - 2;
        let local = (i.saturating_sub(3)..(i + 4).min(diffs.len()))
            .all(|j| diffs[i].abs() >= diffs[j].abs());
        if diffs[i].abs() >= EDGE_AMP && local {
            let prof = &line[pos - half..=pos + half];
            let (left, right) = (&prof[..4], &prof[prof.len() - 4..]);
            let spread = |s: &[f64]| {
                s.iter().fold(f64::MIN, |a, &b| a.max(b))
                    - s.iter().fold(f64::MAX, |a, &b| a.min(b))
            };
            if spread(left) <= 4.0 && spread(right) <= 4.0 {
                let (lo, hi) = (
                    left.iter().sum::<f64>() / 4.0,
                    right.iter().sum::<f64>() / 4.0,
                );
                let amp = hi - lo;
                let tol = 0.1 * amp.abs() + 4.0;
                let (pmin, pmax) = (
                    prof.iter().fold(f64::MAX, |a, &b| a.min(b)),
                    prof.iter().fold(f64::MIN, |a, &b| a.max(b)),
                );
                if amp.abs() >= EDGE_AMP && pmin >= lo.min(hi) - tol && pmax <= lo.max(hi) + tol {
                    let light: Vec<f64> = prof.iter().map(|&v| lin(v)).collect();
                    let (a, b) = (
                        light[..4].iter().sum::<f64>() / 4.0,
                        light[light.len() - 4..].iter().sum::<f64>() / 4.0,
                    );
                    if (b - a).abs() > 1e-4 {
                        let norm: Vec<f64> = light.iter().map(|v| (v - a) / (b - a)).collect();
                        let cross = |t: f64| {
                            (1..norm.len())
                                .find(|&k| norm[k - 1] < t && t <= norm[k])
                                .map(|k| {
                                    #[expect(clippy::cast_precision_loss, reason = "an index")]
                                    let at = (k - 1) as f64
                                        + (t - norm[k - 1]) / (norm[k] - norm[k - 1]);
                                    at
                                })
                        };
                        if let (Some(a10), Some(a25), Some(a75), Some(a90)) =
                            (cross(0.1), cross(0.25), cross(0.75), cross(0.9))
                            && a75 > a25
                        {
                            out.push(((a90 - a10) / scale, (a75 - a25) / scale));
                        }
                    }
                }
                pos += half;
                continue;
            }
        }
        pos += 1;
    }
    out
}

/// The look's critiques over a window of the film: clipped highlights and plastic gradients
/// warn; the grain's σ and the depth separation are reported against the references.
#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "four metrics, one critique each; apart they would repeat the builder"
)]
pub fn critiques(look: &Look, window: (Rational, Rational)) -> Vec<Critique> {
    let mut out = Vec::new();
    let critique = |rule: &str,
                    level,
                    evidence,
                    what: &str,
                    value: Rational,
                    unit,
                    expected: Option<Measure>,
                    text: String| Critique {
        rule: rule.to_owned(),
        level,
        evidence,
        start_ms: window.0,
        end_ms: window.1,
        elements: Vec::new(),
        measured: Measure {
            what: id(what),
            value,
            unit,
        },
        expected,
        suggestion: Suggestion {
            text: description(text),
            fix: None,
        },
    };
    let count = |n: usize| Rational {
        num: i64::try_from(n).unwrap_or(i64::MAX),
        den: 1,
    };
    #[expect(clippy::cast_possible_truncation, reason = "a share in thousandths")]
    let permille = |v: f64| Rational {
        num: (v * 1000.0).round() as i64,
        den: 1,
    };
    let clipped = look.clipped();
    if clipped > 0 {
        out.push(critique(
            "clipped_highlight",
            Level::Warning,
            Evidence::Recommendation,
            "ramps",
            count(clipped),
            MeasureUnit::Count,
            Some(Measure {
                what: id("ramps"),
                value: count(0),
                unit: MeasureUnit::Count,
            }),
            format!(
                "{clipped} light ramps run straight into clipping (shoulder ≥ {CLIPPED_SHOULDER}); \
                 the references' light never does (0001, 0006): keep the peak under 0.91 linear \
                 or roll it off"
            ),
        ));
    }
    let plastic = look.plastic();
    #[expect(clippy::cast_precision_loss, reason = "a small integer")]
    if plastic > PLASTIC_PERMILLE as f64 / 1000.0 {
        out.push(critique(
            "GRS-03",
            Level::Warning,
            Evidence::Recommendation,
            "plastic_share",
            permille(plastic),
            MeasureUnit::Permille,
            Some(Measure {
                what: id("plastic_share"),
                value: count(usize::try_from(PLASTIC_PERMILLE).unwrap_or(0)),
                unit: MeasureUnit::Permille,
            }),
            format!(
                "{:.0} % of the frame is a gradient without grain; give it grain (ADR 0049: \
                 σ {}–{} codes at the source)",
                100.0 * plastic,
                GRAIN_SOURCE.0,
                GRAIN_SOURCE.1
            ),
        ));
    }
    if let Some(sigma) = look.grain() {
        let inside = (GRAIN_SOURCE.0..=GRAIN_SOURCE.1).contains(&sigma);
        out.push(critique(
            "grain_sigma",
            Level::Info,
            Evidence::Recommendation,
            "sigma",
            permille(sigma),
            MeasureUnit::Permille,
            None,
            format!(
                "grain σ {sigma:.2} luma codes on its gradients, {} ADR 0049's source range \
                 {}–{}",
                if inside { "inside" } else { "outside" },
                GRAIN_SOURCE.0,
                GRAIN_SOURCE.1
            ),
        ));
    }
    if let Some(blurred) = look.blurred() {
        out.push(critique(
            "depth_separation",
            Level::Info,
            Evidence::Recommendation,
            "blurred_share",
            permille(blurred),
            MeasureUnit::Permille,
            None,
            format!(
                "{:.1} % of {} edges are blurred (10–90 % ≥ {BLURRED_PX} px); the references: \
                 0001 13.4 %, 0007 9.8 %, 0006 13.6 %",
                100.0 * blurred,
                look.edges.len()
            ),
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_quadratic_basis_fits_a_quadratic_exactly() {
        let b = Basis::new(16);
        let vals: Vec<f64> = (0..16)
            .flat_map(|j| (0..16).map(move |i| (i, j)))
            .map(|(i, j)| {
                let (u, v) = (f64::from(i), f64::from(j));
                3.0 + 0.5 * u - 0.25 * v + 0.01 * u * u + 0.02 * u * v
            })
            .collect();
        let (_, _, resid) = b.fit(&vals);
        assert!(resid.iter().all(|r| r.abs() < 1e-9));
    }

    #[test]
    fn area_resampling_is_a_box_mean() {
        // 4 → 2: pairs; 3 → 2: thirds split.
        assert_eq!(area(&[1.0, 3.0, 5.0, 7.0], (4, 1), (2, 1)), vec![2.0, 6.0]);
        let thirds = area(&[0.0, 3.0, 6.0], (3, 1), (2, 1));
        assert!(
            (thirds[0] - 1.0).abs() < 1e-12 && (thirds[1] - 5.0).abs() < 1e-12,
            "{thirds:?}"
        );
    }
}
