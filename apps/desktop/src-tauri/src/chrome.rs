//! The child windows (ADR 0043, `tasarim-sistemi.md` §11–§12): tips, the suggestion card, the
//! command palette over the window and the ground menu. Each is a borderless `NSPanel` tied to
//! the main window, its content one `AppKit` view drawn with the tokens; the view draws the
//! popover shadow, not the window. No `NSPopover`. They open on `motion.quick` from
//! `scale-from` and close on `motion.exit`; a tip waits `motion.hint` and fades on
//! `motion.fade`; under reduced motion only the fade is left. The shell's display link drives
//! every step through `time::ease`, never `AppKit`'s default animation. The palette's query is a
//! real `NSTextField`: input methods, dictation and spell checking are the system's.
//!
//! The card and the palette behave as `packages/ui`'s `Button` and `CommandPalette` do: the
//! same words, Tab and ⇧Tab move the focus, ↵ and space press, ↑↓ move through the commands,
//! esc closes; the focus ring shows only when the focus came from the keyboard.

use std::cell::{Cell, RefCell};

use atelier_tokens::{
    Motion, Oklch, Palette, SCALE_FROM, Shadow, TypeStyle, motion, opacity, radius, size, space,
    typography,
};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObjectProtocol, ProtocolObject, Sel};
use objc2::{
    AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel,
};
use objc2_app_kit::{
    NSAttributedStringNSExtendedStringDrawing as _, NSAttributedStringNSStringDrawing as _,
    NSBackingStoreType, NSBezierPath, NSColor, NSControlTextEditingDelegate, NSEvent,
    NSEventModifierFlags, NSFocusRingType, NSGradient, NSGraphicsContext, NSPanel, NSResponder,
    NSShadow, NSStringDrawingOptions, NSTextField, NSTextFieldDelegate, NSTextView, NSTrackingArea,
    NSTrackingAreaOptions, NSView, NSWindow, NSWindowOrderingMode, NSWindowStyleMask,
};
use objc2_foundation::{NSArray, NSNotification, NSPoint, NSRect, NSSize};

use crate::draw::Segment;
use crate::text::{attributed, color};
use crate::time::{ease, motion_ms};

/// What a chrome view shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// A tip.
    Tip,
    /// The suggestion card.
    Card,
    /// The scrim behind the palette.
    Scrim,
    /// The command palette.
    Palette,
    /// The ground menu.
    Menu,
}

/// What a child window asks of the shell; the shell drains these on its tick.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Action {
    /// Apply the suggestion.
    Apply(usize),
    /// Try the suggestion as a branch beside the current state.
    Try(usize),
    /// Pass over the suggestion.
    Dismiss(usize),
    /// Run a palette command.
    Run(String),
    /// Choose a menu item.
    Choose(String),
}

/// A suggestion card's content.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CardSpec {
    /// The suggestion.
    pub(crate) suggestion: usize,
    /// The director's (sparkle, Kutup light) or a linter's (warning).
    pub(crate) director: bool,
    /// "Yönetmen" or "Uyarı".
    pub(crate) title: String,
    /// What it says.
    pub(crate) body: String,
    /// The primary action's words, when it can be applied.
    pub(crate) apply: Option<String>,
    /// The words of trying it as a branch beside the current state, when it is one (ADR 0098).
    pub(crate) try_branch: Option<String>,
}

/// A palette command.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Command {
    /// Its id, sent back when it runs.
    pub(crate) id: String,
    /// Sentence case; also what the query matches.
    pub(crate) label: String,
    /// Its group's title.
    pub(crate) group: &'static str,
    /// Its icon.
    pub(crate) icon: &'static str,
    /// Its shortcut, as key symbols.
    pub(crate) shortcut: &'static [&'static str],
}

/// A menu item.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Item {
    /// Its id, sent back when chosen.
    pub(crate) id: String,
    /// Its words.
    pub(crate) label: String,
    /// The current choice.
    pub(crate) checked: bool,
}

/// One open child window.
struct Child {
    panel: Retained<ChromePanel>,
    view: Retained<ChromeView>,
    /// When it opened; the entry runs from here.
    opened: f64,
    /// When it started closing.
    closing: Option<f64>,
    /// Its content box in the view (flipped points), inside the shadow's margin.
    content: NSRect,
}

/// A button of the card.
#[derive(Clone, Debug, PartialEq)]
struct Button {
    label: String,
    variant: Variant,
    action: Action,
    rect: NSRect,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Variant {
    Primary,
    Ghost,
}

struct Card {
    child: Child,
    spec: CardSpec,
    buttons: Vec<Button>,
    focus: usize,
    hover: Option<usize>,
    /// Laid out once: the header, the body's box and the actions' row.
    body: NSRect,
}

struct PaletteUi {
    child: Child,
    scrim: Child,
    field: Retained<NSTextField>,
    /// The field's delegate: the field holds it weakly, so the palette keeps it.
    #[expect(dead_code, reason = "kept alive for the field, never read")]
    delegate: Retained<QueryDelegate>,
    commands: Vec<Command>,
    query: String,
    focus: usize,
    scroll: f64,
}

struct Menu {
    child: Child,
    items: Vec<Item>,
    focus: usize,
}

struct Tip {
    child: Child,
    text: String,
}

/// The child windows and what they ask.
pub(crate) struct Chrome {
    mtm: MainThreadMarker,
    parent: Retained<NSWindow>,
    palette: &'static Palette,
    shadow: &'static [Shadow],
    reduced: bool,
    tip: Option<Tip>,
    card: Option<Card>,
    command: Option<PaletteUi>,
    menu: Option<Menu>,
    /// Closing windows still fading out.
    leaving: Vec<Child>,
    actions: Vec<Action>,
    /// The last input came from the keyboard: the focus ring shows.
    keyboard: bool,
    /// Snapshots: the windows are made but never put on screen.
    offscreen: bool,
}

thread_local! {
    static CHROME: RefCell<Option<Chrome>> = const { RefCell::new(None) };
    static REDRAW: Cell<bool> = const { Cell::new(false) };
}

/// Runs `f` on the chrome unless it is busy or not installed.
pub(crate) fn with<R>(f: impl FnOnce(&mut Chrome) -> R) -> Option<R> {
    let out = CHROME
        .try_with(|cell| {
            let mut slot = cell.try_borrow_mut().ok()?;
            slot.as_mut().map(f)
        })
        .ok()
        .flatten();
    // A child window's input may want the next tick: its action, a redraw, a motion. Inside
    // the shell's own tick this does nothing; the tick decides.
    crate::shell::wake();
    out
}

/// Installs the chrome for the main window.
pub(crate) fn install(
    mtm: MainThreadMarker,
    parent: Retained<NSWindow>,
    palette: &'static Palette,
    shadow: &'static [Shadow],
    reduced: bool,
) {
    CHROME.with(|cell| {
        *cell.borrow_mut() = Some(Chrome {
            mtm,
            parent,
            palette,
            shadow,
            reduced,
            tip: None,
            card: None,
            command: None,
            menu: None,
            leaving: Vec::new(),
            actions: Vec::new(),
            keyboard: false,
            offscreen: false,
        });
    });
}

/// Takes the child windows off the screen and releases them: on the main thread, before exit.
/// Whether a chrome was installed.
pub(crate) fn teardown() -> bool {
    let chrome = CHROME
        .try_with(|cell| cell.try_borrow_mut().ok().and_then(|mut c| c.take()))
        .ok()
        .flatten();
    let Some(chrome) = chrome else {
        return false;
    };
    let open = chrome
        .tip
        .iter()
        .map(|t| &t.child)
        .chain(chrome.card.iter().map(|c| &c.child))
        .chain(chrome.command.iter().flat_map(|p| [&p.child, &p.scrim]))
        .chain(chrome.menu.iter().map(|m| &m.child))
        .chain(chrome.leaving.iter());
    for child in open {
        remove(&chrome.parent, child);
    }
    true
}

/// Installs the chrome for snapshots: its windows are drawn but never shown.
pub(crate) fn install_offscreen(
    mtm: MainThreadMarker,
    parent: Retained<NSWindow>,
    palette: &'static Palette,
    shadow: &'static [Shadow],
) {
    install(mtm, parent, palette, shadow, false);
    with(|c| c.offscreen = true);
}

/// The content view of a child window, for a snapshot.
pub(crate) fn view_of(kind: Kind) -> Option<Retained<NSView>> {
    with(|c| {
        let child = match kind {
            Kind::Tip => c.tip.as_ref().map(|t| &t.child),
            Kind::Card => c.card.as_ref().map(|t| &t.child),
            Kind::Palette => c.command.as_ref().map(|t| &t.child),
            Kind::Scrim => c.command.as_ref().map(|t| &t.scrim),
            Kind::Menu => c.menu.as_ref().map(|t| &t.child),
        }?;
        Some(Retained::into_super(child.view.clone()))
    })
    .flatten()
}

fn pt(token: f32) -> f64 {
    f64::from(token)
}

/// The margin around a content box for the popover shadow to fall in.
fn margin(shadows: &[Shadow]) -> f64 {
    shadows
        .iter()
        .map(|s| pt(s.blur) + pt(s.spread) + pt(s.x).abs().max(pt(s.y).abs()))
        .fold(0.0, f64::max)
        .ceil()
}

define_class!(
    /// A borderless panel that may take the keyboard when it holds a control.
    #[unsafe(super(NSPanel, NSWindow, NSResponder))]
    #[thread_kind = MainThreadOnly]
    #[name = "AtelierChromePanel"]
    #[ivars = Cell<bool>]
    struct ChromePanel;

    impl ChromePanel {
        #[unsafe(method(canBecomeKeyWindow))]
        fn can_become_key_window(&self) -> bool {
            self.ivars().get()
        }
    }
);

define_class!(
    /// The content of a child window: drawn and driven from Rust.
    #[unsafe(super(NSView, NSResponder))]
    #[thread_kind = MainThreadOnly]
    #[name = "AtelierChromeView"]
    #[ivars = Cell<Kind>]
    struct ChromeView;

    impl ChromeView {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }

        #[unsafe(method(acceptsFirstResponder))]
        fn accepts_first_responder(&self) -> bool {
            matches!(self.ivars().get(), Kind::Card | Kind::Menu)
        }

        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_first_mouse(&self, _event: Option<&NSEvent>) -> bool {
            true
        }

        #[unsafe(method(drawRect:))]
        fn draw_rect(&self, _dirty: NSRect) {
            paint(self.ivars().get(), self);
        }

        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, event: &NSEvent) {
            let at = self.convertPoint_fromView(event.locationInWindow(), None);
            with(|c| c.mouse(self.ivars().get(), at, true));
        }

