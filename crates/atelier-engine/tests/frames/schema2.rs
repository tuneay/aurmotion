//! Schema 2's three fields as the engine reads them (3.3b, ADR 0095):
//! - **Positions** from the spatial solution (ADR 0088): `space-frame.json` lays out a title, a
//!   subtitle, a label and a mark with `align` and `gap`; every reader of a layer's place reads
//!   the solved rest, a motion adds to it.
//! - **Shutter** from `film.shutter` (ADR 0070): the squares slide 40 px a frame under the
//!   document's angle.
//! - **Film grain** from `film.grain` (ADR 0049): over the whole frame, before the output
//!   transform, in P6's unit; with a layer's grain it adds as independent noise.
//!
//! A document without them renders as it did, bit for bit: the golden set. Three frames that
//! carry them join it (`space`, `shutter`, `grain`). Measurements: `target/tmp/schema2-*.txt`.

use std::fmt::Write as _;

use atelier_doc::{
    AlignConstraint, Constraint, Description, Document, Film, Id, Node, PropValue, SpaceAnchor,
    parse_document,
};
use atelier_engine::exposure::{Shutter, frame_graph};
use atelier_engine::gate::{Bands, EDGE_MAX, EDGE_MEAN, bands, edge_error, gradient_runs};
use atelier_engine::reference::reference;
use atelier_engine::{render_frame, render_frame_with};
use atelier_media::{Codec, Encoder, Ffmpeg, Rate, VideoFormat};
use atelier_render::{Assets, Frame, Renderer};
use atelier_solver::SPACE_TICKS_PER_PX;

use crate::gates::tmp;

const SPACE: &[u8] = include_bytes!("space-frame.json");

/// `space-frame.json` and its assets, Fraunces and the sparkle.
pub(crate) fn space() -> (Document, Assets) {
    (parse_document(SPACE).unwrap(), crate::primitives::assets())
}

/// The subtitle's exit (T69) runs over frames [48, 60): frame 55 is in it.
pub(crate) const SPACE_EXIT: i64 = 55;

/// `doc` in schema 2 with its film changed by `f`.
fn with_film(mut doc: Document, f: impl FnOnce(&mut Film)) -> Document {
    doc.schema = 2;
    let Some(Node::Film(film)) = doc.nodes.get_mut("film") else {
        panic!("no film");
    };
    f(film);
    doc
}

/// `doc` with every position the spatial solution places written as its parameter, and no
/// spatial constraint: the same layout as literals.
fn written(doc: &Document) -> Document {
    let solution = atelier_solver::solve(doc).unwrap();
    let mut twin = doc.clone();
    for (anchor, ticks) in solution.space_anchors() {
        let (node, axis) = anchor.split_once('.').unwrap();
        if node == "film" {
            continue;
        }
        assert_eq!(
            ticks % SPACE_TICKS_PER_PX,
            0,
            "{anchor} lies between pixels"
        );
        let Some(Node::Layer(layer)) = twin.nodes.get_mut(node) else {
            panic!("{anchor}");
        };
        let px = i64::try_from(ticks / SPACE_TICKS_PER_PX).unwrap();
        layer
            .props
            .insert(Id::new(axis).unwrap(), PropValue::Px(px));
    }
    twin.constraints
        .retain(|_, c| !matches!(c, Constraint::Align(_) | Constraint::Gap(_)));
    twin
}

/// `doc` in schema 2 with every written, unkeyframed position placed instead by an `align` from
/// the canvas's left or top line, and its parameter set to 0, which the `align` overrides.
fn placed(doc: &Document) -> Document {
    let mut twin = doc.clone();
    twin.schema = 2;
    for (id, node) in &doc.nodes {
        let Node::Layer(layer) = node else {
            continue;
        };
        for (axis, line) in [("x", "film.left"), ("y", "film.top")] {
            let Some(&PropValue::Px(n)) = layer.props.get(axis) else {
                continue;
            };
            if layer
                .keyframes
                .values()
                .any(|k| k.property.as_str() == axis)
            {
                continue;
            }
            let Some(Node::Layer(mine)) = twin.nodes.get_mut(id.as_str()) else {
                unreachable!();
            };
            mine.props.insert(Id::new(axis).unwrap(), PropValue::Px(0));
            twin.constraints.insert(
                Id::new(format!("placed_{id}_{axis}")).unwrap(),
                Constraint::Align(AlignConstraint {
                    from: SpaceAnchor::new(line).unwrap(),
                    to: SpaceAnchor::new(format!("{id}.{axis}")).unwrap(),
                    delta_px: n,
                    cause: Description::new("Konum yazılan değerden değil, kısıttan gelir")
                        .unwrap(),
                }),
            );
        }
    }
    twin
}

