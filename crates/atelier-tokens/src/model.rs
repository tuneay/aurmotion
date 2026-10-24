//! Token value types. The values themselves are generated into `lib.rs` from
//! `packages/tokens/tokens.json`; this file is written by hand.

use std::f64::consts::PI;

/// An OKLCH color with straight alpha (`docs/tasarim-sistemi.md` §5).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Oklch {
    /// Perceptual lightness, 0–1.
    pub l: f32,
    /// Chroma.
    pub c: f32,
    /// Hue in degrees.
    pub h: f32,
    /// Straight alpha, 0–1.
    pub alpha: f32,
}

impl Oklch {
    /// A color from its OKLCH components and alpha.
    #[must_use]
    pub const fn new(l: f32, c: f32, h: f32, alpha: f32) -> Self {
        Self { l, c, h, alpha }
    }

    /// Linear sRGB components of the opaque color, unclamped (Ottosson's `OKLab` matrices).
    #[must_use]
    pub fn to_linear_srgb(self) -> [f64; 3] {
        let lightness = f64::from(self.l);
        let chroma = f64::from(self.c);
        let hue = f64::from(self.h) * PI / 180.0;
        let a_axis = chroma * hue.cos();
        let b_axis = chroma * hue.sin();
        let l_root = lightness + 0.396_337_777_4 * a_axis + 0.215_803_757_3 * b_axis;
        let m_root = lightness - 0.105_561_345_8 * a_axis - 0.063_854_172_8 * b_axis;
        let s_root = lightness - 0.089_484_177_5 * a_axis - 1.291_485_548 * b_axis;
        let long = l_root.powi(3);
        let medium = m_root.powi(3);
        let short = s_root.powi(3);
        [
            4.076_741_662_1 * long - 3.307_711_591_3 * medium + 0.230_969_929_2 * short,
            -1.268_438_004_6 * long + 2.609_757_401_1 * medium - 0.341_319_396_5 * short,
            -0.004_196_086_3 * long - 0.703_418_614_7 * medium + 1.707_614_701 * short,
        ]
    }

    /// sRGB-encoded components of the opaque color, clamped to 0–1.
    #[must_use]
    pub fn to_srgb(self) -> [f64; 3] {
        self.to_linear_srgb()
            .map(|channel| encode(channel.clamp(0.0, 1.0)))
    }

    /// This color over an opaque background, blended in sRGB-encoded space as CSS does.
    #[must_use]
    pub fn over(self, background: Self) -> [f64; 3] {
        let alpha = f64::from(self.alpha);
        let top = self.to_srgb();
        let bottom = background.to_srgb();
        [0, 1, 2].map(|i| top[i] * alpha + bottom[i] * (1.0 - alpha))
    }
}

/// An sRGB color with 8-bit components: the user-selectable canvas backgrounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Srgb8 {
    /// Red.
    pub r: u8,
    /// Green.
    pub g: u8,
    /// Blue.
    pub b: u8,
}

impl Srgb8 {
    /// A color from its 8-bit components.
    #[must_use]
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// sRGB-encoded components, 0–1.
    #[must_use]
    pub fn to_srgb(self) -> [f64; 3] {
        [self.r, self.g, self.b].map(|channel| f64::from(channel) / 255.0)
    }
}

fn encode(linear: f64) -> f64 {
    if linear <= 0.003_130_8 {
        12.92 * linear
    } else {
        1.055 * linear.powf(1.0 / 2.4) - 0.055
    }
}

fn decode(encoded: f64) -> f64 {
    if encoded <= 0.040_45 {
        encoded / 12.92
    } else {
        ((encoded + 0.055) / 1.055).powf(2.4)
    }
}

/// WCAG 2 relative luminance of sRGB-encoded components.
#[must_use]
pub fn relative_luminance(srgb: [f64; 3]) -> f64 {
    let [red, green, blue] = srgb.map(decode);
    0.2126 * red + 0.7152 * green + 0.0722 * blue
}

/// WCAG 2 contrast ratio between two sRGB-encoded colors, 1–21.
#[must_use]
pub fn contrast_ratio(first: [f64; 3], second: [f64; 3]) -> f64 {
    let a = relative_luminance(first);
    let b = relative_luminance(second);
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// A font the operating system resolves. No font file ships with the app (ADR 0024).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SystemFont {
    /// The system UI font: SF Pro on macOS.
    Ui,
    /// The system monospaced font: SF Mono on macOS.
    Monospace,
}

/// One step of the type scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypeStyle {
    /// Which system font.
    pub font: SystemFont,
    /// Font size in pixels.
    pub size: f32,
    /// Line height in pixels.
    pub line_height: f32,
    /// Font weight, 100–900.
    pub weight: u16,
    /// Letter spacing in pixels, from Apple's tracking table for the size.
    pub tracking: f32,
}

/// A spring in Apple's perceptual model (`docs/mimari.md` §3.2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    /// Perceptual duration T in seconds.
    pub response: f32,
    /// Bounce b, 0 for none.
    pub bounce: f32,
}

impl Spring {
    /// Stiffness for a unit mass: (2π / T)².
    #[must_use]
    pub fn stiffness(self) -> f64 {
        (2.0 * PI / f64::from(self.response)).powi(2)
    }

    /// Damping for a unit mass: (1 − b) · 4π / T.
    #[must_use]
    pub fn damping(self) -> f64 {
        (1.0 - f64::from(self.bounce)) * 4.0 * PI / f64::from(self.response)
    }
}

/// How a UI change moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Motion {
    /// No animation.
    Instant,
    /// A spring.
    Spring(Spring),
    /// A cubic Bézier over a fixed duration.
    Bezier {
        /// Control points x1, y1, x2, y2.
        curve: [f32; 4],
        /// Duration in milliseconds.
        ms: u32,
    },
    /// A held state before the next step.
    Hold {
        /// Duration in milliseconds.
        ms: u32,
    },
}

/// One layer of a box shadow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shadow {
    /// Horizontal offset in pixels.
    pub x: f32,
    /// Vertical offset in pixels.
    pub y: f32,
    /// Blur radius in pixels.
    pub blur: f32,
    /// Spread in pixels.
    pub spread: f32,
    /// Color.
    pub color: Oklch,
}
