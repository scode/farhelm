//! How wide the columns of a reply's table are ([`super::table`]). Lengths here are in cells of the terminal font.
//!
//! The heading and the first few rows say what kind of column each one is: how narrow it can get before its values stop
//! being readable, and how wide it is worth making ([`Column`]). [`Growth`] divides a pane's width between the columns.
//! Widths under the narrowest are never given out: a pane too small for them pans over the table instead. The kinds and
//! their numbers come from comparing tables of dates, counts, PR lists, paths and prose at different pane widths. They
//! are taste, not measurements of anything.
//!
//! ## Later rows
//!
//! The first rows can be misleading. When three short names are followed by many long ones, those wrap into five lines
//! each beside a column that has more room than it needs. So [`Sizing`] keeps what every complete row says and weighs
//! three ways to share the pane ([`Choice`]) by how tall the table would be with each.
//!
//! A table is read while it arrives, and columns that move with every row can't be read. While rows can still come, the
//! columns therefore move only for a clear gain, and less and less often as the table grows ([`Sizing::refine`]). Once
//! the table is complete its columns depend on nothing but its rows and the pane's width ([`Sizing::settle`]), so a
//! reply that streamed in and the same reply after a reattach look the same.
//!
//! ## How tall a table would be
//!
//! Laying a table out in the GUI once per way would cost three tables per row that arrives. Instead each cell is
//! measured once and kept as the stretches of text a line doesn't break inside, with their widths ([`Value`]). Counting
//! its lines at any width is then a walk over those. The result is an estimate, but one that follows the same steps as
//! the wrapping it stands for.

use std::ops::Range;

use gpui::{Pixels, ShapedLine, SharedString};

use crate::host_text::column_segments;

/// The blank cell on either side of a column's text.
pub(super) const PADDING: f32 = 1.;

/// Every cell's text gets this much of a character more than its column has, so that rounding can't wrap a value that
/// fits exactly.
pub(super) const SLACK: f32 = 0.1;

/// How many body rows decide what kinds of columns a table has.
const SAMPLED: usize = 3;

/// At most this much of a value counts toward its column's width. A wider column wouldn't be read as a column.
const WIDEST: f32 = 256.;

/// A column narrower than this looks like a mistake, whatever it holds.
const NARROWEST: f32 = 6.;

/// Room for a column none of whose first rows have a value yet, and for one long word that can break at its
/// separators.
const TOKEN: f32 = 12.;

/// A column whose longest value is no wider keeps every value on one line. Dates, counts and durations are, and a long
/// heading over them doesn't change that.
const SHORT: f32 = 14.;

/// The comma and the blank between a list's items. A line that breaks between two of them needs room for both: the
/// wrapping counts the blank that ends a line, and would otherwise move the last item down or start the next line with
/// the blank.
const BETWEEN_ITEMS: f32 = 2.;

/// About four words, below which wrapped prose is hard to follow.
const PROSE: f32 = 20.;

/// One cell's text as drawn, with the width of any part of it.
///
/// Widths come from shaping, since neither characters nor bytes say how wide a value is: an emoji takes two cells, a
/// combining mark none, and an escape as many as it spells.
///
/// This takes several times the memory of the text, so it only lives until it has been made into a [`Value`].
pub(super) struct Measured {
    text: SharedString,
    /// The width of the text before each byte, and of all of it at the end.
    before: Vec<f32>,
    widest: f32,
}

impl Measured {
    /// The widths in `line`, a cell being `unit` wide.
    pub(super) fn new(line: &ShapedLine, unit: Pixels) -> Self {
        let mut before = vec![0.; line.text.len() + 1];
        let mut glyphs = line.runs.iter().flat_map(|run| &run.glyphs).peekable();
        // Glyphs are in the order they are drawn, which right-to-left text reverses. Each advance is therefore booked
        // under the byte its cluster starts at and summed in text order below.
        while let Some(glyph) = glyphs.next() {
            let end = glyphs.peek().map_or(line.width, |next| next.position.x);
            before[glyph.index + 1] += (end - glyph.position.x) / unit;
        }
        let widest = before.iter().copied().fold(0., f32::max);
        let mut width = 0.;
        for at in &mut before {
            width += *at;
            *at = width;
        }
        Self {
            text: line.text.clone(),
            before,
            widest,
        }
    }

    fn width(&self, part: Range<usize>) -> f32 {
        // A part ends after its last character, whose advance is booked under the byte it starts at.
        self.before[part.end] - self.before[part.start]
    }

    /// The parts of the text between `separator`s, with their widths.
    fn split<'a>(&'a self, separator: &'a str) -> impl Iterator<Item = (&'a str, f32)> {
        let mut at = 0;
        self.text.split(separator).map(move |part| {
            let start = at;
            at += part.len() + separator.len();
            (part, self.width(start..start + part.len()))
        })
    }
}

/// The whole cells that hold `width`. Adding up advances leaves an error in the last bits, which must not cost a cell.
fn whole_cells(width: f32) -> f32 {
    (width - 0.01).ceil()
}

/// A stretch of a value that a line doesn't break inside ([`column_segments`]), as drawn.
struct Piece {
    width: f32,
    /// Its widest character, which decides how much of it goes on a line when it is longer than one.
    glyph: f32,
    /// How many characters a column has room for when a line can break before this piece. The columns of a pane never
    /// come near the largest number here.
    breaks: Range<u16>,
}

/// What is kept of one cell: how its column should be sized, and how many lines it takes in a column of any width.
pub(super) struct Value {
    /// Its width on one line in whole cells, as far as it counts ([`WIDEST`]).
    whole: f32,
    /// The widest single character with its marks: what a column has to hold however it wraps.
    widest: f32,
    /// Whether it has a comma and a blank in it, as `#421, #422` does.
    listed: bool,
    /// The longest of the items between those, or all of it when it isn't a list. `None` if one is too long or has a
    /// blank in it, which rules out that the column holds lists.
    item: Option<f32>,
    /// Whether it has three words or more.
    prose: bool,
    pieces: Box<[Piece]>,
    /// How much text it was measured from, for bounding the work ([`Sizing::fits_budget`]).
    bytes: usize,
}

impl Value {
    pub(super) fn new(cell: &Measured) -> Self {
        let item = cell.split(", ").try_fold(0_f32, |longest, (item, width)| {
            let width = whole_cells(width);
            (!item.contains(' ') && width <= TOKEN).then_some(longest.max(width))
        });
        let characters = |count: usize| u16::try_from(count).unwrap_or(u16::MAX);
        let pieces = column_segments(&cell.text)
            .into_iter()
            .map(|segment| Piece {
                width: cell.width(segment.range.clone()),
                glyph: cell.before[segment.range.start..=segment.range.end]
                    .windows(2)
                    .map(|at| at[1] - at[0])
                    .fold(0., f32::max),
                breaks: characters(segment.breaks.start)..characters(segment.breaks.end),
            })
            .collect();
        Self {
            whole: whole_cells(cell.width(0..cell.text.len()).min(WIDEST)),
            widest: cell.widest,
            listed: cell.text.contains(", "),
            item,
            prose: cell
                .text
                .split(' ')
                .filter(|word| !word.is_empty())
                .nth(2)
                .is_some(),
            pieces,
            bytes: cell.text.len(),
        }
    }