        #[unsafe(method(mouseUp:))]
        fn mouse_up(&self, event: &NSEvent) {
            let at = self.convertPoint_fromView(event.locationInWindow(), None);
            with(|c| c.mouse(self.ivars().get(), at, false));
        }

        #[unsafe(method(mouseMoved:))]
        fn mouse_moved(&self, event: &NSEvent) {
            let at = self.convertPoint_fromView(event.locationInWindow(), None);
            with(|c| c.hover(self.ivars().get(), Some(at)));
        }

        #[unsafe(method(mouseExited:))]
        fn mouse_exited(&self, _event: &NSEvent) {
            with(|c| c.hover(self.ivars().get(), None));
        }

        #[unsafe(method(scrollWheel:))]
        fn scroll_wheel(&self, event: &NSEvent) {
            let dy = event.scrollingDeltaY();
            with(|c| c.scroll(self.ivars().get(), dy));
        }

        #[unsafe(method(keyDown:))]
        fn key_down(&self, event: &NSEvent) {
            let chars = event
                .charactersIgnoringModifiers()
                .map(|s| s.to_string())
                .unwrap_or_default();
            let shift = event.modifierFlags().contains(NSEventModifierFlags::Shift);
            let handled = with(|c| c.key(self.ivars().get(), &chars, shift)).unwrap_or(false);
            if !handled {
                // SAFETY: the superclass passes the key along the responder chain.
                let _: () = unsafe { msg_send![super(self), keyDown: event] };
            }
        }
    }
);

define_class!(
    /// The palette query's delegate: every change filters; ↑↓, ↵ and esc are the palette's.
    #[unsafe(super(objc2::runtime::NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "AtelierQueryDelegate"]
    struct QueryDelegate;

    unsafe impl NSObjectProtocol for QueryDelegate {}

    unsafe impl NSControlTextEditingDelegate for QueryDelegate {
        #[unsafe(method(controlTextDidChange:))]
        fn control_text_did_change(&self, notification: &NSNotification) {
            let text = notification
                .object()
                .and_then(|o| o.downcast::<NSTextField>().ok())
                .map(|f| f.stringValue().to_string())
                .unwrap_or_default();
            with(|c| c.query_changed(text));
        }

        #[unsafe(method(control:textView:doCommandBySelector:))]
        fn do_command(&self, _control: &AnyObject, _view: &NSTextView, command: Sel) -> bool {
            with(|c| c.query_command(command)).unwrap_or(false)
        }
    }

    unsafe impl NSTextFieldDelegate for QueryDelegate {}
);

impl ChromeView {
    fn new(mtm: MainThreadMarker, kind: Kind, frame: NSRect) -> Retained<ChromeView> {
        let this = ChromeView::alloc(mtm).set_ivars(Cell::new(kind));
        // SAFETY: NSView's designated initializer on a freshly allocated instance.
        let this: Retained<ChromeView> = unsafe { msg_send![super(this), initWithFrame: frame] };
        this.setWantsLayer(true);
        // SAFETY: a tracking area over the whole view, owned by it.
        let area = unsafe {
            NSTrackingArea::initWithRect_options_owner_userInfo(
                NSTrackingArea::alloc(),
                NSRect::ZERO,
                NSTrackingAreaOptions::MouseMoved
                    | NSTrackingAreaOptions::MouseEnteredAndExited
                    | NSTrackingAreaOptions::ActiveAlways
                    | NSTrackingAreaOptions::InVisibleRect,
                Some(&this),
                None,
            )
        };
        this.addTrackingArea(&area);
        this
    }
}

/// The token's duration in seconds.
fn seconds(m: Motion) -> f64 {
    motion_ms(m) / 1000.0
}

impl Chrome {
    /// The theme and the motion setting changed.
    pub(crate) fn set_theme(
        &mut self,
        palette: &'static Palette,
        shadow: &'static [Shadow],
        reduced: bool,
    ) {
        self.palette = palette;
        self.shadow = shadow;
        self.reduced = reduced;
        REDRAW.set(true);
    }

    /// What the windows asked since the last call.
    pub(crate) fn drain(&mut self) -> Vec<Action> {
        std::mem::take(&mut self.actions)
    }

    /// Notes the input modality: the focus ring shows only after the keyboard.
    pub(crate) fn input(&mut self, keyboard: bool) {
        if self.keyboard != keyboard {
            self.keyboard = keyboard;
            REDRAW.set(true);
        }
    }

