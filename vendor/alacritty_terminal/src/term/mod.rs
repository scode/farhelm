// Modified for Farhelm: adds snapshot accessors to `Term`, caps hyperlink and
// title lengths, reuses the active hyperlink when an identical one is sent
// again, drops a wide character a one-column grid cannot hold, raises the
// pending-wrap flag only while autowrap is on, makes `CSI 1 J` on the second
// line clear the first and `CSI J` with a wrap pending keep the last column,
// stops relative vertical cursor moves at the scroll margins, keeps CHA on the
// cursor's line in origin mode, homes the cursor when origin mode is reset,
// keeps the UTF-8 (1005) and SGR (1006) mouse encodings independent, and
// bounds the storage one terminal's cell extras (combining characters,
// underline colors, hyperlinks) take, and sizes emoji variation sequences
// using Ghostty's rule. Keeps budgeted history immutable. See vendor/README.md in the Farhelm
// repository.

//! Exports the `Term` type which is a high-level API for the Grid.

use std::ops::{Index, IndexMut, Range};
use std::sync::Arc;
use std::{cmp, mem, ptr, slice, str};

use base64::Engine;
use base64::engine::general_purpose::STANDARD as Base64;
use bitflags::bitflags;
use log::{debug, trace};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::event::{Event, EventListener};
use crate::grid::{Dimensions, Grid, GridIterator, Scroll};
use crate::index::{self, Boundary, Column, Direction, Line, Point, Side};
use crate::selection::{Selection, SelectionRange, SelectionType};
use crate::term::cell::{Cell, ExtraStorage, Flags, LineLength};
use crate::term::color::Colors;
use crate::vi_mode::{ViModeCursor, ViMotion};
use crate::vte::ansi::{
    self, Attr, CharsetIndex, Color, CursorShape, CursorStyle, Handler, Hyperlink, KeyboardModes,
    KeyboardModesApplyBehavior, NamedColor, NamedMode, NamedPrivateMode, PrivateMode, Rgb,
    StandardCharset,
};

pub mod cell;
pub mod color;
pub mod search;

/// Minimum number of columns.
///
/// A minimum of 2 is necessary to hold fullwidth unicode characters.
pub const MIN_COLUMNS: usize = 2;

/// Minimum number of visible lines.
pub const MIN_SCREEN_LINES: usize = 1;

/// Max size of the window title stack.
const TITLE_STACK_MAX_DEPTH: usize = 4096;

/// Farhelm patch: the longest hyperlink URI (OSC 8) a cell keeps, in bytes.
///
/// Every cell printed while a hyperlink is active holds it, and a program can
/// start a new one before every character, so the URI's length multiplies into
/// the grid's memory. A longer URI ends the current hyperlink instead, and the
/// text after it prints unlinked. 2083 is the limit VTE and iTerm2 use, as
/// documented in the OSC 8 specification
/// (<https://gist.github.com/egmontkob/eb114294efbcd5adb1944c9f3cb5feda>).
pub const MAX_HYPERLINK_URI_BYTES: usize = 2083;

/// Farhelm patch: the longest explicit hyperlink `id` a cell keeps, in bytes.
///
/// The same reasoning and source as [`MAX_HYPERLINK_URI_BYTES`]: VTE limits the
/// `id` to 250 bytes. A longer `id` ends the current hyperlink.
pub const MAX_HYPERLINK_ID_BYTES: usize = 250;

/// Farhelm patch: the most extra storage one terminal's cells may take, in
/// bytes, as [`ExtraStorage`] counts it: the cell extras that hold combining
/// characters, underline colors and hyperlinks, and the hyperlinks themselves.
///
/// A cell keeps those in a separate allocation, shared by the cells printed
/// with one cursor template but made anew whenever a program varies them from
/// cell to cell: a combining mark on every cell, an underline color changed
/// before every character, or a new hyperlink before every character. Without
/// a bound such output takes about 390 MiB per terminal at 12,000 lines of 200
/// columns, and about 6 GB with the longest hyperlinks. Once the storage is
/// full, a combining character is dropped, an underline color falls back to
/// the default, an OSC 8 ends the active hyperlink, and a removal that would
/// copy a shared extra drops the cell's extra whole, until enough of the
/// terminal's extras are gone (their cells overwritten, cleared or dropped
/// from history). The storage never exceeds this. 64 MiB holds an extra for
/// about 400,000 cells, a sixth of that scrollback, or about 25,000
/// hyperlinks of the longest kind; text with combining marks on a third of
/// its cells fills it only past 6,000 such lines.
pub const MAX_EXTRA_STORAGE_BYTES: usize = 64 * 1024 * 1024;

/// Farhelm patch: what one cell extra costs [`ExtraStorage`]: its shared
/// allocation and the most its combining characters can take
/// (`MAX_ZEROWIDTH_CHARS`), as 64-bit glibc rounds them (about 80 bytes
/// each).
pub const CELL_EXTRA_COST: usize = 160;

/// Farhelm patch: what one hyperlink costs [`ExtraStorage`] beyond its `id`
/// and URI bytes: an estimate of the link's own allocation and the rounding
/// of its `id`'s and URI's. It makes links with short URIs count too.
pub const HYPERLINK_COST: usize = 128;

/// Farhelm patch: the longest window title (OSC 0 and 2) kept, in bytes; a
/// longer title is cut at the last character boundary that fits.
///
/// The parser accepts an OSC of up to `vte::OSC_PAYLOAD_LIMIT` (10 MiB) so that
/// clipboard writes keep working, and the title stack holds up to
/// `TITLE_STACK_MAX_DEPTH` titles, so without this one program could pin about
/// 40 GiB in titles. 4096 bytes leaves room for a shell's title holding a
/// long path.
pub const MAX_TITLE_BYTES: usize = 4096;

/// Default semantic escape characters.
pub const SEMANTIC_ESCAPE_CHARS: &str = ",│`|:\"' ()[]{}<>\t";

/// Max size of the keyboard modes.
const KEYBOARD_MODE_STACK_MAX_DEPTH: usize = TITLE_STACK_MAX_DEPTH;

/// Default tab interval, corresponding to terminfo `it` value.
const INITIAL_TABSTOPS: usize = 8;

bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct TermMode: u32 {
        const NONE                    = 0;
        const SHOW_CURSOR             = 1;
        const APP_CURSOR              = 1 << 1;
        const APP_KEYPAD              = 1 << 2;
        const MOUSE_REPORT_CLICK      = 1 << 3;
        const BRACKETED_PASTE         = 1 << 4;
        const SGR_MOUSE               = 1 << 5;
        const MOUSE_MOTION            = 1 << 6;
        const LINE_WRAP               = 1 << 7;
        const LINE_FEED_NEW_LINE      = 1 << 8;
        const ORIGIN                  = 1 << 9;
        const INSERT                  = 1 << 10;
        const FOCUS_IN_OUT            = 1 << 11;
        const ALT_SCREEN              = 1 << 12;
        const MOUSE_DRAG              = 1 << 13;
        const UTF8_MOUSE              = 1 << 14;
        const ALTERNATE_SCROLL        = 1 << 15;
        const VI                      = 1 << 16;
        const URGENCY_HINTS           = 1 << 17;
        const DISAMBIGUATE_ESC_CODES  = 1 << 18;
        const REPORT_EVENT_TYPES      = 1 << 19;
        const REPORT_ALTERNATE_KEYS   = 1 << 20;
        const REPORT_ALL_KEYS_AS_ESC  = 1 << 21;
        const REPORT_ASSOCIATED_TEXT  = 1 << 22;
        const MOUSE_MODE              = Self::MOUSE_REPORT_CLICK.bits() | Self::MOUSE_MOTION.bits() | Self::MOUSE_DRAG.bits();
        const KITTY_KEYBOARD_PROTOCOL = Self::DISAMBIGUATE_ESC_CODES.bits()
                                      | Self::REPORT_EVENT_TYPES.bits()
                                      | Self::REPORT_ALTERNATE_KEYS.bits()
                                      | Self::REPORT_ALL_KEYS_AS_ESC.bits()
                                      | Self::REPORT_ASSOCIATED_TEXT.bits();
         const ANY                    = u32::MAX;
    }
}

impl From<KeyboardModes> for TermMode {
    fn from(value: KeyboardModes) -> Self {
        let mut mode = Self::empty();

        let disambiguate_esc_codes = value.contains(KeyboardModes::DISAMBIGUATE_ESC_CODES);
        mode.set(TermMode::DISAMBIGUATE_ESC_CODES, disambiguate_esc_codes);

        let report_event_types = value.contains(KeyboardModes::REPORT_EVENT_TYPES);
        mode.set(TermMode::REPORT_EVENT_TYPES, report_event_types);

        let report_alternate_keys = value.contains(KeyboardModes::REPORT_ALTERNATE_KEYS);
        mode.set(TermMode::REPORT_ALTERNATE_KEYS, report_alternate_keys);

        let report_all_keys_as_esc = value.contains(KeyboardModes::REPORT_ALL_KEYS_AS_ESC);
        mode.set(TermMode::REPORT_ALL_KEYS_AS_ESC, report_all_keys_as_esc);

        let report_associated_text = value.contains(KeyboardModes::REPORT_ASSOCIATED_TEXT);
        mode.set(TermMode::REPORT_ASSOCIATED_TEXT, report_associated_text);

        mode
    }
}

impl Default for TermMode {
    fn default() -> TermMode {
        TermMode::SHOW_CURSOR
            | TermMode::LINE_WRAP
            | TermMode::ALTERNATE_SCROLL
            | TermMode::URGENCY_HINTS
    }
}

/// Convert a terminal point to a viewport relative point.
#[inline]
pub fn point_to_viewport(display_offset: usize, point: Point) -> Option<Point<usize>> {
    let viewport_line = point.line.0 + display_offset as i32;
    usize::try_from(viewport_line).ok().map(|line| Point::new(line, point.column))
}

/// Convert a viewport relative point to a terminal point.
#[inline]
pub fn viewport_to_point(display_offset: usize, point: Point<usize>) -> Point {
    let line = Line(point.line as i32) - display_offset;
    Point::new(line, point.column)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LineDamageBounds {
    /// Damaged line number.
    pub line: usize,

    /// Leftmost damaged column.
    pub left: usize,

    /// Rightmost damaged column.
    pub right: usize,
}

impl LineDamageBounds {
    #[inline]
    pub fn new(line: usize, left: usize, right: usize) -> Self {
        Self { line, left, right }
    }

    #[inline]
    pub fn undamaged(line: usize, num_cols: usize) -> Self {
        Self { line, left: num_cols, right: 0 }
    }

    #[inline]
    pub fn reset(&mut self, num_cols: usize) {
        *self = Self::undamaged(self.line, num_cols);
    }

    #[inline]
    pub fn expand(&mut self, left: usize, right: usize) {
        self.left = cmp::min(self.left, left);
        self.right = cmp::max(self.right, right);
    }

    #[inline]
    pub fn is_damaged(&self) -> bool {
        self.left <= self.right
    }
}

/// Terminal damage information collected since the last [`Term::reset_damage`] call.
#[derive(Debug)]
pub enum TermDamage<'a> {
    /// The entire terminal is damaged.
    Full,

    /// Iterator over damaged lines in the terminal.
    Partial(TermDamageIterator<'a>),
}

/// Iterator over the terminal's viewport damaged lines.
#[derive(Clone, Debug)]
pub struct TermDamageIterator<'a> {
    line_damage: slice::Iter<'a, LineDamageBounds>,
    display_offset: usize,
}

impl<'a> TermDamageIterator<'a> {
    pub fn new(line_damage: &'a [LineDamageBounds], display_offset: usize) -> Self {
        let num_lines = line_damage.len();
        // Filter out invisible damage.
        let line_damage = &line_damage[..num_lines.saturating_sub(display_offset)];
        Self { display_offset, line_damage: line_damage.iter() }
    }
}

impl Iterator for TermDamageIterator<'_> {
    type Item = LineDamageBounds;

    fn next(&mut self) -> Option<Self::Item> {
        self.line_damage.find_map(|line| {
            line.is_damaged().then_some(LineDamageBounds::new(
                line.line + self.display_offset,
                line.left,
                line.right,
            ))
        })
    }
}

/// State of the terminal damage.
struct TermDamageState {
    /// Hint whether terminal should be damaged entirely regardless of the actual damage changes.
    full: bool,

    /// Information about damage on terminal lines.
    lines: Vec<LineDamageBounds>,

    /// Old terminal cursor point.
    last_cursor: Point,
}

impl TermDamageState {
    fn new(num_cols: usize, num_lines: usize) -> Self {
        let lines =
            (0..num_lines).map(|line| LineDamageBounds::undamaged(line, num_cols)).collect();

        Self { full: true, lines, last_cursor: Default::default() }
    }

    #[inline]
    fn resize(&mut self, num_cols: usize, num_lines: usize) {
        // Reset point, so old cursor won't end up outside of the viewport.
        self.last_cursor = Default::default();
        self.full = true;

        self.lines.clear();
        self.lines.reserve(num_lines);
        for line in 0..num_lines {
            self.lines.push(LineDamageBounds::undamaged(line, num_cols));
        }
    }

    /// Damage point inside of the viewport.
    #[inline]
    fn damage_point(&mut self, point: Point<usize>) {
        self.damage_line(point.line, point.column.0, point.column.0);
    }

    /// Expand `line`'s damage to span at least `left` to `right` column.
    #[inline]
    fn damage_line(&mut self, line: usize, left: usize, right: usize) {
        self.lines[line].expand(left, right);
    }

    /// Reset information about terminal damage.
    fn reset(&mut self, num_cols: usize) {
        self.full = false;
        self.lines.iter_mut().for_each(|line| line.reset(num_cols));
    }
}

pub struct Term<T> {
    /// Terminal focus controlling the cursor shape.
    pub is_focused: bool,

    /// Cursor for keyboard selection.
    pub vi_mode_cursor: ViModeCursor,

    pub selection: Option<Selection>,

    /// Currently active grid.
    ///
    /// Tracks the screen buffer currently in use. While the alternate screen buffer is active,
    /// this will be the alternate grid. Otherwise it is the primary screen buffer.
    grid: Grid<Cell>,

    /// Currently inactive grid.
    ///
    /// Opposite of the active grid. While the alternate screen buffer is active, this will be the
    /// primary grid. Otherwise it is the alternate screen buffer.
    inactive_grid: Grid<Cell>,

    /// Index into `charsets`, pointing to what ASCII is currently being mapped to.
    active_charset: CharsetIndex,

    /// Tabstops.
    tabs: TabStops,

    /// Mode flags.
    mode: TermMode,

    /// Scroll region.
    ///
    /// Range going from top to bottom of the terminal, indexed from the top of the viewport.
    scroll_region: Range<Line>,

    /// Modified terminal colors.
    colors: Colors,

    /// Current style of the cursor.
    cursor_style: Option<CursorStyle>,

    /// Proxy for sending events to the event loop.
    event_proxy: T,

    /// Current title of the window.
    title: Option<String>,

    /// Stack of saved window titles. When a title is popped from this stack, the `title` for the
    /// term is set.
    title_stack: Vec<Option<String>>,

    /// The stack for the keyboard modes.
    keyboard_mode_stack: Vec<KeyboardModes>,

    /// Currently inactive keyboard mode stack.
    inactive_keyboard_mode_stack: Vec<KeyboardModes>,

    /// Information about damaged cells.
    damage: TermDamageState,

    /// Config directly for the terminal.
    config: Config,

    /// Farhelm patch: what this terminal's cell extras and hyperlinks take;
    /// see `MAX_EXTRA_STORAGE_BYTES`.
    extra_storage: ExtraStorage,

    /// Farhelm patch: live selector sizing, disabled only while painting a
    /// frozen snapshot stream whose stored layout already determines widths.
    emoji_width: bool,
}

/// Configuration options for the [`Term`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// The maximum amount of scrolling history.
    pub scrolling_history: usize,

    /// Default cursor style to reset the cursor to.
    pub default_cursor_style: CursorStyle,

    /// Cursor style for Vi mode.
    pub vi_mode_cursor_style: Option<CursorStyle>,

    /// The characters which terminate semantic selection.
    ///
    /// The default value is [`SEMANTIC_ESCAPE_CHARS`].
    pub semantic_escape_chars: String,

    /// Whether to enable kitty keyboard protocol.
    pub kitty_keyboard: bool,

    /// OSC52 support mode.
    pub osc52: Osc52,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            scrolling_history: 10000,
            semantic_escape_chars: SEMANTIC_ESCAPE_CHARS.to_owned(),
            default_cursor_style: Default::default(),
            vi_mode_cursor_style: Default::default(),
            kitty_keyboard: Default::default(),
            osc52: Default::default(),
        }
    }
}

/// OSC 52 behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "lowercase"))]
pub enum Osc52 {
    /// The handling of the escape sequence is disabled.
    Disabled,
    /// Only copy sequence is accepted.
    ///
    /// This option is the default as a compromise between entirely
    /// disabling it (the most secure) and allowing `paste` (the less secure).
    #[default]
    OnlyCopy,
    /// Only paste sequence is accepted.
    OnlyPaste,
    /// Both are accepted.
    CopyPaste,
}

impl<T> Term<T> {
    #[inline]
    pub fn scroll_display(&mut self, scroll: Scroll)
    where
        T: EventListener,
    {
        let old_display_offset = self.grid.display_offset();
        self.grid.scroll_display(scroll);
        self.event_proxy.send_event(Event::MouseCursorDirty);

        // Clamp vi mode cursor to the viewport.
        let viewport_start = -(self.grid.display_offset() as i32);
        let viewport_end = viewport_start + self.bottommost_line().0;
        let vi_cursor_line = &mut self.vi_mode_cursor.point.line.0;
        *vi_cursor_line = cmp::min(viewport_end, cmp::max(viewport_start, *vi_cursor_line));
        self.vi_mode_recompute_selection();

        // Damage everything if display offset changed.
        if old_display_offset != self.grid().display_offset() {
            self.mark_fully_damaged();
        }
    }

    pub fn new<D: Dimensions>(config: Config, dimensions: &D, event_proxy: T) -> Term<T> {
        let num_cols = dimensions.columns();
        let num_lines = dimensions.screen_lines();

        let history_size = config.scrolling_history;
        let grid = Grid::new(num_lines, num_cols, history_size);
        let inactive_grid = Grid::new(num_lines, num_cols, 0);

        let tabs = TabStops::new(grid.columns());

        let scroll_region = Line(0)..Line(grid.screen_lines() as i32);

        // Initialize terminal damage, covering the entire terminal upon launch.
        let damage = TermDamageState::new(num_cols, num_lines);

        Term {
            inactive_grid,
            scroll_region,
            event_proxy,
            damage,
            config,
            grid,
            tabs,
            inactive_keyboard_mode_stack: Default::default(),
            keyboard_mode_stack: Default::default(),
            active_charset: Default::default(),
            vi_mode_cursor: Default::default(),
            cursor_style: Default::default(),
            colors: color::Colors::default(),
            title_stack: Default::default(),
            is_focused: Default::default(),
            selection: Default::default(),
            title: Default::default(),
            mode: Default::default(),
            extra_storage: Default::default(),
            emoji_width: true,
        }
    }

    /// Collect the information about the changes in the lines, which
    /// could be used to minimize the amount of drawing operations.
    ///
    /// The user controlled elements, like `Vi` mode cursor and `Selection` are
    /// **not** part of the collected damage state. Those could easily be
    /// tracked by comparing their old and new value between adjacent
    /// frames.
    ///
    /// After reading damage [`reset_damage`] should be called.
    ///
    /// [`reset_damage`]: Self::reset_damage
    #[must_use]
    pub fn damage(&mut self) -> TermDamage<'_> {
        // Ensure the entire terminal is damaged after entering insert mode.
        // Leaving is handled in the ansi handler.
        if self.mode.contains(TermMode::INSERT) {
            self.mark_fully_damaged();
        }

        let previous_cursor = mem::replace(&mut self.damage.last_cursor, self.grid.cursor.point);

        if self.damage.full {
            return TermDamage::Full;
        }

        // Add information about old cursor position and new one if they are not the same, so we
        // cover everything that was produced by `Term::input`.
        if self.damage.last_cursor != previous_cursor {
            // Cursor coordinates are always inside viewport even if you have `display_offset`.
            let point = Point::new(previous_cursor.line.0 as usize, previous_cursor.column);
            self.damage.damage_point(point);
        }

        // Always damage current cursor.
        self.damage_cursor();

