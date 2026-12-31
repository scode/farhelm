//! Tests of bulk Stop and Delete ([`super::bulk`]), in the real main view over the helm client's fake, as the marking
//! tests run ([`super::marking_tests`], whose fixtures these share). Ported from the old
//! `e2e/tests/bulk-session-actions.spec.ts` cases about batches and the bulk question, and from the old
//! `list/lifecycle.rs` tests' rules, at reference commit `24bc0580`.
//!
//! Small batches use real Ctrl-clicks. Overflow tests mark a range directly since the last row is off screen.
//! Stop and Delete use real clicks on the bar and in the combined marked menu. The bulk question is the prompt's
//! centered dialog (`prompt`, with `prompt-confirm` and `prompt-cancel`), and each of its rows is drawn under
//! `bulk-target-<key>`. The window sends one bulk request at a time per host. The tests observe that hold because
//! the next request on the host appears only after the test answers the last one.

use farhelm_helm_client::Method;
use farhelm_helm_client::collections::decode_changes;
use farhelm_helm_client::fake::{FakeCommand, FakeHelm};
use farhelm_proto::ProviderKind;
use farhelm_proto::notices::{LateAction, LateOutcome};
use farhelm_proto::ui_channel::{
    Availability, Collection, CollectionChanges, CollectionMeta, CollectionState, HostView,
    Preferences, SessionRow,
};
use gpui::{Modifiers, MouseButton, TestAppContext, VisualTestContext};
use serde_json::{Value, json};

use super::bulk::{AFTER_CARRIES_ON, DELETE_ID, STOP_ID};
use super::delete::{MANAGED_CHECKOUT, confirmed_gone};
use super::delete_notice::{BAND_ID, KEPT_ID};
use super::delete_notice_tests::band_notices;
use super::environment_delete_tests::{SLOW_DELETE, assert_slow_delete, slow_delete};
use super::environment_tests::{
    Provider, bash_session, connected, deleting, environment_host, idle, push_host, registry,
    suspended_at,
};
use super::groups_tests::group;
use super::host_rail::tests::{filtered, hover_help};
use super::lifecycle_tests::late_problem;
use super::marking::{CLEAR_ID, COUNT_ID, MENU_DELETE_ID, MENU_ID, MENU_STOP_ID, MENU_TOGGLE_ID};
use super::marking_tests::{
    click_with, count, ctrl, ctrl_click_before_redraw, fleet, requests, rows, start_rename, stored,
};
use super::menu_tests::{any_layer, drawn, ended, entry, label_of, push, snapshot};
use super::pins_tests::away;
use super::retired_tests::retired;
use super::row_tests::texts_within;
use super::status::{self, Live};
use super::tests::{
    Fixture, carrying, change, listing_meta, painted_frame as texts, preferences_state, selected,
    session,
};
use crate::components::Role;
use crate::environment_ui::ProviderUi;
use crate::focus;
use crate::layers;
use crate::notices::{self, Notice};
use crate::operations::{HelmMarker, OpKey, Work};
use crate::session;
use crate::terminal::tunnels;
use crate::test_support::{self, focused_id, frame, show_next_frame};

/// No title follows a bulk consequence, and there is only one question to answer. Exercise the
/// wording directly so a state that rarely reaches a dialog (e.g. a tabless ended session beside
/// a live one) can't silently acquire a single-session question. Direct failures have two distinct
/// consent states, neither of which proves that the process exited.
#[test]
fn every_bulk_consequence_is_a_statement() {
    use super::environment_delete::{Asked, Lane};
    use super::{delete, replace, restart, stop};

    let check = |text: &str| {
        assert!(text.ends_with('.') && !text.contains('?'), "{text}");
        assert!(!text.contains("never started"), "{text}");
    };
    for fixture in [
        session("a"),
        session("a").status(json!({"state": "waiting"})),
        session("a").status(json!({"state": "idle"})),
        session("a").status(json!({"state": "unknown"})),
        ended("a"),
        session("a").status(json!({"state": "interrupted"})),
        session("a").status(json!({"state": "error", "detail": "launch failed"})),
    ] {
        let shell = fixture.clone().launch(json!({
            "kind": "agent",
            "selection": {"harness": "bash", "permissions": null},
            "start": ["bash", "{farhelm_args}"],
            "resume": null,
        }));
        for tabs in [0, 1, 2] {
            for source in [&fixture, &shell] {
                let row: SessionRow = serde_json::from_value(entry(source, tabs).value).unwrap();
                check(&delete::bulk_consequence(&row).text());
                check(&stop::bulk_consequence(&row).text());
                check(&replace::bulk_consequence(&row).text());
                if !row.info.launch.is_shell() {
                    for skipped in [false, true] {
                        let consent = restart::direct_consent(&row, skipped);
                        check(&restart::bulk_consequence(&row, consent).text());
                    }
                }
            }
        }
    }

    let run = "ab".repeat(16);
    for (fixture, ended) in [
        (session("a").failed_direct(&run), false),
        (session("a").ended_failed_direct(&run), true),
    ] {
        let row = fixture.row();
        assert_eq!(stop::shows_agent_ended(&row), ended);
        for statement in [
            delete::bulk_consequence(&row),
            replace::bulk_consequence(&row),
            restart::bulk_consequence(&row, false),
            stop::bulk_consequence(&row),
        ] {
            let text = statement.text();
            check(&text);
            assert!(!text.contains("has ended"), "{text}");
            assert_eq!(text.contains("may still be running"), !ended, "{text}");
        }
    }

    for ui in [sandbox(), ProviderUi(ProviderKind::Podman)] {
        for lane in [Lane::Session, Lane::Whole] {
            let asked = Asked {
                unasked_on: None,
                host: 2,
                ui,
                lane,
                name: String::new(),
            };
            check(&asked.bulk_lane_consequence().text());
        }
        check(&ui.also_deleted_whole());
        check(ui.stop_help());
    }
}

// ---- Helpers ---------------------------------------------------------------------------------------------------------

/// Plain Stop needs a known host even when no question is due. Supply the fleet's ordinary hosts unless
/// the test provides its own registry, including intentionally missing entries.
pub(super) fn open_list(
    cx: &mut TestAppContext,
    mut snapshot: Vec<CollectionState>,
) -> (
    FakeHelm,
    gpui::Entity<super::SessionList>,
    &mut VisualTestContext,
) {
    if !snapshot
        .iter()
        .any(|state| state.collection == Collection::Hosts)
    {
        use crate::hosts::tests::{hosts, reference_hosts};
        snapshot.push(hosts(&reference_hosts()));
    }
    super::marking_tests::open_list(cx, snapshot)
}

/// The commands the window sent since the last look, left unanswered, as (method, path).
fn paths(commands: &[FakeCommand]) -> Vec<(Method, &str)> {
    commands
        .iter()
        .map(|command| (command.method, command.path.as_str()))
        .collect()
}

/// `POST /api/sessions/<key>/stop`, as [`paths`] shows it.
fn stop(key: &str) -> (Method, String) {
    (Method::Post, format!("/api/sessions/{key}/stop"))
}

/// The three independent refusals carried by a marked Stop. A warning for one row must never relax another's guard.
fn stop_body(
    refuse_if_tabs_open: bool,
    refuse_if_agent_running: bool,
    refuse_if_working: bool,
) -> Value {
    json!({
        "refuse_if_tabs_open": refuse_if_tabs_open,
        "refuse_if_agent_running": refuse_if_agent_running,
        "refuse_if_working": refuse_if_working,
    })
}

/// [`paths`] with owned paths, for comparing against [`stop`] and literal Delete paths.
fn owned(commands: &[FakeCommand]) -> Vec<(Method, String)> {
    paths(commands)
        .into_iter()
        .map(|(method, path)| (method, path.to_owned()))
        .collect()
}

/// `DELETE <path>`, as [`owned`] shows it.
fn delete(path: &str) -> (Method, String) {
    (Method::Delete, path.to_owned())
}

/// `commands` split into the Stops and Deletes and everything else (the list's session query, which a selection
/// change sends again), each in the order sent, so a test answers both in the order the fake requires.
fn lifecycle(commands: Vec<FakeCommand>) -> (Vec<FakeCommand>, Vec<FakeCommand>) {
    commands
        .into_iter()
        .partition(|command| command.method == Method::Delete || command.path.ends_with("/stop"))
}

/// Answer each of `others` as done, as the helm answers the list's session query.
fn answer(fake: &mut FakeHelm, others: &[FakeCommand]) {
    for command in others {
        fake.reply(command.id, 200, None);
    }
}

/// Answer `command` as the helm answers a Stop or a Delete that did what it was asked.
fn done(fake: &mut FakeHelm, command: &FakeCommand) {
    let body = (command.method == Method::Post).then(|| json!({}));
    fake.reply(command.id, 200, body);
}

/// The keys of a to e whose row the bulk question draws, in that order.
fn question_rows(cx: &mut VisualTestContext) -> Vec<&'static str> {
    [
        ("a", "bulk-target-a"),
        ("b", "bulk-target-b"),
        ("c", "bulk-target-c"),
        ("d", "bulk-target-d"),
        ("e", "bulk-target-e"),
    ]
    .into_iter()
    .filter(|(_, row)| drawn(cx, row))
    .map(|(key, _)| key)
    .collect()
}

/// The texts painted in the status cell of the bulk question's row for `key` (`bulk-target-word-<key>`), in paint
/// order: a live status's word, or an ended status's words.
fn status_words(cx: &mut VisualTestContext, key: &str) -> Vec<String> {
    texts_within(&frame(cx), &format!("bulk-target-word-{key}"))
        .into_iter()
        .map(|text| text.text.to_string())
        .collect()
}

/// What each window notice about skipped sessions says, oldest first. Read from the drawn banner, whose words must be a
/// node of their own for a screen reader to find them (R-R6TZG), so a notice posted but not drawn fails here.
pub(super) fn skip_notices(cx: &mut VisualTestContext) -> Vec<String> {
    cx.update(|_, cx| notices::posted_with_sequence(cx))
        .into_iter()
        .filter(|(_, notice)| matches!(notice, Notice::SessionsSkipped(_)))
        .map(|(sequence, _)| format!("notice-words-{sequence}"))
        .map(|words| label_of(cx, &words).expect("the banner is drawn"))
        .collect()
}

/// The identity of each posted notice about skipped sessions, oldest first: what its Dismiss button's id ends with.
fn skipped_keys(cx: &mut VisualTestContext) -> Vec<u64> {
    cx.update(|_, cx| notices::posted(cx))
        .iter()
        .filter_map(|notice| match notice {
            Notice::SessionsSkipped(skipped) => Some(skipped.key()),
            _ => None,
        })
        .collect()
}

/// Ctrl-click each of `rows` (row selectors), marking them.
fn mark(cx: &mut VisualTestContext, rows: &[&'static str]) {
    for row in rows {
        click_with(cx, row, ctrl());
    }
}

/// Reproduce a minimized form without needing to open a second conversation.
pub(super) fn keep_answer(cx: &mut VisualTestContext, key: &str) {
    use crate::drafts::{self, QuestionDraft};
    cx.update(|_, cx| {
        drafts::keep_question(
            key,
            QuestionDraft {
                form: crate::direct_agent::question::partial_answer(),
                open: false,
                said: None,
            },
            cx,
        );
        assert!(drafts::has_unsent_answers(key, cx));
    });
    test_support::settle(cx);
}

/// Even with confirmations on, deleting a stopped session can lose its retained
/// prompt at once. Keep focus off Delete when the warning closes over the bar.
#[gpui::test]
fn card_warning_skips_marked_delete_with_a_prompt(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(cx, snapshot(&[(idle("a"), 0), (ended("b"), 0)], false));
    requests(&mut fake);
    cx.update(|_, cx| {
        let mut draft = crate::drafts::PromptDraft::default();
        draft.draft.text = "unsent".into();
        crate::drafts::keep_prompt("b", draft, cx);
        assert!(crate::drafts::unfinished_session("b", cx));
    });
    mark(cx, &["session-row-b"]);
    test_support::focus_without_pressing(cx, DELETE_ID);
    crate::layers_tests::cancel_card_warning(cx);
    assert!(test_support::terminal_focused(cx));
    test_support::keys(cx, "enter");
    assert!(lifecycle(fake.commands()).0.is_empty());
}

/// The open tab makes Delete ask even with confirmations skipped. If its session
/// disappears before the bar redraws, Enter must spare the stopped session and its draft.
#[gpui::test]
fn card_warning_rechecks_marked_delete_after_redraw(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(
            &[
                (idle("a"), 0),
                (ended("b").agent_kind("antigravity-acp"), 0),
                (idle("c"), 1),
            ],
            true,
        ),
    );
    requests(&mut fake);
    cx.update(|_, cx| {
        let mut draft = crate::drafts::PromptDraft::default();
        draft.draft.text = "unsent".into();
        crate::drafts::keep_prompt("b", draft, cx);
    });
    mark(cx, &["session-row-b", "session-row-c"]);
    test_support::focus_without_pressing(cx, DELETE_ID);
    let button = test_support::focused_handle(cx);
    assert!(!cx.update(|window, cx| focus::discards_immediately(&button, window, cx)));
    let warning = crate::layers_tests::open_card_warning(cx);
    let changes = decode_changes(change(listing_meta(&["a", "b"], 2, false), &[], &["c"])).unwrap();
    // One update puts the removal between focus return and the first uncovered frame.
    cx.update(|window, cx| {
        layers::close(warning, window, cx);
        assert!(button.is_focused(window));
        let store = session::current_store(cx).unwrap();
        store.update(cx, |store, cx| store.apply(&changes, cx));
    });
    show_next_frame(cx);
    assert!(cx.update(|window, cx| focus::discards_immediately(&button, window, cx)));
    assert!(test_support::terminal_focused(cx));
    test_support::keys(cx, "enter");
    assert!(lifecycle(fake.commands()).0.is_empty());
    assert!(cx.update(|_, cx| crate::drafts::unfinished_session("b", cx)));
}

/// A minimized answer belongs to the marked session even when another session
/// is open. A card warning must not leave Enter on an immediate Stop or Delete.
/// Once a second mark forces a question, returning to Delete is safe again.
#[gpui::test]
fn card_warning_skips_unconfirmed_marked_actions(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(
            &[
                (idle("a"), 0),
                (
                    session("b")
                        .agent_kind("antigravity-acp")
                        .status(json!({"state":"waiting"})),
                    0,
                ),
                (idle("c"), 1),
            ],
            true,
        ),
    );
    requests(&mut fake);
    mark(cx, &["session-row-b"]);
    assert_eq!(selected(cx).as_deref(), Some("a"));
    keep_answer(cx, "b");

    let warn = |cx: &mut VisualTestContext, id: &str| {
        test_support::focus_without_pressing(cx, id);
        crate::layers_tests::cancel_card_warning(cx);
    };
    for id in [STOP_ID, DELETE_ID] {
        warn(cx, id);
        assert!(test_support::terminal_focused(cx), "{id}");
        test_support::keys(cx, "enter");
        assert!(lifecycle(fake.commands()).0.is_empty());
        assert!(!drawn(cx, "prompt"));
    }

    mark(cx, &["session-row-c"]);
    warn(cx, DELETE_ID);
    assert_eq!(focused_id(cx).as_deref(), Some(DELETE_ID));
    test_support::keys(cx, "enter");
    assert_eq!(question_rows(cx), ["b", "c"]);
    assert!(lifecycle(fake.commands()).0.is_empty());
}

// ---- Batches ---------------------------------------------------------------------------------------------------------

/// Why this matters: R-YRP81: each bulk Stop or Delete batch sends one request at a time per host, hosts
/// independently, and "a second batch started while the first is still running has its own pace", and R-JB2D0: pending
/// rows "do not prevent opening sessions, marking other rows, Clear"; the old spec's "Stop paces nine rows on
/// one host while another progresses". A burst would trip the supervisor's management limit, and a batch that held up
/// everything after it would freeze the list. Specified: with a, b and c on one host and d and e on another, all marked
/// idle and listing no tabs, Stop asks nothing and sends a's and d's Stops only, each refusing new work or tabs; the bar's
/// Stop is the old toolbar's 26 pixels high; Clear empties the bar, and f marked then stopped sends f's Stop at once
/// beside a's; each answer then sends that host's next row in the order drawn (b after a, e after d, c after b), and
/// f's batch, finished first, clears f's mark.
#[gpui::test]
fn a_batch_sends_one_request_per_host_and_a_second_batch_keeps_its_own_pace(
    cx: &mut TestAppContext,
) {
    let (mut fake, list, cx) = open_list(
        cx,
        rows(vec![
            idle("a"),
            idle("b"),
            idle("c"),
            idle("d").host(3),
            idle("e").host(3),
            idle("f"),
        ]),
    );
    requests(&mut fake);
    mark(
        cx,
        &[
            "session-row-a",
            "session-row-b",
            "session-row-c",
            "session-row-d",
            "session-row-e",
        ],
    );
    assert_eq!(count(cx).as_deref(), Some("5 marked"), "the premise");
    assert_eq!(
        f32::from(test_support::bounds(cx, STOP_ID).size.height),
        26.
    );

    test_support::click(cx, STOP_ID);
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"), "all targets are idle and tabless");
    let first = fake.commands();
    assert_eq!(owned(&first), [stop("a"), stop("d")]);
    for command in &first {
        assert_eq!(command.body, Some(stop_body(true, false, true)));
    }

    test_support::click(cx, CLEAR_ID);
    test_support::settle(cx);
    assert_eq!(count(cx), None, "Clear works while the batch runs");
    mark(cx, &["session-row-f"]);
    test_support::click(cx, STOP_ID);
    test_support::settle(cx);
    let second = fake.commands();
    assert_eq!(
        owned(&second),
        [stop("f")],
        "the second batch does not wait for a's host"
    );

    done(&mut fake, &first[0]);
    test_support::settle(cx);
    let after_a = fake.commands();
    assert_eq!(owned(&after_a), [stop("b")]);
    done(&mut fake, &first[1]);
    test_support::settle(cx);
    let after_d = fake.commands();
    assert_eq!(owned(&after_d), [stop("e")]);
    done(&mut fake, &second[0]);
    test_support::settle(cx);
    assert!(!stored(&list, "f", cx), "f's batch cleared its own target");
    assert_eq!(fake.commands().len(), 0);
    done(&mut fake, &after_a[0]);
    test_support::settle(cx);
    let after_b = fake.commands();
    assert_eq!(owned(&after_b), [stop("c")]);
    done(&mut fake, &after_d[0]);
    done(&mut fake, &after_b[0]);
    test_support::settle(cx);
    assert_eq!(fake.commands().len(), 0, "every row was sent once");
}

/// Why this matters: R-87FAP: a failure stays on its own row without undoing siblings, and each refused row, one
/// engaged by its own question or rename included, gets the ordinary action-specific not-started message; R-Q4DVY: a
/// batch "clears its own targets when every completion has finished, including when some rows failed or were refused";
/// the old spec's "Stop reports an engaged row and runs its sibling". Specified: with b's Rename in flight and a, b and
/// c marked, Stop sends a's Stop alone and b's row says "Stop: not started, another operation was in progress. Try
/// again."; the helm refusing a's Stop leaves "Stop: the agent is busy" on a's row and sends c's; once c's is answered
/// no mark is left, and both lines stay.
#[gpui::test]
fn a_refused_row_keeps_its_line_and_its_siblings_go_on(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open_list(cx, rows(vec![idle("a"), idle("b"), idle("c")]));
    requests(&mut fake);
    start_rename("b", cx);
    let rename = fake.commands();
    assert_eq!(rename.len(), 1, "the premise: b's Rename is in flight");
    mark(cx, &["session-row-a", "session-row-b", "session-row-c"]);

    test_support::click(cx, STOP_ID);
    test_support::settle(cx);
    let first = fake.commands();
    assert_eq!(owned(&first), [stop("a")]);
    let not_started = "Stop: not started, another operation was in progress. Try again.";
    assert_eq!(
        label_of(cx, "session-outcome-b").as_deref(),
        Some(not_started)
    );

    fake.reply(rename[0].id, 200, None);
    fake.reply(first[0].id, 409, Some(json!("the agent is busy")));
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, "session-outcome-a").as_deref(),
        Some("Stop: the agent is busy")
    );
    let next = fake.commands();
    assert_eq!(
        owned(&next),
        [stop("c")],
        "the refusal stopped nothing else"
    );

    done(&mut fake, &next[0]);
    test_support::settle(cx);
    for key in ["a", "b", "c"] {
        assert!(!stored(&list, key, cx), "{key}'s mark was the batch's");
    }
    assert_eq!(
        label_of(cx, "session-outcome-a").as_deref(),
        Some("Stop: the agent is busy")
    );
    assert_eq!(
        label_of(cx, "session-outcome-b").as_deref(),
        Some(not_started)
    );
}

/// Why this matters: R-Q4DVY: a batch whose every row was refused still settles, and R-YRP81: "a second batch ... has
/// its own pace", but a row another batch still holds is that batch's: sending it twice would delete or stop it twice;
/// the old spec's "direct Delete" case pressed Delete again while the first batch held both rows. Specified: with a and
/// b ended and listing no tabs on one host, Delete asks nothing and sends a's Delete with `only_if_nothing_alive`; a
/// second Delete sends nothing and gives both rows "Delete: not started, another operation was in progress. Try
/// again.", and that refused batch clears its own unchanged marks; answering a's Delete still sends b's, from the first
/// batch, which clears b's line as it starts.
#[gpui::test]
fn a_second_batch_skips_the_rows_the_first_still_holds(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open_list(
        cx,
        rows(vec![
            session("o"),
            ended("a").unmanaged(),
            ended("b").unmanaged(),
        ]),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);

    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"), "nothing alive, so nothing asks");
    let first = fake.commands();
    assert_eq!(
        owned(&first),
        [delete("/api/sessions/a?only_if_nothing_alive=true")]
    );

    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert_eq!(fake.commands().len(), 0, "no row is sent twice");
    let not_started = "Delete: not started, another operation was in progress. Try again.";
    for outcome in ["session-outcome-a", "session-outcome-b"] {
        assert_eq!(
            label_of(cx, outcome).as_deref(),
            Some(not_started),
            "{outcome}"
        );
    }
    assert!(!stored(&list, "a", cx) && !stored(&list, "b", cx));

    done(&mut fake, &first[0]);
    test_support::settle(cx);
    assert_eq!(
        owned(&fake.commands()),
        [delete("/api/sessions/b?only_if_nothing_alive=true")]
    );
    assert_eq!(label_of(cx, "session-outcome-b"), None);
}

