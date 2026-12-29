//! A scroll position names retained terminal lines, not their changing indices.
//!
//! Output and cap eviction change the buffer's first index. Holding an absolute
//! anchor keeps the same text visible until it is evicted; following the tail
//! instead tracks the current screen. A resize leaves history alone until
//! the sender replaces it. R-SA04J covers the handoff to the new numbers.
//!
//! Line `n` starts at position `n + POSITION_PREFIX`, leaving room above line
//! zero for a loss notice and up to a grid's worth of blank rows. This
//! lets the view scroll its oldest content past the rows clipped by a lift.

use crate::{Damage, GridModel, HistoryOrigin, LogicalPosition};
use farhelm_proto::grid::GRID_MAX_DIMENSION;

/// Enough room before line zero for a notice and the maximum possible lift.
const POSITION_PREFIX: u64 = GRID_MAX_DIMENSION as u64 + 1;

/// The content at a navigation position, including padding before any retained text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewRow {
    Blank,
    Notice,
    Line(u64),
}

/// The navigation position of line `number`.
pub fn position_of(number: u64) -> u64 {
    // Line numbers are bounded by the wire format's safe integers, far below
    // `u64::MAX`; saturating keeps the function total anyway.
    number.saturating_add(POSITION_PREFIX)
}

/// An evicted line and the loss notice can occupy the same position.
/// Only an explicit scroll to the notice should leave it above the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Anchor {
    Notice,
    Line(u64),
}

/// Anchor the first readable row. Layout can learn how many rows the
/// pane clips only after replay has restored the anchor. Navigation and
/// painting still start at the unclipped grid's top. `None` follows live output at
/// the screen's top line. Eviction past the anchor clamps the view to the oldest
/// row navigation can show without resuming following. Navigation changes that
/// anchor. A reset or change of screen invalidates the line numbers.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Viewport {
    anchor: Option<Anchor>,
    /// A rewrap can put the saved cell in the middle of a row. Keep
    /// its column until navigation to avoid rounding back on each resize.
    anchor_column: u64,
    alternate: bool,
    top_padding: u16,
}

impl Viewport {
    /// Apply invalidations once alongside the owner's accumulated model damage.
    /// Return whether the anchor was invalidated. A resize alone leaves the old
    /// history usable while the window is being dragged (R-7MX1P).
    pub fn synchronize(&mut self, model: &GridModel, damage: &Damage) -> bool {
        let alternate = model.state().is_some_and(|state| state.alt_screen);
        let reset = damage.history_reset || self.alternate != alternate;
        self.alternate = alternate;
        if reset {
            self.follow();
        }
        reset
    }

    /// The first content position. Primary history is hidden on a live
    /// alternate screen. When earlier output was lost, that is the notice line's
    /// ([`Viewport::notice`]), one before the oldest retained line.
    fn first_content(&self, model: &GridModel) -> u64 {
        if model.hides_primary_history() {
            return self.bottom(model);
        }
        let oldest = model
            .history()
            .front()
            .map_or(model.screen_base(), |line| line.number);
        let oldest = position_of(oldest);
        if model.state().is_some_and(|state| state.history_trimmed) {
            oldest - 1
        } else {
            oldest
        }
    }

    /// The oldest navigation position includes the blank rows needed by the pane's lift.
    pub fn first(&self, model: &GridModel) -> u64 {
        self.first_content(model) - u64::from(self.top_padding)
    }

    /// Rows reserved for the pane's lift. Page navigation subtracts them from the visible row count.
    pub fn top_padding(&self) -> u16 {
        self.top_padding
    }

    /// Reserve room to scroll content into view when the pane clips whole rows.
    /// The anchor stays attached to its line, with the usual clamp to the new range.
    pub fn set_top_padding(&mut self, rows: u16) -> bool {
        let rows = rows.min(GRID_MAX_DIMENSION);
        std::mem::replace(&mut self.top_padding, rows) != rows
    }

    /// The position of the screen's top line: the view's top while it follows,
    /// and the bound a scrolled view's top stays below (reaching it follows).
    pub fn bottom(&self, model: &GridModel) -> u64 {
        position_of(model.screen_base())
    }

    /// The notice line's position when there is missing history above reachable output.
    pub fn notice(&self, model: &GridModel) -> Option<u64> {
        let trimmed = !model.hides_primary_history()
            && model.state().is_some_and(|state| state.history_trimmed);
        trimmed.then(|| self.first_content(model))
    }

    /// Resolve a navigation position to a retained line, the notice or blank padding.
    pub fn row_at(&self, model: &GridModel, position: u64) -> ViewRow {
        if position < self.first_content(model) {
            ViewRow::Blank
        } else if Some(position) == self.notice(model) {
            ViewRow::Notice
        } else {
            ViewRow::Line(position - POSITION_PREFIX)
        }
    }

    /// Resolve the anchored top against the currently retained range without
    /// rewriting the anchor when eviction moves the oldest retained line past it.
    pub fn top(&self, model: &GridModel) -> u64 {
        self.anchor
            .map(|anchor| match anchor {
                Anchor::Notice => self.first_content(model),
                Anchor::Line(visible) => model
                    .history()
                    .front()
                    .map_or(visible, |line| visible.max(position_of(line.number))),
            })
            .map(|visible| visible.saturating_sub(u64::from(self.top_padding)))
            .unwrap_or(self.bottom(model))
            .clamp(self.first(model), self.bottom(model))
    }

