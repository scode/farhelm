//! Where the transcript's rows are, kept from one frame to the next.
//!
//! A row's height is only known once it has been laid out, but it doesn't change unless something it depends on does.
//! So [`Geometry`] keeps every row's height with what it was measured under, and adds the heights up to places. That is
//! enough to say where any row is without laying it out again.
//! The same measurements refresh a folded title's visible byte limit in its cached sentence. A clock that grows
//! wider can shorten the title without changing its height. Keep the limit across culling so Copy needs no layout.
//!
//! What a height depends on, and what forgets it when that changes:
//!
//! - What the row says and how it is folded: [`Geometry::follow`], for every new layout of the transcript.
//! - The pane's width, the text size and the display's scale: [`Room`].
//! - The columns and the indentation of the table the row is in: [`Geometry::begin`].
//! - How many characters the time beside the row has, since the text wraps beside it: [`Clocks`].
//! - Whether a line under a prompt says what it waits for, and how many characters that line has: [`Clocks`] too, since
//!   such a line comes and counts with time alone.
//!
//! Heights are whole numbers of the display's own pixels. GPUI rounds every length in a row before it lays the row out,
//! so nothing is lost by that, also where the display's scale is a fraction. Adding them up is exact however many there
//! are, which adding up fractions of a pixel wouldn't be.
//!
//! Nothing of a frame is kept beyond it. GPUI's layout ids in particular mean nothing afterwards.
//!
//! ## The rows in reach
//!
//! What the heights are for: a row that is far from what the reader sees isn't drawn at all, and blank space of its
//! exact height stands in for it ([`Geometry::run`]). Only the heading of a table always is. One rule carries this: a
//! row is left out only if its height is known. So a transcript that is drawn for the first time, or at another text
//! size, is drawn whole, once. Only a pane that got another width goes by the old heights for one frame, and only for
//! rows out of view ([`Geometry::read`]).
//!
//! Which rows are in reach is decided before the layout, from the place that the frame is going to hold still
//! ([`Look`]). Around it goes one more height of the view in both directions ([`Geometry::reach`]). A pane that got
//! higher or wider since the last frame is found out only by the layout, and there must be no blank space in view for
//! that frame either. So the rows also have to fill the whole window, if each of them were a single line.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ops::Range;
use std::rc::Rc;
use std::time::SystemTime;

use gpui::{AnyElement, App, ElementId, LayoutId, Pixels, Window, px, relative, size};

use super::grid::Grid;
use super::pan::TableId;
use super::tally::{self, Stage};
use super::transcript::{Block, Mark, Row, RowText, Timing};
use super::waits::Wait;
use crate::terminal::CellMetrics;

// ---- Which row it is -----------------------------------------------------------------------------------------------

/// What makes a row the same row in another layout of the transcript, whatever its index is there and whatever it says
/// by then.
///
/// A row's index can't be that, since a fold or a trim above it changes the index. What it says can't be either: two
/// rows can say the same.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct RowIdentity {
    source: Option<(u64, usize)>,
    attachment: Option<usize>,
    /// The drawer it heads, by occurrence. A group's heading has no source of its own.
    drawer: Option<(u64, Option<usize>)>,
    /// It is the heading of all the work between two replies. A group of calls at the start of that work has a heading
    /// with the same occurrence.
    work: bool,
}

impl RowIdentity {
    pub(super) fn of(row: &Row) -> Self {
        Self {
            source: row.source,
            attachment: row.attachment,
            drawer: row
                .drawer
                .as_ref()
                .map(|head| (head.occurrence, head.attachment)),
            work: matches!(row.text, RowText::Work(_)),
        }
    }
}

// ---- Heights and places --------------------------------------------------------------------------------------------

/// A length in the display's own pixels.
type Dots = i64;

/// What every row's height depends on at once.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Room {
    /// The window's width. It is known before the layout, and when it changes the transcript's width most likely does.
    pub(super) window: Pixels,
    pub(super) width: Pixels,
    pub(super) metrics: CellMetrics,
    pub(super) scale: f32,
}