        // NOTE: damage which changes all the content when the display offset is non-zero (e.g.
        // scrolling) is handled via full damage.
        let display_offset = self.grid().display_offset();
        TermDamage::Partial(TermDamageIterator::new(&self.damage.lines, display_offset))
    }

    /// Resets the terminal damage information.
    pub fn reset_damage(&mut self) {
        self.damage.reset(self.columns());
    }

    #[inline]
    fn mark_fully_damaged(&mut self) {
        self.damage.full = true;
    }

    /// Set new options for the [`Term`].
    pub fn set_options(&mut self, options: Config)
    where
        T: EventListener,
    {
        let old_config = mem::replace(&mut self.config, options);

        let title_event = match &self.title {
            Some(title) => Event::Title(title.clone()),
            None => Event::ResetTitle,
        };

        self.event_proxy.send_event(title_event);

        if self.mode.contains(TermMode::ALT_SCREEN) {
            self.inactive_grid.update_history(self.config.scrolling_history);
        } else {
            self.grid.update_history(self.config.scrolling_history);
        }

        if self.config.kitty_keyboard != old_config.kitty_keyboard {
            self.keyboard_mode_stack = Vec::new();
            self.inactive_keyboard_mode_stack = Vec::new();
            self.mode.remove(TermMode::KITTY_KEYBOARD_PROTOCOL);
        }

        // Damage everything on config updates.
        self.mark_fully_damaged();
    }

    /// Convert the active selection to a String.
    pub fn selection_to_string(&self) -> Option<String> {
        let selection_range = self.selection.as_ref().and_then(|s| s.to_range(self))?;
        let SelectionRange { start, end, .. } = selection_range;

        let mut res = String::new();

        match self.selection.as_ref() {
            Some(Selection { ty: SelectionType::Block, .. }) => {
                for line in (start.line.0..end.line.0).map(Line::from) {
                    res += self
                        .line_to_string(line, start.column..end.column, start.column.0 != 0)
                        .trim_end();
                    res += "\n";
                }

                res += self.line_to_string(end.line, start.column..end.column, true).trim_end();
            },
            Some(Selection { ty: SelectionType::Lines, .. }) => {
                res = self.bounds_to_string(start, end) + "\n";
            },
            _ => {
                res = self.bounds_to_string(start, end);
            },
        }

        Some(res)
    }

    /// Convert range between two points to a String.
    pub fn bounds_to_string(&self, start: Point, end: Point) -> String {
        let mut res = String::new();

        for line in (start.line.0..=end.line.0).map(Line::from) {
            let start_col = if line == start.line { start.column } else { Column(0) };
            let end_col = if line == end.line { end.column } else { self.last_column() };

            res += &self.line_to_string(line, start_col..end_col, line == end.line);
        }

        res.strip_suffix('\n').map(str::to_owned).unwrap_or(res)
    }

    /// Convert a single line in the grid to a String.
    fn line_to_string(
        &self,
        line: Line,
        mut cols: Range<Column>,
        include_wrapped_wide: bool,
    ) -> String {
        let mut text = String::new();

        let grid_line = &self.grid[line];
        let line_length = cmp::min(grid_line.line_length(), cols.end + 1);

        // Include wide char when trailing spacer is selected.
        if grid_line[cols.start].flags.contains(Flags::WIDE_CHAR_SPACER) {
            cols.start -= 1;
        }

        let mut tab_mode = false;
        for column in (cols.start.0..line_length.0).map(Column::from) {
            let cell = &grid_line[column];

            // Skip over cells until next tab-stop once a tab was found.
            if tab_mode {
                if self.tabs[column] || cell.c != ' ' {
                    tab_mode = false;
                } else {
                    continue;
                }
            }

            if cell.c == '\t' {
                tab_mode = true;
            }

            if !cell.flags.intersects(Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER) {
                // Push cells primary character.
                text.push(cell.c);

                // Push zero-width characters.
                for c in cell.zerowidth().into_iter().flatten() {
                    text.push(*c);
                }
            }
        }

        if cols.end >= self.columns() - 1
            && (line_length.0 == 0
                || !self.grid[line][line_length - 1].flags.contains(Flags::WRAPLINE))
        {
            text.push('\n');
        }

        // If wide char is not part of the selection, but leading spacer is, include it.
        if line_length == self.columns()
            && line_length.0 >= 2
            && grid_line[line_length - 1].flags.contains(Flags::LEADING_WIDE_CHAR_SPACER)
            && include_wrapped_wide
        {
            text.push(self.grid[line - 1i32][Column(0)].c);
        }

        text
    }

    /// Terminal content required for rendering.
    #[inline]
    pub fn renderable_content(&self) -> RenderableContent<'_>
    where
        T: EventListener,
    {
        RenderableContent::new(self)
    }

    /// Access to the raw grid data structure.
    pub fn grid(&self) -> &Grid<Cell> {
        &self.grid
    }

    /// Mutable access to the raw grid data structure.
    pub fn grid_mut(&mut self) -> &mut Grid<Cell> {
        &mut self.grid
    }

    /// Resize terminal to new dimensions.
    pub fn resize<S: Dimensions>(&mut self, size: S) {
        let old_cols = self.columns();
        let old_lines = self.screen_lines();

        let num_cols = size.columns();
        let num_lines = size.screen_lines();

        if old_cols == num_cols && old_lines == num_lines {
            debug!("Term::resize dimensions unchanged");
            return;
        }

        debug!("New num_cols is {num_cols} and num_lines is {num_lines}");

        // Move vi mode cursor with the content.
        let history_size = self.history_size();
        let mut delta = num_lines as i32 - old_lines as i32;
        let min_delta = cmp::min(0, num_lines as i32 - self.grid.cursor.point.line.0 - 1);
        delta = cmp::min(cmp::max(delta, min_delta), history_size as i32);
        self.vi_mode_cursor.point.line += delta;

        let is_alt = self.mode.contains(TermMode::ALT_SCREEN);
        self.grid.resize(!is_alt, num_lines, num_cols);
        self.inactive_grid.resize(is_alt, num_lines, num_cols);

        // Invalidate selection and tabs only when necessary.
        if old_cols != num_cols {
            self.selection = None;

            // Recreate tabs list.
            self.tabs.resize(num_cols);
        } else if let Some(selection) = self.selection.take() {
            let max_lines = cmp::max(num_lines, old_lines) as i32;
            let range = Line(0)..Line(max_lines);
            self.selection = selection.rotate(self, &range, -delta);
        }

        // Clamp vi cursor to viewport.
        let vi_point = self.vi_mode_cursor.point;
        let viewport_top = Line(-(self.grid.display_offset() as i32));
        let viewport_bottom = viewport_top + self.bottommost_line();
        self.vi_mode_cursor.point.line =
            cmp::max(cmp::min(vi_point.line, viewport_bottom), viewport_top);
        self.vi_mode_cursor.point.column = cmp::min(vi_point.column, self.last_column());

        // Reset scrolling region.
        self.scroll_region = Line(0)..Line(self.screen_lines() as i32);

        // Resize damage information.
        self.damage.resize(num_cols, num_lines);
    }

    /// Active terminal modes.
    #[inline]
    pub fn mode(&self) -> &TermMode {
        &self.mode
    }

    /// Swap primary and alternate screen buffer.
    pub fn swap_alt(&mut self) {
        if !self.mode.contains(TermMode::ALT_SCREEN) {
            // Set alt screen cursor to the current primary screen cursor.
            self.inactive_grid.cursor = self.grid.cursor.clone();

            // Drop information about the primary screens saved cursor.
            self.grid.saved_cursor = self.grid.cursor.clone();

            // Reset alternate screen contents.
            self.inactive_grid.reset_region(..);
        }

        mem::swap(&mut self.keyboard_mode_stack, &mut self.inactive_keyboard_mode_stack);
        let keyboard_mode =
            self.keyboard_mode_stack.last().copied().unwrap_or(KeyboardModes::NO_MODE).into();
        self.set_keyboard_mode(keyboard_mode, KeyboardModesApplyBehavior::Replace);

        mem::swap(&mut self.grid, &mut self.inactive_grid);
        self.mode ^= TermMode::ALT_SCREEN;
        self.selection = None;
        self.mark_fully_damaged();
    }

    /// Scroll screen down.
    ///
    /// Text moves down; clear at bottom
    /// Expects origin to be in scroll range.
    #[inline]
    fn scroll_down_relative(&mut self, origin: Line, mut lines: usize) {
        trace!("Scrolling down relative: origin={origin}, lines={lines}");

        lines = cmp::min(lines, (self.scroll_region.end - self.scroll_region.start).0 as usize);
        lines = cmp::min(lines, (self.scroll_region.end - origin).0 as usize);

        let region = origin..self.scroll_region.end;

        // Scroll selection.
        self.selection =
            self.selection.take().and_then(|s| s.rotate(self, &region, -(lines as i32)));

        // Scroll vi mode cursor.
        let line = &mut self.vi_mode_cursor.point.line;
        if region.start <= *line && region.end > *line {
            *line = cmp::min(*line + lines, region.end - 1);
        }

        // Scroll between origin and bottom
        self.grid.scroll_down(&region, lines);
        self.mark_fully_damaged();
    }

    /// Scroll screen up
    ///
    /// Text moves up; clear at top
    /// Expects origin to be in scroll range.
    #[inline]
    fn scroll_up_relative(&mut self, origin: Line, mut lines: usize) {
        trace!("Scrolling up relative: origin={origin}, lines={lines}");

        lines = cmp::min(lines, (self.scroll_region.end - self.scroll_region.start).0 as usize);

        let region = origin..self.scroll_region.end;

        // Scroll selection.
        self.selection = self.selection.take().and_then(|s| s.rotate(self, &region, lines as i32));

        self.grid.scroll_up(&region, lines);

        // Scroll vi mode cursor.
        let viewport_top = Line(-(self.grid.display_offset() as i32));
        let top = if region.start == 0 { viewport_top } else { region.start };
        let line = &mut self.vi_mode_cursor.point.line;
        if (top <= *line) && region.end > *line {
            *line = cmp::max(*line - lines, top);
        }
        self.mark_fully_damaged();
    }

    fn deccolm(&mut self)
    where
        T: EventListener,
    {
        // Setting 132 column font makes no sense, but run the other side effects.
        // Clear scrolling region.
        self.set_scrolling_region(1, None);

        // Clear grid.
        self.grid.reset_region(..);
        self.mark_fully_damaged();
    }

    #[inline]
    pub fn exit(&mut self)
    where
        T: EventListener,
    {
        self.event_proxy.send_event(Event::Exit);
    }

    /// Toggle the vi mode.
    #[inline]
    pub fn toggle_vi_mode(&mut self)
    where
        T: EventListener,
    {
        self.mode ^= TermMode::VI;

        if self.mode.contains(TermMode::VI) {
            let display_offset = self.grid.display_offset() as i32;
            if self.grid.cursor.point.line > self.bottommost_line() - display_offset {
                // Move cursor to top-left if terminal cursor is not visible.
                let point = Point::new(Line(-display_offset), Column(0));
                self.vi_mode_cursor = ViModeCursor::new(point);
            } else {
                // Reset vi mode cursor position to match primary cursor.
                self.vi_mode_cursor = ViModeCursor::new(self.grid.cursor.point);
            }
        }

        // Update UI about cursor blinking state changes.
        self.event_proxy.send_event(Event::CursorBlinkingChange);
    }

    /// Move vi mode cursor.
    #[inline]
    pub fn vi_motion(&mut self, motion: ViMotion)
    where
        T: EventListener,
    {
        // Require vi mode to be active.
        if !self.mode.contains(TermMode::VI) {
            return;
        }

        // Move cursor.
        self.vi_mode_cursor = self.vi_mode_cursor.motion(self, motion);
        self.vi_mode_recompute_selection();
    }

    /// Move vi cursor to a point in the grid.
    #[inline]
    pub fn vi_goto_point(&mut self, point: Point)
    where
        T: EventListener,
    {
        // Move viewport to make point visible.
        self.scroll_to_point(point);

        // Move vi cursor to the point.
        self.vi_mode_cursor.point = point;

        self.vi_mode_recompute_selection();
    }

    /// Update the active selection to match the vi mode cursor position.
    #[inline]
    fn vi_mode_recompute_selection(&mut self) {
        // Require vi mode to be active.
        if !self.mode.contains(TermMode::VI) {
            return;
        }

        // Update only if non-empty selection is present.
        if let Some(selection) = self.selection.as_mut().filter(|s| !s.is_empty()) {
            selection.update(self.vi_mode_cursor.point, Side::Left);
            selection.include_all();
        }
    }

    /// Scroll display to point if it is outside of viewport.
    pub fn scroll_to_point(&mut self, point: Point)
    where
        T: EventListener,
    {
        let display_offset = self.grid.display_offset() as i32;
        let screen_lines = self.grid.screen_lines() as i32;

        if point.line < -display_offset {
            let lines = point.line + display_offset;
            self.scroll_display(Scroll::Delta(-lines.0));
        } else if point.line >= (screen_lines - display_offset) {
            let lines = point.line + display_offset - screen_lines + 1i32;
            self.scroll_display(Scroll::Delta(-lines.0));
        }
    }

    /// Jump to the end of a wide cell.
    pub fn expand_wide(&self, mut point: Point, direction: Direction) -> Point {
        let flags = self.grid[point.line][point.column].flags;

        match direction {
            Direction::Right if flags.contains(Flags::LEADING_WIDE_CHAR_SPACER) => {
                point.column = Column(1);
                point.line += 1;
            },
            Direction::Right if flags.contains(Flags::WIDE_CHAR) => {
                point.column = cmp::min(point.column + 1, self.last_column());
            },
            Direction::Left if flags.intersects(Flags::WIDE_CHAR | Flags::WIDE_CHAR_SPACER) => {
                if flags.contains(Flags::WIDE_CHAR_SPACER) {
                    point.column -= 1;
                }

                let prev = point.sub(self, Boundary::Grid, 1);
                if self.grid[prev].flags.contains(Flags::LEADING_WIDE_CHAR_SPACER) {
                    point = prev;
                }
            },
            _ => (),
        }

        point
    }

    #[inline]
    pub fn semantic_escape_chars(&self) -> &str {
        &self.config.semantic_escape_chars
    }

    #[cfg(test)]
    pub(crate) fn set_semantic_escape_chars(&mut self, semantic_escape_chars: &str) {
        self.config.semantic_escape_chars = semantic_escape_chars.into();
    }

    /// Active terminal cursor style.
    ///
    /// While vi mode is active, this will automatically return the vi mode cursor style.
    #[inline]
    pub fn cursor_style(&self) -> CursorStyle {
        let cursor_style = self.cursor_style.unwrap_or(self.config.default_cursor_style);

        if self.mode.contains(TermMode::VI) {
            self.config.vi_mode_cursor_style.unwrap_or(cursor_style)
        } else {
            cursor_style
        }
    }

    pub fn colors(&self) -> &Colors {
        &self.colors
    }

    // Farhelm patch: snapshot support. Access to the state an embedder needs to
    // rebuild an equivalent `Term` from escape sequences. All are read-only
    // except `inactive_grid_mut`, which a restore uses to write what its escape
    // sequences cannot produce on the screen that is not showing; none changes
    // behavior.

    /// The grid that is not showing: the primary screen (with its scrollback)
    /// while the alternate screen is active, otherwise the alternate screen.
    pub fn inactive_grid(&self) -> &Grid<Cell> {
        &self.inactive_grid
    }

    /// Mutable access to the inactive grid.
    ///
    /// Rebuilding a `Term` from escape sequences cannot produce every state of
    /// the screen that is not showing. While the alternate screen is active,
    /// entering it overwrote the primary screen's saved cursor, and a
    /// restoring stream cannot paint every cell and cursor state there (a
    /// pending wrap away from the last column, say). A restore writes such
    /// cells, the cursor and the saved cursor through this. An embedder can
    /// also use it to switch screens without losing the primary screen's
    /// saved cursor, which `swap_alt` overwrites.
    pub fn inactive_grid_mut(&mut self) -> &mut Grid<Cell> {
        &mut self.inactive_grid
    }

    /// The scrolling region (DECSTBM), as lines from the top of the screen.
    pub fn scroll_region(&self) -> &Range<Line> {
        &self.scroll_region
    }

    /// Tab stops, one entry per column.
    pub fn tab_stops(&self) -> &[bool] {
        &self.tabs.tabs
    }

    /// The character set slot (G0 or G1, chosen by SI/SO) that printing uses.
    pub fn active_charset(&self) -> CharsetIndex {
        self.active_charset
    }

    /// The window title, if the program set one.
    pub fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }

    /// Titles saved by `CSI 22 t`, oldest first.
    pub fn title_stack(&self) -> &[Option<String>] {
        &self.title_stack
    }

    /// Kitty keyboard mode stacks for the active and the inactive screen.
    ///
    /// Both stay empty unless `Config::kitty_keyboard` is on.
    pub fn keyboard_mode_stacks(&self) -> (&[KeyboardModes], &[KeyboardModes]) {
        (&self.keyboard_mode_stack, &self.inactive_keyboard_mode_stack)
    }

    /// Farhelm patch: this terminal's extra storage (see
    /// `MAX_EXTRA_STORAGE_BYTES`). An embedder that writes cells with extras
    /// itself, as a restore does, gives them their extras through its setters
    /// (or shares an extra another cell of this terminal already has), so
    /// that they count and stay within the limit.
    pub fn extra_storage(&self) -> &ExtraStorage {
        &self.extra_storage
    }

    /// Farhelm patch: choose live selector handling or frozen snapshot input.
    ///
    /// New terminals size eligible FE0E/FE0F sequences as Ghostty does. A
    /// snapshot reader disables this while replaying old painting instructions:
    /// selectors only attach, formatting inputs retain legacy scalar handling,
    /// V/T use ordinary scalar widths, and every print updates REP. It enables
    /// the switch again before continuing program output. Changing this switch
    /// does not reinterpret cells already on screen. The parser must consult
    /// `input_updates_rep` for the coupled REP policy to take effect.
    pub fn set_emoji_width(&mut self, enabled: bool) {
        self.emoji_width = enabled;
    }

    /// Farhelm patch: whether this input replaces the parser's REP character.
    ///
    /// Selectors, combining marks and attached V/T keep the existing REP
    /// character. An unattached printable V/T becomes the REP character,
    /// just like other scalar input. This is queried before input changes
    /// the grid; legacy painting retains the parser's old bookkeeping.
    pub fn input_updates_rep(&self, c: char) -> bool {
        !self.emoji_width
            || (c.width() != Some(0)
                && !emoji_ignored_format(c)
                && self.emoji_jamo_attachment_point(c).is_none())
    }

    /// Farhelm patch: locate the cell a selector or V/T continuation examines.
    ///
    /// Ghostty rejects column-zero attachment even with a pending wrap. At
    /// the right edge with wrapping off, Farhelm's approved approximation
    /// treats a printed plain space as empty because snapshots cannot tell
    /// those two histories apart.
    fn emoji_attachment_point(&self) -> Option<Point> {
        let cursor = self.grid.cursor.point;
        if cursor.column == 0 {
            return None;
        }

        let wrapping = self.mode.contains(TermMode::LINE_WRAP);
        let current = &self.grid[cursor];
        let use_current = if wrapping {
            self.grid.cursor.input_needs_wrap
        } else {
            // Farhelm cannot distinguish an empty cell from a printed space.
            // The approved bounded rule treats either plain space as empty.
            cursor.column == self.last_column() && current.c != ' '
        };
        let mut point = cursor;
        if !use_current {
            point.column -= 1;
        }
        if self.grid[point].flags.contains(Flags::WIDE_CHAR_SPACER) {
            point.column.0 = point.column.saturating_sub(1);
        }
        Some(point)
    }

    /// Farhelm patch: apply a selector to the previous stored codepoint.
    ///
    /// The grid, including its retained suffix, is the entire input history
    /// needed here. A selector rejected by eligibility or storage never becomes
    /// an invisible predecessor that a snapshot would have to remember.
    fn input_emoji_selector(&mut self, selector: char)
    where
        T: EventListener,
    {
        let Some(mut point) = self.emoji_attachment_point() else {
            return;
        };
        let wrapping = self.mode.contains(TermMode::LINE_WRAP);

        let cell = &self.grid[point];
        let preceding = cell.zerowidth().and_then(|marks| marks.last()).copied().unwrap_or(cell.c);
        if !emoji_variation_base(preceding) {
            return;
        }

        let wide = cell.flags.contains(Flags::WIDE_CHAR);
        if selector == '\u{fe0f}' && !wide {
            if point.column == self.last_column() && !wrapping {
                return;
            }

            self.damage_cursor();
            self.grid.cursor.point = point;
            if point.column == self.last_column() {
                // A relocated base gets the current pen, as Ghostty's writeCell
                // does. Preserve only its suffix through the bounded setters.
                let base = self.grid[point].c;
                let marks = self.grid[point].zerowidth().unwrap_or_default().to_vec();
                self.grid.cursor.template.flags.insert(Flags::LEADING_WIDE_CHAR_SPACER);
                self.write_at_cursor(' ');
                self.grid.cursor.template.flags.remove(Flags::LEADING_WIDE_CHAR_SPACER);
                self.wrapline();
                point = self.grid.cursor.point;
                self.grid.cursor.template.flags.insert(Flags::WIDE_CHAR);
                self.write_at_cursor(base);
                self.grid.cursor.template.flags.remove(Flags::WIDE_CHAR);
                for mark in marks {
                    self.extra_storage.push_zerowidth(&mut self.grid[point], mark);
                }
            } else {
                // Do not reprint the base: that would replace its pen and run
                // insert-mode shifting, neither of which selector sizing does.
                self.grid[point].flags.insert(Flags::WIDE_CHAR);
            }

            self.grid.cursor.point.column += 1;
            self.grid.cursor.template.flags.insert(Flags::WIDE_CHAR_SPACER);
            self.write_at_cursor(' ');
            self.grid.cursor.template.flags.remove(Flags::WIDE_CHAR_SPACER);
            if self.grid.cursor.point.column < self.last_column() {
                self.grid.cursor.point.column += 1;
                self.grid.cursor.input_needs_wrap = false;
            } else {
                // Ghostty leaves a wrap pending after selector widening even
                // with autowrap off (Terminal.zig:2080-2085). Turning it on
                // before the next print must wrap instead of erasing the pair.
                // Ordinary input keeps its existing autowrap-off policy.
                self.grid.cursor.input_needs_wrap = true;
            }
            self.damage.damage_line(point.line.0 as usize, point.column.0, self.last_column().0);
            self.damage_cursor();
        } else if selector == '\u{fe0e}' && wide {
            self.damage_cursor();
            self.grid[point].flags.remove(Flags::WIDE_CHAR);
            if point.column < self.last_column() {
                self.grid[point.line][point.column + 1].flags.remove(Flags::WIDE_CHAR_SPACER);
            }
            self.grid.cursor.point =
                Point::new(point.line, cmp::min(point.column + 1, self.last_column()));
            self.grid.cursor.input_needs_wrap = false;
            self.damage.damage_line(point.line.0 as usize, point.column.0, self.last_column().0);
            self.damage_cursor();
        }

        // Layout follows the selector even when the extra-storage cap drops
        // the mark. A later selector inspects whatever suffix was retained.
        self.extra_storage.push_zerowidth(&mut self.grid[point], selector);
        self.damage.damage_line(point.line.0 as usize, point.column.0, point.column.0);
    }

    /// Farhelm patch: share the V/T attachment decision with pre-input REP.
    /// Unattached input takes the ordinary scalar path; an accepted suffix
    /// never resizes its cell or moves the cursor.
    fn emoji_jamo_attachment_point(&self, incoming: char) -> Option<Point> {
        use EmojiJamoProperty::*;
        let incoming = emoji_jamo_property(incoming);
        if !matches!(incoming, V | T) {
            return None;
        }
        let point = self.emoji_attachment_point()?;
        let cell = &self.grid[point];
        let preceding = cell.zerowidth().and_then(|marks| marks.last()).copied().unwrap_or(cell.c);
        let attaches = match incoming {
            V => matches!(emoji_jamo_property(preceding), L | Lv | V | Prepend),
            T => matches!(emoji_jamo_property(preceding), Lv | V | Lvt | T | Prepend),
            _ => false,
        };
        attaches.then_some(point)
    }

    /// Insert a linebreak at the current cursor position.
    #[inline]
    fn wrapline(&mut self)
    where
        T: EventListener,
    {
        if !self.mode.contains(TermMode::LINE_WRAP) {
            return;
        }

        trace!("Wrapping input");

        self.grid.cursor_cell().flags.insert(Flags::WRAPLINE);

        if self.grid.cursor.point.line + 1 >= self.scroll_region.end {
            self.linefeed();
        } else {
            self.damage_cursor();
            self.grid.cursor.point.line += 1;
        }

        self.grid.cursor.point.column = Column(0);
        self.grid.cursor.input_needs_wrap = false;
        self.damage_cursor();
    }

    /// Write `c` to the cell at the cursor position.
    #[inline(always)]
    fn write_at_cursor(&mut self, c: char) {
        let c = self.grid.cursor.charsets[self.active_charset].map(c);
        let fg = self.grid.cursor.template.fg;
        let bg = self.grid.cursor.template.bg;
        let flags = self.grid.cursor.template.flags;
        let extra = self.grid.cursor.template.extra.clone();

        let mut cursor_cell = self.grid.cursor_cell();

        // Clear all related cells when overwriting a fullwidth cell.
        if cursor_cell.flags.intersects(Flags::WIDE_CHAR | Flags::WIDE_CHAR_SPACER) {
            // Remove wide char and spacer.
            let wide = cursor_cell.flags.contains(Flags::WIDE_CHAR);
            let point = self.grid.cursor.point;
            if wide && point.column < self.last_column() {
                self.grid[point.line][point.column + 1].flags.remove(Flags::WIDE_CHAR_SPACER);
            } else if point.column > 0 {
                // Farhelm patch: through the extra storage
                // (`MAX_EXTRA_STORAGE_BYTES`).
                self.extra_storage.clear_wide(&mut self.grid[point.line][point.column - 1]);
            }

            // Remove leading spacers.
            if point.column <= 1 && self.grid.can_edit_above(point.line) {
                let column = self.last_column();
                self.grid[point.line - 1i32][column].flags.remove(Flags::LEADING_WIDE_CHAR_SPACER);
            }

            cursor_cell = self.grid.cursor_cell();
        }

        cursor_cell.c = c;
        cursor_cell.fg = fg;
        cursor_cell.bg = bg;
        cursor_cell.flags = flags;
        cursor_cell.extra = extra;
    }

    /// Farhelm patch: move the cursor `delta` lines down (up when negative)
    /// and to `column`, as CUU, CUD, CNL and CPL do (and CHA, with no lines
    /// to move). Callers clamp `delta` to the screen's height, so the sum
    /// with the cursor's line cannot overflow.
    ///
    /// The move stops at the scroll region's margin in the direction of travel
    /// when the cursor starts inside the region (or beyond the far margin,
    /// for a cursor above the top or below the bottom), and at the screen's
    /// edge otherwise, as xterm (`CursorUp`, `CursorDown`) and tmux
    /// (`screen_write_cursorup`, `screen_write_cursordown`) do. Upstream
    /// went through `goto`, which ignores the margins outside origin mode and
    /// in origin mode offsets the already absolute line a second time.
    fn vertical_move(&mut self, delta: i32, column: Column) {
        let cursor = self.grid.cursor.point.line;
        let (top, bottom) = (self.scroll_region.start, self.scroll_region.end - 1);
        let line = if delta < 0 {
            let limit = if cursor >= top { top } else { Line(0) };
            cmp::max(cursor + delta, limit)
        } else {
            let limit = if cursor <= bottom { bottom } else { self.bottommost_line() };
            cmp::min(cursor + delta, limit)
        };

        self.damage_cursor();
        self.grid.cursor.point.line = line;
        self.grid.cursor.point.column = cmp::min(column, self.last_column());
        self.damage_cursor();
        self.grid.cursor.input_needs_wrap = false;
    }

    #[inline]
    fn damage_cursor(&mut self) {
        // The normal cursor coordinates are always in viewport.
        let point =
            Point::new(self.grid.cursor.point.line.0 as usize, self.grid.cursor.point.column);
        self.damage.damage_point(point);
    }

    #[inline]
    fn set_keyboard_mode(&mut self, mode: TermMode, apply: KeyboardModesApplyBehavior) {
        let active_mode = self.mode & TermMode::KITTY_KEYBOARD_PROTOCOL;
        self.mode &= !TermMode::KITTY_KEYBOARD_PROTOCOL;
        let new_mode = match apply {
            KeyboardModesApplyBehavior::Replace => mode,
            KeyboardModesApplyBehavior::Union => active_mode.union(mode),
            KeyboardModesApplyBehavior::Difference => active_mode.difference(mode),
        };
        trace!("Setting keyboard mode to {new_mode:?}");
        self.mode |= new_mode;
    }
}

