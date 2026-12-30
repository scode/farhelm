//! The quick switcher: Cmd+K on a Mac, Ctrl+Shift+K on Linux, a dialog that finds any session by typing part of its
//! title, host or folder and opens the one the user picks.
//!
//! CONTRACT/desktop-chrome-and-ui.md (its quick switcher rules). Ported from the old app's `list/quick_switcher.rs` and
//! the `.quick-switcher-*` rules in its stylesheet at reference commit `24bc0580`; the old app's behavior is the
//! reference where the spec says less. Here's the TLDR of its rules:
//!
//! - **Opening.** The shortcut opens it from anywhere on the page, a focused terminal included (the main view handles
//!   the action on its ground, and the chord's `TERMINAL_KEYS` row keeps it from the program). It does nothing, though
//!   the key is still taken, while any dialog or menu is open, while the window is inert, and before the helm's
//!   preferences have arrived with the snapshot, which stands in for R-WTM2M's "before preferences load".
//! - **One read per opening.** Opening sends one `GET /api/sessions?sort=activity` with no filter, because the
//!   switcher searches every host whatever the sidebar shows, and matches locally over that snapshot as the user
//!   types. The snapshot does not follow pushed changes while the switcher is open, as the old one did not, except that
//!   a pick of a session found gone takes its row out ("Picking a session that is gone", below). The host registry does:
//!   the host marks and the names of the sessions' hosts are read from the store, so a push can change which sessions
//!   match, and the selected row is held through it ([`QuickSwitcher::held`]). Each opening is a
//!   switcher of its own, and its read's reply holds it only weakly, so a reply that arrives after its switcher closed
//!   reaches nobody, and never a switcher opened since. The read is a plain command, not an operation: nothing waits
//!   on it but this dialog. Until it answers the switcher says "Loading sessions…" and Enter picks nothing; a refusal
//!   says "Couldn't load sessions:" and the helm's words. Only a complete, empty reply says "No sessions yet".
//! - **Matching.** Every word has to match somewhere in the session (R-Z5PDW). A colon adds the row's
//!   `host:folder` as a searchable value, so pasting the destination works too. Plain words search the folder
//!   as shown. Searching the hidden home prefix as well would make "home" find almost every session on Linux.
//!   A slash at the start of the word or just after its first colon opts into the full path (R-6HPXC).
//!   [`ranked`] uses the title first for each word. It keeps the helm's activity order among equal matches.
//! - **Marks.** Each word marks its best occurrence in each matching value, even when another value decided
//!   the row's rank. All matching is on raw characters. Only at drawing time do we translate their positions
//!   to the escaped spelling, leaving escapes and hidden characters unmarked (R-5Z8ZW).
//! - **Session rows.** The harness mark leads two lines, the title and the mono `host:path`. The right-hand slots hold
//!   the host mark, status and age, keeping long paths away from the marks. The host mark comes from the registry as
//!   drawn because the session read carries only the host's id and name. The label of a session's own sandbox or
//!   container comes from there too. An unplaced host keeps its name and leaves the
//!   mark slot empty. Long paths keep the folder at the end. Hover help gives the host and full path alongside the
//!   agent's name, ended details and full activity stamp (R-KBCWJ).
//! - **Choosing.** The first match is selected after every edit; Up and Down move the selection, stopping at both
//!   ends, and scroll it into view. Browsing results keeps focus in the search field. The rows are not focusable
//!   ([`OptionRow`]), and the field hands Up and Down over rather than moving its caret ([`TextInput::on_vertical`]).
//!   If a session disappears, keep its place for the arrows but leave Enter with no target (R-4F4BY).
//!   Hover only paints. Enter picks the selected row and a click picks the clicked one.
//! - **New session named X.** While the trimmed query is not empty, a row pinned below the scrolling matches offers
//!   `New session named "X"` for the trimmed query (R-S1SXV; the old row's words, escaped as host text, and its hover
//!   help). A query that starts with `tl:`, in any case, offers no New row: R-3MAZA replaces sessions and the New row
//!   with templates there (below), so that a template search never names a session `tl:…`. It comes after the last
//!   match in arrow-key order. A fresh search with no matches selects it, even after a failed read. The arrows cannot
//!   reach it and Enter picks nothing while the read is loading (the old switcher had no selection at all until the
//!   reply). A click picks it even then, as the old row's did. Picking it closes the switcher first, since New refuses
//!   while any dialog is open, which returns focus to the switcher's opener; New then opens with that name
//!   ([`super::open_new`]) and takes the opener as its own, so closing New returns focus to where it was before the
//!   switcher opened. While New is unavailable, so is the row ("While the launcher is busy", below).
//! - **Picking.** A pick closes the switcher, then opens the session through the list's own [`selection::switch_to`],
//!   the user's own switch, so it is selected, remembered with the helm (and, when it reads as waiting, the helm hears
//!   the user attended to it) and its terminal takes focus, the already open session's included
//!   (R-CAC7H: "Choosing a session, including the one already selected, focuses its terminal"). It closes first because
//!   a terminal never takes focus from inside a layer ([`crate::focus::choose_terminal`]). A pick goes ahead while a
//!   session action is pending; nothing here asks the operation store. Once the session is open, the session list
//!   returns from the Hosts panel to Sessions and, if its host or status filter hides the pick, resets both to All
//!   (`SessionList::picked_from_switcher`; R-N0X7F: "Opening a session hidden by the host choice or status filter
//!   resets both to All once the open is accepted", and R-84SW3: "All or a host avatar returns to Sessions, as does an
//!   accepted quick-switcher pick").
//! - **Picking a session that is gone.** The snapshot can list a session deleted since it was read. When the pushed
//!   listing proves that ([`session::proven_gone`]), the pick opens nothing: the switcher stays, says "That session is
//!   no longer available" under the field and drops the row (R-WEFH2). Going ahead would close the switcher, reset the
//!   filters for a session nobody can open, and leave the list to select some other one. Only a complete, unfiltered
//!   listing is proof. Under a filter, past the listing cap or after a failed read such a pick still goes ahead, an
//!   accepted gap: asking the helm first would slow down every pick for a rare race. A session created just before the
//!   snapshot is not refused by mistake, because the helm sends its pending changes before it answers a read
//!   (R-6XCCZ), so the pushed listing is at least as new as the snapshot.
//! - **Closing.** Escape, Close and a press on the backdrop close it and return focus to what held it when it opened
//!   ([`ReturnTo::Opener`]). The veil takes that press, so it never also reaches the row or terminal under it.
//! - **Templates.** A query that starts with `tl:` in any ASCII case ([`template_rows::template_query`]) turns the
//!   card into the templates section: "Templates" for the heading, the templates whose names hold the rest of the
//!   query in the helm's order ([`template_rows::rows`], the launcher's own template search) in place of the
//!   sessions, and no New or Quick launch row. Each row draws the mark, name and summary. No match says
//!   "No templates match". An empty catalog says "No templates yet" and offers **Open Templates** (R-WWYEG).
//!   A failed read says "Couldn't load templates:" and the helm's words in place of the rows. The templates are
//!   pushed state, read from the store on every frame, so they need no read of their own: the section works while
//!   the session read is loading or after it failed (R-08XQZ: "After a failed session read, the switcher's New row and
//!   template search remain usable"). For the same reason the rows can change while the user looks at them, so the
//!   choice is a template's name rather than a row's place, by the rule both template lists share
//!   ([`QuickSwitcher::chosen`]; R-WN9TW). A chosen session is held by its id for the same reason
//!   ([`QuickSwitcher::held`]). A pick closes the switcher, then hands the name to
//!   [`template_rows::pick_from_switcher`], which opens New with the template applied and never launches; it does
//!   nothing while a dialog holds the keyboard, hence the order. A pick that opened New returns the list from the Hosts
//!   panel, as the New row's does, since both are New handoffs.
//! - **Quick launch.** With nothing typed, a row pinned below the matches offers "Quick launch: " and the ⚡ template's
//!   name, or "Mark a template" ([`template_rows::quick_launch_row_target`]), with the ⚡ chord beside it. The name is
//!   read once per frame and handed to the pick, so the row starts the template it names even if ⚡ has just moved. It
//!   is placed and reached as the New row is (the two never show together): after the last match in arrow-key order, so
//!   the first recent session starts selected. Quick launch is unreachable while loading and selected after a failed read. A
//!   pick closes the switcher, then runs [`template_rows::quick_launch_from_switcher`], the ⚡ chord's own path unless
//!   the mark has changed since the frame: it launches unseen, opens New for a template that needs more choices, or
//!   opens Templates to mark one. A launch it started or a New it opened returns the list from the Hosts panel, as the
//!   old switcher's did (its quick launch went through the list's `open_new`, which hid the panel); Templates opened to
//!   mark one leaves the panel shown.
//! - **While the launcher is busy.** A quick launch being prepared, a launch waiting for its reply and a host change in
//!   flight each make New unavailable everywhere ([`menu::launcher_wait`]). The New, Quick launch and template rows are
//!   then drawn unavailable too, in both modes, with that wait as their hover help, and a click on one does nothing.
//!   Enter on one keeps the dialog open with its text and says the wait under the field
//!   ([`QuickSwitcher::refuse_while_busy`]; R-SETXJ): closing would look as though the launch had started, and would
//!   lose what was typed. Session rows stay usable. Because a refused Enter leaves the dialog open, an auto-repeat of a
//!   held Enter picks nothing (R-4F4BY).
//! - **Hints.** The empty field shows examples for the mode's commands. The footer keeps navigation, Enter and Escape
//!   in view while the results scroll.
//! - **The template list (Cmd+J).** The same dialog in its templates-only mode ([`Mode::Templates`]; R-2F5EB), as the
//!   old app's `SwitcherMode::Templates` was: opened by its own chord under the same refusals and one more, any
//!   launcher held out of sight ([`open`] says which), with the same focus, Escape and outside-press rules, and named
//!   "Template launcher". It sends no session read and shows no session, New or Quick launch row: the whole query, with
//!   no prefix, filters templates as `tl:` does. Rows add the template's ⚡ mark and number-key chip when assigned, and
//!   an "opens New" tag when the launch kind still needs a choice. A template named exactly the trimmed query
//!   (case-sensitively) wins the first choice after opening or editing. A later exact match cannot take
//!   Enter from the chosen template (R-PZRJ5). The `tl:` section has no such
//!   preference. The selection is kept as a template's name, as there; it matters more here, where a pick launches
//!   unseen. What is drawn selected is latched on every frame that lists templates, so a push that adds or
//!   removes a row never moves the choice to another template, a chosen template that goes stays chosen, drawn on no
//!   row, and the choice outlives a moment in which the templates cannot be read
//!   ([`QuickSwitcher::chosen`]). A pick closes the list, then quick launches the chosen name through
//!   [`template_rows::launch_from_list`]: it starts unseen, or opens New with the template applied when it needs more
//!   choices, or with a refusal when no template has that name any more (R-CD1K3: "a name gone from the catalog shows a
//!   preparation error in New"), even when the catalog is now empty. With nothing chosen, Enter in the field does
//!   nothing.
//!
//! The shared frame supplies the field and Close in its control header and the key strip in its footer. The top
//! placement caps the card once, and the result scroll absorbs the cap while the field and pinned row stay reachable.

