//! Document linters: findings on an accepted document that the accept pipeline does not
//! reject (ADR 0028, ADR 0083). The rules here need the document alone and run wherever it is,
//! the brain's WebAssembly core included; the rules that read motion are [`crate::rules`].
//!
//! - [`lint`]: the frameworks' default spring (`HRK-10`), a token that claims the library but
//!   differs from it (`library_token`), the frame rate (`HRK-22`), a motion's cause without a
//!   word (`HRK-20`), the smallest read type (`TYP-06`), impossible times and dates (`GRS-16`),
//!   an unbonded transition between shots (`SRK-01`).
//! - [`h264`]: the colour tokens that move more than ΔE2000 0.5 in 8-bit H.264 (ADR 0041 §5),
//!   for a film delivered so; the document does not say its delivery.
//! - [`licenses`]: a font without a licence record, or one of Apple's (`TYP-10`); the records
//!   are the asset table's, not the document's (`spec/02` §8).

use atelier_doc::{ContentHash, Document, Node, PropValue, Token};
use atelier_motion::{claimed_version, library};

use crate::agent::Evidence;

/// How serious a finding is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// Shown, does not block.
    Warning,
    /// The output is not shown to the user (FELSEFE, zero-tolerance list).
    Error,
}

/// One finding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// The rule: a code of the research's rule table (`HRK-10`) or of the spec
    /// (`library_token`, `spec/02` §7).
    pub rule: &'static str,
    /// How serious.
    pub level: Level,
    /// The evidence behind its threshold (FELSEFE, principle 3).
    pub evidence: Evidence,
    /// Where, as a document path.
    pub path: String,
    /// What, with numbers.
    pub detail: String,
}

/// The frameworks' default spring in Apple's model (HRK-10): Remotion's `spring()` and Core
/// Animation both use m = 1, k = 100, c = 10, which is T = 2π/√k = 628 ms and
/// b = 1 − c/(2√k) = 500‰. A test derives these from k and c.
pub const FRAMEWORK_SPRING: (i64, i64) = (628, 500);

/// `HRK-22` (HIG, 30–60 fps): under 30 frames a second is an error.
pub const MIN_FPS: i64 = 30;

/// `TYP-06`: a read text's em under this share of the frame's height warns, and under the
/// second is an error, in thousandths: 4 % (≈ 43 px at 1080p) and 2.5 % (≈ 27 px).
pub const TYPE_PERMILLE: (i64, i64) = (40, 25);

/// `SRK-01`: a film whose unbonded transitions are more than this share of its transitions, in
/// thousandths, reads as a slide show (an error); each unbonded one warns.
pub const UNBONDED_PERMILLE: i64 = 300;

/// ADR 0041 §5 (`render-mimarisi.md` §3's recommendation): a brand colour that moves more than
/// this ΔE2000 in 8-bit H.264 is a warning, never a rejection; the 8-bit bound itself is 1.5532.
pub const H264_WARN_DELTA_E: f64 = 0.5;

/// Apple's own families, licensed for Apple platforms' interfaces only (`TYP-10`, CLAUDE.md).
pub const APPLE_FAMILIES: [&str; 3] = ["SF Pro", "SF Compact", "New York"];