    /// Whether the agent wrote nothing in the cell.
    pub(super) fn is_empty(&self) -> bool {
        self.bytes == 0
    }

    /// The widest single character with its marks: what a column has to hold however it wraps.
    pub(super) fn widest(&self) -> f32 {
        self.widest
    }

    /// How many lines it takes in a column with room for `cells`, padding excluded.
    ///
    /// This is GPUI's wrapping. A line is filled piece by piece, the blanks after a word included. A piece that doesn't
    /// fit goes on the next line, and one longer than a line is cut wherever its line is full. A cut piece's characters
    /// are taken to be equally wide, which they are in the terminal's font, apart from what that font doesn't have.
    fn lines(&self, cells: f32) -> usize {
        let room = cells + SLACK;
        let fits = room as u16;
        let mut lines = 1;
        let mut used = 0.;
        let mut pieces = self.pieces.iter().peekable();
        while let Some(piece) = pieces.next() {
            let (mut width, mut glyph) = (piece.width, piece.glyph);
            while let Some(glued) = pieces.next_if(|piece| !piece.breaks.contains(&fits)) {
                width += glued.width;
                glyph = glyph.max(glued.glyph);
            }
            if used + width <= room {
                used += width;
                continue;
            }
            if used > 0. {
                lines += 1;
            }
            if width > room {
                let line = (room / glyph).floor().max(1.) * glyph;
                // The tolerance of `whole_cells`, taken off the width: off the number of lines it would be a whole
                // character in a wide column.
                let full = ((width - 0.01) / line).ceil() - 1.;
                lines += full as usize;
                width -= full * line;
            }
            used = width;
        }
        lines
    }
}

/// What a column asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Column {
    narrowest: f32,
    /// Its widest sampled value on one line. A list has [`BETWEEN_ITEMS`] on top, so that a longer one further down
    /// gets as many items on a line.
    natural: f32,
    /// How much of the spare room it takes at a time. Prose has the most to gain from it.
    share: f32,
    /// What a value's width gets on top in this column: [`BETWEEN_ITEMS`] in a column of lists, nothing in others.
    after: f32,
}

impl Column {
    /// The column under `title` whose first rows hold `values`, the empty ones left out.
    fn new(title: &Value, values: &[&Value]) -> Self {
        let least = if values.is_empty() { TOKEN } else { NARROWEST };
        let longest = values.iter().map(|value| value.whole).fold(0., f32::max);
        // Several short items, as in `#421, #422`. They read best with each item whole.
        let item = values
            .iter()
            .try_fold(0_f32, |item, value| Some(item.max(value.item?)))
            .filter(|_| values.iter().any(|value| value.listed));
        let after = if item.is_some() { BETWEEN_ITEMS } else { 0. };
        let natural = (longest + after).max(title.whole).max(least);
        let (wanted, share) = if let Some(item) = item {
            (item + BETWEEN_ITEMS, 1.)
        } else if longest <= SHORT {
            // The heading stays on one line too if it is as short.
            (if natural <= SHORT { natural } else { longest }, 1.)
        } else if values.iter().any(|value| value.prose) {
            (PROSE, 2.)
        } else {
            (TOKEN, 1.)
        };
        let heading = title.whole.min(TOKEN);
        Self {
            narrowest: wanted.max(heading).max(NARROWEST).min(natural),
            natural,
            share,
            after,
        }
    }

    /// The width worth making it for `value`, one of a later row's.
    fn wanted(&self, value: &Value) -> f32 {
        value.whole + self.after
    }

    /// Make room for `widest`, a character that can't be broken. This is the one thing in a later row that can still
    /// raise a column's least width, since the alternative is to cut it off.
    fn holding(self, widest: f32) -> Self {
        let widest = whole_cells(widest);
        Self {
            narrowest: self.narrowest.max(widest),
            natural: self.natural.max(widest),
            ..self
        }
    }
}

/// Columns on their way from their least widths to what they are given. The widths add up to more than there is room
/// for when that is less than their least, and to less when every value already fits on one line.
///
/// Spare room goes out in rounds, a cell or two per column in a fixed order. A wider pane therefore only continues what
/// a narrower one began and never takes room from a column, so nothing jumps back and forth as the pane is resized.
/// That also holds for several goals after each other, since room only goes to the next once the last one is reached.
struct Growth<'a> {
    columns: &'a [Column],
    widths: Vec<f32>,
    spare: f32,
}

impl<'a> Growth<'a> {
    fn new(columns: &'a [Column], room: f32) -> Self {
        let widths: Vec<f32> = columns.iter().map(|column| column.narrowest).collect();
        let padding = 2. * PADDING * columns.len() as f32;
        let spare = room.floor() - padding - widths.iter().sum::<f32>();
        Self {
            columns,
            widths,
            spare,
        }
    }

    /// Give what room is left to the columns narrower than their `goal`.
    fn towards(&mut self, goal: impl Fn(usize) -> f32) {
        loop {
            let before = self.spare;
            for (index, width) in self.widths.iter_mut().enumerate() {
                let share = self.columns[index].share;
                let more = share.min(goal(index) - *width).min(self.spare);
                if more > 0. {
                    *width += more;
                    self.spare -= more;
                }
            }
            if self.spare == before {
                break;
            }
        }
    }

    /// The widths so far, padding included.
    fn widths(self) -> Vec<f32> {
        self.widths
            .into_iter()
            .map(|width| width + 2. * PADDING)
            .collect()
    }
}

/// At most this many rows are gone through again when a table that is still arriving is weighed anew, and at most this
/// much of their text. A longer one is only weighed with the widths whose height is known already, or not until it is
/// complete ([`Sizing::refine`]).
const RESCORED_ROWS: usize = 128;
const RESCORED_BYTES: usize = 64 * 1024;

/// The ways to share a pane that are weighed against each other, in the order that decides between equals. They differ
/// in what they make of values further down that are longer than those in the first rows. None of them makes a table
/// wider than the pane that wouldn't be anyway, so a long value never brings about a pan. [`CHOICES`] has them in this
/// order too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Choice {
    /// The first rows' values alone count.
    FirstRows,
    /// Those come first. What room they leave goes to the longer values.
    Leftovers,
    /// A length that two values have or exceed counts like one from the first rows, so it can take room from other
    /// columns. This is what helps a column of long names after a few short ones. The longest value gets what is left.
    Repeated,
}

const CHOICES: [Choice; 3] = [Choice::FirstRows, Choice::Leftovers, Choice::Repeated];

/// One way to share a pane of any width, with everything it goes by, so that it stays the same way while more rows come
/// in or the pane is resized.
#[derive(Clone, Debug)]
struct Allocation {
    choice: Choice,
    columns: Vec<Column>,
    /// The two longest values of each column, in width.
    longest: Vec<[f32; 2]>,
}

