//! File paths a program printed, as terminal links: the old web client's detection in `terminal-files.js` at reference
//! commit 24bc0580 (`pathTokens`, `cutPathLink`, `pathLinks`, `softPathLinks` and `sameRange`), ported to the grid
//! model's rows. The old client's `oscTarget`, which also made a program's `file://` hyperlink a file link, is not
//! ported: every hyperlink that is not a web address is inert (R-017WP).
//!
//! NOTE: This is recognition only. A path link grants nothing: the session's host decides what the path names (a
//! relative path is resolved against the session's directory, never a shell's later one), and the terminal must
//! show that host's answer in a hover before a click may transfer anything (R-F53V8, R-XH6XQ).
//!
//! The rules, from CONTRACT/file-links.md: absolute and `~/` paths, and relative paths containing a slash or a file
//! extension, count; plain words, version numbers and scheme-bearing text do not, and file names with whitespace are
//! not supported. What stays outside a link is R-N67K8's: `without_suffix` drops it from a path's end, and the
//! [`CJK_MARKS`] end a path wherever they stand. A path that a soft wrap splits joins as one logical line. As a
//! deliberate exception, a path a program cut with its own line break joins across one isolated pair of rows when the
//! continuation could not have fit on the head row (see [`GridModel::cut_path_link`]).
//!
//! A program's hyperlink (OSC 8) owns its cells, whatever its scheme and whether or not it is concealed: a printed path
//! never includes one of them, and when a cut is joined, a hyperlink's space is never taken for the padding or
//! indentation the join skips. Otherwise plain text beside a hyperlink could borrow its label, as `/tmp/` followed by a
//! hyperlink labelled `report.pdf` would name `/tmp/report.pdf`, a file the program never printed as a path.
//!
//! Offsets here are byte offsets into the recognition text, each byte mapped to the cell that owns it. The old code
//! counted UTF-16 units; its 8192-character bounds are kept in UTF-16 units, so the same output reaches the same
//! limit.
//!
//! Text with no cells gets the same rules through [`text_links`]: one line of a directly integrated agent's transcript,
//! read for its web addresses and paths exactly as a terminal row is, so a path is offered (or not) the same on either
//! surface. It has no hyperlinks and no cut rows, so only the web-address-first ordering and the path tokens apply.

use crate::{
    GridModel, LinkKind, Position, Selection, SelectionMode, TerminalLink, constant_regex,
    links::{CJK_MARKS, is_js_space},
};
use regex::Regex;
use std::sync::LazyLock;

/// The longest text, in UTF-16 units, that path recognition reads: a logical line, or one row of a cut. Past it a line
/// has no path links at all, rather than a truncated token whose apparent start would change what counts as a path.
///
/// Printed web addresses on the grid share this limit and [`MAX_WRAP_ROWS`], but apply both to the text on each side of
/// the asked row and to the address itself, so up to twice as much is read for them (R-1A6GH).
pub(super) const MAX_TEXT_UNITS: usize = 8192;

/// How many rows past its first a soft-wrapped logical line may reach and still have path links: 129 rows in all,
/// as in the old client (its `> 128` checks). The walk back from the asked row to the line's start gives up at the
/// same distance, so a huge wrapped line is never read whole.
pub(super) const MAX_WRAP_ROWS: u64 = 128;

/// The columns a TUI may leave free at the right of a row it breaks itself. A continuation that would have fit in the
/// head row with more than this to spare was not moved by a line break, so it is not joined.
const TUI_MARGIN: i32 = 4;

