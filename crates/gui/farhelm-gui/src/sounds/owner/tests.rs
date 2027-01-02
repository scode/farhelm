//! Tests of the status sounds' owner in the real main view over the helm client's fake: which sound it hands the
//! player, and when it hands none.
//!
//! They port the old spec's acceptance cases (`e2e/tests/sounds.spec.ts` at reference commit `24bc0580`), which watched
//! Web Audio's oscillators start; here a fake player records each sound it is asked to play, and checks it was handed
//! that sound's one rendered file. The rules' own cases (each status edge, priority, consumed events) are
//! `sounds::rules`'s unit tests; these are about what the owner feeds them: the store's sessions as the sidebar's query
//! selects them, every approval, the shared switches, the quiet session and the view changes. The window's activity
//! is pinned through the ticker's override, never read from the test platform, so whether the open session is quiet
//! is the test's choice. Every step settles through the shared harness, which checks the focus and layer invariants.

use std::cell::RefCell;
use std::rc::Rc;

use farhelm_helm_client::fake::FakeHelm;
use farhelm_proto::approvals::{
    ApprovalAction, ApprovalSession, PendingApproval, StopFacts, StopStatus,
};
use farhelm_proto::ui_channel::{
    Availability, Collection, CollectionChanges, CollectionState, ConnectionStage, HostStateView,
    KeyedEntry, Preferences, RefreshView, SESSION_QUERY_PATH,
};
use gpui::{TestAppContext, VisualTestContext};
use serde_json::json;

use crate::main_view::MainView;
use crate::session_list::host_rail::tests::{hosts, remote};
use crate::session_list::tests::{
    Fixture, change, listing, listing_meta, preferences_state, selected, session,
};
use crate::sounds::{Player, Sound, install_player, synth};
use crate::test_support::{self, click, meta, settle, started};
use crate::ticker;

// ---- Fixtures --------------------------------------------------------------------------------------------------------

/// What the player heard when nothing played.
const NOTHING: [Sound; 0] = [];

/// A player that records what it was asked to play, as the old spec's recording audio context did.
#[derive(Default)]
struct Recorder {
    played: RefCell<Vec<Sound>>,
}

impl Player for Recorder {
    fn play(&self, sound: Sound, wav: &'static [u8]) {
        assert!(
            std::ptr::eq(wav, synth::wav(sound)),
            "{sound:?} is handed its one rendered file"
        );
        self.played.borrow_mut().push(sound);
    }
}

impl Recorder {
    /// What was played since the last look.
    fn heard(&self) -> Vec<Sound> {
        self.played.take()
    }
}

/// A session in the status the helm's word `state` names.
fn in_state(key: &'static str, state: &str) -> Fixture {
    session(key).status(json!({ "state": state }))
}

/// A pending stop request `id`, asked by the session `asker`.
fn ask(id: &str, asker: &str) -> PendingApproval {
    PendingApproval {
        id: id.to_owned(),
        host_id: 1,
        host_name: "fixture host".to_owned(),
        session: ApprovalSession {
            agent_instance: None,
            id: asker.to_owned(),
            title: None,
            host_name: None,
            launch_kind: None,
        },
        action: ApprovalAction::Stop {
            facts: None,
            target: ApprovalSession {
                agent_instance: None,
                id: "target".to_owned(),
                title: None,
                host_name: None,
                launch_kind: None,
            },
        },
        own_host_session_action: false,
        expires_at_ms: i64::MAX,
    }
}

/// The approvals collection holding `approvals`, oldest first.
fn approvals(approvals: &[PendingApproval]) -> CollectionState {
    let ids: Vec<&str> = approvals
        .iter()
        .map(|approval| approval.id.as_str())
        .collect();
    CollectionState {
        collection: Collection::Approvals,
        meta: meta(&ids),
        entries: approvals
            .iter()
            .map(|approval| KeyedEntry {
                key: approval.id.clone(),
                value: serde_json::to_value(approval).unwrap(),
            })
            .collect(),
    }
}