impl<T> Dimensions for Term<T> {
    #[inline]
    fn columns(&self) -> usize {
        self.grid.columns()
    }

    #[inline]
    fn screen_lines(&self) -> usize {
        self.grid.screen_lines()
    }

    #[inline]
    fn total_lines(&self) -> usize {
        self.grid.total_lines()
    }
}

/// Farhelm patch: Unicode variation-sequence eligibility, rather than the
/// broader Emoji or Emoji_Presentation properties.
///
/// unicode-width recognizes the standard pairs except for these eight wide
/// bases when followed by FE0E. They are variation bases in Unicode 18.0's
/// emoji-variation-sequences.txt (also unchanged in Unicode 16.0 and 17.0),
/// including four ideographs which unicode-width deliberately keeps wide.
/// Ghostty c7f68a7's emoji_vs_base property accepts all eight.
fn emoji_variation_base(base: char) -> bool {
    if matches!(
        base,
        '\u{3030}'
            | '\u{303d}'
            | '\u{3297}'
            | '\u{3299}'
            | '\u{1f202}'
            | '\u{1f21a}'
            | '\u{1f22f}'
            | '\u{1f237}'
    ) {
        return true;
    }

    let selector = match base.width() {
        Some(1) => '\u{fe0f}',
        Some(2) => '\u{fe0e}',
        _ => return false,
    };
    let mut bytes = [0; 7];
    let len = base.encode_utf8(&mut bytes).len();
    selector.encode_utf8(&mut bytes[len..]);
    let sequence = str::from_utf8(&bytes[..len + selector.len_utf8()]).unwrap();
    sequence.width() == if selector == '\u{fe0f}' { 2 } else { 1 }
}

/// Farhelm patch: formatting input Ghostty discards rather than attaching.
///
/// These Unicode 18.0 Control/default-ignorable ranges and two Other fillers
/// have zero width under Ghostty c7f68a7's uucode_config.zig:80-118. Keeping
/// them as marks would incorrectly block a following eligible selector.
/// This is a bounded formatting class, not general grapheme segmentation;
/// combining marks, joiners, tags and other selectors remain predecessors.
fn emoji_ignored_format(c: char) -> bool {
    matches!(c,
        '\u{061c}' | '\u{180e}' | '\u{200b}' | '\u{200e}'..='\u{200f}'
        | '\u{2028}'..='\u{2029}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}'
        | '\u{3164}' | '\u{feff}' | '\u{ffa0}' | '\u{fff0}'..='\u{fff8}'
        | '\u{1bca0}'..='\u{1bca3}' | '\u{1d173}'..='\u{1d17a}'
        | '\u{e0000}'..='\u{e001f}' | '\u{e0080}'..='\u{e00ff}' | '\u{e01f0}'..='\u{e0fff}'
    )
}

/// Farhelm patch: the predecessor facts needed for incoming V/T attachment.
/// This deliberately does not classify general grapheme breaks or change the
/// ordinary scalar widths of L, syllables or Prepend inputs.
enum EmojiJamoProperty {
    L,
    V,
    T,
    Lv,
    Lvt,
    Prepend,
    Other,
}

/// Farhelm patch: Unicode 18.0 properties for the stateless GB6-GB8 and GB9b
/// decisions on incoming V/T, as used by Ghostty c7f68a7's pinned uucode.
/// Kirat Rai V inputs belong here even when unicode-width gives them width 1.
fn emoji_jamo_property(c: char) -> EmojiJamoProperty {
    use EmojiJamoProperty::*;
    match c {
        '\u{1100}'..='\u{115f}' | '\u{a960}'..='\u{a97c}' => L,
        '\u{1160}'..='\u{11a7}' | '\u{d7b0}'..='\u{d7c6}'
        | '\u{16d63}' | '\u{16d67}'..='\u{16d6a}' => V,
        '\u{11a8}'..='\u{11ff}' | '\u{d7cb}'..='\u{d7fb}' => T,
        '\u{ac00}'..='\u{d7a3}' => {
            if (c as u32 - 0xac00) % 28 == 0 { Lv } else { Lvt }
        },
        '\u{0600}'..='\u{0605}' | '\u{06dd}' | '\u{070f}'
        | '\u{0890}'..='\u{0891}' | '\u{08e2}' | '\u{0d4e}'
        | '\u{110bd}' | '\u{110cd}' | '\u{111c2}'..='\u{111c3}'
        | '\u{113d1}' | '\u{1193f}' | '\u{11941}'
        | '\u{11a84}'..='\u{11a89}' | '\u{11d46}' | '\u{11f02}' => Prepend,
        _ => Other,
    }
}

impl<T: EventListener> Handler for Term<T> {
    // Farhelm patch: standalone upstream-vte tests leave this feature off;
    // embedders using the paired parser can preserve the printable REP base.
    #[cfg(feature = "farhelm-rep-policy")]
    fn input_updates_rep(&self, c: char) -> bool {
        Term::input_updates_rep(self, c)
    }

    /// Display one codepoint, including any change to an existing cell's width.
    ///
    /// Farhelm patch: FE0E/FE0F use the last retained codepoint for eligibility
    /// and update layout before bounded suffix storage. Incoming V/T use their
    /// pairwise attachment rules before scalar-width dispatch. Legacy replay
    /// disables these rules so saved cell widths remain authoritative.
    #[inline(never)]
    fn input(&mut self, c: char) {
        // Farhelm patch: selectors need the previous cell's retained suffix
        // and can resize it; ordinary zero-width attachment cannot do that.
        if self.emoji_width && matches!(c, '\u{fe0e}' | '\u{fe0f}') {
            self.input_emoji_selector(c);
            return;
        }
        // Farhelm patch: discard these before consulting unicode-width,
        // which can give a filler a nonzero standalone width. Legacy replay
        // keeps the original bytes' cells and REP state unchanged.
        if self.emoji_width && emoji_ignored_format(c) {
            return;
        }
        // Farhelm patch: incoming V/T have contextual zero-width behavior,
        // including Kirat V inputs the scalar-width library calls printable.
        // Without a legal predecessor, preserve ordinary scalar printing.
        if self.emoji_width {
            if let Some(point) = self.emoji_jamo_attachment_point(c) {
                self.extra_storage.push_zerowidth(&mut self.grid[point], c);
                self.damage.damage_line(point.line.0 as usize, point.column.0, point.column.0);
                return;
            }
        }

        // Number of cells the char will occupy.
        let width = match c.width() {
            Some(width) => width,
            None => return,
        };

        // Handle zero-width characters.
        if width == 0 {
            // Get previous column.
            let mut column = self.grid.cursor.point.column;
            if !self.grid.cursor.input_needs_wrap {
                column.0 = column.saturating_sub(1);
            }

            // Put zerowidth characters over first fullwidth character cell.
            let line = self.grid.cursor.point.line;
            if self.grid[line][column].flags.contains(Flags::WIDE_CHAR_SPACER) {
                column.0 = column.saturating_sub(1);
            }

            // Farhelm patch: through the extra storage, which drops the
            // character when it is full (`MAX_EXTRA_STORAGE_BYTES`).
            self.extra_storage.push_zerowidth(&mut self.grid[line][column], c);
            return;
        }

        // Farhelm patch: a wide character needs two cells, and a grid one
        // column wide has only one even after wrapping. Upstream would write
        // the spacer cell past the end of the row and panic. Drop the
        // character instead; the cursor does not move.
        if width > 1 && self.columns() < 2 {
            return;
        }

        // Move cursor to next line.
        if self.grid.cursor.input_needs_wrap {
            self.wrapline();
        }

        // If in insert mode, first shift cells to the right.
        let columns = self.columns();
        if self.mode.contains(TermMode::INSERT) && self.grid.cursor.point.column + width < columns {
            let line = self.grid.cursor.point.line;
            let col = self.grid.cursor.point.column;
            let row = &mut self.grid[line][..];

            for col in (col.0..(columns - width)).rev() {
                row.swap(col + width, col);
            }
        }

        if width == 1 {
            self.write_at_cursor(c);
        } else {
            if self.grid.cursor.point.column + 1 >= columns {
                if self.mode.contains(TermMode::LINE_WRAP) {
                    // Insert placeholder before wide char if glyph does not fit in this row.
                    self.grid.cursor.template.flags.insert(Flags::LEADING_WIDE_CHAR_SPACER);
                    self.write_at_cursor(' ');
                    self.grid.cursor.template.flags.remove(Flags::LEADING_WIDE_CHAR_SPACER);
                    self.wrapline();
                } else {
                    // Farhelm patch: with autowrap off the character is
                    // dropped and the cursor stays; returning is what keeps
                    // its spacer from going past the row. Upstream also
                    // raised the wrap flag here, but nothing wraps with
                    // autowrap off; a flag already raised while autowrap was
                    // on stays raised.
                    return;
                }
            }

            // Write full width glyph to current cursor cell.
            self.grid.cursor.template.flags.insert(Flags::WIDE_CHAR);
            self.write_at_cursor(c);
            self.grid.cursor.template.flags.remove(Flags::WIDE_CHAR);

            // Write spacer to cell following the wide glyph.
            self.grid.cursor.point.column += 1;
            self.grid.cursor.template.flags.insert(Flags::WIDE_CHAR_SPACER);
            self.write_at_cursor(' ');
            self.grid.cursor.template.flags.remove(Flags::WIDE_CHAR_SPACER);
        }

        // Farhelm patch: the flag means the next character wraps first, which
        // happens only while autowrap is on. With it off the cursor stays on
        // the last column, as in tmux, so erasing to the right and cursor
        // reports see it there. Upstream raised the flag either way.
        if self.grid.cursor.point.column + 1 < columns {
            self.grid.cursor.point.column += 1;
        } else if self.mode.contains(TermMode::LINE_WRAP) {
            self.grid.cursor.input_needs_wrap = true;
        }
    }

    #[inline]
    fn decaln(&mut self) {
        trace!("Decalnning");

        for line in (0..self.screen_lines()).map(Line::from) {
            for column in 0..self.columns() {
                let cell = &mut self.grid[line][Column(column)];
                *cell = Cell::default();
                cell.c = 'E';
            }
        }

        self.mark_fully_damaged();
    }

    #[inline]
    fn goto(&mut self, line: i32, col: usize) {
        let line = Line(line);
        let col = Column(col);

        trace!("Going to: line={line}, col={col}");
        let (y_offset, max_y) = if self.mode.contains(TermMode::ORIGIN) {
            (self.scroll_region.start, self.scroll_region.end - 1)
        } else {
            (Line(0), self.bottommost_line())
        };

        self.damage_cursor();
        self.grid.cursor.point.line = cmp::max(cmp::min(line + y_offset, max_y), Line(0));
        self.grid.cursor.point.column = cmp::min(col, self.last_column());
        self.damage_cursor();
        self.grid.cursor.input_needs_wrap = false;
    }

    #[inline]
    fn goto_line(&mut self, line: i32) {
        trace!("Going to line: {line}");
        self.goto(line, self.grid.cursor.point.column.0)
    }

    #[inline]
    fn goto_col(&mut self, col: usize) {
        trace!("Going to column: {col}");
        // Farhelm patch: see `vertical_move`; `goto` would add origin mode's
        // offset to the cursor's already absolute line.
        self.vertical_move(0, Column(col));
    }

    #[inline]
    fn insert_blank(&mut self, count: usize) {
        let cursor = &self.grid.cursor;
        let bg = cursor.template.bg;

        // Ensure inserting within terminal bounds
        let count = cmp::min(count, self.columns() - cursor.point.column.0);

        let source = cursor.point.column;
        let destination = cursor.point.column.0 + count;
        let num_cells = self.columns() - destination;

        let line = cursor.point.line;
        self.damage.damage_line(line.0 as usize, 0, self.columns() - 1);

        let row = &mut self.grid[line][..];

        for offset in (0..num_cells).rev() {
            row.swap(destination + offset, source.0 + offset);
        }

        // Cells were just moved out toward the end of the line;
        // fill in between source and dest with blanks.
        for cell in &mut row[source.0..destination] {
            *cell = bg.into();
        }
    }

    #[inline]
    fn move_up(&mut self, lines: usize) {
        trace!("Moving up: {lines}");

        // Farhelm patch: see `vertical_move`.
        let column = self.grid.cursor.point.column;
        self.vertical_move(-(lines.min(self.screen_lines()) as i32), column);
    }

    #[inline]
    fn move_down(&mut self, lines: usize) {
        trace!("Moving down: {lines}");

        // Farhelm patch: see `vertical_move`.
        let column = self.grid.cursor.point.column;
        self.vertical_move(lines.min(self.screen_lines()) as i32, column);
    }

    #[inline]
    fn move_forward(&mut self, cols: usize) {
        trace!("Moving forward: {cols}");
        let last_column = cmp::min(self.grid.cursor.point.column + cols, self.last_column());

        let cursor_line = self.grid.cursor.point.line.0 as usize;
        self.damage.damage_line(cursor_line, self.grid.cursor.point.column.0, last_column.0);

        self.grid.cursor.point.column = last_column;
        self.grid.cursor.input_needs_wrap = false;
    }

    #[inline]
    fn move_backward(&mut self, cols: usize) {
        trace!("Moving backward: {cols}");
        let column = self.grid.cursor.point.column.saturating_sub(cols);

        let cursor_line = self.grid.cursor.point.line.0 as usize;
        self.damage.damage_line(cursor_line, column, self.grid.cursor.point.column.0);

        self.grid.cursor.point.column = Column(column);
        self.grid.cursor.input_needs_wrap = false;
    }

    #[inline]
    fn identify_terminal(&mut self, intermediate: Option<char>) {
        match intermediate {
            None => {
                trace!("Reporting primary device attributes");
                let text = String::from("\x1b[?6c");
                self.event_proxy.send_event(Event::PtyWrite(text));
            },
            Some('>') => {
                trace!("Reporting secondary device attributes");
                let version = version_number(env!("CARGO_PKG_VERSION"));
                let text = format!("\x1b[>0;{version};1c");
                self.event_proxy.send_event(Event::PtyWrite(text));
            },
            _ => debug!("Unsupported device attributes intermediate"),
        }
    }

    #[inline]
    fn report_keyboard_mode(&mut self) {
        if !self.config.kitty_keyboard {
            return;
        }

        trace!("Reporting active keyboard mode");
        let current_mode =
            self.keyboard_mode_stack.last().unwrap_or(&KeyboardModes::NO_MODE).bits();
        let text = format!("\x1b[?{current_mode}u");
        self.event_proxy.send_event(Event::PtyWrite(text));
    }

    #[inline]
    fn push_keyboard_mode(&mut self, mode: KeyboardModes) {
        if !self.config.kitty_keyboard {
            return;
        }

        trace!("Pushing `{mode:?}` keyboard mode into the stack");

        if self.keyboard_mode_stack.len() >= KEYBOARD_MODE_STACK_MAX_DEPTH {
            let removed = self.title_stack.remove(0);
            trace!(
                "Removing '{removed:?}' from bottom of keyboard mode stack that exceeds its \
                 maximum depth"
            );
        }

        self.keyboard_mode_stack.push(mode);
        self.set_keyboard_mode(mode.into(), KeyboardModesApplyBehavior::Replace);
    }

    #[inline]
    fn pop_keyboard_modes(&mut self, to_pop: u16) {
        if !self.config.kitty_keyboard {
            return;
        }

        trace!("Attempting to pop {to_pop} keyboard modes from the stack");
        let new_len = self.keyboard_mode_stack.len().saturating_sub(to_pop as usize);
        self.keyboard_mode_stack.truncate(new_len);

        // Reload active mode.
        let mode = self.keyboard_mode_stack.last().copied().unwrap_or(KeyboardModes::NO_MODE);
        self.set_keyboard_mode(mode.into(), KeyboardModesApplyBehavior::Replace);
    }

    #[inline]
    fn set_keyboard_mode(&mut self, mode: KeyboardModes, apply: KeyboardModesApplyBehavior) {
        if !self.config.kitty_keyboard {
            return;
        }

        self.set_keyboard_mode(mode.into(), apply);
    }

    #[inline]
    fn device_status(&mut self, arg: usize) {
        trace!("Reporting device status: {arg}");
        match arg {
            5 => {
                let text = String::from("\x1b[0n");
                self.event_proxy.send_event(Event::PtyWrite(text));
            },
            6 => {
                let pos = self.grid.cursor.point;
                let text = format!("\x1b[{};{}R", pos.line + 1, pos.column + 1);
                self.event_proxy.send_event(Event::PtyWrite(text));
            },
            _ => debug!("unknown device status query: {arg}"),
        };
    }

    #[inline]
    fn move_down_and_cr(&mut self, lines: usize) {
        trace!("Moving down and cr: {lines}");

        // Farhelm patch: see `vertical_move`.
        self.vertical_move(lines.min(self.screen_lines()) as i32, Column(0));
    }

    #[inline]
    fn move_up_and_cr(&mut self, lines: usize) {
        trace!("Moving up and cr: {lines}");

        // Farhelm patch: see `vertical_move`.
        self.vertical_move(-(lines.min(self.screen_lines()) as i32), Column(0));
    }

    /// Insert tab at cursor position.
    #[inline]
    fn put_tab(&mut self, mut count: u16) {
        // A tab after the last column is the same as a linebreak.
        if self.grid.cursor.input_needs_wrap {
            self.wrapline();
            return;
        }

        while self.grid.cursor.point.column < self.columns() && count != 0 {
            count -= 1;

            let c = self.grid.cursor.charsets[self.active_charset].map('\t');
            let cell = self.grid.cursor_cell();
            if cell.c == ' ' {
                cell.c = c;
            }

            loop {
                if (self.grid.cursor.point.column + 1) == self.columns() {
                    break;
                }

                self.grid.cursor.point.column += 1;

                if self.tabs[self.grid.cursor.point.column] {
                    break;
                }
            }
        }
    }

    /// Backspace.
    #[inline]
    fn backspace(&mut self) {
        trace!("Backspace");

        if self.grid.cursor.point.column > Column(0) {
            let line = self.grid.cursor.point.line.0 as usize;
            let column = self.grid.cursor.point.column.0;
            self.grid.cursor.point.column -= 1;
            self.grid.cursor.input_needs_wrap = false;
            self.damage.damage_line(line, column - 1, column);
        }
    }

    /// Carriage return.
    #[inline]
    fn carriage_return(&mut self) {
        trace!("Carriage return");
        let new_col = 0;
        let line = self.grid.cursor.point.line.0 as usize;
        self.damage.damage_line(line, new_col, self.grid.cursor.point.column.0);
        self.grid.cursor.point.column = Column(new_col);
        self.grid.cursor.input_needs_wrap = false;
    }

    /// Linefeed.
    #[inline]
    fn linefeed(&mut self) {
        trace!("Linefeed");
        let next = self.grid.cursor.point.line + 1;
        if next == self.scroll_region.end {
            self.scroll_up(1);
        } else if next < self.screen_lines() {
            self.damage_cursor();
            self.grid.cursor.point.line += 1;
            self.damage_cursor();
        }
    }

    /// Set current position as a tabstop.
    #[inline]
    fn bell(&mut self) {
        trace!("Bell");
        self.event_proxy.send_event(Event::Bell);
    }

    #[inline]
    fn substitute(&mut self) {
        trace!("[unimplemented] Substitute");
    }

    /// Run LF/NL.
    ///
    /// LF/NL mode has some interesting history. According to ECMA-48 4th
    /// edition, in LINE FEED mode,
    ///
    /// > The execution of the formatter functions LINE FEED (LF), FORM FEED
    /// > (FF), LINE TABULATION (VT) cause only movement of the active position in
    /// > the direction of the line progression.
    ///
    /// In NEW LINE mode,
    ///
    /// > The execution of the formatter functions LINE FEED (LF), FORM FEED
    /// > (FF), LINE TABULATION (VT) cause movement to the line home position on
    /// > the following line, the following form, etc. In the case of LF this is
    /// > referred to as the New Line (NL) option.
    ///
    /// Additionally, ECMA-48 4th edition says that this option is deprecated.
    /// ECMA-48 5th edition only mentions this option (without explanation)
    /// saying that it's been removed.
    ///
    /// As an emulator, we need to support it since applications may still rely
    /// on it.
    #[inline]
    fn newline(&mut self) {
        self.linefeed();

        if self.mode.contains(TermMode::LINE_FEED_NEW_LINE) {
            self.carriage_return();
        }
    }

    #[inline]
    fn set_horizontal_tabstop(&mut self) {
        trace!("Setting horizontal tabstop");
        self.tabs[self.grid.cursor.point.column] = true;
    }

    #[inline]
    fn scroll_up(&mut self, lines: usize) {
        let origin = self.scroll_region.start;
        self.scroll_up_relative(origin, lines);
    }

    #[inline]
    fn scroll_down(&mut self, lines: usize) {
        let origin = self.scroll_region.start;
        self.scroll_down_relative(origin, lines);
    }

    #[inline]
    fn insert_blank_lines(&mut self, lines: usize) {
        trace!("Inserting blank {lines} lines");

        let origin = self.grid.cursor.point.line;
        if self.scroll_region.contains(&origin) {
            self.scroll_down_relative(origin, lines);
        }
    }

    #[inline]
    fn delete_lines(&mut self, lines: usize) {
        let origin = self.grid.cursor.point.line;
        let lines = cmp::min(self.screen_lines() - origin.0 as usize, lines);

        trace!("Deleting {lines} lines");

        if lines > 0 && self.scroll_region.contains(&origin) {
            self.scroll_up_relative(origin, lines);
        }
    }

    #[inline]
    fn erase_chars(&mut self, count: usize) {
        let cursor = &self.grid.cursor;

        trace!("Erasing chars: count={}, col={}", count, cursor.point.column);

        let start = cursor.point.column;
        let end = cmp::min(start + count, Column(self.columns()));

        // Cleared cells have current background color set.
        let bg = self.grid.cursor.template.bg;
        let line = cursor.point.line;
        self.damage.damage_line(line.0 as usize, start.0, end.0);
        let row = &mut self.grid[line];
        for cell in &mut row[start..end] {
            *cell = bg.into();
        }
    }

    #[inline]
    fn delete_chars(&mut self, count: usize) {
        let columns = self.columns();
        let cursor = &self.grid.cursor;
        let bg = cursor.template.bg;

        // Ensure deleting within terminal bounds.
        //
        // Farhelm patch: upstream caps the count at the row's width, so one
        // that passes the right edge also blanks cells before the cursor.
        let count = cmp::min(count, columns - cursor.point.column.0);

        let start = cursor.point.column.0;
        let end = cmp::min(start + count, columns - 1);
        let num_cells = columns - end;

        let line = cursor.point.line;
        self.damage.damage_line(line.0 as usize, 0, self.columns() - 1);
        let row = &mut self.grid[line][..];

        for offset in 0..num_cells {
            row.swap(start + offset, end + offset);
        }

        // Clear last `count` cells in the row. If deleting 1 char, need to delete
        // 1 cell.
        let end = columns - count;
        for cell in &mut row[end..] {
            *cell = bg.into();
        }
    }

