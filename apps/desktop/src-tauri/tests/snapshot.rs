//! The surface and the child windows, drawn offscreen as the app draws them (ADR 0072, ADR
//! 0073), with the director moment run on real frame hashes: a director's critique of
//! `first-frame.json` is applied through the operation log, every frame of both states is
//! rendered and hashed, and the proof says which frames changed. The snapshots are written to
//! `ATELIER_SNAPSHOT_DIR` when it is set, for the report. Runs on the main thread (its own
//! `main`): the child windows are `AppKit` views. Needs a GPU.

#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
fn main() {
    macos::run();
}

#[cfg(target_os = "macos")]
#[expect(
    clippy::unwrap_used,
    clippy::print_stdout,
    reason = "a test's own main: a panic is a failure, the lines are its report"
)]
mod macos {
    use std::collections::BTreeSet;
    use std::path::{Path, PathBuf};
    use std::sync::Arc;

    use atelier_desktop::bridge::DocumentView;
    use atelier_desktop::draw::{
        CanvasView, Film, Ground, Selection, TimelineView, Tool, View, What,
    };
    use atelier_desktop::engine::{Opened, layer_bounds};
    use atelier_desktop::layout::{Panels, Scale, Size};
    use atelier_desktop::present::to_8bit;
    use atelier_desktop::session::{Phase, Session};
    use atelier_desktop::snapshot::{self, Image, Window};
    use atelier_doc::{Document, Fps, StateHash, parse_document};
    use atelier_engine::render_frame;
    use atelier_render::{Assets, Renderer};
    use atelier_tokens::{DARK, LIGHT, Palette};

    const FIRST: &[u8] =
        include_bytes!("../../../../crates/atelier-engine/tests/frames/first-frame.json");
    const SPARKLE: &[u8] =
        include_bytes!("../../../../crates/atelier-engine/tests/frames/sparkle.svg");
    const CRITIQUE: &str = include_str!("../../examples/first-frame.critiques.json");

    fn out(name: &str) -> Option<PathBuf> {
        std::env::var_os("ATELIER_SNAPSHOT_DIR").map(|d| Path::new(&d).join(name))
    }

    fn opened(doc: &Document) -> Opened {
        let solution = atelier_solver::solve(doc).unwrap();
        let view = DocumentView::of(
            doc,
            &solution,
            Path::new("first-frame.json"),
            &BTreeSet::new(),
        )
        .unwrap();
        let canonical = atelier_doc::canonical_bytes(doc).unwrap();
        Opened {
            generation: 1,
            doc: Arc::new(doc.clone()),
            state: StateHash::of(&canonical),
            supplied: BTreeSet::new(),
            frames: view.film.first_frame..view.film.end_frame,
            view,
            fps: Fps { num: 30, den: 1 },
            width: 1280,
            height: 720,
            beats: Vec::new(),
            found: Vec::new(),
            open_ms: 0.0,
            notes: None,
            provided: Vec::new(),
        }
    }

