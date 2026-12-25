//! Pipe tables in a directly integrated agent's replies: where one starts, which lines belong to it and where a line's
//! cells are. A pure reading of the reply's text, with no rows and no GPUI in it.
//!
//! NOTE: This is not a Markdown parser. It recognizes the tables of [GitHub Flavored
//! Markdown](https://github.github.com/gfm/#tables-extension) and nothing else. What a cell holds is ordinary reply
//! markup, read by the same inline reader as every other line, and quotes and code fences come from the transcript's own
//! walk ([`ReplyBlocks`]).
//!
//! ## A table that is still arriving
//!
//! [`find`] reads the whole reply from its start every time, so what it says depends on the text alone and never on how
//! the text was cut into pieces on the way. Two things about the last line are therefore different while more may come:
//!
//! - The header and its delimiter line make a table only once both are complete. Until then they are the prose they look
//!   like, and [`Found::pending`] says that the last line may yet turn out to be a delimiter. The table drops that line
//!   when it does, which must not look like output going away.
//! - A last line without a pipe may be the first half of a row, so it doesn't end the table yet.
//!
//! Whether more may come is the caller's to say. A finished turn is not enough of a reason to think that it won't.
//!
//! ## An indented table
//!
//! Agents indent a table that belongs to a list item. This reader knows no lists, so it can't tell that indentation from
//! the one that makes a line code in Markdown. It goes by what the lines have in common instead: once they are
//! indented by four or more columns, or with a tab, all of them need the very same [`lead`]. A table that lines up has
//! that, and code with pipes in it hardly ever does next to a delimiter.

use std::ops::Range;

use super::transcript::{Place, ReplyBlocks, heading};

/// Where a column's cells sit in it, from the delimiter's colons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Align {
    Left,
    Center,
    Right,
}

/// One table of a reply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Table {
    /// The byte its header line starts at in the reply. Text only ever arrives at a reply's end, so this names the same
    /// table for as long as the reply is held, which its content can't: a reply can repeat a table word for word.
    pub(super) at: usize,
    /// Its lines, by number within the reply: the header, the delimiter, then the body.
    pub(super) lines: Range<usize>,
    pub(super) columns: Vec<Align>,
    /// How many bytes each of its lines starts with, after the quote marks, that only indent the table ([`lead`]). They
    /// are the same bytes on every line and no part of any cell.
    pub(super) lead: usize,
    /// No later text can add a row to it.
    pub(super) complete: bool,
}

/// The tables of one reply, in order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Found {
    pub(super) tables: Vec<Table>,
    /// The last line is still arriving and may become the delimiter below a possible header.
    pub(super) pending: bool,
}

