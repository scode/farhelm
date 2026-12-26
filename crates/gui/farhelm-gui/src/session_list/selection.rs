//! The selection rules: which session is open, chosen by a click or automatically, and what choosing one tells the
//! helm.
//!
//! R-6B2BH (automatic selection) and R-G6GBH (the automatic seen mark). Ported from the old app's `list/view.rs`
//! (`automatic_selection`, `newest_created_fallback`, `remember_selection`) and `session_view.rs` (the automatic seen
//! mark). The rules are pure functions of the pushed state and the current selection ([`settle`], [`seen_due`]), so
//! they are tested without a window; the session list applies them whenever the store, the selection or the connection
//! changes.
//!
//! - **Something is always open while the list has a session to open.** With nothing selected, the list picks one: the
//!   most recent visit the helm recorded that is still listed, else (only while the helm has recorded no visits) the
//!   remembered last selection, else the newest-created session.
//! - **Sessions being deleted are skipped** (R-6B2BH). The pick would otherwise open a session that is about to go: one
//!   whose sandbox or container is being deleted or waits for Retry, whether it was made for the session or stands on
//!   its own in Hosts ([`super::environment::machine_deleting`]), or one whose Delete from this window the helm
//!   answered with its host timeout, since that Delete may still finish ([`super::delete::timed_out`]).
//!   `SessionList::settle` leaves them out of the sessions it hands the rules here, except the open one, which stays
//!   open while it is being deleted. If only such sessions are listed, none is opened, and the user can still open any
//!   of them.
//! - **A selection stays until it is proven gone.** A selected session missing from the listing is dropped only when
//!   the listing proves it gone ([`crate::session::listing_proves_gone`], the rule a confirmation about a session uses
//!   too); a truncated, filtered or unavailable listing keeps it, or a passing read failure would close what the user
//!   had open. Two more things prove it, both with the store holding no row for it. The helm serves a query that names
//!   it, so an available listing without it proves it gone, filtered or not, unless the helm says a host's cap cut it
//!   away ([`absent_while_named`]; R-269TH's exception for the open session, decided by the maintainer on 2026-11-15):
//!   that is how a hidden open session deleted by an agent or from the command line is noticed. Or this window's own
//!   Delete or Replace of it succeeded (`delete`'s "This window's own Delete is evidence"). Once it is proven gone,
//!   the automatic choice picks the next one, never the one that just went.
//! - **Choosing tells the helm, once.** Every accepted choice, a click or automatic, is written as the `last_selected`
//!   preference, from which the helm also keeps its visit history. Choosing the session that is already open writes
//!   nothing.
//! - **The user's own switch is attention.** When the user switches to a session themselves ([`switch_to`]: a click
//!   or keyboard press on its row, or a pick in the quick switcher) in an active window, and that session reads as
//!   waiting ([`SessionRow::effectively_waiting`]; by the switcher's own row when the sidebar does not hold the
//!   session), the helm is told the user attended to it
//!   (`POST /api/sessions/{id}/attention`, `switch`), which clears a blocked mark its agent left (R-KAMR0).
//!   An automatic choice never says so: the session opening under the user is not evidence they looked at it. Nor does
//!   a launch or a Replace opening its new session, which no agent can have marked yet. Choosing a session that does
//!   not read as waiting sends nothing, so ordinary switching costs no traffic (R-B7W3Y); a waiting session's switch
//!   still goes, even when it is the session already open, since the user chose it again. The same signal withdraws
//!   the session's ntfy alert during its grace period (R-8XZ82). A row that has not yet caught up with a wait or a
//!   blocked mark the helm already holds is an accepted gap (R-B7W3Y): the switch sends nothing, so it neither clears
//!   the mark nor withdraws the alert. Once the row catches up, terminal input (R-X79PX) or another switch clears the
//!   mark, and the pane's interaction signal withdraws a pending alert (`session_pane`, "Interaction is attention") but
//!   never clears a mark (R-7MAKJ).
//! - **Only the user's choice takes focus.** A click on a row ([`choose`]) hands the session and the click's mark to
//!   the pane, whose terminal for that session then takes focus, also when the session was already open (R-CAC7H). An
//!   automatic choice ([`open_automatically`]) does not: its terminal only becomes home, and takes focus only when
//!   nothing else holds it, so a session that went away under the user never pulls focus from a control they are using.
//! - **Opening marks the output seen.** While a session is open, its latest activity is recorded as seen whenever the
//!   session becomes open or its activity advances, a stale or ended one included (R-PB3GC, decided by the maintainer
//!   on 2026-11-16; the old app skipped both). The one exception is a retired containerized session, which supports
//!   Delete only ([`super::retired`]) and whose seen write the helm refuses. The memory of what was stamped is keyed on
//!   the session and its activity, never on the stamp itself: that is what makes a manual mark-unread of the open
//!   session stick until new output arrives or the user opens another session. The open session is read by key, so one
//!   the helm carries outside a filtered or cut list is marked like a listed one, and a moment with no row for it
//!   leaves the memory alone ([`Open::Hidden`]). A failed mark is silent (R-M47XV): it costs a dot that is one visit
//!   behind, and the next mark corrects it.
//! - **Coming back is not opening.** The memory of what was stamped starts over with every UI session, so an app start
//!   or a reset would otherwise mark the session it shows again, and undo a Mark unread the user made on it. The list
//!   therefore remembers which session was brought back as the open one ([`BroughtBack`]), and marks nothing for it
//!   while the helm holds no seen record of it and its activity has not moved (R-91S3P).
//! - **Leaving a running session marks it once more.** When the user leaves an open session that is running and reads
//!   as seen, its activity is marked seen again ([`leave_due`]), so the helm's time of the mark is when the user left
//!   (while its host is reachable, R-E3168): output the supervisor held back and publishes later is then still seen
//!   (R-G6GBH, R-ZYMSN). A session marked unread is not refreshed (R-91S3P), and neither is a muted or retired one.
//! - **A Delete holds the automatic choice back.** While any Delete the list sent is in flight, no session is opened
//!   automatically, and a selection proven gone is cleared rather than replaced ([`hold_for_deletes`]); the choice is
//!   made once every Delete has settled. R-Y9ZAR: automatic selection after Delete waits until every admitted Delete
//!   has settled and skips the sessions being deleted that R-6B2BH names. A user's own click is not held back.
//! - **A launch keeps an empty selection empty.** Once nothing is open and no listed session may be opened
//!   automatically (the list is empty, or holds only sessions being deleted) while a launch (New, Clone
//!   or a quick launch) is in flight, no session opens automatically for the rest of the UI session, until something
//!   is selected by any other path: the launch opening its session, a click, the quick switcher ([`hold_for_launch`]).
//!   R-PZA4M: a launch the user moved on from leaves "the selected session and its remembered selection" as they were,
//!   and here that is nothing. The helm pushes the new row before it answers the create, so without the
//!   hold the first rule above would open the row before the launch could check whether the user moved on; and holding
//!   only while the launch is in flight would open it as the reply settles. The old app retired its startup pick the
//!   same way when a create was dispatched with nothing selected (`list/view.rs`,
//!   `SelectionIntent::create_dispatched`), with two differences that follow R-PZA4M more closely: the old app checked
//!   only when the launch was sent, and only if nothing had been open since the window loaded, so after the last
//!   session was deleted a launch the user moved on from still opened its row. A session whose Delete is only in
//!   flight still counts as one that may be opened, so nothing is set and the successor pick follows once the Deletes
//!   settle. A reset starts a new
//!   UI session, and with it the ordinary pick.
//! - **A Replace keeps its own source open until it answers.** The helm removes a Replace's source before it replies,
//!   and the reply is what opens the replacement in the source's place (R-WPQ75: "A completed Replace opens its
//!   replacement only if the source is still selected"), so while the open session's own Replace is in flight its
//!   removal does not count as proof that it is gone (`SessionList::settle`). Any other Stop or Replace holds nothing
//!   back.
//!
//! NOTE: An automatic pick reads the shared preferences (the visit history and the remembered last selection) as the
//! helm last pushed them, with no read of its own first. The old root spec asked a client to reread them "immediately
//! before an automatic pick"; the migration's orchestrator ruled on 2026-11-15 that the UI channel's pushes supersede
//! that read (now R-K4AJW): the helm pushes every preference change, an agent's or the command line's included, and a
//! change a command causes before that command's reply, so the store is never older than the listing the pick is made
//! from. The old reread's fallback to the in-memory copy on a failed read has nothing to fall back from.