    #[inline]
    fn move_backward_tabs(&mut self, count: u16) {
        trace!("Moving backward {count} tabs");

        let old_col = self.grid.cursor.point.column.0;
        for _ in 0..count {
            let mut col = self.grid.cursor.point.column;

            if col == 0 {
                break;
            }

            for i in (0..(col.0)).rev() {
                if self.tabs[index::Column(i)] {
                    col = index::Column(i);
                    break;
                }
            }
            self.grid.cursor.point.column = col;
        }

        let line = self.grid.cursor.point.line.0 as usize;
        self.damage.damage_line(line, self.grid.cursor.point.column.0, old_col);
    }

    #[inline]
    fn move_forward_tabs(&mut self, count: u16) {
        trace!("Moving forward {count} tabs");

        let num_cols = self.columns();
        let old_col = self.grid.cursor.point.column.0;
        for _ in 0..count {
            let mut col = self.grid.cursor.point.column;

            if col == num_cols - 1 {
                break;
            }

            for i in col.0 + 1..num_cols {
                col = index::Column(i);
                if self.tabs[col] {
                    break;
                }
            }

            self.grid.cursor.point.column = col;
        }

        let line = self.grid.cursor.point.line.0 as usize;
        self.damage.damage_line(line, old_col, self.grid.cursor.point.column.0);
    }

    #[inline]
    fn save_cursor_position(&mut self) {
        trace!("Saving cursor position");

        self.grid.saved_cursor = self.grid.cursor.clone();
    }

    #[inline]
    fn restore_cursor_position(&mut self) {
        trace!("Restoring cursor position");

        self.damage_cursor();
        self.grid.cursor = self.grid.saved_cursor.clone();
        self.damage_cursor();
    }

    #[inline]
    fn clear_line(&mut self, mode: ansi::LineClearMode) {
        trace!("Clearing line: {mode:?}");

        let cursor = &self.grid.cursor;
        let bg = cursor.template.bg;
        let point = cursor.point;

        let (left, right) = match mode {
            ansi::LineClearMode::Right if cursor.input_needs_wrap => return,
            ansi::LineClearMode::Right => (point.column, Column(self.columns())),
            ansi::LineClearMode::Left => (Column(0), point.column + 1),
            ansi::LineClearMode::All => (Column(0), Column(self.columns())),
        };

        self.damage.damage_line(point.line.0 as usize, left.0, right.0 - 1);

        let row = &mut self.grid[point.line];
        for cell in &mut row[left..right] {
            *cell = bg.into();
        }

        let range = self.grid.cursor.point.line..=self.grid.cursor.point.line;
        self.selection = self.selection.take().filter(|s| !s.intersects_range(range));
    }

    /// Set the indexed color value.
    #[inline]
    fn set_color(&mut self, index: usize, color: Rgb) {
        trace!("Setting color[{index}] = {color:?}");

        // Damage terminal if the color changed and it's not the cursor.
        if index != NamedColor::Cursor as usize && self.colors[index] != Some(color) {
            self.mark_fully_damaged();
        }

        self.colors[index] = Some(color);
    }

    /// Respond to a color query escape sequence.
    #[inline]
    fn dynamic_color_sequence(&mut self, prefix: String, index: usize, terminator: &str) {
        trace!("Requested write of escape sequence for color code {prefix}: color[{index}]");

        let terminator = terminator.to_owned();
        self.event_proxy.send_event(Event::ColorRequest(
            index,
            Arc::new(move |color| {
                format!(
                    "\x1b]{};rgb:{1:02x}{1:02x}/{2:02x}{2:02x}/{3:02x}{3:02x}{4}",
                    prefix, color.r, color.g, color.b, terminator
                )
            }),
        ));
    }

    /// Reset the indexed color to original value.
    #[inline]
    fn reset_color(&mut self, index: usize) {
        trace!("Resetting color[{index}]");

        // Damage terminal if the color changed and it's not the cursor.
        if index != NamedColor::Cursor as usize && self.colors[index].is_some() {
            self.mark_fully_damaged();
        }

        self.colors[index] = None;
    }

    /// Store data into clipboard.
    #[inline]
    fn clipboard_store(&mut self, clipboard: u8, base64: &[u8]) {
        if !matches!(self.config.osc52, Osc52::OnlyCopy | Osc52::CopyPaste) {
            debug!("Denied osc52 store");
            return;
        }

        let clipboard_type = match clipboard {
            b'c' => ClipboardType::Clipboard,
            b'p' | b's' => ClipboardType::Selection,
            _ => return,
        };

        if let Ok(bytes) = Base64.decode(base64) {
            if let Ok(text) = String::from_utf8(bytes) {
                self.event_proxy.send_event(Event::ClipboardStore(clipboard_type, text));
            }
        }
    }

    /// Load data from clipboard.
    #[inline]
    fn clipboard_load(&mut self, clipboard: u8, terminator: &str) {
        if !matches!(self.config.osc52, Osc52::OnlyPaste | Osc52::CopyPaste) {
            debug!("Denied osc52 load");
            return;
        }

        let clipboard_type = match clipboard {
            b'c' => ClipboardType::Clipboard,
            b'p' | b's' => ClipboardType::Selection,
            _ => return,
        };

        let terminator = terminator.to_owned();

        self.event_proxy.send_event(Event::ClipboardLoad(
            clipboard_type,
            Arc::new(move |text| {
                let base64 = Base64.encode(text);
                format!("\x1b]52;{};{}{}", clipboard as char, base64, terminator)
            }),
        ));
    }

    #[inline]
    fn clear_screen(&mut self, mode: ansi::ClearMode) {
        trace!("Clearing screen: {mode:?}");
        let bg = self.grid.cursor.template.bg;

        let screen_lines = self.screen_lines();

        match mode {
            ansi::ClearMode::Above => {
                let cursor = self.grid.cursor.point;

                // If clearing more than one line. Farhelm patch: upstream
                // compares with 1, which leaves the first line alone when the
                // cursor is on the second.
                if cursor.line > 0 {
                    // Fully clear all lines before the current line.
                    self.grid.reset_region(..cursor.line);
                }

                // Clear up to the current column in the current line.
                let end = cmp::min(cursor.column + 1, Column(self.columns()));
                for cell in &mut self.grid[cursor.line][..end] {
                    *cell = bg.into();
                }

                let range = Line(0)..=cursor.line;
                self.selection = self.selection.take().filter(|s| !s.intersects_range(range));
            },
            ansi::ClearMode::Below => {
                let cursor = self.grid.cursor.point;
                // Farhelm patch: with a wrap pending the cursor is past the
                // last column, which stays, as erasing the line to the right
                // already does here, and as tmux and xterm.js do.
                let first = if self.grid.cursor.input_needs_wrap {
                    cmp::min(cursor.column + 1, Column(self.columns()))
                } else {
                    cursor.column
                };
                for cell in &mut self.grid[cursor.line][first..] {
                    *cell = bg.into();
                }

                if (cursor.line.0 as usize) < screen_lines - 1 {
                    self.grid.reset_region((cursor.line + 1)..);
                }

                let range = cursor.line..Line(screen_lines as i32);
                self.selection = self.selection.take().filter(|s| !s.intersects_range(range));
            },
            ansi::ClearMode::All => {
                if self.mode.contains(TermMode::ALT_SCREEN) {
                    self.grid.reset_region(..);
                } else {
                    let old_offset = self.grid.display_offset();

                    self.grid.clear_viewport();

                    // Compute number of lines scrolled by clearing the viewport.
                    let lines = self.grid.display_offset().saturating_sub(old_offset);

                    self.vi_mode_cursor.point.line =
                        (self.vi_mode_cursor.point.line - lines).grid_clamp(self, Boundary::Grid);
                }

                self.selection = None;
            },
            ansi::ClearMode::Saved if self.history_size() > 0 => {
                self.grid.clear_history();

                self.vi_mode_cursor.point.line =
                    self.vi_mode_cursor.point.line.grid_clamp(self, Boundary::Cursor);

                self.selection = self.selection.take().filter(|s| !s.intersects_range(..Line(0)));
            },
            // We have no history to clear.
            ansi::ClearMode::Saved => (),
        }

        self.mark_fully_damaged();
    }

    #[inline]
    fn clear_tabs(&mut self, mode: ansi::TabulationClearMode) {
        trace!("Clearing tabs: {mode:?}");
        match mode {
            ansi::TabulationClearMode::Current => {
                self.tabs[self.grid.cursor.point.column] = false;
            },
            ansi::TabulationClearMode::All => {
                self.tabs.clear_all();
            },
        }
    }

    /// Reset all important fields in the term struct.
    #[inline]
    fn reset_state(&mut self) {
        if self.mode.contains(TermMode::ALT_SCREEN) {
            mem::swap(&mut self.grid, &mut self.inactive_grid);
        }
        self.active_charset = Default::default();
        self.cursor_style = None;
        self.grid.reset();
        self.inactive_grid.reset();
        self.scroll_region = Line(0)..Line(self.screen_lines() as i32);
        self.tabs = TabStops::new(self.columns());
        self.title_stack = Vec::new();
        self.title = None;
        self.selection = None;
        self.vi_mode_cursor = Default::default();
        self.keyboard_mode_stack = Default::default();
        self.inactive_keyboard_mode_stack = Default::default();

        // Preserve vi mode across resets.
        self.mode &= TermMode::VI;
        self.mode.insert(TermMode::default());

        self.event_proxy.send_event(Event::CursorBlinkingChange);
        self.mark_fully_damaged();
    }

    #[inline]
    fn reverse_index(&mut self) {
        trace!("Reversing index");
        // If cursor is at the top.
        if self.grid.cursor.point.line == self.scroll_region.start {
            self.scroll_down(1);
        } else {
            self.damage_cursor();
            self.grid.cursor.point.line = cmp::max(self.grid.cursor.point.line - 1, Line(0));
            self.damage_cursor();
        }
    }

    #[inline]
    fn set_hyperlink(&mut self, hyperlink: Option<Hyperlink>) {
        trace!("Setting hyperlink: {hyperlink:?}");
        // Farhelm patch: see `MAX_HYPERLINK_URI_BYTES`.
        let hyperlink = hyperlink.filter(|link| {
            link.uri.len() <= MAX_HYPERLINK_URI_BYTES
                && link.id.as_ref().is_none_or(|id| id.len() <= MAX_HYPERLINK_ID_BYTES)
        });
        // Farhelm patch: an OSC 8 that repeats the active link's `id` and URI
        // keeps the active link rather than building an equal copy, so the
        // cells after it share one allocation instead of each holding their
        // own. A link without an explicit `id` is never equal to the active
        // one, because it gets a fresh generated `id` (xterm.js likewise keeps
        // such links apart), so it is built as before.
        if let (Some(new), Some(active)) = (&hyperlink, self.grid.cursor.template.hyperlink()) {
            if new.id.as_deref() == Some(active.id()) && new.uri == active.uri() {
                return;
            }
        }
        // Farhelm patch: see `MAX_EXTRA_STORAGE_BYTES`. A link the storage has
        // no room for ends the active one, like a link over the length caps.
        let hyperlink = hyperlink.and_then(|link| self.extra_storage.link(link));
        self.extra_storage.set_hyperlink(&mut self.grid.cursor.template, hyperlink);
    }

    /// Set a terminal attribute.
    #[inline]
    fn terminal_attribute(&mut self, attr: Attr) {
        trace!("Setting attribute: {attr:?}");
        let cursor = &mut self.grid.cursor;
        // Farhelm patch: underline colors go through the extra storage, which
        // falls back to the default color when it is full
        // (`MAX_EXTRA_STORAGE_BYTES`).
        let storage = &self.extra_storage;
        match attr {
            Attr::Foreground(color) => cursor.template.fg = color,
            Attr::Background(color) => cursor.template.bg = color,
            Attr::UnderlineColor(color) => storage.set_underline_color(&mut cursor.template, color),
            Attr::Reset => {
                cursor.template.fg = Color::Named(NamedColor::Foreground);
                cursor.template.bg = Color::Named(NamedColor::Background);
                cursor.template.flags = Flags::empty();
                storage.set_underline_color(&mut cursor.template, None);
            },
            Attr::Reverse => cursor.template.flags.insert(Flags::INVERSE),
            Attr::CancelReverse => cursor.template.flags.remove(Flags::INVERSE),
            Attr::Bold => cursor.template.flags.insert(Flags::BOLD),
            Attr::CancelBold => cursor.template.flags.remove(Flags::BOLD),
            Attr::Dim => cursor.template.flags.insert(Flags::DIM),
            Attr::CancelBoldDim => cursor.template.flags.remove(Flags::BOLD | Flags::DIM),
            Attr::Italic => cursor.template.flags.insert(Flags::ITALIC),
            Attr::CancelItalic => cursor.template.flags.remove(Flags::ITALIC),
            Attr::Underline => {
                cursor.template.flags.remove(Flags::ALL_UNDERLINES);
                cursor.template.flags.insert(Flags::UNDERLINE);
            },
            Attr::DoubleUnderline => {
                cursor.template.flags.remove(Flags::ALL_UNDERLINES);
                cursor.template.flags.insert(Flags::DOUBLE_UNDERLINE);
            },
            Attr::Undercurl => {
                cursor.template.flags.remove(Flags::ALL_UNDERLINES);
                cursor.template.flags.insert(Flags::UNDERCURL);
            },
            Attr::DottedUnderline => {
                cursor.template.flags.remove(Flags::ALL_UNDERLINES);
                cursor.template.flags.insert(Flags::DOTTED_UNDERLINE);
            },
            Attr::DashedUnderline => {
                cursor.template.flags.remove(Flags::ALL_UNDERLINES);
                cursor.template.flags.insert(Flags::DASHED_UNDERLINE);
            },
            Attr::CancelUnderline => cursor.template.flags.remove(Flags::ALL_UNDERLINES),
            Attr::Hidden => cursor.template.flags.insert(Flags::HIDDEN),
            Attr::CancelHidden => cursor.template.flags.remove(Flags::HIDDEN),
            Attr::Strike => cursor.template.flags.insert(Flags::STRIKEOUT),
            Attr::CancelStrike => cursor.template.flags.remove(Flags::STRIKEOUT),
            _ => {
                debug!("Term got unhandled attr: {attr:?}");
            },
        }
    }

    #[inline]
    fn set_private_mode(&mut self, mode: PrivateMode) {
        let mode = match mode {
            PrivateMode::Named(mode) => mode,
            PrivateMode::Unknown(mode) => {
                debug!("Ignoring unknown mode {mode} in set_private_mode");
                return;
            },
        };

        trace!("Setting private mode: {mode:?}");
        match mode {
            NamedPrivateMode::UrgencyHints => self.mode.insert(TermMode::URGENCY_HINTS),
            NamedPrivateMode::SwapScreenAndSetRestoreCursor => {
                if !self.mode.contains(TermMode::ALT_SCREEN) {
                    self.swap_alt();
                }
            },
            NamedPrivateMode::ShowCursor => self.mode.insert(TermMode::SHOW_CURSOR),
            NamedPrivateMode::CursorKeys => self.mode.insert(TermMode::APP_CURSOR),
            // Mouse protocols are mutually exclusive.
            NamedPrivateMode::ReportMouseClicks => {
                self.mode.remove(TermMode::MOUSE_MODE);
                self.mode.insert(TermMode::MOUSE_REPORT_CLICK);
                self.event_proxy.send_event(Event::MouseCursorDirty);
            },
            NamedPrivateMode::ReportCellMouseMotion => {
                self.mode.remove(TermMode::MOUSE_MODE);
                self.mode.insert(TermMode::MOUSE_DRAG);
                self.event_proxy.send_event(Event::MouseCursorDirty);
            },
            NamedPrivateMode::ReportAllMouseMotion => {
                self.mode.remove(TermMode::MOUSE_MODE);
                self.mode.insert(TermMode::MOUSE_MOTION);
                self.event_proxy.send_event(Event::MouseCursorDirty);
            },
            NamedPrivateMode::ReportFocusInOut => self.mode.insert(TermMode::FOCUS_IN_OUT),
            NamedPrivateMode::BracketedPaste => self.mode.insert(TermMode::BRACKETED_PASTE),
            // Farhelm patch: 1005 and 1006 are separate modes, as in tmux, so
            // setting one does not reset the other, and an encoder that sees
            // both uses SGR (1006), as tmux does (xterm.js ignores 1005, so
            // 1006 stays in force there). xterm, which upstream follows,
            // keeps only the last one set.
            NamedPrivateMode::SgrMouse => self.mode.insert(TermMode::SGR_MOUSE),
            NamedPrivateMode::Utf8Mouse => self.mode.insert(TermMode::UTF8_MOUSE),
            NamedPrivateMode::AlternateScroll => self.mode.insert(TermMode::ALTERNATE_SCROLL),
            NamedPrivateMode::LineWrap => self.mode.insert(TermMode::LINE_WRAP),
            NamedPrivateMode::Origin => {
                self.mode.insert(TermMode::ORIGIN);
                self.goto(0, 0);
            },
            NamedPrivateMode::ColumnMode => self.deccolm(),
            NamedPrivateMode::BlinkingCursor => {
                let style = self.cursor_style.get_or_insert(self.config.default_cursor_style);
                style.blinking = true;
                self.event_proxy.send_event(Event::CursorBlinkingChange);
            },
            NamedPrivateMode::SyncUpdate => (),
        }
    }

    #[inline]
    fn unset_private_mode(&mut self, mode: PrivateMode) {
        let mode = match mode {
            PrivateMode::Named(mode) => mode,
            PrivateMode::Unknown(mode) => {
                debug!("Ignoring unknown mode {mode} in unset_private_mode");
                return;
            },
        };

        trace!("Unsetting private mode: {mode:?}");
        match mode {
            NamedPrivateMode::UrgencyHints => self.mode.remove(TermMode::URGENCY_HINTS),
            NamedPrivateMode::SwapScreenAndSetRestoreCursor => {
                if self.mode.contains(TermMode::ALT_SCREEN) {
                    self.swap_alt();
                }
            },
            NamedPrivateMode::ShowCursor => self.mode.remove(TermMode::SHOW_CURSOR),
            NamedPrivateMode::CursorKeys => self.mode.remove(TermMode::APP_CURSOR),
            NamedPrivateMode::ReportMouseClicks => {
                self.mode.remove(TermMode::MOUSE_REPORT_CLICK);
                self.event_proxy.send_event(Event::MouseCursorDirty);
            },
            NamedPrivateMode::ReportCellMouseMotion => {
                self.mode.remove(TermMode::MOUSE_DRAG);
                self.event_proxy.send_event(Event::MouseCursorDirty);
            },
            NamedPrivateMode::ReportAllMouseMotion => {
                self.mode.remove(TermMode::MOUSE_MOTION);
                self.event_proxy.send_event(Event::MouseCursorDirty);
            },
            NamedPrivateMode::ReportFocusInOut => self.mode.remove(TermMode::FOCUS_IN_OUT),
            NamedPrivateMode::BracketedPaste => self.mode.remove(TermMode::BRACKETED_PASTE),
            NamedPrivateMode::SgrMouse => self.mode.remove(TermMode::SGR_MOUSE),
            NamedPrivateMode::Utf8Mouse => self.mode.remove(TermMode::UTF8_MOUSE),
            NamedPrivateMode::AlternateScroll => self.mode.remove(TermMode::ALTERNATE_SCROLL),
            NamedPrivateMode::LineWrap => self.mode.remove(TermMode::LINE_WRAP),
            // Farhelm patch: resetting origin mode homes the cursor, as
            // setting it does (and as tmux and xterm.js do).
            NamedPrivateMode::Origin => {
                self.mode.remove(TermMode::ORIGIN);
                self.goto(0, 0);
            },
            NamedPrivateMode::ColumnMode => self.deccolm(),
            NamedPrivateMode::BlinkingCursor => {
                let style = self.cursor_style.get_or_insert(self.config.default_cursor_style);
                style.blinking = false;
                self.event_proxy.send_event(Event::CursorBlinkingChange);
            },
            NamedPrivateMode::SyncUpdate => (),
        }
    }

    #[inline]
    fn report_private_mode(&mut self, mode: PrivateMode) {
        trace!("Reporting private mode {mode:?}");
        let state = match mode {
            PrivateMode::Named(mode) => match mode {
                NamedPrivateMode::CursorKeys => self.mode.contains(TermMode::APP_CURSOR).into(),
                NamedPrivateMode::Origin => self.mode.contains(TermMode::ORIGIN).into(),
                NamedPrivateMode::LineWrap => self.mode.contains(TermMode::LINE_WRAP).into(),
                NamedPrivateMode::BlinkingCursor => {
                    let style = self.cursor_style.get_or_insert(self.config.default_cursor_style);
                    style.blinking.into()
                },
                NamedPrivateMode::ShowCursor => self.mode.contains(TermMode::SHOW_CURSOR).into(),
                NamedPrivateMode::ReportMouseClicks => {
                    self.mode.contains(TermMode::MOUSE_REPORT_CLICK).into()
                },
                NamedPrivateMode::ReportCellMouseMotion => {
                    self.mode.contains(TermMode::MOUSE_DRAG).into()
                },
                NamedPrivateMode::ReportAllMouseMotion => {
                    self.mode.contains(TermMode::MOUSE_MOTION).into()
                },
                NamedPrivateMode::ReportFocusInOut => {
                    self.mode.contains(TermMode::FOCUS_IN_OUT).into()
                },
                NamedPrivateMode::Utf8Mouse => self.mode.contains(TermMode::UTF8_MOUSE).into(),
                NamedPrivateMode::SgrMouse => self.mode.contains(TermMode::SGR_MOUSE).into(),
                NamedPrivateMode::AlternateScroll => {
                    self.mode.contains(TermMode::ALTERNATE_SCROLL).into()
                },
                NamedPrivateMode::UrgencyHints => {
                    self.mode.contains(TermMode::URGENCY_HINTS).into()
                },
                NamedPrivateMode::SwapScreenAndSetRestoreCursor => {
                    self.mode.contains(TermMode::ALT_SCREEN).into()
                },
                NamedPrivateMode::BracketedPaste => {
                    self.mode.contains(TermMode::BRACKETED_PASTE).into()
                },
                NamedPrivateMode::SyncUpdate => ModeState::Reset,
                NamedPrivateMode::ColumnMode => ModeState::NotSupported,
            },
            PrivateMode::Unknown(_) => ModeState::NotSupported,
        };

        self.event_proxy.send_event(Event::PtyWrite(format!(
            "\x1b[?{};{}$y",
            mode.raw(),
            state as u8,
        )));
    }

    #[inline]
    fn set_mode(&mut self, mode: ansi::Mode) {
        let mode = match mode {
            ansi::Mode::Named(mode) => mode,
            ansi::Mode::Unknown(mode) => {
                debug!("Ignoring unknown mode {mode} in set_mode");
                return;
            },
        };

        trace!("Setting public mode: {mode:?}");
        match mode {
            NamedMode::Insert => self.mode.insert(TermMode::INSERT),
            NamedMode::LineFeedNewLine => self.mode.insert(TermMode::LINE_FEED_NEW_LINE),
        }
    }

    #[inline]
    fn unset_mode(&mut self, mode: ansi::Mode) {
        let mode = match mode {
            ansi::Mode::Named(mode) => mode,
            ansi::Mode::Unknown(mode) => {
                debug!("Ignoring unknown mode {mode} in unset_mode");
                return;
            },
        };

        trace!("Setting public mode: {mode:?}");
        match mode {
            NamedMode::Insert => {
                self.mode.remove(TermMode::INSERT);
                self.mark_fully_damaged();
            },
            NamedMode::LineFeedNewLine => self.mode.remove(TermMode::LINE_FEED_NEW_LINE),
        }
    }

