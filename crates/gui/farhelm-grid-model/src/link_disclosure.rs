//! A program hyperlink and a Markdown link in a transcript both disclose the real destination and warn when the
//! visible text gives a reason to doubt it.
//!
//! Target disclosure is data, not browser authorization: native geometry and gesture state must still establish that
//! the current disclosure is visible before opening. The destination is disclosed in full, never shortened: a long one
//! hides its differing part in the omitted middle as easily as anywhere else, and the desktop app wraps it instead. The
//! label's and address's presentation (their escaping and shortening) ports terminal-links.js (LICENSE-PORTED); the
//! warning does not, and follows CONTRACT/terminal-links.md.
//!
//! The warning has five reasons, in the order the hover lists them:
//!
//! - the text mentions a web address that names another place (mismatch), spells one with look-alike or invisible
//!   characters (disguised), or puts login details before the real site (credentials). [`crate::link_claims`] finds
//!   and judges the addresses;
//! - the whole text couldn't be read, so an address could hide in what wasn't (incomplete);
//! - part of the text is drawn where the user can't see it (hidden).
//!
//! A transcript supplies one continuous label to [`LinkDisclosure::labelled`]. A program hyperlink needs a
//! **label reader** ([`GridModel::resolve_osc`]) that walks out from the hovered row over every
//! row the same hyperlink continues on, collects each row's visible stretches and the seam before it, and notes unseen
//! text with the same destination. The **verdict** ([`verdict`]) turns that into the warning. Unseen text never reaches
//! the label: identity already leaves it out ([`crate::links`]'s `visible_link`), exactly as conceal always did.
//!
//! A soft seam joins a hyperlink that reaches the row's last text column and continues at the start of the next.
//! The two rows draw like a wrap whether the terminal wrapped the text or the program moved to the next row itself.
//! The first reading separates a hard seam like a space when an address occurs before any letter in the segment
//! that follows. If that reading mismatches, the verdict tries joining every hard seam. Unseen text with the
//! link's destination at a seam keeps it separated in both readings.

use crate::link_claims::{self, MismatchKind, RowText, Seam};
use crate::links::{Identities, is_js_space};
use crate::{
    GridModel, Link, LinkKind, Position, Selection, SelectionMode, TerminalLink, web_target,
};
use std::collections::VecDeque;
use std::ops::Range;
use std::sync::Arc;
use url::Url;

/// Fully rendered text for one web target. Neither the host nor the target is ever shortened, and the host is never
/// replaced with userinfo. This owns no grid rows and cannot outlive the UI's independent evidence check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkDisclosure {
    /// Parsed authority host, including a nondefault port and IPv6 brackets.
    pub host: String,
    /// The destination in full: the URL parser's serialization, which is what a click opens, retaining empty
    /// query/fragment delimiters. It is ASCII (the parser percent-encodes and punycodes everything else), so a byte
    /// offset into it is also a character offset, which [`LinkDisclosure::difference`] relies on.
    pub target: String,
    /// Why the hover should make the user doubt the link, if it should. `None` is the ordinary display: the text
    /// mentions no other place, or nothing in it is out of sight.
    pub warning: Option<LinkWarning>,
}

/// The loud form of a hover: its reasons, and the text that lets the user see for themselves.
///
/// All text here is the program's, unescaped: the desktop app draws it through its host-text element, which escapes
/// invisible and direction-changing characters itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkWarning {
    /// At least one reason, each at most once, in [`WarningReason`]'s order. At most one of the address reasons
    /// (mismatch, disguised, credentials) appears: the first mismatching address's.
    pub reasons: Vec<WarningReason>,
    /// The visible label, every row of it, trimmed and shortened to the old client's budget. A seam that separates
    /// shows as a space, one that joins as nothing, and separate stretches of one row are spaced apart. Empty when the
    /// label was too long to read ([`WarningReason::Incomplete`] alone), so no part of an unread label is ever shown as
    /// if whole.
    pub label: String,
    /// The first address in the label that doesn't name the destination, as written (trailing decoration such as a
    /// sentence's full stop left off) and shortened. Present exactly when an address reason is.
    pub address: Option<String>,
    /// That address as the URL parser reads it, with the destination's scheme when it has none of its own: what the
    /// destination is compared against to show where they differ ([`LinkDisclosure::difference`]). `None` when it
    /// doesn't parse.
    pub address_parsed: Option<String>,
    /// How many other addresses in the label don't name the destination either.
    pub more: usize,
}