#[cfg(test)]
mod template_list_tests;
#[cfg(test)]
mod tests;

use farhelm_helm_client::{ApiPath, Collections};
use farhelm_proto::ui_channel::{SessionList, SessionRow};
use gpui::{
    AnyElement, App, AppContext as _, ClickEvent, Context, FontWeight, HighlightStyle,
    InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Render, ScrollHandle,
    SharedString, StatefulInteractiveElement as _, Styled as _, Subscription, WeakEntity, Window,
    div, px,
};

use super::environment;
use super::menu::{self, AgentName};
use super::row_marks::{self, HelpPlace, HostMark};
use super::selection;
use super::status::{self, Badge};
use crate::assets::Icon;
use crate::components::{
    Button, DialogFrame, HoverHelp, OptionRow, Role, TextInput, TextInputEvent, TextInputState,
    Tier as ButtonTier, Vertical, chips_and_words, command_field, command_glyph,
    command_heading_with_count, command_icon_tile, command_row_content, key_chip,
};
use crate::focus::{Mark, ReturnTo};
use crate::host_text::{self, HostSentence, HostText};
use crate::launcher::entry;
use crate::layers::{self, Dialog, DialogPlacement, LayerId};
use crate::session;
use crate::templates::rows::{self as template_rows, Row as TemplateRow};
use crate::templates::summary;
use crate::templates::{self, QUICK_LAUNCH_SHORTCUT_NAME};
use crate::theme::{self, Palette, metrics};
use crate::{actions, assets, operations, ticker};

// ---- Layout ----------------------------------------------------------------------------------------------------------

/// Align the body with the frame's heading and footer. The body owns padding so only the results scroll.
const BODY_PAD: Pixels = px(20.);
const BODY_GAP: Pixels = px(6.);

/// A result row's host mark id prefix; the session's key follows it, then [`row_marks::host_mark`]'s own `-host`
/// (`quick-switcher-session-<key>-host`). Not the row's own prefix, so that every id starting with
/// `quick-switcher-row-` still names a row, as the tests find rows by it.
const HOST_MARK_ID_PREFIX: &str = "quick-switcher-session-";

/// The words of the cap notice, shown when the helm's listing cap cut the snapshot.
pub(crate) const CAP_NOTICE: &str =
    "Only the most recently active sessions were searched (session list limit reached).";

/// The New row's element id (the old `.quick-switcher-new`).
pub(crate) const NEW_ROW_ID: &str = "quick-switcher-new";

/// The New row's hover help, the old row's `data-tooltip`.
pub(crate) const NEW_ROW_HELP: &str = "Open the session launcher with this name (won't start yet)";

/// The Quick launch row's element id (the old `.quick-switcher-quick-launch`).
pub(crate) const QUICK_ROW_ID: &str = "quick-switcher-quick-launch";

/// The Quick launch row's hover help, the old row's `data-tooltip`.
pub(crate) const QUICK_ROW_HELP: &str =
    "Quick launch: start the marked template directly, or open Templates to mark one";

/// A template row's element id prefix (the old `.quick-switcher-template`); the template's name follows it.
pub(crate) const TEMPLATE_ROW_ID: &str = "quick-switcher-template-";

/// A template row's hover help, the old section's `data-tooltip`.
pub(crate) const TEMPLATE_ROW_HELP: &str =
    "Open the session launcher with this template (won't start yet)";

/// The template list's help for a row whose saved choices can start a session. Partial templates use New's help.
pub(crate) const TEMPLATE_LIST_ROW_HELP: &str = "Start a session from this template";

// ---- Matching -----------------------------------------------------------------------------------------------------------

/// Where `query` occurs in `text` as a case-insensitive subsequence, as the original characters' indices; `None` when
/// it does not. This is the old matcher unchanged. It decides which values match at all, and it is the
/// [`Tier::Scattered`] alignment that marks a value no better tier found.
///
/// Both sides are compared through `char::to_lowercase`, which is lowercase mapping, not full case folding or
/// Unicode normalization. Each query character takes the first matching character after the previous one (leftmost,
/// greedy), so of several alignments the earliest wins. A character that lowercases to several (`İ` becomes `i` and a
/// combining dot) is listed once. An empty query matches everything, at no positions.
pub(crate) fn matching_positions(text: &str, query: &str) -> Option<Vec<usize>> {
    let mut folded = text
        .chars()
        .enumerate()
        .flat_map(|(index, ch)| ch.to_lowercase().map(move |ch| (index, ch)));
    let mut positions = Vec::new();
    for wanted in query.chars().flat_map(char::to_lowercase) {
        let (index, _) = folded.find(|(_, ch)| *ch == wanted)?;
        if positions.last() != Some(&index) {
            positions.push(index);
        }
    }
    Some(positions)
}

/// How well a query matched one value, best first. This is the order rows take within a group ([`ranked`]), so the
/// derived `Ord` is load-bearing: `WordStart < Substring < Scattered`.
///
/// Every value a query matches at all is in one of these tiers, because an unbroken occurrence is also a subsequence.
/// The tiers only reorder what [`matching_positions`] already found; they never add or drop a match.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Tier {
    /// The query occurs unbroken starting at a word start: the start of the value, or right after a character that is
    /// not a letter or digit (`char::is_alphanumeric`). There are no camelCase boundaries, so `factor` does not start
    /// a word in `refactorTool` and `tool` does not either. The rule is taken literally for characters that are
    /// neither: a combining accent written as its own character (`e` followed by U+0301) is not a letter, so `bar`
    /// starts a word in such a `cafébar`, and a query starting with punctuation (`/api`) matches `/work/api` only as a
    /// substring, because the `k` before its `/` is a letter.
    WordStart,
    /// The query occurs unbroken somewhere, but never at a word start.
    Substring,
    /// The query's characters occur in order with gaps, and nowhere unbroken.
    Scattered,
}

impl Tier {
    /// The tiers in the order a value is tried against them, best first.
    const BEST_FIRST: [Tier; 3] = [Tier::WordStart, Tier::Substring, Tier::Scattered];
}

/// Where `query` occurs in `text` the way `tier` asks, as the original characters' indices; `None` when it does not.
///
/// The unbroken tiers take the first (leftmost) occurrence that qualifies. For [`Tier::Substring`] any unbroken
/// occurrence qualifies, including a word-start one. [`Tier::Scattered`] is [`matching_positions`]. Comparison is the same
/// lowercase mapping as there, over the same sequence of lowered characters: an occurrence may begin or end partway
/// through a character that lowercases to several, and its positions are the original characters it touches, each
/// listed once. An empty query matches at no positions in every tier.
fn find(text: &str, query: &str, tier: Tier) -> Option<Vec<usize>> {
    if tier == Tier::Scattered {
        return matching_positions(text, query);
    }
    let wanted: Vec<char> = query.chars().flat_map(char::to_lowercase).collect();
    if wanted.is_empty() {
        // `windows(0)` would panic. An empty query matches at no positions.
        return Some(Vec::new());
    }
    let chars: Vec<char> = text.chars().collect();
    let folded: Vec<(usize, char)> = chars
        .iter()
        .enumerate()
        .flat_map(|(index, ch)| ch.to_lowercase().map(move |ch| (index, ch)))
        .collect();
    // A word start is judged on the original characters, not the lowered ones: in `İx` the character before `x` is
    // `İ`, a letter, even though the last lowered character is a combining dot, which is not. An occurrence that
    // begins partway through a character's lowering starts no word, since its first character is not one the user
    // can see on its own.
    let starts_word = |start: usize| {
        let index = folded[start].0;
        let begins_its_character = start == 0 || folded[start - 1].0 != index;
        begins_its_character && (index == 0 || !chars[index - 1].is_alphanumeric())
    };
    folded
        .windows(wanted.len())
        .enumerate()
        .find(|(start, window)| {
            window.iter().map(|(_, ch)| *ch).eq(wanted.iter().copied())
                && (tier == Tier::Substring || starts_word(*start))
        })
        .map(|(_, window)| {
            let mut positions: Vec<usize> = window.iter().map(|(index, _)| *index).collect();
            positions.dedup();
            positions
        })
}

/// The best tier `query` reaches in `text`, with the occurrence that earned it: the first word-start occurrence,
/// otherwise the first unbroken one, otherwise the leftmost scattered alignment. `None` when `query` does not match
/// `text` at all.
fn best_match(text: &str, query: &str) -> Option<(Tier, Vec<usize>)> {
    Tier::BEST_FIRST
        .into_iter()
        .find_map(|tier| find(text, query, tier).map(|positions| (tier, positions)))
}

/// Project the union of the words' raw character indices onto the spelling [`HostText::from_host`] draws.
/// Searching the escaped spelling again could pick a different occurrence, even one inside an escape.
fn mark_positions(raw: &str, shown: &str, mut positions: Vec<usize>) -> Vec<usize> {
    positions.sort_unstable();
    positions.dedup();
    if raw == shown || positions.is_empty() {
        return positions;
    }
    let mut wanted = positions.into_iter().peekable();
    let mut marks = Vec::new();
    let mut offset = 0;
    for (index, unit) in farhelm_proto::text::escaped_units(raw).enumerate() {
        let width = unit.chars().count();
        if wanted.next_if_eq(&index).is_some() && width == 1 {
            marks.push(offset);
        }
        offset += width;
    }
    marks
}

/// The row and the matcher must agree on the host label and on which part of the folder is visible.
/// Only the two display values go into the row. The other spellings are for search alone.
struct Destination<'a> {
    host: HostText,
    replaced: Option<&'a str>,
    folder: String,
    full: &'a str,
}

/// Indices in the two visible values, before escaping. A joined match contributes to both.
#[derive(Default)]
struct Marks {
    host: Vec<usize>,
    folder: Vec<usize>,
}

