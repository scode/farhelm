//! Tests of an environment session's Delete (`environment_delete.rs`): which lane a click asks in from the hosts read,
//! each question's words from the row, the header and the Delete shortcut and that none is ever skipped, the exact
//! request of each lane, the Delete notice band's "stays" count and its retirement, a 404 counted as deleted, an
//! "unasked" answer asking the whole lane again at the row and at the header, the lifetime of a slow Delete's
//! neutral notice, a refusal shown, and an answer given once the environment is being deleted sending nothing.
//!
//! The window tests run the real main view over the helm client's fake with the environment fixtures of
//! `environment_tests.rs`: host 2 is the session's sandbox or container, named "owned-environment", and the first row
//! is the open session. Every command but a Delete is answered with success at once ([`deletes`]). The rules without a
//! window (the lane, the commands, the band's state, the `Work` variant's two answers) are tested on their own.

use farhelm_helm_client::fake::FakeHelm;
use farhelm_proto::ui_channel::{
    Availability, Collection, CollectionChanges, HostStateView, HostView,
};
use gpui::{TestAppContext, VisualTestContext};
use serde_json::json;

use super::delete;
use super::delete_notice::{BAND_ID, KEPT_ID, Shown};
use super::delete_notice_tests::{band_notices, dismiss_saved_notice};
use super::environment_delete::{Lane, command, lane};
use super::environment_tests::{
    Provider, connected, deleting, environment_host, open, push_host, registry, suspended_at,
};
use super::host_rail::tests::{filtered, hover_help};
use super::menu_tests::{any_layer, drawn, ended, label_of};
use super::tests::{
    change, choose_delete, collections, listing_meta, painted_frame as texts, selected, session,
    texts_within, within,
};
use crate::actions::{DELETE_SESSION_CHORD, DELETE_SESSION_SHORTCUT_NAME};
use crate::host_text::tests::painted_words;
use crate::operations::{HelmMarker, OpKey, Tone, Work};
use crate::session as ui_session;
use crate::test_support::{self, focused_id, frame, meta};

// ---- Fixtures ------------------------------------------------------------------------------------------------------

/// The session lane's consequence for a sandbox, word for word. It has to say that the checkout skips Trash, which an
/// ordinary session's Delete uses (R-CGF1W).
pub(super) const SANDBOX_SESSION_LINE: &str = "Delete this session and its checkout? The checkout is deleted permanently (not moved to \
     Trash) unless another session uses it. Running processes will stop and terminal tabs \
     will close. If this is the last session in the sandbox, the entire sandbox, its files, \
     and its snapshots will be permanently deleted, except any snapshot that a recipe on this helm uses as \
     its base.";

/// The session lane's consequence for a container, word for word.
const CONTAINER_SESSION_LINE: &str = "Delete this session and its checkout? The checkout is deleted permanently (not moved to \
     Trash) unless another session uses it. Running processes will stop and terminal tabs \
     will close. If this is the last session in the container, the entire container and its \
     files will be permanently deleted.";

/// The whole lane's warning for a sandbox, word for word.
const SANDBOX_WHOLE_LINE: &str = "Farhelm can't reach this sandbox to delete just this session, so deleting now will \
                                  permanently remove the entire sandbox — all sessions (including any started while \
                                  disconnected), processes, files, unpushed changes, and snapshots, except any \
                                  snapshot that a recipe on this helm \
                                  uses as its base. Resume or update the sandbox first if \
                                  you only want to delete this session.";

/// The whole lane's warning for a container, word for word.
const CONTAINER_WHOLE_LINE: &str = "Farhelm can't reach this container to delete just this session, so deleting now \
                                    will permanently remove the entire container — all sessions (including any \
                                    started while disconnected), processes, files, and unpushed changes. Resume or \
                                    update the container first if you only want to delete this session.";

/// The line under the consequence for the session titled "a": the environment's name, then the title.
const SANDBOX_NAMES: &str = "Sandbox owned-environment, session \"a\"";

/// [`SANDBOX_NAMES`] for a container.
const CONTAINER_NAMES: &str = "Container owned-environment, session \"a\"";

/// The session lane's help, and its answer's, for a sandbox.
const SANDBOX_SESSION_HELP: &str =
    "Delete this session and its checkout; the sandbox goes too if this is its last session";

/// The whole lane's help, and its answer's, for a sandbox.
const SANDBOX_WHOLE_HELP: &str =
    "Delete this session together with its whole sandbox and everything in it";

/// What the helm answers when it could not ask the environment's own Farhelm (`sandbox.rs`'s `EnvironmentUnasked`).
const UNASKED: &str = "this environment's own Farhelm could not be asked to delete the session; nothing was \
                       decided, and an unanswered request may still have been acted on, which the next listing shows";

/// The Delete requests the window sent since the last call, as (id, path), left unanswered. Every other command (a
/// preference write, a seen mark) is answered with success at once.
fn deletes(fake: &mut FakeHelm) -> Vec<(u64, String)> {
    let mut found = Vec::new();
    for command in fake.commands() {
        if command.method == farhelm_helm_client::Method::Delete {
            found.push((command.id, command.path));
        } else {
            fake.reply(command.id, 200, None);
        }
    }
    found
}

/// The one Delete sent since the last call, which must be on `path`: its id.
fn one_delete(fake: &mut FakeHelm, path: &str) -> u64 {
    let sent = deletes(fake);
    assert_eq!(
        sent.iter()
            .map(|(_, path)| path.as_str())
            .collect::<Vec<_>>(),
        [path],
        "exactly one Delete"
    );
    sent[0].0
}

/// The open question's lines, top to bottom, without its answers' labels, checked to be the same on screen and for a
/// screen reader: the warning is what the user agrees to, so it must reach both (R-R6TZG). Reading them all also shows
/// that the question says nothing else.
fn asked_lines(cx: &mut VisualTestContext) -> Vec<String> {
    let nodes = frame(cx);
    let answers: Vec<String> = texts_within(&nodes, "prompt-cancel")
        .into_iter()
        .chain(texts_within(&nodes, "prompt-confirm"))
        .map(|painted| painted_words(&painted.text))
        .collect();
    let painted: Vec<String> = texts_within(&nodes, "prompt")
        .into_iter()
        .map(|painted| painted_words(&painted.text))
        .filter(|words| !answers.contains(words))
        .collect();
    let spoken: Vec<String> = within(&nodes, "prompt")
        .into_iter()
        .filter(|node| node.role == Some(gpui::Role::Label))
        .filter_map(|node| test_support::spoken(node).map(str::to_owned))
        .collect();
    // Asked over the window, a question draws its title first, which is the dialog's own name rather than a label.
    let lines = match painted.split_first() {
        Some((title, lines)) if title == "Delete session" => lines.to_vec(),
        _ => painted,
    };
    assert_eq!(spoken, lines, "a screen reader gets the lines on screen");
    lines
}

/// The work in flight on session `key`'s own key.
fn in_flight(cx: &mut VisualTestContext, key: &str) -> Option<Work> {
    cx.update(|_, cx| {
        ui_session::current_operations(cx)
            .and_then(|operations| operations.read(cx).in_flight(&OpKey::session(key)))
    })
}

/// Check the removal evidence the session list keeps even when a filter hides the row.
fn confirmed_gone(cx: &mut VisualTestContext, key: &str) -> bool {
    cx.update(|_, cx| delete::confirmed_gone(key, cx))
}

