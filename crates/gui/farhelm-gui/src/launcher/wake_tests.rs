//! Deterministic window tests of an existing host's wake before launch. The fake's Resume reply and host pushes
//! can advance independently, and all budget and retry checks advance the GPUI clock.

use std::time::Duration;

use farhelm_helm_client::fake::{FakeCommand, FakeHelm};
use farhelm_proto::LifecycleDirection;
use farhelm_proto::ui_channel::{
    Collection, CollectionChanges, HelmMarker, HostStateView, HostView, KeyedEntry, WakeOutcome,
    WakeResult,
};
use gpui::{TestAppContext, VisualTestContext};
use serde_json::json;

use super::draft::Mode;
use super::environment_launch_tests::answer_except;
use super::launch_tests::{command_draft, creates};
use super::view_tests::{
    acme_agent, empty_custom_catalog, fixture_hosts, launcher_over, launcher_with_hosts, name_of,
    saved_custom_draft, shown_refusal,
};
use super::yolo_tests::{refuse_for_yolo, yolo_command_draft};
use crate::session_list::environment_tests::{changing, connected, suspended_at};
use crate::session_list::tests::{listing, preferences, session};
use crate::test_support::{advance, click, label, meta, settle};

const RESUME: &str = "/api/hosts/12/resume";

/// One real launcher on the pinned sandbox suspension, whose home is available before history can be read.
fn open(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext, HostView) {
    let hosts = fixture_hosts(&[0, 11]);
    let host: HostView = serde_json::from_value(hosts.entries[1].value.clone()).unwrap();
    assert_eq!(host.id, 12);
    assert!(matches!(host.state, HostStateView::Suspended { .. }));
    open_on(cx, host)
}

/// Use the same install and pending home folder across lifecycle phases, with no stored folder to take.
fn open_on(
    cx: &mut TestAppContext,
    host: HostView,
) -> (FakeHelm, &mut VisualTestContext, HostView) {
    let mut hosts = fixture_hosts(&[0, 11]);
    hosts.entries[1].value = serde_json::to_value(&host).unwrap();
    let mut draft = command_draft();
    draft.choose_host(host.id, "~".into());
    let (helm, cx) = launcher_with_hosts(cx, draft, hosts);
    (helm, cx, host)
}

/// Send an ordinary YOLO request to a connected environment. The folder is
/// already chosen so the initial press tests dispatch, independent of history.
fn yolo_dispatched(
    cx: &mut TestAppContext,
    mode: Mode,
    verified: bool,
) -> (FakeHelm, &mut VisualTestContext, HostView, FakeCommand) {
    let mut hosts = fixture_hosts(&[0, 11]);
    let mut host: HostView = serde_json::from_value(hosts.entries[1].value.clone()).unwrap();
    if !verified {
        host.identity = None;
    }
    assert_eq!(host.identity.is_some(), verified);
    host.state = connected_as(&host);
    hosts.entries[1].value = serde_json::to_value(&host).unwrap();
    let mut draft = yolo_command_draft();
    draft.mode = mode;
    draft.choose_host(host.id, "~".into());
    draft.edit_folder("/work".into());
    let (mut helm, cx) = launcher_with_hosts(cx, draft, hosts);
    assert_published_host(cx, &host);
    let first = press_yolo_create(&mut helm, cx, &host);
    (helm, cx, host, first)
}

/// Keep the registry identity and the connection identity consistent, including
/// the unverified fixture whose connection has no identity yet.
fn connected_as(host: &HostView) -> HostStateView {
    let mut state = connected();
    if let HostStateView::Connected { identity, .. } = &mut state {
        identity.clone_from(&host.identity);
    }
    state
}

/// Witness the exact host phase and installation in the GUI's store before
/// relying on a suspended, reconnected or retargeted fixture.
pub(super) fn assert_published_host(cx: &mut VisualTestContext, expected: &HostView) {
    cx.update(|_, cx| {
        let store = crate::session::current_store(cx).unwrap();
        let host = store
            .read(cx)
            .collections()
            .get::<HostView>(&HostView::key(expected.id))
            .unwrap();
        assert_eq!(host.identity, expected.identity);
        assert_eq!(host.incarnation, expected.incarnation);
        assert_eq!(host.state, expected.state);
    });
}

/// A new press requires its own permission even in a launcher that recovered
/// from an earlier question or a refused create.
fn press_yolo_create(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    host: &HostView,
) -> FakeCommand {
    click(cx, "launcher-launch");
    let sent = wake_commands(helm, cx);
    let [create] = &sent[..] else {
        panic!("one create expected, got {sent:?}")
    };
    assert_eq!(create.path, "/api/sessions");
    let body = create.body.as_ref().unwrap();
    assert_eq!(body["host"], host.id);
    assert_eq!(body["expected_incarnation"], host.incarnation);
    assert_eq!(body["cwd"], "/work");
    assert_eq!(body["command"]["yolo"], true);
    assert!(
        body.get("confirm_yolo")
            .is_none_or(|value| value == &json!(false))
    );
    create.clone()
}

/// Drive a one-off answer with a suspended target. Only a resumed connection
/// to the same verified installation may see the confirmation bit.
fn answer_yolo_during_suspension(cx: &mut TestAppContext, mode: Mode) {
    let (mut helm, cx, mut host, first) = yolo_dispatched(cx, mode, true);
    refuse_for_yolo(&mut helm, cx, first.id);
    assert_eq!(
        label(cx, "prompt-confirm").as_deref(),
        Some("Start YOLO session anyway"),
        "New and Clone both start independent sessions"
    );
    push(&mut helm, cx, &mut host, suspended_at(100));
    assert_published_host(cx, &host);
    assert!(matches!(host.state, HostStateView::Suspended { .. }));
    assert!(label(cx, "prompt-confirm").is_some());
    assert!(wake_commands(&mut helm, cx).is_empty());
    click(cx, "prompt-confirm");
    let sent = wake_commands(&mut helm, cx);
    let [resume] = &sent[..] else {
        panic!("one Resume expected, got {sent:?}")
    };
    assert_eq!(resume.path, RESUME);
    helm.reply(resume.id, 200, None);
    settle(cx);
    assert!(wake_commands(&mut helm, cx).is_empty());
    assert!(label(cx, "launch-wake").is_some());
    let connection = connected_as(&host);
    push(&mut helm, cx, &mut host, connection);
    assert_published_host(cx, &host);
    let sent = wake_commands(&mut helm, cx);
    let [create] = &sent[..] else {
        panic!("one resumed create expected, got {sent:?}")
    };
    assert_eq!(create.path, "/api/sessions");
    let body = create.body.as_ref().unwrap();
    assert_eq!(body["host"], host.id);
    assert_eq!(body["expected_incarnation"], host.incarnation);
    assert_eq!(body["cwd"], "/work");
    assert_eq!(body["command"], first.body.as_ref().unwrap()["command"]);
    assert_eq!(body["confirm_yolo"], true);

    helm.reply(
        create.id,
        409,
        Some(json!("Fixture refused the confirmed launch")),
    );
    settle(cx);
    assert!(label(cx, "prompt-confirm").is_none());
    let fresh = press_yolo_create(&mut helm, cx, &host);
    refuse_for_yolo(&mut helm, cx, fresh.id);
    assert!(label(cx, "prompt-confirm").is_some());
}

/// The host settings' own "start YOLO sessions without asking" command, which the permanent answer sends.
const STOP_ASKING: &str = "/api/hosts/12/yolo-without-asking";

/// Hold every step that can affect this retry, including the read that can return the form before
/// a create. Answer incidental reads (like launch history after reconnect) as usual.
fn retry_step(helm: &mut FakeHelm, cx: &mut VisualTestContext, path: &str) -> FakeCommand {
    let sent = answer_except(helm, cx, |command| {
        matches!(
            command.path.as_str(),
            RESUME | STOP_ASKING | "/api/inspect-resume-goal" | "/api/sessions"
        )
    });
    let [step]: [FakeCommand; 1] = sent
        .try_into()
        .unwrap_or_else(|sent| panic!("expected only {path}, got {sent:?}"));
    assert_eq!(step.path, path);
    step
}

/// Stop asking takes effect before the second goal inspection. If that read fails, the returned
/// launcher must report both the failure and the lasting change, even if the retry first woke the host.
#[gpui::test]
fn stop_asking_survives_a_failed_goal_recheck(cx: &mut TestAppContext) {
    use farhelm_proto::{LaunchHarness, LaunchPermission};
    const CHECK: &str = "/api/inspect-resume-goal";
    for wake in [false, true] {
        let mut app = cx.new_app();
        let mut hosts = fixture_hosts(&[0, 11]);
        let mut host: HostView = serde_json::from_value(hosts.entries[1].value.clone()).unwrap();
        host.state = connected_as(&host);
        hosts.entries[1].value = json!(host);
        let mut draft = super::draft::LaunchDraft::new(Some(host.id), "~".into(), None);
        let _ = draft.choose_harness(LaunchHarness::CodexDirect, None, None);
        draft.choose_permissions(Some(LaunchPermission::Yolo));
        draft.edit_folder("/work".into());
        draft.edit_conversation("thread".into());
        let (mut helm, cx) = launcher_with_hosts(&mut app, draft, hosts);
        assert_published_host(cx, &host);
        click(cx, "launcher-launch");
        let first = retry_step(&mut helm, cx, CHECK);
        let request = &first.body.unwrap()["request"];
        assert_eq!(request["conversation"], "thread");
        assert_eq!(request["launch"]["harness"], "codex-direct");
        assert_eq!(request["launch"]["permissions"], "yolo");
        let inactive = json!({
            "host": host.id, "identity": host.identity, "incarnation": host.incarnation, "entry_uuid": "entry",
            "inspection": {
                "thread_id": "thread", "goal": "inactive",
                "launch": {"kind": "agent", "selection": request["launch"],
                    "start": ["codex", "--no-daemon", "app-server", "--listen", "stdio://"], "resume": null}
            }
        });
        helm.reply(first.id, 200, Some(inactive));
        let create = retry_step(&mut helm, cx, "/api/sessions");
        refuse_for_yolo(&mut helm, cx, create.id);
        if wake {
            push(&mut helm, cx, &mut host, suspended_at(100));
            assert_published_host(cx, &host);
        }
        let permanent = "prompt-alternative-1";
        assert_eq!(
            label(cx, permanent).as_deref(),
            Some("Start, and don't ask again on this host")
        );
        click(cx, permanent);
        let write = retry_step(&mut helm, cx, STOP_ASKING);
        assert_eq!(write.body, Some(json!({"yolo_without_asking": true})));
        helm.reply(write.id, 200, Some(json!({})));
        if wake {
            let resume = retry_step(&mut helm, cx, RESUME);
            helm.reply(resume.id, 200, None);
            settle(cx);
            let connection = connected_as(&host);
            push(&mut helm, cx, &mut host, connection);
            assert_published_host(cx, &host);
        }
        let retry = retry_step(&mut helm, cx, CHECK);
        assert_eq!(retry.body.unwrap()["request"]["confirm_yolo"], true);
        helm.reply(retry.id, 409, Some(json!("Cannot inspect this thread")));
        settle(cx);
        assert!(wake_commands(&mut helm, cx).is_empty());
        assert!(
            shown_refusal(cx)
                .unwrap()
                .contains("Cannot inspect this thread")
        );
        assert!(name_of(cx, "launcher-yolo-setting-saved")
            .is_some_and(|words| words.contains("will now start YOLO sessions without asking.")));
    }
}

/// Drive the permanent answer, "Start, and don't ask again on this host", with a suspended target. It used to close
/// with "The launch changed" and do nothing, because it could start only a compiled request and a sleeping host has no
/// connection to compile one against, while the one-time answer beside it woke the host and launched (R-M95NG). The
/// setting lives on the helm, so the answer saves it first and only then wakes and launches (R-W3WBW).
fn answer_stop_asking_during_suspension(cx: &mut TestAppContext, mode: Mode) {
    let (mut helm, cx, mut host, first) = yolo_dispatched(cx, mode, true);
    refuse_for_yolo(&mut helm, cx, first.id);
    push(&mut helm, cx, &mut host, suspended_at(100));
    assert_published_host(cx, &host);
    assert!(matches!(host.state, HostStateView::Suspended { .. }));
    let permanent = "prompt-alternative-0";
    assert_eq!(
        label(cx, permanent).as_deref(),
        Some("Start, and don't ask again on this host"),
        "the premise: the permanent answer is up beside the suspended host"
    );
    click(cx, permanent);
    let sent = answer_except(&mut helm, cx, |command| {
        command.path == RESUME || command.path == "/api/sessions" || command.path == STOP_ASKING
    });
    let [write] = &sent[..] else {
        panic!("only the host setting's write expected before any wake, got {sent:?}")
    };
    assert_eq!(write.path, STOP_ASKING);
    assert_eq!(
        label(cx, "launcher-refusal"),
        None,
        "the answer did not close as a changed launch"
    );
    helm.reply(write.id, 200, Some(json!({})));
    settle(cx);
    let sent = wake_commands(&mut helm, cx);
    let [resume] = &sent[..] else {
        panic!("one Resume expected once the setting saved, got {sent:?}")
    };
    assert_eq!(resume.path, RESUME);
    helm.reply(resume.id, 200, None);
    settle(cx);
    assert!(wake_commands(&mut helm, cx).is_empty());
    let connection = connected_as(&host);
    push(&mut helm, cx, &mut host, connection);
    assert_published_host(cx, &host);
    let sent = wake_commands(&mut helm, cx);
    let [create] = &sent[..] else {
        panic!("one resumed create expected, got {sent:?}")
    };
    assert_eq!(create.path, "/api/sessions");
    let body = create.body.as_ref().unwrap();
    assert_eq!(body["host"], host.id);
    assert_eq!(body["expected_incarnation"], host.incarnation);
    assert_eq!(body["cwd"], "/work");
    assert_eq!(body["command"], first.body.as_ref().unwrap()["command"]);
    assert_eq!(body["confirm_yolo"], true);
}