/// One reason a hover warns. The order of the variants is the order the hover lists them in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum WarningReason {
    /// The text mentions a web address that names a different place, or one that doesn't parse.
    Mismatch,
    /// The text spells an address with look-alike, compatibility or invisible characters where a browser reads the
    /// place.
    Disguised,
    /// The text puts login details before the real host (`github.com@evil.test/`).
    Credentials,
    /// The whole text couldn't be checked: it is longer than the reader's budget, or a row of a multi-row label shows it
    /// in pieces that can't be put back together, and one of them mentions an address or unseen text with the link's
    /// destination is on its rows.
    Incomplete,
    /// Part of the text, with this link's destination, is concealed or drawn too close to its background to read.
    Hidden,
}

impl LinkDisclosure {
    /// The display of a printed web address that is not on a terminal's grid (a directly integrated agent's
    /// transcript prints addresses too): its host and its full destination, as a terminal's printed link gets them
    /// ([`GridModel::link_disclosure`]), and never a warning, since printed text has no label that could name another
    /// place than the one it opens. `None` for text the strict rule for printed addresses refuses ([`web_target`]).
    pub fn printed(text: &str) -> Option<LinkDisclosure> {
        web_target(text, true).map(|target| LinkDisclosure::of(&target, None))
    }

    /// Judge the displayed Markdown label against the original destination as for one visible OSC 8 stretch.
    /// A label past the reading budget warns without quoting a prefix. A destination past the printed line
    /// limit or refused by strict [`web_target`] gets no disclosure at all.
    ///
    /// The transcript checks the whole row's budget, escapes and exact printed match before offering the hit.
    /// Defer this comparison until a disclosure is needed. Computing it for every label while laying
    /// out the row would run the address scanner on labels the user never inspects.
    pub fn labelled(label: &str, raw: &str) -> Option<LinkDisclosure> {
        if !crate::within_link_limit(raw) {
            return None;
        }
        let target = web_target(raw, true)?;
        let warning = if label.encode_utf16().nth(MAX_UNITS).is_some() {
            Some(incomplete("", false))
        } else {
            judge_complete(&[(label, None)], &target, false)
        };
        Some(Self::of(&target, warning))
    }

    /// Spell the parsed host and destination the same way for terminal and transcript links.
    fn of(target: &Url, warning: Option<LinkWarning>) -> LinkDisclosure {
        LinkDisclosure {
            host: target[url::Position::BeforeHost..url::Position::AfterPort].into(),
            target: target.as_str().into(),
            warning,
        }
    }

    /// The part of [`target`](Self::target) the hover marks as differing from what the link text says, as a byte range
    /// into it.
    ///
    /// The mark is the single middle of the target left once it and the first mismatching address's parsed form
    /// ([`LinkWarning::address_parsed`]) drop their common prefix and suffix. Only a plain mismatch is marked. A
    /// disguised address or one with login details names its place in a way the parsed form doesn't show (look-alike
    /// characters fold away, userinfo is not the host), so a mark there would point at the wrong part or at nothing;
    /// those reasons explain themselves instead, and the hover shows that address escaped. `None` also when the address
    /// doesn't parse, or when the target holds nothing the address lacks (`https://example.test/a/b` claimed against
    /// `https://example.test/a`): an empty mark would draw nothing a user could see.
    pub fn difference(&self) -> Option<Range<usize>> {
        let warning = self.warning.as_ref()?;
        if !warning.reasons.contains(&WarningReason::Mismatch) {
            return None;
        }
        differing_middle(warning.address_parsed.as_deref()?, &self.target)
    }
}