/// What a row's height depends on that is neither in the row nor the same for all of them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Shape {
    /// How many characters the time beside it has. None without one.
    clock: usize,
    /// How many characters the wait line under it has. None without one.
    wait: usize,
    /// It ends the band of a sent prompt, which leaves some room below its last line ([`ends_prompt`]).
    ends_prompt: bool,
}

/// Whether row `index` is the last of a sent prompt's. That depends on the row after it, so it is no part of the row.
pub(super) fn ends_prompt(rows: &[Row], index: usize) -> bool {
    rows[index].block == Block::Prompt
        && !rows
            .get(index + 1)
            .is_some_and(|next| next.block == Block::Prompt && next.mark != Mark::Prompt)
}

/// A table's parts that aren't rows, as last laid out.
struct Table {
    id: TableId,
    rows: Range<usize>,
    /// The columns its rows were measured with.
    widths: Rc<[Pixels]>,
    /// The indentation they were measured with. A row with too many cells wraps in what it leaves of the pane, and in a
    /// narrow pane it changes with the pane's width while the columns stay as they are.
    indent: Pixels,
    /// The line above its heading.
    tools: Dots,
    /// The scrollbar below its last row. Nothing for a table that fits.
    rail: Dots,
}

/// Something in the content that takes up height.
#[derive(Clone, Copy, Debug)]
enum Part {
    Row(usize),
    /// The line above the heading of a table, by the table's number in the transcript.
    Tools(usize),
    /// The scrollbar of a table, by the same number.
    Rail(usize),
}

/// The rows' heights and places. Shared with the elements that report to it while a frame is laid out.
#[derive(Clone, Default)]
pub(super) struct Geometry(Rc<RefCell<Index>>);

#[derive(Default)]
struct Index {
    room: Option<Room>,
    /// By row of the layout that is about to be drawn. A row whose height isn't known has to be laid out to learn it.
    heights: Vec<Option<Dots>>,
    /// Every height is known, and `places` go by them.
    settled: bool,
    /// What each of those heights was measured under, or will be.
    shapes: Vec<Shape>,
    tables: Vec<Table>,
    /// This frame's layout ids.
    laid: Vec<(Part, LayoutId)>,
    /// By row of the layout that was drawn last, from where the first table's tools or else the first row starts.
    places: Vec<Range<Dots>>,
    /// How far that is below the top of the scrolled content. That includes the spare room above a short transcript
    /// (R-Q76YA).
    above: Dots,
    /// The first row has moved since [`Geometry::take_moved`] last asked.
    moved: bool,
}

/// What a frame holds still, which decides what can be seen in it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Look {
    /// Draw every row, whether it can be seen or not.
    All,
    /// The end of the transcript stays at the bottom of the view.
    End,
    /// The top of `row` stays `at` below the top of the view, or above it if that is negative.
    Row { row: usize, at: Pixels },
}

/// The rows to draw in a frame, as ranges in order with others between them.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Reach(Vec<Range<usize>>);

/// What stands in the place of some rows.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Piece {
    /// The row itself.
    Row(usize),
    /// Rows out of reach, as nothing but their height together.
    Gap(Gap),
}

impl Geometry {
    /// The transcript was laid out again: `rows` took the place of `old`. Rows at the beginning and at the end that are
    /// what they were keep their heights. A fold or new output changes only what is in between, so nothing looks for
    /// the rest. A trim usually leaves neither end as it was, and then every row is measured again.
    ///
    /// The places stay those of the last frame, which is what finds the reader's place again.
    ///
    /// Returns how many rows at the beginning are what they were.
    pub(super) fn follow(&self, old: &[Row], rows: &[Row], clocks: &Clocks) -> usize {
        let index = &mut *self.0.borrow_mut();
        let heights = std::mem::take(&mut index.heights);
        debug_assert_eq!(heights.len(), old.len());
        let shapes = (0..rows.len())
            .map(|row| Shape {
                clock: clocks.characters(row),
                wait: clocks.wait_characters(row),
                ends_prompt: ends_prompt(rows, row),
            })
            .collect();
        let was = std::mem::replace(&mut index.shapes, shapes);
        index.settled = false;
        let same = |(before, after): &(&Row, &Row)| {
            tally::count(Stage::RowsCompared, 1);
            before == after
        };
        let head = old.iter().zip(rows).take_while(same).count();
        let tail = old[head..]
            .iter()
            .rev()
            .zip(rows[head..].iter().rev())
            .take_while(same)
            .count();
        index.heights = (0..rows.len())
            .map(|row| {
                let before = if row < head {
                    row
                } else if row >= rows.len() - tail {
                    row + old.len() - rows.len()
                } else {
                    return None;
                };
                heights[before].filter(|_| was[before] == index.shapes[row])
            })
            .collect();
        head
    }

