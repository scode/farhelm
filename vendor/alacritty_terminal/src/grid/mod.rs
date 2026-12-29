// Modified for Farhelm: budgets logical history, counts scrolls and the times
// history was erased (`Grid::lines_scrolled_into_history`,
// `Grid::history_clears`). See vendor/README.md in the Farhelm repository.

//! A specialized 2D grid implementation optimized for use in a terminal.

use std::cmp::{max, min};
use std::ops::{Bound, Deref, Index, IndexMut, Range, RangeBounds};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::index::{Column, Line, Point};
use crate::term::cell::{Flags, ResetDiscriminant};
use crate::vte::ansi::{CharsetIndex, StandardCharset};

pub mod resize;
mod row;
mod storage;
#[cfg(test)]
mod tests;

pub use self::row::Row;
use self::storage::Storage;

/// Farhelm patch: price a logical line once even when it wraps across thousands of rows.
/// Only the two ends change on a scroll. Reflow already visits the whole grid, so rebuild
/// the lengths there instead of keeping a second, unwrapped copy of the cells.
#[derive(Clone, Debug, Default)]
struct HistoryBudget {
    limit: usize,
    /// Extra cells a resize can move into history before it must drop old rows.
    resize_surplus: usize,
    minimum: usize,
    used: usize,
    /// (cells, rows). A blank final row contributes no cells but still ends a wrap.
    lengths: std::collections::VecDeque<(usize, usize)>,
    continuing: bool,
    evicted: bool,
    /// Whole logical lines lost from the front since the budget was installed or cleared.
    dropped_lines: u64,
}

impl HistoryBudget {
    /// A wrapped row contributes its spaces too, except the unused cell before a wide glyph.
    /// Hard lines pay for their content, not the blank cells used to draw them at this width.
    fn measure<T: GridCell>(row: &Row<T>) -> (usize, bool) {
        let flags = row.last().map(|cell| *cell.flags()).unwrap_or_else(Flags::empty);
        if flags.contains(Flags::WRAPLINE) {
            let padding = usize::from(row.len() > 1 && flags.contains(Flags::LEADING_WIDE_CHAR_SPACER));
            (row.len() - padding, true)
        } else {
            (row[..].iter().rposition(|cell| !cell.is_empty()).map_or(0, |i| i + 1), false)
        }
    }

    /// The minimum charges blank lines and bounds the number of independent allocations.
    fn push<T: GridCell>(&mut self, row: &Row<T>) {
        let (width, wraps) = Self::measure(row);
        let (previous, rows) = if self.continuing {
            let entry = self.lengths.pop_back().unwrap();
            self.used -= entry.0.max(self.minimum);
            entry
        } else {
            (0, 0)
        };
        let cells = previous + width;
        self.lengths.push_back((cells, rows + 1));
        self.used += cells.max(self.minimum);
        self.continuing = wraps;
    }

    /// Remove only as much of a long, possibly still growing line as necessary. Dropping
    /// the whole line could empty a terminal whose program never prints a newline.
    fn remove<T: GridCell>(&mut self, row: &Row<T>) {
        let (width, wraps) = Self::measure(row);
        // Even the last row in the queue can continue onto the screen. Only a
        // hard break advances the oldest logical line, including a blank one.
        if !wraps {
            self.dropped_lines += 1;
        }
        let (cells, rows) = self.lengths.pop_front().unwrap();
        self.used -= cells.max(self.minimum);
        if rows > 1 {
            self.lengths.push_front((cells - width, rows - 1));
            self.used += (cells - width).max(self.minimum);
        } else if self.lengths.is_empty() {
            self.continuing = false;
        }
        self.evicted = true;
    }
}

pub trait GridCell: Sized {
    /// Check if the cell contains any content.
    fn is_empty(&self) -> bool;

    /// Perform an opinionated cell reset based on a template cell.
    fn reset(&mut self, template: &Self);