    #[inline]
    fn report_mode(&mut self, mode: ansi::Mode) {
        trace!("Reporting mode {mode:?}");
        let state = match mode {
            ansi::Mode::Named(mode) => match mode {
                NamedMode::Insert => self.mode.contains(TermMode::INSERT).into(),
                NamedMode::LineFeedNewLine => {
                    self.mode.contains(TermMode::LINE_FEED_NEW_LINE).into()
                },
            },
            ansi::Mode::Unknown(_) => ModeState::NotSupported,
        };

        self.event_proxy.send_event(Event::PtyWrite(format!(
            "\x1b[{};{}$y",
            mode.raw(),
            state as u8,
        )));
    }

    #[inline]
    fn set_scrolling_region(&mut self, top: usize, bottom: Option<usize>) {
        // Fallback to the last line as default.
        let bottom = bottom.unwrap_or_else(|| self.screen_lines());

        if top >= bottom {
            debug!("Invalid scrolling region: ({top};{bottom})");
            return;
        }

        // Bottom should be included in the range, but range end is not
        // usually included. One option would be to use an inclusive
        // range, but instead we just let the open range end be 1
        // higher.
        let start = Line(top as i32 - 1);
        let end = Line(bottom as i32);

        trace!("Setting scrolling region: ({start};{end})");

        let screen_lines = Line(self.screen_lines() as i32);
        self.scroll_region.start = cmp::min(start, screen_lines);
        self.scroll_region.end = cmp::min(end, screen_lines);
        self.goto(0, 0);
    }

    #[inline]
    fn set_keypad_application_mode(&mut self) {
        trace!("Setting keypad application mode");
        self.mode.insert(TermMode::APP_KEYPAD);
    }

    #[inline]
    fn unset_keypad_application_mode(&mut self) {
        trace!("Unsetting keypad application mode");
        self.mode.remove(TermMode::APP_KEYPAD);
    }

    #[inline]
    fn configure_charset(&mut self, index: CharsetIndex, charset: StandardCharset) {
        trace!("Configuring charset {index:?} as {charset:?}");
        self.grid.cursor.charsets[index] = charset;
    }

    #[inline]
    fn set_active_charset(&mut self, index: CharsetIndex) {
        trace!("Setting active charset {index:?}");
        self.active_charset = index;
    }

    #[inline]
    fn set_cursor_style(&mut self, style: Option<CursorStyle>) {
        trace!("Setting cursor style {style:?}");
        self.cursor_style = style;

        // Notify UI about blinking changes.
        self.event_proxy.send_event(Event::CursorBlinkingChange);
    }

    #[inline]
    fn set_cursor_shape(&mut self, shape: CursorShape) {
        trace!("Setting cursor shape {shape:?}");

        let style = self.cursor_style.get_or_insert(self.config.default_cursor_style);
        style.shape = shape;
    }

    #[inline]
    fn set_title(&mut self, title: Option<String>) {
        trace!("Setting title to '{title:?}'");

        // Farhelm patch: see `MAX_TITLE_BYTES`. The cut title also gives back
        // its spare capacity: the parser hands over a title allocated for the
        // whole payload, and it moves on into `Event::Title` below, where a
        // listener keeping the latest title would otherwise hold all of it.
        let mut title = title;
        if let Some(title) = title.as_mut().filter(|title| title.len() > MAX_TITLE_BYTES) {
            let mut end = MAX_TITLE_BYTES;
            while !title.is_char_boundary(end) {
                end -= 1;
            }
            title.truncate(end);
            title.shrink_to_fit();
        }

        self.title.clone_from(&title);

        let title_event = match title {
            Some(title) => Event::Title(title),
            None => Event::ResetTitle,
        };

        self.event_proxy.send_event(title_event);
    }

    #[inline]
    fn push_title(&mut self) {
        trace!("Pushing '{:?}' onto title stack", self.title);

        if self.title_stack.len() >= TITLE_STACK_MAX_DEPTH {
            let removed = self.title_stack.remove(0);
            trace!(
                "Removing '{removed:?}' from bottom of title stack that exceeds its maximum depth"
            );
        }

        self.title_stack.push(self.title.clone());
    }

    #[inline]
    fn pop_title(&mut self) {
        trace!("Attempting to pop title from stack...");

        if let Some(popped) = self.title_stack.pop() {
            trace!("Title '{popped:?}' popped from stack");
            self.set_title(popped);
        }
    }

    #[inline]
    fn text_area_size_pixels(&mut self) {
        self.event_proxy.send_event(Event::TextAreaSizeRequest(Arc::new(move |window_size| {
            let height = window_size.num_lines * window_size.cell_height;
            let width = window_size.num_cols * window_size.cell_width;
            format!("\x1b[4;{height};{width}t")
        })));
    }

    #[inline]
    fn text_area_size_chars(&mut self) {
        let text = format!("\x1b[8;{};{}t", self.screen_lines(), self.columns());
        self.event_proxy.send_event(Event::PtyWrite(text));
    }
}

/// The state of the [`Mode`] and [`PrivateMode`].
#[repr(u8)]
#[derive(Debug, Clone, Copy)]
enum ModeState {
    /// The mode is not supported.
    NotSupported = 0,
    /// The mode is currently set.
    Set = 1,
    /// The mode is currently not set.
    Reset = 2,
}

impl From<bool> for ModeState {
    fn from(value: bool) -> Self {
        if value { Self::Set } else { Self::Reset }
    }
}

/// Terminal version for escape sequence reports.
///
/// This returns the current terminal version as a unique number based on alacritty_terminal's
/// semver version. The different versions are padded to ensure that a higher semver version will
/// always report a higher version number.
fn version_number(mut version: &str) -> usize {
    if let Some(separator) = version.rfind('-') {
        version = &version[..separator];
    }

    let mut version_number = 0;

    let semver_versions = version.split('.');
    for (i, semver_version) in semver_versions.rev().enumerate() {
        let semver_number = semver_version.parse::<usize>().unwrap_or(0);
        version_number += usize::pow(100, i as u32) * semver_number;
    }

    version_number
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipboardType {
    Clipboard,
    Selection,
}

struct TabStops {
    tabs: Vec<bool>,
}

impl TabStops {
    #[inline]
    fn new(columns: usize) -> TabStops {
        TabStops { tabs: (0..columns).map(|i| i % INITIAL_TABSTOPS == 0).collect() }
    }

    /// Remove all tabstops.
    #[inline]
    fn clear_all(&mut self) {
        unsafe {
            ptr::write_bytes(self.tabs.as_mut_ptr(), 0, self.tabs.len());
        }
    }

    /// Increase tabstop capacity.
    #[inline]
    fn resize(&mut self, columns: usize) {
        let mut index = self.tabs.len();
        self.tabs.resize_with(columns, || {
            let is_tabstop = index % INITIAL_TABSTOPS == 0;
            index += 1;
            is_tabstop
        });
    }
}

impl Index<Column> for TabStops {
    type Output = bool;

    fn index(&self, index: Column) -> &bool {
        &self.tabs[index.0]
    }
}

impl IndexMut<Column> for TabStops {
    fn index_mut(&mut self, index: Column) -> &mut bool {
        self.tabs.index_mut(index.0)
    }
}

/// Terminal cursor rendering information.
#[derive(Copy, Clone, PartialEq, Eq)]
pub struct RenderableCursor {
    pub shape: CursorShape,
    pub point: Point,
}

impl RenderableCursor {
    fn new<T>(term: &Term<T>) -> Self {
        // Cursor position.
        let vi_mode = term.mode().contains(TermMode::VI);
        let mut point = if vi_mode { term.vi_mode_cursor.point } else { term.grid.cursor.point };
        if term.grid[point].flags.contains(Flags::WIDE_CHAR_SPACER) {
            point.column -= 1;
        }

        // Cursor shape.
        let shape = if !vi_mode && !term.mode().contains(TermMode::SHOW_CURSOR) {
            CursorShape::Hidden
        } else {
            term.cursor_style().shape
        };

        Self { shape, point }
    }
}

/// Visible terminal content.
///
/// This contains all content required to render the current terminal view.
pub struct RenderableContent<'a> {
    pub display_iter: GridIterator<'a, Cell>,
    pub selection: Option<SelectionRange>,
    pub cursor: RenderableCursor,
    pub display_offset: usize,
    pub colors: &'a color::Colors,
    pub mode: TermMode,
}

impl<'a> RenderableContent<'a> {
    fn new<T>(term: &'a Term<T>) -> Self {
        Self {
            display_iter: term.grid().display_iter(),
            display_offset: term.grid().display_offset(),
            cursor: RenderableCursor::new(term),
            selection: term.selection.as_ref().and_then(|s| s.to_range(term)),
            colors: &term.colors,
            mode: *term.mode(),
        }
    }
}

/// Terminal test helpers.
pub mod test {
    use super::*;

    #[cfg(feature = "serde")]
    use serde::{Deserialize, Serialize};

    use crate::event::VoidListener;

    #[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
    pub struct TermSize {
        pub columns: usize,
        pub screen_lines: usize,
    }

    impl TermSize {
        pub fn new(columns: usize, screen_lines: usize) -> Self {
            Self { columns, screen_lines }
        }
    }

    impl Dimensions for TermSize {
        fn total_lines(&self) -> usize {
            self.screen_lines()
        }

        fn screen_lines(&self) -> usize {
            self.screen_lines
        }

        fn columns(&self) -> usize {
            self.columns
        }
    }