/// Version-like tokens (`1.2.3`, `v1.5x`, `1.2.3-rc.1+build.5`) that are never paths. Each dotted component starts with
/// a digit; hyphens belong only to the suffix, which is `+build`, `-pre` or `-pre+build`. The old client shaped the
/// pattern this way to avoid quadratic backtracking in the browser; the regex crate matches in linear time anyway, and
/// the shape is kept because it defines which tokens count as versions. `\d` and `\w` are spelled out as ASCII
/// classes because JavaScript's are ASCII and the regex crate's are Unicode.
static NUMERIC_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    constant_regex(
        r"(?i)^[+-]?v?[0-9]+(?:\.[0-9][a-z0-9_]*)+(?:\+[0-9A-Z_a-z.-]+|-[0-9A-Z_a-z.-]*|-(?:[0-9A-Z_a-z-]|\.[0-9])*\+[0-9A-Z_a-z.-]+)?$",
    )
});
static SCHEME: LazyLock<Regex> = LazyLock::new(|| constant_regex(r"(?i)^[a-z][a-z0-9+.-]*:"));
static EXTENSION: LazyLock<Regex> =
    LazyLock::new(|| constant_regex(r"(?i)[^/.]+\.[a-z0-9][a-z0-9_-]*$"));
static LOCATION: LazyLock<Regex> = LazyLock::new(|| {
    constant_regex(r"(?::[0-9]+(?::[0-9]+)?(?:-[0-9]+(?::[0-9]+)?)?|#L[0-9]+(?:-L?[0-9]+)?)$")
});

/// Possible token boundaries. Only parentheses and square brackets can turn out to be part of a name.
const DELIMITERS: &[char] = &['"', '\'', '`', '<', '>', '(', ')', '{', '}', '[', ']'];
/// Sentence punctuation dropped from a path's end.
const SENTENCE_END: &[char] = &['.', ',', ';', '!', '?'];
/// What the old client stripped from a whole chunk's end before judging its scheme ([`path_tokens`] says what a chunk
/// is).
const CHUNK_END: &[char] = &[
    '.', ',', ';', '!', '?', '"', '\'', '`', '<', '>', '(', ')', '{', '}', '[', ']',
];

/// The ASCII characters plain text and Markdown draw rules with: `---`, `***` and `___` thematic breaks, `===` and
/// `---` heading underlines, and `~~~` fences.
const ASCII_RULE: &[char] = &['-', '=', '_', '*', '~'];
/// How many rule glyphs in a row make a drawn line rather than part of a file name. Two leading dashes or underscores
/// are ordinary in names (`--verbose.log`, `__init__.py`). A single table border already ends a chunk.
const RULE_RUN: usize = 3;

/// The C0 controls and DEL, which no path may contain.
fn is_control(ch: char) -> bool {
    ch <= '\u{1f}' || ch == '\u{7f}'
}

/// A single table border separates cells even when neither side has a space.
fn is_box_or_block(ch: char) -> bool {
    ('\u{2500}'..='\u{259f}').contains(&ch)
}

/// Whether `ch` is a glyph a terminal program draws rules and bars with: anything in Unicode's Box Drawing
/// (`─`, `═`, `━`, `├`, `╰`) and Block Elements (`▔`, `▁`, `█`) blocks, or one of the [`ASCII_RULE`] characters.
fn is_rule_glyph(ch: char) -> bool {
    is_box_or_block(ch) || ASCII_RULE.contains(&ch)
}

/// Whether `text` begins with a drawn divider line: at least [`RULE_RUN`] rule glyphs in a row, in any mix, since a
/// TUI's border joins lines with corners and junctions (`├──`, `╰─┴─`).
///
/// This is structure, not a list of what each harness draws: a cut path's tail is the rest of a file name, and a name
/// almost never opens with a run of rule glyphs, while the rule a TUI draws under its output does. Such a
/// row only looks like a continuation because it is wide enough that the cut's fit rule cannot tell it apart.
fn starts_with_divider(text: &str) -> bool {
    let mut chars = text.chars();
    (0..RULE_RUN).all(|_| chars.next().is_some_and(is_rule_glyph))
}

/// Text that names a URI rather than a file: a scheme, `://` anywhere, or a `//` network path.
fn scheme_bearing(text: &str) -> bool {
    SCHEME.is_match(text) || text.contains("://") || text.starts_with("//")
}

/// Drop a diagnostic location or a source link's `#L` anchor, including either kind of range.
fn without_location(text: &str) -> &str {
    LOCATION
        .find(text)
        .map_or(text, |found| &text[..found.start()])
}