/// The tables in a reply's text. `ended` says that nothing more will be added to it, which completes a last line that
/// has no line break.
pub(super) fn find(text: &str, ended: bool) -> Found {
    let mut found = Found::default();
    if !text.contains('|') {
        return found;
    }
    let mut blocks = ReplyBlocks::default();
    // The line just read, if a delimiter below it would make it a header.
    let mut header: Option<Header> = None;
    let mut open: Option<(Table, Margin)> = None;
    let mut next = 0;
    for (number, line) in text.split_inclusive('\n').enumerate() {
        let at = next;
        next += line.len();
        let terminated = line.strip_suffix('\n');
        let whole = ended || terminated.is_some();
        let line = terminated.unwrap_or(line);
        // A `\r` belongs to the line break after it, which may still be on its way. One that ends the whole reply is
        // text, and a line that ends in it is no delimiter, which would leave it out of sight (R-67S0N).
        let shown = line
            .strip_suffix('\r')
            .filter(|_| terminated.is_some() || !ended);
        let (depth, body, place) = blocks.read(shown.unwrap_or(line));
        let margin = Margin {
            depth,
            lead: lead(body),
        };
        let content = &body[margin.lead.len()..];
        let above = header.take();

        if let Some((table, _)) = open
            .as_mut()
            .filter(|(_, at)| *at == margin && place == Place::Text)
            && !starts_block(content)
            && pipes(content).next().is_some()
        {
            table.lines.end = number + 1;
            continue;
        }
        if !whole && open.is_some() {
            break;
        }
        if let Some((table, _)) = open.take() {
            found.tables.push(Table {
                complete: true,
                ..table
            });
        }
        if place != Place::Text {
            continue;
        }
        if let Some(above) = above {
            let columns = delimiter(content)
                .filter(|columns| columns.len() == above.cells && margin == above.margin);
            if !whole {
                found.pending = if shown.is_some() {
                    // Only the line break is still to come.
                    columns.is_some()
                } else if depth < above.margin.depth {
                    // The rest of its quote marks may be.
                    body.trim_start_matches([' ', '\t']).is_empty()
                } else if margin == above.margin {
                    begins_delimiter(content, above.cells)
                } else {
                    // The rest of its indentation may be.
                    depth == above.margin.depth && above.margin.lead.starts_with(body)
                };
            } else if let Some(columns) = columns {
                let table = Table {
                    at: above.at,
                    lines: number - 1..number + 1,
                    columns,
                    lead: margin.lead.len(),
                    complete: false,
                };
                open = Some((table, margin));
                continue;
            }
        }
        if !starts_block(content) && pipes(content).next().is_some() {
            header = Some(Header {
                at,
                margin,
                cells: cells(content).len(),
            });
        }
    }
    if let Some((table, _)) = open {
        found.tables.push(Table {
            complete: ended,
            ..table
        });
    }
    found
}

/// A line that a delimiter below it would turn into a table's header.
struct Header<'a> {
    at: usize,
    margin: Margin<'a>,
    cells: usize,
}

/// What is to the left of a line's content. All the lines of a table have the same.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Margin<'a> {
    /// How many quotes the line is in.
    depth: usize,
    lead: &'a str,
}

/// The spaces and tabs that indent a line (without its quote marks), where they mean anything. Up to three spaces don't,
/// so that a header and a delimiter a little out of line are still a table. A tab always does, since it reaches at
/// least the fourth column.
fn lead(line: &str) -> &str {
    let lead = &line[..line.len() - line.trim_start_matches([' ', '\t']).len()];
    if lead.len() > 3 || lead.contains('\t') {
        lead
    } else {
        ""
    }
}

/// The cells of one table line (without its quote marks and its [`lead`]), as byte ranges of it with the padding left
/// out.
///
/// The outermost pipes are optional and make no cells of their own. Only the ASCII space is padding: a tab is part of
/// what the agent wrote, and is shown as such.
pub(super) fn cells(line: &str) -> Vec<Range<usize>> {
    let trimmed = |cell: Range<usize>| {
        let text = &line[cell.clone()];
        let start = cell.end - text.trim_start_matches(' ').len();
        start..start.max(cell.start + text.trim_end_matches(' ').len())
    };
    let Range { start, end } = trimmed(0..line.len());
    let mut from = start;
    let mut bounds = pipes(line).peekable();
    if bounds.next_if_eq(&from).is_some() {
        from += 1;
    }
    let mut cells = Vec::new();
    for pipe in bounds {
        cells.push(trimmed(from..pipe));
        from = pipe + 1;
    }
    // Nothing follows a closing pipe. A lone pipe opens and closes one empty cell.
    if from < end || cells.is_empty() {
        cells.push(trimmed(from..end));
    }
    cells
}

/// The pipes that separate cells: those with an even number of backslashes before them. An escaped pipe is content even
/// inside inline code, which is how a cell holds a shell pipeline.
fn pipes(line: &str) -> impl Iterator<Item = usize> {
    let mut escaped = false;
    line.bytes().enumerate().filter_map(move |(at, byte)| {
        let separates = byte == b'|' && !escaped;
        escaped = byte == b'\\' && !escaped;
        separates.then_some(at)
    })
}

