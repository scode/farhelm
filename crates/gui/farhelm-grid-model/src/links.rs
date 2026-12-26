//! Cell-owned terminal links, adapted from the old web client's grid-buffer.js (reference commit 24bc0580).
//! Search windows come from the MIT/xterm-derived client (LICENSE-PORTED).
//! Generated OSC 8 identities also account for cursor-positioned redraws (R-4F29C).
//! Opening and disclosure admission belong to the UI.

use crate::{
    GridModel, GridRow, GridRun, Link, Position, Selection, SelectionMode, colors, constant_regex,
    paths::{MAX_TEXT_UNITS, MAX_WRAP_ROWS},
};
use farhelm_proto::MAX_URL_BYTES;
use regex::Regex;
use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
    sync::{Arc, LazyLock},
};
use url::Url;

// JavaScript \s differs from Unicode White_Space (notably BOM and NEL). Keep
// the detector's boundaries tied to its actual ECMAScript source.
pub(super) const JS_SPACE: &str =
    r"\x09-\x0D\x20\u{A0}\u{1680}\u{2000}-\u{200A}\u{2028}\u{2029}\u{202F}\u{205F}\u{3000}\u{FEFF}";
/// The ideographic and full-width stops, commas and closing brackets that end a printed web address or path (R-N67K8).
///
/// Chinese and Japanese text puts no space after them, so without this the mark and the text after it become part of
/// the link. The address pattern and the path splitter both read this one list. It names only marks that close or
/// separate: opening brackets and the full-width `！`, `？`, `：` and `；` are not in it.
pub(super) const CJK_MARKS: &str = "。．｡、，､〉》」』】〕〗〙〛）］｝｠｣";
/// A printed address with whatever punctuation runs on after it; [`url_end`] says where the address in it ends.
///
/// `'`, `!`, `*`, `(` and `)` are legal in an address, but they also surround one in prose and Markdown. They match only
/// after the host, that is from the first `/`, `?` or `#` on: a host never contains one, so there they are always the
/// surrounding text's. A table border can sit flush against a URL (R-D3RVW), and so can a CJK mark.
static URLS: LazyLock<Regex> = LazyLock::new(|| {
    constant_regex(
        &r#"(?:https?|HTTPS?):[/]{2}[^%s"'!*(){}|\\^<>`/?#]*(?:[/?#][^%s"{}|\\^<>`]*)?"#.replace(
            "%s",
            &format!(r"{JS_SPACE}\u{{2500}}-\u{{259F}}{CJK_MARKS}"),
        ),
    )
});

/// Pairs of characters that practically never stand inside an address and close something around it: Markdown's `](`
/// between a link's text and its target, a quoted string at the end of a statement or before the next one in a list,
/// and emphasis before a semicolon. An address ends before the first of them.
const CLOSERS: [&str; 4] = ["](", "';", "','", "*;"];

/// Where the address at the start of `matched`, a [`URLS`] match, ends (R-D3RVW). `before` is the character printed
/// directly before it.
///
/// Everything here answers one question: which of the characters an address may contain belong to the text around it.
/// A quote or emphasis mark that opened directly before the address closes at the next one of its kind. A parenthesis
/// belongs to the address only as part of a pair inside it, as in `/wiki/Rust_(programming_language)`. Trailing
/// punctuation is the sentence's, but a paired `)` stays.
///
/// [`CLOSERS`] covers the marks that opened further back, as in `'See https://a.test/x';`, where nothing next to the
/// address says so. Without it the address would take the closing mark and everything after it up to the next space.
/// The second result says whether a closer settles the end even if the line continues beyond a cut.
fn url_end(before: Option<char>, matched: &str) -> (usize, bool) {
    let mut end = matched.len();
    if let Some(mark @ ('\'' | '*')) = before {
        end = matched.find(mark).unwrap_or(end);
    }
    for closer in CLOSERS {
        end = matched[..end].find(closer).unwrap_or(end);
    }
    // Where the outermost pair still open began, and how many are open.
    let (mut open_at, mut open) = (0, 0_usize);
    for (at, ch) in matched[..end].char_indices() {
        match ch {
            '(' => {
                if open == 0 {
                    open_at = at;
                }
                open += 1;
            }
            ')' if open == 0 => {
                end = at;
                break;
            }
            ')' => open -= 1,
            _ => {}
        }
    }
    // More text could balance an opening parenthesis or turn trailing punctuation into an
    // interior character. Neither is proof that the whole address survived an excerpt.
    let closed = end < matched.len();
    if open > 0 {
        end = open_at;
    }
    // A `)` left at the end closes a pair, so it is not among these. Trimming stops at the scheme's slashes at the
    // latest.
    let length = matched[..end]
        .trim_end_matches(['\'', ':', ',', '.', '!', '?', '~', '[', ']', '*'])
        .len();
    (length, closed)
}