    fn flags(&self) -> &Flags;
    fn flags_mut(&mut self) -> &mut Flags;
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Cursor<T> {
    /// The location of this cursor.
    pub point: Point,

    /// Template cell when using this cursor.
    pub template: T,

    /// Currently configured graphic character sets.
    pub charsets: Charsets,

    /// Tracks if the next call to input will need to first handle wrapping.
    ///
    /// This is true after the last column is set with the input function. Any function that
    /// implicitly sets the line or column needs to set this to false to avoid wrapping twice.
    ///
    /// Tracking `input_needs_wrap` makes it possible to not store a cursor position that exceeds
    /// the number of columns, which would lead to index out of bounds when interacting with arrays
    /// without sanitization.
    pub input_needs_wrap: bool,
}

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq)]
pub struct Charsets([StandardCharset; 4]);

impl Index<CharsetIndex> for Charsets {
    type Output = StandardCharset;

    fn index(&self, index: CharsetIndex) -> &StandardCharset {
        &self.0[index as usize]
    }
}

impl IndexMut<CharsetIndex> for Charsets {
    fn index_mut(&mut self, index: CharsetIndex) -> &mut StandardCharset {
        &mut self.0[index as usize]
    }
}

#[derive(Debug, Copy, Clone)]
pub enum Scroll {
    Delta(i32),
    PageUp,
    PageDown,
    Top,
    Bottom,
}

/// Grid based terminal content storage.
///
/// ```notrust
/// ┌─────────────────────────┐  <-- max_scroll_limit + lines
/// │                         │
/// │      UNINITIALIZED      │
/// │                         │
/// ├─────────────────────────┤  <-- self.raw.inner.len()
/// │                         │
/// │      RESIZE BUFFER      │
/// │                         │
/// ├─────────────────────────┤  <-- self.history_size() + lines
/// │                         │
/// │     SCROLLUP REGION     │
/// │                         │
/// ├─────────────────────────┤v lines
/// │                         │|
/// │     VISIBLE  REGION     │|
/// │                         │|
/// ├─────────────────────────┤^ <-- display_offset
/// │                         │
/// │    SCROLLDOWN REGION    │
/// │                         │
/// └─────────────────────────┘  <-- zero
///                           ^
///                        columns
/// ```
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Grid<T> {
    /// Current cursor for writing data.
    #[cfg_attr(feature = "serde", serde(skip))]
    pub cursor: Cursor<T>,

    /// Last saved cursor.
    #[cfg_attr(feature = "serde", serde(skip))]
    pub saved_cursor: Cursor<T>,

    /// Lines in the grid. Each row holds a list of cells corresponding to the
    /// columns in that row.
    raw: Storage<T>,

    /// Number of columns.
    columns: usize,

    /// Number of visible lines.
    lines: usize,

    /// Offset of displayed area.
    ///
    /// If the displayed region isn't at the bottom of the screen, it stays
    /// stationary while more text is emitted. The scrolling implementation
    /// updates this offset accordingly.
    display_offset: usize,

    /// Maximum number of lines in history.
    max_scroll_limit: usize,

    /// Farhelm patch: see [`Grid::lines_scrolled_into_history`] and
    /// [`Grid::history_clears`].
    ///
    /// Skipped by serde so that serialized grids keep upstream's format, and
    /// left out of `PartialEq` so that two grids showing the same content
    /// still compare equal.
    #[cfg_attr(feature = "serde", serde(skip))]
    lines_scrolled_into_history: u64,

    /// Farhelm patch: see [`Grid::history_clears`]. Skipped by serde and left
    /// out of `PartialEq` for the same reasons as the field above.
    #[cfg_attr(feature = "serde", serde(skip))]
    history_clears: u64,

    /// Farhelm patch: an opt-in retention policy. Neither this cache nor the embedding
    /// application's chosen limit is part of the upstream serialized grid.
    #[cfg_attr(feature = "serde", serde(skip))]
    budget: Option<HistoryBudget>,

    /// Farhelm patch: save space while painting a checkpoint under its literal row
    /// cap. Pricing the rows has to wait until cell fixups restore their wrap flags.
    #[cfg_attr(feature = "serde", serde(skip))]
    compact_replay: bool,
}

