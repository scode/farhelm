//! One press can stop several sessions and freeze others the marked bar never saw.
//! Keep those two sets distinct. Only the presented marks can become Stop targets.
//! The unfiltered activity read tells us what else would freeze, even on a quiet host.
//!
//! The bar, the menu and the prompt carry the same frozen guards. The live store can veto
//! a target at any point. Only a new question shown on screen can authorize a changed guard.

mod dispatch;

use farhelm_helm_client::Collections;
use farhelm_proto::{
    HostStopSessionTarget, SessionStopRequest,
    ui_channel::{HostStateView, HostView, SessionRow},
};
use gpui::{
    AnyWindowHandle, App, AppContext as _, Context, EntityId, FontWeight, IntoElement,
    ParentElement, Render, SharedString, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    rc::Rc,
};

use super::{
    SessionList,
    availability::Blocker,
    bulk::{self, BulkQuestion, Status},
    environment::{self, Environment, HostActivity, StopDisposition, Verb},
    marking, menu, retired, stop,
};
use crate::{
    components::{HoverHelp, Tier},
    environment_ui::{self, CHECKING, EARLIER_CHECK, ProviderUi},
    focus::{self, Mark},
    host_text::{HostSentence, HostText, Line},
    layers,
    operations::Work,
    prompt::{self, Answer, Question},
    session,
    theme::{self, metrics},
};

/// Busy rows still belong to the offer. Refusing one of them at admission refuses its whole host.
/// An activity check already underway is different. A second press must not start a second read.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct DrawnEnvAction {
    pub(super) verb: Verb,
    store: EntityId,
    rows: Vec<Row>,
    skip_questions: bool,
}

/// Keep excluded rows here too. Otherwise the question couldn't tell the user which marks will stay.
#[derive(Clone, Debug, PartialEq)]
struct Row {
    key: String,
    host: i64,
    /// Skipped sessions appear outside their host's group, so each needs the full label.
    host_name: HostSentence,
    /// Preserve the retired-session exclusion when a filter hides a skipped row.
    retired: bool,
    title: HostText,
    status: Status,
    /// Re-arm the question even if the new run has the same Stop guards and label.
    generation: bulk::RunEvidence,
    guard: SessionStopRequest,
    /// A Stop warning is independent of what the later host activity check finds.
    stop_asks: bool,
    /// Only Stop and suspend shows this. Plain Stop's note about leaving the host running
    /// would be wrong here because the batch also asks to suspend it.
    consequence: bulk::BulkStatement,
    eligibility: Result<Host, &'static str>,
}

/// A phase change can invalidate an answer even when the host keeps its name.
#[derive(Clone, Debug, PartialEq)]
struct Host {
    ui: ProviderUi,
    stopped: bool,
    name: HostText,
    target: farhelm_proto::LaunchTarget,
    place_name: Option<String>,
    phase: std::mem::Discriminant<HostStateView>,
    reading: bool,
}

// These reasons describe the host right now. They expire if it becomes
// eligible again, even though the question must still leave it out.
const ALREADY_STOPPED: &str = "Already stopped.";
const ALREADY_SUSPENDED: &str = "Already suspended.";
const ALREADY_RUNNING: &str = "Already running.";

/// The question and the skipped row show the same reason for leaving a host out.
/// After a failed registry refresh, Stop and suspend needs current ownership details.
/// A retained entry still allows Resume, or Suspend with an activity warning.
fn eligible(
    verb: Verb,
    host: i64,
    collections: &Collections,
    cx: &App,
) -> Result<Host, &'static str> {
    let view = collections
        .get::<HostView>(&HostView::key(host))
        .ok_or("Check Hosts. Farhelm can't verify this host.")?;
    let env = Environment::of_host(view).ok_or(if view.is_session_owned {
        "Check Hosts. Farhelm can't verify this sandbox or container."
    } else {
        "This session doesn't run in its own sandbox or container."
    })?;
    if let Some(deleting) = env.deleting() {
        return Err(deleting.help);
    }
    if let Some(reason) = environment::lifecycle_refusal(host, cx) {
        return Err(reason);
    }
    if env.resumable() != (verb == Verb::Resume) {
        // An unreachable host also has no Resume action. Only a connection
        // tells us it is already running.
        return Err(match verb {
            Verb::Suspend | Verb::StopAndSuspend if env.stopped() => ALREADY_STOPPED,
            Verb::Suspend | Verb::StopAndSuspend if env.suspended() => ALREADY_SUSPENDED,
            Verb::Resume if matches!(view.state, HostStateView::Connected { .. }) => {
                ALREADY_RUNNING
            }
            _ => Blocker::WrongVerb.reason(),
        });
    }
    if verb == Verb::StopAndSuspend
        && let StopDisposition::Unresolved(why) = environment::stop_disposition(host, collections)
    {
        return Err(why);
    }
    Ok(Host {
        ui: env.ui,
        stopped: env.stopped(),
        name: HostText::from_host(view.name.as_str()),
        target: env.described.target.clone(),
        place_name: env.described.place_name.clone(),
        phase: std::mem::discriminant(&view.state),
        reading: false,
    })
}

