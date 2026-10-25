//! The newest `atelier.motion@N` is the table of `docs/mimari.md` §3.2 and of `spec/02` §7,
//! value for value. The documents are read as written; a change on either side breaks this test.

use std::collections::BTreeMap;

use atelier_doc::Token;
use atelier_motion::latest;

use crate::repo_file;

/// What a document row says about a token; `None` where the row does not say it.
#[derive(Debug, Default, PartialEq, Eq)]
struct Row {
    kind: &'static str,
    t_ms: Option<i64>,
    bounce: Option<i64>,
    points: Option<[i64; 4]>,
    tau_ms: Option<i64>,
    range: Option<(i64, i64)>,
}

fn section<'a>(text: &'a str, from: &str, to: &str) -> &'a str {
    let start = text.find(from).unwrap_or_else(|| panic!("no `{from}`"));
    let rest = &text[start..];
    let end = rest
        .find(to)
        .unwrap_or_else(|| panic!("no `{to}` after `{from}`"));
    &rest[..end]
}

/// A decimal written with `,` or `.` as thousandths: `0,15` → 150, `0.25` → 250, `1` → 1000,
/// `-0.021` → −21.
fn milli(s: &str) -> i64 {
    let s = s.trim();
    let (sign, s) = s.strip_prefix('-').map_or((1, s), |rest| (-1, rest));
    let (int, frac) = s.split_once([',', '.']).unwrap_or((s, ""));
    assert!(frac.len() <= 3, "`{s}` has more than three decimals");
    let frac = format!("{frac:0<3}");
    sign * (int.parse::<i64>().unwrap() * 1000 + frac.parse::<i64>().unwrap())
}

fn cells(line: &str) -> Vec<&str> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .map(str::trim)
        .collect()
}

fn name(cell: &str) -> String {
    cell.trim_matches('`').trim_start_matches('@').to_owned()
}

/// `a–b` inside `text`, the first one.
fn range(text: &str) -> Option<(i64, i64)> {
    let dash = text.find('–')?;
    let lo: String = text[..dash]
        .chars()
        .rev()
        .take_while(char::is_ascii_digit)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    let hi: String = text[dash + '–'.len_utf8()..]
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    Some((lo.parse().ok()?, hi.parse().ok()?))
}

/// `(a, b, c, d)` in thousandths.
fn points(text: &str, scale: fn(&str) -> i64) -> [i64; 4] {
    let open = text.find('(').unwrap();
    let close = text[open..].find(')').unwrap() + open;
    let v: Vec<i64> = text[open + 1..close].split(", ").map(scale).collect();
    v.try_into().unwrap()
}

fn from_library() -> BTreeMap<String, Row> {
    latest()
        .tokens
        .iter()
        .map(|(id, token)| {
            let row = match token {
                Token::Spring(s) => Row {
                    kind: "spring",
                    t_ms: Some(s.duration_ms),
                    bounce: Some(s.bounce_milli),
                    ..Row::default()
                },
                Token::Bezier(b) => Row {
                    kind: "bezier",
                    points: Some([b.x1_milli, b.y1_milli, b.x2_milli, b.y2_milli]),
                    range: Some((b.min_ms, b.max_ms)),
                    ..Row::default()
                },
                Token::ExpIn(e) => Row {
                    kind: "exp_in",
                    tau_ms: Some(e.tau_ms),
                    range: Some((e.min_ms, e.max_ms)),
                    ..Row::default()
                },
                other => panic!("{id}: {other:?} is not a motion token"),
            };
            (id.as_str().to_owned(), row)
        })
        .collect()
}

