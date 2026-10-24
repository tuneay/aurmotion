//! The static test sheet of a font family (`tipografi-stratejisi.md` §7, step 5), rendered by
//! the engine itself at video size: a title, the Turkish pangram in both cases, running text
//! with the f+i words and every Turkish letter, figures, and capitals at a line height of 1.0.
//! Each line's hairline is measured and printed on the sheet (ADR 0037).
//!
//! ```text
//! cargo run --release -p atelier-engine --example type_sheet -- <out dir> [family…]
//! ```
//!
//! Without families it renders every family under `fonts/` whose files are present
//! (`python3 -I fonts/_tools/fetch.py`). Each sheet is `<family>.png` with its render record.

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use atelier_render::{Assets, Renderer};
use atelier_text::{Align, Setting, TextCode};

const LABEL_FONT: &str = "jetbrains-mono/JetBrainsMono[wght].ttf";
/// The proposed hairline threshold in output pixels (`render-mimarisi.md` §5).
const HAIRLINE_PX: f64 = 1.2;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            let _ = writeln!(std::io::stderr(), "{e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some((out, wanted)) = args.split_first() else {
        return Err("usage: type_sheet <out dir> [family…]".into());
    };
    let fonts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fonts");
    let mut families: Vec<String> = std::fs::read_dir(&fonts)
        .map_err(|e| format!("{}: {e}", fonts.display()))?
        .filter_map(Result::ok)
        .filter(|e| e.path().is_dir() && !e.file_name().to_string_lossy().starts_with('_'))
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|id| wanted.is_empty() || wanted.contains(id))
        .collect();
    families.sort();
    std::fs::create_dir_all(out).map_err(|e| format!("{out}: {e}"))?;
    let label = std::fs::read(fonts.join(LABEL_FONT))
        .map_err(|e| format!("{LABEL_FONT}: {e}; run fonts/_tools/fetch.py"))?;
    let mut renderer = Renderer::new().map_err(|e| e.to_string())?;
    for id in families {
        let Some(file) = upright(&fonts.join(&id)) else {
            continue;
        };
        let font = std::fs::read(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        let name = file
            .file_name()
            .map_or(String::new(), |n| n.to_string_lossy().into_owned());
        let (doc, footer) = sheet(&id, &name, &font)?;
        let mut assets = Assets::new();
        assets.insert(font);
        assets.insert(label.clone());
        let doc =
            atelier_doc::parse_document(doc.as_bytes()).map_err(|e| format!("{id}: {e:?}"))?;
        let out_frame = atelier_engine::render_frame(&doc, 0, &assets, &mut renderer)
            .map_err(|e| format!("{id}: {e}"))?;
        let png = Path::new(out).join(format!("{id}.png"));
        std::fs::write(&png, out_frame.frame.png().map_err(|e| e.to_string())?)
            .map_err(|e| format!("{}: {e}", png.display()))?;
        let record = out_frame.record.to_json().map_err(|e| e.to_string())?;
        std::fs::write(png.with_extension("render.json"), record).map_err(|e| e.to_string())?;
        let _ = writeln!(
            std::io::stdout(),
            "{}\n  {}",
            png.display(),
            footer.replace('\n', "\n  ")
        );
    }
    Ok(())
}

/// The family's upright file: the one font file whose name does not say italic.
fn upright(dir: &Path) -> Option<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .ok()?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "ttf"))
        .filter(|p| !p.to_string_lossy().contains("Italic"))
        .collect();
    files.sort();
    files.into_iter().next()
}

/// One line of the sheet: what it says, at what size, where its cap-to-baseline box centers.
struct Row {
    id: &'static str,
    name: &'static str,
    text: String,
    size: i64,
    line_height: i64,
    y: i64,
}

/// The sheet's document and its footer: the hairlines and notes it prints.
fn sheet(id: &str, file: &str, font: &[u8]) -> Result<(String, String), String> {
    let shape = |text: &str, size: i64| {
        #[expect(clippy::cast_precision_loss, reason = "sizes are far below 2^53")]
        let px = size as f64;
        atelier_text::set(
            font,
            &Setting {
                text,
                language: "tr",
                size_px: px,
                weight: 400,
                tracking_milli_em: 0,
                line_height_milli: 1000,
                align: Align::Start,
                optical_px: px,
            },
        )
    };
    let mut notes = Vec::new();
    let mut figures = "0123456789 · %45 · 1.250,00 ₺".to_owned();
    if shape("₺", 44).is_err_and(|e| e.code == TextCode::MissingGlyph) {
        figures = figures.replace(" ₺", "");
        notes.push("lira işareti (U+20BA) yok".to_owned());
    }
    if shape("fi", 30).is_ok_and(|b| b.glyphs.len() == 1) {
        notes.push("locl TRK yok: fi ligatürü Türkçede de kalır".to_owned());
    }
    let rows = rows(figures);
    let mut hairlines = Vec::new();
    for row in &rows {
        let block = shape(&row.text, row.size).map_err(|e| format!("{id} {}: {e}", row.id))?;
        if let Some(h) = block.hairline() {
            let mark = if h.px < HAIRLINE_PX { "*" } else { "" };
            hairlines.push(format!("{} {}{mark}", row.name, decimal(h.px)));
        }
    }
    let label = format!("{id} · {file} · statik test föyü, wght 400, opsz otomatik");
    let mut footer = format!(
        "kılcal çizgi, px (* {} px eşiğinin altında): {}",
        decimal(HAIRLINE_PX),
        hairlines.join(" · ")
    );
    if !notes.is_empty() {
        let _ = write!(footer, "\n{}", notes.join(" · "));
    }

    let doc = document(id, file, font, &rows, &label, &footer)?;
    Ok((doc, footer))
}

