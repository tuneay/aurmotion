//! Desktop UI design tokens (ADR 0026): the values the engine uses when it draws the canvas
//! and the timeline, the same values the panels get as TypeScript and CSS.
//!
//! Generated from packages/tokens/tokens.json by scripts/generate.mjs (ADR 0026).
//! Do not edit; run `scripts/check.sh tokens`. The value types are in `model.rs`; the rules
//! the values must meet (WCAG AA contrast, motion bands) are tested in `tests/`.

mod model;

pub use model::{
    Motion, Oklch, Shadow, Spring, Srgb8, SystemFont, TypeStyle, contrast_ratio, relative_luminance,
};

/// The colors of one theme.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    /// Window, sidebar, inspector and timeline: one neutral plane.
    pub frame: Oklch,
    /// Popovers, the command palette, the tool pill and the selected segment.
    pub raised: Oklch,
    /// Primary text and icons.
    pub text: Oklch,
    /// Labels and secondary text.
    pub text_secondary: Oklch,
    /// Hints, units and metadata; still meets WCAG AA on frame and raised.
    pub text_tertiary: Oklch,
    /// Row and control hover.
    pub hover: Oklch,
    /// Selected row and the neutral change band.
    pub selected: Oklch,
    /// Value wells while hovered or edited, segmented control track.
    pub fill: Oklch,
    /// Hairlines: the canvas sheet edge, section and timeline separators.
    pub line: Oklch,
    /// Outlines of secondary buttons and keycaps.
    pub edge: Oklch,
    /// The one primary button per surface.
    pub primary: Oklch,
    /// Text on the primary button.
    pub on_primary: Oklch,
    /// Focus ring and the selected clip outline.
    pub ring: Oklch,
    /// Behind the command palette and other modal surfaces.
    pub scrim: Oklch,
    /// Slider and toggle knobs.
    pub knob: Oklch,
    /// Toggle track when off.
    pub toggle_off: Oklch,
    /// Timeline clip without a role tint.
    pub clip: Oklch,
    /// Selected timeline clip.
    pub clip_selected: Oklch,
    /// Keyframe diamonds; the selected one uses text.
    pub keyframe: Oklch,
    /// Beat grid lines behind the tracks.
    pub beat: Oklch,
    /// Audio waveform bars.
    pub waveform: Oklch,
    /// Kutup gradient start: only where the director works (marker, card light, thinking line, change band).
    pub ai_start: Oklch,
    /// Kutup gradient end.
    pub ai_end: Oklch,
    /// State: passed, saved, the unchanged-frames proof.
    pub ok: Oklch,
    /// State: a lint warning that does not block.
    pub warn: Oklch,
    /// State: a failed quality gate or a rejected operation.
    pub error: Oklch,
    /// Collaborator color 1: avatars, cursors and comment markers.
    pub person_1: Oklch,
    /// Collaborator color 2.
    pub person_2: Oklch,
    /// Collaborator color 3.
    pub person_3: Oklch,
    /// Collaborator color 4.
    pub person_4: Oklch,
    /// Collaborator color 5.
    pub person_5: Oklch,
    /// Collaborator color 6.
    pub person_6: Oklch,
    /// Initials on an avatar or comment marker in any collaborator color.
    pub on_person: Oklch,
    /// Role tint for text clips: almost gray, enough to scan.
    pub role_text: Oklch,
    /// Role tint for shape clips.
    pub role_shape: Oklch,
    /// Role tint for image and video clips.
    pub role_media: Oklch,
    /// Role tint for audio clips and their waveform.
    pub role_audio: Oklch,
    /// Canvas selection inner line and handle fill; the same in both themes, over any film color.
    pub selection_line: Oklch,
    /// Canvas selection outer line and handle edge, so the selection shows on white film too.
    pub selection_halo: Oklch,
    /// Text on the canvas size tag, which sits on selection-line.
    pub selection_text: Oklch,
}