    /// The surface at frame `n` of the session's state, in `palette`.
    fn draw(
        renderer: &mut Renderer,
        assets: &Assets,
        s: &Session,
        n: i64,
        palette: &'static Palette,
        moment: &atelier_desktop::session::MomentView,
        hover: Option<What>,
    ) -> (Image, Vec<u16>) {
        let made = render_frame(&s.doc, n, assets, renderer).unwrap();
        let texture = made.frame.texture(renderer.gpu()).unwrap();
        let codes = made.frame.rgba16();
        let ink = s.selected.as_ref().and_then(|id| {
            layer_bounds(&s.doc, n, assets)
                .unwrap()
                .into_iter()
                .find(|l| &l.id == id)
                .map(|l| l.rect)
        });
        let markers: Vec<_> = s.markers().into_iter().map(|(_, m)| m).collect();
        let band = s.band(moment.glow);
        let drawn = s.drawn(moment.moved);
        let timecode = atelier_desktop::time::timecode(n, s.fps);
        let clock = atelier_desktop::time::clock(n, s.fps);
        let duration = s.view.film.duration.clone();
        let view = View {
            window: Size {
                width: 1200.0,
                height: 760.0,
            },
            scale: 2.0,
            palette,
            shadow: atelier_desktop::draw::popover(palette),
            film: Some(Film {
                width: 1280,
                height: 720,
                texture: Some(&texture),
            }),
            compare: None,
            panels: Panels::BOTH,
            canvas: CanvasView {
                ground: Ground::Black,
                tool: Tool::Select,
                // Pixel for pixel: the film's codes are checked where nothing covers them.
                zoom: Some(Scale::Up(1)),
                pan: [0, 0],
                selection: ink.map(|ink| Selection {
                    ink,
                    handles: s
                        .selected
                        .as_deref()
                        .and_then(|id| s.grip(id))
                        .is_some_and(|g| g.size.is_some()),
                }),
                caret: None,
            },
            timeline: TimelineView {
                playhead: atelier_desktop::time::float(n),
                first: s.frames.start,
                end: s.frames.end,
                fps: s.fps,
                beats: &s.beats,
                timecode: &timecode,
                duration: &duration,
                clock: &clock,
                tracks: &s.tracks,
                drawn: &drawn,
                selected: s.selected.as_deref(),
                key: s.key_index(),
                markers: &markers,
                band: band.as_ref(),
                think: moment.think,
                role_tints: true,
                scroll: 0.0,
            },
            hover,
            focus: false,
            measure: &snapshot::measure,
        };
        let gpu = renderer.gpu();
        let image = snapshot::surface(&gpu.device, &gpu.queue, &view).unwrap();
        (image, codes)
    }