impl Allocation {
    fn widths(&self, room: f32) -> Vec<f32> {
        let mut grown = Growth::new(&self.columns, room);
        match self.choice {
            Choice::FirstRows => grown.towards(|column| self.columns[column].natural),
            Choice::Leftovers => {
                grown.towards(|column| self.columns[column].natural);
                grown.towards(|column| self.longest[column][0]);
            }
            Choice::Repeated => {
                grown.towards(|column| self.longest[column][1]);
                grown.towards(|column| self.longest[column][0]);
            }
        }
        grown.widths()
    }
}

/// How many lines a table takes at some widths, as far down as it has been counted.
struct Score {
    widths: Vec<f32>,
    rows: usize,
    lines: usize,
}

/// The lines of one row at `widths`: those of its tallest cell. An empty row takes one too.
fn lines(row: &[Value], widths: &[f32]) -> usize {
    row.iter()
        .zip(widths)
        .map(|(value, width)| value.lines(width - 2. * PADDING))
        .fold(1, usize::max)
}

/// What one table's rows say about its columns, and the columns as they are now.
///
/// The rows come in with [`Sizing::push`]. That alone moves nothing. The owner then calls [`Sizing::refine`] while the
/// table is still arriving or [`Sizing::settle`] when it is complete, or neither for as long as the columns must hold
/// still, say because the user is dragging something. Any number of rows can come in between, and lead to one move.
///
/// Rows here are the body rows that are complete and fit the columns. A line with too many cells is drawn across the
/// pane, whatever the columns do, and a row that is still arriving says something else a moment later.
pub(super) struct Sizing {
    heading: Vec<Value>,
    rows: Vec<Vec<Value>>,
    bytes: usize,
    /// What the first [`SAMPLED`] rows ask for.
    columns: Vec<Column>,
    /// The two longest values of each column, in width, one from the first rows counting as two.
    longest: Vec<[f32; 2]>,
    /// The widest character in each column.
    widest: Vec<f32>,
    shown: Allocation,
    /// How many rows had come in when `shown` was last weighed.
    weighed: usize,
    /// The room it was last weighed for, in whole cells.
    room: Option<f32>,
    /// How many rows there were when the columns last moved for one after the first few.
    moved: usize,
    /// At most the widths shown and those of the three choices.
    scores: Vec<Score>,
}

impl Sizing {
    /// A table of which only the heading has arrived.
    pub(super) fn new(heading: Vec<Value>) -> Self {
        let columns: Vec<Column> = heading
            .iter()
            .map(|title| Column::new(title, &[]))
            .collect();
        let longest: Vec<_> = columns.iter().map(|column| [column.natural; 2]).collect();
        let widest: Vec<_> = heading.iter().map(Value::widest).collect();
        let mut sizing = Self {
            bytes: heading.iter().map(|title| title.bytes).sum(),
            heading,
            rows: Vec::new(),
            shown: Allocation {
                choice: Choice::FirstRows,
                columns: Vec::new(),
                longest: longest.clone(),
            },
            columns,
            longest,
            widest,
            weighed: 0,
            room: None,
            moved: 0,
            scores: Vec::new(),
        };
        sizing.shown.columns = sizing.columns();
        sizing
    }

    /// Interleaved output can extend the last value after the table settled.
    /// Rebuild the aggregates from measured pieces without reshaping earlier
    /// rows. Keep the displayed allocation until the hand and pan holds end.
    pub(super) fn without_last_row(mut self) -> Self {
        self.rows.pop();
        let mut rebuilt = Self::new(self.heading);
        for row in self.rows {
            rebuilt.push(row);
        }
        rebuilt.shown = self.shown;
        rebuilt
    }

    /// Take in the next complete row. Cells the agent left out at its end aren't in it.
    pub(super) fn push(&mut self, row: Vec<Value>) {
        for (widest, value) in self.widest.iter_mut().zip(&row) {
            *widest = widest.max(value.widest);
        }
        self.bytes += row.iter().map(|value| value.bytes).sum::<usize>();
        self.rows.push(row);
        if self.rows.len() <= SAMPLED {
            self.columns = self
                .heading
                .iter()
                .enumerate()
                .map(|(column, title)| {
                    let values: Vec<_> = self
                        .rows
                        .iter()
                        .filter_map(|row| row.get(column))
                        .filter(|value| !value.is_empty())
                        .collect();
                    Column::new(title, &values)
                })
                .collect();
            self.longest = self.columns.iter().map(|it| [it.natural; 2]).collect();
            return;
        }
        let Some(row) = self.rows.last() else {
            return;
        };
        for ((longest, column), value) in self.longest.iter_mut().zip(&self.columns).zip(row) {
            let wanted = column.wanted(value);
            // An equal one counts as well: two rows ask for that width then.
            if wanted >= longest[0] {
                *longest = [wanted, longest[0]];
            } else {
                longest[1] = longest[1].max(wanted);
            }
        }
    }

    /// The columns' widths as they are now in a pane with `room` for them, padding included.
    pub(super) fn widths(&self, room: f32) -> Vec<f32> {
        self.shown.widths(room)
    }

    /// Move the columns if the rows that came in since the last time are worth it. For a table that isn't complete.
    ///
    /// The first time, and when `room` is another one than last time, nobody is reading along columns that are where
    /// they were. Then the best columns are taken as they are for a complete table, however small the gain.
    ///
    /// Otherwise the rows decide. The first few each move the columns, and so does a character that is too wide for its
    /// column, since it would be cut off otherwise. After that the columns move when it makes the table clearly
    /// shorter, or a row that just came in. Then they stay until half as many rows again have arrived. The number of
    /// moves thus grows with the logarithm of the table's length, and what the last ones missed is made up for in
    /// [`Self::settle`].
    ///
    /// The work is bounded by the new rows and [`RESCORED_ROWS`]. Past that, only widths that were counted all along
    /// can be compared. A column can still grow into unused room then, which needs no comparison: no column gets
    /// narrower, so the rows above don't get taller.
    pub(super) fn refine(&mut self, room: f32) {
        let columns = self.columns();
        if self.weighed < SAMPLED.min(self.rows.len()) {
            self.shown = Allocation {
                choice: Choice::FirstRows,
                columns,
                longest: self.longest.clone(),
            };
        } else {
            self.shown.columns = columns;
        }
        let new = self.weighed.max(SAMPLED).min(self.rows.len())..self.rows.len();
        self.weighed = self.rows.len();
        let afresh = self.room.replace(room.floor()) != Some(room.floor());
        if !afresh && (new.is_empty() || 2 * self.rows.len() < 3 * self.moved) {
            return;
        }
        let now = self.widths(room);
        let choices = CHOICES.map(|choice| self.allocation(choice));
        let widths = choices.each_ref().map(|choice| choice.widths(room));
        self.scores
            .retain(|score| score.widths == now || widths.contains(&score.widths));
        let bounded = self.fits_budget();
        let height = self.height(&now, bounded);
        let heights = widths.each_ref().map(|widths| self.height(widths, bounded));
        // The most lines that one of the new rows loses.
        let on_a_new_row = |widths: &[f32]| {
            self.rows[new.clone()]
                .iter()
                .map(|row| lines(row, &now).saturating_sub(lines(row, widths)))
                .max()
                .unwrap_or_default()
        };
        let better = if let (Some(height), [Some(a), Some(b), Some(c)]) = (height, heights) {
            let (best, lowest) = lowest([a, b, c]);
            let saved = height.saturating_sub(lowest);
            let overall = (saved >= 2 && saved * 10 >= height) || (afresh && saved >= 1);
            (overall || (saved >= 1 && on_a_new_row(&widths[best]) >= 2)).then_some(best)
        } else {
            let leftovers = Choice::Leftovers as usize;
            let narrower = now
                .iter()
                .zip(&widths[leftovers])
                .any(|(now, then)| then < now);
            (!narrower && on_a_new_row(&widths[leftovers]) >= 2).then_some(leftovers)
        };
        if let Some(better) = better {
            self.shown = self.allocation(CHOICES[better]);
            self.moved = self.rows.len();
        }
    }