impl Row {
    /// Consent and its description come from one row. In particular an ended agent can still have live tabs.
    fn capture(
        verb: Verb,
        key: &str,
        row: &SessionRow,
        collections: &Collections,
        skipped: bool,
        cx: &App,
    ) -> Self {
        let retired = retired::is(row);
        let eligibility = if retired {
            Err(Blocker::Retired.reason())
        } else {
            eligible(verb, row.host, collections, cx).map(|mut host| {
                host.reading = environment::reading(key, cx);
                host
            })
        };
        Self {
            key: key.to_owned(),
            host: row.host,
            host_name: bulk::host_name(key, row, collections),
            retired,
            title: HostText::from_host(row.info.title.as_str()),
            status: Status::of(row, super::seen::pending(row, cx)),
            generation: bulk::listed_generation(row),
            guard: stop::guard(row, skipped),
            stop_asks: verb == Verb::StopAndSuspend && stop::asks(row, skipped),
            consequence: stop::bulk_consequence(row),
            eligibility,
        }
    }
}

impl DrawnEnvAction {
    /// Skips and Stop warnings require a question even on an otherwise quiet host.
    fn rows_ask(&self) -> bool {
        self.rows
            .iter()
            .any(|row| row.eligibility.is_err() || row.stop_asks)
    }

    /// Only Stop and suspend can withdraw answers. The later activity check may
    /// still require confirmation, but focus return can't count on it.
    pub(super) fn discards_answers(&self, cx: &App) -> bool {
        self.verb == Verb::StopAndSuspend
            && !self.rows_ask()
            && self
                .rows
                .iter()
                .any(|row| crate::drafts::has_unsent_answers(&row.key, cx))
    }

    /// The displayed order determines both the order of the groups and the Stop order within a group.
    pub(super) fn capture(
        verb: Verb,
        shown: &[String],
        store: EntityId,
        collections: &Collections,
        cx: &App,
    ) -> Self {
        let skip_questions = menu::skips_questions(collections);
        let rows = shown
            .iter()
            .filter_map(|key| {
                Some(Row::capture(
                    verb,
                    key,
                    collections.get::<SessionRow>(key)?,
                    collections,
                    skip_questions,
                    cx,
                ))
            })
            .collect();
        Self {
            verb,
            store,
            rows,
            skip_questions,
        }
    }

    /// A quiet batch can run without a question. Disclose each applicable cost on the
    /// control itself, once per provider, and distinguish starting from unfreezing.
    pub(super) fn help(&self, base: &str) -> String {
        let mut help = base.to_owned();
        let mut seen = Vec::new();
        for host in self
            .rows
            .iter()
            .filter_map(|row| row.eligibility.as_ref().ok())
        {
            if self.verb == Verb::Resume {
                if host.stopped {
                    return environment_ui::BULK_START_HELP.to_owned();
                }
            } else if !seen.contains(&host.ui) {
                seen.push(host.ui);
                help.push(' ');
                help.push_str(host.ui.bulk_suspend_caveat());
            }
        }
        help
    }

    /// A fully excluded selection offers no button. A pending read keeps the button in place.
    pub(super) fn offered(&self) -> bool {
        self.rows.iter().any(|row| row.eligibility.is_ok())
    }

