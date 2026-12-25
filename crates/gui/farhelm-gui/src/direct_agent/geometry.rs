//! Where the transcript's rows are, kept from one frame to the next.
//!
//! A row's height is only known once it has been laid out, but it doesn't change unless something it depends on does.
//! So [`Geometry`] keeps every row's height with what it was measured under, and adds the heights up to places. That is
//! enough to say where any row is without laying it out again.
//!
//! What a height depends on, and what forgets it when that changes:
//!
//! - What the row says and how it is folded: [`Geometry::follow`], for every new layout of the transcript.
//! - The pane's width, the text size and the display's scale: [`Room`].
//! - The columns of the table the row is in: [`Geometry::begin`].
//! - How many characters the time beside the row has, since the text wraps beside it: [`Clocks`].
//!
//! Heights are whole numbers of the display's own pixels. GPUI rounds every length in a row before it lays the row out,
//! so nothing is lost by that, also where the display's scale is a fraction. Adding them up is exact however many there
//! are, which adding up fractions of a pixel wouldn't be.
//!
//! Nothing of a frame is kept beyond it. GPUI's layout ids in particular mean nothing afterwards.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::ops::Range;
use std::rc::Rc;
use std::time::SystemTime;

use gpui::{AnyElement, App, ElementId, LayoutId, Pixels, Window, px};

use super::grid::Grid;
use super::pan::TableId;
use super::tally::{self, Stage};
use super::transcript::{Block, Mark, Row, RowText, Timing};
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
    pub(super) width: Pixels,
    pub(super) metrics: CellMetrics,
    pub(super) scale: f32,
}

/// What a row's height depends on that is neither in the row nor the same for all of them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Shape {
    /// How many characters the time beside it has. None without one.
    clock: usize,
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
    /// What each of those heights was measured under, or will be.
    shapes: Vec<Shape>,
    tables: Vec<Table>,
    /// This frame's layout ids.
    laid: Vec<(Part, LayoutId)>,
    /// By row of the layout that was drawn last, from the top of the scrolled content, so what is above the rows is
    /// counted in each. That includes the spare room above a short transcript (R-Q76YA).
    places: Vec<Range<Dots>>,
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
                ends_prompt: ends_prompt(rows, row),
            })
            .collect();
        let was = std::mem::replace(&mut index.shapes, shapes);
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

    /// Start a frame that draws the tables `grids`. The times beside the rows `changed` have another number of characters
    /// in `clocks` than in the last one. Heights that no longer hold are forgotten.
    ///
    /// GPUI can lay out a view that it then doesn't place, which would leave that frame's ids behind.
    pub(super) fn begin(&self, grids: &[Grid], clocks: &Clocks, changed: &[usize]) {
        let index = &mut *self.0.borrow_mut();
        index.laid.clear();
        for &row in changed {
            index.shapes[row].clock = clocks.characters(row);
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
                    tools: 0,
                    rail: 0,
                });
                if table.widths != grid.widths {
                    index.heights[grid.rows.clone()].fill(None);
                    table.widths = grid.widths.clone();
                }
                table.rows = grid.rows.clone();
                table.rail = 0;
                table
            })
            .collect();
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
    pub(super) fn read(&self, origin: Pixels, room: Room, window: &mut Window) {
        let index = &mut *self.0.borrow_mut();
        let dots = |length: Pixels| (f32::from(length) * room.scale).round() as Dots;
        if index.room.replace(room) != Some(room) {
            index.heights.fill(None);
        }
        let laid = std::mem::take(&mut index.laid);
        let mut first = None;
        for (part, id) in laid {
            let bounds = window.layout_bounds(id);
            let height = dots(bounds.size.height);
            match part {
                Part::Tools(nth) => index.tables[nth].tools = height,
                Part::Rail(nth) => index.tables[nth].rail = height,
                Part::Row(row) => {
                    tally::count(Stage::PlacesRead, 1);
                    first.get_or_insert((row, dots(bounds.top() - origin)));
                    let was = index.heights[row].replace(height);
                    tally::count(Stage::HeightsLearned, usize::from(was.is_none()));
                    // Anything a height depends on that this module doesn't know of shows up here, in any test that
                    // draws a transcript.
                    debug_assert!(
                        was.is_none_or(|was| was == height),
                        "row {row} was {was:?} high and is {height}",
                    );
                }
            }
        }
        index.place(first);
    }

    pub(super) fn top(&self, row: usize) -> Option<Pixels> {
        let index = self.0.borrow();
        Some(index.pixels(index.places.get(row)?.start))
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
        places.partition_point(|place| index.pixels(place.end) <= y)
    }
}