use farhelm_helm_client::{ApiPath, Collections, Method, PathError};
use farhelm_proto::ui_channel::{
    Availability, Collection, PREFERENCES_KEY, Preferences, SessionRow,
};
use farhelm_proto::{SessionAttention, SessionAttentionRequest, SessionSeenRequest, SessionStatus};
use gpui::{App, Window};

use crate::focus::Mark;
use crate::{local_state, session, ticker};
use crate::{operations, session_pane};

/// One session with its row: the key the helm files it under, and the row. A listed session, or the open session the
/// helm carries outside the list.
#[derive(Clone, Copy)]
pub(crate) struct Listed<'a> {
    pub(crate) key: &'a str,
    pub(crate) row: &'a SessionRow,
}

/// The sessions collection in the helm's order, with keys. A key the order names but no entry carries is skipped, as
/// [`Collections::ordered`] skips it.
pub(crate) fn listed(collections: &Collections) -> Vec<Listed<'_>> {
    let Some(meta) = collections.meta(farhelm_proto::ui_channel::Collection::Sessions) else {
        return Vec::new();
    };
    meta.order
        .iter()
        .filter_map(|key| {
            collections
                .get::<SessionRow>(key)
                .map(|row| Listed { key, row })
        })
        .collect()
}

/// Whether `collections` prove the open session `key` gone although its listing may be filtered: the helm serves a
/// query naming `key` (`serves_named`, from [`super::filters::Choice::serves_named`], which says when that holds), so
/// every listing it pushes carries the session while it exists and its host's list reaches it, and the listing is
/// available, cut neither as a whole nor where the session's own host lists it, and holds no row for it. A failed
/// read, or no listing yet, proves nothing, as for [`crate::session::listing_proves_gone`].
///
/// NOTE: An absence the helm says was cut away proves nothing, whatever the query names. Each host cuts its own list
/// at its cap (500 sessions, newest first), so an old open session on a host past its cap is carried by no listing
/// although it exists. Two marks say so, and either keeps the session open. The listing's own `truncated` count covers
/// a listing that read the session's host and was cut there. `CollectionMeta::selected_cut` covers the rest: the
/// helm's read of the open session alone found nothing and was cut at its own host's cap, which is what happens under
/// a host filter naming another host, where the listing itself was read whole and its counts say nothing about the
/// open session's host. Without that second mark, such an old session would read as deleted and the window would move
/// on from a session that still exists (the risk the maintainer's decision of 2026-11-15, that a listing without the
/// carried session proves it deleted, brought with it).
///
/// The list shares this proof with the pane so it can drop an attachment after the selection changes.
/// A layer about a session ([`crate::session::Subject::session`]) and Rename's
/// unavailability keep the complete-listing rule, since they cannot see the query: a Rename editor open on a hidden
/// session deleted elsewhere stays open, and the helm refuses its save.
pub(crate) fn absent_while_named(collections: &Collections, key: &str, serves_named: bool) -> bool {
    serves_named
        && collections.meta(Collection::Sessions).is_some_and(|meta| {
            meta.availability == Availability::Available
                && meta.counts.as_ref().is_none_or(|counts| !counts.truncated)
                && !meta.selected_cut
        })
        && collections.get::<SessionRow>(key).is_none()
}