/// The target-side middle that remains once `claimed` and `target` drop their longest common prefix and then their
/// longest common suffix, as a byte range into `target`; `None` when it is empty.
///
/// One middle, not a diff: the user is shown where the two first and last disagree, which for a spoof is the host or
/// the path the label lied about, and anything finer (several marks, an edit script) would ask them to read an
/// algorithm's output. The suffix is taken only from what the prefix left of the shorter string, so the two never
/// overlap: `https://a.test/xx` against `https://a.test/xxx` marks the one extra `x`, not a range running backwards.
/// Both strings are URL serializations and so ASCII, but the comparison steps by character so a non-ASCII input
/// still yields a range on character boundaries.
fn differing_middle(claimed: &str, target: &str) -> Option<Range<usize>> {
    let prefix: usize = claimed
        .chars()
        .zip(target.chars())
        .take_while(|(a, b)| a == b)
        .map(|(_, b)| b.len_utf8())
        .sum();
    let room = claimed.len().min(target.len()) - prefix;
    let suffix: usize = claimed[prefix..]
        .chars()
        .rev()
        .zip(target[prefix..].chars().rev())
        .take_while(|(a, b)| a == b)
        .map(|(_, b)| b.len_utf8())
        .scan(0, |taken, len| {
            *taken += len;
            (*taken <= room).then_some(len)
        })
        .sum();
    let middle = prefix..target.len() - suffix;
    (!middle.is_empty()).then_some(middle)
}

impl From<MismatchKind> for WarningReason {
    fn from(kind: MismatchKind) -> Self {
        match kind {
            MismatchKind::Mismatch => Self::Mismatch,
            MismatchKind::Disguised => Self::Disguised,
            MismatchKind::Credentials => Self::Credentials,
        }
    }
}

/// Reveal invisible controls and escape literal notation so output cannot pose as our escape syntax. The selector
/// inside an ordinary emoji remains, as in the pin.
///
/// This is the app's one escape (`farhelm_proto::text::escaped`), the table the command line shares. The pinned
/// JavaScript escaped Unicode's whole format category through a regular expression; the shared table lists that
/// category in full, so the oracle below still pins the same output. It has since gone further than the pin: a selector
/// outside an emoji, and Unicode's other characters that draw as nothing, are escaped too (R-07RYQ, R-99X1Y), and no
/// oracle case holds one. The model itself never escapes a disclosure (the desktop app does, as it draws); the oracle
/// tests use this to compare against the old client's escaped answers.
#[cfg(test)]
fn visible(text: &str) -> String {
    farhelm_proto::text::escaped(text)
}

/// Shorten the program's text a warning quotes (its label and the address it found), never the destination. The pin
/// budgets 300 UTF-16 units and names the omitted middle. A boundary inside a surrogate pair renders as replacement
/// text, just as a native text widget would render the JS slice's unpaired surrogate.
///
/// The quoted text is evidence for the reasons above it, and the destination below it is what the user decides on, so
/// only the destination has to be whole (R-EFMN6: the hover shows the full destination).
fn shortened(text: &str) -> String {
    let units: Vec<_> = text.encode_utf16().collect();
    if units.len() <= 300 {
        return text.into();
    }
    format!(
        "{} …[{} characters]… {}",
        String::from_utf16_lossy(&units[..140]),
        units.len() - 280,
        String::from_utf16_lossy(&units[units.len() - 140..])
    )
}

// ---------------------------------------------------------------------------------------------------------------------
// The label reader
// ---------------------------------------------------------------------------------------------------------------------

/// The most rows a label may span and still be read: a label on more is incomplete. One identity lookup reaches 129
/// rows back ([`Identities`]), one more than this, so a hyperlink continued over more rows than the budget is over budget
/// from whichever row the pointer rests on, never read whole from one end and in part from the other.
const MAX_ROWS: usize = 128;

/// The most UTF-16 units of visible text a label may hold and still be read, the old client's join budget. Each of a
/// one-row label's independent stretches has a budget of its own.
const MAX_UNITS: usize = 8192;

/// One contiguous visible piece of the hovered hyperlink on one row.
#[derive(Debug, PartialEq, Eq)]
struct Stretch {
    /// The visible cells that supplied this text, excluding any wide-wrap pad.
    range: Selection,
    text: String,
}

