//! A reply's tables on screen: how wide each one's columns are now, how far it is panned, and the element that keeps a
//! wide table's scrollbar in view.
//!
//! The rows of a table are ordinary transcript rows ([`super::transcript::TableRows`]), and the view draws them. This
//! module holds what they share. [`Tables`] lives as long as the view and answers for each frame with one [`Grid`] per
//! table. [`TableBlock`] puts a table's rows together on screen.
//!
//! ## The transcript is the only thing that scrolls vertically
//!
//! A table is never a scrolling region of its own. Regions inside each other fight over every wheel event, and going
//! down past a table must feel like going down past prose. So the rows sit in the transcript's one scroller at their
//! full height, and only their cells move sideways, by one offset for the whole table ([`super::pan`]).
//!
//! That leaves the scrollbar of a tall table below the bottom of the view, where nobody would find it, and its heading
//! above the top. [`TableBlock`] draws both at the edges of the part of the table that is in view instead. This is
//! drawing only: every row keeps its place, so the transcript scrolls exactly as far as it would without them.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, App, AppContext, Bounds, ContentMask, Element, ElementId, Entity, FocusHandle,
    GlobalElementId, Hitbox, HitboxBehavior, InspectorElementId, LayoutId, Pixels, Point, Style,
    TextStyle, Window, point, px, relative, size,
};

use super::columns::{Measured, PADDING, Sizing, Value};
use super::pan::{Pans, TableId};
use super::table::Align;
use super::transcript::{Row, RowText, TableRows};
use super::view::{RowSentence, row_sentence};
use crate::components::CopyFeedback;
use crate::render_count;
use crate::terminal::CellMetrics;

/// At most this many bytes of a cell are shaped to size its column. A column is never made as wide as that.
const MEASURED: usize = 4096;

/// How long a pane that is being resized has to keep its width before its tables get the best columns for it.
const REST: Duration = Duration::from_millis(200);

/// What the tests' counter ([`render_count`]) calls the two costly steps here. Neither may happen in a frame that has
/// nothing new for a table: the spinner alone draws the transcript several times a second.
pub(super) const MEASURED_ROWS: &str = "direct-agent-table-measured";
pub(super) const WEIGHED_TABLES: &str = "direct-agent-table-weighed";

/// The largest share of the view a pinned heading may take. A taller one scrolls away with its table, since what is
/// left for the rows matters more than their titles.
///
/// A heading can cross this while it is pinned, when its titles wrap or a link's destination is opened in it. It then
/// goes back to its place above the view, which the reader has to scroll to, and the rows move up into its room.
pub(super) const PINNED: f32 = 0.25;

/// The height of the scrollbar's row under a wide table.
pub(super) const RAIL: f32 = 20.;

/// One table as this frame draws it.
#[derive(Clone)]
pub(super) struct Grid {
    pub(super) id: TableId,
    /// Its transcript rows, the heading first.
    pub(super) rows: Range<usize>,
    pub(super) complete: bool,
    pub(super) aligns: Vec<Align>,
    /// Each column's width, padding included.
    pub(super) widths: Rc<[Pixels]>,
    pub(super) total: Pixels,
    /// How much of `total` the pane has room for.
    pub(super) view: Pixels,
    /// How far right the view is.
    pub(super) pan: Pixels,
    /// How far in all of it is drawn, surplus rows, Copy table and the scrollbar included.
    pub(super) indent: Pixels,
    /// The table's own Tab stop, for panning it from the keyboard.
    pub(super) stop: FocusHandle,
    pub(super) copy: FocusHandle,
    /// Shared with the held table so scrolling the button out of view doesn't reset its timer.
    pub(super) copy_feedback: Entity<CopyFeedback>,
}

impl Grid {
    /// How far right the view can go. Zero when the whole table fits.
    pub(super) fn most(&self) -> Pixels {
        most(self.total, self.view)
    }

    pub(super) fn overflows(&self) -> bool {
        self.most() > px(0.)
    }