/// What the selection should become.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Change {
    /// It is right as it is.
    Keep,
    /// Open this session (automatically).
    Select(String),
    /// Nothing is left to open.
    Clear,
}

/// Where the selection should be, given what is selected, what is listed (without the sessions being deleted that may
/// not be opened automatically, unless one of them is selected), whether the selected session is proven gone
/// (`gone`, by any of the module docs' proofs), and the helm's preferences (its visit history and remembered last
/// selection).
pub(crate) fn settle(
    selected: Option<&str>,
    listed: &[Listed],
    gone: bool,
    preferences: Option<&Preferences>,
) -> Change {
    let excluded = match selected {
        Some(key) if listed.iter().any(|session| session.key == key) => return Change::Keep,
        // Not listed, but not proven gone either: a selection is never dropped on a partial listing.
        Some(_) if !gone => return Change::Keep,
        Some(key) => Some(key),
        None => None,
    };
    match automatic(listed, preferences, excluded) {
        Some(key) => Change::Select(key.to_owned()),
        None if selected.is_some() => Change::Clear,
        None => Change::Keep,
    }
}

/// `change`, held back while `deleting` (any Delete is still in flight, or a bulk Delete still has a row queued,
/// `super::bulk`): an automatic choice becomes [`Change::Clear`], so a selection proven gone is dropped with nothing
/// opened in its place (and with nothing selected, clearing changes nothing). The list settles again when the operation
/// store changes, so the choice is made once the last Delete has settled. The old app likewise dropped the deleted
/// session at once and deferred its pick while any delete was pending. Keeping and clearing pass through unchanged.
pub(crate) fn hold_for_deletes(change: Change, deleting: bool) -> Change {
    match change {
        Change::Select(_) if deleting => Change::Clear,
        change => change,
    }
}

