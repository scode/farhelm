//! The terminal's renderer: one session terminal's committed grid, painted as a single element.
//!
//! The supervisor emulates the terminal; the GUI only draws the grid protocol's committed screen
//! (`farhelm-grid-model`). [`TerminalView`] owns that model, because a terminal's grid is bulk data streamed for this
//! one attachment, not shared store state. It is deliberately uncached and notifies itself: a terminal's inputs are its
//! whole grid, which cannot go through the cache wrapper's computed-inputs comparison, and the terminal is the one
//! view that must redraw on every output it shows (R-WZMRH). Every change goes
//! through a method here that decides whether the screen changed and notifies, so a missed notification cannot leave a
//! stale grid on screen.
//!
//! Ported from the GPUI prototype's renderer (`crates/light/src/terminal` in the prototype repository), whose design
//! the port review kept: one custom element with no per-cell layout nodes, a shaped-row cache that survives scrolling,
//! printable ASCII shaped as one batch and split at its known one-byte cell boundaries, every other run kept whole so
//! combining marks and emoji sequences stay together, and ink clipped to the cell box the wire assigns so a fallback
//! glyph never moves later columns. The view also scrolls through the history, draws the local selection and underlines
//! the link the pointer rests on; the gestures behind them are its owner's ([`attached`]).
//!
//! [`attached`] holds the owner that connects a view to a terminal stream: when to attach, which view receives a
//! replay, and what the pane says while the stream is not live.
//!
//! [`chrome`] holds what that owner says about its stream (the red band, the reconnect card, the hold, the fault
//! ladder, the host frame and the inert veil) in a form the session's other kind of main surface, a directly
//! integrated agent's view ([`crate::direct_agent`]), draws too.
//!
//! [`attachments`] is the upload pipeline behind a paste or a drop. That view uses it too, taking each finished
//! upload as an attachment chip rather than typing its path, so it is shared with the crate, not private to the
//! terminal.

pub mod attached;
pub(crate) mod attachments;
pub(crate) use attachments::{Carried, install_carried, post_window_uploads};
mod blocks;
pub(crate) mod chrome;
pub(crate) mod disclosure;
mod drag_notice;
pub(crate) mod files;
pub(crate) mod set;
mod style;
#[cfg(test)]
mod tests;
pub(crate) mod text_size;
pub(crate) mod tunnels;

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use farhelm_grid_model::{
    ApplyEffects, Cursor, CursorShape, Damage, GridError, GridModel, GridOutput, GridRow,
    HistoryOrigin, LinkKind, Position, ReadingPlace, Selection, SelectionMode, TerminalLink,
    TerminalState, ViewRow, Viewport, colors, display_text, web_target,
};
use farhelm_input_mapping::Platform;
use farhelm_input_mapping::cursor::move_to_cell;
use farhelm_input_mapping::pointer::Geometry;
use farhelm_proto::grid::GridInput;
use gpui::{
    App, Bounds, ContentMask, Context, Element, ElementId, FontFeatures, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, Modifiers, PathBuilder, Pixels, Point, Render,
    ShapedLine, Size, TextAlign, TextRun, Window, fill, font, point, px, size,
};

use crate::assets::TERMINAL_FONT;
use crate::components::ScrollbarLines;
use crate::render_count;
use crate::theme::{self, TERMINAL, TerminalColor};
use style::{ResolvedStyle, Underline};

/// The key that gives a drag to Farhelm when the terminal program has mouse reporting enabled.
/// The gesture and the drag-copy notice use the same platform choice so the notice always names
/// the key that actually takes over the drag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SelectionModifier {
    Option,
    Shift,
}

impl SelectionModifier {
    /// Option on macOS and Shift on Linux, as R-D132T specifies for terminal selection.
    fn for_platform(platform: Platform) -> Self {
        match platform {
            Platform::Mac => Self::Option,
            Platform::Linux => Self::Shift,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Option => "Option",
            Self::Shift => "Shift",
        }
    }

    /// The forcing key still takes over when another modifier is held with it.
    fn is_held(self, modifiers: Modifiers) -> bool {
        match self {
            Self::Option => modifiers.alt,
            Self::Shift => modifiers.shift,
        }
    }
}

/// The terminal's text size in whole points, within the old app's range.
///
/// Only whole sizes from 9 to 28 ever reach the text system (R-WNZFC, the glyph-atlas rule): GPUI never evicts a
/// rasterized glyph, so each distinct size a terminal is drawn at stays in memory for the app's life, and a bounded set
/// of sizes bounds what zooming adds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextSize(u8);

impl TextSize {
    /// The smallest size, in points.
    pub const MIN: u8 = 9;
    /// The largest size, in points.
    pub const MAX: u8 = 28;
    /// The old app's default terminal text size, and the size while the helm's preference is unset.
    pub const DEFAULT: TextSize = TextSize(14);

    /// A size in points, clamped into the supported range.
    pub fn new(points: u8) -> Self {
        Self(points.clamp(Self::MIN, Self::MAX))
    }

    /// The size in points.
    pub fn points(self) -> u8 {
        self.0
    }
}

// The helm stores the size as its `terminal_text_size` preference and refuses a write outside this range, so the two
// ranges must be one: a size the view clamps differently from the helm would be written and refused, or stored and
// drawn at another size.
const _: () = assert!(
    *farhelm_proto::ui_channel::TERMINAL_TEXT_SIZE_RANGE.start() == TextSize::MIN as u32
        && *farhelm_proto::ui_channel::TERMINAL_TEXT_SIZE_RANGE.end() == TextSize::MAX as u32
);

/// Give the first staged file path a terminal shows the hover a resting pointer gives it, terminals with focus first,
/// and say whether one did: what an agent build's [`crate::agent_startup::HoverStagedTerminalFile`] does (its docs say
/// why it exists and how long the hover lasts). Agent builds and tests only.
#[cfg(any(feature = "agent", test))]
pub(crate) fn hover_staged_file(cx: &mut App) -> bool {
    attached::hover_staged_file(cx)
}

/// The terminal font's measured character in logical pixels, and the font size its glyphs are shaped at.
///
/// This is the old app's measurement (`measureChar` in grid-terminal.js at the reference commit): the advance of "W"
/// and the font's ascent plus descent, both unrounded. It is not yet the cell: `CellMetrics::cell_size` rounds it the
/// way the old app did, which depends on the grid's size and the display's pixel ratio, so the element works the cell
/// out each time it lays out. The only way to make one is [`CellMetrics::measure`], so a font size outside
/// [`TextSize`]'s whole points can never reach the text system.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CellMetrics {
    char_width: f32,
    char_height: f32,
    font_size: f32,
}

impl CellMetrics {
    /// A measurement from explicit values, or `None` when any is not a positive finite number: a zero or NaN cell
    /// would reach layout and clipping, and a panic here would abort inside a platform callback. Private, so the
    /// font size always comes from a [`TextSize`] (tests in this module use it with made-up numbers).
    fn new(char_width: f32, char_height: f32, font_size: f32) -> Option<Self> {
        [char_width, char_height, font_size]
            .into_iter()
            .all(|v| v.is_finite() && v > 0.0)
            .then_some(Self {
                char_width,
                char_height,
                font_size,
            })
    }

    /// Measure the terminal font at `size`, as the old app measured its canvas text: the advance of "W", and the
    /// font's ascent plus descent (line height 1, no leading). `None` when the text system cannot measure the font,
    /// which the caller treats as "keep the previous metrics".
    pub fn measure(size: TextSize, cx: &App) -> Option<Self> {
        let font_size = px(f32::from(size.points()));
        let text_system = cx.text_system();
        let id = text_system.resolve_font(&font(TERMINAL_FONT));
        let advance = text_system.advance(id, font_size, 'W').ok()?.width;
        // The platforms disagree on the descent's sign: the Linux text system reports it as a negative offset from
        // the baseline, while GPUI's own baseline arithmetic treats it as a distance. Its size is what matters here.
        let height = text_system.ascent(id, font_size) + text_system.descent(id, font_size).abs();
        Self::new(f32::from(advance), f32::from(height), f32::from(font_size))
    }

    /// The cell, in logical pixels, that a `cols` by `rows` grid is drawn at on a display of `scale` device pixels per
    /// logical pixel: the character rounded as the old app's `cellFor` did ([`Geometry::for_character`]). Zero when
    /// the grid has no size yet, which draws nothing.
    fn cell_size(self, cols: u16, rows: u16, scale: f32) -> Size<f32> {
        Geometry::for_character(
            f64::from(self.char_width),
            f64::from(self.char_height),
            cols,
            rows,
            f64::from(scale),
        )
        .map_or(Size::default(), |g| {
            size(g.cell_width as f32, g.cell_height as f32)
        })
    }

