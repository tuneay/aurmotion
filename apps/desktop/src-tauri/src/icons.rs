//! The icons the surface draws (ADR 0042, ADR 0043): `packages/ui/icons.json`, the panels' own
//! file, read as it is. Each icon is SVG path data on the 16 px grid, stroked `size.icon-stroke`
//! wide with round caps and joins, filled too when it says so. This module reads the path data
//! into absolute moves, lines and cubics (arcs become cubics, SVG's endpoint arc as the
//! specification converts it); the platform strokes and fills them (`glyph`, macOS).

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;

/// The file, compiled in: the same bytes the panels' `Icon` reads.
const ICONS_JSON: &str = include_str!("../../../../packages/ui/icons.json");

/// One element of a path, absolute, on the 16 px grid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seg {
    /// Starts a subpath.
    Move([f64; 2]),
    /// A straight line.
    Line([f64; 2]),
    /// A cubic: two controls and the end.
    Cubic([f64; 2], [f64; 2], [f64; 2]),
    /// Closes the subpath.
    Close,
}

/// An icon: its paths and how they are painted.
#[derive(Clone, Debug, PartialEq)]
pub struct Icon {
    /// Every path, in the file's order.
    pub paths: Vec<Vec<Seg>>,
    /// Filled with the stroke color as well as stroked.
    pub filled: bool,
    /// The stroke width on the 16 px grid; `size.icon-stroke` unless the icon says otherwise.
    pub stroke: f64,
}

#[derive(Deserialize)]
struct Entry {
    d: Vec<String>,
    #[serde(default)]
    filled: bool,
    stroke: Option<f64>,
}

/// Every icon by name, read once.
///
/// # Panics
///
/// Never for the file in the repository: a test reads every icon.
#[must_use]
pub fn icons() -> &'static BTreeMap<String, Icon> {
    static ICONS: OnceLock<BTreeMap<String, Icon>> = OnceLock::new();
    ICONS.get_or_init(|| read(ICONS_JSON).unwrap_or_else(|e| panic!("icons.json: {e}")))
}

/// An icon by name.
#[must_use]
pub fn icon(name: &str) -> Option<&'static Icon> {
    icons().get(name)
}

/// Reads an icon file: every entry but the `$comment`.
///
/// # Errors
///
/// The JSON does not parse, or a path uses a command this reader does not know.
pub fn read(json: &str) -> Result<BTreeMap<String, Icon>, String> {
    let raw: BTreeMap<String, serde_json::Value> =
        serde_json::from_str(json).map_err(|e| e.to_string())?;
    let mut out = BTreeMap::new();
    for (name, value) in raw {
        if name.starts_with('$') {
            continue;
        }
        let entry: Entry = serde_json::from_value(value).map_err(|e| format!("{name}: {e}"))?;
        let paths = entry
            .d
            .iter()
            .map(|d| parse(d).map_err(|e| format!("{name}: {e}")))
            .collect::<Result<Vec<_>, _>>()?;
        out.insert(
            name,
            Icon {
                paths,
                filled: entry.filled,
                stroke: entry
                    .stroke
                    .unwrap_or_else(|| f64::from(atelier_tokens::size::ICON_STROKE)),
            },
        );
    }
    Ok(out)
}

/// Reads numbers and arc flags out of SVG path data.
struct Scanner<'a> {
    s: &'a [u8],
    i: usize,
}