impl<'a> Destination<'a> {
    /// A sandbox or container label replaces a name someone might have copied from the provider's console.
    /// Keep that name searchable too, including for a pasted destination (R-6HPXC).
    fn of(row: &'a SessionRow, collections: Option<&Collections>) -> Self {
        let host =
            environment::host_name(row, collections).unwrap_or_else(|| HostText::from_host(""));
        let replaced = collections
            .and_then(|store| environment::Environment::of(row, store))
            .map(|_| row.host_name.as_str());
        Self {
            host,
            replaced,
            folder: super::abbreviate_home(&row.info.cwd),
            full: &row.info.cwd,
        }
    }

    /// Split at the separator we inserted, even if the name itself contains a colon. Positions
    /// in a replaced name or in the home prefix don't have a corresponding character on screen.
    /// The suffix of a full path starts just after the tilde on screen.
    fn mark_path(
        &self,
        marks: &mut Marks,
        host: Option<&str>,
        folder: &str,
        positions: Vec<usize>,
    ) {
        let host_len = host.map_or(0, |name| name.chars().count());
        let start = host_len + usize::from(host.is_some());
        let (removed, kept_at) = if folder == self.folder {
            (0, 0)
        } else {
            (folder.chars().count() - self.folder.chars().count() + 1, 1)
        };
        for pos in positions {
            if pos < host_len && host == Some(self.host.raw()) {
                marks.host.push(pos);
            } else if pos >= start + removed {
                marks.folder.push(pos - start - removed + kept_at);
            }
        }
    }

    /// The best non-title tier for one word. Ranking needs only that tier. Drawing also wants the
    /// occurrence in each matching value, including when the title won the word.
    fn word(&self, word: &str, mut marks: Option<&mut Marks>) -> Option<Tier> {
        let mut best = None;
        let mut record = |tier: Tier| best = Some(best.map_or(tier, |old: Tier| old.min(tier)));
        if let Some((tier, indices)) = best_match(self.host.raw(), word) {
            record(tier);
            if let Some(marks) = &mut marks {
                marks.host.extend(indices);
            }
        }
        if let Some((tier, _)) = self.replaced.and_then(|name| best_match(name, word)) {
            record(tier);
        }

        // A colon adds a value to try. It doesn't stop a literal colon in a title, host or folder
        // from matching, and a word without one must never bridge the two fields.
        let joined = word.split_once(':');
        let full = self.full != self.folder
            && (word.starts_with('/') || joined.is_some_and(|(_, path)| path.starts_with('/')));
        let mut path_match = |host: Option<&str>| {
            let search = |folder: &str| match host {
                Some(name) => best_match(&format!("{name}:{folder}"), word),
                None => best_match(folder, word),
            };
            // min_by_key takes the first minimum, so an equally good visible occurrence wins.
            let Some((tier, positions, folder)) = std::iter::once(self.folder.as_str())
                .chain(full.then_some(self.full))
                .filter_map(|folder| {
                    search(folder).map(|(tier, positions)| (tier, positions, folder))
                })
                .min_by_key(|(tier, _, _)| *tier)
            else {
                return;
            };
            record(tier);
            if let Some(marks) = &mut marks {
                self.mark_path(marks, host, folder, positions);
            }
        };
        path_match(None);
        if joined.is_some() {
            path_match(Some(self.host.raw()));
            if let Some(name) = self.replaced {
                path_match(Some(name));
            }
        }
        best
    }

    /// Collect all the words' marks, including those in a destination that didn't decide the rank.
    fn marks(&self, query: &str) -> Marks {
        let mut marks = Marks::default();
        for word in query.split_whitespace() {
            self.word(word, Some(&mut marks));
        }
        marks
    }
}

/// Title matches use the same per-word occurrence rule as the host and folder, even when the
/// whole typed phrase breaks a ranking tie.
fn title_marks(title: &str, query: &str) -> Vec<usize> {
    query
        .split_whitespace()
        .filter_map(|word| best_match(title, word))
        .flat_map(|(_, indices)| indices)
        .collect()
}

/// Indices in switcher order (R-6HPXC). Titles matching all words come first, then those matching
/// some, then those matching none. Each word must match somewhere in the row.
/// Within each group the weakest word decides the tier, taking a title match even when another value
/// would have been better. A whole phrase in the title breaks ties only in the first group.
/// Stable sorting leaves all remaining ties, including an empty search, in the helm's activity order.
pub(crate) fn ranked(
    sessions: &[SessionRow],
    collections: Option<&Collections>,
    query: &str,
) -> Vec<usize> {
    #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    enum Group {
        All,
        Some,
        None,
    }
    let query = query.trim();
    if query.is_empty() {
        return (0..sessions.len()).collect();
    }
    let words: Vec<_> = query.split_whitespace().collect();
    let mut found = Vec::new();
    'session: for (index, row) in sessions.iter().enumerate() {
        let mut title_words = 0;
        let mut worst = Tier::WordStart;
        let mut destination = None;
        for &word in &words {
            let tier = if let Some((tier, _)) = best_match(&row.info.title, word) {
                title_words += 1;
                tier
            } else {
                let destination =
                    destination.get_or_insert_with(|| Destination::of(row, collections));
                let Some(tier) = destination.word(word, None) else {
                    continue 'session;
                };
                tier
            };
            worst = worst.max(tier);
        }
        let group = if title_words == words.len() {
            Group::All
        } else if title_words > 0 {
            Group::Some
        } else {
            Group::None
        };
        let phrase = group == Group::All
            && words.len() > 1
            && find(&row.info.title, query, Tier::Substring).is_some();
        found.push(((group, worst, !phrase), index));
    }
    found.sort_by_key(|(rank, _)| *rank);
    found.into_iter().map(|(_, index)| index).collect()
}

// ---- Opening ------------------------------------------------------------------------------------------------------------

/// Which list the dialog is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    /// The quick switcher (Cmd+K): sessions, the New or Quick launch row, and templates for a `tl:` query.
    Sessions,
    /// The template list (Cmd+J): templates only, filtered by the whole query, a pick starting the template (the module
    /// docs' "The template list").
    Templates,
}

/// The shortcuts ([`crate::actions::QuickSwitcher`] for the switcher, [`crate::actions::TemplateList`] for the template
/// list, as `mode` says): open the dialog on top of the window's page. The main view calls it for the action wherever
/// focus is, and the action is taken whatever this does, as `ONCE_PER_PRESS` requires. `list` is the window's session
/// list, which a pick asks to show what it opened.
///
/// Does nothing while a dialog or menu holds the keyboard (R-WTM2M: not "while another modal is open"; a popover that
/// never takes focus, such as a terminal link's destination display, is not a modal), while the window is inert, or
/// before the snapshot has brought the helm's preferences. For the template list R-4TAWW names the modals: "New, Clone,
/// Replace with and hidden quick-launch preparation". The first three are dialogs. The last is asked of the launcher
/// ([`entry::quick_launch_or_waiting_new`]), which refuses while a quick launch is being prepared or a launch the launcher
/// sent waits for its reply (R-BSNBS), as the old key listener's "preparing" context did. The same answer also refuses
/// during a host change in flight, which is new: the old list opened then and only its pick was refused. While a New
/// form waits for the user, the list stays closed too and the chord brings that form back, since every pick would
/// (R-G2CDR). None of this touches the switcher, which lists sessions whatever the launcher does.
pub(crate) fn open(
    list: WeakEntity<super::SessionList>,
    mode: Mode,
    window: &mut Window,
    cx: &mut App,
) {
    // A key pressed inside a layer reaches the main view's ground too, since the overlay is drawn inside it; this is
    // what keeps a second switcher from opening over the first, or over any other dialog or menu.
    if layers::focus_layer_open(window, cx) {
        return;
    }
    let Some(current) = session::connection(cx).and_then(|c| c.read(cx).session().cloned()) else {
        return;
    };
    if selection::preferences(current.read(cx).store().read(cx).collections()).is_none() {
        return;
    }
    // Asked last, because asking can bring a form back, which the refusals above come before.
    let launcher_held = match mode {
        Mode::Sessions => false,
        Mode::Templates => !entry::quick_launch_or_waiting_new(window, cx),
    };
    if launcher_held {
        return;
    }
    let mark = Mark::take(cx);
    let switcher = cx.new(|cx| QuickSwitcher::new(list, mode, window, cx));
    let start = switcher.read(cx).input.focus_handle(cx);
    // Near the window's top, and closed by a press on the backdrop, as the old switcher was: the layer manager's
    // placement for exactly this dialog. The press goes the way Escape goes, so focus returns to the opener.
    let Some(layer) = layers::open_dialog(
        Dialog {
            view: switcher.clone().into(),
            container: cx.focus_handle(),
            start,
            // The dialog has no single subject. It stays open when an individual result disappears.
            subject: None,
            // None, because the card itself never takes focus (below), so Enter on it could never be pressed.
            main_action: None,
            // The old switcher kept focus in its field whatever was clicked inside the card, rows included.
            keeps_focus_on_empty_click: true,
            returns_to: ReturnTo::Opener,
            on_dismiss: None,
            placement: DialogPlacement::Top,
            dismiss_on_outside_press: true,
        },
        &mark,
        window,
        cx,
    ) else {
        return;
    };
    switcher.update(cx, |switcher, _| switcher.layer = Some(layer));
    #[cfg(test)]
    layers::record_opened(&switcher, cx);
    match mode {
        Mode::Sessions => read_sessions(switcher.downgrade(), cx),
        // The template list lists no session, so it reads none; its read stays loading, unseen.
        Mode::Templates => {}
    }
}

/// Send the switcher's one read, `GET /api/sessions?sort=activity`, through the shared read helper
/// ([`operations::read`]), and hand the answer to `switcher` if it is still open. It is fetched although sessions are
/// pushed state, because the switcher searches every session in the helm's activity order up to the helm's listing
/// cap, which the pushed listing (filtered and sorted as the sidebar asks) does not hold. Failures use the helper's
/// wording. A staged capture rewrites this window's copy before it searches or draws the rows. Each opening makes a
/// switcher of its own and the reply holds it weakly, so a reply after close cannot reach a later opening. A reset
/// retires the UI session, which drops the wait, and closes every dialog, the switcher included.
fn read_sessions(switcher: WeakEntity<QuickSwitcher>, cx: &mut App) {
    let path =
        ApiPath::api(&["sessions"]).and_then(|path| path.with_query(&[("sort", "activity")]));
    let path = match path {
        Ok(path) => path,
        // The path is fixed, so this cannot happen; were it to, the switcher says so rather than loading forever.
        Err(error) => {
            let _ = switcher.update(cx, |switcher, cx| {
                switcher.answered(Read::Failed(HostText::from_host(error.to_string())), cx)
            });
            return;
        }
    };
    // The helper sends nothing without a UI session, and then never answers; `open` returned already in that case, in
    // this same update, so a switcher that exists always has its read on the way.
    operations::read::<SessionList>(path, "GET /api/sessions", cx, move |answer, cx| {
        let read = match answer {
            Ok(mut list) => {
                crate::agent_startup::stage_session_rows(&mut list.sessions, cx);
                Read::Loaded(list)
            }
            Err(reason) => Read::Failed(reason),
        };
        // A switcher that closed is gone, so the update fails and the reply is dropped.
        let _ = switcher.update(cx, |switcher, cx| switcher.answered(read, cx));
    });
}

