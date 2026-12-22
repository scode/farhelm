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

use gpui::{
    AnyElement, App, Bounds, ContentMask, Element, ElementId, FocusHandle, GlobalElementId, Hitbox,
    HitboxBehavior, InspectorElementId, IntoElement, LayoutId, Pixels, Point, Style, TextStyle,
    Window, point, px, relative, size,
};

use super::columns::{Column, Measured, PADDING, fit};
use super::pan::{Pans, TableId};
use super::table::Align;
use super::transcript::{Row, RowText, TableRows};
use super::view::row_sentence;
use crate::terminal::CellMetrics;

/// How many body rows decide the widths of a table's columns.
const SAMPLED: usize = 3;

/// At most this many bytes of a cell are shaped to size its column. A column is never made as wide as that.
const MEASURED: usize = 4096;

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
    /// The table's own Tab stop, for panning it from the keyboard.
    pub(super) stop: FocusHandle,
    pub(super) copy: FocusHandle,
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
    drawn: HashMap<TableId, Rc<[Pixels]>>,
}

/// What the frame on screen says about its wide tables. Each frame starts it afresh.
#[derive(Default)]
pub(super) struct Shown {
    /// Their visible parts as the last frame's hit test has them, which knows about anything drawn over them.
    tables: RefCell<Vec<(TableId, Hitbox)>>,
    /// How far down from the view's top a pinned heading reaches.
    pinned: Cell<Pixels>,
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
    most: Pixels,
}

/// What a table's rows say about its columns, as far as they have been read.
#[derive(Default)]
struct Sizes {
    /// The text size it was measured at.
    size: Pixels,
    columns: Vec<Column>,
    /// How many body rows `columns` comes from.
    sampled: usize,
    /// The widest character in each column, of the ones that can be wider than a cell or two.
    widest: Vec<f32>,
    /// How many of the table's rows `widest` covers.
    scanned: usize,
}

/// The face and size a table is drawn in.
pub(super) struct Face<'a> {
    pub(super) style: &'a TextStyle,
    pub(super) metrics: CellMetrics,
}

impl Sizes {
    /// Read whatever rows of `table` have been completed since the last time. The heading and the first [`SAMPLED`]
    /// body rows that fit its columns settle the widths. `frozen` puts that off.
    ///
    /// Every row is read as it is when closed, so opening a long link destination doesn't resize the table around it.
    /// The last row is left alone while it is arriving, since a long word looks like a short one until then.
    fn read(
        &mut self,
        table: &TableRows,
        rows: &[Row],
        face: &Face<'_>,
        frozen: bool,
        window: &Window,
    ) {
        let size = face.metrics.font_size();
        if self.size != size {
            *self = Sizes {
                size,
                widest: vec![0.; table.columns.len()],
                ..Sizes::default()
            };
        }
        let rows = &rows[table.rows.clone()];
        let rows = &rows[..rows.len() - usize::from(table.arriving)];
        let measure = |row: &Row| -> Vec<Measured> {
            let mut row = row.clone();
            if let Some((_, open)) = &mut row.line {
                *open = false;
            }
            row_sentence(0, &row)
                .texts
                .iter()
                .map(|(cell, _)| {
                    let line = cell.shaped(face.style, size, MEASURED, window);
                    Measured::new(&line, face.metrics.char_width())
                })
                .collect()
        };
        let sample: Vec<&Row> = rows
            .iter()
            .skip(1)
            .filter(|row| matches!(row.text, RowText::Cells { .. }))
            .take(SAMPLED)
            .collect();
        if self.columns.is_empty() || (sample.len() != self.sampled && !frozen) {
            let titles = rows.first().map(measure).unwrap_or_default();
            let mut values: Vec<Vec<Measured>> = titles.iter().map(|_| Vec::new()).collect();
            for row in &sample {
                for (column, value) in values.iter_mut().zip(measure(row)) {
                    if !value.is_empty() {
                        column.push(value);
                    }
                }
            }
            self.columns = titles
                .iter()
                .zip(&values)
                .map(|(title, values)| Column::new(title, values))
                .collect();
            self.sampled = sample.len();
        }
        for row in &rows[self.scanned.min(rows.len())..] {
            let RowText::Cells { cells, .. } = &row.text else {
                continue;
            };
            // Only these can hold a character that is wider than any column gets to be narrow.
            let wide =
                |cell: &Vec<super::transcript::Span>| cell.iter().any(|span| !span.text.is_ascii());
            if !cells.iter().any(wide) {
                continue;
            }
            for (widest, value) in self.widest.iter_mut().zip(measure(row)) {
                *widest = widest.max(value.widest());
            }
        }
        self.scanned = rows.len();
    }

    /// The columns' widths in a pane with `room` for them.
    fn widths(&self, room: Pixels, cell: Pixels) -> Rc<[Pixels]> {
        let columns: Vec<Column> = self
            .columns
            .iter()
            .zip(&self.widest)
            .map(|(column, widest)| column.holding(*widest))
            .collect();
        fit(&columns, room / cell)
            .into_iter()
            .map(|width| cell * width)
            .collect()
    }
}

impl Tables {
    /// Every table's grid for this frame, in transcript order, given the pane's width for transcript text. Forgets the
    /// tables that are gone.
    pub(super) fn lay_out(
        &mut self,
        tables: &[TableRows],
        rows: &[Row],
        width: Pixels,
        face: &Face<'_>,
        window: &Window,
        cx: &mut App,
    ) -> Vec<Grid> {
        let ids: std::collections::HashSet<TableId> = tables.iter().map(|table| table.id).collect();
        self.held.retain(|id, _| ids.contains(id));
        self.pans.retain(|id| ids.contains(id));
        self.dragged = self.dragged.filter(|id| ids.contains(id));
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
                        most: px(0.),
                    }
                });
                let frozen = self.dragged == Some(table.id);
                held.sizes.read(table, rows, face, frozen, window);
                // The first column's padding hangs into the gutter, so its text lines up with the prose around it.
                let quote = if rows[table.rows.start].indented {
                    cell * 2.
                } else {
                    px(0.)
                };
                let room = (width - quote + cell * PADDING).max(cell);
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
                    stop: held.stop.clone(),
                    copy: held.copy.clone(),
                }
            })
            .collect();
        if self.dragged.is_some_and(|id| self.most(id) == Some(px(0.))) {
            // The bar went away under the drag, which ends it without a word.
            self.dragged = None;
        }
        grids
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

    /// The rows of every table whose columns are other than in the last frame, a new table's included. Their text has
    /// then moved, maybe under a pointer that is resting there.
    pub(super) fn columns_moved(&mut self, grids: &[Grid]) -> Vec<Range<usize>> {
        let now = grids
            .iter()
            .map(|grid| (grid.id, grid.widths.clone()))
            .collect();
        let last = std::mem::replace(&mut self.drawn, now);
        grids
            .iter()
            .filter(|grid| last.get(&grid.id) != Some(&grid.widths))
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

impl IntoElement for TableBlock {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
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
