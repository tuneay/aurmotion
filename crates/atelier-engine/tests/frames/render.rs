//! The first frame on the GPU: determinism, what its pixels mean, the PNG.

use atelier_engine::render_frame;
use atelier_render::{Frame, RenderRecord, Renderer, decode};

use crate::{MID_FADE, assets, document};

fn render(frame: i64) -> (Frame, RenderRecord) {
    let mut renderer = Renderer::new().unwrap();
    let out = render_frame(&document(), frame, &assets(), &mut renderer).unwrap();
    (out.frame, out.record)
}

fn pixel(frame: &Frame, x: usize, y: usize) -> [f32; 4] {
    let i = (y * frame.width as usize + x) * 4;
    [
        frame.linear[i],
        frame.linear[i + 1],
        frame.linear[i + 2],
        frame.linear[i + 3],
    ]
}

fn bits(v: &[f32]) -> Vec<u32> {
    v.iter().map(|f| f.to_bits()).collect()
}

/// Three independent renders, each on a fresh instance, adapter and device, give the same
/// bits: the linear frame, the encoded frame and the PNG (`render-mimarisi.md` §12).
#[test]
fn three_independent_renders_are_bit_identical() {
    let runs: Vec<(Frame, Vec<u8>, String)> = (0..3)
        .map(|_| {
            let (frame, record) = render(MID_FADE);
            let png = frame.png().unwrap();
            (frame, png, record.to_json().unwrap())
        })
        .collect();
    let (first, png, record) = &runs[0];
    for (frame, other_png, other_record) in &runs[1..] {
        assert_eq!(bits(&frame.linear), bits(&first.linear));
        assert_eq!(bits(&frame.encoded), bits(&first.encoded));
        assert_eq!(blake3::hash(other_png), blake3::hash(png));
        assert_eq!(other_record, record);
    }
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(dir.join("first-frame.png"), png).unwrap();
    std::fs::write(dir.join("first-frame.render.json"), record).unwrap();
}

#[test]
fn pixels_are_the_documents_colors_composited_in_linear_light() {
    let lin = |[r, g, b]: [u8; 3]| [decode(r), decode(g), decode(b)];
    let (paper, ink, field) = (
        lin([0xf2, 0xef, 0xe8]),
        lin([0x14, 0x13, 0x11]),
        lin([0x2f, 0x4b, 0xd8]),
    );
    let (still, _) = render(0);
    // Corner: the ground. Mark's center: the ink, exactly; coverage there is 1.
    assert_eq!(pixel(&still, 5, 5), [paper[0], paper[1], paper[2], 1.0]);
    assert_eq!(pixel(&still, 640, 360), [ink[0], ink[1], ink[2], 1.0]);
    // Its edge is antialiased: some pixels lie strictly between ink and paper.
    let row = 360 * still.width as usize;
    let between = (0..still.width as usize)
        .map(|x| still.linear[(row + x) * 4])
        .filter(|&r| r > ink[0] && r < paper[0])
        .count();
    assert!(between >= 2, "the mark's edge has {between} partial pixels");

    // Mid fade: dst = field·a + dst·(1 − a), with a the evaluator's opacity.
    let doc = document();
    let scene =
        atelier_eval::evaluate(&doc, &atelier_solver::solve(&doc).unwrap(), MID_FADE).unwrap();
    #[expect(
        clippy::cast_possible_truncation,
        reason = "f32 is the working precision"
    )]
    let a = scene.layers[1].opacity as f32;
    assert!(
        a > 0.5 && a < 1.0,
        "the glide is past half its distance at half its time: {a}"
    );
    let (fade, _) = render(MID_FADE);
    for (x, y, under) in [(5, 5, paper), (640, 360, ink)] {
        let p = pixel(&fade, x, y);
        for c in 0..3 {
            let want = field[c] * a + under[c] * (1.0 - a);
            assert!(
                (p[c] - want).abs() <= 1e-6,
                "({x}, {y}) channel {c}: {} vs {want}",
                p[c]
            );
        }
    }
}

/// A `#RRGGBB` token comes back as the same code value in the 16-bit sRGB output
/// (`render-mimarisi.md` §3, brand color fidelity): `round(v / 257) = c`.
#[test]
fn token_colors_survive_the_round_trip_to_the_png_codes() {
    let (still, _) = render(0);
    let rgb = still.rgb16();
    let code = |x: usize, y: usize| {
        let i = (y * still.width as usize + x) * 3;
        [0, 1, 2].map(|c| (f64::from(rgb[i + c]) / 257.0).round())
    };
    assert_eq!(code(5, 5), [242.0, 239.0, 232.0]);
    assert_eq!(code(640, 360), [20.0, 19.0, 17.0]);
}

#[test]
fn the_png_is_16_bit_rgb_with_an_srgb_chunk() {
    let (frame, _) = render(MID_FADE);
    let png = frame.png().unwrap();
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
    // IHDR: width, height, bit depth 16, color type 2 (RGB).
    assert_eq!(&png[16..20], &1280u32.to_be_bytes());
    assert_eq!(&png[20..24], &720u32.to_be_bytes());
    assert_eq!((png[24], png[25]), (16, 2));
    assert!(png.windows(4).any(|w| w == b"sRGB"));
}