/// How a label row continues the one before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RowSeam {
    /// The hyperlink's piece on the row before reaches that row's last text column and this row's piece starts at
    /// column 0 ([`GridModel::edge_seam`]): the rows read as one line. That is what a wrap draws, and also what a
    /// program draws when it fills a row and moves to the next itself; the wrap flag isn't consulted, because the user
    /// can't tell the two apart and reads `git` at the edge above `hub.com/login` as `github.com/login`.
    Soft,
    /// The program continued the hyperlink on a new row itself. It separates or joins depending on what follows.
    Hard,
    /// Like `Hard`, but unseen text with this destination lies between the two rows' pieces. It always separates: the
    /// user saw a gap there, so no reading of the label may stitch the pieces into one address.
    Break,
}

/// A resolved row keeps its stretches separate for the ambiguous-label judgment (R-QFVNG).
#[derive(Debug, PartialEq, Eq)]
struct LabelRow {
    stretches: Vec<Stretch>,
    /// Compare the actual hidden text as well as its location. Replacing one concealed character with
    /// another can leave the warning unchanged while invalidating a press (R-WESKB). Several independent
    /// stretches on one row can share the same hidden runs, which never enter the displayed text.
    hidden: Arc<[(u16, String)]>,
    /// Absent on the first row, including a lone stretch judged independently.
    seam_before: Option<RowSeam>,
}

/// The OSC 8 evidence underlying a hit, in reading order. A missing reading means the budget was
/// exceeded. In that case the hit ranges alone cannot distinguish the fallback from a complete link.
#[derive(Debug, PartialEq, Eq)]
pub struct OscLabel(Option<Vec<LabelRow>>);

impl OscLabel {
    /// Whether only the hit stretch could be retained (R-53NPC).
    pub fn over_budget(&self) -> bool {
        self.0.is_none()
    }
}

impl GridModel {
    /// Judge the snapshot that supplied the hit ranges. Callers revalidate against a fresh hit before
    /// opening, since the grid may have changed since this link was drawn.
    pub fn link_disclosure(&self, link: &TerminalLink) -> Option<LinkDisclosure> {
        let target = web_target(&link.uri, matches!(link.kind, LinkKind::Text))?;
        let warning = link.osc.as_ref().and_then(|label| verdict(label, &target));
        Some(LinkDisclosure::of(&target, warning))
    }

    /// Append one whole multi-row link, or one link per visible stretch on the queried row when
    /// the identity is confined to that row or exceeds the budget (R-53NPC). Lone stretches each
    /// get their own budget. On overflow the reading is absent and the evidence covers only the
    /// rows reached and their immediate neighbors, so it can depend on the starting row.
    pub(super) fn resolve_osc(
        &self,
        identities: &mut Identities<'_>,
        line: u64,
        key: &Link,
        found: &mut Vec<TerminalLink>,
    ) {
        let hovered = self.label_row(identities, line, key);
        let mut units = hovered.units();
        let mut rows = VecDeque::from([hovered]);
        let mut first = line;
        let mut last = line;
        let mut over = false;
        'walk: for up in [true, false] {
            let mut at = line;
            while let Some(next) = if up {
                at.checked_sub(1)
            } else {
                at.checked_add(1)
            } {
                if self.has_screen_break_after(at.min(next)) {
                    break;
                }
                let row = self.label_row(identities, next, key);
                if row.stretches.is_empty() {
                    break;
                }
                units += row.units();
                if rows.len() >= MAX_ROWS || units > MAX_UNITS {
                    over = true;
                    break 'walk;
                }
                if up {
                    rows.push_front(row);
                    first = next;
                } else {
                    rows.push_back(row);
                    last = next;
                }
                at = next;
            }
        }
        let emit = |ranges, reading: Option<Vec<LabelRow>>| {
            let rows = reading.as_deref().unwrap_or_default();
            TerminalLink {
                kind: LinkKind::Osc { id: key.id.clone() },
                uri: key.uri.clone(),
                ranges,
                evidence: (first.saturating_sub(1)..=last.saturating_add(1)).collect(),
                label: rows
                    .iter()
                    .flat_map(|row| &row.stretches)
                    .map(|s| s.text.as_str())
                    .collect(),
                unseen: rows.iter().any(|row| !row.hidden.is_empty()),
                osc: Some(Arc::new(OscLabel(reading))),
            }
        };
        if over || rows.len() == 1 {
            // On a lone row a large sibling can't spend this stretch's budget. Conversely a multi-row
            // overflow must warn even for a tiny piece at the very end of the link.
            let Some(row) = rows.remove((line - first) as usize) else {
                return;
            };
            for stretch in row.stretches {
                let ranges = vec![stretch.range];
                let reading =
                    (!over && stretch.text.encode_utf16().count() <= MAX_UNITS).then(|| {
                        vec![LabelRow {
                            stretches: vec![stretch],
                            hidden: row.hidden.clone(),
                            seam_before: None,
                        }]
                    });
                found.push(emit(ranges, reading));
            }
            return;
        }