// ---- The view -----------------------------------------------------------------------------------------------------------

/// Where the switcher's read stands.
enum Read {
    /// No reply yet: the switcher lists nothing and Enter picks nothing.
    Loading,
    /// The helm refused or the reply could not be read; the reason may quote a host, so it is host text.
    Failed(HostText),
    /// The listing the switcher searches until it closes. Pushed changes never touch it; only a pick that finds its
    /// session gone takes that row out ([`QuickSwitcher::pick`]).
    Loaded(SessionList),
}

/// Why a pick was refused with the dialog left open ([`QuickSwitcher::refused`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Refused {
    /// The launcher was busy. The words are the wait's own, read as each frame is drawn ([`menu::launcher_wait`]),
    /// since one wait can give way to another.
    LauncherBusy,
    /// The session was deleted since the switcher read its listing ([`SESSION_GONE`]). Its row has gone too, so the
    /// words are all that tells the user which way the press went.
    SessionGone,
}

/// Said after a pick of a session that no longer exists, in the words other refusals use for a choice that went away.
const SESSION_GONE: &str = "That session is no longer available";

/// The golden pictures start at the loaded view. Opening and replying through
/// the channel are covered by the switcher's interaction tests.
#[cfg(test)]
pub(crate) fn seed_golden_listing(list: serde_json::Value, cx: &mut App) {
    let switcher = layers::last_opened::<QuickSwitcher>(cx).expect("golden switcher opened");
    let list = serde_json::from_value(list).expect("golden listing decodes");
    switcher.update(cx, |switcher, cx| switcher.answered(Read::Loaded(list), cx));
}

/// Stage a query on the open field. This uses the same text state and result calculation as an edit in the app.
#[cfg(test)]
pub(crate) fn seed_golden_query(query: &str, window: &mut Window, cx: &mut App) {
    let switcher = layers::last_opened::<QuickSwitcher>(cx).expect("golden switcher opened");
    switcher.update(cx, |switcher, cx| {
        switcher.input.set_text(query.to_owned(), window, cx);
        cx.notify();
    });
}

/// The open switcher: its field, its read, which row is selected, and its layer.
///
/// Its rows, in arrow-key order, are the matches and then the New row (something typed) or the Quick launch row
/// (nothing typed); for a `tl:` query, and always in the template list, the templates alone ([`Rows`]).
pub(crate) struct QuickSwitcher {
    /// The window's session list, told about every pick so that it can show the session the pick opened.
    list: WeakEntity<super::SessionList>,
    /// The switcher or the template list, for the dialog's life.
    mode: Mode,
    /// The search field. Its text is the query; the switcher keeps no copy of it.
    input: TextInputState,
    read: Read,
    /// Which sessions preceded the highlight in the last matching order. The listing
    /// is a snapshot, so its indices are stable except when drop_gone removes a row.
    /// A position alone would skip a neighbor when one host takes several matches away.
    before: Vec<bool>,
    /// The session, New or Quick launch row the arrows moved to or a frame last drew selected, cleared by an edit. A
    /// pushed host registry can change which sessions match, and a pick of a session that is gone takes its row out;
    /// both shift positions. Holding the row itself keeps the highlight on it, so Enter never opens a session that slid
    /// into its place ([`QuickSwitcher::position`]).
    held: Option<Held>,
    /// Both template lists hold a name through pushes and failed reads. An edit or arrow
    /// chooses it directly. If the results arrive later, the first frame or Enter
    /// takes the choice, whichever comes first.
    choice: Option<String>,
    /// The template the Quick launch row last drew, by name, or `None` when it offered to mark one: what a pick of the
    /// row starts, by click or Enter. Latched on each frame, as [`QuickSwitcher::choice`] is.
    quick_name: Option<String>,
    /// Why the last pick did nothing, said under the field until the user edits the query, presses an arrow or picks
    /// again, or the reason is over. A refused pick leaves the dialog open, so without it the press would look lost.
    refused: Option<Refused>,
    /// The results list's scroll position, which follows the selected row.
    scroll: ScrollHandle,
    /// The running pulse's ticks, held exactly while the window is active and a listed row pulses, and worked out at
    /// the top of each frame, as the session list does.
    pulse: Option<ticker::Pulsing>,
    /// Use the shared clock while a session result has an age to show.
    clock: Option<ticker::Clock>,
    /// Set right after the layer opens; taken when the switcher closes itself, so it closes once.
    layer: Option<LayerId>,
    /// The field's events.
    _events: Subscription,
}

impl QuickSwitcher {
    /// A switcher for `list` in `mode`, loading, with an empty field and the first row selected.
    fn new(
        list: WeakEntity<super::SessionList>,
        mode: Mode,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let input = TextInputState::new(window, cx);
        let placeholder = match mode {
            Mode::Sessions => "Jump to a session, or type a name for a new one…",
            Mode::Templates => "Start a template…",
        };
        input.set_placeholder(placeholder, window, cx);
        let events = input.subscribe(window, cx, |switcher, event, window, cx| match event {
            TextInputEvent::Changed => switcher.edited(cx),
            TextInputEvent::Submitted { held: false } => switcher.pick_selected(window, cx),
            // A refused pick leaves the dialog open, so the repeats of the same press would go on trying, and start a
            // launch the moment the wait ended (R-4F4BY).
            TextInputEvent::Submitted { held: true } => {}
        });
        // The list opens with nothing typed, so its first template is chosen, as after an edit.
        let choice = match mode {
            Mode::Sessions => None,
            Mode::Templates => template_rows::rows("", cx)
                .ok()
                .and_then(|rows| rows.into_iter().next())
                .map(|row| row.name),
        };
        QuickSwitcher {
            list,
            mode,
            input,
            read: Read::Loading,
            before: Vec::new(),
            held: None,
            choice,
            quick_name: None,
            refused: None,
            scroll: ScrollHandle::new(),
            pulse: None,
            clock: None,
            layer: None,
            _events: events,
        }
    }

    /// The read answered.
    fn answered(&mut self, read: Read, cx: &mut Context<Self>) {
        self.read = read;
        cx.notify();
    }

    /// The matches for the field's text now, as indices into the listing; none until it has loaded.
    fn matches(&self, cx: &App) -> Vec<usize> {
        match &self.read {
            Read::Loaded(list) => {
                let store = session::current_store(cx);
                let collections = store.as_ref().map(|store| store.read(cx).collections());
                ranked(&list.sessions, collections, &self.input.text(cx))
            }
            Read::Loading | Read::Failed(_) => Vec::new(),
        }
    }

    /// The rows for the field's text now: the matches and whether the New or Quick launch row shows, or for a `tl:`
    /// query the templates alone, and with them which rows the arrows walk. The template list's rows are the templates
    /// the whole query finds, with the one named exactly the trimmed query, if any.
    fn rows(&self, cx: &App) -> Rows {
        let query = self.input.text(cx);
        let only_templates = |filter: &str, exact: Option<&str>| {
            let templates = template_rows::rows(filter, cx);
            let exact = exact.and_then(|name| {
                let rows = templates.as_ref().ok()?;
                rows.iter().position(|row| row.name == name)
            });
            Rows {
                matches: Vec::new(),
                new: false,
                quick: false,
                loading: false,
                exact,
                templates: Some(templates),
            }
        };
        match self.mode {
            Mode::Templates => return only_templates(&query, Some(query.trim())),
            Mode::Sessions => {}
        }
        if let Some(filter) = template_rows::template_query(&query) {
            return only_templates(filter, None);
        }
        Rows {
            matches: self.matches(cx),
            new: shows_new_row(&query),
            quick: query.trim().is_empty(),
            loading: matches!(self.read, Read::Loading),
            exact: None,
            templates: None,
        }
    }

    /// Only consult the exact match when choosing afresh. Even a missing name must
    /// survive a push so Enter can explain its disappearance (R-WN9TW).
    fn chosen(&self, rows: &Rows) -> Option<String> {
        let listed = rows.templates.as_ref()?.as_ref().ok()?;
        self.choice.clone().or_else(|| {
            listed
                .get(rows.exact.unwrap_or(0))
                .map(|row| row.name.clone())
        })
    }

    /// Resolve the identity against the current matches even for keys before repaint.
    /// A missing row leaves a gap, unlike the first search with no matches (R-GKGJR).
    fn position(&self, rows: &Rows) -> Option<usize> {
        match (&self.held, &self.read) {
            (Some(Held::Session(key)), Read::Loaded(listing)) => rows
                .matches
                .iter()
                .position(|&index| listing.sessions[index].info.id == *key),
            (Some(Held::Lost), _) => None,
            (Some(Held::New), _) if rows.new => Some(rows.matches.len()),
            (Some(Held::QuickLaunch), _) if rows.quick => Some(rows.matches.len()),
            _ => Some(0),
        }
    }

    /// Select the row at `position` of `rows`, which list no templates, and hold it ([`Self::held`]).
    fn hold(&mut self, position: usize, rows: &Rows) {
        self.before.clear();
        self.held = match (rows.selected(position), &self.read) {
            (Some(Selected::Session(index)), Read::Loaded(listing)) => {
                self.before.resize(listing.sessions.len(), false);
                for &earlier in &rows.matches[..position] {
                    self.before[earlier] = true;
                }
                Some(Held::Session(listing.sessions[index].info.id.clone()))
            }
            (Some(Selected::New), _) => Some(Held::New),
            (Some(Selected::QuickLaunch), _) => Some(Held::QuickLaunch),
            _ => None,
        };
    }

    /// Enter can arrive between the listing reply and its first frame. Hold the same
    /// target in both paths so even a refusal before that frame leaves no default.
    fn latch(&mut self, rows: &Rows) -> Option<Selected> {
        let Some(position) = self.position(rows) else {
            self.held = Some(Held::Lost);
            return None;
        };
        self.hold(position, rows);
        rows.selected(position)
    }

