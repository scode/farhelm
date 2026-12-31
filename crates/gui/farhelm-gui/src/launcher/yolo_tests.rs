//! Tests of the YOLO question: which reason it gives and when it offers guarded (no GPUI), its flows in the launcher
//! over the helm client's fake, from the helm's YOLO refusal to the launch each answer sends, and the plain Replace
//! question the sidebar asks through `entry::ask_yolo_for_replace`, on a page of its own.
//!
//! The helm's refusal is a 409 carrying `HelmMarker::YoloConfirmation`, as the helm sends it for a YOLO launch on a
//! host that asks first. The fake answers commands only when told, so each test answers the create, then the host
//! write.

use farhelm_helm_client::{collections::decode_changes, fake::FakeHelm};
use farhelm_proto::ui_channel::{CollectionChanges, HelmMarker, HostView};
use farhelm_proto::{LaunchHarness, LaunchPermission, LaunchSelection};
use gpui::VisualTestContext;
use serde_json::json;

use super::draft::{LaunchDraft, Tab};
use super::launch_tests::{created, creates, launched_with, selected};
use super::view_tests::{click_in_body, name_of, paints_words_whole, read, with_real_text_system};
use super::yolo::YoloReason;
use crate::test_support::{self, any_open, focused_id, keys, settle};

/// An agent selection on `harness` with `permissions`, nothing else chosen.
fn selection(harness: LaunchHarness, permissions: Option<LaunchPermission>) -> LaunchSelection {
    LaunchSelection {
        custom_agent: None,
        harness,
        model: None,
        effort: None,
        permissions,
        permission_flags: None,
        guarded_reviewer: None,
        workspace_trust: None,
        wrapper_prefix: None,
        container: None,
    }
}

/// The refusal explains the relevant permission choice. Even an old Cursor launch that offered
/// Custom had no permission choice that Farhelm treated as a safety alternative to YOLO.
#[test]
fn each_yolo_launch_gets_its_own_reason() {
    assert_eq!(YoloReason::of_launch(None), YoloReason::Asserted);
    let custom = selection(LaunchHarness::Codex, Some(LaunchPermission::Custom));
    assert_eq!(
        YoloReason::of_launch(Some(&custom)),
        YoloReason::CustomFlags
    );
    let chosen = selection(LaunchHarness::Codex, Some(LaunchPermission::Yolo));
    assert_eq!(
        YoloReason::of_launch(Some(&chosen)),
        YoloReason::ChosenPermission
    );
    let pi = selection(LaunchHarness::Pi, Some(LaunchPermission::Yolo));
    assert_eq!(
        YoloReason::of_launch(Some(&pi)),
        YoloReason::OnlyMode(LaunchHarness::Pi)
    );
    let unclassified = selection(LaunchHarness::Codex, None);
    assert_eq!(
        YoloReason::of_launch(Some(&unclassified)),
        YoloReason::ChosenPermission
    );
    let cursor = selection(LaunchHarness::Cursor, Some(LaunchPermission::Yolo));
    let reason = YoloReason::of_launch(Some(&cursor));
    assert_eq!(reason, YoloReason::OnlyMode(LaunchHarness::Cursor));
    assert_eq!(
        reason.sentence(),
        "Cursor has no non-YOLO mode, so Farhelm treats all Cursor sessions as YOLO."
    );
}

/// R-F8ZQN: "An explicit YOLO choice on an agent with a guarded mode also offers launching guarded instead". Offering
/// it for anything else would quietly change a launch the user did not choose YOLO for. Specified: The composer offers
/// Guarded for an explicit YOLO choice on Codex. Its other draft states and commands have no alternative here.
#[test]
fn only_an_explicit_yolo_choice_offers_guarded() {
    let chosen = selection(LaunchHarness::Codex, Some(LaunchPermission::Yolo));
    assert!(YoloReason::of_launch(Some(&chosen)).offers_guarded(Some(&chosen)));
    for other in [
        selection(LaunchHarness::Codex, None),
        selection(LaunchHarness::Codex, Some(LaunchPermission::Custom)),
        selection(LaunchHarness::Pi, Some(LaunchPermission::Yolo)),
    ] {
        assert!(
            !YoloReason::of_launch(Some(&other)).offers_guarded(Some(&other)),
            "{other:?}"
        );
    }
    assert!(!YoloReason::Asserted.offers_guarded(None));
}

/// A Command tab launch of `true`, asserted YOLO, on host1 in `~`.
pub(super) fn yolo_command_draft() -> LaunchDraft {
    let mut draft = LaunchDraft::new(Some(1), "~".into(), None);
    draft.choose_tab(Tab::Command);
    draft.edit_command("true".into());
    draft.choose_command_yolo(true);
    draft
}

/// A Codex launch with YOLO chosen, on host1 in `~`.
pub(super) fn yolo_codex_draft() -> LaunchDraft {
    let mut draft = LaunchDraft::new(Some(1), "~".into(), Some(LaunchPermission::Yolo));
    let _ = draft.choose_harness(LaunchHarness::Codex, None, None);
    draft.choose_permissions(Some(LaunchPermission::Yolo));
    draft
}

/// The helm refuses create or restart `id` for YOLO, as it does on a host that asks first. Shared with the quick-launch
/// tests (`templates::dispatch_tests`), whose hidden launches meet the same refusal, and the Restart with tests.
pub(crate) fn refuse_for_yolo(helm: &mut FakeHelm, cx: &mut VisualTestContext, id: u64) {
    helm.reply_marked(
        id,
        409,
        vec![HelmMarker::YoloConfirmation],
        Some(json!("YOLO launches on host1 need --yolo")),
    );
    settle(cx);
}