    /// Whether `control`, one of a table's two, is on this table's grid.
    pub(super) fn draws(&self, control: &FocusHandle) -> bool {
        (self.overflows() && self.stop == *control) || (self.complete && self.copy == *control)
    }
}

/// Rounding leaves less than a pixel, which is nothing to pan to.
fn most(total: Pixels, view: Pixels) -> Pixels {
    let most = total - view;
    if most < px(1.) { px(0.) } else { most }
}

/// What the view keeps about the transcript's tables from frame to frame.
#[derive(Default)]
pub(super) struct Tables {
    pub(super) pans: Pans,
    held: HashMap<TableId, Held>,
    pub(super) shown: Rc<Shown>,
    /// The table whose thumb is being dragged. Its columns must not move under the hand.
    pub(super) dragged: Option<TableId>,
    /// What the last frame drew, to tell when a table's text has moved sideways.
    drawn: HashMap<TableId, Drawn>,
    /// Whether a table in the last layout has columns that only wait for the user to let go.
    waits_for_hand: bool,
    /// How long until the first of the other tables that wait may move its columns, by the last layout.
    wake: Option<Duration>,
}

/// All that decides where a table's text is from left to right.
#[derive(PartialEq)]
struct Drawn {
    indent: Pixels,
    /// It also changes without the user panning: a pane that gets wider pulls the view back from the table's end.
    pan: Pixels,
    widths: Rc<[Pixels]>,
}

impl Drawn {
    fn new(grid: &Grid) -> Self {
        Self {
            indent: grid.indent,
            pan: grid.pan,
            widths: grid.widths.clone(),
        }
    }
}

/// Where a wide table's scrollbar ended up within the transcript after pinning.
#[derive(Clone, Copy)]
struct PlacedRail {
    rail: Bounds<Pixels>,
    view: Bounds<Pixels>,
}

/// What the frame on screen says about its wide tables. Each frame starts it afresh.
#[derive(Default)]
pub(super) struct Shown {
    /// Their visible parts as the last frame's hit test has them, which knows about anything drawn over them.
    tables: RefCell<Vec<(TableId, Hitbox)>>,
    /// How far down from the view's top a pinned heading reaches.
    pinned: Cell<Pixels>,
    /// The same placement must serve a release without a preceding move.
    pinned_row: Cell<Option<usize>>,
    /// A pinned scrollbar and one scrolling away below the last row can both
    /// land under the jump button. Only the lowest visible one can meet it.
    last_rail: Cell<Option<PlacedRail>>,
    /// What [`Self::heading_room`] says.
    room: Cell<Option<Pixels>>,
    /// How much of the view a heading and a scrollbar take in place of rows, for the table that goes on above the
    /// view's top and for the one that goes on below its bottom.
    across: Cell<(Pixels, Pixels)>,
    /// Whether a frame has moved the rows because a pinned heading came, went or changed its height. The other fields
    /// describe one frame. This one stays until [`Self::take_shifted`] asks.
    shifted: Cell<bool>,
}

impl Shown {
    /// Note that the rows moved to make room for a pinned heading, or to take its room back.
    pub(super) fn shift(&self) {
        self.shifted.set(true);
    }

    /// Whether the rows have moved for a pinned heading since this was last asked. The pointer may be on another row
    /// now although neither it nor the scroll position the user chose has changed.
    pub(super) fn take_shifted(&self) -> bool {
        self.shifted.take()
    }

    /// Forget the last frame, before this one's tables are placed.
    pub(super) fn clear(&self) {
        self.tables.borrow_mut().clear();
        self.pinned.set(px(0.));
        self.pinned_row.set(None);
        self.last_rail.set(None);
        self.room.set(None);
        self.across.set((px(0.), px(0.)));
    }

    /// How much less than the view's height a page has to be, so that no row goes by behind a heading or a scrollbar.
    ///
    /// That is about the table the page goes into, whether or not either is at the edge now: going down, a heading that
    /// is still in its place will be over the first rows of the next page.
    pub(super) fn off_page(&self, up: bool) -> Pixels {
        let (above, below) = self.across.get();
        if up { above } else { below }
    }