/// R-M95NG: on a verified installation Stop asking carries through a wake as the one-time answer does. Specified for
/// New: the write goes first and alone, then one Resume, then one create with consent on the resumed connection.
#[gpui::test]
fn new_stop_asking_carries_through_wake(cx: &mut TestAppContext) {
    answer_stop_asking_during_suspension(cx, Mode::New);
}

/// Clone uses the same destination pipeline, so the permanent answer carries through its wake the same way.
#[gpui::test]
fn clone_stop_asking_carries_through_wake(cx: &mut TestAppContext) {
    answer_stop_asking_during_suspension(cx, Mode::Clone { source: "a".into() });
}

/// The launcher can refuse the launch itself once the answer's wake has worked. The host no longer asks before YOLO
/// launches by then, so the form has to say so beside the refusal (R-Y0FQK). Specified for a custom agent, which is
/// always YOLO, that is deleted while the host wakes.
#[gpui::test]
fn stop_asking_says_what_it_saved_when_the_launch_after_its_wake_is_refused(
    cx: &mut TestAppContext,
) {
    let agent = acme_agent();
    let mut hosts = fixture_hosts(&[0, 11]);
    let mut host: HostView = serde_json::from_value(hosts.entries[1].value.clone()).unwrap();
    host.state = connected_as(&host);
    hosts.entries[1].value = serde_json::to_value(&host).unwrap();
    let mut draft = saved_custom_draft();
    draft.choose_host(host.id, "~".into());
    draft.edit_folder("/work".into());
    let mut agents = empty_custom_catalog(farhelm_proto::ui_channel::Availability::Available);
    agents.meta = meta(&[&agent.id]);
    agents.entries = vec![KeyedEntry {
        key: agent.id.clone(),
        value: serde_json::to_value(&agent).unwrap(),
    }];
    let (mut helm, cx) = launcher_over(
        cx,
        draft,
        vec![
            listing(&["a"], &[session("a")]),
            hosts,
            preferences(&[], None),
            agents,
        ],
    );
    click(cx, "launcher-launch");
    let sent = wake_commands(&mut helm, cx);
    let [create] = &sent[..] else {
        panic!("one create expected, got {sent:?}")
    };
    refuse_for_yolo(&mut helm, cx, create.id);
    push(&mut helm, cx, &mut host, suspended_at(100));
    click(cx, "prompt-alternative-0");
    let sent = answer_except(&mut helm, cx, |command| {
        command.path == RESUME || command.path == "/api/sessions" || command.path == STOP_ASKING
    });
    let [write] = &sent[..] else {
        panic!("only the host setting's write expected before any wake, got {sent:?}")
    };
    assert_eq!(write.path, STOP_ASKING);
    helm.reply(write.id, 200, Some(json!({})));
    settle(cx);
    let sent = wake_commands(&mut helm, cx);
    let [resume] = &sent[..] else {
        panic!("one Resume expected once the setting saved, got {sent:?}")
    };
    assert_eq!(resume.path, RESUME);
    helm.reply(resume.id, 200, None);
    settle(cx);
    helm.push(CollectionChanges {
        collection: Collection::CustomAgents,
        meta: meta(&[]),
        upsert: Vec::new(),
        remove: vec![agent.id],
    });
    settle(cx);
    let connection = connected_as(&host);
    push(&mut helm, cx, &mut host, connection);
    assert!(
        wake_commands(&mut helm, cx).is_empty(),
        "nothing was launched"
    );
    let refusal = shown_refusal(cx).expect("the form came back with the reason");
    assert!(refusal.contains("custom agent"), "{refusal}");
    assert!(
        name_of(cx, "launcher-yolo-setting-saved")
            .is_some_and(|words| words.contains("without asking")),
        "the saved setting is reported beside the refusal"
    );
}

/// Press the permanent answer beside a suspended verified host, change the host with `change` (which returns the
/// state to publish) while the setting's write is out, then let the write succeed. The wake the press was shown is no longer the one the launcher would
/// make, so the answer must not wake anything: the setting is saved (the write already happened) and the launcher
/// says so and asks for a review, which R-Y0FQK requires whenever a saved setting is not followed by a launch.
///
/// This is the guard the permanent answer gained along with its ability to wake. Before it could wake, nothing it did
/// could reach a host the user had not seen; now only the reply's re-check of the shown launch stands between a
/// retargeted host row (or a host that reconnected on its own) and a Resume nobody asked for.
fn stop_asking_then_host_changes(
    cx: &mut TestAppContext,
    change: fn(&mut HostView) -> HostStateView,
) {
    let (mut helm, cx, mut host, first) = yolo_dispatched(cx, Mode::New, true);
    refuse_for_yolo(&mut helm, cx, first.id);
    push(&mut helm, cx, &mut host, suspended_at(100));
    assert_published_host(cx, &host);
    assert_eq!(
        label(cx, "prompt-alternative-0").as_deref(),
        Some("Start, and don't ask again on this host"),
        "the premise: the permanent answer is up beside the suspended host"
    );
    click(cx, "prompt-alternative-0");
    let sent = answer_except(&mut helm, cx, |command| {
        command.path == RESUME || command.path == "/api/sessions" || command.path == STOP_ASKING
    });
    let [write] = &sent[..] else {
        panic!("only the host setting's write expected before any wake, got {sent:?}")
    };
    assert_eq!(write.path, STOP_ASKING);
    let state = change(&mut host);
    push(&mut helm, cx, &mut host, state);
    assert_published_host(cx, &host);
    helm.reply(write.id, 200, Some(json!({})));
    settle(cx);
    advance(cx, Duration::from_secs(1));
    assert!(
        wake_commands(&mut helm, cx).is_empty(),
        "a host that changed after the press is neither woken nor launched on"
    );
    assert!(
        name_of(cx, "launcher-yolo-setting-saved").is_some_and(|words| words.contains(
            "will now start YOLO sessions without asking. Your session settings changed while saving, so review them before launching."
        )),
        "the saved setting is reported although nothing launched"
    );
}

/// A host row retargeted at a replacement installation while the write is out: the wake would reach an installation
/// the question never named (R-M95NG covers only the same installation). The answer's own target check catches this
/// before the shown launch is compared, so this pins the outcome rather than the snapshot; the reconnect case below is
/// the one only the snapshot catches.
#[gpui::test]
fn stop_asking_does_not_wake_a_replacement_installation(cx: &mut TestAppContext) {
    stop_asking_then_host_changes(cx, |host| {
        host.identity = Some("replacement-installation".into());
        host.state.clone()
    });
}

/// The host reconnects by itself while the write is out: the answer was shown against the sleeping host, and the new
/// connection has not been shown with it, so the answer covers neither a wake nor the new connection.
#[gpui::test]
fn stop_asking_does_not_follow_an_unseen_reconnect(cx: &mut TestAppContext) {
    stop_asking_then_host_changes(cx, |host| connected_as(host));
}

/// New keeps one confirmed dispatch through wake and releases it after the reply.
#[gpui::test]
fn new_keeps_one_yolo_confirmation_through_wake(cx: &mut TestAppContext) {
    answer_yolo_during_suspension(cx, Mode::New);
}

/// Clone uses the same destination pipeline. Its first press also has no permission
/// to bypass the destination host's confirmation.
#[gpui::test]
fn clone_keeps_one_yolo_confirmation_through_wake(cx: &mut TestAppContext) {
    answer_yolo_during_suspension(cx, Mode::Clone { source: "a".into() });
}

/// The refusal names the previous installation even if its registry row kept
/// the same ID. It cannot ask for confirmation on behalf of a replacement.
#[gpui::test]
fn a_yolo_refusal_from_an_earlier_installation_cannot_ask(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host, first) = yolo_dispatched(cx, Mode::New, true);
    host.identity = Some("replacement-installation".into());
    let connection = connected_as(&host);
    push(&mut helm, cx, &mut host, connection);
    assert_published_host(cx, &host);
    refuse_for_yolo(&mut helm, cx, first.id);
    assert!(label(cx, "prompt-confirm").is_none());
    assert!(
        shown_refusal(cx)
            .unwrap()
            .contains("verify that this is still the same host")
    );
    assert!(wake_commands(&mut helm, cx).is_empty());
    let fresh = press_yolo_create(&mut helm, cx, &host);
    refuse_for_yolo(&mut helm, cx, fresh.id);
    assert!(label(cx, "prompt-confirm").is_some());
}

/// An older supervisor can ask on its existing connection. The retry keeps that connection's token and the
/// original folder and applies permission once.
#[gpui::test]
fn an_unverified_installation_accepts_yolo_on_the_same_connection(cx: &mut TestAppContext) {
    let (mut helm, cx, host, first) = yolo_dispatched(cx, Mode::New, false);
    assert_ne!(host.incarnation, 0);
    refuse_for_yolo(&mut helm, cx, first.id);
    assert!(label(cx, "prompt-confirm").is_some());
    click(cx, "prompt-confirm");
    let sent = wake_commands(&mut helm, cx);
    let [retry] = &sent[..] else {
        panic!("one create expected, got {sent:?}");
    };
    assert_eq!(retry.path, first.path);
    let mut expected = first.body.unwrap();
    expected["confirm_yolo"] = json!(true);
    assert_eq!(retry.body.as_ref(), Some(&expected));
}

/// A sleeping identity-less host can wake from a fresh launch, but an earlier answer has no connection to follow.
#[gpui::test]
fn an_unverified_yolo_answer_cannot_wake_a_host(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host, first) = yolo_dispatched(cx, Mode::New, false);
    refuse_for_yolo(&mut helm, cx, first.id);
    assert!(label(cx, "prompt-confirm").is_some());
    push(&mut helm, cx, &mut host, suspended_at(100));
    assert_published_host(cx, &host);
    assert!(matches!(host.state, HostStateView::Suspended { .. }));
    click(cx, "prompt-confirm");
    assert!(wake_commands(&mut helm, cx).is_empty());
    assert!(
        shown_refusal(cx)
            .unwrap()
            .contains("verify that this is still the same host")
    );
}

/// The same registry entry can reconnect without gaining an identity. The old prompt cannot authorize that client.
#[gpui::test]
fn an_unverified_yolo_answer_cannot_follow_a_reconnect(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host, first) = yolo_dispatched(cx, Mode::New, false);
    refuse_for_yolo(&mut helm, cx, first.id);
    assert!(label(cx, "prompt-confirm").is_some());
    let previous = host.incarnation;
    let connection = connected_as(&host);
    push(&mut helm, cx, &mut host, connection);
    assert_published_host(cx, &host);
    assert!(host.identity.is_none());
    assert_ne!(host.incarnation, previous);
    click(cx, "prompt-confirm");
    assert!(wake_commands(&mut helm, cx).is_empty());
    assert!(shown_refusal(cx).is_some());
    let fresh = press_yolo_create(&mut helm, cx, &host);
    refuse_for_yolo(&mut helm, cx, fresh.id);
    assert!(label(cx, "prompt-confirm").is_some());
}

/// A replacement can be resumable while the old question is still visible.
/// The stale answer cannot send Resume even though an ordinary press could.
#[gpui::test]
fn a_stale_yolo_answer_cannot_wake_a_replacement_installation(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host, first) = yolo_dispatched(cx, Mode::New, true);
    refuse_for_yolo(&mut helm, cx, first.id);
    host.identity = Some("replacement-installation".into());
    push(&mut helm, cx, &mut host, suspended_at(100));
    assert_published_host(cx, &host);
    assert!(label(cx, "prompt-confirm").is_some());
    assert!(wake_commands(&mut helm, cx).is_empty());

    click(cx, "prompt-confirm");
    assert!(label(cx, "launch-wake").is_none());
    assert!(
        shown_refusal(cx)
            .unwrap()
            .contains("verify that this is still the same host")
    );
    assert!(wake_commands(&mut helm, cx).is_empty());
}