/// R-1QBY8: the GUI answers the helm's YOLO refusal "with a prominent confirmation at the starting control", that names
/// the host and says why; R-4PAGG: it starts on Cancel; the helm's own sentence, written for the command line, is not
/// shown. Specified: after the refusal the launcher is back with the question, focus on Cancel, its one-off answer
/// "Start YOLO session anyway", the asserted command's reason, and no "Not launched." alert.
#[gpui::test]
fn a_yolo_refusal_asks_the_question_with_cancel_focused(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx, create) = launched_with(cx, yolo_command_draft());
    refuse_for_yolo(&mut helm, cx, create.id);
    assert!(any_open(cx), "the launcher came back");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert_eq!(
        name_of(cx, "prompt-confirm").as_deref(),
        Some("Start YOLO session anyway")
    );
    assert_eq!(
        name_of(cx, "prompt-alternative-0").as_deref(),
        Some("Start, and don't ask again on this host"),
        "a command offers no guarded answer, so the permanent one comes first"
    );
    assert_eq!(
        name_of(cx, "yolo-reason").as_deref(),
        Some("You marked this command as running in YOLO mode (bypassing safety checks)."),
        "the question says why this launch is YOLO"
    );
    assert_eq!(
        name_of(cx, "launcher-refusal"),
        None,
        "the helm's own sentence is not shown"
    );
}

/// Check each approving button on a question that offers Guarded. Its label and hover help must agree on the
/// action, even though the name of the host setting in the permanent answer always begins with “Start”.
pub(super) fn assert_yolo_answers(
    cx: &mut VisualTestContext,
    verb: &str,
    guarded: (&str, &str),
    once: (&str, &str),
) {
    test_support::show_next_frame(cx);
    let permanent = format!("{verb}, and don't ask again on this host");
    let help = format!(
        "{verb} this session and skip future YOLO confirmations on this host. \
         To require confirmation again, turn off “Start YOLO sessions without asking” \
         under Permissions in this host's settings."
    );
    for (id, (label, words)) in [
        ("prompt-alternative-0", guarded),
        ("prompt-alternative-1", (permanent.as_str(), help.as_str())),
        ("prompt-confirm", once),
    ] {
        assert_eq!(name_of(cx, id).as_deref(), Some(label), "{id}");
        assert_eq!(
            super::recents_view_tests::recent_help(cx, id).as_deref(),
            Some(words),
            "{label}"
        );
    }
}

/// A new session has no source to restart or replace. The permanent answer must also explain how to undo
/// the host-wide change, which outlives the new session.
#[gpui::test]
fn new_offers_to_start_in_every_yolo_answer(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx, create) = launched_with(cx, yolo_codex_draft());
    refuse_for_yolo(&mut helm, cx, create.id);
    assert_yolo_answers(
        cx,
        "Start",
        (
            "Start guarded session instead",
            "Start this session in guarded mode instead, where the agent's own safety checks stay on",
        ),
        (
            "Start YOLO session anyway",
            "Start the session in YOLO mode, where the agent acts without asking",
        ),
    );
}

/// Replace with and Restart with stay in the source's environment. The YOLO warning must name both the recipe
/// seen in the sidebar and the alias that distinguishes this host from others made from the same recipe.
#[gpui::test]
fn replace_with_and_restart_with_name_the_environment_in_the_yolo_question(
    cx: &mut gpui::TestAppContext,
) {
    use crate::session_list::environment_tests::{Provider, connected, environment_host};

    for (provider, expected) in [
        (Provider::Sandbox, "dev sandbox (review)"),
        (
            Provider::Container,
            "dev container on Build machine (review)",
        ),
    ] {
        for restart in [false, true] {
            let mut app = cx.new_app();
            let mut hosts = super::view_tests::fixture_hosts(&[0, 4, 8, 10]);
            // Keep the installation that the entry fixture's session c belongs to.
            let source = hosts
                .entries
                .iter_mut()
                .find(|entry| entry.key == "11")
                .unwrap();
            let environment = environment_host(provider, connected());
            source.value["kind"] = json!(environment.kind);
            source.value["environment"] = json!(environment.environment);
            source.value["alias"] = json!("review");
            source.value["name"] = json!("review");
            let (mut helm, cx) = super::entry_tests::window_on(&mut app, Some("c"), hosts, vec![]);
            let path = if restart {
                assert!(cx.update(|window, cx| super::entry::open_restart_with("c", window, cx)));
                "/api/sessions/c/restart"
            } else {
                assert!(cx.update(|window, cx| super::entry::open_replace_with("c", window, cx)));
                "/api/sessions/c/replace"
            };
            settle(cx);
            // Changing the model leaves the saved effort intact. Clear both so the empty
            // catalog accepts the edit and the request reaches the permission question.
            super::folder_default_tests::edit_draft(cx, |draft| {
                draft.choose_default_model();
                draft.choose_effort(None);
            });
            let request = super::launch_tests::press(&mut helm, cx, path);
            refuse_for_yolo(&mut helm, cx, request.id);
            assert_eq!(
                name_of(cx, "yolo-consequence"),
                Some(format!(
                    "In YOLO mode, the agent runs on {expected} without approval prompts, classifiers, AI reviewers, or sandbox checks."
                ))
            );
        }
    }
}