/// Dark theme colors.
pub const DARK: Palette = Palette {
    frame: Oklch::new(0.175, 0.0, 0.0, 1.0),
    raised: Oklch::new(0.215, 0.0, 0.0, 1.0),
    text: Oklch::new(0.96, 0.0, 0.0, 1.0),
    text_secondary: Oklch::new(0.74, 0.0, 0.0, 1.0),
    text_tertiary: Oklch::new(0.62, 0.0, 0.0, 1.0),
    hover: Oklch::new(1.0, 0.0, 0.0, 0.045),
    selected: Oklch::new(1.0, 0.0, 0.0, 0.085),
    fill: Oklch::new(1.0, 0.0, 0.0, 0.06),
    line: Oklch::new(1.0, 0.0, 0.0, 0.085),
    edge: Oklch::new(1.0, 0.0, 0.0, 0.1),
    primary: Oklch::new(0.96, 0.0, 0.0, 1.0),
    on_primary: Oklch::new(0.16, 0.0, 0.0, 1.0),
    ring: Oklch::new(1.0, 0.0, 0.0, 0.55),
    scrim: Oklch::new(0.0, 0.0, 0.0, 0.18),
    knob: Oklch::new(0.98, 0.0, 0.0, 1.0),
    toggle_off: Oklch::new(1.0, 0.0, 0.0, 0.16),
    clip: Oklch::new(1.0, 0.0, 0.0, 0.075),
    clip_selected: Oklch::new(1.0, 0.0, 0.0, 0.13),
    keyframe: Oklch::new(0.74, 0.0, 0.0, 1.0),
    beat: Oklch::new(1.0, 0.0, 0.0, 0.035),
    waveform: Oklch::new(1.0, 0.0, 0.0, 0.22),
    ai_start: Oklch::new(0.88, 0.2, 152.0, 1.0),
    ai_end: Oklch::new(0.84, 0.14, 200.0, 1.0),
    ok: Oklch::new(0.78, 0.15, 155.0, 1.0),
    warn: Oklch::new(0.82, 0.15, 75.0, 1.0),
    error: Oklch::new(0.72, 0.17, 25.0, 1.0),
    person_1: Oklch::new(0.78, 0.12, 30.0, 1.0),
    person_2: Oklch::new(0.78, 0.1, 240.0, 1.0),
    person_3: Oklch::new(0.78, 0.12, 300.0, 1.0),
    person_4: Oklch::new(0.8, 0.12, 350.0, 1.0),
    person_5: Oklch::new(0.82, 0.12, 110.0, 1.0),
    person_6: Oklch::new(0.8, 0.1, 210.0, 1.0),
    on_person: Oklch::new(0.14, 0.0, 0.0, 1.0),
    role_text: Oklch::new(0.34, 0.035, 250.0, 1.0),
    role_shape: Oklch::new(0.36, 0.045, 50.0, 1.0),
    role_media: Oklch::new(0.34, 0.035, 300.0, 1.0),
    role_audio: Oklch::new(0.34, 0.035, 160.0, 1.0),
    selection_line: Oklch::new(1.0, 0.0, 0.0, 1.0),
    selection_halo: Oklch::new(0.0, 0.0, 0.0, 0.55),
    selection_text: Oklch::new(0.14, 0.0, 0.0, 1.0),
};