/// Push the hosts collection as a read that failed: its entries kept, its availability unavailable.
pub(super) fn push_failed_hosts_read(fake: &mut FakeHelm, cx: &mut VisualTestContext) {
    let mut failed = meta(&[HostView::key(1).as_str(), HostView::key(2).as_str()]);
    failed.availability = Availability::Unavailable {
        error: "the hosts read failed".into(),
    };
    fake.push(CollectionChanges {
        collection: Collection::Hosts,
        meta: failed,
        upsert: Vec::new(),
        remove: Vec::new(),
    });
    test_support::settle(cx);
}

/// Push the hosts collection without host 2, as the helm pushes a host it forgot.
fn push_host_gone(fake: &mut FakeHelm, cx: &mut VisualTestContext) {
    fake.push(CollectionChanges {
        collection: Collection::Hosts,
        meta: meta(&[HostView::key(1).as_str()]),
        upsert: Vec::new(),
        remove: vec![HostView::key(2)],
    });
    test_support::settle(cx);
}

// ---- The lane and the questions --------------------------------------------------------------------------------------

/// R-T9JPD, R-ADJTZ: the whole-sandbox Delete is offered only when the helm cannot ask the sandbox's Farhelm, and the
/// old app decided that from a current hosts read alone, so that "an uncertain read can never widen the consent".
/// Choosing it from a stale or failed read, or from the provider, would destroy sessions the user was never warned
/// about. Specified: a host listed connected picks the session lane, one listed suspended the whole lane; with no hosts
/// read yet, with the host gone from a successful read, and with a failed read that still holds the suspended host, the
/// session lane.
#[test]
fn the_lane_is_whole_only_when_a_current_read_lists_the_host_not_connected() {
    let connected_host = environment_host(Provider::Sandbox, connected());
    let suspended = environment_host(Provider::Sandbox, suspended_at(0));
    assert_eq!(
        lane(&collections(vec![registry(&connected_host)]), 2),
        Lane::Session
    );
    assert_eq!(
        lane(&collections(vec![registry(&suspended)]), 2),
        Lane::Whole
    );
    assert_eq!(lane(&collections(Vec::new()), 2), Lane::Session, "pending");
    assert_eq!(
        lane(&collections(vec![registry(&suspended)]), 3),
        Lane::Session,
        "absent"
    );
    let mut failed = registry(&suspended);
    failed.meta.availability = Availability::Unavailable {
        error: "the hosts read failed".into(),
    };
    assert_eq!(lane(&collections(vec![failed]), 2), Lane::Session, "failed");
}

/// Only the session lane can limit Delete to the failed run. The separate whole-environment confirmation
/// authorizes even unlisted sessions. Both use environment Delete work so launches and host changes needn't wait.
#[test]
fn each_lane_sends_its_own_flag_as_environment_delete_work() {
    let run = Some(farhelm_proto::FailedRun::Id([0xab; 16]));
    for (lane, failed, path) in [
        (
            Lane::Session,
            None,
            "/api/sessions/a?delete_environment_session=true",
        ),
        (
            Lane::Session,
            run,
            "/api/sessions/a?delete_environment_session=true&failed_run=abababababababababababababababab",
        ),
        (Lane::Whole, run, "/api/sessions/a?delete_sandbox=true"),
    ] {
        let built = command("a", lane, failed, None).unwrap();
        assert_eq!(built.work(), Work::EnvironmentDelete);
        assert_eq!(built.path().as_str(), path, "{lane:?}");
    }
    assert!(!Work::EnvironmentDelete.creates_a_session());
    assert!(!Work::EnvironmentDelete.changes_host_registry());
}

/// The sandbox session warning covers all tabs independently of what the row lists. When the row showed a
/// failed direct agent, the answer still has to carry the displayed agent and run even though the warning names no particular run.
#[gpui::test]
fn a_connected_session_delete_keeps_the_failed_run_only(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let run = "ab".repeat(16);
    let (mut fake, cx) = open(
        cx,
        &[(session("a").agent_instance("second").failed_direct(&run), 0)],
        true,
        &host,
    );
    deletes(&mut fake);
    choose_delete(cx, "session-menu-a");
    assert_eq!(asked_lines(cx), [SANDBOX_SESSION_LINE, SANDBOX_NAMES]);
    assert!(deletes(&mut fake).is_empty());
    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    one_delete(
        &mut fake,
        &format!(
            "/api/sessions/a?delete_environment_session=true&expected_agent_instance=second&failed_run={run}"
        ),
    );
}

/// The old app's e2e "a connected sandbox's Delete asks its Farhelm and reports the sandbox that stays": with Skip
/// session confirmations on and nothing alive, an ordinary session is deleted unasked, but R-KZ5JW never skips an
/// environment Delete, since one outcome destroys the sandbox; and the count of sessions that stay is the sandbox's
/// own, which this window cannot derive from its list. Specified, skip on, a ended with no tabs and b beside it on a
/// connected sandbox: a's menu says Delete's lane help; Delete asks, with the session lane's consequence, then the
/// sandbox's name and the quoted title on one line, no managed-checkout line, and "Delete session" helped by the lane's
/// help; nothing is sent before the answer; the answer sends exactly `?delete_environment_session=true`, held on a's
/// key as environment Delete work; its success with a count of 2 shows "The sandbox stays: 2 other sessions are in it"
/// in the band and counts as this window's Delete; once the hosts read no longer lists the sandbox, the band is gone.
/// The open row advertises the shortcut because both commands need the same consent even with Skip confirmations on.
#[gpui::test]
fn a_connected_sandboxs_delete_asks_its_farhelm_and_says_what_stays(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(ended("a"), 0), (session("b"), 0)], true, &host);
    deletes(&mut fake);
    test_support::click(cx, "session-menu-a");
    let menu = texts(cx);
    assert!(
        menu.iter().any(|text| text == SANDBOX_SESSION_HELP),
        "the menu's Delete names the session lane"
    );
    assert!(
        menu.iter().any(|text| text == DELETE_SESSION_SHORTCUT_NAME),
        "both Deletes ask for the session lane"
    );
    test_support::click(cx, "session-menu-delete");
    test_support::settle(cx);
    assert!(
        drawn(cx, "prompt"),
        "asked, though skipped and nothing alive"
    );
    assert_eq!(asked_lines(cx), [SANDBOX_SESSION_LINE, SANDBOX_NAMES]);
    assert_eq!(
        label_of(cx, "session-delete-title-a").as_deref(),
        Some(SANDBOX_NAMES),
        "a screen reader gets the same name and title"
    );
    assert_eq!(
        label_of(cx, "prompt-confirm").as_deref(),
        Some("Delete session")
    );
    assert_eq!(
        hover_help(cx, "prompt-confirm").as_deref(),
        Some(SANDBOX_SESSION_HELP)
    );
    assert_eq!(deletes(&mut fake), [], "nothing before the answer");

    test_support::click(cx, "prompt-confirm");
    let id = one_delete(&mut fake, "/api/sessions/a?delete_environment_session=true");
    assert_eq!(in_flight(cx, "a"), Some(Work::EnvironmentDelete));
    fake.reply(id, 200, Some(json!({"environment_remaining": 2})));
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, KEPT_ID).as_deref(),
        Some("The sandbox stays: 2 other sessions are in it")
    );
    assert!(confirmed_gone(cx, "a"));
    assert!(!drawn(cx, "session-outcome-a"));

    push_host_gone(&mut fake, cx);
    assert!(!drawn(cx, BAND_ID), "the count retired with the sandbox");
}

