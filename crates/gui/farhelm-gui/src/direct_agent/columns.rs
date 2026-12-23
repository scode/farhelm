//! How wide the columns of a reply's table are ([`super::table`]). Lengths here are in cells of the terminal font.
//!
//! The columns are settled by the heading and the first few rows and then stay put, so a table that is still arriving
//! doesn't shift its columns under the reader for every long value further down. That leaves two jobs. [`Column::new`]
//! reads from those cells how narrow a column can get before its values stop being readable, and how wide it is worth
//! making. [`fit`] divides a pane's width between the columns. Widths under the narrowest are never given out: a pane
//! too small for them pans over the table instead.
//!
//! The kinds and their numbers come from comparing tables of dates, counts, PR lists, paths and prose at different pane
//! widths. They are taste, not measurements of anything.

use std::ops::Range;

use gpui::{Pixels, ShapedLine, SharedString};

/// The blank cell on either side of a column's text.
pub(super) const PADDING: f32 = 1.;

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

    /// The widest single character with its marks: what a column has to hold however it wraps.
    pub(super) fn widest(&self) -> f32 {
        self.widest
    }

    pub(super) fn is_empty(&self) -> bool {
        self.text.is_empty()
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

/// What a column asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Column {
    narrowest: f32,
    /// Its widest sampled value on one line. A list has [`BETWEEN_ITEMS`] on top, so that a longer one further down
    /// gets as many items on a line.
    natural: f32,
    /// How much of the spare room it takes at a time. Prose has the most to gain from it.
    share: f32,
}

impl Column {
    /// The column under `title` whose first rows hold `values`, the empty ones left out.
    pub(super) fn new(title: &Measured, values: &[Measured]) -> Self {
        let whole = |cell: &Measured| cell.width(0..cell.text.len());
        let least = if values.is_empty() { TOKEN } else { NARROWEST };
        let widest = |cells: &[Measured]| {
            cells
                .iter()
                .map(|cell| whole_cells(whole(cell).min(WIDEST)))
                .fold(0., f32::max)
        };
        let longest = widest(values);
        // Several short items, as in `#421, #422`. They read best with each item whole.
        let list = values.iter().any(|value| value.text.contains(", "))
            && values.iter().all(|value| {
                value
                    .split(", ")
                    .all(|(item, width)| !item.contains(' ') && whole_cells(width) <= TOKEN)
            });
        let after = if list { BETWEEN_ITEMS } else { 0. };
        let natural = (longest + after)
            .max(widest(std::slice::from_ref(title)))
            .max(least);
        let prose = values.iter().any(|value| {
            value
                .text
                .split(' ')
                .filter(|word| !word.is_empty())
                .count()
                >= 3
        });
        let (wanted, share) = if list {
            let item = values
                .iter()
                .flat_map(|value| value.split(", "))
                .map(|(_, width)| whole_cells(width))
                .fold(0., f32::max);
            (item + BETWEEN_ITEMS, 1.)
        } else if longest <= SHORT {
            // The heading stays on one line too if it is as short.
            (if natural <= SHORT { natural } else { longest }, 1.)
        } else if prose {
            (PROSE, 2.)
        } else {
            (TOKEN, 1.)
        };
        let heading = whole_cells(whole(title)).min(TOKEN);
        Self {
            narrowest: wanted.max(heading).max(NARROWEST).min(natural),
            natural,
            share,
        }
    }

    /// Make room for `widest`, a character that can't be broken. This is the one thing in a later row that can still
    /// widen a column, since the alternative is to cut it off.
    pub(super) fn holding(self, widest: f32) -> Self {
        let widest = whole_cells(widest);
        Self {
            narrowest: self.narrowest.max(widest),
            natural: self.natural.max(widest),
            ..self
        }
    }
}