    fn panel(
        &self,
        kind: Kind,
        frame: NSRect,
        key: bool,
    ) -> (Retained<ChromePanel>, Retained<ChromeView>) {
        let mtm = self.mtm;
        let this = ChromePanel::alloc(mtm).set_ivars(Cell::new(key));
        let style = NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel;
        // SAFETY: NSPanel's designated initializer on a freshly allocated instance.
        let panel: Retained<ChromePanel> = unsafe {
            msg_send![super(this), initWithContentRect: frame, styleMask: style, backing: NSBackingStoreType::Buffered, defer: false]
        };
        panel.setOpaque(false);
        panel.setBackgroundColor(Some(&NSColor::clearColor()));
        panel.setHasShadow(false);
        // SAFETY: the panel is kept by the chrome until it is removed; AppKit must not release
        // it on close.
        unsafe { panel.setReleasedWhenClosed(false) };
        panel.setHidesOnDeactivate(false);
        panel.setIgnoresMouseEvents(kind == Kind::Tip);
        let view = ChromeView::new(mtm, kind, NSRect::new(NSPoint::ZERO, frame.size));
        panel.setContentView(Some(&view));
        panel.setAlphaValue(0.0);
        if self.offscreen {
            return (panel, view);
        }
        // SAFETY: the parent is the live main window; the panel stays above it.
        unsafe {
            self.parent
                .addChildWindow_ordered(&panel, NSWindowOrderingMode::Above);
        };
        if key {
            panel.makeKeyAndOrderFront(None);
            panel.makeFirstResponder(Some(&view));
        } else {
            panel.orderFront(None);
        }
        (panel, view)
    }

    /// A screen rectangle for a content box of `w × h` points whose top-left corner is at
    /// `top_left` (screen points, top-left origin as the main window's view counts them), with
    /// the shadow's margin around it.
    fn place(&self, top_left: NSPoint, width: f64, height: f64) -> (NSRect, NSRect) {
        let room = margin(self.shadow);
        let frame = self.parent.frame();
        let content_view = self.parent.contentView().map_or(frame, |v| {
            self.parent
                .convertRectToScreen(v.convertRect_toView(v.bounds(), None))
        });
        // The view's top-left origin to the screen's bottom-left.
        let x = content_view.origin.x + top_left.x - room;
        let y = content_view.origin.y + content_view.size.height - top_left.y - height - room;
        (
            NSRect::new(
                NSPoint::new(x, y),
                NSSize::new(width + 2.0 * room, height + 2.0 * room),
            ),
            NSRect::new(NSPoint::new(room, room), NSSize::new(width, height)),
        )
    }

    fn close_child(&mut self, mut child: Child, now: f64) {
        if child.closing.is_none() {
            child.closing = Some(now);
        }
        self.leaving.push(child);
    }

    /// Shows a tip under `at` (the main view's top-left points): after `motion.hint`, or at once
    /// when `immediate` (another tip was just open, or the focus came from the keyboard).
    pub(crate) fn show_tip(&mut self, text: &str, at: NSPoint, now: f64, immediate: bool) {
        if self
            .tip
            .as_ref()
            .is_some_and(|t| t.text == text && t.child.closing.is_none())
        {
            return;
        }
        if let Some(old) = self.tip.take() {
            self.close_child(old.child, now);
        }
        let style = typography::SMALL;
        let pad = (pt(space::M), pt(space::S));
        let max = pt(size::TOOLTIP) - 2.0 * pad.0;
        let measured = bounded(text, style, max);
        let w = (measured.width.ceil() + 2.0 * pad.0).min(pt(size::TOOLTIP));
        let h = measured.height.ceil().max(pt(style.line_height)) + 2.0 * pad.1;
        let top_left = NSPoint::new(at.x - w / 2.0, at.y + pt(space::XS));
        let (frame, content) = self.place(top_left, w, h);
        let (panel, view) = self.panel(Kind::Tip, frame, false);
        let wait = if immediate {
            0.0
        } else {
            seconds(motion::HINT)
        };
        self.tip = Some(Tip {
            child: Child {
                panel,
                view,
                opened: now + wait,
                closing: None,
                content,
            },
            text: text.to_owned(),
        });
    }

    /// Hides the tip.
    pub(crate) fn hide_tip(&mut self, now: f64) {
        if let Some(t) = self.tip.take() {
            self.close_child(t.child, now);
        }
    }

    /// Whether a tip is showing or about to: the next opens at once.
    pub(crate) fn tip_open(&self) -> bool {
        self.tip.is_some()
    }

    /// Opens the card for `spec` with its top-left corner at `at` (main view points).
    pub(crate) fn open_card(&mut self, spec: CardSpec, at: NSPoint, now: f64) {
        if let Some(old) = self.card.take() {
            self.close_child(old.child, now);
        }
        let w = pt(size::CARD);
        let pad = pt(space::M);
        let gap = pt(space::S);
        let inner = w - 2.0 * pad;
        let body_size = bounded(&spec.body, typography::BODY, inner);
        let head_h = pt(typography::BODY_STRONG.line_height);
        let row = pt(size::ROW);
        let h = pad + head_h + gap + body_size.height.ceil() + gap + row + pad;
        let (frame, content) = self.place(at, w, h);
        let body = NSRect::new(
            NSPoint::new(
                content.origin.x + pad,
                content.origin.y + pad + head_h + gap,
            ),
            NSSize::new(inner, body_size.height.ceil()),
        );
        let actions_y = body.origin.y + body.size.height + gap;
        let mut buttons = Vec::new();
        let mut x = content.origin.x + pad;
        if let Some(apply) = &spec.apply {
            let bw = width(apply, typography::LABEL) + 2.0 * pt(space::M);
            buttons.push(Button {
                label: apply.clone(),
                variant: Variant::Primary,
                action: Action::Apply(spec.suggestion),
                rect: NSRect::new(NSPoint::new(x, actions_y), NSSize::new(bw, row)),
            });
            x += bw + pt(space::XS);
        }
        if let Some(words) = &spec.try_branch {
            let bw = width(words, typography::LABEL) + 2.0 * pt(space::S);
            buttons.push(Button {
                label: words.clone(),
                variant: Variant::Ghost,
                action: Action::Try(spec.suggestion),
                rect: NSRect::new(NSPoint::new(x, actions_y), NSSize::new(bw, row)),
            });
        }
        let skip = "Geç".to_owned();
        let gw = width(&skip, typography::LABEL) + 2.0 * pt(space::S);
        buttons.push(Button {
            label: skip,
            variant: Variant::Ghost,
            action: Action::Dismiss(spec.suggestion),
            rect: NSRect::new(
                NSPoint::new(content.origin.x + w - pad - gw, actions_y),
                NSSize::new(gw, row),
            ),
        });
        let (panel, view) = self.panel(Kind::Card, frame, true);
        self.card = Some(Card {
            child: Child {
                panel,
                view,
                opened: now,
                closing: None,
                content,
            },
            spec,
            buttons,
            focus: 0,
            hover: None,
            body,
        });
    }

    /// Closes the card on `motion.exit`, starting at `now`.
    pub(crate) fn close_card(&mut self, now: f64) {
        if let Some(c) = self.card.take() {
            self.close_child(c.child, now);
            self.parent.makeKeyWindow();
        }
    }

    /// Sets the card's closing progress from the director moment: 1 open, 0 closed. The card
    /// leaves when it reaches 0.
    pub(crate) fn card_closing(&mut self, open: f64) {
        if let Some(c) = &self.card {
            c.child.panel.setAlphaValue(open.clamp(0.0, 1.0));
            transform(
                &c.child,
                if self.reduced {
                    1.0
                } else {
                    pt(SCALE_FROM) + (1.0 - pt(SCALE_FROM)) * open
                },
            );
            if open <= 0.0 {
                let c = self.card.take();
                if let Some(c) = c {
                    remove(&self.parent, &c.child);
                }
                self.parent.makeKeyWindow();
            }
        }
    }