/// The old e2e "a connected container's Delete asks its Farhelm and reports the container that stays" and "a sandbox
/// destroyed elsewhere retires its stays count but keeps the checkout notice": the count is true only until the
/// environment goes, but a checkout notice the same reply carried must never be silent, and a failed hosts read says
/// nothing about whether it went. Specified, on a connected container: the question's consequence is the container's
/// (it names no snapshots, which only a sandbox has) and the next line names the container; a success with a count of 1
/// and a notice shows "The container stays: 1 other session is in it" and, apart from it, the notice; a failed hosts
/// read leaves both; the container pushed as being deleted takes the count away and leaves the notice.
/// The session name and Copy path must survive with the notice. Dismiss must still acknowledge it.
#[gpui::test]
fn a_containers_count_retires_when_it_is_deleted_and_its_notice_stays(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Container, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 0), (session("b"), 0)], false, &host);
    deletes(&mut fake);
    choose_delete(cx, "session-menu-a");
    assert_eq!(asked_lines(cx), [CONTAINER_SESSION_LINE, CONTAINER_NAMES]);
    test_support::click(cx, "prompt-confirm");
    let id = one_delete(&mut fake, "/api/sessions/a?delete_environment_session=true");
    let notice = "Farhelm left this session's checkout in place.";
    fake.reply(
        id,
        200,
        Some(json!({"environment_remaining": 1, "notice": notice, "notice_id": 89, "notice_paths": ["/work/a"]})),
    );
    test_support::settle(cx);
    let counted = Some("The container stays: 1 other session is in it");
    assert_eq!(label_of(cx, KEPT_ID).as_deref(), counted);
    assert_eq!(band_notices(cx), [notice]);

    push_failed_hosts_read(&mut fake, cx);
    assert_eq!(
        label_of(cx, KEPT_ID).as_deref(),
        counted,
        "a failed read proves nothing"
    );
    assert_eq!(band_notices(cx), [notice]);
    push_host(
        &mut fake,
        &environment_host(Provider::Container, deleting(None)),
        cx,
    );
    assert_eq!(label_of(cx, KEPT_ID), None, "the count retired");
    assert_eq!(band_notices(cx), [notice]);
    assert_eq!(
        label_of(cx, "session-delete-notice-context-0"),
        Some(format!("a on {}", host.name))
    );
    assert_eq!(
        label_of(cx, "session-delete-notice-0-copy-path-/work/a").as_deref(),
        Some("Copy path")
    );
    dismiss_saved_notice(&mut fake, cx, 89);
}

/// The old e2e "owned suspended sessions keep Hosts visibility and mandatory whole-sandbox Delete", its Delete part: a
/// suspended sandbox's Farhelm cannot be asked, so the only Delete is the whole sandbox's, and its question must warn
/// about every session in it, listed or not, before anything is sent. Specified, skip on, a running on a suspended
/// sandbox: the header's Delete is helped by "Delete this session together with its whole sandbox and everything in
/// it, after you confirm (<shortcut>)" and the background job warning. The question names the sandbox. Its answer
/// is "Delete session and sandbox". Focus starts on Cancel because the whole sandbox will be lost. Confirming sends
/// `?delete_sandbox=true`. Its success shows no band and counts as this window's Delete.
#[gpui::test]
fn a_suspended_sandboxs_delete_is_the_warned_whole_sandbox_delete(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, suspended_at(0));
    let (mut fake, cx) = open(cx, &[(session("a"), 0)], true, &host);
    deletes(&mut fake);
    assert_eq!(
        hover_help(cx, "session-header-delete"),
        Some(format!(
            "{SANDBOX_WHOLE_HELP}, after you confirm ({DELETE_SESSION_SHORTCUT_NAME})\n\nThis action can stop background jobs even after the agent or shell exits."
        ))
    );
    test_support::click(cx, "session-header-delete");
    assert_eq!(asked_lines(cx), [SANDBOX_WHOLE_LINE, SANDBOX_NAMES]);
    assert_eq!(
        label_of(cx, "prompt-confirm").as_deref(),
        Some("Delete session and sandbox")
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert_eq!(deletes(&mut fake), [], "nothing before the answer");
    test_support::click(cx, "prompt-confirm");
    let id = one_delete(&mut fake, "/api/sessions/a?delete_sandbox=true");
    fake.reply(id, 200, Some(json!({})));
    test_support::settle(cx);
    assert!(confirmed_gone(cx, "a"));
    assert!(!drawn(cx, BAND_ID), "the whole Delete reports no count");
}

/// R-HKQQ0: a paused container's Farhelm cannot be asked either, so the row too offers only the
/// whole-container Delete, whose warning must name the container's own losses (no snapshots, which only a sandbox has).
/// Specified, on a paused container: a's menu describes Delete as "Delete this session together with its whole
/// container and everything in it"; Delete asks with the container's warning and its name, answered "Delete session
/// and container" helped by that same description. Focus starts on Cancel because everything in the container would
/// be lost. Confirming sends exactly `?delete_sandbox=true`. The open row still advertises the shortcut because
/// both commands ask for the whole container.
#[gpui::test]
fn a_paused_containers_row_asks_the_whole_container_delete(cx: &mut TestAppContext) {
    const CONTAINER_WHOLE_HELP: &str =
        "Delete this session together with its whole container and everything in it";
    let host = environment_host(Provider::Container, suspended_at(0));
    let (mut fake, cx) = open(cx, &[(session("a"), 0)], false, &host);
    deletes(&mut fake);
    test_support::click(cx, "session-menu-a");
    let menu = texts(cx);
    assert!(
        menu.iter().any(|text| text == CONTAINER_WHOLE_HELP),
        "the menu's Delete names the whole lane"
    );
    assert!(
        menu.iter().any(|text| text == DELETE_SESSION_SHORTCUT_NAME),
        "both Deletes ask for the whole lane"
    );
    test_support::click(cx, "session-menu-delete");
    test_support::settle(cx);
    assert_eq!(asked_lines(cx), [CONTAINER_WHOLE_LINE, CONTAINER_NAMES]);
    assert_eq!(
        label_of(cx, "prompt-confirm").as_deref(),
        Some("Delete session and container")
    );
    assert_eq!(
        hover_help(cx, "prompt-confirm").as_deref(),
        Some(CONTAINER_WHOLE_HELP)
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert_eq!(deletes(&mut fake), [], "nothing before the answer");
    test_support::click(cx, "prompt-confirm");
    one_delete(&mut fake, "/api/sessions/a?delete_sandbox=true");
}

/// A real container run read "Stopping agent…" over a paused container while its whole-container Delete ran, where
/// nothing can be stopped; the old app said the same (it chose a pending Delete's words from the status the row drew,
/// an environment Delete included), so these are the ported words, pinned here so a change to them is a decision.
/// Specified, on a paused container with a running, stale and open: the suspended card shows first ("Session
/// suspended"); once the whole-container Delete is confirmed and while it is unanswered, the row's progress, the
/// header's progress in place of its actions and the scrim over the card are each named "Stopping agent…".
#[gpui::test]
fn a_whole_container_delete_says_what_the_row_showed_running(cx: &mut TestAppContext) {
    use crate::session_pane::unavailable::HEADING_ID;
    let host = environment_host(Provider::Container, suspended_at(0));
    let (mut fake, cx) = open(cx, &[(session("a").stale(), 0)], false, &host);
    deletes(&mut fake);
    assert_eq!(
        label_of(cx, HEADING_ID).as_deref(),
        Some("Session suspended"),
        "the premise: the suspended card shows"
    );
    test_support::click(cx, "session-header-delete");
    test_support::click(cx, "prompt-confirm");
    one_delete(&mut fake, "/api/sessions/a?delete_sandbox=true");
    test_support::settle(cx);
    assert_eq!(in_flight(cx, "a"), Some(Work::EnvironmentDelete));
    for id in [
        "session-delete-progress-a",
        "session-header-delete-progress-a",
        "terminal-delete-scrim",
    ] {
        assert_eq!(label_of(cx, id).as_deref(), Some("Stopping agent…"), "{id}");
    }
}

/// R-PWN9D's header Delete "asks first in the same anchored way", and the Delete shortcut is that Delete; for an
/// environment session neither may take the skipped path, whose help ("Delete: remove this session and its state
/// (…)") would promise a Delete without a question. Specified, skip on, a ended with no tabs on a connected sandbox:
/// the header explains the shortcut, confirmation and risk to background jobs. The button and shortcut ask the
/// same question. Cancelling both sends nothing.
#[gpui::test]
fn the_header_and_the_shortcut_always_ask_an_environment_delete(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(ended("a"), 0)], true, &host);
    deletes(&mut fake);
    assert_eq!(
        hover_help(cx, "session-header-delete"),
        Some(format!(
            "{SANDBOX_SESSION_HELP}, after you confirm ({DELETE_SESSION_SHORTCUT_NAME})\n\nThis action can stop background jobs even after the agent or shell exits."
        ))
    );
    test_support::click(cx, "session-header-delete");
    assert_eq!(asked_lines(cx), [SANDBOX_SESSION_LINE, SANDBOX_NAMES]);
    test_support::click(cx, "prompt-cancel");
    assert!(
        !any_layer(cx),
        "the premise: Cancel closed the header's question"
    );
    test_support::keys(cx, DELETE_SESSION_CHORD);
    assert_eq!(
        asked_lines(cx),
        [SANDBOX_SESSION_LINE, SANDBOX_NAMES],
        "the shortcut asks the same question"
    );
    test_support::click(cx, "prompt-cancel");
    assert_eq!(deletes(&mut fake), [], "nothing was sent");
}