    /// How far below the view's top the first row can be read, which a pinned heading decides.
    pub(super) fn readable_from(&self) -> Pixels {
        self.pinned.get()
    }

    /// A pinned title covers the body row at the same scroll coordinate.
    pub(super) fn heading_at(&self, y: Pixels) -> Option<usize> {
        self.pinned_row
            .get()
            .filter(|_| y >= px(0.) && y < self.pinned.get())
    }

    /// How much of the view the heading of the table at its top takes: its height, or nothing if it is too tall to be
    /// pinned. `None` without such a table, and also once the table's end is so near that it pushes a pinned heading out.
    pub(super) fn heading_room(&self) -> Option<Pixels> {
        self.room.get()
    }
}

struct Held {
    sizes: Sizes,
    stop: FocusHandle,
    copy: FocusHandle,
    /// The same lifetime as the table's focus handles, even when its rows aren't drawn.
    copy_feedback: Entity<CopyFeedback>,
    most: Pixels,
}

/// What a table's rows say about its columns ([`Sizing`]), and what that was last looked at for.
#[derive(Default)]
struct Sizes {
    /// The text size it was measured at.
    size: Pixels,
    /// `None` until the heading has been read.
    sizing: Option<Sizing>,
    /// How many of the table's rows have been read, the heading included.
    read: usize,
    /// A settled reply can resume after other output. Only a measured,
    /// unterminated body row can change without a new table identity.
    tail: Option<usize>,
    /// A surplus line belongs to Copy table but contributes no column widths.
    measured_tail: bool,
    /// What the columns on screen were chosen for. `None` until a frame has shown any.
    weighed: Option<Weighed>,
    /// The room for the table in the last frame, in whole cells.
    room: Option<f32>,
    /// When that last changed.
    resized: Option<Instant>,
    /// Whether it had also changed shortly before that.
    resizing: bool,
}

/// All that can give a reason to choose a table's columns again. As long as it stays the same there is nothing to do,
/// however often the view is drawn.
#[derive(Clone, Copy, PartialEq)]
struct Weighed {
    read: usize,
    tail: Option<usize>,
    growing: bool,
    room: f32,
}

/// What must end before a table's columns may move.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Hold {
    /// The user is holding on to something in the transcript.
    Hand,
    /// The table was panned or the pane resized a moment ago, and it takes this long without another such event to say
    /// that it's over.
    For(Duration),
}

/// The face and size a table is drawn in.
pub(super) struct Face<'a> {
    pub(super) style: &'a TextStyle,
    pub(super) metrics: CellMetrics,
}

impl Sizes {
    /// Read the rows of `table` that have been completed since the last time. This moves nothing yet.
    ///
    /// Every row is read as it is when closed, so opening a long link destination doesn't resize the table around it.
    /// The last row is left alone while it is arriving, since a long word looks like a short one until then. So is a
    /// line with more cells than there are columns, which is drawn across all of them.
    fn read(
        &mut self,
        table: &TableRows,
        rows: &[Row],
        sentences: &[RowSentence],
        face: &Face<'_>,
        window: &Window,
        cx: &mut App,
    ) {
        let size = face.metrics.font_size();
        if self.size != size {
            *self = Sizes {
                size,
                ..Sizes::default()
            };
        }
        let end = table.rows.end - usize::from(table.arriving);
        if self.measured_tail && self.tail != table.tail {
            self.read -= 1;
            if let Some(sizing) = self.sizing.take() {
                self.sizing = Some(sizing.without_last_row());
            }
        }
        self.tail = table.tail;
        self.measured_tail =
            table.tail.is_some() && matches!(rows[end - 1].text, RowText::Cells { .. });
        for index in table.rows.start + self.read..end {
            let row = &rows[index];
            if !matches!(row.text, RowText::Cells { .. }) {
                continue;
            }
            render_count::record(MEASURED_ROWS, cx);
            let measure = |sentence: &RowSentence| -> Vec<Value> {
                let cells = sentence.texts.iter();
                cells
                    .map(|(cell, _)| {
                        let line = cell.shaped(face.style, size, MEASURED, window);
                        Value::new(&Measured::new(&line, face.metrics.char_width()))
                    })
                    .collect()
            };
            // A single revealed address can be wider than the whole table. It wraps in the
            // label's column, including when a zoom change makes us measure again.
            let values = if sentences[index].has_reveal
                || row.line.as_ref().is_some_and(|(_, open)| *open)
            {
                let mut closed = row.clone();
                if let Some((_, open)) = &mut closed.line {
                    *open = false;
                }
                measure(&row_sentence(index, &closed))
            } else {
                measure(&sentences[index])
            };
            match &mut self.sizing {
                Some(sizing) => sizing.push(values),
                None => self.sizing = Some(Sizing::new(values)),
            }
        }
        self.read = end - table.rows.start;
    }