    /// The character's height rounded up to whole device pixels: the height `cell_size` starts from before it spreads
    /// a grid's rounding over the rows, and the step between two rows' glyph baselines ([`Baselines`]). Computed in
    /// `f64` exactly as [`Geometry::for_character`] does, so the two never disagree by a pixel.
    fn device_row(self, scale: f32) -> f32 {
        (f64::from(self.char_height) * f64::from(scale)).ceil() as f32
    }

    /// The font size glyphs are shaped at. Crate-wide so a directly integrated agent's view
    /// ([`crate::direct_agent`]) draws its monospace transcript at the terminal's size.
    pub(crate) fn font_size(self) -> Pixels {
        px(self.font_size)
    }

    /// The font's line height in logical pixels, unrounded: the row height of a surface that lays monospace text out
    /// in ordinary rows rather than as a grid (the direct-agent view), so its rows step as a terminal's do.
    pub(crate) fn line_height(self) -> Pixels {
        px(self.char_height)
    }

    /// The advance of one character in logical pixels, unrounded: the direct-agent view's gutter and indents are
    /// whole characters wide.
    pub(crate) fn char_width(self) -> Pixels {
        px(self.char_width)
    }
}

/// Where the rows' glyphs go vertically: each row's baseline on a whole device pixel, exactly
/// [`CellMetrics::device_row`] device pixels below the row above's, starting where GPUI would put the first row's.
///
/// The cell height is the old app's (`CellMetrics::cell_size`), which keeps the whole grid a whole number of logical
/// pixels and so is usually not a whole number of device pixels: 167/9 logical pixels at 14 points for a 9-row grid on
/// a 2x display, which is 37.11 device pixels. GPUI rounds every glyph's baseline to a device pixel on its own, so
/// glyphs placed at their row's top land 37 or 38 device pixels below the row above, depending on where the
/// accumulated fraction crosses a half. The font's full block glyph is 37 device pixels tall at that size (measured in the
/// styles golden when it still drew that glyph), so a 38 step leaves a one-device-pixel stripe of background between two rows, once every few rows. Snapping
/// each row on its own to its rounded top does not help: the 38 step only moves to another pair of rows. Stepping by
/// the character's own height in device pixels removes that seam.
///
/// The price is that glyphs drift against their cells by the fraction the grid spreads over its rows. That stays under
/// half a logical pixel at the last row, because the grid's total height is the characters' whole device pixels
/// rounded to a whole logical pixel ([`Geometry::for_character`]); at scale 1 there is no drift at all. Backgrounds,
/// decorations, clipping and the cursor's box stay on the cells.
///
/// NOTE: This closes only the seam between rows, which is why the block elements (U+2580 to U+259F) are not glyphs
/// at all ([`blocks`]). On a 2x display the font's full block met the next row's only at 14 (the default), 17, 20 and
/// 28 points; at the other sizes measured (9 to 13, 15, 16, 18, 19, 22, 24 and 26) the glyph is shorter than the
/// cell, so a stripe of background showed below every row with or without this. That was measured with a probe scene
/// in the goldens harness; 1x displays were not measured. Box-drawing verticals met at every size measured, because
/// their glyphs reach past their box, so they stay glyphs and this is what keeps them joined.
#[derive(Clone, Copy, Debug)]
struct Baselines {
    /// The grid's top edge, in logical pixels.
    top: f32,
    /// The cell height in logical pixels: the line height GPUI centers each glyph row in.
    cell_height: f32,
    /// The step between consecutive rows' baselines, in whole device pixels.
    device_row: f32,
    /// Device pixels per logical pixel.
    scale: f32,
}

impl Baselines {
    /// The `y` to hand GPUI as the origin of a line in grid row `row` with the given ascent and descent (the shaped
    /// line's own), so GPUI's baseline arithmetic in `paint_line` (the line height minus ascent and descent, halved,
    /// plus the ascent) lands the baseline on this row's whole device pixel. The same metrics from the same font give
    /// every row the same offset, so the step between rows is exactly `device_row`; a fallback font's run keeps its
    /// own centering, and its rows step the same way.
    fn origin_y(self, row: usize, ascent: f32, descent: f32) -> f32 {
        let offset = (self.cell_height - ascent - descent) / 2. + ascent;
        let first = ((self.top + offset) * self.scale).round();
        (first + row as f32 * self.device_row) / self.scale - offset
    }
}

/// Whether the terminal has focus and where its cursor blink is. An unfocused terminal draws its cursor outlined,
/// whatever the blink phase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CursorPhase {
    pub focused: bool,
    pub on: bool,
}

impl Default for CursorPhase {
    fn default() -> Self {
        Self {
            focused: false,
            on: true,
        }
    }
}

/// One screen row and its shaped glyphs, kept until the row's contents, colors or geometry change. `Rc` keeps the
/// cache on GPUI's foreground thread.
struct CachedRow {
    row: GridRow,
    shaped: RefCell<Option<Vec<PaintRun>>>,
}

/// One wire run: its resolved style shared by the glyph pieces it was split into.
struct PaintRun {
    col: u16,
    width: u16,
    style: ResolvedStyle,
    pieces: Vec<PaintPiece>,
    plain_flow: bool,
    /// The block element this run's one cell holds, drawn as rectangles of the cell in place of `pieces` (which is
    /// then empty).
    block: Option<blocks::Block>,
}

/// A shaped fragment with its wire-relative column and box width, kept apart from the font's advance so a glyph wider
/// or narrower than its cells never moves the cells after it.
struct PaintPiece {
    col: u16,
    width: u16,
    line: ShapedLine,
}

/// What one row of the view shows: a line of the program's (on the screen or in history), the notice that some
/// earlier output was lost, or nothing (a line the view reaches that is not there yet).
#[derive(Clone)]
enum ShownRow {
    Line(Rc<CachedRow>),
    Notice,
    Blank,
}

/// The notice line's words above history that recovery lost part of (`TRIMMED_TEXT` in grid-terminal.js at the
/// reference commit; R-RVW58).
pub(crate) const TRIMMED_TEXT: &str = "Some earlier output could not be recovered";

/// The painted row and the text exposed to automation must name the same cause.
fn notice_text(state: Option<TerminalState>) -> &'static str {
    if state.is_some_and(|state| state.history_limited) {
        "Earlier output was dropped to fit the scrollback limit"
    } else {
        TRIMMED_TEXT
    }
}

/// Keep the old app's selection opacity (`SELECTION_COLOR` in grid-terminal.js) for both light and dark ink.
const SELECTION_ALPHA: f32 = 0.3;

/// One terminal's committed screen and its scrollback, and the view that paints them.
///
/// ## Scrollback
///
/// The view is a window of the screen's height onto one list of lines: the history the model holds, then the screen,
/// with the notice line on top when earlier output was lost, as in the old app (grid-terminal.js's "Scrollback"
/// at the reference commit). Following the bottom, the rows are the screen; scrolled back, the window is anchored to
/// the number of its top line ([`Viewport`]), so it stays on the same text while output continues and while the
/// oldest history is dropped. Across a history reset R-SA04J locates the row by logical line and cell. A live alternate
/// screen hides history. After exit, history is reachable above the final frame. The owner moves the view
/// ([`TerminalView::scroll_pixels`], [`TerminalView::scroll_lines`]) and brings it back to the bottom when the user
/// sends the program input ([`TerminalView::follow`]).
pub struct TerminalView {
    model: GridModel,
    /// A reconnect stages a second view while the user can still scroll the
    /// first. Each keeps its own run number from its attachment's Hello.
    agent_generation: Option<i64>,
    /// The screen's rows, cached with their shaped glyphs.
    rows: Vec<Rc<CachedRow>>,
    /// Where the view is: following the bottom, or anchored to a line.
    viewport: Viewport,
    /// The old numbers are gone. Keep the place until the replacement lines
    /// arrive, even if the sender starts over again during a resize drag.
    pending_place: Option<ReadingPlace>,
    /// A first replay cut short can be shown before the previous visit's
    /// place has been restored. Once the user scrolls that snapshot or
    /// a replay completes, even following the bottom is a choice to keep.
    owns_place: bool,
    /// The earliest boundary seen during catch-up. Used only at the swap,
    /// after the user finishes scrolling the old view. Subsequent captures
    /// use the model's own current numbering.
    attach_origin: Option<HistoryOrigin>,
    /// Logical pixels scrolled to the right on an ended alternate screen. The owner
    /// moves the element as a whole so rows keep their original columns, including
    /// wide characters and links that straddle the edge of the pane.
    pan: f32,
    /// What the element draws, row by row: the screen while following, otherwise the lines from the view's top.
    shown: Vec<ShownRow>,
    /// The history lines shown now, cached with their shaped glyphs by line number, so scrolling a line at a time
    /// shapes one new line. Holds only what is shown; cleared when line numbers stop meaning the same lines.
    history_rows: HashMap<u64, Rc<CachedRow>>,
    /// The part of a line the wheel has moved past the view's top line, in pixels at `wheel_cell`, so a trackpad's
    /// small steps add up; a remainder gathered at another cell height (a text-size change) does not carry over.
    wheel_remainder: f32,
    wheel_cell: f32,
    /// The local selection, in line numbers like the viewport's anchor, so it spans history and screen and stays on
    /// its text while output arrives. A resize invalidates selection coordinates even before a history reset.
    /// R-SA04J never restores a selection. The owner clears it on user input. Trimmed as the oldest
    /// history it covers is dropped.
    selection: Option<Selection>,
    /// The view cell the pointer rests on, for links, as (column, row) of what is shown: its owner sets it as the
    /// pointer moves over the screen, `None` off it. A view cell, not a line, because the text under a still pointer
    /// changes when the view scrolls or output moves the screen.
    hover: Option<(u16, u16)>,
    /// The link under [`Self::hover`], found again whenever what the view shows changes (output, a scroll, following
    /// the screen again, a reset), so a hover never outlives the text it read: a redraw that changes, moves or removes
    /// the link drops it, and one that brings a link under a still pointer shows it.
    hovered_link: Option<TerminalLink>,
    /// A path the grid model joined over a program's line break under [`Self::hover`], once the host said it has no
    /// file there: [`TerminalView::link_at`] then gives the row's own path in its place (R-1TGWM). It lasts for this
    /// hover only, until the model no longer finds that path under the pointer, so nothing about files is remembered
    /// between hovers (R-JTMKN).
    missing_join: Option<TerminalLink>,
    /// The current grid's paint record. Row and viewport changes withdraw it until paint records the new frame.
    painted_grid: Rc<Cell<Option<PaintedGrid>>>,
    /// The attached terminal confirmed that the current printed path names a downloadable file.
    path_hover_ready: bool,
    cols: u16,
    cursor: Option<Cursor>,
    visible: bool,
    state: Option<TerminalState>,
    metrics: CellMetrics,
    phase: CursorPhase,
}