/// The printed web addresses in `text`, as byte ranges in order. The search for the next one goes on from where an
/// address ended, not from where the pattern stopped, so two addresses in one unbroken run of text both count.
/// At a transcript cut, the space before the marker came from the viewer, so a match reaching that space
/// needs a closer of its own. Grid lines and whole transcript lines pass no cut.
fn web_addresses(text: &str, cut: Option<usize>) -> Vec<std::ops::Range<usize>> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(matched) = URLS.find_at(text, from) {
        let start = matched.start();
        let (length, closed) = url_end(text[..start].chars().next_back(), matched.as_str());
        let end = start + length;
        // Don't restart inside an unfinished address. The cut may have removed a closing
        // parenthesis, turning part of the path into an apparent link to another host.
        if !closed && cut.is_some_and(|at| matched.end() >= at) {
            break;
        }
        if host_prefixed(&text[start..end]) {
            found.push(start..end);
        }
        from = end;
    }
    found
}

/// The rows [`GridModel::url_window`] read around a row, both ends included, and whether the wrapped line goes on past
/// either end without the blank or line end the reading looks for.
struct UrlWindow {
    first: u64,
    last: u64,
    clipped_above: bool,
    clipped_below: bool,
}

/// OSC 8 owns its cells even when its URI scheme is inert; prose detection
/// must never replace a program's explicit target with its visible label.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkKind {
    /// A program's OSC 8 hyperlink, with `uri` its target as sent. Only a web address ([`web_target`]) is ever
    /// acted on; the terminal treats every other scheme, `file://` included, as inert, though the link still owns
    /// its cells here.
    Osc { id: String },
    /// A web address printed as text, with `uri` the matched text.
    Text,
    /// A file path a program printed (`crate::paths`), with `uri` the path as printed. It is never a URL: recognition
    /// refuses every scheme-bearing token, so [`web_target`] never accepts one, and only the session's host can say
    /// what file it names. [`GridModel::row_links`] and [`GridModel::link_at`] never return one;
    /// [`GridModel::path_links`] does.
    Path,
}

/// An immutable lookup result over absolute cell ranges. Evidence includes
/// neighboring rows whose edits can extend the target or change its label.
/// It grants no permission to open: callers revalidate before using a hover.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminalLink {
    pub kind: LinkKind,
    pub uri: String,
    pub ranges: Vec<Selection>,
    pub evidence: BTreeSet<u64>,
    /// Visible text derived from `osc` in grid order, with no separators. Empty over budget or for printed links.
    pub label: String,
    /// The boundaries the flat text loses, including where adjacent pieces must be judged separately.
    /// Clones of a hover and a pending press share the snapshot, so both compare against the same evidence.
    pub osc: Option<Arc<crate::OscLabel>>,
    /// Unseen ink with this destination anywhere in the retained `osc` reading. False without a
    /// reading, including over budget, where it says nothing about the omitted rows.
    pub unseen: bool,
}

impl TerminalLink {
    /// Half-open coverage includes the second column of a linked two-column glyph.
    pub fn covers(&self, position: Position) -> bool {
        self.ranges
            .iter()
            .any(|range| range.start <= position && position < range.end)
    }
}