    /// Keep independent hosts usable while an earlier activity check owns some of the marks.
    pub(super) fn unavailable(&self) -> Option<&'static str> {
        if !self.offered() {
            return Some(Blocker::WrongVerb.reason());
        }
        self.groups()
            .iter()
            .all(|group| {
                group
                    .rows
                    .iter()
                    .any(|row| row.eligibility.as_ref().is_ok_and(|host| host.reading))
            })
            .then_some(CHECKING)
    }

    /// Only eligible rows enter a group. The rest stay in the snapshot for disclosure and per-row notes.
    fn groups(&self) -> Vec<Group<'_>> {
        let mut indices = HashMap::new();
        let mut groups: Vec<Group<'_>> = Vec::new();
        for row in &self.rows {
            let Ok(host) = &row.eligibility else { continue };
            let i = *indices.entry(row.host).or_insert_with(|| {
                groups.push(Group {
                    id: row.host,
                    host,
                    rows: vec![],
                });
                groups.len() - 1
            });
            groups[i].rows.push(row);
        }
        groups
    }

    /// Revalidate without changing the consent being sent. Rendering a new question is the only time
    /// the current row can replace the drawn one. A partial listing cannot prove a missing row gone.
    fn checked(&self, collections: &Collections, stage: Stage, cx: &App) -> Self {
        let mut next = self.clone();
        next.rows.retain_mut(|row| {
            let live = collections.get::<SessionRow>(&row.key);
            if live.is_none() && session::listing_proves_gone(collections, &row.key) {
                return false;
            }
            let exclusion = row.eligibility.as_ref().err().copied();
            let original = row.host;
            if let Some(live) = live
                && matches!(stage, Stage::Question)
                && live.host == original
            {
                *row = Row::capture(
                    self.verb,
                    &row.key,
                    live,
                    collections,
                    self.skip_questions,
                    cx,
                );
            } else if live.is_none() && matches!(stage, Stage::Question) {
                bulk::refresh_retained_host(
                    &mut row.host_name,
                    &row.key,
                    original,
                    row.retired,
                    collections,
                );
            }
            row.eligibility = if live.is_some_and(|live| live.host != original) {
                Err("This session changed hosts. Select it again.")
            } else if live.is_some_and(retired::is) {
                Err(Blocker::Retired.reason())
            } else {
                eligible(self.verb, original, collections, cx).and_then(|host| match exclusion {
                    Some(ALREADY_STOPPED | ALREADY_SUSPENDED | ALREADY_RUNNING) => {
                        Err("The host changed state. Try again.")
                    }
                    Some(why) => Err(why),
                    None => Ok(host),
                })
            };
            true
        });
        next
    }

    /// Leave a host alone once one of the Stop targets in `drawn` is gone (R-KS7NC). The user chose to stop that
    /// session. Suspending its host for the others would freeze it with its agent and tabs instead, and no question
    /// may have said so. The host's other rows say that the selection changed, and it takes a new press.
    ///
    /// `drawn` is what the user last agreed to: the action pressed, or the open question as last shown. A question
    /// that reworded itself already shows the shorter list, so confirming it withholds nothing (R-G7ACS). Suspend and
    /// Resume stop nothing, so they are left as they are.
    fn require_complete_stops(&mut self, drawn: &Self) {
        if self.verb != Verb::StopAndSuspend {
            return;
        }
        let remaining: HashSet<_> = self
            .rows
            .iter()
            .filter(|r| r.eligibility.is_ok())
            .map(|r| &r.key)
            .collect();
        let changed: HashSet<_> = drawn
            .rows
            .iter()
            .filter(|r| r.eligibility.is_ok() && !remaining.contains(&r.key))
            .map(|r| r.host)
            .collect();
        for row in &mut self.rows {
            if row.eligibility.is_ok() && changed.contains(&row.host) {
                row.eligibility = Err(environment_ui::SELECTION_CHANGED);
            }
        }
    }

    /// A host cannot join two activity checks at once. Leave all of its marks out together and say so on their rows
    /// (R-87FAP).
    ///
    /// The frozen recheck rebuilds eligibility from the store. Take the original exclusions from
    /// the drawn rows, even if the row carrying the check has since disappeared. The exclusion
    /// covers a whole host, but only rows in the settled check have a result to preserve.
    fn exclude_reading(&mut self, drawn: &Self, cx: &mut App) {
        let mut busy: HashSet<_> = self
            .rows
            .iter()
            .filter(|row| row.eligibility.is_ok() && environment::reading(&row.key, cx))
            .map(|row| row.host)
            .collect();
        let mut settled = HashSet::new();
        for row in &drawn.rows {
            if row.eligibility.as_ref().is_ok_and(|host| host.reading) {
                busy.insert(row.host);
                if !environment::reading(&row.key, cx) {
                    settled.insert(&row.key);
                }
            }
        }
        for row in &mut self.rows {
            if busy.contains(&row.host) && row.eligibility.is_ok() {
                row.eligibility = Err(EARLIER_CHECK);
                if !settled.contains(&row.key) {
                    let reason = format!("skipped — {EARLIER_CHECK}");
                    bulk::leave_line(&row.key, work(self.verb), "", &reason, cx);
                }
            }
        }
    }

    /// Leave a line on each row this action skips, with its reason, and `otherwise`, if given, on each it would still
    /// have acted on. Explain exclusions even when no modal was needed or the last eligible host just dropped out.
    ///
    /// [`Self::exclude_reading`] has already explained skipped rows or kept the earlier check's
    /// result. Writing here could replace the line that says how that check ended.
    fn explain(&self, otherwise: Option<&str>, cx: &mut App) {
        for row in &self.rows {
            let reason = match row.eligibility {
                Err(EARLIER_CHECK) => continue,
                Err(why) => format!("skipped — {why}"),
                Ok(_) => match otherwise {
                    Some(why) => why.to_owned(),
                    None => continue,
                },
            };
            bulk::leave_line(&row.key, work(self.verb), "", &reason, cx);
        }
    }
}