/// `change`, held back while `kept_empty` (a launch went out while nothing was open, and nothing has been selected
/// since; see the module docs' "A launch keeps an empty selection empty"): an automatic choice becomes
/// [`Change::Keep`], so nothing opens. Only an automatic choice is held; the list never sets `kept_empty` while
/// something is selected, so keeping and clearing never meet it.
pub(crate) fn hold_for_launch(change: Change, kept_empty: bool) -> Change {
    match change {
        Change::Select(_) if kept_empty => Change::Keep,
        change => change,
    }
}

/// The automatic choice among `listed`: history outranks the remembered last selection, which outranks creation time.
///
/// The visit history is authoritative once it holds anything, even when the remembered last selection differs (an
/// upgraded helm whose history starts empty still reopens what was open). Visits that are not listed are skipped; ended
/// and stale sessions count like any other. `excluded` (the session that just went) is never chosen.
pub(crate) fn automatic<'a>(
    listed: &[Listed<'a>],
    preferences: Option<&Preferences>,
    excluded: Option<&str>,
) -> Option<&'a str> {
    let history = preferences.map_or(&[][..], |preferences| &preferences.visit_history[..]);
    let last = preferences
        .and_then(|preferences| preferences.last_selected.as_deref())
        .filter(|_| history.is_empty());
    history
        .iter()
        .map(String::as_str)
        .chain(last)
        .filter(|key| Some(*key) != excluded)
        .find_map(|key| listed.iter().find(|session| session.key == key))
        .map(|session| session.key)
        .or_else(|| newest_created(listed, excluded))
}

/// The newest-created session, by `created_at` rather than position (the list may be in any order). A zero stamp is
/// unknown, not 1970, so such rows are no candidates; if no row has a stamp, the first listed row wins. Equal stamps
/// (one-second granularity makes them ordinary) keep the listing's order: the first of the newest wins.
pub(crate) fn newest_created<'a>(listed: &[Listed<'a>], excluded: Option<&str>) -> Option<&'a str> {
    let mut eligible = listed
        .iter()
        .filter(|session| Some(session.key) != excluded);
    eligible
        .clone()
        .filter(|session| session.row.info.created_at > 0)
        // `min_by` over the reversed comparison returns the FIRST maximum; `max_by` would return the last.
        .min_by(|a, b| b.row.info.created_at.cmp(&a.row.info.created_at))
        .or_else(|| eligible.next())
        .map(|session| session.key)
}