/// Why this matters: the question starts on Cancel at its end, and in a small window that scrolls its beginning, which
/// says that the agent runs without approval prompts, out of view. A user without a pointer could answer it but not go
/// back to read that (R-4QMTF).
///
/// Specified, in the smallest window with real glyph widths: with focus on Cancel the first line of the warning is out
/// of view; Home brings it into view and leaves focus on Cancel; End brings Cancel back into view. Nothing is sent.
#[test]
fn the_yolo_warning_can_be_read_from_cancel_in_a_small_window() {
    with_real_text_system(|cx| {
        let (mut helm, cx, create) = launched_with(cx, yolo_codex_draft());
        cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
        refuse_for_yolo(&mut helm, cx, create.id);
        let shows = |cx: &mut VisualTestContext| {
            (
                paints_words_whole(cx, "yolo-consequence", "In YOLO mode"),
                paints_words_whole(cx, "prompt-cancel", "Cancel"),
            )
        };
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
        assert_eq!(shows(cx), (false, true), "the premise: the start is hidden");
        keys(cx, "home");
        assert!(shows(cx).0, "Home shows the start of the warning");
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
        keys(cx, "end");
        assert!(shows(cx).1, "End shows Cancel again");
        assert!(helm.commands().is_empty(), "scrolling answers nothing");
    });
}

/// Generic Custom supplies its own YOLO classification. The host question explains the declaration that the user made.
#[gpui::test]
fn the_custom_command_yolo_question_explains_the_declaration(cx: &mut gpui::TestAppContext) {
    let mut draft = LaunchDraft::new(Some(1), "~".into(), None);
    draft.choose_tab(Tab::Command);
    draft.choose_command_agent(Some(LaunchHarness::Custom));
    draft.edit_command("exec acme-code {farhelm_args}".into());
    let (mut helm, cx, create) = launched_with(cx, draft);
    assert_eq!(create.body.as_ref().unwrap()["command"]["yolo"], true);
    refuse_for_yolo(&mut helm, cx, create.id);
    assert_eq!(
        name_of(cx, "yolo-reason").as_deref(),
        Some("Farhelm treats custom agent launches as YOLO.")
    );
}

/// Why this matters: the question comes up where Launch was, and with a helm on the same machine the refusal can arrive
/// between the two clicks of a double-click. The second one must not start an agent that acts without asking on a host
/// set to ask first (R-45WFZ). Specified: a second click of a double-click on any of the three answers sends nothing and
/// leaves the question up, and a separate click on the one-off answer then launches with consent.
#[gpui::test]
fn a_double_click_on_launch_leaves_the_yolo_question_unanswered(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx, create) = launched_with(cx, yolo_command_draft());
    refuse_for_yolo(&mut helm, cx, create.id);
    for answer in ["prompt-confirm", "prompt-alternative-0", "prompt-cancel"] {
        let at = test_support::center(cx, answer);
        test_support::click_again(cx, at);
        let sent = helm.commands();
        assert!(
            sent.is_empty(),
            "the second click on {answer} sent {sent:?}"
        );
        assert!(
            name_of(cx, answer).is_some(),
            "the second click on {answer} left the question up"
        );
    }
    test_support::click(cx, "prompt-confirm");
    let sent = creates(&mut helm, cx);
    let [retry] = &sent[..] else {
        panic!("one create, not {}", sent.len());
    };
    assert_eq!(retry.body.as_ref().unwrap()["confirm_yolo"], json!(true));
}

/// The one-off answer launches the same draft with consent (R-1QBY8: Farhelm "retries with the override only when the
/// user confirms"). Specified: "Start YOLO session anyway" sends one create carrying `confirm_yolo`, and the launcher
/// hides.
#[gpui::test]
fn the_one_off_answer_launches_with_consent(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx, create) = launched_with(cx, yolo_command_draft());
    refuse_for_yolo(&mut helm, cx, create.id);
    test_support::click(cx, "prompt-confirm");
    let sent = creates(&mut helm, cx);
    let [retry] = &sent[..] else {
        panic!("one create, not {}", sent.len());
    };
    assert_eq!(retry.body.as_ref().unwrap()["confirm_yolo"], json!(true));
    assert!(!any_open(cx), "the launcher hid again");
}

/// R-W3WBW: the permanent answer "first sets the host to start YOLO sessions without asking, then retries", setting the
/// host "exactly as its settings would". Specified: it sends the host settings' own write for host1, and only once that
/// is answered a create with `confirm_yolo`; the launcher has hidden again, and focus is where the launcher's close
/// returned it the first time.
///
/// The focus check guards an ordering the code does not state. The answer's success closes the question after the
/// retry has already closed the launcher, and the question would return focus for the click that ran it, into the
/// launcher that is gone. Today it cannot: the launcher drops the question as it closes, and GPUI releases a dropped
/// entity before the question's deferred close runs.
#[gpui::test]
fn the_permanent_answer_stops_asking_then_launches(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx, create) = launched_with(cx, yolo_command_draft());
    let returned = cx.update(|window, cx| window.focused(cx));
    assert!(
        returned.is_some(),
        "the premise: the launcher's close left focus on something"
    );
    refuse_for_yolo(&mut helm, cx, create.id);
    test_support::click(cx, "prompt-alternative-0");
    cx.run_until_parked();
    let sent = helm.commands();
    let [write] = &sent[..] else {
        panic!("only the host write is out, not {} commands", sent.len());
    };
    assert_eq!(write.path, "/api/hosts/1/yolo-without-asking");
    assert_eq!(write.body, Some(json!({ "yolo_without_asking": true })));
    helm.reply(write.id, 200, Some(json!({})));
    settle(cx);
    let sent = creates(&mut helm, cx);
    let [retry] = &sent[..] else {
        panic!("one create after the write, not {}", sent.len());
    };
    assert_eq!(retry.body.as_ref().unwrap()["confirm_yolo"], json!(true));
    assert!(!any_open(cx), "the launcher hid again");
    assert_eq!(
        cx.update(|window, cx| window.focused(cx)),
        returned,
        "focus is where the launcher's close returned it, not in the closed launcher"
    );
}

