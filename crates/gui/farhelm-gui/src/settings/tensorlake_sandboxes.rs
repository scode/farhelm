//! Settings → Tensorlake's **Sandboxes not on this helm**: the sandboxes with Farhelm's reserved name prefixes that no
//! host, recipe build or preparation on this helm owns, each with a confirmed Delete that terminates it and deletes its
//! snapshots.
//!
//! `CONTRACT/environments-recipes.md` (the Sandboxes not on this helm rules, R-HXMHF to R-XAR5F); R-E34X2 (the
//! Tensorlake settings routes' bound) and `crates/farhelm-helm/src/tensorlake/CONTRACT.md`. Ported from the old app's
//! `OrphanList` (`tensorlake/orphans.rs`) and its look from the `.tensorlake-orphans*` rules in `app.css`, all at
//! reference commit `24bc0580`, with the old words. Here's the TLDR of its rules:
//!
//! - **Shown with a saved key.** The list needs the saved API key, so it reads nothing and is not drawn while the
//!   opening's account says no key is saved, unless something is left to show (rows, a failure, an open question).
//!   With a key it stays drawn even when empty, with its heading and Refresh (R-R0GSG).
//! - **Read when it can change, never on a timer.** The list is not pushed, and reading it lists the user's whole
//!   Tensorlake account, so it is read only when its answer can have changed: when the account read first says a key is
//!   saved (the opening), on Refresh, after a Save or Clear of the key in either form of this opening, after every
//!   answer to a Delete while a key is saved, and when the pushed hosts list gains or loses a Tensorlake host, which
//!   changes what this helm owns. It is never read again on other changes of the fleet; the old list re-read on every
//!   fleet notice while healthy (decided by the migration's coordinator on 2026-11-15).
//! - **A key change retires the old key's list.** A Save or Clear of the key in either form (Tensorlake or Credentials)
//!   closes an open Delete question and drops the rows, errors and checked time at once, before any read answers, also
//!   when the save's answer could not be decoded and the account is being read again. A Delete confirmed while the save
//!   was out changes nothing here when it answers: it was asked about a row the old key listed, which the list no
//!   longer shows. It only ends its busy state and, with a key saved, has the list read once more, since the read the
//!   key change started runs beside the Delete and may have answered before it finished (R-B0TBS). Without this, the
//!   question (kept while Credentials is shown, and drawn again with Tensorlake) and the old rows would offer to delete
//!   what the old key listed.
//! - **Rounds.** Each read starts a new round, and only the newest round's answer is shown: two reads can be out at
//!   once (a Tensorlake host coming while the first read is out), and they answer in either order. Without this an
//!   older answer would end "Checking…" early, or replace a newer list with an older one. While the newest read is
//!   still out, an older reply for the same key still proves which cached discoveries entered cleanup, and drops those.
//!   Once the newest has answered, an older reply changes nothing, and a key change invalidates its evidence too.
//! - **What a read shows.** "Checking…" while the current round's read is out; then the rows, or "None found · checked
//!   <time>" when there are none. A discovery failure keeps the last discovery rows and shows the reason above them.
//!   Each answered read also gives the current cleanup rows, even during an outage. A cleanup supersedes discovery
//!   by ID and removes the cached discovery row, so finishing cleanup cannot bring that row back during the outage.
//! - **Delete always asks** inline under the list. The question names the sandbox, repeats its origin and last known
//!   state, warns about possible use elsewhere and starts on Cancel (R-AGMPB). The answer acts on the row as it was
//!   asked about. While a Delete is out, Refresh and every Delete are unavailable. Only the confirmed row says
//!   Deleting…. A row whose cleanup failed offers Retry cleanup, which asks the same question. A running cleanup shows
//!   Cleaning up…. Both come from the helm's list, so they survive closing Settings. A refused Delete shows the helm's
//!   words under the list, and the helm's answer at its bound (the cleanup carries on) is such a refusal; either way the
//!   list is read again, which shows how the cleanup stands, unless the key changed meanwhile ("A key change retires
//!   the old key's list"). The words go once a later read shows that the sandbox is gone (R-VB603, [`DeleteFailure`]).
//! - **Focus follows the sandbox.** A row's ids come from its sandbox's id, so its Delete keeps focus when a read moves
//!   the row (R-SAMRN, R-ZQ9X6). When a Delete goes away or becomes Cleaning up…, focus goes to Refresh instead of the
//!   closest control, which can be another sandbox's Delete ([`choices::RefreshFocus`]).
//! - **Plain commands beside the ordered ones.** Nothing here is a saved choice, so reads and Deletes skip the
//!   operation store, and Tensorlake can take long to answer, so both go out unordered
//!   ([`choices::read_route_unordered`], [`crate::operations::send_unordered`]) and hold up no other command. Every
//!   name, state and reason is the helm's or Tensorlake's, drawn as host text.
//! - **Times are the viewer's.** "None found · checked HH:MM" is the hours and minutes of the last answered read in the
//!   viewer's local time, as R-NQXPW asks and the old list showed it; a row's creation time is the app's stamp, to the
//!   second, in local time too ([`crate::local_time`]). The old creation time was UTC, to the minute; the maintainer
//!   decided on 2026-11-15 that the app's times are local. The read's instant is kept, not its words, so a zone change
//!   shows at the next draw; a clock at or before 1970 is broken, and "None found" then gives no time at all.
//!
//! NOTE: A successful Test no longer reads a failed list again, as the old list did after a rejected key was fixed
//! elsewhere; Refresh does (the coordinator's list of re-reads above, 2026-11-15).