/// A long title must not hide what the answer destroys. The warning once shared its line with the environment's name,
/// and the prompt lets a line that names a host value shrink, so a title of a few hundred characters cut "the entire
/// sandbox … will be permanently deleted" out of sight above a focused Delete button. An agent can set the title, and
/// an answer covers only what the question said (R-MSEN9). Specified, for a sandbox and a container, connected (the
/// Delete of one session) and suspended (the Delete of the whole environment), with a title of 20,000 characters in the
/// smallest window: the lane's warning is painted whole; the question, Cancel and the deleting answer lie inside the
/// window; the line under the warning starts with the environment's name, in view, and is clipped inside the question
/// (R-66F7N); from the focused answer, End brings that line's last character into view and Home its first, with focus
/// staying on the answer and nothing sent.
/// Whether the warning fits depends on where it wraps, so this runs on the real text system (R-VE9DD).
#[test]
fn a_huge_title_leaves_an_environment_deletes_warning_and_answers_whole() {
    check_environment_question(false);
    check_environment_question(true);
}

/// The interruption warning competes with the title for the last line of the smallest prompt.
/// Check both layouts so adding a warning cannot hide which session the answer applies to.
fn check_environment_question(interrupted: bool) {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let title = "x".repeat(20_000);
        for (provider, state, warning, names, starts_on) in [
            (
                Provider::Sandbox,
                connected(),
                SANDBOX_SESSION_LINE,
                "Sandbox owned-environment, session \"xx",
                "prompt-confirm",
            ),
            (
                Provider::Sandbox,
                suspended_at(0),
                SANDBOX_WHOLE_LINE,
                "Sandbox owned-environment, session \"xx",
                "prompt-cancel",
            ),
            (
                Provider::Container,
                connected(),
                CONTAINER_SESSION_LINE,
                "Container owned-environment, session \"xx",
                "prompt-confirm",
            ),
            (
                Provider::Container,
                suspended_at(0),
                CONTAINER_WHOLE_LINE,
                "Container owned-environment, session \"xx",
                "prompt-cancel",
            ),
        ] {
            let host = environment_host(provider, state);
            let row = session("a").title(&title);
            let row = if interrupted {
                row.status(json!({"state":"interrupted"}))
            } else {
                row
            };
            let (mut fake, cx) = open(cx, &[(row, 0)], false, &host);
            cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
            test_support::settle(cx);
            deletes(&mut fake);
            // By keys, since the menu is taller than this window's rows leave room for and this is about the question.
            test_support::click(cx, "session-menu-a");
            test_support::keys(cx, "up");
            assert_eq!(
                focused_id(cx).as_deref(),
                Some("session-menu-delete"),
                "the premise: Up from the first command reaches Delete"
            );
            test_support::keys(cx, "enter");
            assert_eq!(
                focused_id(cx).as_deref(),
                Some(starts_on),
                "the premise: the question is open, on its starting answer"
            );

            let shown = gpui::Bounds::new(
                gpui::point(gpui::px(0.), gpui::px(0.)),
                cx.update(|window, _| window.viewport_size()),
            );
            for drawn in ["prompt", "prompt-cancel", "prompt-confirm"] {
                let at = test_support::bounds(cx, drawn);
                assert!(
                    at.is_contained_within(&shown),
                    "{drawn} lies inside the window: {at:?}"
                );
            }
            let lines = texts_within(&frame(cx), "prompt");
            assert_eq!(painted_words(&lines[0].text), warning);
            assert!(
                frame(cx)
                    .iter()
                    .any(|node| test_support::spoken(node) == Some(warning)),
                "a screen reader gets the warning"
            );
            assert_eq!(
                lines[0].visible_bounds, lines[0].bounds,
                "the warning is painted whole"
            );

            if interrupted {
                assert!(lines[1].text.contains("resume"));
                assert_eq!(lines[1].visible_bounds, lines[1].bounds);
            }
            // The line of host values: its painted box, and the part of it in view.
            let named = |cx: &mut VisualTestContext| {
                let line =
                    texts_within(&frame(cx), "prompt").swap_remove(1 + usize::from(interrupted));
                let words = painted_words(&line.text);
                assert!(words.starts_with(names), "{:?}", words.get(..60));
                assert!(words.ends_with("xx\""));
                (line.bounds, line.visible_bounds)
            };
            let question = test_support::bounds(cx, "prompt");
            let (whole, visible) = named(cx);
            assert!(
                whole.size.height > shown.size.height,
                "the premise: the title is taller than the window"
            );
            assert!(
                visible.is_contained_within(&question),
                "the title is clipped inside the question: {visible:?} in {question:?}"
            );
            // A line of this text is about 19 pixels high: at least the one that starts with the name shows.
            assert!(
                visible.top() == whole.top() && visible.size.height > gpui::px(18.),
                "the name's line is in view: {visible:?} of {whole:?}"
            );
            test_support::keys(cx, "end");
            let (whole, visible) = named(cx);
            // Less than a pixel may be lost to rounding, thousands of pixels down.
            assert!(
                whole.bottom() - visible.bottom() < gpui::px(1.),
                "End shows the last line: {visible:?} of {whole:?}"
            );
            assert!(visible.size.height > gpui::px(18.));
            test_support::keys(cx, "home");
            let (whole, visible) = named(cx);
            assert_eq!(visible.top(), whole.top(), "Home shows the first line");
            assert_eq!(focused_id(cx).as_deref(), Some(starts_on));
            assert_eq!(deletes(&mut fake), [], "nothing is sent before the answer");
        }
    });
}