/// `text` without what may follow a path: trailing `marks`, then one colon with any `marks` before it, then a
/// diagnostic location. Compilers print that colon after the location (`src/a.c:12:5: error`), and tools print one
/// after a bare path (`Modified a.rs:`) or a quoted location (`(main.c:12):`).
///
/// A scheme followed by any text keeps its colon, so its chunk is still refused. One followed only by marks loses it,
/// which is harmless, because nothing is left there to be taken for a path.
fn without_suffix<'t>(text: &'t str, marks: &[char]) -> &'t str {
    let text = text.trim_end_matches(marks);
    let text = text
        .strip_suffix(':')
        .map_or(text, |rest| rest.trim_end_matches(marks));
    without_location(text)
}

/// The maximal runs of `text` containing no `separator`, with their byte offsets.
fn runs(text: &str, separator: impl Fn(char) -> bool) -> Vec<(usize, &str)> {
    let mut found = Vec::new();
    let mut start = None;
    for (at, ch) in text.char_indices() {
        match (separator(ch), start) {
            (true, Some(from)) => {
                found.push((from, &text[from..at]));
                start = None;
            }
            (false, None) => start = Some(at),
            _ => {}
        }
    }
    if let Some(from) = start {
        found.push((from, &text[from..]));
    }
    found
}

/// Whitespace, CJK punctuation and table borders start a new chunk, even after a URL (R-N67K8).
fn ends_chunk(ch: char) -> bool {
    is_js_space(ch) || CJK_MARKS.contains(ch) || is_box_or_block(ch)
}

/// A quote or brace settles the end of a path even in a cut excerpt. A parenthesis or square bracket may yet
/// prove internal once the rest arrives, as in `src/report.rs(1).txt`.
fn settles_end(ch: char) -> bool {
    ends_chunk(ch) || matches!(ch, '"' | '\'' | '`' | '<' | '>' | '{' | '}')
}

/// A slash before the first '=' makes it part of the name. Only peel an option or assignment when the value
/// starts with an explicit path prefix. Check for a network path after peeling, both before and after splitting
/// on brackets, so even `SRC=//cdn.test/(app.js)` cannot donate a filename.
fn assignment_value(text: &str) -> &str {
    if let Some((key, value)) = text.split_once('=')
        && !key.contains('/')
        // Inside a call the chunk can start with the function name. A URI query in its
        // argument still belongs to the URI even when the value looks like a local path.
        && !SCHEME.is_match(key)
        && ["/", "~/", "./", "../"]
            .into_iter()
            .any(|prefix| value.starts_with(prefix))
    {
        value
    } else {
        text
    }
}

/// Return the byte offset and name of the path in a piece. Apply the same test to the text between brackets.
/// A call like `open(src/main.rs).read()` must offer the argument even though both shapes look like paths.
fn path_in(piece: &str) -> Option<(usize, &str)> {
    let value = assignment_value(piece);
    if !value.contains(['/', '.']) {
        return None;
    }
    let path = without_suffix(value, SENTENCE_END);
    // A version can have the shape of an extension (`1.5x`). A slash rules out a version, so `./1.5x` still counts.
    (!path.chars().any(is_control)
        && !scheme_bearing(path)
        && !NUMERIC_VERSION.is_match(path)
        && (path.contains('/') || EXTENSION.is_match(path)))
    .then_some((piece.len() - value.len(), path))
}

/// Brackets need name text or a slash on either side. An extension can also follow, as in `report(1).pdf`.
fn touches_path(before: &str, after: &str) -> bool {
    let name = |ch: char| ch.is_alphanumeric() || matches!(ch, '_' | '-' | '/');
    before.ends_with(name)
        && (after.starts_with(name)
            || after
                .strip_prefix('.')
                .is_some_and(|rest| rest.starts_with(|ch: char| ch.is_ascii_alphanumeric())))
}