/// A live veto is always allowed. Replacing the request requires showing its new consequences first.
enum Stage {
    Frozen,
    Question,
}

/// One host in display order. Only the eligible marks on it take holds and clear on completion.
struct Group<'a> {
    id: i64,
    host: &'a Host,
    rows: Vec<&'a Row>,
}

impl Group<'_> {
    /// A Stop that must refuse a live or newly working agent can't discount its activity.
    fn exclusions(&self, verb: Verb) -> HashSet<String> {
        self.rows
            .iter()
            .filter(|row| verb == Verb::StopAndSuspend && environment::can_stop_work(&row.guard))
            .map(|row| row.key.clone())
            .collect()
    }

    /// Acquire all sibling holds in one GPUI update. No request can escape a partial reservation.
    fn reserve(&self, work: Work, cx: &mut App) -> bool {
        // Check every sibling before taking the first hold. A partial reservation would
        // clear ordinary failures even though the host's request won't go out.
        if self.rows.iter().any(|row| menu::refused(&row.key, cx)) {
            for row in &self.rows {
                bulk::not_started(&row.key, work, "", cx);
            }
            return false;
        }
        for (i, row) in self.rows.iter().enumerate() {
            if bulk::hold(&row.key, work, cx).is_err() {
                for held in &self.rows[..i] {
                    bulk::release(&held.key, cx);
                }
                for sibling in &self.rows {
                    bulk::not_started(&sibling.key, work, "", cx);
                }
                return false;
            }
        }
        true
    }
}

/// Holds, progress, refusals and settlement all describe the same operation.
pub(super) fn work(verb: Verb) -> Work {
    match verb {
        Verb::Suspend => Work::Suspend,
        Verb::Resume => Work::Resume,
        Verb::StopAndSuspend => Work::StopAndSuspend,
    }
}

type Activity = HashMap<i64, HostActivity>;

/// The line on a row whose activity check finished while the list was out of sight. Nobody knows by then whether the
/// action would have asked at all, so it says nothing about confirming.
const NOT_STARTED: &str = "not started. Try again.";

/// The line on a row whose activity check found something to ask about, when the question could no longer open.
const NOT_CONFIRMED: &str = "not started. To confirm this action, try again.";

/// The last reply resumes the press. Clear reading flags before updating a window that
/// may already have closed (R-6HJWY, R-KEJ14).
struct Checking {
    action: DrawnEnvAction,
    mark: Mark,
    remaining: usize,
    activity: Activity,
}

impl SessionList {
    /// Keep the rows still marked and still in the list ([`SessionList::shown_now`]).
    fn still_shown(&mut self, action: &mut DrawnEnvAction, collections: &Collections, cx: &App) {
        let shown = self.shown_now(collections, cx);
        let marks = &self.current.current(cx).marks;
        action
            .rows
            .retain(|row| marking::still_marked(&row.key, &shown, marks));
    }

    /// What `drawn` still authorizes now. Rows that are no longer marked or shown are dropped. Rows that may no longer
    /// be acted on, the rest of a host that lost a Stop target among them, stay with their reason, so that the caller
    /// can ask about them and explain them.
    ///
    /// The press, the finished activity check and the request all recheck through here. A step missing from one of them
    /// would let a session drop out unnoticed there, since the next step only sees the already shortened list.
    fn recheck(
        &mut self,
        drawn: &DrawnEnvAction,
        collections: &Collections,
        cx: &App,
    ) -> DrawnEnvAction {
        let mut action = drawn.checked(collections, Stage::Frozen, cx);
        self.still_shown(&mut action, collections, cx);
        action.require_complete_stops(drawn);
        action
    }