/// A wake already admitted for a specific installation cannot authorize the
/// fresh connection when its registry row now names a different one.
#[gpui::test]
fn replacing_the_installation_during_wake_retires_yolo_consent(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host, first) = yolo_dispatched(cx, Mode::New, true);
    refuse_for_yolo(&mut helm, cx, first.id);
    push(&mut helm, cx, &mut host, suspended_at(100));
    assert_published_host(cx, &host);
    assert!(label(cx, "prompt-confirm").is_some());
    click(cx, "prompt-confirm");
    let sent = wake_commands(&mut helm, cx);
    let [resume] = &sent[..] else {
        panic!("one Resume expected, got {sent:?}")
    };
    assert_eq!(resume.path, RESUME);
    helm.reply(resume.id, 200, None);
    settle(cx);
    assert!(label(cx, "launch-wake").is_some());

    host.identity = Some("replacement-installation".into());
    let connection = connected_as(&host);
    push(&mut helm, cx, &mut host, connection);
    assert_published_host(cx, &host);
    assert!(label(cx, "launch-wake").is_none());
    assert!(
        shown_refusal(cx)
            .unwrap()
            .contains("different machine or Farhelm setup")
    );
    assert!(wake_commands(&mut helm, cx).is_empty());
    let fresh = press_yolo_create(&mut helm, cx, &host);
    refuse_for_yolo(&mut helm, cx, fresh.id);
    assert!(label(cx, "prompt-confirm").is_some());
}

/// Open the source's Restart with or Replace with (`open`) on host 9, a connected environment of provider `kind`, with
/// an edit that makes the launch ready. Nothing has been pressed yet.
fn source_launcher<'a>(
    cx: &'a mut TestAppContext,
    kind: &str,
    route: &str,
    open: impl FnOnce(&mut gpui::Window, &mut gpui::App) -> bool,
) -> (FakeHelm, &'a mut VisualTestContext, HostView) {
    let mut hosts = fixture_hosts(&[0, 8]);
    let mut host: HostView = serde_json::from_value(hosts.entries[1].value.clone()).unwrap();
    host.kind = kind.into();
    assert!(host.identity.is_some());
    assert_eq!(host.id, 9);
    host.state = connected_as(&host);
    hosts.entries[1].value = serde_json::to_value(&host).unwrap();
    let (mut helm, cx) = super::entry_tests::window_on(cx, Some("a"), hosts, Vec::new());
    assert_published_host(cx, &host);
    assert!(cx.update(open), "the source launcher is available");
    settle(cx);
    super::folder_default_tests::edit_draft(cx, |draft| {
        draft.choose_effort(Some(farhelm_proto::LaunchEffort::Medium));
    });
    super::view_tests::answer_catalog(
        &mut helm,
        cx,
        Some(json!([{ "id": "gpt-5", "harness": "codex", "efforts": ["high", "medium"] }])),
    );
    let draft = super::view_tests::draft(cx);
    assert_eq!(draft.agent.model.as_deref(), Some("gpt-5"));
    assert_eq!(
        draft.agent_selection().unwrap().effort,
        Some(farhelm_proto::LaunchEffort::Medium.into()),
    );
    assert!(source_commands(&mut helm, cx, route).is_empty());
    assert!(label(cx, "launcher-source-warning").is_some());
    (helm, cx, host)
}

/// Dispatch the real source launch while its original destination is connected.
fn yolo_source_dispatched<'a>(
    cx: &'a mut TestAppContext,
    route: &str,
    open: impl FnOnce(&mut gpui::Window, &mut gpui::App) -> bool,
) -> (FakeHelm, &'a mut VisualTestContext, HostView, FakeCommand) {
    let (mut helm, cx, host) = source_launcher(cx, "tensorlake", route, open);
    click(cx, "launcher-launch");
    let sent = source_commands(&mut helm, cx, route);
    let [initial] = &sent[..] else {
        let refusal = shown_refusal(cx);
        let help = super::view_tests::launch_help(cx);
        panic!(
            "one source dispatch on {route} expected, got {sent:?}; refusal={refusal:?}; help={help:?}"
        );
    };
    assert_eq!(initial.path, route);
    (helm, cx, host, initial.clone())
}

const RESUME_SOURCE: &str = "/api/hosts/9/resume";

/// A stale answer must not even start the permanent host write. Watch it alongside both lifecycle
/// routes and ordinary creates so a mistaken change of operation can't look like a refusal.
fn yolo_operations(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> Vec<FakeCommand> {
    answer_except(helm, cx, |command| {
        command.path == "/api/sessions"
            || [
                "/resume",
                "/restart",
                "/replace",
                "/stop",
                "/yolo-without-asking",
            ]
            .iter()
            .any(|suffix| command.path.ends_with(suffix))
    })
}

/// Each stage needs the preceding reply. An early launch alongside Resume would bypass the wake guard.
fn only_operation(helm: &mut FakeHelm, cx: &mut VisualTestContext, path: &str) -> FakeCommand {
    let sent = yolo_operations(helm, cx);
    let [one]: [FakeCommand; 1] = sent.try_into().unwrap_or_else(|sent| {
        panic!(
            "expected only {path}, got {sent:?}, refusal {:?}",
            shown_refusal(cx)
        )
    });
    assert_eq!(one.path, path);
    one
}

/// Vary only which frame receives the click. Both paths have the same sleeping host in the store.
fn answer_on_sleep(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    host: &HostView,
    phase: &str,
    button: &'static str,
    shown: bool,
) {
    // Present the question before dispatch. Inline prompts ignore answers to a frame still being drawn.
    crate::test_support::show_next_frame(cx);
    assert!(label(cx, button).is_some());
    assert!(!name_of(cx, "launcher-launch").unwrap().contains(phase));
    if shown {
        publish_host(helm, cx, host);
        crate::test_support::show_next_frame(cx);
        assert!(name_of(cx, "launcher-launch").unwrap().contains(phase));
        click(cx, button);
    } else {
        click_across_change(cx, host, button);
        crate::test_support::show_next_frame(cx);
        assert_published_host(cx, host);
    }
}

/// Stopping the source is already part of Restart and Replace. Waking its host is a separate
/// consequence that must have been visible when the user answered, even for Stop asking.
#[gpui::test]
fn source_yolo_answers_wake_only_a_host_shown_asleep(cx: &mut TestAppContext) {
    for sleeping in sleeping_hosts() {
        for restart in [false, true] {
            for button in [
                "prompt-confirm",
                "prompt-alternative-0",
                "prompt-alternative-1",
            ] {
                for shown in [false, true] {
                    source_answer_on_sleep(
                        &mut cx.new_app(),
                        sleeping.clone(),
                        restart,
                        button,
                        shown,
                    );
                }
            }
        }
    }
}

/// Follow a shown wake through reconnection to check the answer survives the new incarnation.
/// For an unseen wake, the refreshed form must explain how to try the same operation again.
fn source_answer_on_sleep(
    cx: &mut TestAppContext,
    (kind, asleep, phase): (&str, HostStateView, &str),
    restart: bool,
    button: &'static str,
    shown: bool,
) {
    let (route, verb) = if restart {
        ("/api/sessions/a/restart", "\"Stop and restart\"")
    } else {
        ("/api/sessions/a/replace", "Replace")
    };
    let (mut helm, cx, mut host) = source_launcher(cx, kind, route, |window, cx| {
        if restart {
            super::entry::open_restart_with("a", window, cx)
        } else {
            super::entry::open_replace_with("a", window, cx)
        }
    });
    click(cx, "launcher-launch");
    let first = only_operation(&mut helm, cx, route);
    refuse_for_yolo(&mut helm, cx, first.id);
    host.state = asleep;
    answer_on_sleep(&mut helm, cx, &host, phase, button, shown);
    if !shown {
        assert!(yolo_operations(&mut helm, cx).is_empty());
        assert!(label(cx, "launcher-host-name").unwrap().ends_with(phase));
        let warning = shown_refusal(cx).unwrap();
        assert!(warning.ends_with(&format!("Launching would have woken the host. Review the current setup and press {verb} again.")), "{warning}");
        assert_eq!(
            super::view_tests::draft(cx).agent.permissions,
            Some(farhelm_proto::LaunchPermission::Yolo)
        );
        return;
    }
    if button == "prompt-alternative-1" {
        let write = only_operation(&mut helm, cx, "/api/hosts/9/yolo-without-asking");
        helm.reply(write.id, 200, Some(json!({})));
        settle(cx);
    }
    let resume = only_operation(&mut helm, cx, RESUME_SOURCE);
    helm.reply(resume.id, 200, None);
    settle(cx);
    assert!(yolo_operations(&mut helm, cx).is_empty());
    host.incarnation += 1;
    host.state = connected_as(&host);
    publish_host(&mut helm, cx, &host);
    let body = only_operation(&mut helm, cx, route).body.unwrap();
    let guarded = button == "prompt-alternative-0";
    assert_eq!(body["confirm_yolo"], !guarded, "{body}");
    let agent = if restart {
        &body["with"]
    } else {
        &body["with"]["launch"]
    };
    assert_eq!(
        agent["permissions"],
        if guarded { "guarded" } else { "yolo" },
        "{body}"
    );
}

/// While models are outstanding Guarded only edits the draft. In every launcher mode the edit
/// must cancel the pick, even when the sleeping host hasn't been drawn yet.
#[gpui::test]
fn guarded_cancels_a_waiting_template_without_waking(cx: &mut TestAppContext) {
    for sleeping in sleeping_hosts() {
        for mode in ["new", "clone", "restart", "replace"] {
            for shown in [false, true] {
                guarded_during_catalog_retry(&mut cx.new_app(), sleeping.clone(), mode, shown);
            }
        }
    }
}

/// Fail the initial catalog read so the user can launch, then hold the retry open across
/// the Guarded click. The late reply must not apply the template's Low effort over Medium.
fn guarded_during_catalog_retry(
    cx: &mut TestAppContext,
    (kind, asleep, phase): (&str, HostStateView, &str),
    mode: &str,
    shown: bool,
) {
    use farhelm_proto::{LaunchEffort, LaunchHarness, LaunchPermission};
    let (mut helm, cx) = super::replace_with_tests::window_with_marked_template(
        cx,
        session("a"),
        farhelm_proto::launcher::TemplateFields {
            effort: Some(Some(LaunchEffort::Low.into())),
            ..Default::default()
        },
    );
    let mut host: HostView =
        serde_json::from_value(fixture_hosts(&[0, 8]).entries[1].value.clone()).unwrap();
    host.kind = kind.into();
    host.state = connected_as(&host);
    publish_host(&mut helm, cx, &host);
    assert!(cx.update(|window, cx| match mode {
        "new" => super::entry::open_new(window, cx),
        "clone" => super::entry::open_clone("a", window, cx),
        "restart" => super::entry::open_restart_with("a", window, cx),
        "replace" => super::entry::open_replace_with("a", window, cx),
        _ => unreachable!(),
    }));
    settle(cx);
    super::folder_default_tests::edit_draft(cx, |draft| {
        if matches!(mode, "new" | "clone") {
            draft.choose_host(host.id, "~".into());
            draft.edit_folder("/work".into());
            let _ = draft.choose_harness(LaunchHarness::Codex, None, None);
            draft.choose_permissions(Some(LaunchPermission::Yolo));
        }
        draft.choose_effort(Some(LaunchEffort::Medium));
    });
    super::view_tests::answer_catalog(&mut helm, cx, None);
    click(cx, "launcher-launch");
    let route = match mode {
        "restart" => "/api/sessions/a/restart",
        "replace" => "/api/sessions/a/replace",
        _ => "/api/sessions",
    };
    let first = only_operation(&mut helm, cx, route);
    refuse_for_yolo(&mut helm, cx, first.id);
    super::view_tests::click_in_body(cx, "launcher-catalog-retry");
    crate::test_support::keys(cx, crate::actions::QUICK_LAUNCH_CHORD);
    let reads = answer_except(&mut helm, cx, |c| c.path.ends_with("launch-catalog"));
    let [catalog] = &reads[..] else {
        panic!("expected one retry, got {reads:?}")
    };
    assert!(
        super::view_tests::read(cx, |launcher, _, _| launcher.has_waiting_template()),
        "the template must be waiting for models on {kind} in {mode}"
    );
    host.state = asleep;
    answer_on_sleep(&mut helm, cx, &host, phase, "prompt-alternative-0", shown);
    assert_eq!(
        name_of(cx, "launcher-note").as_deref(),
        Some("Template not applied because you changed the setup."),
        "{kind} {mode} shown={shown}"
    );
    assert_eq!(
        super::view_tests::draft(cx).agent.permissions,
        Some(LaunchPermission::Guarded)
    );
    assert!(yolo_operations(&mut helm, cx).is_empty());
    helm.reply(catalog.id, 200, Some(json!([])));
    settle(cx);
    let draft = super::view_tests::draft(cx);
    assert_eq!(draft.agent.permissions, Some(LaunchPermission::Guarded));
    assert_eq!(draft.agent.effort, Some(LaunchEffort::Medium));
    assert!(yolo_operations(&mut helm, cx).is_empty());
}

/// Leave source lifecycle traffic unanswered while draining independent reads.
fn source_commands(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    route: &str,
) -> Vec<FakeCommand> {
    answer_except(helm, cx, |command| {
        command.path == route || command.path == RESUME_SOURCE
    })
}

/// Keep the same host list whether the change goes through the helm or straight into the store before redraw.
fn host_change(host: &HostView) -> CollectionChanges {
    CollectionChanges {
        collection: Collection::Hosts,
        meta: meta(&["1", &host.id.to_string()]),
        upsert: vec![KeyedEntry {
            key: HostView::key(host.id),
            value: serde_json::to_value(host).unwrap(),
        }],
        remove: Vec::new(),
    }
}

/// Settle the host push without presenting a frame. A key can already reach the new handler at this point.
fn publish_host(helm: &mut FakeHelm, cx: &mut VisualTestContext, host: &HostView) {
    helm.push(host_change(host));
    settle(cx);
    assert_published_host(cx, host);
}

/// End the source and its shell tab while the answered launch is still held.
/// Recomputing either source guard after wake would now dispatch different fields.
fn finish_source_during_wake(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    use farhelm_proto::{SessionStatus, ui_channel::SessionRow};
    let read_source = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            crate::session::current_store(cx)
                .unwrap()
                .read(cx)
                .collections()
                .get::<SessionRow>("a")
                .unwrap()
                .clone()
        })
    };
    let mut source = read_source(cx);
    assert_eq!(source.info.status, SessionStatus::Running);
    assert_eq!(source.info.tabs.len(), 1);
    source.info.status = SessionStatus::Exited { exit_code: Some(0) };
    source.info.tabs.clear();
    helm.push(CollectionChanges {
        collection: Collection::Sessions,
        meta: crate::session_list::tests::listing_meta(&["a", "b", "c", "d"], 5, false),
        upsert: vec![KeyedEntry {
            key: "a".into(),
            value: serde_json::to_value(source).unwrap(),
        }],
        remove: Vec::new(),
    });
    settle(cx);
    let current = read_source(cx);
    assert_eq!(
        current.info.status,
        SessionStatus::Exited { exit_code: Some(0) }
    );
    assert!(current.info.tabs.is_empty());
}