/// Split at quotes and brackets, reclaiming a balanced pair and everything nested in it when the pair belongs
/// to the surrounding name. Remember offsets rather than recursing on a terminal line of arbitrary nesting depth.
fn path_pieces(chunk: &str) -> Vec<(usize, &str)> {
    let mut pieces: Vec<(usize, &str)> = Vec::new();
    // Each opening records how to undo its split. Inner pairs only truncate later pieces, so the index
    // of the piece before an outstanding opening stays valid until that opening is matched or discarded.
    let mut openings = Vec::new();
    let mut start = 0;
    for (at, mark) in chunk.match_indices(DELIMITERS) {
        let piece = &chunk[start..at];
        match mark {
            "(" | "[" => openings.push((mark, start, pieces.len())),
            ")" | "]" => {
                if let Some((left, from, index)) = openings.pop()
                    && matches!((left, mark), ("(", ")") | ("[", "]"))
                {
                    // The piece before the opening bracket and any delimited pieces inside it are tentative.
                    // If the pair belongs to the name, continue that first piece across both brackets.
                    let (_, before) = pieces[index];
                    if touches_path(before, &chunk[at + 1..])
                        && path_in(piece).is_none()
                        && !pieces[index + 1..]
                            .iter()
                            .any(|&(_, inner)| path_in(inner).is_some())
                    {
                        pieces.truncate(index);
                        start = from;
                        continue;
                    }
                } else {
                    openings.clear();
                }
            }
            _ => openings.clear(),
        }
        pieces.push((start, piece));
        start = at + 1;
    }
    pieces.push((start, &chunk[start..]));
    pieces
}

/// The byte ranges of `text` that are paths, in order. A whole chunk ([`ends_chunk`]) that is scheme-bearing gives
/// nothing, before it is split at quotes and brackets: otherwise `javascript:alert(document.domain)` would donate
/// `document.domain` once its scheme-bearing prefix was split off.
///
/// A CJK mark starts a new chunk, so a path after `https://a.test/x，` is found. The refusal therefore ends there too:
/// `javascript:alert。document.domain` offers `document.domain`, as it would after a space, and the host's answer
/// decides what that is.
fn path_tokens(text: &str) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    for (chunk_at, chunk) in runs(text, ends_chunk) {
        let unwrapped = without_suffix(chunk.trim_start_matches(DELIMITERS), CHUNK_END);
        if SCHEME.is_match(unwrapped)
            || chunk.contains("://")
            || assignment_value(unwrapped).starts_with("//")
        {
            continue;
        }
        for (piece_at, piece) in path_pieces(chunk) {
            if let Some((offset, path)) = path_in(piece) {
                let start = chunk_at + piece_at + offset;
                found.push((start, start + path.len()));
            }
        }
    }
    found
}

/// Whether a line is short enough for [`text_links`] to look for links in it. A caller that shows a line in several
/// pieces asks this about the whole line first, since each piece may be short enough.
pub fn within_link_limit(line: &str) -> bool {
    line.encode_utf16().take(MAX_TEXT_UNITS + 1).count() <= MAX_TEXT_UNITS
}

/// The web addresses and file paths in one line of plain text that has no terminal cells (a directly integrated agent's
/// transcript row), as byte ranges with their kind, in text order: [`LinkKind::Text`] for a printed web address,
/// [`LinkKind::Path`] for a printed path. Never [`LinkKind::Osc`]: plain text has no program hyperlinks.
///
/// The recognizers are the terminal's own, so a line reads the same here as printed in a terminal: web addresses come
/// first and own their bytes (a path overlapping one is dropped, as [`GridModel::path_link_at`] lets a printed address
/// own its cells), and paths follow the same conservative rules. A line over [`MAX_TEXT_UNITS`] UTF-16 units has no
/// links at all, web or path. A terminal's over-long line has no paths either, but it can still offer web addresses,
/// because the limits apply differently to those (R-1A6GH).
///
/// The bound is also what keeps this cheap on a transcript: an agent can print one huge unwrapped line (minified
/// output, a long tool result), and every streamed delta to it rebuilds the row. Counting stops one unit past the
/// limit, so such a line costs at most [`MAX_TEXT_UNITS`] units of work however long it grows, and neither the
/// address regex nor the path splitter ever reads it.
///
/// This is recognition only, as everywhere in this crate: a web range still passes [`crate::web_target`] before a click
/// opens it, and a path still needs the session's host to say what it names (R-F53V8).
pub fn text_links(text: &str) -> Vec<(LinkKind, std::ops::Range<usize>)> {
    text_links_in_excerpt(text, 0..text.len())
}