    /// A revealed URL can wrap a row without changing its source or the table's columns.
    /// Keep the previous positions until the reader's anchor has been chosen.
    pub(super) fn reflow(&self, row: usize) {
        let mut index = self.0.borrow_mut();
        index.heights[row] = None;
        index.settled = false;
    }

    /// Start a frame of `window` that draws the tables `grids` in the text size of `metrics`. The times beside the rows
    /// `changed`, or the wait lines under them, have another number of characters in `clocks` than in the last one.
    /// Heights that no longer hold are forgotten.
    ///
    /// GPUI can lay out a view that it then doesn't place, which would leave that frame's ids behind.
    pub(super) fn begin(
        &self,
        window: &Window,
        metrics: CellMetrics,
        grids: &[Grid],
        clocks: &Clocks,
        changed: &[usize],
    ) {
        let index = &mut *self.0.borrow_mut();
        index.laid.clear();
        if index
            .room
            .is_some_and(|room| room != Room::of(window, room.width, metrics))
        {
            index.heights.fill(None);
            index.settled = false;
        }
        index.settled &= changed.is_empty();
        for &row in changed {
            index.shapes[row].clock = clocks.characters(row);
            index.shapes[row].wait = clocks.wait_characters(row);
            index.heights[row] = None;
        }
        let was = std::mem::take(&mut index.tables);
        let mut was: HashMap<TableId, Table> =
            was.into_iter().map(|table| (table.id, table)).collect();
        index.tables = grids
            .iter()
            .map(|grid| {
                let mut table = was.remove(&grid.id).unwrap_or_else(|| Table {
                    id: grid.id,
                    rows: 0..0,
                    widths: Rc::default(),
                    indent: Pixels::ZERO,
                    tools: 0,
                    rail: 0,
                });
                if table.widths != grid.widths || table.indent != grid.indent {
                    index.settled = false;
                    index.heights[grid.rows.clone()].fill(None);
                    table.widths = grid.widths.clone();
                    table.indent = grid.indent;
                }
                table.rows = grid.rows.clone();
                // One that is drawn says how tall it is after the layout. One that isn't any more says nothing.
                if !grid.overflows() && std::mem::take(&mut table.rail) != 0 {
                    index.settled = false;
                }
                table
            })
            .collect();
    }

    /// The rows that a frame has to draw to leave no blank space in view, and one more height of the view in both
    /// directions. The view was `view` high in the last frame and can be up to `window` high in this one.
    ///
    /// Every row whose height isn't known is among them. What else is in the content, like a table's tools, counts for
    /// nothing here, which only makes it more rows.
    pub(super) fn reach(&self, look: Look, view: Pixels, window: Pixels) -> Reach {
        let index = &*self.0.borrow();
        let rows = index.heights.len();
        let Some(room) = index.room.filter(|_| look != Look::All) else {
            return Reach(std::iter::once(0..rows).collect());
        };
        let dots = |length: Pixels| (f32::from(length) * room.scale).ceil() as Dots;
        let (view, window) = (dots(view), dots(window));
        // No row is lower than one line of text.
        let line = (f32::from(room.metrics.line_height()) * room.scale).floor() as Dots;
        // How many of `heights` it takes to go on for `far`, also if a height isn't what it was, and up to `seen` can
        // be in view.
        let enough = |heights: &mut dyn Iterator<Item = &Option<Dots>>, seen: Dots, far: Dots| {
            let (mut count, mut known) = (0, 0);
            for height in heights {
                if known >= far && line * count >= seen {
                    break;
                }
                count += 1;
                known += height.unwrap_or(0);
            }
            usize::try_from(count).unwrap_or(0)
        };
        let far = window.max(2 * view);
        let end = || rows - enough(&mut index.heights.iter().rev(), window, far);
        let near = match look {
            Look::All | Look::End => end()..rows,
            Look::Row { row, at } => {
                let at = dots(at);
                let (above, below) = index.heights.split_at(row.min(rows));
                let (over, under) = (at.max(0), -at.min(0));
                let first = above.len() - enough(&mut above.iter().rev(), over, over + view);
                let last = above.len() + enough(&mut below.iter(), window + under, far + under);
                // The content can end above the bottom of the view then, and GPUI scrolls back to where it doesn't.
                let first = if last == rows {
                    first.min(end())
                } else {
                    first
                };
                first..last
            }
        };
        if index.settled {
            return Reach(vec![near]);
        }
        let mut reach: Vec<Range<usize>> = Vec::new();
        for (row, height) in index.heights.iter().enumerate() {
            if height.is_some() && !near.contains(&row) {
                continue;
            }
            match reach.last_mut().filter(|last| last.end == row) {
                Some(last) => last.end += 1,
                None => reach.push(row..row + 1),
            }
        }
        Reach(reach)
    }

