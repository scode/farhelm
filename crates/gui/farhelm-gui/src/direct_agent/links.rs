//! The transcript's clickable web addresses and file paths (R-Z6HX9: "web links and file paths are clickable").
//!
//! Recognition is the terminal's own
//! ([`farhelm_grid_model::text_links`]: the printed-address and printed-path rules a terminal row is read by), and a
//! file path goes through the terminal's file links ([`FileLinks`]) with a [`LinkRange::Span`] in place of grid cells,
//! so its host check, disclosure, click, refusals, download and copy are the ones `CONTRACT/file-links.md` describes
//! for a terminal. This module decides which Markdown labels can use a web address and maps the pointer to a link
//! and back through each row's [`TextProbe`].
//!
//! - **Only unescaped host text links.** [`crate::host_text::HostText::plain_stretches`] checks each uninterrupted host value. Even
//!   across a style change a link never contains or touches an escape (R-07RYQ), and an address hidden behind a
//!   `<U+…>` stays plain text.
//! - **An ordinary web address opens on click.** The printed address is the target, so it needs no destination
//!   display (R-2VP7A). The click opens it through the platform opener, as a terminal's intercepted link click does.
//!   The Terminal settings' link-click choice is about which of Farhelm and a terminal program gets a
//!   click (R-VSRPH, R-MMYJW), and there is no program here to give it to. A differing Markdown label needs a
//!   destination display before it can open a web address. Other labels and shortened paths only open the line
//!   (R-Z6HX9). No printed link may contain or touch a label or a shortened path.
//!   Opening or closing the line holds back a link moved under a stationary pointer, silently.
//! - **A loopback address in a remote session offers a tunnel, on a Mac, as in a terminal** (R-EAST9, R-Z6HX9,
//!   R-99F5K). The session's tunnels, which its terminals share ([`Tunnels`]), are read as a terminal reads them
//!   ([`tunnels::follow_loopback_hover`]), and the hover shows the terminal's destination display ([`DisclosureView`])
//!   with the terminal's tunnel hint ([`Tunnels::destination`]). It names the host and port, offers ⌘-click to open
//!   through a tunnel and says a plain click opens the address on this Mac. The terminal's tunnel gesture
//!   ([`tunnels::Destination::admit_route`], Cmd alone) goes through [`Tunnels::open`] with its first-tunnel warning.
//!   Both clicks require a successful tunnel read and, for a remote session, a hint that has reached the screen and is
//!   fully visible at the press. An address no tunnel can carry (too long, or on port 0) gets the same wait and display,
//!   whose hint says so, and its ⌘-click is refused (R-47Y29).
//!   A failed tunnel action shows in the terminal's notice ([`tunnels::notice_line`]), which the view stacks under
//!   this module's message line.
//! - **A file path is a terminal's file link.** Hovering one checks it on the session's host; only a downloadable
//!   file gets the underline and the pointing hand, and it or a file over the download limit gets the disclosure,
//!   drawn by the pointer through the same popover as a terminal's. A click is judged on that disclosure, which must
//!   have reached the screen before the press (R-M5XPE), and only a downloadable file's can vouch for one, so a click
//!   on a file over the limit does nothing. The status line
//!   and a refused click's explanation share one place over the top of the transcript, the newer of the two showing.
//! - **A refusal holds the link back, as a terminal's does** (R-8CCXS, R-KJ5VF). After a refused click no display
//!   opens for that link, web or file, until the pointer reaches another link or leaves, so a stationary second click
//!   is judged against no display and refused again rather than borrowing one that reopened under it. A display the
//!   window could only draw over its own pointer (a long destination in a short window, pushed back over the pointer
//!   by the layer manager's clamp) is held back the same way, so a click on the link explains how to make it readable
//!   instead of landing on the display. The hold remembers whether the display was too large, so a repeat click on a
//!   web address advises a larger window only when that would help (R-7RPY1). The explanation is raised above the
//!   approval cards while that hold lasts ([`RefusalLine`], R-FV5SS), since a card covering the display can cover the
//!   ordinary line too.
//! - **The hover follows the rows under a resting pointer.** Scrolling and following new output move rows without
//!   moving the pointer, so after every paint the link under the pointer is looked up again
//!   ([`TranscriptLinks::repainted`]); a display never stays over rows that scrolled past.
//! - **A click needs a primary press and release on the same link** within the terminal's jitter (R-Y6G4A), with
//!   no other press or release in between. A press on a link can start a text selection (R-NZ6AQ). A drag from a
//!   link selects text and opens nothing. A hidden transcript misses moves and releases, so a switch to a shell tab
//!   ends any press.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::rc::Rc;

use farhelm_grid_model::{LinkDisclosure, LinkKind, text_links, text_links_in_excerpt, web_target};
use farhelm_helm_client::Transfers;
use farhelm_input_mapping::Platform;
use gpui::{
    AnyElement, AnyView, App, AppContext as _, Bounds, Context, DispatchPhase, Entity, IntoElement,
    Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels,
    Point, SharedString, Styled, Subscription, WeakEntity, Window, div, px,
};

use super::geometry::RowIdentity;
use super::tally::{self, Stage};
use super::view::DirectAgentView;
use crate::actions::THIS_PLATFORM;
use crate::focus::Mark;
use crate::host_text::{HostSentence, TextProbe};
use crate::layers::{self, Anchor, LayerId, Popover};
use crate::terminal::attached::CLICK_JITTER;
use crate::terminal::disclosure::{
    self, DisclosureView, Drawn, Hidden, LineLook, RefusalLine, RefusalOwner,
};
use crate::terminal::files::{ClickAction, FileDisclosureView, FileLinks, LinkRange, StatusShown};
use crate::terminal::tunnels::{self, Tunnels};

/// The element id of a refused click's explanation, named as the other refusal lines' ids are (`rail_notices`'
/// `CLEAR_REFUSAL_ID`, say), and how the tests find it, raised or not.
pub(super) const REFUSAL_ID: &str = "direct-agent-link-refusal";

/// The transcript's refused-click explanation for [`RefusalLine`]: its ids, and when a raised copy may still go up
/// after the frame. An inert surface lowers the copy for good ([`TranscriptLinks::went_inert`]), so the check needs
/// no word from the view about the veil.
const TRANSCRIPT_REFUSAL: RefusalOwner<DirectAgentView> = RefusalOwner {
    line: REFUSAL_ID,
    anchor: "direct-agent-link-refusal-anchor",
    slot: |view| &mut view.links.refusal_line,
    still_raised: |view, expected, _| {
        let links = &view.links;
        links.raises() && links.refusal.as_ref() == Some(expected)
    },
    put_away: |view, window, cx| view.links.clear_refusal(window, cx),
};

/// What a click on one transcript link does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum LinkTarget {
    /// The exact text [`web_target`] accepted. The terminal and the helm count these UTF-8 bytes for the
    /// tunnel limit (R-NFHM0). Percent encoding can make a path longer, and resolving `..` can make it shorter.
    Web(String),
    /// The label is the claim to check, `raw` the bytes the tunnel limit applies to. The original cell and span
    /// distinguish even two identical links in a row whose earlier labels have since expanded.
    Labelled {
        label: String,
        raw: String,
        cell: usize,
        span: usize,
    },
    /// A disclosure control or shortened path. Only its line or drawer can act on the click.
    Label,
    /// A printed path, checked and acted on by the file links.
    File(LinkRange),
}

/// Identify destinations where the sentence is built. A partial match in a destination
/// must never become a live link, even if the layout of the surrounding prose changes.
pub(super) enum MarkdownPart<'a> {
    /// Keep the original index even when revealing an earlier address splits the prose into more host values.
    Prose(usize, &'a [super::transcript::Span]),
    Destination,
}

/// The same decisions govern the spelling of a line and what a click on that spelling does. Classify the labels
/// before inserting any destinations. Otherwise opening a line could split an ambiguous address and make it live.
#[derive(Default)]
pub(super) struct Markdown<'a> {
    pub(super) parts: Vec<MarkdownPart<'a>>,
    pub(super) web: BTreeMap<usize, LinkTarget>,
    pub(super) over_limit: bool,
}

/// Look at the compact, escaped line before any path shortening. A label can itself claim to be a different
/// address, but that claim must be visible in full and must belong to the label alone.
pub(super) fn web_labels(
    compact: &HostSentence,
    spans: &[super::transcript::Span],
    column: Option<usize>,
    limit: usize,
) -> BTreeMap<usize, LinkTarget> {
    let mut web = BTreeMap::new();
    let Some(prose) = compact.host_parts().next() else {
        return web;
    };
    let mut printed = Vec::new();
    let labels = prose.value.plain_stretches(|text| {
        printed = text_links(text);
        prose
            .styles
            .iter()
            .zip(spans)
            .filter(|((range, _), span)| {
                span.target.is_some() && (column.is_none() || !beside_pipe(text, range))
            })
            .map(|((range, _), _)| range.clone())
            .collect()
    });
    let mut labels = labels.into_iter().peekable();
    for (span, ((range, _), run)) in prose.styles.iter().zip(spans).enumerate() {
        let Some(raw) = &run.target else { continue };
        let Some((_, label)) = labels.next_if(|(found, _)| found == range) else {
            continue;
        };
        // A variation selector can survive escaping next to the preceding span's emoji, then become a
        // visible escape if a reveal splits the spans. Require this spelling in isolation too.
        if label != run.text
            || crate::host_text::HostText::from_host(label.as_str()).is_escaped()
            || !whole_web_target(raw)
        {
            continue;
        }
        // Judge the compact spelling even while open. A shortened path keeps its line toggle.
        let ambiguous = printed.iter().any(|(kind, hit)| {
            if hit.end <= range.start || range.end <= hit.start {
                return false;
            }
            hit.start < range.start
                || range.end < hit.end
                || (matches!(kind, LinkKind::Path)
                    && hit.len() > limit
                    && prose.value.path_omission(hit.clone(), limit).is_some())
        });
        if !ambiguous {
            web.insert(
                span,
                LinkTarget::Labelled {
                    label,
                    raw: raw.clone(),
                    cell: column.unwrap_or_default(),
                    span,
                },
            );
        }
    }
    // A link must not touch a fold control. Making one neighbour a control
    // propagates that constraint through the run. Adjacent web links alone
    // remain independent, including when they point at the same address.
    let mut start = 0;
    for run in spans.chunk_by(|a, b| a.target.is_some() && b.target.is_some()) {
        let end = start + run.len();
        if run.len() > 1 && (start..end).any(|i| !web.contains_key(&i)) {
            for i in start..end {
                web.remove(&i);
            }
        }
        start = end;
    }
    web
}

/// Parsing alone can normalize away characters that the printed recognizer would have rejected. Demand the
/// very same bytes from both checks. A balanced closing parenthesis stays, trailing prose punctuation doesn't.
fn whole_web_target(raw: &str) -> bool {
    !crate::host_text::HostText::from_host(raw).is_escaped()
        && matches!(text_links(raw).as_slice(), [(LinkKind::Text, range)] if *range == (0..raw.len()))
        && web_target(raw, true).is_some()
}