/// Restart and Replace keep the source permission the user actually saw,
/// with just the dispatch connection refreshed.
fn answer_yolo_for_source(
    cx: &mut TestAppContext,
    route: &str,
    open: impl FnOnce(&mut gpui::Window, &mut gpui::App) -> bool,
) {
    let (mut helm, cx, mut host, initial) = yolo_source_dispatched(cx, route, open);
    let mut expected = initial.body.clone().unwrap();
    assert_eq!(expected["confirm_yolo"], false);
    if route.ends_with("/replace") {
        assert_eq!(expected["only_if_nothing_alive"], false);
        assert_eq!(expected["only_if_agent_ended"], false);
        assert!(expected.get("refuse_if_tabs_open").is_none());
    } else {
        assert_eq!(expected["stop_if_running"], true);
        assert_eq!(expected["expected_incarnation"], host.incarnation);
    }
    refuse_for_yolo(&mut helm, cx, initial.id);
    host.state = suspended_at(100);
    publish_host(&mut helm, cx, &host);
    assert!(label(cx, "prompt-confirm").is_some());
    assert!(label(cx, "launcher-source-warning").is_some());
    click(cx, "prompt-confirm");
    let sent = source_commands(&mut helm, cx, route);
    let [resume] = &sent[..] else {
        panic!("one source Resume expected, got {sent:?}")
    };
    assert_eq!(resume.path, RESUME_SOURCE);
    helm.reply(resume.id, 200, None);
    settle(cx);
    assert!(source_commands(&mut helm, cx, route).is_empty());
    finish_source_during_wake(&mut helm, cx);
    assert!(label(cx, "launch-wake").is_some());

    host.incarnation += 1;
    host.state = connected_as(&host);
    publish_host(&mut helm, cx, &host);
    let sent = source_commands(&mut helm, cx, route);
    let [confirmed] = &sent[..] else {
        panic!("one confirmed source request expected, got {sent:?}")
    };
    assert_eq!(confirmed.path, route);
    expected["confirm_yolo"] = json!(true);
    if let Some(create) = expected
        .get_mut("with")
        .filter(|with| with.get("cwd").is_some())
    {
        create["expected_incarnation"] = json!(host.incarnation);
    } else {
        expected["expected_incarnation"] = json!(host.incarnation);
    }
    assert_eq!(confirmed.body.as_ref(), Some(&expected));
}

/// The refusal of a source operation must use the install recorded at
/// dispatch, even when the row retargeted while the operation was out.
fn source_refusal_after_retarget(
    cx: &mut TestAppContext,
    route: &str,
    open: impl FnOnce(&mut gpui::Window, &mut gpui::App) -> bool,
) {
    let (mut helm, cx, mut host, initial) = yolo_source_dispatched(cx, route, open);
    host.identity = Some("replacement-installation".into());
    host.incarnation += 1;
    host.state = connected_as(&host);
    publish_host(&mut helm, cx, &host);
    refuse_for_yolo(&mut helm, cx, initial.id);
    assert!(label(cx, "prompt-confirm").is_none());
    assert!(
        shown_refusal(cx)
            .unwrap()
            .contains("verify that this is still the same host")
    );
    assert!(source_commands(&mut helm, cx, route).is_empty());
}

/// Replace with cannot mistake the currently registered host for its original target.
#[gpui::test]
fn a_replace_with_yolo_refusal_cannot_authorize_a_replacement_installation(
    cx: &mut TestAppContext,
) {
    source_refusal_after_retarget(cx, "/api/sessions/a/replace", |window, cx| {
        super::entry::open_replace_with("a", window, cx)
    });
}

/// Restart with's source key alone cannot authorize a different installation.
#[gpui::test]
fn a_restart_with_yolo_refusal_cannot_authorize_a_replacement_installation(
    cx: &mut TestAppContext,
) {
    source_refusal_after_retarget(cx, "/api/sessions/a/restart", |window, cx| {
        super::entry::open_restart_with("a", window, cx)
    });
}

/// Replace with carries both answers across wake, for the same folder and source.
#[gpui::test]
fn replace_with_carries_yolo_and_source_guards_through_wake(cx: &mut TestAppContext) {
    answer_yolo_for_source(cx, "/api/sessions/a/replace", |window, cx| {
        super::entry::open_replace_with("a", window, cx)
    });
}

/// Restart with may wake before spending its one-time permission to stop a working source.
#[gpui::test]
fn restart_with_carries_yolo_and_stop_consent_through_wake(cx: &mut TestAppContext) {
    answer_yolo_for_source(cx, "/api/sessions/a/restart", |window, cx| {
        super::entry::open_restart_with("a", window, cx)
    });
}

/// How a press reaches the main action before the user has seen that its host went to sleep.
#[derive(Clone, Copy, Debug)]
enum UnseenPress {
    /// A click on the button drawn while the host was connected, before any redraw.
    OldButton,
    /// Enter on the focused button. GPUI draws the changed launcher before it hands over the key, so the button is
    /// already the new one, but no frame with it has been on screen.
    DrawnOnly,
    /// A click whose button went down before the host slept and came up once the launcher showed it asleep.
    HeldClick,
}

/// Put `host` in the store without a frame in between. A push from the fake helm settles, which redraws the launcher,
/// and a click then never reaches the old button.
fn replace_host_before_redraw(host: &HostView, cx: &mut gpui::App) {
    use farhelm_helm_client::collections::decode_changes;

    let store = crate::session::current_store(cx).unwrap();
    let changes = decode_changes(host_change(host)).unwrap();
    store.update(cx, |store, cx| store.apply(&changes, cx));
}

/// Send the click to the listener the user saw. A normal fake helm push would have replaced it before dispatch.
fn click_across_change(cx: &mut VisualTestContext, host: &HostView, button: &'static str) {
    let at = crate::test_support::center(cx, button);
    cx.update(|window, cx| {
        replace_host_before_redraw(host, cx);
        crate::test_support::click_before_redraw(at, window, cx);
    });
}

/// Dispatch the press across a change to the selected host. In the held case, presentation happens between
/// mouse-down and release, so the release handler alone can't tell what the user saw at mouse-down.
fn press_across_change(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    host: &HostView,
    unseen: UnseenPress,
) {
    match unseen {
        UnseenPress::OldButton => click_across_change(cx, host, "launcher-launch"),
        UnseenPress::DrawnOnly => {
            publish_host(helm, cx, host);
            cx.simulate_keystrokes("enter");
        }
        UnseenPress::HeldClick => {
            use gpui::{Modifiers, MouseButton};
            let at = crate::test_support::center(cx, "launcher-launch");
            cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
            publish_host(helm, cx, host);
            crate::test_support::show_next_frame(cx);
            let at = crate::test_support::nudge_held_pointer(cx, at);
            assert!(
                crate::test_support::bounds(cx, "launcher-launch").contains(&at),
                "release still hits Launch after the phase appears"
            );
            cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
            settle(cx);
        }
    }
}

/// Waking a sandbox starts its charges, so a press aimed at a connected host must not wake one that fell asleep just
/// before it (R-XRNS6), and the user must be told of the sleep before the press that does wake it.
///
/// Specified, for a ready launch in the mode `open` opens on a connected host of provider `kind`: the host turns to
/// `asleep` and the `unseen` press sends neither a Resume nor a launch on `route`. The main action's name and the held
/// Host field then carry `phase`. The next press sends one Resume, and no launch yet.
fn a_press_wakes_only_a_host_shown_asleep(
    cx: &mut TestAppContext,
    (kind, asleep, phase): (&str, HostStateView, &str),
    unseen: UnseenPress,
    route: &str,
    open: impl FnOnce(&mut gpui::Window, &mut gpui::App) -> bool,
) {
    let (mut helm, cx, mut host) = source_launcher(cx, kind, route, open);
    super::replace_with_tests::tab_to_chip(cx, "launcher-launch");
    crate::test_support::show_next_frame(cx);
    assert_eq!(shown_refusal(cx), None, "the launch is ready");
    let name = name_of(cx, "launcher-launch").unwrap();
    assert!(!name.contains(phase), "{name}");

    host.state = asleep;
    press_across_change(&mut helm, cx, &host, unseen);
    let sent = source_commands(&mut helm, cx, route);
    assert!(sent.is_empty(), "{kind} {unseen:?}: {sent:?}");
    assert_published_host(cx, &host);

    let name = name_of(cx, "launcher-launch").unwrap();
    assert!(name.contains(phase), "{name}");
    let held = label(cx, "launcher-host-name").expect("the Host field is held");
    assert!(held.ends_with(phase), "{held}");
    crate::test_support::keys(cx, "enter");
    let sent = source_commands(&mut helm, cx, route);
    let [resume] = &sent[..] else {
        panic!("one Resume expected, got {sent:?}")
    };
    assert_eq!(resume.path, RESUME_SOURCE);
}

/// Open a ready launch on the selectable sandbox. An edited folder bypasses the separate default-folder
/// presentation check, which would otherwise mask a missing wake check. Settle history before the first press.
fn selectable_host(
    cx: &mut TestAppContext,
    mut draft: super::draft::LaunchDraft,
    edited: bool,
) -> (FakeHelm, &mut VisualTestContext, HostView) {
    let mut hosts = fixture_hosts(&[0, 11]);
    let mut host: HostView = serde_json::from_value(hosts.entries[1].value.clone()).unwrap();
    host.name = "farhelm-sess-k7q2-owned-very-long-sandbox-name-abcd".into();
    host.state = connected_as(&host);
    hosts.entries[1].value = json!(host);
    draft.choose_host(host.id, "~".into());
    if edited {
        draft.edit_folder("/work".into());
    }
    let (mut helm, cx) = launcher_with_hosts(cx, draft, hosts);
    assert!(wake_commands(&mut helm, cx).is_empty());
    assert_published_host(cx, &host);
    assert!(label(cx, "launcher-host").is_some());
    super::replace_with_tests::tab_to_chip(cx, "launcher-launch");
    crate::test_support::show_next_frame(cx);
    assert_eq!(shown_refusal(cx), None);
    let name = name_of(cx, "launcher-launch").unwrap();
    assert!(
        name.contains(&host.name) && !name.contains("Suspended"),
        "{name}"
    );
    (helm, cx, host)
}