fn hash(doc: &Document, assets: &Assets, frame: i64, renderer: &mut Renderer) -> String {
    render_frame(doc, frame, assets, renderer)
        .unwrap()
        .frame
        .hash()
        .to_string()
}

/// Every scene of `a` and `b` over their film's frames is the same.
fn same_scenes(a: &Document, b: &Document) -> usize {
    let (sa, sb) = (
        atelier_solver::solve(a).unwrap(),
        atelier_solver::solve(b).unwrap(),
    );
    let frames = atelier_engine::film_frames(a).unwrap();
    assert_eq!(frames, atelier_engine::film_frames(b).unwrap());
    for frame in frames.clone() {
        assert_eq!(
            atelier_eval::evaluate(a, &sa, frame).unwrap(),
            atelier_eval::evaluate(b, &sb, frame).unwrap(),
            "frame {frame}"
        );
    }
    frames.count()
}

/// The solver places `space-frame.json` as its constraints say, and the frames are those of
/// the same layout written as literals: the scenes on every frame, the pixels on the rest
/// frame and in the subtitle's exit.
#[test]
fn a_layout_written_as_intent_draws_as_its_literals() {
    let (doc, assets) = space();
    let solution = atelier_solver::solve(&doc).unwrap();
    let px = |a: &str| {
        let r = solution.px(a).unwrap();
        assert_eq!(r.den, 1, "{a}");
        r.num
    };
    // 1280 × 720: center (640, 360), title-safe insets 64 and 36.
    assert_eq!((px("title.x"), px("title.y")), (640, 320));
    assert_eq!((px("subtitle.x"), px("subtitle.y")), (640, 410));
    // The label's written x 20 is pushed to the safe line; its y sits 32 below it.
    assert_eq!((px("label.x"), px("label.y")), (64, 68));
    assert_eq!((px("mark.x"), px("mark.y")), (1156, 624));
    let literal = written(&doc);
    let frames = same_scenes(&doc, &literal);
    let mut renderer = Renderer::new().unwrap();
    for frame in [0, SPACE_EXIT] {
        assert_eq!(
            hash(&doc, &assets, frame, &mut renderer),
            hash(&literal, &assets, frame, &mut renderer),
            "frame {frame}"
        );
    }
    let scene = atelier_eval::evaluate(&doc, &solution, SPACE_EXIT).unwrap();
    let subtitle = scene
        .layers
        .iter()
        .find(|l| l.id.as_str() == "subtitle")
        .unwrap();
    assert!(subtitle.transform.translate[0] < 640.0, "the exit moves it");
    let _ = std::fs::write(
        tmp().join("schema2-space.txt"),
        format!("space-frame.json: {frames} frames, the same scenes as its literals\n"),
    );
}

/// Telemetry reads the layout where the solver placed it (A3.2's `evaluate_layers`): the
/// telemetry of `space-frame.json` and the critiques of the L1 rules are its literal twin's,
/// exactly. Neither the shutter nor the grain reaches it: the same film under both reads the
/// same.
#[test]
fn telemetry_reads_the_placed_layout() {
    use atelier_perception::{analyze::analyze, rules::check, sample::telemetry};
    let (doc, _) = space();
    let mut sampled = atelier_perception::sample::Assets::new();
    sampled.insert(crate::text::font());
    sampled.insert(include_bytes!("sparkle.svg").to_vec());
    let read = |doc: &Document| {
        let solution = atelier_solver::solve(doc).unwrap();
        let t = telemetry(doc, &solution, &sampled).unwrap();
        let critiques = check(&t, &analyze(&t));
        (t, critiques)
    };
    let (placed, critiques) = read(&doc);
    assert_eq!((placed.clone(), critiques.clone()), read(&written(&doc)));
    let label = placed.element("label").unwrap().at(0).unwrap();
    assert_eq!((label.x, label.y), (64.0, 68.0));
    let exposed = with_film(doc, |f| {
        f.shutter = Some(atelier_doc::Shutter {
            angle_mdeg: 180_000,
        });
        f.grain = Some(atelier_doc::Grain {
            sigma_milli: 770,
            seed: 7,
        });
    });
    assert_eq!((placed, critiques), read(&exposed));
}