    /// Choose the columns for what has been read, in a pane with `room` cells for them, if there is anything new to
    /// choose them for. If they may not move now, say until when, and leave them as they are. A table that isn't
    /// `growing` any more gets the ones it keeps, also when lost output cut it off, so that a reattach finds the same.
    ///
    /// `hand` says that the user is holding on to something, and `pan` for how much longer the table counts as being
    /// panned. Neither keeps a table from getting its first columns, since then there are none to hold still.
    ///
    /// Where the pane's edge is dragged, the best way to share the pane can change back and forth. So the first of
    /// several changes in a row gets the best columns at once, which is all there is to a sidebar that opens or a
    /// window that is maximized. The others only adapt what is there, until the pane has kept its width for a moment.
    fn weigh(
        &mut self,
        growing: bool,
        room: f32,
        hand: bool,
        pan: Option<Duration>,
        now: Instant,
        cx: &mut App,
    ) -> Option<Hold> {
        let room = room.floor();
        let since = |at: Instant| now.saturating_duration_since(at);
        if self.room != Some(room) {
            self.resizing = self.resized.is_some_and(|at| since(at) < REST);
            self.resized = self.room.replace(room).map(|_| now);
        }
        let next = Weighed {
            read: self.read,
            tail: self.tail,
            growing,
            room,
        };
        let sizing = self.sizing.as_mut()?;
        if self.weighed == Some(next) {
            return None;
        }
        if self.weighed.is_some() {
            if hand {
                return Some(Hold::Hand);
            }
            let rest = self
                .resized
                .filter(|_| self.resizing)
                .and_then(|at| REST.checked_sub(since(at)))
                .filter(|left| !left.is_zero());
            if let Some(left) = pan.max(rest) {
                return Some(Hold::For(left));
            }
        }
        render_count::record(WEIGHED_TABLES, cx);
        if growing {
            sizing.refine(room);
        } else {
            sizing.settle(room);
        }
        self.weighed = Some(next);
        None
    }

    /// The columns' widths in a pane with `room` for them.
    fn widths(&self, room: Pixels, cell: Pixels) -> Rc<[Pixels]> {
        let widths = self
            .sizing
            .as_ref()
            .map(|sizing| sizing.widths(room / cell));
        widths
            .unwrap_or_default()
            .into_iter()
            .map(|width| cell * width)
            .collect()
    }
}