impl<T: GridCell + Default + PartialEq> Grid<T> {
    pub fn new(lines: usize, columns: usize, max_scroll_limit: usize) -> Grid<T> {
        Grid {
            raw: Storage::with_capacity(lines, columns),
            max_scroll_limit,
            display_offset: 0,
            saved_cursor: Cursor::default(),
            cursor: Cursor::default(),
            lines,
            columns,
            // Farhelm patch: the history counters start at zero.
            lines_scrolled_into_history: 0,
            history_clears: 0,
            budget: None,
            compact_replay: false,
        }
    }

    /// Farhelm patch: how many lines have scrolled off the top of the screen
    /// into this grid's history since the grid was created. It never
    /// decreases.
    ///
    /// The count exists so that an embedder can send history as appended
    /// ranges: when it grows by `n` and nothing else changed the history's
    /// shape, the new lines are the newest `n` history lines (`Line(-1)` up to
    /// `Line(-n)`, of which at most `history_size()` are still held).
    ///
    /// Every line `scroll_up` moves into history counts, whatever moved it:
    /// output scrolling a region that starts at the top of the screen, `CSI S`,
    /// clearing a screen with content, and, only in row-limited mode, a resize. A grid
    /// without history (the alternate screen) never counts. The count does NOT
    /// reflect lines dropped from the far end once history is full, history
    /// erased by `CSI 3 J` or `clear_history`, lines a taller resize pulls back
    /// out of history, or reflow; an embedder has to treat a resize and a
    /// history erase (see [`Grid::history_clears`]) as changes of shape.
    pub fn lines_scrolled_into_history(&self) -> u64 {
        self.lines_scrolled_into_history
    }

    /// Farhelm patch: how many times `clear_history` erased this grid's history
    /// since the grid was created (`CSI 3 J` calls it when there is history to
    /// erase, a full reset always). It never decreases.
    ///
    /// A program erases history on its own, so unlike a resize the embedder
    /// cannot know about it without this; a change means history lines sent
    /// earlier are gone.
    pub fn history_clears(&self) -> u64 {
        self.history_clears
    }

    /// Farhelm patch: compact rows during checkpoint replay. Callers must grow a
    /// short row before applying a cell fixup, then install the content budget.
    pub fn begin_compact_replay(&mut self) {
        self.compact_replay = true;
    }

    /// Farhelm patch: opt into a content limit instead of a fixed number of display rows.
    /// The caller chooses the allowance for existing rows separately from
    /// the allowance for later resizes (R-GW0RR).
    pub fn set_history_budget(
        &mut self,
        limit: usize,
        minimum: usize,
        initial_surplus: usize,
        resize_surplus: usize,
        evicted: bool,
    ) {
        assert!(minimum > 0 && limit >= minimum);
        self.compact_replay = false;
        self.max_scroll_limit = i32::MAX as usize;
        let budget = HistoryBudget { limit, minimum, resize_surplus, evicted, ..Default::default() };
        self.account_history(budget, self.history_size(), limit.saturating_add(initial_surplus));
    }

    /// Farhelm patch: history may be compact and already sent to the viewer.
    /// Editing the first screen row can't change its predecessor's padding.
    pub(crate) fn can_edit_above(&self, line: Line) -> bool {
        // During legacy paint a short row ends in default blanks, so there is no
        // leading wide-character spacer to remove at the right margin.
        line > Line(0)
            || (self.budget.is_none()
                && line != self.topmost_line()
                && self.raw[line - 1i32].len() == self.columns)
    }

    /// Farhelm patch: whether the content limit has displaced output since the last erase.
    pub fn history_evicted(&self) -> bool {
        self.budget.as_ref().is_some_and(|budget| budget.evicted)
    }

    /// Farhelm patch: report the oldest logical line and the first (line, cell)
    /// outside history. A viewer can tell whether its place moved onto the screen
    /// during reflow, even if output pushes it back into history during replay.
    ///
    /// Lines start at zero on budget installation and after each history clear.
    /// Cell offsets count from the retained start of a line, excluding padding
    /// before wide characters. Trimming part of the first line thus shifts its
    /// offsets. Without a content budget the grid tracks only display rows.
    pub fn history_position(&self) -> Option<(u64, u64, u64)> {
        let budget = self.budget.as_ref()?;
        let oldest = budget.dropped_lines;
        let next = oldest + budget.lengths.len() as u64;
        let (line, cell) = if budget.continuing {
            // The last entry is the prefix of the first line on screen.
            (next - 1, budget.lengths.back().unwrap().0 as u64)
        } else {
            (next, 0)
        };
        Some((oldest, line, cell))
    }