impl TerminalView {
    /// Draw at `metrics` from now on: the text size changed ([`text_size`]). The owner refits the grid to it.
    ///
    /// Every row is shaped anew here, rather than as the program redraws its screen for the refitted grid: a
    /// disconnected terminal gets no such output, and must still show the new size at once (R-KG94Z).
    pub fn set_metrics(&mut self, metrics: CellMetrics, cx: &mut Context<Self>) {
        if self.metrics != metrics {
            self.painted_grid.set(None);
            self.metrics = metrics;
            self.invalidate_shapes();
            cx.notify();
        }
    }

    /// A view for a new attachment: an empty model behind its catch-up placeholder. A reconnect makes a new view, as a
    /// new attachment must start a new model.
    pub fn new(metrics: CellMetrics) -> Self {
        Self {
            model: GridModel::new(theme::TERMINAL_GRID),
            agent_generation: None,
            rows: Vec::new(),
            viewport: Viewport::default(),
            pending_place: None,
            owns_place: false,
            attach_origin: None,
            pan: 0.,
            shown: Vec::new(),
            history_rows: HashMap::new(),
            wheel_remainder: 0.,
            wheel_cell: 0.,
            selection: None,
            hover: None,
            hovered_link: None,
            missing_join: None,
            painted_grid: Rc::default(),
            path_hover_ready: false,
            cols: 0,
            cursor: None,
            visible: false,
            state: None,
            metrics,
            phase: CursorPhase::default(),
        }
    }

    /// Apply one delivery of decoded grid output, then redraw if what the view shows changed.
    ///
    /// The owner hands over a bounded batch per turn. Except at a screen switch, the view drains damage once per
    /// delivery. A message the protocol refuses ends the batch with its error and leaves the
    /// model as it stood before that message; the owner must end the attachment (the wire protocol's rule). Messages
    /// before it in the batch stay applied and are shown. Completed OSC 52 writes are merged into the returned effects
    /// (the last completed clipboard text wins), for the owner to act on.
    ///
    /// The effects come back beside the result, not inside its `Ok`, because the model hands out a completed write only
    /// once: a write that completed before a refused message is still the user's copy, and the owner must deliver it
    /// even as it ends the attachment.
    #[must_use = "completed OSC 52 writes are returned only once, even when a later message is refused"]
    pub fn apply(
        &mut self,
        messages: impl IntoIterator<Item = GridOutput>,
        cx: &mut Context<Self>,
    ) -> (ApplyEffects, Result<(), GridError>) {
        let mut merged = ApplyEffects::default();
        let mut result = Ok(());
        for message in messages {
            // Capture while the old rows still exist. The reset and all
            // their replacements can belong to this very same delivery.
            let reset = match &message {
                GridOutput::HistoryReset { origin } => Some((*origin, self.reading_place())),
                _ => None,
            };
            // Idle can reveal just the Hello. The first state can describe
            // an exited alternate screen with readable history (R-DQE5Y).
            // A running alternate screen still hides that history.
            let initial_exit = matches!(&message, GridOutput::State(state)
                if self.model.state().is_none() && state.exit.is_some());
            let switched = matches!(&message, GridOutput::State(state)
                if state.alt_screen != self.model.state().is_some_and(|old| old.alt_screen));
            let hello = match &message {
                GridOutput::Hello {
                    agent_generation,
                    origin,
                    ..
                } => Some((*agent_generation, *origin)),
                _ => None,
            };
            match self.model.apply_output(message) {
                Ok(effects) => {
                    // Only an accepted Hello identifies this view. A duplicate
                    // faults the stream and must leave the old snapshot intact.
                    if let Some((generation, origin)) = hello {
                        self.agent_generation = generation;
                        self.attach_origin = origin;
                    }
                    if let Some((origin, place)) = reset {
                        // Invalidate the physical anchor now. A second reset
                        // in this batch must never recapture a rejected place
                        // from rows that happened to reuse its row number.
                        self.viewport.follow();
                        self.pending_place = place.filter(|place| place.in_history(origin));
                        if !self.model.is_visible() {
                            self.narrow_attach_origin(origin);
                        }
                        self.missing_join = None;
                        self.path_hover_ready = false;
                    }
                    // A batch can switch screens twice. The first switch
                    // alone invalidates every primary-screen coordinate.
                    if switched {
                        if !initial_exit {
                            self.pending_place = None;
                            self.attach_origin = None;
                        }
                        self.sync(cx);
                    }
                    merged.clipboard_written |= effects.clipboard_written;
                    if effects.clipboard_text.is_some() {
                        merged.clipboard_text = effects.clipboard_text;
                    }
                }
                Err(error) => {
                    result = Err(error);
                    break;
                }
            }
        }
        self.sync(cx);
        (merged, result)
    }

    /// Release the catch-up placeholder once the helm says the replay is complete; refuses an incomplete first screen.
    pub fn mark_replay_complete(&mut self, cx: &mut Context<Self>) -> Result<(), GridError> {
        let result = self.model.mark_replay_complete();
        self.sync(cx);
        result
    }

    /// Change focus or the blink phase; repaints the cursor without reshaping anything.
    pub fn set_cursor_phase(&mut self, phase: CursorPhase, cx: &mut Context<Self>) {
        if self.phase != phase {
            self.phase = phase;
            cx.notify();
        }
    }

    /// The text the view shows, one line per row with trailing blanks trimmed, for the test bridge's `terminal_text`
    /// probe: the screen while following, the lines scrolled to otherwise (the notice line as its words). `None`
    /// behind the catch-up placeholder. Read from the paint cache, not the model, on purpose: a damage delivery the
    /// view missed must stay visible to automation instead of being hidden by the newer model.
    pub fn terminal_text(&self) -> Option<String> {
        self.visible.then(|| {
            self.shown
                .iter()
                .map(|row| match row {
                    ShownRow::Line(r) => r.row.text(0, self.cols).trim_end_matches(' ').to_owned(),
                    ShownRow::Notice => notice_text(self.state).to_owned(),
                    ShownRow::Blank => String::new(),
                })
                .collect::<Vec<_>>()
                .join("\n")
        })
    }

    /// Whether the view follows the bottom (the program's live screen) rather than showing history.
    pub fn is_following(&self) -> bool {
        self.viewport.is_following()
    }

    /// A reset during catch-up can extend history or shorten the retained
    /// prefix of a wrapped line. A place has to pass every cutoff. Keep
    /// just the most restrictive snapshot until we know the user's place.
    fn narrow_attach_origin(&mut self, next: Option<HistoryOrigin>) {
        self.attach_origin = self.attach_origin.zip(next).and_then(|(old, new)| {
            if (old.generation, old.clears) != (new.generation, new.clears)
                || (old.end_line, old.end_offset) <= (old.dropped, 0)
                || (new.end_line, new.end_offset) <= (new.dropped, 0)
            {
                None
            } else if (new.end_line, new.end_offset) < (old.end_line, old.end_offset) {
                Some(new)
            } else {
                Some(old)
            }
        });
    }

    /// The user's last choice remains authoritative during a partial resend.
    fn reading_place(&self) -> Option<ReadingPlace> {
        self.pending_place
            .or_else(|| ReadingPlace::capture(&self.model, &self.viewport))
    }