/// Every finding of the document rules, in path order.
#[must_use]
pub fn lint(doc: &Document) -> Vec<Finding> {
    let mut out = Vec::new();
    for (id, token) in &doc.tokens {
        let path = format!("tokens/{id}");
        if let Token::Spring(s) = token
            && (s.duration_ms, s.bounce_milli) == FRAMEWORK_SPRING
        {
            out.push(Finding {
                rule: "HRK-10",
                level: Level::Error,
                evidence: Evidence::Standard,
                path: path.clone(),
                detail: format!(
                    "T {} ms, b {}‰ is the frameworks' default spring (m 1, k 100, c 10); \
                     choose a library token",
                    s.duration_ms, s.bounce_milli
                ),
            });
        }
        if let Some(finding) = library_token(id.as_str(), token, &path) {
            out.push(finding);
        }
    }
    let height = match doc.nodes.get("film") {
        Some(Node::Film(film)) => {
            if film.fps.num < MIN_FPS * film.fps.den {
                out.push(Finding {
                    rule: "HRK-22",
                    level: Level::Error,
                    evidence: Evidence::Standard,
                    path: "nodes/film/fps".to_owned(),
                    detail: format!(
                        "{}/{} frames a second; at least {MIN_FPS} (60 for fast motion and \
                         screen content)",
                        film.fps.num, film.fps.den
                    ),
                });
            }
            film.canvas.height_px
        }
        _ => 0,
    };
    for (id, node) in &doc.nodes {
        match node {
            Node::Layer(layer) => {
                for (slot, motion) in &layer.motions {
                    cause(
                        &mut out,
                        &format!("nodes/{id}/motions/{slot}/cause"),
                        motion.cause.as_str(),
                    );
                }
                if layer.text_role == atelier_doc::TextRole::Read {
                    type_size(&mut out, doc, id.as_str(), &layer.props, height);
                }
                for (name, value) in &layer.props {
                    texts(&mut out, &format!("nodes/{id}/props/{name}"), value);
                }
            }
            Node::Scene(scene) => {
                if let Some(t) = &scene.transition_in {
                    cause(
                        &mut out,
                        &format!("nodes/{id}/transition_in/cause"),
                        t.cause.as_str(),
                    );
                }
            }
            Node::Film(_) | Node::Group(_) => {}
        }
    }
    bonds(&mut out, doc);
    out.sort_by(|a, b| a.path.cmp(&b.path).then(a.rule.cmp(b.rule)));
    out
}

/// `SRK-01`: every scene after the first of a sequence comes in bonded, by a persistent element,
/// a match cut or a camera move; a hard cut is free, an unbonded one is not. The schema allows
/// `none` and an absent transition; the linter names them.
fn bonds(out: &mut Vec<Finding>, doc: &Document) {
    let mut transitions = 0i64;
    let mut unbonded = Vec::new();
    for (parent, node) in &doc.nodes {
        if node.arrange() != Some(atelier_doc::Arrange::Sequence) {
            continue;
        }
        let mut children: Vec<(&str, &atelier_doc::Id, &Node)> = doc
            .nodes
            .iter()
            .filter(|(_, n)| n.parent() == Some(parent))
            .filter_map(|(id, n)| n.order().map(|o| (o.as_str(), id, n)))
            .collect();
        children.sort_unstable_by_key(|(order, id, _)| (*order, *id));
        for (_, id, child) in children.iter().skip(1) {
            let Node::Scene(scene) = child else { continue };
            transitions += 1;
            let bonded = scene
                .transition_in
                .as_ref()
                .is_some_and(|t| t.bond != atelier_doc::Bond::NoBond);
            if !bonded {
                unbonded.push(format!("nodes/{id}/transition_in"));
            }
        }
    }
    let n = i64::try_from(unbonded.len()).unwrap_or(i64::MAX);
    for path in &unbonded {
        out.push(Finding {
            rule: "SRK-01",
            level: Level::Warning,
            evidence: Evidence::Recommendation,
            path: path.clone(),
            detail:
                "the shot comes in unbonded: bond it by a persistent element, a match cut or a \
                     camera move (a hard cut is free, a jump with no bond is a slide show)"
                    .to_owned(),
        });
    }
    if transitions > 0 && n * 1000 > UNBONDED_PERMILLE * transitions {
        out.push(Finding {
            rule: "SRK-01",
            level: Level::Error,
            evidence: Evidence::Recommendation,
            path: "nodes/film".to_owned(),
            detail: format!(
                "{n} of {transitions} transitions are unbonded, more than {} %: the film reads as \
                 a slide show",
                UNBONDED_PERMILLE / 10
            ),
        });
    }
}