    /// Bill the newest rows after rotation, so the same path handles a restored grid and
    /// partial scroll regions. Shrink once even when one scroll discards many narrow rows.
    fn account_history(&mut self, mut budget: HistoryBudget, added: usize, ceiling: usize) {
        for i in (1..=added).rev() {
            let row = &mut self.raw[Line(-(i as i32))];
            budget.push(row);
            row.compact();
        }
        if budget.used > ceiling {
            let held = self.history_size();
            let mut keep = held;
            while budget.used > ceiling {
                budget.remove(&self.raw[Line(-(keep as i32))]);
                keep -= 1;
            }
            self.decrease_scroll_limit(held - keep);
        }
        self.budget = Some(budget);
    }

    /// Update the size of the scrollback history.
    pub fn update_history(&mut self, history_size: usize) {
        let current_history_size = self.history_size();
        if current_history_size > history_size {
            self.raw.shrink_lines(current_history_size - history_size);
        }
        self.display_offset = min(self.display_offset, history_size);
        self.max_scroll_limit = history_size;
    }

    pub fn scroll_display(&mut self, scroll: Scroll) {
        self.display_offset = match scroll {
            Scroll::Delta(count) => {
                min(max((self.display_offset as i32) + count, 0) as usize, self.history_size())
            },
            Scroll::PageUp => min(self.display_offset + self.lines, self.history_size()),
            Scroll::PageDown => self.display_offset.saturating_sub(self.lines),
            Scroll::Top => self.history_size(),
            Scroll::Bottom => 0,
        };
    }

    fn increase_scroll_limit(&mut self, count: usize) {
        let count = min(count, self.max_scroll_limit - self.history_size());
        if count != 0 {
            self.raw.initialize(count, self.columns);
        }
    }

    fn decrease_scroll_limit(&mut self, count: usize) {
        let count = min(count, self.history_size());
        if count != 0 {
            self.raw.shrink_lines(min(count, self.history_size()));
            self.display_offset = min(self.display_offset, self.history_size());
        }
    }

    #[inline]
    pub fn scroll_down<D>(&mut self, region: &Range<Line>, positions: usize)
    where
        T: ResetDiscriminant<D>,
        D: PartialEq,
    {
        // When rotating the entire region, just reset everything.
        if region.end - region.start <= positions {
            for i in (region.start.0..region.end.0).map(Line::from) {
                self.raw[i].reset(&self.cursor.template);
            }

            return;
        }

        // Which implementation we can use depends on the existence of a scrollback history.
        //
        // Since a scrollback history prevents us from rotating the entire buffer downwards, we
        // instead have to rely on a slower, swap-based implementation.
        if self.max_scroll_limit == 0 {
            // Swap the lines fixed at the bottom to their target positions after rotation.
            //
            // Since we've made sure that the rotation will never rotate away the entire region, we
            // know that the position of the fixed lines before the rotation must already be
            // visible.
            //
            // We need to start from the top, to make sure the fixed lines aren't swapped with each
            // other.
            let screen_lines = self.screen_lines() as i32;
            for i in (region.end.0..screen_lines).map(Line::from) {
                self.raw.swap(i, i - positions as i32);
            }

            // Rotate the entire line buffer downward.
            self.raw.rotate_down(positions);

            // Ensure all new lines are fully cleared.
            for i in (0..positions).map(Line::from) {
                self.raw[i].reset(&self.cursor.template);
            }

            // Swap the fixed lines at the top back into position.
            for i in (0..region.start.0).map(Line::from) {
                self.raw.swap(i, i + positions);
            }
        } else {
            // Subregion rotation.
            let range = (region.start + positions).0..region.end.0;
            for line in range.rev().map(Line::from) {
                self.raw.swap(line, line - positions);
            }

            let range = region.start.0..(region.start + positions).0;
            for line in range.rev().map(Line::from) {
                self.raw[line].reset(&self.cursor.template);
            }
        }
    }