use farhelm_helm_client::{Collections, Method};
use farhelm_proto::tensorlake::{OrphanCleanup, OrphanDiscovery, OrphanSandbox, OrphanSandboxList};
use farhelm_proto::ui_channel::{Availability, Collection, HostView};
use gpui::{
    AnyWindowHandle, App, Context, Div, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    Subscription, Window, div, px,
};
use std::collections::HashSet;

use super::card;
use super::choices;
use super::tensorlake_key::{TensorlakeAccount, path};
use crate::components::{Button, HoverHelp, Tier};
use crate::focus::Mark;
use crate::host_text::{self, HostSentence, HostText};
use crate::hosts::offers::HostKind;
use crate::layers::LayerId;
use crate::local_time::{self, Zone};
use crate::prompt::{self, Answer, Inline, Question};
use crate::session::{self, ObservingCurrent};
use crate::session_list::age;
use crate::theme::{self, metrics};
use crate::ticker;

/// The list's element id; its parts are `-refresh`, `-status`, `-error` and `-delete-error` after it, and a row's
/// `tensorlake-sandbox-<sandbox id>`, with `-details`, `-delete` and `-cleanup-error` after that.
pub(super) const ID: &str = "tensorlake-sandboxes";
const STATUS_ID: &str = "tensorlake-sandboxes-status";
const ERROR_ID: &str = "tensorlake-sandboxes-error";
const DELETE_ERROR_ID: &str = "tensorlake-sandboxes-delete-error";

/// The old words.
pub(super) const HEADING: &str = "Sandboxes not on this helm";
pub(super) const HELP: &str = "Farhelm sandboxes in your Tensorlake project that aren't tied to any host or running \
                               build here. Nothing is deleted automatically.";

/// Keep a sandbox's identity, state and cleanup failure together inside its row.
const ROW_GAP: f32 = 4.;

/// What the list knows of the account that decides whether and when it reads: whether a key is saved, and how many
/// key saves this opening has had. A change of either reads the list again (the module docs).
type KeyState = (bool, u64);

/// The pushed fleet's Tensorlake hosts, by id in the helm's order: a change reads the list again (the module docs).
type Sandboxed = Vec<i64>;

/// Why the last Delete did not finish, with what it takes to tell when that is over.
struct DeleteFailure {
    /// The helm's words.
    reason: HostText,
    /// The id of the sandbox they are about.
    sandbox: String,
    /// The round of the read that the Delete's own answer started, or the newest one if it started none. That read
    /// never ends the reason: some refusals are about a sandbox that then leaves the list, such as one a host of this
    /// helm now owns, and the words would go before anyone could read them.
    round: u64,
}