        let mut rows: Vec<_> = rows.into();
        for index in 1..rows.len() {
            let above = &rows[index - 1];
            let below = &rows[index];
            let previous = &above.stretches[above.stretches.len() - 1].range;
            let next = &below.stretches[0].range;
            // edge_seam checks the grid geometry. Both pieces also have to own the runs at the seam,
            // or we'd join across unrelated text (possibly even a hidden suffix).
            let soft = next.start.col == 0
                && self.edge_seam(next.start.line).is_some_and(|index| {
                    self.selection_line(previous.start.line)
                        .is_some_and(|(_, row)| previous.end.col > row.runs[index].col)
                });
            rows[index].seam_before = Some(if soft {
                RowSeam::Soft
            } else if above.hidden.iter().any(|(col, _)| *col >= previous.end.col)
                || below.hidden.iter().any(|(col, _)| *col < next.start.col)
            {
                RowSeam::Break
            } else {
                RowSeam::Hard
            });
        }
        let ranges = rows
            .iter()
            .flat_map(|row| &row.stretches)
            .map(|s| s.range)
            .collect();
        found.push(emit(ranges, Some(rows)));
    }

    /// Merge adjacent runs of the same visible identity, clipping off wide-wrap padding. Unseen runs
    /// have no visible identity, so they contribute evidence by destination alone (R-F5PSM).
    fn label_row(&self, identities: &mut Identities<'_>, line: u64, key: &Link) -> LabelRow {
        let mut stretches: Vec<Stretch> = Vec::new();
        let mut hidden = Vec::new();
        if let Some((cols, row)) = self.selection_line(line) {
            let text_end = row.text_columns(cols);
            for (run, visible) in row.runs.iter().zip(identities.row(line)) {
                if run.col >= text_end {
                    break;
                }
                let end = (run.col + run.width).min(text_end);
                let text = if end < run.col + run.width && run.is_plain_flow() {
                    &run.text[..usize::from(end - run.col)]
                } else {
                    &run.text
                };
                if visible.as_deref() == Some(key) {
                    if let Some(last) = stretches.last_mut().filter(|s| s.range.end.col == run.col)
                    {
                        last.range.end.col = end;
                        last.text.push_str(text);
                    } else {
                        stretches.push(Stretch {
                            range: Selection::new(
                                Position { line, col: run.col },
                                Position { line, col: end },
                                SelectionMode::Linear,
                            ),
                            text: text.into(),
                        });
                    }
                } else if run.link.as_ref().is_some_and(|link| link.uri == key.uri)
                    && self.hides_ink(run)
                {
                    hidden.push((run.col, text.to_owned()));
                }
            }
        }
        LabelRow {
            stretches,
            hidden: hidden.into(),
            seam_before: None,
        }
    }
}