/// R-MQ2SJ. A press aimed at a connected host only reveals its suspension. The next press can wake
/// and create in the same folder. Use real glyph widths so the long host name can crowd the phase out
/// of the picker, and check that the user sees it whole beside Launch. The held click also exercises
/// the default folder because the default's own check can see the new frame by the time the button comes up.
#[test]
fn new_and_clone_wake_only_a_host_shown_asleep() {
    use crate::test_support::{keys, show_next_frame};
    super::view_tests::with_real_text_system(|cx| {
        for mode in [Mode::New, Mode::Clone { source: "a".into() }] {
            for (unseen, edited) in [
                (UnseenPress::OldButton, true),
                (UnseenPress::DrawnOnly, true),
                (UnseenPress::HeldClick, true),
                (UnseenPress::HeldClick, false),
            ] {
                let mut app = cx.new_app();
                let mut draft = command_draft();
                draft.mode = mode.clone();
                let (mut helm, cx, mut host) = selectable_host(&mut app, draft, edited);
                let before = super::view_tests::draft(cx);
                assert_eq!(before.folder_is_the_default(), !edited);
                assert_eq!(before.folder.value(), if edited { "/work" } else { "~" });
                host.state = suspended_at(100);
                press_across_change(&mut helm, cx, &host, unseen);
                let sent = wake_commands(&mut helm, cx);
                assert!(sent.is_empty(), "{mode:?} {unseen:?} {edited}: {sent:?}");
                assert_published_host(cx, &host);
                show_next_frame(cx);
                assert!(wake_commands(&mut helm, cx).is_empty());
                let after = super::view_tests::draft(cx);
                assert_eq!(after.host, Some(host.id));
                assert_eq!(after.mode, mode);
                assert_eq!(after.command, before.command);
                assert_eq!(after.folder, before.folder);
                let name = name_of(cx, "launcher-launch").unwrap();
                assert!(
                    name.contains(&host.name) && name.contains("(Suspended)"),
                    "{name}"
                );
                assert!(super::view_tests::paints_words_whole(
                    cx,
                    "launcher-wake-phase",
                    "Suspended"
                ));

                // Holding Enter through the redraw must not supply the second press.
                super::replace_with_tests::tab_to_chip(cx, "launcher-launch");
                crate::test_support::press(cx, "enter", true);
                assert!(wake_commands(&mut helm, cx).is_empty());
                if matches!(unseen, UnseenPress::DrawnOnly) {
                    keys(cx, "enter");
                } else {
                    click(cx, "launcher-launch");
                }
                let sent = wake_commands(&mut helm, cx);
                let [resume] = &sent[..] else {
                    panic!("one Resume expected, got {sent:?}")
                };
                assert_eq!(resume.path, RESUME);
                helm.reply(resume.id, 200, None);
                settle(cx);
                assert!(wake_commands(&mut helm, cx).is_empty());
                let connection = connected_as(&host);
                push(&mut helm, cx, &mut host, connection);
                assert_published_host(cx, &host);
                let sent = wake_commands(&mut helm, cx);
                let [create] = &sent[..] else {
                    panic!("one create expected, got {sent:?}")
                };
                assert_eq!(create.path, "/api/sessions");
                let body = create.body.as_ref().unwrap();
                assert_eq!(body["host"], host.id);
                assert_eq!(body["expected_incarnation"], host.incarnation);
                assert_eq!(body["cwd"], before.folder.value().as_str());
            }
        }
    });
}

/// A read can keep an accepted launch, but never a press aimed at an unseen wake.
/// Superseding a previously accepted launch must also explain why it won't arrive.
#[gpui::test]
fn a_stale_press_cannot_wait_for_the_setup_read(cx: &mut TestAppContext) {
    use super::view_tests::{GROK, answer_read, grok_read};

    for accepted_first in [false, true] {
        let mut app = cx.new_app();
        let (mut helm, cx, mut host) =
            selectable_host(&mut app, super::yolo_tests::yolo_codex_draft(), true);
        click(cx, GROK);
        let read = grok_read(&mut helm, cx);
        if accepted_first {
            click(cx, "launcher-launch");
            assert!(helm.commands().is_empty());
            assert_eq!(shown_refusal(cx), None);
        }
        host.state = suspended_at(100);
        click_across_change(cx, &host, "launcher-launch");
        answer_read(&mut helm, cx, read, Some(true));
        assert_published_host(cx, &host);
        crate::test_support::show_next_frame(cx);
        assert!(wake_commands(&mut helm, cx).is_empty());
        assert_eq!(
            name_of(cx, "launcher-wake-phase").as_deref(),
            Some("Host: Suspended")
        );
        assert_eq!(shown_refusal(cx).as_deref(), accepted_first.then_some(
            "Not launched. Launching would have woken the host. Review the current setup and press Launch again."
        ));
        press(&mut helm, cx);
    }
}

/// Waking a host hides the draft before the create request even exists. Quitting then would
/// lose the first message, so the exit question must already count it as pending.
#[gpui::test]
fn a_wake_holds_the_first_message_for_the_exit_warning(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host) = selectable_host(cx, super::launch_tests::agent_draft(), true);
    super::launch_tests::type_prompt(cx, "work after waking");
    push(&mut helm, cx, &mut host, suspended_at(100));
    crate::test_support::show_next_frame(cx);
    press(&mut helm, cx);
    let loss = cx.update(|_, cx| super::launch::exit_loss(cx));
    assert_eq!((loss.open(), loss.pending()), (0, 1));
}

/// A wake check must leave a ready, connected launch a single click away. The first command
/// creates on the original connection, with no Resume or second press.
#[gpui::test]
fn an_awake_host_needs_one_press(cx: &mut TestAppContext) {
    let (mut helm, cx, host) = selectable_host(cx, command_draft(), true);
    click(cx, "launcher-launch");
    let sent = wake_commands(&mut helm, cx);
    let [create] = &sent[..] else {
        panic!("one create expected, got {sent:?}")
    };
    assert_eq!(create.path, "/api/sessions");
    assert_eq!(
        create.body.as_ref().unwrap()["expected_incarnation"],
        host.incarnation
    );
}

/// A suspended row can keep the same name and phase across replacement. An unbound typed folder is
/// still valid, but the old button can't authorize waking the new installation.
#[gpui::test]
fn a_shown_wake_does_not_cover_a_replacement_installation(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host) = selectable_host(cx, command_draft(), true);
    push(&mut helm, cx, &mut host, suspended_at(100));
    crate::test_support::show_next_frame(cx);
    assert!(
        name_of(cx, "launcher-launch")
            .unwrap()
            .contains("(Suspended)")
    );
    host.identity = Some("replacement-installation".into());
    click_across_change(cx, &host, "launcher-launch");
    assert!(wake_commands(&mut helm, cx).is_empty());
    assert_published_host(cx, &host);
    assert_eq!(shown_refusal(cx), None);
    press(&mut helm, cx);
}

/// The last presented frame wins. Seeing a wake once can't authorize another suspension after
/// a visible reconnect, even if both suspensions are on the same installation.
#[gpui::test]
fn a_connected_frame_retires_the_previous_wake(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host) = selectable_host(cx, command_draft(), true);
    push(&mut helm, cx, &mut host, suspended_at(100));
    crate::test_support::show_next_frame(cx);
    assert!(
        name_of(cx, "launcher-launch")
            .unwrap()
            .contains("(Suspended)")
    );
    let connection = connected_as(&host);
    push(&mut helm, cx, &mut host, connection);
    assert!(wake_commands(&mut helm, cx).is_empty());
    crate::test_support::show_next_frame(cx);
    assert!(
        !name_of(cx, "launcher-launch")
            .unwrap()
            .contains("Suspended")
    );
    host.state = suspended_at(200);
    click_across_change(cx, &host, "launcher-launch");
    assert!(wake_commands(&mut helm, cx).is_empty());
    assert_published_host(cx, &host);
    press(&mut helm, cx);
}

/// Both answers can launch directly, bypassing the footer. Neither a one-time YOLO answer nor
/// switching to Guarded can also approve a suspension that happened under the old button.
/// Use a plain folder so the checkout allocation check can't mask an unintended wake.
#[gpui::test]
fn a_yolo_answer_cannot_wake_a_host_shown_connected(cx: &mut TestAppContext) {
    for (button, words) in [
        ("prompt-confirm", "Start YOLO session anyway"),
        ("prompt-alternative-0", "Start guarded session instead"),
    ] {
        let mut app = cx.new_app();
        let (mut helm, cx, mut host) =
            selectable_host(&mut app, super::yolo_tests::yolo_codex_draft(), true);
        click(cx, "launcher-launch");
        let sent = wake_commands(&mut helm, cx);
        let [create] = &sent[..] else {
            panic!("one create expected, got {sent:?}")
        };
        assert_eq!(create.path, "/api/sessions");
        refuse_for_yolo(&mut helm, cx, create.id);
        crate::test_support::show_next_frame(cx);
        assert_eq!(name_of(cx, button).as_deref(), Some(words));
        assert_published_host(cx, &host);
        host.state = suspended_at(100);
        click_across_change(cx, &host, button);
        crate::test_support::show_next_frame(cx);
        assert!(wake_commands(&mut helm, cx).is_empty(), "{button}");
        assert_published_host(cx, &host);
        assert_eq!(super::view_tests::draft(cx).folder.value(), "/work");
        assert!(
            name_of(cx, "launcher-launch")
                .unwrap()
                .contains("(Suspended)")
        );
    }
}

/// The two kinds of host a launch can wake, with the words each sleeps under. A container is stopped, never suspended
/// (R-0H0EZ).
fn sleeping_hosts() -> [(&'static str, HostStateView, &'static str); 2] {
    [
        ("tensorlake", suspended_at(100), "(Suspended)"),
        ("podman", stopped_container(None).state, "(Stopped)"),
    ]
}

/// Restart with takes its host's name from the session, which doesn't know that the host sleeps, so the name must add it.
/// Specified by [`a_press_wakes_only_a_host_shown_asleep`], for a sandbox and a container, by click and by Enter.
#[gpui::test]
fn restart_with_wakes_only_a_host_shown_asleep(cx: &mut TestAppContext) {
    for sleeping in sleeping_hosts() {
        for unseen in [
            UnseenPress::OldButton,
            UnseenPress::DrawnOnly,
            UnseenPress::HeldClick,
        ] {
            a_press_wakes_only_a_host_shown_asleep(
                &mut cx.new_app(),
                sleeping.clone(),
                unseen,
                "/api/sessions/a/restart",
                |window, cx| super::entry::open_restart_with("a", window, cx),
            );
        }
    }
}

/// [`restart_with_wakes_only_a_host_shown_asleep`] for Replace with, which would also end the old session.
#[gpui::test]
fn replace_with_wakes_only_a_host_shown_asleep(cx: &mut TestAppContext) {
    for sleeping in sleeping_hosts() {
        for unseen in [
            UnseenPress::OldButton,
            UnseenPress::DrawnOnly,
            UnseenPress::HeldClick,
        ] {
            a_press_wakes_only_a_host_shown_asleep(
                &mut cx.new_app(),
                sleeping.clone(),
                unseen,
                "/api/sessions/a/replace",
                |window, cx| super::entry::open_replace_with("a", window, cx),
            );
        }
    }
}

/// Either side of the Folder list can face the editor. Check the anchor itself so
/// the test covers both placements regardless of the space below this window's field.
#[test]
fn a_wrapped_host_keeps_folder_suggestions_clear_of_the_input_and_warning() {
    use super::view_tests::{Field, click_in_body, focused};
    use crate::test_support::{bounds, select_all_text};

    super::view_tests::with_real_text_system(|cx| {
        let (mut helm, cx, mut host) = selectable_host(cx, command_draft(), true);
        host.name = "Nightly builds for the staging cluster on the west coast".into();
        publish_host(&mut helm, cx, &host);
        click_in_body(cx, "launcher-folder");
        assert!(focused(cx, Field::Folder));
        select_all_text(cx);
        cx.simulate_input("relative");
        settle(cx);
        let address = bounds(cx, "launcher-address");
        let input = bounds(cx, "launcher-folder-row");
        assert!(address.size.height > input.size.height + gpui::px(10.));
        let anchor = bounds(cx, "launcher-folder-warning-anchor");
        let list = bounds(cx, "launcher-folder-list");
        assert!(
            anchor.top() <= input.top() && anchor.bottom() > address.bottom(),
            "anchor {anchor:?} must span {input:?} and the warning below {address:?}"
        );
        assert!(!list.intersects(&input));
    });
}

/// The default local label just fits on one line. Letting it wrap would push
/// the launcher controls down even on machines with no remote hosts.
#[test]
fn the_local_host_label_keeps_the_address_on_one_line() {
    super::view_tests::with_real_text_system(|cx| {
        let mut hosts = fixture_hosts(&[0]);
        hosts.entries[0].value["name"] = json!(crate::hosts::identity::LOCAL_NAME);
        let (_helm, cx) = launcher_with_hosts(cx, command_draft(), hosts);
        assert_eq!(
            name_of(cx, "launcher-host").as_deref(),
            Some("Host: Local (this machine)")
        );
        assert_eq!(
            crate::test_support::bounds(cx, "launcher-address")
                .size
                .height,
            gpui::px(34.)
        );
    });
}