/// Only a parsed HTTP(S) target may reach the native browser opener. Plain
/// links additionally reject raw gaps/controls before parsing can erase them.
/// The returned serialization has a normalized scheme/host; file, data and
/// platform-specific URL handlers can never be dispatched through this API.
pub fn web_target(uri: &str, plain: bool) -> Option<Url> {
    if plain
        && (!uri
            .get(..7)
            .is_some_and(|s| s.eq_ignore_ascii_case("http://"))
            && !uri
                .get(..8)
                .is_some_and(|s| s.eq_ignore_ascii_case("https://"))
            || uri
                .chars()
                .any(|ch| is_js_space(ch) || ch <= '\u{1f}' || ch == '\u{7f}'))
    {
        return None;
    }
    let parsed = Url::parse(uri).ok()?;
    (matches!(parsed.scheme(), "http" | "https")
        && parsed.host_str().is_some_and(|host| !host.is_empty()))
    .then_some(parsed)
}

/// The port a browser would connect to when `target` (what [`web_target`] returned) names the loopback of whatever
/// machine opens it (R-RN9SB); `None` for any other host. In a remote session such a link means the session's host, so
/// opening it on this Mac reaches the wrong machine (R-47Y29).
///
/// The host, as the URL parser normalizes it (so `127.1` and `0x7f000001` are `127.0.0.1`, and a trailing dot is
/// dropped), must be `localhost` or a name under it, an address in `127.0.0.0/8`, `::1`, or the unspecified `0.0.0.0`
/// or `::` that a server bound to all addresses prints. LAN addresses, other single-label names and IPv4-mapped IPv6
/// addresses do not count. The port is the explicit one, else the scheme's default (80, 443). An explicit port 0 comes
/// back as `Some(0)`: nothing can listen there, but the host is loopback all the same.
///
/// This asks only where the link points, never whether a tunnel can carry it. That is [`tunnel_port`], which is
/// stricter: a link it refuses can still be loopback here, and must not be treated as an ordinary address.
pub fn loopback_port(target: &Url) -> Option<u16> {
    let loopback = match target.host()? {
        url::Host::Domain(name) => {
            let name = name.trim_end_matches('.');
            name == "localhost" || name.ends_with(".localhost")
        }
        url::Host::Ipv4(address) => address.is_loopback() || address.is_unspecified(),
        url::Host::Ipv6(address) => address.is_loopback() || address.is_unspecified(),
    };
    loopback.then(|| target.port_or_known_default()).flatten()
}

/// The port of a loopback link ([`loopback_port`]) the Mac app can offer to open through a tunnel (R-EAST9, R-RN9SB);
/// `None` for any other link, including a loopback one the helm would refuse to tunnel.
///
/// The raw link must be a plain web address by [`web_target`]'s strict rule, whatever kind of link it is (the old app's
/// `tunnelTarget` held OSC 8 hyperlinks to it too), at most [`MAX_URL_BYTES`] long, and must not name port 0. The helm
/// refuses a longer link, so offering a tunnel for one would promise what the helm won't do.
///
/// This only decides the offer. The helm classifies the link again when asked to open the tunnel and is the authority.
/// `None` does not make a link safe to open on this Mac: ask [`loopback_port`] about its parsed target for that.
pub fn tunnel_port(uri: &str) -> Option<u16> {
    if uri.len() > MAX_URL_BYTES {
        return None;
    }
    loopback_port(&web_target(uri, true)?).filter(|port| *port != 0)
}

/// The printed web addresses in one line of plain text, as byte ranges in order: the same pattern and host-spelling
/// check a terminal row's printed URLs pass ([`GridModel::row_links`]), applied to text that has no cells. A directly
/// integrated agent's transcript is such text (`crate::paths::text_links` orders these before paths).
///
/// Only recognition: a range here is a candidate, and [`web_target`] with `plain` set still decides whether a click
/// may open it. There are no hyperlinks, hidden runs or soft wraps in plain text, so none of the grid's ownership or
/// continuation rules apply.
pub(crate) fn text_web_ranges(text: &str, cut: Option<usize>) -> Vec<std::ops::Range<usize>> {
    web_addresses(text, cut)
}