    /// What to draw for `rows`, one after the other: those in `reach`, and gaps for the rest.
    pub(super) fn run(&self, rows: Range<usize>, reach: &Reach) -> Vec<Piece> {
        let index = self.0.borrow();
        let gap = |rows: Range<usize>| {
            let heights = index.heights[rows].iter();
            Piece::Gap(Gap(
                index.pixels(heights.map(|height| height.unwrap_or(0)).sum())
            ))
        };
        let mut pieces = Vec::new();
        let mut next = rows.start;
        let first = reach.0.partition_point(|drawn| drawn.end <= rows.start);
        for drawn in &reach.0[first..] {
            let drawn = drawn.start.max(rows.start)..drawn.end.min(rows.end);
            if drawn.is_empty() {
                break;
            }
            if next < drawn.start {
                pieces.push(gap(next..drawn.start));
            }
            next = drawn.end;
            pieces.extend(drawn.map(Piece::Row));
        }
        if next < rows.end {
            pieces.push(gap(next..rows.end));
        }
        pieces
    }

    /// Draw `child` as row `row`.
    pub(super) fn row(&self, row: usize, child: AnyElement) -> Placed {
        self.part(Part::Row(row), child)
    }

    /// Draw `child` above the heading of the `nth` table.
    pub(super) fn tools(&self, nth: usize, child: AnyElement) -> Placed {
        self.part(Part::Tools(nth), child)
    }

    /// Draw `child` below the last row of the `nth` table.
    pub(super) fn rail(&self, nth: usize, child: AnyElement) -> Placed {
        self.part(Part::Rail(nth), child)
    }

    fn part(&self, part: Part, child: AnyElement) -> Placed {
        Placed {
            part,
            child,
            geometry: self.clone(),
        }
    }