    /// The row drawn selected, if any: among sessions the one [`Self::position`] finds; among templates the row of the
    /// chosen one, so none while that template is gone.
    fn selection(&self, rows: &Rows) -> Option<Selected> {
        match &rows.templates {
            None => rows.selected(self.position(rows)?),
            Some(Err(_)) => None,
            Some(Ok(listed)) => {
                let name = self.chosen(rows)?;
                listed
                    .iter()
                    .position(|row| row.name == name)
                    .map(Selected::Template)
            }
        }
    }

    /// The user edited the query: the first match is selected again, or in the template list the template named
    /// exactly the query, else the first one listed, and shown. The choice among templates starts afresh even when they
    /// cannot be read now, so that none from an earlier query comes back with them.
    fn edited(&mut self, cx: &mut Context<Self>) {
        self.refused = None;
        self.held = None;
        let rows = self.rows(cx);
        if rows.templates.is_some() {
            self.choice = None;
            self.choice = self.chosen(&rows);
            if let Some(Selected::Template(position)) = self.selection(&rows) {
                self.scroll.scroll_to_item(position);
            }
        } else {
            self.hold(0, &rows);
            self.scroll.scroll_to_item(0);
        }
        cx.notify();
    }

    /// Up or Down in the field: move the selection one row, stopping at either end, and scroll it into view. With
    /// nothing the arrows can reach there is nothing to move. The New and Quick launch rows are pinned outside the
    /// scrolling list, so they are always in view and selecting one scrolls nothing.
    ///
    /// Among templates the arrows move from the chosen template's row, or to the first row while the chosen template is
    /// not listed, and choose the template they arrive at by name.
    fn step(&mut self, direction: Vertical, cx: &mut Context<Self>) {
        // An arrow answers a refusal even where it cannot move, as with one row.
        if self.refused.take().is_some() {
            cx.notify();
        }
        let rows = self.rows(cx);
        let count = rows.reachable();
        if count == 0 {
            return;
        }
        match &rows.templates {
            // Templates that cannot be read count no rows, so the check above has returned.
            Some(Err(_)) => return,
            Some(Ok(listed)) => {
                let next = match (self.selection(&rows), direction) {
                    (Some(Selected::Template(current)), Vertical::Up) => current.saturating_sub(1),
                    (Some(Selected::Template(current)), Vertical::Down) => {
                        (current + 1).min(count - 1)
                    }
                    _ => 0,
                };
                self.choice = Some(listed[next].name.clone());
                self.scroll.scroll_to_item(next);
            }
            None => {
                // The following row slides into the gap. Clamp after moving so Up from
                // a missing last row still reaches its predecessor.
                let next = match (self.position(&rows), direction) {
                    (Some(current), Vertical::Down) => current + 1,
                    (Some(current), Vertical::Up) => current.saturating_sub(1),
                    (None, direction) => {
                        let gap = rows
                            .matches
                            .iter()
                            .rposition(|&index| self.before[index])
                            .map_or(0, |prior| prior + 1);
                        match direction {
                            Vertical::Down => gap,
                            Vertical::Up => gap.saturating_sub(1),
                        }
                    }
                }
                .min(count - 1);
                self.hold(next, &rows);
                // The matches scroll; the New and Quick launch rows are pinned below them.
                if next < rows.matches.len() {
                    self.scroll.scroll_to_item(next);
                }
            }
        }
        cx.notify();
    }

    /// Enter: pick the selected row, if there is one. Nothing while the read is loading, the New and Quick launch rows
    /// included; a template whatever the read's state. Among templates, the chosen one by name, even when no row lists
    /// it any more, so that the pick is refused in New rather than given to another template.
    fn pick_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let rows = self.rows(cx);
        if rows.templates.is_some() {
            if let Some(name) = self.chosen(&rows) {
                // A busy launcher can refuse this pick before the first results have
                // painted. Keep its name through any further pushes (R-PZRJ5).
                self.choice = Some(name.clone());
                self.pick_template(&name, window, cx);
            }
            return;
        }
        match self.latch(&rows) {
            Some(Selected::Session(index)) => {
                let Read::Loaded(listing) = &self.read else {
                    return;
                };
                let key = listing.sessions[index].info.id.clone();
                self.pick(&key, window, cx);
            }
            Some(Selected::New) => self.pick_new(window, cx),
            Some(Selected::QuickLaunch) => self.pick_quick_launch(window, cx),
            // Templates were picked by name above.
            Some(Selected::Template(_)) | None => {}
        }
    }

    /// Whether a pick that needs the launcher is refused because it is busy ([`menu::launcher_wait`], the condition
    /// that disables New everywhere). Such a pick leaves the switcher open and says why ([`Refused::LauncherBusy`]);
    /// one that may go ahead clears what an earlier pick left. Asked at the pick although the rows are drawn
    /// unavailable: Enter still reaches a highlighted row, and a click can come before the frame that disables one.
    ///
    /// A New form waiting for the user does not count. A pick then goes ahead and brings that form back (R-G2CDR).
    fn refuse_while_busy(&mut self, cx: &mut Context<Self>) -> bool {
        let busy = menu::launcher_wait(cx).is_some();
        self.refused = busy.then_some(Refused::LauncherBusy);
        cx.notify();
        busy
    }

    /// Pick the template named `name`: close the switcher, then, in the templates section, open New with it applied, or
    /// in the template list quick launch it (the module docs say why in that order). A pick that opened New or started
    /// a launch hides the Hosts panel, as the New row's does (a launch through the dispatcher, which hides it itself).
    /// While the launcher is busy the pick is refused and the switcher stays ([`QuickSwitcher::hand_off`]).
    fn pick_template(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        match self.mode {
            Mode::Sessions => self.hand_off(window, cx, |window, cx| {
                template_rows::pick_from_switcher(name, window, cx)
            }),
            Mode::Templates => self.hand_off(window, cx, |window, cx| {
                template_rows::launch_from_list(name, window, cx)
            }),
        }
    }

    /// Pick the Quick launch row: close the switcher, then quick launch the template the row named, by the ⚡ chord's
    /// path while it still holds the mark (the module docs say why in that order). A launch it started or a New it
    /// opened hides the Hosts panel (the dispatcher's doing); Templates, opened to mark one, does not.
    fn pick_quick_launch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let drawn = self.quick_name.clone();
        self.hand_off(window, cx, |window, cx| {
            template_rows::quick_launch_from_switcher(drawn.as_deref(), window, cx)
        });
    }

    /// Close the switcher, then run `pick`, one of the templates area's switcher entry points, and when it showed New,
    /// return the list from the Hosts panel through its own hide path (R-84SW3: "All or a host avatar returns to
    /// Sessions, as does an accepted quick-switcher pick or New handoff"). While the launcher is busy it does neither
    /// and says why ([`QuickSwitcher::refuse_while_busy`]), since `pick` would do nothing after the switcher was gone.
    ///
    /// The entry points report nothing back, so New is read from what they leave ([`entry::open_launcher`]). A launch
    /// started out of sight needs nothing here: the dispatcher returns the list from the panel itself
    /// ([`super::show_sessions`]). A pick that did neither (refused, or Templates opened to mark a template) leaves the
    /// panel as it was.
    fn hand_off(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        pick: impl FnOnce(&mut Window, &mut App),
    ) {
        if self.refuse_while_busy(cx) {
            return;
        }
        if let Some(layer) = self.layer.take() {
            layers::close(layer, window, cx);
        }
        pick(window, cx);
        if entry::open_launcher(window, cx).is_some() {
            let _ = self.list.update(cx, |list, cx| list.hide_hosts(cx));
        }
    }

    /// Take the session at `index` of the listing out of it, because a pick found it gone, and say so.
    ///
    /// The highlight stays on the row the user had chosen: a click on a gone row above it must not hand the next Enter
    /// to the row below. Losing the highlighted row disarms even a second press before repaint.
    fn drop_gone(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Read::Loaded(listing) = &mut self.read {
            listing.sessions.remove(index);
            if !self.before.is_empty() {
                self.before.remove(index);
            }
            listing.total = listing.total.saturating_sub(1);
        }
        self.refused = Some(Refused::SessionGone);
        cx.notify();
    }

    /// Open the session `key` of the switcher's listing as the user's choice, after closing the switcher (the module
    /// docs say why in that order), then have the session list show it. `key` is the row's served id, which is also the
    /// key the store files the session under.
    ///
    /// A session that the pushed listing proves gone is not opened (the module docs' "Picking a session that is gone").
    /// Its row leaves the listing, and the heading's count with it, and nothing outside the switcher changes: the open
    /// session, the filters and the Hosts panel stay (R-N0X7F, R-84SW3). A key the listing does not hold, such as a
    /// click's on a row an earlier pick took out, picks nothing.
    fn pick(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Read::Loaded(listing) = &self.read else {
            return;
        };
        let Some(index) = listing.sessions.iter().position(|row| row.info.id == key) else {
            return;
        };
        if session::proven_gone(key, cx) {
            self.drop_gone(index, cx);
            return;
        }
        let row = &listing.sessions[index];
        if let Some(layer) = self.layer.take() {
            layers::close(layer, window, cx);
        }
        selection::switch_to(&row.info.id, Some(row), window, cx);
        let _ = self
            .list
            .update(cx, |list, cx| list.picked_from_switcher(row, cx));
    }

    /// Pick the New row: close the switcher, then open New named with the trimmed query (the module docs say why in
    /// that order, and where focus goes). While the launcher is busy the switcher stays instead, with the name still
    /// typed, and says why. Only reached while the New row shows ([`shows_new_row`]).
    fn pick_new(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let query = self.input.text(cx);
        let name = query.trim();
        debug_assert!(
            shows_new_row(&query),
            "the New row is picked only while it shows"
        );
        if self.refuse_while_busy(cx) {
            return;
        }
        if let Some(layer) = self.layer.take() {
            layers::close(layer, window, cx);
        }
        super::open_new(&self.list, Some(name), window, cx);
    }

    /// Close: close the switcher, picking nothing.
    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(layer) = self.layer.take() {
            layers::close(layer, window, cx);
        }
    }
}