// ---- "Unasked" ------------------------------------------------------------------------------------------------------

/// Confirm the open session-lane Delete, check that its question closed, then answer the request 409 with the helm's
/// "unasked" marker, which is what makes the whole-environment question reopen by itself.
fn reply_unasked(fake: &mut FakeHelm, cx: &mut VisualTestContext) {
    test_support::click(cx, "prompt-confirm");
    let id = one_delete(fake, "/api/sessions/a?delete_environment_session=true");
    assert!(!any_layer(cx), "the premise: the first question closed");
    fake.reply_marked(
        id,
        409,
        vec![HelmMarker::EnvironmentUnasked],
        Some(json!(UNASKED)),
    );
    test_support::settle(cx);
}

/// When the helm could not ask the sandbox's Farhelm, the row offers the warned whole-sandbox Delete. A fresh Enter
/// dismisses the new question without sending anything, since the user only agreed to the session-lane request.
/// The row keeps the reason even after dismissal. An explicit confirmation on a retry sends the whole Delete.
///
/// The second click of a double-click on that first Delete session is not such a confirmation. The new question's
/// button can be under it, and taking it would delete every session and file in the sandbox when the user asked for one
/// session (R-45WFZ). Specified: a second click of a double-click on "Delete session and sandbox" sends nothing and
/// leaves the question up.
#[gpui::test]
fn a_rows_unasked_delete_offers_the_whole_sandbox_delete(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 0)], false, &host);
    deletes(&mut fake);
    choose_delete(cx, "session-menu-a");
    reply_unasked(&mut fake, cx);
    assert_eq!(asked_lines(cx), [SANDBOX_WHOLE_LINE, SANDBOX_NAMES]);
    assert_eq!(
        label_of(cx, "prompt-confirm").as_deref(),
        Some("Delete session and sandbox")
    );
    assert_eq!(label_of(cx, "session-outcome-a").as_deref(), Some(UNASKED));
    assert_eq!(deletes(&mut fake), [], "nothing before the warned answer");
    test_support::keys(cx, "enter");
    test_support::settle(cx);
    assert!(!any_layer(cx), "Enter dismisses the question");
    assert_eq!(label_of(cx, "session-outcome-a").as_deref(), Some(UNASKED));
    assert_eq!(
        deletes(&mut fake),
        [],
        "Enter sends no whole-sandbox Delete"
    );

    choose_delete(cx, "session-menu-a");
    reply_unasked(&mut fake, cx);
    let at = test_support::center(cx, "prompt-confirm");
    test_support::click_again(cx, at);
    assert_eq!(
        deletes(&mut fake),
        [],
        "a double-click's second click sends no whole-sandbox Delete"
    );
    assert_eq!(
        asked_lines(cx),
        [SANDBOX_WHOLE_LINE, SANDBOX_NAMES],
        "and leaves the question up to be read"
    );
    test_support::click(cx, "prompt-confirm");
    let id = one_delete(&mut fake, "/api/sessions/a?delete_sandbox=true");
    fake.reply(id, 200, Some(json!({})));
    test_support::settle(cx);
    assert!(confirmed_gone(cx, "a"));
}

/// If the sandbox reconnects before the unasked reply, the user sees another session
/// question without the whole-sandbox warning. The row must explain the retry, and the
/// answer must guard the failed run shown at the retry even if another run fails later.
#[gpui::test]
fn early_reconnect_keeps_the_unasked_reason_and_guards_the_retry(cx: &mut TestAppContext) {
    let mut host = environment_host(Provider::Sandbox, connected());
    let running = session("a").agent_kind("antigravity-acp");
    let (mut fake, cx) = open(cx, &[(running, 0)], false, &host);
    let id = start_delete(&mut fake, cx);
    let run = "ab".repeat(16);
    let failed = session("a").failed_direct(&run);
    super::menu_tests::push(&mut fake, &["a"], &[(failed, 0)], cx);
    host.incarnation += 1;
    push_host(&mut fake, &host, cx);
    fake.reply_marked(
        id,
        409,
        vec![HelmMarker::EnvironmentUnasked],
        Some(json!(UNASKED)),
    );
    test_support::settle(cx);
    assert_eq!(asked_lines(cx), [SANDBOX_SESSION_LINE, SANDBOX_NAMES]);
    assert_eq!(label_of(cx, "session-outcome-a").as_deref(), Some(UNASKED));
    assert_eq!(deletes(&mut fake), []);

    let later = session("a").failed_direct(&"cd".repeat(16));
    super::menu_tests::push(&mut fake, &["a"], &[(later, 0)], cx);
    test_support::show_next_frame(cx);
    test_support::click(cx, "prompt-confirm");
    one_delete(
        &mut fake,
        &format!("/api/sessions/a?delete_environment_session=true&failed_run={run}"),
    );
}

/// A host push can reach the store before the previous frame's click. The old
/// click must authorize neither route. Only a fresh click may send a session Delete.
#[gpui::test]
fn reconnect_before_a_rows_answer_replaces_the_whole_container_offer(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Container, suspended_at(0));
    let (mut fake, cx) = open(cx, &[(session("a"), 0)], true, &host);
    deletes(&mut fake);
    choose_delete(cx, "session-menu-a");
    assert_eq!(asked_lines(cx), [CONTAINER_WHOLE_LINE, CONTAINER_NAMES]);
    super::environment_tests::reconnect_before_answer(Provider::Container, cx);
    assert_eq!(deletes(&mut fake), []);
    assert_eq!(asked_lines(cx), [CONTAINER_SESSION_LINE, CONTAINER_NAMES]);
    test_support::show_next_frame(cx);
    test_support::click(cx, "prompt-confirm");
    one_delete(&mut fake, "/api/sessions/a?delete_environment_session=true");
}

/// The helm can offer deletion while the registry still says connected.
/// A later connection invalidates that offer even without a disconnected frame.
#[gpui::test]
fn a_new_connection_replaces_the_headers_unasked_offer(cx: &mut TestAppContext) {
    let mut host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 0)], false, &host);
    deletes(&mut fake);
    test_support::click(cx, "session-header-delete");
    reply_unasked(&mut fake, cx);
    assert_eq!(asked_lines(cx), [SANDBOX_WHOLE_LINE, SANDBOX_NAMES]);
    host.incarnation += 1;
    push_host(&mut fake, &host, cx);
    assert_eq!(asked_lines(cx), [SANDBOX_SESSION_LINE, SANDBOX_NAMES]);
    assert_eq!(deletes(&mut fake), []);
    assert_eq!(label_of(cx, "session-outcome-a").as_deref(), Some(UNASKED));
    // The narrower question must still handle a second loss of connectivity.
    test_support::show_next_frame(cx);
    reply_unasked(&mut fake, cx);
    assert_eq!(asked_lines(cx), [SANDBOX_WHOLE_LINE, SANDBOX_NAMES]);
    assert_eq!(deletes(&mut fake), []);
}