    /// Cancel both sources of a delayed restore (R-SA04J). The view holds
    /// the pending resend, but a reconnect can also consult the pane.
    fn cancel_restore(&mut self) {
        self.pending_place = None;
        self.owns_place = true;
    }

    /// Bring the view back to the bottom: the user sent the program input, which the old app answered by showing
    /// where it lands.
    pub fn follow(&mut self, cx: &mut Context<Self>) {
        self.cancel_restore();
        self.wheel_remainder = 0.;
        if self.viewport.follow() {
            self.update_shown();
            cx.notify();
        }
    }

    /// Scroll by whole lines, positive toward the live screen and negative into history: the page keys' step
    /// (Shift+PageUp and Shift+PageDown, a page less a line). Reaching the screen follows the bottom again.
    pub fn scroll_lines(&mut self, lines: i64, cx: &mut Context<Self>) {
        self.cancel_restore();
        self.wheel_remainder = 0.;
        if self.viewport.scroll_lines(&self.model, lines) {
            self.update_shown();
            cx.notify();
        }
    }

    /// Scroll by `pixels` toward older lines (negative toward the screen), at rows `cell_height` pixels tall, keeping
    /// the part of a line left over for the next step: the old app's wheel scrolling (grid-terminal.js's wheel
    /// listener at the reference commit), which moved the view's top by whole lines and remembered the rest.
    pub fn scroll_pixels(&mut self, pixels: f32, cell_height: f32, cx: &mut Context<Self>) {
        if cell_height.partial_cmp(&0.) != Some(std::cmp::Ordering::Greater) || pixels == 0. {
            return;
        }
        self.cancel_restore();
        let first = self.viewport.first(&self.model);
        let bottom = self.viewport.bottom(&self.model).saturating_sub(first) as f64;
        let top = self.viewport.top(&self.model).saturating_sub(first) as f64;
        let cell = f64::from(cell_height);
        let remainder = if self.wheel_cell == cell_height {
            f64::from(self.wheel_remainder)
        } else {
            0.
        };
        let next = (top * cell + remainder - f64::from(pixels)).clamp(0., bottom * cell);
        let index = (next / cell).round();
        self.wheel_remainder = (next - index * cell) as f32;
        self.wheel_cell = cell_height;
        if self.viewport.scroll_to(&self.model, first + index as u64) {
            self.update_shown();
            cx.notify();
        }
    }

    /// The exit and status lines can lift rows out of the pane. Paging and the scrollbar use the rows left in view.
    fn visible_grid_rows(&self) -> usize {
        self.rows
            .len()
            .saturating_sub(usize::from(self.viewport.top_padding()))
    }

    /// Count the visible share while retaining the same travel between oldest content and the live screen.
    pub fn scroll_position(&self) -> ScrollbarLines {
        if !self.visible {
            return ScrollbarLines {
                visible: 0,
                total: 0,
                top: 0,
            };
        }
        let first = self.viewport.first(&self.model);
        let history = self.viewport.bottom(&self.model).saturating_sub(first);
        let visible = self.visible_grid_rows();
        ScrollbarLines {
            visible,
            total: usize::try_from(history)
                .unwrap_or(usize::MAX)
                .saturating_add(visible),
            top: usize::try_from(self.viewport.top(&self.model).saturating_sub(first))
                .unwrap_or(usize::MAX),
        }
    }

    /// Move the view's top to `index` lines below the first line navigation can reach ([`Self::scroll_position`]),
    /// rounded to a line and kept in range; reaching the screen follows the bottom again. The scrollbar's move (the old
    /// app's `scrollToIndex`), which drops any part of a line the wheel had gathered, since the view now rests where
    /// the bar put it.
    pub fn scroll_to_index(&mut self, index: f32, cx: &mut Context<Self>) {
        self.cancel_restore();
        self.wheel_remainder = 0.;
        // `as` saturates, and a NaN becomes 0: a bar's position past either end clamps there.
        let index = index.round().max(0.) as u64;
        let first = self.viewport.first(&self.model);
        if self
            .viewport
            .scroll_to(&self.model, first.saturating_add(index))
        {
            self.update_shown();
            cx.notify();
        }
    }

    /// Drain the model's damage into the row cache and the view, and notify when anything shown changed. While the view
    /// is scrolled back any change can move what it shows (new history, dropped history, a changed screen line in
    /// view), so any damage redraws it then.
    fn sync(&mut self, cx: &mut Context<Self>) {
        let damage = self.model.take_damage();
        let history_changed = damage.history;
        // Discard obsolete numbers before restoring, so a complete resend in
        // one batch can redraw directly at its destination (R-SA04J).
        let reset = self.viewport.synchronize(&self.model, &damage) || damage.size;
        let before_restore = self.viewport.top(&self.model);
        // The sender's cutoff decides whether the row is owed. Neither
        // the screen nor the end of catch-up tells us when it will arrive.
        if let Some(place) = self.pending_place
            && place.restore(&self.model, &mut self.viewport)
        {
            self.pending_place = None;
        }
        let scrolled_change = self.viewport.top(&self.model) != before_restore
            || (!self.viewport.is_following() && damage != Damage::default());
        let selection = self.selection;
        self.selection = if reset {
            None
        } else {
            self.selection
                .and_then(|selection| selection.trim_before(self.oldest_line()))
        };
        let changed = self.update_grid(damage);
        self.update_shown_rows();
        let hovered_changed = self.refresh_hovered_link();
        let grid_changed = changed || reset || scrolled_change || hovered_changed;
        // A wrapped web link can start in history even if the visible cells did not change.
        if grid_changed || history_changed {
            self.painted_grid.set(None);
        }
        let hovered_web = self
            .hovered_link
            .as_ref()
            .is_some_and(|link| matches!(link.kind, LinkKind::Text | LinkKind::Osc { .. }));
        // Even if the hovered link stayed equal, history damage withdrew the paint record.
        // Restore it now so the next press can check which cell was painted (R-ESYF1).
        if grid_changed || (history_changed && hovered_web) || self.selection != selection {
            cx.notify();
        }
    }

    // ---- Selection ---------------------------------------------------------------------------------------------------

    /// The oldest line the model keeps: the first history line, or the screen's top line without history. A selection
    /// never reaches above it (`Selection::trim_before`).
    fn oldest_line(&self) -> u64 {
        self.model
            .history()
            .front()
            .map_or(self.model.screen_base(), |line| line.number)
    }

    /// The line shown in view row `row`, if any: a history or screen line by its number. The notice line is not text,
    /// so it stands for the oldest line below it, as a press on it did in the old app. Blank padding names no line.
    pub fn line_at_row(&self, row: u16) -> Option<u64> {
        let position = self.viewport.top(&self.model) + u64::from(row);
        let bottom = self.viewport.bottom(&self.model);
        if position >= bottom {
            let y = position - bottom;
            return (y < self.rows.len() as u64).then(|| self.model.screen_base() + y);
        }
        match self.viewport.row_at(&self.model, position) {
            ViewRow::Blank => None,
            ViewRow::Notice => Some(self.oldest_line()),
            ViewRow::Line(number) => Some(number),
        }
    }

    // ---- Links -------------------------------------------------------------------------------------------------------

    /// Whether view row `row` shows the notice line, which is not text and holds no link.
    pub fn row_is_notice(&self, row: u16) -> bool {
        matches!(self.shown.get(usize::from(row)), Some(ShownRow::Notice))
    }

    /// The link the pointer rests on, if any: a program's hyperlink (OSC 8) to a web address, a web address printed as
    /// text, or a file path printed as text, as the grid model finds them ([`TerminalView::link_at`]).
    pub fn hovered_link(&self) -> Option<&TerminalLink> {
        self.hovered_link.as_ref()
    }

    /// The link at `position` in the current text, whatever the pointer rests on: a click's release checks it is
    /// still the link its press was on, which for a printed path re-recognizes it from the live text, as the old app's
    /// `pathCurrent` did. A program's hyperlink or a printed web address owns its cells first; only text that is
    /// neither can be a printed path (the grid model's `path_link_at`).
    ///
    /// A program's hyperlink that is not a web address (`file://`, `ssh://`, anything else) is inert: this finds no
    /// link there, so it gets no underline, pointer, display, file check or click, and a press on it reaches a program
    /// that reports the mouse like a press on plain text. Its cells stay the hyperlink's, so no printed address or
    /// path is found there instead. Filtering here rather than in the hover alone keeps the hover and a release's
    /// check agreeing on what is a link. So does answering here with a row's own path where the host has no file at the
    /// path joined with the next row ([`TerminalView::take_row_path`]).
    pub fn link_at(&self, position: Position) -> Option<TerminalLink> {
        match self.model.link_at(position) {
            Some(link)
                if matches!(link.kind, LinkKind::Osc { .. })
                    && web_target(&link.uri, false).is_none() =>
            {
                None
            }
            Some(link) => Some(link),
            None => match self.model.path_link_at(position) {
                Some(link) if self.missing_join.as_ref() == Some(&link) => {
                    self.model.row_path_link_at(position)
                }
                found => found,
            },
        }
    }