/// R-W3WBW: "if the setting fails, nothing starts", and "the confirmation stays up with the reason". And
/// while the write is out, Escape must not close the launcher under it, or the write's success would start a session
/// the user dismissed. Specified: Escape during the write leaves the launcher open; a refused write sends no create and
/// keeps the question up, saying it could not stop asking for host1, why, and that nothing started, which the launcher
/// does not say a second time. A plain Launch then sends one create without consent, whose YOLO refusal brings back a
/// clean question. Why: a failed host write must not leave consent behind ("don't ask again marks the host safe before
/// launching, and a failed mark launches nothing", `e2e/tests/yolo-guard.spec.ts` at `24bc0580`, its plain-Launch
/// half).
#[gpui::test]
fn a_failed_stop_asking_starts_nothing_and_keeps_the_question(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx, create) = launched_with(cx, yolo_command_draft());
    refuse_for_yolo(&mut helm, cx, create.id);
    test_support::click(cx, "prompt-alternative-0");
    cx.run_until_parked();
    let write = helm
        .commands()
        .pop()
        .expect("the premise: a command is out");
    assert_eq!(
        write.path, "/api/hosts/1/yolo-without-asking",
        "the premise: it is the host write"
    );
    // Focus outside the question, whose own frozen answers take Escape themselves: this is the launcher's Escape.
    click_in_body(cx, "launcher-name");
    assert!(
        read(cx, |launcher, window, cx| launcher
            .name
            .focus_handle(cx)
            .is_focused(window)),
        "the premise: focus is in the Name field, outside the question"
    );
    keys(cx, "escape");
    assert!(
        any_open(cx),
        "Escape kept the launcher open while the write is out"
    );
    helm.reply(write.id, 500, Some(json!("disk full.")));
    settle(cx);
    assert!(creates(&mut helm, cx).is_empty(), "nothing started");
    assert_eq!(
        name_of(cx, "yolo-stop-asking-failed").as_deref(),
        Some(
            "Couldn't update YOLO settings for host1: disk full. Nothing was started, and host1 may still ask before \
             YOLO launches."
        )
    );
    assert!(any_open(cx), "the question stayed up");
    assert_eq!(
        name_of(cx, "launcher-yolo-setting-saved"),
        None,
        "the question alone says it"
    );
    test_support::click(cx, "launcher-launch");
    let sent = creates(&mut helm, cx);
    let [retry] = &sent[..] else {
        panic!("one create after plain Launch, not {}", sent.len());
    };
    assert_eq!(retry.body.as_ref().unwrap()["confirm_yolo"], json!(false));
    refuse_for_yolo(&mut helm, cx, retry.id);
    assert_eq!(
        name_of(cx, "prompt-confirm").as_deref(),
        Some("Start YOLO session anyway")
    );
    assert_eq!(name_of(cx, "yolo-stop-asking-failed"), None);
}

/// A deferred write still belongs to the original question. A refusal must leave its reason there and release
/// the launcher, even though the preview already approved the folder.
#[gpui::test]
fn stop_asking_refused_after_preview_keeps_the_question(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx, write) = super::checkout_tests::stop_asking_after_preview(cx);
    test_support::click(cx, "launcher-close");
    assert!(any_open(cx), "the write now holds the launcher open");
    helm.reply(write, 500, Some(json!("disk full.")));
    settle(cx);
    assert!(helm.commands().is_empty());
    assert!(name_of(cx, "prompt-confirm").is_some());
    assert!(
        name_of(cx, "yolo-stop-asking-failed").is_some_and(|reason| reason.contains("disk full"))
    );
    assert_eq!(name_of(cx, "launcher-yolo-setting-saved"), None);
    test_support::click(cx, "launcher-close");
    assert!(!any_open(cx));
}

/// R-F8ZQN: the guarded answer "starts the same launch guarded, without YOLO confirmation", and R-V6G9Y: it comes
/// before the YOLO answers. Specified: for Codex with YOLO chosen, the first extra answer is "Start guarded session
/// instead", and it sends exactly one create with Guarded permissions and no consent, and no host write. Why: the
/// guarded answer chooses a different launch rather than turning off future YOLO questions ("the YOLO question can
/// launch guarded and remember that permission", `e2e/tests/yolo-guard.spec.ts` at `24bc0580`, its no-host-write half).
#[gpui::test]
fn the_guarded_answer_launches_guarded_without_consent(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx, create) = launched_with(cx, yolo_codex_draft());
    refuse_for_yolo(&mut helm, cx, create.id);
    assert_eq!(
        name_of(cx, "prompt-alternative-0").as_deref(),
        Some("Start guarded session instead")
    );
    test_support::click(cx, "prompt-alternative-0");
    cx.run_until_parked();
    let sent = helm.commands();
    assert!(
        sent.iter()
            .all(|command| !command.path.ends_with("yolo-without-asking")),
        "the guarded answer writes nothing to the host"
    );
    let creates: Vec<_> = sent
        .iter()
        .filter(|command| command.path == "/api/sessions")
        .collect();
    let [retry] = &creates[..] else {
        panic!("one create, not {}", creates.len());
    };
    let body = retry.body.as_ref().unwrap();
    assert_eq!(body["confirm_yolo"], json!(false));
    assert_eq!(body["launch"]["permissions"], json!("guarded"));
}