    /// Move lines at the bottom toward the top.
    ///
    /// This is the performance-sensitive part of scrolling.
    pub fn scroll_up<D>(&mut self, region: &Range<Line>, positions: usize)
    where
        T: ResetDiscriminant<D>,
        D: PartialEq,
    {
        // When rotating the entire region with fixed lines at the top, just reset everything.
        if region.end - region.start <= positions && region.start != 0 {
            for i in (region.start.0..region.end.0).map(Line::from) {
                self.raw[i].reset(&self.cursor.template);
            }

            return;
        }

        // Update display offset when not pinned to active area.
        if self.display_offset != 0 {
            self.display_offset = min(self.display_offset + positions, self.max_scroll_limit);
        }

        // Only rotate the entire history if the active region starts at the top.
        if region.start == 0 {
            // Farhelm patch: see `lines_scrolled_into_history`.
            if self.max_scroll_limit != 0 {
                self.lines_scrolled_into_history += positions as u64;
            }

            // Create scrollback for the new lines.
            self.increase_scroll_limit(positions);

            // Swap the lines fixed at the top to their target positions after rotation.
            //
            // Since we've made sure that the rotation will never rotate away the entire region, we
            // know that the position of the fixed lines before the rotation must already be
            // visible.
            //
            // We need to start from the bottom, to make sure the fixed lines aren't swapped with
            // each other.
            for i in (0..region.start.0).rev().map(Line::from) {
                self.raw.swap(i, i + positions);
            }

            // Rotate the entire line buffer upward.
            self.raw.rotate(-(positions as isize));

            // Swap the fixed lines at the bottom back into position.
            let screen_lines = self.screen_lines() as i32;
            for i in (region.end.0..screen_lines).rev().map(Line::from) {
                self.raw.swap(i, i - positions);
            }
            // Farhelm patch: resize takes the budget out. Clearing a blank screen
            // scrolls no lines, so it must leave that resize surplus intact.
            if positions > 0 {
                if let Some(budget) = self.budget.take() {
                    let limit = budget.limit;
                    self.account_history(budget, positions, limit);
                } else if self.compact_replay {
                    for i in 1..=positions.min(self.history_size()) {
                        self.raw[Line(-(i as i32))].compact();
                    }
                }
            }
        } else {
            // Rotate lines without moving anything into history.
            for i in (region.start.0..region.end.0 - positions as i32).map(Line::from) {
                self.raw.swap(i, i + positions);
            }
        }

        // Ensure all new lines are fully cleared.
        for i in (region.end.0 - positions as i32..region.end.0).map(Line::from) {
            // Farhelm patch: a recycled slot may still hold compact history.
            self.raw[i].grow(self.columns);
            self.raw[i].reset(&self.cursor.template);
        }
    }

    pub fn clear_viewport<D>(&mut self)
    where
        T: ResetDiscriminant<D>,
        D: PartialEq,
    {
        // Determine how many lines to scroll up by.
        let end = Point::new(Line(self.lines as i32 - 1), Column(self.columns()));
        let mut iter = self.iter_from(end);
        while let Some(cell) = iter.prev() {
            if !cell.is_empty() || cell.point.line < 0 {
                break;
            }
        }
        debug_assert!(iter.point.line >= -1);
        let positions = (iter.point.line.0 + 1) as usize;
        let region = Line(0)..Line(self.lines as i32);

        // Clear the viewport.
        self.scroll_up(&region, positions);

        // Reset rotated lines.
        for line in (0..(self.lines - positions)).map(Line::from) {
            self.raw[line].reset(&self.cursor.template);
        }
    }

    /// Completely reset the grid state.
    pub fn reset<D>(&mut self)
    where
        T: ResetDiscriminant<D>,
        D: PartialEq,
    {
        self.clear_history();

        self.saved_cursor = Cursor::default();
        self.cursor = Cursor::default();
        self.display_offset = 0;

        // Reset all visible lines.
        let range = self.topmost_line().0..(self.screen_lines() as i32);
        for line in range.map(Line::from) {
            self.raw[line].reset(&self.cursor.template);
        }
    }
}