/// The helm's pending approvals become `pending`, oldest first.
fn push_approvals(helm: &mut FakeHelm, pending: &[PendingApproval], cx: &mut VisualTestContext) {
    let state = approvals(pending);
    helm.push(CollectionChanges {
        collection: Collection::Approvals,
        meta: state.meta,
        upsert: state.entries,
        remove: Vec::new(),
    });
    settle(cx);
}

/// The listing becomes `rows` in that order, with `gone` taken away: one change of the sessions collection, as the
/// helm pushes it.
fn push_listing(helm: &mut FakeHelm, rows: &[Fixture], gone: &[&str], cx: &mut VisualTestContext) {
    let order: Vec<&str> = rows.iter().map(|row| row.key).collect();
    helm.push(change(
        listing_meta(&order, rows.len() as u64, false),
        rows,
        gone,
    ));
    settle(cx);
}

/// A preference row that stores these sound switches.
fn row(waiting: Option<bool>, approval: Option<bool>, turn_finished: Option<bool>) -> Preferences {
    Preferences {
        welcome_seen: Some(true),
        sound_waiting: waiting,
        sound_approval: approval,
        sound_turn_finished: turn_finished,
        ..Preferences::default()
    }
}

/// The main view over the fake helm, connected with the sessions `rows` (in that order), the pending approvals
/// `pending` and the preference row `preferences`, with a recording player installed and the window counted as
/// `active` ([`open_with`]).
fn open<'a>(
    cx: &'a mut TestAppContext,
    rows: &[Fixture],
    pending: &[PendingApproval],
    preferences: Preferences,
    active: bool,
) -> (FakeHelm, &'a mut VisualTestContext, Rc<Recorder>) {
    let order: Vec<&str> = rows.iter().map(|row| row.key).collect();
    open_with(cx, listing(&order, rows), pending, preferences, active)
}

/// [`open`] with the sessions collection given whole, for a snapshot whose sessions read failed. The snapshot arrives
/// before the window opens, as the embedded helm's usually does, so the owner's first observation is that snapshot.
fn open_with<'a>(
    cx: &'a mut TestAppContext,
    sessions: CollectionState,
    pending: &[PendingApproval],
    preferences: Preferences,
    active: bool,
) -> (FakeHelm, &'a mut VisualTestContext, Rc<Recorder>) {
    let snapshot = vec![sessions, approvals(pending), preferences_state(preferences)];
    open_snapshot(cx, snapshot, active)
}

/// [`open`] with the whole snapshot given, for a test that also says which hosts there are.
fn open_snapshot(
    cx: &mut TestAppContext,
    snapshot: Vec<CollectionState>,
    active: bool,
) -> (FakeHelm, &mut VisualTestContext, Rc<Recorder>) {
    let (mut helm, _connection) = started(cx);
    helm.connect(snapshot);
    cx.run_until_parked();
    let recorder = Rc::new(Recorder::default());
    let player = recorder.clone();
    cx.update(|cx| {
        install_player(player, cx);
        ticker::set_active_override(Some(active), cx);
    });
    let (_, window) = test_support::open_view(cx, MainView::new);
    settle(window);
    (helm, window, recorder)
}

/// Answer every command the window sent since the last look, in order, as the fake requires: the session queries among
/// them as the helm does once it serves a query's listing, and the rest (the remembered selection, the seen mark) with
/// the same empty success, which nothing here reads.
fn answer_queries(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    let commands = helm.commands();
    assert!(
        commands
            .iter()
            .any(|command| command.path == SESSION_QUERY_PATH),
        "the premise: a session query is out"
    );
    for command in commands {
        helm.reply(command.id, 204, None);
    }
    settle(cx);
}

// ---- The start and the reset -----------------------------------------------------------------------------------------