    /// Construct a terminal from its content as string.
    ///
    /// A `\n` will break line and `\r\n` will break line without wrapping.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use alacritty_terminal::term::test::mock_term;
    ///
    /// // Create a terminal with the following cells:
    /// //
    /// // [h][e][l][l][o] <- WRAPLINE flag set
    /// // [:][)][ ][ ][ ]
    /// // [t][e][s][t][ ]
    /// mock_term(
    ///     "\
    ///     hello\n:)\r\ntest",
    /// );
    /// ```
    pub fn mock_term(content: &str) -> Term<VoidListener> {
        let lines: Vec<&str> = content.split('\n').collect();
        let num_cols = lines
            .iter()
            .map(|line| line.chars().filter(|c| *c != '\r').map(|c| c.width().unwrap()).sum())
            .max()
            .unwrap_or(0);

        // Create terminal with the appropriate dimensions.
        let size = TermSize::new(num_cols, lines.len());
        let mut term = Term::new(Config::default(), &size, VoidListener);

        // Fill terminal with content.
        for (line, text) in lines.iter().enumerate() {
            let line = Line(line as i32);
            if !text.ends_with('\r') && line + 1 != lines.len() {
                term.grid[line][Column(num_cols - 1)].flags.insert(Flags::WRAPLINE);
            }

            let mut index = 0;
            for c in text.chars().take_while(|c| *c != '\r') {
                term.grid[line][Column(index)].c = c;

                // Handle fullwidth characters.
                let width = c.width().unwrap();
                if width == 2 {
                    term.grid[line][Column(index)].flags.insert(Flags::WIDE_CHAR);
                    term.grid[line][Column(index + 1)].flags.insert(Flags::WIDE_CHAR_SPACER);
                }

                index += width;
            }
        }

        term
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::mem;

    use crate::event::VoidListener;
    use crate::grid::{Grid, Scroll};
    use crate::index::{Column, Point, Side};
    use crate::selection::{Selection, SelectionType};
    use crate::term::cell::{Cell, Flags};
    use crate::term::test::TermSize;
    use crate::vte::ansi::{self, CharsetIndex, Handler, StandardCharset};

    #[test]
    fn scroll_display_page_up() {
        let size = TermSize::new(5, 10);
        let mut term = Term::new(Config::default(), &size, VoidListener);

        // Create 11 lines of scrollback.
        for _ in 0..20 {
            term.newline();
        }

        // Scrollable amount to top is 11.
        term.scroll_display(Scroll::PageUp);
        assert_eq!(term.vi_mode_cursor.point, Point::new(Line(-1), Column(0)));
        assert_eq!(term.grid.display_offset(), 10);

        // Scrollable amount to top is 1.
        term.scroll_display(Scroll::PageUp);
        assert_eq!(term.vi_mode_cursor.point, Point::new(Line(-2), Column(0)));
        assert_eq!(term.grid.display_offset(), 11);

        // Scrollable amount to top is 0.
        term.scroll_display(Scroll::PageUp);
        assert_eq!(term.vi_mode_cursor.point, Point::new(Line(-2), Column(0)));
        assert_eq!(term.grid.display_offset(), 11);
    }

    #[test]
    fn scroll_display_page_down() {
        let size = TermSize::new(5, 10);
        let mut term = Term::new(Config::default(), &size, VoidListener);

        // Create 11 lines of scrollback.
        for _ in 0..20 {
            term.newline();
        }

        // Change display_offset to topmost.
        term.grid_mut().scroll_display(Scroll::Top);
        term.vi_mode_cursor = ViModeCursor::new(Point::new(Line(-11), Column(0)));

        // Scrollable amount to bottom is 11.
        term.scroll_display(Scroll::PageDown);
        assert_eq!(term.vi_mode_cursor.point, Point::new(Line(-1), Column(0)));
        assert_eq!(term.grid.display_offset(), 1);

        // Scrollable amount to bottom is 1.
        term.scroll_display(Scroll::PageDown);
        assert_eq!(term.vi_mode_cursor.point, Point::new(Line(0), Column(0)));
        assert_eq!(term.grid.display_offset(), 0);

        // Scrollable amount to bottom is 0.
        term.scroll_display(Scroll::PageDown);
        assert_eq!(term.vi_mode_cursor.point, Point::new(Line(0), Column(0)));
        assert_eq!(term.grid.display_offset(), 0);
    }

    #[test]
    fn simple_selection_works() {
        let size = TermSize::new(5, 5);
        let mut term = Term::new(Config::default(), &size, VoidListener);
        let grid = term.grid_mut();
        for i in 0..4 {
            if i == 1 {
                continue;
            }

            grid[Line(i)][Column(0)].c = '"';

            for j in 1..4 {
                grid[Line(i)][Column(j)].c = 'a';
            }

            grid[Line(i)][Column(4)].c = '"';
        }
        grid[Line(2)][Column(0)].c = ' ';
        grid[Line(2)][Column(4)].c = ' ';
        grid[Line(2)][Column(4)].flags.insert(Flags::WRAPLINE);
        grid[Line(3)][Column(0)].c = ' ';

        // Multiple lines contain an empty line.
        term.selection = Some(Selection::new(
            SelectionType::Simple,
            Point { line: Line(0), column: Column(0) },
            Side::Left,
        ));
        if let Some(s) = term.selection.as_mut() {
            s.update(Point { line: Line(2), column: Column(4) }, Side::Right);
        }
        assert_eq!(term.selection_to_string(), Some(String::from("\"aaa\"\n\n aaa ")));

        // A wrapline.
        term.selection = Some(Selection::new(
            SelectionType::Simple,
            Point { line: Line(2), column: Column(0) },
            Side::Left,
        ));
        if let Some(s) = term.selection.as_mut() {
            s.update(Point { line: Line(3), column: Column(4) }, Side::Right);
        }
        assert_eq!(term.selection_to_string(), Some(String::from(" aaa  aaa\"")));
    }

    #[test]
    fn semantic_selection_works() {
        let size = TermSize::new(5, 3);
        let mut term = Term::new(Config::default(), &size, VoidListener);
        let mut grid: Grid<Cell> = Grid::new(3, 5, 0);
        for i in 0..5 {
            for j in 0..2 {
                grid[Line(j)][Column(i)].c = 'a';
            }
        }
        grid[Line(0)][Column(0)].c = '"';
        grid[Line(0)][Column(3)].c = '"';
        grid[Line(1)][Column(2)].c = '"';
        grid[Line(0)][Column(4)].flags.insert(Flags::WRAPLINE);

        let mut escape_chars = String::from("\"");

        mem::swap(&mut term.grid, &mut grid);
        mem::swap(&mut term.config.semantic_escape_chars, &mut escape_chars);

        {
            term.selection = Some(Selection::new(
                SelectionType::Semantic,
                Point { line: Line(0), column: Column(1) },
                Side::Left,
            ));
            assert_eq!(term.selection_to_string(), Some(String::from("aa")));
        }

        {
            term.selection = Some(Selection::new(
                SelectionType::Semantic,
                Point { line: Line(0), column: Column(4) },
                Side::Left,
            ));
            assert_eq!(term.selection_to_string(), Some(String::from("aaa")));
        }

        {
            term.selection = Some(Selection::new(
                SelectionType::Semantic,
                Point { line: Line(1), column: Column(1) },
                Side::Left,
            ));
            assert_eq!(term.selection_to_string(), Some(String::from("aaa")));
        }
    }

    #[test]
    fn line_selection_works() {
        let size = TermSize::new(5, 1);
        let mut term = Term::new(Config::default(), &size, VoidListener);
        let mut grid: Grid<Cell> = Grid::new(1, 5, 0);
        for i in 0..5 {
            grid[Line(0)][Column(i)].c = 'a';
        }
        grid[Line(0)][Column(0)].c = '"';
        grid[Line(0)][Column(3)].c = '"';

        mem::swap(&mut term.grid, &mut grid);

        term.selection = Some(Selection::new(
            SelectionType::Lines,
            Point { line: Line(0), column: Column(3) },
            Side::Left,
        ));
        assert_eq!(term.selection_to_string(), Some(String::from("\"aa\"a\n")));
    }

    #[test]
    fn block_selection_works() {
        let size = TermSize::new(5, 5);
        let mut term = Term::new(Config::default(), &size, VoidListener);
        let grid = term.grid_mut();
        for i in 1..4 {
            grid[Line(i)][Column(0)].c = '"';

            for j in 1..4 {
                grid[Line(i)][Column(j)].c = 'a';
            }

            grid[Line(i)][Column(4)].c = '"';
        }
        grid[Line(2)][Column(2)].c = ' ';
        grid[Line(2)][Column(4)].flags.insert(Flags::WRAPLINE);
        grid[Line(3)][Column(4)].c = ' ';

        term.selection = Some(Selection::new(
            SelectionType::Block,
            Point { line: Line(0), column: Column(3) },
            Side::Left,
        ));

        // The same column.
        if let Some(s) = term.selection.as_mut() {
            s.update(Point { line: Line(3), column: Column(3) }, Side::Right);
        }
        assert_eq!(term.selection_to_string(), Some(String::from("\na\na\na")));

        // The first column.
        if let Some(s) = term.selection.as_mut() {
            s.update(Point { line: Line(3), column: Column(0) }, Side::Left);
        }
        assert_eq!(term.selection_to_string(), Some(String::from("\n\"aa\n\"a\n\"aa")));

        // The last column.
        if let Some(s) = term.selection.as_mut() {
            s.update(Point { line: Line(3), column: Column(4) }, Side::Right);
        }
        assert_eq!(term.selection_to_string(), Some(String::from("\na\"\na\"\na")));
    }

    /// Check that the grid can be serialized back and forth losslessly.
    ///
    /// This test is in the term module as opposed to the grid since we want to
    /// test this property with a T=Cell.
    #[test]
    #[cfg(feature = "serde")]
    fn grid_serde() {
        let grid: Grid<Cell> = Grid::new(24, 80, 0);
        let serialized = serde_json::to_string(&grid).expect("ser");
        let deserialized = serde_json::from_str::<Grid<Cell>>(&serialized).expect("de");

        assert_eq!(deserialized, grid);
    }

    #[test]
    fn input_line_drawing_character() {
        let size = TermSize::new(7, 17);
        let mut term = Term::new(Config::default(), &size, VoidListener);
        let cursor = Point::new(Line(0), Column(0));
        term.configure_charset(CharsetIndex::G0, StandardCharset::SpecialCharacterAndLineDrawing);
        term.input('a');

        assert_eq!(term.grid()[cursor].c, '▒');
    }

    #[test]
    fn clearing_viewport_keeps_history_position() {
        let size = TermSize::new(10, 20);
        let mut term = Term::new(Config::default(), &size, VoidListener);

        // Create 10 lines of scrollback.
        for _ in 0..29 {
            term.newline();
        }

        // Change the display area.
        term.scroll_display(Scroll::Top);

        assert_eq!(term.grid.display_offset(), 10);

        // Clear the viewport.
        term.clear_screen(ansi::ClearMode::All);

        assert_eq!(term.grid.display_offset(), 10);
    }

    #[test]
    fn clearing_viewport_with_vi_mode_keeps_history_position() {
        let size = TermSize::new(10, 20);
        let mut term = Term::new(Config::default(), &size, VoidListener);

        // Create 10 lines of scrollback.
        for _ in 0..29 {
            term.newline();
        }

        // Enable vi mode.
        term.toggle_vi_mode();

        // Change the display area and the vi cursor position.
        term.scroll_display(Scroll::Top);
        term.vi_mode_cursor.point = Point::new(Line(-5), Column(3));

        assert_eq!(term.grid.display_offset(), 10);

        // Clear the viewport.
        term.clear_screen(ansi::ClearMode::All);

        assert_eq!(term.grid.display_offset(), 10);
        assert_eq!(term.vi_mode_cursor.point, Point::new(Line(-5), Column(3)));
    }

    #[test]
    fn clearing_scrollback_resets_display_offset() {
        let size = TermSize::new(10, 20);
        let mut term = Term::new(Config::default(), &size, VoidListener);

        // Create 10 lines of scrollback.
        for _ in 0..29 {
            term.newline();
        }

        // Change the display area.
        term.scroll_display(Scroll::Top);

        assert_eq!(term.grid.display_offset(), 10);

        // Clear the scrollback buffer.
        term.clear_screen(ansi::ClearMode::Saved);

        assert_eq!(term.grid.display_offset(), 0);
    }

    #[test]
    fn clearing_scrollback_sets_vi_cursor_into_viewport() {
        let size = TermSize::new(10, 20);
        let mut term = Term::new(Config::default(), &size, VoidListener);

        // Create 10 lines of scrollback.
        for _ in 0..29 {
            term.newline();
        }

        // Enable vi mode.
        term.toggle_vi_mode();

        // Change the display area and the vi cursor position.
        term.scroll_display(Scroll::Top);
        term.vi_mode_cursor.point = Point::new(Line(-5), Column(3));

        assert_eq!(term.grid.display_offset(), 10);

        // Clear the scrollback buffer.
        term.clear_screen(ansi::ClearMode::Saved);

        assert_eq!(term.grid.display_offset(), 0);
        assert_eq!(term.vi_mode_cursor.point, Point::new(Line(0), Column(3)));
    }

    #[test]
    fn clear_saved_lines() {
        let size = TermSize::new(7, 17);
        let mut term = Term::new(Config::default(), &size, VoidListener);

        // Add one line of scrollback.
        term.grid.scroll_up(&(Line(0)..Line(1)), 1);

        // Clear the history.
        term.clear_screen(ansi::ClearMode::Saved);

        // Make sure that scrolling does not change the grid.
        let mut scrolled_grid = term.grid.clone();
        scrolled_grid.scroll_display(Scroll::Top);

        // Truncate grids for comparison.
        scrolled_grid.truncate();
        term.grid.truncate();

        assert_eq!(term.grid, scrolled_grid);
    }

    #[test]
    fn vi_cursor_keep_pos_on_scrollback_buffer() {
        let size = TermSize::new(5, 10);
        let mut term = Term::new(Config::default(), &size, VoidListener);

        // Create 11 lines of scrollback.
        for _ in 0..20 {
            term.newline();
        }

        // Enable vi mode.
        term.toggle_vi_mode();

        term.scroll_display(Scroll::Top);
        term.vi_mode_cursor.point.line = Line(-11);

        term.linefeed();
        assert_eq!(term.vi_mode_cursor.point.line, Line(-12));
    }

    #[test]
    fn grow_lines_updates_active_cursor_pos() {
        let mut size = TermSize::new(100, 10);
        let mut term = Term::new(Config::default(), &size, VoidListener);

        // Create 10 lines of scrollback.
        for _ in 0..19 {
            term.newline();
        }
        assert_eq!(term.history_size(), 10);
        assert_eq!(term.grid.cursor.point, Point::new(Line(9), Column(0)));

        // Increase visible lines.
        size.screen_lines = 30;
        term.resize(size);

        assert_eq!(term.history_size(), 0);
        assert_eq!(term.grid.cursor.point, Point::new(Line(19), Column(0)));
    }

    #[test]
    fn grow_lines_updates_inactive_cursor_pos() {
        let mut size = TermSize::new(100, 10);
        let mut term = Term::new(Config::default(), &size, VoidListener);

        // Create 10 lines of scrollback.
        for _ in 0..19 {
            term.newline();
        }
        assert_eq!(term.history_size(), 10);
        assert_eq!(term.grid.cursor.point, Point::new(Line(9), Column(0)));

        // Enter alt screen.
        term.set_private_mode(NamedPrivateMode::SwapScreenAndSetRestoreCursor.into());

        // Increase visible lines.
        size.screen_lines = 30;
        term.resize(size);

        // Leave alt screen.
        term.unset_private_mode(NamedPrivateMode::SwapScreenAndSetRestoreCursor.into());

        assert_eq!(term.history_size(), 0);
        assert_eq!(term.grid.cursor.point, Point::new(Line(19), Column(0)));
    }

    #[test]
    fn shrink_lines_updates_active_cursor_pos() {
        let mut size = TermSize::new(100, 10);
        let mut term = Term::new(Config::default(), &size, VoidListener);

        // Create 10 lines of scrollback.
        for _ in 0..19 {
            term.newline();
        }
        assert_eq!(term.history_size(), 10);
        assert_eq!(term.grid.cursor.point, Point::new(Line(9), Column(0)));

        // Increase visible lines.
        size.screen_lines = 5;
        term.resize(size);

        assert_eq!(term.history_size(), 15);
        assert_eq!(term.grid.cursor.point, Point::new(Line(4), Column(0)));
    }

    #[test]
    fn shrink_lines_updates_inactive_cursor_pos() {
        let mut size = TermSize::new(100, 10);
        let mut term = Term::new(Config::default(), &size, VoidListener);

        // Create 10 lines of scrollback.
        for _ in 0..19 {
            term.newline();
        }
        assert_eq!(term.history_size(), 10);
        assert_eq!(term.grid.cursor.point, Point::new(Line(9), Column(0)));

        // Enter alt screen.
        term.set_private_mode(NamedPrivateMode::SwapScreenAndSetRestoreCursor.into());

        // Increase visible lines.
        size.screen_lines = 5;
        term.resize(size);

        // Leave alt screen.
        term.unset_private_mode(NamedPrivateMode::SwapScreenAndSetRestoreCursor.into());

        assert_eq!(term.history_size(), 15);
        assert_eq!(term.grid.cursor.point, Point::new(Line(4), Column(0)));
    }

    #[test]
    fn damage_public_usage() {
        let size = TermSize::new(10, 10);
        let mut term = Term::new(Config::default(), &size, VoidListener);
        // Reset terminal for partial damage tests since it's initialized as fully damaged.
        term.reset_damage();

        // Test that we damage input form [`Term::input`].

        let left = term.grid.cursor.point.column.0;
        term.input('d');
        term.input('a');
        term.input('m');
        term.input('a');
        term.input('g');
        term.input('e');
        let right = term.grid.cursor.point.column.0;

        let mut damaged_lines = match term.damage() {
            TermDamage::Full => panic!("Expected partial damage, however got Full"),
            TermDamage::Partial(damaged_lines) => damaged_lines,
        };
        assert_eq!(damaged_lines.next(), Some(LineDamageBounds { line: 0, left, right }));
        assert_eq!(damaged_lines.next(), None);
        term.reset_damage();

        // Create scrollback.
        for _ in 0..20 {
            term.newline();
        }

        match term.damage() {
            TermDamage::Full => (),
            TermDamage::Partial(_) => panic!("Expected Full damage, however got Partial "),
        };
        term.reset_damage();

        term.scroll_display(Scroll::Delta(10));
        term.reset_damage();

        // No damage when scrolled into viewport.
        for idx in 0..term.columns() {
            term.goto(idx as i32, idx);
        }
        let mut damaged_lines = match term.damage() {
            TermDamage::Full => panic!("Expected partial damage, however got Full"),
            TermDamage::Partial(damaged_lines) => damaged_lines,
        };
        assert_eq!(damaged_lines.next(), None);

        // Scroll back into the viewport, so we have 2 visible lines which terminal can write
        // to.
        term.scroll_display(Scroll::Delta(-2));
        term.reset_damage();

        term.goto(0, 0);
        term.goto(1, 0);
        term.goto(2, 0);
        let display_offset = term.grid().display_offset();
        let mut damaged_lines = match term.damage() {
            TermDamage::Full => panic!("Expected partial damage, however got Full"),
            TermDamage::Partial(damaged_lines) => damaged_lines,
        };
        assert_eq!(
            damaged_lines.next(),
            Some(LineDamageBounds { line: display_offset, left: 0, right: 0 })
        );
        assert_eq!(
            damaged_lines.next(),
            Some(LineDamageBounds { line: display_offset + 1, left: 0, right: 0 })
        );
        assert_eq!(damaged_lines.next(), None);
    }

    #[test]
    fn damage_cursor_movements() {
        let size = TermSize::new(10, 10);
        let mut term = Term::new(Config::default(), &size, VoidListener);
        let num_cols = term.columns();
        // Reset terminal for partial damage tests since it's initialized as fully damaged.
        term.reset_damage();

        term.goto(1, 1);

        // NOTE While we can use `[Term::damage]` to access terminal damage information, in the
        // following tests we will be accessing `term.damage.lines` directly to avoid adding extra
        // damage information (like cursor and Vi cursor), which we're not testing.

        assert_eq!(term.damage.lines[0], LineDamageBounds { line: 0, left: 0, right: 0 });
        assert_eq!(term.damage.lines[1], LineDamageBounds { line: 1, left: 1, right: 1 });
        term.damage.reset(num_cols);

        term.move_forward(3);
        assert_eq!(term.damage.lines[1], LineDamageBounds { line: 1, left: 1, right: 4 });
        term.damage.reset(num_cols);

        term.move_backward(8);
        assert_eq!(term.damage.lines[1], LineDamageBounds { line: 1, left: 0, right: 4 });
        term.goto(5, 5);
        term.damage.reset(num_cols);

        term.backspace();
        term.backspace();
        assert_eq!(term.damage.lines[5], LineDamageBounds { line: 5, left: 3, right: 5 });
        term.damage.reset(num_cols);

        term.move_up(1);
        assert_eq!(term.damage.lines[5], LineDamageBounds { line: 5, left: 3, right: 3 });
        assert_eq!(term.damage.lines[4], LineDamageBounds { line: 4, left: 3, right: 3 });
        term.damage.reset(num_cols);

        term.move_down(1);
        term.move_down(1);
        assert_eq!(term.damage.lines[4], LineDamageBounds { line: 4, left: 3, right: 3 });
        assert_eq!(term.damage.lines[5], LineDamageBounds { line: 5, left: 3, right: 3 });
        assert_eq!(term.damage.lines[6], LineDamageBounds { line: 6, left: 3, right: 3 });
        term.damage.reset(num_cols);

        term.wrapline();
        assert_eq!(term.damage.lines[6], LineDamageBounds { line: 6, left: 3, right: 3 });
        assert_eq!(term.damage.lines[7], LineDamageBounds { line: 7, left: 0, right: 0 });
        term.move_forward(3);
        term.move_up(1);
        term.damage.reset(num_cols);

        term.linefeed();
        assert_eq!(term.damage.lines[6], LineDamageBounds { line: 6, left: 3, right: 3 });
        assert_eq!(term.damage.lines[7], LineDamageBounds { line: 7, left: 3, right: 3 });
        term.damage.reset(num_cols);

        term.carriage_return();
        assert_eq!(term.damage.lines[7], LineDamageBounds { line: 7, left: 0, right: 3 });
        term.damage.reset(num_cols);

        term.erase_chars(5);
        assert_eq!(term.damage.lines[7], LineDamageBounds { line: 7, left: 0, right: 5 });
        term.damage.reset(num_cols);

        term.delete_chars(3);
        let right = term.columns() - 1;
        assert_eq!(term.damage.lines[7], LineDamageBounds { line: 7, left: 0, right });
        term.move_forward(term.columns());
        term.damage.reset(num_cols);

        term.move_backward_tabs(1);
        assert_eq!(term.damage.lines[7], LineDamageBounds { line: 7, left: 8, right });
        term.save_cursor_position();
        term.goto(1, 1);
        term.damage.reset(num_cols);

        term.restore_cursor_position();
        assert_eq!(term.damage.lines[1], LineDamageBounds { line: 1, left: 1, right: 1 });
        assert_eq!(term.damage.lines[7], LineDamageBounds { line: 7, left: 8, right: 8 });
        term.damage.reset(num_cols);

        term.clear_line(ansi::LineClearMode::All);
        assert_eq!(term.damage.lines[7], LineDamageBounds { line: 7, left: 0, right });
        term.damage.reset(num_cols);

        term.clear_line(ansi::LineClearMode::Left);
        assert_eq!(term.damage.lines[7], LineDamageBounds { line: 7, left: 0, right: 8 });
        term.damage.reset(num_cols);

        term.clear_line(ansi::LineClearMode::Right);
        assert_eq!(term.damage.lines[7], LineDamageBounds { line: 7, left: 8, right });
        term.damage.reset(num_cols);

        term.reverse_index();
        assert_eq!(term.damage.lines[7], LineDamageBounds { line: 7, left: 8, right: 8 });
        assert_eq!(term.damage.lines[6], LineDamageBounds { line: 6, left: 8, right: 8 });
    }

    #[test]
    fn full_damage() {
        let size = TermSize::new(100, 10);
        let mut term = Term::new(Config::default(), &size, VoidListener);

        assert!(term.damage.full);
        for _ in 0..20 {
            term.newline();
        }
        term.reset_damage();

        term.clear_screen(ansi::ClearMode::Above);
        assert!(term.damage.full);
        term.reset_damage();

        term.scroll_display(Scroll::Top);
        assert!(term.damage.full);
        term.reset_damage();

        // Sequential call to scroll display without doing anything shouldn't damage.
        term.scroll_display(Scroll::Top);
        assert!(!term.damage.full);
        term.reset_damage();

        term.set_options(Config::default());
        assert!(term.damage.full);
        term.reset_damage();

        term.scroll_down_relative(Line(5), 2);
        assert!(term.damage.full);
        term.reset_damage();

        term.scroll_up_relative(Line(3), 2);
        assert!(term.damage.full);
        term.reset_damage();

        term.deccolm();
        assert!(term.damage.full);
        term.reset_damage();

        term.decaln();
        assert!(term.damage.full);
        term.reset_damage();

        term.set_mode(NamedMode::Insert.into());
        // Just setting `Insert` mode shouldn't mark terminal as damaged.
        assert!(!term.damage.full);
        term.reset_damage();

        let color_index = 257;
        term.set_color(color_index, Rgb::default());
        assert!(term.damage.full);
        term.reset_damage();

        // Setting the same color once again shouldn't trigger full damage.
        term.set_color(color_index, Rgb::default());
        assert!(!term.damage.full);

        term.reset_color(color_index);
        assert!(term.damage.full);
        term.reset_damage();

        // We shouldn't trigger fully damage when cursor gets update.
        term.set_color(NamedColor::Cursor as usize, Rgb::default());
        assert!(!term.damage.full);

        // However requesting terminal damage should mark terminal as fully damaged in `Insert`
        // mode.
        let _ = term.damage();
        assert!(term.damage.full);
        term.reset_damage();

        term.unset_mode(NamedMode::Insert.into());
        assert!(term.damage.full);
        term.reset_damage();

        // Keep this as a last check, so we don't have to deal with restoring from alt-screen.
        term.swap_alt();
        assert!(term.damage.full);
        term.reset_damage();

        let size = TermSize::new(10, 10);
        term.resize(size);
        assert!(term.damage.full);
    }

    #[test]
    fn window_title() {
        let size = TermSize::new(7, 17);
        let mut term = Term::new(Config::default(), &size, VoidListener);

        // Title None by default.
        assert_eq!(term.title, None);

        // Title can be set.
        term.set_title(Some("Test".into()));
        assert_eq!(term.title, Some("Test".into()));

        // Title can be pushed onto stack.
        term.push_title();
        term.set_title(Some("Next".into()));
        assert_eq!(term.title, Some("Next".into()));
        assert_eq!(term.title_stack.first().unwrap(), &Some("Test".into()));

        // Title can be popped from stack and set as the window title.
        term.pop_title();
        assert_eq!(term.title, Some("Test".into()));
        assert!(term.title_stack.is_empty());

        // Title stack doesn't grow infinitely.
        for _ in 0..4097 {
            term.push_title();
        }
        assert_eq!(term.title_stack.len(), 4096);

        // Title and title stack reset when terminal state is reset.
        term.push_title();
        term.reset_state();
        assert_eq!(term.title, None);
        assert!(term.title_stack.is_empty());

        // Title stack pops back to default.
        term.title = None;
        term.push_title();
        term.set_title(Some("Test".into()));
        term.pop_title();
        assert_eq!(term.title, None);

        // Title can be reset to default.
        term.title = Some("Test".into());
        term.set_title(None);
        assert_eq!(term.title, None);
    }

    #[test]
    fn parse_cargo_version() {
        assert!(version_number(env!("CARGO_PKG_VERSION")) >= 10_01);
        assert_eq!(version_number("0.0.1-dev"), 1);
        assert_eq!(version_number("0.1.2-dev"), 1_02);
        assert_eq!(version_number("1.2.3-dev"), 1_02_03);
        assert_eq!(version_number("999.99.99"), 9_99_99_99);
    }

    // Farhelm patch tests. They run with `cargo test --lib --manifest-path
    // vendor/alacritty_terminal/Cargo.toml` (vendor/README.md), which builds
    // against upstream vte rather than the patched one, so none of them
    // depends on the vte patch. What needs both patches (an OSC 8 the patched
    // parser drops for its length) is tested in `vendor/pair-tests/`.

    /// A terminal of `columns` x `lines` with `history` lines of scrollback,
    /// fed `bytes` through the real parser, the way an embedder drives it.
    fn fed_term(columns: usize, lines: usize, history: usize, bytes: &[u8]) -> Term<VoidListener> {
        let size = TermSize::new(columns, lines);
        let config = Config { scrolling_history: history, ..Config::default() };
        let mut term = Term::new(config, &size, VoidListener);
        let mut parser: ansi::Processor = ansi::Processor::new();
        parser.advance(&mut term, bytes);
        term
    }

    /// Selector sizing must change both the occupied cells and the cursor;
    /// capture text alone omits spacers and would miss the original bug.
    /// A selector that widens into the final pair leaves a pending wrap even
    /// with autowrap off. An unchanged width retains the ordinary base's state.
    #[test]
    fn emoji_selectors_size_cells_and_place_the_cursor() {
        for wrapping in [true, false] {
            let mode = if wrapping { "" } else { "\x1b[?7l" };
            for (base, selector, wide, width) in [
                ('\u{2764}', '\u{fe0f}', true, 2),
                ('\u{231a}', '\u{fe0e}', false, 1),
                ('\u{231a}', '\u{fe0f}', true, 2),
                ('#', '\u{fe0e}', false, 1),
            ] {
                for column in [1, 3] {
                    let bytes = format!("{mode}\x1b[1;{}H{base}{selector}", column + 1);
                    let term = fed_term(5, 3, 0, bytes.as_bytes());
                    let cell = &term.grid()[Line(0)][Column(column)];
                    assert_eq!(cell.c, base, "{bytes:?}");
                    assert_eq!(cell.flags.contains(Flags::WIDE_CHAR), wide, "{bytes:?}");
                    assert_eq!(cell.zerowidth(), Some([selector].as_slice()), "{bytes:?}");
                    assert_eq!(
                        term.grid().cursor.point,
                        Point::new(Line(0), Column(cmp::min(column + width, 4))),
                        "{bytes:?}"
                    );
                    assert_eq!(
                        term.grid().cursor.input_needs_wrap,
                        (wrapping || (base.width() == Some(1) && wide)) && column + width == 5,
                        "{bytes:?}"
                    );
                    assert_eq!(
                        term.grid()[Line(0)][Column(column + 1)]
                            .flags
                            .contains(Flags::WIDE_CHAR_SPACER),
                        wide,
                        "{bytes:?}"
                    );
                }
            }
        }
    }

    /// Formatting inputs Ghostty discards cannot become a selector's stored
    /// predecessor. Include fillers whose unicode-width scalar width is not
    /// zero, and retain ordinary combining/joining suffixes as counterexamples.
    #[test]
    fn emoji_selectors_ignore_discarded_formatting_input() {
        for ignored in ['\u{061c}', '\u{180e}', '\u{200b}', '\u{200f}', '\u{2028}', '\u{202e}',
            '\u{2060}', '\u{3164}', '\u{feff}', '\u{ffa0}', '\u{fff8}', '\u{1bca3}',
            '\u{1d17a}', '\u{e0001}', '\u{e0080}', '\u{e01f0}'] {
            for (base, selector, wide, width) in [('❤', '\u{fe0f}', true, 2), ('⌚', '\u{fe0e}', false, 1)] {
                let bytes = format!("{base}{ignored}{selector}x");
                let term = fed_term(8, 2, 0, bytes.as_bytes());
                let cell = &term.grid()[Line(0)][Column(0)];
                assert_eq!(cell.c, base, "{ignored:?}");
                assert_eq!(cell.zerowidth(), Some([selector].as_slice()), "{ignored:?}");
                assert_eq!(cell.flags.contains(Flags::WIDE_CHAR), wide, "{ignored:?}");
                assert_eq!(term.grid()[Line(0)][Column(width)].c, 'x', "{ignored:?}");
                assert_eq!(term.grid().cursor.point.column, Column(width + 1), "{ignored:?}");
                assert!(!term.input_updates_rep(ignored));
            }
        }
        for retained in ['\u{0301}', '\u{200c}', '\u{200d}'] {
            let bytes = format!("❤{retained}\u{fe0f}x");
            let term = fed_term(8, 2, 0, bytes.as_bytes());
            assert_eq!(term.grid()[Line(0)][Column(0)].zerowidth(), Some([retained].as_slice()));
            assert!(!term.grid()[Line(0)][Column(0)].flags.contains(Flags::WIDE_CHAR));
            assert_eq!(term.grid()[Line(0)][Column(1)].c, 'x');
        }
    }

    /// Retained V/T block a following selector. Printable Kirat occupies its
    /// own cell; zero-width Hangul stays in the base's suffix. Neither lets
    /// the selector reach past the immediate stored predecessor.
    #[test]
    fn emoji_selectors_stop_at_unattached_jamo() {
        assert_eq!('\u{16d67}'.width(), Some(1), "the nonzero-width fixture premise");
        for (base, incoming, selector, wide, width) in [
            ('\u{2764}', '\u{1161}', '\u{fe0f}', false, 1),
            ('\u{2764}', '\u{16d67}', '\u{fe0f}', false, 2),
            ('\u{231a}', '\u{11a8}', '\u{fe0e}', true, 2),
        ] {
            let bytes = format!("{base}{incoming}{selector}x");
            let term = fed_term(8, 2, 0, bytes.as_bytes());
            let cell = &term.grid()[Line(0)][Column(0)];
            assert_eq!(cell.c, base, "{bytes:?}");
            if incoming.width() == Some(0) {
                assert_eq!(cell.zerowidth(), Some([incoming].as_slice()), "{bytes:?}");
            } else {
                assert_eq!(term.grid()[Line(0)][Column(1)].c, incoming, "{bytes:?}");
                assert_eq!(term.grid()[Line(0)][Column(1)].zerowidth(), None, "{bytes:?}");
            }
            assert_eq!(cell.flags.contains(Flags::WIDE_CHAR), wide, "{bytes:?}");
            assert_eq!(term.grid()[Line(0)][Column(1)].flags.contains(Flags::WIDE_CHAR_SPACER), wide);
            assert_eq!(term.grid()[Line(0)][Column(width)].c, 'x', "{bytes:?}");
            assert_eq!(term.grid().cursor.point, Point::new(Line(0), Column(width + 1)));
            assert_eq!(term.input_updates_rep(incoming), incoming.width() != Some(0));
        }
    }

    /// Legal incoming V/T chains extend the stored cluster without another
    /// cell, cursor move or width change. Existing suffixes supply the next
    /// predecessor, including a Kirat V whose scalar width is nonzero.
    #[test]
    fn emoji_jamo_retains_legal_suffix_chains() {
        for (base, suffix) in [
            ('\u{1100}', "\u{1161}\u{11a8}"),
            ('\u{ac00}', "\u{1161}\u{11a8}"),
            ('\u{ac01}', "\u{11a8}"),
            ('\u{1100}', "\u{1161}\u{1162}\u{11a8}\u{11a9}"),
            ('\u{1100}', "\u{16d67}\u{11a8}"),
        ] {
            let mut term = fed_term(8, 2, 0, base.to_string().as_bytes());
            let point = term.grid().cursor.point;
            assert_eq!(point, Point::new(Line(0), Column(2)), "wide base fixture");
            assert!(term.grid()[Line(0)][Column(0)].flags.contains(Flags::WIDE_CHAR));
            let mut parser: ansi::Processor = ansi::Processor::new();
            parser.advance(&mut term, suffix.as_bytes());
            let cell = &term.grid()[Line(0)][Column(0)];
            assert_eq!(cell.c, base);
            assert_eq!(cell.zerowidth().unwrap_or_default(), suffix.chars().collect::<Vec<_>>());
            assert!(cell.flags.contains(Flags::WIDE_CHAR));
            assert!(term.grid()[Line(0)][Column(1)].flags.contains(Flags::WIDE_CHAR_SPACER));
            assert_eq!(term.grid().cursor.point, point);
            assert!(!term.grid().cursor.input_needs_wrap);
        }

        // Ordinary Prepend scalar widths remain alacritty's. Establish the
        // stored predecessor before testing GB9b, rather than requiring a
        // particular scalar width from the standalone crate's Unicode table.
        for incoming in ['\u{1161}', '\u{11a8}'] {
            let mut term = fed_term(8, 2, 0, "a\u{0600}".as_bytes());
            let cursor = term.grid().cursor.point;
            let point = Point::new(cursor.line, cursor.column - 1);
            let before = term.grid()[point].clone();
            let mut marks = before.zerowidth().unwrap_or_default().to_vec();
            assert_eq!(marks.last().copied().unwrap_or(before.c), '\u{0600}');
            term.input(incoming);
            marks.push(incoming);
            let cell = &term.grid()[point];
            assert_eq!(cell.c, before.c);
            assert_eq!(cell.flags, before.flags);
            assert_eq!(cell.zerowidth(), Some(marks.as_slice()));
            assert_eq!(term.grid().cursor.point, cursor);
            assert!(!term.grid().cursor.input_needs_wrap);
        }
    }

    /// Rejected V/T use ordinary scalar storage, including column zero and
    /// pending wrap. A combining mark blocks contextual attachment even when
    /// a legal Hangul base occurs earlier in the cell's suffix.
    #[test]
    fn emoji_jamo_prints_illegal_and_baseless_suffixes() {
        for (bytes, marks) in [
            ("\u{1100}\u{11a8}", "\u{11a8}"),
            ("\u{ac01}\u{1161}", "\u{1161}"),
            ("\u{1100}\u{0301}\u{1161}", "\u{0301}\u{1161}"),
        ] {
            let term = fed_term(8, 2, 0, bytes.as_bytes());
            let cell = &term.grid()[Line(0)][Column(0)];
            assert_eq!(cell.zerowidth().unwrap_or_default(), marks.chars().collect::<Vec<_>>());
            assert!(cell.flags.contains(Flags::WIDE_CHAR));
            assert_eq!(term.grid().cursor.point, Point::new(Line(0), Column(2)));
        }
        for columns in [1, 5] {
            for incoming in ['\u{1161}', '\u{11a8}', '\u{16d67}'] {
                for prefix in ["", "a", "x\x1b[1G"] {
                    let bytes = format!("{prefix}{incoming}");
                    let term = fed_term(columns, 2, 0, bytes.as_bytes());
                    let mut scalar = fed_term(columns, 2, 0, b"");
                    scalar.set_emoji_width(false);
                    let mut parser: ansi::Processor = ansi::Processor::new();
                    parser.advance(&mut scalar, bytes.as_bytes());
                    assert_eq!(term.grid(), scalar.grid(), "{columns}: {bytes:?}");
                }
            }
        }
    }

    /// Frozen replay bypasses the contextual rule, including its REP policy.
    /// Old zero-width Jamo remain suffixes; old printable Kirat V still takes
    /// a cell. Re-enabling the rule does not reinterpret either saved layout.
    #[test]
    fn emoji_jamo_legacy_replay_keeps_scalar_behavior() {
        for incoming in ['\u{1161}', '\u{11a8}', '\u{16d67}'] {
            let mut term = fed_term(8, 2, 0, "\u{2764}".as_bytes());
            assert_eq!(term.input_updates_rep(incoming), incoming.width() != Some(0));
            term.set_emoji_width(false);
            assert!(term.input_updates_rep(incoming));
            Handler::input(&mut term, incoming);
            if incoming.width() == Some(0) {
                assert_eq!(term.grid()[Line(0)][Column(0)].zerowidth(), Some([incoming].as_slice()));
                assert_eq!(term.grid().cursor.point.column, Column(1));
            } else {
                assert_eq!(term.grid()[Line(0)][Column(1)].c, incoming);
                assert_eq!(term.grid().cursor.point.column, Column(2));
            }
            let cursor = term.grid().cursor.point;
            term.set_emoji_width(true);
            assert!(!term.input_updates_rep(incoming));
            assert_eq!(term.grid().cursor.point, cursor);
        }
    }

    /// Eligibility follows the final retained codepoint, so an ordinary
    /// combining mark or an already attached selector rejects another selector.
    /// Ineligible selectors disappear rather than becoming stored marks.
    #[test]
    fn emoji_selector_eligibility_uses_the_stored_predecessor() {
        for (bytes, base, wide, marks) in [
            ("x\u{fe0f}", 'x', false, ""),
            ("\u{2764}\u{301}\u{fe0f}", '\u{2764}', false, "\u{301}"),
            ("\u{2764}\u{fe0f}\u{fe0e}", '\u{2764}', true, "\u{fe0f}"),
            ("\u{231a}\u{fe0e}\u{fe0f}", '\u{231a}', false, "\u{fe0e}"),
            ("\u{231a}\u{fe0f}\u{fe0e}", '\u{231a}', true, "\u{fe0f}"),
            ("#\u{fe0e}\u{fe0f}", '#', false, "\u{fe0e}"),
        ] {
            let term = fed_term(8, 2, 0, bytes.as_bytes());
            let cell = &term.grid()[Line(0)][Column(0)];
            assert_eq!(cell.c, base, "{bytes:?}");
            assert_eq!(cell.flags.contains(Flags::WIDE_CHAR), wide, "{bytes:?}");
            assert_eq!(
                cell.zerowidth().unwrap_or_default(),
                marks.chars().collect::<Vec<_>>(),
                "{bytes:?}"
            );
        }

        for bytes in ["\u{fe0e}", "\u{fe0f}", "\u{2764}\r\u{fe0f}"] {
            let term = fed_term(5, 2, 0, bytes.as_bytes());
            assert_eq!(term.grid().cursor.point, Point::new(Line(0), Column(0)));
            assert!(term.grid()[Line(0)][Column(0)].zerowidth().is_none());
        }
    }

    /// The Unicode width library deliberately leaves these variation bases
    /// wide under FE0E; Ghostty's emoji_vs_base rule narrows every one.
    #[test]
    fn emoji_text_selector_narrows_the_eight_exceptional_bases() {
        for base in [
            '\u{3030}',
            '\u{303d}',
            '\u{3297}',
            '\u{3299}',
            '\u{1f202}',
            '\u{1f21a}',
            '\u{1f22f}',
            '\u{1f237}',
        ] {
            let term = fed_term(5, 2, 0, format!("{base}\u{fe0e}").as_bytes());
            assert_eq!(term.grid()[Line(0)][Column(0)].c, base);
            assert!(!term.grid()[Line(0)][Column(0)].flags.contains(Flags::WIDE_CHAR));
            assert!(!term.grid()[Line(0)][Column(1)].flags.contains(Flags::WIDE_CHAR_SPACER));
            assert_eq!(term.grid().cursor.point, Point::new(Line(0), Column(1)));
        }
    }

    /// A width change is an overwrite, even in insert mode. Its spacer must
    /// also retire an overwritten wide pair, rather than leave an orphan tail.
    #[test]
    fn emoji_selector_overwrites_without_insert_shifting() {
        for (bytes, expected, cursor) in [
            ("abcde\x1b[4h\x1b[1;2H\u{2764}\u{fe0f}", "a\u{2764} cd", 3),
            ("abcde\x1b[4h\x1b[1;2H\u{231a}\u{fe0e}", "a\u{231a} bc", 2),
            ("\u{4e2d}\u{6587}x\x1b[1;2H\u{2764}\u{fe0f}", " \u{2764}  x", 3),
        ] {
            let term = fed_term(5, 3, 0, bytes.as_bytes());
            let row: String = term.grid()[Line(0)][..].iter().map(|cell| cell.c).collect();
            assert_eq!(row, expected, "{bytes:?}");
            assert_eq!(term.grid().cursor.point, Point::new(Line(0), Column(cursor)));
            let flags = &term.grid()[Line(0)][Column(3)].flags;
            assert!(!flags.intersects(Flags::WIDE_CHAR | Flags::WIDE_CHAR_SPACER));
        }
    }

    /// Mid-row sizing preserves the old base's pen and link. A wrapping
    /// widening instead writes the relocated base with the current pen and
    /// link, matching Ghostty c7f68a7 Terminal.zig:2018-2051,2395-2445.
    #[test]
    fn emoji_selector_wrap_uses_the_current_pen() {
        for column in [1, 4] {
            let bytes = format!(
                "\x1b[1;{}H\x1b[32m\x1b]8;id=old;http://old/\x07\u{2764}\x1b[31m\x1b]8;id=new;http://new/\x07\u{fe0f}",
                column + 1
            );
            let term = fed_term(5, 3, 0, bytes.as_bytes());
            let wraps = column == 4;
            let point = if wraps {
                Point::new(Line(1), Column(0))
            } else {
                Point::new(Line(0), Column(column))
            };
            let cell = &term.grid()[point];
            assert_eq!(cell.c, '\u{2764}');
            assert!(cell.flags.contains(Flags::WIDE_CHAR));
            assert_eq!(cell.zerowidth(), Some(['\u{fe0f}'].as_slice()));
            assert_eq!(
                cell.fg,
                Color::Named(if wraps { NamedColor::Red } else { NamedColor::Green })
            );
            assert_eq!(
                cell.hyperlink().unwrap().uri(),
                if wraps { "http://new/" } else { "http://old/" }
            );
            if wraps {
                let head = &term.grid()[Line(0)][Column(4)];
                assert!(head.flags.contains(Flags::LEADING_WIDE_CHAR_SPACER | Flags::WRAPLINE));
                assert_eq!(term.grid().cursor.point, Point::new(Line(1), Column(2)));
            }
        }

        let term = fed_term(5, 3, 0, "\x1b[1;5H\u{231a}\u{fe0e}".as_bytes());
        assert!(
            term.grid()[Line(0)][Column(4)]
                .flags
                .contains(Flags::LEADING_WIDE_CHAR_SPACER | Flags::WRAPLINE)
        );
        assert_eq!(term.grid().cursor.point, Point::new(Line(1), Column(1)));
        assert!(!term.grid()[Line(1)][Column(0)].flags.contains(Flags::WIDE_CHAR));
        assert!(!term.grid().cursor.input_needs_wrap);
    }

    /// With autowrap off the final non-space cell wins the target lookup.
    /// A widening at that final cell is dropped; sizing may still reach the
    /// preceding cell if the final cell is empty under the bounded rule.
    #[test]
    fn emoji_selector_at_the_right_edge_without_autowrap() {
        for (tail, wide) in [('x', false), (' ', true)] {
            let bytes = format!("\x1b[?7l\x1b[1;5H{tail}\x1b[1;4H\u{2764}\u{fe0f}");
            let term = fed_term(5, 3, 0, bytes.as_bytes());
            assert_eq!(term.grid()[Line(0)][Column(3)].flags.contains(Flags::WIDE_CHAR), wide);
            assert_eq!(term.grid().cursor.input_needs_wrap, wide);
            assert_eq!(term.grid().cursor.point, Point::new(Line(0), Column(4)));
        }
        let term = fed_term(5, 3, 0, "\x1b[?7l\x1b[1;5H\u{2764}\u{fe0f}".as_bytes());
        let cell = &term.grid()[Line(0)][Column(4)];
        assert_eq!(cell.c, '\u{2764}');
        assert!(!cell.flags.contains(Flags::WIDE_CHAR));
        assert!(cell.zerowidth().is_none());
    }

    /// These are the two explicitly approved departures from Ghostty, whose
    /// distinction between empty and printed spaces v1 cannot save, and whose
    /// ordinary one-column wide print differs from the existing panic fix.
    /// Reference: Ghostty c7f68a7f48c6a5b357689eb8c2328bc2dab5d8ed,
    /// Terminal.zig:1939-1967 (space) and 2189-2262 (one column).
    #[test]
    fn emoji_selector_keeps_the_two_approved_ghostty_exceptions() {
        for erase in ["", "\x1b[X"] {
            let bytes = format!("\x1b[?7l\x1b[1;5H {erase}\x1b[1;4H\u{2764}\u{fe0f}");
            let term = fed_term(5, 3, 0, bytes.as_bytes());
            assert!(term.grid()[Line(0)][Column(3)].flags.contains(Flags::WIDE_CHAR));
            assert_eq!(term.grid().cursor.point, Point::new(Line(0), Column(4)));
        }
        let term = fed_term(1, 3, 0, "x\u{231a}\u{fe0e}".as_bytes());
        assert_eq!(term.grid()[Line(0)][Column(0)].c, 'x');
        assert_eq!(term.grid()[Line(1)][Column(0)].c, ' ');
        assert_eq!(term.grid().cursor.point, Point::new(Line(0), Column(0)));
        assert!(term.grid().cursor.input_needs_wrap);
        for base in ['\u{2764}', '#'] {
            let term = fed_term(1, 3, 0, format!("{base}\u{fe0f}\u{fe0e}").as_bytes());
            assert_eq!(term.grid()[Line(0)][Column(0)].c, base);
            assert!(term.grid()[Line(0)][Column(0)].zerowidth().is_none());
        }
    }

    /// Exhausted extra storage drops a selector's bytes, not its layout
    /// effect. The next selector then sees the still-unselected base.
    #[test]
    fn emoji_selector_layout_survives_the_extra_storage_cap() {
        let mut term = fed_term(5, 2, 0, "\u{2764}".as_bytes());
        // Hold one bounded charge rather than filling hundreds of thousands
        // of grid cells; the terminal's public factory is the cap oracle.
        let link = term
            .extra_storage
            .link(ansi::Hyperlink {
                id: Some(String::new()),
                uri: "u".repeat(MAX_EXTRA_STORAGE_BYTES - HYPERLINK_COST - CELL_EXTRA_COST),
            })
            .expect("the fixture's link fits");
        let mut filler = Cell::default();
        term.extra_storage.push_zerowidth(&mut filler, '\u{301}');
        assert_eq!(term.extra_storage.used(), MAX_EXTRA_STORAGE_BYTES);
        Handler::input(&mut term, '\u{fe0f}');
        assert!(term.grid()[Line(0)][Column(0)].flags.contains(Flags::WIDE_CHAR));
        assert!(term.grid()[Line(0)][Column(0)].zerowidth().is_none());
        assert_eq!(term.grid().cursor.point, Point::new(Line(0), Column(2)));
        Handler::input(&mut term, '\u{fe0e}');
        assert!(!term.grid()[Line(0)][Column(0)].flags.contains(Flags::WIDE_CHAR));
        assert_eq!(term.grid().cursor.point, Point::new(Line(0), Column(1)));
        assert_eq!(term.extra_storage.used(), MAX_EXTRA_STORAGE_BYTES);
        drop((link, filler));
    }

    /// Frozen replay keeps both old selector attachment and old REP policy.
    /// Switching live behavior back on must not resize already painted cells.
    /// Direct repeated selector input also models a restored selector REP
    /// register without depending on the separately patched parser.
    #[test]
    fn emoji_selector_legacy_switch_and_rep_policy() {
        let mut term = fed_term(8, 2, 0, "\u{2764}".as_bytes());
        assert!(!term.input_updates_rep('\u{fe0f}'));
        assert!(!term.input_updates_rep('\u{fe0e}'));
        assert!(!term.input_updates_rep('\u{301}'));
        assert!(term.input_updates_rep('x'));
        Handler::input(&mut term, '\u{fe0f}');
        Handler::input(&mut term, '\u{fe0f}');
        assert_eq!(term.grid()[Line(0)][Column(0)].zerowidth(), Some(['\u{fe0f}'].as_slice()));
        assert_eq!(term.grid().cursor.point, Point::new(Line(0), Column(2)));

        let mut term = fed_term(8, 2, 0, "\u{2764}".as_bytes());
        term.set_emoji_width(false);
        for c in ['\u{fe0f}', '\u{301}', '\u{7f}', '\u{85}'] {
            assert!(term.input_updates_rep(c));
        }
        Handler::input(&mut term, '\u{fe0f}');
        assert!(!term.grid()[Line(0)][Column(0)].flags.contains(Flags::WIDE_CHAR));
        assert_eq!(term.grid().cursor.point, Point::new(Line(0), Column(1)));
        term.set_emoji_width(true);
        assert!(!term.grid()[Line(0)][Column(0)].flags.contains(Flags::WIDE_CHAR));
        Handler::input(&mut term, '\u{fe0e}');
        assert_eq!(term.grid()[Line(0)][Column(0)].zerowidth(), Some(['\u{fe0f}'].as_slice()));

        let mut term = fed_term(8, 2, 0, "\u{231a}".as_bytes());
        term.set_emoji_width(false);
        Handler::input(&mut term, '\u{fe0e}');
        assert!(term.grid()[Line(0)][Column(0)].flags.contains(Flags::WIDE_CHAR));
        assert_eq!(term.grid().cursor.point, Point::new(Line(0), Column(2)));
    }

    /// Spec: on a grid one column wide, a wide character is dropped without
    /// moving the cursor, the narrow text around it is printed as usual,
    /// and a resize to one column of a grid holding wide characters keeps
    /// working.
    ///
    /// Why: a terminal may be one column wide, and upstream indexes the wide
    /// character's spacer cell past the end of the row, a panic any program
    /// could trigger by printing; its reflow to one column moved a wide
    /// character from row to row forever, allocating as it went.
    #[test]
    fn a_one_column_grid_drops_wide_characters() {
        // (mode setup, the column's text from the top line down)
        let cases = [("", "ab "), ("\x1b[?7l", "b  ")];
        for (setup, expected) in cases {
            let term = fed_term(1, 3, 0, format!("{setup}a\u{4e2d}b").as_bytes());
            let column: String = (0..3).map(|line| term.grid()[Line(line)][Column(0)].c).collect();
            assert_eq!(column, expected, "{setup:?}");
            let wide = cell::Flags::WIDE_CHAR
                | cell::Flags::WIDE_CHAR_SPACER
                | cell::Flags::LEADING_WIDE_CHAR_SPACER;
            for line in 0..3 {
                assert!(!term.grid()[Line(line)][Column(0)].flags.intersects(wide), "{setup:?}");
            }
        }

        // On its own thread with a time limit: if the reflow fix regresses,
        // the reflow allocates rows without end, and the test fails after 10
        // seconds rather than running until memory runs out. That bounds time,
        // not memory (about 1 GB allocated by then in a debug build). The
        // thread outlives a timeout, but the test binary ends soon after.
        let (done, finished) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut term = fed_term(4, 3, 10, "\u{4e2d}\u{4e2d}\r\nx\u{4e2d}".as_bytes());
            term.resize(TermSize::new(1, 3));
            let mut parser: ansi::Processor = ansi::Processor::new();
            parser.advance(&mut term, "\u{4e2d}y".as_bytes());
            term.resize(TermSize::new(4, 3));
            parser.advance(&mut term, "\u{4e2d}".as_bytes());
            let _ = done.send(());
        });
        finished
            .recv_timeout(std::time::Duration::from_secs(10))
            .expect("resizing to one column panicked or ran past 10 s (the reflow fix)");
    }

    /// Spec: `CSI 1 J` (erase above) with the cursor on the second line
    /// erases the whole first line and the second up to the cursor, as it does
    /// from any later line.
    ///
    /// Why: upstream skipped the first line in exactly this case, leaving
    /// text on screen that xterm (`ClearAbove`), tmux
    /// (`screen_write_clearstartofscreen`) and xterm.js erase; Farhelm reads
    /// agents' screens from this grid.
    #[test]
    fn erase_above_from_the_second_line_clears_the_first() {
        let term = fed_term(4, 3, 0, b"abcd\r\nefgh\r\nijkl\x1b[2;2H\x1b[1J");
        let row = |line: i32| -> String {
            term.grid()[Line(line)][..].iter().map(|cell| cell.c).collect()
        };
        assert_eq!(row(0), "    ");
        assert_eq!(row(1), "  gh");
        assert_eq!(row(2), "ijkl");
    }

    /// Spec: `CSI J` (erase below) with a wrap pending leaves the last column
    /// of the cursor's line and erases every line below; without one it
    /// erases from the cursor's column. A wrap is pending only when the last
    /// column was written with autowrap on, whatever autowrap is when the
    /// erase comes.
    ///
    /// Why: the cursor is logically past the last column then, as erasing the
    /// line to the right already assumed; upstream erased the last character
    /// a program had just written, which tmux
    /// (`screen_write_clearendofscreen`, which keeps it when `cx == sx`) and
    /// xterm.js keep. tmux's cursor is past the column only if the character
    /// was written with autowrap on (`screen_write_cell`), and changing
    /// autowrap later does not move it. xterm erases it in every case
    /// (`ClearRight` from `cur_col`), as it does for `CSI K`.
    #[test]
    fn erase_below_with_a_wrap_pending_keeps_the_last_column() {
        // (output, the first row after it)
        let cases: [(&[u8], &str); 6] = [
            (b"\x1b[2;1Hzzzz\x1b[1;1Habcd\x1b[J", "abcd"),
            (b"abcd\x1b[1;4H\x1b[J", "abc "),
            // Written with autowrap off: the cursor is on the last column.
            (b"\x1b[?7labcd\x1b[J\x1b[?7h", "abc "),
            // Written with autowrap off, then autowrap on: still on it.
            (b"\x1b[?7labcd\x1b[?7h\x1b[J", "abc "),
            // Written with autowrap on, then autowrap off: still past it.
            (b"abcd\x1b[?7l\x1b[J\x1b[?7h", "abcd"),
            // A wide character dropped there moves nothing: still past it.
            (b"abcd\x1b[?7l\xe4\xb8\x80\x1b[?7h\x1b[J", "abcd"),
        ];
        for (bytes, first) in cases {
            let term = fed_term(4, 2, 0, bytes);
            let row: String = term.grid()[Line(0)][..].iter().map(|cell| cell.c).collect();
            assert_eq!(row, first, "{:?}", String::from_utf8_lossy(bytes));
        }
        let term = fed_term(4, 2, 0, b"\x1b[2;1Hzzzz\x1b[1;1Habcd\x1b[J");
        let second: String = term.grid()[Line(1)][..].iter().map(|cell| cell.c).collect();
        assert_eq!(second, "    ");
    }

    /// Spec: with autowrap off, writing the last column raises no wrap flag:
    /// the cursor stays on that column, `CSI K` erases it, the next
    /// character overwrites it (at the bottom right too, without scrolling)
    /// even if autowrap is on by then, a tab leaves the cursor there, and a
    /// resize keeps the cursor on it. A wide character that does not fit
    /// before the last column with autowrap off is dropped without raising
    /// the flag, and leaves a flag raised earlier with autowrap on. With
    /// autowrap on, the flag is raised as upstream raises it.
    ///
    /// Why: the crate documents the flag as "the next call to input will
    /// need to first handle wrapping", which never happens with autowrap off;
    /// upstream raised it anyway, so every reader of the flag took a cursor
    /// on the last column for one past it. tmux keeps the cursor on the last
    /// column when it is written with autowrap off (`screen_write_cell`),
    /// erases it there (`screen_write_clearendofline` skips only when
    /// `cx > sx - 1`), writes the next character in place (it wraps only
    /// for `cx > sx - width`), and changing autowrap later does not move the
    /// cursor (`input.c`, the DECAWM cases only flip the mode). Farhelm
    /// reads agents' screens from this grid.
    #[test]
    fn writing_the_last_column_with_autowrap_off_raises_no_wrap() {
        let rows = |term: &Term<VoidListener>| -> Vec<String> {
            (0..term.screen_lines() as i32)
                .map(|line| term.grid()[Line(line)][..].iter().map(|cell| cell.c).collect())
                .collect()
        };
        let cursor = |term: &Term<VoidListener>| {
            let cursor = &term.grid().cursor;
            (cursor.point.line.0, cursor.point.column.0, cursor.input_needs_wrap)
        };
        // (output on a 4x2 screen, the rows after it, line, column, pending)
        let cases: [(&[u8], [&str; 2], (i32, usize, bool)); 11] = [
            (b"abcd\x1b[K", ["abcd", "    "], (0, 3, true)),
            (b"\x1b[?7labcd\x1b[K\x1b[?7h", ["abc ", "    "], (0, 3, false)),
            (b"\x1b[?7labcd\x1b[?7h\x1b[K", ["abc ", "    "], (0, 3, false)),
            (b"abcd\x1b[?7l\x1b[K\x1b[?7h", ["abcd", "    "], (0, 3, true)),
            (b"abcd\x1b[?7l\xe4\xb8\x80\x1b[K\x1b[?7h", ["abcd", "    "], (0, 3, true)),
            // A wide character dropped with autowrap off and nothing pending
            // raises no flag either (upstream raised it here).
            (b"\x1b[?7labc\xe4\xb8\x80\x1b[?7hx", ["abcx", "    "], (0, 3, true)),
            (b"\x1b[?7labcd\xe4\xb8\x80\x1b[K\x1b[?7h", ["abc ", "    "], (0, 3, false)),
            (b"\x1b[?7labcd\x1b[?7hx", ["abcx", "    "], (0, 3, true)),
            (b"\x1b[2;1Hwxyz\x1b[1;1H\x1b[?7l\x1b[2;4Hq\x1b[?7hr", ["    ", "wxyr"], (1, 3, true)),
            (b"abcdx", ["abcd", "x   "], (1, 1, false)),
            (b"\x1b[?7labcd\x1b[?7h\tx", ["abcx", "    "], (0, 3, true)),
        ];
        for (bytes, expected, at) in cases {
            let term = fed_term(4, 2, 0, bytes);
            assert_eq!(rows(&term), expected, "{:?}", String::from_utf8_lossy(bytes));
            assert_eq!(cursor(&term), at, "{:?}", String::from_utf8_lossy(bytes));
        }

        // A resize keeps a cursor left on the last column there.
        let mut term = fed_term(4, 2, 0, b"\x1b[?7labcd\x1b[?7h");
        term.resize(TermSize::new(6, 2));
        assert_eq!(cursor(&term), (0, 3, false));
    }

    /// Spec: CUU, CUD, CNL and CPL stop at the scroll region's margin in the
    /// direction of travel when the cursor starts inside the region or beyond
    /// that margin's far side, and at the screen's edge otherwise; in origin
    /// mode they move relative to where the cursor is; a count far past the
    /// screen's height stops at the edge.
    ///
    /// Why: that is what xterm (`CursorUp`, `CursorDown`) and tmux
    /// (`screen_write_cursorup`, `screen_write_cursordown`) do, so programs
    /// that move relative to the cursor inside a scroll region draw in the
    /// right place; upstream ignored the margins, and in origin mode added the
    /// region's offset to an absolute line (vendor/README.md).
    #[test]
    fn relative_vertical_moves_stop_at_the_scroll_margins() {
        // (output on a 4x6 screen with lines 2 to 4 as the region, cursor
        // line and column after it, counted from 0)
        let cases: [(&[u8], i32, usize); 8] = [
            (b"\x1b[3;2H\x1b[9A", 1, 1),
            (b"\x1b[3;2H\x1b[9B", 3, 1),
            (b"\x1b[1;2H\x1b[9B", 3, 1),
            (b"\x1b[6;2H\x1b[9A", 1, 1),
            (b"\x1b[1;2H\x1b[9A", 0, 1),
            (b"\x1b[6;2H\x1b[9B", 5, 1),
            (b"\x1b[3;2H\x1b[9E", 3, 0),
            (b"\x1b[3;2H\x1b[9F", 1, 0),
        ];
        for (moves, line, column) in cases {
            let mut bytes = b"\x1b[2;4r".to_vec();
            bytes.extend_from_slice(moves);
            let term = fed_term(4, 6, 0, &bytes);
            let point = term.grid().cursor.point;
            assert_eq!((point.line, point.column), (Line(line), Column(column)), "{moves:?}");
        }
        let term = fed_term(4, 6, 0, b"\x1b[2;4r\x1b[?6h\x1b[1B");
        assert_eq!(term.grid().cursor.point.line, Line(2));

        // Through the handler directly, a count far past the screen's height
        // stops at the edge rather than overflowing the line.
        let mut term = fed_term(4, 6, 0, b"\x1b[6;1H");
        Handler::move_down(&mut term, usize::MAX);
        assert_eq!(term.grid().cursor.point.line, Line(5));
        Handler::move_up(&mut term, usize::MAX);
        assert_eq!(term.grid().cursor.point.line, Line(0));
    }

    /// Spec: CHA (`CSI Ps G`) in origin mode moves the cursor along its own
    /// line.
    ///
    /// Why: upstream's `goto_col` passed the cursor's absolute line to
    /// `goto`, which in origin mode adds the region's offset again, so CHA
    /// moved the cursor down; xterm (`CASE_HPA` with `CursorRow`) and tmux
    /// (`INPUT_CSI_HPA`, which leaves the line alone) keep it on its line.
    #[test]
    fn cha_in_origin_mode_keeps_the_line() {
        let term = fed_term(4, 6, 0, b"\x1b[2;4r\x1b[?6h\x1b[2;1H\x1b[3G");
        let point = term.grid().cursor.point;
        assert_eq!((point.line, point.column), (Line(2), Column(2)));
    }

    /// Spec: resetting origin mode (`CSI ? 6 l`) homes the cursor to the
    /// screen's top left.
    ///
    /// Why: setting it homes the cursor and resetting it did not; xterm
    /// (`srm_DECOM` in `dpmodes`) and tmux (`input_csi_dispatch_rm_private`,
    /// mode 6) home it both ways.
    #[test]
    fn resetting_origin_mode_homes_the_cursor() {
        let term = fed_term(4, 6, 0, b"\x1b[2;4r\x1b[?6h\x1b[2;2H\x1b[?6l");
        let point = term.grid().cursor.point;
        assert_eq!((point.line, point.column), (Line(0), Column(0)));
    }

    /// Spec: `CSI Ps P` (DCH) removes the character under the cursor and those
    /// after it, moves the rest of the line left and leaves blanks at the right
    /// edge. A count past the right edge removes only what is left on the line.
    ///
    /// Why: xterm (`DeleteChar`) and tmux (`screen_write_deletecharacter`) cap
    /// the count at the columns from the cursor to the edge. Upstream capped it
    /// at the row's width, so the excess wiped text before the cursor
    /// (vendor/README.md).
    #[test]
    fn deleting_past_the_edge_keeps_the_text_before_the_cursor() {
        // (cursor column counted from 1, count, the row of `abcdefghij` after)
        let cases = [
            (9, 1, "abcdefghj "),
            (9, 2, "abcdefgh  "),
            (9, 5, "abcdefgh  "),
            (9, 9999, "abcdefgh  "),
            (10, 5, "abcdefghi "),
            (1, 9999, "          "),
        ];
        for (column, count, expected) in cases {
            let bytes = format!("abcdefghij\x1b[1;{column}H\x1b[{count}P");
            let term = fed_term(10, 1, 0, bytes.as_bytes());
            let row: String = term.grid()[Line(0)][..].iter().map(|cell| cell.c).collect();
            assert_eq!(row, expected, "{count} from column {column}");
        }
    }

    /// Spec: setting the UTF-8 (1005) and SGR (1006) mouse encodings, in
    /// either order, leaves both set, and resetting one leaves the other.
    ///
    /// Why: tmux keeps the two separately and encodes with SGR whenever 1006
    /// is set, and xterm.js ignores 1005, so 1006 stays in force there too;
    /// upstream's "set one, reset the other" gave a program that sets 1006
    /// and then 1005 UTF-8 coordinates instead.
    #[test]
    fn utf8_and_sgr_mouse_encodings_are_independent() {
        let both = TermMode::UTF8_MOUSE | TermMode::SGR_MOUSE;
        let sets: [&[u8]; 3] =
            [b"\x1b[?1006h\x1b[?1005h", b"\x1b[?1005h\x1b[?1006h", b"\x1b[?1005;1006h"];
        for bytes in sets {
            let term = fed_term(4, 2, 0, bytes);
            assert!(term.mode().contains(both), "after {bytes:?}");
        }
        let term = fed_term(4, 2, 0, b"\x1b[?1005h\x1b[?1006h\x1b[?1005l");
        assert!(term.mode().contains(TermMode::SGR_MOUSE));
        assert!(!term.mode().contains(TermMode::UTF8_MOUSE));
        let term = fed_term(4, 2, 0, b"\x1b[?1005h\x1b[?1006h\x1b[?1006l");
        assert!(term.mode().contains(TermMode::UTF8_MOUSE));
        assert!(!term.mode().contains(TermMode::SGR_MOUSE));
    }

    /// Spec: a cell keeps the first `MAX_ZEROWIDTH_CHARS` zero-width
    /// characters printed onto it, in order, and drops the rest; the next
    /// printable character still goes to the next cell.
    ///
    /// Why: without the cap one cell grows by four bytes per combining mark
    /// for as long as a program keeps sending them.
    #[test]
    fn zerowidth_characters_per_cell_are_capped() {
        let mut input = "e".to_owned();
        for _ in 0..1000 {
            input.push('\u{301}');
        }
        input.push('x');
        let term = fed_term(10, 2, 0, input.as_bytes());

        let base = &term.grid()[Line(0)][Column(0)];
        assert_eq!(base.c, 'e');
        assert_eq!(base.zerowidth(), Some(&['\u{301}'; cell::MAX_ZEROWIDTH_CHARS][..]));
        assert_eq!(term.grid()[Line(0)][Column(1)].c, 'x');
    }

    /// Spec: an OSC 8 hyperlink whose URI is at most `MAX_HYPERLINK_URI_BYTES`
    /// and whose `id` is at most `MAX_HYPERLINK_ID_BYTES` applies to the text
    /// after it; one over either limit ends the active hyperlink, so the text
    /// after it is unlinked rather than attributed to the previous link.
    ///
    /// Why: every cell holds its hyperlink, so the URI's length multiplies into
    /// the grid's memory; and keeping the previous link active instead would
    /// point text at a URI it never had.
    #[test]
    fn hyperlink_uri_and_id_lengths_are_capped() {
        let uri_at = format!("http://e/{}", "u".repeat(MAX_HYPERLINK_URI_BYTES - 9));
        let uri_over = format!("{uri_at}u");
        let id_at = "i".repeat(MAX_HYPERLINK_ID_BYTES);
        let id_over = format!("{id_at}i");

        // (OSC 8 parameters, URI, whether the cell printed after it is linked)
        let cases = [
            (String::new(), &uri_at, true),
            (String::new(), &uri_over, false),
            (format!("id={id_at}"), &uri_at, true),
            (format!("id={id_over}"), &uri_at, false),
        ];
        for (params, uri, linked) in cases {
            let input = format!("\x1b]8;;http://prev\x07a\x1b]8;{params};{uri}\x07b");
            let term = fed_term(10, 2, 0, input.as_bytes());

            let prev = term.grid()[Line(0)][Column(0)].hyperlink().expect("first link applies");
            assert_eq!(prev.uri(), "http://prev");
            let cell = term.grid()[Line(0)][Column(1)].hyperlink();
            assert_eq!(cell.as_ref().map(|link| link.uri()), linked.then_some(uri.as_str()));
        }
    }

    /// Spec: an OSC 8 with the active link's explicit `id` and URI continues
    /// that link, so the cells on both sides of it share one cell extra; an
    /// OSC 8 with no `id`, or with another `id` or URI, starts a new link even
    /// when an equal-looking one is active.
    ///
    /// Why: sharing is what keeps a program that repeats one link before
    /// every character from costing a URI allocation per cell, and it must
    /// not merge links that upstream (and xterm.js) keep apart, which would
    /// change what a hover highlights.
    #[test]
    fn repeated_hyperlink_is_shared() {
        let a = "\x1b]8;id=a;http://e/\x07";
        // (the OSC 8 sent before each of two cells, whether the cells share it)
        let cases = [
            (a, a, true),
            ("\x1b]8;;http://e/\x07", "\x1b]8;;http://e/\x07", false),
            (a, "\x1b]8;id=b;http://e/\x07", false),
            (a, "\x1b]8;id=a;http://f/\x07", false),
        ];
        for (first, second, shared) in cases {
            let term = fed_term(10, 2, 0, format!("{first}x{second}y").as_bytes());

            let cells = [&term.grid()[Line(0)][Column(0)], &term.grid()[Line(0)][Column(1)]];
            let [x, y] = cells.map(|cell| cell.extra.as_ref().expect("cell is linked"));
            assert_eq!(Arc::ptr_eq(x, y), shared, "{first:?} then {second:?}");
            let links = cells.map(|cell| cell.hyperlink().expect("cell is linked"));
            assert_eq!(links[0] == links[1], shared, "{first:?} then {second:?}");
        }
    }

    /// Spec: hyperlinks are made only while the terminal's extra storage has
    /// room for one and the cell extra that carries it (its `id` and URI
    /// lengths plus `HYPERLINK_COST`, and `CELL_EXTRA_COST`), up to
    /// `MAX_EXTRA_STORAGE_BYTES`; an OSC 8 past that ends the active link, and
    /// the text after it is unlinked. Clearing the cells that hold links gives
    /// their storage back, and links attach again.
    ///
    /// Why: the length caps bound one link, but a program that starts a new
    /// link before every character would still give every cell its own,
    /// several gigabytes over a full scrollback.
    #[test]
    fn hyperlinks_are_bounded_by_the_extra_storage() {
        let uri = format!("http://e/{}", "u".repeat(MAX_HYPERLINK_URI_BYTES - 9));
        let cost = |id: &str| id.len() + uri.len() + HYPERLINK_COST + CELL_EXTRA_COST;
        let fits = MAX_EXTRA_STORAGE_BYTES / cost("00000");
        let mut input = String::new();
        for n in 0..fits + 10 {
            input.push_str(&format!("\x1b]8;id={n:05};{uri}\x1b\\x"));
        }
        let lines = (fits + 10).div_ceil(100);
        let mut term = fed_term(100, lines, 0, input.as_bytes());

        // Every link and its extra cost the same, so exactly the first `fits`
        // are made.
        let linked = (0..fits + 10)
            .map(|n| Point::new(Line((n / 100) as i32), Column(n % 100)))
            .map(|point| term.grid()[point].hyperlink().is_some())
            .collect::<Vec<_>>();
        assert!(linked[..fits].iter().all(|&linked| linked));
        assert!(linked[fits..].iter().all(|&linked| !linked));
        assert_eq!(term.extra_storage().used(), fits * cost("00000"));

        let mut parser: ansi::Processor = ansi::Processor::new();
        parser.advance(&mut term, b"\x1b[H\x1b[2J");
        assert_eq!(term.extra_storage().used(), 0, "clearing gives the storage back");
        parser.advance(&mut term, format!("\x1b]8;id=new;{uri}\x1b\\y").as_bytes());
        let link = term.grid()[Line(0)][Column(0)].hyperlink().expect("links attach again");
        assert_eq!(link.id(), "new");
        drop(link);
        assert_eq!(term.extra_storage().used(), cost("new"));
    }

    /// Spec: a combining character, or an underline color, that needs a cell
    /// extra the storage has no room for (`MAX_EXTRA_STORAGE_BYTES`, each
    /// extra costing `CELL_EXTRA_COST`) is dropped, the color falling back to
    /// the default; the cells before keep theirs, and clearing them makes
    /// room again.
    ///
    /// Why: a combining mark or an underline color varied before every
    /// character gives every cell an extra of its own, about 390 MiB over a
    /// full scrollback, which one terminal must not be able to make the shared
    /// supervisor hold.
    #[test]
    fn combining_characters_and_underline_colors_are_bounded() {
        let fits = MAX_EXTRA_STORAGE_BYTES / CELL_EXTRA_COST;
        let cells = fits + 10;
        let lines = cells.div_ceil(1000);
        let column = |n: usize| Point::new(Line((n / 1000) as i32), Column(n % 1000));

        let term = fed_term(1000, lines, 0, "e\u{301}".repeat(cells).as_bytes());
        let marked = |term: &Term<VoidListener>, n| term.grid()[column(n)].zerowidth().is_some();
        assert!((0..fits).all(|n| marked(&term, n)));
        assert!((fits..cells).all(|n| !marked(&term, n)));
        assert_eq!(term.extra_storage().used(), fits * CELL_EXTRA_COST);

        let colors: String = (0..cells).map(|n| format!("\x1b[58;5;{}mx", n % 256)).collect();
        let mut term = fed_term(1000, lines, 0, colors.as_bytes());
        let colored = |term: &Term<VoidListener>, n| term.grid()[column(n)].underline_color();
        assert!((0..fits).all(|n| colored(&term, n) == Some(Color::Indexed((n % 256) as u8))));
        assert!((fits + 1..cells).all(|n| colored(&term, n).is_none()));
        assert!(term.extra_storage().used() <= MAX_EXTRA_STORAGE_BYTES);

        let mut parser: ansi::Processor = ansi::Processor::new();
        parser.advance(&mut term, b"\x1b[0m\x1b[H\x1b[2J\x1b[58;5;7mz");
        assert_eq!(colored(&term, 0), Some(Color::Indexed(7)));
        assert_eq!(term.extra_storage().used(), CELL_EXTRA_COST);
    }

    /// Spec: setting a cell's underline color or hyperlink to the value it
    /// has already leaves its extra as it is, rather than copying it.
    ///
    /// Why: the cursor template's extra is shared with every cell printed
    /// from it, so a program that repeats `SGR 59` (or `SGR 0`) before every
    /// character while a link is active made a copy for every cell, past any
    /// check for room.
    #[test]
    fn repeating_an_unchanged_attribute_copies_nothing() {
        let input = format!("\x1b]8;id=a;http://e/\x1b\\{}", "\x1b[59m\x1b[0mx".repeat(1000));
        let term = fed_term(100, 20, 0, input.as_bytes());
        let one = "a".len() + "http://e/".len() + HYPERLINK_COST + CELL_EXTRA_COST;
        assert_eq!(term.extra_storage().used(), one);
    }

    /// Spec: restoring a saved cursor whose template's extra is shared with
    /// the cells printed from it, then removing an attribute from it, never
    /// takes the extra storage past `MAX_EXTRA_STORAGE_BYTES`: once the
    /// storage is full, the removal drops the template's whole extra.
    ///
    /// Why: each removal copies the shared extra, and a program repeating
    /// `ESC 8`, `SGR 59`, print once per cell would otherwise give every cell
    /// its own extra past any check (a review measured 122 MiB after 4,000
    /// rows, growing linearly), the unbounded growth the storage exists to
    /// prevent.
    #[test]
    fn restoring_a_saved_cursor_cannot_grow_the_storage_past_the_limit() {
        let start = "\x1b]8;id=keep;http://k/\x1b\\\x1b[58;5;3m\x1b7\x1b[59m\x1b]8;;\x1b\\";
        let row: String =
            (1..=200).map(|column| format!("\x1b8\x1b[60;{column}H\x1b[59mx")).collect();
        let mut input = start.to_owned();
        let rows = MAX_EXTRA_STORAGE_BYTES / CELL_EXTRA_COST / 200 + 100;
        for _ in 0..rows {
            input.push_str(&row);
            input.push_str("\x1b[60;1H\n");
        }
        let term = fed_term(200, 60, rows, input.as_bytes());
        assert!(term.extra_storage().used() <= MAX_EXTRA_STORAGE_BYTES);
        assert!(
            term.extra_storage().used() > MAX_EXTRA_STORAGE_BYTES - 200 * CELL_EXTRA_COST,
            "the loop filled the storage"
        );
    }

    /// Spec: an alternate screen (which resizes without reflowing) cleared
    /// with a background color, narrowed and widened again, and cleared with
    /// the default background holds no cell of the old color.
    ///
    /// Why: a row reset skips the cells from `occ` on when its last cell has
    /// the template's background, and growing a row used to append default
    /// cells without counting the old ones, so the second clear left them
    /// colored. Besides showing stale color, that made a terminal's state
    /// depend on how its rows came to be, which a snapshot cannot reproduce.
    #[test]
    fn clearing_after_a_resize_clears_every_cell() {
        let mut term = fed_term(10, 3, 0, b"\x1b[?1049h\x1b[44m\x1b[2J");
        term.resize(TermSize::new(4, 3));
        term.resize(TermSize::new(10, 3));
        let mut parser: ansi::Processor = ansi::Processor::new();
        parser.advance(&mut term, b"\x1b[0m\x1b[2J");
        for line in 0..3 {
            for column in 0..10 {
                let cell = &term.grid()[Line(line)][Column(column)];
                assert_eq!(cell.bg, Color::Named(NamedColor::Background), "{line},{column}");
            }
        }
    }

    /// Spec: a window title longer than `MAX_TITLE_BYTES` is cut to the
    /// longest prefix that fits and ends on a character boundary; the title
    /// stack keeps the cut title, and the `Event::Title` the listener gets
    /// holds no more than the limit, in length or in capacity.
    ///
    /// Why: the parser accepts OSC payloads of up to 10 MiB for clipboard
    /// writes, and the title stack holds 4096 entries, so uncut titles would
    /// let one program pin tens of gigabytes; and a listener that keeps the
    /// latest title would still hold the whole payload's allocation if only
    /// the length were cut.
    #[test]
    fn title_length_is_capped() {
        use std::cell::RefCell;
        use std::rc::Rc;

        /// Keeps the length and capacity of every title sent to it.
        #[derive(Clone, Default)]
        struct Titles(Rc<RefCell<Vec<(usize, usize)>>>);

        impl EventListener for Titles {
            fn send_event(&self, event: Event) {
                if let Event::Title(title) = event {
                    self.0.borrow_mut().push((title.len(), title.capacity()));
                }
            }
        }

        // Two-byte characters with one leading ASCII byte, so that the limit
        // falls in the middle of a character.
        let long = format!("x{}", "é".repeat(MAX_TITLE_BYTES));
        let input = format!("\x1b]2;{long}\x07\x1b[22t");
        let titles = Titles::default();
        let mut term = Term::new(Config::default(), &TermSize::new(10, 2), titles.clone());
        let mut parser: ansi::Processor = ansi::Processor::new();
        parser.advance(&mut term, input.as_bytes());

        let title = term.title().expect("title set");
        assert_eq!(title.len(), MAX_TITLE_BYTES - 1);
        assert!(long.starts_with(title));
        assert_eq!(term.title_stack(), [Some(title.to_owned())]);
        let events = titles.0.borrow().clone();
        assert_eq!(events.len(), 1, "title events: {events:?}");
        let (len, capacity) = events[0];
        assert_eq!(len, MAX_TITLE_BYTES - 1);
        assert!(capacity <= MAX_TITLE_BYTES, "the event's title keeps {capacity} bytes");

        // A title at the limit is kept whole.
        let exact = "t".repeat(MAX_TITLE_BYTES);
        let term = fed_term(10, 2, 0, format!("\x1b]2;{exact}\x07").as_bytes());
        assert_eq!(term.title(), Some(exact.as_str()));
    }

    /// Spec: `lines_scrolled_into_history` counts each line that scrolls off
    /// the top of the primary screen, keeps counting once history is full, and
    /// ignores scrolling inside a region that does not start at the top and
    /// everything on the alternate screen; `history_clears` counts `CSI 3 J`
    /// erasing history, and neither count goes down.
    ///
    /// Why: the grid stream sends history as appended ranges sized by the
    /// first count and resynchronizes on the second; a miscount sends the
    /// viewer wrong or duplicate history lines.
    #[test]
    fn history_counters() {
        // Five lines: the first four newlines move the cursor down, the
        // remaining sixteen each push one line into a three-line history.
        let mut term = fed_term(10, 5, 3, &[b'\n'; 20]);
        assert_eq!(term.grid().lines_scrolled_into_history(), 16);
        assert_eq!(term.grid().history_size(), 3);

        let mut parser: ansi::Processor = ansi::Processor::new();

        // A scroll region that leaves the top line out keeps lines on screen.
        // The marker printed on the region's last line moving up three lines
        // shows that the region did scroll.
        parser.advance(&mut term, b"\x1b[2;5r\x1b[5;1HR\n\n\n\x1b[r");
        assert_eq!(term.grid()[Line(1)][Column(0)].c, 'R');
        assert_eq!(term.grid().lines_scrolled_into_history(), 16);

        // The alternate screen has no history; the primary's count is kept
        // while it is hidden. The marker shows the alternate screen scrolled.
        parser.advance(&mut term, b"\x1b[?1049h\x1b[5;1HA\n\n\n");
        assert_eq!(term.grid()[Line(1)][Column(0)].c, 'A');
        assert_eq!(term.grid().lines_scrolled_into_history(), 0);
        assert_eq!(term.inactive_grid().lines_scrolled_into_history(), 16);
        parser.advance(&mut term, b"\x1b[?1049l\x1b[5;1H\n");
        assert_eq!(term.grid().lines_scrolled_into_history(), 17);

        assert_eq!(term.grid().history_clears(), 0);
        parser.advance(&mut term, b"\x1b[3J");
        assert_eq!(term.grid().history_size(), 0);
        assert_eq!(term.grid().history_clears(), 1);
        assert_eq!(term.grid().lines_scrolled_into_history(), 17);
    }

    /// Spec: clearing the primary screen (`CSI 2 J`) counts the lines it
    /// moves into history, up to the last one with content; a full reset
    /// (`ESC c`) counts as a history erase, even with no history to erase,
    /// and leaves `lines_scrolled_into_history` as it was.
    ///
    /// Why: both are things a program does on its own, so the embedder learns
    /// of them only through these counters; `clear` in a shell is `CSI 2 J`,
    /// and missing it would leave the viewer without the cleared lines.
    #[test]
    fn history_counters_clear_and_reset() {
        let mut term = fed_term(10, 5, 10, b"a\r\nb\r\nc");
        assert_eq!(term.grid().lines_scrolled_into_history(), 0);

        let mut parser: ansi::Processor = ansi::Processor::new();
        parser.advance(&mut term, b"\x1b[2J");
        assert_eq!(term.grid().lines_scrolled_into_history(), 3);
        let history: Vec<char> = (1..=3).map(|n| term.grid()[Line(-n)][Column(0)].c).collect();
        assert_eq!(history, ['c', 'b', 'a']);

        parser.advance(&mut term, b"\x1bc");
        assert_eq!(term.grid().history_size(), 0);
        assert_eq!(term.grid().history_clears(), 1);
        assert_eq!(term.grid().lines_scrolled_into_history(), 3);

        parser.advance(&mut term, b"\x1bc");
        assert_eq!(term.grid().history_clears(), 2);
    }
}