impl<T> Grid<T> {
    /// Reset a visible region within the grid.
    pub fn reset_region<D, R: RangeBounds<Line>>(&mut self, bounds: R)
    where
        T: ResetDiscriminant<D> + GridCell + Default,
        D: PartialEq,
    {
        let start = match bounds.start_bound() {
            Bound::Included(line) => *line,
            Bound::Excluded(line) => *line + 1,
            Bound::Unbounded => Line(0),
        };

        let end = match bounds.end_bound() {
            Bound::Included(line) => *line + 1,
            Bound::Excluded(line) => *line,
            Bound::Unbounded => Line(self.screen_lines() as i32),
        };

        debug_assert!(start < self.screen_lines() as i32);
        debug_assert!(end <= self.screen_lines() as i32);

        for line in (start.0..end.0).map(Line::from) {
            self.raw[line].reset(&self.cursor.template);
        }
    }

    #[inline]
    pub fn clear_history(&mut self) {
        // Farhelm patch: see `history_clears`.
        self.history_clears += 1;
        if let Some(budget) = &mut self.budget {
            budget.lengths.clear();
            budget.used = 0;
            budget.continuing = false;
            budget.evicted = false;
            budget.dropped_lines = 0;
        }

        // Explicitly purge all lines from history.
        self.raw.shrink_lines(self.history_size());

        // Reset display offset.
        self.display_offset = 0;
    }

    /// This is used only for initializing after loading ref-tests.
    #[inline]
    pub fn initialize_all(&mut self)
    where
        T: GridCell + Default,
    {
        // Remove all cached lines to clear them of any content.
        self.truncate();

        // Initialize everything with empty new lines.
        self.raw.initialize(self.max_scroll_limit - self.history_size(), self.columns);
    }

    /// This is used only for truncating before saving ref-tests.
    #[inline]
    pub fn truncate(&mut self) {
        self.raw.truncate();
    }

    /// Iterate over all cells in the grid starting at a specific point.
    #[inline]
    pub fn iter_from(&self, point: Point) -> GridIterator<'_, T> {
        let end = Point::new(self.bottommost_line(), self.last_column());
        GridIterator { grid: self, point, end }
    }

    /// Iterate over all visible cells.
    ///
    /// This is slightly more optimized than calling `Grid::iter_from` in combination with
    /// `Iterator::take_while`.
    #[inline]
    pub fn display_iter(&self) -> GridIterator<'_, T> {
        let last_column = self.last_column();
        let start = Point::new(Line(-(self.display_offset() as i32) - 1), last_column);
        let end_line = min(start.line + self.screen_lines(), self.bottommost_line());
        let end = Point::new(end_line, last_column);

        GridIterator { grid: self, point: start, end }
    }

    #[inline]
    pub fn display_offset(&self) -> usize {
        self.display_offset
    }

    #[inline]
    pub fn cursor_cell(&mut self) -> &mut T {
        let point = self.cursor.point;
        &mut self[point.line][point.column]
    }
}

impl<T: PartialEq> PartialEq for Grid<T> {
    fn eq(&self, other: &Self) -> bool {
        // Compare struct fields and check result of grid comparison.
        self.raw.eq(&other.raw)
            && self.columns.eq(&other.columns)
            && self.lines.eq(&other.lines)
            && self.display_offset.eq(&other.display_offset)
    }
}

impl<T> Index<Line> for Grid<T> {
    type Output = Row<T>;

    #[inline]
    fn index(&self, index: Line) -> &Row<T> {
        &self.raw[index]
    }
}

impl<T> IndexMut<Line> for Grid<T> {
    #[inline]
    fn index_mut(&mut self, index: Line) -> &mut Row<T> {
        &mut self.raw[index]
    }
}

impl<T> Index<Point> for Grid<T> {
    type Output = T;

    #[inline]
    fn index(&self, point: Point) -> &T {
        &self[point.line][point.column]
    }
}

impl<T> IndexMut<Point> for Grid<T> {
    #[inline]
    fn index_mut(&mut self, point: Point) -> &mut T {
        &mut self[point.line][point.column]
    }
}