/// Why this matters: the queues and the holds belong to the UI session (R-XC6EG): a queued Delete that outlived a reset
/// would hold the automatic selection back for good, and a batch that went on sending would act for a connection that
/// is gone. Specified: with a open, a's Delete in flight and b's queued on the same host (both ended), a broken channel
/// and a new snapshot listing b and c open b, the newest visit, show no pending Delete on b, and send no Delete of b
/// afterwards.
#[gpui::test]
fn a_reset_drops_the_queued_rows(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(
        cx,
        rows(vec![
            ended("a").unmanaged(),
            ended("b").unmanaged(),
            session("c"),
        ]),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert_eq!(
        owned(&fake.commands()),
        [delete("/api/sessions/a?only_if_nothing_alive=true")],
        "the premise: b is queued"
    );
    assert!(
        label_of(cx, "session-delete-progress-b").is_some(),
        "the premise: b is held"
    );

    fake.break_channel();
    cx.run_until_parked();
    fake.connect(rows(vec![ended("b").unmanaged(), session("c")]));
    test_support::settle(cx);
    assert_eq!(selected(cx).as_deref(), Some("b"));
    assert_eq!(label_of(cx, "session-delete-progress-b"), None);
    let mut after = requests(&mut fake);
    test_support::settle(cx);
    after.extend(requests(&mut fake));
    assert!(
        after.iter().all(|(method, _, _)| *method != Method::Delete),
        "b's Delete went with the reset: {after:?}"
    );
}

/// Why this matters: R-7VQSH: "Accepted queued rows remain pending until their completions finish", and (R-DEXZZ) an
/// open lifecycle confirmation or a pending request refuses another lifecycle action; the old app reserved every
/// admitted row at acceptance. A queued row that looked idle would take a second Stop or Delete that the batch then
/// runs into. Specified: with a and b on one host and listing no tabs, Stop sends a's and holds b, which shows
/// "Stopping…" and whose own menu's Stop is unavailable (the menu stays open on it); a's answer sends b's Stop in the
/// hold's place, still "Stopping…"; b's answer leaves b idle, and its menu's Stop then sends at once.
#[gpui::test]
fn a_queued_row_is_pending_until_its_turn_and_free_after_it(cx: &mut TestAppContext) {
    // After the queue drains, only a known host can accept the row's own plain Stop.
    let mut state = rows(vec![idle("a"), idle("b")]);
    state.push(super::menu_tests::plain_hosts());
    let (mut fake, _list, cx) = open_list(cx, state);
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    test_support::click(cx, STOP_ID);
    test_support::settle(cx);
    let first = fake.commands();
    assert_eq!(owned(&first), [stop("a")], "the premise: b is queued");
    assert_eq!(
        label_of(cx, "session-stop-progress-b").as_deref(),
        Some("Stopping…")
    );
    test_support::click(cx, "session-menu-b");
    test_support::click(cx, "session-menu-stop");
    assert!(
        drawn(cx, "session-menu"),
        "b's Stop is unavailable while queued"
    );
    test_support::keys(cx, "escape");
    assert_eq!(fake.commands().len(), 0);

    done(&mut fake, &first[0]);
    test_support::settle(cx);
    let turn = fake.commands();
    assert_eq!(owned(&turn), [stop("b")]);
    assert_eq!(
        label_of(cx, "session-stop-progress-b").as_deref(),
        Some("Stopping…")
    );

    done(&mut fake, &turn[0]);
    test_support::settle(cx);
    assert_eq!(label_of(cx, "session-stop-progress-b"), None);
    test_support::click(cx, "session-menu-b");
    test_support::click(cx, "session-menu-stop");
    test_support::settle(cx);
    assert_eq!(owned(&fake.commands()), [stop("b")], "b is free again");
}

/// A filter may hide a queued row before its request goes out (R-7VQSH). The first number when it returns
/// could be from an earlier Stop. A later increase or the new Stop's own notice must still clear the wait.
#[gpui::test]
fn a_hidden_bulk_stop_learns_its_baseline_when_the_row_returns(cx: &mut TestAppContext) {
    for failed in [false, true] {
        let mut state = rows(vec![idle("a"), idle("b")]);
        state.push(CollectionState {
            collection: Collection::Notices,
            meta: test_support::meta(&[]),
            entries: vec![],
        });
        let (mut fake, _list, cx) = open_list(cx, state);
        requests(&mut fake);
        toggle(cx, &["session-row-a", "session-row-b"]);
        test_support::click(cx, STOP_ID);
        test_support::settle(cx);
        let first = fake.commands();
        assert_eq!(owned(&first), [stop("a")]);
        assert_eq!(in_flight(cx, "b"), Some(Work::Stop));
        fake.push(change(filtered(&["a"], 2, 1), &[], &["b"]));
        test_support::settle(cx);
        assert!(!drawn(cx, "session-row-b"));
        done(&mut fake, &first[0]);
        test_support::settle(cx);
        let next = fake.commands();
        assert_eq!(owned(&next), [stop("b")]);
        fake.reply_marked(
            next[0].id,
            504,
            vec![HelmMarker::HostReplyBound],
            Some(json!("Waiting.")),
        );
        test_support::settle(cx);
        let mut returned = change(listing_meta(&["a", "b"], 2, false), &[session("b")], &[]);
        returned.upsert[0].value["late_successes"] = json!({"stop": 4});
        fake.push(returned.clone());
        test_support::settle(cx);
        assert_eq!(
            label_of(cx, "session-outcome-b").as_deref(),
            Some("Waiting.")
        );
        if failed {
            fake.push(CollectionChanges {
                collection: Collection::Notices,
                meta: test_support::meta(&["1"]),
                upsert: vec![late_problem(
                    1,
                    "b",
                    LateAction::Stop,
                    LateOutcome::Failed,
                    "refused",
                )],
                remove: vec![],
            });
        } else {
            returned.upsert[0].value["late_successes"]["stop"] = json!(5);
            fake.push(returned);
        }
        test_support::settle(cx);
        assert!(drawn(cx, "session-row-b"));
        assert_eq!(label_of(cx, "session-outcome-b"), None);
    }
}

/// Reserving b behind a isn't a second Stop. If the host check at dispatch prevents that Stop, keep
/// the first one's waiting line and put the reason beside it (R-87FAP).
#[gpui::test]
fn a_skipped_bulk_stop_keeps_the_waiting_line(cx: &mut TestAppContext) {
    let mut host = environment_host(Provider::Sandbox, connected());
    host.is_session_owned = false;
    let (mut fake, cx) = open_environment(cx, &[(session("a"), 0), (session("b"), 0)], true, &host);
    toggle(cx, &["session-row-b"]);
    test_support::click(cx, STOP_ID);
    test_support::settle(cx);
    let sent = fake.commands();
    assert_eq!(owned(&sent), [stop("b")]);
    fake.reply_marked(
        sent[0].id,
        504,
        vec![HelmMarker::HostReplyBound],
        Some(json!("Waiting.")),
    );
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, "session-outcome-b").as_deref(),
        Some("Waiting.")
    );
    toggle(cx, &["session-row-a", "session-row-b"]);
    test_support::click(cx, STOP_ID);
    test_support::settle(cx);
    let first = fake.commands();
    assert_eq!(owned(&first), [stop("a")]);
    assert_eq!(in_flight(cx, "b"), Some(Work::Stop));
    host.is_session_owned = true;
    host.environment = None;
    push_host(&mut fake, &host, cx);
    done(&mut fake, &first[0]);
    test_support::settle(cx);
    assert!(fake.commands().is_empty());
    assert_eq!(in_flight(cx, "b"), None);
    assert_eq!(
        label_of(cx, "session-outcome-b").as_deref(),
        Some("Waiting. · Bulk Stop skipped this session because Farhelm can't verify its host.")
    );
}

/// Why this matters: the old spec's "Stop reports an engaged row and runs its sibling" pressed the bar's Stop while a
/// row's own Delete question was open, through a scripted click that left the question open. In the app a press on the
/// bar closes that anchored question first (a press outside it is its Cancel), so the row is no longer engaged and the
/// bulk Stop must take it like any other. Specified: with a and b marked and b's own Delete question open, a click on
/// the bar's Stop closes the question, sends a's Stop, and then b's once a's is answered; b has no not-started line.
#[gpui::test]
fn a_press_on_the_bar_closes_a_rows_own_question_and_takes_the_row(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(cx, rows(vec![idle("a"), idle("b")]));
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    test_support::click(cx, "session-menu-b");
    test_support::click(cx, "session-menu-delete");
    test_support::settle(cx);
    assert!(
        drawn(cx, "prompt"),
        "the premise: b's Delete question is open"
    );

    test_support::click(cx, STOP_ID);
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"), "the press closed b's question");
    let first = fake.commands();
    assert_eq!(owned(&first), [stop("a")]);
    done(&mut fake, &first[0]);
    test_support::settle(cx);
    assert_eq!(owned(&fake.commands()), [stop("b")]);
    assert_eq!(label_of(cx, "session-outcome-b"), None);
}

// ---- Completion and later choices ------------------------------------------------------------------------------------

/// A marking choice the user makes while a's Stop is in flight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Later {
    /// Clear, mark b and c, and open the bulk Delete question about them.
    AnotherQuestion,
    /// Unmark a and mark it again.
    Remarked,
    /// Open the marked menu over the unchanged mark.
    Menu,
    /// Open the bulk Delete question over the unchanged mark.
    SameQuestion,
}

/// Hold the Stop of idle, tabless a. The user makes the `later` choice, then the helm refuses
/// the Stop. The refusal shows on a's row, and the marks, the menu
/// or the question the later choice left are untouched by the batch's completion. The question over a then still sends
/// a's Delete with the guard it drew (a live agent and no tabs).
fn completion_preserves(later: Later, cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open_list(cx, rows(vec![idle("a"), session("b"), session("c")]));
    requests(&mut fake);
    mark(cx, &["session-row-a"]);
    test_support::click(cx, STOP_ID);
    test_support::settle(cx);
    let held = fake.commands();
    assert_eq!(owned(&held), [stop("a")], "the premise: a's Stop is held");

    match later {
        Later::AnotherQuestion => {
            test_support::click(cx, CLEAR_ID);
            mark(cx, &["session-row-b", "session-row-c"]);
            test_support::click(cx, DELETE_ID);
        }
        Later::Remarked => mark(cx, &["session-row-a", "session-row-a"]),
        Later::Menu => test_support::click(cx, MENU_TOGGLE_ID),
        Later::SameQuestion => test_support::click(cx, DELETE_ID),
    }
    test_support::settle(cx);
    let marked: &[&str] = if later == Later::AnotherQuestion {
        &["b", "c"]
    } else {
        &["a"]
    };
    let questioned = matches!(later, Later::AnotherQuestion | Later::SameQuestion);
    assert_eq!(drawn(cx, "prompt"), questioned, "the premise");
    if questioned {
        assert_eq!(question_rows(cx), marked, "the premise: what it asks about");
    }
    assert_eq!(drawn(cx, MENU_ID), later == Later::Menu, "the premise");

    fake.reply(held[0].id, 409, Some(json!("the first batch was refused")));
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, "session-outcome-a").as_deref(),
        Some("Stop: the first batch was refused"),
        "the premise: the Stop settled"
    );
    for key in ["a", "b", "c"] {
        assert_eq!(stored(&list, key, cx), marked.contains(&key), "{key}");
    }
    assert_eq!(drawn(cx, "prompt"), questioned, "the question stays open");
    assert_eq!(
        drawn(cx, MENU_ID),
        later == Later::Menu,
        "the menu stays open"
    );

    if later == Later::SameQuestion {
        test_support::click(cx, "prompt-confirm");
        test_support::settle(cx);
        assert_eq!(
            owned(&fake.commands()),
            [delete("/api/sessions/a?refuse_if_tabs_open=true")],
            "the preserved question still acts on a, with the live agent's guard it drew"
        );
    }
}

/// Why this matters: R-Q4DVY: a batch clears its own targets "only if the user has made no newer marking choice and
/// opened no marked-actions menu or bulk question", and set equality cannot identify that ownership (the old view's
/// interaction revision). Specified: a later bulk question about other marks keeps those marks and the question.
#[gpui::test]
fn completion_keeps_the_marks_of_a_later_question(cx: &mut TestAppContext) {
    completion_preserves(Later::AnotherQuestion, cx);
}

/// Why this matters: see [`completion_keeps_the_marks_of_a_later_question`]; the same keys marked again are a new
/// choice, which set equality would miss. Specified: unmarking and marking a again keeps a marked.
#[gpui::test]
fn completion_keeps_a_target_marked_again(cx: &mut TestAppContext) {
    completion_preserves(Later::Remarked, cx);
}

/// Why this matters: see [`completion_keeps_the_marks_of_a_later_question`]; a menu opened over unchanged marks is a
/// choice in flight. Specified: the marked menu opened over a stays open and a stays marked.
#[gpui::test]
fn completion_keeps_the_marks_under_a_later_menu(cx: &mut TestAppContext) {
    completion_preserves(Later::Menu, cx);
}

/// Why this matters: see [`completion_keeps_the_marks_of_a_later_question`]; clearing a would make the open question's
/// answer act on nothing. Specified: a bulk Delete question over a stays open, a stays marked, and Confirm sends a's
/// Delete guarded against new tabs.
#[gpui::test]
fn completion_keeps_the_marks_of_a_later_question_about_them(cx: &mut TestAppContext) {
    completion_preserves(Later::SameQuestion, cx);
}

/// Why this matters: R-74JV4: a checkout left behind is never silent, and one bulk Delete can leave several, each named
/// only by its own reply. A band that kept the last reply's notice alone would lose every other folder. Specified: with
/// Skip on and the ended sessions b and c marked, Delete asks nothing and sends b's Delete, then c's; each is answered
/// with a notice naming a folder of its own, and the band shows both notices, b's first. Filtering c out
/// before its turn must not cost its notice the session title or host alias.
#[gpui::test]
fn a_bulk_delete_names_every_folder_it_left_behind(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(&[(session("a"), 0), (ended("b"), 0), (ended("c"), 0)], true),
    );
    requests(&mut fake);
    mark(cx, &["session-row-b", "session-row-c"]);
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"), "the premise: nothing asks");

    let left = |folder: &str| format!("The managed checkout at {folder} was not archived.");
    for (key, folder) in [("b", "/work/b-1"), ("c", "/work/c-2")] {
        let sent = sent_deletes(&mut fake);
        assert_eq!(
            owned(&sent),
            [delete(&format!(
                "/api/sessions/{key}?only_if_nothing_alive=true"
            ))]
        );
        if key == "b" {
            fake.push(change(filtered(&["a", "b"], 3, 2), &[], &["c"]));
            test_support::settle(cx);
            assert!(!drawn(cx, "session-row-c"));
        }
        fake.reply(sent[0].id, 200, Some(json!({ "notice": left(folder) })));
        test_support::settle(cx);
    }
    assert_eq!(band_notices(cx), [left("/work/b-1"), left("/work/c-2")]);
    assert_eq!(
        label_of(cx, "session-delete-notice-context-1").as_deref(),
        Some("c on build-box")
    );
}

// ---- Automatic selection ---------------------------------------------------------------------------------------------

/// Why this matters: R-Y9ZAR: automatic selection after Delete waits until every admitted Delete has settled, queued
/// rows and other hosts included; queued Deletes are not in the operation store until they are sent, so the store alone
/// would let the selection open one; the old spec's "cross-host selection exclusion". Specified: with a open and a and
/// b ended on one host, c ended on another and d alive and unmarked, Delete sends a's and c's; a's Delete done and a
/// gone from a complete listing opens nothing while b is queued; c's done and gone opens nothing while b's is in
/// flight; b's done and gone opens d.
#[gpui::test]
fn automatic_selection_waits_for_every_admitted_delete(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(
        cx,
        rows(vec![
            ended("a").unmanaged(),
            ended("b").unmanaged(),
            ended("c").unmanaged().host(3),
            session("d"),
        ]),
    );
    requests(&mut fake);
    assert_eq!(selected(cx).as_deref(), Some("a"), "the premise: a is open");
    mark(cx, &["session-row-a", "session-row-b", "session-row-c"]);
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    let first = fake.commands();
    assert_eq!(
        owned(&first),
        [
            delete("/api/sessions/a?only_if_nothing_alive=true"),
            delete("/api/sessions/c?only_if_nothing_alive=true"),
        ]
    );
    away(cx);

    done(&mut fake, &first[0]);
    fake.push(change(
        listing_meta(&["b", "c", "d"], 3, false),
        &[],
        &["a"],
    ));
    test_support::settle(cx);
    assert_eq!(selected(cx), None, "b is still queued");
    let (b, queries) = lifecycle(fake.commands());
    assert_eq!(
        owned(&b),
        [delete("/api/sessions/b?only_if_nothing_alive=true")]
    );

    // In the order sent: c's Delete went before the query and b's Delete.
    done(&mut fake, &first[1]);
    answer(&mut fake, &queries);
    fake.push(change(listing_meta(&["b", "d"], 2, false), &[], &["c"]));
    test_support::settle(cx);
    assert_eq!(selected(cx), None, "b's Delete is in flight");
    let (none, queries) = lifecycle(fake.commands());
    assert!(none.is_empty(), "nothing else is sent: {:?}", paths(&none));

    done(&mut fake, &b[0]);
    answer(&mut fake, &queries);
    fake.push(change(listing_meta(&["d"], 1, false), &[], &["b"]));
    test_support::settle(cx);
    assert_eq!(selected(cx).as_deref(), Some("d"));
}

/// The words of a Delete the helm stopped waiting for.
const STILL_DELETING: &str = "buildbox did not answer in time; the delete carries on";

/// a open and b visited before it, both ended, and marked and deleted together from the marked menu, beside a running c
/// made first: a's Delete done and b's answered 504, with the helm's list still holding a. Without the 504, b would be
/// what opens next.
fn b_times_out(
    cx: &mut TestAppContext,
) -> (
    FakeHelm,
    gpui::Entity<super::SessionList>,
    &mut VisualTestContext,
) {
    let mut state = rows(vec![
        ended("a").unmanaged().created(300),
        ended("b").unmanaged().created(200),
        session("c"),
    ]);
    state[1].entries[0].value["visit_history"] = json!(["a", "b"]);
    let (mut fake, list, cx) = open_list(cx, state);
    requests(&mut fake);
    assert_eq!(selected(cx).as_deref(), Some("a"), "the premise: a is open");
    mark(cx, &["session-row-a", "session-row-b"]);
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    let first = fake.commands();
    assert_eq!(
        owned(&first),
        [delete("/api/sessions/a?only_if_nothing_alive=true")]
    );
    away(cx);
    done(&mut fake, &first[0]);
    test_support::settle(cx);
    let (second, queries) = lifecycle(fake.commands());
    assert_eq!(
        owned(&second),
        [delete("/api/sessions/b?only_if_nothing_alive=true")]
    );
    assert!(queries.is_empty(), "a is still listed and open");
    fake.reply_marked(
        second[0].id,
        504,
        vec![HelmMarker::HostReplyBound],
        Some(json!(STILL_DELETING)),
    );
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, "session-outcome-b").as_deref(),
        Some(STILL_DELETING)
    );
    (fake, list, cx)
}

/// Delete `key`'s row, an ended one without tabs, from its menu, and return the request's id.
fn delete_from_menu(
    fake: &mut FakeHelm,
    cx: &mut VisualTestContext,
    button: &'static str,
    key: &str,
) -> u64 {
    requests(fake);
    super::tests::choose_delete(cx, button);
    if drawn(cx, "prompt-confirm") {
        test_support::click(cx, "prompt-confirm");
    }
    let (sent, others) = lifecycle(fake.commands());
    assert!(others.is_empty(), "only the Delete: {:?}", paths(&others));
    assert_eq!(
        owned(&sent),
        [delete(&format!(
            "/api/sessions/{key}?only_if_nothing_alive=true"
        ))]
    );
    sent[0].id
}

/// Why this matters: the helm stops waiting for a slow host, but the Delete goes on there, so b is still listed and may
/// vanish at any moment. b is also the last session the user visited, which made it the first choice after a: the user
/// was put into a session they had just deleted (R-6B2BH, R-Y9ZAR). Specified: a and b are deleted together, a's
/// Delete is done and b's times out; a listing without a opens c.
#[gpui::test]
fn a_timed_out_delete_keeps_its_session_from_opening_by_itself(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = b_times_out(cx);
    fake.push(change(listing_meta(&["b", "c"], 2, false), &[], &["a"]));
    test_support::settle(cx);
    assert_eq!(selected(cx).as_deref(), Some("c"));
}

/// Why this matters: skipping b for good after one slow Delete would leave a window with nothing open beside a session
/// the user kept. The latest answer decides, and a late failure of the first Delete is no answer to one: it comes as a
/// notice (R-6B2BH). Specified: with b's Delete timed out and b alone listed, nothing is open, also after b's row is
/// pushed again with newer activity, since a change of the row is no answer. A second Delete of b that is refused opens
/// b.
#[gpui::test]
fn a_refused_delete_after_a_timed_out_one_makes_the_session_count_again(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = b_times_out(cx);
    fake.push(change(listing_meta(&["b"], 1, false), &[], &["a", "c"]));
    test_support::settle(cx);
    assert_eq!(selected(cx), None, "b's Delete may still finish");
    push(
        &mut fake,
        &["b"],
        &[(ended("b").unmanaged().activity(150), 0)],
        cx,
    );
    assert_eq!(selected(cx), None, "a change of b's row is no answer");

    let again = delete_from_menu(&mut fake, cx, "session-menu-b", "b");
    assert_eq!(selected(cx), None);
    fake.reply(again, 409, Some(json!("the host refused")));
    test_support::settle(cx);
    assert_eq!(selected(cx).as_deref(), Some("b"));
}

/// Why this matters: a window that opens nothing must not look broken: every listed session is still the user's to
/// open, also one that may be going (R-6B2BH). Specified: with b's Delete timed out and b alone listed, nothing is
/// open; a click on b's row opens it.
#[gpui::test]
fn a_click_opens_a_session_whose_delete_timed_out(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = b_times_out(cx);
    fake.push(change(listing_meta(&["b"], 1, false), &[], &["a", "c"]));
    test_support::settle(cx);
    assert_eq!(selected(cx), None, "the premise: nothing is open");
    test_support::click(cx, "session-row-b");
    test_support::settle(cx);
    assert_eq!(selected(cx).as_deref(), Some("b"));
}

/// Why this matters: a reset makes the window like a freshly loaded one, and what this window saw a helm answer before
/// it says nothing certain any more (R-J76YW). Specified: b's Delete timed out; after a broken channel, a new snapshot
/// listing b and c opens b, the latest visit.
#[gpui::test]
fn a_reset_forgets_a_timed_out_delete(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = b_times_out(cx);
    fake.break_channel();
    cx.run_until_parked();
    fake.connect(rows(vec![ended("b").unmanaged(), session("c")]));
    test_support::settle(cx);
    assert_eq!(selected(cx).as_deref(), Some("b"));
}

/// Why this matters: R-PZA4M leaves the selection as it was when the user moves on from a launch. With only sessions
/// being deleted listed, nothing is open, as over an empty list, so the launch's own row must not open by itself
/// either. Specified: with b's Delete timed out and b alone listed, a launch goes out; the pushed row n opens nothing,
/// and neither does the launch's end. A click on n's row opens it.
#[gpui::test]
fn a_launch_beside_a_session_being_deleted_opens_nothing_by_itself(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = b_times_out(cx);
    fake.push(change(listing_meta(&["b"], 1, false), &[], &["a", "c"]));
    test_support::settle(cx);
    assert_eq!(selected(cx), None, "the premise: nothing is open");
    requests(&mut fake);
    cx.update(|_, cx| {
        session::current_operations(cx)
            .unwrap()
            .update(cx, |operations, cx| {
                operations.start(
                    &OpKey::new_launch(),
                    crate::operations::Command::new(
                        Work::Launch,
                        Method::Post,
                        farhelm_helm_client::ApiPath::api(&["sessions"]).unwrap(),
                        Some(json!({})),
                        "POST /api/sessions",
                    ),
                    cx,
                    |_, _| {},
                )
            })
            .unwrap();
    });
    test_support::settle(cx);
    let [create] = &fake.commands()[..] else {
        panic!("one create is out");
    };
    push(&mut fake, &["n", "b"], &[(session("n"), 0)], cx);
    assert_eq!(selected(cx), None, "the pushed row opened nothing");
    fake.reply(create.id, 200, Some(json!({})));
    test_support::settle(cx);
    assert_eq!(selected(cx), None, "and neither did the reply");
    test_support::click(cx, "session-row-n");
    test_support::settle(cx);
    assert_eq!(selected(cx).as_deref(), Some("n"));
}

/// Why this matters: R-Y9ZAR: pending Stop batches do not delay automatic selection; only Deletes hold it back, and a
/// queued Stop is held in the operation store as a Stop, which must not count as one. Specified: with a open and a and
/// b stopping on one host (a's in flight, b's queued), a complete listing without a opens another session at once.
#[gpui::test]
fn a_stop_batch_holds_no_automatic_selection_back(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(cx, rows(vec![idle("a"), idle("b"), idle("c")]));
    requests(&mut fake);
    assert_eq!(selected(cx).as_deref(), Some("a"), "the premise: a is open");
    mark(cx, &["session-row-a", "session-row-b"]);
    test_support::click(cx, STOP_ID);
    test_support::settle(cx);
    assert_eq!(
        owned(&fake.commands()),
        [stop("a")],
        "the premise: b is queued"
    );
    away(cx);

    fake.push(change(listing_meta(&["b", "c"], 2, false), &[], &["a"]));
    test_support::settle(cx);
    let opened = selected(cx);
    assert!(
        matches!(opened.as_deref(), Some("b" | "c")),
        "another session opened: {opened:?}"
    );
}

// ---- The question ----------------------------------------------------------------------------------------------------