/// `spec/02` §7, "Motorun hareket kütüphanesi": every integer the library holds.
#[test]
fn the_library_is_the_spec_table() {
    let spec = repo_file("spec/02-belge-modeli.md");
    let table = section(&spec, "**Motorun hareket kütüphanesi**", "**Linter:**");
    let mut rows = BTreeMap::new();
    for line in table.lines().filter(|l| l.starts_with("| `")) {
        let c = cells(line);
        let values = c[2];
        let row = match c[1] {
            "spring" => {
                let (t, b) = values.split_once(", ").unwrap();
                Row {
                    kind: "spring",
                    t_ms: Some(t.trim_start_matches("T ").parse().unwrap()),
                    bounce: Some(b.trim_start_matches("b ").parse().unwrap()),
                    ..Row::default()
                }
            }
            "bezier" => Row {
                kind: "bezier",
                points: Some(points(values, |s| s.parse().unwrap())),
                range: range(values),
                ..Row::default()
            },
            "exp_in" => Row {
                kind: "exp_in",
                tau_ms: Some(
                    values
                        .trim_start_matches("τ ")
                        .split(';')
                        .next()
                        .unwrap()
                        .parse()
                        .unwrap(),
                ),
                range: range(values),
                ..Row::default()
            },
            other => panic!("unknown kind `{other}`"),
        };
        rows.insert(name(c[0]), row);
    }
    assert_eq!(rows, from_library());
}

/// `docs/mimari.md` §3.2: the springs (T, b), the measured beziers (curve and range), the
/// exit's τ, and Apple's system curves.
#[test]
fn the_library_is_the_architecture_table() {
    let doc = repo_file("docs/mimari.md");
    let s = section(&doc, "### 3.2", "### 3.3");
    let mut rows = BTreeMap::new();
    for line in s.lines().map(str::trim).filter(|l| l.starts_with("| `@")) {
        let c = cells(line);
        let row = if c[0].starts_with("`@spring.") {
            Row {
                kind: "spring",
                t_ms: Some(milli(c[1].trim_end_matches(" sn"))),
                bounce: Some(milli(c[2])),
                ..Row::default()
            }
        } else if c[1].starts_with("`cubic-bezier(") {
            Row {
                kind: "bezier",
                points: Some(points(c[1], milli)),
                range: range(c[2]),
                ..Row::default()
            }
        } else {
            let tau = c[1].split("τ ≈ ").nth(1).unwrap();
            Row {
                kind: "exp_in",
                tau_ms: Some(tau.trim_end_matches(" ms").parse().unwrap()),
                range: range(c[2]),
                ..Row::default()
            }
        };
        rows.insert(name(c[0]), row);
    }
    let apple = s
        .lines()
        .find(|l| l.contains("Apple sistem eğrileri"))
        .unwrap();
    let span = range(apple.split("), ").last().unwrap());
    for (word, token) in [
        ("giriş `(", "ease.system_enter"),
        ("çıkış `(", "ease.system_exit"),
        ("yerinde `(", "ease.system_standard"),
    ] {
        assert!(apple.contains(&format!("`@{token}`")), "{token} is named");
        let at = apple.find(word).unwrap() + word.len() - 1;
        rows.insert(
            token.to_owned(),
            Row {
                kind: "bezier",
                points: Some(points(&apple[at..], milli)),
                range: span,
                ..Row::default()
            },
        );
    }
    // The architecture leaves the exit's range to the spec ("Kesmeye kadar").
    let mut expected = from_library();
    expected.get_mut("ease.exit").unwrap().range = None;
    assert_eq!(rows, expected);
}

#[test]
fn the_parsers_read_what_they_should() {
    assert_eq!(milli("0,15"), 150);
    assert_eq!(milli("0.92"), 920);
    assert_eq!(milli("1"), 1000);
    assert_eq!(milli("0,5"), 500);
    assert_eq!(range("~600 ms (360–780)"), Some((360, 780)));
    assert_eq!(range("Kesmeye kadar"), None);
    assert_eq!(points("(0, 0.25, 0, 0.95)", milli), [0, 250, 0, 950]);
    assert_eq!(milli("-0.021"), -21);
    assert_eq!(
        points("(998, -21, 838, 808)", |s| s.parse().unwrap()),
        [998, -21, 838, 808]
    );
}