/// The columns' widths, padding included, in a pane with `room` for them. They add up to more than `room` when it is
/// smaller than their least, and to less when every value already fits on one line.
///
/// Spare room goes out in rounds, a cell or two per column in a fixed order. A wider pane therefore only continues what
/// a narrower one began and never takes room from a column, so nothing jumps back and forth as the pane is resized.
pub(super) fn fit(columns: &[Column], room: f32) -> Vec<f32> {
    let mut widths: Vec<f32> = columns.iter().map(|column| column.narrowest).collect();
    let padding = 2. * PADDING * columns.len() as f32;
    let mut spare = room.floor() - padding - widths.iter().sum::<f32>();
    loop {
        let before = spare;
        for (width, column) in widths.iter_mut().zip(columns) {
            let more = column.share.min(column.natural - *width).min(spare);
            if more > 0. {
                *width += more;
                spare -= more;
            }
        }
        if spare == before {
            break;
        }
    }
    widths.iter().map(|width| width + 2. * PADDING).collect()
}

#[cfg(test)]
mod tests {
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

    /// Where a value's text gets its widths. The other tests make up one cell per character, so this is the only check
    /// that real shaping agrees. Specified, with the terminal's own face and part of the value bold: ordinary characters
    /// take a cell each, a character with a combining mark takes one, an escaped control character takes the eight it is
    /// spelled with, and the parts of a list are found by their text and measured by their glyphs, also when those are
    /// drawn in the opposite order.
    #[test]
    fn widths_come_from_the_shaped_text() {
        use crate::host_text::{Emphasis, HostSentence, HostText};
        use gpui::{AppContext as _, Context, IntoElement, Render, Window, div, px, size};

        struct Blank;
        impl Render for Blank {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div()
            }
        }

        // Shaping needs the bundled fonts. Opening a window with the screenshot renderer
        // would also require a GPU adapter, which the Linux release runner can lack.
        use std::sync::Arc;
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
            .unwrap();
        let measured = |cx: &mut gpui::HeadlessAppContext, value: &str| {
            let strong = Emphasis {
                strong: true,
                italic: false,
                tint: None,
            };
            let sentence = HostSentence::new("cell")
                .emphasized(&HostText::from_host(value), vec![(2, Some(strong))]);
            cx.update_window(window.into(), |_, window, _| {
                let face = gpui::TextStyle {
                    font_family: crate::assets::TERMINAL_FONT.into(),
                    ..gpui::TextStyle::default()
                };
                let shaped = |sentence: HostSentence, window: &Window| {
                    sentence.shaped(&face, px(13.), usize::MAX, window)
                };
                let cell = shaped(HostSentence::new("cell").text("m"), window).width;
                Measured::new(&shaped(sentence, window), cell)
            })
            .unwrap()
        };
        let near = |width: f32, cells: f32| (width - cells).abs() < 0.01;
        for (value, cells) in [("count", 5.), ("ae\u{301}b", 3.), ("a\tb", 10.)] {
            let measured = measured(&mut cx, value);
            let whole = measured.width(0..measured.text.len());
            assert!(near(whole, cells), "{value:?}: {whole}");
            assert!(near(measured.widest(), 1.), "{value:?}");
        }
        let list = measured(&mut cx, "#421, e\u{301}#2");
        let widths: Vec<f32> = list.split(", ").map(|(_, width)| width).collect();
        assert!(near(widths[0], 4.) && near(widths[1], 3.), "{widths:?}");
        // Right-to-left text is drawn from its end, so the first item's glyphs come last.
        let list = measured(&mut cx, "\u{5d0}\u{5d1}\u{5d2}\u{5d3}, \u{5d4}");
        let widths: Vec<f32> = list.split(", ").map(|(_, width)| width).collect();
        let alone = ["\u{5d0}\u{5d1}\u{5d2}\u{5d3}", "\u{5d4}"].map(|item| {
            let item = measured(&mut cx, item);
            item.width(0..item.text.len())
        });
        assert!(alone[0] > alone[1] + 1., "premise: {alone:?}");
        assert!(
            near(widths[0], alone[0]) && near(widths[1], alone[1]),
            "{widths:?}, alone {alone:?}"
        );
    }

    fn columns(rows: &[&[&str]]) -> Vec<Column> {
        (0..rows[0].len())
            .map(|index| {
                let values: Vec<_> = rows[1..]
                    .iter()
                    .filter(|row| !row[index].is_empty())
                    .map(|row| cell(row[index]))
                    .collect();
                Column::new(&cell(rows[0][index]), &values)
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
            let values: Vec<_> = values.iter().map(|value| cell(value)).collect();
            Column::new(&cell(title), &values)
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
}