/// Each risk alone must bring up the question. A blocked mark can hide work, and even
/// an idle shell can own a job. Confirming either must leave the idle sibling protected
/// if it starts working while the first request is outstanding. A refusal ends that Stop.
#[gpui::test]
fn a_tabless_bulk_stop_asks_once_and_keeps_the_idle_rows_guard(cx: &mut TestAppContext) {
    for (target, consequence) in [
        (
            session("a").blocked(),
            "The agent is working. Stopping ends the agent and its processes.",
        ),
        (
            bash_session("a").status(json!({"state":"idle"})),
            "Stopping ends the shell and its processes.",
        ),
    ] {
        let mut app = cx.new_app();
        let (mut fake, _list, cx) = open_list(&mut app, rows(vec![target, idle("b")]));
        requests(&mut fake);
        mark(cx, &["session-row-a", "session-row-b"]);
        test_support::click(cx, STOP_ID);
        test_support::settle(cx);
        assert_eq!(question_rows(cx), ["a", "b"]);
        assert_eq!(
            label_of(cx, "bulk-target-consequence-a").as_deref(),
            Some(consequence)
        );
        assert_eq!(
            label_of(cx, "bulk-target-consequence-b").as_deref(),
            Some("Stopping ends the agent and its processes.")
        );
        assert!(fake.commands().is_empty());
        test_support::click(cx, "prompt-confirm");
        test_support::settle(cx);
        let first = fake.commands();
        assert_eq!(owned(&first), [stop("a")]);
        assert_eq!(first[0].body, Some(stop_body(true, false, false)));

        // The next request must carry the consent from the question, even after a new listing.
        push(&mut fake, &["a", "b"], &[(session("b"), 0)], cx);
        done(&mut fake, &first[0]);
        test_support::settle(cx);
        let second = fake.commands();
        assert_eq!(owned(&second), [stop("b")]);
        assert_eq!(second[0].body, Some(stop_body(true, false, true)));
        fake.reply(second[0].id, 409, Some(json!("the agent started working")));
        test_support::settle(cx);
        assert_eq!(
            label_of(cx, "session-outcome-b").as_deref(),
            Some("Stop: the agent started working")
        );
        assert!(!drawn(cx, "prompt"));
        assert!(fake.commands().is_empty());
    }
}

/// Stopping one row with tabs brings the other rows into the same question. An answer there
/// allows closing those tabs, but every idle agent still needs its own check for new work.
/// A program shown as ended also needs the independent exit check. The answer returns focus
/// to the marked count until the bar goes away, then to the terminal.
#[gpui::test]
fn a_bulk_stop_asks_about_tabs_and_freezes_each_rows_preconditions(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(&[(idle("a"), 0), (idle("b"), 2), (ended("c"), 0)], false),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a"]);
    test_support::click(cx, STOP_ID);
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"), "a is idle and lists no tab");
    let alone = fake.commands();
    assert_eq!(owned(&alone), [stop("a")]);
    done(&mut fake, &alone[0]);
    test_support::settle(cx);

    mark(cx, &["session-row-a", "session-row-b", "session-row-c"]);
    test_support::click(cx, STOP_ID);
    test_support::settle(cx);
    assert!(drawn(cx, "prompt"));
    assert_eq!(
        fake.commands().len(),
        0,
        "nothing is sent before the answer"
    );
    assert_eq!(question_rows(cx), ["a", "b", "c"]);
    let shown = texts(cx);
    for words in [
        "Stop 3 sessions?",
        "Stopping ends the agent and its processes.",
        "Stopping ends the agent and its processes and closes 2 terminal tabs.",
        "Stopping can end background jobs.",
    ] {
        assert!(shown.iter().any(|text| text == words), "{words}: {shown:?}");
    }
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));

    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"));
    assert_eq!(focused_id(cx).as_deref(), Some(COUNT_ID));
    let mut bodies = Vec::new();
    for key in ["a", "b", "c"] {
        let sent = fake.commands();
        assert_eq!(owned(&sent), [stop(key)], "{key} in its turn");
        bodies.push(sent[0].body.clone());
        done(&mut fake, &sent[0]);
        test_support::settle(cx);
    }
    assert_eq!(
        bodies,
        [
            Some(stop_body(true, false, true)),
            Some(stop_body(false, false, true)),
            Some(stop_body(true, true, true)),
        ]
    );
    assert_eq!(count(cx), None, "the batch cleared its targets");
    assert!(test_support::terminal_focused(cx));
}

/// The old `session-action-completion.spec.ts`, "bulk Stop completion leaves the bystander terminal focused": a batch
/// that finishes while the open session's terminal holds focus must leave the keyboard there. Under
/// the macOS click rule the marking click and the bar's Stop leave focus where it was, which keeps it on the terminal
/// without a click into the grid. Specified, under that rule: with c open and its terminal focused, a marked and its
/// Stop sent from the bar, focus is still on the terminal; the Stop's answer clears a's mark and the bar, and c stays
/// open with its terminal focused.
#[gpui::test]
fn a_finished_stop_batch_leaves_the_open_sessions_terminal_focused(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(cx, rows(vec![idle("c"), idle("a")]));
    cx.update(|_, cx| focus::set_click_focuses_controls(false, cx));
    requests(&mut fake);
    test_support::settle(cx);
    assert!(
        test_support::terminal_focused(cx),
        "the premise: c's terminal"
    );
    mark(cx, &["session-row-a"]);
    test_support::click(cx, STOP_ID);
    test_support::settle(cx);
    let sent = fake.commands();
    assert_eq!(owned(&sent), [stop("a")], "the premise: a's Stop is out");
    assert!(
        test_support::terminal_focused(cx),
        "the premise: still there"
    );

    done(&mut fake, &sent[0]);
    test_support::settle(cx);
    assert_eq!(count(cx), None, "the batch cleared its mark");
    assert!(test_support::terminal_focused(cx), "{:?}", focused_id(cx));
    assert_eq!(selected(cx).as_deref(), Some("c"));
}

/// Why this matters: R-MVW5B: the bulk question "lists one row per target with status, name, full host and what the
/// action will do", with Delete's conditional managed-checkout consequence, and R-WDCMN: Cancel, Close and Escape
/// dismiss it without clearing marks, and R-0Q647 returns focus where it was before the question opened. The rows
/// are what the answer authorizes, so each must say what will happen to its own session, and a keyboard user must be
/// able to scroll every row into view before answering, as the old body's "Sessions affected" region let them (R-FSJA7
/// keeps Tab within a modal's "keyboard scroll regions"). Specified: Delete of a (running, in a managed checkout), b
/// (exited, on a host named `a-very-long-host.example.test`) and c (status unknown) asks "Delete 3 sessions?" with
/// focus on Confirm, rows saying "Running", "Exited (code 0)" and "Unknown", each title, b's full host, each row's
/// Delete consequence and the managed checkout's line once; a screen reader can read each status (R-R6TZG); Tab
/// from Confirm reaches the text's scroll stop, a region named "Sessions affected"; Cancel then sends nothing, keeps
/// the three marks and returns focus to the bar's Delete, where the click put it before the question opened (Linux's
/// click rule, pinned), though focus was last on the stop. The old app returned it to the ⋯ instead. (The stop is there
/// whether or not the rows overflow, under the dialog frame's rule, tested with it; Skip session confirmations is
/// `skip_session_confirmations_runs_bulk_stop_and_delete_unasked`'s.)
#[gpui::test]
fn a_bulk_delete_question_lists_each_target_and_cancel_keeps_the_marks(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open_list(
        cx,
        snapshot(
            &[
                (session("a"), 0),
                (
                    ended("b")
                        .unmanaged()
                        .host_name("a-very-long-host.example.test"),
                    0,
                ),
                (
                    session("c").status(json!({"state": "unknown"})).unmanaged(),
                    0,
                ),
            ],
            false,
        ),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b", "session-row-c"]);
    // A click focuses the control it presses, as it does on Linux; pinned so the premise holds on every platform.
    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("prompt-confirm"),
        "the premise: the question is up"
    );
    assert!(drawn(cx, "prompt"));
    assert_eq!(question_rows(cx), ["a", "b", "c"]);
    let shown = texts(cx);
    for words in [
        "Delete 3 sessions?",
        "Running",
        "Exited (code 0)",
        "Unknown",
        "Still running — deleting kills the agent.",
        "The agent has already ended. Deleting removes the session and can stop background jobs.",
        "Status unknown — the agent may still be running and will be killed.",
    ] {
        assert!(shown.iter().any(|text| text == words), "{words}: {shown:?}");
    }
    assert_eq!(
        shown
            .iter()
            .filter(|text| *text == MANAGED_CHECKOUT)
            .count(),
        1,
        "only a is in a managed checkout"
    );
    for (id, words) in [
        ("bulk-target-status-a", "Running"),
        ("bulk-target-status-b", "Exited (code 0)"),
        ("bulk-target-status-c", "Unknown"),
        ("bulk-target-title-a", "a"),
        ("bulk-target-host-b", "a-very-long-host.example.test"),
        ("bulk-target-managed-checkout-a", MANAGED_CHECKOUT),
    ] {
        assert_eq!(label_of(cx, id).as_deref(), Some(words), "{id}");
    }
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));

    test_support::keys(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-body-stop"));
    let stop = frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some("prompt-body-stop"))
        .expect("the stop is drawn");
    assert_eq!(
        (stop.role, stop.label.as_deref()),
        (Some(Role::Region), Some("Sessions affected"))
    );

    test_support::click(cx, "prompt-cancel");
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"));
    assert_eq!(fake.commands().len(), 0);
    assert_eq!(count(cx).as_deref(), Some("3 marked"));
    assert_eq!(focused_id(cx).as_deref(), Some(DELETE_ID));
    for key in ["a", "b", "c"] {
        assert!(stored(&list, key, cx), "{key}");
    }
}

/// Why this matters: R-CR7XB: the switch skips "session row, header and bulk Stop; session row and bulk Delete", and
/// each runs "with consent from the state shown by that render"; the old spec's "direct Delete skips the live
/// question". Open tabs are where the two part ways: bulk Stop still closes them unasked, while a bulk Delete of a
/// session that has one asks (R-PAD9D, the tests below), so the Delete here is of sessions without any. Specified: with
/// Skip on, Stop of a (one tab) and b asks nothing and sends a's Stop with no precondition. Delete of b (running) and c
/// (interrupted), both tabless, asks nothing. The request for b refuses a tab opened since. The queued Delete
/// carries c's own guard.
#[gpui::test]
fn skip_session_confirmations_runs_bulk_stop_and_delete_unasked(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(
            &[
                (session("a"), 1),
                (session("b"), 0),
                (session("c").status(json!({"state":"interrupted"})), 0),
            ],
            true,
        ),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    test_support::click(cx, STOP_ID);
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"));
    let a = fake.commands();
    assert_eq!(owned(&a), [stop("a")]);
    assert_eq!(a[0].body, Some(stop_body(false, false, false)));
    done(&mut fake, &a[0]);
    test_support::settle(cx);
    let b = fake.commands();
    assert_eq!(owned(&b), [stop("b")]);
    done(&mut fake, &b[0]);
    test_support::settle(cx);

    mark(cx, &["session-row-b", "session-row-c"]);
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"));
    let b = fake.commands();
    assert_eq!(
        owned(&b),
        [delete("/api/sessions/b?refuse_if_tabs_open=true")]
    );
    done(&mut fake, &b[0]);
    test_support::settle(cx);
    assert_eq!(
        owned(&lifecycle(fake.commands()).0),
        [delete("/api/sessions/c?only_if_nothing_alive=true")]
    );
}

/// With Skip on and `row`, which has one open tab, the only mark, the bar's Delete asks, naming the tab, and sends
/// nothing; Confirm then sends `path`, which carries the guard of the row as it was asked about.
fn one_marked_session_with_a_tab_asks(row: Fixture, path: &str, cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(cx, snapshot(&[(row, 1)], true));
    requests(&mut fake);
    mark(cx, &["session-row-a"]);
    assert_eq!(count(cx).as_deref(), Some("1 marked"), "the premise");

    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert_eq!(question_rows(cx), ["a"], "asked, though skipped");
    let consequence = label_of(cx, "bulk-target-consequence-a").unwrap_or_default();
    assert!(
        consequence.starts_with("1 terminal tab is still open"),
        "{consequence}"
    );
    assert!(
        sent_deletes(&mut fake).is_empty(),
        "nothing before the answer"
    );

    show_next_frame(cx);
    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    assert_eq!(owned(&sent_deletes(&mut fake)), [delete(path)]);
}

/// Why this matters: R-PAD9D: deleting a session with an open terminal tab always asks, whichever control the Delete
/// comes from, so that one click cannot end the session and every tab with it. A single mark is the closest a bulk
/// Delete comes to the row's own, and the two once disagreed. Specified: [`one_marked_session_with_a_tab_asks`] for a
/// running session, whose confirmed Delete is unconditional because the question named everything it ends.
#[gpui::test]
fn with_confirmations_skipped_deleting_one_marked_running_session_with_a_tab_asks(
    cx: &mut TestAppContext,
) {
    one_marked_session_with_a_tab_asks(session("a"), "/api/sessions/a", cx);
}

/// Why this matters: the tab is what the user could lose, so an ended agent does not make the Delete safe to skip
/// (R-PAD9D covers every state). Specified: [`one_marked_session_with_a_tab_asks`] for an ended session, whose
/// confirmed Delete still refuses if an agent runs after all.
#[gpui::test]
fn with_confirmations_skipped_deleting_one_marked_ended_session_with_a_tab_asks(
    cx: &mut TestAppContext,
) {
    one_marked_session_with_a_tab_asks(ended("a"), "/api/sessions/a?only_if_agent_ended=true", cx);
}

/// Why this matters: one session with an open tab makes the whole batch ask (R-BTHWQ), and the answer authorizes only
/// the rows the question lists (R-G7ACS), so the question has to list the sessions that would have gone unasked too.
/// Specified: with Skip on and a (running, two tabs), b (a failed direct agent, one tab), c (running, no tab) and d
/// (ended, no tab) marked, Delete asks once about all four, naming the open tabs on a's and b's rows only; Cancel sends
/// nothing and keeps the four marks; asked again and confirmed, each session's Delete goes out in turn with its own
/// row's guard.
#[gpui::test]
fn with_confirmations_skipped_one_session_with_tabs_makes_a_bulk_delete_ask_about_all(
    cx: &mut TestAppContext,
) {
    let run = "ab".repeat(16);
    let (mut fake, list, cx) = open_list(
        cx,
        snapshot(
            &[
                (session("a"), 2),
                (session("b").failed_direct(&run), 1),
                (session("c"), 0),
                (ended("d"), 0),
            ],
            true,
        ),
    );
    requests(&mut fake);
    mark(
        cx,
        &[
            "session-row-a",
            "session-row-b",
            "session-row-c",
            "session-row-d",
        ],
    );
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert_eq!(question_rows(cx), ["a", "b", "c", "d"]);
    for (key, tabs) in [
        ("a", Some("2 terminal tabs are still open")),
        ("b", Some("1 terminal tab is still open")),
        ("c", None),
        ("d", None),
    ] {
        let consequence =
            label_of(cx, &format!("bulk-target-consequence-{key}")).unwrap_or_default();
        match tabs {
            Some(tabs) => assert!(consequence.starts_with(tabs), "{key}: {consequence}"),
            None => assert!(
                !consequence.is_empty() && !consequence.contains("terminal tab"),
                "{key}: {consequence}"
            ),
        }
    }

    test_support::click(cx, "prompt-cancel");
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"));
    assert!(sent_deletes(&mut fake).is_empty(), "Cancel deletes nothing");
    for key in ["a", "b", "c", "d"] {
        assert!(stored(&list, key, cx), "{key} keeps its mark");
    }

    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    show_next_frame(cx);
    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    let failed_run = format!("/api/sessions/b?failed_run={run}");
    for path in [
        "/api/sessions/a",
        &failed_run,
        "/api/sessions/c?refuse_if_tabs_open=true",
        "/api/sessions/d?only_if_nothing_alive=true",
    ] {
        let sent = sent_deletes(&mut fake);
        assert_eq!(owned(&sent), [delete(path)]);
        done(&mut fake, &sent[0]);
        test_support::settle(cx);
    }
    assert!(sent_deletes(&mut fake).is_empty(), "each was sent once");
}

/// Why this matters: marked rows are deleted by one press over a list, where a row with no status is easy to miss,
/// and its agent may still be running (R-CR7XB, R-A2A3P). One such row makes the whole batch ask, as one with tabs
/// does (R-BTHWQ). Specified: with Skip on and a (unreliable last status), b (running) and c (still waiting for its
/// first status) marked, Delete asks once about all three, a's row says that its agent may still be running, and
/// nothing is sent. Cancelled, and with a unmarked, Delete asks nothing and sends the other two in turn.
#[gpui::test]
fn with_confirmations_skipped_one_lost_status_makes_a_bulk_delete_ask_about_all(
    cx: &mut TestAppContext,
) {
    let rows = [
        (session("a").status_lost(), 0),
        (session("b"), 0),
        (session("c").status(json!({"state": "unknown"})), 0),
    ];
    let (mut fake, _list, cx) = open_list(cx, snapshot(&rows, true));
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b", "session-row-c"]);
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert_eq!(question_rows(cx), ["a", "b", "c"], "asked, though skipped");
    assert_eq!(
        label_of(cx, "bulk-target-consequence-a").as_deref(),
        Some("Status unknown — the agent may still be running and will be killed.")
    );
    assert!(
        sent_deletes(&mut fake).is_empty(),
        "nothing before the answer"
    );

    test_support::click(cx, "prompt-cancel");
    test_support::settle(cx);
    toggle(cx, &["session-row-a"]);
    assert_eq!(count(cx).as_deref(), Some("2 marked"), "the premise");
    show_next_frame(cx);
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"), "without a, nothing asks");
    for path in [
        "/api/sessions/b?refuse_if_tabs_open=true",
        "/api/sessions/c?refuse_if_tabs_open=true",
    ] {
        let sent = sent_deletes(&mut fake);
        assert_eq!(owned(&sent), [delete(path)]);
        done(&mut fake, &sent[0]);
        test_support::settle(cx);
    }
}

/// Why this matters: a row the batch leaves out cannot lose its tabs to it, so asking about the rest on its account
/// would bring back the question the user turned off, over a list that doesn't even show the session with the tab
/// (R-PAD9D). Specified: with Skip on, a (one tab) on a sandbox being deleted and running b without a tab on another
/// host, both marked, Delete asks nothing, sends b's Delete alone and leaves the reason on a's row.
#[gpui::test]
fn a_left_out_sessions_tabs_do_not_make_a_bulk_delete_ask(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, deleting(None));
    let (mut fake, cx) = open_environment(
        cx,
        &[(session("a"), 1), (session("b").host(1), 0)],
        true,
        &host,
    );
    toggle(cx, &["session-row-a", "session-row-b"]);
    assert_eq!(count(cx).as_deref(), Some("2 marked"), "the premise");
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"), "a's tab is not at stake");
    assert_eq!(
        owned(&sent_deletes(&mut fake)),
        [delete("/api/sessions/b?refuse_if_tabs_open=true")]
    );
    assert_eq!(
        label_of(cx, "session-outcome-a").as_deref(),
        Some("Delete: This session's sandbox is being deleted, so its actions are unavailable")
    );
}

/// Why this matters: a user who unmarks a session and at once presses Delete has just said to leave that session out,
/// and both can be handled before the bar is drawn again. A Delete cannot be taken back. A session left out has no say
/// in whether to ask either: the question the user turned off would come back over rows that need none (R-PAD9D).
/// Specified: with Skip on, a (one tab, so its Delete asks) and b (no tabs) marked, a unmarked and Delete pressed
/// within one frame, nothing asks and only b's Delete goes; with a alone marked and unmarked the same way, the press
/// asks nothing and sends nothing.
#[gpui::test]
fn a_session_unmarked_just_before_a_bulk_delete_is_left_out(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) =
        open_list(cx, snapshot(&[(session("a"), 1), (session("b"), 0)], true));
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    assert_eq!(count(cx).as_deref(), Some("2 marked"), "the premise");
    show_next_frame(cx);
    let button = test_support::center(cx, DELETE_ID);
    let row = test_support::center(cx, "session-row-a");
    cx.update(|window, cx| {
        ctrl_click_before_redraw(row, window, cx);
        test_support::click_before_redraw(button, window, cx);
    });
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"), "a's tab is not at stake");
    let (deletes, others) = lifecycle(fake.commands());
    assert_eq!(
        owned(&deletes),
        [delete("/api/sessions/b?refuse_if_tabs_open=true")]
    );
    answer(&mut fake, &others);
    fake.reply(deletes[0].id, 409, Some(json!("refused")));
    test_support::settle(cx);

    mark(cx, &["session-row-a"]);
    assert_eq!(count(cx).as_deref(), Some("1 marked"), "the premise");
    show_next_frame(cx);
    let button = test_support::center(cx, DELETE_ID);
    let row = test_support::center(cx, "session-row-a");
    cx.update(|window, cx| {
        ctrl_click_before_redraw(row, window, cx);
        test_support::click_before_redraw(button, window, cx);
    });
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"));
    assert!(lifecycle(fake.commands()).0.is_empty());
}

/// Why this matters: a bulk action covers the marked sessions the user sees (R-PTEYX), and the list can lose one, to a
/// filter for example, before the bar is drawn again. The open session is the case a check of the store would miss:
/// the helm goes on sending it while the list leaves it out. Specified: with a (open) and b marked, a push that keeps a
/// but no longer lists it, and Delete pressed before the next frame, only b's Delete goes, and nothing asks about a's
/// tab.
#[gpui::test]
fn a_session_the_list_just_lost_is_left_out_of_a_bulk_delete(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) =
        open_list(cx, snapshot(&[(session("a"), 1), (session("b"), 0)], true));
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    assert_eq!(count(cx).as_deref(), Some("2 marked"), "the premise");
    show_next_frame(cx);
    let button = test_support::center(cx, DELETE_ID);
    let meta = carrying(listing_meta(&["b"], 2, false), "a");
    let hidden = farhelm_helm_client::collections::decode_changes(change(meta, &[], &[])).unwrap();
    cx.update(|window, cx| {
        let store = crate::session::current_store(cx).unwrap();
        store.update(cx, |store, cx| store.apply(&hidden, cx));
        test_support::click_before_redraw(button, window, cx);
    });
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"));
    assert_eq!(
        owned(&lifecycle(fake.commands()).0),
        [delete("/api/sessions/b?refuse_if_tabs_open=true")]
    );
}

/// Why this matters: the question's Confirm is the press that really deletes, so it must drop a session the list has just
/// lost as the press that asked does (R-G7ACS). The question itself still names that session, because a listing that
/// only hides a session never rewords it. Specified: the Delete question about a (open, listing a tab) and b is up; a
/// push keeps a but no longer lists it, and Confirm is pressed before the next frame; only b's Delete goes.
#[gpui::test]
fn a_session_the_list_just_lost_is_left_out_of_a_confirmed_bulk_delete(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) =
        open_list(cx, snapshot(&[(session("a"), 1), (session("b"), 0)], true));
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert!(drawn(cx, "prompt"), "the premise: a's tab makes it ask");
    show_next_frame(cx);
    let confirm = test_support::center(cx, "prompt-confirm");
    let meta = carrying(listing_meta(&["b"], 2, false), "a");
    let hidden = farhelm_helm_client::collections::decode_changes(change(meta, &[], &[])).unwrap();
    cx.update(|window, cx| {
        let store = crate::session::current_store(cx).unwrap();
        store.update(cx, |store, cx| store.apply(&hidden, cx));
        test_support::click_before_redraw(confirm, window, cx);
    });
    test_support::settle(cx);
    let (deletes, _) = lifecycle(fake.commands());
    let paths: Vec<&str> = deletes
        .iter()
        .map(|command| command.path.split('?').next().unwrap())
        .collect();
    assert_eq!(paths, ["/api/sessions/b"]);
}