/// Light theme colors.
pub const LIGHT: Palette = Palette {
    frame: Oklch::new(0.968, 0.0, 0.0, 1.0),
    raised: Oklch::new(1.0, 0.0, 0.0, 1.0),
    text: Oklch::new(0.18, 0.0, 0.0, 1.0),
    text_secondary: Oklch::new(0.42, 0.0, 0.0, 1.0),
    text_tertiary: Oklch::new(0.5, 0.0, 0.0, 1.0),
    hover: Oklch::new(0.0, 0.0, 0.0, 0.04),
    selected: Oklch::new(0.0, 0.0, 0.0, 0.07),
    fill: Oklch::new(0.0, 0.0, 0.0, 0.045),
    line: Oklch::new(0.0, 0.0, 0.0, 0.08),
    edge: Oklch::new(0.0, 0.0, 0.0, 0.1),
    primary: Oklch::new(0.18, 0.0, 0.0, 1.0),
    on_primary: Oklch::new(0.98, 0.0, 0.0, 1.0),
    ring: Oklch::new(0.0, 0.0, 0.0, 0.6),
    scrim: Oklch::new(0.0, 0.0, 0.0, 0.18),
    knob: Oklch::new(1.0, 0.0, 0.0, 1.0),
    toggle_off: Oklch::new(0.0, 0.0, 0.0, 0.14),
    clip: Oklch::new(0.0, 0.0, 0.0, 0.06),
    clip_selected: Oklch::new(0.0, 0.0, 0.0, 0.11),
    keyframe: Oklch::new(0.42, 0.0, 0.0, 1.0),
    beat: Oklch::new(0.0, 0.0, 0.0, 0.035),
    waveform: Oklch::new(0.0, 0.0, 0.0, 0.2),
    ai_start: Oklch::new(0.62, 0.17, 152.0, 1.0),
    ai_end: Oklch::new(0.56, 0.11, 205.0, 1.0),
    ok: Oklch::new(0.55, 0.15, 155.0, 1.0),
    warn: Oklch::new(0.62, 0.16, 65.0, 1.0),
    error: Oklch::new(0.55, 0.2, 25.0, 1.0),
    person_1: Oklch::new(0.62, 0.15, 30.0, 1.0),
    person_2: Oklch::new(0.58, 0.13, 245.0, 1.0),
    person_3: Oklch::new(0.6, 0.15, 300.0, 1.0),
    person_4: Oklch::new(0.62, 0.16, 350.0, 1.0),
    person_5: Oklch::new(0.6, 0.13, 115.0, 1.0),
    person_6: Oklch::new(0.6, 0.11, 215.0, 1.0),
    on_person: Oklch::new(0.14, 0.0, 0.0, 1.0),
    role_text: Oklch::new(0.9, 0.03, 250.0, 1.0),
    role_shape: Oklch::new(0.9, 0.04, 55.0, 1.0),
    role_media: Oklch::new(0.9, 0.03, 300.0, 1.0),
    role_audio: Oklch::new(0.9, 0.03, 160.0, 1.0),
    selection_line: Oklch::new(1.0, 0.0, 0.0, 1.0),
    selection_halo: Oklch::new(0.0, 0.0, 0.0, 0.55),
    selection_text: Oklch::new(0.14, 0.0, 0.0, 1.0),
};

/// Canvas backgrounds the user can pick; the same in both themes.
pub mod canvas {
    use crate::Srgb8;

    /// Light squares of the checkerboard.
    pub const CHECKER_LIGHT: Srgb8 = Srgb8::new(0xeb, 0xeb, 0xeb);
    /// Dark squares of the checkerboard.
    pub const CHECKER_DARK: Srgb8 = Srgb8::new(0xcd, 0xcd, 0xcd);
    /// Black canvas background.
    pub const BLACK: Srgb8 = Srgb8::new(0x00, 0x00, 0x00);
    /// White canvas background.
    pub const WHITE: Srgb8 = Srgb8::new(0xff, 0xff, 0xff);
    /// 18% reflectance middle gray (linear 0.18).
    pub const GRAY_18: Srgb8 = Srgb8::new(0x76, 0x76, 0x76);
}

/// The type scale. Fonts come from the operating system (ADR 0024).
pub mod typography {
    use crate::{SystemFont, TypeStyle};