/// ECMAScript whitespace for the pinned policy, without locale or process state.
pub(super) fn is_js_space(ch: char) -> bool {
    matches!(ch, '\u{9}'..='\u{d}' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}

/// The addon's second boundary rejects host spellings the URL parser rewrites
/// (for example Unicode hosts and noncanonical numeric addresses in plain text).
fn host_prefixed(text: &str) -> bool {
    let Ok(url) = Url::parse(text) else {
        return false;
    };
    let auth = if !url.username().is_empty() {
        format!(
            "{}{}@",
            url.username(),
            match url.password() {
                Some(password) if !password.is_empty() => format!(":{password}"),
                _ => String::new(),
            }
        )
    } else {
        String::new()
    };
    let Some(host) = url.host_str() else {
        return false;
    };
    let port = url
        .port()
        .map(|port| format!(":{port}"))
        .unwrap_or_default();
    text.to_lowercase()
        .starts_with(&format!("{}://{auth}{host}{port}", url.scheme()).to_lowercase())
}

/// A run's program hyperlink as the user can see it: none when the run is unseen ([`colors::unseen`]: concealed, or
/// drawn too close to its background to read). Leaving unseen runs out of visible identity is what keeps them out of
/// a hyperlink's label, hover and click area, underline and continuation across a row boundary, exactly as conceal
/// always did; hidden-by-color text is treated the same so a program cannot pad or extend a label with text the user
/// cannot read. Raw tags still hold their cells against printed-link fallback.
fn visible_link<'r>(model: &GridModel, run: &'r GridRun) -> Option<&'r Arc<Link>> {
    run.link
        .as_ref()
        .filter(|_| !colors::unseen(model.palette(), run, model.state()))
}

/// Resolve numeric emulator-generated ids through adjacent pieces and likely wraps of the
/// same URI. The per-question cache bounds repeated row lookbacks to linear work
/// and shares existing Arc<Link> values rather than cloning long target strings.
pub(super) struct Identities<'a> {
    model: &'a GridModel,
    rows: BTreeMap<u64, Vec<Option<Arc<Link>>>>,
}

impl<'a> Identities<'a> {
    pub(super) fn new(model: &'a GridModel) -> Self {
        Self {
            model,
            rows: BTreeMap::new(),
        }
    }