/// A preference update can arrive before the window shows it. Stop on the presented bar still needs the confirmation
/// that was in force when that bar drew, even though the live store now says to skip questions.
#[gpui::test]
fn marked_stop_keeps_the_drawn_confirmation_preference(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(cx, snapshot(&[(session("a"), 1)], false));
    requests(&mut fake);
    mark(cx, &["session-row-a"]);
    show_next_frame(cx);
    let position = test_support::center(cx, STOP_ID);
    let preferences = preferences_state(Preferences {
        skip_session_confirmations: Some(true),
        welcome_seen: Some(true),
        ..Preferences::default()
    });
    let changes = decode_changes(CollectionChanges {
        collection: preferences.collection,
        meta: preferences.meta,
        upsert: preferences.entries,
        remove: Vec::new(),
    })
    .unwrap();

    cx.update(|window, cx| {
        let store = session::current_store(cx).unwrap();
        assert!(!super::menu::skips_questions(store.read(cx).collections()));
        store.update(cx, |store, cx| store.apply(&changes, cx));
        assert!(super::menu::skips_questions(store.read(cx).collections()));
        test_support::click_before_redraw(position, window, cx);
    });
    test_support::settle(cx);
    assert_eq!(question_rows(cx), ["a"]);
    assert!(lifecycle(fake.commands()).0.is_empty());
}

/// Right-click one of several marked rows to open the combined menu with lifecycle actions.
/// The bar's own menu button would test the metadata actions alone.
pub(super) fn open_marked_menu(cx: &mut VisualTestContext, row: &'static str) {
    show_next_frame(cx);
    let at = test_support::center(cx, row);
    cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    test_support::settle(cx);
    assert!(drawn(cx, MENU_ID));
}

/// Release over the same control after the intervening frame is on screen. Releasing any sooner
/// could pass a test of changed consent just because the new listener was waiting for presentation.
pub(super) fn hold_marked_click(
    cx: &mut VisualTestContext,
    control: &'static str,
    during_press: impl FnOnce(&mut VisualTestContext),
) {
    show_next_frame(cx);
    let at = test_support::center(cx, control);
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    during_press(cx);
    show_next_frame(cx);
    assert!(
        test_support::bounds(cx, control).contains(&at),
        "{control} moved"
    );
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    test_support::settle(cx);
}

/// Skip makes the click itself the only consent for Stop. Delete has to ask once the tab opens,
/// but releasing a press begun before that change mustn't even open the question. Keep at least two marks
/// so the combined menu can't close automatically for lack of targets.
fn held_marked_action(cx: &mut TestAppContext, control: &'static str) {
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(
            &[(session("a"), 0), (session("b"), 0), (session("c"), 0)],
            true,
        ),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b", "session-row-c"]);
    assert_eq!(count(cx).as_deref(), Some("3 marked"));
    let menu = matches!(control, MENU_STOP_ID | MENU_DELETE_ID);
    if menu {
        open_marked_menu(cx, "session-row-b");
    }
    let ignored = |cx: &mut VisualTestContext, fake: &mut FakeHelm| {
        assert_eq!(count(cx).as_deref(), Some("2 marked"));
        assert_eq!(drawn(cx, MENU_ID), menu, "the release closed the menu");
        assert!(!drawn(cx, "prompt"));
        let (sent, others) = lifecycle(fake.commands());
        assert!(sent.is_empty(), "held {control} sent {:?}", paths(&sent));
        answer(fake, &others);
    };

    hold_marked_click(cx, control, |cx| {
        fake.push(change(listing_meta(&["a", "b"], 2, false), &[], &["c"]));
        test_support::settle(cx);
        assert_eq!(count(cx).as_deref(), Some("2 marked"));
    });
    ignored(cx, &mut fake);

    let tabs = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            let store = session::current_store(cx).unwrap();
            let collections = store.read(cx).collections();
            assert!(super::menu::skips_questions(collections));
            collections.get::<SessionRow>("a").unwrap().info.tabs.len()
        })
    };
    assert_eq!(tabs(cx), 0);
    hold_marked_click(cx, control, |cx| {
        push(&mut fake, &["a", "b"], &[(session("a"), 1)], cx);
        assert_eq!(tabs(cx), 1);
    });
    ignored(cx, &mut fake);

    // A new press that sees the tab survives an ordinary redraw with the same offer.
    hold_marked_click(cx, control, test_support::redraw);
    assert!(!drawn(cx, MENU_ID));
    if matches!(control, STOP_ID | MENU_STOP_ID) {
        assert!(!drawn(cx, "prompt"));
        let (sent, _) = lifecycle(fake.commands());
        assert_eq!(owned(&sent), [stop("a")]);
        assert_eq!(sent[0].body, Some(stop_body(false, false, false)));
    } else {
        assert_eq!(question_rows(cx), ["a", "b"]);
        let consequence = label_of(cx, "bulk-target-consequence-a").unwrap_or_default();
        assert!(
            consequence.starts_with("1 terminal tab is still open"),
            "{consequence}"
        );
        assert!(lifecycle(fake.commands()).0.is_empty());
        test_support::click(cx, "prompt-confirm");
        test_support::settle(cx);
        assert_eq!(owned(&sent_deletes(&mut fake)), [delete("/api/sessions/a")]);
    }
}

/// The bar's Stop must not end a shell that first appeared during the click, even with Skip on.
#[gpui::test]
fn marked_bar_stop_requires_a_fresh_click(cx: &mut TestAppContext) {
    held_marked_action(cx, STOP_ID);
}

/// A stale Stop must leave the combined menu open for a new click on the changed targets.
#[gpui::test]
fn marked_menu_stop_requires_a_fresh_click(cx: &mut TestAppContext) {
    held_marked_action(cx, MENU_STOP_ID);
}

/// A tab opening during Delete on the bar changes the consequences. Only a new click may ask.
#[gpui::test]
fn marked_bar_delete_requires_a_fresh_click(cx: &mut TestAppContext) {
    held_marked_action(cx, DELETE_ID);
}

/// The menu must wait for a fresh Delete before closing and asking about the new tab.
#[gpui::test]
fn marked_menu_delete_requires_a_fresh_click(cx: &mut TestAppContext) {
    held_marked_action(cx, MENU_DELETE_ID);
}

/// A tab arriving just before the press cannot widen the presented Stop's consent. The request sent from the
/// old bar still tells the helm to refuse Stop if any tabs are open.
#[gpui::test]
fn marked_stop_sends_the_drawn_no_tabs_guard(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(cx, snapshot(&[(session("a"), 0)], true));
    requests(&mut fake);
    mark(cx, &["session-row-a"]);
    show_next_frame(cx);
    let position = test_support::center(cx, STOP_ID);

    cx.update(|window, cx| {
        add_tab_before_marked_action(cx);
        test_support::click_before_redraw(position, window, cx);
    });
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"));
    let (commands, _) = lifecycle(fake.commands());
    assert_eq!(owned(&commands), [stop("a")]);
    assert_eq!(commands[0].body, Some(stop_body(true, false, false)));
}

/// Skipping the bulk question leaves the last presented bar as the only source of consent. A live tab appearing
/// just before the press must not turn the Delete into one that can close tabs.
#[gpui::test]
fn marked_delete_sends_the_drawn_no_tabs_guard(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(cx, snapshot(&[(session("a"), 0)], true));
    requests(&mut fake);
    mark(cx, &["session-row-a"]);
    show_next_frame(cx);
    let position = test_support::center(cx, DELETE_ID);

    cx.update(|window, cx| {
        add_tab_before_marked_action(cx);
        test_support::click_before_redraw(position, window, cx);
    });
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"));
    let (commands, _) = lifecycle(fake.commands());
    assert_eq!(
        owned(&commands),
        [delete("/api/sessions/a?refuse_if_tabs_open=true")]
    );
}

/// GPUI can install new listeners before presenting their frame. The latest listener has a different tab guard
/// and must refuse a press until its frame appears. A later press is accepted with that frame's guard.
#[gpui::test]
fn marked_stop_refuses_a_drawn_but_unpresented_action(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(cx, snapshot(&[(session("a"), 0)], true));
    requests(&mut fake);
    mark(cx, &["session-row-a"]);
    show_next_frame(cx);
    let position = test_support::center(cx, STOP_ID);

    cx.update(|window, cx| {
        add_tab_before_marked_action(cx);
        window.draw(cx).clear(cx);
        test_support::click_before_redraw(position, window, cx);
    });
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"));
    assert!(lifecycle(fake.commands()).0.is_empty());

    test_support::click(cx, STOP_ID);
    let (commands, _) = lifecycle(fake.commands());
    assert_eq!(owned(&commands), [stop("a")]);
    assert_eq!(commands[0].body, Some(stop_body(false, false, false)));
}

/// Whether to ask comes from the bar the user saw, like the rest of the press's consent (R-MSEN9). A tab that closes
/// just before the press must not turn a Delete that would have asked into one that runs at once. With Skip on and
/// a's one tab gone from the store but still in the presented bar, Delete asks and sends nothing.
#[gpui::test]
fn marked_delete_asks_about_a_drawn_tab_that_has_since_closed(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(cx, snapshot(&[(session("a"), 1)], true));
    requests(&mut fake);
    mark(cx, &["session-row-a"]);
    show_next_frame(cx);
    let position = test_support::center(cx, DELETE_ID);

    cx.update(|window, cx| {
        change_tabs_before_marked_action(1, 0, cx);
        test_support::click_before_redraw(position, window, cx);
    });
    test_support::settle(cx);
    assert_eq!(question_rows(cx), ["a"]);
    assert!(lifecycle(fake.commands()).0.is_empty());
}

/// The other half of the case above: the bar has been redrawn without a's tab but that frame is not on screen yet, so
/// the press belongs to neither frame and does nothing. Once the frame is shown, a press runs at once (Skip is on)
/// and still refuses a tab opened since.
#[gpui::test]
fn marked_delete_waits_for_the_frame_that_drops_a_closed_tab(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(cx, snapshot(&[(session("a"), 1)], true));
    requests(&mut fake);
    mark(cx, &["session-row-a"]);
    show_next_frame(cx);
    let position = test_support::center(cx, DELETE_ID);

    cx.update(|window, cx| {
        change_tabs_before_marked_action(1, 0, cx);
        window.draw(cx).clear(cx);
        test_support::click_before_redraw(position, window, cx);
    });
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"));
    assert!(lifecycle(fake.commands()).0.is_empty());

    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"));
    assert_eq!(
        owned(&lifecycle(fake.commands()).0),
        [delete("/api/sessions/a?refuse_if_tabs_open=true")]
    );
}

/// Why this matters: with Skip on, the open tab is the only reason this question exists, so once the tab closes it
/// would be tempting to run the Delete or drop the question. Neither is the user's answer: a changed target rewords
/// the question in place and never dispatches (R-G7ACS). Specified: with the question open over running a and its one
/// tab, a listing without the tab leaves the question open with focus still on Confirm, drops the tab from a's
/// consequence and sends nothing; confirming the reworded question sends a's Delete with the no-tabs precondition.
#[gpui::test]
fn a_bulk_delete_question_outlives_the_tab_it_was_asked_about(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(cx, snapshot(&[(session("a"), 1)], true));
    requests(&mut fake);
    mark(cx, &["session-row-a"]);
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert_eq!(question_rows(cx), ["a"], "the premise");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("prompt-confirm"),
        "the premise"
    );

    push(&mut fake, &["a"], &[(session("a"), 0)], cx);
    assert_eq!(question_rows(cx), ["a"], "still asked");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    assert_eq!(
        label_of(cx, "bulk-target-consequence-a").as_deref(),
        Some("Still running — deleting kills the agent.")
    );
    assert!(sent_deletes(&mut fake).is_empty(), "nobody answered");

    show_next_frame(cx);
    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    assert_eq!(
        owned(&sent_deletes(&mut fake)),
        [delete("/api/sessions/a?refuse_if_tabs_open=true")]
    );
}

/// Open a's first tab in the live store without advancing the bar's presentation.
fn add_tab_before_marked_action(cx: &mut gpui::App) {
    change_tabs_before_marked_action(0, 1, cx);
}

/// Put marked row a's tab-list update, `from` tabs to `to`, in the live store without advancing the bar's
/// presentation.
fn change_tabs_before_marked_action(from: usize, to: usize, cx: &mut gpui::App) {
    let store = session::current_store(cx).unwrap();
    let tab_count = |cx: &gpui::App| {
        store
            .read(cx)
            .collections()
            .get::<SessionRow>("a")
            .unwrap()
            .info
            .tabs
            .len()
    };
    assert_eq!(tab_count(cx), from);
    let mut changes = change(listing_meta(&["a"], 1, false), &[], &[]);
    changes.upsert.push(entry(&session("a"), to));
    let changes = decode_changes(changes).unwrap();
    store.update(cx, |store, cx| store.apply(&changes, cx));
    assert_eq!(tab_count(cx), to);
}

/// A new run can exit with the same tab count and no failed-run guard.
/// Require a fresh answer even though Delete would send the same request.
#[gpui::test]
fn a_new_exited_run_rearms_bulk_delete(cx: &mut TestAppContext) {
    check_a_new_exited_run_rearms_bulk_delete(cx, false);
}

/// Terminal rows have no direct permission summary. A new launch alone
/// must invalidate an answer or press that still looks applicable.
#[gpui::test]
fn a_new_exited_run_rearms_bulk_delete_terminal(cx: &mut TestAppContext) {
    check_a_new_exited_run_rearms_bulk_delete(cx, true);
}

/// Hold the words and action constant while varying only the run evidence.
fn check_a_new_exited_run_rearms_bulk_delete(cx: &mut TestAppContext, terminal: bool) {
    let run = |n| {
        if terminal {
            ended("a").terminal_run(n)
        } else {
            ended("a").direct_run(n)
        }
    };
    let row = |generation| (run(generation), 1);
    let (mut fake, _list, cx) = open_list(cx, snapshot(&[row(1)], false));
    requests(&mut fake);
    mark(cx, &["session-row-a"]);
    test_support::click(cx, DELETE_ID);
    show_next_frame(cx);
    assert_eq!(question_rows(cx), ["a"]);
    let words = status_words(cx, "a");
    let position = test_support::center(cx, "prompt-confirm");
    push(&mut fake, &["a"], &[row(2)], cx);
    assert_eq!(status_words(cx, "a"), words);
    cx.update(|window, cx| test_support::click_before_redraw(position, window, cx));
    test_support::settle(cx);
    assert!(lifecycle(fake.commands()).0.is_empty());
    assert_eq!(question_rows(cx), ["a"]);
    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    assert_eq!(lifecycle(fake.commands()).0.len(), 1);
}

/// The same agent failing twice in a row can leave the bulk Delete question word for word unchanged. The
/// earlier answer still cannot authorize the new run. Only a press after presentation sends its id, and the
/// warning already covers all tabs.
#[gpui::test]
fn a_new_failed_run_requires_a_fresh_bulk_answer_even_with_identical_words(
    cx: &mut TestAppContext,
) {
    let first = "ab".repeat(16);
    let second = "cd".repeat(16);
    let row = |run: &str| (session("a").failed_direct(run), 1);
    let (mut fake, _list, cx) = open_list(cx, snapshot(&[row(&first)], false));
    requests(&mut fake);
    mark(cx, &["session-row-a"]);
    test_support::click(cx, DELETE_ID);
    show_next_frame(cx);
    assert_eq!(question_rows(cx), ["a"]);
    let words = status_words(cx, "a");
    assert!(words.iter().any(|word| word.contains("Error")), "{words:?}");
    let position = test_support::center(cx, "prompt-confirm");

    push(&mut fake, &["a"], &[row(&second)], cx);
    assert_eq!(status_words(cx, "a"), words);
    // The listeners for the second run have been drawn. The user has only seen the first question.
    cx.update(|window, cx| test_support::click_before_redraw(position, window, cx));
    test_support::settle(cx);
    assert!(lifecycle(fake.commands()).0.is_empty());
    assert_eq!(question_rows(cx), ["a"]);

    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    assert_eq!(
        owned(&lifecycle(fake.commands()).0),
        [delete(&format!("/api/sessions/a?failed_run={second}"))]
    );
}

/// The status stays Error when the listing starts counting the agent as ended, but the user's consent changes.
/// Bulk Delete must drop the warning about killing the agent without claiming cleanup succeeded. A click before
/// the new question is drawn sends nothing. Only a fresh answer sends the ended-agent guard (R-G7ACS, R-T55JR).
#[gpui::test]
fn an_ended_failed_agent_requires_a_fresh_bulk_answer(cx: &mut TestAppContext) {
    let run = "ab".repeat(16);
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(&[(session("a").failed_direct(&run), 1)], false),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a"]);
    test_support::click(cx, DELETE_ID);
    show_next_frame(cx);
    assert_eq!(question_rows(cx), ["a"]);
    assert!(
        texts(cx)
            .iter()
            .any(|text| text.contains("failed and may still be running")),
        "the premise: the question warns that the agent may still run"
    );
    let words = status_words(cx, "a");
    let position = test_support::center(cx, "prompt-confirm");

    push(
        &mut fake,
        &["a"],
        &[(session("a").ended_failed_direct(&run), 1)],
        cx,
    );
    let ended = cx.update(|_, cx| {
        let store = session::current_store(cx).expect("the premise: a UI session is live");
        let collections = store.read(cx).collections();
        collections
            .get::<SessionRow>("a")
            .map(|row| row.info.agent_known_ended())
    });
    assert_eq!(
        ended,
        Some(true),
        "the premise: the store shows a's agent ended"
    );
    assert_eq!(status_words(cx, "a"), words, "the status word stays Error");
    cx.update(|window, cx| test_support::click_before_redraw(position, window, cx));
    test_support::settle(cx);
    assert!(lifecycle(fake.commands()).0.is_empty());
    assert_eq!(question_rows(cx), ["a"]);
    let row = label_of(cx, "bulk-target-consequence-a").expect("Delete still lists the failed run");
    assert!(
        row.contains("The agent failed. Deleting discards the session"),
        "{row}"
    );
    assert!(!row.contains("has ended"), "{row}");
    assert!(
        !texts(cx)
            .iter()
            .any(|text| text.contains("may still be running"))
    );

    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    assert_eq!(
        owned(&lifecycle(fake.commands()).0),
        [delete("/api/sessions/a?only_if_agent_ended=true")]
    );
}

/// Why this matters: R-G7ACS: "An accepted changed target rewords the question and replaces its opening; authoritative
/// disappearance can remove a target, while a filtered, partial, failed or non-authoritative omission cannot", and
/// "answer-time admission may only remove targets that have stopped being displayed or marked"; the old spec's "Delete
/// rewords and shrinks without gaining targets". The reword is in place, as the old question's was, so focus stays on
/// the answer the user was on rather than jumping while they read. Specified: with a, b and d asked about (all running)
/// and c unmarked, b exiting removes the warning about killing b's agent with focus still on Confirm. A complete listing
/// without d removes d's row ("Delete 2 sessions?"); a filtered listing that leaves a out keeps a's row; once the new
/// words are on screen, Confirm sends b's Delete alone, with the reworded row's `only_if_nothing_alive`, since a is no
/// longer shown. A window notice then says that one session was skipped: a, which is only hidden, and not d, which is
/// gone.
#[gpui::test]
fn a_changed_target_rewords_the_question_which_never_gains_one(cx: &mut TestAppContext) {
    let unmanaged = |key| session(key).unmanaged();
    let (mut fake, _list, cx) = open_list(
        cx,
        rows(vec![
            unmanaged("a"),
            unmanaged("b"),
            unmanaged("c"),
            unmanaged("d"),
        ]),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b", "session-row-d"]);
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert_eq!(question_rows(cx), ["a", "b", "d"], "the premise");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("prompt-confirm"),
        "the premise"
    );
    away(cx);

    push(
        &mut fake,
        &["a", "b", "c", "d"],
        &[(ended("b").unmanaged(), 0)],
        cx,
    );
    assert!(drawn(cx, "prompt"));
    assert_eq!(question_rows(cx), ["a", "b", "d"]);
    assert!(
        texts(cx)
            .iter()
            .any(|text| text == "The agent has already ended. Deleting removes the session and can stop background jobs.")
    );
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("prompt-confirm"),
        "focus stayed where it was"
    );

    fake.push(change(
        listing_meta(&["a", "b", "c"], 3, false),
        &[],
        &["d"],
    ));
    test_support::settle(cx);
    assert_eq!(question_rows(cx), ["a", "b"]);
    assert!(texts(cx).iter().any(|text| text == "Delete 2 sessions?"));

    fake.push(change(filtered(&["b", "c"], 3, 2), &[], &["a"]));
    test_support::settle(cx);
    assert!(
        !drawn(cx, "session-row-a"),
        "the premise: the filter hides a"
    );
    assert_eq!(
        question_rows(cx),
        ["a", "b"],
        "a filtered omission removes nothing"
    );
    let (sent, _) = lifecycle(fake.commands());
    assert!(
        sent.is_empty(),
        "and dispatches nothing: {:?}",
        paths(&sent)
    );

    show_next_frame(cx);
    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    assert_eq!(
        owned(&lifecycle(fake.commands()).0),
        [delete("/api/sessions/b?only_if_nothing_alive=true")]
    );
    assert_eq!(
        skip_notices(cx),
        ["Delete skipped 1 session because the list no longer shows it."]
    );
}

/// Open the Delete question about ended a and b, the only marked sessions, change the listing to `meta` without `gone`,
/// and confirm. Asserts that nothing is sent, and returns the skip notices.
///
/// The two are on hosts of their own with a tab each, so that Delete asks. A listing that failed keeps its last rows on
/// screen, but nothing may act on them (R-PTEYX).
fn confirm_with_both_hidden(
    cx: &mut TestAppContext,
    meta: CollectionMeta,
    gone: &[&str],
) -> Vec<String> {
    let row = |key: &'static str| ended(key).unmanaged().grouped(10);
    let mut state = snapshot(
        &[(session("o"), 0), (row("a"), 1), (row("b").host(3), 1)],
        false,
    );
    state[0].meta.session_groups = vec![group(10, "Review", 2, false)];
    let (mut fake, list, cx) = open_list(cx, state);
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert_eq!(question_rows(cx), ["a", "b"], "the premise");
    let failed = meta.availability != Availability::Available;
    fake.push(change(meta, &[], gone));
    test_support::settle(cx);
    for row in ["session-row-a", "session-row-b"] {
        assert_eq!(drawn(cx, row), failed, "the premise: {row}");
    }
    assert_eq!(question_rows(cx), ["a", "b"], "the question keeps both");
    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    assert!(lifecycle(fake.commands()).0.is_empty());
    assert!(!drawn(cx, "prompt"));
    assert!(
        stored(&list, "a", cx) && stored(&list, "b", cx),
        "both stay marked"
    );
    skip_notices(cx)
}

/// Why this matters: with every session gone from the list, Confirm sends nothing at all, and a question that just
/// closes looks as if it had worked (R-G7ACS).
///
/// Specified: a filter hides both sessions of an open Delete question. Confirming it sends nothing, keeps both marks
/// and says that two sessions were skipped.
#[gpui::test]
fn confirming_after_a_filter_hid_every_target_says_so(cx: &mut TestAppContext) {
    assert_eq!(
        confirm_with_both_hidden(cx, filtered(&["o"], 3, 1), &["a", "b"]),
        ["Delete skipped 2 sessions because the list no longer shows them."]
    );
}

/// Why this matters: collapsing a group hides its sessions without the helm leaving them out, so only what the list
/// drew can tell. The collapse can come from another window (R-G7ACS, R-PTEYX).
///
/// Specified: as for a filter, with the two sessions' group collapsing while the question is open.
#[gpui::test]
fn confirming_after_the_targets_group_collapsed_says_so(cx: &mut TestAppContext) {
    let mut meta = listing_meta(&["o", "a", "b"], 3, false);
    meta.session_groups = vec![group(10, "Review", 2, true)];
    assert_eq!(
        confirm_with_both_hidden(cx, meta, &[]),
        ["Delete skipped 2 sessions because the list no longer shows them."]
    );
}

/// Why this matters: when the helm can't read its sessions, "the list no longer shows them" would send the user looking
/// for a filter (R-G7ACS).
///
/// Specified: as for a filter, with the listing failing while the question is open. The notice gives that reason.
#[gpui::test]
fn confirming_after_the_listing_failed_says_so(cx: &mut TestAppContext) {
    let mut meta = listing_meta(&["o", "a", "b"], 3, false);
    meta.availability = Availability::Unavailable {
        error: "the helm could not read its sessions".into(),
    };
    assert_eq!(
        confirm_with_both_hidden(cx, meta, &[]),
        ["Delete skipped 2 sessions because Farhelm couldn't load the session list."]
    );
}