    /// Opens the palette over the whole window: the scrim, then the palette `size.palette-top`
    /// from the top.
    pub(crate) fn open_palette(&mut self, commands: Vec<Command>, now: f64) {
        if self.command.is_some() {
            return;
        }
        let content_view = self.parent.contentView();
        let bounds = content_view
            .as_ref()
            .map_or(NSSize::new(0.0, 0.0), |v| v.bounds().size);
        let w = pt(size::PALETTE).min(bounds.width - 2.0 * pt(space::L));
        let list_h = pt(size::PALETTE_LIST);
        let h =
            pt(size::PALETTE_QUERY) + list_h + pt(size::PALETTE_ITEM) + 2.0 * pt(size::HAIRLINE);
        let (scrim_frame, scrim_content) = {
            let f = self.parent.frame();
            (f, NSRect::new(NSPoint::ZERO, f.size))
        };
        let (scrim_panel, scrim_view) = self.panel(Kind::Scrim, scrim_frame, false);
        let top_left = NSPoint::new((bounds.width - w) / 2.0, pt(size::PALETTE_TOP));
        let (frame, content) = self.place(top_left, w, h);
        let (panel, view) = self.panel(Kind::Palette, frame, true);
        // The query: a borderless field on the palette, the system's text input.
        let style = typography::QUERY;
        let icon_room = pt(space::L) + pt(size::ICON) + pt(space::M);
        let field_h = pt(style.line_height) + pt(space::XXS) * 2.0;
        let field_frame = NSRect::new(
            NSPoint::new(
                content.origin.x + icon_room,
                content.origin.y + (pt(size::PALETTE_QUERY) - field_h) / 2.0,
            ),
            NSSize::new(w - icon_room - pt(space::L), field_h),
        );
        let field = NSTextField::initWithFrame(NSTextField::alloc(self.mtm), field_frame);
        field.setBordered(false);
        field.setBezeled(false);
        field.setDrawsBackground(false);
        field.setFocusRingType(NSFocusRingType::None);
        field.setFont(Some(&crate::text::font(style, 1.0)));
        field.setTextColor(Some(&color(self.palette.text)));
        let placeholder = attributed(
            &[Segment {
                text: "Bir komut ara".into(),
                color: self.palette.text_tertiary,
            }],
            style,
            1.0,
        );
        field.setPlaceholderAttributedString(Some(&placeholder));
        let delegate: Retained<QueryDelegate> = {
            let this = QueryDelegate::alloc(self.mtm).set_ivars(());
            // SAFETY: NSObject's initializer on a freshly allocated instance.
            unsafe { msg_send![super(this), init] }
        };
        // SAFETY: the delegate is kept by the palette for as long as the field shows; the field
        // lets go of it before the palette drops it.
        unsafe { field.setDelegate(Some(ProtocolObject::from_ref(&*delegate))) };
        view.addSubview(&field);
        if !self.offscreen {
            panel.makeFirstResponder(Some(&field));
        }
        self.command = Some(PaletteUi {
            child: Child {
                panel,
                view,
                opened: now,
                closing: None,
                content,
            },
            scrim: Child {
                panel: scrim_panel,
                view: scrim_view,
                opened: now,
                closing: None,
                content: scrim_content,
            },
            field,
            delegate,
            commands,
            query: String::new(),
            focus: 0,
            scroll: 0.0,
        });
    }

    /// Closes the palette on `motion.exit`.
    pub(crate) fn close_palette(&mut self, now: f64) {
        if let Some(p) = self.command.take() {
            // SAFETY: clearing the field's weak delegate before the delegate goes.
            unsafe { p.field.setDelegate(None) };
            self.close_child(p.child, now);
            self.close_child(p.scrim, now);
            self.parent.makeKeyWindow();
        }
    }

    /// Opens the ground menu above `at` (main view points: the chip's top-left corner).
    pub(crate) fn open_menu(&mut self, items: Vec<Item>, at: NSPoint, now: f64) {
        if let Some(old) = self.menu.take() {
            self.close_child(old.child, now);
        }
        let row = pt(size::ROW);
        let pad = pt(space::XS);
        let text_w = items
            .iter()
            .map(|i| width(&i.label, typography::BODY))
            .fold(0.0, f64::max);
        let w = (pad * 2.0 + pt(space::S) * 3.0 + pt(size::ICON) + text_w).max(pt(size::POPOVER));
        let h = pad * 2.0 + row * crate::time::float(i64::try_from(items.len()).unwrap_or(0));
        let top_left = NSPoint::new(at.x, at.y - h - pt(space::XS));
        let (frame, content) = self.place(top_left, w, h);
        let (panel, view) = self.panel(Kind::Menu, frame, true);
        let focus = items.iter().position(|i| i.checked).unwrap_or(0);
        self.menu = Some(Menu {
            child: Child {
                panel,
                view,
                opened: now,
                closing: None,
                content,
            },
            items,
            focus,
        });
    }

    fn close_menu(&mut self, now: f64) {
        if let Some(m) = self.menu.take() {
            self.close_child(m.child, now);
            self.parent.makeKeyWindow();
        }
    }

    /// Steps every window's motion at `now`; `true` while something moves.
    pub(crate) fn tick(&mut self, now: f64) -> bool {
        let reduced = self.reduced;
        let mut moving = false;
        let enter = |child: &Child| -> bool {
            let t = (now - child.opened) * 1000.0;
            if t < 0.0 {
                child.panel.setAlphaValue(0.0);
                return true;
            }
            let (m, scale) = if reduced {
                (motion::FADE, 1.0)
            } else {
                (motion::QUICK, pt(SCALE_FROM))
            };
            let k = ease(m, t).clamp(0.0, 1.0);
            child.panel.setAlphaValue(k);
            transform(child, scale + (1.0 - scale) * ease(m, t));
            t < motion_ms(m)
        };
        if let Some(t) = &self.tip {
            // A tip only fades.
            let since = (now - t.child.opened) * 1000.0;
            let k = if since < 0.0 {
                0.0
            } else {
                ease(motion::FADE, since)
            };
            t.child.panel.setAlphaValue(k.clamp(0.0, 1.0));
            moving |= since < motion_ms(motion::FADE);
        }
        if let Some(c) = &self.card
            && c.child.closing.is_none()
        {
            moving |= enter(&c.child);
        }
        if let Some(p) = &self.command {
            moving |= enter(&p.child);
            let t = (now - p.scrim.opened) * 1000.0;
            p.scrim.panel.setAlphaValue(
                ease(if reduced { motion::FADE } else { motion::QUICK }, t).clamp(0.0, 1.0),
            );
        }
        if let Some(m) = &self.menu {
            moving |= enter(&m.child);
        }
        let mut done = Vec::new();
        for (i, child) in self.leaving.iter().enumerate() {
            let t = (now - child.closing.unwrap_or(now)) * 1000.0;
            let m = if reduced { motion::FADE } else { motion::EXIT };
            let k = 1.0 - ease(m, t).clamp(0.0, 1.0);
            let start = child.panel.alphaValue().min(1.0);
            child.panel.setAlphaValue(start.min(k));
            if !reduced && child.view.ivars().get() != Kind::Tip {
                transform(child, pt(SCALE_FROM) + (1.0 - pt(SCALE_FROM)) * k);
            }
            if t >= motion_ms(m) {
                done.push(i);
            } else {
                moving = true;
            }
        }
        for i in done.into_iter().rev() {
            let child = self.leaving.remove(i);
            remove(&self.parent, &child);
        }
        if REDRAW.replace(false) {
            for view in self.views() {
                view.setNeedsDisplay(true);
            }
        }
        moving
    }

    fn views(&self) -> Vec<Retained<ChromeView>> {
        let mut out = Vec::new();
        if let Some(t) = &self.tip {
            out.push(t.child.view.clone());
        }
        if let Some(c) = &self.card {
            out.push(c.child.view.clone());
        }
        if let Some(p) = &self.command {
            out.push(p.child.view.clone());
            out.push(p.scrim.view.clone());
        }
        if let Some(m) = &self.menu {
            out.push(m.child.view.clone());
        }
        out
    }

    fn redraw(view: &ChromeView) {
        view.setNeedsDisplay(true);
    }