    /// Explicit ids never inherit an adjacent link merely because its URI agrees.
    fn joins(a: Option<&Arc<Link>>, b: Option<&Arc<Link>>) -> bool {
        let generated = |link: &Link| {
            link.id
                .strip_suffix("_alacritty")
                .is_some_and(|id| !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_digit()))
        };
        a.zip(b)
            .is_some_and(|(a, b)| generated(a) && generated(b) && a.uri == b.uri)
    }

    /// The run indices on either side of a restart (R-4F29C). A TUI can move the
    /// cursor to the next row itself, so the terminal's wrap flag can't decide this.
    fn previous_piece(&self, line: u64) -> Option<(usize, usize)> {
        let above = line.checked_sub(1)?;
        if self.model.has_screen_break_after(above) {
            return None;
        }
        let (cols, row) = self.model.selection_line(line)?;
        let (width, previous) = self.model.selection_line(above)?;
        let visible = |run| visible_link(self.model, run);
        if let Some(last) = self.model.edge_seam(line)
            && Self::joins(visible(&previous.runs[last]), visible(&row.runs[0]))
        {
            return Some((last, 0));
        }

        // Look at raw text before checking visibility. Skipping concealed ink
        // here would let a gap masquerade as the padding around a hanging indent.
        let end = previous.text_columns(width);
        let ink = |run: &GridRun| run.text.bytes().any(|b| b != b' ');
        let last = previous.runs.iter().rposition(|r| r.col < end && ink(r))?;
        let first = row.runs.iter().position(ink)?;
        let head = &previous.runs[last];
        let tail = &row.runs[first];
        // At column zero only an edge seam distinguishes this from a new line.
        // Reserve the margin allowance for a hanging indent (R-4F29C).
        if tail.col == 0
            || tail.col >= row.text_columns(cols)
            || head.text.ends_with(' ')
            || tail.text.starts_with(' ')
            || !Self::joins(visible(head), visible(tail))
        {
            return None;
        }

        // The ink search skips runs of spaces. A style change can put the
        // link's own separating space in such a run on either side of the break.
        if previous.runs.get(last + 1).is_some_and(|next| {
            next.col < end
                && next.col == head.col + head.width
                && Self::joins(visible(head), visible(next))
        }) || row.runs[..first].last().is_some_and(|before| {
            before.col + before.width == tail.col && Self::joins(visible(before), visible(tail))
        }) {
            return None;
        }

        // A redraw can split even one word into several runs. Count occupied
        // columns, including both cells of a wide glyph, up to the first space.
        let mut at = tail.col;
        for run in &row.runs[first..] {
            if run.col != at || !Self::joins(visible(tail), visible(run)) {
                break;
            }
            if let Some(space) = run.text.find(' ') {
                if run.is_plain_flow() {
                    at += space as u16;
                }
                break;
            }
            at += run.width;
        }
        let token = at.min(row.text_columns(cols)) - tail.col;
        let remaining = end.saturating_sub(head.col + head.width);
        // Programs can wrap before the terminal edge. An exact fit inside the
        // margin still leaves us without evidence of a wrap.
        const RIGHT_MARGIN: u16 = 4;
        (token > remaining.saturating_sub(RIGHT_MARGIN)).then_some((last, first))
    }

    /// One resolved key per run, absent for unseen, padding and unlinked runs.
    /// Cached keys share links without retaining references to the rows.
    /// Include one more row than a complete label can occupy, counting the row
    /// itself. Otherwise the last row of a long chain could see a complete suffix.
    pub(super) fn row(&mut self, line: u64) -> &[Option<Arc<Link>>] {
        let mut pending = Vec::new();
        let mut at = line;
        for _ in 0..=128 {
            if self.rows.contains_key(&at) || self.model.selection_line(at).is_none() {
                break;
            }
            let seam = self.previous_piece(at);
            pending.push((at, seam));
            if seam.is_none() {
                break;
            }
            let Some(previous) = at.checked_sub(1) else {
                break;
            };
            at = previous;
        }
        for (at, seam) in pending.into_iter().rev() {
            // Only lines whose row exists were pushed above, so this never skips in practice.
            let Some((cols, row)) = self.model.selection_line(at) else {
                continue;
            };
            let above = at
                .checked_sub(1)
                .and_then(|previous| self.rows.get(&previous))
                .and_then(|keys| {
                    let (last, first) = seam?;
                    Some((first, keys.get(last)?))
                });
            let text_end = row.text_columns(cols);
            let mut keys: Vec<Option<Arc<Link>>> = Vec::with_capacity(row.runs.len());
            for (index, run) in row.runs.iter().enumerate() {
                let Some(link) = visible_link(self.model, run).filter(|_| run.col < text_end)
                else {
                    keys.push(None);
                    continue;
                };
                let before = index.checked_sub(1).and_then(|i| row.runs.get(i));
                let key = if before.is_some_and(|before| {
                    before.col + before.width == run.col
                        && Self::joins(visible_link(self.model, before), Some(link))
                }) {
                    keys[index - 1].clone()
                } else if let Some((_, above)) = above.filter(|(first, _)| index == *first) {
                    above.clone()
                } else {
                    Some(link.clone())
                };
                keys.push(key);
            }
            self.rows.insert(at, keys);
        }
        self.rows.get(&line).map(Vec::as_slice).unwrap_or_default()
    }
}

impl GridRow {
    /// Any program link owning cells in this text interval. Concealed and inert links also own their cells,
    /// so neither a printed URL nor a pathname can take over.
    fn has_osc_link(&self, from: u16, to: u16) -> bool {
        self.runs
            .iter()
            .any(|run| run.link.is_some() && run.col < to && run.col + run.width > from)
    }

    /// [`GridRow::has_osc_link`] for the one cell at `col`, found by binary search over the protocol's sorted,
    /// nonoverlapping runs: printed-path recognition asks it for every cell it reads, and a linear scan per cell
    /// would make a long wrapped line quadratic.
    pub(crate) fn owns_cell(&self, col: u16) -> bool {
        let index = self.runs.partition_point(|run| run.col + run.width <= col);
        self.runs
            .get(index)
            .is_some_and(|run| run.link.is_some() && run.col <= col)
    }
}

impl GridModel {
    /// Where the previous row's text meets `line` edge to edge, whatever the wrap flag says: `Some` with the index of
    /// the previous row's last text run when that run reaches the previous row's last text column (a wide-wrap pad
    /// column is not text) and this row's first run starts at column 0. `None` for every other boundary.
    ///
    /// Identity and label reading both use this geometry. An indented continuation
    /// can share identity too, but keeps a hard seam for the warning (R-XZPGE).
    pub(crate) fn edge_seam(&self, line: u64) -> Option<usize> {
        let (_, row) = self.selection_line(line)?;
        row.runs.first().filter(|run| run.col == 0)?;
        let previous = line.checked_sub(1)?;
        let (cols, row) = self.selection_line(previous)?;
        let text_end = row.text_columns(cols);
        let index = row
            .runs
            .partition_point(|run| run.col < text_end)
            .checked_sub(1)?;
        let last = &row.runs[index];
        (last.col + last.width >= text_end).then_some(index)
    }