impl Render for QuickSwitcher {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = theme::palette(cx);
        let (width, title, icon, shortcut) = match self.mode {
            Mode::Sessions => (
                px(640.),
                "Quick switcher",
                Icon::Search,
                actions::QUICK_SWITCHER_SHORTCUT_NAME,
            ),
            Mode::Templates => (
                px(560.),
                "Template launcher",
                Icon::Templates,
                actions::TEMPLATE_LIST_SHORTCUT_NAME,
            ),
        };
        let area = crate::desktop::linux_title_bar::content_area(window).size;
        let width = width.min(area.width - metrics::DIALOG_SIDE_MARGIN * 2.);
        let query = self.input.text(cx);
        let listed = self.rows(cx);
        // Latch the first choice after loading. Keep a template through an unreadable
        // catalog, and remember a lost session even if a later push brings it back.
        let selected = match listed.templates {
            Some(Ok(_)) => {
                self.choice = self.chosen(&listed);
                self.selection(&listed)
            }
            Some(Err(_)) => None,
            None => self.latch(&listed),
        };
        let matches = &listed.matches;
        // Read once, so that no two launch rows, nor the refusal, can disagree in one frame. When the wait is over its
        // refusal goes for good: a later wait must not bring back the words for a press made before it.
        let wait = menu::launcher_wait(cx);
        if wait.is_none() && self.refused == Some(Refused::LauncherBusy) {
            self.refused = None;
        }
        let refusal = self.refused.and_then(|refused| match refused {
            Refused::LauncherBusy => wait,
            Refused::SessionGone => Some(SESSION_GONE),
        });

        let pulses = ticker::is_active(window, cx)
            && match &self.read {
                Read::Loaded(list) => matches
                    .iter()
                    .any(|&index| status::pulses(&list.sessions[index])),
                Read::Loading | Read::Failed(_) => false,
            };
        if pulses != self.pulse.is_some() {
            self.pulse = pulses.then(|| ticker::pulse(window, cx));
        }
        let shows_age = listed.templates.is_none()
            && matches!(&self.read, Read::Loaded(list) if matches.iter().any(|&index| list.sessions[index].info.effective_activity() > 0));
        if shows_age != self.clock.is_some() {
            self.clock = shows_age.then(|| ticker::clock(cx));
        }
        let row_context = RowContext::new(
            width,
            self.pulse.as_ref().map_or(0, |pulse| pulse.step(cx)),
            cx,
        );

        let weak = cx.weak_entity();
        let (name, help) = match self.mode {
            Mode::Sessions => (
                "Search sessions or templates",
                "Search sessions across every host; tl: searches templates",
            ),
            Mode::Templates => (
                "Search templates",
                "Search templates by name; Enter starts the highlighted one",
            ),
        };
        let field = {
            let weak = weak.clone();
            div()
                // The selector is for tests, which find the field by where it is drawn.
                .debug_selector(|| "quick-switcher-field".into())
                // Only the results list gives up height when the card is capped.
                .flex_none()
                .child(
                    command_field(
                        TextInput::new(
                            "quick-switcher-search",
                            &self.input,
                            name,
                            HoverHelp::tooltip(help),
                        ),
                        command_icon_tile(icon, palette),
                        Some(key_chip(shortcut, palette.fg_1, palette)),
                    )
                    .on_vertical(move |direction, _, cx| {
                        let _ = weak.update(cx, |switcher, cx| switcher.step(direction, cx));
                    }),
                )
        };
        let in_templates = listed.templates.is_some();
        let heading = section_heading(self.mode, &listed, &self.read, &query, palette);
        // The state line and the scrolling rows, decided together. The templates section's states stand in for the
        // session read's: that read goes on underneath, unseen.
        let (state, result_rows): (Option<AnyElement>, Vec<AnyElement>) =
            match (&listed.templates, &self.read) {
                (Some(Err(reason)), _) => (
                    Some(alert("quick-switcher-templates-failure", reason.clone())),
                    Vec::new(),
                ),
                (Some(Ok(templates)), _) => {
                    let empty = templates.is_empty().then(|| empty_templates(cx));
                    let rows = templates
                        .iter()
                        .enumerate()
                        .map(|(position, row)| {
                            let weak = weak.clone();
                            let name = row.name.clone();
                            let selected = selected == Some(Selected::Template(position));
                            let inner_width = row_context.inner_width;
                            template_row(row, selected, self.mode, wait, inner_width, palette)
                                .on_click(move |_, window, cx| {
                                    let _ = weak.update(cx, |switcher, cx| {
                                        switcher.pick_template(&name, window, cx)
                                    });
                                })
                                .into_any_element()
                        })
                        .collect();
                    (empty, rows)
                }
                (None, Read::Loading) => (
                    Some(announced(
                        "quick-switcher-loading",
                        Role::Status,
                        "Loading sessions…",
                    )),
                    Vec::new(),
                ),
                (None, Read::Failed(reason)) => (
                    Some(alert(
                        "quick-switcher-failure",
                        HostSentence::new("quick-switcher-failure-text")
                            .text("Couldn't load sessions: ")
                            .host(reason),
                    )),
                    Vec::new(),
                ),
                (None, Read::Loaded(list)) => {
                    let empty = matches.is_empty().then(|| {
                        // Even an empty reply can be cut at a host's listing cap (R-JM7BE).
                        let message = if list.sessions.is_empty() && !list.truncated {
                            "No sessions yet"
                        } else {
                            "No sessions match"
                        };
                        announced("quick-switcher-empty", Role::Status, message)
                    });
                    // The host marks, and whether a host is the local one, come from the registry as the store holds
                    // it when the frame is drawn, as the templates do. The switcher's read says neither.
                    let store = session::current_store(cx);
                    let catalog = store.as_ref().map(|store| store.read(cx).collections());
                    let term = query.trim();
                    let rows = matches
                        .iter()
                        .map(|&index| {
                            let row = &list.sessions[index];
                            let weak = weak.clone();
                            // By key, since a pick that finds its session gone takes the row out, which moves the
                            // rows after it.
                            let key = row.info.id.clone();
                            let selected = selected == Some(Selected::Session(index));
                            result_row(row, term, selected, catalog, &row_context, palette, cx)
                                .on_click(move |_, window, cx| {
                                    let _ = weak
                                        .update(cx, |switcher, cx| switcher.pick(&key, window, cx));
                                })
                                .into_any_element()
                        })
                        .collect();
                    (empty, rows)
                }
            };
        let results = div()
            .id("quick-switcher-results")
            .track_scroll(&self.scroll)
            .flex()
            .flex_col()
            .flex_shrink_1()
            .min_h(px(0.))
            .overflow_y_scroll()
            .children(result_rows);
        let new_row = listed.new.then(|| {
            let weak = weak.clone();
            new_row(
                query.trim(),
                selected == Some(Selected::New),
                wait,
                palette,
                move |_, window, cx| {
                    let _ = weak.update(cx, |switcher, cx| switcher.pick_new(window, cx));
                },
            )
        });
        self.quick_name = template_rows::quick_launch_row_name(cx);
        let quick_row = listed.quick.then(|| {
            let weak = weak.clone();
            quick_row(
                template_rows::quick_launch_row_target(self.quick_name.as_deref()),
                selected == Some(Selected::QuickLaunch),
                wait,
                palette,
            )
            .on_click(move |_, window, cx| {
                let _ = weak.update(cx, |switcher, cx| switcher.pick_quick_launch(window, cx));
            })
        });
        // One list for assistive technology, the old `.quick-switcher-options` listbox: the scrolling matches (or
        // templates), then the New or Quick launch row pinned below them, which keeps its place while the matches
        // scroll. Only the matches give up height when the card is capped.
        let options = div()
            .id("quick-switcher-options")
            .relative()
            .role(Role::ListBox)
            .aria_label(if in_templates {
                "Templates"
            } else {
                "Sessions and new session"
            })
            .flex()
            .flex_col()
            .flex_shrink_1()
            .min_h(px(0.))
            .child(layers::beside_edge("quick-switcher-help-edge", window, cx))
            .child(results)
            .children(new_row)
            .children(quick_row.map(|row| pinned_row(row, palette)));
        let cap = match &self.read {
            Read::Loaded(list) if list.truncated && !in_templates => {
                Some(quiet(CAP_NOTICE, palette))
            }
            Read::Loaded(_) | Read::Loading | Read::Failed(_) => None,
        };
        let body = div()
            .flex()
            .flex_col()
            .flex_shrink_1()
            .min_h_0()
            .gap(BODY_GAP)
            .px(BODY_PAD)
            .py(px(10.))
            .children(refusal.map(|words| {
                alert(
                    "quick-switcher-refusal",
                    HostSentence::new("quick-switcher-refusal-text").text(words),
                )
            }))
            .child(heading)
            .children(state)
            .child(options)
            .children(cap);
        DialogFrame::new("quick-switcher", title, body, vec![])
            .width(width)
            .split_body()
            .heading_control(
                field,
                query.is_empty().then(|| header_hints(self.mode, palette)),
                None,
            )
            .footer_lead(footer_hints(self.mode, palette))
            .close(
                "Close",
                HoverHelp::tooltip(match self.mode {
                    Mode::Sessions => "Close the quick switcher",
                    Mode::Templates => "Close the template launcher",
                }),
                false,
                move |_, window, cx| {
                    let _ = weak.update(cx, |switcher, cx| switcher.close(window, cx));
                },
            )
    }
}

/// The switcher's rows for one query, in arrow-key order: the matches, then the New row or the Quick launch row when
/// one shows; or, for a `tl:` query and in the template list, the templates alone.
struct Rows {
    /// The matches, as indices into the listing, in the order they are listed. None for a `tl:` query.
    matches: Vec<usize>,
    /// Whether the New row shows ([`shows_new_row`]), whatever the read's state.
    new: bool,
    /// Whether the Quick launch row shows: nothing typed, whatever the read's state. Never with the New row.
    quick: bool,
    /// Whether the read is still loading, when no session row can be selected, the New and Quick launch rows included.
    /// Never set for templates, whose rows do not wait on the read.
    loading: bool,
    /// In the template list, the position of the template named exactly the trimmed query, if one is listed; `None`
    /// otherwise, the `tl:` section included, which has no such rule.
    exact: Option<usize>,
    /// For a `tl:` query or the template list, its templates in the helm's order, or why they cannot be listed; `None`
    /// otherwise.
    templates: Option<Result<Vec<TemplateRow>, HostSentence>>,
}

/// Whether `query` offers the New row: its trimmed text is not empty and is not a template query
/// ([`template_rows::template_query`], a leading `tl:` in any case; the old switcher's `show_new`, which left the row out
/// in template mode).
fn shows_new_row(query: &str) -> bool {
    !query.trim().is_empty() && template_rows::template_query(query).is_none()
}

/// A row that the switcher keeps selected while the rows around it change ([`QuickSwitcher::held`]). A session goes by
/// its served id and not by its index in the listing, which moves when a session found gone is taken out.
enum Held {
    /// No default until the user chooses again. The gap follows the surviving rows in `QuickSwitcher::before`.
    Lost,
    Session(String),
    New,
    QuickLaunch,
}

/// A row the selection can rest on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Selected {
    /// The session at this index in the listing.
    Session(usize),
    /// The New row.
    New,
    /// The Quick launch row.
    QuickLaunch,
    /// The template at this position among the templates listed (a `tl:` query's, or the template list's).
    Template(usize),
}