    /// Take the heights from the layout just computed and place every row by them. `origin` is where in the window the
    /// scrolled content would start at offset zero, and `room` is what the frame was really laid out in.
    ///
    /// This is between the layout and the scroller's own prepaint, which is the one moment when the new places are
    /// known and the scroll offset can still change for the same frame.
    ///
    /// Returns whether it takes another frame to know every height, because the pane has got another width. The rows
    /// that were drawn have been laid out for that, so no gap is in view (a table's columns follow in the next frame).
    /// The gaps still have the heights of the old width, and with them how far the transcript can be scrolled.
    #[must_use]
    pub(super) fn read(&self, origin: Pixels, room: Room, window: &mut Window) -> bool {
        let index = &mut *self.0.borrow_mut();
        let dots = |length: Pixels| (f32::from(length) * room.scale).round() as Dots;
        let same = index.room.replace(room) == Some(room);
        let laid = std::mem::take(&mut index.laid);
        let drawn: Vec<(usize, Dots)> = laid
            .iter()
            .filter_map(|(part, id)| match part {
                Part::Row(row) => Some((*row, dots(window.layout_bounds(*id).top() - origin))),
                Part::Tools(_) | Part::Rail(_) => None,
            })
            .collect();
        for (part, id) in laid {
            let bounds = window.layout_bounds(id);
            let height = dots(bounds.size.height);
            match part {
                Part::Tools(nth) => {
                    index.settled &= index.tables[nth].tools == height;
                    index.tables[nth].tools = height;
                }
                Part::Rail(nth) => {
                    index.settled &= index.tables[nth].rail == height;
                    index.tables[nth].rail = height;
                }
                Part::Row(row) => {
                    tally::count(Stage::PlacesRead, 1);
                    let was = index.heights[row].replace(height);
                    index.settled &= was == Some(height);
                    tally::count(Stage::HeightsLearned, usize::from(was.is_none() || !same));
                    // Anything a height depends on that this module doesn't know of shows up here, in any test that
                    // draws a transcript.
                    debug_assert!(
                        !same || was.is_none_or(|was| was == height),
                        "row {row} was {was:?} high and is {height}",
                    );
                }
            }
        }
        let was = index.first_top();
        if !index.settled {
            index.place();
        }
        if let Some(&(row, top)) = drawn.first() {
            index.above = top - index.places[row].start;
        }
        let now = index.first_top();
        index.moved |= was.is_some() && now.is_some() && was != now;
        // What is between the rows and a gap's height show up here if they aren't what this counts them as.
        debug_assert!(
            drawn
                .iter()
                .all(|&(row, top)| top == index.above + index.places[row].start),
            "{drawn:?} are not at {:?} after {}",
            index.places,
            index.above,
        );
        index.settled = true;
        if same {
            return false;
        }
        let mut drawn = drawn.into_iter().map(|(row, _)| row).peekable();
        for (row, height) in index.heights.iter_mut().enumerate() {
            if drawn.next_if_eq(&row).is_none() {
                *height = None;
                index.settled = false;
            }
        }
        !index.settled
    }

    /// Whether the first row has moved since this was last asked, as every row does when the space above a short
    /// transcript grows or shrinks. Scrolling doesn't count: places are measured in the content, not on screen.
    pub(super) fn take_moved(&self) -> bool {
        std::mem::take(&mut self.0.borrow_mut().moved)
    }

    pub(super) fn top(&self, row: usize) -> Option<Pixels> {
        let index = self.0.borrow();
        Some(index.pixels(index.above + index.places.get(row)?.start))
    }

    pub(super) fn height(&self, row: usize) -> Option<Pixels> {
        let index = self.0.borrow();
        let place = index.places.get(row)?;
        Some(index.pixels(place.end - place.start))
    }

    /// The first row that ends below `y`, or one past the last.
    pub(super) fn first_below(&self, y: Pixels) -> usize {
        let index = self.0.borrow();
        let places = &index.places;
        places.partition_point(|place| index.pixels(index.above + place.end) <= y)
    }

    /// Whether every row ends above `y`, and nothing about them has changed since they were placed.
    pub(super) fn end_above(&self, y: Pixels) -> bool {
        let rows = {
            let index = self.0.borrow();
            index.settled.then_some(index.places.len())
        };
        rows.is_some_and(|rows| self.first_below(y) == rows)
    }
}

impl Index {
    fn pixels(&self, dots: Dots) -> Pixels {
        let scale = self.room.map_or(1., |room| room.scale);
        px((dots as f64 / f64::from(scale)) as f32)
    }

    fn first_top(&self) -> Option<Dots> {
        Some(self.above + self.places.first()?.start)
    }

    /// Add up the heights.
    fn place(&mut self) {
        let mut tables = self.tables.iter().peekable();
        let mut at = 0;
        tally::count(Stage::RowsPlaced, self.heights.len());
        self.places.clear();
        for (row, height) in self.heights.iter().enumerate() {
            let table = tables.peek().copied();
            if let Some(table) = table.filter(|table| table.rows.start == row) {
                at += table.tools;
            }
            let top = at;
            at += height.unwrap_or(0);
            self.places.push(top..at);
            if table.is_some_and(|table| table.rows.end == row + 1) {
                at += tables.next().map_or(0, |table| table.rail);
            }
        }
    }
}