    fn mouse(&mut self, kind: Kind, at: NSPoint, down: bool) {
        self.input(false);
        let now = crate::telemetry::now();
        match kind {
            Kind::Card => {
                let Some(card) = &mut self.card else {
                    return;
                };
                let hit = card.buttons.iter().position(|b| contains(b.rect, at));
                if down {
                    if let Some(i) = hit {
                        card.focus = i;
                    }
                    Chrome::redraw(&card.child.view);
                } else if let Some(i) = hit {
                    let action = card.buttons[i].action.clone();
                    self.press(action, now);
                }
            }
            Kind::Scrim => {
                if down {
                    self.close_palette(now);
                }
            }
            Kind::Palette => {
                if down {
                    return;
                }
                if let Some(i) = self.command_at(at) {
                    let id = self.filtered().get(i).map(|c| c.id.clone());
                    if let Some(id) = id {
                        self.actions.push(Action::Run(id));
                        self.close_palette(now);
                    }
                }
            }
            Kind::Menu => {
                if down {
                    return;
                }
                let Some(menu) = &self.menu else {
                    return;
                };
                let row = pt(size::ROW);
                let y = at.y - menu.child.content.origin.y - pt(space::XS);
                if y >= 0.0 && contains(menu.child.content, at) {
                    #[expect(
                        clippy::cast_possible_truncation,
                        clippy::cast_sign_loss,
                        reason = "a row index"
                    )]
                    let i = (y / row) as usize;
                    if let Some(item) = menu.items.get(i) {
                        let id = item.id.clone();
                        self.actions.push(Action::Choose(id));
                        self.close_menu(now);
                    }
                } else {
                    self.close_menu(now);
                }
            }
            Kind::Tip => {}
        }
    }

    fn press(&mut self, action: Action, now: f64) {
        match action {
            Action::Dismiss(_) | Action::Try(_) => {
                self.actions.push(action);
                self.close_card(now);
            }
            // The card's own close is the director moment's first step: the shell drives it.
            other => self.actions.push(other),
        }
    }

    fn hover(&mut self, kind: Kind, at: Option<NSPoint>) {
        match kind {
            Kind::Card => {
                if let Some(card) = &mut self.card {
                    let hit =
                        at.and_then(|a| card.buttons.iter().position(|b| contains(b.rect, a)));
                    if hit != card.hover {
                        card.hover = hit;
                        Chrome::redraw(&card.child.view);
                    }
                }
            }
            Kind::Palette => {
                if let Some(a) = at
                    && let Some(i) = self.command_at(a)
                    && let Some(p) = &mut self.command
                    && p.focus != i
                {
                    p.focus = i;
                    Chrome::redraw(&p.child.view);
                }
            }
            Kind::Menu => {
                if let Some(menu) = &mut self.menu
                    && let Some(a) = at
                {
                    let y = a.y - menu.child.content.origin.y - pt(space::XS);
                    #[expect(
                        clippy::cast_possible_truncation,
                        clippy::cast_sign_loss,
                        reason = "a row index"
                    )]
                    let i = (y / pt(size::ROW)).max(0.0) as usize;
                    if i < menu.items.len() && i != menu.focus {
                        menu.focus = i;
                        Chrome::redraw(&menu.child.view);
                    }
                }
            }
            Kind::Scrim | Kind::Tip => {}
        }
    }

    fn scroll(&mut self, kind: Kind, dy: f64) {
        if kind == Kind::Palette
            && let Some(p) = &mut self.command
        {
            let rows = palette_rows(&p.commands, &p.query);
            let content = rows.iter().map(Row::height).sum::<f64>() + 2.0 * pt(space::XS);
            let max = (content - pt(size::PALETTE_LIST)).max(0.0);
            p.scroll = (p.scroll - dy).clamp(0.0, max);
            Chrome::redraw(&p.child.view);
        }
    }

    fn key(&mut self, kind: Kind, chars: &str, shift: bool) -> bool {
        self.input(true);
        let now = crate::telemetry::now();
        match kind {
            Kind::Card => {
                let Some(card) = &mut self.card else {
                    return false;
                };
                match chars {
                    "\t" | "\u{19}" => {
                        let n = card.buttons.len();
                        card.focus = if shift || chars == "\u{19}" {
                            (card.focus + n - 1) % n
                        } else {
                            (card.focus + 1) % n
                        };
                        Chrome::redraw(&card.child.view);
                        true
                    }
                    "\r" | " " => {
                        let action = card.buttons[card.focus].action.clone();
                        self.press(action, now);
                        true
                    }
                    "\u{1b}" => {
                        self.close_card(now);
                        true
                    }
                    _ => false,
                }
            }
            Kind::Menu => {
                let Some(menu) = &mut self.menu else {
                    return false;
                };
                let n = menu.items.len();
                match chars.chars().next() {
                    Some('\u{f700}') => {
                        menu.focus = (menu.focus + n - 1) % n;
                        Chrome::redraw(&menu.child.view);
                        true
                    }
                    Some('\u{f701}') => {
                        menu.focus = (menu.focus + 1) % n;
                        Chrome::redraw(&menu.child.view);
                        true
                    }
                    Some('\r' | ' ') => {
                        let id = menu.items[menu.focus].id.clone();
                        self.actions.push(Action::Choose(id));
                        self.close_menu(now);
                        true
                    }
                    Some('\u{1b}') => {
                        self.close_menu(now);
                        true
                    }
                    _ => false,
                }
            }
            _ => false,
        }
    }

    fn query_changed(&mut self, text: String) {
        if let Some(p) = &mut self.command {
            p.query = text;
            p.focus = 0;
            p.scroll = 0.0;
            Chrome::redraw(&p.child.view);
        }
    }

    fn query_command(&mut self, command: Sel) -> bool {
        self.input(true);
        let now = crate::telemetry::now();
        let n = self.filtered().len();
        let Some(p) = &mut self.command else {
            return false;
        };
        if command == sel!(moveUp:) {
            if n > 0 {
                p.focus = (p.focus + n - 1) % n;
            }
        } else if command == sel!(moveDown:) {
            if n > 0 {
                p.focus = (p.focus + 1) % n;
            }
        } else if command == sel!(insertNewline:) {
            let id = self
                .filtered()
                .get(self.command.as_ref().map_or(0, |p| p.focus))
                .map(|c| c.id.clone());
            if let Some(id) = id {
                self.actions.push(Action::Run(id));
            }
            self.close_palette(now);
            return true;
        } else if command == sel!(cancelOperation:) {
            self.close_palette(now);
            return true;
        } else {
            return false;
        }
        self.keep_focus_visible();
        if let Some(p) = &self.command {
            Chrome::redraw(&p.child.view);
        }
        true
    }

    /// Scrolls the list so the focused command shows.
    fn keep_focus_visible(&mut self) {
        let Some(p) = &mut self.command else {
            return;
        };
        let rows = palette_rows(&p.commands, &p.query);
        let mut y = pt(space::XS);
        let mut index = 0;
        for row in &rows {
            if let Row::Command(_) = row {
                if index == p.focus {
                    let list = pt(size::PALETTE_LIST);
                    if y - p.scroll < 0.0 {
                        p.scroll = y - pt(space::XS);
                    } else if y + row.height() - p.scroll > list {
                        p.scroll = y + row.height() - list + pt(space::XS);
                    }
                    break;
                }
                index += 1;
            }
            y += row.height();
        }
    }

    /// The commands the query keeps, in order.
    fn filtered(&self) -> Vec<Command> {
        self.command.as_ref().map_or_else(Vec::new, |p| {
            palette_rows(&p.commands, &p.query)
                .into_iter()
                .filter_map(|r| match r {
                    Row::Command(c) => Some(c),
                    Row::Header(_) | Row::Empty => None,
                })
                .collect()
        })
    }

    /// The command row under `at`.
    fn command_at(&self, at: NSPoint) -> Option<usize> {
        let p = self.command.as_ref()?;
        let top = p.child.content.origin.y + pt(size::PALETTE_QUERY) + pt(size::HAIRLINE);
        let list = pt(size::PALETTE_LIST);
        if at.y < top || at.y > top + list || !contains(p.child.content, at) {
            return None;
        }
        let mut y = top + pt(space::XS) - p.scroll;
        let mut index = 0;
        for row in palette_rows(&p.commands, &p.query) {
            let h = row.height();
            if let Row::Command(_) = row {
                if at.y >= y && at.y < y + h {
                    return Some(index);
                }
                index += 1;
            }
            y += h;
        }
        None
    }
}