/// The table cell a sentence is.
#[derive(Clone, Copy)]
pub(super) struct InCell {
    /// Where its text starts in the row's, which tells the same path in two cells apart.
    pub(super) at: usize,
}

/// Which edges of a host value can be trusted as the ends of a link (R-NFHM0).
pub(super) enum Source {
    Ordinary,
    Attachment,
    Excerpt,
}

/// A cut can expose a path tail that looks absolute or a URL prefix that still parses.
/// Pass the original text boundaries to the grid recognizer so the spaces added by
/// the markers cannot turn fragments into links.
/// A literal marker here can at most suppress a link, never establish one.
fn excerpt_interior(text: &str) -> std::ops::Range<usize> {
    let count = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let start = text
        .strip_prefix('[')
        .and_then(|s| s.split_once(" bytes cut] … "))
        .filter(|(n, _)| count(n))
        .map_or(0, |(_, rest)| text.len() - rest.len());
    let end = text
        .strip_suffix(" bytes cut]")
        .and_then(|s| s.rsplit_once(" … ["))
        .filter(|(_, n)| count(n))
        .map_or(text.len(), |(rest, _)| rest.len());
    start..end
}

/// Match Markdown as one displayed line, including the app's separators in the length limit. A
/// match must belong to one host value. The other rows retain their independent host values (e.g.
/// the two sides of an answered request), so app words can't affect their recognition.
///
/// A table row calls this for one `cell` at a time, so a link never runs from one cell into the next.
pub(super) fn linked(
    mut sentence: HostSentence,
    row: usize,
    cell: Option<InCell>,
    markdown: Option<&Markdown<'_>>,
    limit: Option<usize>,
    source: Source,
) -> (HostSentence, Vec<LinkTarget>) {
    let base = cell.map_or(0, |cell| cell.at);
    let mut whole = markdown.map(|line| {
        let links = if line.over_limit {
            Vec::new()
        } else {
            text_links(&sentence.shown_text())
        };
        links.into_iter().peekable()
    });
    let mut hits = Vec::new();
    let mut label_paths = Vec::new();
    let mut literal_links = Vec::new();
    for (ordinal, part) in sentence.host_parts().enumerate() {
        let role = markdown.and_then(|line| line.parts.get(ordinal));
        let target = matches!(role, Some(MarkdownPart::Destination));
        let labels: Vec<_> = if let Some(MarkdownPart::Prose(first, spans)) = role {
            debug_assert_eq!(part.styles.len(), spans.len());
            part.styles
                .iter()
                .zip(spans.iter())
                .enumerate()
                .filter_map(|(i, ((range, _), span))| {
                    if span.literal_link && limit.is_some() {
                        literal_links.push((part.index, range.clone()));
                    }
                    span.target.as_ref().map(|_| (range.clone(), first + i))
                })
                .collect()
        } else {
            Vec::new()
        };
        let mut kinds = Vec::new();
        let stretches = part.value.plain_stretches(|text| {
            if let Some(whole) = &mut whole {
                while let Some((kind, range)) =
                    whole.next_if(|(_, range)| range.start < part.offset + text.len())
                {
                    if range.start < part.offset || range.end > part.offset + text.len() {
                        continue;
                    }
                    let range = range.start - part.offset..range.end - part.offset;
                    if target && !whole_target(text, &kind, &range) {
                        continue;
                    }
                    // Only a pipe in the same value is one the agent wrote into this address. A disclosed destination
                    // can stand next to one that is outside of it.
                    if cell.is_some() && beside_pipe(text, &range) {
                        continue;
                    }
                    kinds.push((kind, range));
                }
            } else {
                kinds = if matches!(source, Source::Excerpt) {
                    text_links_in_excerpt(text, excerpt_interior(text))
                } else {
                    text_links(text)
                };
                // No prose surrounds an attachment. Even a trailing ":12" belongs to
                // the name, so the exception in whole_target doesn't apply here.
                if matches!(source, Source::Attachment)
                    && !matches!(kinds.as_slice(), [(LinkKind::Path, r)] if *r == (0..text.len()))
                {
                    kinds.clear();
                }
            }
            kinds.iter().map(|(_, range)| range.clone()).collect()
        });
        // An escape may have removed matches, but can't change their order.
        let mut kinds = kinds.into_iter();
        for (range, text) in stretches {
            let kind = kinds
                .find(|(_, found)| *found == range)
                .map(|(kind, _)| kind);
            // A path inside a label can be drawn short, but the label still owns
            // the entire hit. Never make a second control or link inside it.
            // Two labels can touch each other, so the first one that touches the
            // path need not be the one that holds it.
            if labels
                .iter()
                .any(|(label, _)| label.start <= range.end && range.start <= label.end)
            {
                if limit.is_some()
                    && matches!(kind, Some(LinkKind::Path))
                    && labels.iter().any(|(label, i)| {
                        label.start <= range.start
                            && range.end <= label.end
                            && !markdown.is_some_and(|line| line.web.contains_key(i))
                    })
                {
                    label_paths.push((part.index, range));
                }
                continue;
            }
            let action = match kind {
                Some(LinkKind::Text) => web_target(&text, true).map(|_| LinkTarget::Web(text)),
                Some(LinkKind::Path) => Some(LinkTarget::File(LinkRange::Span {
                    row,
                    range: base + part.offset + range.start..base + part.offset + range.end,
                    path: text,
                })),
                Some(LinkKind::Osc { .. }) | None => None,
            };
            if let Some(action) = action {
                hits.push((part.index, range, action));
            }
        }
        hits.extend(labels.into_iter().map(|(range, i)| {
            let action = markdown
                .and_then(|line| line.web.get(&i))
                .cloned()
                .unwrap_or(LinkTarget::Label);
            (part.index, range, action)
        }));
    }
    hits.sort_by_key(|(part, range, _)| (*part, range.start));
    let mut found = Vec::with_capacity(hits.len());
    // A revealed address splits even a closed reply into several host values. Hit ranges are local to the
    // value, while file links use offsets into the whole copied row. Earlier cuts shift only the latter.
    // Recognize once, before shortening. Re-scanning could turn a visible tail
    // into a file link, or bring an over-limit line back under the limit.
    let mut shift = 0isize;
    let mut prior = 0isize;
    let mut previous = None;
    let mut label_paths = label_paths.into_iter().peekable();
    for (part, mut range, mut action) in hits {
        if let Some(limit) = limit {
            if previous != Some(part) {
                prior += shift;
                shift = 0;
                previous = Some(part);
            }
            let original_start = range.start;
            let original_end = range.end;
            range = original_start.saturating_add_signed(shift)
                ..original_end.saturating_add_signed(shift);
            if let LinkTarget::File(LinkRange::Span { range: shown, .. }) = &mut action {
                // Literal links keep their spelling, including while streaming.
                // Compare original offsets, then account for earlier cuts even
                // when the visible path itself stays whole.
                let next = literal_links
                    .partition_point(|(index, r)| (*index, r.end) <= (part, original_start));
                if literal_links
                    .get(next)
                    .is_none_or(|(index, r)| *index != part || r.start >= original_end)
                    && let Some(short) = sentence.shorten_path(part, range.clone(), limit)
                {
                    shift += short.end as isize - range.end as isize;
                    range = short;
                    action = LinkTarget::Label;
                } else {
                    *shown = shown.start.saturating_add_signed(prior + shift)
                        ..shown.end.saturating_add_signed(prior + shift);
                }
            } else if action == LinkTarget::Label {
                while let Some((_, path)) =
                    label_paths.next_if(|(index, path)| *index == part && path.end <= original_end)
                {
                    let path = path.start.saturating_add_signed(shift)
                        ..path.end.saturating_add_signed(shift);
                    if let Some(short) = sentence.shorten_path(part, path.clone(), limit) {
                        shift += short.end as isize - path.end as isize;
                    }
                }
                range.end = original_end.saturating_add_signed(shift);
            }
        }
        sentence = sentence.link(part, range);
        found.push(action);
    }
    (sentence, found)
}

/// Whether the word a link was found in also holds a pipe. In a table cell the agent wrote every pipe with a backslash,
/// so such a word isn't spelled as it was printed, and what is left of it on one side of the pipe is only a piece.
fn beside_pipe(text: &str, link: &std::ops::Range<usize>) -> bool {
    let word = |c: char| !c.is_whitespace();
    let before = text[..link.start].chars().rev().take_while(|c| word(*c));
    let after = text[link.start..].chars().take_while(|c| word(*c));
    before.chain(after).any(|c| c == '|') || text[link.clone()].contains('|')
}

/// A disclosed destination can't donate a smaller actionable token. The only exception
/// is a printed path's decimal line number. Even a second (column) number stays plain.
fn whole_target(text: &str, kind: &LinkKind, range: &std::ops::Range<usize>) -> bool {
    range.start == 0
        && (range.end == text.len()
            || (matches!(kind, LinkKind::Path)
                && text[range.end..].strip_prefix(':').is_some_and(|line| {
                    !line.is_empty() && line.bytes().all(|b| b.is_ascii_digit())
                })))
}

/// One transcript row's links as last drawn: where its text reports the pointer, and what each link does. A row without
/// a link has none of this.
pub(super) struct RowLinks {
    /// Each of the row's texts that has links and how many of them. Only a table row has more than one text.
    pub(super) texts: Vec<(TextProbe, usize)>,
    pub(super) targets: Vec<LinkTarget>,
    /// A link does nothing while part of it is cut off, not even close the line it is in. Only a label still closes its
    /// open line, as any plain text there does. That's for a table, which can be panned until a harmless piece of an
    /// address is all there is to see.
    pub(super) whole: bool,
}

impl RowLinks {
    /// A hit is numbered across the row, but each cell measures its links from zero.
    fn probe(&self, mut link: usize) -> Option<(&TextProbe, usize)> {
        for (probe, count) in &self.texts {
            if link < *count {
                return Some((probe, link));
            }
            link -= count;
        }
        None
    }

    /// The whole painted footprint of a hit, including every continuation of a wrapped label.
    fn boxes(&self, link: usize) -> Option<Vec<Bounds<Pixels>>> {
        let (probe, local) = self.probe(link)?;
        probe.link_boxes(local)
    }

    /// The link under `position` by its number in the row, and whether it can act.
    fn at(&self, position: Point<Pixels>) -> Option<(usize, bool)> {
        let mut first = 0;
        self.texts.iter().find_map(|(probe, count)| {
            let found = probe
                .link_at(position)
                .map(|link| (first + link, !self.whole || probe.shows_whole_link(link)));
            first += count;
            found
        })
    }
}

/// The link the pointer rests on.
#[derive(Clone, Debug, PartialEq)]
struct Hover {
    row: usize,
    /// The link's number within its row, in [`linked`] order.
    link: usize,
    target: LinkTarget,
    /// Where the pointer was when it reached the link, or when a drag that selected text ended on it. The display
    /// stays anchored by this.
    at: Point<Pixels>,
}