    /// Give a complete table its final columns for a pane with `room` for them: the ones that make it shortest. What it
    /// looked like before has no say in it.
    pub(super) fn settle(&mut self, room: f32) {
        let choices = CHOICES.map(|choice| self.allocation(choice));
        let heights = choices.each_ref().map(|choice| {
            let widths = choice.widths(room);
            self.height(&widths, true).unwrap_or(usize::MAX)
        });
        let (best, _) = lowest(heights);
        self.shown = self.allocation(CHOICES[best]);
        self.weighed = self.rows.len();
        self.scores.clear();
    }

    /// What the first rows ask for, with room for the widest character of every row.
    fn columns(&self) -> Vec<Column> {
        self.columns
            .iter()
            .zip(&self.widest)
            .map(|(column, widest)| column.holding(*widest))
            .collect()
    }

    fn allocation(&self, choice: Choice) -> Allocation {
        Allocation {
            choice,
            columns: self.columns(),
            longest: self.longest.clone(),
        }
    }

    /// Whether the table is short enough to go through all of it again while more is arriving.
    fn fits_budget(&self) -> bool {
        self.rows.len() <= RESCORED_ROWS && self.bytes <= RESCORED_BYTES
    }

    /// The table's lines at `widths`, the heading's included. Widths that were counted before only cost the rows added
    /// since. Others are counted from the top if `anew` allows it.
    fn height(&mut self, widths: &[f32], anew: bool) -> Option<usize> {
        let known = self.scores.iter().position(|score| score.widths == widths);
        let index = match known {
            Some(index) => index,
            None if anew => {
                self.scores.push(Score {
                    widths: widths.to_vec(),
                    rows: 0,
                    lines: lines(&self.heading, widths),
                });
                self.scores.len() - 1
            }
            None => return None,
        };
        let score = &mut self.scores[index];
        for row in &self.rows[score.rows..] {
            score.lines += lines(row, widths);
        }
        score.rows = self.rows.len();
        Some(score.lines)
    }
}