/// Removes a child window from the screen and from its parent.
fn remove(parent: &NSWindow, child: &Child) {
    parent.removeChildWindow(&child.panel);
    child.panel.orderOut(None);
}

/// Scales a child's view about its content's center (`scale-from` to 1).
fn transform(child: &Child, scale: f64) {
    let Some(layer) = child.view.layer() else {
        return;
    };
    let size = child.view.bounds().size;
    let (cx, cy) = (size.width / 2.0, size.height / 2.0);
    let t = objc2_quartz_core::CATransform3D::new_translation(-cx, -cy, 0.0)
        .concat(objc2_quartz_core::CATransform3D::new_scale(
            scale, scale, 1.0,
        ))
        .concat(objc2_quartz_core::CATransform3D::new_translation(
            cx, cy, 0.0,
        ));
    objc2_quartz_core::CATransaction::begin();
    objc2_quartz_core::CATransaction::setDisableActions(true);
    layer.setTransform(t);
    objc2_quartz_core::CATransaction::commit();
}

fn contains(r: NSRect, p: NSPoint) -> bool {
    p.x >= r.origin.x
        && p.x < r.origin.x + r.size.width
        && p.y >= r.origin.y
        && p.y < r.origin.y + r.size.height
}

/// A run's width in points.
fn width(text: &str, style: TypeStyle) -> f64 {
    crate::text::measure(text, style)
}

/// The size a text takes wrapped at `max` points.
fn bounded(text: &str, style: TypeStyle, max: f64) -> NSSize {
    let s = attributed(
        &[Segment {
            text: text.to_owned(),
            color: Oklch::new(0.0, 0.0, 0.0, 1.0),
        }],
        style,
        1.0,
    );
    s.boundingRectWithSize_options_context(
        NSSize::new(max, 10_000.0),
        NSStringDrawingOptions::UsesLineFragmentOrigin,
        None,
    )
    .size
}

/// A row of the palette's list.
#[derive(Clone, Debug, PartialEq)]
enum Row {
    Header(&'static str),
    Command(Command),
    Empty,
}

impl Row {
    fn height(&self) -> f64 {
        match self {
            Row::Header(_) => pt(typography::SMALL.line_height) + pt(space::S) + pt(space::XS),
            Row::Command(_) => pt(size::PALETTE_ITEM),
            Row::Empty => pt(size::PALETTE_ITEM) + 2.0 * pt(space::L),
        }
    }
}

/// Lowercases as Turkish does: İ to i, I to ı.
fn fold(s: &str) -> String {
    s.chars()
        .flat_map(|c| match c {
            'İ' => vec!['i'],
            'I' => vec!['ı'],
            other => other.to_lowercase().collect(),
        })
        .collect()
}

/// The id of the palette's "ask the director" command: the shell offers it when the director
/// can be asked; its row comes from the query (`tasarim-sistemi.md` §14.3).
pub(crate) const ASK: &str = "ask:";

/// The palette's rows for `query`: each group's title and the commands whose label holds the
/// query, case folded as Turkish. [`ASK`] is a row only when its own words hold the query (it
/// opens the director's box); when no command holds it, "Yönetmene sor: <query>" if the
/// director can be asked ([`ASK`] is among the commands), "Sonuç yok" otherwise.
fn palette_rows(commands: &[Command], query: &str) -> Vec<Row> {
    let words = query.trim();
    let q = fold(words);
    let mut rows = Vec::new();
    let mut group = None;
    for c in commands.iter().filter(|c| {
        let holds = fold(&c.label).contains(&q);
        if c.id == ASK {
            !q.is_empty() && holds
        } else {
            q.is_empty() || holds
        }
    }) {
        if group != Some(c.group) {
            rows.push(Row::Header(c.group));
            group = Some(c.group);
        }
        rows.push(Row::Command(c.clone()));
    }
    if rows.is_empty() {
        match commands.iter().find(|c| c.id == ASK) {
            Some(ask) if !words.is_empty() => {
                rows.push(Row::Header(ask.group));
                rows.push(Row::Command(Command {
                    id: format!("{ASK}{words}"),
                    label: format!("{}: {words}", ask.label),
                    ..ask.clone()
                }));
            }
            _ => rows.push(Row::Empty),
        }
    }
    rows
}

/// Fills a rounded rectangle.
fn fill(rect: NSRect, r: f64, c: Oklch) {
    color(c).setFill();
    NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(rect, r, r).fill();
}

/// The popover shadow under a rounded box, then the box in `raised`.
fn surface(rect: NSRect, r: f64, palette: &Palette, shadows: &[Shadow]) {
    for s in shadows {
        let spread = pt(s.spread);
        let grown = NSRect::new(
            NSPoint::new(rect.origin.x - spread, rect.origin.y - spread),
            NSSize::new(
                rect.size.width + 2.0 * spread,
                rect.size.height + 2.0 * spread,
            ),
        );
        if s.blur <= 0.0 {
            // A hairline ring: the grown box less the box, drawn as a ring around it.
            color(s.color).setFill();
            let ring = NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(
                grown,
                r + spread,
                r + spread,
            );
            ring.appendBezierPath(
                &NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(rect, r, r)
                    .bezierPathByReversingPath(),
            );
            ring.fill();
            continue;
        }
        NSGraphicsContext::saveGraphicsState_class();
        let shadow = NSShadow::new();
        shadow.setShadowColor(Some(&color(s.color)));
        shadow.setShadowBlurRadius(pt(s.blur));
        // The shadow's offset is in the unflipped base space: down is negative.
        shadow.setShadowOffset(NSSize::new(pt(s.x), -pt(s.y)));
        shadow.set();
        fill(grown, r + spread, palette.raised);
        NSGraphicsContext::restoreGraphicsState_class();
    }
    fill(rect, r, palette.raised);
}

/// Draws a text run at `at` (its top-left corner).
fn text(s: &str, style: TypeStyle, c: Oklch, at: NSPoint) {
    let a = attributed(
        &[Segment {
            text: s.to_owned(),
            color: c,
        }],
        style,
        1.0,
    );
    a.drawAtPoint(at);
}

/// Draws an icon in `c` in a `side`-point square at `at`.
fn icon(name: &str, at: NSPoint, side: f64, c: Oklch) {
    let Some((path, filled)) = crate::glyph::path(name, at, side) else {
        return;
    };
    let ns = color(c);
    ns.setStroke();
    ns.setFill();
    if filled {
        path.fill();
    }
    path.stroke();
}

/// Paints a chrome view from the chrome's state; when the chrome is busy, later.
fn paint(kind: Kind, view: &ChromeView) {
    let painted = CHROME.try_with(|cell| {
        let Ok(slot) = cell.try_borrow() else {
            return false;
        };
        let Some(chrome) = slot.as_ref() else {
            return true;
        };
        match kind {
            Kind::Tip => chrome.paint_tip(),
            Kind::Card => chrome.paint_card(),
            Kind::Scrim => fill(view.bounds(), 0.0, chrome.palette.scrim),
            Kind::Palette => chrome.paint_palette(),
            Kind::Menu => chrome.paint_menu(),
        }
        true
    });
    if !painted.unwrap_or(true) {
        REDRAW.set(true);
    }
}

impl Chrome {
    fn paint_tip(&self) {
        let Some(t) = &self.tip else {
            return;
        };
        let p = self.palette;
        let r = t.child.content;
        surface(r, pt(radius::M), p, self.shadow);
        let style = typography::SMALL;
        let a = attributed(
            &[Segment {
                text: t.text.clone(),
                color: p.text_secondary,
            }],
            style,
            1.0,
        );
        let inner = NSRect::new(
            NSPoint::new(r.origin.x + pt(space::M), r.origin.y + pt(space::S)),
            NSSize::new(
                r.size.width - 2.0 * pt(space::M),
                r.size.height - 2.0 * pt(space::S),
            ),
        );
        a.drawWithRect_options_context(inner, NSStringDrawingOptions::UsesLineFragmentOrigin, None);
    }