/// The list, a view of its own that the Tensorlake section makes with itself and keeps for the opening.
pub(super) struct Sandboxes {
    account: Entity<TensorlakeAccount>,
    /// Last successful discovery less any IDs the helm has since reported in cleanup.
    last_discovered: Vec<OrphanSandbox>,
    /// Current explicit cleanup from the last helm response, even if discovery failed.
    cleanups: Vec<OrphanSandbox>,
    /// List-level discovery or transport failure. Row cleanup failures remain attached to their rows.
    discovery_error: Option<HostText>,
    /// Whether the current round's read is out.
    checking: bool,
    /// When discovery last succeeded: `None` before that, then the instant in seconds
    /// since the epoch, worded as it is drawn, or `None` inside from a broken clock, which shows no time.
    checked_at: Option<Option<i64>>,
    /// The current round: one more for every read started. Only the current round can replace the displayed result.
    round: u64,
    /// The account state the list last acted on; `None` until the account read answers, and again after a key save
    /// retired the list while the account was unread ([`Sandboxes::follow_account`]).
    key: Option<KeyState>,
    /// The fleet's Tensorlake hosts as last seen; `None` until the hosts collection is first read whole.
    sandboxed: Option<Sandboxed>,
    /// The open Delete question, drawn under the rows until it is answered.
    question: Option<Inline<OrphanSandbox>>,
    /// The sandbox the last question asked about, whose failed cleanup's line the question replaces while it is open.
    asked: Option<String>,
    /// The sandbox whose Delete or Retry cleanup is out. The list stays busy even if a read drops that row.
    deleting: Option<String>,
    /// Why the last Delete did not finish, until a later read shows its sandbox gone
    /// ([`Sandboxes::settle_delete_failure`]), the next Delete is asked or the key changes.
    delete_failure: Option<DeleteFailure>,
    /// Refresh, where focus goes when an answer takes away the Delete that held it.
    refresh_focus: choices::RefreshFocus,
    _account: Subscription,
    _fleet: ObservingCurrent,
}

impl Sandboxes {
    /// Without a saved key the page has no Refresh button to receive a search handoff.
    pub(super) fn search_focus(&self) -> Option<gpui::FocusHandle> {
        self.key_saved().then(|| self.refresh_focus.refresh.clone())
    }

    /// The list over `account`, the opening's, in the dialog `surface`. It reads once the account says a key is saved.
    pub(super) fn new(
        account: Entity<TensorlakeAccount>,
        surface: Option<(AnyWindowHandle, LayerId)>,
        cx: &mut Context<Self>,
    ) -> Self {
        let observing = cx.observe(&account, |list: &mut Self, _, cx| list.follow_account(cx));
        let mut list = Sandboxes {
            account,
            last_discovered: Vec::new(),
            cleanups: Vec::new(),
            discovery_error: None,
            checking: false,
            checked_at: None,
            round: 0,
            key: None,
            sandboxed: None,
            question: None,
            asked: None,
            deleting: None,
            delete_failure: None,
            refresh_focus: choices::RefreshFocus::new(surface, cx),
            _account: observing,
            _fleet: session::observe_current(cx, |list: &mut Self, cx| list.follow_fleet(cx)),
        };
        // The fleet as it stands now is the memo a later change is told apart from, so the first push after opening
        // that adds a Tensorlake host still reads.
        list.sandboxed =
            session::current_store(cx).and_then(|store| sandboxed(store.read(cx).collections()));
        // The account may have answered already, when another section read it first.
        list.follow_account(cx);
        list
    }