/// A token that claims the motion library must be the library's, value for value
/// (`spec/02` §7).
fn library_token(id: &str, token: &Token, path: &str) -> Option<Finding> {
    let source = token.source().as_str();
    let finding = |detail: String| Finding {
        rule: "library_token",
        level: Level::Error,
        evidence: Evidence::HouseRule,
        path: format!("{path}/source"),
        detail,
    };
    let Some(version) = claimed_version(source)? else {
        return Some(finding(format!(
            "`{source}` is not a library version; write `atelier.motion@<N>`"
        )));
    };
    let Some(library) = library(version) else {
        return Some(finding(format!("`{source}` is not published")));
    };
    match library.token(id) {
        None => Some(finding(format!("`{source}` has no token `{id}`"))),
        Some(published) if published != token => Some(Finding {
            path: path.to_owned(),
            ..finding(format!(
                "`{id}` differs from `{source}`: the library has {published:?}"
            ))
        }),
        Some(_) => None,
    }
}

/// `HRK-20`: a motion's cause must say something. The document already refuses an empty one
/// (`Description`, one character at least); a cause without a single letter or digit is still
/// empty of reasons.
fn cause(out: &mut Vec<Finding>, path: &str, cause: &str) {
    if !cause.chars().any(char::is_alphanumeric) {
        out.push(Finding {
            rule: "HRK-20",
            level: Level::Error,
            evidence: Evidence::HouseRule,
            path: path.to_owned(),
            detail: format!(
                "the cause `{cause}` has no word; say why it moves (attention, relation, change \
                 of state, a source in the world)"
            ),
        });
    }
}

/// `TYP-06`: the em of a read text against the frame's height.
fn type_size(
    out: &mut Vec<Finding>,
    doc: &Document,
    id: &str,
    props: &std::collections::BTreeMap<atelier_doc::Id, PropValue>,
    height: i64,
) {
    let Some(PropValue::Token(style)) = props.get("style") else {
        return;
    };
    let Some(Token::Type(t)) = doc.tokens.get(style) else {
        return;
    };
    if height <= 0 {
        return;
    }
    let share = |permille: i64| t.size_px * 1000 < permille * height;
    let (level, bound) = if share(TYPE_PERMILLE.1) {
        (Level::Error, TYPE_PERMILLE.1)
    } else if share(TYPE_PERMILLE.0) {
        (Level::Warning, TYPE_PERMILLE.0)
    } else {
        return;
    };
    #[expect(clippy::cast_precision_loss, reason = "small integers")]
    let (pct, px) = (
        t.size_px as f64 * 100.0 / height as f64,
        bound as f64 / 1000.0 * height as f64,
    );
    out.push(Finding {
        rule: "TYP-06",
        level,
        evidence: Evidence::Recommendation,
        path: format!("nodes/{id}/props/style"),
        detail: format!(
            "`{}` sets read text at {} px, {pct:.1} % of the frame's height; at least {px:.0} px \
             ({} %)",
            style.as_str(),
            t.size_px,
            if bound == TYPE_PERMILLE.0 { "4" } else { "2.5" }
        ),
    });
}

/// `GRS-16`: every text value of a layer, list items included, read for impossible times and
/// dates.
fn texts(out: &mut Vec<Finding>, path: &str, value: &PropValue) {
    match value {
        PropValue::Text(text) => {
            for problem in data::impossible(text.as_str()) {
                out.push(Finding {
                    rule: "GRS-16",
                    level: Level::Error,
                    evidence: Evidence::Recommendation,
                    path: path.to_owned(),
                    detail: problem,
                });
            }
        }
        PropValue::List(items) => {
            for (i, item) in items.iter().enumerate() {
                texts(out, &format!("{path}/{i}"), item);
            }
        }
        _ => {}
    }
}