    /// The host has no file it can read at the hovered path: when that path was joined over a program's line break, the
    /// link under the pointer becomes the row's own path, which the owner then checks like any other new hover
    /// (R-1TGWM). A path that was not joined stays the hovered link, and so does a row's own path once it was taken.
    /// That is what ends the asking when neither exists: giving up the row's path too would bring the joined one back,
    /// and the owner would ask the host about the two in turn for as long as the pointer rests there.
    fn take_row_path(&mut self) {
        let row_path = self
            .hover_position()
            .and_then(|position| self.model.row_path_link_at(position));
        if self.hovered_link != row_path {
            self.missing_join = self.hovered_link.take();
            self.refresh_hovered_link();
        }
    }

    /// The view cell in the middle of the first place what is shown now holds `needle` within one row, top row first,
    /// as (column, row) of what is shown; `None` when no row holds it, or for an empty `needle`. For an agent build's
    /// staged file hover ([`hover_staged_file`]), which hovers a printed path by its text: the middle cell, because
    /// the old capture rested the pointer on a path's middle, and any of its cells finds the whole link. Columns are
    /// counted in characters, which is exact for a row of single-width characters, as the staged transcripts are; a
    /// wide character before the match would put the cell to its left.
    #[cfg(any(feature = "agent", test))]
    pub fn find_shown(&self, needle: &str) -> Option<(u16, u16)> {
        if needle.is_empty() {
            return None;
        }
        (0..self.shown.len()).find_map(|row| {
            let row = u16::try_from(row).ok()?;
            if self.row_is_notice(row) {
                return None;
            }
            let (cols, line) = self.model.line(self.line_at_row(row)?)?;
            let text = line.text(0, cols);
            let at = text.find(needle)?;
            let col = text[..at].chars().count() + needle.chars().count() / 2;
            Some((u16::try_from(col).ok()?, row))
        })
    }

    /// Judge the evidence captured at lookup. Hover equality keeps the displayed link current.
    /// A link without a web address has no destination display.
    pub fn link_disclosure(
        &self,
        link: &TerminalLink,
    ) -> Option<farhelm_grid_model::LinkDisclosure> {
        self.model.link_disclosure(link)
    }

    /// The view cell the pointer rests on, as its owner last set it ([`TerminalView::set_hover`]).
    pub fn hover_cell(&self) -> Option<(u16, u16)> {
        self.hover
    }

    /// The pointer now rests on view cell `cell`, (column, row) of what is shown (`None`: off the screen); redraws
    /// when the link under it changed. A move within the same cell looks nothing up again: what the view shows has
    /// not changed, or the view would have looked it up already.
    pub fn set_hover(&mut self, cell: Option<(u16, u16)>, cx: &mut Context<Self>) {
        if self.hover == cell {
            return;
        }
        self.hover = cell;
        if self.refresh_hovered_link() {
            cx.notify();
        }
    }

    /// File readiness belongs to the current link. Movement and output both withdraw it when they change that link.
    /// They also end what is known of a missing joined path, once that path is no longer what the model finds there.
    fn refresh_hovered_link(&mut self) -> bool {
        if self.missing_join.is_some() {
            let found = self
                .hover_position()
                .and_then(|position| self.model.path_link_at(position));
            if found != self.missing_join {
                self.missing_join = None;
            }
        }
        let link = self.link_under_hover();
        if link == self.hovered_link {
            return false;
        }
        self.hovered_link = link;
        self.path_hover_ready = false;
        true
    }

    /// Apply the attached terminal's readiness for this link before the grid paints.
    fn set_path_hover_ready(&mut self, ready: bool, cx: &mut Context<Self>) {
        if self.path_hover_ready != ready {
            self.path_hover_ready = ready;
            cx.notify();
        }
    }

    /// The link under [`Self::hover`] in what the view shows now ([`TerminalView::link_at`]); none on the notice line.
    fn link_under_hover(&self) -> Option<TerminalLink> {
        self.link_at(self.hover_position()?)
    }

    /// Where in the text [`Self::hover`] is now; nowhere on the notice line, which is not text.
    fn hover_position(&self) -> Option<Position> {
        let (col, row) = self.hover?;
        if self.row_is_notice(row) {
            return None;
        }
        Some(Position {
            line: self.line_at_row(row)?,
            col,
        })
    }

    /// Project each stretch independently. Joining the outer endpoints would underline gaps, including hidden ink.
    fn underlined_rows(&self) -> Vec<(usize, Range<u16>)> {
        let Some(link) = &self.hovered_link else {
            return Vec::new();
        };
        if link.kind == LinkKind::Path && !self.path_hover_ready {
            return Vec::new();
        }
        (0..self.shown.len())
            .filter(|&row| matches!(self.shown[row], ShownRow::Line(_)))
            .filter_map(|row| Some((row, self.line_at_row(u16::try_from(row).ok()?)?)))
            .flat_map(|(row, line)| {
                link.ranges.iter().filter_map(move |range| {
                    let columns = range.columns(line, self.cols);
                    (!columns.is_empty()).then_some((row, columns))
                })
            })
            .collect()
    }

    /// The press must hit the same grid cell in the last paint. Pointer movement alone leaves that paint usable.
    fn web_link_was_painted(&self, at: Point<Pixels>, cell: (u16, u16)) -> bool {
        self.painted_grid.get().is_some_and(|painted| {
            let delta = at - painted.origin;
            painted.clip.contains(&at)
                && (f32::from(delta.x) / painted.cell.width).floor() == f32::from(cell.0)
                && (f32::from(delta.y) / painted.cell.height).floor() == f32::from(cell.1)
        })
    }

    /// The local selection, if any.
    pub fn selection(&self) -> Option<Selection> {
        self.selection
    }

    /// Replace the local selection (`None` clears it), redrawing when it changed.
    pub fn set_selection(&mut self, selection: Option<Selection>, cx: &mut Context<Self>) {
        if self.selection != selection {
            self.selection = selection;
            cx.notify();
        }
    }

    /// Select all the reachable history and screen text. A live alternate screen offers only its own rows.
    pub fn select_all(&mut self, cx: &mut Context<Self>) {
        let first = if self.model.hides_primary_history() {
            self.model.screen_base()
        } else {
            self.oldest_line()
        };
        let last = self.model.screen_base() + (self.rows.len() as u64).saturating_sub(1);
        let selection = Selection::new(
            Position {
                line: first,
                col: 0,
            },
            Position {
                line: last,
                col: self.cols,
            },
            SelectionMode::Linear,
        );
        self.set_selection(Some(selection), cx);
    }

    /// The selected text, by the grid model's copy rules; `None` for no selection or an empty one, which must not
    /// replace what another program put on the clipboard.
    pub fn selected_text(&self) -> Option<String> {
        let selection = self.selection.filter(|selection| !selection.is_empty())?;
        let text = self
            .model
            .selection_text(selection.start, selection.end, selection.mode);
        (!text.is_empty()).then_some(text)
    }

    /// The arrow keys that move the program's cursor from where it is to screen cell (`x`, `y`) on `platform`, in
    /// order (an Alt-click; the input mapping's port of xterm.js's MoveToCell). Empty when the cursor is already there
    /// or the screen has no cursor yet.
    pub fn cursor_moves_to(&self, x: u16, y: u16, platform: Platform) -> Vec<GridInput> {
        let mut moves = move_to_cell(&self.model, x, y, platform);
        let mut keys = Vec::with_capacity(moves.len());
        while let Some(key) = moves.peek() {
            keys.push(key);
            moves.advance();
        }
        keys
    }

    /// The word around `position` (double click), as the grid model finds it.
    pub fn word_range(&self, position: Position) -> Option<Selection> {
        self.model.word_range(position)
    }

    /// The soft-wrapped line around `position` (triple click), as the grid model finds it.
    pub fn line_range(&self, position: Position) -> Option<Selection> {
        self.model.line_range(position)
    }

    /// The selected columns of each view row, for the element to draw: one range per row the selection touches, by
    /// the row's line. Exclude the unused wrap cell at the earlier row's own width, even after a resize.
    fn selected_rows(&self) -> Vec<(usize, Range<u16>)> {
        let Some(selection) = self.selection.filter(|selection| !selection.is_empty()) else {
            return Vec::new();
        };
        (0..self.shown.len())
            .filter(|&row| !matches!(self.shown[row], ShownRow::Notice | ShownRow::Blank))
            .filter_map(|row| {
                let line = self.line_at_row(u16::try_from(row).ok()?)?;
                let (width, text) = self.model.line(line)?;
                let width = if text.wide_wrap_padding {
                    text.text_columns(width).min(self.cols)
                } else {
                    self.cols
                };
                let columns = selection.columns(line, width);
                (!columns.is_empty()).then_some((row, columns))
            })
            .collect()
    }