/// Cancel goes back to the launcher with nothing started (the old answer's help: "go back without starting
/// anything"). Specified: Cancel sends nothing, the launcher stays open, and the question goes.
#[gpui::test]
fn cancel_starts_nothing_and_keeps_the_launcher(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx, create) = launched_with(cx, yolo_command_draft());
    refuse_for_yolo(&mut helm, cx, create.id);
    test_support::click(cx, "prompt-cancel");
    assert!(creates(&mut helm, cx).is_empty(), "Cancel started nothing");
    assert!(any_open(cx), "the launcher stayed open");
    assert_eq!(name_of(cx, "prompt-confirm"), None, "the question went");
}

/// While the permanent answer's host write is out, the answer owns the launch: a press of Launch would send a create
/// without consent beside the one the answer sends with it, and closing the launcher would let the write change the
/// host's setting with nothing left to report it. An edit of the draft retires the question, so the write's success
/// must not launch a draft the user never confirmed. Specified: during the write, Launch sends nothing and Close and
/// Cancel leave the launcher open; after an edit of the name, the write's success sends no create and acknowledges
/// the saved choice without erasing a later template refusal.
///
/// The edit retires the question but not its write, and the hold must outlive the question (R-JGR7C): before the
/// launcher counted its writes, Escape or Close after an edit closed it, and a write that then succeeded had no
/// launcher left to say that the host now starts YOLO sessions without asking (R-Y0FQK). Specified: after the edit,
/// with no question shown, Escape and Close still leave the launcher open and Launch still sends nothing, while a
/// template press does apply, since a retired question's write can no longer launch.
#[gpui::test]
fn the_launcher_holds_still_while_stop_asking_is_out(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx, create) = launched_with(cx, yolo_command_draft());
    refuse_for_yolo(&mut helm, cx, create.id);
    test_support::click(cx, "prompt-alternative-0");
    cx.run_until_parked();
    let write = helm
        .commands()
        .pop()
        .expect("the premise: a command is out");
    assert_eq!(
        write.path, "/api/hosts/1/yolo-without-asking",
        "the premise: it is the host write"
    );
    test_support::click(cx, "launcher-launch");
    cx.run_until_parked();
    assert!(
        helm.commands().is_empty(),
        "Launch sent nothing while the write is out"
    );
    test_support::click(cx, "launcher-close");
    assert!(any_open(cx), "Close left the launcher open");
    test_support::click(cx, "launcher-cancel");
    assert!(any_open(cx), "Cancel left the launcher open");
    click_in_body(cx, "launcher-name");
    keys(cx, "n");
    assert_eq!(
        read(cx, |launcher, _, _| launcher.draft.name.value().clone()),
        "n",
        "the premise: the edit reached the draft"
    );
    let template_refusal = "This template needs a different host.";
    cx.update(|window, cx| {
        let launcher = super::entry::open_launcher(window, cx).expect("the launcher stays open");
        launcher.update(cx, |launcher, cx| {
            launcher.apply_batch(
                move |_, _, _| {
                    Err(crate::host_text::HostSentence::new("template-refused")
                        .text(template_refusal))
                },
                window,
                cx,
            );
        });
    });
    settle(cx);
    assert_eq!(
        name_of(cx, "launcher-note").as_deref(),
        Some(template_refusal)
    );
    assert_eq!(
        name_of(cx, "prompt-confirm"),
        None,
        "the premise: the edit retired the question while its write is still out"
    );
    // Nothing but the write may hold the launcher here: Escape is the launcher's own (focus in Name), and no Save as
    // template panel is open to take it first. The Close click below goes through no such inner layer at all.
    assert!(
        read(cx, |launcher, window, cx| launcher
            .name
            .focus_handle(cx)
            .is_focused(window)),
        "the premise: focus is still in the Name field"
    );
    assert!(
        cx.debug_bounds("save-template-panel").is_none(),
        "the premise: no Save as template panel takes Escape"
    );
    keys(cx, "escape");
    assert!(any_open(cx), "Escape after the edit left the launcher open");
    test_support::click(cx, "launcher-close");
    assert!(any_open(cx), "Close after the edit left the launcher open");
    test_support::click(cx, "launcher-launch");
    cx.run_until_parked();
    assert!(
        helm.commands().is_empty(),
        "Launch after the edit sent nothing while the write is out"
    );

    helm.reply(write.id, 200, Some(json!({})));
    settle(cx);
    assert!(
        creates(&mut helm, cx).is_empty(),
        "after the edit retired the question, the write's success launched nothing"
    );
    assert_eq!(name_of(cx, "prompt-confirm"), None);
    assert_eq!(
        name_of(cx, "launcher-note").as_deref(),
        Some(template_refusal)
    );
    assert!(
        name_of(cx, "launcher-yolo-setting-saved").is_some_and(|words| {
            words.starts_with("Not launched. ")
                && words.ends_with(
                    "will now start YOLO sessions without asking. Your session settings changed while saving, so \
                     review them before launching.",
                )
        }),
        "the host write took effect although the launch did not start"
    );
    test_support::click(cx, "launcher-close");
    assert!(
        !any_open(cx),
        "once the write's reply arrived, the hold ended and Close closed the launcher"
    );
}