    /// The rows of `drawn` to explain when its check finishes while the list shows no row at all, because Hosts is open
    /// or the listing failed ([`SessionList::list_out_of_sight`]); `None` while the list shows its rows.
    ///
    /// [`SessionList::recheck`] would leave nothing then: hidden marks are never acted on (R-PTEYX), so nothing is
    /// sent, and without a row there is nowhere to say so. The user pressed Suspend though, and a billed sandbox they
    /// think is suspended keeps running. These rows carry the explanation for when the list is back (R-KS7NC, R-87FAP).
    /// A session proven gone has no row to carry it, and one the user unmarked needs none.
    ///
    /// A list that is back but not drawn yet counts as out of sight too ([`marking::Kept::can_mark`]): no mark can
    /// count before that frame, so the press would be dropped just the same. No test covers that part, because a test
    /// window draws before anything else can run.
    fn checked_out_of_sight(
        &mut self,
        drawn: &DrawnEnvAction,
        collections: &Collections,
        cx: &App,
    ) -> Option<DrawnEnvAction> {
        if !self.list_out_of_sight(collections, cx) && self.marking.can_mark() {
            return None;
        }
        let mut action = drawn.checked(collections, Stage::Frozen, cx);
        let marks = &self.current.current(cx).marks;
        action.rows.retain(|row| marks.contains(&row.key));
        Some(action)
    }

    /// Resume is unconditional once admitted. Freezing an environment needs an unfiltered
    /// listing from each eligible host before the window can decide whether to ask.
    pub(super) fn bulk_environment(
        &mut self,
        drawn: &DrawnEnvAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mark = Mark::take(cx);
        let Some(store) = session::current_store(cx) else {
            return;
        };
        if store.entity_id() != drawn.store
            || self.bulk_question_open(window, cx)
            || drawn.unavailable().is_some()
        {
            return;
        }
        let collections = store.read(cx).collections();
        let mut action = self.recheck(drawn, collections, cx);
        action.exclude_reading(drawn, cx);
        if !action.offered() {
            action.explain(None, cx);
            return;
        }
        if action.verb == Verb::Resume {
            if self.marking.environment_focused(action.verb, window) {
                focus::focus_control(self.marking.count_focus(), &mark, window, cx);
            }
            self.send_environments(action, cx);
            return;
        }
        self.current.current(cx).marks.touch();
        let hosts: Vec<_> = action.groups().iter().map(|g| g.id).collect();
        // One Stop question covers the entire batch, including rows that wouldn't ask on their own.
        let starting_stop = action.verb == Verb::StopAndSuspend && !action.rows_ask();
        for row in &action.rows {
            if row.eligibility.is_ok() {
                if starting_stop {
                    crate::operations::starting_session_end(&row.key, cx);
                }
                environment::set_reading(&row.key, true, cx);
            }
        }
        cx.notify();
        let reads = Rc::new(RefCell::new(Checking {
            action,
            mark,
            remaining: hosts.len(),
            activity: HashMap::new(),
        }));
        for id in hosts {
            let pending = reads.clone();
            let list = cx.weak_entity();
            let handle = window.window_handle();
            let finish = move |activity: HostActivity, cx: &mut App| {
                if session::current_store(cx)
                    .is_none_or(|store| store.entity_id() != pending.borrow().action.store)
                {
                    return;
                }
                let mut state = pending.borrow_mut();
                state.activity.insert(id, activity);
                state.remaining -= 1;
                if state.remaining != 0 {
                    return;
                }
                let Checking {
                    action,
                    mark,
                    activity,
                    ..
                } = &*state;
                for row in &action.rows {
                    if row.eligibility.is_ok() {
                        environment::set_reading(&row.key, false, cx);
                    }
                }
                let _ = handle.update(cx, |_, window, cx| {
                    window.refresh();
                    list.update(cx, |list, cx| {
                        list.after_activity(action, *mark, activity, window, cx)
                    })
                });
            };
            if !environment::read_host_activity(id, cx, finish.clone()) {
                // A local refusal can be synchronous, while the list is still borrowed by the press.
                cx.defer(move |cx| finish(HostActivity::unavailable(), cx));
            }
        }
    }