/// The lowest of the choices' heights and which one it is, the first of equals.
fn lowest(heights: [usize; 3]) -> (usize, usize) {
    let mut best = (0, heights[0]);
    for (index, height) in heights.into_iter().enumerate() {
        if height < best.1 {
            best = (index, height);
        }
    }
    best
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// A cell in which every character is one cell wide.
    fn cell(text: &str) -> Measured {
        let mut before = vec![0.; text.len() + 1];
        for (at, _) in text.char_indices() {
            before[at + 1] = 1.;
        }
        for at in 1..before.len() {
            before[at] += before[at - 1];
        }
        Measured {
            text: text.to_owned().into(),
            before,
            widest: 1.,
        }
    }

    fn value(text: &str) -> Value {
        Value::new(&cell(text))
    }

    /// A window with the terminal's real font, for measuring and wrapping a cell's text as the transcript does.
    struct Shaping {
        cx: gpui::HeadlessAppContext,
        window: gpui::AnyWindowHandle,
    }

    impl Shaping {
        fn new() -> Self {
            use gpui::{AppContext as _, Context, IntoElement, Render, Window, div, px, size};
            use std::sync::Arc;

            struct Blank;
            impl Render for Blank {
                fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                    div()
                }
            }

            // Shaping needs the bundled fonts. Opening a window with the screenshot renderer
            // would also require a GPU adapter, which the Linux release runner can lack.
            let text_system = Arc::new(gpui_wgpu::CosmicTextSystem::new_without_system_fonts(
                crate::assets::UI_FONT,
            ));
            let mut cx = gpui::HeadlessAppContext::with_asset_source(
                text_system,
                Arc::new(crate::assets::Assets),
            );
            cx.update(crate::bootstrap::install).unwrap();
            let window = cx
                .open_window(size(px(100.), px(100.)), |_, cx| cx.new(|_| Blank))
                .unwrap()
                .into();
            Self { cx, window }
        }

        /// `text` as a cell with its third character on in bold, measured, and how many lines it takes in a column with
        /// room for each of `widths`.
        fn cell(&mut self, text: &str, widths: Range<u16>) -> (Measured, Vec<usize>) {
            use crate::host_text::{Emphasis, HostSentence, HostText};
            use gpui::px;

            let strong = Emphasis {
                strong: true,
                italic: false,
                tint: None,
            };
            let sentence = HostSentence::new("cell")
                .emphasized(&HostText::from_host(text), vec![(2, Some(strong))]);
            self.cx
                .update_window(self.window, |_, window, _| {
                    let face = gpui::TextStyle {
                        font_family: crate::assets::TERMINAL_FONT.into(),
                        ..gpui::TextStyle::default()
                    };
                    let size = px(13.);
                    let shaped =
                        |sentence: &HostSentence| sentence.shaped(&face, size, usize::MAX, window);
                    let unit = shaped(&HostSentence::new("cell").text("m")).width;
                    let lines = widths
                        .map(|cells| {
                            let text = shaped(&sentence.clone().in_column(cells)).text.clone();
                            let run = [face.to_run(text.len())];
                            let room = unit * (f32::from(cells) + SLACK);
                            let wrapped = window
                                .text_system()
                                .shape_text(text, size, &run, Some(room), None)
                                .unwrap();
                            wrapped[0].wrap_boundaries().len() + 1
                        })
                        .collect();
                    (Measured::new(&shaped(&sentence), unit), lines)
                })
                .unwrap()
        }
    }

    /// Where a value's text gets its widths. The other tests make up one cell per character, so this is the only check
    /// that real shaping agrees. Specified, with the terminal's own face and part of the value bold: ordinary
    /// characters take a cell each, a character with a combining mark takes one, an escaped control character takes the
    /// eight it is spelled with, and the parts of a list are found by their text and measured by their glyphs, also
    /// when those are drawn in the opposite order.
    #[test]
    fn widths_come_from_the_shaped_text() {
        let mut shaping = Shaping::new();
        let mut measured = |value: &str| shaping.cell(value, 0..0).0;
        let near = |width: f32, cells: f32| (width - cells).abs() < 0.01;
        for (value, cells) in [("count", 5.), ("ae\u{301}b", 3.), ("a\tb", 10.)] {
            let measured = measured(value);
            let whole = measured.width(0..measured.text.len());
            assert!(near(whole, cells), "{value:?}: {whole}");
            assert!(near(measured.widest, 1.), "{value:?}");
        }
        let list = measured("#421, e\u{301}#2");
        let widths: Vec<f32> = list.split(", ").map(|(_, width)| width).collect();
        assert!(near(widths[0], 4.) && near(widths[1], 3.), "{widths:?}");
        // Right-to-left text is drawn from its end, so the first item's glyphs come last.
        let list = measured("\u{5d0}\u{5d1}\u{5d2}\u{5d3}, \u{5d4}");
        let widths: Vec<f32> = list.split(", ").map(|(_, width)| width).collect();
        let alone = ["\u{5d0}\u{5d1}\u{5d2}\u{5d3}", "\u{5d4}"].map(|item| {
            let item = measured(item);
            item.width(0..item.text.len())
        });
        assert!(alone[0] > alone[1] + 1., "premise: {alone:?}");
        assert!(
            near(widths[0], alone[0]) && near(widths[1], alone[1]),
            "{widths:?}, alone {alone:?}"
        );
    }

    /// The widths by the first rows alone, padding included, in a pane with `room` for them.
    fn fit(columns: &[Column], room: f32) -> Vec<f32> {
        let allocation = Allocation {
            choice: Choice::FirstRows,
            columns: columns.to_vec(),
            longest: Vec::new(),
        };
        allocation.widths(room)
    }

    fn columns(rows: &[&[&str]]) -> Vec<Column> {
        (0..rows[0].len())
            .map(|index| {
                let values: Vec<_> = rows[1..]
                    .iter()
                    .filter(|row| !row[index].is_empty())
                    .map(|row| value(row[index]))
                    .collect();
                let values: Vec<_> = values.iter().collect();
                Column::new(&value(rows[0][index]), &values)
            })
            .collect()
    }

    fn plans() -> Vec<Column> {
        columns(&[
            &["Landed", "Plan", "PRs", "Summary"],
            &[
                "12-21 23:46",
                "readable-replies",
                "#421, #422",
                "Draw links and quotes in replies and shorten long paths.",
            ],
            &[
                "12-21 23:45",
                "voice-prompts",
                "#419, #420",
                "Show each recording on one expandable line.",
            ],
            &[
                "12-21 23:43",
                "sandbox-create-flows",
                "#418",
                "Choose a host while creating a sandbox.",
            ],
        ])
    }

    /// The widths the maintainer looked at when settling how tables should fit, a pane at a time. A change here is a
    /// change to that look. Specified for a table of dates, names, PR lists and prose, padding excluded: the date never
    /// wraps, a PR list keeps its items whole with room to break after a comma, and the prose takes most of the room
    /// until every value is on one line.
    #[test]
    fn the_columns_share_a_pane_as_in_the_approved_study() {
        for (room, widths) in [
            (40., [11., 12., 6., 20.]),
            (60., [11., 13., 7., 21.]),
            (80., [11., 18., 12., 31.]),
            (100., [11., 20., 12., 49.]),
            (140., [11., 20., 12., 56.]),
        ] {
            let fitted = fit(&plans(), room);
            assert_eq!(fitted, widths.map(|width| width + 2.), "{room}");
        }
        let paths = columns(&[
            &["Path", "Line", "Responsibility"],
            &[
                "src/display/transcript/markdown/blocks/table.rs",
                "118",
                "Recognize rows and keep source positions.",
            ],
            &[
                "src/display/transcript/geometry/measure_columns.rs",
                "87",
                "Measure the space needed for styled values.",
            ],
            &[
                "src/ui/views/conversation/scroll/anchor.rs",
                "209",
                "Keep the same line on screen after a resize.",
            ],
        ]);
        assert_eq!(fit(&paths, 60.), [20., 8., 32.]);
        assert_eq!(fit(&paths, 100.), [46., 8., 46.]);
    }

    /// Dragging a pane's edge must move every column one way. Specified: as the room grows a cell at a time, no column
    /// ever shrinks, the widths fill the room exactly between the least and the natural fit, and stop growing there.
    #[test]
    fn a_wider_pane_never_takes_room_from_a_column() {
        let columns = plans();
        let least = fit(&columns, 0.);
        let most = fit(&columns, f32::from(u16::MAX));
        let (narrow, wide) = (least.iter().sum::<f32>(), most.iter().sum::<f32>());
        assert_eq!((narrow, wide), (57., 107.));
        let mut last = least;
        for room in 0..200 {
            let room = room as f32;
            let now = fit(&columns, room);
            assert!(last.iter().zip(&now).all(|(old, new)| old <= new), "{room}");
            assert_eq!(now.iter().sum::<f32>(), room.clamp(narrow, wide));
            last = now;
        }
    }

    /// The limits that keep one strange value from deciding the layout. Specified: a column has room for six cells, or
    /// twelve when no row says what goes in it; a value counts for at most 256; a long heading gets twelve before it
    /// wraps and doesn't make short values wrap with it; and a character wider than the column widens it.
    #[test]
    fn extreme_values_stay_within_the_limits() {
        let one = |title: &str, values: &[&str]| {
            let values: Vec<_> = values.iter().map(|text| value(text)).collect();
            let values: Vec<_> = values.iter().collect();
            Column::new(&value(title), &values)
        };
        let ends = |column: Column| (column.narrowest, column.natural);
        assert_eq!(ends(one("#", &["1"])), (6., 6.));
        assert_eq!(ends(one("#", &[])), (12., 12.));
        assert_eq!(ends(one("", &["x".repeat(5000).as_str()])), (12., 256.));
        assert_eq!(ends(one(&"heading ".repeat(4), &["7"])), (12., 32.));
        assert_eq!(
            ends(one("Landed (Pacific)", &["12-21 23:46:10"])),
            (14., 16.)
        );
        let wordy = one("Time since last activity", &["1h 23m 45s"]);
        assert_eq!((ends(wordy), wordy.share), ((12., 24.), 1.));
        // The longest item with the comma and the blank after it.
        assert_eq!(ends(one("PRs", &["landing-crew, exec-1"])), (14., 22.));
        assert_eq!(ends(one("PRs", &["#1, #2, #3, #4"])), (6., 16.));
        let wide = one("#", &["1"]).holding(9.5);
        assert_eq!(ends(wide), (10., 10.));
        assert_eq!(ends(one("#", &["1"]).holding(2.)), (6., 6.));
    }

    /// The table that later rows made hard to read: three short names, then four long ones. The other columns say in
    /// their first rows what they need. Its values are 7, 21, 32 and 82 wide in those, and the names 29 from the sixth
    /// row on.
    pub(in crate::direct_agent) const WORKERS: [[&str; 4]; 10] = [
        ["Worker", "Plan", "On plan for", "State"],
        [
            "w-north",
            "adaptive-table-widths",
            "about 2 hours and 15 minutes now",
            "Reviewing the parser change, then waiting for the test hosts to come back up again",
        ],
        ["w-south", "link-menu", "about an hour", "Building."],
        ["w-east", "voice-prompts", "3 minutes", "Idle."],
        ["w-west", "scroll-anchor", "2 minutes", "Idle."],
        ["w-far", "header-layout", "2 minutes", "Building."],
        [
            "echo (swift-river-otter-lane)",
            "reply-links",
            "an hour",
            "Testing.",
        ],
        [
            "alfa (amber-meadow-finch-yew)",
            "cache-trim",
            "an hour",
            "Testing.",
        ],
        [
            "golf (quiet-harbor-cedar-elk)",
            "tab-order",
            "an hour",
            "Idle.",
        ],
        [
            "kilo (sunny-canyon-maple-owl)",
            "copy-table",
            "an hour",
            "Idle.",
        ],
    ];

    /// The tables of the approved study of how columns share a pane. The first row is the heading.
    const STUDY: [(&str, &[&[&str]]); 7] = [
        (
            "plans",
            &[
                &["Landed", "Plan", "PRs", "Summary"],
                &[
                    "12-21 23:46",
                    "readable-replies",
                    "#421, #422",
                    "Draw links and quotes in replies and shorten long paths.",
                ],
                &[
                    "12-21 23:45",
                    "voice-prompts",
                    "#419, #420",
                    "Show each recording on one expandable line.",
                ],
                &[
                    "12-21 23:43",
                    "sandbox-create-flows",
                    "#418",
                    "Choose a host while creating a sandbox.",
                ],
                &[
                    "12-21 19:52",
                    "agent-turn-layout",
                    "#410, #412, #414, #416",
                    "Keep the current action visible above the editor.",
                ],
                &[
                    "12-21 19:09",
                    "environment-consent",
                    "#409",
                    "Confirm billable work before starting a machine.",
                ],
                &[
                    "12-21 17:48",
                    "model-picker",
                    "#407",
                    "Group model choices by family in the launcher.",
                ],
            ],
        ),
        (
            "timings",
            &[
                &["Stage", "Before", "After", "Change", "Runs"],
                &["Compile", "4m 05s", "3m 51s", "−6%", "24"],
                &["Link", "38s", "26s", "−32%", "24"],
                &["Package", "1m 18s", "41s", "−47%", "24"],
                &["Tests", "3m 04s", "3m 01s", "−2%", "24"],
            ],
        ),
        (
            "comparison",
            &[
                &["Strategy", "Good fit", "Trade-off", "How to verify"],
                &[
                    "Local",
                    "One frequent contributor on a laptop.",
                    "The next machine starts cold.",
                    "Run the same build twice.",
                ],
                &[
                    "Shared",
                    "Repeated builds across several workers.",
                    "Transferring large artifacts can take longer than building them.",
                    "Compare wall time on two separate workers.",
                ],
                &[
                    "Hybrid",
                    "Developers working across several branches.",
                    "Invalidation rules need to match on both tiers.",
                    "Change one input and compare output checksums.",
                ],
            ],
        ),
        (
            "paths",
            &[
                &["Path", "Line", "Responsibility"],
                &[
                    "src/display/transcript/markdown/blocks/table.rs",
                    "118",
                    "Recognize rows and keep source positions.",
                ],
                &[
                    "src/display/transcript/geometry/measure_columns.rs",
                    "87",
                    "Measure the space needed for styled values.",
                ],
                &[
                    "src/ui/views/conversation/scroll/anchor.rs",
                    "209",
                    "Keep the same line on screen after a resize.",
                ],
                &[
                    "src/ui/tests/snapshots/desktop/windows/small/long_header.rs",
                    "23",
                    "Exercise the smallest supported window.",
                ],
            ],
        ),
        (
            "glossary",
            &[
                &["State", "Meaning"],
                &[
                    "Queued",
                    "A worker has accepted the job and will start after its current task finishes.",
                ],
                &[
                    "Waiting",
                    "The job needs a decision from you before it can continue.",
                ],
                &[
                    "Suspended",
                    "Work has been saved. Resume the environment to continue.",
                ],
            ],
        ),
        (
            "ten columns",
            &[
                &[
                    "Target", "Build", "Tests", "Passed", "Failed", "Skipped", "Cache", "Size",
                    "Time", "Workers",
                ],
                &[
                    "Desktop", "201", "1,024", "1,020", "0", "4", "86%", "115 MB", "3m 01s", "8",
                ],
                &[
                    "Service", "202", "898", "898", "0", "0", "91%", "43 MB", "2m 16s", "6",
                ],
                &[
                    "Client", "203", "105", "104", "0", "1", "79%", "18 MB", "1m 29s", "4",
                ],
                &[
                    "Tools", "204", "342", "342", "0", "0", "90%", "22 MB", "1m 10s", "4",
                ],
            ],
        ),
        (
            "late outlier",
            &[
                &["Plan", "PR", "Notes"],
                &["scroll-anchor", "#108", "Keep the current row in view."],
                &["header-layout", "#112", "Align headers with their columns."],
                &["voice-controls", "#119", "Show a hint during recording."],
                &[
                    "reply-links",
                    "#120",
                    "Show the full destination on demand.",
                ],
                &[
                    "table-selection-and-accessibility-regression-coverage",
                    "#127",
                    "Exercise mixed directions, selection across columns and very long strings without changing the rows above.",
                ],
            ],
        ),
    ];

    fn values<T: AsRef<str>>(row: &[T]) -> Vec<Value> {
        row.iter().map(|text| value(text.as_ref())).collect()
    }

    /// A table with the heading and all the rows of `table`, none of which has moved the columns yet.
    fn sizing<R: AsRef<[T]>, T: AsRef<str>>(table: &[R]) -> Sizing {
        let mut sizing = Sizing::new(values(table[0].as_ref()));
        for row in &table[1..] {
            sizing.push(values(row.as_ref()));
        }
        sizing
    }

    /// The columns [`WORKERS`] has once it is complete, padding included, in a pane with `room` for them, and how many
    /// lines each of its rows takes then. For comparing with what the app draws.
    pub(in crate::direct_agent) fn settled_workers(room: f32) -> (Vec<f32>, Vec<usize>) {
        let mut table = sizing(&WORKERS);
        table.settle(room);
        let widths = table.widths(room);
        let rows = WORKERS.iter().map(|row| lines(&values(row), &widths));
        let rows = rows.collect();
        (widths, rows)
    }

    /// The columns' widths without their padding.
    fn inner(sizing: &Sizing, room: f32) -> Vec<f32> {
        let widths = sizing.widths(room);
        widths.iter().map(|width| width - 2. * PADDING).collect()
    }

    /// The lines of the whole table in a pane with `room`, its columns as they are now.
    fn height(sizing: &mut Sizing, room: f32) -> usize {
        let widths = sizing.widths(room);
        sizing.height(&widths, true).unwrap()
    }

    /// The lines of the whole table when its columns go by the first rows alone.
    fn first_fit(sizing: &mut Sizing, room: f32) -> usize {
        let widths = sizing.allocation(Choice::FirstRows).widths(room);
        sizing.height(&widths, true).unwrap()
    }

    /// Widths are chosen by counting lines without laying anything out, so a count that is off picks widths that make a
    /// table taller. Specified, with the real shaper and the terminal's font: at every width from 4 to 60, and at some
    /// well over 100, the count is the number of lines GPUI wraps the same cell to. The values cover words, separators,
    /// lists, a blank that lands on the end of a line, words longer than a line, marks that combine, wide characters,
    /// escapes and right-to-left text.
    #[test]
    fn lines_are_counted_as_they_are_drawn() {
        let mut shaping = Shaping::new();
        let long = "x".repeat(130);
        let long_word = format!("{} and what comes after it", "x".repeat(120));
        for text in [
            "Reviewing the parser change, then waiting for the test hosts to come back up again",
            "echo (swift-river-otter-lane)",
            "src/display/transcript/geometry/measure_columns.rs",
            "farhelm_gui::direct_agent::columns and v1.24.0-rc.3",
            "https://example.com/a/b_c?first=1&second=two-three",
            "#421, #422, #423, #424",
            "run-abc, run-def, landing-crew/exec-1",
            "a / b ) c ! d - e -- f",
            "ends exactly on the line ab cd ef gh",
            "cafe\u{301}s re\u{301}sume\u{301}s and nai\u{308}ve_na\u{303}mes",
            "表の幅を行に合わせて決める and more",
            "done \u{1f600}\u{1f600} \u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467} ok",
            "tab\there\u{1b}[31m and there",
            "מחק את src/old.rs ולא את docs/old.md, ועדכן את README.md לפני סיום העבודה",
            "يرجى تحديث جميع الملفات في المجلد ثم حذف النسخ القديمة",
            "",
            &long,
            &long_word,
        ] {
            // Up to a wide pane's one long column. The two long values are just longer than some of these.
            for widths in [4..61, 116..133] {
                let (measured, drawn) = shaping.cell(text, widths.clone());
                let value = Value::new(&measured);
                let counted: Vec<usize> =
                    widths.map(|cells| value.lines(f32::from(cells))).collect();
                assert_eq!(counted, drawn, "{text:?}");
            }
        }
    }

    /// The case this was built for, with the numbers the maintainer measured in the app. Specified for a pane of 168
    /// cells: the first five rows leave the names at 7. The long name in the sixth row takes the unused 18, which saves
    /// 3 lines there. Two more change nothing, since the columns just moved. In the ninth row all four names get the 29
    /// they need, and the state column gives up 4 for it. That is also what the complete table comes to. Of the widths
    /// in between, this is the lowest.
    #[test]
    fn repeated_long_names_get_their_room() {
        const ROOM: f32 = 168.;
        let mut table = Sizing::new(values(&WORKERS[0]));
        for (row, name) in WORKERS[1..]
            .iter()
            .zip([7., 7., 7., 7., 7., 25., 25., 25., 29.])
        {
            table.push(values(row));
            table.refine(ROOM);
            assert_eq!(inner(&table, ROOM)[0], name, "{row:?}");
        }
        assert_eq!(inner(&table, ROOM), [29., 21., 32., 78.]);
        table.settle(ROOM);
        assert_eq!(inner(&table, ROOM), [29., 21., 32., 78.]);
        let first = first_fit(&mut table, ROOM);
        for (widths, saved) in [
            ([7., 21., 32., 82.], 0),
            ([25., 21., 32., 82.], 12),
            ([28., 21., 32., 79.], 11),
            ([29., 21., 32., 78.], 15),
        ] {
            let widths = widths.map(|width| width + 2. * PADDING);
            let height = table.height(&widths, true).unwrap();
            assert_eq!(first - height, saved, "{widths:?}");
        }
    }

    /// Weighing the later rows is only worth it if it never makes a table worse. Specified for the study's tables at
    /// every width from 32 to 180: the complete table is at most as tall as with the first rows' columns, stays within
    /// the pane where those do, and is never narrower than they are. It is shorter often enough to matter.
    #[test]
    fn a_complete_table_is_never_taller_than_its_first_fit() {
        let mut shorter = 0;
        for (name, rows) in STUDY {
            let mut table = sizing(rows);
            for room in (32..=180).map(|room| room as f32) {
                table.settle(room);
                let first = table.allocation(Choice::FirstRows).widths(room);
                let (first, now) = (
                    first.iter().sum::<f32>(),
                    table.widths(room).iter().sum::<f32>(),
                );
                assert!(first <= now && now <= first.max(room), "{name} at {room}");
                let height = height(&mut table, room);
                let first = first_fit(&mut table, room);
                assert!(height <= first, "{name} at {room}: {height} over {first}");
                shorter += usize::from(height < first);
            }
        }
        assert!(shorter > 200, "{shorter} of {}", 7 * 149);
    }

    /// Dragging a pane's edge must move every column one way, whichever way the pane is shared. But the best way can
    /// change between two widths, and then a column does jump back, which is why the owner has to keep one choice
    /// while the pane is being resized. Specified, a cell at a time: with one choice no column ever shrinks as the pane
    /// grows, for any of the tables here, and for some table the choice does change.
    #[test]
    fn a_wider_pane_never_takes_room_from_a_column_within_a_choice() {
        let mut changes = 0;
        let study = STUDY.iter().map(|(_, rows)| sizing(rows));
        for mut table in study.chain([sizing(&WORKERS)]) {
            for choice in CHOICES {
                let way = table.allocation(choice);
                for room in 0..200 {
                    let (now, wider) = (way.widths(room as f32), way.widths(room as f32 + 1.));
                    let grows = now.iter().zip(&wider).all(|(now, wider)| now <= wider);
                    assert!(grows, "{choice:?} at {room}");
                }
            }
            let mut last = None;
            for room in 32..=180 {
                table.settle(room as f32);
                changes += usize::from(last.is_some_and(|last| last != table.shown.choice));
                last = Some(table.shown.choice);
            }
        }
        assert!(changes > 0);
    }

    /// Two long values must not push aside a column that every other row needs. Specified for 40 rows with a short key
    /// and an 80 cell explanation, then two with a 68 cell key, in a pane of 92: the explanations stay on one line,
    /// while the table is arriving and when it is complete.
    #[test]
    fn a_few_long_values_leave_the_others_readable() {
        const ROOM: f32 = 92.;
        let explanation = "it explains at some length ".repeat(3);
        let explanation = &explanation[..80];
        let key = "k".repeat(68);
        let mut table = Sizing::new(values(&["Key", "Explanation"]));
        for row in 0..42 {
            let short = format!("key {row}");
            table.push(values(&if row < 40 {
                [short.as_str(), explanation]
            } else {
                [key.as_str(), "short"]
            }));
            table.refine(ROOM);
            assert!(inner(&table, ROOM)[1] >= 80., "row {row}");
        }
        table.settle(ROOM);
        assert!(inner(&table, ROOM)[1] >= 80.);
    }

    /// Resizing the pane moves every column anyway, so a table that is still arriving needn't keep the ones that were
    /// best at the old width until its next row. Specified: a table that just moved its columns at one width gets those
    /// that suit another without a new row, however little it saves, and a second look at the same width changes
    /// nothing.
    #[test]
    fn a_resized_table_is_weighed_afresh() {
        let mut changed = 0;
        for (from, to) in [(100., 168.), (168., 90.), (60., 120.)] {
            let mut table = Sizing::new(values(&WORKERS[0]));
            for row in &WORKERS[1..] {
                table.push(values(row));
                table.refine(from);
            }
            let kept = table.widths(to);
            table.refine(to);
            let now = table.widths(to);
            changed += usize::from(now != kept);
            table.refine(to);
            assert_eq!(table.widths(to), now, "{from} to {to}, looked at again");
            let mut whole = sizing(&WORKERS);
            whole.settle(to);
            assert_eq!(
                height(&mut table, to),
                height(&mut whole, to),
                "{from} to {to}"
            );
        }
        assert!(changed > 0, "the premise: another way was better");
    }

    /// Columns that move with every row can't be read. Specified for 200 rows in which each value is longer than any
    /// before it, in one of three columns after the other: the columns move a few times, further and further apart.
    #[test]
    fn a_growing_table_moves_ever_more_rarely() {
        const ROOM: f32 = 150.;
        let mut table = Sizing::new(values(&["First", "Second", "Third"]));
        let mut moves = Vec::new();
        for row in 0..200 {
            let mut cells = [const { String::new() }; 3];
            for (column, cell) in cells.iter_mut().enumerate() {
                *cell = if row % 3 == column {
                    "word ".repeat(2 + row / 4).trim_end().to_owned()
                } else {
                    "x".to_owned()
                };
            }
            table.push(values(&cells));
            let before = table.widths(ROOM);
            table.refine(ROOM);
            if table.widths(ROOM) != before && row >= SAMPLED {
                moves.push(row + 1);
            }
        }
        assert!((2..=10).contains(&moves.len()), "{moves:?}");
        for pair in moves.windows(2) {
            assert!(2 * pair[1] >= 3 * pair[0], "{moves:?}");
        }
    }

    /// How a reply was cut into pieces on its way must not show in the finished table, nor may a reattach change it.
    /// Specified: a table whose rows came one by one, a few at a time or all at once has the same columns when it is
    /// complete, at any width, also when it was complete at another width before. While it is arriving, a burst moves
    /// the columns once, to where they belong after its last row.
    #[test]
    fn a_complete_table_does_not_depend_on_how_it_arrived() {
        for (name, rows) in STUDY {
            for room in [40., 75., 110., 168.] {
                let mut whole = sizing(rows);
                whole.settle(room);
                for burst in 1..rows.len() {
                    let mut table = Sizing::new(values(rows[0]));
                    for rows in rows[1..].chunks(burst) {
                        for row in rows {
                            table.push(values(row));
                        }
                        table.refine(room);
                    }
                    for room in [room + 20., room] {
                        table.settle(room);
                    }
                    assert_eq!(table.widths(room), whole.widths(room), "{name} at {room}");
                }
            }
        }
        let mut burst = sizing(&WORKERS);
        burst.refine(168.);
        assert_eq!(inner(&burst, 168.)[0], 29.);
    }

    /// Cutting a character off is worse than moving a column. Specified: right after the columns moved for a long
    /// name, when no other value may move them, a row with a character wider than a column widens that column at once.
    #[test]
    fn a_wide_character_never_waits() {
        const ROOM: f32 = 168.;
        let mut table = sizing(&WORKERS[..7]);
        table.refine(ROOM);
        assert_eq!(table.moved, 6, "the premise: the columns just moved");
        let before = inner(&table, ROOM);
        let mut row = values(&["w-near", "tab-order", "an hour", "Idle."]);
        row[0].widest = 40.;
        table.push(row);
        table.refine(ROOM);
        assert_eq!(table.moved, 6);
        let now = inner(&table, ROOM);
        assert!(before[0] < 40. && now[0] == 40., "{before:?} {now:?}");
    }

    /// One reply can hold thousands of rows, and going through all of them again for every new one would stall the
    /// window. Specified, once a table has more rows than are gone through again: a long value still gets room that no
    /// column uses. One that would have to take it from another column waits until the table is complete.
    #[test]
    fn a_long_table_defers_what_it_cannot_weigh() {
        let explanation = "words that explain it all ".repeat(3);
        let name = "a-long-name-of-several-parts";
        let run = |room: f32| {
            let mut table = Sizing::new(values(&["Name", "Explanation"]));
            for row in 0..RESCORED_ROWS + 200 {
                let long = row > RESCORED_ROWS;
                table.push(values(&if long {
                    [name, "short"]
                } else {
                    ["n-1", explanation.trim_end()]
                }));
                table.refine(room);
            }
            table
        };
        let natural = explanation.trim_end().len() as f32 + 6. + 4.;
        let mut roomy = run(natural + 20.);
        assert_eq!(inner(&roomy, natural + 20.)[0], 26.);
        roomy.settle(natural + 20.);
        assert_eq!(inner(&roomy, natural + 20.)[0], 28.);
        let mut tight = run(natural);
        assert_eq!(inner(&tight, natural)[0], 6.);
        tight.settle(natural);
        // The explanations are prose and take two cells for each one the names get.
        assert_eq!(inner(&tight, natural)[0], 25.);
    }

    /// The amount of text bounds the work as well as the number of rows does: a few rows of huge cells are as much to
    /// go through as many short ones. Such a table keeps its first fit without being counted from the top, from its
    /// heading on and in every pane, and is weighed when it is complete.
    #[test]
    fn huge_cells_are_not_gone_through_again() {
        let row = vec!["word ".repeat(800); 20];
        for rows in 0..SAMPLED + 2 {
            let mut table = sizing(&vec![row.clone(); rows + 1]);
            assert!(!table.fits_budget());
            for room in [200., 300.] {
                let first = Allocation {
                    choice: Choice::FirstRows,
                    columns: table.columns(),
                    longest: table.longest.clone(),
                };
                table.refine(room);
                assert_eq!(table.widths(room), first.widths(room), "{rows} rows");
                assert!(table.scores.is_empty(), "{rows} rows");
            }
            table.settle(300.);
            assert_eq!(table.weighed, rows);
        }
    }
}
