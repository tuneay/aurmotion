// Generated from packages/tokens/tokens.json by scripts/generate.mjs (ADR 0026).
// Do not edit; run scripts/check.sh tokens.

/** Dark theme colors as CSS strings. */
export const dark = {
  /** Window, sidebar, inspector and timeline: one neutral plane. */
  frame: "oklch(0.175 0 0)",
  /** Popovers, the command palette, the tool pill and the selected segment. */
  raised: "oklch(0.215 0 0)",
  /** Primary text and icons. */
  text: "oklch(0.96 0 0)",
  /** Labels and secondary text. */
  textSecondary: "oklch(0.74 0 0)",
  /** Hints, units and metadata; still meets WCAG AA on frame and raised. */
  textTertiary: "oklch(0.62 0 0)",
  /** Row and control hover. */
  hover: "oklch(1 0 0 / 0.045)",
  /** Selected row and the neutral change band. */
  selected: "oklch(1 0 0 / 0.085)",
  /** Value wells while hovered or edited, segmented control track. */
  fill: "oklch(1 0 0 / 0.06)",
  /** Hairlines: the canvas sheet edge, section and timeline separators. */
  line: "oklch(1 0 0 / 0.085)",
  /** Outlines of secondary buttons and keycaps. */
  edge: "oklch(1 0 0 / 0.1)",
  /** The one primary button per surface. */
  primary: "oklch(0.96 0 0)",
  /** Text on the primary button. */
  onPrimary: "oklch(0.16 0 0)",
  /** Focus ring and the selected clip outline. */
  ring: "oklch(1 0 0 / 0.55)",
  /** Behind the command palette and other modal surfaces. */
  scrim: "oklch(0 0 0 / 0.18)",
  /** Slider and toggle knobs. */
  knob: "oklch(0.98 0 0)",
  /** Toggle track when off. */
  toggleOff: "oklch(1 0 0 / 0.16)",
  /** Timeline clip without a role tint. */
  clip: "oklch(1 0 0 / 0.075)",
  /** Selected timeline clip. */
  clipSelected: "oklch(1 0 0 / 0.13)",
  /** Keyframe diamonds; the selected one uses text. */
  keyframe: "oklch(0.74 0 0)",
  /** Beat grid lines behind the tracks. */
  beat: "oklch(1 0 0 / 0.035)",
  /** Audio waveform bars. */
  waveform: "oklch(1 0 0 / 0.22)",
  /** Kutup gradient start: only where the director works (marker, card light, thinking line, change band). */
  aiStart: "oklch(0.88 0.2 152)",
  /** Kutup gradient end. */
  aiEnd: "oklch(0.84 0.14 200)",
  /** State: passed, saved, the unchanged-frames proof. */
  ok: "oklch(0.78 0.15 155)",
  /** State: a lint warning that does not block. */
  warn: "oklch(0.82 0.15 75)",
  /** State: a failed quality gate or a rejected operation. */
  error: "oklch(0.72 0.17 25)",
  /** Collaborator color 1: avatars, cursors and comment markers. */
  person1: "oklch(0.78 0.12 30)",
  /** Collaborator color 2. */
  person2: "oklch(0.78 0.1 240)",
  /** Collaborator color 3. */
  person3: "oklch(0.78 0.12 300)",
  /** Collaborator color 4. */
  person4: "oklch(0.8 0.12 350)",
  /** Collaborator color 5. */
  person5: "oklch(0.82 0.12 110)",
  /** Collaborator color 6. */
  person6: "oklch(0.8 0.1 210)",
  /** Initials on an avatar or comment marker in any collaborator color. */
  onPerson: "oklch(0.14 0 0)",
  /** Role tint for text clips: almost gray, enough to scan. */
  roleText: "oklch(0.34 0.035 250)",
  /** Role tint for shape clips. */
  roleShape: "oklch(0.36 0.045 50)",
  /** Role tint for image and video clips. */
  roleMedia: "oklch(0.34 0.035 300)",
  /** Role tint for audio clips and their waveform. */
  roleAudio: "oklch(0.34 0.035 160)",
  /** Canvas selection inner line and handle fill; the same in both themes, over any film color. */
  selectionLine: "oklch(1 0 0)",
  /** Canvas selection outer line and handle edge, so the selection shows on white film too. */
  selectionHalo: "oklch(0 0 0 / 0.55)",
  /** Text on the canvas size tag, which sits on selection-line. */
  selectionText: "oklch(0.14 0 0)",
} as const;