impl LabelRow {
    /// Sum the visible pieces only. Artificial separators for display don't spend the text budget.
    fn units(&self) -> usize {
        self.stretches
            .iter()
            .map(|s| s.text.encode_utf16().count())
            .sum()
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The verdict
// ---------------------------------------------------------------------------------------------------------------------

/// The warning a label earns against a web destination, `None` for the ordinary display.
///
/// - Over budget: incomplete, with no text.
/// - A label on several rows, one of which shows it in more than one stretch: the stretches can't be put back into one
///   text, so each is scanned alone, and the label is incomplete when any of them mentions an address, or when unseen
///   text with its destination is on its rows. A gap between stretches is how a program hides part of a label from the
///   comparison, so the warning stays even when each piece on its own names the destination.
/// - Otherwise the label is complete. A one-row label with several stretches is the hovered stretch alone: each is its
///   own label, as the old client had it. It mismatches when it does with its hard seams read as [`separates`] says
///   and also with every hard seam joined; the reason is the first reading's.
///
/// Every in-budget label adds hidden when unseen text with its destination is on one of its rows.
fn verdict(label: &OscLabel, target: &Url) -> Option<LinkWarning> {
    let Some(rows) = &label.0 else {
        return Some(incomplete("", false));
    };
    let hidden = rows.iter().any(|row| !row.hidden.is_empty());
    if rows.len() > 1 && rows.iter().any(|row| row.stretches.len() > 1) {
        let mentions = rows.iter().flat_map(|row| &row.stretches).any(|stretch| {
            !link_claims::addresses(&[RowText::first(&stretch.text)], &[]).is_empty()
        });
        if !mentions && !hidden {
            return None;
        }
        // For display only: each row's stretches spaced apart, its seams read as for a complete label.
        let texts: Vec<String> = rows
            .iter()
            .map(|row| {
                let texts: Vec<&str> = row
                    .stretches
                    .iter()
                    .map(|stretch| stretch.text.as_str())
                    .collect();
                texts.join(" ")
            })
            .collect();
        let pieces: Vec<(&str, Option<RowSeam>)> = texts
            .iter()
            .zip(rows)
            .map(|(text, row)| (text.as_str(), row.seam_before))
            .collect();
        Some(incomplete(&read_seams(&pieces).label, hidden))
    } else {
        let pieces: Vec<_> = rows
            .iter()
            .map(|row| (row.stretches[0].text.as_str(), row.seam_before))
            .collect();
        judge_complete(&pieces, target, hidden)
    }
}

/// Ambiguous stretches can still be quoted. Over budget, both readers pass an empty label because a
/// prefix could leave out the address that matters.
fn incomplete(shown: &str, hidden: bool) -> LinkWarning {
    let mut reasons = vec![WarningReason::Incomplete];
    if hidden {
        reasons.push(WarningReason::Hidden);
    }
    LinkWarning {
        reasons,
        label: shortened(shown.trim_matches(is_js_space)),
        address: None,
        address_parsed: None,
        more: 0,
    }
}

/// A label's rows with the two readings of their hard seams, and the text the hover shows for it.
struct Seams<'a> {
    rows: Vec<RowText<'a>>,
    /// Per hard seam, in order: whether it separates in the first reading ([`separates`], or a break).
    separate: Vec<bool>,
    /// Per hard seam: whether it separates with every hard seam joined (only a break does).
    joined: Vec<bool>,
    /// The rows with each separating seam as a space and each joining one as nothing.
    label: String,
}

/// Read a label's seams, one piece per row with the seam before it.
fn read_seams<'a>(pieces: &[(&'a str, Option<RowSeam>)]) -> Seams<'a> {
    let rows: Vec<RowText<'a>> = pieces
        .iter()
        .map(|&(text, seam)| RowText {
            text,
            seam_before: seam.map(|seam| match seam {
                RowSeam::Soft => Seam::Soft,
                RowSeam::Hard | RowSeam::Break => Seam::Hard,
            }),
        })
        .collect();
    let mut separate = Vec::new();
    let mut joined = Vec::new();
    let mut label = String::new();
    for (index, &(text, seam)) in pieces.iter().enumerate() {
        let cut = match seam {
            None | Some(RowSeam::Soft) => None,
            Some(RowSeam::Break) => Some((true, true)),
            Some(RowSeam::Hard) => Some((separates(&rows[index..]), false)),
        };
        if let Some((per_seam, all_joined)) = cut {
            separate.push(per_seam);
            joined.push(all_joined);
            if per_seam {
                label.push(' ');
            }
        }
        label.push_str(text);
    }
    Seams {
        rows,
        separate,
        joined,
        label,
    }
}