impl Scanner<'_> {
    fn skip(&mut self) {
        while self.i < self.s.len()
            && (self.s[self.i].is_ascii_whitespace() || self.s[self.i] == b',')
        {
            self.i += 1;
        }
    }

    /// Whether a number comes next (after separators).
    fn number_next(&mut self) -> bool {
        self.skip();
        self.s
            .get(self.i)
            .is_some_and(|c| c.is_ascii_digit() || matches!(c, b'-' | b'+' | b'.'))
    }

    fn number(&mut self) -> Result<f64, String> {
        self.skip();
        let start = self.i;
        if matches!(self.s.get(self.i), Some(b'-' | b'+')) {
            self.i += 1;
        }
        let mut dot = false;
        while let Some(&c) = self.s.get(self.i) {
            if c.is_ascii_digit() {
                self.i += 1;
            } else if c == b'.' && !dot {
                dot = true;
                self.i += 1;
            } else if matches!(c, b'e' | b'E') {
                self.i += 1;
                if matches!(self.s.get(self.i), Some(b'-' | b'+')) {
                    self.i += 1;
                }
            } else {
                break;
            }
        }
        let text = std::str::from_utf8(&self.s[start..self.i]).map_err(|e| e.to_string())?;
        text.parse::<f64>()
            .map_err(|_| format!("a number at byte {start}: `{text}`"))
    }

    /// An arc flag: one `0` or `1`, which SVG lets touch the next number.
    fn flag(&mut self) -> Result<bool, String> {
        self.skip();
        match self.s.get(self.i) {
            Some(b'0') => {
                self.i += 1;
                Ok(false)
            }
            Some(b'1') => {
                self.i += 1;
                Ok(true)
            }
            _ => Err(format!("an arc flag at byte {}", self.i)),
        }
    }
}

/// Parses SVG path data into absolute segments. Knows M, L, H, V, C, A and Z, absolute and
/// relative: every command `icons.json` uses. Anything else is refused by name.
///
/// # Errors
///
/// An unknown command, or a number or flag that does not read.
pub fn parse(d: &str) -> Result<Vec<Seg>, String> {
    let mut sc = Scanner {
        s: d.as_bytes(),
        i: 0,
    };
    let mut out = Vec::new();
    let mut at = [0.0, 0.0];
    let mut start = [0.0, 0.0];
    let mut command: Option<u8> = None;
    loop {
        sc.skip();
        let Some(&c) = sc.s.get(sc.i) else {
            break;
        };
        let cmd = if c.is_ascii_alphabetic() {
            sc.i += 1;
            c
        } else {
            // A number after a command repeats it; after a move, it is a line.
            match command {
                Some(b'M') => b'L',
                Some(b'm') => b'l',
                Some(other) => other,
                None => return Err(format!("path data must start with a command: `{d}`")),
            }
        };
        let rel = cmd.is_ascii_lowercase();
        let base = |p: [f64; 2], at: [f64; 2]| if rel { [at[0] + p[0], at[1] + p[1]] } else { p };
        match cmd.to_ascii_uppercase() {
            b'M' => {
                let p = base([sc.number()?, sc.number()?], at);
                out.push(Seg::Move(p));
                at = p;
                start = p;
            }
            b'L' => {
                let p = base([sc.number()?, sc.number()?], at);
                out.push(Seg::Line(p));
                at = p;
            }
            b'H' => {
                let x = sc.number()?;
                let p = [if rel { at[0] + x } else { x }, at[1]];
                out.push(Seg::Line(p));
                at = p;
            }
            b'V' => {
                let y = sc.number()?;
                let p = [at[0], if rel { at[1] + y } else { y }];
                out.push(Seg::Line(p));
                at = p;
            }
            b'C' => {
                let c1 = base([sc.number()?, sc.number()?], at);
                let c2 = base([sc.number()?, sc.number()?], at);
                let p = base([sc.number()?, sc.number()?], at);
                out.push(Seg::Cubic(c1, c2, p));
                at = p;
            }
            b'A' => {
                let (rx, ry, rotation) = (sc.number()?, sc.number()?, sc.number()?);
                let (large, sweep) = (sc.flag()?, sc.flag()?);
                let p = base([sc.number()?, sc.number()?], at);
                arc(&mut out, at, p, rx, ry, rotation, large, sweep);
                at = p;
            }
            b'Z' => {
                out.push(Seg::Close);
                at = start;
            }
            other => {
                return Err(format!(
                    "the path command `{}` is not read",
                    char::from(other)
                ));
            }
        }
        command = Some(cmd);
        if cmd.eq_ignore_ascii_case(&b'Z') && sc.number_next() {
            return Err("numbers after a close".into());
        }
    }
    Ok(out)
}