    /// The marked sessions `drawn` was to act on that the list no longer shows ([`marking::hidden`]), as opposed to
    /// ones the user unmarked, ones that are gone and ones it already listed as skipped.
    fn hidden_targets<'a>(
        &mut self,
        drawn: &'a DrawnEnvAction,
        collections: &Collections,
        cx: &App,
    ) -> Vec<&'a Row> {
        let shown = self.shown_now(collections, cx);
        let marks = &self.current.current(cx).marks;
        drawn
            .rows
            .iter()
            .filter(|row| {
                row.eligibility.is_ok() && marking::hidden(&row.key, &shown, marks, collections)
            })
            .collect()
    }

    /// Keep the drawn guards for a silent send. A question that does open gets the latest
    /// consequences, on the same terms as any subsequent reword.
    fn after_activity(
        &mut self,
        drawn: &DrawnEnvAction,
        mark: Mark,
        activity: &Activity,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(store) =
            session::current_store(cx).filter(|store| store.entity_id() == drawn.store)
        else {
            return;
        };
        let collections = store.read(cx).collections();
        if let Some(action) = self.checked_out_of_sight(drawn, collections, cx) {
            action.explain(Some(NOT_STARTED), cx);
            return;
        }
        let action = self.recheck(drawn, collections, cx);
        // What is left of the action no longer knows these sessions, so this is the last chance to report them. Only a
        // host with no other session left is certain to get nothing, whatever the user answers next. While one is left,
        // its row or its question's answer decides what happens to the host, and nothing is said about the hidden one.
        let skipped = {
            let kept: HashSet<_> = action.groups().iter().map(|group| group.id).collect();
            self.hidden_targets(drawn, collections, cx)
                .into_iter()
                .filter(|row| !kept.contains(&row.host))
                .count()
        };
        bulk::report_skipped(drawn.verb.name(), skipped, cx);
        if !action.offered() {
            action.explain(None, cx);
            return;
        }
        let asks = action.rows_ask()
            || action
                .groups()
                .iter()
                .any(|group| activity[&group.id].asks(&group.exclusions(action.verb), cx));
        if !asks {
            if self.marking.environment_focused(action.verb, window) {
                focus::focus_control(self.marking.count_focus(), &mark, window, cx);
            }
            self.send_environments(action, cx);
            return;
        }
        if focus::has_moved_on(&mark, cx) || self.bulk_question_open(window, cx) {
            action.explain(Some(NOT_CONFIRMED), cx);
            return;
        }
        let action = action.checked(store.read(cx).collections(), Stage::Question, cx);
        let value = Rc::new(Disclosure::new(action, activity, cx));
        let list = cx.weak_entity();
        if let Some(open) = prompt::ask_rewordable(
            question(value.clone()),
            None,
            &mark,
            move |value, window, cx| {
                let _ = list.update(cx, |list, cx| {
                    list.current.current(cx).bulk.question = None;
                    focus::focus_control(list.marking.count_focus(), &Mark::take(cx), window, cx);
                    list.send_environments(value.action.clone(), cx);
                });
            },
            window,
            cx,
        ) {
            let current = self.current.current(cx);
            current.marks.touch();
            current.bulk.question = Some(BulkQuestion::Environment(AskedEnv {
                open,
                value,
                activity: activity.clone(),
                window: window.window_handle(),
            }));
        }
    }

    /// Confirm may beat a deferred reword. Drop any newly ineligible host, never consult a
    /// newer row for consent, and finish a refused host locally without holding up the others.
    ///
    /// Sessions the list stopped showing while the question was open are counted in a window notice, unless their host
    /// gets its Suspend anyway for a listed one. Those freeze like the rest, so they only hear of a failure. Resume
    /// has no check and no question for a session to leave during, so it reports nothing.
    fn send_environments(&mut self, drawn: DrawnEnvAction, cx: &mut Context<Self>) {
        let Some(store) =
            session::current_store(cx).filter(|store| store.entity_id() == drawn.store)
        else {
            return;
        };
        let collections = store.read(cx).collections();
        let action = self.recheck(&drawn, collections, cx);
        action.explain(None, cx);
        let keys = action
            .rows
            .iter()
            .filter(|row| row.eligibility.is_ok())
            .map(|row| row.key.clone())
            .collect();
        let mut hosts = Vec::new();
        for group in action.groups() {
            if group.reserve(work(action.verb), cx) {
                hosts.push(group);
            }
        }
        let (covered, skipped): (Vec<_>, Vec<_>) = self
            .hidden_targets(&drawn, store.read(cx).collections(), cx)
            .into_iter()
            .partition(|row| hosts.iter().any(|group| group.id == row.host));
        if action.verb != Verb::Resume {
            bulk::report_skipped(action.verb.name(), skipped.len(), cx);
        }
        let id = self.accept_environments(keys, hosts.iter().map(|group| group.id), cx);
        for group in hosts {
            let targets = group
                .rows
                .iter()
                .map(|row| HostStopSessionTarget {
                    id: row.key.clone(),
                    request: row.guard.clone(),
                })
                .collect();
            let list = cx.weak_entity();
            let host = group.id;
            let store_id = action.store;
            let along = covered
                .iter()
                .filter(|row| row.host == host)
                .map(|row| row.key.clone())
                .collect();
            dispatch::send(
                action.verb,
                host,
                targets,
                along,
                move |cx| {
                    if session::current_store(cx).is_some_and(|store| store.entity_id() == store_id)
                    {
                        let _ = list.update(cx, |list, cx| list.host_finished(id, host, cx));
                    }
                },
                cx,
            );
        }
    }
}