/// A Markdown label has just one piece. A terminal label can have several, with a seam before each
/// continuation. Both quote the first mismatch and count the rest only if both readings disagree with the target.
fn judge_complete(
    pieces: &[(&str, Option<RowSeam>)],
    target: &Url,
    hidden: bool,
) -> Option<LinkWarning> {
    let Seams {
        rows,
        separate,
        joined,
        label,
    } = read_seams(pieces);
    let judgement = link_claims::judge(&rows, &separate, target);
    let mut reasons = Vec::new();
    let mismatch = judgement.first_mismatch.filter(|_| {
        // Joining every hard seam can only turn a mismatch into a match when some seam separated.
        separate == joined
            || link_claims::judge(&rows, &joined, target)
                .first_mismatch
                .is_some()
    });
    let mut address = None;
    let mut address_parsed = None;
    let mut more = 0;
    if let Some((index, kind)) = mismatch {
        let claim = &judgement.addresses[index];
        let range = if claim.trimmed.is_empty() {
            claim.span.clone()
        } else {
            claim.trimmed.clone()
        };
        reasons.push(kind.into());
        address = Some(shortened(&link_claims::label_text(&rows)[range]));
        address_parsed = judgement.first_mismatch_url;
        more = judgement.mismatches - 1;
    }
    if hidden {
        reasons.push(WarningReason::Hidden);
    }
    (!reasons.is_empty()).then(|| LinkWarning {
        reasons,
        label: shortened(label.trim_matches(is_js_space)),
        address,
        address_parsed,
        more,
    })
}