/// R-J5VZS: "Initial session and approval state is silent", whether the window has just started or has reset. A window
/// that rang for what was already waiting when it opened would ring at every start and every reconnect. Ported from the
/// old spec's "first read only records existing attention". Specified: a start snapshot holding a waiting session and a
/// pending approval plays nothing. Refreshing that request stays silent. A new approval then plays the approval
/// sound and a session that starts waiting the waiting sound. After a reset, a snapshot holding a newly waiting
/// session and a new approval plays nothing, and a later edge plays again.
#[gpui::test]
fn the_start_and_a_reset_record_what_is_there_silently(cx: &mut TestAppContext) {
    let rows = [in_state("a", "waiting"), in_state("b", "running")];
    let (mut helm, cx, recorder) =
        open(cx, &rows, &[ask("old", "a")], row(None, None, None), false);
    assert_eq!(recorder.heard(), NOTHING, "the start snapshot");

    let mut refreshed = ask("old", "a");
    let ApprovalAction::Stop { facts, .. } = &mut refreshed.action else {
        unreachable!()
    };
    *facts = Some(StopFacts {
        status: Some(StopStatus::Waiting),
        open_tabs: Some(1),
        stale: false,
    });
    push_approvals(&mut helm, &[refreshed], cx);
    assert_eq!(recorder.heard(), NOTHING, "same request, new Stop facts");

    push_approvals(&mut helm, &[ask("old", "a"), ask("new", "a")], cx);
    assert_eq!(recorder.heard(), [Sound::Approval]);
    push_listing(
        &mut helm,
        &[in_state("a", "waiting"), in_state("b", "waiting")],
        &[],
        cx,
    );
    assert_eq!(recorder.heard(), [Sound::Waiting]);

    helm.break_channel();
    settle(cx);
    helm.connect(vec![
        listing(
            &["a", "b", "c"],
            &[
                in_state("a", "waiting"),
                in_state("b", "waiting"),
                in_state("c", "waiting"),
            ],
        ),
        approvals(&[ask("old", "a"), ask("fresh", "c")]),
        preferences_state(row(None, None, None)),
    ]);
    settle(cx);
    assert_eq!(recorder.heard(), NOTHING, "the reset's snapshot");
    push_listing(
        &mut helm,
        &[
            in_state("a", "running"),
            in_state("b", "waiting"),
            in_state("c", "waiting"),
        ],
        &[],
        cx,
    );
    push_listing(
        &mut helm,
        &[
            in_state("a", "waiting"),
            in_state("b", "waiting"),
            in_state("c", "waiting"),
        ],
        &[],
        cx,
    );
    assert_eq!(
        recorder.heard(),
        [Sound::Waiting],
        "a later edge rings again"
    );
}

/// The hosts collection with the one host `far` ([`FAR`]) in `state`, a `HostStateView` in the helm's wire form.
fn far_host(state: serde_json::Value) -> CollectionState {
    let mut collection = hosts(&[remote(FAR, "ops@far.example.invalid")]);
    collection.entries[0].value["state"] = state;
    collection
}

/// The registry id of the remote host in the tests about a host's first list. The session fixtures' own host is not in
/// their snapshots, so its sessions are judged from the start.
const FAR: i64 = 7;

/// A host still being connected to, as at an app start.
fn connecting() -> serde_json::Value {
    json!(HostStateView::Connecting {
        attempt: 1,
        stage: ConnectionStage::ConnectingToHost,
        last_error: None,
    })
}

/// A connected host whose session list stands at `refresh`.
fn connected(refresh: RefreshView) -> serde_json::Value {
    json!(HostStateView::Connected {
        identity: None,
        build_version: "fixture".to_owned(),
        old_version: false,
        newer_version: false,
        refresh,
    })
}

/// `state` becomes the remote host's, as the helm pushes it, with nothing else changed.
fn push_far(helm: &mut FakeHelm, state: serde_json::Value, cx: &mut VisualTestContext) {
    let host = far_host(state);
    helm.push(CollectionChanges {
        collection: host.collection,
        meta: host.meta,
        upsert: host.entries,
        remove: Vec::new(),
    });
    settle(cx);
}