/// Why this matters: equal notices are merged, so a second action that skipped as many sessions would leave the first
/// banner standing as if nothing new had happened (R-G7ACS, as R-HNHN8 has it for interrupted uploads).
///
/// Specified: two Delete questions are confirmed one after the other, each with the same two sessions hidden. Two
/// banners show, and dismissing the first leaves the second.
#[gpui::test]
fn each_action_that_skips_sessions_shows_its_own_notice(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(
        cx,
        snapshot(
            &[
                (session("o"), 0),
                (ended("a").unmanaged(), 1),
                (ended("b").unmanaged(), 1),
            ],
            false,
        ),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    let rows = [(ended("a").unmanaged(), 1), (ended("b").unmanaged(), 1)];
    for _ in 0..2 {
        push(&mut fake, &["o", "a", "b"], &rows, cx);
        test_support::click(cx, DELETE_ID);
        test_support::settle(cx);
        assert_eq!(question_rows(cx), ["a", "b"], "the premise");
        fake.push(change(filtered(&["o"], 3, 1), &[], &["a", "b"]));
        test_support::settle(cx);
        test_support::click(cx, "prompt-confirm");
        test_support::settle(cx);
    }
    let text = "Delete skipped 2 sessions because the list no longer shows them.";
    assert_eq!(skip_notices(cx), [text, text]);

    let keys = skipped_keys(cx);
    let first = format!("notice-dismiss-skipped-sessions-{}", keys[0]);
    let at = frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(&first))
        .expect("the first banner has its own Dismiss")
        .bounds
        .center();
    test_support::show_next_frame(cx);
    cx.simulate_click(at, Modifiers::none());
    test_support::settle(cx);
    assert_eq!(skipped_keys(cx), keys[1..]);
}

/// Why this matters: a listing can change a target while the user is pressing Confirm, and the click runs only when the
/// button comes up. It used to stop what the new words named, which the user had not read (R-45WFZ). Specified, with a
/// (no tabs) and b (two tabs) asked about: b dropping to one tab while Confirm is held rewords b's row; letting go once
/// that is on screen sends nothing and leaves the question open; the next click sends a's Stop, the batch's first.
#[gpui::test]
fn a_click_held_while_a_target_changes_stops_nothing(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(cx, snapshot(&[(idle("a"), 0), (idle("b"), 2)], false));
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    test_support::click(cx, STOP_ID);
    test_support::settle(cx);
    assert_eq!(question_rows(cx), ["a", "b"], "the premise");
    show_next_frame(cx);

    let at = test_support::center(cx, "prompt-confirm");
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    push(&mut fake, &["a", "b"], &[(idle("b"), 1)], cx);
    show_next_frame(cx);
    let shown = texts(cx);
    assert!(
        shown
            .iter()
            .any(|text| text
                == "Stopping ends the agent and its processes and closes 1 terminal tab."),
        "the premise: b's row was reworded: {shown:?}"
    );
    assert!(
        test_support::bounds(cx, "prompt-confirm").contains(&at),
        "the premise: Confirm is still under the pointer"
    );
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    test_support::settle(cx);
    let (sent, others) = lifecycle(fake.commands());
    assert!(sent.is_empty(), "the held click sent {:?}", paths(&sent));
    assert!(drawn(cx, "prompt"), "and left the question open");
    answer(&mut fake, &others);

    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    assert_eq!(owned(&lifecycle(fake.commands()).0), [stop("a")]);
}

/// Why this matters: a press on the bar's Stop or Delete must count its targets from what the frame drew, and only
/// marked rows shown are drawn; a hidden mark acted on would delete a session the user cannot see. Specified: with a
/// and b marked and a filtered listing hiding b, the bar says "1 marked" and Delete of a (nothing alive) sends a's
/// Delete alone.
#[gpui::test]
fn a_batch_acts_only_on_the_marks_shown(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(
        cx,
        rows(vec![
            session("o"),
            ended("a").unmanaged(),
            ended("b").unmanaged(),
        ]),
    );
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    away(cx);
    fake.push(change(filtered(&["o", "a"], 3, 2), &[], &["b"]));
    test_support::settle(cx);
    assert_eq!(count(cx).as_deref(), Some("1 marked"), "the premise");

    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert_eq!(
        owned(&fake.commands()),
        [delete("/api/sessions/a?only_if_nothing_alive=true")]
    );
}

/// Why this matters: R-G7ACS: "authoritative disappearance can remove" a target, and a question about nothing would
/// authorize nothing; the old reconcile closed the question once no target was left. Like any close of it, that one
/// returns focus where it was before the question opened (R-0Q647, R-DK175). Specified: with c open and focused on its
/// row, a and b marked, and the macOS click rule (the bar's Delete takes no focus, so row c holds it when the question
/// opens), the Delete question asks about a and b; a complete listing without either closes it, sends nothing, and
/// leaves focus on row c, still drawn. Before R-0Q647 followed R-DK175 the question returned focus to the bar's ⋯,
/// and the terminal took it once the bar went.
#[gpui::test]
fn the_question_closes_once_no_target_is_left(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(cx, fleet(&["c", "a", "b"]));
    requests(&mut fake);
    // Marking c and unmarking it again leaves focus on c's row, which survives the listing below.
    mark(
        cx,
        &[
            "session-row-a",
            "session-row-b",
            "session-row-c",
            "session-row-c",
        ],
    );
    assert_eq!(count(cx).as_deref(), Some("2 marked"), "the premise");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-row-c"),
        "the premise"
    );
    cx.update(|_, cx| focus::set_click_focuses_controls(false, cx));
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert_eq!(question_rows(cx), ["a", "b"], "the premise");
    away(cx);

    fake.push(change(listing_meta(&["c"], 1, false), &[], &["a", "b"]));
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"));
    let (sent, _) = lifecycle(fake.commands());
    assert!(sent.is_empty(), "{:?}", paths(&sent));
    assert_eq!(selected(cx).as_deref(), Some("c"), "c stays open");
    assert!(
        drawn(cx, "session-row-c"),
        "the premise: the opener's row is still drawn"
    );
    assert_eq!(focused_id(cx).as_deref(), Some("session-row-c"));
}

/// Why this matters: the same close under Linux's click rule, where the click on the bar's Delete focused it, so that
/// is where focus was before the question opened (R-0Q647, R-DK175). The question closes in the update that drops its
/// last target, before the frame that stops drawing the bar, so focus goes back to Delete and then has to recover once
/// the bar is gone; a recovery that missed it would leave focus on a control nothing draws, where no key reaches
/// Farhelm. Specified: with c open and focused on its row, a and b marked, and Linux's click rule, the Delete question
/// asks about a and b; a complete listing without either closes it, sends nothing, draws no
/// bar, and leaves focus on the open session's terminal.
#[gpui::test]
fn under_linuxs_click_rule_the_question_closing_with_no_target_left_recovers_focus(
    cx: &mut TestAppContext,
) {
    let (mut fake, _list, cx) = open_list(cx, fleet(&["c", "a", "b"]));
    requests(&mut fake);
    mark(
        cx,
        &[
            "session-row-a",
            "session-row-b",
            "session-row-c",
            "session-row-c",
        ],
    );
    assert_eq!(count(cx).as_deref(), Some("2 marked"), "the premise");
    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert_eq!(question_rows(cx), ["a", "b"], "the premise");
    away(cx);

    fake.push(change(listing_meta(&["c"], 1, false), &[], &["a", "b"]));
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"));
    let (sent, _) = lifecycle(fake.commands());
    assert!(sent.is_empty(), "{:?}", paths(&sent));
    assert!(!drawn(cx, DELETE_ID), "the premise: the bar is gone");
    assert!(
        test_support::terminal_focused(cx),
        "focus is on the terminal: {:?}",
        focused_id(cx)
    );
}

/// Why this matters: R-2805S, "Nothing closes a dialog, menu, popup list or confirmation it did not open". The
/// bulk question's own close, once a listing proves every target gone, must take only the question and what was opened
/// from it, not a dialog another owner opened above it: an approval card's tunnel warning, which a press on the card
/// opens over any dialog. On macOS that press leaves focus in the question, so the focus rules alone would make the
/// question the warning's parent; the card's opener marks the warning as opened from the card instead.
///
/// Specified: with the Delete question asking about a and b and focus on its Confirm, a tunnel warning asked from an
/// update and marked as opened from an approval card in that update, as a card's Tunnel and open does, opens above the
/// question; a complete listing without a or b closes the question and sends nothing, and the warning stays open.
#[gpui::test]
fn closing_the_question_leaves_a_warning_an_approval_card_opened_above_it(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(cx, fleet(&["c", "a", "b"]));
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert_eq!(question_rows(cx), ["a", "b"], "the premise");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("prompt-confirm"),
        "the premise: focus is in the question"
    );
    let warning = cx.update(|window, cx| {
        let mark = focus::Mark::take(cx);
        let warning = tunnels::ask_consent_about(None, &mark, window, cx, |_| {})?;
        layers::opened_from_approval_card(warning, window, cx);
        Some(warning)
    });
    test_support::settle(cx);
    let warning = warning.expect("the premise: the warning opened");

    fake.push(change(listing_meta(&["c"], 1, false), &[], &["a", "b"]));
    test_support::settle(cx);
    assert!(
        !drawn(cx, "bulk-target-a"),
        "the question closed with no target left"
    );
    let (sent, _) = lifecycle(fake.commands());
    assert!(sent.is_empty(), "{:?}", paths(&sent));
    assert!(
        test_support::is_open(cx, warning),
        "the warning above it stayed open"
    );
}

/// Why this matters: the question's rows say each target's status, and the old question replaced itself in place on
/// any change it drew, its status words included, so a row never named a status its session had left. An agent at work
/// moves between Running, Waiting and Idle every turn, so the reword must also leave focus alone, or it would move
/// under the user while they read. Specified: with the Delete question asking about running a and b and focus on its
/// Confirm, a listing that makes b idle with unseen output (the premise checked in the store) leaves the question open
/// with b's row saying "Idle — new output" in place of "Running", a's row still "Running", and focus still on Confirm.
#[gpui::test]
fn a_status_word_change_rewords_the_question_in_place(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(cx, fleet(&["a", "b"]));
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("prompt-confirm"),
        "the premise"
    );
    assert!(
        status_words(cx, "b").contains(&"Running".to_owned()),
        "the premise: b's row says Running"
    );

    push(
        &mut fake,
        &["a", "b"],
        &[(
            session("b")
                .status(json!({"state": "idle"}))
                .activity(200)
                .seen(Some(100)),
            0,
        )],
        cx,
    );
    let live = cx.update(|_, cx| {
        let store = session::current_store(cx).expect("the premise: a UI session is live");
        let collections = store.read(cx).collections();
        collections.get::<SessionRow>("b").and_then(status::live)
    });
    assert_eq!(
        live,
        Some(Live::IdleUnseen),
        "the premise: b now reads \"Idle — new output\""
    );
    assert!(drawn(cx, "prompt"));
    assert_eq!(question_rows(cx), ["a", "b"]);
    let b = status_words(cx, "b");
    assert!(b.contains(&"Idle — new output".to_owned()), "{b:?}");
    assert!(!b.contains(&"Running".to_owned()), "{b:?}");
    assert!(status_words(cx, "a").contains(&"Running".to_owned()));
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
}

/// Only a change to the displayed status should reword a bulk question. A refusal
/// brings back the unread status without a store push, and the user's old answer
/// must then wait for a frame showing the new words (R-G7ACS, R-45WFZ).
#[gpui::test]
fn only_a_refused_read_mark_rewords_the_bulk_question(cx: &mut TestAppContext) {
    let idle = || session("a").status(json!({"state": "idle"}));
    let (mut fake, _list, cx) = open_list(cx, rows(vec![idle(), session("b")]));
    assert_eq!(selected(cx).as_deref(), Some("a"));
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    test_support::click(cx, DELETE_ID);
    show_next_frame(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    assert!(status_words(cx, "a").contains(&"Idle".to_owned()));

    push(&mut fake, &["a", "b"], &[(idle().activity(250), 0)], cx);
    let commands = fake.commands();
    let [mark] = &commands[..] else {
        panic!("expected one automatic read, got {commands:?}");
    };
    assert_eq!(mark.path, "/api/sessions/a/seen");
    assert_eq!(mark.body, Some(json!({"seen_activity_at": 250})));
    assert!(status_words(cx, "a").contains(&"Idle".to_owned()));
    show_next_frame(cx);
    fake.reply(mark.id, 500, None);
    test_support::settle(cx);

    // A raw key skips the frame that the normal keys helper presents before input.
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    test_support::press(cx, "enter", false);
    test_support::release(cx, "enter");
    assert!(fake.commands().is_empty());
    assert!(status_words(cx, "a").contains(&"Idle — new output".to_owned()));
    test_support::keys(cx, "enter");
    test_support::settle(cx);
    assert_eq!(
        owned(&lifecycle(fake.commands()).0),
        [delete("/api/sessions/a?refuse_if_tabs_open=true")]
    );
}

/// Why this matters: the bulk question can stay open while agents work, so a listing can reword it after the user has
/// moved focus inside it, onto Cancel to back out, say. Closing it and asking again, as this port once did, put focus
/// back on a starting answer each time; a reword in place must leave it on the control the user chose, and the answers
/// must then act on the reworded targets. Specified: with the Delete question over running a and b and Shift+Tab
/// pressed (focus on Cancel), b exiting (checked in the store) removes the warning about killing b's agent. Focus stays on
/// Cancel. Tab to Confirm and, once the new words are on screen, Enter sends a's Delete with `refuse_if_tabs_open`,
/// then b's with the reworded row's `only_if_nothing_alive`.
#[gpui::test]
fn a_reword_keeps_focus_where_the_user_put_it_in_the_question(cx: &mut TestAppContext) {
    let unmanaged = |key| session(key).unmanaged();
    let (mut fake, _list, cx) = open_list(cx, rows(vec![unmanaged("a"), unmanaged("b")]));
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert_eq!(question_rows(cx), ["a", "b"], "the premise");
    test_support::keys(cx, "shift-tab");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("prompt-cancel"),
        "the premise: the user moved focus to Cancel"
    );

    push(&mut fake, &["a", "b"], &[(ended("b").unmanaged(), 0)], cx);
    let b_ended = cx.update(|_, cx| {
        let store = session::current_store(cx).expect("the premise: a UI session is live");
        let collections = store.read(cx).collections();
        collections
            .get::<SessionRow>("b")
            .map(|row| row.info.status.has_ended())
    });
    assert_eq!(b_ended, Some(true), "the premise: b ended in the store");
    assert!(
        texts(cx)
            .iter()
            .any(|text| text == "The agent has already ended. Deleting removes the session and can stop background jobs.")
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));

    test_support::keys(cx, "tab");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("prompt-confirm"),
        "the premise"
    );
    show_next_frame(cx);
    test_support::keys(cx, "enter");
    let first = fake.commands();
    assert_eq!(
        owned(&lifecycle(first.clone()).0),
        [delete("/api/sessions/a?refuse_if_tabs_open=true")]
    );
    for command in &first {
        done(&mut fake, command);
    }
    test_support::settle(cx);
    assert_eq!(
        owned(&lifecycle(fake.commands()).0),
        [delete("/api/sessions/b?only_if_nothing_alive=true")],
        "b goes with the guard the reworded row drew"
    );
}

// ---- Retired containerized sessions ---------------------------------------------------------------------------------

/// Why this matters: R-6BR2C: such a session supports Delete only, and the helm refuses its Stop, so a bulk Stop that
/// sent one would only leave a refusal behind; the old bar left it out of Stop without a word and kept its mark, since
/// it was never the batch's; its Delete took every mark. Specified: with ordinary o open and retired r and idle b
/// marked, Stop asks nothing and sends b's Stop alone, r gets no line, and once b's Stop is answered b's mark is gone
/// and r's stays ("1 marked"); with b marked again, Delete asks about r and b, and its Confirm sends r's Delete and
/// then b's.
#[gpui::test]
fn a_bulk_stop_leaves_a_retired_session_out_and_delete_takes_it(cx: &mut TestAppContext) {
    let (mut fake, list, cx) = open_list(cx, rows(vec![session("o"), retired("r"), idle("b")]));
    requests(&mut fake);
    mark(cx, &["session-row-r", "session-row-b"]);
    assert_eq!(count(cx).as_deref(), Some("2 marked"), "the premise");

    test_support::click(cx, STOP_ID);
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"), "b is idle and tabless");
    let sent = fake.commands();
    assert_eq!(owned(&sent), [stop("b")]);
    assert_eq!(label_of(cx, "session-outcome-r"), None);

    done(&mut fake, &sent[0]);
    test_support::settle(cx);
    assert_eq!(lifecycle(fake.commands()).0.len(), 0, "nothing for r");
    assert!(!stored(&list, "b", cx), "b's mark was the batch's");
    assert!(stored(&list, "r", cx), "r was never a target");
    assert_eq!(count(cx).as_deref(), Some("1 marked"));

    mark(cx, &["session-row-b"]);
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert_eq!(
        (drawn(cx, "bulk-target-r"), drawn(cx, "bulk-target-b")),
        (true, true),
        "the question asks about both"
    );
    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    let first = fake.commands();
    assert_eq!(
        owned(&lifecycle(first.clone()).0),
        [delete("/api/sessions/r?refuse_if_tabs_open=true")]
    );
    for command in &first {
        done(&mut fake, command);
    }
    test_support::settle(cx);
    assert_eq!(
        owned(&lifecycle(fake.commands()).0),
        [delete("/api/sessions/b?refuse_if_tabs_open=true")]
    );
}

/// Why this matters: R-4S0RT: a session whose environment is being deleted has its actions
/// unavailable, and the old batch left such a target out with "Delete: <reason>" on its row while its siblings went on.
/// The ordinary not-started line ("another operation was in progress. Try again.") would send the user to retry what
/// cannot run until the environment is gone. Specified: with Skip on, a on a sandbox being deleted and ordinary b on
/// another host, both marked, Stop sends b's Stop alone and a's row says "Stop: This session's sandbox is being
/// deleted, so its actions are unavailable"; once b's Stop is answered, b's mark is gone and a's stays, since a was
/// never the batch's; with b marked again, Delete sends b's Delete alone and a's row says "Delete: " and the same
/// reason.
#[gpui::test]
fn a_bulk_action_leaves_out_a_session_being_deleted_and_says_why(cx: &mut TestAppContext) {
    let mut snapshot = snapshot(&[(session("a"), 0), (session("b").host(1), 0)], true);
    snapshot.push(registry(&environment_host(
        Provider::Sandbox,
        deleting(None),
    )));
    let (mut fake, list, cx) = open_list(cx, snapshot);
    requests(&mut fake);
    let reason = "This session's sandbox is being deleted, so its actions are unavailable";

    mark(cx, &["session-row-a", "session-row-b"]);
    assert_eq!(count(cx).as_deref(), Some("2 marked"), "the premise");
    test_support::click(cx, STOP_ID);
    test_support::settle(cx);
    let sent = fake.commands();
    assert_eq!(owned(&sent), [stop("b")]);
    assert_eq!(
        label_of(cx, "session-outcome-a"),
        Some(format!("Stop: {reason}"))
    );
    done(&mut fake, &sent[0]);
    test_support::settle(cx);
    assert!(!stored(&list, "b", cx), "b's mark was the batch's");
    assert!(stored(&list, "a", cx), "a was never a target");

    mark(cx, &["session-row-b"]);
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert_eq!(
        owned(&lifecycle(fake.commands()).0),
        [delete("/api/sessions/b?refuse_if_tabs_open=true")]
    );
    assert_eq!(
        label_of(cx, "session-outcome-a"),
        Some(format!("Delete: {reason}"))
    );
}

/// Why this matters: the bulk question's answer authorizes what it draws, and the old batch left a session whose
/// environment is being deleted out when the batch was drawn (`exclude_unavailable`), so the question never offers
/// what cannot run. Specified: with running a on a sandbox being deleted and running b on another host, both marked,
/// Delete leaves "Delete: This session's sandbox is being deleted, so its actions are unavailable" on a's row at once
/// and asks about b alone; Confirm sends b's Delete alone.
#[gpui::test]
fn the_bulk_question_leaves_out_a_session_being_deleted(cx: &mut TestAppContext) {
    let mut snapshot = snapshot(&[(session("a"), 0), (session("b").host(3), 0)], false);
    snapshot.push(registry(&environment_host(
        Provider::Sandbox,
        deleting(None),
    )));
    let (mut fake, _list, cx) = open_list(cx, snapshot);
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b"]);
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert_eq!(question_rows(cx), ["b"], "a is left out of the question");
    assert_eq!(
        label_of(cx, "session-outcome-a").as_deref(),
        Some("Delete: This session's sandbox is being deleted, so its actions are unavailable")
    );
    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    assert_eq!(
        owned(&lifecycle(fake.commands()).0),
        [delete("/api/sessions/b?refuse_if_tabs_open=true")]
    );
}

/// A mixed selection keeps Delete available while one environment is being removed. When that environment reconnects
/// before the next frame, the old bar must still leave its session out of the question.
#[gpui::test]
fn a_reconnected_environment_stays_out_of_the_delete_from_an_older_bar(cx: &mut TestAppContext) {
    let deleting = environment_host(Provider::Sandbox, deleting(None));
    let (mut fake, cx) = open_environment(
        cx,
        &[(session("a"), 0), (session("b").host(1), 0)],
        false,
        &deleting,
    );
    toggle(cx, &["session-row-a", "session-row-b"]);
    show_next_frame(cx);
    assert_eq!(count(cx).as_deref(), Some("2 marked"));
    let position = test_support::center(cx, DELETE_ID);
    let reconnected = registry(&environment_host(Provider::Sandbox, connected()));
    let changes = decode_changes(CollectionChanges {
        collection: reconnected.collection,
        meta: reconnected.meta,
        upsert: reconnected.entries,
        remove: Vec::new(),
    })
    .unwrap();

    cx.update(|window, cx| {
        assert!(super::environment::deleting_reason("a", cx).is_some());
        let store = session::current_store(cx).unwrap();
        store.update(cx, |store, cx| store.apply(&changes, cx));
        assert!(super::environment::deleting_reason("a", cx).is_none());
        test_support::click_before_redraw(position, window, cx);
    });
    test_support::settle(cx);
    assert_eq!(question_rows(cx), ["b"]);
    assert_eq!(
        label_of(cx, "session-outcome-a").as_deref(),
        Some("Delete: This session's sandbox is being deleted, so its actions are unavailable")
    );
    assert!(lifecycle(fake.commands()).0.is_empty());
    test_support::click(cx, "prompt-confirm");
    assert_eq!(
        owned(&lifecycle(fake.commands()).0),
        [delete("/api/sessions/b?refuse_if_tabs_open=true")]
    );
}

/// Why this matters: a Stop that could act on none of the marks shown would be a control that does nothing; the old bar
/// drew Stop only while some mark was not a retired session, and kept Delete, which a retired session supports.
/// Specified: with retired r alone marked, the bar draws "1 marked" and Delete but no Stop; with ordinary b marked
/// too, it draws Stop again.
#[gpui::test]
fn with_only_retired_sessions_marked_the_bar_draws_delete_and_no_stop(cx: &mut TestAppContext) {
    let (mut fake, _list, cx) = open_list(cx, rows(vec![session("o"), retired("r"), session("b")]));
    requests(&mut fake);
    mark(cx, &["session-row-r"]);
    assert_eq!(count(cx).as_deref(), Some("1 marked"), "the premise");
    assert!(drawn(cx, DELETE_ID));
    assert!(!drawn(cx, STOP_ID));

    mark(cx, &["session-row-b"]);
    assert!(drawn(cx, STOP_ID));
}