/// An SVG endpoint arc from `p0` to `p1` as cubics, each spanning at most a quarter turn
/// (SVG 1.1 F.6.5–F.6.6). A zero radius is a line; a radius too small is scaled up.
#[expect(
    clippy::too_many_arguments,
    clippy::many_single_char_names,
    reason = "the arc's parameters as SVG names them"
)]
fn arc(
    out: &mut Vec<Seg>,
    p0: [f64; 2],
    p1: [f64; 2],
    rx: f64,
    ry: f64,
    rotation: f64,
    large: bool,
    sweep: bool,
) {
    #[expect(
        clippy::float_cmp,
        reason = "SVG omits an arc whose ends are the same point, exactly (F.6.2)"
    )]
    if p0 == p1 {
        return;
    }
    let (mut rx, mut ry) = (rx.abs(), ry.abs());
    if rx == 0.0 || ry == 0.0 {
        out.push(Seg::Line(p1));
        return;
    }
    let phi = rotation.to_radians();
    let (sin, cos) = phi.sin_cos();
    let dx = (p0[0] - p1[0]) / 2.0;
    let dy = (p0[1] - p1[1]) / 2.0;
    let x1 = cos * dx + sin * dy;
    let y1 = -sin * dx + cos * dy;
    let lambda = (x1 * x1) / (rx * rx) + (y1 * y1) / (ry * ry);
    if lambda > 1.0 {
        let s = lambda.sqrt();
        rx *= s;
        ry *= s;
    }
    let num = (rx * rx * ry * ry - rx * rx * y1 * y1 - ry * ry * x1 * x1).max(0.0);
    let den = rx * rx * y1 * y1 + ry * ry * x1 * x1;
    let mut k = (num / den).sqrt();
    if large == sweep {
        k = -k;
    }
    let cx1 = k * rx * y1 / ry;
    let cy1 = -k * ry * x1 / rx;
    let cx = cos * cx1 - sin * cy1 + f64::midpoint(p0[0], p1[0]);
    let cy = sin * cx1 + cos * cy1 + f64::midpoint(p0[1], p1[1]);
    let angle = |ux: f64, uy: f64, vx: f64, vy: f64| (ux * vy - uy * vx).atan2(ux * vx + uy * vy);
    let theta = angle(1.0, 0.0, (x1 - cx1) / rx, (y1 - cy1) / ry);
    let mut delta = angle(
        (x1 - cx1) / rx,
        (y1 - cy1) / ry,
        (-x1 - cx1) / rx,
        (-y1 - cy1) / ry,
    );
    let tau = std::f64::consts::TAU;
    if !sweep && delta > 0.0 {
        delta -= tau;
    } else if sweep && delta < 0.0 {
        delta += tau;
    }
    let pieces = (delta.abs() / (tau / 4.0)).ceil().max(1.0);
    let step = delta / pieces;
    let t = 4.0 / 3.0 * (step / 4.0).tan();
    let point = |a: f64| {
        let (s, c) = a.sin_cos();
        let (x, y) = (rx * c, ry * s);
        [cos * x - sin * y + cx, sin * x + cos * y + cy]
    };
    let tangent = |a: f64| {
        let (s, c) = a.sin_cos();
        let (x, y) = (-rx * s, ry * c);
        [cos * x - sin * y, sin * x + cos * y]
    };
    let mut a = theta;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "at most four quarter turns"
    )]
    for i in 0..pieces as usize {
        let b = a + step;
        let (pa, pb) = (point(a), point(b));
        let (ta, tb) = (tangent(a), tangent(b));
        let c1 = [pa[0] + t * ta[0], pa[1] + t * ta[1]];
        let c2 = [pb[0] - t * tb[0], pb[1] - t * tb[1]];
        // The last piece ends on the arc's own end point, exactly.
        let end = if i + 1 == pieces as usize { p1 } else { pb };
        out.push(Seg::Cubic(c1, c2, end));
        a = b;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_of_the_panels_reads() {
        let all = icons();
        for name in [
            "pointer",
            "hand",
            "text",
            "shape",
            "pen",
            "media",
            "audio",
            "search",
            "plus",
            "minus",
            "play",
            "pause",
            "start",
            "chevron-down",
            "check",
            "more",
            "undo",
            "sidebar",
            "close",
            "sparkle",
            "warning",
            "error",
            "comment",
            "scenes",
        ] {
            let icon = all.get(name).unwrap_or_else(|| panic!("{name}"));
            assert!(
                !icon.paths.is_empty() && icon.paths.iter().all(|p| !p.is_empty()),
                "{name}"
            );
            // Every point stays on the 16 px grid's canvas.
            for seg in icon.paths.iter().flatten() {
                let points: Vec<[f64; 2]> = match *seg {
                    Seg::Move(p) | Seg::Line(p) => vec![p],
                    Seg::Cubic(a, b, c) => vec![a, b, c],
                    Seg::Close => vec![],
                };
                for [x, y] in points {
                    assert!(
                        (-0.5..=16.5).contains(&x) && (-0.5..=16.5).contains(&y),
                        "{name}: {x},{y}"
                    );
                }
            }
        }
        assert!(icon("play").unwrap().filled);
        assert!((icon("sparkle").unwrap().stroke - 0.92).abs() < 1e-12);
        assert!((icon("check").unwrap().stroke - 1.5).abs() < 1e-12);
    }

    #[test]
    fn path_data_reads_as_svg_writes_it() {
        // Relative lines after a move, H and V, implicit repetition, packed numbers.
        assert_eq!(
            parse("M3.5 8.5l3 3 6-7").unwrap(),
            vec![
                Seg::Move([3.5, 8.5]),
                Seg::Line([6.5, 11.5]),
                Seg::Line([12.5, 4.5])
            ]
        );
        assert_eq!(
            parse("M4 8h8M8 3.5v9z").unwrap(),
            vec![
                Seg::Move([4.0, 8.0]),
                Seg::Line([12.0, 8.0]),
                Seg::Move([8.0, 3.5]),
                Seg::Line([8.0, 12.5]),
                Seg::Close
            ]
        );
        let Seg::Line([x, y]) = parse("M.6.6l-.2-.3").unwrap()[1] else {
            panic!()
        };
        assert!(
            (x - 0.4).abs() < 1e-12 && (y - 0.3).abs() < 1e-12,
            "{x},{y}"
        );
        // A half circle of radius 1 from (0, 0) to (2, 0) with packed flags: two quarter turns
        // through (1, -1) or (1, 1) depending on the sweep.
        let half = parse("M0 0a1 1 0 012 0").unwrap();
        assert_eq!(half.len(), 3);
        let Seg::Cubic(_, _, mid) = half[1] else {
            panic!()
        };
        assert!(
            (mid[0] - 1.0).abs() < 1e-9 && (mid[1] + 1.0).abs() < 1e-9,
            "{mid:?}"
        );
        let Seg::Cubic(_, _, end) = half[2] else {
            panic!()
        };
        assert_eq!(end, [2.0, 0.0]);
        let other = parse("M0 0a1 1 0 002 0").unwrap();
        let Seg::Cubic(_, _, mid) = other[1] else {
            panic!()
        };
        assert!((mid[1] - 1.0).abs() < 1e-9, "{mid:?}");
        assert!(parse("M0 0Q1 1 2 2").unwrap_err().contains('Q'));
        assert!(parse("1 2").is_err());
    }
}