/// An edit made while the permanent answer's host write is out takes the question away, and a refusal shown only by that
/// question would reach nobody: the user would believe that the host stopped asking (R-W3WBW, R-Y0FQK). Specified: after
/// an edit of the name, a refused write gives its reason in the launcher and sends no create. The words are the
/// question's, without the launcher's "Not launched." before them, because they say themselves that nothing was started.
/// The next edit clears the reason, and the launcher's hold has ended, so Escape closes it.
#[gpui::test]
fn a_failed_stop_asking_after_an_edit_says_so_in_the_launcher(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx, create) = launched_with(cx, yolo_command_draft());
    refuse_for_yolo(&mut helm, cx, create.id);
    test_support::click(cx, "prompt-alternative-0");
    cx.run_until_parked();
    let write = helm
        .commands()
        .pop()
        .expect("the premise: a command is out");
    assert_eq!(
        write.path, "/api/hosts/1/yolo-without-asking",
        "the premise: it is the host write"
    );
    click_in_body(cx, "launcher-name");
    keys(cx, "n");
    assert_eq!(
        name_of(cx, "prompt-confirm"),
        None,
        "the premise: the edit retired the question while its write is still out"
    );
    assert_eq!(name_of(cx, "launcher-yolo-setting-saved"), None);

    helm.reply(write.id, 500, Some(json!("disk full.")));
    settle(cx);
    assert!(creates(&mut helm, cx).is_empty(), "nothing started");
    assert_eq!(
        name_of(cx, "launcher-yolo-setting-saved").as_deref(),
        Some(
            "Couldn't update YOLO settings for host1: disk full. Nothing was started, and host1 may still ask before \
             YOLO launches."
        )
    );

    keys(cx, "m");
    assert_eq!(
        name_of(cx, "launcher-yolo-setting-saved"),
        None,
        "the next edit takes the reason away"
    );
    keys(cx, "escape");
    assert!(
        !any_open(cx),
        "the refused write no longer holds the launcher"
    );
}

/// A click on Reset choices can reach the button in the moment before the frame that draws it busy, and the reset would
/// throw away the launch the user has just confirmed (R-JGR7C). Specified: with a permanent answer's host write out,
/// Reset clicked on the old frame changes nothing: the question stays, and the write's success starts the Codex launch
/// it was given for.
#[gpui::test]
fn reset_choices_does_nothing_while_stop_asking_is_out(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx, create) = launched_with(cx, yolo_codex_draft());
    refuse_for_yolo(&mut helm, cx, create.id);
    test_support::show_next_frame(cx);
    let answer = test_support::center(cx, "prompt-alternative-1");
    let reset = test_support::center(cx, "launcher-reset");
    cx.update(|window, cx| {
        test_support::click_before_redraw(answer, window, cx);
        test_support::click_before_redraw(reset, window, cx);
    });
    settle(cx);
    let write = helm
        .commands()
        .pop()
        .expect("the premise: a command is out");
    assert_eq!(
        write.path, "/api/hosts/1/yolo-without-asking",
        "the premise: it is the host write"
    );
    assert_eq!(
        read(cx, |launcher, _, _| launcher.draft.agent.harness),
        Some(LaunchHarness::Codex),
        "the draft keeps its agent"
    );
    assert!(
        name_of(cx, "prompt-confirm").is_some(),
        "the question stays"
    );
    helm.reply(write.id, 200, Some(json!({})));
    let sent = creates(&mut helm, cx);
    let [launch] = &sent[..] else {
        panic!("the confirmed launch, not {}", sent.len());
    };
    let body = launch.body.as_ref().unwrap();
    assert_eq!(body["confirm_yolo"], json!(true));
    assert_eq!(body["launch"]["harness"], json!("codex"));
}

/// A reconnect to the same verified installation can leave its old confirmation visible. The answer must explain
/// that the launch changed while leaving the setting and the new connection alone.
#[gpui::test]
fn a_stale_permanent_answer_does_not_write_after_reconnect(cx: &mut gpui::TestAppContext) {
    answer_before_reconnect_frame(cx, "prompt-alternative-0");
}

/// One-time consent has no settings write to recheck the connection.
/// The previous frame must not launch on the new connection either.
#[gpui::test]
fn a_stale_one_time_answer_does_not_launch_after_reconnect(cx: &mut gpui::TestAppContext) {
    answer_before_reconnect_frame(cx, "prompt-confirm");
}

/// Deliver the push and click together so the handler still belongs
/// to the frame that showed the original connection.
fn answer_before_reconnect_frame(cx: &mut gpui::TestAppContext, button: &'static str) {
    let (mut helm, cx, create) = launched_with(cx, yolo_command_draft());
    refuse_for_yolo(&mut helm, cx, create.id);
    test_support::show_next_frame(cx);
    let at = test_support::center(cx, button);
    let mut hosts = super::view_tests::fixture_hosts(&[0]);
    let identity = hosts.entries[0].value["identity"]
        .as_str()
        .expect("the fixture starts with a verified installation")
        .to_owned();
    let previous = create.body.unwrap()["expected_incarnation"]
        .as_u64()
        .unwrap();
    hosts.entries[0].value["incarnation"] = json!(previous + 1);
    let changes = decode_changes(CollectionChanges {
        collection: hosts.collection,
        meta: hosts.meta,
        upsert: hosts.entries,
        remove: Vec::new(),
    })
    .unwrap();
    cx.update(|window, cx| {
        let store = crate::session::current_store(cx).unwrap();
        store.update(cx, |store, cx| store.apply(&changes, cx));
        let host = store.read(cx).collections().get::<HostView>("1").unwrap();
        assert_eq!(host.incarnation, previous + 1);
        assert_eq!(host.identity.as_deref(), Some(identity.as_str()));
        test_support::click_before_redraw(at, window, cx);
    });
    settle(cx);
    assert_eq!(
        name_of(cx, "prompt-confirm"),
        None,
        "the stale answer closed"
    );
    assert_eq!(
        name_of(cx, "launcher-refusal").as_deref(),
        Some("Not launched. Your session settings changed. Review them and press Launch again.")
    );
    assert!(helm.commands().iter().all(|sent| {
        sent.path != "/api/hosts/1/yolo-without-asking" && sent.path != "/api/sessions"
    }));
}