impl Tables {
    /// Every table's grid for this frame, in transcript order, given the pane's `width` for transcript text.
    /// `sentences` are those of `rows`. Forgets the tables that are gone.
    ///
    /// Rows that come in can move a table's columns ([`Sizing`]). `hand` says that the user has pressed something in
    /// the transcript and not let go yet. Then every table's columns stay, since one that gets shorter also moves
    /// whatever is below it. Dragging one table's scrollbar or panning it only keeps its own. What was held back is
    /// made up for in the first layout after that. The caller sees to it that there is one ([`Self::waits_for_hand`],
    /// [`Self::wake`]).
    #[allow(clippy::too_many_arguments, reason = "all of them describe one frame")]
    pub(super) fn lay_out(
        &mut self,
        tables: &[TableRows],
        rows: &[Row],
        sentences: &[RowSentence],
        width: Pixels,
        unchanged_until: usize,
        face: &Face<'_>,
        hand: bool,
        window: &Window,
        cx: &mut App,
    ) -> Vec<Grid> {
        let now = cx.background_executor().now();
        let ids: std::collections::HashSet<TableId> = tables.iter().map(|table| table.id).collect();
        self.held.retain(|id, _| ids.contains(id));
        self.pans.retain(|id| ids.contains(id));
        self.dragged = self.dragged.filter(|id| ids.contains(id));
        self.waits_for_hand = false;
        self.wake = None;
        let cell = face.metrics.char_width();
        let grids: Vec<Grid> = tables
            .iter()
            .map(|table| {
                let held = self.held.entry(table.id).or_insert_with(|| {
                    let handle = || cx.focus_handle().tab_stop(true);
                    Held {
                        sizes: Sizes::default(),
                        stop: handle(),
                        copy: handle(),
                        copy_feedback: cx.new(|_| CopyFeedback::default()),
                        most: px(0.),
                    }
                });
                // A click can already have copied the new rows before layout
                // measures them. Check actual bytes only when a confirmed
                // table changes, never on ordinary redraws.
                if held.copy_feedback.read(cx).confirming()
                    && (!table.complete
                        || (table.rows.end > unchanged_until
                            || held.sizes.read != table.rows.len())
                            && !held
                                .copy_feedback
                                .read(cx)
                                .confirming_text(&table.clipboard_text(sentences)))
                {
                    held.copy_feedback = cx.new(|_| CopyFeedback::default());
                }
                held.sizes.read(table, rows, sentences, face, window, cx);
                // The first column's padding hangs into the gutter, so its text lines up with the prose around it.
                let quote = if rows[table.rows.start].indented {
                    cell * 2.
                } else {
                    px(0.)
                };
                // In a narrow pane the indentation gives way before the text does.
                let width = width - quote;
                let indent = (cell * table.indent as f32).min(width.max(px(0.)) * 0.5);
                let room = (width - indent + cell * PADDING).max(cell);
                let hand = hand || self.dragged == Some(table.id);
                let pan = self.pans.panning(table.id, now);
                match held
                    .sizes
                    .weigh(table.growing, room / cell, hand, pan, now, cx)
                {
                    Some(Hold::Hand) => self.waits_for_hand = true,
                    Some(Hold::For(left)) => {
                        self.wake = Some(self.wake.map_or(left, |wake| wake.min(left)));
                    }
                    None => {}
                }
                let widths = held.sizes.widths(room, cell);
                let total = widths.iter().fold(px(0.), |sum, width| sum + *width);
                let view = total.min(room);
                held.most = most(total, view);
                Grid {
                    id: table.id,
                    rows: table.rows.clone(),
                    complete: table.complete,
                    aligns: table.columns.clone(),
                    widths,
                    total,
                    view,
                    pan: self.pans.offset(table.id, held.most),
                    indent,
                    stop: held.stop.clone(),
                    copy: held.copy.clone(),
                    copy_feedback: held.copy_feedback.clone(),
                }
            })
            .collect();
        if self.dragged.is_some_and(|id| self.most(id) == Some(px(0.))) {
            // The bar went away under the drag, which ends it without a word.
            self.dragged = None;
        }
        grids
    }

    /// Whether a table's columns may move as soon as the user lets go. It then takes another layout.
    pub(super) fn waits_for_hand(&self) -> bool {
        self.waits_for_hand
    }

    /// How long after the last layout to make another one, for a table whose columns were held back because it had just
    /// been panned or the pane resized.
    pub(super) fn wake(&self) -> Option<Duration> {
        self.wake
    }

    /// End whatever the user is doing to a table: dragging its scrollbar or panning it. For when the rest of it may
    /// never be heard of, as when the window loses focus.
    pub(super) fn let_go(&mut self) {
        self.dragged = None;
        self.pans.let_go();
    }