    /// Ruler labels, keycaps.
    pub const CAPTION: TypeStyle = TypeStyle {
        font: SystemFont::Ui,
        size: 11.0,
        line_height: 14.0,
        weight: 400,
        tracking: 0.06,
    };
    /// Metadata, units, the status bar.
    pub const SMALL: TypeStyle = TypeStyle {
        font: SystemFont::Ui,
        size: 12.0,
        line_height: 16.0,
        weight: 400,
        tracking: 0.0,
    };
    /// Default UI text.
    pub const BODY: TypeStyle = TypeStyle {
        font: SystemFont::Ui,
        size: 13.0,
        line_height: 16.0,
        weight: 400,
        tracking: -0.08,
    };
    /// Section titles and emphasis.
    pub const BODY_STRONG: TypeStyle = TypeStyle {
        font: SystemFont::Ui,
        size: 13.0,
        line_height: 16.0,
        weight: 600,
        tracking: -0.08,
    };
    /// Button, segment and scene names: between body and body-strong.
    pub const LABEL: TypeStyle = TypeStyle {
        font: SystemFont::Ui,
        size: 13.0,
        line_height: 16.0,
        weight: 500,
        tracking: -0.08,
    };
    /// Panel and dialog titles.
    pub const TITLE: TypeStyle = TypeStyle {
        font: SystemFont::Ui,
        size: 15.0,
        line_height: 20.0,
        weight: 600,
        tracking: -0.23,
    };
    /// The command palette query.
    pub const QUERY: TypeStyle = TypeStyle {
        font: SystemFont::Ui,
        size: 15.0,
        line_height: 20.0,
        weight: 400,
        tracking: -0.23,
    };
    /// Home and empty-state headlines.
    pub const DISPLAY: TypeStyle = TypeStyle {
        font: SystemFont::Ui,
        size: 22.0,
        line_height: 28.0,
        weight: 600,
        tracking: 0.35,
    };
    /// Numeric values in the inspector.
    pub const VALUE: TypeStyle = TypeStyle {
        font: SystemFont::Monospace,
        size: 12.0,
        line_height: 16.0,
        weight: 400,
        tracking: 0.0,
    };
    /// The timecode and the playhead label.
    pub const TIMECODE: TypeStyle = TypeStyle {
        font: SystemFont::Monospace,
        size: 13.0,
        line_height: 16.0,
        weight: 500,
        tracking: 0.0,
    };
    /// The playhead time label and the canvas size tag.
    pub const PLAYHEAD: TypeStyle = TypeStyle {
        font: SystemFont::Monospace,
        size: 11.0,
        line_height: 14.0,
        weight: 500,
        tracking: 0.0,
    };
    /// Initials in avatars and comment markers.
    pub const INITIALS: TypeStyle = TypeStyle {
        font: SystemFont::Ui,
        size: 11.0,
        line_height: 14.0,
        weight: 600,
        tracking: 0.06,
    };
}

/// Spacing in pixels.
pub mod space {
    /// Between a value and its unit.
    pub const XXS: f32 = 2.0;
    /// Inside segmented controls, between adjacent icons.
    pub const XS: f32 = 4.0;
    /// Control padding, list gaps.
    pub const S: f32 = 8.0;
    /// Panel padding, field gaps.
    pub const M: f32 = 12.0;
    /// Between sections.
    pub const L: f32 = 16.0;
    /// Between groups of sections.
    pub const XL: f32 = 24.0;
    /// Page-level margins.
    pub const XXL: f32 = 32.0;
}

/// Corner radii in pixels.
pub mod radius {
    /// Keycaps, thumbnails.
    pub const XS: f32 = 4.0;
    /// Values, segmented items, clips.
    pub const S: f32 = 6.0;
    /// Buttons, rows, segmented track.
    pub const M: f32 = 8.0;
    /// The canvas sheet.
    pub const L: f32 = 10.0;
    /// Popovers and the tool pill.
    pub const XL: f32 = 12.0;
    /// The command palette.
    pub const XXL: f32 = 14.0;
    /// Avatars, toggles, markers.
    pub const FULL: f32 = 999.0;
}