/// Why this matters: R-0Q647 and R-DK175: a dismissed bulk question returns focus where it was before it opened, on
/// every platform. Under the macOS click rule a click on the bar's Delete focuses nothing, so the pressed button never
/// held focus and Cancel must not move focus to it, which would leave the next keystroke on a control the user never
/// touched. Specified: under the macOS click rule, with retired r (running) alone marked by a press that left focus on
/// its row, Delete asks about r, and Cancel sends nothing, keeps r marked and returns focus to r's row. The bar draws
/// no ⋯ here (only a retired session is marked), the case where the old return to the ⋯ had to fall back to the
/// pressed button, so the test also shows that nothing now depends on the ⋯ being drawn.
#[gpui::test]
fn under_the_macos_click_rule_cancel_returns_focus_where_it_was_before_the_press(
    cx: &mut TestAppContext,
) {
    let (mut fake, list, cx) = open_list(cx, rows(vec![session("o"), retired("r")]));
    requests(&mut fake);
    mark(cx, &["session-row-r"]);
    assert!(!drawn(cx, MENU_TOGGLE_ID), "the premise: no ⋯");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-row-r"),
        "the premise"
    );
    cx.update(|_, cx| focus::set_click_focuses_controls(false, cx));

    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert!(
        drawn(cx, "bulk-target-r"),
        "the premise: the question asks about r"
    );
    test_support::click(cx, "prompt-cancel");
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"));
    assert_eq!(lifecycle(fake.commands()).0.len(), 0);
    assert!(stored(&list, "r", cx));
    assert_eq!(focused_id(cx).as_deref(), Some("session-row-r"));
}

// ---- Environment sessions ------------------------------------------------------------------------------------------
//
// Sessions on host 2, which the registry lists as a session-owned sandbox or container (`environment_tests.rs`'s
// fixtures), against an ordinary session on the local host 1 that stays open. The old cases are
// `tensorlake-sandbox-sessions.spec.ts` ":929" and ":986" and the old `list/lifecycle.rs` and `list/marking.rs` tests
// of the same rules, at reference commit `24bc0580`.

/// What the helm answers when it could not ask the environment's own Farhelm (`sandbox.rs`'s `EnvironmentUnasked`).
const UNASKED: &str = "this environment's own Farhelm could not be asked to delete the session; nothing was \
                       decided, and an unanswered request may still have been acted on, which the next listing shows";

/// Each connected row gives both outcomes, including the exception for recipe snapshots, without
/// asking again inside the bulk question.
const SANDBOX_SESSION_LINE: &str = "Deleting removes this session and its checkout. The checkout is deleted permanently (not moved to \
     Trash) unless another session uses it. Running processes will stop and terminal tabs \
     will close. If this is the last session in the sandbox, the entire sandbox, its files, \
     and its snapshots will be permanently deleted, except any snapshot that a recipe on this helm uses as \
     its base.";

/// The sandbox provider's words, which the rows' consequences are compared with (the words themselves are
/// `environment_delete_tests.rs`'s).
fn sandbox() -> ProviderUi {
    ProviderUi(ProviderKind::Tensorlake)
}

/// The real main view over `rows` (each with its tab count), with ordinary o on the local host open first, Skip session
/// confirmations as `skip` says, and the registry listing host 2 as `host`.
fn open_environment<'a>(
    cx: &'a mut TestAppContext,
    rows: &[(Fixture, usize)],
    skip: bool,
    host: &HostView,
) -> (FakeHelm, &'a mut VisualTestContext) {
    let mut all = vec![(session("o").host(1), 0)];
    all.extend(rows.iter().cloned());
    let mut snapshot = snapshot(&all, skip);
    snapshot.push(registry(host));
    let (mut fake, _list, cx) = open_list(cx, snapshot);
    requests(&mut fake);
    (fake, cx)
}

/// Mark each of `rows` (row selectors) with R-XMZWD's toggle gesture on this platform: Cmd-click on macOS, Ctrl-click
/// elsewhere, as GPUI's secondary key names it.
fn toggle(cx: &mut VisualTestContext, rows: &[&'static str]) {
    let modifiers = cx.update(|_, cx| Modifiers::secondary_key(cx));
    for row in rows {
        click_with(cx, row, modifiers);
    }
}

/// The Deletes sent since the last look, in the order sent, left unanswered; every other command is answered with
/// success at once.
fn sent_deletes(fake: &mut FakeHelm) -> Vec<FakeCommand> {
    let (deletes, others) = lifecycle(fake.commands());
    answer(fake, &others);
    deletes
}

/// The paths of `commands`, sorted: what went out together on different hosts, whose order between them is the
/// list's display order and no rule's.
fn sorted_paths(commands: &[FakeCommand]) -> Vec<&str> {
    let mut paths: Vec<&str> = commands
        .iter()
        .map(|command| command.path.as_str())
        .collect();
    paths.sort_unstable();
    paths
}

/// The work in flight, or held, on session `key`'s own key.
fn in_flight(cx: &mut VisualTestContext, key: &str) -> Option<Work> {
    cx.update(|_, cx| {
        session::current_operations(cx)
            .and_then(|operations| operations.read(cx).in_flight(&OpKey::session(key)))
    })
}

/// The old e2e ":929", "bulk Delete of a connected sandbox's sessions sends one environment Delete each": only the
/// sandbox's own Farhelm knows which session is its last, so each marked session must be its own session-lane request,
/// one at a time; one whole-sandbox Delete would destroy sessions nobody marked. R-KZ5JW never skips an environment
/// Delete, bulk included, since one outcome destroys the sandbox, and a "stays" count is true only until a later Delete
/// on the same sandbox. Specified, Skip on, a and b ended with no tabs on a connected sandbox: Delete asks, though an
/// ordinary batch would not. The question is "Delete 2 sessions?" answered "Delete sessions". Each row says
/// what happens to the checkout. The fixed warning and button help say what goes with the last session.
/// Focus starts on Cancel.
/// Nothing is sent before the answer. The answer sends a's
/// `?delete_environment_session=true` alone; its count of 1 shows "The sandbox stays: 1 other session is in it" and
/// sends b's; b's sealing reply, with no count, retires the band; both marks are gone.
#[gpui::test]
fn a_connected_environments_marked_sessions_each_get_their_own_delete(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open_environment(cx, &[(ended("a"), 0), (ended("b"), 0)], true, &host);
    toggle(cx, &["session-row-a", "session-row-b"]);
    assert_eq!(count(cx).as_deref(), Some("2 marked"), "the premise");

    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert!(
        drawn(cx, "prompt"),
        "asked, though skipped and nothing alive"
    );
    assert!(texts(cx).iter().any(|text| text == "Delete 2 sessions?"));
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert_warnings(cx, &[LAST_SANDBOX]);
    assert_eq!(
        label_of(cx, "prompt-confirm").as_deref(),
        Some("Delete sessions")
    );
    assert_eq!(
        hover_help(cx, "prompt-confirm").as_deref(),
        Some(
            "Delete the listed sessions. Any sandbox or container whose last session is deleted will be removed too."
        )
    );
    assert_eq!(question_rows(cx), ["a", "b"]);
    for key in ["a", "b"] {
        assert_eq!(
            label_of(cx, &format!("bulk-target-consequence-{key}")).as_deref(),
            Some(SANDBOX_SESSION_LINE),
            "{key}"
        );
    }
    assert_eq!(
        sent_deletes(&mut fake).len(),
        0,
        "nothing before the answer"
    );

    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    let first = sent_deletes(&mut fake);
    assert_eq!(
        owned(&first),
        [delete("/api/sessions/a?delete_environment_session=true")]
    );
    assert_eq!(
        in_flight(cx, "b"),
        Some(Work::EnvironmentDelete),
        "b waits its turn"
    );
    fake.reply(first[0].id, 200, Some(json!({"environment_remaining": 1})));
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, KEPT_ID).as_deref(),
        Some("The sandbox stays: 1 other session is in it")
    );
    let second = sent_deletes(&mut fake);
    assert_eq!(
        owned(&second),
        [delete("/api/sessions/b?delete_environment_session=true")]
    );
    fake.reply(second[0].id, 200, Some(json!({})));
    test_support::settle(cx);
    assert!(!drawn(cx, BAND_ID), "the sealing reply retired the count");
    assert_eq!(count(cx), None, "the batch cleared its targets");
}

/// The old `sandbox_delete_question_coalesces_resources_without_shrinking_stop_consent` and `DialogCopy` tests: the helm
/// cannot ask a suspended sandbox's Farhelm, so its marked sessions can only go with the whole sandbox, and the first
/// whole Delete destroys the rest; a second request would only fail. The destructive scope must be in the question's
/// title and answer, not only in a row. With a running and b interrupted on one suspended sandbox, the question and
/// its answer must name two sessions but just one sandbox. Both have a row, so that the answer covers
/// no session the question left out: a's states the sandbox's whole-environment warning, and b's its own name and
/// status, deletion and loss of Resume. Focus starts on Cancel because even unmarked sessions would be destroyed.
/// Confirming sends a's `?delete_sandbox=true` and holds nothing for b. Once it is answered, nothing more is sent, b's
/// row has no line, and both marks are gone.
#[gpui::test]
fn an_unconnected_environments_marked_sessions_share_one_whole_delete(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, suspended_at(0));
    let (mut fake, cx) = open_environment(
        cx,
        &[
            (session("a"), 0),
            (session("b").status(json!({"state":"interrupted"})), 0),
        ],
        false,
        &host,
    );
    toggle(cx, &["session-row-a", "session-row-b"]);
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert!(
        texts(cx)
            .iter()
            .any(|text| text == "Delete 2 sessions and 1 whole sandbox?")
    );
    assert_eq!(
        label_of(cx, "prompt-confirm").as_deref(),
        Some("Delete sessions and sandbox")
    );
    assert_eq!(
        hover_help(cx, "prompt-confirm").as_deref(),
        Some("Delete the listed sessions and everything in the sandbox marked for full deletion.")
    );
    assert_eq!(
        question_rows(cx),
        ["a", "b"],
        "a row for each session that goes"
    );
    assert_eq!(
        label_of(cx, "bulk-target-consequence-a").as_deref(),
        Some(sandbox().whole_delete_warning())
    );
    assert_eq!(
        label_of(cx, "bulk-target-consequence-b").as_deref(),
        Some(
            "This session will be permanently deleted along with the entire sandbox and everything in it. You can't resume this interrupted session in Farhelm once it's deleted."
        )
    );
    assert_eq!(status_words(cx, "a"), ["Running"]);
    assert_eq!(status_words(cx, "b"), ["Interrupted"]);
    assert_eq!(
        label_of(cx, "bulk-target-title-b").as_deref(),
        Some("b"),
        "b's row names it"
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));

    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    let sent = sent_deletes(&mut fake);
    assert_eq!(
        owned(&sent),
        [delete("/api/sessions/a?delete_sandbox=true")]
    );
    assert_eq!(in_flight(cx, "b"), None, "b sends nothing of its own");
    fake.reply(sent[0].id, 200, Some(json!({})));
    test_support::settle(cx);
    assert_eq!(sent_deletes(&mut fake).len(), 0);
    assert_eq!(label_of(cx, "session-outcome-b"), None);
    assert_eq!(count(cx), None, "the batch cleared both marks");
}

/// Mark a and b, both running on a suspended sandbox, ask to delete them and confirm, with `before_confirm` run while
/// the question is open. Returns the requests that go out.
fn answer_shared_delete(
    cx: &mut TestAppContext,
    before_confirm: impl FnOnce(&mut FakeHelm, &mut VisualTestContext),
) -> (FakeHelm, Vec<FakeCommand>, &mut VisualTestContext) {
    let host = environment_host(Provider::Sandbox, suspended_at(0));
    let (mut fake, cx) =
        open_environment(cx, &[(session("a"), 0), (session("b"), 0)], false, &host);
    toggle(cx, &["session-row-a", "session-row-b"]);
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    before_confirm(&mut fake, cx);
    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    let sent = sent_deletes(&mut fake);
    (fake, sent, cx)
}

/// [`answer_shared_delete`] where one request goes out, which it returns: a's Delete of the whole sandbox.
fn confirm_shared_delete(
    cx: &mut TestAppContext,
    before_confirm: impl FnOnce(&mut FakeHelm, &mut VisualTestContext),
) -> (FakeHelm, FakeCommand, &mut VisualTestContext) {
    let (fake, mut sent, cx) = answer_shared_delete(cx, before_confirm);
    assert_eq!(
        owned(&sent),
        [delete("/api/sessions/a?delete_sandbox=true")],
        "the premise: one Delete for both"
    );
    (fake, sent.remove(0), cx)
}

/// Why this matters: one Delete stands for every marked session of the sandbox, and all their marks clear when it
/// settles. If only the session that sent it said it was refused, the others would look as if nobody had asked
/// (R-87FAP).
///
/// Specified, with a sending the Delete for a and b: a refusal puts the helm's words on both rows, and both marks are
/// gone.
#[gpui::test]
fn a_refused_shared_delete_says_so_on_every_session(cx: &mut TestAppContext) {
    let (mut fake, sent, cx) = confirm_shared_delete(cx, |_, _| {});
    let refusal = "another operation is running in this sandbox";
    fake.reply(sent.id, 409, Some(json!(refusal)));
    test_support::settle(cx);
    for key in ["a", "b"] {
        assert_eq!(
            label_of(cx, &format!("session-outcome-{key}")).as_deref(),
            Some(refusal),
            "{key}"
        );
    }
    assert_eq!(count(cx), None, "the batch cleared both marks");
}

/// Why this matters: a session that shares the Delete can have other work in flight, which doesn't hold the Delete back
/// since a sends it. Its Delete failed all the same once that work ends (R-87FAP, R-97RYH).
///
/// Specified: as above, with b's Rename in flight. b shows the refusal while the Rename runs, and still does once it
/// has ended.
#[gpui::test]
fn a_refused_shared_delete_outlives_other_work_on_a_session(cx: &mut TestAppContext) {
    let (mut fake, sent, cx) = confirm_shared_delete(cx, |_, cx| {
        cx.update(|_, cx| super::bulk::hold("b", Work::Rename, cx).unwrap())
    });
    assert_eq!(in_flight(cx, "b"), Some(Work::Rename), "the premise");
    let refusal = "another operation is running in this sandbox";
    fake.reply(sent.id, 409, Some(json!(refusal)));
    test_support::settle(cx);
    let line = |cx: &mut VisualTestContext| label_of(cx, "session-outcome-b");
    assert_eq!(line(cx).as_deref(), Some(refusal));

    cx.update(|_, cx| super::bulk::release("b", cx));
    test_support::settle(cx);
    assert_eq!(in_flight(cx, "b"), None, "the Rename has ended");
    assert_eq!(line(cx).as_deref(), Some(refusal));
}

/// Hide b from the list, as a filter would, while the shared Delete's question is open.
fn hide_b(fake: &mut FakeHelm, cx: &mut VisualTestContext) {
    fake.push(change(filtered(&["o", "a"], 3, 2), &[], &["b"]));
    test_support::settle(cx);
    assert!(!drawn(cx, "session-row-b"), "the premise: b is hidden");
}

/// A retired containerized session keeps its original host label even when filtered out.
/// The registry alone can't tell it apart from the other session that uses a live environment.
#[gpui::test]
fn a_hidden_retired_session_keeps_its_original_host_label(cx: &mut TestAppContext) {
    let mut host = environment_host(Provider::Container, connected());
    let (mut fake, cx) = open_environment(
        cx,
        &[
            (session("a"), 0),
            (retired("b").host_name("original-host"), 0),
        ],
        false,
        &host,
    );
    toggle(cx, &["session-row-a", "session-row-b"]);
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, "bulk-target-host-b").as_deref(),
        Some("original-host")
    );
    hide_b(&mut fake, cx);
    host.name = "renamed-container".into();
    host.alias = Some(host.name.clone());
    push_host(&mut fake, &host, cx);
    assert_eq!(
        label_of(cx, "bulk-target-host-a").as_deref(),
        Some("dev container on Build machine (renamed-container)")
    );
    assert_eq!(
        label_of(cx, "bulk-target-host-b").as_deref(),
        Some("original-host")
    );
    assert!(sent_deletes(&mut fake).is_empty());
}

/// One Delete still covers both sessions after a filter hides b. A registry-only rename
/// must leave the two rows naming the same sandbox before the user confirms.
#[gpui::test]
fn a_shared_delete_follows_the_alias_for_a_hidden_session(cx: &mut TestAppContext) {
    let (_fake, _sent, cx) = confirm_shared_delete(cx, |fake, cx| {
        hide_b(fake, cx);
        let before = label_of(cx, "bulk-target-host-b").expect("the question retains b");
        assert!(before.starts_with("dev sandbox ("), "{before}");
        let mut host = environment_host(Provider::Sandbox, suspended_at(0));
        host.name = "renamed-sandbox".into();
        host.alias = Some(host.name.clone());
        push_host(fake, &host, cx);
        for key in ["a", "b"] {
            assert_eq!(
                label_of(cx, &format!("bulk-target-host-{key}")).as_deref(),
                Some("dev sandbox (renamed-sandbox)"),
                "{key}"
            );
        }
        assert!(sent_deletes(fake).is_empty());
    });
    assert!(skip_notices(cx).is_empty());
}

/// Why this matters: the whole sandbox goes with one Delete, b included, so a notice that b was skipped would be false.
/// If that Delete is refused, b's row must say so like a's, once it is back (R-G7ACS, R-87FAP).
///
/// Specified: with a and b sharing the sandbox, b is hidden while the question is open. Confirming sends the one Delete
/// and posts no notice. It is refused: a says so and loses its mark, and b, shown again, says so and is still marked.
#[gpui::test]
fn a_shared_delete_covers_a_hidden_session_and_tells_it_of_a_refusal(cx: &mut TestAppContext) {
    let (mut fake, sent, cx) = confirm_shared_delete(cx, hide_b);
    assert_eq!(skip_notices(cx), [""; 0]);
    let refusal = "another operation is running in this sandbox";
    fake.reply(sent.id, 409, Some(json!(refusal)));
    test_support::settle(cx);
    assert_eq!(
        count(cx),
        None,
        "a's mark is gone and b's doesn't count while hidden"
    );
    push(&mut fake, &["o", "a", "b"], &[(session("b"), 0)], cx);
    for key in ["a", "b"] {
        assert_eq!(
            label_of(cx, &format!("session-outcome-{key}")).as_deref(),
            Some(refusal),
            "{key}"
        );
    }
    assert_eq!(
        count(cx).as_deref(),
        Some("1 marked"),
        "b's mark was not the batch's"
    );
}

/// Why this matters: the session that would have sent the shared Delete can be busy, and then the sandbox stays. b was
/// to go with it and has no row to say that it didn't (R-G7ACS).
///
/// Specified: as above, with a's Rename in flight at the answer. Nothing is sent, a says it was not started, and a
/// notice says that one session was skipped.
#[gpui::test]
fn a_hidden_session_counts_when_the_shared_delete_cannot_go(cx: &mut TestAppContext) {
    let (_fake, sent, cx) = answer_shared_delete(cx, |fake, cx| {
        hide_b(fake, cx);
        cx.update(|_, cx| super::bulk::hold("a", Work::Rename, cx).unwrap());
    });
    assert!(sent.is_empty(), "{:?}", paths(&sent));
    let line = label_of(cx, "session-outcome-a").expect("a says why");
    assert!(line.contains("not started"), "{line}");
    assert_eq!(
        skip_notices(cx),
        ["Delete skipped 1 session because the list no longer shows it."]
    );
}

/// Why this matters: the helm's 504 says that the Delete carries on, so a failure on any of the rows would invite the
/// user to delete again (R-P529B). What follows comes from the host's state, the same for all of them.
///
/// Specified, with a sending the Delete for a and b: a 504 leaves no line on either row and clears both marks.
#[gpui::test]
fn a_shared_delete_that_carries_on_leaves_no_line(cx: &mut TestAppContext) {
    let (mut fake, sent, cx) = confirm_shared_delete(cx, |_, _| {});
    fake.reply(sent.id, 504, Some(json!("still deleting after 20 seconds")));
    test_support::settle(cx);
    for key in ["a", "b"] {
        assert_eq!(
            label_of(cx, &format!("session-outcome-{key}")),
            None,
            "{key}"
        );
        assert_eq!(in_flight(cx, key), None, "{key}'s key is free");
    }
    assert_eq!(count(cx), None);
}

/// Why this matters: only the session that sends the Delete has its last line cleared by sending it. An earlier refusal
/// left on the other would say that this Delete failed too, also after a timeout, when it carries on (R-P529B).
///
/// Specified: with the shared Delete refused once and both rows saying so, the user marks both again and confirms.
/// Neither row says anything while the second Delete runs, nor after its 504.
#[gpui::test]
fn a_retried_shared_delete_clears_the_last_refusal_from_every_session(cx: &mut TestAppContext) {
    let (mut fake, sent, cx) = confirm_shared_delete(cx, |_, _| {});
    fake.reply(sent.id, 409, Some(json!("another operation is running")));
    test_support::settle(cx);
    let lines = |cx: &mut VisualTestContext| {
        ["a", "b"].map(|key| label_of(cx, &format!("session-outcome-{key}")).is_some())
    };
    assert_eq!(lines(cx), [true, true], "the premise: both say it failed");

    toggle(cx, &["session-row-a", "session-row-b"]);
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    let sent = sent_deletes(&mut fake);
    assert_eq!(
        owned(&sent),
        [delete("/api/sessions/a?delete_sandbox=true")]
    );
    assert_eq!(lines(cx), [false, false], "while it runs");
    fake.reply(
        sent[0].id,
        504,
        Some(json!("still deleting after 20 seconds")),
    );
    test_support::settle(cx);
    assert_eq!(lines(cx), [false, false], "and while it carries on");
}

/// Why this matters: a busy session listed first can't send the shared Delete, but the next one does, and that Delete
/// takes the busy one with it. "Not started, try again" on its row would then be false (R-P529B).
///
/// Specified, with a's Rename in flight at the answer: b sends the Delete, and after its 504 neither row has a line.
#[gpui::test]
fn a_busy_first_session_of_a_shared_delete_is_not_called_unstarted(cx: &mut TestAppContext) {
    let (mut fake, sent, cx) = answer_shared_delete(cx, |_, cx| {
        cx.update(|_, cx| super::bulk::hold("a", Work::Rename, cx).unwrap())
    });
    assert_eq!(in_flight(cx, "a"), Some(Work::Rename), "the premise");
    assert_eq!(
        owned(&sent),
        [delete("/api/sessions/b?delete_sandbox=true")]
    );
    fake.reply(
        sent[0].id,
        504,
        Some(json!("still deleting after 20 seconds")),
    );
    test_support::settle(cx);
    for key in ["a", "b"] {
        assert_eq!(
            label_of(cx, &format!("session-outcome-{key}")),
            None,
            "{key}"
        );
    }
}

/// R-YKQTS, R-YRP81: a bulk Delete sends each marked session the Delete its own row would, so an ordinary session
/// beside an environment session keeps its guarded ordinary Delete, and different hosts progress independently. The old
/// client counted a 404 as deleted: an earlier Delete, perhaps another window's, already sealed and destroyed the
/// environment. Specified, with ordinary c running on the local host and a and b running on a connected sandbox, all
/// marked: the question rows say c's ordinary consequence and a's session-lane one; the answer sends c's plain Delete
/// and a's session-lane Delete together; a answered 404 leaves no line on a's row and counts as this window's Delete,
/// and b's is sent next; b's count of 0 shows "The sandbox stays: no other sessions are in it".
#[gpui::test]
fn mixed_marks_keep_each_rows_delete_and_a_404_counts_as_deleted(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open_environment(
        cx,
        &[
            (session("c").host(1).unmanaged(), 0),
            (session("a"), 0),
            (session("b"), 0),
        ],
        false,
        &host,
    );
    toggle(cx, &["session-row-c", "session-row-a", "session-row-b"]);
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert!(texts(cx).iter().any(|text| text == "Delete 3 sessions?"));
    assert_eq!(
        label_of(cx, "bulk-target-consequence-c").as_deref(),
        Some("Still running — deleting kills the agent.")
    );
    assert_eq!(
        label_of(cx, "bulk-target-consequence-a").as_deref(),
        Some(SANDBOX_SESSION_LINE)
    );

    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    let first = sent_deletes(&mut fake);
    assert_eq!(
        sorted_paths(&first),
        [
            "/api/sessions/a?delete_environment_session=true",
            "/api/sessions/c?refuse_if_tabs_open=true"
        ],
        "both hosts at once"
    );
    for command in &first {
        if command.path.starts_with("/api/sessions/a") {
            fake.reply(command.id, 404, Some(json!("no such session")));
        } else {
            fake.reply(command.id, 200, None);
        }
    }
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, "session-outcome-a"),
        None,
        "a 404 is a deletion"
    );
    assert!(cx.update(|_, cx| confirmed_gone("a", cx)));
    let next = sent_deletes(&mut fake);
    assert_eq!(
        owned(&next),
        [delete("/api/sessions/b?delete_environment_session=true")]
    );
    fake.reply(next[0].id, 200, Some(json!({"environment_remaining": 0})));
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, KEPT_ID).as_deref(),
        Some("The sandbox stays: no other sessions are in it")
    );
}