    /// Rebuild the shown rows and resting link after navigation or layout changes, when the old paint is obsolete.
    fn update_shown(&mut self) {
        self.painted_grid.set(None);
        self.update_shown_rows();
        self.refresh_hovered_link();
    }

    /// Rebuild the shown rows. A history line keeps its shaped glyphs while it stays shown and unchanged.
    fn update_shown_rows(&mut self) {
        if self.viewport.is_following() {
            self.shown = self.rows.iter().cloned().map(ShownRow::Line).collect();
            self.history_rows.clear();
            return;
        }
        // Positions, not line numbers: see `Viewport` on why the notice line needs a place of its own.
        let top = self.viewport.top(&self.model);
        let bottom = self.viewport.bottom(&self.model);
        let mut kept = HashMap::new();
        let mut shown = Vec::with_capacity(self.rows.len());
        for position in (0..self.rows.len() as u64).map(|i| top + i) {
            if position >= bottom {
                let row = usize::try_from(position - bottom)
                    .ok()
                    .and_then(|i| self.rows.get(i))
                    .map_or(ShownRow::Blank, |row| ShownRow::Line(row.clone()));
                shown.push(row);
                continue;
            }
            let number = match self.viewport.row_at(&self.model, position) {
                ViewRow::Blank => {
                    shown.push(ShownRow::Blank);
                    continue;
                }
                ViewRow::Notice => {
                    shown.push(ShownRow::Notice);
                    continue;
                }
                ViewRow::Line(number) => number,
            };
            let row = if let Some((_, line)) = self.model.line(number) {
                let cached = self
                    .history_rows
                    .get(&number)
                    .filter(|cached| cached.row == *line)
                    .cloned()
                    .unwrap_or_else(|| cache_row(line.clone()));
                kept.insert(number, cached.clone());
                ShownRow::Line(cached)
            } else {
                ShownRow::Blank
            };
            shown.push(row);
        }
        self.shown = shown;
        self.history_rows = kept;
    }

    /// The view row the cursor's screen row is drawn in, if it is in view.
    fn cursor_row(&self) -> Option<usize> {
        let cursor = self.cursor?;
        let offset = if self.viewport.is_following() {
            0
        } else {
            self.viewport
                .bottom(&self.model)
                .checked_sub(self.viewport.top(&self.model))?
        };
        let row = usize::try_from(offset + u64::from(cursor.y)).ok()?;
        (row < self.shown.len()).then_some(row)
    }

    /// Bring the row cache up to the model. Returns whether a redraw is needed; a row rewritten with equal contents
    /// keeps its shaped glyphs. `Damage::shift` moves the cache before the damaged rows, which name final positions.
    fn update_grid(&mut self, damage: Damage) -> bool {
        let model = &self.model;
        let old_visible = self.visible;
        let old_cursor = self.cursor;
        let colors_changed = style::defaults(self.state) != style::defaults(model.state());
        self.visible = model.is_visible();
        self.cursor = model.cursor();
        self.state = model.state();
        let full = damage.all
            || damage.size
            || self.cols != model.size().0
            || self.rows.len() != model.screen().len();
        self.cols = model.size().0;
        let mut changed =
            full || colors_changed || old_visible != self.visible || old_cursor != self.cursor;
        if full {
            self.rows = model.screen().iter().cloned().map(cache_row).collect();
        } else {
            if damage.shift > 0 {
                self.rows
                    .drain(..usize::from(damage.shift).min(self.rows.len()));
                self.rows
                    .resize_with(model.screen().len(), || cache_row(GridRow::default()));
                changed = true;
            }
            for y in damage.rows {
                let i = usize::from(y);
                if let (Some(old), Some(new)) = (self.rows.get(i), model.screen().get(i))
                    && old.row != *new
                {
                    self.rows[i] = cache_row(new.clone());
                    changed = true;
                }
            }
        }
        if colors_changed {
            self.invalidate_shapes();
        }
        changed
    }

    /// Drop the shaped glyphs of the screen's rows and the shown history's, so the next draw shapes them again. For a
    /// change that the rows' own contents don't show: the default colors, which are part of the shape, or the text
    /// size, at which the glyphs were laid out.
    fn invalidate_shapes(&self) {
        for row in self.rows.iter().chain(self.history_rows.values()) {
            row.shaped.replace(None);
        }
    }
}

/// A fresh cache entry for a row whose glyphs are not shaped yet.
fn cache_row(row: GridRow) -> Rc<CachedRow> {
    Rc::new(CachedRow {
        row,
        shaped: RefCell::new(None),
    })
}

impl Render for TerminalView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        render_count::record("terminal", cx);
        self.element()
    }
}

impl TerminalView {
    /// Snapshot the same rows and state for paint and the accessibility tree.
    fn element(&self) -> TerminalElement {
        TerminalElement {
            rows: self.shown.clone(),
            cursor_row: self.cursor_row(),
            selected: self.selected_rows(),
            underlined: self.underlined_rows(),
            painted_grid: self.painted_grid.clone(),
            cols: self.cols,
            cursor: self.cursor,
            visible: self.visible,
            state: self.state,
            metrics: self.metrics,
            phase: self.phase,
            cell: Size::default(),
            notice: None,
        }
    }
}

/// Geometry of the most recent usable grid paint, in window coordinates.
#[derive(Clone, Copy)]
struct PaintedGrid {
    origin: Point<Pixels>,
    clip: Bounds<Pixels>,
    cell: Size<f32>,
}

/// The single element a terminal draws as: no per-cell layout nodes and no event handlers.
struct TerminalElement {
    rows: Vec<ShownRow>,
    /// The row the cursor is drawn in, `None` when the view is scrolled away from it.
    cursor_row: Option<usize>,
    /// The local selection's columns on each row it covers.
    selected: Vec<(usize, Range<u16>)>,
    /// The hovered link's columns on each row it reaches.
    underlined: Vec<(usize, Range<u16>)>,
    painted_grid: Rc<Cell<Option<PaintedGrid>>>,
    cols: u16,
    cursor: Option<Cursor>,
    visible: bool,
    state: Option<TerminalState>,
    metrics: CellMetrics,
    phase: CursorPhase,
    /// The cell in logical pixels, worked out from `metrics` when the element lays out, where the window's scale
    /// factor is known; paint reads it from here.
    cell: Size<f32>,
    /// The notice line's words, shaped in prepaint when a notice row is shown.
    notice: Option<ShapedLine>,
}

impl TerminalElement {
    /// A notice is painted directly on the grid, so no label element supplies its
    /// accessible text. Expose it only while this tab actually shows that row.
    fn visible_notice(&self) -> bool {
        self.visible && self.rows.iter().any(|row| matches!(row, ShownRow::Notice))
    }

    /// The glyph rows' placement for this frame's cell, inside a grid whose top edge is `top`.
    fn baselines(&self, top: Pixels, window: &Window) -> Baselines {
        let scale = window.scale_factor();
        Baselines {
            top: f32::from(top),
            cell_height: self.cell.height,
            device_row: self.metrics.device_row(scale),
            scale,
        }
    }

    /// Shape one row: printable ASCII as a batch split per cell, everything else whole. Text is drawn at the wire's
    /// widths, never the font's advances, so overflowing fallback ink is clipped rather than moving later cells.
    fn shape(&self, row: &CachedRow, window: &mut Window) -> Vec<PaintRun> {
        row.row
            .runs
            .iter()
            .map(|run| {
                let style = style::resolve(run.style, self.state);
                // Controls print no ink, and a newline cannot reach GPUI's single-line shaper; the run still occupies
                // its cells, and copy and automation keep the received text.
                let text: String = display_text(&run.text)
                    .chars()
                    .filter(|c| !c.is_control())
                    .collect();
                if let Some(block) = blocks::block(&text) {
                    return PaintRun {
                        col: run.col,
                        width: run.width,
                        style,
                        pieces: Vec::new(),
                        plain_flow: false,
                        block: Some(block),
                    };
                }
                let text_len = text.len();
                let text_runs = [TextRun {
                    len: text_len,
                    font: terminal_face(style),
                    color: style.fg.hsla(style.alpha),
                    ..Default::default()
                }];
                let line = window.text_system().shape_line(
                    text.into(),
                    self.metrics.font_size(),
                    &text_runs,
                    None,
                );
                let pieces = if run.is_plain_flow() {
                    let mut cursor = line.cursor();
                    (0..run.width)
                        .map(|col| PaintPiece {
                            col,
                            width: 1,
                            line: cursor.take_until(usize::from(col) + 1),
                        })
                        .collect()
                } else {
                    vec![PaintPiece {
                        col: 0,
                        width: run.width,
                        line,
                    }]
                };
                PaintRun {
                    col: run.col,
                    width: run.width,
                    style,
                    pieces,
                    plain_flow: run.is_plain_flow(),
                    block: None,
                }
            })
            .collect()
    }