/// Every position of A3.3's film and of `burst@1`'s, placed by `align` with its parameter 0:
/// every scene is the literal film's, and so is every golden frame's hash. Every reader of a
/// place (text, mark, word swap, iris, focus and its handles, cursor, a bridge's source, a
/// collapse's target, a code primitive's logic) reads the solved rest.
#[test]
fn every_reader_of_a_place_reads_the_solved_rest() {
    let doc = crate::primitives::document();
    let twin = placed(&doc);
    assert!(twin.constraints.len() > doc.constraints.len() + 40);
    let mut report = format!("A3.3's film: {} frames", same_scenes(&doc, &twin));
    let burst = crate::burst::document();
    let _ = write!(
        report,
        ", burst@1's: {} frames, the same scenes as placed",
        same_scenes(&burst, &placed(&burst))
    );
    let assets = crate::primitives::assets();
    let mut renderer = Renderer::new().unwrap();
    for (name, frame) in crate::primitives::FRAMES {
        assert_eq!(
            hash(&doc, &assets, frame, &mut renderer),
            hash(&twin, &assets, frame, &mut renderer),
            "{name} {frame}"
        );
    }
    let _ = writeln!(report, "; the twelve golden frames' hashes the same");
    std::fs::write(tmp().join("schema2-placed.txt"), &report).unwrap();
}

/// The squares sliding 40 px a frame (`crate::blur`), in schema 2 under `angle_mdeg`.
pub(crate) fn shuttered(angle_mdeg: i64) -> (Document, Assets) {
    let (doc, assets) = crate::blur::sliding(1200);
    let doc = with_film(doc, |f| {
        f.shutter = Some(atelier_doc::Shutter { angle_mdeg });
    });
    (doc, assets)
}

/// The frame of the shutter's golden: 40 px a frame, in the slide.
pub(crate) const SHUTTERED: i64 = 12;

/// The document's shutter opens the frame: at 180 000 mdeg it is ADR 0070's 180° bit for bit,
/// at 172 800 the ramp is `v · 172.8 / 360` wide and passes the edge gate; three renders agree,
/// and the render record names the angle. Without `film.shutter` the frame is closed.
#[test]
fn the_documents_shutter_opens_the_frame() {
    let mut renderer = Renderer::new().unwrap();
    let (plain, assets) = crate::blur::sliding(1200);
    let closed = render_frame(&plain, SHUTTERED, &assets, &mut renderer).unwrap();
    assert_eq!(closed.record.shutter, "closed");
    let (half, _) = shuttered(180_000);
    let open = render_frame(&half, SHUTTERED, &assets, &mut renderer).unwrap();
    let measured = render_frame_with(&plain, SHUTTERED, &assets, &mut renderer, Shutter::HALF)
        .unwrap()
        .frame;
    assert_eq!(open.frame.hash(), measured.hash());
    assert_ne!(open.frame.hash(), closed.frame.hash());
    assert_eq!(open.record.shutter, "180.000°, centered on the frame");

    let (odd, _) = shuttered(172_800);
    let solution = atelier_solver::solve(&odd).unwrap();
    let graph = frame_graph(&odd, &solution, SHUTTERED, &assets).unwrap();
    let frames: Vec<Frame> = (0..3).map(|_| renderer.render(&graph).unwrap()).collect();
    assert!(frames.windows(2).all(|p| p[0].hash() == p[1].hash()));
    let n = crate::blur::instants(&graph);
    let expected = 40.0 * 172.8 / 360.0;
    let ramp = crate::blur::ramp_width(&crate::blur::coverage_row(&frames[0], 300));
    let e = edge_error(&frames[0], &reference(&graph));
    let record = renderer.record(&graph);
    let report = format!(
        "172.8° at 40 px a frame: {n} instants; ramp {ramp:.2} px for {expected:.2}; edge linear \
         mean {:.5} max {:.5}; record: {}\n",
        e.linear_mean, e.linear_max, record.shutter
    );
    std::fs::write(tmp().join("schema2-shutter.txt"), &report).unwrap();
    assert_eq!(
        u32::try_from(n).unwrap(),
        atelier_engine::exposure::instants(expected)
    );
    assert!((ramp / expected - 1.0).abs() < 0.05, "{report}");
    assert!(
        e.linear_mean <= EDGE_MEAN && e.linear_max <= EDGE_MAX,
        "{report}"
    );
    assert_eq!(record.shutter, "172.800°, centered on the frame");
}

