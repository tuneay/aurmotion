//! Brand color (`render-mimarisi.md` §3, §12; ADR 0041, ADR 0057): the document's color tokens
//! on a card, through the renderer to the PNG codes and through the encoder and a decoder
//! that is not ours to the video's colors.
//!
//! The card is one flat frame per color, in byte order of the codes: the token is the frame's
//! ground, so the path is the renderer's own (sRGB table → compositor → output transform →
//! quantization) and the whole frame is that color, chroma subsampling included.

use std::path::Path;

use atelier_doc::{Document, Srgb, Token};
use atelier_eval::Scene;
use atelier_media::color::{H264_DELTA_E, PRORES_DELTA_E, delta_e2000, hex, rgb};
use atelier_media::{Codec, Encoder, Ffmpeg, Rate, VideoFormat};
use atelier_render::{Assets, Frame, Renderer, compile};
use serde::Serialize;

use crate::EngineError;

/// A card frame's side, px: even, so every chroma layout fits it whole.
pub const CARD: u32 = 64;

/// The document's colors: every color token, every palette's colors, each once, sorted.
#[must_use]
pub fn brand_colors(doc: &Document) -> Vec<Srgb> {
    let mut colors: Vec<Srgb> = doc
        .tokens
        .values()
        .flat_map(|t| match t {
            Token::Color(c) => vec![c.srgb.clone()],
            Token::Palette(p) => p.srgb.clone(),
            _ => Vec::new(),
        })
        .collect();
    colors.sort_by(|a, b| a.as_str().cmp(b.as_str()));
    colors.dedup();
    colors
}

/// One color's card frame on `renderer`.
///
/// # Errors
///
/// The frame does not render.
pub fn card(color: &Srgb, renderer: &mut Renderer) -> Result<Frame, EngineError> {
    let scene = Scene {
        width_px: CARD,
        height_px: CARD,
        frame: 0,
        background: color.clone(),
        layers: Vec::new(),
        clips: Vec::new(),
        // The card is the color as the codec carries it: no film's grain over it.
        grain: None,
    };
    let graph = compile(&scene, &Assets::new()).map_err(EngineError::Render)?;
    renderer.render(&graph).map_err(EngineError::Render)
}

/// A color's code, `0xRRGGBB`.
#[must_use]
pub fn code(color: &Srgb) -> u32 {
    u32::from_str_radix(color.as_str().trim_start_matches('#'), 16).unwrap_or(0)
}

/// One color through one output.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct BrandColor {
    /// The token's color, `#rrggbb`.
    pub token: String,
    /// The color shown, `#rrggbb` (8-bit, rounded).
    pub shown: String,
    /// CIEDE2000 between the two.
    pub delta_e: f64,
}

/// The PNG's codes against the tokens: each card's center pixel, rounded to 8 bits.
#[must_use]
pub fn png_codes(cards: &[(Srgb, Frame)]) -> Vec<BrandColor> {
    cards
        .iter()
        .map(|(color, frame)| {
            let rgb16 = frame.rgb16();
            let i = 3 * ((CARD / 2) * CARD + CARD / 2) as usize;
            let back = (0..3).fold(0u32, |acc, c| {
                (acc << 8) | ((u32::from(rgb16[i + c]) + 128) / 257)
            });
            BrandColor {
                token: color.as_str().to_owned(),
                shown: format!("#{back:06x}"),
                delta_e: delta_e2000(hex(code(color)), hex(back)),
            }
        })
        .collect()
}

/// Whether a color passes in `output`: the PNG holds the 8-bit code, ProRes stays under 0.5
/// and holds the code, H.264 within 8 bits' measured bound (ADR 0041).
#[must_use]
pub fn passes(output: Option<Codec>, c: &BrandColor) -> bool {
    match output {
        None => c.shown == c.token,
        Some(Codec::ProRes422Hq) => c.delta_e < PRORES_DELTA_E && c.shown == c.token,
        Some(Codec::H264) => c.delta_e <= H264_DELTA_E,
    }
}

/// The cards as a `codec` video at `out`, one frame per color at `rate`, decoded by libavcodec;
/// each frame's center as the tags say it is meant.
///
/// # Errors
///
/// The encoder or the decoder failed.
pub fn video_colors(
    cards: &[(Srgb, Frame)],
    ffmpeg: &Ffmpeg,
    codec: Codec,
    rate: Rate,
    out: &Path,
) -> Result<Vec<BrandColor>, EngineError> {
    let format = VideoFormat {
        width: CARD,
        height: CARD,
        rate,
        codec,
    };
    let mut encoder = Encoder::start(ffmpeg, format, out).map_err(EngineError::Media)?;
    for (_, frame) in cards {
        encoder.push(&frame.rgb16()).map_err(EngineError::Media)?;
    }
    encoder.finish().map_err(EngineError::Media)?;
    let layout = codec.layout();
    let mut decoder = ffmpeg
        .decoder(out, layout)
        .map_err(EngineError::Media)?
        .sized(CARD, CARD);
    let (cw, ch) = layout.chroma_size(CARD, CARD);
    let mut shown = Vec::new();
    for (color, _) in cards {
        let planes = decoder
            .next_frame()
            .map_err(EngineError::Media)?
            .ok_or_else(|| EngineError::Frames("the card decodes short".into()))?;
        let (x, y) = (CARD as usize / 2, CARD as usize / 2);
        let cy = if ch == CARD { y } else { y / 2 };
        let c = cy * cw as usize + x / 2;
        let got = rgb(
            planes.y[y * CARD as usize + x],
            planes.cb[c],
            planes.cr[c],
            layout.bits(),
        );
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "rounded and clamped to a byte"
        )]
        let back = got.iter().fold(0u32, |acc, v| {
            (acc << 8) | (v * 255.0).round().clamp(0.0, 255.0) as u32
        });
        shown.push(BrandColor {
            token: color.as_str().to_owned(),
            shown: format!("#{back:06x}"),
            delta_e: delta_e2000(hex(code(color)), got),
        });
    }
    Ok(shown)
}