/// Recognize a transcript line as a whole, but withhold links that may continue beyond a cut.
/// `kept` is the byte range between any cut markers, extending to the line edge
/// on each uncut side. The markers still count toward the length limit.
pub fn text_links_in_excerpt(
    text: &str,
    kept: std::ops::Range<usize>,
) -> Vec<(LinkKind, std::ops::Range<usize>)> {
    if !within_link_limit(text) {
        return Vec::new();
    }
    let Some(content) = text.get(kept.clone()) else {
        return Vec::new();
    };
    // A missing scheme can turn part of a URL into a path. Wait for a whole new chunk
    // before accepting a path, even if a quote or parenthesis would split a path token.
    let (path_start, url_start) = if kept.start == 0 {
        (0, 0)
    } else {
        let first = |boundary: fn(char) -> bool| {
            kept.start + content.find(boundary).unwrap_or(content.len())
        };
        (
            first(ends_chunk),
            first(|ch| ends_chunk(ch) || "\"{}|\\^<>`".contains(ch)),
        )
    };
    // A diagnostic suffix alone doesn't settle the end of a filename. For an address
    // only the URL recognizer can tell a closer from punctuation at the cut (R-D3RVW).
    let cut = (kept.end < text.len()).then_some(kept.end);
    let path_end = if cut.is_some() {
        kept.start + content.rfind(settles_end).unwrap_or(0)
    } else {
        text.len()
    };
    let web = crate::links::text_web_ranges(text, cut);
    let paths = path_tokens(text);
    let mut found: Vec<(LinkKind, std::ops::Range<usize>)> = paths
        .into_iter()
        .filter(|&(start, end)| start >= path_start && end <= path_end)
        .filter(|&(start, end)| {
            !web.iter()
                .any(|range| start < range.end && range.start < end)
        })
        .map(|(start, end)| (LinkKind::Path, start..end))
        .chain(
            web.iter()
                .filter(|r| r.start >= url_start)
                .cloned()
                .map(|range| (LinkKind::Text, range)),
        )
        .collect();
    found.sort_by_key(|(_, range)| range.start);
    found
}

/// The cell one byte of a recognition text came from, with the boundary after that cell.
#[derive(Clone, Copy)]
struct Owner {
    line: u64,
    col: u16,
    end: u16,
    /// Whether a program's hyperlink owns the cell ([`crate::GridRow::owns_cell`]). Such a byte is still
    /// read, so tokens split where they would on screen, but no path may include it and no cut may skip it.
    hyperlinked: bool,
}

/// Text read from rows for recognition, each byte mapped to its cell, with its length in UTF-16 units for the bounds.
#[derive(Default)]
struct CellText {
    text: String,
    owners: Vec<Owner>,
    units: usize,
}

impl CellText {
    fn push(&mut self, text: &str, owner: Owner) {
        self.text.push_str(text);
        self.owners.extend(std::iter::repeat_n(owner, text.len()));
        self.units += text.encode_utf16().count();
    }

    /// The length of the text without its trailing padding: the spaces after its last other character, stopping at
    /// a hyperlink's cell, which is the program's text and never padding even when it is a space.
    fn padded_end(&self) -> usize {
        let unpadded = self
            .text
            .bytes()
            .zip(&self.owners)
            .rposition(|(byte, owner)| byte != b' ' || owner.hyperlinked);
        unpadded.map_or(0, |at| at + 1)
    }

    /// The length of the text's indentation: its leading spaces, stopping at a hyperlink's cell for the same reason
    /// as [`CellText::padded_end`].
    fn indentation(&self) -> usize {
        self.text
            .bytes()
            .zip(&self.owners)
            .position(|(byte, owner)| byte != b' ' || owner.hyperlinked)
            .unwrap_or(self.text.len())
    }

    /// Whether a program's hyperlink owns any cell of bytes `start..end`, which no printed path may include.
    fn hyperlinked(&self, start: usize, end: usize) -> bool {
        self.owners
            .get(start..end)
            .is_some_and(|owners| owners.iter().any(|owner| owner.hyperlinked))
    }