    /// Following is an explicit mode, not an equality test against today's bottom.
    pub fn is_following(&self) -> bool {
        self.anchor.is_none()
    }

    /// Move the top to a position; reaching the current screen resumes following.
    pub fn scroll_to(&mut self, model: &GridModel, top: u64) -> bool {
        let top = top.clamp(self.first(model), self.bottom(model));
        let next = (top < self.bottom(model)).then(|| {
            let visible = top + u64::from(self.top_padding);
            if Some(visible) == self.notice(model) {
                Anchor::Notice
            } else {
                Anchor::Line(visible)
            }
        });
        let changed = self.anchor != next;
        self.anchor = next;
        self.anchor_column = 0;
        changed
    }

    /// Scroll signed whole lines without overflowing at either numeric boundary.
    /// Positive deltas move toward live output, negative ones into retained history.
    pub fn scroll_lines(&mut self, model: &GridModel, lines: i64) -> bool {
        if lines == 0 {
            return false;
        }
        let top = self.top(model);
        let next = if lines < 0 {
            top.saturating_sub(lines.unsigned_abs())
        } else {
            top.saturating_add(lines as u64)
        };
        self.scroll_to(model, next)
    }

    /// Input and explicit bottom navigation release an old scroll anchor.
    pub fn follow(&mut self) -> bool {
        self.anchor_column = 0;
        self.anchor.take().is_some()
    }
}

/// What survives a change of physical row numbers (R-SA04J). Two prompts
/// can be identical down to the last cell. Only their logical line numbers
/// distinguish them, and only within one uninterrupted history.
#[derive(Clone, Copy)]
pub struct ReadingPlace {
    generation: [u8; 16],
    clears: u64,
    position: LogicalPosition,
    notice: bool,
}

impl ReadingPlace {
    /// Save the first readable row, excluding any rows hidden by the pane's
    /// lift. The screen can already have a new layout, so count history alone.
    /// Older hosts give us no stable line numbers to save.
    pub fn capture(model: &GridModel, viewport: &Viewport) -> Option<Self> {
        let origin = model.origin?;
        let top = viewport.top(model) + u64::from(viewport.top_padding());
        if viewport.is_following() || model.hides_primary_history() || top >= viewport.bottom(model)
        {
            return None;
        }
        let first = model.history.front()?;
        let notice = Some(top) == viewport.notice(model);
        // Capture relative to the retained part of a trimmed first line.
        // The next snapshot will also number its first remaining cell zero.
        // A further trim before then makes this one offset approximate.
        let mut position = LogicalPosition {
            line: model.history_start.line,
            offset: 0,
        };
        if !notice {
            let rows = top.checked_sub(position_of(first.number))?;
            for line in model.history.iter().take(rows as usize) {
                position.advance(line);
            }
            // Eviction may have moved the visible top past the anchor.
            // A saved column only belongs to the original physical row.
            if Some(Anchor::Line(top)) == viewport.anchor {
                position.offset = position.offset.saturating_add(viewport.anchor_column);
            }
        }
        Some(Self {
            generation: origin.generation,
            clears: origin.clears,
            position,
            notice,
        })
    }

    /// Was the place still in history when the sender took this snapshot?
    /// Include aged-out lines so the view can clamp to the oldest line left.
    /// A cell at the exclusive end was on screen. Even if it scrolls off
    /// before the viewer swaps in this attachment, keep following output.
    pub fn in_history(self, origin: Option<HistoryOrigin>) -> bool {
        origin.is_some_and(|origin| {
            let end = LogicalPosition {
                line: origin.end_line,
                offset: origin.end_offset,
            };
            self.generation == origin.generation
                && self.clears == origin.clears
                && self.position < end
                && (origin.dropped, 0) < (end.line, end.offset)
        })
    }

    /// Return false only while the place is waiting for a history chunk.
    /// Neither a committed screen nor a replay marker proves the sender
    /// finished resending. Check the received boundary in constant time,
    /// then scan the retained rows once when the requested cell arrives.
    pub fn restore(self, model: &GridModel, viewport: &mut Viewport) -> bool {
        if model.hides_primary_history() || !self.in_history(model.origin) || model.history_cap == 0
        {
            viewport.follow();
            return true;
        }
        let mut start = model.history_start;
        if self.position >= model.received || model.history.is_empty() {
            return false;
        }
        if self.notice {
            viewport.scroll_to(model, viewport.first(model));
            return true;
        }
        for line in &model.history {
            let mut end = start;
            end.advance(line);
            if self.position < end {
                viewport.scroll_to(
                    model,
                    position_of(line.number) - u64::from(viewport.top_padding()),
                );
                if self.position >= start {
                    // A partly trimmed first line can end before the old
                    // offset. In that case keep its last row.
                    let last = line.row.text_columns(line.cols).saturating_sub(1);
                    viewport.anchor_column =
                        (self.position.offset - start.offset).min(u64::from(last));
                }
                return true;
            }
            start = end;
        }
        false
    }
}