/// Whether the hard seam before `rows[0]` separates like whitespace: the segment after it (its rows up to the next hard
/// seam, soft-joined) mentions an address with no letter before it in the segment.
///
/// That is how a program that prints an address on a row of its own reads (`Preview` above `https://github.com/`, or a
/// numbered `1.https://…`), and joining would glue the word before into the scheme. A segment that starts with anything
/// else continues the row before it (`github.` above `com/login`, `https://github.com/a` above `/b`), so the seam joins
/// and a host or path split over rows is judged whole.
fn separates(rows: &[RowText<'_>]) -> bool {
    let mut segment = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        if index > 0 && row.seam_before != Some(Seam::Soft) {
            break;
        }
        segment.push(RowText::first(row.text));
        if index > 0 {
            segment[index].seam_before = Some(Seam::Soft);
        }
    }
    let Some(address) = link_claims::addresses(&segment, &[]).into_iter().next() else {
        return false;
    };
    !link_claims::label_text(&segment)[..address.span.start]
        .chars()
        .any(char::is_alphabetic)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// The mark is the one thing in the hover that points at a place, so it must cover exactly where the destination
    /// departs from what the text claimed: too little and the user doesn't see the host they're really going to, a
    /// range that runs backwards or splits a character can't be drawn at all. Spec: the mark is the target's part left
    /// after the longest common prefix, then the longest common suffix of what remains of the shorter string (so the
    /// two never overlap); it is `None` when that part is empty, also when the claim is longer than the target; and a
    /// non-ASCII difference is marked whole.
    #[test]
    fn the_difference_is_the_targets_middle_between_a_common_prefix_and_suffix() {
        for (claimed, target, marked) in [
            (
                "https://github.com/login",
                "https://evil.test/login",
                Some("evil.test"),
            ),
            ("http://example.test/", "https://example.test/", Some("s")),
            (
                "https://example.test/",
                "https://example.test/?q",
                Some("?q"),
            ),
            ("https://a.test/xx", "https://a.test/xxx", Some("x")),
            ("https://a.test/abc", "https://a.test/abcabc", Some("abc")),
            ("https://x.test/", "https://y.test/", Some("y")),
            ("https://x.test/é", "https://x.test/è", Some("è")),
            ("https://example.test/a", "https://example.test/a", None),
            ("https://example.test/a/b", "https://example.test/a", None),
            ("https://a.test/abcabc", "https://a.test/abc", None),
        ] {
            // Slicing also proves the range lies on character boundaries inside the target.
            assert_eq!(
                differing_middle(claimed, target).map(|range| &target[range]),
                marked,
                "{claimed} against {target}"
            );
        }
    }

    /// The exceptions to the pinned oracle's safety check, `tests/fixtures/links-oracle-exceptions.json`, after checking
    /// the whole file: every entry has a known kind, a key and a rule, and no key appears twice. Returns the `policy`
    /// entries' keys as `(text, uri)`.
    fn policy_exceptions() -> BTreeSet<(String, String)> {
        let file: serde_json::Value = serde_json::from_str(include_str!(
            "../tests/fixtures/links-oracle-exceptions.json"
        ))
        .unwrap();
        let mut seen = BTreeSet::new();
        let mut policy = BTreeSet::new();
        for entry in file["exceptions"].as_array().unwrap() {
            let kind = entry["kind"].as_str().unwrap();
            assert!(
                matches!(kind, "policy" | "grid"),
                "unknown exception kind: {entry}"
            );
            assert!(
                entry["rule"].as_str().is_some_and(|rule| !rule.is_empty()),
                "an exception names the behavior that explains it: {entry}"
            );
            assert!(
                seen.insert((kind.to_owned(), entry["key"].to_string())),
                "duplicate exception: {entry}"
            );
            if kind == "policy" {
                policy.insert((
                    entry["key"]["text"].as_str().unwrap().to_owned(),
                    entry["key"]["uri"].as_str().unwrap().to_owned(),
                ));
            }
        }
        policy
    }

    /// The old web client's recorded answers no longer bind the warning (CONTRACT/terminal-links.md replaced its
    /// address-shape rule), but they still guard one direction: a label the old client warned on, whose destination is a
    /// web address, must still warn, unless a checked-in exception names the behavior that makes it quiet. Answers it
    /// was quiet on are not asserted; the address tables in `link_claims/tests.rs` are the quiet side's specification.
    /// Every non-web destination must be one the warning never looks at, and their count is pinned so a change to
    /// `web_target` can't quietly move cases out of the check. The presentation half (escaping, shortening, parsed
    /// targets and hosts) still binds exactly. The generator verified both source hashes first.
    #[test]
    fn pinned_disclosure_policy_oracle() {
        let oracle: serde_json::Value =
            serde_json::from_str(include_str!("../tests/fixtures/links-oracle.json")).unwrap();
        let exceptions = policy_exceptions();
        let mut used = BTreeSet::new();
        let mut quiet = Vec::new();
        let mut not_web = 0;
        for case in oracle["policy"].as_array().unwrap() {
            let text = case["text"].as_str().unwrap();
            let uri = case["uri"].as_str().unwrap();
            let Some(target) = web_target(uri, false) else {
                not_web += 1;
                continue;
            };
            if !case["mismatch"].as_bool().unwrap() {
                continue;
            }
            let warns = link_claims::judge(&[RowText::first(text)], &[], &target)
                .first_mismatch
                .is_some();
            let key = (text.to_owned(), uri.to_owned());
            if exceptions.contains(&key) {
                assert!(
                    !warns,
                    "an exception for a case that still warns: {text:?} -> {uri:?}"
                );
                used.insert(key);
            } else if !warns {
                quiet.push(key);
            }
        }
        assert!(quiet.is_empty(), "no longer warn: {quiet:#?}");
        assert_eq!(not_web, 414, "policy cases with a non-web destination");
        let unused: Vec<_> = exceptions.difference(&used).collect();
        assert!(unused.is_empty(), "unused policy exceptions: {unused:?}");
        for case in oracle["formats"].as_array().unwrap() {
            let text = case["text"].as_str().unwrap();
            assert_eq!(visible(text), case["visible"].as_str().unwrap());
            assert_eq!(shortened(text), case["shortened"].as_str().unwrap());
        }
        for case in oracle["targets"].as_array().unwrap() {
            let uri = case["uri"].as_str().unwrap();
            let parsed = Url::parse(uri).ok();
            assert_eq!(
                parsed.as_ref().map(|url| url.as_str()).unwrap_or(uri),
                case["displayed"].as_str().unwrap(),
                "{uri}"
            );
            assert_eq!(
                web_target(uri, true).is_some(),
                case["plain"].as_bool().unwrap(),
                "{uri}"
            );
            let host = parsed
                .as_ref()
                .filter(|url| url.host_str().is_some())
                .map(|url| &url[url::Position::BeforeHost..url::Position::AfterPort]);
            assert_eq!(host, case["host"].as_str(), "{uri}");
        }
    }
}