    /// The table control that has keyboard focus, if one does.
    pub(super) fn focused(&self, window: &Window) -> Option<FocusHandle> {
        self.held
            .values()
            .flat_map(|held| [&held.stop, &held.copy])
            .find(|control| control.is_focused(window))
            .cloned()
    }

    /// Whether a table itself has keyboard focus, rather than its Copy table button.
    pub(super) fn stop_focused(&self, window: &Window) -> bool {
        self.held.values().any(|held| held.stop.is_focused(window))
    }

    /// How far right the view of table `id` can go, by the last layout.
    pub(super) fn most(&self, id: TableId) -> Option<Pixels> {
        Some(self.held.get(&id)?.most)
    }

    /// The rows of every table whose text is elsewhere from left to right than in the last frame, a new table's
    /// included, maybe under a pointer that is resting there. A pan of the user's is among them, which the view has
    /// usually acted on already. Hearing of it again matters only if the pointer moved or pressed since.
    pub(super) fn moved_sideways(&mut self, grids: &[Grid]) -> Vec<Range<usize>> {
        let now = grids
            .iter()
            .map(|grid| (grid.id, Drawn::new(grid)))
            .collect();
        let last = std::mem::replace(&mut self.drawn, now);
        grids
            .iter()
            .filter(|grid| last.get(&grid.id) != Some(&Drawn::new(grid)))
            .map(|grid| grid.rows.clone())
            .collect()
    }

    /// The wide table under the pointer, by the frame on screen.
    pub(super) fn under_pointer(&self, window: &Window) -> Option<TableId> {
        self.shown
            .tables
            .borrow()
            .iter()
            .find(|(_, hitbox)| hitbox.should_handle_scroll(window))
            .map(|(id, _)| *id)
    }
}

/// A table's rows with its heading and scrollbar.
///
/// Once the heading reaches the top of the view it stays there until the table's last row pushes it out.
///
/// The scrollbar has its own place under the last row. While that place is below the view, the bar is drawn at the
/// bottom of the view instead, or right under the heading if there is no more room than that, and the rows it would
/// cover are cut off above it, as they are below a pinned heading. Cutting them off rather than drawing over them means
/// that what can't be seen can't be clicked either, and no text shows through.
pub(super) struct TableBlock {
    pub(super) id: TableId,
    pub(super) heading_row: usize,
    pub(super) tools: AnyElement,
    pub(super) head: AnyElement,
    pub(super) body: Vec<AnyElement>,
    /// Only a table that doesn't fit has one.
    pub(super) rail: Option<AnyElement>,
    pub(super) shown: Rc<Shown>,
}

/// The layout of [`TableBlock`]'s parts.
pub(super) struct BlockLayout {
    head: LayoutId,
    rail: Option<LayoutId>,
}