impl Rows {
    /// How many rows the arrows walk: every template for a `tl:` query; none while the read is loading (the old
    /// switcher counted none until its read answered, so Enter could not mistake a list still on its way for one with
    /// no matches); else every match and the New or Quick launch row.
    fn reachable(&self) -> usize {
        match &self.templates {
            Some(templates) => templates.as_ref().map_or(0, Vec::len),
            None if self.loading => 0,
            None => self.matches.len() + usize::from(self.new) + usize::from(self.quick),
        }
    }

    /// The session, New or Quick launch row at position `selected`, kept within the reachable rows (so the last one
    /// when the rows got fewer); `None` when no row is reachable. Not for templates, which are chosen by name
    /// ([`QuickSwitcher::selection`]).
    fn selected(&self, selected: usize) -> Option<Selected> {
        debug_assert!(self.templates.is_none(), "templates have no position");
        let count = self.reachable();
        if count == 0 {
            return None;
        }
        let position = selected.min(count - 1);
        Some(match self.matches.get(position) {
            Some(&index) => Selected::Session(index),
            None if self.new => Selected::New,
            None => Selected::QuickLaunch,
        })
    }
}

/// Draw the name the pick will pass to New. The name remains host text, including when the row is selected. `wait` is
/// why the launcher cannot open now, if it cannot: the row is then unavailable and its help says so.
fn new_row(
    name: &str,
    selected: bool,
    wait: Option<&'static str>,
    palette: &Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let sentence = HostSentence::new("quick-switcher-new-text")
        .text("New session named \"")
        .host(&HostText::from_host(name))
        .text("\"")
        .named_by_parent();
    let row = OptionRow::new(
        NEW_ROW_ID,
        sentence.accessible_name(),
        HoverHelp::tooltip(wait.unwrap_or(NEW_ROW_HELP)),
        Role::ListBoxOption,
    )
    .selected(selected)
    .disabled(wait.is_some())
    .on_click(on_click)
    .child(
        command_row_content(
            Some(row_marks::cell(
                "quick-switcher-new-mark".into(),
                Icon::Launch,
                row_ink(selected, palette, palette.fg_1),
            )),
            None,
            [div().truncate().child(sentence).into_any_element()],
        )
        .items_center(),
    );
    pinned_row(row, palette)
}

/// Pinned actions stay below the scrolling results. The hairline separates them from matches even at the scroll cap.
fn pinned_row(row: OptionRow, palette: &Palette) -> AnyElement {
    div()
        .flex_none()
        .mt(px(4.))
        .pt(px(4.))
        .border_t_1()
        .border_color(theme::color(palette.border_dim))
        .child(row)
        .into_any_element()
}

/// Both template searches filter the pushed catalog locally. Only an empty catalog calls for a link to create
/// a template. Keep it outside the options so Enter in the field can never select it (R-MVFNJ).
fn empty_templates(cx: &Context<QuickSwitcher>) -> AnyElement {
    let id = "quick-switcher-templates-empty";
    if !template_rows::rows("", cx).is_ok_and(|all| all.is_empty()) {
        return announced(id, Role::Status, "No templates match");
    }
    let weak = cx.weak_entity();
    let open = Button::new(
        "quick-switcher-open-templates",
        "Open Templates",
        HoverHelp::tooltip("Open the Templates dialog to create one"),
        Role::Button,
    )
    .tier(ButtonTier::Link)
    .on_click(move |_, window, cx| {
        let _ = weak.update(cx, |switcher, cx| {
            // Restore the switcher's opener first so Templates returns there too (R-DK175).
            switcher.close(window, cx);
            templates::dialog::open(ReturnTo::Opener, None, &Mark::take(cx), window, cx);
        });
    });
    div()
        .flex_none()
        .flex()
        .flex_col()
        .items_start()
        .gap(BODY_GAP)
        .child(announced(id, Role::Status, "No templates yet"))
        .child(open)
        .into_any_element()
}

/// The listing cap stays outside the result scroll so it is visible whichever row the user reaches.
fn quiet(text: &'static str, palette: &Palette) -> AnyElement {
    div()
        .flex_none()
        .text_size(metrics::TEXT_SM)
        .text_color(theme::color(palette.fg_1))
        .child(text)
        .into_any_element()
}

/// One of the switcher's one-line states, announced to assistive technology under `role` as the old live regions
/// were.
fn announced(id: &'static str, role: Role, text: &'static str) -> AnyElement {
    div()
        .id(id)
        .flex_none()
        .role(role)
        .aria_label(text)
        .child(text)
        .into_any_element()
}

/// A line announced as an alert, as the old `role: "alert"` lines were: why the last pick was refused, or a failed
/// read's reason, the session read's or the template collection's ([`template_rows::rows`]' "Couldn't load templates:"
/// sentence). A read's reason quotes a host, so it is a host sentence throughout.
fn alert(id: &'static str, sentence: HostSentence) -> AnyElement {
    div()
        .id(id)
        .flex_none()
        .role(Role::Alert)
        .aria_label(sentence.accessible_name())
        .child(sentence)
        .into_any_element()
}

/// Report the fleet size from the unfiltered reply, even when the listing cap limits the rows we can search.
fn section_heading(
    mode: Mode,
    listed: &Rows,
    read: &Read,
    query: &str,
    palette: &Palette,
) -> AnyElement {
    let (label, count) = match (&listed.templates, mode, query.trim().is_empty(), read) {
        (Some(Ok(templates)), Mode::Templates, _, _) => {
            ("Templates", Some(templates.len().to_string()))
        }
        (Some(_), _, _, _) => ("Templates", None),
        (None, _, true, Read::Loaded(list)) => (
            "Recent sessions",
            Some(format!("{} · every host", list.total)),
        ),
        (None, _, true, _) => ("Recent sessions", None),
        (None, _, false, _) => ("Sessions", None),
    };
    command_heading_with_count("quick-switcher-heading", label, count, palette).into_any_element()
}

/// The empty field teaches the commands whose meaning would otherwise be hidden in the result rows.
fn header_hints(mode: Mode, palette: &Palette) -> AnyElement {
    let chip = |name| key_chip(name, palette.fg_1, palette).into_any_element();
    let example = |name| {
        key_chip(name, palette.accent, palette)
            .font_family(assets::TERMINAL_FONT)
            .into_any_element()
    };
    let words = |text| div().child(text).into_any_element();
    // The chips, words and ⚡ glyph alone read as fragments to a screen reader, and these are the only place the
    // hidden commands are taught; give the strip one sentence per mode, as the footer's key strip has.
    let label: SharedString = match mode {
        Mode::Sessions => {
            "Type tl: to search templates, or press Enter on a new name to open the session launcher.".into()
        }
        Mode::Templates => format!(
            "{QUICK_LAUNCH_SHORTCUT_NAME} to quick launch; number keys {} to {} start their templates",
            templates::number_key_name("1"),
            templates::number_key_name("0"),
        )
        .into(),
    };
    let [first, second] = match mode {
        Mode::Sessions => [
            chips_and_words([example("tl:"), words("search templates")]),
            chips_and_words([
                example("fix login bug"),
                chip("⏎"),
                words("if nothing matches, opens the session launcher with that name"),
            ]),
        ],
        Mode::Templates => [
            chips_and_words([
                command_glyph(Icon::BoltFilled, palette.warn_bright).into_any_element(),
                words("quick launch"),
                chip(QUICK_LAUNCH_SHORTCUT_NAME),
            ]),
            chips_and_words([
                words("number keys"),
                key_chip(templates::number_key_name("1"), palette.fg_1, palette).into_any_element(),
                words("…"),
                key_chip(templates::number_key_name("0"), palette.fg_1, palette).into_any_element(),
            ]),
        ],
    };
    div()
        .id("quick-switcher-hints")
        .role(Role::Label)
        .aria_label(label)
        .flex()
        .flex_wrap()
        .gap_x(px(12.))
        .gap_y(px(4.))
        .text_size(metrics::TEXT_SM)
        .text_color(theme::color(palette.fg_1))
        .child(first)
        .child(second)
        .into_any_element()
}

/// Keep the universal navigation keys in view while the matches scroll. Enter opens a session or starts a template.
fn footer_hints(mode: Mode, palette: &Palette) -> AnyElement {
    let pair = |key, words| {
        chips_and_words([
            key_chip(key, palette.fg_1, palette).into_any_element(),
            div().child(words).into_any_element(),
        ])
    };
    let enter = match mode {
        Mode::Sessions => "open",
        Mode::Templates => "start",
    };
    // The key caps alone read as fragments to a screen reader; give the strip one sentence, as the launcher's hint has.
    let label: SharedString =
        format!("Up and Down to move, Enter to {enter}, Escape to close").into();
    div()
        .id("quick-switcher-footer-keys")
        .role(Role::Label)
        .aria_label(label)
        .flex()
        .flex_wrap()
        .gap(px(12.))
        .text_size(metrics::TEXT_SM)
        .text_color(theme::color(palette.fg_1))
        .child(pair("↑ ↓", "move"))
        .child(pair("⏎", enter))
        .child(pair("esc", "close"))
        .into_any_element()
}

// ---- Command rows ---------------------------------------------------------------------------------------------------