impl Hover {
    /// Whether `other` is the same link, wherever on it the pointer is.
    fn same_link(&self, other: &Hover) -> bool {
        self.row == other.row && self.link == other.link && self.target == other.target
    }
}

/// Only a reveal needs the view to change the row. A handled click has already acted or explained its refusal.
#[allow(
    clippy::large_enum_variant,
    reason = "one value per click, consumed by the caller at once; boxing would only add an allocation"
)]
pub(super) enum Release {
    Reveal {
        row: RowIdentity,
        target: LinkTarget,
    },
    Handled,
    Cancelled,
}

/// The evidence a Markdown label needs in addition to the checks a printed address gets.
struct LabelPress {
    row: RowIdentity,
    boxes: Vec<Bounds<Pixels>>,
    route: tunnels::Route,
    /// A click before presentation or with too little room. Never upgrade it into an open on mouse up.
    reveal: bool,
}

/// A primary press on a link, followed to its release (`attached`'s `LinkPress`).
struct Press {
    row: usize,
    link: usize,
    target: LinkTarget,
    at: Point<Pixels>,
    /// The web link's destination at mouse down. A later answer cannot authorize an earlier press.
    destination: tunnels::Destination,
    label: Option<LabelPress>,
    /// The disposition of the disclosure at mouse down, before the layer manager closes it.
    visibility: Result<(), Hidden>,
    /// The file disclosure the press was about ([`disclosure::file_press_counts`]), or the label's presented
    /// disclosure. A later display cannot borrow either press.
    disclosure: Option<u64>,
    /// Why this link, a downloadable file's, was held back at the press ([`TranscriptLinks::held_back_file`]): it can
    /// explain a refusal but cannot transfer.
    file_held_back: Option<Hidden>,
}

/// The link a hold is on ([`TranscriptLinks::refused`]): its row, its number within the row, and what it points at.
type Held = (usize, usize, LinkTarget);

/// The destination display beside the pointer (`attached`'s `Disclosure`): a file path's whose check found a
/// downloadable file or one over the download limit, a remote loopback address's carrying its host-and-port line,
/// or a Markdown web label's on any platform.
///
/// A display belongs to one occurrence of its link, by row and number in the row as a [`Hover`] is (R-NFHM0), not to
/// its target alone. For a printed address, two copies of one address in a reply are the same
/// target, and a display keyed by target would carry over from one copy to the other when the pointer moves straight
/// between them: anchored by the first copy, or, if the first copy's display was put away with Escape, not shown at
/// all, so a click on the second copy would be refused for want of a display. A terminal avoids this by keying its
/// display by cells.
struct Disclosure {
    window: gpui::AnyWindowHandle,
    /// A withdrawn occurrence cannot lend its panel to a later row, even if the row index and text match.
    retired: bool,
    /// The link's row and its number within the row, in [`linked`] order: which copy of the target this display is for.
    occurrence: (usize, usize),
    link: LinkTarget,
    /// Only a remote loopback link gets the extra host-and-port line.
    hint: Option<HostSentence>,
    at: Point<Pixels>,
    /// Which display this is, counting every one the transcript opened: its anchor's key.
    generation: u64,
    layer: Option<LayerId>,
    drawn: Drawn,
    /// A press came since it opened: it closed the display, which comes back after the press.
    pressed: bool,
    /// It was closed with no press (Escape): it stays closed while the pointer rests on the same occurrence of the
    /// link. Another copy of the same address is another display, which starts undismissed.
    dismissed: bool,
}

impl Disclosure {
    /// Whether this display is for link `link` of row `row`, pointing at `target`: the occurrence a hover or a press
    /// is on, not merely the same address printed elsewhere.
    fn shows(&self, row: usize, link: usize, target: &LinkTarget) -> bool {
        !self.retired && self.occurrence == (row, link) && self.link == *target
    }
}

/// A correction can leave part of a frame usable. A tab switch or a new
/// snapshot retires the entire frame, even if corrections arrive afterward.
enum TranscriptFrame {
    Hidden,
    Drawn,
    Edited,
}

/// The transcript's link state: the file links it checks through, each row's links as last drawn, and the hover,
/// press, display and refusal they drive.
pub(super) struct TranscriptLinks {
    files: Entity<FileLinks>,
    /// The links of the rows last drawn that have any, by transcript row, with what tells the row from another at its
    /// index later. A row that is left out has none here, so nothing goes on being hovered, pressed or held on it.
    /// Replaced on every draw and emptied when a shell tab hides the transcript.
    rows: BTreeMap<usize, (RowIdentity, RowLinks)>,
    frame: TranscriptFrame,
    hover: Option<Hover>,
    /// A fold can move a link under a stationary pointer. Capture that link on the next paint,
    /// separately from a refusal (which row rebuilds invalidate). A different link brought
    /// there later by scrolling or following new output gets its usual hover.
    folded_at: Option<(Point<Pixels>, Option<Hover>)>,
    press: Option<Press>,
    /// A label took the primary press or text moved under it. GPUI can still send the enclosing row a click
    /// after mouse up, but it mustn't toggle a fold ([`TranscriptLinks::disturbed`]).
    suppress_row_click: bool,
    /// A reveal can move the original label away from the next press in the series.
    /// Keep that press from erasing a refusal or activating whatever took its place.
    label_series: bool,
    /// Capture precedes layer dismissal. Only the row that also gets the bubble event can start this press.
    captured: Option<Press>,
    disclosure: Option<Disclosure>,
    disclosure_anchor: Option<Anchor>,
    disclosures: u64,
    /// A refused click's explanation, until the next press or a newer file status line ([`StatusShown`]).
    refusal: Option<SharedString>,
    /// The link held back, by row, number and target: a refused click's, or one whose display was drawn over its own
    /// pointer ([`TranscriptLinks::left`]). It gets no display, web or file, and no new check until the pointer
    /// reaches another link or leaves, a newer file status line ends the hold, or a draw no longer holds that link at
    /// its place ([`TranscriptLinks::drawn`]). The target is part of it so a different link drawn at the same place
    /// is never mistaken for the held one.
    refused: Option<Held>,
    /// The display of the link in `refused` was too large for the window when the hold began: a click found it past the
    /// window's edge, or it had no room beside the pointer ([`disclosure::too_tall_beside`]). No display is open during
    /// a hold, so this is what lets a click on that link still advise a larger window
    /// ([`TranscriptLinks::click_visibility`]). Set whenever `refused` is and read only with it, so nothing clears it.
    refused_too_large: bool,
    /// The held-back link is a path whose check had found a downloadable file, and this is what was wrong with its
    /// display when the hold began: it was drawn over its own pointer, or a click was refused for this
    /// reason. No display is open during the hold, so a click there is refused for the same reason again (R-NFHM0). The
    /// reason and not its words, since the next click may ask for something else. A file over the download limit is held
    /// back too, but its click stays silent, as nothing could act on it (R-8CCXS). Ends with the hold.
    held_back_file: Option<Hidden>,
    /// The explanation may be raised above the approval cards while the hold lasts (R-FV5SS). Set with a refusal,
    /// cleared by a press, a newer file status line, the surface going inert, and the raised copy's anchor leaving the
    /// frame.
    raise_refusal: bool,
    /// The explanation's line, and its raised copy ([`RefusalLine`]).
    refusal_line: RefusalLine,
    /// The session's tunnels, shared with the session's terminals, which say whether a loopback address is a remote
    /// host's port.
    tunnels: Entity<Tunnels>,
    /// The platform the loopback hover and the file links are decided for: this machine's, or a test's.
    platform: Platform,
    /// The transcript area's top left in window coordinates, recorded at paint, which the disclosure's anchor is placed
    /// against.
    origin: Rc<Cell<Option<Point<Pixels>>>>,
    /// Where the pointer last moved over the transcript, or rested when a paint looked again
    /// ([`TranscriptLinks::repainted`]), which tells a display drawn over the pointer from the pointer leaving
    /// ([`TranscriptLinks::left`]).
    pointer: Option<Point<Pixels>>,
    /// The transcript is hovered, by the last frame's hit test: the pointer is over it and nothing that blocks the
    /// pointer (a display, an approval card, the inert veil) is over that spot.
    over: bool,
    _files: Subscription,
    /// Puts a refused click's explanation away when the file status line shows something newer
    /// ([`TranscriptLinks::file_status_shown`]).
    _file_status: Subscription,
}

impl TranscriptLinks {
    /// Releasing the chat stops reading the host file for a copy (R-X7G70). Hiding the tab keeps the read alive.
    pub(super) fn owner_released(&self, cx: &mut App) {
        self.files.update(cx, |files, cx| files.owner_released(cx));
    }

    /// A reset can leave the chat alive until the next draw. Cancel the read now, under the generic notice.
    pub(super) fn retire_copy(&self, cx: &mut App) {
        self.files.update(cx, |files, _| files.retire_copy());
    }

    /// The view decides whether the status line was visible. Link targets can
    /// disappear before a redraw even while the chat stays on screen.
    pub(super) fn covered(&self, cx: &mut App) {
        self.files.update(cx, FileLinks::covered);
    }

    /// A parked transcript must not show a second report when the user returns.
    pub(super) fn leave_session(&self, cx: &mut App) {
        self.files.update(cx, FileLinks::leave_session);
    }

    /// The links of session `session`'s transcript, checking paths through `transfers` and reading whether its host is
    /// remote from `tunnels`, the session's.
    pub(super) fn new(
        session: String,
        transfers: Option<Transfers>,
        tunnels: Entity<Tunnels>,
        cx: &mut Context<DirectAgentView>,
    ) -> Self {
        let view = cx.weak_entity();
        // A correction or snapshot retires row listeners without hiding
        // the status line. Only leaving the chat or dimming it hides both.
        let on_screen = move |cx: &App| {
            view.upgrade().is_some_and(|view| {
                let view = view.read(cx);
                !view.is_hidden() && !view.is_inert()
            })
        };
        let files = cx.new(|_| FileLinks::new(session, transfers, on_screen));
        let watch = cx.observe(&files, |_, _, cx| cx.notify());
        let status = cx.subscribe(
            &files,
            |view: &mut DirectAgentView, _, _: &StatusShown, cx| view.links.file_status_shown(cx),
        );
        TranscriptLinks {
            files,
            rows: BTreeMap::new(),
            frame: TranscriptFrame::Hidden,
            hover: None,
            folded_at: None,
            press: None,
            suppress_row_click: false,
            label_series: false,
            captured: None,
            disclosure: None,
            disclosure_anchor: None,
            disclosures: 0,
            refusal: None,
            refused: None,
            refused_too_large: false,
            held_back_file: None,
            raise_refusal: false,
            refusal_line: RefusalLine::default(),
            tunnels,
            platform: THIS_PLATFORM,
            origin: Rc::default(),
            pointer: None,
            over: false,
            _files: watch,
            _file_status: status,
        }
    }