    /// The cells the cursor covers: a wide character's whole box, otherwise one cell.
    fn cursor_cell(&self, cursor: Cursor, row: usize) -> (u16, u16) {
        self.line(row)
            .and_then(|row| {
                row.row
                    .runs
                    .iter()
                    .find(|run| run.col <= cursor.x && cursor.x < run.col + run.width)
            })
            .filter(|run| !run.is_plain_flow())
            .map_or((cursor.x, 1), |run| (run.col, run.width))
    }
}

impl TerminalElement {
    /// The program's line in view row `y`, if that row shows one.
    fn line(&self, y: usize) -> Option<&Rc<CachedRow>> {
        match self.rows.get(y) {
            Some(ShownRow::Line(row)) => Some(row),
            _ => None,
        }
    }
}

impl Element for TerminalElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        self.visible_notice()
            .then(|| "terminal-history-notice".into())
    }

    fn a11y_role(&self) -> Option<gpui::Role> {
        self.visible_notice().then_some(gpui::Role::Status)
    }

    fn write_a11y_info(&self, node: &mut gpui::accesskit::Node) {
        if self.visible_notice() {
            node.set_label(notice_text(self.state));
        }
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        self.cell = self.metrics.cell_size(
            self.cols,
            u16::try_from(self.rows.len()).unwrap_or(u16::MAX),
            window.scale_factor(),
        );
        let m = self.cell;
        let style = gpui::Style {
            size: Size {
                width: px(f32::from(self.cols) * m.width).into(),
                height: px(self.rows.len() as f32 * m.height).into(),
            },
            flex_shrink: 0.0,
            ..Default::default()
        };
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        _: &mut App,
    ) {
        if self.visible {
            for row in &self.rows {
                if let ShownRow::Line(row) = row
                    && row.shaped.borrow().is_none()
                {
                    row.shaped.replace(Some(self.shape(row, window)));
                }
            }
            if self.visible_notice() {
                // The terminal's background color: the notice is drawn reversed (`paint_notice`).
                let (_, bg) = style::defaults(self.state);
                let runs = [TextRun {
                    len: notice_text(self.state).len(),
                    font: font(TERMINAL_FONT),
                    color: bg.hsla(1.),
                    ..Default::default()
                }];
                self.notice = Some(window.text_system().shape_line(
                    notice_text(self.state).into(),
                    self.metrics.font_size(),
                    &runs,
                    None,
                ));
            }
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let (_, bg) = style::defaults(self.state);
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            self.painted_grid.set(self.visible.then(|| PaintedGrid {
                origin: bounds.origin,
                clip: window.content_mask().bounds,
                cell: self.cell,
            }));
            window.paint_quad(fill(bounds, bg.hsla(1.)));
            if !self.visible {
                return;
            }
            self.paint_rows(bounds, window, cx);
            self.paint_link_underline(bounds, |quad| window.paint_quad(quad));
            self.paint_selection(bounds, |quad| window.paint_quad(quad));
            self.paint_cursor(bounds, window, cx);
        });
    }
}

impl TerminalElement {
    /// Visit each stretch of equal background in the requested columns exactly once. Prepaint has already
    /// resolved reverse video and the program's defaults. Gaps between runs show the pane background, and
    /// changes to the glyphs alone shouldn't split a selection into separate boxes.
    fn background_spans(
        &self,
        row: usize,
        columns: Range<u16>,
        mut visit: impl FnMut(Range<u16>, TerminalColor),
    ) {
        let Some(line) = self.line(row) else {
            return;
        };
        let shaped = line.shaped.borrow();
        let runs = shaped.as_deref().unwrap_or_default();
        let (_, default) = style::defaults(self.state);
        let mut start = columns.start;
        let mut bg = default;
        let mut change = |at: u16, next| {
            if next != bg {
                if start < at {
                    visit(start..at, bg);
                }
                start = at;
                bg = next;
            }
        };

        // A link can have many separate stretches on one row. Skip straight to the first overlapping run.
        let first = runs.partition_point(|run| run.col + run.width <= columns.start);
        let mut end = columns.start;
        for run in &runs[first..] {
            if run.col >= columns.end {
                break;
            }
            if end < run.col {
                change(end, default);
            }
            change(run.col.max(columns.start), run.style.bg);
            end = run.col + run.width;
        }
        if end < columns.end {
            change(end, default);
        }
        if start < columns.end {
            visit(start..columns.end, bg);
        }
    }

    /// Underline only the stretches the hover resolved. Use the terminal defaults so a link in colored
    /// text on the usual dark background still gets the same white line as a plain link.
    fn paint_link_underline(&self, bounds: Bounds<Pixels>, mut paint: impl FnMut(gpui::PaintQuad)) {
        // A one-pixel line needs more contrast than the threshold for
        // deciding whether the program meant to hide the text itself.
        const UNDERLINE_CONTRAST: f64 = 3.0;
        let (fg, bg) = style::defaults(self.state);
        for (row, columns) in &self.underlined {
            self.background_spans(*row, columns.clone(), |columns, ground| {
                let ink = colors::contrasting_ink(ground.rgb(), fg.rgb(), bg.rgb());
                // A program can change just its background to white and draw dark text.
                // If even the better default disappears, use the selection palette.
                let ink = if colors::contrast(ink, ground.rgb()) < UNDERLINE_CONTRAST {
                    let palette = theme::TERMINAL_GRID;
                    colors::contrasting_ink(ground.rgb(), palette.foreground, palette.background)
                } else {
                    ink
                };
                let origin = bounds.origin
                    + point(
                        px(f32::from(columns.start) * self.cell.width),
                        px((*row as f32 + 1.) * self.cell.height - 1.),
                    );
                let width = f32::from(columns.end - columns.start) * self.cell.width;
                paint(fill(
                    Bounds::new(origin, size(px(width), px(1.))),
                    TerminalColor::from(ink).hsla(1.),
                ));
            });
        }
    }

    /// Paint the local selection over the glyphs. The program can change the background we draw on,
    /// but its OSC 10/11 colors shouldn't tint the selection itself.
    fn paint_selection(&self, bounds: Bounds<Pixels>, mut paint: impl FnMut(gpui::PaintQuad)) {
        let palette = theme::TERMINAL_GRID;
        for (row, columns) in &self.selected {
            self.background_spans(*row, columns.clone(), |columns, ground| {
                let ink =
                    colors::contrasting_ink(ground.rgb(), palette.foreground, palette.background);
                let origin = bounds.origin
                    + point(
                        px(f32::from(columns.start) * self.cell.width),
                        px(*row as f32 * self.cell.height),
                    );
                let width = f32::from(columns.end - columns.start) * self.cell.width;
                paint(fill(
                    Bounds::new(origin, size(px(width), px(self.cell.height))),
                    TerminalColor::from(ink).hsla(SELECTION_ALPHA),
                ));
            });
        }
    }

    /// Paint every row's backgrounds, glyphs and decorations from the shaped cache.
    fn paint_rows(&self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let m = self.cell;
        let baselines = self.baselines(bounds.origin.y, window);
        for (y, shown) in self.rows.iter().enumerate() {
            let row = match shown {
                ShownRow::Line(row) => row,
                ShownRow::Notice => {
                    self.paint_notice(y, bounds, baselines, window, cx);
                    continue;
                }
                ShownRow::Blank => continue,
            };
            let shaped = row.shaped.borrow();
            for run in shaped.as_ref().into_iter().flatten() {
                let origin = bounds.origin
                    + point(px(f32::from(run.col) * m.width), px(y as f32 * m.height));
                let area = Bounds::new(
                    origin,
                    size(px(f32::from(run.width) * m.width), px(m.height)),
                );
                window.paint_quad(fill(area, run.style.bg.hsla(1.)));
                if let Some(block) = run.block.filter(|_| !run.style.hidden) {
                    let ink = run.style.fg.hsla(run.style.alpha * block.opacity);
                    for rect in block.rects(area) {
                        window.paint_quad(fill(rect, ink));
                    }
                }
                if !run.style.hidden {
                    for piece in &run.pieces {
                        let origin = origin + point(px(f32::from(piece.col) * m.width), px(0.));
                        let cell = Bounds::new(
                            origin,
                            size(px(f32::from(piece.width) * m.width), px(m.height)),
                        );
                        // ASCII keeps its run's italic overhang (an italic glyph can lean past its own cell into the
                        // next one); other text is clipped to its own box.
                        let clip = if run.plain_flow { area } else { cell };
                        // The cell stays the clip; only the glyphs move, by less than half a logical pixel, so
                        // stacked rows' box-drawing glyphs meet (`Baselines`).
                        let glyphs = point(
                            origin.x,
                            px(baselines.origin_y(
                                y,
                                f32::from(piece.line.ascent),
                                f32::from(piece.line.descent),
                            )),
                        );
                        window.with_content_mask(Some(ContentMask { bounds: clip }), |window| {
                            if let Err(error) = piece.line.paint(
                                glyphs,
                                px(m.height),
                                TextAlign::Left,
                                None,
                                window,
                                cx,
                            ) {
                                tracing::warn!("terminal glyph paint failed: {error}");
                            }
                        });
                    }
                }
                // Hidden text keeps its background and decorations.
                paint_decoration(area, run.style, window);
            }
        }
    }