// ---- Confirmation ------------------------------------------------------------------------------------

/// The drawing and the answer share this value. Comparing it includes the Stop guards
/// even when two failed runs produce identical wording.
#[derive(PartialEq)]
pub(super) struct Disclosure {
    action: DrawnEnvAction,
    effects: HashMap<i64, Effect>,
}

/// Each host has its own warning and list of sessions that will freeze alongside the marked ones.
#[derive(PartialEq)]
struct Effect {
    warning: Option<&'static str>,
    others: Vec<(String, HostText)>,
}

impl Disclosure {
    /// A Stop target excluded while the question is open turns into another session that freezes, and the reworded
    /// question has to say so. Before a question opens, losing one withholds its host instead (R-KS7NC).
    /// Recompute the Running exception and the list from the same unfiltered snapshot.
    fn new(action: DrawnEnvAction, activity: &Activity, cx: &App) -> Self {
        let effects = action
            .groups()
            .into_iter()
            .map(|group| {
                let read = &activity[&group.id];
                let warning = if read.uncertain(cx) {
                    Some(environment_ui::UNCERTAIN_ACTIVITY)
                } else if read.asks(&group.exclusions(action.verb), cx) {
                    Some(environment_ui::ACTIVE_WORK)
                } else {
                    None
                };
                let selected: HashSet<_> = group.rows.iter().map(|row| &row.key).collect();
                let others = read
                    .sessions
                    .iter()
                    .filter(|row| row.host == group.id && !selected.contains(&row.info.id))
                    .map(|row| {
                        (
                            row.info.id.clone(),
                            HostText::from_host(row.info.title.as_str()),
                        )
                    })
                    .collect();
                (group.id, Effect { warning, others })
            })
            .collect();
        Self { action, effects }
    }
}

/// Keep the fetched activity until dismissal. Store changes can narrow the targets or
/// change the warning without initiating a new round of network requests.
pub(super) struct AskedEnv {
    pub(super) open: prompt::Open<Rc<Disclosure>>,
    pub(super) window: AnyWindowHandle,
    value: Rc<Disclosure>,
    activity: Activity,
}

impl AskedEnv {
    fn current(&self, collections: &Collections, cx: &App) -> Disclosure {
        Disclosure::new(
            self.value.action.checked(collections, Stage::Question, cx),
            &self.activity,
            cx,
        )
    }

    /// Only schedule window work from the observer when the prompt needs a new answer.
    pub(super) fn changed(&self, collections: &Collections, cx: &App) -> bool {
        self.current(collections, cx) != *self.value
    }

    /// Never turn a reword into automatic dispatch, even when the last warning goes away.
    pub(super) fn reword(self, window: &mut Window, cx: &mut App) -> Option<Self> {
        let store = session::current_store(cx)?;
        let value = Rc::new(self.current(store.read(cx).collections(), cx));
        if !value.action.offered() {
            layers::close(self.open.layer(), window, cx);
            value.action.explain(None, cx);
            return None;
        }
        if value == self.value {
            return Some(self);
        }
        if self.open.reword(question(value.clone()), window, cx) {
            Some(Self { value, ..self })
        } else {
            layers::is_open(self.open.layer(), window, cx).then_some(self)
        }
    }
}