    /// Append `other[from..]`, owners included.
    fn extend_from(&mut self, other: &CellText, from: usize) {
        let text = &other.text[from..];
        self.text.push_str(text);
        self.owners.extend_from_slice(&other.owners[from..]);
        self.units += text.encode_utf16().count();
    }

    /// The path at bytes `start..end` as a link: one range per row it reaches, covering exactly its own cells, so a
    /// cut path's padding and indentation are not part of it. Evidence is two rows either side, which a cut reads to
    /// rule out a chain; a missing row counts too, since history may still arrive there.
    ///
    /// This builds the link whoever owns the cells; callers check [`CellText::hyperlinked`] first, because a cut
    /// must still count as a possible cut when it is refused for ownership.
    fn link(&self, start: usize, end: usize) -> Option<TerminalLink> {
        let mut ranges: Vec<Selection> = Vec::new();
        for owner in self.owners.get(start..end)? {
            match ranges.last_mut() {
                Some(range) if range.end.line == owner.line => {
                    range.end.col = range.end.col.max(owner.end);
                }
                _ => ranges.push(Selection::new(
                    Position {
                        line: owner.line,
                        col: owner.col,
                    },
                    Position {
                        line: owner.line,
                        col: owner.end,
                    },
                    SelectionMode::Linear,
                )),
            }
        }
        let (first, last) = (ranges.first()?.start.line, ranges.last()?.end.line);
        Some(TerminalLink {
            kind: LinkKind::Path,
            uri: self.text.get(start..end)?.to_owned(),
            ranges,
            evidence: (first.saturating_sub(2)..=last.saturating_add(2)).collect(),
            label: String::new(),
            osc: None,
            unseen: false,
        })
    }
}

/// A link's first and last cell boundary, `None` without ranges.
fn span(link: &TerminalLink) -> Option<(Position, Position)> {
    Some((link.ranges.first()?.start, link.ranges.last()?.end))
}

impl TerminalLink {
    /// The file this link names on the session's host: a printed path, as printed. `None` for every other link,
    /// including a program's `file://` hyperlink, which is inert like every hyperlink that is not a web address: its
    /// target is whatever the program sent, under a label the program chose, so it never names a file to download.
    pub fn file_path(&self) -> Option<String> {
        match &self.kind {
            LinkKind::Path => Some(self.uri.clone()),
            LinkKind::Osc { .. } | LinkKind::Text => None,
        }
    }

    /// Whether both links start and end at the same cell boundaries: the old client's `sameRange`, which a file
    /// hover's identity and its redraw check use. Looser than `==`, which also compares the rows between and the
    /// evidence. A link without ranges is never the same as anything, so identity fails closed.
    pub fn same_range(&self, other: &TerminalLink) -> bool {
        span(self).zip(span(other)).is_some_and(|(a, b)| a == b)
    }
}

impl GridModel {
    /// The printed paths touching `line`, each a [`LinkKind::Path`] link: those of its soft-wrapped logical line, and
    /// a program-cut path joining it with the row above or below. A cut replaces the two fragments it joins.
    ///
    /// No path includes a cell a program's hyperlink owns, of any scheme and concealed or not (see the module docs).
    /// Printed web addresses are not looked at here; they own their cells first in [`GridModel::path_link_at`].
    /// [`GridModel::row_links`] and [`GridModel::link_at`] never return paths.
    pub fn path_links(&self, line: u64) -> Vec<TerminalLink> {
        let cuts = [
            line.checked_sub(2),
            line.checked_sub(1),
            Some(line),
            line.checked_add(1),
        ]
        .map(|head| head.and_then(|head| self.cut_path_link(head)));
        // Rows that could each be cut are a chain, which stays under the ordinary rules: the exception must never
        // grow into a reconstruction of three rows. A cut over a hyperlink's cells still counts here; it is dropped
        // only after, and before it is weighed against the fragments, so it never displaces a valid one either.
        let joined: Vec<TerminalLink> = [1, 2]
            .into_iter()
            .filter(|&at| cuts[at - 1].is_none() && cuts[at + 1].is_none())
            .filter_map(|at| cuts[at].clone())
            .filter_map(|(cut, hyperlinked)| (!hyperlinked).then_some(cut))
            .collect();
        let overlaps = |link: &TerminalLink| {
            joined.iter().any(|cut| {
                span(link)
                    .zip(span(cut))
                    .is_some_and(|((start, end), (cut_start, cut_end))| {
                        start < cut_end && cut_start < end
                    })
            })
        };
        let mut found: Vec<TerminalLink> = self
            .soft_path_links(line)
            .into_iter()
            .filter(|link| !overlaps(link))
            .collect();
        found.extend(joined);
        found
    }