/// What the automatic seen mark last acted on: the open session and its activity. The mark is due whenever this
/// changes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Stamped(Option<(String, i64)>);

/// The session a UI session brought back as the open one, until the automatic seen mark has looked at it once.
///
/// Why it exists: a manual Mark unread sticks until the user leaves and returns or new output arrives (R-91S3P), and
/// neither an app start nor a reset is a return. [`Stamped`] cannot tell, since it starts empty with every UI session.
///
/// Two sessions count as brought back: the one still selected when the UI session begins (a reset keeps the
/// selection), and, while nothing has been open yet in this UI session, an automatic pick of the latest visit, which is
/// what an app start opens. The pick may come later than the first settle, when the first list has no rows. Any other
/// automatic pick was not what the user last had open, so it is marked as an ordinary opening is: an older visit
/// chosen because the latest one is not listed, or a session chosen only for being the newest.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum BroughtBack {
    /// The list has not settled yet in this UI session.
    #[default]
    Unsettled,
    /// The list has settled, and nothing has been open yet in this UI session.
    NothingYet,
    /// This session was brought back, and the seen mark has not looked at its row yet.
    Session(String),
    /// Nothing was brought back, or the seen mark has looked at it, or the user has left it.
    Done,
}

impl BroughtBack {
    /// Take note of a settle that found `selected` open and decided `change`, before its seen mark is judged.
    pub(crate) fn note(
        &mut self,
        selected: Option<&str>,
        change: &Change,
        preferences: Option<&Preferences>,
    ) {
        *self = match (&*self, selected, change) {
            (Self::Session(_) | Self::Done, ..) => return,
            (Self::Unsettled, Some(key), _) => Self::Session(key.to_owned()),
            // The list had settled with nothing open, so this session is one the user opened since.
            (Self::NothingYet, Some(_), _) => Self::Done,
            (_, None, Change::Select(key)) if latest_visit(preferences) == Some(key) => {
                Self::Session(key.clone())
            }
            (_, None, Change::Select(_)) => Self::Done,
            (_, None, _) => Self::NothingYet,
        };
    }

    /// The session brought back, while the seen mark has not looked at it.
    pub(crate) fn session(&self) -> Option<&str> {
        match self {
            Self::Session(key) => Some(key),
            _ => None,
        }
    }

    /// Forget the session once the seen mark has judged `open`: it looked at the session's row, whose activity
    /// [`Stamped`] now holds, or the user is no longer in the session. A row the store does not hold yet was not
    /// looked at, so the session stays remembered through [`Open::Hidden`].
    pub(crate) fn judged(&mut self, open: Open) {
        if let Self::Session(key) = self
            && !matches!(open, Open::Hidden(hidden) if hidden == key)
        {
            *self = Self::Done;
        }
    }
}

/// The session the user last had open, as the helm remembers it: the first entry of the visit history, or the
/// remembered last selection while the history is empty (an upgraded helm's).
fn latest_visit(preferences: Option<&Preferences>) -> Option<&str> {
    let preferences = preferences?;
    preferences
        .visit_history
        .first()
        .or(preferences.last_selected.as_ref())
        .map(String::as_str)
}