/// The columns a delimiter line sets up, if it is one. It needs a pipe of its own, or the rule under a line of prose
/// that happens to hold a pipe would make a table out of it.
fn delimiter(line: &str) -> Option<Vec<Align>> {
    if starts_block(line) || pipes(line).next().is_none() {
        return None;
    }
    let cells = cells(line);
    cells.into_iter().map(|cell| align(&line[cell])).collect()
}

/// What one delimiter cell says: one or more hyphens, with a colon on the side or sides the column is aligned to.
fn align(cell: &str) -> Option<Align> {
    let rest = cell.strip_prefix(':').unwrap_or(cell);
    let dashes = rest.strip_suffix(':').unwrap_or(rest);
    if dashes.is_empty() || !dashes.bytes().all(|byte| byte == b'-') {
        return None;
    }
    Some(match (rest.len() < cell.len(), dashes.len() < rest.len()) {
        (true, true) => Align::Center,
        (false, true) => Align::Right,
        (_, false) => Align::Left,
    })
}

/// Whether more text could turn this unfinished line into a delimiter for a header of `count` cells. A yes can still
/// come to nothing.
fn begins_delimiter(line: &str, count: usize) -> bool {
    let cells = cells(line);
    let Some((last, whole)) = cells.split_last() else {
        return false;
    };
    // Nothing more can be added to a cell with a pipe or a space after it.
    let closed = pipes(line).last().is_some_and(|pipe| pipe >= last.end)
        || (!last.is_empty() && last.end < line.len());
    let last = &line[last.clone()];
    let dashes = last.strip_prefix(':').unwrap_or(last);
    let rest = dashes.trim_start_matches('-');
    let begun = rest.is_empty() || (rest == ":" && dashes.len() > 1);
    !starts_block(line)
        && cells.len() <= count
        && whole
            .iter()
            .all(|cell| align(&line[cell.clone()]).is_some())
        && if closed { align(last).is_some() } else { begun }
}

/// Whether a line begins something that can't be part of a table, even with pipes in it: a heading or a list item. Quotes,
/// fences ([`ReplyBlocks`]) and the [`lead`] are gone by now. HTML isn't interpreted, so none of it counts.
fn starts_block(line: &str) -> bool {
    let text = line.trim_start_matches(' ');
    let digits = text.bytes().take_while(u8::is_ascii_digit).count();
    let marker = match digits {
        0 => text.strip_prefix(['-', '*', '+']),
        1..=9 => text[digits..].strip_prefix(['.', ')']),
        _ => None,
    };
    marker.is_some_and(|rest| rest.starts_with([' ', '\t'])) || heading(text).is_some()
}

#[cfg(test)]
mod tests {
    use super::super::transcript::layout_lines;
    use super::*;

    /// The tables a finished reply holds, each as the text of its rows' cells. The delimiter is left out, as it is on
    /// screen.
    fn read(text: &str) -> Vec<Vec<Vec<&str>>> {
        grids(text, &find(text, true))
    }