/// The accessible name includes the phase even when the button clips it. Measure the closed picker with real
/// glyph widths, using names that fit on their own but need another line for the phase.
/// For the alias case, set both `name` and `alias` in the fixture (R-SD8RV).
fn check_closed_host_picker(mode: Mode) {
    use crate::test_support::bounds;

    super::view_tests::with_real_text_system(|cx| {
        let mut app = cx.new_app();
        let mut draft = command_draft();
        draft.mode = mode;
        let (mut helm, cx, mut host) = selectable_host(&mut app, draft, true);
        host.name = "box".into();
        host.alias = None;
        publish_host(&mut helm, cx, &host);
        assert_eq!(name_of(cx, "launcher-host").as_deref(), Some("Host: box"));
        assert_eq!(bounds(cx, "launcher-address").size.height, gpui::px(34.));
        for (kind, sleeping, phase) in sleeping_hosts() {
            host.kind = kind.into();
            for (name, aliased) in [("build-west-1", false), ("Nightly west", true)] {
                host.name = name.into();
                host.alias = aliased.then(|| name.to_owned());
                host.state = connected_as(&host);
                publish_host(&mut helm, cx, &host);
                assert_eq!(name_of(cx, "launcher-host"), Some(format!("Host: {name}")));
                let awake = bounds(cx, "launcher-host");
                assert_eq!(
                    bounds(cx, "launcher-address").size.height,
                    gpui::px(34.),
                    "{name} must fit before adding the phase"
                );
                host.state = sleeping.clone();
                publish_host(&mut helm, cx, &host);
                assert_eq!(
                    name_of(cx, "launcher-host"),
                    Some(format!("Host: {name} {phase}"))
                );
                let button = bounds(cx, "launcher-host");
                let address = bounds(cx, "launcher-address");
                assert!(
                    button.size.height > awake.size.height,
                    "{name} {phase} needs another line: {awake:?}, {button:?}"
                );
                assert!(
                    button.top() >= address.top() && button.bottom() <= address.bottom(),
                    "{name} {phase}: {button:?} in {address:?}"
                );
            }
        }
    });
}

/// New must show that Launch will wake the host even after a long name or alias, and keep a short name on one line.
#[test]
fn new_wraps_the_host_picker_to_show_the_phase() {
    check_closed_host_picker(Mode::New);
}

/// Clone also lets the user pick a different host. The same wake warning must fit without making short rows taller.
#[test]
fn clone_wraps_the_host_picker_to_show_the_phase() {
    check_closed_host_picker(Mode::Clone { source: "a".into() });
}

/// The generated name of a session's own sandbox nearly fills the Host field, and the phase comes after it. Cut off
/// there, the words that say the host sleeps are not on screen, although the accessible names carry them, and the next
/// press wakes a sandbox that seems awake (R-XRNS6). Whether they fit depends on real glyph widths (R-VE9DD).
///
/// Specified, in Restart with and Replace with, for a sandbox name of the generated form: while its host is connected
/// the field is as high as it needs; once the host is suspended the name and phase take more lines, all inside the
/// address box.
#[test]
fn a_long_host_name_leaves_its_phase_on_screen() {
    use crate::test_support::bounds;
    use farhelm_proto::ui_channel::SessionRow;

    super::view_tests::with_real_text_system(|cx| {
        for (route, restart) in [
            ("/api/sessions/a/restart", true),
            ("/api/sessions/a/replace", false),
        ] {
            let mut app = cx.new_app();
            let (mut helm, cx, mut host) =
                source_launcher(&mut app, "tensorlake", route, |window, cx| {
                    if restart {
                        super::entry::open_restart_with("a", window, cx)
                    } else {
                        super::entry::open_replace_with("a", window, cx)
                    }
                });
            let mut row = cx.update(|_, cx| {
                let store = crate::session::current_store(cx).unwrap();
                let row = store.read(cx).collections().get::<SessionRow>("a");
                row.unwrap().clone()
            });
            row.host_name = "farhelm-sess-k7q2-owned-abcd".into();
            host.name = row.host_name.clone();
            helm.push(CollectionChanges {
                collection: Collection::Sessions,
                meta: crate::session_list::tests::listing_meta(&["a", "b", "c", "d"], 5, false),
                upsert: vec![KeyedEntry {
                    key: "a".into(),
                    value: serde_json::to_value(row).unwrap(),
                }],
                remove: Vec::new(),
            });
            publish_host(&mut helm, cx, &host);
            let awake = bounds(cx, "launcher-host-held");
            host.state = suspended_at(100);
            publish_host(&mut helm, cx, &host);
            assert_eq!(
                label(cx, "launcher-host-name").as_deref(),
                Some("farhelm-sess-k7q2-owned-abcd (Suspended)"),
                "the premise"
            );
            let asleep = bounds(cx, "launcher-host-held");
            assert!(
                asleep.size.height > awake.size.height,
                "{route}: the phase gets a line of its own: {awake:?}, {asleep:?}"
            );
            let address = bounds(cx, "launcher-address");
            assert!(
                asleep.top() >= address.top() && asleep.bottom() <= address.bottom(),
                "{route}: {asleep:?} in {address:?}"
            );
        }
    });
}

/// Scrolling down in Restart with… or Replace with… can move the top host field
/// out of view while a sandbox or container goes to sleep. Pin the same
/// `Host: Suspended` / `Host: Stopped` label beside the footer button that New
/// and Clone show beside Launch so a sleeping host stays visible before a click
/// wakes it.
#[test]
fn restart_and_replace_pin_the_sleeping_phase_in_the_footer() {
    super::view_tests::with_real_text_system(|cx| {
        for (route, restart) in [
            ("/api/sessions/a/restart", true),
            ("/api/sessions/a/replace", false),
        ] {
            for (kind, sleeping, words) in [
                ("tensorlake", suspended_at(100), "Suspended"),
                ("podman", stopped_container(None).state, "Stopped"),
            ] {
                let mut app = cx.new_app();
                let (mut helm, cx, mut host) =
                    source_launcher(&mut app, kind, route, |window, cx| {
                        if restart {
                            super::entry::open_restart_with("a", window, cx)
                        } else {
                            super::entry::open_replace_with("a", window, cx)
                        }
                    });
                assert_eq!(
                    name_of(cx, "launcher-wake-phase"),
                    None,
                    "{route} {kind}: connected host shows no wake label"
                );
                host.state = sleeping;
                publish_host(&mut helm, cx, &host);
                assert_eq!(
                    name_of(cx, "launcher-wake-phase").as_deref(),
                    Some(format!("Host: {words}").as_str()),
                    "{route} {kind}"
                );
                assert!(
                    super::view_tests::paints_words_whole(cx, "launcher-wake-phase", words),
                    "{route} {kind}: footer wake label must paint whole"
                );
            }
        }
    });
}

/// The launch must send Resume alone, hide the form, and keep the destination held while it waits.
fn press(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> FakeCommand {
    click(cx, "launcher-launch");
    let sent = wake_commands(helm, cx);
    let [resume] = &sent[..] else {
        panic!("one Resume expected, got {sent:?}")
    };
    assert_eq!(resume.path, RESUME);
    assert!(label(cx, "launcher-launch").is_none());
    assert!(label(cx, "launch-wake").is_some());
    assert!(cx.update(|_, cx| crate::hosts::launch_in_flight(cx)));
    assert!(cx.update(|_, cx| super::launch::host_lifecycle_refusal(12, cx).is_some()));
    resume.clone()
}

/// Preserve the order of any lifecycle or create commands the test will answer explicitly.
fn wake_commands(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> Vec<FakeCommand> {
    answer_except(helm, cx, |command| {
        command.path == RESUME || command.path == "/api/sessions"
    })
}

/// Push the actual host row, preserving the installation and replacing its connection only when it reconnects.
pub(crate) fn push(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    host: &mut HostView,
    state: HostStateView,
) {
    push_host(helm, host, state);
    settle(cx);
}

/// Share the host update with screenshot fixtures, which settle via their own frame loop.
pub(crate) fn push_host(helm: &mut FakeHelm, host: &mut HostView, state: HostStateView) {
    if matches!(state, HostStateView::Connected { .. }) {
        host.incarnation += 1;
    }
    host.state = state;
    helm.push(host_change(host));
}

/// A visible New press on the home folder uses that folder on the fresh connection. The accepted Resume can
/// arrive first, so the form stays hidden and the capsule describes the wake until a create is possible.
#[gpui::test]
fn a_wake_uses_the_fresh_connection_and_the_unsuffixed_host_name(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host) = open(cx);
    assert!(super::view_tests::draft(cx).folder_default_waiting());
    assert!(label(cx, "launcher-launch").unwrap().contains('~'));
    let resume = press(&mut helm, cx);
    assert!(label(cx, "launch-wake").unwrap().starts_with("Resuming "));
    helm.reply(resume.id, 200, None);
    settle(cx);
    assert!(wake_commands(&mut helm, cx).is_empty());
    assert!(label(cx, "launcher-launch").is_none());
    assert!(label(cx, "launch-wake").is_some());

    push(&mut helm, cx, &mut host, connected());
    // A history reply must never get to choose a different folder for this press.
    let sent = answer_except(&mut helm, cx, |command| {
        command.path == "/api/sessions" || command.path == "/api/launch-history?host=12"
    });
    let [create] = &sent[..] else {
        panic!("one create expected, got {sent:?}")
    };
    assert_eq!(create.path, "/api/sessions");
    let body = create.body.as_ref().unwrap();
    assert_eq!(body["host"], host.id);
    assert_eq!(body["expected_incarnation"], host.incarnation);
    assert_eq!(body["cwd"], "~");
    advance(cx, Duration::from_secs(2));
    let words = label(cx, "launch-progress").expect("the slow-create pill");
    assert!(words.contains("host12"), "{words}");
    assert!(!words.contains("Suspended"), "{words}");
    assert!(label(cx, "launch-wake").is_none());
    helm.reply(create.id, 409, Some(json!("The test refused the create")));
    settle(cx);
}

/// The bounded reply can precede Resuming on the channel. The preparation stays visible through both phases, and
/// the provider's prolonged Resume does not spend the sixty seconds allowed for reconnection.
#[gpui::test]
fn a_504_before_the_provider_phase_keeps_the_launch_preparing(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host) = open(cx);
    let resume = press(&mut helm, cx);
    helm.reply(resume.id, 504, Some(json!("The resume carries on")));
    settle(cx);
    assert!(wake_commands(&mut helm, cx).is_empty());
    assert!(label(cx, "launch-wake").is_some());
    push(
        &mut helm,
        cx,
        &mut host,
        changing(LifecycleDirection::Resuming),
    );
    advance(cx, Duration::from_secs(75));
    assert!(wake_commands(&mut helm, cx).is_empty());
    assert!(label(cx, "launch-wake").is_some());
    push(&mut helm, cx, &mut host, connected());
    let sent = creates(&mut helm, cx);
    assert_eq!(
        sent.len(),
        1,
        "the accepted Resume's phase preserved the budget"
    );
    helm.reply(sent[0].id, 409, Some(json!("The test refused the create")));
    settle(cx);
}

/// A suspension stored before a busy Resume is stale. Retry each second while it still shows. Re-suspension
/// with a new observation must abandon the original launch before its minute runs out.
#[gpui::test]
fn a_busy_wake_retries_then_fails_on_a_new_suspension(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host) = open(cx);
    let resume = press(&mut helm, cx);
    let initial = host.state.clone();
    helm.reply_marked(
        resume.id,
        409,
        vec![HelmMarker::HostBusy],
        Some(json!("The host is busy")),
    );
    settle(cx);
    push(&mut helm, cx, &mut host, initial);
    assert!(wake_commands(&mut helm, cx).is_empty());
    advance(cx, Duration::from_millis(999));
    assert!(wake_commands(&mut helm, cx).is_empty(), "no early retry");
    advance(cx, Duration::from_millis(1));
    let retry = wake_commands(&mut helm, cx);
    assert_eq!(retry.len(), 1);
    assert_eq!(retry[0].path, RESUME);
    helm.reply(retry[0].id, 200, None);
    settle(cx);
    let HostStateView::Suspended { observed_at, .. } = host.state else {
        panic!("starting suspension")
    };
    push(&mut helm, cx, &mut host, suspended_at(observed_at + 1));
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some(
            "Not launched. The host was suspended again while it was waking; resume it and launch again"
        ),
    );
    assert!(wake_commands(&mut helm, cx).is_empty());
    assert!(label(cx, "launch-wake").is_none());
}

/// Provider work pauses the deadline. A host that then stays Connecting gives the draft back after one minute.
#[gpui::test]
fn a_folder_wake_releases_the_draft_after_the_connection_deadline(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host) = open(cx);
    let resume = press(&mut helm, cx);
    helm.reply(resume.id, 200, None);
    let resuming = changing(LifecycleDirection::Resuming);
    push(&mut helm, cx, &mut host, resuming);
    advance(cx, Duration::from_secs(60));
    let connecting = crate::hosts::tests::connecting(1, None);
    push(&mut helm, cx, &mut host, connecting);
    advance(cx, Duration::from_secs(59));
    assert!(label(cx, "launch-wake").is_some());
    advance(cx, Duration::from_secs(1));
    let reason =
        "The host resumed but did not connect within 60 seconds; try again when it connects";
    assert_eq!(
        shown_refusal(cx).unwrap(),
        format!("Not launched. {reason}")
    );
    assert!(label(cx, "launch-wake").is_none());
    assert!(wake_commands(&mut helm, cx).is_empty());
}

/// What a launch says when the host it woke cannot be launched on: the same words for every such state.
const NEEDS_YOU: &str = "Not launched. This host isn't ready and may need your attention. \
    Open Hosts to see why, then try again.";