/// The two template lists share the leading mark and text. Only Cmd+J tries to launch on a pick. Its clues stay
/// visible at the right edge even when a long summary needs an ellipsis. `wait` makes the row unavailable, as in
/// [`new_row`].
fn template_row(
    row: &TemplateRow,
    selected: bool,
    mode: Mode,
    wait: Option<&'static str>,
    inner_width: Pixels,
    palette: &Palette,
) -> OptionRow {
    let name = HostText::from_host(row.name.as_str());
    let id: SharedString = format!("{TEMPLATE_ROW_ID}{}", row.name).into();
    let summary_id = format!("quick-switcher-summary-{}", row.name);
    let label = HostSentence::new(id.clone()).host(&name).accessible_name();
    let quiet = if selected {
        palette.on_accent_dim
    } else {
        palette.fg_1
    };
    let help = match mode {
        Mode::Sessions => TEMPLATE_ROW_HELP,
        Mode::Templates if row.opens_new => TEMPLATE_ROW_HELP,
        Mode::Templates => TEMPLATE_LIST_ROW_HELP,
    };
    let (icon, ink) = row.mark.appearance(selected, palette);
    // A bare tl: can show the whole catalog. There are no trailing cues to measure in that mode.
    let text_width = (mode == Mode::Sessions)
        .then_some((inner_width - px(row_marks::GLYPH_WIDTH + 7.)).max(px(0.)));
    let mut contents = command_row_content(
        Some(row_marks::cell(
            format!("quick-switcher-template-mark-{}", row.name).into(),
            icon,
            ink,
        )),
        text_width,
        [
            div()
                .min_w_0()
                .truncate()
                .font_weight(FontWeight::MEDIUM)
                .child(host_text::element(&name))
                .into_any_element(),
            summary::line(summary_id, &row.summary)
                .text_size(metrics::TEXT_SM)
                .text_color(theme::color(quiet))
                .into_any_element(),
        ],
    )
    .items_center();
    if mode == Mode::Templates && (row.opens_new || row.marked || row.key.is_some()) {
        contents = contents.child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(7.))
                .children(row.opens_new.then(|| opens_new_tag(selected, palette)))
                .children(row.marked.then(|| {
                    div()
                        .id(format!("quick-switcher-bolt-{}", row.name))
                        .role(Role::Image)
                        .aria_label("Quick launch")
                        .flex_none()
                        .child(command_glyph(
                            Icon::BoltFilled,
                            row_ink(selected, palette, palette.warn_bright),
                        ))
                }))
                .children(
                    row.key
                        .map(|key| key_chip(templates::number_key_name(key), quiet, palette)),
                ),
        );
    }
    let help = HoverHelp::tooltip(wait.unwrap_or(help));
    OptionRow::new(id, label, help, Role::ListBoxOption)
        .selected(selected)
        .disabled(wait.is_some())
        .child(contents)
}

/// The preparation tag is shorter and rounder than a shortcut chip, so it reads as a cue rather than a key.
fn opens_new_tag(selected: bool, palette: &Palette) -> gpui::Div {
    let (ink, edge, ground) = if selected {
        (
            palette.on_fill,
            theme::SELECTED_TEMPLATE_TAG_BORDER,
            theme::SELECTED_TEMPLATE_TAG_GROUND,
        )
    } else {
        (palette.fg_1, palette.border_dim, palette.bg_1)
    };
    div()
        .flex_none()
        .px(px(6.))
        .py(px(2.))
        .border_1()
        .border_color(theme::color(edge))
        .bg(theme::color(ground))
        .rounded_full()
        .text_size(px(11.))
        .line_height(px(14.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme::color(ink))
        .child("opens New")
}

/// Reserve the trailing width for the complete quick-launch shortcut, even when a template name truncates. `wait` makes
/// the row unavailable, as in [`new_row`].
fn quick_row(
    target: HostSentence,
    selected: bool,
    wait: Option<&'static str>,
    palette: &Palette,
) -> OptionRow {
    let quiet = row_ink(selected, palette, palette.fg_1);
    let label = target
        .clone()
        .prepend_text("Quick launch: ")
        .accessible_name();
    let words = div()
        .flex()
        .min_w_0()
        .items_center()
        .gap(px(4.))
        .child(
            div()
                .flex_none()
                .text_color(theme::color(quiet))
                .child("Quick launch"),
        )
        .child(
            div()
                .min_w_0()
                .truncate()
                .font_weight(FontWeight::MEDIUM)
                .child(target.named_by_parent()),
        );
    let line = command_row_content(
        Some(row_marks::cell(
            "quick-switcher-quick-launch-mark".into(),
            Icon::BoltFilled,
            row_ink(selected, palette, palette.warn_bright),
        )),
        None,
        [words.into_any_element()],
    )
    .items_center()
    .child(key_chip(QUICK_LAUNCH_SHORTCUT_NAME, quiet, palette).flex_none());
    OptionRow::new(
        QUICK_ROW_ID,
        label,
        HoverHelp::tooltip(wait.unwrap_or(QUICK_ROW_HELP)),
        Role::ListBoxOption,
    )
    .selected(selected)
    .disabled(wait.is_some())
    .child(line)
}

/// The label and timestamp use the same clock for every visible result. The card width is known before drawing rows.
struct RowContext {
    inner_width: Pixels,
    now: Option<i64>,
    zone: crate::local_time::Zone,
    pulse: u64,
}

impl RowContext {
    fn new(width: Pixels, pulse: u64, cx: &App) -> Self {
        Self {
            // The frame's border, body insets and OptionRow's own border and padding.
            inner_width: width - BODY_PAD * 2. - px(24.),
            now: super::age::seconds(ticker::wall_now(cx)),
            zone: crate::local_time::zone(cx),
            pulse,
        }
    }
}

/// Selected marks take inverse ink, so their identity and status colors never compete with the accent fill.
fn row_ink(selected: bool, palette: &Palette, ordinary: theme::Token) -> theme::Token {
    if selected { palette.on_fill } else { ordinary }
}

/// Two lines fit every session type. The age, host and status stay in their own slots even when the path truncates.
fn result_row(
    row: &SessionRow,
    query: &str,
    selected: bool,
    collections: Option<&Collections>,
    context: &RowContext,
    palette: &Palette,
    cx: &App,
) -> OptionRow {
    let key = &row.info.id;
    let id: SharedString = format!("quick-switcher-row-{key}").into();
    let title = HostText::from_host(row.info.title.as_str());
    let label = HostSentence::new(id.clone()).host(&title).accessible_name();
    // This list is read once on opening. If it predates the helm's read mark,
    // it can show unread again when the window's pending mark ends.
    let badge = status::badge_for(row, format!("quick-switcher-status-{key}").into(), cx);
    let age = super::age::of(row.info.effective_activity(), context.now, context.zone);
    let help = result_help(row, collections, badge.as_ref(), age.as_ref());

    let style = HighlightStyle {
        color: Some(theme::color(row_ink(selected, palette, palette.accent))),
        font_weight: Some(FontWeight::SEMIBOLD),
        ..Default::default()
    };
    let marked = |value: &HostText, positions| {
        host_text::marked(
            value,
            |shown| mark_positions(value.raw(), shown, positions),
            style,
        )
    };
    let values = Destination::of(row, collections);
    let marks = values.marks(query);
    let destination = div()
        .flex()
        .items_center()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_size(metrics::TEXT_SM)
        .text_color(theme::color(if selected {
            palette.on_accent_dim
        } else {
            palette.fg_1
        }))
        .font_family(assets::TERMINAL_FONT)
        .child(
            marked(&values.host, marks.host)
                .flex_none()
                .max_w(gpui::relative(0.4))
                .truncate(),
        )
        .child(":")
        .child(
            marked(&HostText::from_host(values.folder), marks.folder)
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis_start(),
        );

    let (agent, ink) = row_marks::agent_mark(row, selected, palette);
    let agent = row_marks::cell(
        format!("quick-switcher-agent-{key}").into(),
        crate::harness::icon(agent),
        ink,
    );
    let inverse = selected.then_some(palette.on_fill);
    let host = collections.and_then(|collections| HostMark::of(row, collections, inverse));
    let mark_id = format!("{HOST_MARK_ID_PREFIX}{key}");
    let host = host.map(|mark| row_marks::host_mark(&mark_id, mark, palette, HelpPlace::Ordinary));
    let status = status::live_for(row, cx)
        .map(|live| {
            live.mark(palette, selected, row.stale, context.pulse)
                .into_any_element()
        })
        .or_else(|| {
            status::EndedGlyph::of(row).map(|ended| {
                row_marks::cell(
                    format!("quick-switcher-ended-{key}").into(),
                    ended.icon(),
                    ended.color(palette, selected),
                )
                .into_any_element()
            })
        });
    // A multi-year session can use more than four digits. Reserve the width before the text is shaped.
    let age_width = age.as_ref().map_or(px(34.), |age| {
        px(34_f32.max(age.short.len() as f32 * 8. + 2.))
    });
    let age = div()
        .w(age_width)
        .flex_none()
        .text_right()
        .text_size(metrics::TEXT_SM)
        .font_family(assets::TERMINAL_FONT)
        .text_color(theme::color(if selected {
            palette.on_accent_dim
        } else {
            palette.fg_1
        }))
        .children(age.map(|age| age.short));
    let slot = |children: Option<AnyElement>| {
        div()
            .w(metrics::ROW_SLOT)
            .flex_none()
            .flex()
            .justify_center()
            .items_center()
            .children(children)
    };
    let trailing = div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(7.))
        .child(slot(host.map(IntoElement::into_any_element)))
        .child(slot(status))
        .child(age);
    let text_width =
        (context.inner_width - px(38.) - metrics::ROW_SLOT * 2. - age_width).max(px(0.));
    let contents = command_row_content(
        Some(div().mt(px(3.)).child(agent)),
        Some(text_width),
        [
            marked(&title, title_marks(title.raw(), query))
                .truncate()
                .font_weight(FontWeight::MEDIUM)
                .into_any_element(),
            destination.into_any_element(),
        ],
    )
    .items_center()
    .child(trailing);
    OptionRow::new(id, label, help, Role::ListBoxOption)
        .selected(selected)
        .child(contents)
}

/// Give the destination in full even when the row folds home into ~ or cuts the path to fit (R-KBCWJ).
/// Each host value needs its own direction isolate, including in the tooltip.
fn result_help(
    row: &SessionRow,
    collections: Option<&farhelm_helm_client::Collections>,
    badge: Option<&Badge>,
    age: Option<&super::age::Age>,
) -> HoverHelp {
    use crate::host_text::Line;
    let agent = HostSentence::new("quick-switcher-agent-help").text("Agent: ");
    let agent = match menu::agent_name(row, collections) {
        AgentName::Known(name) => agent.text(name),
        AgentName::Registered(name) | AgentName::Program(name) => agent.host(&name),
    };
    let mut details = vec![agent];
    if let Some(host) = environment::host_sentence("quick-switcher-host-help", row, collections) {
        // A container's recipe and place can read in different directions.
        details.push(host.prepend_text("Host: "));
    }
    details.push(
        HostSentence::new("quick-switcher-folder-help")
            .text("Folder: ")
            .host(&HostText::from_host(row.info.cwd.as_str())),
    );
    match badge {
        Some(Badge::Live(live)) => {
            details.push(HostSentence::new("quick-switcher-status-help").text(live.word()))
        }
        Some(Badge::Ended {
            line: Line::App(words),
            ..
        }) => {
            details.push(HostSentence::new("quick-switcher-status-help").text(words.clone()));
        }
        Some(Badge::Ended {
            line: Line::Sentence(sentence),
            ..
        }) => details.push(sentence.clone()),
        None => {}
    }
    if let Some(age) = age {
        details.push(HostSentence::new("quick-switcher-age-help").text(age.full.clone()));
    }
    details.push(HostSentence::new("quick-switcher-pick-help").text("Open this session"));
    HoverHelp::paragraphs(details)
}