/// The header's whole-sandbox question can arrive while the user waits for the session-lane reply. A fresh Enter
/// dismisses it without authorizing deletion of the sandbox. An explicit confirmation on a retry sends the whole
/// Delete, whose refusal still shows on the row and below the header.
#[gpui::test]
fn the_headers_unasked_delete_reopens_as_the_whole_sandbox_delete(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 0)], false, &host);
    deletes(&mut fake);
    assert_eq!(
        hover_help(cx, "session-header-delete"),
        Some(format!(
            "{SANDBOX_SESSION_HELP}, after you confirm ({DELETE_SESSION_SHORTCUT_NAME})\n\nThis action can stop background jobs even after the agent or shell exits."
        ))
    );
    test_support::click(cx, "session-header-delete");
    reply_unasked(&mut fake, cx);
    assert_eq!(asked_lines(cx), [SANDBOX_WHOLE_LINE, SANDBOX_NAMES]);
    test_support::keys(cx, "enter");
    test_support::settle(cx);
    assert!(!any_layer(cx), "Enter dismisses the question");
    assert_eq!(
        deletes(&mut fake),
        [],
        "Enter sends no whole-sandbox Delete"
    );

    test_support::click(cx, "session-header-delete");
    reply_unasked(&mut fake, cx);
    test_support::click(cx, "prompt-confirm");
    let id = one_delete(&mut fake, "/api/sessions/a?delete_sandbox=true");
    fake.reply(id, 409, Some(json!("Tensorlake refused the deletion")));
    test_support::settle(cx);
    assert!(!any_layer(cx), "the whole lane asks nothing more");
    assert_eq!(
        label_of(cx, "session-outcome-a").as_deref(),
        Some("Tensorlake refused the deletion")
    );
    assert_eq!(
        label_of(cx, "session-header-outcome-a").as_deref(),
        Some("Tensorlake refused the deletion")
    );
}

/// A completion must not open a dialog once the user has moved on (R-V4P1S), so an "unasked"
/// answer that arrives after a key press cannot ask; its words are then the only report and must stay. Specified: a
/// row's session-lane Delete answered, after a key press, 409 unasked opens nothing and leaves the helm's words on the
/// row.
#[gpui::test]
fn an_unasked_answer_after_the_user_moved_on_stays_on_the_row(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 0)], false, &host);
    deletes(&mut fake);
    choose_delete(cx, "session-menu-a");
    test_support::click(cx, "prompt-confirm");
    let id = one_delete(&mut fake, "/api/sessions/a?delete_environment_session=true");
    test_support::keys(cx, "escape");
    fake.reply_marked(
        id,
        409,
        vec![HelmMarker::EnvironmentUnasked],
        Some(json!(UNASKED)),
    );
    test_support::settle(cx);
    assert!(!any_layer(cx), "nothing opens behind the user's back");
    assert_eq!(label_of(cx, "session-outcome-a").as_deref(), Some(UNASKED));
}

/// Why this matters: the question can be confirmed after other work took the session, or after its environment began to
/// be deleted. Closing it without a word would look as if the Delete had been sent (R-08Z5Q).
///
/// Specified: confirmed while the session has other work in flight, Delete sends nothing and the row says it was not
/// started. Confirmed once the environment is being deleted, it sends nothing and the row gives that reason, since
/// trying again would not help.
#[gpui::test]
fn a_delete_confirmed_too_late_says_why_it_was_not_sent(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 0)], false, &host);
    deletes(&mut fake);
    choose_delete(cx, "session-menu-a");
    assert!(drawn(cx, "prompt"), "the premise: Delete asks");
    cx.update(|_, cx| super::bulk::hold("a", crate::operations::Work::Rename, cx))
        .expect("the premise: a was free");
    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    assert!(!any_layer(cx));
    assert!(deletes(&mut fake).is_empty());
    assert_eq!(
        label_of(cx, "session-outcome-a").as_deref(),
        Some("Delete: not started, another operation was in progress. Try again.")
    );
    cx.update(|_, cx| super::bulk::release("a", cx));
    test_support::settle(cx);

    choose_delete(cx, "session-menu-a");
    push_host(
        &mut fake,
        &environment_host(Provider::Sandbox, deleting(None)),
        cx,
    );
    assert!(drawn(cx, "prompt"), "the premise: the question stays open");
    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    assert!(deletes(&mut fake).is_empty());
    let reason = cx
        .update(|_, cx| super::environment::deleting_reason("a", cx))
        .expect("the premise: the sandbox is being deleted");
    assert_eq!(
        label_of(cx, "session-outcome-a"),
        Some(format!("Delete: {reason}"))
    );
}

// ---- Other answers -------------------------------------------------------------------------------------------------

/// Distinctive stand-in so a test can tell the helm's actual words from a canned message.
pub(super) const SLOW_DELETE: &str =
    "Still deleting this session. Check Notifications for failures.";

/// Leave a's session Delete on the wire so a test can send a push before the deadline reply.
fn start_delete(fake: &mut FakeHelm, cx: &mut VisualTestContext) -> u64 {
    assert!(deletes(fake).is_empty());
    choose_delete(cx, "session-menu-a");
    test_support::click(cx, "prompt-confirm");
    one_delete(fake, "/api/sessions/a?delete_environment_session=true")
}

/// The session key must be available for a new action even though the earlier Delete may still run.
pub(super) fn slow_delete(fake: &mut FakeHelm, cx: &mut VisualTestContext) {
    let id = start_delete(fake, cx);
    fake.reply(id, 504, Some(json!(SLOW_DELETE)));
    test_support::settle(cx);
    assert_eq!(in_flight(cx, "a"), None);
    assert_eq!(
        label_of(cx, "session-outcome-a").as_deref(),
        Some(SLOW_DELETE)
    );
}

/// Check the record as well as the three visible copies. The selected row uses the same ink for
/// failures and notices, so the words alone would miss a failure that happened to have no prefix.
pub(super) fn assert_slow_delete(cx: &mut VisualTestContext) {
    let line = cx
        .update(|_, cx| super::outcome::current_line("a", cx))
        .unwrap();
    assert_eq!(line.work, Work::EnvironmentDelete);
    assert_eq!(line.tone, Tone::Notice { host: 2 });
    for id in ["session-outcome-a", "session-header-outcome-a"] {
        assert_eq!(label_of(cx, id).as_deref(), Some(SLOW_DELETE), "{id}");
    }
    test_support::click(cx, "session-menu-a");
    assert_eq!(
        label_of(cx, "session-menu-outcome-a").as_deref(),
        Some(SLOW_DELETE)
    );
    test_support::keys(cx, "escape");
}

/// A failure would invite a second Delete while the first may still run. Keep the neutral line
/// through opening a menu, then discard it when the next Delete starts. An actual refusal stays red.
#[gpui::test]
fn a_504_at_the_bound_is_not_a_failure_but_a_refusal_shows(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 0)], false, &host);
    slow_delete(&mut fake, cx);
    assert_slow_delete(cx);
    let id = start_delete(&mut fake, cx);
    assert!(!drawn(cx, "session-outcome-a"));
    fake.reply(id, 409, Some(json!("busy, nothing was deleted")));
    test_support::settle(cx);
    assert_eq!(
        cx.update(|_, cx| super::outcome::current_line("a", cx))
            .unwrap()
            .tone,
        Tone::Danger
    );
    assert_eq!(
        label_of(cx, "session-outcome-a").as_deref(),
        Some("busy, nothing was deleted")
    );
}