/// The colour tokens (and palettes' colours) whose 8-bit H.264 colour moves more than
/// [`H264_WARN_DELTA_E`] from the token, computed (ADR 0041 §5): for a film delivered in H.264.
#[must_use]
pub fn h264(doc: &Document) -> Vec<Finding> {
    let mut out = Vec::new();
    for (id, token) in &doc.tokens {
        let colors: Vec<(String, &atelier_doc::Srgb)> = match token {
            Token::Color(c) => vec![(format!("tokens/{id}/srgb"), &c.srgb)],
            Token::Palette(p) => p
                .srgb
                .iter()
                .enumerate()
                .map(|(i, c)| (format!("tokens/{id}/srgb/{i}"), c))
                .collect(),
            _ => Vec::new(),
        };
        for (path, color) in colors {
            let (decoded, delta) = crate::color::h264(color);
            if delta > H264_WARN_DELTA_E {
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "clamped to 0–255 first"
                )]
                let hex = decoded
                    .map(|v| format!("{:02x}", (v * 255.0).round().clamp(0.0, 255.0) as u8))
                    .concat();
                out.push(Finding {
                    rule: "h264_brand_color",
                    level: Level::Warning,
                    evidence: Evidence::Recommendation,
                    path,
                    detail: format!(
                        "{} decodes as #{hex} in 8-bit H.264, ΔE2000 {delta:.2} (more than \
                         {H264_WARN_DELTA_E}; 8 bits allow up to 1.5532): ProRes keeps it, or a \
                         neighbouring code holds closer",
                        color.as_str()
                    ),
                });
            }
        }
    }
    out
}

/// A font file's licence, as the asset table records it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FontRecord {
    /// The file's content hash.
    pub hash: ContentHash,
    /// Its family name, as its `name` table gives it.
    pub family: String,
    /// The licence it is used under (`OFL-1.1`), if recorded.
    pub license: Option<String>,
}

/// `TYP-10`: every provided font asset needs a licence record, and none of Apple's families
/// may appear (they are licensed for Apple platforms' interfaces only). A font asked for but not
/// provided has no file to license yet: the render gate is closed until it is (`spec/02` §8).
#[must_use]
pub fn licenses(doc: &Document, records: &[FontRecord]) -> Vec<Finding> {
    let mut out = Vec::new();
    for (id, asset) in &doc.assets {
        let (atelier_doc::AssetKind::Font, Some(hash)) = (asset.kind, &asset.hash) else {
            continue;
        };
        let path = format!("assets/{id}");
        let record = records.iter().find(|r| &r.hash == hash);
        let finding = |detail: String| Finding {
            rule: "TYP-10",
            level: Level::Error,
            evidence: Evidence::Standard,
            path: path.clone(),
            detail,
        };
        match record {
            Some(r) if APPLE_FAMILIES.iter().any(|f| r.family.starts_with(f)) => {
                out.push(finding(format!(
                    "`{}` is Apple's, licensed for Apple platforms' interfaces only",
                    r.family
                )));
            }
            Some(FontRecord {
                license: Some(_), ..
            }) => {}
            Some(r) => out.push(finding(format!("`{}` has no licence record", r.family))),
            None => out.push(finding(format!(
                "the font {} has no licence record in the asset table",
                hash.as_str()
            ))),
        }
    }
    out
}

/// Times and dates a text states that cannot exist (`GRS-16`; `docs/mimari.md` §3.5: reference
/// 0004 shows "23:10 AM"). Without a data source in the document this is the part of data
/// accuracy a text alone decides.
pub mod data {
    /// English and Turkish month names and abbreviations, by month, lower case with `ı` read as
    /// `i`.
    const MONTHS: [&[&str]; 12] = [
        &["january", "jan", "ocak"],
        &["february", "feb", "subat", "şubat"],
        &["march", "mar", "mart"],
        &["april", "apr", "nisan"],
        &["may", "mayis", "mayıs"],
        &["june", "jun", "haziran"],
        &["july", "jul", "temmuz"],
        &["august", "aug", "agustos", "ağustos"],
        &["september", "sep", "sept", "eylul", "eylül"],
        &["october", "oct", "ekim"],
        &["november", "nov", "kasim", "kasım"],
        &["december", "dec", "aralik", "aralık"],
    ];