    /// The account changed: read again if whether a key is saved, or which key it is, changed.
    ///
    /// Any Save or Clear of the key in this opening, from either key form, first retires what the list knew under the
    /// previous key ([`Sandboxes::retire_key`]), so nothing that key listed can be shown, or deleted, as if the new
    /// key had found it. That happens as soon as the account counts the save, even while it no longer knows the
    /// settings (a done save whose answer did not decode): the list then holds no key at all until the account's read
    /// answers, and reads afresh if it says a key is saved. A key cleared leaves the list empty and reading nothing.
    fn follow_account(&mut self, cx: &mut Context<Self>) {
        let account = self.account.read(cx);
        let saves = account.key_saves();
        let key_set = account.key_set();
        // `None` before the account first answered, and after a retirement while it was unread: nothing to retire.
        let replaced = self.key.is_some_and(|(_, seen)| seen != saves);
        let Some(saved) = key_set else {
            if replaced {
                self.retire_key();
                self.key = None;
                cx.notify();
            }
            return;
        };
        let now = (saved, saves);
        if self.key == Some(now) {
            return;
        }
        // With no key saved the list reads nothing, so it is emptied even on the first answer.
        if replaced || !saved {
            self.retire_key();
        }
        self.key = Some(now);
        if saved {
            self.read(cx);
        }
        cx.notify();
    }

    /// Forget everything the list knew under the key it last acted on: the open Delete question, the rows, the errors
    /// and the checked time, and end the current round, so only the read the key change starts can be shown (one sent
    /// earlier, while the save was out, carries the old key state and is ignored when it answers). A Delete still out
    /// stays busy until it answers; its answer is fenced to the key state it was asked under ([`Sandboxes::delete`]).
    fn retire_key(&mut self) {
        self.round += 1;
        self.checking = false;
        self.question = None;
        self.asked = None;
        self.last_discovered.clear();
        self.cleanups.clear();
        self.discovery_error = None;
        self.delete_failure = None;
        self.checked_at = None;
    }

    /// The store changed: read again if the fleet gained or lost a Tensorlake host. The first fleet seen only becomes
    /// the memo, and a hosts collection that is not available proves nothing.
    fn follow_fleet(&mut self, cx: &mut Context<Self>) {
        let Some(store) = session::current_store(cx) else {
            return;
        };
        let Some(now) = sandboxed(store.read(cx).collections()) else {
            return;
        };
        let changed = self.sandboxed.as_ref().is_some_and(|before| *before != now);
        self.sandboxed = Some(now);
        if changed && self.key_saved() {
            self.read(cx);
            cx.notify();
        }
    }

    /// Whether the account says a key is saved.
    fn key_saved(&self) -> bool {
        self.key.is_some_and(|(saved, _)| saved)
    }

    /// Start a new round. Only the current round can end "Checking…" and replace the list. A superseded reply for this
    /// key that arrives while the current round is out can still retire cached discoveries; one that arrives after it
    /// is older than what the list shows, and is ignored.
    fn read(&mut self, cx: &mut Context<Self>) {
        self.round += 1;
        self.checking = true;
        let round = self.round;
        let key = self.key;
        let list = cx.weak_entity();
        choices::read_route_unordered(
            path(&["orphans"]),
            "GET /api/tensorlake/orphans",
            cx,
            move |answer: Result<OrphanSandboxList, HostText>, cx| {
                let _ = list.update(cx, |list, cx| {
                    if list.key != key {
                        return;
                    }
                    if list.round == round {
                        list.answered(answer, cx);
                    } else if list.checking
                        && let Ok(answer) = answer
                    {
                        list.forget_discoveries_in_cleanup(&answer.cleanups);
                        list.refresh_focus.take_over(cx);
                        cx.notify();
                    }
                });
            },
        );
    }

    /// Apply a cleanup snapshot even during failed discovery. Once cleanup supersedes a discovery row, forget that
    /// row so it cannot reappear when cleanup ends during the outage. A transport failure gives no new snapshot.
    fn answered(&mut self, answer: Result<OrphanSandboxList, HostText>, cx: &mut Context<Self>) {
        self.checking = false;
        match answer {
            Ok(OrphanSandboxList {
                discovery,
                cleanups,
            }) => {
                let discovered = matches!(discovery, OrphanDiscovery::Ok { .. });
                match discovery {
                    OrphanDiscovery::Ok { sandboxes } => {
                        self.last_discovered = sandboxes;
                        self.discovery_error = None;
                        self.checked_at = Some(age::seconds(ticker::wall_now(cx)));
                    }
                    OrphanDiscovery::Failed { reason } => {
                        self.discovery_error = Some(HostText::from_host(reason));
                    }
                }
                self.forget_discoveries_in_cleanup(&cleanups);
                self.cleanups = cleanups;
                if discovered {
                    self.settle_delete_failure();
                }
            }
            Err(reason) => self.discovery_error = Some(reason),
        }
        self.refresh_focus.take_over(cx);
        cx.notify();
    }