    /// Paint the notice line in view row `y`: the terminal's default colors reversed across the row, like the exit
    /// line, so it reads as the app's own line rather than the program's output (the old app's
    /// `.grid-terminal-notice`, with its 4-pixel inset).
    fn paint_notice(
        &self,
        y: usize,
        bounds: Bounds<Pixels>,
        baselines: Baselines,
        window: &mut Window,
        cx: &mut App,
    ) {
        let m = self.cell;
        let (fg, _) = style::defaults(self.state);
        let area = Bounds::new(
            bounds.origin + point(px(0.), px(y as f32 * m.height)),
            size(bounds.size.width, px(m.height)),
        );
        window.paint_quad(fill(area, fg.hsla(1.)));
        let Some(line) = &self.notice else {
            return;
        };
        let origin = point(
            area.left() + px(4.),
            px(baselines.origin_y(y, f32::from(line.ascent), f32::from(line.descent))),
        );
        window.with_content_mask(Some(ContentMask { bounds: area }), |window| {
            if let Err(error) = line.paint(origin, px(m.height), TextAlign::Left, None, window, cx)
            {
                tracing::warn!("terminal notice paint failed: {error}");
            }
        });
    }

    /// The program can set a light background on one cell or the whole pane. Keep the theme's two
    /// cursor colors (R-GC548), swapping them when the dark one stands out better against that cell.
    fn cursor_colors(&self, row: usize, x: u16) -> (TerminalColor, TerminalColor) {
        let mut ground = style::defaults(self.state).1;
        self.background_spans(row, x..x + 1, |_, bg| ground = bg);
        let light = TerminalColor::of(TERMINAL.cursor);
        let dark = TerminalColor::of(TERMINAL.cursor_accent);
        if colors::contrasting_ink(ground.rgb(), light.rgb(), dark.rgb()) == light.rgb() {
            (light, dark)
        } else {
            (dark, light)
        }
    }

    /// Outline the cursor while unfocused, otherwise draw its shape. Only a focused cursor blinks.
    fn paint_cursor(&self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let Some(cursor) = self
            .cursor
            .filter(|c| c.visible && (!self.phase.focused || !c.blink || self.phase.on))
        else {
            return;
        };
        let Some(row) = self.cursor_row else {
            return;
        };
        let m = self.cell;
        let (ink, glyph) = self.cursor_colors(row, cursor.x);
        let cursor_color = ink.hsla(1.);
        let (start, cells) = self.cursor_cell(cursor, row);
        let area = Bounds::new(
            bounds.origin + point(px(f32::from(start) * m.width), px(row as f32 * m.height)),
            size(px(f32::from(cells) * m.width), px(m.height)),
        );
        if !self.phase.focused {
            outline(area, cursor_color, window);
        } else if cursor.shape == CursorShape::Block {
            window.paint_quad(fill(area, cursor_color));
            self.paint_cursor_glyph((row, cursor.x), glyph, area, bounds, window, cx);
        } else {
            let shape = if cursor.shape == CursorShape::Bar {
                Bounds::new(area.origin, size(px(1.), area.size.height))
            } else {
                Bounds::new(
                    point(area.left(), area.bottom() - px(1.)),
                    size(area.size.width, px(1.)),
                )
            };
            window.paint_quad(fill(shape, cursor_color));
        }
    }

    /// Repaint the covered character in the other cursor color. Reuse its shaped layout so the second
    /// copy lands exactly on the first, even for a cursor on the second cell of a wide character.
    fn paint_cursor_glyph(
        &self,
        (y, x): (usize, u16),
        glyph: TerminalColor,
        area: Bounds<Pixels>,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let m = self.cell;
        let Some(row) = self.line(y) else {
            return;
        };
        let shaped = row.shaped.borrow();
        for run in shaped
            .as_ref()
            .into_iter()
            .flatten()
            .filter(|r| !r.style.hidden)
        {
            if let Some(block) = run.block
                && run.col <= x
                && x < run.col + run.width
            {
                let cell = Bounds::new(
                    point(
                        bounds.origin.x + px(f32::from(run.col) * m.width),
                        area.origin.y,
                    ),
                    size(px(f32::from(run.width) * m.width), area.size.height),
                );
                let ink = glyph.hsla(block.opacity);
                for rect in block.rects(cell) {
                    window.paint_quad(fill(rect, ink));
                }
            }
            for piece in &run.pieces {
                let col = run.col + piece.col;
                if col <= x && x < col + piece.width {
                    let origin = point(
                        bounds.origin.x + px(f32::from(col) * m.width),
                        px(self.baselines(bounds.origin.y, window).origin_y(
                            y,
                            f32::from(piece.line.ascent),
                            f32::from(piece.line.descent),
                        )),
                    );
                    window.with_content_mask(Some(ContentMask { bounds: area }), |window| {
                        let decoration = gpui::DecorationRun {
                            len: piece.line.len() as u32,
                            color: glyph.hsla(1.),
                            background_color: None,
                            underline: None,
                            strikethrough: None,
                        };
                        if let Err(error) = gpui::LineLayout::paint(
                            &piece.line,
                            origin,
                            px(m.height),
                            TextAlign::Left,
                            None,
                            &[decoration],
                            window,
                            cx,
                        ) {
                            tracing::warn!("terminal cursor glyph paint failed: {error}");
                        }
                    });
                }
            }
        }
    }
}

/// The terminal face for a resolved style, with ligatures off so every character keeps its own cell.
///
/// Bold and italic select the bundled Bold, Italic and Bold Italic faces ([`crate::assets::terminal_fonts`]). GPUI
/// never fakes either attribute, so a style is drawn slanted or heavy only because its face is: the old app's browser
/// slanted the regular face instead, which is why the italic faces had to be bundled for the GPUI app.
fn terminal_face(style: ResolvedStyle) -> gpui::Font {
    let mut face = font(TERMINAL_FONT);
    if style.bold {
        face = face.bold();
    }
    if style.italic {
        face = face.italic();
    }
    face.features = FontFeatures(Arc::new(vec![
        ("calt".into(), 0),
        ("liga".into(), 0),
        ("dlig".into(), 0),
    ]));
    face
}

/// A one-pixel outline inside the cell, so the cursor in the last column stays inside the viewport.
fn outline(area: Bounds<Pixels>, color: gpui::Hsla, window: &mut Window) {
    for rect in [
        Bounds::new(area.origin, size(area.size.width, px(1.))),
        Bounds::new(
            point(area.left(), area.bottom() - px(1.)),
            size(area.size.width, px(1.)),
        ),
        Bounds::new(area.origin, size(px(1.), area.size.height)),
        Bounds::new(
            point(area.right() - px(1.), area.top()),
            size(px(1.), area.size.height),
        ),
    ] {
        window.paint_quad(fill(rect, color));
    }
}

/// Underline and strikethrough, drawn from the cell's edges rather than font metrics. The underline sits inside the
/// cell so a double or wavy stroke never reaches the next row; strikethrough shares the underline's color and shape,
/// as the old app's single CSS text decoration did.
fn paint_decoration(area: Bounds<Pixels>, style: ResolvedStyle, window: &mut Window) {
    let color = style.underline_color.hsla(style.underline_alpha);
    for (kind, y) in [
        (style.underline, area.bottom() - px(2.)),
        (
            style
                .strike
                .then_some(style.underline.unwrap_or(Underline::Solid)),
            area.top() + area.size.height * 0.55,
        ),
    ] {
        let Some(kind) = kind else {
            continue;
        };
        if matches!(kind, Underline::Solid | Underline::Double) {
            window.paint_quad(fill(
                Bounds::new(point(area.left(), y), size(area.size.width, px(1.))),
                color,
            ));
            if kind == Underline::Double {
                window.paint_quad(fill(
                    Bounds::new(
                        point(area.left(), y - px(2.)),
                        size(area.size.width, px(1.)),
                    ),
                    color,
                ));
            }
        } else {
            let mut path = PathBuilder::stroke(px(1.));
            if kind == Underline::Dotted {
                path = path.dash_array(&[px(1.), px(2.)]);
            }
            if kind == Underline::Dashed {
                path = path.dash_array(&[px(4.), px(3.)]);
            }
            path.move_to(point(area.left(), y));
            if kind == Underline::Wavy {
                let width = f32::from(area.size.width);
                for x in 1..=width.ceil() as u32 {
                    let dx = (x as f32).min(width);
                    path.line_to(point(
                        area.left() + px(dx),
                        y - px((dx * std::f32::consts::PI / 3.).sin()),
                    ));
                }
            } else {
                path.line_to(point(area.right(), y));
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        }
    }
}