/// `grain-frame.json`'s ground in one `palette` color with its own grain `layer` (thousandths,
/// `grain_gradient@2`'s unit), in schema 2 under the film's grain `film` (thousandths of P6's
/// unit; none for 0), both seeded 7.
fn ground(palette: &str, layer: u32, film: i64) -> Document {
    let doc = crate::shader::film(layer, 0, palette);
    with_film(doc, |f| {
        f.grain = (film > 0).then_some(atelier_doc::Grain {
            sigma_milli: film,
            seed: 7,
        });
    })
}

/// Rec. 709 luma of the frame's 8-bit codes, in the limited range's 219 codes (P6's unit).
fn luma(frame: &Frame) -> Vec<f64> {
    frame
        .rgb16()
        .as_chunks::<3>()
        .0
        .iter()
        .map(|p| {
            let [r, g, b] = p.map(|v| f64::from(v) / 257.0);
            219.0 / 255.0 * (0.2126 * r + 0.7152 * g + 0.0722 * b)
        })
        .collect()
}

fn mean_sigma(v: &[f64]) -> (f64, f64) {
    #[expect(clippy::cast_precision_loss, reason = "a frame's pixel count")]
    let n = v.len() as f64;
    let mean = v.iter().sum::<f64>() / n;
    (
        mean,
        (v.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n).sqrt(),
    )
}