    /// The current round's read listed the account: drop the last Delete's reason if that read is newer than the one the
    /// Delete's answer started and has the sandbox neither among the discovered ones nor in cleanup. A failed discovery
    /// proves nothing, so it never gets here.
    fn settle_delete_failure(&mut self) {
        let Some(failure) = &self.delete_failure else {
            return;
        };
        let mut rows = self.last_discovered.iter().chain(&self.cleanups);
        if self.round > failure.round && !rows.any(|row| row.id == failure.sandbox) {
            self.delete_failure = None;
        }
    }

    /// A cleanup row supersedes the matching cached discovery until discovery succeeds again. Even a superseded
    /// reply may supply the only evidence of cleanup if it has finished by the time the current read answers.
    fn forget_discoveries_in_cleanup(&mut self, cleanups: &[OrphanSandbox]) {
        let cleanup_ids: HashSet<_> = cleanups.iter().map(|row| row.id.as_str()).collect();
        self.last_discovered
            .retain(|row| !cleanup_ids.contains(row.id.as_str()));
    }

    /// Refresh: read again. Does nothing while a read or a Delete is out, when Refresh is busy. Refresh is drawn only
    /// with a key saved, so that needs no check here.
    fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.checking || self.deleting.is_some() {
            return;
        }
        self.read(cx);
        cx.notify();
    }

    /// The user pressed `row`'s Delete or Retry cleanup at `mark`: ask, inline, whether to delete it.
    fn ask(
        &mut self,
        row: OrphanSandbox,
        mark: &Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.deleting.is_some() || row.cleanup == Some(OrphanCleanup::Running) {
            return;
        }
        self.delete_failure = None;
        self.asked = Some(row.id.clone());
        let name = HostText::from_host(row.name.clone());
        // A tag doesn't name the computer. A false flag covers both our own tag and no recognizable tag.
        let warning = if row.from_another_helm {
            "This sandbox is from another helm and may still be in use on another computer."
        } else {
            "This sandbox may still be in use elsewhere."
        };
        // A cleanup replaces the discovery row. Keep its reason visible while the question hides
        // the row's error, since the sandbox itself may already be gone.
        let (label, value) = match &row.cleanup {
            Some(OrphanCleanup::Failed { reason }) => ("Cleanup unfinished: ", reason),
            _ => ("Last known state: ", &row.state),
        };
        let state = HostSentence::new("tensorlake-sandboxes-question-state")
            .text(label)
            .host(&HostText::from_host(value.clone()));
        let list = cx.weak_entity();
        let question = Question::new(
            HostSentence::new(SharedString::from(format!("{ID}-question")))
                .text("Delete sandbox ")
                .host(&name)
                .text("?"),
            Answer::new(
                "Delete sandbox",
                HoverHelp::tooltip(
                    "Terminate this sandbox and delete its files, sessions and snapshots",
                ),
                Tier::Danger,
            ),
            row,
        )
        .line(warning)
        .line(state)
        .line(
            "Its files, sessions and snapshots will be deleted, except any snapshot that a recipe on this helm uses as \
             its base.",
        )
        .cancel_answer(Answer::new(
            "Cancel",
            HoverHelp::tooltip("Keep this sandbox"),
            Tier::Neutral,
        ))
        // R-AGMPB: the sandbox may still hold someone else's work.
        .starts_on_cancel();
        let question = prompt::ask_inline(
            question,
            mark,
            move |row, _, cx| {
                let _ = list.update(cx, |list, cx| list.delete(row, cx));
            },
            window,
            cx,
        );
        // While the question was open focus was on its answers, so a read that took a Delete away moved nothing then.
        // The answer gives focus back to where it was, which on macOS need not be this row's Delete.
        question.on_answered(cx, |list, cx| list.refresh_focus.take_over(cx));
        self.question = Some(question);
        cx.notify();
    }

    /// Read again after Delete. On success, remove the deleted ID immediately so a failed follow-up cannot keep
    /// showing it as a leftover or a cleanup that needs retrying.
    ///
    /// The answer changes the list only if the key state is still the one the Delete was asked under. After a Save or
    /// Clear of the key meanwhile, the list has dropped the row it was asked about, and a refusal would describe a row
    /// no longer shown. The list is then only read once more, if a key is saved: the read the key change started runs
    /// beside this Delete and may have answered before it finished (R-B0TBS). Whatever key state holds, the answer ends
    /// the Delete's busy state.
    fn delete(&mut self, row: OrphanSandbox, cx: &mut Context<Self>) {
        self.asked = None;
        if self.deleting.is_some() {
            return;
        }
        let id = row.id;
        let path = match path(&["orphans", &id]) {
            Ok(path) => path,
            Err(error) => {
                self.delete_failure = Some(DeleteFailure {
                    reason: HostText::from_host(error.to_string()),
                    sandbox: id,
                    round: self.round,
                });
                cx.notify();
                return;
            }
        };
        let list = cx.weak_entity();
        let key = self.key;
        let target = id.clone();
        let sent = crate::operations::send_unordered(
            Method::Delete,
            path,
            None,
            "DELETE /api/tensorlake/orphans/[sandbox]",
            cx,
            move |answer, cx| {
                let _ = list.update(cx, |list, cx| {
                    list.deleting = None;
                    let mut refused = None;
                    if list.key == key {
                        match answer {
                            Ok(_) => {
                                list.last_discovered.retain(|row| row.id != id);
                                list.cleanups.retain(|row| row.id != id);
                                list.refresh_focus.take_over(cx);
                            }
                            Err(reason) => refused = Some(reason),
                        }
                    }
                    if list.key_saved() {
                        list.read(cx);
                    }
                    // After the read, whose round the reason has to outlive.
                    if let Some(reason) = refused {
                        list.delete_failure = Some(DeleteFailure {
                            reason,
                            sandbox: id,
                            round: list.round,
                        });
                    }
                    cx.notify();
                });
            },
        );
        self.deleting = sent.then_some(target);
        cx.notify();
    }

    /// Whether a Delete here still needs the person: its question is open (drawn or kept while another page is shown)
    /// or a confirmed Delete is out. A closing Save that finishes meanwhile leaves Settings open (R-56SP9), so the
    /// question is not dismissed unanswered and a Delete still out is not closed over. An ordinary close does not wait
    /// for this (R-NR1D5).
    pub(super) fn delete_active(&self, cx: &App) -> bool {
        self.deleting.is_some()
            || self
                .question
                .as_ref()
                .is_some_and(|question| question.is_open(cx))
    }

    /// The sandbox the question asks about while it is open.
    fn asking_about(&self, cx: &App) -> Option<&String> {
        self.question
            .as_ref()
            .filter(|question| question.is_open(cx))
            .and(self.asked.as_ref())
    }

    /// Whether the list is drawn: with a saved key, or while it still has something to show (the module docs).
    fn drawn(&self, cx: &App) -> bool {
        self.key_saved()
            || !self.last_discovered.is_empty()
            || !self.cleanups.is_empty()
            || self.discovery_error.is_some()
            || self.asking_about(cx).is_some()
            || self.delete_failure.is_some()
    }

    /// One row: the sandbox's name, its state with "from another helm" and its creation time (in `zone`, the viewer's),
    /// a failed cleanup's reason, and the action or progress for this sandbox.
    fn row(&self, row: &OrphanSandbox, zone: Zone, cx: &Context<Self>) -> Div {
        let palette = theme::palette(cx);
        let id = format!("tensorlake-sandbox-{}", row.id);
        let mut details = HostSentence::new(SharedString::from(format!("{id}-details")))
            .host(&HostText::from_host(row.state.clone()));
        if row.from_another_helm {
            details = details.text(" · from another helm");
        }
        if let Some(created) = row.created_at {
            let created = local_time::stamp(created / 1000, zone);
            details = details.text(format!(" · Created {created}"));
        }
        let cleanup_failure = match &row.cleanup {
            Some(OrphanCleanup::Failed { reason }) if self.asking_about(cx) != Some(&row.id) => {
                let line = format!("{id}-cleanup-error");
                let sentence = HostSentence::new(SharedString::from(line.clone()))
                    .text("Cleanup unfinished: ")
                    .host(&HostText::from_host(reason.clone()));
                Some(
                    choices::outcome_line(line, Role::Alert, theme::color(palette.danger))
                        .aria_label(sentence.accessible_name())
                        .child(sentence),
                )
            }
            _ => None,
        };
        let (label, help) = match row.cleanup {
            Some(OrphanCleanup::Running) => (
                "Cleaning up…",
                "Cleanup is running. Click Refresh to check if it finished.",
            ),
            Some(OrphanCleanup::Failed { .. }) => (
                "Retry cleanup",
                "Retry deleting this sandbox and its snapshots (asks to confirm)",
            ),
            None => (
                "Delete",
                "Delete this sandbox and its snapshots (asks to confirm)",
            ),
        };
        // A fleet change can report cleanup running before Delete answers. That row already has
        // the helm's progress and must give up focus to Refresh.
        let running = row.cleanup == Some(OrphanCleanup::Running);
        let (label, help) = if !running && self.deleting.as_deref() == Some(row.id.as_str()) {
            ("Deleting…", "Deleting this sandbox and its snapshots")
        } else {
            (label, help)
        };
        let weak = cx.weak_entity();
        let asked = row.clone();
        let delete = Button::new(
            format!("{id}-delete"),
            label,
            HoverHelp::tooltip(help),
            Role::Button,
        )
        .tier(Tier::Neutral)
        // Busy, not disabled, while a Delete is out, so the Delete that was confirmed gets focus back from the question
        // and keeps it (R-7P3DR); only a running cleanup offers nothing to press.
        .busy(self.deleting.is_some())
        .disabled(running)
        .on_click(move |_, window, cx| {
            let mark = Mark::take(cx);
            let asked = asked.clone();
            let _ = weak.update(cx, |list, cx| list.ask(asked, &mark, window, cx));
        });
        div()
            .debug_selector(move || id.clone())
            .flex()
            .items_center()
            .gap(px(10.))
            .min_w_0()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap(px(ROW_GAP))
                    .child(
                        div()
                            .text_size(metrics::TEXT_MD)
                            .text_color(theme::color(palette.fg_0))
                            .child(host_text::element(&HostText::from_host(row.name.clone()))),
                    )
                    .child(
                        div()
                            .text_size(metrics::TEXT_SM)
                            .text_color(theme::color(palette.fg_1))
                            .child(details),
                    )
                    .children(cleanup_failure),
            )
            .child(div().flex_none().child(delete))
    }

    /// A status line: "Checking…" or "None found · checked <time>".
    fn status(text: SharedString, cx: &App) -> gpui::Stateful<Div> {
        choices::outcome_line(
            STATUS_ID,
            Role::Status,
            theme::color(theme::palette(cx).fg_1),
        )
        .aria_label(text.clone())
        .child(text)
    }
}