    fn pixel(image: &Image, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * image.width + x) * 4) as usize;
        [
            image.rgba[i],
            image.rgba[i + 1],
            image.rgba[i + 2],
            image.rgba[i + 3],
        ]
    }

    /// Renders every frame of the states the proof needs and hands their hashes to the session.
    fn prove(renderer: &mut Renderer, assets: &Assets, s: &mut Session) -> usize {
        let frames = s.proof_frames();
        let docs = s.docs.clone();
        for (state, n) in &frames {
            let made = render_frame(&docs[state], *n, assets, renderer).unwrap();
            s.hashed(*state, *n, made.frame.hash());
        }
        frames.len()
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one story: before, the moment, the proof, the windows"
    )]
    pub(super) fn run() {
        let mut renderer = Renderer::new().unwrap();
        let mut assets = Assets::new();
        assets.insert(SPARKLE.to_vec());
        let doc = parse_document(FIRST).unwrap();
        let o = opened(&doc);
        let critiques =
            atelier_doc::from_value(&atelier_doc::parse(CRITIQUE.as_bytes()).unwrap()).unwrap();
        let mut s = Session::open(&o, Path::new("first-frame.json"), critiques, None).unwrap();
        s.select(Some("mark".into()));

        // Before: the director's marker on the ruler, the mark selected.
        let still = atelier_desktop::session::MomentView::default();
        let (before, codes) = draw(
            &mut renderer,
            &assets,
            &s,
            30,
            &DARK,
            &still,
            Some(What::Tool(Tool::Hand)),
        );
        // The film is untouched where nothing is drawn over it: at one to one, the pixel is the
        // engine's code, rounded to 8 bits (ADR 0068).
        let (sx, sy) = (524 + 40, 190 + 40);
        let texel = ((40 * 1280 + 40) * 4) as usize;
        let want = [
            to_8bit(codes[texel]),
            to_8bit(codes[texel + 1]),
            to_8bit(codes[texel + 2]),
            255,
        ];
        assert_eq!(
            pixel(&before, sx, sy),
            want,
            "the film's pixel is the engine's code"
        );
        if let Some(p) = out("surface-before.png") {
            snapshot::write_png(&p, &before).unwrap();
        }

        // The director moment, on real hashes.
        assert!(s.apply(0, false, 0.0));
        let think = s.tick_moment(0.221 + 0.35).unwrap();
        assert!(think.think.is_some());
        let (thinking, _) = draw(&mut renderer, &assets, &s, 30, &DARK, &think, None);
        if let Some(p) = out("surface-think.png") {
            snapshot::write_png(&p, &thinking).unwrap();
        }
        let start = s.state;
        let moving = s.tick_moment(0.221 + 0.7 + 0.2).unwrap();
        assert_ne!(s.state, start, "the critique's fix is a record of the log");
        let (moved, _) = draw(&mut renderer, &assets, &s, 30, &DARK, &moving, None);
        if let Some(p) = out("surface-move.png") {
            snapshot::write_png(&p, &moved).unwrap();
        }
        let _ = s.tick_moment(0.221 + 0.7 + 0.697 + 0.01).unwrap();
        assert_eq!(s.moment.as_ref().unwrap().phase, Phase::Proving);
        let hashed = prove(&mut renderer, &assets, &mut s);
        assert_eq!(hashed, 60 + 72, "every frame of both states");
        let proof = s.last.as_ref().unwrap().proof.clone().unwrap();
        // The field lasts 1000 ms: its entry is the same, so frames 0–59 keep their bits; the
        // film is 12 frames longer, the held color.
        assert_eq!(
            (proof.changed, proof.unchanged, proof.mismatched),
            (12, 60, 0),
            "{proof:?}"
        );
        assert_eq!(proof.ranges, vec![60..72]);
        let glow = s.tick_moment(2.0).unwrap();
        assert_eq!(glow.glow, Some(1.0));
        let (glowing, _) = draw(&mut renderer, &assets, &s, 30, &DARK, &glow, None);
        if let Some(p) = out("surface-glow.png") {
            snapshot::write_png(&p, &glowing).unwrap();
        }
        let done = s.tick_moment(10.0).unwrap();
        assert!(s.moment.is_none());
        for (palette, name) in [
            (&DARK, "surface-proof-dark.png"),
            (&LIGHT, "surface-proof-light.png"),
        ] {
            let (after, _) = draw(
                &mut renderer,
                &assets,
                &s,
                45,
                palette,
                &done,
                Some(What::Clip(1)),
            );
            if let Some(p) = out(name) {
                snapshot::write_png(&p, &after).unwrap();
            }
        }

        // The child windows in both themes.
        let windows = [
            ("card", Window::Card {
                director: true,
                body: "Film, renk alanının girişi biter bitmez kesiliyor: son renk hiç tutulmuyor. Alanı 1000 ms'ye uzat; renk 2,0 sn'de oturur, 400 ms tutulur.".into(),
                apply: Some("Uygula".into()),
                try_branch: Some("Dal olarak dene".into()),
            }),
            ("tip", Window::Tip("Seç".into())),
            ("menu", Window::Menu(vec![
                ("checker".into(), "Dama".into(), false),
                ("black".into(), "Siyah".into(), true),
                ("white".into(), "Beyaz".into(), false),
                ("gray".into(), "%18 gri".into(), false),
            ])),
            ("palette", Window::Palette(vec![
                ("card:0".into(), "Film, renk alanının girişi biter bitmez kesiliyor: son renk hiç tutulmuyor.".into(), "Öneriler", "sparkle", &[]),
                ("undo".into(), "Geri al".into(), "Düzenle", "undo", &["⌘", "Z"]),
                ("play".into(), "Oynat".into(), "Oynat", "play", &["␣"]),
                ("start".into(), "Başa dön".into(), "Oynat", "start", &["↖"]),
                ("tints".into(), "Rol tonlarını kapat".into(), "Görünüm", "media", &[]),
                ("fit".into(), "Sığdır".into(), "Görünüm", "search", &["⌘", "0"]),
            ])),
        ];
        for (palette, theme) in [(&DARK, "dark"), (&LIGHT, "light")] {
            for (name, w) in &windows {
                let png = snapshot::window(w, palette).unwrap();
                assert!(png.len() > 1000, "{name} {theme}: {} bytes", png.len());
                if let Some(p) = out(&format!("{name}-{theme}.png")) {
                    std::fs::write(p, png).unwrap();
                }
            }
        }
        println!(
            "snapshot: surface and {} child windows drawn; proof 12 changed, 60 equal, 0 outside",
            windows.len() * 2
        );
    }
}