/// Grid dimensions.
pub trait Dimensions {
    /// Total number of lines in the buffer, this includes scrollback and visible lines.
    fn total_lines(&self) -> usize;

    /// Height of the viewport in lines.
    fn screen_lines(&self) -> usize;

    /// Width of the terminal in columns.
    fn columns(&self) -> usize;

    /// Index for the last column.
    #[inline]
    fn last_column(&self) -> Column {
        Column(self.columns() - 1)
    }

    /// Line farthest up in the grid history.
    #[inline]
    fn topmost_line(&self) -> Line {
        Line(-(self.history_size() as i32))
    }

    /// Line farthest down in the grid history.
    #[inline]
    fn bottommost_line(&self) -> Line {
        Line(self.screen_lines() as i32 - 1)
    }

    /// Number of invisible lines part of the scrollback history.
    #[inline]
    fn history_size(&self) -> usize {
        self.total_lines().saturating_sub(self.screen_lines())
    }
}

impl<G> Dimensions for Grid<G> {
    #[inline]
    fn total_lines(&self) -> usize {
        self.raw.len()
    }

    #[inline]
    fn screen_lines(&self) -> usize {
        self.lines
    }

    #[inline]
    fn columns(&self) -> usize {
        self.columns
    }
}

#[cfg(test)]
impl Dimensions for (usize, usize) {
    fn total_lines(&self) -> usize {
        self.0
    }

    fn screen_lines(&self) -> usize {
        self.0
    }

    fn columns(&self) -> usize {
        self.1
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Indexed<T> {
    pub point: Point,
    pub cell: T,
}

impl<T> Deref for Indexed<T> {
    type Target = T;

    #[inline]
    fn deref(&self) -> &T {
        &self.cell
    }
}

/// Grid cell iterator.
pub struct GridIterator<'a, T> {
    /// Immutable grid reference.
    grid: &'a Grid<T>,

    /// Current position of the iterator within the grid.
    point: Point,

    /// Last cell included in the iterator.
    end: Point,
}

impl<'a, T> GridIterator<'a, T> {
    /// Current iterator position.
    pub fn point(&self) -> Point {
        self.point
    }

    /// Cell at the current iterator position.
    pub fn cell(&self) -> &'a T {
        &self.grid[self.point]
    }
}

impl<'a, T> Iterator for GridIterator<'a, T> {
    type Item = Indexed<&'a T>;

    fn next(&mut self) -> Option<Self::Item> {
        // Stop once we've reached the end of the grid.
        if self.point >= self.end {
            return None;
        }

        match self.point {
            Point { column, .. } if column >= self.grid.last_column() => {
                self.point.column = Column(0);
                self.point.line += 1;
            },
            _ => self.point.column += Column(1),
        }

        Some(Indexed { cell: &self.grid[self.point], point: self.point })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        if self.point >= self.end {
            return (0, Some(0));
        }

        let size = if self.point.line == self.end.line {
            (self.end.column - self.point.column).0
        } else {
            let cols_on_first_line = self.grid.columns.saturating_sub(self.point.column.0 + 1);
            let middle_lines = (self.end.line - self.point.line).0 as usize - 1;
            let cols_on_last_line = self.end.column + 1;

            cols_on_first_line + middle_lines * self.grid.columns + cols_on_last_line.0
        };

        (size, Some(size))
    }
}

/// Bidirectional iterator.
pub trait BidirectionalIterator: Iterator {
    fn prev(&mut self) -> Option<Self::Item>;
}

impl<T> BidirectionalIterator for GridIterator<'_, T> {
    fn prev(&mut self) -> Option<Self::Item> {
        let topmost_line = self.grid.topmost_line();
        let last_column = self.grid.last_column();

        // Stop once we've reached the end of the grid.
        if self.point <= Point::new(topmost_line, Column(0)) {
            return None;
        }

        match self.point {
            Point { column: Column(0), .. } => {
                self.point.column = last_column;
                self.point.line -= 1;
            },
            _ => self.point.column -= Column(1),
        }

        Some(Indexed { cell: &self.grid[self.point], point: self.point })
    }
}