/// Save as template holds Launch. The stale permanent answer must say so without saving the host setting, and the
/// reason must go with its cause: it once froze as a note, so after the user cancelled Save as template the launcher
/// still told them to finish or cancel it. Specified: the answer with the panel open shows the template-panel refusal,
/// writes nothing and launches nothing; cancelling the panel takes the refusal away at once.
#[gpui::test]
fn a_permanent_answer_with_save_as_template_open_shows_the_launch_refusal(
    cx: &mut gpui::TestAppContext,
) {
    answer_while_saving(
        cx,
        "prompt-alternative-1",
        "Start, and don't ask again on this host",
    );
}

/// A blocked frame has no launch to confirm even on the same connection.
/// Explain how to unblock Launch without granting a one-time retry.
#[gpui::test]
fn a_one_time_answer_with_save_as_template_open_shows_the_launch_refusal(
    cx: &mut gpui::TestAppContext,
) {
    answer_while_saving(cx, "prompt-confirm", "Start YOLO session anyway");
}

/// Switching to Guarded also needs a launch the user could confirm.
/// Closing the panel must clear the refusal without starting a session.
#[gpui::test]
fn a_guarded_answer_with_save_as_template_open_shows_the_launch_refusal(
    cx: &mut gpui::TestAppContext,
) {
    answer_while_saving(cx, "prompt-alternative-0", "Start guarded session instead");
}

/// Check both sides of Cancel. A frozen error can look right until the
/// panel closes, and a deferred launch could fire as soon as it does.
fn answer_while_saving(cx: &mut gpui::TestAppContext, button: &'static str, label: &str) {
    let (mut helm, cx, create) = launched_with(cx, yolo_codex_draft());
    refuse_for_yolo(&mut helm, cx, create.id);
    assert!(name_of(cx, "prompt-confirm").is_some());
    test_support::click(cx, "launcher-save-template");
    assert!(read(cx, |launcher, _, _| launcher.save_panel_open()));
    assert_eq!(name_of(cx, button).as_deref(), Some(label));
    test_support::click(cx, button);
    assert_eq!(name_of(cx, "prompt-confirm"), None);
    assert!(read(cx, |launcher, _, _| launcher.save_panel_open()));
    assert_eq!(
        name_of(cx, "launcher-refusal").as_deref(),
        Some("Not launched. Finish or cancel saving the template before launching.")
    );
    assert!(helm.commands().iter().all(|sent| {
        sent.path != "/api/hosts/1/yolo-without-asking" && sent.path != "/api/sessions"
    }));
    click_in_body(cx, "save-template-cancel");
    assert!(
        !read(cx, |launcher, _, _| launcher.save_panel_open()),
        "the premise: Cancel closed Save as template"
    );
    assert!(any_open(cx), "the premise: the launcher itself stayed open");
    assert_eq!(
        name_of(cx, "launcher-refusal"),
        None,
        "the refusal went with the panel it named"
    );
    assert!(helm.commands().iter().all(|sent| {
        sent.path != "/api/hosts/1/yolo-without-asking" && sent.path != "/api/sessions"
    }));
}

/// R-C6E1B: a launch opens its session only if the user "has pressed no key or pointer button anywhere in
/// the page since their last answer to it". For the permanent answer that answer is its press, not the host write's
/// reply, so a click made while the write is out counts. Specified: after "Start, and don't ask again", a click on the
/// Folder row during the write, then the write's and the create's success: the new session b is not opened.
#[gpui::test]
fn a_click_during_stop_asking_keeps_the_new_session_from_opening(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx, create) = launched_with(cx, yolo_command_draft());
    refuse_for_yolo(&mut helm, cx, create.id);
    test_support::click(cx, "prompt-alternative-0");
    cx.run_until_parked();
    let write = helm
        .commands()
        .pop()
        .expect("the premise: a command is out");
    assert_eq!(
        write.path, "/api/hosts/1/yolo-without-asking",
        "the premise: it is the host write"
    );
    click_in_body(cx, "launcher-folder");
    helm.reply(write.id, 200, Some(json!({})));
    settle(cx);
    let sent = creates(&mut helm, cx);
    let [retry] = &sent[..] else {
        panic!("one create after the write, not {}", sent.len());
    };
    created(&mut helm, cx, retry.id, "b");
    assert_ne!(
        selected(cx).as_deref(),
        Some("b"),
        "the click during the write counted as moving on"
    );
}

// ---- The plain Replace question -------------------------------------------------------------------------------------

/// A page drawing the plain Replace question where the sidebar would: the question in a shared cell the test fills.
struct ReplacePage {
    root: crate::root::Attachment,
    shown: std::rc::Rc<std::cell::RefCell<Option<crate::prompt::Inline<super::entry::YoloAsk>>>>,
}

impl gpui::Render for ReplacePage {
    fn render(
        &mut self,
        window: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        use gpui::{ParentElement as _, Styled as _};
        let content = gpui::div()
            .size_full()
            .children(self.shown.borrow().clone());
        crate::root::wrap(content, &self.root, window, cx)
    }
}

/// What a plain Replace question's test watches: the retries it asked for, and whether the user had moved on since the
/// answer when the last one ran (what the caller would combine with its own Replace's flag).
struct Retries {
    count: std::rc::Rc<std::cell::Cell<u32>>,
    moved_on: std::rc::Rc<std::cell::Cell<bool>>,
}