    /// Whether `run` is evidence that part of a program hyperlink's text is out of sight: it is unseen and has
    /// something to draw. A concealed or background-colored space hides nothing, so it is not evidence.
    pub(crate) fn hides_ink(&self, run: &GridRun) -> bool {
        colors::unseen(self.palette(), run, self.state()) && colors::draws_something(&run.text)
    }

    /// Resolves every OSC 8 identity on the row, including its neighbors within the label budget,
    /// even for a single hit test. This keeps hit testing and enumeration in the same precedence order.
    /// Each OSC 8 occurrence appears once, ordered by its first visible stretch on this row, before
    /// printed URLs. A single result can cover disjoint stretches and extend beyond the queried row.
    /// When over budget, each visible stretch gets its own fallback result (R-53NPC).
    /// Text detection reads the neighboring rows an address can reach and preserves UTF-16 ownership across soft wraps.
    /// It offers an address whole or not at all: one past a length limit, or one that may go on in rows past it, is no
    /// link (R-1A6GH).
    /// Unseen cells break a printed URL: concealed text, and text drawn too close to its background to read
    /// ([`crate::colors::unseen`]). A plain click opens the address without showing it first, so it may only open what
    /// the user can actually see. The URL simply ends before such a cell, as it would before a real space; its
    /// visible part still links. A program hyperlink leaves the same unseen runs out of its label, ranges and
    /// continuation ([`visible_link`]), and flags unseen runs on its rows with its target ([`TerminalLink::unseen`]).
    pub fn row_links(&self, line: u64) -> Vec<TerminalLink> {
        if self.selection_line(line).is_none() {
            return Vec::new();
        }
        let mut identities = Identities::new(self);
        let keys = identities.row(line).to_vec();
        let mut found: Vec<TerminalLink> = Vec::new();
        // One walk per identity, even when several of its pieces are on this row. Lone-row pieces still
        // yield separate links, so restore cell order if another identity sits between them.
        let mut seen = HashSet::new();
        for key in keys.iter().flatten() {
            if seen.insert((&key.id, &key.uri)) {
                self.resolve_osc(&mut identities, line, key, &mut found);
            }
        }
        found.sort_by_key(|link| {
            link.ranges
                .iter()
                .find(|range| range.start.line == line)
                .map(|range| range.start.col)
        });
        let Some(UrlWindow {
            first,
            last,
            clipped_above,
            clipped_below,
        }) = self.url_window(line)
        else {
            return found;
        };
        let cells = self.word_cells(first, last, true);
        let text =
            String::from_utf16_lossy(&cells.iter().map(|cell| cell.unit).collect::<Vec<_>>());
        // Where the last address ended, in bytes and in cells. Counting on from there, rather than from the start for
        // each address, keeps a window full of addresses cheap to read.
        let (mut byte, mut cell) = (0, 0);
        for matched in web_addresses(&text, None) {
            let start = cell + text[byte..matched.start].encode_utf16().count();
            let uri = &text[matched.clone()];
            let end = start + uri.encode_utf16().count();
            (byte, cell) = (matched.end, end);
            let matched_cells = &cells[start..end];
            if !matched_cells.iter().any(|cell| cell.position.line == line) {
                continue;
            }
            // A blank on the clipped side shows that the address does not go on there. Other characters that no
            // address can contain, such as `"`, would show it too, but only a blank counts (R-1A6GH).
            if clipped_above && !text[..matched.start].contains(' ')
                || clipped_below && !text[matched.end..].contains(' ')
            {
                continue;
            }
            // An address has at least its scheme, so it always has a first and last cell.
            let (Some(a), Some(b)) = (matched_cells.first(), matched_cells.last()) else {
                continue;
            };
            // From a row in its middle, an address over a limit can lie within it on either side.
            if matched_cells.len() > MAX_TEXT_UNITS
                || b.position.line - a.position.line > MAX_WRAP_ROWS
            {
                continue;
            }
            let mut ranges = Vec::new();
            for number in a.position.line..=b.position.line {
                let Some((cols, row)) = self.selection_line(number) else {
                    continue;
                };
                let from = if number == a.position.line {
                    a.position.col
                } else {
                    0
                };
                let to = if number == b.position.line {
                    b.position.col + b.width
                } else {
                    row.text_columns(cols)
                };
                if from >= to {
                    continue;
                }
                if row.has_osc_link(from, to) {
                    ranges.clear();
                    break;
                }
                ranges.push(Selection::new(
                    Position {
                        line: number,
                        col: from,
                    },
                    Position {
                        line: number,
                        col: to,
                    },
                    SelectionMode::Linear,
                ));
            }
            if !ranges.is_empty() {
                found.push(TerminalLink {
                    kind: LinkKind::Text,
                    uri: uri.into(),
                    ranges,
                    evidence: (first.saturating_sub(1)..=last.saturating_add(1)).collect(),
                    label: String::new(),
                    osc: None,
                    unseen: false,
                });
            }
        }
        found
    }