    fn grids<'a>(text: &'a str, found: &Found) -> Vec<Vec<Vec<&'a str>>> {
        let lines: Vec<&str> = text
            .split('\n')
            .map(|line| line.strip_suffix('\r').unwrap_or(line))
            .collect();
        found
            .tables
            .iter()
            .map(|table| {
                table
                    .lines
                    .clone()
                    .filter(|&number| number != table.lines.start + 1)
                    .map(|number| {
                        // Within a table every line has the same quote depth, so the marks strip the same way.
                        let (_, body, _) = ReplyBlocks::default().read(lines[number]);
                        let body = &body[table.lead..];
                        cells(body).into_iter().map(|cell| &body[cell]).collect()
                    })
                    .collect()
            })
            .collect()
    }

    /// The header and delimiter decide everything about a table, and agents write both with and without outer pipes.
    /// Specified: outer pipes are optional on each line separately, one column is enough when the delimiter has a pipe,
    /// colons align, and a table can follow prose directly. A cell keeps its inner spaces and tabs and loses only the
    /// space padding.
    #[test]
    fn a_header_and_its_delimiter_start_a_table() {
        let text = "Plans:\n| Date | Plan |\n| --- | :-: |\n| Dec 20 | a  b |\n Dec 21 |\tc\n";
        let found = find(text, true);
        assert_eq!(
            found.tables,
            [Table {
                at: 7,
                lines: 1..5,
                columns: vec![Align::Left, Align::Center],
                lead: 0,
                complete: true,
            }]
        );
        assert_eq!(
            read(text),
            [[["Date", "Plan"], ["Dec 20", "a  b"], ["Dec 21", "\tc"]]]
        );
        assert_eq!(read("| One |\n|-|\n| 1 |"), [[["One"], ["1"]]]);
        let aligned = find("a|b|c|d\n:-|-|:-:|-:\n", true);
        assert_eq!(
            aligned.tables[0].columns,
            [Align::Left, Align::Left, Align::Center, Align::Right]
        );
    }

    /// Anything short of a complete pair must stay the prose or code it is today, since a reply is full of pipes that
    /// are not tables. Specified: no table for a delimiter with another number of cells, without a pipe or with
    /// anything but hyphens and colons in it; for a header that is a heading or a list item; where the two are indented
    /// differently, by four or more columns or with a tab; or where a code fence or a quote separates them.
    #[test]
    fn a_near_miss_stays_prose() {
        for text in [
            "a | b\n| --- |\n",
            "| a |\n---\n",
            "a | b\n--- | -x-\n",
            "a | b\n--- |\n",
            "a | b\n: | -\n",
            "a | b\n\n--- | ---\n",
            "# a | b\n--- | ---\n",
            "- a | b\n--- | ---\n",
            "12. a | b\n--- | ---\n",
            "    a | b\n--- | ---\n",
            "\ta | b\n--- | ---\n",
            "a | b\n    --- | ---\n",
            "    a | b\n     --- | ---\n",
            "\ta | b\n    --- | ---\n",
            "    # a | b\n    --- | ---\n",
            "    - a | b\n    --- | ---\n",
            "#\ta | b\n--- | ---\n",
            "a | b\n- | -\n",
            "a \\| b\n--- | ---\n",
            "```\na | b\n--- | ---\n```\n",
            "````\n```\na | b\n--- | ---\n````\n",
            "a | b\n```\n--- | ---\n```\n",
            "> a | b\n--- | ---\n",
            "a | b\n> --- | ---\n",
            "cat a | wc -l\ncat b | wc -l\n",
        ] {
            assert_eq!(find(text, true), Found::default(), "{text:?}");
        }
    }

    /// Agents indent the table of a list item, and one that stays raw text is hard to read. Specified: a header and a
    /// delimiter with the same spaces or tabs before them start a table at that indentation, in a quote too, and no cell
    /// holds any of it. A row with other indentation ends the table, however little it differs.
    #[test]
    fn an_indented_table_keeps_one_indentation() {
        for lead in ["    ", "      ", "\t", " \t ", "> \t", ">     "] {
            let text = format!("{lead}a|b\n{lead}-|-\n{lead}1|\t2\n{lead} 3|4\n");
            let found = find(&text, true);
            assert_eq!(found.tables.len(), 1, "{text:?}");
            assert_eq!(found.tables[0].lines, 0..3, "{text:?}");
            assert_eq!(read(&text), [[["a", "b"], ["1", "\t2"]]], "{text:?}");
        }
    }

    /// Where a table stops decides which lines wrap as prose. Specified: a blank line, a line without a pipe, a list
    /// item, a heading, an indented line, a fence and a change of quote depth each end it, whatever pipes they hold. A
    /// line after the end can start another table.
    #[test]
    fn a_table_ends_where_another_block_begins() {
        for end in [
            "",
            "  ",
            "done",
            "- x | y",
            "3) x | y",
            "## x | y",
            "#\tx | y",
            "    x | y",
            "```",
            "> x | y",
        ] {
            let text = format!("a|b\n-|-\n1|2\n{end}\n3|4\n");
            let found = find(&text, true);
            assert_eq!(found.tables.len(), 1, "{end:?}");
            assert_eq!(found.tables[0].lines, 0..3, "{end:?}");
        }
        let quoted = "> a|b\n> -|-\n> 1|2\nc|d\n-|-\n3|4\n";
        assert_eq!(
            read(quoted),
            [[["a", "b"], ["1", "2"]], [["c", "d"], ["3", "4"]]]
        );
    }

    /// Uneven rows are what agents most often get wrong, and one must not lose or shift a value. Specified: every cell
    /// that is there is reported, empty ones too, however many the header has. Only a pipe after an even number of
    /// backslashes separates, inside inline code as well.
    #[test]
    fn a_row_reports_the_cells_it_has() {
        let row = |line: &str| -> Vec<String> {
            cells(line)
                .into_iter()
                .map(|cell| line[cell].to_owned())
                .collect()
        };
        assert_eq!(row("| a | | c |  "), ["a", "", "c"]);
        assert_eq!(row("|a||"), ["a", ""]);
        assert_eq!(row("|"), [""]);
        assert_eq!(row("  | "), [""]);
        assert_eq!(row("a|b|c|d"), ["a", "b", "c", "d"]);
        assert_eq!(
            row(r"| `ls \| wc` | b\\ | c\\\| |"),
            [r"`ls \| wc`", r"b\\", r"c\\\|"]
        );
        assert_eq!(row("| 日付 | é |"), ["日付", "é"]);
    }

    /// The reply arrives in pieces cut anywhere, so nothing may depend on the cuts, and the reader watches every state
    /// in between. For each cut of small replies at a character boundary, specified:
    ///
    /// - A table never claims a line it later gives up: its lines are a prefix of what the finished reply gives it, and
    ///   its place and its columns are the same.
    /// - A line that has reached a table's body with a pipe in it is in the table at once.
    /// - The one line that can leave the screen, a delimiter still arriving, was announced as pending at every step
    ///   before.
    #[test]
    fn every_prefix_of_a_reply_reads_like_its_start() {
        for text in [
            "Plans | today\n| Date | Plan |\n|:---|---:|\n| Dec 20 | `a \\| b` |\n| 日 | [x](https://e/a) |\r\nend | of it\n\nafter",
            "a|b\n-|-\n1\n2|3\n",
            "> a | b\n> --- | ---\n> 1 | 2 | 3\n> \\|\nx | y\n",
            ">> a|b\n >\t> -|-\r\n>> 1|2\n> 3|4\n",
            "```\na|b\n-|-\n```\na|b\r\n-|-\r\n- x | y\n",
            "cat a | sort\n--|\n---\n| :- |\n| - |\n| : |\n",
            "1. x\n\n      a|b\n      -|-\n      1|2\n      |3\n   4|5\n",
            "> \t a|b\n> \t -|-\n> \t 1|2\n> \t3|4\n",
            "```a|b```\na|b\n-|-\n1|2\n",
            "````\n```\na|b\n-|-\n````\na|b\n-|-\n1|2\n",
        ] {
            let end = find(text, true);
            assert!(!end.tables.is_empty(), "the premise: {text:?} has a table");
            for cut in (0..=text.len()).filter(|&cut| text.is_char_boundary(cut)) {
                let part = &text[..cut];
                let now = find(part, false);
                for (seen, last) in now.tables.iter().zip(&end.tables) {
                    assert_eq!(
                        (seen.at, &seen.columns),
                        (last.at, &last.columns),
                        "{part:?}"
                    );
                    assert!(seen.lines.end <= last.lines.end, "{part:?}");
                    if seen.complete {
                        assert_eq!(seen, last, "{part:?}");
                    }
                }
                assert!(now.tables.len() <= end.tables.len(), "{part:?}");
                // Whatever is still open is the last table, and only text that nothing follows leaves it open.
                assert!(now.tables.iter().rev().skip(1).all(|table| table.complete));

                let last = part.split('\n').count() - 1;
                let tail = part.rsplit('\n').next().unwrap();
                if tail.is_empty() {
                    continue;
                }
                for table in &end.tables {
                    if table.lines.start + 1 == last {
                        assert!(now.pending, "{part:?}");
                    } else if table.lines.contains(&last)
                        && last > table.lines.start
                        && tail.contains('|')
                    {
                        assert_eq!(now.tables.last().unwrap().lines.end, last + 1, "{part:?}");
                    }
                }
                // A finished reply waits for nothing.
                assert!(!find(part, true).pending);
            }
        }
    }

    /// The scan reads a line as written and the rows read it with its tabs expanded, and the two must agree on where
    /// it stands or a table swallows lines drawn as something else. Specified: tabs around quote marks, inside a fence
    /// and before a fence change neither the depth nor the place of any line.
    #[test]
    fn tabs_change_neither_quotes_nor_fences() {
        let text = "\t> a\n>\t> b\n> \t> c\n\t```\n\t> d\n```\n>\t```\n>\te\n\tf\n";
        let (mut written, mut expanded) = (ReplyBlocks::default(), ReplyBlocks::default());
        let mut depths = Vec::new();
        for (line, laid) in text.lines().zip(layout_lines(text)) {
            let (depth, _, place) = written.read(line);
            let (laid_depth, _, laid_place) = expanded.read(&laid);
            assert_eq!((depth, place), (laid_depth, laid_place), "{line:?}");
            depths.push(depth);
        }
        assert_eq!(depths, [1, 2, 2, 0, 0, 0, 1, 1, 0]);
    }

    /// A last line may be cut mid-row or be all there is, and only the caller knows which. Specified: while more may
    /// come, a delimiter without its line break makes no table and a line without a pipe leaves the table open; once
    /// the reply has ended, both are read as they stand.
    #[test]
    fn the_last_line_counts_once_the_reply_has_ended() {
        assert_eq!(
            find("a|b\n-|-", false),
            Found {
                tables: vec![],
                pending: true
            }
        );
        let ended = find("a|b\n-|-", true);
        assert_eq!(ended.tables[0].lines, 0..2);
        assert!(ended.tables[0].complete && !ended.pending);

        let text = "a|b\n-|-\n1|2\n3";
        assert!(!find(text, false).tables[0].complete);
        assert_eq!(find(text, false).tables[0].lines, 0..3);
        assert_eq!(find(text, true).tables[0].lines, 0..3);
        assert!(find(text, true).tables[0].complete);
        // A complete line without a pipe ends it whether or not more text may follow.
        assert!(find("a|b\n-|-\n1|2\n3\n", false).tables[0].complete);
        // So can a reply that stops right after a row.
        assert!(!find("a|b\n-|-\n1|2\n", false).tables[0].complete);
    }

    /// The pending line is taken out of the count of new output, so a line that can't become a delimiter must not claim
    /// to be one. Specified: too many cells, a letter, a list marker or a stray colon rule it out at once, and the start
    /// of a delimiter under a line that can't be a header is only text.
    #[test]
    fn only_the_start_of_a_delimiter_is_pending() {
        for (text, pending) in [
            ("a|b\n|", true),
            ("a|b\n---", true),
            ("a|b\n| :-: | :", true),
            ("a|b\n-|-:", true),
            ("a|b\n-|-|-", false),
            ("a|b\n- ", false),
            ("a|b\n- |", false),
            ("a|b\n- x", false),
            ("a|b\n::", false),
            ("a|b\n: |", false),
            ("a|b\n: ", false),
            ("a|b\n-- ", true),
            ("a|b\n---\r", false),
            ("a|b\n-|-\r", true),
            (">> a|b\n> ", true),
            (">> a|b\n> x", false),
            ("> a|b\n>> -", false),
            ("ab\n-", false),
            ("# a|b\n-", false),
            ("a|b\n\n-", false),
            ("    a|b\n  ", true),
            ("    a|b\n    -", true),
            ("    a|b\n  -", false),
            ("    a|b\n     ", false),
            ("\ta|b\n ", false),
            ("a|b\n    ", false),
        ] {
            assert_eq!(find(text, false).pending, pending, "{text:?}");
        }
    }
}