/// One prompt keeps every host in the same reword (R-FSJA7, R-16YDR, R-45WFZ).
///
/// The activity reads finish some time after the press that started them, so a key or click meant for something
/// else can land as the prompt opens. Focus therefore starts on Cancel (R-DJG9G). A reword keeps the focus the
/// user has by then (R-DAVT7).
fn question(value: Rc<Disclosure>) -> Question<Rc<Disclosure>> {
    let (title, label, help) =
        environment_ui::bulk_question(value.action.verb == Verb::StopAndSuspend);
    Question::new(
        title,
        Answer::new(label, HoverHelp::tooltip(help), Tier::Danger),
        value,
    )
    .keeps_focus_on_empty_click()
    .width(px(bulk::QUESTION_WIDTH))
    .scroll_stop("Sessions affected")
    .starts_on_cancel()
    .body(|value: &Rc<Disclosure>, _, cx| cx.new(|_| Rows(value.clone())))
}

/// One scrollable body covers all hosts, including the quiet ones, and the reasons for exclusions.
struct Rows(Rc<Disclosure>);

impl Render for Rows {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = theme::palette(cx);
        let action = &self.0.action;
        let stopping = action.verb == Verb::StopAndSuspend;
        let mut body = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .text_size(metrics::TEXT_MD);
        for group in action.groups() {
            let effect = &self.0.effects[&group.id];
            // Give each line its own accessible name. Long lists scroll as a whole, so none
            // of the headings or warnings may shrink to fit the viewport.
            let line = |part: &str| {
                HostSentence::new(SharedString::from(format!("bulk-env-{part}-{}", group.id)))
            };
            let block = || div().flex_none().w_full();
            let heading = environment_ui::target_sentence(
                line("host").host(&group.host.name).text(" — "),
                &group.host.target,
                group.host.place_name.as_deref(),
            );
            body = body
                .child(
                    block()
                        .mt(px(8.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(heading),
                )
                .child(block().child(line("caveat").text(group.host.ui.bulk_suspend_caveat())));
            if let Some(warning) = effect.warning {
                body = body.child(block().child(line("warning").text(warning)));
            }
            body = body.child(block().child(line("selected").text(if stopping {
                "Sessions to stop"
            } else {
                "Marked sessions that freeze until Resume"
            })));
            for row in group.rows {
                let id = |part: &str| SharedString::from(format!("bulk-env-{part}-{}", row.key));
                body = body.child(
                    div()
                        .flex_none()
                        .w_full()
                        .pl(px(12.))
                        .child(HostSentence::new(id("title")).host(&row.title))
                        .child(div().text_color(theme::color(palette.fg_2)).child(
                            match &row.status {
                                Status::Live(live) => {
                                    HostSentence::new(id("status")).text(live.word())
                                }
                                Status::Ended(ended) => ended.sentence(id("status")),
                                Status::Unknown => HostSentence::new(id("status")).text("Unknown"),
                            },
                        ))
                        .when(stopping, |item| {
                            item.child(
                                HostSentence::new(id("consequence")).text(row.consequence.text()),
                            )
                        }),
                );
            }
            if !effect.others.is_empty() {
                body = body.child(
                    block().child(line("others").text("Other sessions that freeze until Resume")),
                );
                for (key, title) in &effect.others {
                    body = body.child(
                        div().flex_none().w_full().pl(px(12.)).child(
                            HostSentence::new(SharedString::from(format!("bulk-env-other-{key}")))
                                .host(title),
                        ),
                    );
                }
            }
        }
        if action.rows.iter().any(|row| row.eligibility.is_err()) {
            body = body.child(
                div()
                    .mt(px(8.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .flex_none()
                    .w_full()
                    .child(
                        HostSentence::new("bulk-env-skipped").text("Skipped sessions stay marked"),
                    ),
            );
            for row in &action.rows {
                if let Err(why) = row.eligibility {
                    body = body.child(
                        div().flex_none().w_full().child(
                            HostSentence::new(SharedString::from(format!(
                                "bulk-env-skip-{}",
                                row.key
                            )))
                            .host(&row.title)
                            .text(" — ")
                            .line(&Line::Sentence(row.host_name.clone()))
                            .text(" — ")
                            .text(why),
                        ),
                    );
                }
            }
        }
        body
    }
}