/** Light theme colors as CSS strings. */
export const light = {
  /** Window, sidebar, inspector and timeline: one neutral plane. */
  frame: "oklch(0.968 0 0)",
  /** Popovers, the command palette, the tool pill and the selected segment. */
  raised: "oklch(1 0 0)",
  /** Primary text and icons. */
  text: "oklch(0.18 0 0)",
  /** Labels and secondary text. */
  textSecondary: "oklch(0.42 0 0)",
  /** Hints, units and metadata; still meets WCAG AA on frame and raised. */
  textTertiary: "oklch(0.5 0 0)",
  /** Row and control hover. */
  hover: "oklch(0 0 0 / 0.04)",
  /** Selected row and the neutral change band. */
  selected: "oklch(0 0 0 / 0.07)",
  /** Value wells while hovered or edited, segmented control track. */
  fill: "oklch(0 0 0 / 0.045)",
  /** Hairlines: the canvas sheet edge, section and timeline separators. */
  line: "oklch(0 0 0 / 0.08)",
  /** Outlines of secondary buttons and keycaps. */
  edge: "oklch(0 0 0 / 0.1)",
  /** The one primary button per surface. */
  primary: "oklch(0.18 0 0)",
  /** Text on the primary button. */
  onPrimary: "oklch(0.98 0 0)",
  /** Focus ring and the selected clip outline. */
  ring: "oklch(0 0 0 / 0.6)",
  /** Behind the command palette and other modal surfaces. */
  scrim: "oklch(0 0 0 / 0.18)",
  /** Slider and toggle knobs. */
  knob: "oklch(1 0 0)",
  /** Toggle track when off. */
  toggleOff: "oklch(0 0 0 / 0.14)",
  /** Timeline clip without a role tint. */
  clip: "oklch(0 0 0 / 0.06)",
  /** Selected timeline clip. */
  clipSelected: "oklch(0 0 0 / 0.11)",
  /** Keyframe diamonds; the selected one uses text. */
  keyframe: "oklch(0.42 0 0)",
  /** Beat grid lines behind the tracks. */
  beat: "oklch(0 0 0 / 0.035)",
  /** Audio waveform bars. */
  waveform: "oklch(0 0 0 / 0.2)",
  /** Kutup gradient start: only where the director works (marker, card light, thinking line, change band). */
  aiStart: "oklch(0.62 0.17 152)",
  /** Kutup gradient end. */
  aiEnd: "oklch(0.56 0.11 205)",
  /** State: passed, saved, the unchanged-frames proof. */
  ok: "oklch(0.55 0.15 155)",
  /** State: a lint warning that does not block. */
  warn: "oklch(0.62 0.16 65)",
  /** State: a failed quality gate or a rejected operation. */
  error: "oklch(0.55 0.2 25)",
  /** Collaborator color 1: avatars, cursors and comment markers. */
  person1: "oklch(0.62 0.15 30)",
  /** Collaborator color 2. */
  person2: "oklch(0.58 0.13 245)",
  /** Collaborator color 3. */
  person3: "oklch(0.6 0.15 300)",
  /** Collaborator color 4. */
  person4: "oklch(0.62 0.16 350)",
  /** Collaborator color 5. */
  person5: "oklch(0.6 0.13 115)",
  /** Collaborator color 6. */
  person6: "oklch(0.6 0.11 215)",
  /** Initials on an avatar or comment marker in any collaborator color. */
  onPerson: "oklch(0.14 0 0)",
  /** Role tint for text clips: almost gray, enough to scan. */
  roleText: "oklch(0.9 0.03 250)",
  /** Role tint for shape clips. */
  roleShape: "oklch(0.9 0.04 55)",
  /** Role tint for image and video clips. */
  roleMedia: "oklch(0.9 0.03 300)",
  /** Role tint for audio clips and their waveform. */
  roleAudio: "oklch(0.9 0.03 160)",
  /** Canvas selection inner line and handle fill; the same in both themes, over any film color. */
  selectionLine: "oklch(1 0 0)",
  /** Canvas selection outer line and handle edge, so the selection shows on white film too. */
  selectionHalo: "oklch(0 0 0 / 0.55)",
  /** Text on the canvas size tag, which sits on selection-line. */
  selectionText: "oklch(0.14 0 0)",
} as const;

/** A color token name. */
export type ColorName = keyof typeof dark;