/// The old bulk Delete never escalated: "unasked" offers the warned whole-environment Delete only where the user asked
/// one session's Delete, and a batch must not open a question per row behind the user's back, nor widen its consent to
/// a whole environment on its own. Specified, a and b on a connected sandbox: a's session-lane Delete answered 409 with
/// the helm's unasked marker opens nothing and leaves the helm's words on a's row, and b's session-lane Delete is still
/// sent.
#[gpui::test]
fn an_unasked_answer_in_a_batch_stays_on_its_row_and_opens_nothing(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) =
        open_environment(cx, &[(session("a"), 0), (session("b"), 0)], false, &host);
    toggle(cx, &["session-row-a", "session-row-b"]);
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    let first = sent_deletes(&mut fake);
    assert_eq!(
        owned(&first),
        [delete("/api/sessions/a?delete_environment_session=true")]
    );
    fake.reply_marked(
        first[0].id,
        409,
        vec![HelmMarker::EnvironmentUnasked],
        Some(json!(UNASKED)),
    );
    test_support::settle(cx);
    assert!(!any_layer(cx), "nothing opens");
    assert_eq!(label_of(cx, "session-outcome-a").as_deref(), Some(UNASKED));
    assert_eq!(
        owned(&sent_deletes(&mut fake)),
        [delete("/api/sessions/b?delete_environment_session=true")]
    );
}

/// A second Delete in the same environment would queue behind the first. Identify a as the
/// session still being deleted and b and c as never sent. The local Delete proceeds independently,
/// and all keys and marks are free once both hosts answer.
#[gpui::test]
fn a_504_identifies_the_slow_delete_and_stops_its_environments_queue(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    // Keep a open so the test can check the header as well as the row after the batch settles.
    let (mut fake, cx) = super::environment_tests::open(
        cx,
        &[
            (session("a"), 0),
            (session("b"), 0),
            (session("c"), 0),
            (session("e").host(1).unmanaged(), 0),
        ],
        false,
        &host,
    );
    requests(&mut fake);
    toggle(
        cx,
        &[
            "session-row-a",
            "session-row-b",
            "session-row-c",
            "session-row-e",
        ],
    );
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    let first = sent_deletes(&mut fake);
    assert_eq!(
        sorted_paths(&first),
        [
            "/api/sessions/a?delete_environment_session=true",
            "/api/sessions/e?refuse_if_tabs_open=true"
        ],
        "both hosts at once"
    );
    for command in &first {
        if command.path.starts_with("/api/sessions/a") {
            fake.reply(command.id, 504, Some(json!(SLOW_DELETE)));
        } else {
            fake.reply(command.id, 200, None);
        }
    }
    test_support::settle(cx);
    assert_slow_delete(cx);
    assert_eq!(
        sent_deletes(&mut fake).len(),
        0,
        "nothing more goes into the sandbox"
    );
    let line = format!("Delete: {AFTER_CARRIES_ON}");
    for key in ["a", "b", "c"] {
        assert_eq!(in_flight(cx, key), None, "{key}'s key is free");
    }
    for key in ["b", "c"] {
        assert_eq!(
            label_of(cx, &format!("session-outcome-{key}")),
            Some(line.clone()),
            "{key}"
        );
    }
    assert_eq!(
        line,
        "Delete: Not started — an earlier delete is still running here. Wait for it to finish, then try again."
    );
    assert_eq!(count(cx), None, "the batch finished and cleared its marks");
}

/// A hold is only a place in the queue. When b times out, a gets no second Delete and must
/// keep its first notice alongside the skip. If a push already retired it during the hold,
/// even a return to Connected before b replies must not bring the notice back.
#[gpui::test]
fn a_queued_delete_that_never_starts_keeps_only_a_still_current_notice(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    for retired in [false, true] {
        let (mut fake, cx) =
            open_environment(cx, &[(session("b"), 0), (session("a"), 0)], false, &host);
        slow_delete(&mut fake, cx);
        toggle(cx, &["session-row-b", "session-row-a"]);
        test_support::click(cx, DELETE_ID);
        test_support::settle(cx);
        test_support::click(cx, "prompt-confirm");
        test_support::settle(cx);
        let sent = sent_deletes(&mut fake);
        assert_eq!(
            owned(&sent),
            [delete("/api/sessions/b?delete_environment_session=true")]
        );
        assert_eq!(in_flight(cx, "a"), Some(Work::EnvironmentDelete));
        if retired {
            push_host(
                &mut fake,
                &environment_host(Provider::Sandbox, deleting(None)),
                cx,
            );
            push_host(&mut fake, &host, cx);
            assert_eq!(in_flight(cx, "a"), Some(Work::EnvironmentDelete));
        }
        fake.reply(sent[0].id, 504, Some(json!("Still deleting b.")));
        test_support::settle(cx);
        assert!(sent_deletes(&mut fake).is_empty());
        assert_eq!(in_flight(cx, "a"), None);
        let skip = format!("Delete: {AFTER_CARRIES_ON}");
        if retired {
            assert_eq!(label_of(cx, "session-outcome-a"), Some(skip));
        } else {
            assert_eq!(
                label_of(cx, "session-outcome-a"),
                Some(format!("{SLOW_DELETE} · {skip}"))
            );
            push_host(
                &mut fake,
                &environment_host(Provider::Sandbox, deleting(None)),
                cx,
            );
            assert_eq!(
                cx.update(|_, cx| super::outcome::current_line("a", cx)),
                None
            );
        }
    }
}

/// Bulk Stop excludes the billed sandbox. Explain why alongside the earlier Delete so the user
/// still sees that a could disappear, even if they cancel the question about b.
#[gpui::test]
fn bulk_stop_keeps_a_slow_delete_on_an_excluded_session(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open_environment(
        cx,
        &[(session("a"), 0), (session("b").host(1), 1)],
        false,
        &host,
    );
    slow_delete(&mut fake, cx);
    toggle(cx, &["session-row-a", "session-row-b"]);
    test_support::click(cx, STOP_ID);
    test_support::settle(cx);
    assert_eq!(question_rows(cx), ["b"]);
    test_support::click(cx, "prompt-cancel");
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, "session-outcome-a"),
        Some(format!(
            "{SLOW_DELETE} · Bulk Stop skips sessions that require Stop and suspend."
        ))
    );
    assert!(lifecycle(fake.commands()).0.is_empty());
}

/// Sandboxes from the same recipe have the same sidebar label. Delete must also identify
/// the exact sandbox whose files may be lost.
#[gpui::test]
fn bulk_delete_names_the_recipe_and_the_exact_sandbox(cx: &mut TestAppContext) {
    let mut host = environment_host(Provider::Sandbox, connected());
    host.name = "farhelm-sess-test-a12f".into();
    host.environment.as_mut().unwrap().name = host.name.clone();
    let (mut fake, cx) =
        open_environment(cx, &[(ended("a").host_name(&host.name), 0)], false, &host);
    toggle(cx, &["session-row-a"]);
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, "bulk-target-host-a").as_deref(),
        Some("dev sandbox (farhelm-sess-test-a12f)")
    );
    assert!(sent_deletes(&mut fake).is_empty());
}

/// Renaming the machine that runs a container changes only the friendly part. With no
/// session push, the open Stop question must still reword in place and keep the alias.
#[gpui::test]
fn bulk_stop_follows_the_containers_machine_name(cx: &mut TestAppContext) {
    let mut host = environment_host(Provider::Container, connected());
    host.name = "my-container".into();
    host.alias = Some(host.name.clone());
    let (mut fake, cx) =
        open_environment(cx, &[(idle("a").host_name(&host.name), 1)], false, &host);
    toggle(cx, &["session-row-a"]);
    test_support::click(cx, STOP_ID);
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, "bulk-target-host-a").as_deref(),
        Some("dev container on Build machine (my-container)")
    );
    host.environment.as_mut().unwrap().place_name = Some("New machine".into());
    push_host(&mut fake, &host, cx);
    assert_eq!(
        label_of(cx, "bulk-target-host-a").as_deref(),
        Some("dev container on New machine (my-container)")
    );
    assert!(lifecycle(fake.commands()).0.is_empty());
}

/// A container still supports plain Stop. Its question must name both the tab that closes and what stays running.
#[gpui::test]
fn a_bulk_stop_of_an_environment_session_says_what_keeps_running(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Container, connected());
    let (mut fake, cx) = open_environment(cx, &[(idle("a"), 1)], false, &host);
    toggle(cx, &["session-row-a"]);
    test_support::click(cx, STOP_ID);
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, "bulk-target-consequence-a").as_deref(),
        Some(
            "Stopping ends the agent and its processes and closes 1 terminal tab. The container keeps running until you suspend or delete it. \
             Suspending freezes its processes; its memory stays in use on its host."
        )
    );
    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    assert_eq!(owned(&lifecycle(fake.commands()).0), [stop("a")]);
}

/// One eligible session must remain stoppable even when the other marks need a different action or have no
/// known host. Neither excluded row belongs in the question or in the set of marks cleared on completion.
#[gpui::test]
fn bulk_stop_explains_exclusions_and_keeps_their_marks(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let mut state = snapshot(
        &[
            (session("a"), 1),
            (session("b").host(3), 1),
            (session("c").host(1), 1),
        ],
        false,
    );
    state.push(registry(&host));
    let (mut fake, list, cx) = open_list(cx, state);
    requests(&mut fake);
    toggle(cx, &["session-row-a"]);
    assert!(!drawn(cx, STOP_ID), "only a billed sandbox is marked");
    assert!(drawn(cx, "session-marked-stop-and-suspend"));
    toggle(cx, &["session-row-b"]);
    assert_eq!(
        hover_help(cx, STOP_ID).as_deref(),
        Some(crate::environment_ui::MIXED_STOP_EXCLUSIONS)
    );
    test_support::click(cx, STOP_ID);
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"));
    assert!(fake.commands().is_empty());
    toggle(cx, &["session-row-c"]);
    assert_eq!(count(cx).as_deref(), Some("3 marked"));
    test_support::click(cx, STOP_ID);
    test_support::settle(cx);
    assert_eq!(question_rows(cx), ["c"]);
    assert_eq!(
        label_of(cx, "session-outcome-a"),
        Some(format!("Stop: {}", sandbox().bulk_stop_skipped()))
    );
    assert!(
        label_of(cx, "session-outcome-b")
            .unwrap()
            .starts_with("Stop: skipped — Farhelm can't tell")
    );
    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    let sent = fake.commands();
    assert_eq!(owned(&sent), [stop("c")]);
    done(&mut fake, &sent[0]);
    test_support::settle(cx);
    assert!(stored(&list, "a", cx) && stored(&list, "b", cx));
    assert!(!stored(&list, "c", cx));
}

/// Only b belongs in the question. Repeatedly cancelling it must leave a's original Stop and suspend
/// outcome and one explanation of the skip, both until a's host reports suspension.
fn skip_with_outcome(
    cx: &mut TestAppContext,
    marker: HelmMarker,
    message: &str,
    tone: crate::operations::Tone,
) {
    let mut host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open_environment(
        cx,
        &[(session("a"), 0), (session("b").host(1), 1)],
        false,
        &host,
    );
    let id = super::environment_tests::send_stop_and_suspend(&mut fake, cx);
    fake.reply_marked(id, 504, vec![marker], Some(json!(message)));
    test_support::settle(cx);
    assert_eq!(label_of(cx, "session-outcome-a").as_deref(), Some(message));
    let original = cx
        .update(|_, cx| super::outcome::current_line("a", cx))
        .unwrap();
    assert_eq!(original.tone, tone);
    toggle(cx, &["session-row-a", "session-row-b"]);
    for _ in 0..2 {
        assert_eq!(count(cx).as_deref(), Some("2 marked"));
        test_support::click(cx, STOP_ID);
        test_support::settle(cx);
        assert_eq!(question_rows(cx), ["b"]);
        test_support::click(cx, "prompt-cancel");
        test_support::settle(cx);
        assert!(fake.commands().is_empty());
        let line = cx
            .update(|_, cx| super::outcome::current_line("a", cx))
            .unwrap();
        assert_eq!(line.work, original.work);
        assert_eq!(line.message, original.message);
        assert_eq!(line.tone, tone);
        assert_eq!(
            label_of(cx, "session-outcome-a"),
            Some(format!(
                "{message} · Bulk Stop skips sessions that require Stop and suspend."
            ))
        );
        assert_eq!(
            drawn(cx, "session-recover-suspend-a"),
            matches!(tone, crate::operations::Tone::RecoverSuspend { .. })
        );
    }
    host.state = suspended_at(0);
    push_host(&mut fake, &host, cx);
    assert!(
        cx.update(|_, cx| super::outcome::current_line("a", cx))
            .is_none()
    );
    assert!(!drawn(cx, "session-outcome-a"));
    assert!(!drawn(cx, "session-recover-suspend-a"));
}

/// The helm may still be stopping the session. A bulk skip must leave the uncertainty visible
/// without offering a second Stop or a premature Suspend.
#[gpui::test]
fn bulk_stop_keeps_an_excluded_sessions_deadline_notice(cx: &mut TestAppContext) {
    skip_with_outcome(
        cx,
        HelmMarker::StopAndSuspendReplyBound,
        super::environment_tests::STOP_AND_SUSPEND_NOTICE,
        crate::operations::Tone::Notice { host: 2 },
    );
}

/// A timed-out Suspend after a clean Stop leaves a billed host. Skipping that session in a batch
/// must leave the user the original explanation and the button to suspend it.
#[gpui::test]
fn bulk_stop_keeps_an_excluded_sessions_suspend_recovery(cx: &mut TestAppContext) {
    skip_with_outcome(
        cx,
        HelmMarker::StopAndSuspendSuspendFailed,
        "The sandbox may still bill.",
        crate::operations::Tone::RecoverSuspend { host: 2 },
    );
}

/// A host push can beat its redraw. Even a press on the old, enabled button must leave a now-billed
/// session alone when the user has opted out of confirmations.
#[gpui::test]
fn bulk_stop_rechecks_the_host_before_asking_or_sending(cx: &mut TestAppContext) {
    let (mut fake, _, cx) = open_list(cx, snapshot(&[(session("a"), 1)], true));
    requests(&mut fake);
    toggle(cx, &["session-row-a"]);
    show_next_frame(cx);
    assert_eq!(
        hover_help(cx, STOP_ID).as_deref(),
        Some(
            format!(
                "{}\n\n{}",
                super::bulk::STOP_HELP,
                super::environment_tests::STOP_WARNINGS
            )
            .as_str()
        ),
        "Stop asks nothing here, so its help warns about jobs and a shared tmux server (R-XEDC6)"
    );
    let position = test_support::center(cx, STOP_ID);
    let owned_host = registry(&environment_host(Provider::Sandbox, connected()));
    let changes = decode_changes(CollectionChanges {
        collection: owned_host.collection,
        meta: owned_host.meta,
        upsert: owned_host.entries,
        remove: vec![HostView::key(3)],
    })
    .unwrap();
    cx.update(|window, cx| {
        let store = session::current_store(cx).unwrap();
        store.update(cx, |store, cx| store.apply(&changes, cx));
        test_support::click_before_redraw(position, window, cx);
    });
    test_support::settle(cx);
    assert!(fake.commands().is_empty());
    assert_eq!(count(cx).as_deref(), Some("1 marked"));
    assert!(
        label_of(cx, "session-outcome-a")
            .unwrap()
            .contains("Stop and suspend")
    );
}

/// A standalone sandbox and an ordinary session are both eligible when the question opens. Change the
/// sandbox to session-owned either just before the old answer or early enough to reword the question.
/// In both cases only the ordinary session should stop and lose its mark.
fn confirm_after_ownership_change(cx: &mut TestAppContext, before_redraw: bool) {
    let host = environment_host(Provider::Sandbox, connected());
    let mut standalone = host.clone();
    standalone.is_session_owned = false;
    let mut state = snapshot(
        &[
            (session("o").host(1), 0),
            (session("a"), 1),
            (session("b").host(1), 0),
        ],
        false,
    );
    state.push(registry(&standalone));
    let (mut fake, list, cx) = open_list(cx, state);
    requests(&mut fake);
    toggle(cx, &["session-row-a", "session-row-b"]);
    test_support::click(cx, STOP_ID);
    test_support::settle(cx);
    assert_eq!(question_rows(cx), ["a", "b"]);
    if before_redraw {
        show_next_frame(cx);
        let position = test_support::center(cx, "prompt-confirm");
        let updated = registry(&host);
        let changes = decode_changes(CollectionChanges {
            collection: updated.collection,
            meta: updated.meta,
            upsert: updated.entries,
            remove: Vec::new(),
        })
        .unwrap();
        cx.update(|window, cx| {
            let store = session::current_store(cx).unwrap();
            store.update(cx, |store, cx| store.apply(&changes, cx));
            test_support::click_before_redraw(position, window, cx);
        });
    } else {
        push_host(&mut fake, &host, cx);
        assert_eq!(question_rows(cx), ["b"]);
        push_host(&mut fake, &standalone, cx);
        assert_eq!(question_rows(cx), ["b"]);
        assert!(fake.commands().is_empty());
        show_next_frame(cx);
        test_support::click(cx, "prompt-confirm");
    }
    test_support::settle(cx);
    let sent = fake.commands();
    assert_eq!(owned(&sent), [stop("b")]);
    assert_eq!(
        label_of(cx, "session-outcome-a"),
        Some(format!("Stop: {}", sandbox().bulk_stop_skipped()))
    );
    done(&mut fake, &sent[0]);
    test_support::settle(cx);
    assert!(stored(&list, "a", cx));
    assert!(!stored(&list, "b", cx));
}

/// A registry refresh can remove a question target but must never add it back or dispatch by itself.
#[gpui::test]
fn a_host_change_narrows_the_bulk_stop_question(cx: &mut TestAppContext) {
    confirm_after_ownership_change(cx, false);
}

/// Confirmation can beat the deferred reword. The old answer can't authorize a newly ineligible Stop.
#[gpui::test]
fn bulk_stop_confirmation_rechecks_the_host_before_reword(cx: &mut TestAppContext) {
    confirm_after_ownership_change(cx, true);
}

/// A host's next queued Stop must still be safe at its turn, even with confirmations skipped. Losing
/// provider metadata releases the hold and leaves the skipped row marked for a fresh choice.
#[gpui::test]
fn queued_stop_checks_the_registry_at_dispatch(cx: &mut TestAppContext) {
    let mut host = environment_host(Provider::Sandbox, connected());
    host.is_session_owned = false;
    let (mut fake, cx) = open_environment(cx, &[(session("a"), 1), (session("b"), 1)], true, &host);
    toggle(cx, &["session-row-a", "session-row-b"]);
    test_support::click(cx, STOP_ID);
    test_support::settle(cx);
    let sent = fake.commands();
    assert_eq!(owned(&sent), [stop("a")]);
    assert_eq!(in_flight(cx, "b"), Some(Work::Stop));
    host.is_session_owned = true;
    host.environment = None;
    push_host(&mut fake, &host, cx);
    done(&mut fake, &sent[0]);
    test_support::settle(cx);
    assert!(fake.commands().is_empty());
    assert_eq!(in_flight(cx, "b"), None);
    assert_eq!(count(cx).as_deref(), Some("1 marked"));
    assert!(
        label_of(cx, "session-outcome-b")
            .unwrap()
            .starts_with("Stop: skipped — Farhelm can't tell")
    );
}

/// A right click on two marked sessions opens the same lifecycle actions as the bar.
/// Both must explain a failure even though neither can offer the retry itself.
fn assert_deletion_help(cx: &mut VisualTestContext, stop: &str, delete: Option<&str>) {
    toggle(cx, &["session-row-a", "session-row-b"]);
    assert_eq!(count(cx).as_deref(), Some("2 marked"));
    assert_eq!(hover_help(cx, STOP_ID).as_deref(), Some(stop));
    if let Some(help) = delete {
        assert_eq!(hover_help(cx, DELETE_ID).as_deref(), Some(help));
    }
    open_marked_menu(cx, "session-row-a");
    assert_eq!(hover_help(cx, MENU_STOP_ID).as_deref(), Some(stop));
    if let Some(help) = delete {
        assert_eq!(hover_help(cx, MENU_DELETE_ID).as_deref(), Some(help));
    }
}

/// Two sessions of a single container are waiting on one deletion. Name it once and
/// send the user to Hosts only if waiting won't help.
#[gpui::test]
fn both_marked_controls_explain_a_shared_containers_deletion(cx: &mut TestAppContext) {
    for (failure, help) in [
        (None, "Farhelm is deleting the marked sessions' container."),
        (
            Some("offline"),
            "Deleting the marked sessions' container failed. Open Hosts to retry.",
        ),
    ] {
        let host = environment_host(Provider::Container, deleting(failure));
        let (_fake, cx) =
            open_environment(cx, &[(session("a"), 0), (session("b"), 0)], false, &host);
        assert_deletion_help(cx, help, Some(help));
    }
}

/// A failed deletion beside one still in progress must not disappear behind a generic
/// explanation of a mixed selection. Keep the reason specific to each affected provider.
#[gpui::test]
fn both_marked_controls_distinguish_running_and_failed_deletions(cx: &mut TestAppContext) {
    let failed = Some("offline");
    for (first, second, help) in [
        (
            None,
            None,
            "Farhelm is deleting the marked sessions' sandbox and container.",
        ),
        (
            failed,
            failed,
            "Deleting the marked sessions' sandbox and container failed. Open Hosts to retry.",
        ),
        (
            failed,
            None,
            "Farhelm is deleting 1 container. Deletion failed for 1 sandbox. Open Hosts to retry.",
        ),
    ] {
        let local = crate::hosts::tests::host(1, "local", connected());
        let sandbox = environment_host(Provider::Sandbox, deleting(first));
        let mut container = environment_host(Provider::Container, deleting(second));
        container.id = 3;
        let mut state = snapshot(
            &[
                (session("o").host(1), 0),
                (session("a"), 0),
                (session("b").host(3), 0),
            ],
            false,
        );
        state.push(crate::hosts::tests::hosts(&[local, sandbox, container]));
        let (_fake, _, cx) = open_list(cx, state);
        assert_deletion_help(cx, help, Some(help));
    }
}

/// A missing host prevents Stop for an independent reason. Calling both hosts deleting
/// would give the user the wrong advice about what they can retry.
#[gpui::test]
fn a_failed_deletion_and_an_unresolved_host_explain_both_stop_exclusions(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Container, deleting(Some("offline")));
    let (_fake, cx) = open_environment(
        cx,
        &[(session("a"), 0), (session("b").host(3), 0)],
        false,
        &host,
    );
    assert_deletion_help(cx, crate::environment_ui::MIXED_STOP_EXCLUSIONS, None);
}

/// Retired sessions count toward the displayed marks but never take part in Stop.
/// Its help must still make sense when only one of two marked sessions is affected.
#[gpui::test]
fn a_retired_mark_leaves_only_the_other_sessions_container_in_stop_help(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Container, deleting(None));
    let (_fake, cx) = open_environment(
        cx,
        &[(session("a"), 0), (retired("b").host(1), 0)],
        false,
        &host,
    );
    assert_deletion_help(
        cx,
        "Farhelm is deleting a marked session's container.",
        None,
    );
}

/// A deleting sandbox offers neither kind of Stop. Delete stays visible with the
/// deletion reason, so the missing environment controls do not suggest a retry.
#[gpui::test]
fn deleting_sandbox_hides_both_stops(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, deleting(None));
    let (_fake, cx) = open_environment(cx, &[(session("a"), 0)], false, &host);
    toggle(cx, &["session-row-a"]);
    for id in [
        STOP_ID,
        "session-marked-stop-and-suspend",
        "session-marked-suspend",
        "session-marked-resume",
    ] {
        assert!(!drawn(cx, id), "{id}");
    }
    assert_eq!(
        hover_help(cx, DELETE_ID).as_deref(),
        Some("Farhelm is deleting a marked session's sandbox.")
    );
}