/// The film's grain is its σ in P6's unit on a mid-gray ground, and about the same on a dark
/// and a light one (constant in coded values); the look metrics read it so; a fresh draw every
/// frame, the same on two renderers; the record names σ and the seed.
#[test]
fn film_grain_is_its_sigma_in_p6s_unit() {
    use atelier_perception::look::{Picture, measure};
    let (mut a, mut b) = (Renderer::new().unwrap(), Renderer::new().unwrap());
    let assets = Assets::new();
    let mut report = String::new();
    for (gray, sigma, within) in [
        ("#808080", 770, 0.03),
        ("#808080", 3800, 0.03),
        ("#202020", 770, 0.15),
        ("#d0d0d0", 770, 0.15),
    ] {
        let doc = ground(&format!(r#"["{gray}"]"#), 0, sigma);
        let frame = render_frame(&doc, 0, &assets, &mut a).unwrap().frame;
        let (mean, got) = mean_sigma(&luma(&frame));
        let want = f64::from(u16::try_from(sigma).unwrap()) / 1000.0;
        let _ = writeln!(
            report,
            "{gray}, σ {sigma}‰: luma mean {mean:.3}, σ {got:.4} codes (limited range), want {want}"
        );
        assert!((got / want - 1.0).abs() < within, "{report}");
    }
    let doc = ground(r##"["#303030", "#c0c0c0"]"##, 0, 770);
    let frame = render_frame(&doc, 0, &assets, &mut a).unwrap();
    let look = measure(&Picture::from_rgb16(
        frame.frame.width as usize,
        frame.frame.height as usize,
        &frame.frame.rgb16(),
    ));
    let read = look.grain().unwrap_or(0.0);
    let _ = writeln!(
        report,
        "gradient, σ 770‰: the look metrics read {read:.4} (P6, ADR 0083), plastic {:.3}",
        look.plastic()
    );
    assert!((read / 0.77 - 1.0).abs() < 0.03, "{report}");
    assert!(look.plastic() < 0.01, "{report}");
    let other = render_frame(&doc, 0, &assets, &mut b).unwrap();
    assert_eq!(frame.frame.hash(), other.frame.hash());
    let next = render_frame(&doc, 1, &assets, &mut a).unwrap();
    assert_ne!(frame.frame.hash(), next.frame.hash());
    assert!(
        frame
            .record
            .grain
            .starts_with("σ 0.770 8-bit luma codes (limited range) on mid gray, seed 7: "),
        "{}",
        frame.record.grain
    );
    // The record leaves as the render worker writes it.
    assert!(frame.record.to_json().unwrap().contains("seed 7"));
    let plain = render_frame(&ground(r##"["#808080"]"##, 0, 0), 0, &assets, &mut a).unwrap();
    assert_eq!(plain.record.grain, "none");
    std::fs::write(tmp().join("schema2-grain.txt"), &report).unwrap();
}

/// A ground with its own grain under the film's, the same seed for both: the two are
/// independent noise, so their σ add in quadrature, `√(a² + b²)`, not `a + b`.
#[test]
fn film_grain_and_a_layers_grain_add_as_independent_noise() {
    let mut renderer = Renderer::new().unwrap();
    let assets = Assets::new();
    let gray = r##"["#808080"]"##;
    // `grain_gradient@2`'s 848 is 0.7694 codes in P6's unit (ADR 0086 §8).
    let mut noise = |doc: &Document| {
        let frame = render_frame(doc, 0, &assets, &mut renderer).unwrap().frame;
        let v = luma(&frame);
        let (mean, sigma) = mean_sigma(&v);
        (v.iter().map(|x| x - mean).collect::<Vec<f64>>(), sigma)
    };
    let (layer, a) = noise(&ground(gray, 848, 0));
    let (film, b) = noise(&ground(gray, 0, 770));
    let (_, both) = noise(&ground(gray, 848, 770));
    #[expect(clippy::cast_precision_loss, reason = "a frame's pixel count")]
    let n = layer.len() as f64;
    let rho = layer.iter().zip(&film).map(|(x, y)| x * y).sum::<f64>() / n / (a * b);
    let quadrature = (a * a + b * b).sqrt();
    let report = format!(
        "layer σ {a:.4}, film σ {b:.4}, correlation {rho:.5}; both {both:.4}: √(a² + b²) = \
         {quadrature:.4}, a + b = {:.4}\n",
        a + b
    );
    std::fs::write(tmp().join("schema2-grain-both.txt"), &report).unwrap();
    assert!(rho.abs() < 0.01, "{report}");
    assert!((both / quadrature - 1.0).abs() < 0.02, "{report}");
}

/// A grained dark ramp keeps no band in 8-bit H.264 (`render-mimarisi.md` §0 rule 6, A2.4's
/// gate): the bands are looked for on the runs of the same ramp without grain.
#[test]
fn a_ramp_under_the_films_grain_keeps_no_band() {
    let ffmpeg = Ffmpeg::system().unwrap();
    let mut renderer = Renderer::new().unwrap();
    let assets = Assets::new();
    let ramp = r##"["#101418", "#2a3440"]"##;
    let plain = render_frame(&ground(ramp, 0, 0), 0, &assets, &mut renderer)
        .unwrap()
        .frame;
    let (w, h) = (plain.width, plain.height);
    let runs = gradient_runs(&plain.rgb16(), w, h);
    assert!(runs.len() > 600, "{} runs", runs.len());
    let doc = ground(ramp, 0, 770);
    let out = tmp().join("schema2-grain.mp4");
    let format = VideoFormat {
        width: w,
        height: h,
        rate: Rate { num: 30, den: 1 },
        codec: Codec::H264,
    };
    let mut encoder = Encoder::start(&ffmpeg, format, &out).unwrap();
    for n in 0..3 {
        let f = render_frame(&doc, n, &assets, &mut renderer).unwrap().frame;
        encoder.push(&f.rgb16()).unwrap();
    }
    encoder.finish().unwrap();
    let mut decoder = ffmpeg
        .decoder(&out, Codec::H264.layout())
        .unwrap()
        .sized(w, h);
    let mut found = Bands::default();
    while let Some(planes) = decoder.next_frame().unwrap() {
        found.add(bands(&planes, &runs));
    }
    let report = format!(
        "dark ramp under the film's grain 770‰, 8-bit H.264: {} runs, {} visible bands\n",
        runs.len(),
        found.visible
    );
    std::fs::write(tmp().join("schema2-banding.txt"), &report).unwrap();
    assert_eq!(found.visible, 0, "{found:?}");
}

/// `text-frame.json` under the film's grain: grain over text, which a layer's grain cannot
/// draw (ADR 0071).
pub(crate) fn grained_text() -> Document {
    let doc = parse_document(crate::text::DOC).unwrap();
    with_film(doc, |f| {
        f.grain = Some(atelier_doc::Grain {
            sigma_milli: 770,
            seed: 7,
        });
    })
}