/** Canvas backgrounds the user can pick; the same in both themes. */
export const canvas = {
  /** Light squares of the checkerboard. */
  checkerLight: "#ebebeb",
  /** Dark squares of the checkerboard. */
  checkerDark: "#cdcdcd",
  /** Black canvas background. */
  black: "#000000",
  /** White canvas background. */
  white: "#ffffff",
  /** 18% reflectance middle gray (linear 0.18). */
  gray18: "#767676",
} as const;

/** CSS font stacks; the fonts come from the operating system (ADR 0024). */
export const font = {
  /** macOS system font (SF Pro) through the OS; never bundled (ADR 0024). */
  ui: "-apple-system, BlinkMacSystemFont, system-ui, sans-serif",
  /** macOS system monospace (SF Mono) through the OS; never bundled (ADR 0024). */
  mono: 'ui-monospace, "SF Mono", Menlo, monospace',
} as const;

/** The type scale; sizes, line heights and tracking in pixels. */
export const typography = {
  /** Ruler labels, keycaps. */
  caption: { font: "ui", size: 11, line: 14, weight: 400, tracking: 0.06 },
  /** Metadata, units, the status bar. */
  small: { font: "ui", size: 12, line: 16, weight: 400, tracking: 0 },
  /** Default UI text. */
  body: { font: "ui", size: 13, line: 16, weight: 400, tracking: -0.08 },
  /** Section titles and emphasis. */
  bodyStrong: { font: "ui", size: 13, line: 16, weight: 600, tracking: -0.08 },
  /** Button, segment and scene names: between body and body-strong. */
  label: { font: "ui", size: 13, line: 16, weight: 500, tracking: -0.08 },
  /** Panel and dialog titles. */
  title: { font: "ui", size: 15, line: 20, weight: 600, tracking: -0.23 },
  /** The command palette query. */
  query: { font: "ui", size: 15, line: 20, weight: 400, tracking: -0.23 },
  /** Home and empty-state headlines. */
  display: { font: "ui", size: 22, line: 28, weight: 600, tracking: 0.35 },
  /** Numeric values in the inspector. */
  value: { font: "mono", size: 12, line: 16, weight: 400, tracking: 0 },
  /** The timecode and the playhead label. */
  timecode: { font: "mono", size: 13, line: 16, weight: 500, tracking: 0 },
  /** The playhead time label and the canvas size tag. */
  playhead: { font: "mono", size: 11, line: 14, weight: 500, tracking: 0 },
  /** Initials in avatars and comment markers. */
  initials: { font: "ui", size: 11, line: 14, weight: 600, tracking: 0.06 },
} as const;

/** Spacing in pixels. */
export const space = {
  /** Between a value and its unit. */
  "2xs": 2,
  /** Inside segmented controls, between adjacent icons. */
  xs: 4,
  /** Control padding, list gaps. */
  s: 8,
  /** Panel padding, field gaps. */
  m: 12,
  /** Between sections. */
  l: 16,
  /** Between groups of sections. */
  xl: 24,
  /** Page-level margins. */
  "2xl": 32,
} as const;

/** Corner radii in pixels. */
export const radius = {
  /** Keycaps, thumbnails. */
  xs: 4,
  /** Values, segmented items, clips. */
  s: 6,
  /** Buttons, rows, segmented track. */
  m: 8,
  /** The canvas sheet. */
  l: 10,
  /** Popovers and the tool pill. */
  xl: 12,
  /** The command palette. */
  "2xl": 14,
  /** Avatars, toggles, markers. */
  full: 999,
} as const;