impl Index {
    fn pixels(&self, dots: Dots) -> Pixels {
        let scale = self.room.map_or(1., |room| room.scale);
        px((dots as f64 / f64::from(scale)) as f32)
    }

    /// Add up the heights. `known` is a row and where its top is, which places all the others.
    fn place(&mut self, known: Option<(usize, Dots)>) {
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
        if let Some((row, top)) = known {
            let above = top - self.places[row].start;
            for place in &mut self.places {
                place.start += above;
                place.end += above;
            }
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

// ---- Times beside the rows -----------------------------------------------------------------------------------------

/// How often a frame's times go out of date.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Cadence {
    Ages,
    /// This refreshes the ages too.
    Seconds,
}

/// The times beside a layout's rows, as far as the rows' heights and the clock that redraws them depend on them.
///
/// A time that goes on takes another place in the row only when it gets another number of characters, which is seldom:
/// an age goes from `9m` to `10m` once. So each row is looked at again only when that is due, and a frame in between
/// asks about none of them.
#[derive(Default)]
pub(super) struct Clocks {
    /// Every row with a time, with how many characters that had when it was last read.
    shown: BTreeMap<usize, (Timing, usize)>,
    /// The rows whose number of characters changes next at a time.
    due: BTreeMap<SystemTime, Vec<usize>>,
    cadence: Option<Cadence>,
    /// When the times were last asked about, and whether the stream was live.
    at: Option<(SystemTime, bool)>,
}

impl Clocks {
    pub(super) fn new(rows: &[Row], now: SystemTime, live: bool) -> Self {
        let timed = rows.iter().enumerate();
        let mut clocks = Self {
            shown: timed
                .filter_map(|(row, says)| Some((row, (says.timing?, 0))))
                .collect(),
            ..Self::default()
        };
        clocks.read(now, live);
        clocks
    }

    /// How many characters the time beside `row` has. None if it has none, or none can be told.
    pub(super) fn characters(&self, row: usize) -> usize {
        self.shown
            .get(&row)
            .map_or(0, |(_, characters)| *characters)
    }

    /// What has to redraw the view for its times to stay right.
    pub(super) fn cadence(&self) -> Option<Cadence> {
        self.cadence
    }

    /// It is `now`, and the stream is `live` or not: the rows whose times have another number of characters than when
    /// this was last asked.
    ///
    /// All of them are read again if the clock was set back, which makes every time younger, or if the stream came or
    /// went, since work still open shows no time without one.
    pub(super) fn follow(&mut self, now: SystemTime, live: bool) -> Vec<usize> {
        if self.at.is_none_or(|(at, was)| now < at || live != was) {
            return self.read(now, live);
        }
        self.at = Some((now, live));
        let mut changed = Vec::new();
        while let Some(due) = self.due.first_entry().filter(|due| *due.key() <= now) {
            for row in due.remove() {
                changed.extend(self.read_row(row, now, live));
            }
        }
        if !changed.is_empty() {
            self.cadence = self.needed();
        }
        changed
    }

    fn read(&mut self, now: SystemTime, live: bool) -> Vec<usize> {
        self.at = Some((now, live));
        self.due.clear();
        let rows: Vec<usize> = self.shown.keys().copied().collect();
        let changed = rows
            .into_iter()
            .filter_map(|row| self.read_row(row, now, live))
            .collect();
        self.cadence = self.needed();
        changed
    }

    /// Read one row's time, and say so if it has another number of characters now.
    fn read_row(&mut self, row: usize, now: SystemTime, live: bool) -> Option<usize> {
        let (timing, characters) = self.shown.get_mut(&row)?;
        let was = *characters;
        tally::count(Stage::TimesShown, 1);
        // Every character of a time is one cell wide.
        *characters = timing
            .shown(now, live)
            .map_or(0, |text| text.chars().count());
        let changed = *characters != was;
        if let Some(due) = timing.next_change(now) {
            self.due.entry(due).or_default().push(row);
        }
        changed.then_some(row)
    }

    fn needed(&self) -> Option<Cadence> {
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