    /// Decide the loopback hover and the file links' opening modifier for `platform` instead of this machine's, so
    /// tests on any machine cover the Mac's hover (`AttachedTerminal::set_platform`'s counterpart).
    #[cfg(test)]
    pub(super) fn set_platform(&mut self, platform: Platform) {
        self.platform = platform;
    }

    /// The session's shared destination for a web link, or `Direct` for a path whose click uses the file check.
    /// A transcript has no program to own a click, so the terminal's link-click choice never withholds an offer
    /// here (R-VSRPH). Labels and printed links both require the strict printed-address spelling.
    pub(super) fn destination(&self, target: &LinkTarget, cx: &App) -> tunnels::Destination {
        match target {
            LinkTarget::Web(url) | LinkTarget::Labelled { raw: url, .. } => self
                .tunnels
                .read(cx)
                .destination(url, true, self.platform, cx),
            LinkTarget::File(_) | LinkTarget::Label => tunnels::Destination::Direct,
        }
    }

    // ---- Drawing --------------------------------------------------------------------------------------------------

    /// Take this draw's rows, and drop a hover, a hold or a press whose link the new rows no longer hold at its place.
    /// A row rebuilt with other text under a resting pointer must end the hold with the hover: otherwise the raised
    /// explanation would outlive its link, and a later, different link at that place would be held back with no word.
    /// Another row there with the same link is another link too.
    pub(super) fn drawn(
        &mut self,
        rows: BTreeMap<usize, (RowIdentity, RowLinks)>,
        cx: &mut Context<DirectAgentView>,
    ) {
        self.frame = TranscriptFrame::Drawn;
        let was = std::mem::replace(&mut self.rows, rows);
        self.retire_missing(
            |row, now| was.get(&row).is_some_and(|(before, _)| *before == now),
            cx,
        );
    }

    /// An edited frame still has row listeners. A plain press can start
    /// a drag there if the row cache vouches for the anchor.
    pub(super) fn has_frame(&self) -> bool {
        !matches!(self.frame, TranscriptFrame::Hidden)
    }

    /// A replacement can arrive before another draw. Keep the last painted probes
    /// only for rows whose source and text are unchanged. A later paint still checks
    /// whether a surviving label moved away from the press.
    pub(super) fn retain_rows(
        &mut self,
        keep: impl Fn(usize, RowIdentity) -> bool,
        cx: &mut Context<DirectAgentView>,
    ) {
        self.frame = TranscriptFrame::Edited;
        let before = self.rows.len();
        self.rows.retain(|&row, (identity, _)| keep(row, *identity));
        if self.rows.len() != before {
            self.retire_missing(|_, _| true, cx);
            // An answer can arrive before follow_hover runs on the next frame.
            // Drop the outgoing check now, even if the pointer already left.
            if self.files.read(cx).tracking() != self.hovered_file() {
                self.files
                    .update(cx, |files, cx| files.follow(None, self.platform, cx));
            }
            if self.disclosure.as_ref().is_some_and(|shown| shown.retired) {
                self.close_disclosure(cx);
            }
        }
    }

    /// Observe cancellation before another render can reconcile the hover.
    #[cfg(test)]
    pub(super) fn tracking_file(&self, cx: &App) -> bool {
        self.files.read(cx).tracking().is_some()
    }

    /// A row number can survive even when the reply that supplied it is gone.
    fn retire_missing(
        &mut self,
        same: impl Fn(usize, RowIdentity) -> bool,
        cx: &mut Context<DirectAgentView>,
    ) {
        let rows = &self.rows;
        let holds = |row: usize, link: usize, target: &LinkTarget| {
            let Some((now, links)) = rows.get(&row) else {
                return false;
            };
            same(row, *now) && links.targets.get(link) == Some(target)
        };
        let ended = |place: Option<(usize, usize, &LinkTarget)>| {
            place.is_some_and(|(row, link, target)| !holds(row, link, target))
        };
        let refused = self.refused.as_ref();
        let hover = self.hover.as_ref();
        let press = self.press.as_ref();
        let refused = ended(refused.map(|(row, link, target)| (*row, *link, target)));
        let hover = ended(hover.map(|hover| (hover.row, hover.link, &hover.target)));
        let press = ended(press.map(|press| (press.row, press.link, &press.target)));
        if let Some(shown) = &mut self.disclosure
            && !holds(shown.occurrence.0, shown.occurrence.1, &shown.link)
        {
            shown.retired = true;
        }
        self.captured = None;
        if refused {
            self.end_hold();
            cx.notify();
        }
        if hover {
            self.hover_to(None, cx);
        }
        if press {
            self.press = None;
        }
    }

    /// A shell tab can hide the transcript indefinitely. Withdraw the check here because there may
    /// be no next frame to notice the empty hover. A save or copy already started belongs to the user
    /// and outlives the hover, just as it does when the pointer moves away.
    pub(super) fn hidden(&mut self, cx: &mut Context<DirectAgentView>) {
        self.close_disclosure(cx);
        self.drawn(BTreeMap::new(), cx);
        self.frame = TranscriptFrame::Hidden;
        self.files
            .update(cx, |files, cx| files.follow(None, self.platform, cx));
    }

    /// A replacement can withdraw a Codex preview. The popover owns a
    /// second copy and would otherwise paint once after its anchor went.
    fn close_disclosure(&mut self, cx: &mut Context<DirectAgentView>) {
        if let Some(shown) = self.disclosure.take()
            && let Some(layer) = shown.layer
        {
            layers::close_later(shown.window, layer, cx);
        }
    }

    /// Whether the last frame can still start a gesture without checking its
    /// particular row. A hidden tab has no surviving probes either.
    pub(super) fn is_drawn(&self) -> bool {
        matches!(self.frame, TranscriptFrame::Drawn)
    }

    /// Web links underline immediately, even while a loopback address awaits the helm's answer. Paths underline
    /// only once their check finds a downloadable file.
    pub(super) fn underlined(&self, row: usize, cx: &App) -> Option<usize> {
        let hover = self.hover.as_ref().filter(|hover| hover.row == row)?;
        // Disclosure controls get the hand but no underline. An underline on
        // a path would claim that its host had already vouched for the file.
        (hover.target != LinkTarget::Label && self.acts(&hover.target, cx)).then_some(hover.link)
    }

    /// The hand also invites a click on a disclosure control.
    pub(super) fn points_at(&self, row: usize, cx: &App) -> bool {
        self.hover
            .as_ref()
            .is_some_and(|hover| hover.row == row && self.acts(&hover.target, cx))
    }

    /// Hover feedback identifies web links before click admission. A path needs a ready file at that very place.
    fn acts(&self, target: &LinkTarget, cx: &App) -> bool {
        match target {
            LinkTarget::Web(_) | LinkTarget::Labelled { .. } | LinkTarget::Label => true,
            LinkTarget::File(link) => self.file_ready(link, cx),
        }
    }

    /// The current hover's check found a downloadable file for `link`, and no refused click holds it back. This is
    /// what the underline, the pointing hand and a click need.
    fn file_ready(&self, link: &LinkRange, cx: &App) -> bool {
        let files = self.files.read(cx);
        self.refused.is_none() && files.tracking() == Some(link) && files.ready_for(link)
    }

    /// The current hover's check found a file to disclose for `link`: a downloadable one, or one over the download
    /// limit whose disclosure explains why the path does nothing. Only the display needs this; nothing acts on it.
    fn file_disclosed(&self, link: &LinkRange, cx: &App) -> bool {
        let files = self.files.read(cx);
        self.refused.is_none()
            && files.tracking() == Some(link)
            && files.disclosure_stat(link).is_some()
    }

    /// Ask the file links about the hovered path, after this frame, and the session's tunnels about a hovered loopback
    /// address ([`tunnels::follow_loopback_hover`]). Leaving a path drops its check.
    pub(super) fn follow_hover(&self, cx: &mut Context<DirectAgentView>) {
        let loopback = self
            .hover
            .as_ref()
            .is_some_and(|hover| match &hover.target {
                LinkTarget::Web(raw) | LinkTarget::Labelled { raw, .. } => {
                    tunnels::loopback_link(raw, true).is_some()
                }
                LinkTarget::File(_) | LinkTarget::Label => false,
            });
        tunnels::follow_loopback_hover(&self.tunnels, loopback, self.platform, cx);
        if self.files.read(cx).tracking() != self.hovered_file() {
            // A tab switch can happen between drawing the link and starting its check. Read the
            // current hover after the frame so a queued start cannot revive a withdrawn check.
            let view = cx.weak_entity();
            cx.defer(move |cx| {
                let Some(view) = view.upgrade() else { return };
                let links = &view.read(cx).links;
                let (files, platform) = (links.files.clone(), links.platform);
                let wanted = links.hovered_file().cloned();
                files.update(cx, |files, cx| files.follow(wanted, platform, cx));
            });
        }
    }

    /// A held-back link stays under the pointer but must not start another check.
    pub(super) fn hovered_file(&self) -> Option<&LinkRange> {
        self.hover
            .as_ref()
            .filter(|_| self.refused.is_none())
            .and_then(|hover| match &hover.target {
                LinkTarget::File(link) => Some(link),
                LinkTarget::Web(_) | LinkTarget::Labelled { .. } | LinkTarget::Label => None,
            })
    }