/// A state a woken host can come up in when the Farhelm in it is older than this helm. It was suspended through an
/// update of Farhelm here, which is the ordinary way to meet one of these states.
fn version_skew() -> HostStateView {
    HostStateView::VersionSkew {
        peer_protocol: 7,
        peer_build: "0.39.0".into(),
        our_protocol: 8,
        our_build: "0.40.0".into(),
        remediation: "Update the host to this helm's build".into(),
        other_manager: None,
    }
}

/// Every state in which a woken host is there but takes no launch.
fn not_ready_states() -> [HostStateView; 8] {
    [
        HostStateView::SignInNeeded,
        version_skew(),
        HostStateView::IdentityMismatch {
            recorded: "installation-1".into(),
            reported: "installation-2".into(),
        },
        HostStateView::IdentityUnverified {
            recorded: "installation-1".into(),
        },
        HostStateView::Duplicate {
            twin: 1,
            identity: "installation-1".into(),
        },
        HostStateView::OwnedElsewhere {
            suspending_observed_at: None,
            host_identity: "installation-1".into(),
            owner: farhelm_proto::HelmOwnerRefusal {
                tag: "cd34".into(),
                owner_revision: "owner-1".into(),
                connected: true,
                last_connected_at: 42,
            },
        },
        HostStateView::Retired {
            reason: "the connection worker stopped".into(),
        },
        HostStateView::Deleting { failure: None },
    ]
}

/// Why this matters: a woken host can turn out to need a sign-in, an update or a decision about its identity, and the
/// launch used to say to wait for it to reconnect, which seldom helps there (R-0GZCQ, R-7H7DZ). Specified: for each
/// state in which a woken host takes no launch, the push that brings it after an accepted Resume gives the draft back
/// at once with the one sentence that points to Hosts, and sends no create.
#[gpui::test]
fn a_woken_host_that_needs_the_user_points_to_hosts(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host) = open(cx);
    for (round, state) in not_ready_states().into_iter().enumerate() {
        push(&mut helm, cx, &mut host, suspended_at(round as i64));
        let resume = press(&mut helm, cx);
        helm.reply(resume.id, 200, None);
        settle(cx);
        assert!(label(cx, "launch-wake").is_some(), "the premise: {state:?}");
        push(&mut helm, cx, &mut host, state.clone());
        assert_eq!(shown_refusal(cx).as_deref(), Some(NEEDS_YOU), "{state:?}");
        assert!(label(cx, "launch-wake").is_none(), "{state:?}");
        assert!(
            label(cx, "launcher-launch").is_some(),
            "{state:?}: the draft"
        );
        assert!(wake_commands(&mut helm, cx).is_empty(), "{state:?}");
    }
}

/// Why this matters: the push and the Resume's reply travel separately, and the reply decides whether this launch goes
/// on, so a host that came up needing the user before the reply must be neither reported early nor forgotten.
/// Specified: a version mismatch pushed while the Resume is unanswered leaves the launch preparing; the accepting
/// reply then gives the draft back with the sentence that points to Hosts, with no create sent.
#[gpui::test]
fn a_host_that_needs_the_user_before_the_resume_reply_is_reported_with_it(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host) = open(cx);
    let resume = press(&mut helm, cx);
    push(&mut helm, cx, &mut host, version_skew());
    assert!(label(cx, "launch-wake").is_some(), "the reply decides");
    helm.reply(resume.id, 200, None);
    settle(cx);
    assert_eq!(shown_refusal(cx).as_deref(), Some(NEEDS_YOU));
    assert!(label(cx, "launch-wake").is_none());
    assert!(wake_commands(&mut helm, cx).is_empty());
}

/// Keep `resume` waiting nine seconds, then answer that another operation holds the host. The wait is the point: an
/// immediate answer spends no time, so a launch that wrongly gave the time back on a busy answer would look the same.
fn answer_busy_after_nine_seconds(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    resume: &FakeCommand,
) {
    advance(cx, Duration::from_secs(9));
    helm.reply_marked(
        resume.id,
        409,
        vec![HelmMarker::HostBusy],
        Some(json!("The host is busy")),
    );
    settle(cx);
}

/// Spend ten seconds on a host that stays busy: its late answer, and the second until the launch asks again. Returns
/// the Resume it then sends.
fn busy_for_ten_seconds(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    resume: &FakeCommand,
) -> FakeCommand {
    answer_busy_after_nine_seconds(helm, cx, resume);
    advance(cx, Duration::from_secs(1));
    let sent = wake_commands(helm, cx);
    let [retry] = &sent[..] else {
        panic!("one retry expected, got {sent:?}")
    };
    assert_eq!(retry.path, RESUME);
    retry.clone()
}

/// R-H7CQF: a launch must not wait without end for a host that another operation holds, because the launcher stays
/// hidden meanwhile and the draft with it. Specified: a host that takes nine seconds to answer each Resume, always that
/// it is busy, is asked six times; after the sixth answer, 59 seconds in, the launch still waits, and one second later
/// the launcher returns saying that the host stayed busy for a minute, with no seventh Resume and no create.
#[gpui::test]
fn a_host_that_stays_busy_ends_the_launch_after_a_minute(cx: &mut TestAppContext) {
    let (mut helm, cx, _host) = open(cx);
    let mut resume = press(&mut helm, cx);
    for _ in 0..5 {
        resume = busy_for_ten_seconds(&mut helm, cx, &resume);
    }
    answer_busy_after_nine_seconds(&mut helm, cx, &resume);
    assert!(
        label(cx, "launch-wake").is_some(),
        "59 seconds in, the launch still waits"
    );
    advance(cx, Duration::from_secs(1));
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some(
            "Not launched. This host stayed busy for 60 seconds. Try again once the other action finishes."
        ),
    );
    assert!(label(cx, "launch-wake").is_none());
    assert!(
        wake_commands(&mut helm, cx).is_empty(),
        "neither a seventh Resume nor a create"
    );
}

/// R-VQZWW: busy retries and the connection share one minute, and an accepted Resume pauses it. Counting that wait would
/// give up on a host that is waking as asked, and starting a fresh minute on acceptance would let the launch count
/// almost two. Specified: 50 seconds of busy answers, then a Resume accepted 19 seconds after it was sent (the helm
/// answers within 20, R-XZHA5), leave ten seconds for the connection: with the host connecting, the launch waits nine
/// seconds more and gives up at the tenth.
#[gpui::test]
fn waiting_on_an_accepted_resume_does_not_spend_the_busy_minute(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host) = open(cx);
    let mut resume = press(&mut helm, cx);
    for _ in 0..5 {
        resume = busy_for_ten_seconds(&mut helm, cx, &resume);
    }
    advance(cx, Duration::from_secs(19));
    helm.reply(resume.id, 200, None);
    settle(cx);
    let connecting = crate::hosts::tests::connecting(1, None);
    push(&mut helm, cx, &mut host, connecting);
    advance(cx, Duration::from_secs(9));
    assert!(
        label(cx, "launch-wake").is_some(),
        "the accepted Resume's 19 seconds were not counted"
    );
    advance(cx, Duration::from_secs(1));
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some(
            "Not launched. The host resumed but did not connect within 60 seconds; try again when it connects"
        ),
        "the 50 busy seconds stayed spent"
    );
    assert!(label(cx, "launch-wake").is_none());
    assert!(wake_commands(&mut helm, cx).is_empty());
}

/// An ordinary Resume refusal is preparation failure. Matching a status or busy-looking prose alone would retry
/// the wrong rejection and could subsequently launch an unwanted session.
/// Hosts must learn that the wake ended when the launcher releases its slot.
/// No further host operation should be needed to retire the Update warning.
#[gpui::test]
fn a_wake_refusal_reveals_the_draft_without_a_create(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host) = open(cx);
    let resume = press(&mut helm, cx);
    // The channel can publish a changed row before sending the explanation in the reply.
    push(&mut helm, cx, &mut host, suspended_at(0));
    assert!(label(cx, "launch-wake").is_some());
    let update_line = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            let lines = crate::hosts::setup::panel_lines(cx);
            assert_eq!(lines.len(), 1);
            lines[0].accessible_name().to_string()
        })
    };
    cx.update(|window, cx| {
        crate::hosts::update::start_all(&[1], crate::focus::Mark::take(cx), window, cx)
    });
    settle(cx);
    assert_eq!(
        update_line(cx),
        format!("Update all: {}", crate::hosts::LAUNCH_IN_FLIGHT)
    );
    helm.reply(resume.id, 409, Some(json!("The host is busy")));
    settle(cx);
    assert_eq!(
        update_line(cx),
        "Update all: didn't start because a session was launching. Try again."
    );
    assert!(
        answer_except(&mut helm, cx, |cmd| cmd.path.starts_with("/api/hosts")
            || cmd.path == "/api/sessions")
        .is_empty()
    );
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Not launched. Resuming the host failed: The host is busy"),
    );
    advance(cx, Duration::from_secs(1));
    assert!(wake_commands(&mut helm, cx).is_empty());
    assert!(label(cx, "launch-wake").is_none());
    assert!(cx.update(|_, cx| !crate::hosts::launch_in_flight(cx)));
}

/// Resume can finish after its reply bound, with Connecting and new suspension timestamps already published
/// by the time the provider diagnosis reaches the window.
#[gpui::test]
fn a_late_resume_failure_keeps_the_provider_diagnosis(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host) = open(cx);
    let resume = press(&mut helm, cx);
    helm.reply(resume.id, 504, Some(json!("The resume carries on")));
    settle(cx);
    push(
        &mut helm,
        cx,
        &mut host,
        changing(LifecycleDirection::Resuming),
    );
    push(
        &mut helm,
        cx,
        &mut host,
        crate::hosts::tests::connecting(1, None),
    );
    assert!(label(cx, "launch-wake").is_some());
    push(
        &mut helm,
        cx,
        &mut host,
        HostStateView::Suspended {
            observed_at: 900,
            suspended_by_farhelm_at: None,
            suspend_cause: farhelm_proto::SuspendCause::Unknown,
            resume_failed: Some("The provider rejected Resume".into()),
        },
    );
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Not launched. Tensorlake could not resume this host; check its details"),
    );
    assert!(wake_commands(&mut helm, cx).is_empty());
    assert!(label(cx, "launch-wake").is_none());
}

/// A stopped container can start on the same one press. Its pill names the action the provider is performing
/// and the create still waits for a fresh connection.
#[gpui::test]
fn a_stopped_container_starts_before_creating(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host) = open_on(cx, stopped_container(None));
    let resume = press(&mut helm, cx);
    assert!(label(cx, "launch-wake").unwrap().starts_with("Starting "));
    helm.reply(resume.id, 200, None);
    settle(cx);
    assert!(wake_commands(&mut helm, cx).is_empty());
    push(&mut helm, cx, &mut host, connected());
    let sent = creates(&mut helm, cx);
    let [create] = &sent[..] else {
        panic!("one create expected, got {sent:?}")
    };
    assert_eq!(
        create.body.as_ref().unwrap()["expected_incarnation"],
        host.incarnation
    );
    helm.reply(create.id, 409, Some(json!("The test refused the create")));
    settle(cx);
}

/// Another surface can hold the host lifecycle lock in either direction. Seeing that phase before the press
/// leaves the form unavailable, so it never starts a competing Resume.
#[gpui::test]
fn a_host_already_changing_refuses_launch(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host) = open(cx);
    for direction in [LifecycleDirection::Suspending, LifecycleDirection::Resuming] {
        push(&mut helm, cx, &mut host, changing(direction));
        assert_eq!(
            crate::session_list::host_rail::tests::hover_help(cx, "launcher-launch").as_deref(),
            Some("Choose a connected host before launching"),
        );
        click(cx, "launcher-launch");
        assert!(wake_commands(&mut helm, cx).is_empty());
        assert!(label(cx, "launch-wake").is_none());
    }
}

/// Replace with promises to retire the source only after its own create. A source action during Resume could
/// invalidate that consent, so it is held through preparation and released before a refused draft comes back.
#[gpui::test]
fn a_replacement_holds_its_source_through_a_wake_refusal(cx: &mut TestAppContext) {
    use crate::session_list::environment_tests::{
        Provider, bash_session, environment_host, open as open_list,
    };

    let host = environment_host(Provider::Sandbox, suspended_at(100));
    let (mut helm, cx) = open_list(cx, &[(bash_session("a"), 0)], false, &host);
    answer_except(&mut helm, cx, |_| false);
    click(cx, "session-menu-a");
    click(cx, "session-menu-replace-with");
    assert!(
        label(cx, "launcher-launch").is_some(),
        "the row opens Replace with"
    );
    assert!(cx.update(|_, cx| !crate::session_list::menu::refused("a", cx)));
    click(cx, "launcher-launch");
    let sent = answer_except(&mut helm, cx, |command| {
        command.path == "/api/hosts/2/resume" || command.path == "/api/sessions/a/replace"
    });
    let [resume] = &sent[..] else {
        panic!("only Resume expected, got {sent:?}")
    };
    assert_eq!(resume.path, "/api/hosts/2/resume");
    assert!(cx.update(|_, cx| crate::session_list::menu::refused("a", cx)));
    helm.reply(resume.id, 409, Some(json!("Resume failed")));
    settle(cx);
    assert!(cx.update(|_, cx| !crate::session_list::menu::refused("a", cx)));
    assert!(shown_refusal(cx).is_some());
}