impl Room {
    pub(super) fn of(window: &Window, width: Pixels, metrics: CellMetrics) -> Self {
        Self {
            window: window.viewport_size().width,
            width,
            metrics,
            scale: window.scale_factor(),
        }
    }
}

/// A part of the content that reports its layout to [`Geometry`].
pub(super) struct Placed {
    part: Part,
    child: AnyElement,
    geometry: Geometry,
}

impl gpui::Element for Placed {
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
        _: Option<&gpui::GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let id = self.child.request_layout(window, cx);
        self.geometry.0.borrow_mut().laid.push((self.part, id));
        if let Part::Row(_) = self.part {
            tally::count(Stage::RowsLaidOut, 1);
        }
        (id, ())
    }
    fn prepaint(
        &mut self,
        _: Option<&gpui::GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        _: gpui::Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Part::Row(_) = self.part {
            tally::count(Stage::RowsPrepainted, 1);
        }
        self.child.prepaint(window, cx);
    }
    fn paint(
        &mut self,
        _: Option<&gpui::GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        _: gpui::Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Part::Row(_) = self.part {
            tally::count(Stage::RowsPainted, 1);
        }
        self.child.paint(window, cx);
    }
}

/// The height of rows that aren't drawn. It draws nothing, takes no pointer event and is nothing to a screen reader.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Gap(Pixels);

impl gpui::Element for Gap {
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
        _: Option<&gpui::GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let style = gpui::Style {
            size: size(relative(1.).into(), self.0.into()),
            flex_shrink: 0.,
            ..Default::default()
        };
        (window.request_layout(style, [], cx), ())
    }
    fn prepaint(
        &mut self,
        _: Option<&gpui::GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        bounds: gpui::Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        _: &mut App,
    ) {
        // The reader must never see one. This is where a frame's scroll position is final, whatever set it, so every
        // test that draws a transcript checks that [`Geometry::reach`] went far enough. A test on an optimized build
        // has to look at the count.
        let seen = bounds.intersect(&window.content_mask().bounds);
        let blank = seen.size.height >= px(1.) && seen.size.width > px(0.);
        tally::count(Stage::GapsSeen, usize::from(blank));
        debug_assert!(!blank, "blank space in view: {seen:?} of {bounds:?}");
    }
    fn paint(
        &mut self,
        _: Option<&gpui::GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        _: gpui::Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }
}

// ---- Times beside the rows -----------------------------------------------------------------------------------------

/// How often a frame's times go out of date.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Cadence {
    Ages,
    /// This refreshes the ages too.
    Seconds,
}

/// What the times of a layout's rows depend on besides the rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Moment {
    pub(super) now: SystemTime,
    /// The stream is live. Work still open shows no time without one.
    pub(super) live: bool,
    /// Lines under prompts may say what those wait for. They can't while something else explains the wait, or nothing
    /// current is known about it (R-F20D9).
    pub(super) waits: bool,
}

/// The times beside a layout's rows and the wait lines under its prompts, as far as the rows' heights and the clock that
/// redraws them depend on them.
///
/// A time that goes on takes another place in the row only when it gets another number of characters, which is seldom:
/// an age goes from `9m` to `10m` once. So each row is looked at again only when that is due, and a frame in between
/// asks about none of them.
#[derive(Default)]
pub(super) struct Clocks {
    /// Every row with a time, with how many characters that had when it was last read.
    shown: BTreeMap<usize, (Timing, usize)>,
    /// The last row of every prompt without a sign that the agent read it, with how many characters its line had when it
    /// was last read. At most as many as the host lists.
    waits: BTreeMap<usize, (Wait, usize)>,
    /// The rows whose number of characters changes next at a time.
    due: BTreeMap<SystemTime, Vec<usize>>,
    cadence: Option<Cadence>,
    /// When the times were last asked about.
    at: Option<Moment>,
}

impl Clocks {
    pub(super) fn new(rows: &[Row], waits: BTreeMap<usize, Wait>, at: Moment) -> Self {
        let timed = rows.iter().enumerate();
        let mut clocks = Self {
            shown: timed
                .filter_map(|(row, says)| Some((row, (says.timing?, 0))))
                .collect(),
            waits: waits
                .into_iter()
                .map(|(row, wait)| (row, (wait, 0)))
                .collect(),
            ..Self::default()
        };
        clocks.read(at);
        clocks
    }