    /// The printed path covering `position`, unless a program hyperlink or a printed web address owns that cell:
    /// those come first, so a path never replaces a program's explicit target, even in concealed cells.
    pub fn path_link_at(&self, position: Position) -> Option<TerminalLink> {
        self.path_at(position, Self::path_links)
    }

    /// [`GridModel::path_link_at`] without joining a path over a program's line break: the path the row at `position`
    /// (with its soft wraps) prints on its own. For a joined path the host has no readable file at, which is then most
    /// likely two complete paths printed one per line (R-1TGWM). The model can't know that, so the caller decides when
    /// to ask this instead.
    pub fn row_path_link_at(&self, position: Position) -> Option<TerminalLink> {
        self.path_at(position, Self::soft_path_links)
    }

    /// The path covering `position` among those `links` finds on its line, for a cell no other kind of link owns.
    fn path_at(
        &self,
        position: Position,
        links: impl Fn(&Self, u64) -> Vec<TerminalLink>,
    ) -> Option<TerminalLink> {
        if self.has_osc_link_at(position) || self.link_at(position).is_some() {
            return None;
        }
        links(self, position.line)
            .into_iter()
            .find(|link| link.covers(position))
    }

    /// Whether shown line `number` soft-wraps onto the next; `false` for a line that is not shown.
    fn wraps(&self, number: u64) -> bool {
        self.selection_line(number)
            .is_some_and(|(_, row)| self.wraps_after(number, row))
    }

    /// Append `line`'s cells to `into`, a blank for each uncovered column and nothing for the emulator's unused
    /// wide-wrap pad, each marked with whether a program's hyperlink owns it; return its width, `None` when the line
    /// is not shown.
    fn read_cells(&self, line: u64, into: &mut CellText) -> Option<u16> {
        let (_, row) = self.selection_line(line)?;
        self.walk_cells(line, false, |col, width, text| {
            into.push(
                text,
                Owner {
                    line,
                    col,
                    end: col + width,
                    hyperlinked: row.owns_cell(col),
                },
            );
        })
    }

    /// Paths on `line`'s soft-wrapped logical line that touch `line`; none when that line spans more rows than
    /// [`MAX_WRAP_ROWS`] allows or holds more than [`MAX_TEXT_UNITS`] units.
    fn soft_path_links(&self, line: u64) -> Vec<TerminalLink> {
        let mut first = line;
        while first > 0 && self.wraps(first - 1) {
            if line - first > MAX_WRAP_ROWS {
                return Vec::new();
            }
            first -= 1;
        }
        let mut text = CellText::default();
        let mut at = first;
        while self.selection_line(at).is_some() && (at == first || self.wraps(at - 1)) {
            if at - first > MAX_WRAP_ROWS || text.units > MAX_TEXT_UNITS {
                return Vec::new();
            }
            self.read_cells(at, &mut text);
            at += 1;
        }
        if text.units > MAX_TEXT_UNITS {
            return Vec::new();
        }
        path_tokens(&text.text)
            .into_iter()
            .filter(|&(start, end)| !text.hyperlinked(start, end))
            .filter_map(|(start, end)| text.link(start, end))
            .filter(|link| {
                span(link).is_some_and(|(start, end)| start.line <= line && line <= end.line)
            })
            .collect()
    }