/// The page over the fake helm with host1 and the plain Replace question asked for a command launch asserted YOLO, the
/// user's answer to Replace marked first; with `press_between`, a key is pressed after that answer and before the
/// question arrives, as when the user went on to something else while the Replace was out.
fn replace_question(
    cx: &mut gpui::TestAppContext,
    press_between: bool,
) -> (FakeHelm, &mut VisualTestContext, Retries) {
    let (mut helm, _connection) = test_support::started(cx);
    helm.connect(vec![super::view_tests::fixture_hosts(&[0])]);
    cx.run_until_parked();
    let shown = std::rc::Rc::default();
    let drawn = std::rc::Rc::clone(&shown);
    let (_, cx) = test_support::open_view(cx, move |window, cx| ReplacePage {
        root: crate::root::attach(window, cx),
        shown: drawn,
    });
    let retries = Retries {
        count: std::rc::Rc::default(),
        moved_on: std::rc::Rc::default(),
    };
    let (counted, moved) = (retries.count.clone(), retries.moved_on.clone());
    let launch = farhelm_proto::SessionLaunch::Command(farhelm_proto::CommandLaunch {
        custom_agent: None,
        command: "true".into(),
        yolo: true,
        agent: None,
        resume: None,
    });
    let mark = cx.update(|_, cx| crate::focus::Mark::take(cx));
    if press_between {
        keys(cx, "x");
    }
    cx.update(|window, cx| {
        let question = super::entry::ask_yolo_for_replace(
            1,
            crate::host_text::HostSentence::new("test-host")
                .host(&crate::host_text::HostText::from_host("host1")),
            &launch,
            &mark,
            super::entry::ReplaceActions {
                send: std::rc::Rc::new(move |_, mark, _, cx| {
                    counted.set(counted.get() + 1);
                    moved.set(crate::focus::has_moved_on(&mark, cx));
                }),
                // This page has no session behind it that could change; the session list's tests cover that.
                current: std::rc::Rc::new(|_| true),
                stale: std::rc::Rc::new(|_, _| panic!("nothing went stale")),
            },
            window,
            cx,
        );
        shown.replace(Some(question));
    });
    test_support::redraw(cx);
    (helm, cx, retries)
}

/// R-1QBY8: for a plain Replace the GUI answers the helm's YOLO refusal with the same confirmation, "shown
/// with the control or surface that started the launch" (the sidebar's row, header or card). This command fixture
/// has no Guarded choice. Cancel takes focus when the user has not moved on. Specified:
/// the question opens focused on Cancel, says the command was asserted YOLO, offers the permanent answer first among
/// the extras and nothing after it, and the one-off answer asks the caller to retry once.
#[gpui::test]
fn the_plain_replace_question_offers_no_guarded_answer_and_retries(cx: &mut gpui::TestAppContext) {
    let (_helm, cx, retries) = replace_question(cx, false);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert_eq!(
        name_of(cx, "yolo-reason").as_deref(),
        Some("You marked this command as running in YOLO mode (bypassing safety checks).")
    );
    assert_eq!(
        name_of(cx, "prompt-alternative-0").as_deref(),
        Some("Replace, and don't ask again on this host")
    );
    assert_eq!(
        name_of(cx, "prompt-alternative-1"),
        None,
        "no guarded answer"
    );
    test_support::click(cx, "prompt-confirm");
    assert_eq!(retries.count.get(), 1, "the one-off answer retried once");
}

/// R-W3WBW: the permanent answer "first sets the host to start YOLO sessions without asking, then retries"; for a plain
/// Replace the retry is the sidebar's own. Specified: the permanent answer sends the host settings' write for host1,
/// asks for no retry until it is answered, then exactly one.
#[gpui::test]
fn the_plain_replace_permanent_answer_writes_then_retries(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx, retries) = replace_question(cx, false);
    test_support::click(cx, "prompt-alternative-0");
    cx.run_until_parked();
    let write = helm
        .commands()
        .into_iter()
        .find(|command| command.path == "/api/hosts/1/yolo-without-asking")
        .expect("the host write was sent");
    assert_eq!(
        retries.count.get(),
        0,
        "no retry before the write is answered"
    );
    helm.reply(write.id, 200, Some(json!({})));
    settle(cx);
    assert_eq!(retries.count.get(), 1, "one retry after the write");
}

/// R-V6G9Y: "a plain Replace's question, which arrives after its reply, takes focus only if the user has not moved on
/// since answering Replace". Taking focus then would pull the user out of whatever they went on to. Specified: with a
/// key pressed after the answer to Replace, the question shows but focus does not go to its Cancel.
#[gpui::test]
fn the_plain_replace_question_leaves_focus_once_the_user_moved_on(cx: &mut gpui::TestAppContext) {
    let (_helm, cx, _retries) = replace_question(cx, true);
    assert_eq!(
        name_of(cx, "prompt-confirm").as_deref(),
        Some("Replace as YOLO anyway"),
        "the premise: the question shows"
    );
    assert_ne!(
        focused_id(cx).as_deref(),
        Some("prompt-cancel"),
        "it took no focus"
    );
}

/// The permanent answer's retry runs from the host write's reply, after any press the user made meanwhile, so it hands
/// the caller the answer's mark: a click during the write must count as moving on for what the Replace may open, as it
/// does for the launcher's own launch. Specified: after the permanent answer, a click during the write; the retry,
/// once the write succeeds, sees that the user has moved on since the answer.
#[gpui::test]
fn the_plain_replace_retry_carries_the_answers_mark(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx, retries) = replace_question(cx, false);
    test_support::click(cx, "prompt-alternative-0");
    cx.run_until_parked();
    let write = helm
        .commands()
        .into_iter()
        .find(|command| command.path == "/api/hosts/1/yolo-without-asking")
        .expect("the premise: the host write is out");
    keys(cx, "x");
    helm.reply(write.id, 200, Some(json!({})));
    settle(cx);
    assert_eq!(retries.count.get(), 1, "the premise: the retry ran");
    assert!(
        retries.moved_on.get(),
        "the key pressed during the write counted as moving on"
    );
}