/// Fixed sizes in pixels.
pub mod size {
    /// Title bar height.
    pub const TITLEBAR: f32 = 44.0;
    /// List row and control height.
    pub const ROW: f32 = 28.0;
    /// Timeline track height.
    pub const TRACK: f32 = 28.0;
    /// Status bar height.
    pub const STATUSBAR: f32 = 30.0;
    /// Scene sidebar width; the timeline's name column aligns with it.
    pub const SIDEBAR: f32 = 232.0;
    /// Inspector width.
    pub const INSPECTOR: f32 = 268.0;
    /// Default timeline height.
    pub const TIMELINE: f32 = 224.0;
    /// Icon box.
    pub const ICON: f32 = 16.0;
    /// Icon stroke width.
    pub const ICON_STROKE: f32 = 1.5;
    /// Separator width.
    pub const HAIRLINE: f32 = 1.0;
    /// Tool pill button.
    pub const TOOL: f32 = 32.0;
    /// Slider and toggle knob.
    pub const KNOB: f32 = 14.0;
    /// Toggle track width.
    pub const TOGGLE_WIDTH: f32 = 30.0;
    /// Toggle track height.
    pub const TOGGLE_HEIGHT: f32 = 18.0;
    /// Avatar diameter.
    pub const AVATAR: f32 = 22.0;
    /// Scene thumbnail width (16:9).
    pub const THUMB: f32 = 64.0;
    /// Timeline transport bar height.
    pub const TIMELINE_BAR: f32 = 36.0;
    /// Timeline ruler height; markers sit on it.
    pub const RULER: f32 = 24.0;
    /// Ruler marker: director, warning, comment.
    pub const MARKER: f32 = 16.0;
    /// Keyframe diamond before its 45° turn.
    pub const KEYFRAME: f32 = 8.0;
    /// Canvas selection handle.
    pub const HANDLE: f32 = 8.0;
    /// Command palette width.
    pub const PALETTE: f32 = 560.0;
    /// Command palette query row height.
    pub const PALETTE_QUERY: f32 = 52.0;
    /// Command palette item height.
    pub const PALETTE_ITEM: f32 = 36.0;
    /// Focus ring width (WCAG 2.4.13: at least 2 px).
    pub const RING: f32 = 2.0;
    /// Gap between a control and its focus ring.
    pub const RING_OFFSET: f32 = 2.0;
    /// Tooltip maximum width.
    pub const TOOLTIP: f32 = 240.0;
    /// Popover and menu minimum width.
    pub const POPOVER: f32 = 180.0;
    /// Slider track width.
    pub const SLIDER: f32 = 120.0;
    /// Value well minimum width.
    pub const VALUE: f32 = 88.0;
    /// Width of each value in a pair such as x and y.
    pub const VALUE_PAIR: f32 = 76.0;
    /// Command palette list maximum height.
    pub const PALETTE_LIST: f32 = 360.0;
    /// Command palette distance from the window's top edge.
    pub const PALETTE_TOP: f32 = 110.0;
    /// Suggestion card width.
    pub const CARD: f32 = 300.0;
    /// The director's thinking line thickness.
    pub const THINK_LINE: f32 = 1.5;
    /// Waveform bar width; bars stand space.2xs apart.
    pub const WAVE_BAR: f32 = 1.5;
}

/// Box shadows, one slice of layers per theme.
pub mod shadow {
    use crate::{Oklch, Shadow};