/// The remote host connects and its first list arrives with session `r` in the status `state`: the connection, then
/// the sessions, then the list's own success, which is the order the helm's reads give (sessions just before hosts).
fn first_list(helm: &mut FakeHelm, state: &str, cx: &mut VisualTestContext) {
    push_far(helm, connected(RefreshView::Pending), cx);
    push_listing(helm, &[in_state("r", state).host(FAR)], &[], cx);
    push_far(helm, connected(RefreshView::Ok { sessions: 1 }), cx);
}

/// R-J5VZS: what happened on a remote host while Farhelm was closed is part of the state already there at startup. The
/// app knows it only once the host has connected, and used to ring for it as if it had just happened. A host that
/// drops out later is another matter: the app was running, so what changed meanwhile is news. Specified: a start
/// snapshot lists the remote session `r` as running, last known, while its host connects; the host connected without a
/// list, and then its first list with `r` waiting, play nothing; `r` running and waiting again plays the waiting
/// sound; after the host has gone and come back, `r` waiting in the new list plays it too.
#[gpui::test]
fn a_hosts_first_list_is_recorded_silently_and_a_reconnect_is_not(cx: &mut TestAppContext) {
    let far = |state: &str| in_state("r", state).host(FAR);
    let (mut helm, cx, recorder) = open_snapshot(
        cx,
        vec![
            listing(&["r"], &[far("running").stale()]),
            far_host(connecting()),
            preferences_state(row(None, None, None)),
        ],
        false,
    );
    first_list(&mut helm, "waiting", cx);
    assert_eq!(recorder.heard(), NOTHING, "the host's first list");
    push_listing(&mut helm, &[far("running")], &[], cx);
    push_listing(&mut helm, &[far("waiting")], &[], cx);
    assert_eq!(recorder.heard(), [Sound::Waiting], "its next change");

    push_listing(&mut helm, &[far("running")], &[], cx);
    push_listing(&mut helm, &[far("running").stale()], &[], cx);
    push_far(&mut helm, connecting(), cx);
    first_list(&mut helm, "waiting", cx);
    assert_eq!(recorder.heard(), [Sound::Waiting], "after a reconnect");
}

/// A reset starts the sounds' memory over, so a host that is away at that moment has not been heard in the new UI
/// session, and its next list is a first one again (R-J5VZS). Specified: a host is listed and then lost; the channel
/// breaks and a new snapshot still has the host connecting; its list with `r` waiting plays nothing; `r` running and
/// waiting again plays the waiting sound, so the silence before it was the baseline's.
#[gpui::test]
fn after_a_reset_an_absent_hosts_next_list_is_a_first_one_again(cx: &mut TestAppContext) {
    let far = |state: &str| in_state("r", state).host(FAR);
    let snapshot = |r: Fixture, state: serde_json::Value| {
        vec![
            listing(&["r"], &[r]),
            far_host(state),
            preferences_state(row(None, None, None)),
        ]
    };
    let (mut helm, cx, recorder) = open_snapshot(
        cx,
        snapshot(far("running"), connected(RefreshView::Ok { sessions: 1 })),
        false,
    );
    push_listing(&mut helm, &[far("running").stale()], &[], cx);
    push_far(&mut helm, connecting(), cx);
    helm.break_channel();
    settle(cx);
    helm.connect(snapshot(far("running").stale(), connecting()));
    settle(cx);
    first_list(&mut helm, "waiting", cx);
    assert_eq!(recorder.heard(), NOTHING);
    push_listing(&mut helm, &[far("running")], &[], cx);
    push_listing(&mut helm, &[far("waiting")], &[], cx);
    assert_eq!(recorder.heard(), [Sound::Waiting], "its next change");
}