    /// How many characters the time beside `row` has. None if it has none, or none can be told.
    pub(super) fn characters(&self, row: usize) -> usize {
        self.shown
            .get(&row)
            .map_or(0, |(_, characters)| *characters)
    }

    /// How many characters the wait line under `row` has. None if it has none, or none yet.
    pub(super) fn wait_characters(&self, row: usize) -> usize {
        self.waits
            .get(&row)
            .map_or(0, |(_, characters)| *characters)
    }

    /// The wait to say under `row`, as the last reading had it.
    pub(super) fn wait(&self, row: usize) -> Option<String> {
        let at = self.at.filter(|at| at.waits)?;
        self.waits.get(&row)?.0.text(at.now)
    }

    /// What has to redraw the view for its times to stay right.
    pub(super) fn cadence(&self) -> Option<Cadence> {
        self.cadence
    }

    /// It is `at`: the rows whose times or wait lines have another number of characters than when this was last asked.
    ///
    /// All of them are read again if the clock was set back, which makes every time younger, if the stream came or went,
    /// or if wait lines may show now or no longer.
    pub(super) fn follow(&mut self, at: Moment) -> Vec<usize> {
        if self
            .at
            .is_none_or(|was| at.now < was.now || (at.live, at.waits) != (was.live, was.waits))
        {
            return self.read(at);
        }
        self.at = Some(at);
        let mut changed = Vec::new();
        while let Some(due) = self.due.first_entry().filter(|due| *due.key() <= at.now) {
            for row in due.remove() {
                changed.extend(self.read_row(row, at));
            }
        }
        if !changed.is_empty() {
            self.cadence = self.needed();
        }
        changed
    }

    fn read(&mut self, at: Moment) -> Vec<usize> {
        self.at = Some(at);
        self.due.clear();
        let rows: BTreeSet<usize> = self
            .shown
            .keys()
            .chain(self.waits.keys())
            .copied()
            .collect();
        let changed = rows
            .into_iter()
            .filter_map(|row| self.read_row(row, at))
            .collect();
        self.cadence = self.needed();
        changed
    }

    /// Read one row's time and wait line, and say so if either has another number of characters now.
    fn read_row(&mut self, row: usize, at: Moment) -> Option<usize> {
        // Every character of a time and of our own words is one cell wide.
        let wide = |text: Option<String>| text.map_or(0, |text| text.chars().count());
        let mut changed = false;
        let mut due = None;
        if let Some((timing, characters)) = self.shown.get_mut(&row) {
            tally::count(Stage::TimesShown, 1);
            let was = std::mem::replace(characters, wide(timing.shown(at.now, at.live)));
            changed |= *characters != was;
            due = timing.next_change(at.now);
        }
        if let Some((wait, characters)) = self.waits.get_mut(&row) {
            let said = wait.text(at.now).filter(|_| at.waits);
            let was = std::mem::replace(characters, wide(said));
            changed |= *characters != was;
            // Nothing is due while no line may show: that changing reads every row again.
            let next = wait.next_change(at.now).filter(|_| at.waits);
            due = due.into_iter().chain(next).min();
        }
        if let Some(due) = due {
            self.due.entry(due).or_default().push(row);
        }
        changed.then_some(row)
    }

    /// A wait that is still to show needs the seconds as much as one that counts. Nothing else may be asking for the
    /// frame that shows it.
    fn needed(&self) -> Option<Cadence> {
        if let Some(at) = self.at.filter(|at| at.waits)
            && self.waits.values().any(|(wait, _)| wait.changes(at.now))
        {
            return Some(Cadence::Seconds);
        }
        let mut needed = None;
        for (timing, characters) in self.shown.values() {
            match timing {
                _ if *characters == 0 => {}
                Timing::ToolStarted(_) => return Some(Cadence::Seconds),
                Timing::Reply(_) | Timing::Settled(_) => needed = Some(Cadence::Ages),
                Timing::Tool(_) | Timing::Turn(_) | Timing::Waited(_) => {}
            }
        }
        needed
    }
}