/// The sheet's lines, top to bottom; `figures` drops ₺ where the font has none.
fn rows(figures: String) -> [Row; 6] {
    [
        Row {
            id: "title",
            name: "başlık",
            text: "Ağaçların gölgesi".into(),
            size: 140,
            line_height: 1000,
            y: 225,
        },
        Row {
            id: "pangram",
            name: "pangram",
            text: "Pijamalı hasta yağız şoföre çabucak güvendi.".into(),
            size: 56,
            line_height: 1000,
            y: 385,
        },
        Row {
            id: "caps",
            name: "büyük harf",
            text: "PİJAMALI HASTA YAĞIZ ŞOFÖRE ÇABUCAK GÜVENDİ.".into(),
            size: 44,
            line_height: 1000,
            y: 465,
        },
        Row {
            id: "body",
            name: "metin",
            text: "Fiyatı, firması ve ofisi değişse de kâğıt hâlâ aynı yerde durur.\n\
                   Iğdır’dan Ödemiş’e, Çanakkale’den Şırnak’a uzanan yolculuk.\n\
                   fi fı fİ fl ff · ğ Ğ ş Ş ı İ ç Ç ö Ö ü Ü â î û"
                .into(),
            size: 30,
            line_height: 1400,
            y: 595,
        },
        Row {
            id: "figures",
            name: "rakamlar",
            text: figures,
            size: 44,
            line_height: 1000,
            y: 730,
        },
        Row {
            id: "tight",
            name: "sıkı satır",
            text: "İĞNE ŞİŞ ÇÖĞÜŞ\nÜÇ GÜZEL İĞDE".into(),
            size: 80,
            line_height: 1000,
            y: 860,
        },
    ]
}

/// The sheet as an intent document: one `text@1` layer per line, plus the label and footer.
fn document(
    id: &str,
    file: &str,
    font: &[u8],
    rows: &[Row],
    label: &str,
    footer: &str,
) -> Result<String, String> {
    let mut layers = Vec::new();
    for row in rows {
        layers.push(layer(
            row.id,
            &row.text,
            &format!("type.{}", row.id),
            "color.ink",
            row.y,
        ));
    }
    layers.push(layer("label", label, "type.label", "color.quiet", 70));
    layers.push(layer("footer", footer, "type.label", "color.quiet", 1005));
    let mono = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fonts")
        .join(LABEL_FONT);
    let mono = blake3::hash(&std::fs::read(mono).map_err(|e| e.to_string())?).to_hex();
    let mut tokens = String::new();
    for row in rows {
        let _ = write!(
            tokens,
            r#""type.{}": {{ "kind": "type", "font": "face", "size_px": {}, "weight": 400, "tracking_milli_em": 0, "line_height_milli": {}, "source": "document" }},"#,
            row.id, row.size, row.line_height
        );
    }
    let doc = format!(
        r##"{{
  "schema": 1,
  "nodes": {{
    "film": {{
      "kind": "film", "genre": "brand",
      "narrative_contract": "Tasarımcı föye bakar, motor aileyi kendi render'ıyla dizer, aile kütüphaneye girer ya da girmez.",
      "language": "tr",
      "canvas": {{ "width_px": 1920, "height_px": 1080 }},
      "fps": {{ "num": 30, "den": 1 }},
      "background": "color.paper",
      "timing": {{ "mode": "hug" }},
      "arrange": "parallel"
    }},
    {}
  }},
  "constraints": {{}},
  "tokens": {{
    {tokens}
    "type.label": {{ "kind": "type", "font": "mono", "size_px": 20, "weight": 400, "tracking_milli_em": 0, "line_height_milli": 1500, "source": "document" }},
    "color.paper": {{ "kind": "color", "srgb": "#f2efe8", "source": "document" }},
    "color.ink": {{ "kind": "color", "srgb": "#141311", "source": "document" }},
    "color.quiet": {{ "kind": "color", "srgb": "#6b675f", "source": "document" }}
  }},
  "assets": {{
    "face": {{ "kind": "font", "hash": "{}", "note": "{id}: {file}" }},
    "mono": {{ "kind": "font", "hash": "{mono}", "note": "Föy etiketi: JetBrains Mono" }}
  }},
  "locks": {{}}
}}"##,
        layers.join(",\n    "),
        blake3::hash(font).to_hex(),
    );
    Ok(doc)
}

fn layer(id: &str, text: &str, style: &str, color: &str, y: i64) -> String {
    format!(
        r#""{id}": {{
      "kind": "layer", "parent": "film", "order": "{id}", "use": "text@1", "text_role": "texture",
      "timing": {{ "mode": "fixed", "duration": {{ "ms": 30000 }} }},
      "props": {{
        "text": {{ "text": "{}" }}, "style": {{ "token": "{style}" }}, "color": {{ "token": "{color}" }},
        "align": {{ "enum": "start" }}, "x": {{ "px": 120 }}, "y": {{ "px": {y} }}
      }},
      "motions": {{}}, "keyframes": {{}}
    }}"#,
        text.replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
    )
}

/// Two decimals with a decimal comma.
fn decimal(v: f64) -> String {
    format!("{v:.2}").replace('.', ",")
}