/// Push a one-session list during Restart. The row still says Running, so the flag alone lets
/// the sound owner distinguish startup from work on a turn (R-36NEP).
fn push_settling(helm: &mut FakeHelm, running: Fixture, cx: &mut VisualTestContext) {
    let mut listing = change(listing_meta(&[running.key], 1, false), &[running], &[]);
    listing.upsert[0].value["restart_settling"] = json!(true);
    helm.push(listing);
    settle(cx);
}

/// A Restart can interrupt a running session. Its startup must replace that earlier turn in the
/// sound history, or going idle will ring for it. Work after Restart still rings on going idle,
/// and a question or blocked report during startup still rings at once (R-5SAXR, R-12H9H).
#[gpui::test]
fn restart_startup_is_silent_but_work_and_waiting_still_ring(cx: &mut TestAppContext) {
    let running = || in_state("a", "running");
    let idle = || in_state("a", "idle");
    let (mut helm, cx, recorder) = open(cx, &[running()], &[], row(None, None, Some(true)), false);

    push_listing(&mut helm, &[idle()], &[], cx);
    assert_eq!(recorder.heard(), [Sound::TurnFinished], "the chime is on");
    push_listing(&mut helm, &[running()], &[], cx);
    push_settling(&mut helm, running(), cx);
    push_listing(&mut helm, &[idle()], &[], cx);
    assert_eq!(recorder.heard(), NOTHING, "startup alone");

    push_settling(&mut helm, running(), cx);
    push_listing(&mut helm, &[running()], &[], cx);
    assert_eq!(recorder.heard(), NOTHING, "work has only started");
    push_listing(&mut helm, &[idle()], &[], cx);
    assert_eq!(recorder.heard(), [Sound::TurnFinished]);

    push_settling(&mut helm, running(), cx);
    assert_eq!(recorder.heard(), NOTHING);
    push_listing(&mut helm, &[in_state("a", "waiting")], &[], cx);
    assert_eq!(recorder.heard(), [Sound::Waiting], "a question");

    push_settling(&mut helm, running(), cx);
    assert_eq!(recorder.heard(), NOTHING);
    push_settling(&mut helm, running().blocked(), cx);
    assert_eq!(recorder.heard(), [Sound::Waiting], "blocked during startup");
}

// ---- The quiet session -----------------------------------------------------------------------------------------------

/// R-KTGQA: "The open session stays quiet while its window is active". The user is looking at it, so a sound would only
/// interrupt; once the window is not active the same edges must ring again. Ported from the old spec's "active open
/// session is quiet for waiting and its approval". Specified, with `a` open: in an active window, `a` starting to wait
/// and its own approval request play nothing, while `b` starting to wait plays the waiting sound; in an inactive window,
/// `a` running and waiting again plays the waiting sound.
#[gpui::test]
fn the_open_session_is_quiet_while_its_window_is_active(cx: &mut TestAppContext) {
    let preferences = Preferences {
        last_selected: Some("a".to_owned()),
        ..row(None, None, None)
    };
    let rows = [in_state("a", "running"), in_state("b", "running")];
    let (mut helm, cx, recorder) = open(cx, &rows, &[], preferences, true);
    assert_eq!(selected(cx).as_deref(), Some("a"), "the premise: a is open");

    push_listing(
        &mut helm,
        &[in_state("a", "waiting"), in_state("b", "running")],
        &[],
        cx,
    );
    push_approvals(&mut helm, &[ask("mine", "a")], cx);
    assert_eq!(
        recorder.heard(),
        NOTHING,
        "the open session in an active window"
    );
    push_listing(
        &mut helm,
        &[in_state("a", "waiting"), in_state("b", "waiting")],
        &[],
        cx,
    );
    assert_eq!(recorder.heard(), [Sound::Waiting], "another session rings");

    cx.update(|_, cx| ticker::set_active_override(Some(false), cx));
    push_listing(
        &mut helm,
        &[in_state("a", "running"), in_state("b", "waiting")],
        &[],
        cx,
    );
    push_listing(
        &mut helm,
        &[in_state("a", "waiting"), in_state("b", "waiting")],
        &[],
        cx,
    );
    assert_eq!(
        recorder.heard(),
        [Sound::Waiting],
        "an inactive window rings for it"
    );
}