    /// Popovers, the palette and the tool pill: a hairline ring and one soft drop. Dark theme.
    pub const POPOVER_DARK: &[Shadow] = &[
        Shadow {
            x: 0.0,
            y: 0.0,
            blur: 0.0,
            spread: 0.5,
            color: Oklch::new(1.0, 0.0, 0.0, 0.14),
        },
        Shadow {
            x: 0.0,
            y: 16.0,
            blur: 48.0,
            spread: 0.0,
            color: Oklch::new(0.0, 0.0, 0.0, 0.55),
        },
    ];
    /// Popovers, the palette and the tool pill: a hairline ring and one soft drop. Light theme.
    pub const POPOVER_LIGHT: &[Shadow] = &[
        Shadow {
            x: 0.0,
            y: 0.0,
            blur: 0.0,
            spread: 0.5,
            color: Oklch::new(0.0, 0.0, 0.0, 0.12),
        },
        Shadow {
            x: 0.0,
            y: 16.0,
            blur: 48.0,
            spread: 0.0,
            color: Oklch::new(0.0, 0.0, 0.0, 0.16),
        },
    ];
    /// The selected segment of a segmented control. Dark theme.
    pub const CONTROL_DARK: &[Shadow] = &[
        Shadow {
            x: 0.0,
            y: 1.0,
            blur: 2.0,
            spread: 0.0,
            color: Oklch::new(0.0, 0.0, 0.0, 0.18),
        },
        Shadow {
            x: 0.0,
            y: 0.0,
            blur: 0.0,
            spread: 0.5,
            color: Oklch::new(1.0, 0.0, 0.0, 0.1),
        },
    ];
    /// The selected segment of a segmented control. Light theme.
    pub const CONTROL_LIGHT: &[Shadow] = &[
        Shadow {
            x: 0.0,
            y: 1.0,
            blur: 2.0,
            spread: 0.0,
            color: Oklch::new(0.0, 0.0, 0.0, 0.18),
        },
        Shadow {
            x: 0.0,
            y: 0.0,
            blur: 0.0,
            spread: 0.5,
            color: Oklch::new(0.0, 0.0, 0.0, 0.1),
        },
    ];
    /// Slider and toggle knobs: a hairline and a short drop. Dark theme.
    pub const KNOB_DARK: &[Shadow] = &[
        Shadow {
            x: 0.0,
            y: 0.0,
            blur: 0.0,
            spread: 0.5,
            color: Oklch::new(0.0, 0.0, 0.0, 0.3),
        },
        Shadow {
            x: 0.0,
            y: 1.0,
            blur: 3.0,
            spread: 0.0,
            color: Oklch::new(0.0, 0.0, 0.0, 0.3),
        },
    ];
    /// Slider and toggle knobs: a hairline and a short drop. Light theme.
    pub const KNOB_LIGHT: &[Shadow] = &[
        Shadow {
            x: 0.0,
            y: 0.0,
            blur: 0.0,
            spread: 0.5,
            color: Oklch::new(0.0, 0.0, 0.0, 0.3),
        },
        Shadow {
            x: 0.0,
            y: 1.0,
            blur: 3.0,
            spread: 0.0,
            color: Oklch::new(0.0, 0.0, 0.0, 0.3),
        },
    ];
}

/// UI motion (`docs/tasarim-sistemi.md` §3). Springs use Apple's model; no framework default.
pub mod motion {
    use crate::{Motion, Spring};

    /// Hover and selection: no animation.
    pub const INSTANT: Motion = Motion::Instant;
    /// Opening popovers, the palette and panels.
    pub const QUICK: Motion = Motion::Spring(Spring {
        response: 0.25,
        bounce: 0.0,
    });
    /// Closing; never slower than its entry.
    pub const EXIT: Motion = Motion::Spring(Spring {
        response: 0.15,
        bounce: 0.0,
    });
    /// Objects moving on the canvas or timeline (film token spring.snappy).
    pub const MOVE: Motion = Motion::Spring(Spring {
        response: 0.5,
        bounce: 0.15,
    });
    /// Following the pointer while dragging or scrubbing (film token spring.interactive).
    pub const DRAG: Motion = Motion::Spring(Spring {
        response: 0.15,
        bounce: 0.14,
    });
    /// The director's thinking line (film token ease.glide).
    pub const THINK: Motion = Motion::Bezier {
        curve: [0.0, 0.25, 0.0, 0.95],
        ms: 700,
    };
    /// How long the changed frames glow before turning into the proof.
    pub const GLOW: Motion = Motion::Hold { ms: 1200 };
    /// Wait before a tooltip opens; once one is open, the next opens at once.
    pub const HINT: Motion = Motion::Hold { ms: 500 };
    /// Reduced motion: opacity only (Apple in-place curve).
    pub const FADE: Motion = Motion::Bezier {
        curve: [0.42, 0.0, 0.58, 1.0],
        ms: 150,
    };
}

/// Entry scale of popovers and the palette; 1 under reduced motion.
pub const SCALE_FROM: f32 = 0.98;

/// Opacities, 0–1.
pub mod opacity {
    /// A disabled control.
    pub const DISABLED: f32 = 0.4;
    /// The primary button under the pointer.
    pub const PRIMARY_HOVER: f32 = 0.9;
    /// The Kutup gradient of the change band while it glows.
    pub const BAND_GLOW: f32 = 0.38;
    /// The suggestion card's corner light at the corner (ai-start).
    pub const CARD_LIGHT_NEAR: f32 = 0.2;
    /// The corner light where it fades out (ai-end).
    pub const CARD_LIGHT_FAR: f32 = 0.08;
}