/// The open session as the automatic seen mark sees it.
#[derive(Clone, Copy)]
pub(crate) enum Open<'a> {
    /// No session is open.
    Nothing,
    /// The session filed under this key is open but the store holds no row for it. The helm carries the open session
    /// even when a filter or its cap leaves it out of the list, so this is the gap before the query naming it is
    /// answered, or a key that names no session. Its activity is unknown, not gone.
    Hidden(&'a str),
    /// The open session with its row, listed or carried outside the list ([`crate::session_list::filters`], "The query
    /// names the open session").
    Shown(Listed<'a>),
}

/// The seen mark the open session `open` is due, if any: its new memory, and the session and activity stamp to send
/// when one is due (`None` when the memory changed but nothing needs marking, which still has to be remembered).
/// Nothing is ever due for an [`Open::Hidden`] session, since its row is unknown. The memory is kept when it is that
/// session's own, so its reappearance with the same activity marks nothing; any other memory is forgotten, so a session
/// the user opened while it was hidden is marked once it shows.
///
/// Every shown session is eligible, stale and ended ones included (the maintainer's decision of 2026-11-16, which
/// reversed the old app's rule of skipping both), except a retired containerized session: the helm's seen route
/// refuses one, so a mark would only log that refusal. Eligibility is not part of the memory: the old app's stale and
/// ended conditions could change under an open session and needed it, but the helm never turns an existing session's
/// launch into the retired container choice, so retirement is fixed for a session.
///
/// A muted session is marked too, though it never shows as unseen: the end of a timed mute covers only what happened
/// up to its deadline (R-5PHKR), so without a mark of its own a session the user is looking at could turn unread as its
/// mute ends.
///
/// `brought_back` names the session this UI session brought back as the open one, until this function has judged its
/// row once ([`BroughtBack`]). If the helm holds no seen record of it, nothing is sent: the user marked it unread and
/// has not left it, or it was never marked, and showing it again is no evidence that they looked (R-91S3P). Its
/// activity is remembered all the same, so later output marks it as usual. A record that is only older than the
/// activity is no Mark unread, so such a session is marked at once.
///
/// NOTE: Treating every hidden session as nothing open, or every one as no change, would be wrong though either looks
/// simpler. Forgetting the open session's own memory makes its reappearance (the filter cleared, the cap no longer
/// cutting it) mark it seen again, undoing a manual Mark unread of a session the user never left. Keeping a memory of
/// another session means that leaving for a session the listing also hides (the quick switcher reaches any session)
/// and coming back is never noticed, so the return does not mark the session seen, as R-91S3P asks.
pub(crate) fn seen_due(
    open: Open,
    stamped: &Stamped,
    brought_back: Option<&str>,
) -> Option<(Stamped, Option<(String, i64)>)> {
    let open = match open {
        Open::Hidden(key) => {
            let own = stamped
                .0
                .as_ref()
                .is_some_and(|(stamped, _)| stamped == key);
            let forgotten = Stamped::default();
            return (!own && *stamped != forgotten).then_some((forgotten, None));
        }
        Open::Nothing => None,
        Open::Shown(open) => Some(open),
    };
    let next = Stamped(open.map(|open| (open.key.to_owned(), open.row.info.effective_activity())));
    if &next == stamped {
        return None;
    }
    let send = open
        .filter(|open| !super::retired::is(open.row) && super::status::past_seen_mark(open.row))
        .filter(|open| brought_back != Some(open.key) || open.row.seen_activity_at.is_some())
        .map(|open| (open.key.to_owned(), open.row.info.effective_activity()));
    Some((next, send))
}

/// The seen mark leaving the open session is due, if any (R-G6GBH's on-leave refresh): the session the memory names
/// (`stamped`) is no longer the one open (`open`), and its row (`row_of`, by that key) is a running session that reads
/// as seen, is not muted, and is not a retired containerized one. Then its current activity is marked seen once more,
/// which moves the helm's time of the mark up to now while its host is reachable (R-E3168).
///
/// Why only then: a running session's supervisor holds minor activity updates back and publishes them later, dated by
/// when it sampled them (R-QRGDS, R-3YG7J), so output the user watched can reach the row only after they left it. The mark's own time is
/// what keeps that late stamp seen (R-ZYMSN), and this is the last moment the user is known to have looked. Other
/// statuses publish their activity at once (R-88N50), so the marks taken while the session was open already cover it.
///
/// A row that reads unseen is left alone: the user marked the open session unread (R-91S3P), or output arrived whose
/// automatic mark the helm has not confirmed yet, and refreshing either would mark read what the user has not seen. So
/// is a session with a manual Mark read or Mark unread still in flight (`seen_pending`, by that key): until the helm
/// answers, the row still shows the record from before it, so a Mark unread picked just before switching away would
/// otherwise be overwritten by this mark if the helm applied the two in that order. A muted row is not
/// refreshed either (R-PB3GC): it shows nothing as unseen, and the end of its mute records a mark time of its own
/// (R-5PHKR). The helm refuses a retired session's seen write. Nothing is due when the
/// memory names no session, or when the session it names has no row any more.
pub(crate) fn leave_due<'a>(
    stamped: &Stamped,
    open: Option<&str>,
    row_of: impl FnOnce(&str) -> Option<&'a SessionRow>,
    seen_pending: impl FnOnce(&str) -> bool,
) -> Option<(String, i64)> {
    let (key, _) = stamped.0.as_ref()?;
    if open == Some(key.as_str()) || seen_pending(key) {
        return None;
    }
    let row = row_of(key)?;
    (matches!(row.info.status, SessionStatus::Running)
        && !super::status::unseen(row)
        && !super::status::muted(row)
        && !super::retired::is(row))
    .then(|| (key.clone(), row.info.effective_activity()))
}