/// A blocked agent's report is a wait like a detected question, so it must ring the waiting chime under the same rules
/// (the acceptance criteria: "play `Sound::Waiting`, respecting Sounds → Waiting and quiet-active-session rules").
/// Specified: with `a` open in an active window, `b` becoming blocked while still running plays the waiting sound once,
/// and staying blocked plays nothing more; `a`, the quiet session, becoming blocked plays nothing; with the waiting
/// switch off, another session becoming blocked plays nothing.
#[gpui::test]
fn a_session_becoming_blocked_rings_the_waiting_sound(cx: &mut TestAppContext) {
    let rows = [
        in_state("a", "running"),
        in_state("b", "running"),
        in_state("c", "running"),
    ];
    let (mut helm, cx, recorder) = open(cx, &rows, &[], row(None, None, None), true);
    assert_eq!(selected(cx).as_deref(), Some("a"), "the premise: a is open");

    let blocked_b = [
        in_state("a", "running"),
        in_state("b", "running").blocked(),
        in_state("c", "running"),
    ];
    push_listing(&mut helm, &blocked_b, &[], cx);
    assert_eq!(recorder.heard(), [Sound::Waiting]);
    push_listing(&mut helm, &blocked_b, &[], cx);
    assert_eq!(recorder.heard(), NOTHING, "still blocked is no new edge");

    let blocked_a = [
        in_state("a", "running").blocked(),
        in_state("b", "running").blocked(),
        in_state("c", "running"),
    ];
    push_listing(&mut helm, &blocked_a, &[], cx);
    assert_eq!(
        recorder.heard(),
        NOTHING,
        "the open session in an active window"
    );

    let off = preferences_state(row(Some(false), None, None));
    helm.push(CollectionChanges {
        collection: off.collection,
        meta: off.meta,
        upsert: off.entries,
        remove: Vec::new(),
    });
    settle(cx);
    push_listing(
        &mut helm,
        &[
            in_state("a", "running").blocked(),
            in_state("b", "running").blocked(),
            in_state("c", "running").blocked(),
        ],
        &[],
        cx,
    );
    assert_eq!(recorder.heard(), NOTHING, "Sounds → Waiting off");
}

// ---- The sidebar's view ----------------------------------------------------------------------------------------------

/// R-J5VZS, R-2KP80: "status sounds follow the sidebar's host selector and filters, and changing that view silently
/// records statuses"; "New approval requests sound regardless of the sidebar's host selector and filters", because
/// "approval cards are always shown". A sessions listing pushed for a new filter shows sessions this client never saw
/// change, and it arrives before the query's reply, so ringing for it would ring on every filter click. Ported from the
/// old spec's "status sounds follow the current view", "new view keeps later status transitions" and "status segments
/// seed sounds silently and do not filter approval bells". Specified, starting under All with `a` running and `b` idle:
/// Waiting's listing, holding `c` waiting, plays nothing while its query is unanswered, but a new request from `a`,
/// which Waiting hides, plays the approval sound; the query's answer plays nothing; `d` starting to wait in that view
/// then plays the waiting sound; All's listing again, where `a` began waiting while hidden, plays nothing, and `a`
/// running and waiting again then plays the waiting sound.
#[gpui::test]
fn a_view_change_records_the_new_views_statuses_silently(cx: &mut TestAppContext) {
    let rows = [in_state("a", "running"), in_state("b", "idle")];
    let (mut helm, cx, recorder) = open(cx, &rows, &[], row(None, None, None), false);
    answer_queries(&mut helm, cx);

    click(cx, "session-status-Waiting");
    push_listing(&mut helm, &[in_state("c", "waiting")], &["a", "b"], cx);
    assert_eq!(
        recorder.heard(),
        NOTHING,
        "the new view's listing, its query unanswered"
    );
    push_approvals(&mut helm, &[ask("hidden", "a")], cx);
    assert_eq!(
        recorder.heard(),
        [Sound::Approval],
        "a request from a session the view hides"
    );
    answer_queries(&mut helm, cx);
    assert_eq!(recorder.heard(), NOTHING, "the query's answer");
    push_listing(
        &mut helm,
        &[in_state("c", "waiting"), in_state("d", "waiting")],
        &[],
        cx,
    );
    assert_eq!(
        recorder.heard(),
        [Sound::Waiting],
        "an edge inside the new view"
    );

    click(cx, "session-status-All");
    let all = [
        in_state("a", "waiting"),
        in_state("b", "idle"),
        in_state("c", "waiting"),
        in_state("d", "waiting"),
    ];
    push_listing(&mut helm, &all, &[], cx);
    answer_queries(&mut helm, cx);
    assert_eq!(recorder.heard(), NOTHING, "back under All");
    let mut running = all.clone();
    running[0] = in_state("a", "running");
    push_listing(&mut helm, &running, &[], cx);
    push_listing(&mut helm, &all, &[], cx);
    assert_eq!(recorder.heard(), [Sound::Waiting]);
}