impl Element for TableBlock {
    type RequestLayoutState = BlockLayout;
    /// Where the body may draw.
    type PrepaintState = Bounds<Pixels>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, BlockLayout) {
        let head = self.head.request_layout(window, cx);
        let mut parts = vec![self.tools.request_layout(window, cx), head];
        for row in &mut self.body {
            parts.push(row.request_layout(window, cx));
        }
        let rail = self
            .rail
            .as_mut()
            .map(|rail| rail.request_layout(window, cx));
        parts.extend(rail);
        let style = Style {
            display: gpui::Display::Flex,
            flex_direction: gpui::FlexDirection::Column,
            size: size(relative(1.).into(), gpui::Length::Auto),
            ..Style::default()
        };
        let layout = window.request_layout(style, parts, cx);
        (layout, BlockLayout { head, rail })
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut BlockLayout,
        window: &mut Window,
        cx: &mut App,
    ) -> Bounds<Pixels> {
        let view = window.content_mask().bounds;
        if self.rail.is_some() {
            // Hit tests cut it to the view themselves.
            let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
            self.shown.tables.borrow_mut().push((self.id, hitbox));
        }
        self.tools.prepaint(window, cx);
        let mut head = window.layout_bounds(layout.head);
        let rail = layout.rail.map(|rail| window.layout_bounds(rail));
        let end = rail.map_or(bounds.bottom(), |rail| rail.top());
        let pins = head.size.height <= view.size.height * PINNED;
        let taken = rail.map_or(px(0.), |rail| rail.size.height)
            + if pins { head.size.height } else { px(0.) };
        let (mut up, mut down) = self.shown.across.get();
        if head.top() < view.top() && bounds.bottom() > view.top() {
            up = taken;
        }
        if head.top() < view.bottom() && bounds.bottom() > view.bottom() {
            down = taken;
        }
        self.shown.across.set((up, down));
        let above = view.top() - head.top();
        let most = end - head.bottom();
        // Less of the table than the heading's height pushes a pinned heading out. One that is too tall takes no room,
        // however little is left.
        let room = if pins {
            (above <= most).then_some(head.size.height)
        } else {
            (view.top() < end).then_some(px(0.))
        };
        if above > px(0.) && room.is_some() {
            self.shown.room.set(room);
        }
        let pinned = if pins {
            above.min(most).max(px(0.))
        } else {
            px(0.)
        };
        head.origin.y += pinned;
        if pinned > px(0.) && head.bottom() > view.top() {
            self.shown.pinned.set(head.bottom() - view.top());
            self.shown.pinned_row.set(Some(self.heading_row));
        }
        let mut body = Bounds::from_corners(
            point(view.left(), head.bottom()),
            point(view.right(), bounds.bottom()),
        );
        window.with_element_offset(Point::new(px(0.), pinned), |window| {
            self.head.prepaint(window, cx)
        });
        let shift = rail.map_or(px(0.), |place| {
            let shift = (view.bottom() - place.bottom())
                .max(head.bottom() - place.top())
                .min(px(0.));
            let mut drawn = place;
            drawn.origin.y += shift;
            if drawn.intersects(&view) {
                self.shown
                    .last_rail
                    .set(Some(PlacedRail { rail: drawn, view }));
            }
            body.size.height = place.top() + shift - body.top();
            shift
        });
        // The order here is the reading order for assistive technology, so the scrollbar comes after the rows.
        window.with_content_mask(Some(ContentMask { bounds: body }), |window| {
            for row in &mut self.body {
                row.prepaint(window, cx);
            }
        });
        if let Some(rail) = &mut self.rail {
            window.with_element_offset(Point::new(px(0.), shift), |window| {
                rail.prepaint(window, cx)
            });
        }
        body
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut BlockLayout,
        body: &mut Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.tools.paint(window, cx);
        self.head.paint(window, cx);
        window.with_content_mask(Some(ContentMask { bounds: *body }), |window| {
            for row in &mut self.body {
                row.paint(window, cx);
            }
        });
        if let Some(rail) = &mut self.rail {
            rail.paint(window, cx);
        }
    }
}

/// Keep the transcript's jump button clear of the table arrows (R-PW8TS).
///
/// Only prepaint knows both the button's actual height and where the transcript
/// clamped the last table's scrollbar. The transcript prepaints first so the
/// button and its hitbox can move together without waiting for another frame.
pub(super) struct JumpButton {
    pub(super) button: AnyElement,
    /// Room to leave for the right arrow when there is no room above the rail.
    pub(super) arrow_width: Pixels,
    pub(super) shown: Rc<Shown>,
}

impl Element for JumpButton {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.button.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let shift = self
            .shown
            .last_rail
            .get()
            .filter(|placed| placed.rail.intersects(&bounds))
            .map_or_else(Point::default, |PlacedRail { rail, view }| {
                if rail.top() - bounds.size.height >= view.top() {
                    point(px(0.), rail.top() - bounds.bottom())
                } else {
                    // A form can leave just one line for the transcript. Keep the
                    // button's center in reach even when the whole button won't fit.
                    let down = (view.top() - bounds.top()).max(px(0.));
                    point(
                        -self.arrow_width,
                        down.min(view.center().y - bounds.center().y).max(px(0.)),
                    )
                }
            });
        window.with_element_offset(shift, |window| {
            self.button.prepaint(window, cx);
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.button.paint(window, cx);
    }
}