// ---- The helm's tagged wake outcome ---------------------------------------------------------------------------------
//
// The helm answers a Resume within 20 seconds; past that it says only that the Resume carries on, and publishes how
// the Resume ended on the host's hosts-list entry, under the request tag the launcher sent. These tests pin that the
// launcher sends its own tag, acts at once on a failure under that tag, and ignores every other outcome.

/// The tag a host's wake fixture already carries in `host-list.json`: another sender's, never the launcher's.
const FIXTURE_TAG: &str = "contract-fixture";

/// The fixture's registered host turned into a container that is Stopped, with `start_failed` as the container host's
/// last automatic-start diagnosis. Its installation and connection identity stay the sandbox fixture's, which the wake
/// only compares with themselves. The late-failure golden scene starts from it too.
pub(crate) fn stopped_container(start_failed: Option<&str>) -> HostView {
    let mut host: HostView =
        serde_json::from_value(fixture_hosts(&[11]).entries[0].value.clone()).unwrap();
    host.kind = "podman".into();
    host.state = HostStateView::Stopped {
        start_failed: start_failed.map(str::to_owned),
    };
    host
}

/// The request tag a launcher wake's Resume carried, asserting that it carried one in the helm's own body type, so a
/// change to either side's spelling fails here.
fn tag_of(resume: &FakeCommand) -> String {
    let body = resume
        .body
        .clone()
        .expect("the launcher's Resume carries a body");
    let body: farhelm_proto::ui_channel::ResumeHostBody =
        serde_json::from_value(body).expect("the body is the helm's resume body");
    body.request
        .expect("the launcher's Resume carries a request tag")
}

/// Publish `host` again in its current state, now listing `outcome` under `request` as its latest tagged Resume, as
/// the helm's hosts list does once that Resume ends.
fn push_outcome(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    host: &mut HostView,
    request: &str,
    outcome: WakeResult,
) {
    host.wake_outcome = Some(WakeOutcome {
        request: request.to_owned(),
        outcome,
    });
    let state = host.state.clone();
    push(helm, cx, host, state);
}

/// The executor's clock, which `advance` moves and the wake's budget reads.
fn now(cx: &mut VisualTestContext) -> std::time::Instant {
    cx.update(|_, cx| cx.background_executor().now())
}

/// The launcher is the one sender that ends a wait on the helm's tagged outcome, so it must tag every Resume it
/// sends, a busy retry's included, with one tag per wake, and two wakes must never share one: a shared tag would let
/// the first wake's failure end the second. The tag also must not be the fixture's, which the launcher ignores.
#[gpui::test]
fn the_launchers_resume_carries_one_tag_per_wake(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host) = open(cx);
    let first = press(&mut helm, cx);
    let tag = tag_of(&first);
    assert!(tag.starts_with("launcher-"), "{tag}");
    assert_ne!(tag, FIXTURE_TAG);
    helm.reply_marked(
        first.id,
        409,
        vec![HelmMarker::HostBusy],
        Some(json!("The host is busy")),
    );
    settle(cx);
    let initial = host.state.clone();
    push(&mut helm, cx, &mut host, initial);
    advance(cx, Duration::from_secs(1));
    let retry = wake_commands(&mut helm, cx);
    let [retry] = &retry[..] else {
        panic!("one busy retry expected, got {retry:?}")
    };
    assert_eq!(retry.path, RESUME);
    assert_eq!(tag_of(retry), tag, "a busy retry keeps the wake's tag");
    helm.reply(retry.id, 409, Some(json!("The sandbox is gone")));
    settle(cx);
    assert!(shown_refusal(cx).is_some(), "the first wake ended");

    let second = press(&mut helm, cx);
    assert_ne!(tag_of(&second), tag, "a new wake mints a new tag");
}

/// A container host checks its container over SSH before it takes the connection hold, so on a slow container host
/// the helm can answer 504 while the host still reads Stopped with no Starting hold, and then fail: nothing in the
/// pushed state ever changes. The draft must come back as soon as the helm publishes that failure under this wake's
/// tag, with the helm's reason behind the container's start lead, not after the minute with a generic timeout.
#[gpui::test]
fn a_late_container_failure_before_starting_returns_the_draft_with_its_reason(
    cx: &mut TestAppContext,
) {
    const WHY: &str = "Podman could not inspect the container:\nssh timed out";
    let (mut helm, cx, mut host) = open_on(cx, stopped_container(None));
    let resume = press(&mut helm, cx);
    let tag = tag_of(&resume);
    assert!(label(cx, "launch-wake").unwrap().starts_with("Starting "));
    helm.reply(resume.id, 504, Some(json!("The resume carries on")));
    settle(cx);
    let started = now(cx);
    let stopped = host.state.clone();
    push(&mut helm, cx, &mut host, stopped);
    advance(cx, Duration::from_secs(30));
    assert!(
        label(cx, "launch-wake").is_some(),
        "an unchanged Stopped host alone keeps the wake waiting"
    );
    assert!(shown_refusal(cx).is_none());

    push_outcome(
        &mut helm,
        cx,
        &mut host,
        &tag,
        WakeResult::Failed { reason: WHY.into() },
    );
    assert_eq!(
        shown_refusal(cx).unwrap(),
        format!("Not launched. Starting the host failed: {WHY}"),
    );
    assert!(
        now(cx) - started < Duration::from_secs(60),
        "before the budget"
    );
    assert!(label(cx, "launch-wake").is_none());
    assert!(wake_commands(&mut helm, cx).is_empty(), "no create escapes");
    assert!(cx.update(|_, cx| !crate::hosts::launch_in_flight(cx)));
}

/// A sandbox whose earlier Resume already failed shows that diagnosis before the press. When the new Resume fails the
/// same way, the pushed `resume_failed` does not change, which the state watch reads as nothing new; only the tagged
/// outcome says this wake failed. The draft must come back at once, with the helm's reason in the sandbox's wording.
#[gpui::test]
fn a_repeated_sandbox_failure_returns_the_draft_at_once(cx: &mut TestAppContext) {
    const WHY: &str = "Tensorlake could not resume this host: the sandbox is unavailable";
    let mut host: HostView =
        serde_json::from_value(fixture_hosts(&[11]).entries[0].value.clone()).unwrap();
    let HostStateView::Suspended { resume_failed, .. } = &mut host.state else {
        panic!("the fixture's host is suspended")
    };
    *resume_failed = Some(WHY.into());
    let (mut helm, cx, mut host) = open_on(cx, host);
    // The provider's re-probe after the hold ends publishes the same diagnosis it showed before the press.
    let failed_again = host.state.clone();
    let resume = press(&mut helm, cx);
    let tag = tag_of(&resume);
    helm.reply(resume.id, 504, Some(json!("The resume carries on")));
    settle(cx);
    push(
        &mut helm,
        cx,
        &mut host,
        changing(LifecycleDirection::Resuming),
    );
    push(&mut helm, cx, &mut host, failed_again);
    assert!(
        label(cx, "launch-wake").is_some(),
        "the same diagnosis again is not a new one to the state watch"
    );

    push_outcome(
        &mut helm,
        cx,
        &mut host,
        &tag,
        WakeResult::Failed { reason: WHY.into() },
    );
    assert_eq!(
        shown_refusal(cx).unwrap(),
        format!("Not launched. Resuming the host failed: {WHY}"),
    );
    assert!(label(cx, "launch-wake").is_none());
    assert!(wake_commands(&mut helm, cx).is_empty());
}

/// The container counterpart: the automatic start already failed and left `start_failed`, and the launcher's own
/// start fails with the same text. The draft must come back at once in the container's start wording, which is what
/// the stopped container's wake says throughout.
#[gpui::test]
fn a_repeated_container_start_failure_returns_the_draft_at_once(cx: &mut TestAppContext) {
    const WHY: &str = "podman start failed: no space left on device";
    let (mut helm, cx, mut host) = open_on(cx, stopped_container(Some(WHY)));
    let resume = press(&mut helm, cx);
    let tag = tag_of(&resume);
    helm.reply(resume.id, 504, Some(json!("The resume carries on")));
    settle(cx);
    push(
        &mut helm,
        cx,
        &mut host,
        HostStateView::EnvironmentChanging {
            starting: true,
            direction: LifecycleDirection::Resuming,
            requested_at: Some(1),
            observed_at: None,
        },
    );
    let failed_again = HostStateView::Stopped {
        start_failed: Some(WHY.into()),
    };
    push(&mut helm, cx, &mut host, failed_again);
    assert!(
        label(cx, "launch-wake").is_some(),
        "the same diagnosis again is not a new one to the state watch"
    );

    push_outcome(
        &mut helm,
        cx,
        &mut host,
        &tag,
        WakeResult::Failed { reason: WHY.into() },
    );
    assert_eq!(
        shown_refusal(cx).unwrap(),
        format!("Not launched. Starting the host failed: {WHY}"),
    );
    assert!(label(cx, "launch-wake").is_none());
    assert!(wake_commands(&mut helm, cx).is_empty());
}

/// A stopped container's start refused in the reply itself names the start, not a resume: the reply's lead is the
/// provider's, like the rest of the container's wake (R-ESEV3). Keep the second line of the
/// diagnosis separate so it reads the same way as a late failure.
#[gpui::test]
fn a_refused_container_start_says_start(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_on(cx, stopped_container(None));
    let resume = press(&mut helm, cx);
    const WHY: &str = "the container is changing state\ntry again";
    helm.reply(resume.id, 409, Some(json!(WHY)));
    settle(cx);
    assert_eq!(
        shown_refusal(cx),
        Some(format!("Not launched. Starting the host failed: {WHY}")),
    );
    let painted = crate::session_list::tests::painted(&crate::test_support::frame(cx)).join("\n");
    assert!(painted.contains(WHY), "{painted}");
    assert!(label(cx, "launch-wake").is_none());
}

/// The helm keeps one outcome per host, whoever sent its Resume: the fixture's sender, another window, or an earlier
/// wake of this launcher. None of those says this wake's Resume failed, so a failure under any other tag must leave
/// the wake waiting; only the state watch and the minute can end it then.
#[gpui::test]
fn a_failure_under_another_tag_is_ignored(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host) = open(cx);
    let fixture = host
        .wake_outcome
        .clone()
        .expect("the fixture lists an outcome");
    assert_eq!(fixture.request, FIXTURE_TAG);
    assert!(matches!(fixture.outcome, WakeResult::Failed { .. }));

    // An earlier wake of this same launcher, refused, leaves its tag behind.
    let earlier = press(&mut helm, cx);
    let earlier_tag = tag_of(&earlier);
    helm.reply(
        earlier.id,
        409,
        Some(json!("The test refused the first wake")),
    );
    settle(cx);
    assert!(shown_refusal(cx).is_some());

    let resume = press(&mut helm, cx);
    assert!(shown_refusal(cx).is_none(), "the second wake is under way");
    helm.reply(resume.id, 504, Some(json!("The resume carries on")));
    settle(cx);
    for other in [FIXTURE_TAG, earlier_tag.as_str()] {
        push_outcome(
            &mut helm,
            cx,
            &mut host,
            other,
            WakeResult::Failed {
                reason: "Another sender's Resume failed".into(),
            },
        );
        assert!(
            label(cx, "launch-wake").is_some(),
            "{other} is not this wake's"
        );
        assert!(shown_refusal(cx).is_none());
    }
    push(&mut helm, cx, &mut host, connected());
    let sent = creates(&mut helm, cx);
    assert_eq!(sent.len(), 1, "the connection still completes the wake");
    helm.reply(sent[0].id, 409, Some(json!("The test refused the create")));
    settle(cx);
}

/// `Ready` says only that the provider finished, not that the host connected, so under this wake's own tag it must
/// neither end the wake nor send the create: the wait for a fresh connection goes on, and the connection still
/// completes it.
#[gpui::test]
fn a_ready_outcome_does_not_end_the_wait(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host) = open(cx);
    let resume = press(&mut helm, cx);
    let tag = tag_of(&resume);
    helm.reply(resume.id, 504, Some(json!("The resume carries on")));
    settle(cx);
    push(
        &mut helm,
        cx,
        &mut host,
        crate::hosts::tests::connecting(1, None),
    );
    push_outcome(&mut helm, cx, &mut host, &tag, WakeResult::Ready);
    assert!(label(cx, "launch-wake").is_some());
    assert!(shown_refusal(cx).is_none());
    assert!(wake_commands(&mut helm, cx).is_empty(), "no early create");
    push(&mut helm, cx, &mut host, connected());
    let sent = creates(&mut helm, cx);
    assert_eq!(sent.len(), 1);
    helm.reply(sent[0].id, 409, Some(json!("The test refused the create")));
    settle(cx);
}