/// The helm's preferences row, if the snapshot carried it.
pub(crate) fn preferences(collections: &Collections) -> Option<&Preferences> {
    collections.get::<Preferences>(PREFERENCES_KEY)
}

/// Open `key` because the user chose it (a click): select it, remember it with the helm, and have its terminal take
/// focus. Choosing the open session again sends nothing, but still focuses its terminal.
///
/// Called from the click's handler, so the mark taken here is the click's own: the focus coordinator counts a press as
/// it goes down, before any handler runs.
pub(crate) fn choose(key: &str, cx: &mut App) {
    // Recorded before the selection changes, so the pane finds the choice whichever of the two it hears about first.
    session_pane::chosen(key, Mark::take(cx), cx);
    select(key, cx);
}

/// Open `key` because the user switched to it themselves in `window` (a click or keyboard press on its row, or a quick
/// switcher pick): [`choose`] it, then, if `window` is active and the session reads as waiting, tell the helm the user
/// attended to it (the module docs, "The user's own switch is attention").
///
/// `seen_as` is the row the caller picked from, when it has one of its own: the quick switcher reads every session on
/// every host, while the store holds only what the sidebar's query returned and the open session, so a session the
/// sidebar filters out or a cap cuts has no row there. The store's row wins when there is one, being the newer.
pub(crate) fn switch_to(key: &str, seen_as: Option<&SessionRow>, window: &Window, cx: &mut App) {
    let waiting = reads_waiting(key, seen_as, cx);
    choose(key, cx);
    if waiting {
        attend(key, window, cx);
    }
}

/// Whether `key` reads as waiting ([`SessionRow::effectively_waiting`]): by the store's row, or else by `seen_as`.
fn reads_waiting(key: &str, seen_as: Option<&SessionRow>, cx: &App) -> bool {
    let stored = session::current_store(cx).and_then(|store| {
        store
            .read(cx)
            .collections()
            .get::<SessionRow>(key)
            .map(SessionRow::effectively_waiting)
    });
    stored.unwrap_or_else(|| seen_as.is_some_and(SessionRow::effectively_waiting))
}

/// Send the `switch` attention signal for `key`, the session the user just switched to while it read as waiting, if
/// `window` is active ([`ticker::is_active`], which honors the test bridge's override).
fn attend(key: &str, window: &Window, cx: &mut App) {
    if ticker::is_active(window, cx) {
        send_attention(key, SessionAttention::Switch, None, cx);
    }
}