    /// Keep the destination display in step with the hover, as `attached`'s `place_disclosure` does, and return its
    /// anchor to draw in the transcript area. A disclosed path ([`TranscriptLinks::file_disclosed`]), Markdown
    /// web label or remote loopback address gets a display, opened after this frame once its anchor is drawn. Another
    /// link (another copy of the same address included, [`Disclosure`]), none, or a display a press closed, once the
    /// press ended, gets a fresh one or none. One closed with no press (Escape) stays closed while the pointer rests on
    /// the same occurrence, and a held-back link ([`TranscriptLinks::refused`]) gets none.
    ///
    /// While `selecting`, with a drag that is already selecting text under way, no display opens and one that opened
    /// under the held button closes. It would lie beside the pointer and take the drag's next move. The selection
    /// would then stop short, and only that part would be copied. The link the drag ends on gets its display once the
    /// button is up ([`TranscriptLinks::drag_ended`]).
    pub(super) fn place_disclosure(
        &mut self,
        pressing: bool,
        selecting: bool,
        window: &mut Window,
        cx: &mut Context<DirectAgentView>,
    ) -> Option<AnyElement> {
        let pressing = pressing || self.press.is_some();
        // A held-back web address gets no display either, as a held-back path gets none from `file_disclosed`:
        // reopening one under a pointer that has not moved would let a second click borrow it.
        let wanted = self
            .hover
            .as_ref()
            .filter(|_| self.refused.is_none())
            .and_then(|hover| match &hover.target {
                LinkTarget::File(link) if self.file_disclosed(link, cx) => Some((hover, None)),
                LinkTarget::File(_) | LinkTarget::Label => None,
                LinkTarget::Labelled { .. } => {
                    Some((hover, self.destination(&hover.target, cx).hint()))
                }
                LinkTarget::Web(_) => self
                    .destination(&hover.target, cx)
                    .hint()
                    .map(|hint| (hover, Some(hint))),
            });
        if let Some(shown) = &mut self.disclosure
            && !shown.pressed
            && !shown.dismissed
            && shown
                .layer
                .is_some_and(|layer| !layers::is_open(layer, window, cx))
        {
            shown.dismissed = true;
        }
        // The occurrence counts as well as the target: a display stays only while the pointer is on the copy it was
        // opened for, so moving straight to another copy of the same address, with no frame drawn off every link in
        // between, re-anchors it there and does not carry over an Escape dismissal (`Disclosure`).
        //
        // The hint counts too, as in a terminal: a display drawn before its hint's words changed (the tunnels read again,
        // or the host renamed in the pushed registry, which the hint reads as it is drawn: `tunnels::Tunnels::host`)
        // opens again with the new words rather than keeping the old ones (R-99F5K, R-SD8RV). If the user
        // dismissed a label's preview while locality was pending, the reply mustn't bring it back.
        let current = self.disclosure.as_ref().is_some_and(|shown| {
            wanted.as_ref().is_some_and(|(hover, hint)| {
                shown.shows(hover.row, hover.link, &hover.target)
                    && (*hint == shown.hint
                        || shown.dismissed && matches!(shown.link, LinkTarget::Labelled { .. }))
            }) && (shown.dismissed
                || match shown.layer {
                    // Its own press closed this one. It stays remembered as closed until the button is up.
                    Some(layer) if selecting => !layers::is_open(layer, window, cx),
                    Some(layer) => pressing || layers::is_open(layer, window, cx),
                    None => !selecting,
                })
        });
        if !current {
            let old = self.disclosure.take().and_then(|shown| shown.layer);
            if let Some((hover, hint)) = wanted.filter(|_| !selecting) {
                self.disclosures += 1;
                self.disclosure = Some(Disclosure {
                    window: window.window_handle(),
                    retired: false,
                    occurrence: (hover.row, hover.link),
                    link: hover.target.clone(),
                    hint,
                    at: hover.at,
                    generation: self.disclosures,
                    layer: None,
                    drawn: Drawn::default(),
                    pressed: false,
                    dismissed: false,
                });
            }
            let opening = self.disclosure.as_ref().map(|shown| shown.generation);
            let mark = Mark::take(cx);
            let view = cx.weak_entity();
            window.defer(cx, move |window, cx| {
                if let Some(old) = old {
                    layers::close(old, window, cx);
                }
                if let Some(generation) = opening {
                    let _ = view.update(cx, |view, cx| {
                        view.links.open_disclosure(generation, &mark, window, cx)
                    });
                }
            });
        }
        self.anchor_element(window, cx)
    }

    /// The zero-width element the current display is anchored to, by the pointer where it opened.
    fn anchor_element(&mut self, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
        let shown = self.disclosure.as_ref()?;
        let origin = self.origin.get()?;
        let anchor = Anchor::for_element(
            gpui::ElementId::Name(
                format!("direct-agent-link-disclosure-{}", shown.generation).into(),
            ),
            window,
            cx,
        );
        self.disclosure_anchor = Some(anchor.clone());
        Some(
            div()
                .absolute()
                .left(shown.at.x - origin.x + px(disclosure::OFFSET_X))
                .top(shown.at.y - origin.y - px(disclosure::ABOVE))
                .w(px(0.))
                .h(px(disclosure::ABOVE + disclosure::BELOW))
                .child(anchor.track())
                .into_any_element(),
        )
    }

    /// Open display `generation` if it is still the pending one; one that cannot open (a dialog or menu holds the
    /// keyboard, or its anchor is gone) is dropped so the next frame asks again, as a terminal's is.
    fn open_disclosure(
        &mut self,
        generation: u64,
        mark: &Mark,
        window: &mut Window,
        cx: &mut Context<DirectAgentView>,
    ) {
        let pending = self.disclosure.as_ref().is_some_and(|shown| {
            !shown.retired && shown.generation == generation && shown.layer.is_none()
        });
        if !pending {
            return;
        }
        match self.open_layer(mark, window, cx) {
            Some(layer) => {
                if let Some(shown) = &mut self.disclosure {
                    shown.layer = Some(layer);
                }
            }
            None => self.disclosure = None,
        }
    }

    /// The pending display's layer, opened now: the terminal's file disclosure view for a path, or its destination
    /// display for a web label or remote loopback address, on a popover that takes no focus. `None`
    /// while a dialog or menu holds the keyboard.
    fn open_layer(
        &self,
        mark: &Mark,
        window: &mut Window,
        cx: &mut Context<DirectAgentView>,
    ) -> Option<LayerId> {
        if layers::focus_layer_open(window, cx) {
            return None;
        }
        let shown = self.disclosure.as_ref()?;
        let anchor = self.disclosure_anchor.clone()?;
        let drawn = shown.drawn.clone();
        let content: AnyView = match &shown.link {
            LinkTarget::Label => return None,
            LinkTarget::File(link) => {
                let stat = self.files.read(cx).disclosure_stat(link)?.clone();
                let platform = self.platform;
                cx.new(|_| FileDisclosureView {
                    stat,
                    platform,
                    drawn,
                })
                .into()
            }
            LinkTarget::Web(url) => {
                let text = LinkDisclosure::printed(url)?;
                let hint = shown.hint.clone();
                cx.new(|_| DisclosureView::new(&text, hint, drawn)).into()
            }
            LinkTarget::Labelled { label, raw, .. } => {
                let text = LinkDisclosure::labelled(label, raw)?;
                let hint = shown.hint.clone();
                cx.new(|_| DisclosureView::new(&text, hint, drawn)).into()
            }
        };
        layers::open_popover(
            Popover::floating(content, cx.focus_handle(), anchor),
            mark,
            window,
            cx,
        )
    }