impl Render for Sandboxes {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.drawn(cx) {
            // Hidden rather than empty: an empty child would still take a gap in the section's column.
            return div().id(ID).hidden();
        }
        let weak = cx.weak_entity();
        let refresh = self.key_saved().then(|| {
            // Refresh is a safe replacement even while the user is editing the key.
            crate::focus::card_replacement(&self.refresh_focus.refresh, window, cx);
            Button::new(
                format!("{ID}-refresh"),
                "Refresh",
                HoverHelp::tooltip("Check Tensorlake again for sandboxes not on this helm"),
                Role::Button,
            )
            .tier(Tier::Neutral)
            .compact()
            .focus(&self.refresh_focus.refresh)
            // Busy, not disabled, so a Refresh pressed by keyboard keeps focus while its read is out.
            .busy(self.deleting.is_some() || self.checking)
            .on_click(move |_, _, cx| {
                let _ = weak.update(cx, |list, cx| list.refresh(cx));
            })
        });
        let heading = card::heading(
            HEADING,
            None,
            refresh.map(IntoElement::into_any_element),
            cx,
        )
        .id(SharedString::from(format!("{ID}-heading")))
        .role(Role::Heading)
        .aria_label(HEADING);
        let zone = local_time::zone(cx);
        let status = if self.checking {
            Some(Self::status("Checking…".into(), cx))
        } else if self.last_discovered.is_empty()
            && self.cleanups.is_empty()
            && self.discovery_error.is_none()
        {
            self.checked_at.map(|checked| {
                let words = match checked {
                    Some(at) => format!("None found · checked {}", local_time::clock(at, zone)),
                    None => "None found".to_owned(),
                };
                Self::status(words.into(), cx)
            })
        } else {
            None
        };
        let discovery_error = self.discovery_error.as_ref().map(|reason| {
            choices::host_failure_line(
                ERROR_ID,
                HostSentence::new(ERROR_ID)
                    .text("Could not refresh sandbox list: ")
                    .host(reason),
                cx,
            )
            .into_any_element()
        });
        let rows = discovery_error
            .into_iter()
            .chain(status.into_iter().map(IntoElement::into_any_element))
            .chain(
                self.last_discovered
                    .iter()
                    .chain(&self.cleanups)
                    .map(|row| self.row(row, zone, cx).into_any_element()),
            );
        div()
            .id(ID)
            .role(Role::Region)
            .aria_label(HEADING)
            .flex()
            .flex_col()
            .gap(px(8.))
            .w_full()
            .min_w_0()
            .child(heading)
            .child(card::rows(
                rows.chain(
                    self.question
                        .as_ref()
                        .filter(|question| question.is_open(cx))
                        .cloned()
                        .map(IntoElement::into_any_element),
                )
                .chain(self.delete_failure.as_ref().map(|failure| {
                    choices::host_failure_line(
                        DELETE_ERROR_ID,
                        HostSentence::new(DELETE_ERROR_ID).host(&failure.reason),
                        cx,
                    )
                    .into_any_element()
                })),
                cx,
            ))
            .child(choices::help(HELP, cx))
    }
}