/// Send the attention signal `kind` for `key`, a session that read as waiting when the user switched to it (`switch`)
/// or acted on it in the session pane (`interaction`, from `session_pane`). The caller has already checked that this
/// happened in an active window and that the session reads as waiting; the pane's throttled signal is sent after the
/// event, when the window may no longer be active. Sent unordered, since nothing else the window sends depends on it,
/// and best effort like the seen mark: a lost one leaves the mark (or the alert) until the next signal or keystroke
/// withdraws it, so a failure is logged, never shown.
///
/// `age` is how long ago the user acted, for a signal sent later than that (the pane's trailing interaction signal), so
/// the helm dates the attention by the act, not the send; `None` means now.
pub(crate) fn send_attention(
    key: &str,
    kind: SessionAttention,
    age: Option<std::time::Duration>,
    cx: &mut App,
) {
    let path = match ApiPath::api(&["sessions", key, "attention"]) {
        Ok(path) => path,
        Err(error) => {
            tracing::warn!(%error, "could not tell the helm the user attended to the session");
            return;
        }
    };
    let request = SessionAttentionRequest {
        kind,
        // Saturating: an age past `u32` milliseconds is far past the helm's limit, which refuses it either way.
        age_ms: age.map(|age| u32::try_from(age.as_millis()).unwrap_or(u32::MAX)),
    };
    operations::send_unordered(
        Method::Post,
        path,
        // A unit enum in a struct always encodes, so `json!` cannot fail here.
        Some(serde_json::json!(request)),
        "POST /api/sessions/[session]/attention",
        cx,
        |answer, _| {
            if let Err(reason) = answer {
                tracing::warn!(
                    ?reason,
                    "could not tell the helm the user attended to the session"
                );
            }
        },
    );
}

/// Open `key` because the selection rules chose it: select it and remember it with the helm, as for a click, but move
/// no focus; its terminal becomes home. Opening the open session again does nothing at all.
pub(crate) fn open_automatically(key: &str, cx: &mut App) {
    select(key, cx);
}

/// Select `key` and, if that changed the selection, remember it with the helm.
fn select(key: &str, cx: &mut App) {
    if local_state::select(key, cx) {
        remember(key, cx);
    }
}

/// Write `key` as the helm's `last_selected` preference, which also moves it to the front of the visit history.
pub(crate) fn remember(key: &str, cx: &mut App) {
    put(
        ApiPath::api(&["preferences"]),
        serde_json::json!({ "last_selected": key }),
        "PUT /api/preferences",
        "remember the selected session",
        cx,
    );
}

/// Record `activity` as the activity the open session `key` was seen at, with the route's own request type, which the
/// manual toggle sends too ([`super::seen`]).
pub(crate) fn mark_seen(key: &str, activity: i64, cx: &mut App) {
    let request = SessionSeenRequest {
        seen_activity_at: Some(activity),
    };
    put(
        ApiPath::api(&["sessions", key, "seen"]),
        // An optional integer always encodes, so `json!` (which panics on a failed encode) cannot fail here.
        serde_json::json!(request),
        "PUT /api/sessions/[session]/seen",
        "mark the open session seen",
        cx,
    );
}

/// Send a `PUT` whose reply nobody waits for, as a keyless write ([`operations::send`]): nothing draws it busy and the
/// operation store keeps no refusal for it. A failure is logged as `what`, never shown: both writes here are best
/// effort, and the next one corrects a lost one (the module docs say what a failed seen mark costs). That covers a
/// refusal, a command the channel lost, and a path that cannot be built (a key holding a slash, which no helm serves)
/// alike. `shown` names the route in a refusal the helm sent without words, the way the manual seen toggle's command
/// names its own. Nothing is sent while the window is inert.
fn put(
    path: Result<ApiPath, PathError>,
    body: serde_json::Value,
    shown: &'static str,
    what: &'static str,
    cx: &mut App,
) {
    let path = match path {
        Ok(path) => path,
        Err(error) => {
            tracing::warn!(%error, "could not {what}");
            return;
        }
    };
    operations::send(
        Method::Put,
        path,
        Some(body),
        shown,
        cx,
        move |answer, _| {
            if let Err(reason) = answer {
                tracing::warn!(?reason, "could not {what}");
            }
        },
    );
}