    /// A path a program cut with its own line break between `head` and the next row, joined: R-1TGWM's deliberate
    /// exception to conservative recognition, for a TUI that breaks a long path while leaving columns for its right
    /// margin.
    ///
    /// Neither row may be part of a soft wrap. The head row, ignoring trailing padding, must end in a token that is
    /// itself a path (so a plain word above a path cannot donate a head), and the next row must start, after
    /// indentation, with a continuation that does not begin with punctuation. The continuation must not have fit in
    /// the head row's remaining columns with [`TUI_MARGIN`] to spare, counted in columns, not characters. The joined
    /// token is judged by the ordinary rules over the whole joined line, so a scheme-bearing head still cannot donate
    /// a file-looking suffix.
    ///
    /// The fit rule alone cannot tell a cut from a TUI's own hard-wrapped output, where a full-width row ends in a
    /// token and a path, or a drawn rule, starts the next one. So the rows must also look like a cut, not like two
    /// things printed in turn. The head's path must reach the padding whole: a sentence that ends `render.py.`, a
    /// diagnostic location or a label like `video/mp4:` ends with something a path does not, so the row finished there.
    /// The tail must not open a new `~/` path, which is another path rather than the rest of this one, or a divider
    /// line ([`starts_with_divider`]). A tail starting with `/` stays joinable, because a program may break a path
    /// just before one of its slashes. The price is that a path cut right after a `.` (`demo.` above `mp4`), another
    /// sentence mark or a colon (`T10:` above `30/out.log`) is not joined either; each half is left to stand alone.
    ///
    /// The flag says whether a program's hyperlink owns any of the joined path's cells. Such a cut is never offered,
    /// but it is still returned: [`GridModel::path_links`] counts it as a possible cut when it looks for a chain, so
    /// that refusing it never lets the cut beside it join two rows of a three-row path.
    fn cut_path_link(&self, head: u64) -> Option<(TerminalLink, bool)> {
        let tail = head.checked_add(1)?;
        // The old client asked whether the row after the tail continues it, which a missing row never does.
        if self.has_screen_break_after(head)
            || head.checked_sub(1).is_some_and(|above| self.wraps(above))
            || self.wraps(head)
            || (self.wraps(tail) && self.selection_line(tail + 1).is_some())
        {
            return None;
        }
        let mut a = CellText::default();
        let head_cols = self.read_cells(head, &mut a)?;
        let mut b = CellText::default();
        self.read_cells(tail, &mut b)?;
        if a.units > MAX_TEXT_UNITS || b.units > MAX_TEXT_UNITS {
            return None;
        }
        // Padding and indentation stop at a hyperlink's cell: a space a hyperlink owns stays, and then separates.
        let end = a.padded_end();
        // A stripped diagnostic suffix, punctuation or an outer bracket completes the head's token.
        // Only a path reaching the padding itself can continue onto the next row.
        let (last_at, last_end) = path_tokens(&a.text[..end]).pop()?;
        let indent = b.indentation();
        let rest = &b.text[indent..];
        if last_end != end
            || rest.is_empty()
            || rest.starts_with([',', ';', '!', '?', ':'])
            || rest.starts_with("~/")
            || starts_with_divider(rest)
        {
            return None;
        }
        let remaining = i32::from(head_cols) - i32::from(a.owners.get(end - 1)?.end);
        a.text.truncate(end);
        a.owners.truncate(end);
        a.units = a.text.encode_utf16().count();
        a.extend_from(&b, indent);
        if a.units > MAX_TEXT_UNITS {
            return None;
        }
        let (start, finish) = path_tokens(&a.text)
            .into_iter()
            .find(|&(start, finish)| start == last_at && finish > end)?;
        // Only the joined line can tell us whether a leading `[id]` belongs to the tail. Measure the entire
        // printed token, including diagnostic punctuation stripped from the link, just as the TUI had to fit it.
        let token_end = a.text[finish..]
            .find(|ch| ends_chunk(ch) || DELIMITERS.contains(&ch))
            .map_or(a.text.len(), |offset| finish + offset);
        let tail_columns =
            i32::from(a.owners.get(token_end - 1)?.end) - i32::from(a.owners.get(end)?.col);
        if remaining - TUI_MARGIN >= tail_columns {
            return None;
        }
        Some((a.link(start, finish)?, a.hyperlinked(start, finish)))
    }
}