    /// A canvas recording the transcript area's top left, for the anchor ([`TranscriptLinks::anchor_element`]), and
    /// asking after each paint what lies under the resting pointer now ([`DirectAgentView::transcript_painted`]). It
    /// is drawn after the transcript, so the rows' probes hold this frame's layout by then, and its deferred step runs
    /// after the transcript's own hover update for the frame.
    pub(super) fn origin_recorder(
        &self,
        view: WeakEntity<DirectAgentView>,
    ) -> impl IntoElement + use<> {
        let origin = self.origin.clone();
        gpui::canvas(
            move |bounds, _, _| origin.set(Some(bounds.origin)),
            move |_, (), window, cx| {
                let pointer = window.mouse_position();
                let view = view.clone();
                window.defer(cx, move |window, cx| {
                    let _ =
                        view.update(cx, |view, cx| view.transcript_painted(pointer, window, cx));
                });
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }

    /// The line over the top of the transcript: a refused click's explanation, raised above the approval cards while
    /// its link is held back ([`RefusalLine`]), or else the file links' status line (`FileLinks::status_line`), as a
    /// terminal shows them. A press on the line puts it away and reaches nothing under it, except while the explanation
    /// is raised. While a selection is `dragging`, the status line lets the pointer through: a drag grows by the rows the
    /// pointer reaches, those under the line among them.
    ///
    /// Called every frame, the inert one included, so a raised copy is taken down as soon as it should go.
    /// `look` is the transcript's own text style, which the explanation's raised copy must carry with it ([`LineLook`]);
    /// the status line inherits it in place.
    pub(super) fn message(
        &mut self,
        look: LineLook,
        dragging: bool,
        window: &mut Window,
        cx: &mut Context<DirectAgentView>,
    ) -> Option<AnyElement> {
        if self.refusal_line.lost(window, cx) {
            // The transcript left the frame (a shell tab is shown). The hover it raised for is stale when it returns.
            self.raise_refusal = false;
        }
        let raise = self.raises();
        let text = self.refusal.clone();
        self.refusal_line
            .draw(TRANSCRIPT_REFUSAL, text, look, raise, window, cx)
            .or_else(|| {
                let line = self.files.read(cx).status_line(cx)?;
                if dragging {
                    return Some(line);
                }
                Some(self.refusal_line.presses.taken_by(
                    line,
                    cx.listener(|view, _: &MouseDownEvent, _, cx| {
                        view.links.files.update(cx, |files, cx| files.put_away(cx));
                    }),
                ))
            })
    }

    /// Both the top line and the upload strip can uncover transcript rows.
    pub(super) fn message_presses(&self) -> &disclosure::MessagePresses {
        &self.refusal_line.presses
    }

    /// Whether the explanation is raised now: there is one, its link is still held back, and nothing lowered it.
    fn raises(&self) -> bool {
        self.raise_refusal && self.refused.is_some() && self.refusal.is_some()
    }

    /// The surface went inert (`DirectAgentView::set_inert`): end every link gesture, as a terminal's `set_inert` ends
    /// its own. A pending press is dropped, so a release that reaches the last frame drawn before the scrim opens
    /// nothing. The hover is dropped, so the next draw closes its display ([`TranscriptLinks::place_disclosure`]) and
    /// withdraws its file check ([`TranscriptLinks::follow_hover`]) as if the pointer had left the link. A hold ends
    /// with the hover, and the raised explanation comes down with it; the explanation itself stays, undrawn while the
    /// view is inert. A failed save or copy moves to a notice ([`FileLinks::dimmed`]).
    ///
    /// Whether the transcript is hovered is left as GPUI last reported it; the view stops asking for a repaint's link
    /// while inert instead (`DirectAgentView::transcript_painted`), so a still pointer cannot find the link again under
    /// the veil.
    pub(super) fn went_inert(&mut self, cx: &mut Context<DirectAgentView>) {
        self.press = None;
        self.captured = None;
        if let Some(shown) = &mut self.disclosure {
            shown.retired = true;
        }
        self.hover = None;
        self.end_hold();
        self.files.update(cx, |files, cx| files.dimmed(cx));
    }

    /// The file status line shows something new (a save or copy started or finished): it replaces a refused click's
    /// explanation, as in a terminal (`AttachedTerminal::file_status_shown`), so a late result or failure is seen
    /// rather than hidden behind the refusal and cleared with it at the next press (R-9XT34, R-NY7J3). The hold ends
    /// with it, so a display held back over its pointer is drawn again, and held back again if it still covers it.
    fn file_status_shown(&mut self, cx: &mut Context<DirectAgentView>) {
        let refused = self.refusal.take().is_some();
        let held = self.refused.take().is_some();
        self.held_back_file = None;
        self.raise_refusal = false;
        if refused || held {
            cx.notify();
        }
    }

    // ---- The pointer ------------------------------------------------------------------------------------------------

    /// The link of row `row` under `position`, with what it does, from the row's last draw.
    fn link_at(&self, row: usize, position: Point<Pixels>) -> Option<(usize, LinkTarget)> {
        let (_, links) = self.rows.get(&row)?;
        let (link, _) = links.at(position).filter(|(_, acts)| *acts)?;
        Some((link, links.targets.get(link)?.clone()))
    }

    /// Capture can beat the first pointer move. Both events need the same painted hit.
    fn hover_at(&self, row: usize, at: Point<Pixels>) -> Option<Hover> {
        let (link, target) = self.link_at(row, at)?;
        Some(Hover {
            row,
            link,
            target,
            at,
        })
    }

    /// The Markdown hit as drawn. The view can compare it with the live reply even between an update and
    /// the next frame. A clipped table label never counts, even if its first character is still on screen.
    pub(super) fn labelled_at(
        &self,
        index: usize,
        at: Point<Pixels>,
    ) -> Option<(RowIdentity, LinkTarget)> {
        let (_, target @ LinkTarget::Labelled { .. }) = self.link_at(index, at)? else {
            return None;
        };
        Some((self.rows.get(&index)?.0, target))
    }

    /// A menu follows the live occurrence, even when its row moves. A clipped table
    /// label isn't actionable, and losing the last visible glyph retires any menu.
    pub(super) fn menu_hit(&self, identity: RowIdentity, target: &LinkTarget) -> Option<usize> {
        self.rows.iter().find_map(|(&index, (row, links))| {
            if *row != identity {
                return None;
            }
            let link = links.targets.iter().position(|hit| hit == target)?;
            let (probe, local) = links.probe(link)?;
            let visible = if links.whole {
                probe.shows_whole_link(local)
            } else {
                probe.shows_any_link_part(local)
            };
            visible.then_some(index)
        })
    }

    /// GPUI normally maps Control-click on Mac to the secondary button before dispatch.
    /// Treat a primary event carrying Control the same way on the Mac platform seam.
    pub(super) fn context_press(&self, event: &MouseDownEvent) -> bool {
        event.button == MouseButton::Right
            || (event.button == MouseButton::Left
                && self.platform == Platform::Mac
                && event.modifiers.control)
    }

    /// The menu replaces the hover. It owns this press through release, including when
    /// the menu itself cannot fit and the label sits in a row with a fold control.
    /// A press on a link moved under the pointer is consumed without opening.
    pub(super) fn take_menu_press(
        &mut self,
        at: Point<Pixels>,
        cx: &mut Context<DirectAgentView>,
    ) -> bool {
        self.captured = None;
        self.press = None;
        self.suppress_row_click = true;
        // The menu itself moves no text. Setting a fold hold here would prevent
        // reopening a copy-only menu at the same point after locality arrives.
        self.hover_to(None, cx);
        !self
            .folded_at
            .as_ref()
            .is_some_and(|(point, _)| *point == at)
    }

    /// Whether `position` is on an address or path of row `row` that can't act because part of it is cut off.
    fn on_cut_link(&self, row: usize, position: Point<Pixels>) -> bool {
        self.rows.get(&row).is_some_and(|(_, links)| {
            links.at(position).is_some_and(|(link, acts)| {
                !acts && links.targets.get(link) != Some(&LinkTarget::Label)
            })
        })
    }

    /// A table's text moved, because it was panned or its columns changed, or all rows did, because a pinned heading
    /// came, went or changed its height. A link this brings under the pointer does nothing until the pointer moves.
    ///
    /// `over` says that the pointer is on that table, or that all rows moved. A press or hover is then on text that may
    /// be elsewhere now, so both are off. Otherwise a link keeps them if it is still under the pointer in the next frame
    /// ([`Self::repainted`]). A table further down must not take away a link the user is about to click.
    pub(super) fn table_moved(
        &mut self,
        pointer: Point<Pixels>,
        over: bool,
        cx: &mut Context<DirectAgentView>,
    ) {
        if over {
            self.dropped();
            self.suppress_row_click = true;
            self.hover_to(None, cx);
        }
        self.folded_at = Some((pointer, None));
    }

    /// Every row moved without a scroll, because the space above a short transcript changed (new output, a fold, a
    /// resize). What the user pressed is elsewhere now, so the release must not click whatever took its place: a link's
    /// press is off, and so is a click on a line or a heading ([`Self::disturbed`]). A hover ends too, unless its link
    /// is still under the pointer.
    ///
    /// Unlike [`Self::table_moved`] this holds nothing back. New output moves a short transcript all the time, and a
    /// link it brings under a resting pointer gets its usual hover, as one brought there by scrolling does (R-NFHM0).
    pub(super) fn rows_moved(&mut self, pointer: Point<Pixels>, cx: &mut Context<DirectAgentView>) {
        self.dropped();
        self.suppress_row_click = true;
        if !self.still_hovered(pointer) {
            self.hover_to(None, cx);
        }
    }

    /// Whether a line, drawer or group must ignore GPUI's click. The row moved or the press belonged to
    /// a web label, even if a drag or a modifier change later cancelled that gesture.
    pub(super) fn disturbed(&self) -> bool {
        self.suppress_row_click
    }

    /// Suppress only the link reached by reflow. A label itself must still close the line,
    /// and clicking a suppressed link must do nothing (including no fold or refusal).
    pub(super) fn line_toggled(
        &mut self,
        position: Point<Pixels>,
        cx: &mut Context<DirectAgentView>,
    ) {
        self.folded_at = Some((position, None));
        self.hover_to(None, cx);
    }

    /// Row help belongs to disclosure controls and the plain parts of an open line
    /// or drawer title. A live link owns its own display.
    pub(super) fn line_help(&self, row: usize, open: bool) -> bool {
        match self.hover.as_ref().filter(|hover| hover.row == row) {
            Some(hover) => hover.target == LinkTarget::Label,
            None => open && self.folded_at.is_none(),
        }
    }

    /// A closed line opens only on a label or a shortened path. An open one
    /// closes anywhere except on a link, whether or not that can act.
    pub(super) fn toggles_line(&self, row: usize, position: Point<Pixels>, open: bool) -> bool {
        match self.link_at(row, position) {
            Some((_, target)) => target == LinkTarget::Label,
            None => open && !self.on_cut_link(row, position),
        }
    }

    /// A drawer leaves clicks on live links alone. A shortened path belongs to the drawer itself.
    pub(super) fn on_link(&self, row: usize, position: Point<Pixels>) -> bool {
        self.link_at(row, position)
            .is_some_and(|(_, target)| target != LinkTarget::Label)
    }

    /// The pointer moved over row `row`: follow the link under it, if any.
    pub(super) fn moved_over_row(
        &mut self,
        row: usize,
        position: Point<Pixels>,
        cx: &mut Context<DirectAgentView>,
    ) {
        if self
            .folded_at
            .as_ref()
            .is_some_and(|(at, _)| *at == position)
        {
            return;
        }
        if self.folded_at.take().is_some() {
            cx.notify();
        }
        let hover = self.hover_at(row, position);
        self.hover_to(hover, cx);
    }

    /// The pointer moved anywhere over the transcript: a hover the pointer has left (onto a local row, the
    /// experimental notice, or past the end of a line) ends. Whatever row it is over then may start one of its own
    /// ([`TranscriptLinks::moved_over_row`]), in either order.
    pub(super) fn moved(&mut self, position: Point<Pixels>, cx: &mut Context<DirectAgentView>) {
        self.pointer = Some(position);
        if !self.still_hovered(position) {
            self.hover_to(None, cx);
        }
    }

    /// A drag that selected text ended. If it ended on a link, the display waited for this ([`Self::place_disclosure`])
    /// and opens by the pointer. Where the drag reached the link can be lines further up a wrapped label, and a display
    /// placed there could cover the pointer and be held back at once ([`Self::left`]).
    pub(super) fn drag_ended(&mut self) {
        if let (Some(hover), Some(pointer)) = (&mut self.hover, self.pointer) {
            hover.at = pointer;
        }
    }

    /// Whether the pointer at `position` is on the hovered link in the rows as last drawn. With no hover it is not.
    fn still_hovered(&self, position: Point<Pixels>) -> bool {
        self.hover.as_ref().is_some_and(|hover| {
            self.link_at(hover.row, position)
                .is_some_and(|(link, target)| link == hover.link && target == hover.target)
        })
    }

    /// The pointer is over the transcript again, by this frame's hit test.
    pub(super) fn entered(&mut self) {
        self.over = true;
    }

    /// The pointer left the transcript, or something that blocks the pointer was drawn over it.
    ///
    /// When that something is the hovered link's own display, drawn over a pointer that has not moved, the pointer did
    /// not leave: the layer manager pushed a display taller than the room above and below the pointer back over it (a
    /// long destination in a short window). Clearing the hover would close the display, uncover the pointer and open it
    /// again, every frame; keeping the display would leave a click on the link landing on the display with no word of
    /// why. So, as a terminal does (R-8CCXS, `AttachedTerminal::display_covers_pointer`), the link is held back with
    /// the hover kept ([`TranscriptLinks::refused`]) until the pointer reaches another link or leaves, and a click on it
    /// then finds no display and gets the "not visible" refusal, whose advice (enlarge the window) is what helps
    /// ([`TranscriptLinks::refused_too_large`]). A downloadable file's readiness is read before the hold withdraws it
    /// ([`TranscriptLinks::held_back_file`]).
    ///
    /// NOTE: The hold also begins with a display that fits, in two cases. One put away with Escape leaves its last
    /// bounds behind, so something else drawn over the pointer there (an approval card, say) is taken for it. And a
    /// display opens by the point where the pointer reached the link, so one that opens late, once the tunnels are read,
    /// can land on a pointer that has moved down a wrapped address since. For files and web addresses alike,
    /// check the original room beside the pointer before advising a larger window (R-FAJVX, R-7RPY1).
    pub(super) fn left(&mut self, window: &Window, cx: &mut Context<DirectAgentView>) {
        self.over = false;
        let pointer = window.mouse_position();
        let covered = self.pointer == Some(pointer)
            && self
                .disclosure
                .as_ref()
                .and_then(|shown| shown.drawn.get())
                .is_some_and(|panel| panel.bounds.contains(&pointer));
        if let Some(hover) = self.hover.as_ref().filter(|_| covered) {
            self.refused_too_large = self
                .disclosure
                .as_ref()
                .is_some_and(|shown| disclosure::too_tall_beside(&shown.drawn, shown.at));
            self.held_back_file = match &hover.target {
                LinkTarget::File(link) => {
                    self.file_ready(link, cx)
                        .then_some(if self.refused_too_large {
                            Hidden::NotVisible
                        } else {
                            Hidden::Absent
                        })
                }
                LinkTarget::Web(_) | LinkTarget::Labelled { .. } | LinkTarget::Label => None,
            };
            self.refused = Some((hover.row, hover.link, hover.target.clone()));
            cx.notify();
            return;
        }
        self.hover_to(None, cx);
    }

    /// A frame was painted with the pointer at `pointer`: follow the link under it, if any, as a move there would.
    /// Scrolling, following new output and rows rebuilt in place all move text under a pointer that has not moved,
    /// and only this sees it (a terminal looks again the same way once its grid is drawn). Nothing changes while the
    /// pointer is off the transcript or a selection is being dragged or a link press is pending: those keep their own
    /// gesture. The same link found again keeps its hover, its check and its hold.
    ///
    /// The search goes over the rows that were drawn and have links, at a few comparisons per wrapped line.
    pub(super) fn repainted(
        &mut self,
        pointer: Point<Pixels>,
        dragging: bool,
        cx: &mut Context<DirectAgentView>,
    ) {
        // Check every intervening frame. Scrolling away and back before mouse up would otherwise pass
        // the release check, even though the label left the pointer while the button was down.
        if self
            .press
            .as_ref()
            .is_some_and(|press| !self.label_still_drawn(press))
        {
            self.press = None;
            cx.notify();
        }
        if !self.over || dragging || self.press.is_some() {
            return;
        }
        self.pointer = Some(pointer);
        if self.still_hovered(pointer) {
            // A fold drops the hover first, so this is a link that a table elsewhere left where it was.
            self.folded_at = None;
            return;
        }
        let found = self.rows.keys().find_map(|&row| {
            tally::count(Stage::LinkRowsScanned, 1);
            self.hover_at(row, pointer)
        });
        if let Some((at, landed)) = &mut self.folded_at
            && *at == pointer
            && let Some(hit) = &found
            && hit.target != LinkTarget::Label
            && landed.as_ref().is_none_or(|old| old.same_link(hit))
        {
            *landed = found;
            // A table further up can have taken away the link that was here, with this one in its place. It must not
            // leave its destination on display over another link.
            self.hover_to(None, cx);
            return;
        }
        if self.folded_at.take().is_some() {
            cx.notify();
        }
        self.hover_to(found, cx);
    }

    /// Make `hover` the hover, keeping the old one (and where it started) when it is the same link. Reaching another
    /// link, or none, ends a hold, and the explanation drops back to its ordinary line.
    fn hover_to(&mut self, hover: Option<Hover>, cx: &mut Context<DirectAgentView>) {
        // The hold is judged before the same-hover shortcut: a hold can outlast the hover it was set on (no hover,
        // then no hover again), and must still end when the pointer is on no link or on another one.
        let held_here = |(row, link, target): &Held| {
            hover.as_ref().is_some_and(|hover| {
                hover.row == *row && hover.link == *link && hover.target == *target
            })
        };
        // A web reveal deliberately suppresses the hover at the press point. Keep a Mac loopback refusal
        // raised there until the pointer or the label moves, as for a refusal without a reveal.
        let revealing = if hover.is_none()
            && let Some((at, _)) = self.folded_at.as_ref()
            && let Some((row, link, target @ LinkTarget::Labelled { .. })) = self.refused.as_ref()
        {
            self.link_at(*row, *at)
                .is_some_and(|(index, hit)| index == *link && hit == *target)
        } else {
            false
        };
        if !revealing && self.refused.as_ref().is_some_and(|held| !held_here(held)) {
            self.end_hold();
            cx.notify();
        }
        let same = match (&self.hover, &hover) {
            (Some(old), Some(new)) => old.same_link(new),
            (None, None) => true,
            _ => false,
        };
        if same {
            return;
        }
        // The pointer can leave and return before the next paint. A label needs a fresh presentation
        // then too, even if the layer manager hasn't closed the old panel yet.
        if let Some(shown) = &mut self.disclosure
            && matches!(shown.link, LinkTarget::Labelled { .. })
        {
            shown.retired = true;
        }
        self.hover = hover;
        cx.notify();
    }

    /// End the hold and what lasts only with it: why a file's link was held back, and the raised explanation, which
    /// drops back to its ordinary line.
    fn end_hold(&mut self) {
        self.refused = None;
        self.held_back_file = None;
        self.raise_refusal = false;
    }

    /// Take a refused click's explanation away, raised or not, for a new press in the transcript or on the line itself.
    fn clear_refusal(&mut self, window: &mut Window, cx: &mut Context<DirectAgentView>) {
        self.refusal_line.hide(window, cx);
        self.raise_refusal = false;
        if self.refusal.take().is_some() {
            cx.notify();
        }
    }

    /// A repeated Dismiss click still closes the preview of a link it uncovered, because the layer manager acts on every
    /// press outside a popover. Record it as a press so the preview comes back. Otherwise it would count as closed by
    /// Escape, and the next independent click would be refused (R-EDBS2).
    pub(super) fn press_absorbed(&mut self) {
        if let Some(shown) = &mut self.disclosure {
            shown.pressed = true;
        }
    }

    /// Before anything handles a press in the transcript (the layer manager closes the display on a press outside
    /// it), record whether the display of the link under it was fully visible, and clear what a press clears: a
    /// refused click's explanation, raised or not, and a failed transfer's status line. The hold stays: only the
    /// pointer reaching another link ends it.
    pub(super) fn capture_press(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<DirectAgentView>,
    ) {
        // GPUI keeps the primary button's press while another button is pressed, and can end it in a click on that one's
        // release.
        if let Some(shown) = &mut self.disclosure {
            // Even an ignored press can close the floating layer. Only Escape
            // should count as dismissing the preview for this hover.
            shown.pressed = true;
        }
        if event.button == MouseButton::Left {
            self.suppress_row_click = false;
            if event.click_count <= 1 {
                self.label_series = false;
            }
            // A double-click belongs to the first press. Ignoring the second only at
            // release would already have erased the first click's refusal (R-GJ3JZ).
            if event.click_count > 1
                && (self.label_series
                    || self
                        .rows
                        .keys()
                        .any(|&row| self.labelled_at(row, event.position).is_some()))
            {
                self.suppress_row_click = true;
                self.captured = None;
                return;
            }
        }
        self.captured = self.capture_link(event, window, cx);
        self.clear_refusal(window, cx);
        self.files.update(cx, |files, cx| files.pressed(cx));
    }

    /// A press may beat even the first hover event. Read the painted hit in capture, including the exact
    /// disclosure generation and route the press saw. The row's own listener still has to receive the event.
    fn capture_link(&self, event: &MouseDownEvent, window: &Window, cx: &App) -> Option<Press> {
        let at = event.position;
        if event.button != MouseButton::Left
            || self.folded_at.as_ref().is_some_and(|(p, _)| *p == at)
        {
            return None;
        }
        let hit = |row| self.hover_at(row, at);
        let hover = self
            .hover
            .as_ref()
            .and_then(|old| hit(old.row))
            .or_else(|| self.rows.keys().copied().find_map(hit))?;
        let Hover {
            row,
            link,
            ref target,
            ..
        } = hover;
        if *target == LinkTarget::Label {
            return None;
        }
        let destination = self.destination(target, cx);
        let visibility = self.click_visibility(&hover, window, cx);
        let shown = self
            .disclosure
            .as_ref()
            .filter(|shown| shown.shows(row, link, target));
        let held = self
            .refused
            .as_ref()
            .is_some_and(|(r, n, t)| (*r, *n, t) == (row, link, target));
        let label = if matches!(target, LinkTarget::Labelled { .. }) {
            if event.first_mouse || (self.platform == Platform::Mac && event.modifiers.control) {
                return None;
            }
            let (identity, links) = self.rows.get(&row)?;
            // A missing panel can also mean Escape, a cover or a refusal. None of those is a request to
            // reveal. A pending locality read still counts as early even with the address already visible.
            let dismissed = shown.is_some_and(|shown| {
                shown.dismissed
                    || shown
                        .layer
                        .is_some_and(|layer| !layers::is_open(layer, window, cx))
            });
            let unknown = destination == tunnels::Destination::Unknown;
            let failed = unknown && self.tunnels.read(cx).retry_wanted();
            let reveal = !dismissed
                && !failed
                && match visibility {
                    Err(Hidden::Covered) => false,
                    Err(Hidden::NotVisible) => true,
                    Err(Hidden::Unpresented) => !held,
                    Err(Hidden::Absent) => {
                        !held && shown.is_none_or(|shown| shown.drawn.get().is_none())
                    }
                    Ok(()) => unknown,
                };
            Some(LabelPress {
                row: *identity,
                boxes: links.boxes(link)?,
                route: destination.click_route(event.modifiers, self.platform),
                reveal,
            })
        } else {
            None
        };
        let disclosure = shown
            .filter(|shown| match target {
                LinkTarget::File(file) => {
                    disclosure::file_press_counts(&shown.drawn, window, cx)
                        && self.file_ready(file, cx)
                }
                LinkTarget::Labelled { .. } => visibility.is_ok(),
                LinkTarget::Web(_) | LinkTarget::Label => false,
            })
            .map(|shown| shown.generation);
        Some(Press {
            row,
            link,
            target: hover.target,
            at,
            destination,
            label,
            visibility,
            disclosure,
            file_held_back: self.held_back_file.filter(|_| held),
        })
    }

    /// A panel for the right address can still name the wrong host if the tunnel read beat the next paint.
    /// Only a matching, open, uncovered panel can vouch for a file, web label or remote loopback click, and only for the
    /// occurrence `hover` is on: another copy's panel, open or dismissed, says nothing about this one ([`Disclosure`]).
    /// A link held back because its panel was too large has no panel open either, but still counts as not visible
    /// (R-7RPY1).
    fn click_visibility(&self, hover: &Hover, window: &Window, cx: &App) -> Result<(), Hidden> {
        let target = &hover.target;
        let hint = self.destination(target, cx).hint();
        let shown = self
            .disclosure
            .as_ref()
            .filter(|shown| shown.shows(hover.row, hover.link, target));
        if matches!(target, LinkTarget::Web(_)) && hint.is_none() && shown.is_none() {
            return Ok(());
        }
        let shown = shown
            .filter(|shown| {
                shown.hint == hint
                    && shown
                        .layer
                        .is_some_and(|layer| layers::is_open(layer, window, cx))
            })
            .ok_or_else(|| {
                let held_back = self.refused.as_ref().is_some_and(|(row, link, held)| {
                    (*row, *link, held) == (hover.row, hover.link, target)
                });
                if held_back && self.refused_too_large {
                    Hidden::NotVisible
                } else {
                    Hidden::Absent
                }
            })?;
        disclosure::visibility(&shown.drawn, window, cx)
    }

    /// The row must agree with the capture hit. A label owns the ensuing GPUI click even if the user
    /// changes modifiers, starts a drag or the row moves before release. It can never also toggle a line.
    pub(super) fn pressed(&mut self, row: usize, position: Point<Pixels>) {
        self.press = self
            .captured
            .take()
            .filter(|press| press.row == row && press.at == position);
        if self
            .press
            .as_ref()
            .is_some_and(|press| press.label.is_some())
        {
            self.label_series = true;
            self.suppress_row_click = true;
        }
    }

    /// A surviving row index and the same link text aren't enough if a redraw moved a wrapped line.
    fn label_still_drawn(&self, press: &Press) -> bool {
        let Some(label) = &press.label else {
            return true;
        };
        self.rows.get(&press.row).is_some_and(|(row, links)| {
            *row == label.row
                && links.at(press.at) == Some((press.link, true))
                && links.targets.get(press.link) == Some(&press.target)
                && links.boxes(press.link).as_ref() == Some(&label.boxes)
        })
    }

    /// Once the click would take a different route, putting Cmd back where it was can't revive it.
    pub(super) fn modifiers_changed(
        &mut self,
        modifiers: Modifiers,
        cx: &mut Context<DirectAgentView>,
    ) {
        if self.press.as_ref().is_some_and(|press| {
            press.label.as_ref().is_some_and(|label| {
                press.destination.click_route(modifiers, self.platform) != label.route
            })
        }) {
            self.press = None;
            cx.notify();
        }
    }

    /// The pointer moved, anywhere in the window, during a press on a link: once it is farther than
    /// [`CLICK_JITTER`] from the press, the press is a drag and opens nothing at its release (R-Y6G4A), as a
    /// terminal's is. The rows hear only moves over themselves, so a drag off every row and back to the press point
    /// would otherwise end as a click.
    pub(super) fn press_moved(&mut self, position: Point<Pixels>) {
        let Some(press) = &self.press else {
            return;
        };
        let moved = position - press.at;
        if f32::from(moved.x).hypot(f32::from(moved.y)) > CLICK_JITTER {
            self.press = None;
        }
    }

    /// Follow a press anywhere in the window, even after a drag leaves the transcript's hitbox.
    /// Register on every frame since the whole gesture can arrive before the next paint.
    pub(super) fn press_follower(view: WeakEntity<DirectAgentView>) -> impl IntoElement {
        gpui::canvas(
            |_, _, _| (),
            move |_, (), window, _| {
                // On macOS GPUI maps Control-left to right separately on down and up. Changing Control
                // mid-click can give us Left/Right followed by Right/Left. Neither the disclosure nor
                // the selection drag from the first press belongs to the second release. Capture runs
                // before the row starts a new gesture in the bubble phase.
                let down = view.clone();
                window.on_mouse_event(move |_: &MouseDownEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture {
                        let _ = down.update(cx, DirectAgentView::cancel_gesture);
                    }
                });
                let up = view.clone();
                window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture {
                        let _ = up.update(cx, |view, cx| {
                            if event.button != MouseButton::Left {
                                view.cancel_gesture(cx);
                            } else {
                                view.release_position(event.position, cx);
                            }
                            // Whatever this releases is let go of further along in the event, before the next draw.
                            view.redraw_held_tables(cx);
                        });
                    }
                });
                let view = view.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                    if phase == DispatchPhase::Bubble {
                        let _ = view.update(cx, |view, cx| {
                            let pressing = view.links.pressing();
                            if event.pressed_button == Some(MouseButton::Left) {
                                view.follow_selection(event.position, cx);
                            }
                            view.links.press_moved(event.position);
                            if pressing && !view.links.pressing() {
                                view.redraw_held_tables(cx);
                            }
                        });
                    }
                });
            },
        )
        .absolute()
        .size_0()
    }

    /// A link gesture is still pending. Hold table columns steady for a reveal as for an open.
    pub(super) fn pressing(&self) -> bool {
        self.press.is_some()
    }

    /// Cancel any pending click. Return whether there was one, since dropping it can let a display
    /// closed by the press come back on the next draw. Leave `captured` alone. Capture may
    /// already have recorded the display for the new press that interrupted this one.
    pub(super) fn dropped(&mut self) -> bool {
        self.press.take().is_some()
    }

    /// Only a matching primary release can spend the captured press. A late presentation can never
    /// turn a reveal into an open, nor can a newly painted occurrence borrow a press from its predecessor.
    pub(super) fn released(
        &mut self,
        row: usize,
        position: Point<Pixels>,
        modifiers: Modifiers,
        window: &mut Window,
        cx: &mut Context<DirectAgentView>,
    ) -> Release {
        let Some(press) = self.press.take() else {
            return Release::Cancelled;
        };
        let moved = position - press.at;
        if f32::from(moved.x).hypot(f32::from(moved.y)) > CLICK_JITTER
            || press.row != row
            || self.link_at(row, position) != Some((press.link, press.target.clone()))
            || !self.label_still_drawn(&press)
        {
            return Release::Cancelled;
        }
        let current = self.destination(&press.target, cx);
        let held = (press.row, press.link, press.target.clone());
        match press.target {
            LinkTarget::Label => return Release::Cancelled,
            LinkTarget::Web(url) | LinkTarget::Labelled { raw: url, .. } => {
                let route = press.destination.click_route(modifiers, self.platform);
                if let Some(label) = &press.label {
                    if label.route != route || (self.platform == Platform::Mac && modifiers.control)
                    {
                        return Release::Cancelled;
                    }
                    if label.reveal {
                        // Pending locality and remote loopback still owe the user the terminal's explanation.
                        // No route is ever executed on this branch, even if a lookup finished meanwhile.
                        if press.destination != tunnels::Destination::Direct
                            && let Err(reason) =
                                press
                                    .destination
                                    .admit_route(current, press.visibility, route)
                        {
                            self.web_refusal(reason, held.clone(), press.visibility, cx);
                        }
                        return Release::Reveal {
                            row: label.row,
                            target: held.2,
                        };
                    }
                    // Mouse down normally dismisses the popover. Its generation still has to match,
                    // and if the panel remains open it must still be clear.
                    if press.visibility.is_ok() && press.destination == current {
                        let Some(shown) = self.disclosure.as_ref().filter(|shown| {
                            shown.shows(row, press.link, &held.2)
                                && Some(shown.generation) == press.disclosure
                        }) else {
                            return Release::Cancelled;
                        };
                        if shown
                            .layer
                            .is_some_and(|layer| layers::is_open(layer, window, cx))
                            && let Err(reason) = disclosure::visibility(&shown.drawn, window, cx)
                        {
                            self.web_refusal(reason.link_words(), held, Err(reason), cx);
                            return Release::Handled;
                        }
                    }
                }
                match press
                    .destination
                    .admit_route(current, press.visibility, route)
                {
                    Ok(route) => self.open_web(url, route, window, cx),
                    Err(reason) => self.web_refusal(reason, held, press.visibility, cx),
                }
            }
            LinkTarget::File(link) => {
                let refusal = if let Some(reason) = press.file_held_back {
                    // The link was held back: no display could vouch for the click, and the file links' own judgement
                    // needs one, so the refusal is given here, for the reason the hold began.
                    self.files.update(cx, |files, cx| files.clear_status(cx));
                    Some(reason)
                } else {
                    let Some(shown) = self
                        .disclosure
                        .as_ref()
                        .filter(|shown| Some(shown.generation) == press.disclosure)
                    else {
                        return Release::Cancelled;
                    };
                    let released = disclosure::visibility(&shown.drawn, window, cx);
                    self.files.update(cx, |files, cx| {
                        files.clicked(
                            &link,
                            press.visibility,
                            released,
                            modifiers,
                            window.window_handle(),
                            cx,
                        )
                    })
                };
                let action = ClickAction::of(modifiers, self.platform);
                if let Some(reason) = refusal
                    && let Some(words) = reason.file_words(action)
                {
                    self.refuse(words, held, press.visibility, cx);
                    self.held_back_file = Some(reason);
                }
            }
        }
        Release::Handled
    }

    /// Execute only a route admitted by the session's tunnels. The helm checks the original bytes again,
    /// while the local browser gets the same parsed spelling the disclosure showed.
    pub(super) fn open_web(
        &self,
        raw: String,
        route: tunnels::Route,
        window: &mut Window,
        cx: &mut Context<DirectAgentView>,
    ) {
        match route {
            tunnels::Route::Tunnel => {
                let mark = Mark::take(cx);
                self.tunnels
                    .update(cx, |tunnels, cx| tunnels.open(raw, &mark, window, cx));
            }
            tunnels::Route::Browser => {
                if let Some(target) = web_target(&raw, true) {
                    cx.open_url(target.as_str());
                }
            }
        }
    }

    /// A refusal and the file status share a line. As in a terminal the newer message wins.
    fn web_refusal(
        &mut self,
        reason: &'static str,
        held: Held,
        visibility: Result<(), Hidden>,
        cx: &mut Context<DirectAgentView>,
    ) {
        self.refuse(reason, held, visibility, cx);
        self.files.update(cx, |files, cx| files.clear_status(cx));
    }

    /// Refuse the click on link `held` with `words`: show them, raised above the approval cards while the link stays
    /// held back, and hold the link back until the pointer reaches another one. `visibility` is what the press saw.
    fn refuse(
        &mut self,
        words: impl Into<SharedString>,
        held: Held,
        visibility: Result<(), Hidden>,
        cx: &mut Context<DirectAgentView>,
    ) {
        self.refusal = Some(words.into());
        self.refused = Some(held);
        // A repeat click on a link already held back for its size sees `NotVisible` too, so the reason carries over.
        self.refused_too_large = visibility == Err(Hidden::NotVisible);
        self.raise_refusal = true;
        cx.notify();
    }

    /// The parked-chat test starts at the admitted click, before switching sessions.
    #[cfg(test)]
    pub(super) fn start_test_copy(&self, cx: &mut App) {
        self.files.update(cx, FileLinks::start_test_copy);
    }

    /// The pane test needs a save on the same line that survives parking.
    #[cfg(test)]
    pub(super) fn start_test_save(&self, window: gpui::AnyWindowHandle, cx: &mut App) {
        self.files
            .update(cx, |files, cx| files.start_test_save(window, cx));
    }

    /// Where to point at link `link` of row `row`, for tests.
    #[cfg(test)]
    pub(super) fn link_point(&self, row: usize, link: usize) -> Option<Point<Pixels>> {
        let (probe, local) = self.rows.get(&row)?.1.probe(link)?;
        probe.link_point(local)
    }

    /// The visibility check a press on the hovered link would get. An oversized display can take the
    /// pointer itself, in which case no press reaches the link to report the refusal.
    #[cfg(test)]
    pub(super) fn hover_visibility(&self, window: &Window, cx: &App) -> Result<(), Hidden> {
        let hover = self.hover.as_ref().expect("the pointer is over a link");
        self.click_visibility(hover, window, cx)
    }

    /// Whether a link is held back now, for tests: refused, or its display drawn over its own pointer.
    #[cfg(test)]
    pub(super) fn held_back(&self) -> bool {
        self.refused.is_some()
    }

    /// Whether the file links have a status line to show (a save started, finished or failed), for tests, which
    /// cannot read it in the frame while a refusal holds its place.
    #[cfg(test)]
    pub(super) fn file_status_pending(&self, cx: &App) -> bool {
        self.files.read(cx).status_line(cx).is_some()
    }

    /// Move the recorded panel below the window, leaving the link exposed so a test can press it and
    /// check the refusal. A real oversized display can cover the link itself. Panics if no display was drawn.
    #[cfg(test)]
    pub(super) fn push_display_off_screen(&self) {
        let drawn = &self.disclosure.as_ref().expect("a display is open").drawn;
        let mut panel = drawn.get().expect("the display was drawn");
        panel.bounds.origin.y = px(100_000.);
        drawn.set(Some(panel));
    }
}