    fn paint_card(&self) {
        let Some(card) = &self.card else {
            return;
        };
        let p = self.palette;
        let r = card.child.content;
        let corner = pt(radius::XL);
        surface(r, corner, p, self.shadow);
        if card.spec.director {
            light(r, corner, p);
        }
        let pad = pt(space::M);
        let glyph = pt(size::ICON) - pt(space::XS);
        let head = typography::BODY_STRONG;
        let head_y = r.origin.y + pad;
        let (name, tint) = if card.spec.director {
            ("sparkle", p.text)
        } else {
            ("warning", p.warn)
        };
        icon(
            name,
            NSPoint::new(
                r.origin.x + pad,
                head_y + (pt(head.line_height) - glyph) / 2.0,
            ),
            glyph,
            tint,
        );
        text(
            &card.spec.title,
            head,
            p.text,
            NSPoint::new(r.origin.x + pad + glyph + pt(space::XS), head_y),
        );
        let body = attributed(
            &[Segment {
                text: card.spec.body.clone(),
                color: p.text_secondary,
            }],
            typography::BODY,
            1.0,
        );
        body.drawWithRect_options_context(
            card.body,
            NSStringDrawingOptions::UsesLineFragmentOrigin,
            None,
        );
        for (i, b) in card.buttons.iter().enumerate() {
            let hovered = card.hover == Some(i);
            let rm = pt(radius::M);
            let label_color = match b.variant {
                Variant::Primary => {
                    let mut c = p.primary;
                    if hovered {
                        c.alpha *= opacity::PRIMARY_HOVER;
                    }
                    fill(b.rect, rm, c);
                    p.on_primary
                }
                Variant::Ghost => {
                    if hovered {
                        fill(b.rect, rm, p.hover);
                        p.text
                    } else {
                        p.text_secondary
                    }
                }
            };
            let style = typography::LABEL;
            let w = width(&b.label, style);
            text(
                &b.label,
                style,
                label_color,
                NSPoint::new(
                    b.rect.origin.x + (b.rect.size.width - w) / 2.0,
                    b.rect.origin.y + (b.rect.size.height - pt(style.line_height)) / 2.0,
                ),
            );
            if self.keyboard && card.focus == i {
                ring(b.rect, rm, p);
            }
        }
    }

    #[expect(
        clippy::many_single_char_names,
        clippy::too_many_lines,
        reason = "p the palette, r the box, x and y the pen; the palette's parts in order"
    )]
    fn paint_palette(&self) {
        let Some(pu) = &self.command else {
            return;
        };
        let p = self.palette;
        let r = pu.child.content;
        surface(r, pt(radius::XXL), p, self.shadow);
        NSGraphicsContext::saveGraphicsState_class();
        NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(
            r,
            pt(radius::XXL),
            pt(radius::XXL),
        )
        .addClip();
        let query_h = pt(size::PALETTE_QUERY);
        icon(
            "search",
            NSPoint::new(
                r.origin.x + pt(space::L),
                r.origin.y + (query_h - pt(size::ICON)) / 2.0,
            ),
            pt(size::ICON),
            p.text_tertiary,
        );
        let hair = pt(size::HAIRLINE);
        fill(
            NSRect::new(
                NSPoint::new(r.origin.x, r.origin.y + query_h),
                NSSize::new(r.size.width, hair),
            ),
            0.0,
            p.line,
        );
        let list_top = r.origin.y + query_h + hair;
        let list_h = pt(size::PALETTE_LIST);
        NSGraphicsContext::saveGraphicsState_class();
        NSBezierPath::bezierPathWithRect(NSRect::new(
            NSPoint::new(r.origin.x, list_top),
            NSSize::new(r.size.width, list_h),
        ))
        .addClip();
        let pad = pt(space::XS);
        let mut y = list_top + pad - pu.scroll;
        let mut index = 0;
        for row in palette_rows(&pu.commands, &pu.query) {
            let h = row.height();
            match &row {
                Row::Header(title) => text(
                    title,
                    typography::SMALL,
                    p.text_tertiary,
                    NSPoint::new(r.origin.x + pad + pt(space::S), y + pt(space::S)),
                ),
                Row::Command(c) => {
                    let item = NSRect::new(
                        NSPoint::new(r.origin.x + pad, y),
                        NSSize::new(r.size.width - 2.0 * pad, h),
                    );
                    let focused = index == pu.focus;
                    if focused {
                        fill(item, pt(radius::M), p.selected);
                    }
                    let x = item.origin.x + pt(space::S);
                    icon(
                        c.icon,
                        NSPoint::new(x, y + (h - pt(size::ICON)) / 2.0),
                        pt(size::ICON),
                        p.text_tertiary,
                    );
                    let body = typography::BODY;
                    text(
                        &c.label,
                        body,
                        if focused { p.text } else { p.text_secondary },
                        NSPoint::new(
                            x + pt(size::ICON) + pt(space::S),
                            y + (h - pt(body.line_height)) / 2.0,
                        ),
                    );
                    if !c.shortcut.is_empty() {
                        let keys: String = c.shortcut.concat();
                        let style = typography::CAPTION;
                        let w = width(&keys, style);
                        text(
                            &keys,
                            style,
                            p.text_tertiary,
                            NSPoint::new(
                                item.origin.x + item.size.width - pt(space::S) - w,
                                y + (h - pt(style.line_height)) / 2.0,
                            ),
                        );
                    }
                    index += 1;
                }
                Row::Empty => text(
                    "Sonuç yok",
                    typography::BODY,
                    p.text_tertiary,
                    NSPoint::new(r.origin.x + pt(space::L), y + pt(space::L)),
                ),
            }
            y += h;
        }
        NSGraphicsContext::restoreGraphicsState_class();
        let foot_y = list_top + list_h;
        fill(
            NSRect::new(
                NSPoint::new(r.origin.x, foot_y),
                NSSize::new(r.size.width, hair),
            ),
            0.0,
            p.line,
        );
        let mut x = r.origin.x + pt(space::L);
        let item_h = pt(size::PALETTE_ITEM);
        for (keys, words) in [("↑↓", "gez"), ("↵", "seç"), ("esc", "kapat")] {
            let style = typography::CAPTION;
            let kw = width(keys, style) + 2.0 * pt(space::XS);
            let kh = pt(style.line_height) + 2.0 * pt(space::XXS);
            let ky = foot_y + hair + (item_h - kh) / 2.0;
            let cap = NSRect::new(NSPoint::new(x, ky), NSSize::new(kw, kh));
            // The keycap: an `edge` hairline inside it, as `.ui-kbd`.
            let edge = NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(
                cap,
                pt(radius::XS),
                pt(radius::XS),
            );
            edge.appendBezierPath(
                &NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(
                    NSRect::new(
                        NSPoint::new(cap.origin.x + hair, cap.origin.y + hair),
                        NSSize::new(cap.size.width - 2.0 * hair, cap.size.height - 2.0 * hair),
                    ),
                    pt(radius::XS) - hair,
                    pt(radius::XS) - hair,
                )
                .bezierPathByReversingPath(),
            );
            color(p.edge).setFill();
            edge.fill();
            text(
                keys,
                style,
                p.text_tertiary,
                NSPoint::new(x + pt(space::XS), ky + pt(space::XXS)),
            );
            x += kw + pt(space::XS);
            let small = typography::SMALL;
            text(
                words,
                small,
                p.text_tertiary,
                NSPoint::new(x, foot_y + hair + (item_h - pt(small.line_height)) / 2.0),
            );
            x += width(words, small) + pt(space::L);
        }
        NSGraphicsContext::restoreGraphicsState_class();
    }

    #[expect(
        clippy::many_single_char_names,
        reason = "p the palette, r the box, m the menu, x and y the pen"
    )]
    fn paint_menu(&self) {
        let Some(m) = &self.menu else {
            return;
        };
        let p = self.palette;
        let r = m.child.content;
        surface(r, pt(radius::XL), p, self.shadow);
        let pad = pt(space::XS);
        let row = pt(size::ROW);
        for (i, item) in m.items.iter().enumerate() {
            let y = r.origin.y + pad + row * crate::time::float(i64::try_from(i).unwrap_or(0));
            let rect = NSRect::new(
                NSPoint::new(r.origin.x + pad, y),
                NSSize::new(r.size.width - 2.0 * pad, row),
            );
            if i == m.focus {
                fill(rect, pt(radius::M), p.selected);
            }
            let x = rect.origin.x + pt(space::S);
            if item.checked {
                icon(
                    "check",
                    NSPoint::new(x, y + (row - pt(size::ICON)) / 2.0),
                    pt(size::ICON),
                    p.text,
                );
            }
            let body = typography::BODY;
            text(
                &item.label,
                body,
                p.text,
                NSPoint::new(
                    x + pt(size::ICON) + pt(space::S),
                    y + (row - pt(body.line_height)) / 2.0,
                ),
            );
        }
    }
}