/// A host change can start while Replace's question is open. Confirming then sends no Replace,
/// so the user still needs to know the earlier Delete may take this session away.
#[gpui::test]
fn a_replace_blocked_by_a_host_change_keeps_the_slow_delete(cx: &mut TestAppContext) {
    use crate::launcher::launch_tests::{HostChange, start_host_change};
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 0)], false, &host);
    slow_delete(&mut fake, cx);
    super::tests::choose_menu_item(cx, "session-menu-a", "session-menu-replace");
    start_host_change(cx, HostChange::Probe);
    assert!(cx.update(|_, cx| crate::hosts::host_change_in_flight(cx)));
    assert!(drawn(cx, "prompt-confirm"));
    test_support::click(cx, "prompt-confirm");
    test_support::settle(cx);
    assert!(super::environment_tests::pending(&mut fake).is_empty());
    assert_eq!(
        label_of(cx, "session-outcome-a"),
        Some(format!(
            "{SLOW_DELETE} · Replace: Wait for the host change to finish"
        ))
    );
    assert_eq!(
        cx.update(|_, cx| super::outcome::current_line("a", cx))
            .unwrap()
            .tone,
        Tone::Notice { host: 2 }
    );
}

/// A filter, a cut listing or a read failure can hide the session without deleting it.
/// Check the stored line while no row can draw it. Only a complete listing settles it here.
#[gpui::test]
fn a_slow_delete_waits_for_proof_the_session_is_gone(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Container, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 0)], false, &host);
    slow_delete(&mut fake, cx);
    let line =
        |cx: &mut VisualTestContext| cx.update(|_, cx| super::outcome::current_line("a", cx));
    let original = line(cx);
    push_failed_hosts_read(&mut fake, cx);
    assert_eq!(line(cx), original);
    fake.push(change(filtered(&[], 1, 0), &[], &["a"]));
    test_support::settle(cx);
    assert!(!drawn(cx, "session-row-a"));
    assert_eq!(line(cx), original);
    let mut failed = listing_meta(&[], 0, false);
    failed.availability = Availability::Unavailable {
        error: "listing failed".into(),
    };
    for meta in [failed, listing_meta(&[], 1, true)] {
        fake.push(change(meta, &[], &[]));
        test_support::settle(cx);
        assert_eq!(line(cx), original);
    }
    fake.push(change(listing_meta(&[], 0, false), &[], &[]));
    test_support::settle(cx);
    assert_eq!(line(cx), None);
}

/// A host push can beat the reply or follow it. Deleting or losing the host settles the
/// notice either way, even when the session is still listed. Suspension alone cannot settle Delete.
#[gpui::test]
fn a_slow_delete_yields_to_host_deletion_in_either_order(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Container, connected());
    for before in [false, true] {
        for gone in [false, true] {
            let (mut fake, cx) = open(cx, &[(session("a"), 0)], false, &host);
            let id = start_delete(&mut fake, cx);
            let reply = |fake: &mut FakeHelm, cx: &mut VisualTestContext| {
                fake.reply(id, 504, Some(json!(SLOW_DELETE)));
                test_support::settle(cx);
            };
            if !before {
                reply(&mut fake, cx);
                push_host(
                    &mut fake,
                    &environment_host(Provider::Container, suspended_at(0)),
                    cx,
                );
                assert_eq!(
                    label_of(cx, "session-outcome-a").as_deref(),
                    Some(SLOW_DELETE)
                );
            }
            if gone {
                push_host_gone(&mut fake, cx);
            } else {
                push_host(
                    &mut fake,
                    &environment_host(Provider::Container, deleting(None)),
                    cx,
                );
            }
            if before {
                reply(&mut fake, cx);
            }
            assert_eq!(
                cx.update(|_, cx| super::outcome::current_line("a", cx)),
                None,
                "before={before}, gone={gone}"
            );
        }
    }
}

/// A provider can confirm a container is gone before its retained sessions
/// disappear. Neither the slow Delete line nor a count of sessions that
/// stayed there should survive that push, even if the reply arrives later.
/// The separate warning about a checkout still needs attention.
#[gpui::test]
fn confirmed_absence_retires_delete_progress_in_either_order(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Container, connected());
    let mut retry = environment_host(
        Provider::Container,
        crate::hosts::tests::connecting(2, None),
    );
    let notice = "Farhelm left this session's checkout in place.";
    for before in [false, true] {
        for slow in [false, true] {
            let (mut fake, cx) = open(cx, &[(session("a"), 0), (session("b"), 0)], false, &host);
            let id = start_delete(&mut fake, cx);
            retry.environment.as_mut().unwrap().confirmed_missing = before;
            push_host(&mut fake, &retry, cx);
            if slow {
                fake.reply(id, 504, Some(json!(SLOW_DELETE)));
            } else {
                fake.reply(
                    id,
                    200,
                    Some(json!({"environment_remaining": 1, "notice": notice, "notice_id": 89})),
                );
            }
            test_support::settle(cx);
            if !before {
                if slow {
                    assert_eq!(
                        label_of(cx, "session-outcome-a").as_deref(),
                        Some(SLOW_DELETE)
                    );
                } else {
                    assert!(label_of(cx, KEPT_ID).is_some());
                }
                retry.environment.as_mut().unwrap().confirmed_missing = true;
                push_host(&mut fake, &retry, cx);
            }
            assert_eq!(
                cx.update(|_, cx| super::outcome::current_line("a", cx)),
                None
            );
            assert_eq!(label_of(cx, KEPT_ID), None);
            if !slow {
                assert_eq!(band_notices(cx), [notice]);
                dismiss_saved_notice(&mut fake, cx, 89);
            }
        }
    }
}

/// Reconnecting can bring back the same session. The old window's deadline notice must stay gone.
#[gpui::test]
fn a_reset_forgets_a_slow_delete(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let rows = [(session("a"), 0)];
    let (mut fake, cx) = open(cx, &rows, false, &host);
    slow_delete(&mut fake, cx);
    fake.break_channel();
    cx.run_until_parked();
    let mut snapshot = super::menu_tests::snapshot(&rows, false);
    snapshot.push(registry(&host));
    fake.connect(snapshot);
    test_support::settle(cx);
    assert!(drawn(cx, "session-row-a"));
    assert_eq!(
        cx.update(|_, cx| super::outcome::current_line("a", cx)),
        None
    );
}

/// A sandbox or container takes its sessions with it, and its deletion can take a while or wait for Retry, during which
/// they are still listed. Opening one by itself would put the user in a session that is about to go, whoever deleted it
/// (R-6B2BH). The open one stays, because closing it is not automatic selection's to do. Specified, for a deletion
/// under way and for a failed one: with a open in the sandbox beside b, also in it, and c on this machine, the oldest,
/// the sandbox's deletion leaves a open; once a is gone, c opens, and once c is gone too, nothing.
/// The same holds for a sandbox that stands on its own in Hosts, which no session owns.
#[gpui::test]
fn automatic_selection_skips_the_sessions_of_an_environment_being_deleted(cx: &mut TestAppContext) {
    let standalone = |state| crate::hosts::tests::host(2, "tensorlake", state);
    let own = |state| environment_host(Provider::Sandbox, state);
    /// Makes the sandbox in the given state.
    type Sandbox<'a> = &'a dyn Fn(HostStateView) -> HostView;
    let cases: [(Sandbox, Option<&str>); 3] = [
        (&own, None),
        (&own, Some("the provider refused")),
        (&standalone, None),
    ];
    for (sandbox, failure) in cases {
        let host = sandbox(connected());
        let c = session("c").host(1).host_name("this machine").created(50);
        let (mut fake, cx) = open(
            cx,
            &[(session("a"), 0), (session("b"), 0), (c, 0)],
            false,
            &host,
        );
        assert_eq!(selected(cx).as_deref(), Some("a"), "the premise: a is open");
        push_host(&mut fake, &sandbox(deleting(failure)), cx);
        assert_eq!(selected(cx).as_deref(), Some("a"), "the open one stays");
        fake.push(change(listing_meta(&["b", "c"], 2, false), &[], &["a"]));
        test_support::settle(cx);
        assert_eq!(selected(cx).as_deref(), Some("c"));
        fake.push(change(listing_meta(&["b"], 1, false), &[], &["c"]));
        test_support::settle(cx);
        assert_eq!(selected(cx), None, "b is all that is listed");
    }
}