    /// Absolute ranges never make an off-buffer or alternate-hidden row active.
    pub fn link_at(&self, position: Position) -> Option<TerminalLink> {
        self.row_links(position.line)
            .into_iter()
            .find(|link| link.covers(position))
    }

    /// Raw OSC 8 ownership at a real cell, even when conceal keeps it out of `link_at`.
    /// Uses the same row lookup and wide-glyph padding boundary as `link_at`.
    pub(crate) fn has_osc_link_at(&self, position: Position) -> bool {
        self.selection_line(position.line)
            .is_some_and(|(cols, row)| {
                position.col < row.text_columns(cols)
                    && row.has_osc_link(position.col, position.col + 1)
            })
    }

    /// The soft-wrapped rows around `line` that an address on it can reach, ending on each side at a row with a real
    /// blank or at the end of the wrap.
    ///
    /// A side that goes on past [`MAX_WRAP_ROWS`] rows or [`MAX_TEXT_UNITS`] UTF-16 units is read no further and
    /// reported as clipped: an address that reaches the clipped end may be cut short, and would open the wrong page
    /// (R-1A6GH). Each side has its own count, so one row of an address can be clipped and another not;
    /// [`GridModel::row_links`] therefore measures the address as well. A row with no text counts as one unit, so
    /// padding-only rows cannot scan the whole history.
    ///
    /// `None` when `line` has no row; `row_links` checks that before asking.
    fn url_window(&self, line: u64) -> Option<UrlWindow> {
        let past = |rows: u64, units: usize| rows > MAX_WRAP_ROWS || units > MAX_TEXT_UNITS;
        let (cols, row) = self.selection_line(line)?;
        let own = row.text(0, row.text_columns(cols));
        let mut first = line;
        let mut clipped_above = false;
        if !own.starts_with(' ') {
            let mut units = 0;
            while let Some(above) = first.checked_sub(1) {
                let Some((cols, row)) = self
                    .selection_line(above)
                    .filter(|(_, row)| self.wraps_after(above, row))
                else {
                    break;
                };
                if past(line - first, units) {
                    clipped_above = true;
                    break;
                }
                let text = row.text(0, row.text_columns(cols));
                first = above;
                units += text.encode_utf16().count().max(1);
                if text.contains(' ') {
                    break;
                }
            }
        }
        let mut last = line;
        let mut clipped_below = false;
        let mut units = 0;
        while !own.ends_with(' ')
            && self
                .selection_line(last)
                .is_some_and(|(_, row)| self.wraps_after(last, row))
        {
            let Some(next) = last.checked_add(1) else {
                break;
            };
            let Some((cols, row)) = self.selection_line(next) else {
                break;
            };
            if past(last - line, units) {
                clipped_below = true;
                break;
            }
            let text = row.text(0, row.text_columns(cols));
            last = next;
            units += text.encode_utf16().count().max(1);
            if text.contains(' ') {
                break;
            }
        }
        Some(UrlWindow {
            first,
            last,
            clipped_above,
            clipped_below,
        })
    }
}