/// The keyboard focus ring: `size.ring` in `ring`, `size.ring-offset` outside the control.
fn ring(rect: NSRect, r: f64, p: &Palette) {
    let off = pt(size::RING_OFFSET);
    let w = pt(size::RING);
    let outer = NSRect::new(
        NSPoint::new(rect.origin.x - off - w, rect.origin.y - off - w),
        NSSize::new(
            rect.size.width + 2.0 * (off + w),
            rect.size.height + 2.0 * (off + w),
        ),
    );
    let inner = NSRect::new(
        NSPoint::new(rect.origin.x - off, rect.origin.y - off),
        NSSize::new(rect.size.width + 2.0 * off, rect.size.height + 2.0 * off),
    );
    let path =
        NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(outer, r + off + w, r + off + w);
    path.appendBezierPath(
        &NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(inner, r + off, r + off)
            .bezierPathByReversingPath(),
    );
    color(p.ring).setFill();
    path.fill();
}

/// The card's corner light: a radial Kutup gradient from the top-left corner, 90 % × 120 % of
/// the card, `card-light-near` at the corner, `card-light-far` at 45 %, clear at 70 %; stops
/// sampled in Oklab so the sRGB interpolation between them follows the panels' CSS.
#[expect(
    clippy::many_single_char_names,
    reason = "r the box, p the palette; a, b, x, y, t the interpolation's own names"
)]
fn light(r: NSRect, corner: f64, p: &Palette) {
    let near = pt(opacity::CARD_LIGHT_NEAR);
    let far = pt(opacity::CARD_LIGHT_FAR);
    let stops = 8;
    let mut colors = Vec::new();
    let mut locations = Vec::new();
    let mix = |a: Oklch, b: Oklch, t: f64, alpha: f64| {
        let lab = |c: Oklch| {
            let h = f64::from(c.h).to_radians();
            [
                f64::from(c.l),
                f64::from(c.c) * h.cos(),
                f64::from(c.c) * h.sin(),
            ]
        };
        let (x, y) = (lab(a), lab(b));
        let m = [
            x[0] + (y[0] - x[0]) * t,
            x[1] + (y[1] - x[1]) * t,
            x[2] + (y[2] - x[2]) * t,
        ];
        let c = (m[1] * m[1] + m[2] * m[2]).sqrt();
        #[expect(clippy::cast_possible_truncation, reason = "token-sized values")]
        let out = Oklch::new(
            m[0] as f32,
            c as f32,
            m[2].atan2(m[1]).to_degrees().rem_euclid(360.0) as f32,
            alpha as f32,
        );
        out
    };
    for i in 0..=stops {
        let t = crate::time::float(i) / crate::time::float(stops);
        colors.push(color(mix(p.ai_start, p.ai_end, t, near + (far - near) * t)));
        locations.push(0.45 * t);
    }
    colors.push(color(Oklch::new(p.ai_end.l, p.ai_end.c, p.ai_end.h, 0.0)));
    locations.push(0.7);
    let array = NSArray::from_retained_slice(&colors);
    // SAFETY: as many locations as colors, each in [0, 1], in order.
    let Some(gradient) = (unsafe {
        NSGradient::initWithColors_atLocations_colorSpace(
            NSGradient::alloc(),
            &array,
            locations.as_ptr(),
            &objc2_app_kit::NSColorSpace::sRGBColorSpace(),
        )
    }) else {
        return;
    };
    NSGraphicsContext::saveGraphicsState_class();
    NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(r, corner, corner).addClip();
    // An ellipse 90 % wide and 120 % tall at the corner: a circle scaled.
    let (rx, ry) = (0.9 * r.size.width, 1.2 * r.size.height);
    if let Some(ctx) = NSGraphicsContext::currentContext() {
        let cg = ctx.CGContext();
        objc2_core_graphics::CGContext::translate_ctm(Some(&cg), r.origin.x, r.origin.y);
        objc2_core_graphics::CGContext::scale_ctm(Some(&cg), 1.0, ry / rx);
    }
    gradient.drawFromCenter_radius_toCenter_radius_options(
        NSPoint::ZERO,
        0.0,
        NSPoint::ZERO,
        rx,
        objc2_app_kit::NSGradientDrawingOptions::empty(),
    );
    NSGraphicsContext::restoreGraphicsState_class();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(id: &str, label: &str, group: &'static str) -> Command {
        Command {
            id: id.into(),
            label: label.into(),
            group,
            icon: "play",
            shortcut: &[],
        }
    }

    #[test]
    fn the_palette_filters_as_turkish_folds_case_and_says_when_nothing_matches() {
        let commands = [
            c("undo", "Geri al", "Düzenle"),
            c("play", "Oynat", "Oynat"),
            c("ground", "Tuval zemini: %18 gri", "Görünüm"),
            c("i", "İzleri kaydır", "Görünüm"),
        ];
        let all = palette_rows(&commands, "");
        assert_eq!(all.len(), 3 + 4, "three groups, four commands");
        let some = palette_rows(&commands, "GERİ");
        assert_eq!(
            some,
            vec![Row::Header("Düzenle"), Row::Command(commands[0].clone())]
        );
        assert_eq!(palette_rows(&commands, "izler").len(), 2, "İ folds to i");
        assert_eq!(palette_rows(&commands, "yok böyle"), vec![Row::Empty]);
    }

    #[test]
    fn a_query_no_command_matches_asks_the_director_when_it_can_be_asked() {
        let mut commands = vec![c("undo", "Geri al", "Düzenle")];
        commands.push(Command {
            icon: "sparkle",
            ..c(ASK, "Yönetmene sor", "Yönetmen")
        });
        assert_eq!(
            palette_rows(&commands, "").len(),
            2,
            "the template is not a row"
        );
        let rows = palette_rows(&commands, " başlık daha geç gelsin ");
        assert_eq!(
            rows,
            vec![
                Row::Header("Yönetmen"),
                Row::Command(Command {
                    id: "ask:başlık daha geç gelsin".into(),
                    label: "Yönetmene sor: başlık daha geç gelsin".into(),
                    group: "Yönetmen",
                    icon: "sparkle",
                    shortcut: &[],
                })
            ]
        );
        assert_eq!(
            palette_rows(&commands, "geri").len(),
            2,
            "a command that matches wins"
        );
        // Its own words find it: it opens the director's box, it asks nothing.
        assert_eq!(
            palette_rows(&commands, "yö"),
            vec![Row::Header("Yönetmen"), Row::Command(commands[1].clone())]
        );
    }
}