/// A snapshot whose sessions read failed holds no rows, and the helm's next successful read lists every session
/// at once; taking the empty snapshot as the baseline would ring for every session already waiting the moment the read
/// recovers, a sound about nothing that happened. The old app kept its last statuses through a failed listing read.
/// Specified: a start snapshot with the sessions collection unavailable plays nothing; the recovered listing, holding
/// `a` waiting, plays nothing; `b` starting to wait after that plays the waiting sound.
#[gpui::test]
fn the_listing_that_recovers_from_a_failed_read_is_recorded_silently(cx: &mut TestAppContext) {
    let mut unavailable = listing(&[], &[]);
    unavailable.meta.availability = Availability::Unavailable {
        error: "fixture: the sessions read failed".to_owned(),
    };
    let (mut helm, cx, recorder) = open_with(cx, unavailable, &[], row(None, None, None), false);
    assert_eq!(recorder.heard(), NOTHING, "the start snapshot");

    push_listing(
        &mut helm,
        &[in_state("a", "waiting"), in_state("b", "running")],
        &[],
        cx,
    );
    assert_eq!(recorder.heard(), NOTHING, "the recovered listing");
    push_listing(
        &mut helm,
        &[in_state("a", "waiting"), in_state("b", "waiting")],
        &[],
        cx,
    );
    assert_eq!(recorder.heard(), [Sound::Waiting]);
}

// ---- The switches ----------------------------------------------------------------------------------------------------

/// The switches are the helm's shared preference row, so a change made in Settings arrives as a push, and the owner
/// must play by the row as it is at each observation rather than as it was when the window opened. The choice among
/// simultaneous events is the rules' own (`sounds::rules::tests`). Specified, with waiting stored off: `a` starting to
/// wait plays nothing; once the helm pushes waiting on, `b` starting to wait plays the waiting sound.
#[gpui::test]
fn the_switches_follow_the_pushed_preference_row(cx: &mut TestAppContext) {
    let start = [in_state("a", "running"), in_state("b", "running")];
    let (mut helm, cx, recorder) = open(cx, &start, &[], row(Some(false), None, None), false);

    push_listing(
        &mut helm,
        &[in_state("a", "waiting"), in_state("b", "running")],
        &[],
        cx,
    );
    assert_eq!(recorder.heard(), NOTHING, "waiting is off");

    let state = preferences_state(row(Some(true), None, None));
    helm.push(CollectionChanges {
        collection: state.collection,
        meta: state.meta,
        upsert: state.entries,
        remove: Vec::new(),
    });
    settle(cx);
    push_listing(
        &mut helm,
        &[in_state("a", "waiting"), in_state("b", "waiting")],
        &[],
        cx,
    );
    assert_eq!(recorder.heard(), [Sound::Waiting], "waiting is on");
}