/// Paint the retained row and the alert that follows a refused Retry cleanup in Settings.
#[cfg(test)]
pub(crate) fn cleanup_key_refusal_for_golden(cx: &mut App) -> gpui::AnyView {
    use gpui::AppContext as _;

    let account = cx.new(TensorlakeAccount::new);
    cx.new(|cx| {
        let mut list = Sandboxes::new(account, None, cx);
        list.key = Some((true, 0));
        list.cleanups.push(OrphanSandbox {
            id: "sb-3".into(),
            name: "farhelm-build-fixture-rust-dev".into(),
            created_at: None,
            state: "Cleanup unfinished".into(),
            from_another_helm: false,
            cleanup: Some(OrphanCleanup::Failed {
                reason: "snapshot cleanup blocked".into(),
            }),
        });
        list.delete_failure = Some(DeleteFailure {
            reason: HostText::from_host(
                "This cleanup belongs to a different Tensorlake API key. Restore the key that started it to retry.",
            ),
            sandbox: "sb-3".into(),
            round: list.round,
        });
        list
    }).into()
}

/// The fleet's Tensorlake hosts ([`Sandboxed`]), or `None` while the hosts collection is missing or not available,
/// when what it lists proves nothing about what this helm owns.
fn sandboxed(collections: &Collections) -> Option<Sandboxed> {
    let meta = collections.meta(Collection::Hosts)?;
    if meta.availability != Availability::Available {
        return None;
    }
    Some(
        collections
            .ordered::<HostView>()
            .into_iter()
            .filter(|host| HostKind::of(host).is_a_tensorlake_sandbox())
            .map(|host| host.id)
            .collect(),
    )
}