    /// The days of `month` (1–12), February by `year` if known (29 if not).
    #[must_use]
    pub fn days_in(month: u32, year: Option<u32>) -> u32 {
        match month {
            2 => match year {
                Some(y) if !(y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)) => 28,
                _ => 29,
            },
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        }
    }

    fn month(word: &str) -> Option<u32> {
        let w = word
            .to_lowercase()
            .replace('ı', "i")
            .trim_end_matches('.')
            .to_owned();
        MONTHS
            .iter()
            .position(|names| names.iter().any(|n| n.replace('ı', "i") == w))
            .and_then(|i| u32::try_from(i + 1).ok())
    }

    fn number(word: &str, digits: std::ops::RangeInclusive<usize>) -> Option<u32> {
        let w = word
            .trim_end_matches(['.', ','])
            .trim_end_matches(|c: char| c.is_ascii_alphabetic());
        (digits.contains(&w.len()) && w.bytes().all(|b| b.is_ascii_digit()))
            .then(|| w.parse().ok())
            .flatten()
    }

    fn meridiem(word: &str) -> bool {
        let w = word.to_lowercase().replace('.', "");
        matches!(w.as_str(), "am" | "pm" | "öö" | "ös")
    }

    /// Each impossible time or date in `text`, in words.
    #[must_use]
    pub fn impossible(text: &str) -> Vec<String> {
        let words: Vec<&str> = text
            .split_whitespace()
            .map(|w| {
                w.trim_matches(|c: char| {
                    matches!(c, ',' | ';' | '!' | '?' | '(' | ')' | '"' | '“' | '”')
                })
            })
            .filter(|w| !w.is_empty())
            .collect();
        let mut out = Vec::new();
        for (i, word) in words.iter().enumerate() {
            if let Some(problem) = time(word, words.get(i + 1).copied()) {
                out.push(problem);
            }
            if let Some(problem) = numeric_date(word) {
                out.push(problem);
            }
            if let Some(m) = month(word) {
                // "11 Haziran 2024", "Jun 11 2024", "June 11, 2024".
                let before = i.checked_sub(1).and_then(|j| number(words[j], 1..=2));
                let after = words.get(i + 1).and_then(|w| number(w, 1..=2));
                let (day, year_at) = match (before, after) {
                    (Some(d), _) => (d, i + 1),
                    (None, Some(d)) => (d, i + 2),
                    (None, None) => continue,
                };
                let year = words.get(year_at).and_then(|w| number(w, 4..=4));
                if day == 0 || day > days_in(m, year) {
                    out.push(format!(
                        "`{word}` has {} days{}; day {day} does not exist",
                        days_in(m, year),
                        year.map_or(String::new(), |y| format!(" in {y}"))
                    ));
                }
            }
        }
        out
    }

    /// `H:MM`, `HH:MM` or `HH:MM:SS`, with an AM/PM (or ÖÖ/ÖS) attached or next.
    fn time(word: &str, next: Option<&str>) -> Option<String> {
        let digits_end = word
            .char_indices()
            .find(|(_, c)| !(c.is_ascii_digit() || *c == ':'))
            .map_or(word.len(), |(i, _)| i);
        let (clock, suffix) = word.split_at(digits_end);
        let parts: Vec<&str> = clock.split(':').collect();
        if !(2..=3).contains(&parts.len())
            || !(1..=2).contains(&parts[0].len())
            || parts[1..].iter().any(|p| p.len() != 2)
            || parts
                .iter()
                .any(|p| p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit()))
        {
            return None;
        }
        let n: Vec<u32> = parts.iter().filter_map(|p| p.parse().ok()).collect();
        let twelve = (!suffix.is_empty() && meridiem(suffix)) || next.is_some_and(meridiem);
        if !suffix.is_empty() && !meridiem(suffix) {
            return None;
        }
        let (h, m) = (n[0], n[1]);
        let s = n.get(2).copied().unwrap_or(0);
        let hour_ok = if twelve {
            (1..=12).contains(&h)
        } else {
            h <= 23 || (h == 24 && m == 0 && s == 0)
        };
        if hour_ok && m <= 59 && s <= 59 {
            return None;
        }
        Some(if twelve {
            format!(
                "`{word}{}` is not a time: a 12-hour clock runs 1–12",
                next.filter(|w| meridiem(w))
                    .map_or(String::new(), |w| format!(" {w}"))
            )
        } else {
            format!("`{word}` is not a time: hours run 0–23, minutes and seconds 0–59")
        })
    }

    /// `YYYY-MM-DD`, `D.M.YYYY`, and `D/M/YYYY` or `M/D/YYYY` (impossible only if both
    /// readings are).
    fn numeric_date(word: &str) -> Option<String> {
        let w = word.trim_end_matches('.');
        let parse = |sep: char| -> Option<Vec<u32>> {
            let parts: Vec<&str> = w.split(sep).collect();
            (parts.len() == 3
                && parts
                    .iter()
                    .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit())))
            .then(|| parts.iter().filter_map(|p| p.parse().ok()).collect())
        };
        let valid =
            |d: u32, m: u32, y: u32| (1..=12).contains(&m) && d >= 1 && d <= days_in(m, Some(y));
        let year = |s: &str| s.len() == 4;
        let bad = |what: &str| Some(format!("`{word}` is not a date ({what})"));
        if let Some(n) = parse('-')
            && year(w.split('-').next().unwrap_or(""))
        {
            return (!valid(n[2], n[1], n[0]))
                .then(|| bad("year-month-day"))
                .flatten();
        }
        if let Some(n) = parse('.')
            && year(w.rsplit('.').next().unwrap_or(""))
        {
            return (!valid(n[0], n[1], n[2]))
                .then(|| bad("day.month.year"))
                .flatten();
        }
        if let Some(n) = parse('/')
            && year(w.rsplit('/').next().unwrap_or(""))
        {
            return (!valid(n[0], n[1], n[2]) && !valid(n[1], n[0], n[2]))
                .then(|| bad("neither day/month nor month/day"))
                .flatten();
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use std::f64::consts::PI;

    use super::*;

    #[test]
    fn the_framework_spring_is_derived_from_k_and_c() {
        let (k, c) = (100.0_f64, 10.0_f64);
        let t_ms = 2.0 * PI / k.sqrt() * 1000.0;
        let b = 1.0 - c / (2.0 * k.sqrt());
        assert_eq!(t_ms.round(), 628.0);
        assert!((b * 1000.0 - 500.0).abs() < 1e-9);
        assert_eq!(FRAMEWORK_SPRING, (628, 500));
    }

    #[test]
    fn the_type_floor_is_the_tables_at_1080p() {
        // 4 % and 2.5 % of 1080: ≈ 43 px and 27 px.
        assert_eq!(TYPE_PERMILLE.0 * 1080 / 1000, 43);
        assert_eq!(TYPE_PERMILLE.1 * 1080 / 1000, 27);
    }

    #[test]
    fn impossible_times_and_dates_are_named() {
        use data::impossible;
        // Reference 0004's clock.
        assert_eq!(impossible("Jun 11 2024, 23:10 AM").len(), 1);
        for fine in [
            "Jun 11 2024, 11:10 AM",
            "23:10",
            "24:00",
            "9:05pm",
            "16:9",
            "1080p60",
            "29 Şubat 2024",
            "2024-02-29",
            "06/11/2024",
            "13/11/2024",
            "Ekim 31",
        ] {
            assert_eq!(impossible(fine), Vec::<String>::new(), "{fine}");
        }
        for bad in [
            "25:00",
            "12:75",
            "0:30 PM",
            "29 Şubat 2023",
            "31 Nisan",
            "June 31, 2024",
            "2024-13-01",
            "31.11.2024",
            "13/13/2024",
            "SUBAT 30",
        ] {
            assert_eq!(impossible(bad).len(), 1, "{bad}");
        }
        assert_eq!(data::days_in(2, Some(1900)), 28);
        assert_eq!(data::days_in(2, Some(2000)), 29);
    }
}