/// An environment session's own Delete can time out while its sandbox stays connected, so the sandbox's state says
/// nothing (R-6B2BH). Specified: b's Delete is answered 504 while a is open; once a is gone, c opens, not the newer b.
/// b's next Delete is refused; once c is gone, b opens.
#[gpui::test]
fn a_timed_out_environment_delete_keeps_its_session_from_opening_by_itself(
    cx: &mut TestAppContext,
) {
    let host = environment_host(Provider::Sandbox, connected());
    let c = session("c").host(1).host_name("this machine").created(50);
    let (mut fake, cx) = open(
        cx,
        &[(session("a"), 0), (session("b"), 0), (c, 0)],
        false,
        &host,
    );
    let answer = |fake: &mut FakeHelm, cx: &mut VisualTestContext, status: u16| {
        deletes(fake);
        choose_delete(cx, "session-menu-b");
        test_support::click(cx, "prompt-confirm");
        let id = one_delete(fake, "/api/sessions/b?delete_environment_session=true");
        fake.reply(id, status, Some(json!("the sandbox did not answer")));
        test_support::settle(cx);
    };
    answer(&mut fake, cx, 504);
    fake.push(change(listing_meta(&["b", "c"], 2, false), &[], &["a"]));
    test_support::settle(cx);
    assert_eq!(selected(cx).as_deref(), Some("c"));
    answer(&mut fake, cx, 409);
    fake.push(change(listing_meta(&["b"], 1, false), &[], &["c"]));
    test_support::settle(cx);
    assert_eq!(selected(cx).as_deref(), Some("b"));
}

/// The old app treated a 404 as deleted: an earlier Delete, maybe another window's, sealed and destroyed the
/// environment, and a later Delete on the same environment without a count makes an earlier "stays" count untrue.
/// Specified: b's Delete with a count of 2 shows "The sandbox stays: 2 other sessions are in it"; a's Delete answered
/// 404 then shows no line on a's row, counts as this window's Delete, and takes the count away.
#[gpui::test]
fn a_404_counts_as_deleted_and_retires_the_count(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 0), (session("b"), 0)], false, &host);
    deletes(&mut fake);
    choose_delete(cx, "session-menu-b");
    test_support::click(cx, "prompt-confirm");
    let id = one_delete(&mut fake, "/api/sessions/b?delete_environment_session=true");
    fake.reply(id, 200, Some(json!({"environment_remaining": 2})));
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, KEPT_ID).as_deref(),
        Some("The sandbox stays: 2 other sessions are in it"),
        "the premise: a count shows"
    );

    choose_delete(cx, "session-menu-a");
    test_support::click(cx, "prompt-confirm");
    let id = one_delete(&mut fake, "/api/sessions/a?delete_environment_session=true");
    fake.reply(id, 404, Some(json!("no such session")));
    test_support::settle(cx);
    assert!(!drawn(cx, "session-outcome-a"));
    assert!(confirmed_gone(cx, "a"));
    assert!(!drawn(cx, BAND_ID), "the count is retired");
}

/// R-4S0RT: a session whose environment is being deleted has its actions unavailable, and the old question's answer
/// was disabled once that began. A question opened just before must not send a Delete into a destruction under way.
/// Specified: a's Delete question opened on a connected sandbox, answered after the sandbox is pushed as being deleted,
/// sends nothing.
#[gpui::test]
fn an_answer_after_the_environment_began_being_deleted_sends_nothing(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 0)], false, &host);
    deletes(&mut fake);
    choose_delete(cx, "session-menu-a");
    assert!(drawn(cx, "prompt"), "the premise: the question is open");
    push_host(
        &mut fake,
        &environment_host(Provider::Sandbox, deleting(None)),
        cx,
    );
    test_support::click(cx, "prompt-confirm");
    assert_eq!(deletes(&mut fake), [], "nothing was sent");
    assert_eq!(in_flight(cx, "a"), None);
}

// ---- The band's rules, without a window ------------------------------------------------------------------------------

/// The old `environment_band`: a count describes one environment only until something else happens to it, while a
/// notice must outlive every count and every other Delete (R-74JV4). Specified, by what the band shows (the count's
/// words, then the notices), starting from a plain Delete's notice "first": a count for host 2 joins it; a newer count
/// for host 2 with a notice "second" replaces the count and keeps both notices; a success on host 3 without a count
/// changes nothing; one on host 3 with a notice, and a plain Delete's notice, each add theirs and leave the count; a
/// success on host 2 without a count retires the count and keeps all four notices; another changes nothing, since no
/// count is left. The hosts read's retirement, and how the band draws the two, are the window tests'.
#[test]
fn the_band_keeps_a_count_until_its_environment_moves_on() {
    let shows = |band: &Shown| {
        (
            band.kept.as_ref().map(|kept| kept.words.clone()),
            band.notices
                .iter()
                .map(|notice| notice.text.raw().to_owned())
                .collect::<Vec<_>>(),
        )
    };
    let showing = |kept: Option<&str>, notices: &[&str]| {
        (
            kept.map(str::to_owned),
            notices
                .iter()
                .map(|notice| (*notice).to_owned())
                .collect::<Vec<_>>(),
        )
    };
    let reply = |notice: Option<&str>| farhelm_proto::SessionDeleteOutcome {
        notice: notice.map(str::to_owned),
        ..Default::default()
    };
    let mut band = Shown::default();
    band.notice(Default::default(), reply(Some("first")));
    band.environment_delete(2, Some("two stay".into()), Default::default(), reply(None));
    assert_eq!(shows(&band), showing(Some("two stay"), &["first"]));
    band.environment_delete(
        2,
        Some("one stays".into()),
        Default::default(),
        reply(Some("second")),
    );
    let newer = showing(Some("one stays"), &["first", "second"]);
    assert_eq!(shows(&band), newer);
    band.environment_delete(3, None, Default::default(), reply(None));
    assert_eq!(shows(&band), newer, "another host");
    band.environment_delete(3, None, Default::default(), reply(Some("third")));
    band.notice(Default::default(), reply(Some("fourth")));
    let all = ["first", "second", "third", "fourth"];
    assert_eq!(shows(&band), showing(Some("one stays"), &all));
    band.environment_delete(2, None, Default::default(), reply(None));
    assert_eq!(shows(&band), showing(None, &all));
    band.environment_delete(2, None, Default::default(), reply(None));
    assert_eq!(shows(&band), showing(None, &all), "no count left to retire");
}