/** Fixed sizes in pixels. */
export const size = {
  /** Title bar height. */
  titlebar: 44,
  /** List row and control height. */
  row: 28,
  /** Timeline track height. */
  track: 28,
  /** Status bar height. */
  statusbar: 30,
  /** Scene sidebar width; the timeline's name column aligns with it. */
  sidebar: 232,
  /** Inspector width. */
  inspector: 268,
  /** Default timeline height. */
  timeline: 224,
  /** Icon box. */
  icon: 16,
  /** Icon stroke width. */
  iconStroke: 1.5,
  /** Separator width. */
  hairline: 1,
  /** Tool pill button. */
  tool: 32,
  /** Slider and toggle knob. */
  knob: 14,
  /** Toggle track width. */
  toggleWidth: 30,
  /** Toggle track height. */
  toggleHeight: 18,
  /** Avatar diameter. */
  avatar: 22,
  /** Scene thumbnail width (16:9). */
  thumb: 64,
  /** Timeline transport bar height. */
  timelineBar: 36,
  /** Timeline ruler height; markers sit on it. */
  ruler: 24,
  /** Ruler marker: director, warning, comment. */
  marker: 16,
  /** Keyframe diamond before its 45° turn. */
  keyframe: 8,
  /** Canvas selection handle. */
  handle: 8,
  /** Command palette width. */
  palette: 560,
  /** Command palette query row height. */
  paletteQuery: 52,
  /** Command palette item height. */
  paletteItem: 36,
  /** Focus ring width (WCAG 2.4.13: at least 2 px). */
  ring: 2,
  /** Gap between a control and its focus ring. */
  ringOffset: 2,
  /** Tooltip maximum width. */
  tooltip: 240,
  /** Popover and menu minimum width. */
  popover: 180,
  /** Slider track width. */
  slider: 120,
  /** Value well minimum width. */
  value: 88,
  /** Width of each value in a pair such as x and y. */
  valuePair: 76,
  /** Command palette list maximum height. */
  paletteList: 360,
  /** Command palette distance from the window's top edge. */
  paletteTop: 110,
  /** Suggestion card width. */
  card: 300,
  /** The director's thinking line thickness. */
  thinkLine: 1.5,
  /** Waveform bar width; bars stand space.2xs apart. */
  waveBar: 1.5,
} as const;

/** Box shadows per theme, as CSS values. */
export const shadow = {
  /** Popovers, the palette and the tool pill: a hairline ring and one soft drop. */
  popover: {
    dark: "0px 0px 0px 0.5px oklch(1 0 0 / 0.14), 0px 16px 48px 0px oklch(0 0 0 / 0.55)",
    light: "0px 0px 0px 0.5px oklch(0 0 0 / 0.12), 0px 16px 48px 0px oklch(0 0 0 / 0.16)",
  },
  /** The selected segment of a segmented control. */
  control: {
    dark: "0px 1px 2px 0px oklch(0 0 0 / 0.18), 0px 0px 0px 0.5px oklch(1 0 0 / 0.1)",
    light: "0px 1px 2px 0px oklch(0 0 0 / 0.18), 0px 0px 0px 0.5px oklch(0 0 0 / 0.1)",
  },
  /** Slider and toggle knobs: a hairline and a short drop. */
  knob: {
    dark: "0px 0px 0px 0.5px oklch(0 0 0 / 0.3), 0px 1px 3px 0px oklch(0 0 0 / 0.3)",
    light: "0px 0px 0px 0.5px oklch(0 0 0 / 0.3), 0px 1px 3px 0px oklch(0 0 0 / 0.3)",
  },
} as const;

/** UI motion: springs in Apple's model (response T, bounce b), Béziers and holds. */
export const motion = {
  /** Hover and selection: no animation. */
  instant: { kind: "instant" },
  /** Opening popovers, the palette and panels. */
  quick: { kind: "spring", response: 0.25, bounce: 0 },
  /** Closing; never slower than its entry. */
  exit: { kind: "spring", response: 0.15, bounce: 0 },
  /** Objects moving on the canvas or timeline (film token spring.snappy). */
  move: { kind: "spring", response: 0.5, bounce: 0.15 },
  /** Following the pointer while dragging or scrubbing (film token spring.interactive). */
  drag: { kind: "spring", response: 0.15, bounce: 0.14 },
  /** The director's thinking line (film token ease.glide). */
  think: { kind: "bezier", curve: [0, 0.25, 0, 0.95], ms: 700 },
  /** How long the changed frames glow before turning into the proof. */
  glow: { kind: "hold", ms: 1200 },
  /** Wait before a tooltip opens; once one is open, the next opens at once. */
  hint: { kind: "hold", ms: 500 },
  /** Reduced motion: opacity only (Apple in-place curve). */
  fade: { kind: "bezier", curve: [0.42, 0, 0.58, 1], ms: 150 },
} as const;

/** Entry scale of popovers and the palette; 1 under reduced motion. */
export const scaleFrom = 0.98;

/** Opacities, 0–1. */
export const opacity = {
  /** A disabled control. */
  disabled: 0.4,
  /** The primary button under the pointer. */
  primaryHover: 0.9,
  /** The Kutup gradient of the change band while it glows. */
  bandGlow: 0.38,
  /** The suggestion card's corner light at the corner (ai-start). */
  cardLightNear: 0.2,
  /** The corner light where it fades out (ai-end). */
  cardLightFar: 0.08,
} as const;