/// A container offers plain Stop alongside Delete. While the container is being deleted, both controls
/// should explain why the user can't act. Clicking Delete must do nothing. Adding an ordinary local session
/// to the selection makes Delete available again, because that session can still be deleted independently.
#[gpui::test]
fn the_bars_stop_and_delete_are_unavailable_while_every_marks_environment_is_being_deleted(
    cx: &mut TestAppContext,
) {
    let host = environment_host(Provider::Container, deleting(None));
    let (mut fake, cx) = open_environment(
        cx,
        &[(session("a"), 0), (session("b").host(1), 0)],
        false,
        &host,
    );
    toggle(cx, &["session-row-a"]);
    for button in [STOP_ID, DELETE_ID] {
        assert_eq!(
            hover_help(cx, button).as_deref(),
            Some("Farhelm is deleting a marked session's container."),
            "{button}"
        );
    }
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"));
    assert_eq!(lifecycle(fake.commands()).0.len(), 0);
    assert_eq!(label_of(cx, "session-outcome-a"), None);

    toggle(cx, &["session-row-b"]);
    assert_eq!(
        hover_help(cx, DELETE_ID).as_deref(),
        Some(
            crate::session_list::menu_tests::with_cleanup_warning(
                "Delete the marked sessions currently shown"
            )
            .as_str()
        )
    );
}

/// Both marks used to share one destructive request. On reconnect the old
/// answer must leave both intact and a fresh one must send one request per session.
#[gpui::test]
fn reconnect_before_a_bulk_answer_replaces_the_shared_delete(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, suspended_at(0));
    let (mut fake, cx) = open_environment(cx, &[(ended("a"), 0), (ended("b"), 0)], true, &host);
    toggle(cx, &["session-row-a", "session-row-b"]);
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert!(
        texts(cx)
            .iter()
            .any(|text| text == "Delete 2 sessions and 1 whole sandbox?")
    );
    super::environment_tests::reconnect_before_answer(Provider::Sandbox, cx);
    assert!(sent_deletes(&mut fake).is_empty());
    assert_eq!(question_rows(cx), ["a", "b"]);
    assert_warnings(cx, &[LAST_SANDBOX]);
    for key in ["a", "b"] {
        assert_eq!(
            label_of(cx, &format!("bulk-target-consequence-{key}")).as_deref(),
            Some(SANDBOX_SESSION_LINE)
        );
    }
    show_next_frame(cx);
    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    let first = sent_deletes(&mut fake);
    assert_eq!(
        owned(&first),
        [delete("/api/sessions/a?delete_environment_session=true")]
    );
    fake.reply(first[0].id, 200, Some(json!({"environment_remaining": 1})));
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, KEPT_ID).as_deref(),
        Some("The sandbox stays: 1 other session is in it")
    );
    let second = sent_deletes(&mut fake);
    assert_eq!(
        owned(&second),
        [delete("/api/sessions/b?delete_environment_session=true")]
    );
    fake.reply(second[0].id, 200, Some(json!({})));
    test_support::settle(cx);
    assert!(!drawn(cx, BAND_ID), "the last session retired the count");
    assert_eq!(count(cx), None);
}

/// A disconnect must never widen a session Delete into a whole-sandbox Delete. Specified, a and b running
/// on a connected sandbox: with the question open, the sandbox pushed as suspended and a pushed as exited, a's row is
/// reworded (it says "Exited (code 0)") but the title is still "Delete 2 sessions?", a's row still states the session
/// lane's consequence, and once the new words are on screen the answer sends a's `?delete_environment_session=true`.
#[gpui::test]
fn a_reword_keeps_the_lane_the_question_was_asked_in(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) =
        open_environment(cx, &[(session("a"), 0), (session("b"), 0)], false, &host);
    toggle(cx, &["session-row-a", "session-row-b"]);
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert_delete_words(
        cx,
        "Delete 2 sessions?",
        "Delete sessions",
        crate::environment_ui::BULK_DELETE_HELP,
    );

    push_host(
        &mut fake,
        &environment_host(Provider::Sandbox, suspended_at(0)),
        cx,
    );
    push(&mut fake, &["o", "a", "b"], &[(ended("a"), 0)], cx);
    assert!(
        status_words(cx, "a").contains(&"Exited (code 0)".to_owned()),
        "the premise: a's row was reworded"
    );
    assert!(
        texts(cx).iter().any(|text| text == "Delete 2 sessions?"),
        "no whole-environment title"
    );
    assert_eq!(
        label_of(cx, "bulk-target-consequence-a").as_deref(),
        Some(SANDBOX_SESSION_LINE)
    );

    show_next_frame(cx);
    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    assert_eq!(
        owned(&sent_deletes(&mut fake)),
        [delete("/api/sessions/a?delete_environment_session=true")]
    );
}

// ---- Warnings above the scrolling list ---------------------------------------------------------------------------

pub(super) const MAY_RUN: &str = "1 session may still be running.";
pub(super) const CLOSE_TABS: &str = "Open terminal tabs in 1 session will close.";
const LAST_SANDBOX: &str = "Checkouts in sandboxes skip Trash. Deleting the last session permanently removes the \
    entire sandbox and all its files.";
const LAST_CONTAINER: &str = "Checkouts in containers skip Trash. Deleting the last session permanently removes the \
    entire container and all its files.";

/// Check what a screen reader gets *before* reaching the list. The same words in a row below the fold wouldn't
/// help. Even when the last warning goes away the question itself must still be there.
pub(super) fn assert_warnings(cx: &mut VisualTestContext, expected: &[&str]) {
    let nodes = frame(cx);
    let index = |id: &str| {
        nodes
            .iter()
            .position(|node| node.element_id.as_deref() == Some(id))
    };
    let body = index("prompt-body").expect("the question still shows its list");
    if expected.is_empty() {
        assert!(index("prompt-top-band").is_none());
        return;
    }
    assert!(index("prompt-top-band").expect("the fixed warning") < body);
    let spoken = super::tests::within(&nodes, "prompt-top-band")
        .into_iter()
        .filter_map(test_support::spoken)
        .collect::<Vec<_>>();
    assert_eq!(spoken, expected);
    let band = test_support::bounds(cx, "prompt-top-band");
    assert!(band.size.height > gpui::px(0.) && band.top() >= gpui::px(0.));
    assert!(band.bottom() <= test_support::bounds(cx, "prompt-body").top());
}

pub(super) const ORDER: [&str; 25] = [
    "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q", "r", "s",
    "t", "u", "v", "w", "x", "y",
];

/// The last two sessions (x and y) carry all the risks. The first 23 are ordinary, ended, resumable
/// sessions on host 1. They push both rows out of sight without contributing to the warning counts
/// or making an environment Delete start on Cancel.
pub(super) fn long_question<'a>(
    cx: &'a mut TestAppContext,
    action: &'static str,
    tail: [(Fixture, usize); 2],
    hosts: Option<CollectionState>,
) -> (FakeHelm, &'a mut VisualTestContext) {
    let mut rows: Vec<_> = ORDER[..23]
        .iter()
        .map(|&key| (ended(key).host(1).unmanaged(), 0))
        .collect();
    rows.extend(tail);
    let mut state = snapshot(&rows, false);
    state.extend(hosts);
    let (mut fake, list, cx) = open_list(cx, state);
    requests(&mut fake);
    assert_eq!(selected(cx).as_deref(), Some("a"), "the range anchor");
    cx.update(|_, cx| {
        list.update(cx, |list, cx| {
            list.row_clicked("y", super::marking::Gesture::Range, cx)
        })
    });
    test_support::settle(cx);
    assert_eq!(count(cx).as_deref(), Some("25 marked"));
    test_support::click(cx, action);
    test_support::settle(cx);

    let nodes = frame(cx);
    let listed = super::tests::within(&nodes, "prompt-body")
        .into_iter()
        .filter_map(|node| {
            node.element_id
                .as_deref()?
                .strip_prefix("bulk-target-title-")
        })
        .collect::<Vec<_>>();
    assert_eq!(
        listed, ORDER,
        "keep sidebar order even when the last rows carry the warnings"
    );
    assert!(
        test_support::bounds(cx, "bulk-target-x").top()
            >= test_support::bounds(cx, "prompt-body").bottom()
    );
    (fake, cx)
}

/// The warning above the list must count an offscreen interruption until the next snapshot clears it.
/// Delete has to warn about a shell and both kinds of Unknown even when the row says Waiting. A direct
/// agent can outlive its protocol error. Only a listing that counts it as ended clears that warning.
#[gpui::test]
fn bulk_delete_tracks_hidden_programs_and_tabs(cx: &mut TestAppContext) {
    let (mut fake, cx) = long_question(
        cx,
        DELETE_ID,
        [
            (session("x").status(json!({"state":"interrupted"})), 2),
            (super::environment_tests::bash_session("y"), 0),
        ],
        None,
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    assert_warnings(
        cx,
        &[
            "Deleting removes any way to resume 1 interrupted session in Farhelm.",
            MAY_RUN,
            CLOSE_TABS,
        ],
    );
    push(&mut fake, &ORDER, &[(ended("x"), 0), (ended("y"), 0)], cx);
    assert_warnings(cx, &[]);

    push(
        &mut fake,
        &ORDER,
        &[(session("y").status_lost().blocked(), 0)],
        cx,
    );
    assert_eq!(
        label_of(cx, "bulk-target-status-y").as_deref(),
        Some("Waiting")
    );
    assert_warnings(cx, &[MAY_RUN]);
    push(&mut fake, &ORDER, &[(ended("y"), 0)], cx);
    assert_warnings(cx, &[]);

    let run = "ab".repeat(16);
    for row in [
        session("y").status(json!({"state":"unknown"})),
        session("y").failed_direct(&run),
    ] {
        push(&mut fake, &ORDER, &[(row, 0)], cx);
        assert_warnings(cx, &[MAY_RUN]);
        push(&mut fake, &ORDER, &[(ended("y"), 0)], cx);
        assert_warnings(cx, &[]);
    }
    push(
        &mut fake,
        &ORDER,
        &[(session("y").ended_failed_direct(&run), 1)],
        cx,
    );
    assert_warnings(cx, &[CLOSE_TABS]);
    push(
        &mut fake,
        &ORDER,
        &[(session("y").ended_failed_direct(&run), 0)],
        cx,
    );
    assert_warnings(cx, &[]);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    assert!(lifecycle(fake.commands()).0.is_empty());
}

/// Stop closes tabs even when every main program has exited. Scrolling to inspect the affected sessions
/// must leave the warning in view. Count sessions with tabs once each, separately from live programs.
#[gpui::test]
fn bulk_stop_pins_tab_loss_even_when_every_session_has_ended(cx: &mut TestAppContext) {
    use crate::test_support::bounds;
    let (mut fake, cx) = long_question(cx, STOP_ID, [(ended("x"), 0), (ended("y"), 2)], None);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    assert_warnings(cx, &[CLOSE_TABS]);
    let fixed = bounds(cx, "prompt-top-band");
    test_support::keys(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-body-stop"));
    test_support::keys(cx, "end");
    assert!(bounds(cx, "bulk-target-y").bottom() <= bounds(cx, "prompt-body").bottom());
    assert_eq!(bounds(cx, "prompt-top-band"), fixed);

    push(&mut fake, &ORDER, &[(session("x"), 1)], cx);
    assert_warnings(
        cx,
        &[MAY_RUN, "Open terminal tabs in 2 sessions will close."],
    );
    push(&mut fake, &ORDER, &[(session("x"), 0), (ended("y"), 0)], cx);
    assert_warnings(cx, &[MAY_RUN]);
    push(&mut fake, &ORDER, &[(ended("x"), 0)], cx);
    assert_warnings(cx, &[]);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-body-stop"));
    assert!(lifecycle(fake.commands()).0.is_empty());
}

/// The only environment session can be out of sight. Its checkout skips Trash even on a connected host.
/// Losing that target removes the warning without moving focus onto the destructive answer.
#[gpui::test]
fn bulk_delete_starts_on_cancel_for_one_buried_connected_container(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Container, connected());
    let (mut fake, cx) = long_question(
        cx,
        DELETE_ID,
        [(ended("x").host(1), 0), (ended("y"), 0)],
        Some(registry(&host)),
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert_warnings(cx, &[LAST_CONTAINER]);
    fake.push(change(listing_meta(&ORDER[..24], 24, false), &[], &["y"]));
    test_support::settle(cx);
    assert!(drawn(cx, "bulk-target-x") && !drawn(cx, "bulk-target-y"));
    assert_warnings(cx, &[]);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert!(sent_deletes(&mut fake).is_empty());
}

/// Give each provider its own host so the two sessions can take different Delete paths in one batch.
fn mixed_hosts(mut container: HostView) -> CollectionState {
    let local = crate::hosts::tests::host(1, "local", connected());
    let sandbox = environment_host(Provider::Sandbox, connected());
    container.id = 3;
    crate::hosts::tests::hosts(&[local, sandbox, container])
}

/// Both providers can lose files on the last session. The warning has to name both even when neither
/// host is marked for full deletion.
#[gpui::test]
fn bulk_delete_names_both_connected_environments(cx: &mut TestAppContext) {
    let hosts = mixed_hosts(environment_host(Provider::Container, connected()));
    let (_fake, cx) = long_question(
        cx,
        DELETE_ID,
        [(ended("x"), 0), (ended("y").host(3), 0)],
        Some(hosts),
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert_delete_words(
        cx,
        "Delete 25 sessions?",
        "Delete sessions",
        crate::environment_ui::BULK_DELETE_HELP,
    );
    assert_warnings(
        cx,
        &[
            "Checkouts in sandboxes and containers skip Trash. Deleting the last session permanently removes the \
             entire sandbox or container and all its files.",
        ],
    );
}

/// A connected sandbox goes away with its last session. A suspended container goes away in full even if
/// it has unmarked sessions. The warning has to associate each loss with the right provider.
#[gpui::test]
fn bulk_delete_distinguishes_last_session_from_whole_resource_loss(cx: &mut TestAppContext) {
    let hosts = mixed_hosts(environment_host(Provider::Container, suspended_at(0)));
    let (mut fake, cx) = long_question(
        cx,
        DELETE_ID,
        [(session("x"), 1), (ended("y").host(3), 0)],
        Some(hosts),
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert_delete_words(
        cx,
        "Delete 25 sessions and 1 whole container?",
        "Delete sessions and container",
        "Delete the listed sessions and everything in the container marked for full deletion.",
    );
    assert_warnings(
        cx,
        &[
            "Farhelm will permanently delete each container listed for removal, including all its files and \
             sessions. Its checkouts skip Trash.",
            LAST_SANDBOX,
            MAY_RUN,
            CLOSE_TABS,
        ],
    );
    assert_eq!(
        label_of(cx, "bulk-target-consequence-x").as_deref(),
        Some(SANDBOX_SESSION_LINE)
    );
    fake.push(change(listing_meta(&ORDER[..24], 24, false), &[], &["y"]));
    test_support::settle(cx);
    assert_warnings(cx, &[LAST_SANDBOX, MAY_RUN, CLOSE_TABS]);
    assert_delete_words(
        cx,
        "Delete 24 sessions?",
        "Delete sessions",
        crate::environment_ui::BULK_DELETE_HELP,
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert!(sent_deletes(&mut fake).is_empty());
}

/// The answer, its help and the title must describe the same loss after each listing push.
fn assert_delete_words(cx: &mut VisualTestContext, title: &str, answer: &str, help: &str) {
    assert!(
        texts(cx).iter().any(|text| text == title),
        "missing {title}"
    );
    assert_eq!(label_of(cx, "prompt-confirm").as_deref(), Some(answer));
    // Ask for the current tooltip even if the pointer was over Confirm during the reword.
    let away = test_support::center(cx, "prompt-cancel");
    cx.simulate_mouse_move(away, None, Modifiers::none());
    test_support::settle(cx);
    assert_eq!(hover_help(cx, "prompt-confirm").as_deref(), Some(help));
}

/// Four separate hosts give the longest mixed question. Keep the open session on a fifth host
/// so removing any marked session leaves the selection alone.
fn whole_question(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    let mut hosts = vec![crate::hosts::tests::host(1, "local", connected())];
    let mut rows = vec![(session("o").host(1), 0)];
    for (id, key, provider) in [
        (2, "a", Provider::Sandbox),
        (3, "b", Provider::Sandbox),
        (4, "c", Provider::Container),
        (5, "d", Provider::Container),
    ] {
        let mut host = environment_host(provider, suspended_at(0));
        host.id = id;
        hosts.push(host);
        rows.push((ended(key).host(id), 0));
    }
    let mut state = snapshot(&rows, false);
    state.push(crate::hosts::tests::hosts(&hosts));
    let (mut fake, _, cx) = open_list(cx, state);
    requests(&mut fake);
    toggle(
        cx,
        &[
            "session-row-a",
            "session-row-b",
            "session-row-c",
            "session-row-d",
        ],
    );
    assert_eq!(count(cx).as_deref(), Some("4 marked"));
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert_eq!(question_rows(cx), ["a", "b", "c", "d"]);
    (fake, cx)
}

const BOTH_TITLE: &str = "Delete 4 sessions, 2 whole sandboxes, and 2 whole containers?";
const BOTH_ANSWER: &str = "Delete sessions, 2 sandboxes, and 2 containers";

/// A partial recovery must keep the other hosts' warnings and still let the
/// user accept. A veto bound to the old targets would disable Confirm forever.
#[gpui::test]
fn reconnect_narrows_only_the_recovered_host(cx: &mut TestAppContext) {
    let (mut fake, cx) = whole_question(cx);
    assert!(texts(cx).iter().any(|text| text == BOTH_TITLE));
    let hosts = crate::hosts::tests::hosts(&[environment_host(Provider::Sandbox, connected())]);
    // Keep all four resources in the registry. Only host 2 reconnected.
    fake.push(CollectionChanges {
        collection: hosts.collection,
        meta: test_support::meta(&["1", "2", "3", "4", "5"]),
        upsert: hosts.entries,
        remove: Vec::new(),
    });
    test_support::settle(cx);
    assert!(sent_deletes(&mut fake).is_empty());
    assert_eq!(
        label_of(cx, "bulk-target-consequence-a").as_deref(),
        Some(SANDBOX_SESSION_LINE)
    );
    assert_eq!(
        label_of(cx, "bulk-target-consequence-b").as_deref(),
        Some(sandbox().whole_delete_warning())
    );
    show_next_frame(cx);
    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    assert_eq!(
        sorted_paths(&sent_deletes(&mut fake)),
        [
            "/api/sessions/a?delete_environment_session=true",
            "/api/sessions/b?delete_sandbox=true",
            "/api/sessions/c?delete_sandbox=true",
            "/api/sessions/d?delete_sandbox=true",
        ]
    );
}

/// Dropping the last host of one kind changes both the scope of consent and the fixed warning.
/// Dropping another changes only the number. Neither push should take focus off Cancel.
#[gpui::test]
fn whole_delete_follows_the_remaining_hosts(cx: &mut TestAppContext) {
    let (mut fake, cx) = whole_question(cx);
    assert_delete_words(
        cx,
        BOTH_TITLE,
        BOTH_ANSWER,
        "Delete the listed sessions and everything in the sandboxes and containers marked for full deletion.",
    );
    assert_warnings(
        cx,
        &[
            "Farhelm will permanently delete each sandbox or container listed for removal, including all its files and sessions. Its checkouts skip Trash.",
        ],
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    fake.push(change(
        listing_meta(&["o", "c", "d"], 3, false),
        &[],
        &["a", "b"],
    ));
    test_support::settle(cx);
    assert_delete_words(
        cx,
        "Delete 2 sessions and 2 whole containers?",
        "Delete sessions and containers",
        "Delete the listed sessions and everything in the containers marked for full deletion.",
    );
    let warning = "Farhelm will permanently delete each container listed for removal, including all its files and sessions. Its checkouts skip Trash.";
    assert_warnings(cx, &[warning]);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    fake.push(change(listing_meta(&["o", "c"], 2, false), &[], &["d"]));
    test_support::settle(cx);
    assert_delete_words(
        cx,
        "Delete 1 session and 1 whole container?",
        "Delete session and container",
        "Delete the listed session and everything in the container marked for full deletion.",
    );
    assert_warnings(cx, &[warning]);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert!(sent_deletes(&mut fake).is_empty());
}

/// Each provider has its own count. Removing one host can change just one noun even
/// while both kinds still go. A lone remaining session changes the verb's object too.
#[gpui::test]
fn whole_delete_counts_sandboxes_and_containers_independently(cx: &mut TestAppContext) {
    let (mut fake, cx) = whole_question(cx);
    fake.push(change(
        listing_meta(&["o", "a", "b", "c"], 4, false),
        &[],
        &["d"],
    ));
    test_support::settle(cx);
    assert_delete_words(
        cx,
        "Delete 3 sessions, 2 whole sandboxes, and 1 whole container?",
        "Delete sessions, 2 sandboxes, and 1 container",
        "Delete the listed sessions and everything in the sandboxes and container marked for full deletion.",
    );
    fake.push(change(
        listing_meta(&["o", "a", "b"], 3, false),
        &[],
        &["c"],
    ));
    test_support::settle(cx);
    assert_delete_words(
        cx,
        "Delete 2 sessions and 2 whole sandboxes?",
        "Delete sessions and sandboxes",
        "Delete the listed sessions and everything in the sandboxes marked for full deletion.",
    );
    fake.push(change(listing_meta(&["o", "a"], 2, false), &[], &["b"]));
    test_support::settle(cx);
    assert_delete_words(
        cx,
        "Delete 1 session and 1 whole sandbox?",
        "Delete session and sandbox",
        "Delete the listed session and everything in the sandbox marked for full deletion.",
    );
}

/// The real font can force wrapping where GPUI's test font fits. The destructive nouns at
/// the ends of both lines have to remain visible at the minimum supported window width.
#[test]
fn whole_delete_keeps_the_mixed_title_and_answer_in_view() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (_fake, cx) = whole_question(cx);
        cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
        test_support::settle(cx);
        let shown = gpui::Bounds::new(
            gpui::point(gpui::px(0.), gpui::px(0.)),
            cx.update(|window, _| window.viewport_size()),
        );
        for (id, expected) in [
            ("prompt-frame-title", BOTH_TITLE),
            ("prompt-confirm", BOTH_ANSWER),
        ] {
            let lines = texts_within(&frame(cx), id);
            let text = lines
                .iter()
                .find(|line| crate::host_text::tests::painted_words(&line.text) == expected)
                .unwrap_or_else(|| panic!("missing {expected}"));
            assert_eq!(text.visible_bounds, text.bounds, "{id} was clipped");
            assert!(
                text.bounds.is_contained_within(&shown),
                "{id} left the window"
            );
        }
    });
}

/// An interruption alone must hold the entire batch, including a normally completed neighbor.
/// Only interrupted targets carry the warning, even when one has no Resume action.
#[gpui::test]
fn interrupted_targets_share_one_delete_question(cx: &mut TestAppContext) {
    let rows = [
        (session("a").status(json!({"state":"interrupted"})), 0),
        (
            session("b")
                .status(json!({"state":"interrupted"}))
                .restart_offer("not_captured"),
            0,
        ),
        (ended("c"), 0),
    ];
    let (mut fake, _list, cx) = open_list(cx, snapshot(&rows, false));
    requests(&mut fake);
    mark(cx, &["session-row-a", "session-row-b", "session-row-c"]);
    test_support::click(cx, DELETE_ID);
    test_support::settle(cx);
    assert_eq!(question_rows(cx), ["a", "b", "c"]);
    for key in ["a", "b", "c"] {
        let words = label_of(cx, &format!("bulk-target-consequence-{key}")).unwrap();
        assert_eq!(
            words.contains("resume this interrupted session in Farhelm"),
            key != "c"
        );
    }
    assert!(sent_deletes(&mut fake).is_empty());
    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    assert!(!drawn(cx, "prompt"));
    assert_eq!(sent_deletes(&mut fake).len(), 1);
}
