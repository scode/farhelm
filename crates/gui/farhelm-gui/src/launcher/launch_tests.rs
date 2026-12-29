//! Tests of launching from the launcher, in the real main view over the helm client's fake: the one create a press of
//! Launch sends, the launcher hiding while it is out, and what its reply opens or brings back, with and without the user
//! having moved on. First-message tests follow the same draft through those transitions to check what
//! the exit question would count.
//!
//! Most tests use a Command tab draft (`true`, not YOLO, on host1 in `~`). Every complete draft shares this submit
//! path. The fake answers only when told, so tests can arrange the state the reply finds.

use farhelm_helm_client::fake::{FakeCommand, FakeHelm};
use farhelm_proto::ui_channel::{CollectionChanges, CollectionState, HostView, SessionRow};
use gpui::VisualTestContext;
use serde_json::json;

use super::draft::{LaunchDraft, Tab};
use super::view_tests::{
    click_in_body, draft, focus_prompt, launcher_on, name_of, paste, read, shown_refusal,
};
use crate::local_state;
use crate::notices::{self, Notice};
use crate::session_list::tests::{listing, session};
use crate::test_support::{self, any_open, keys, settle};

/// The smallest complete draft: a Command tab launch of `true`, asserted not YOLO, on host1 in `~`. The session pane's
/// tests launch it too, for a first launch over an empty fleet.
pub(crate) fn command_draft() -> LaunchDraft {
    let mut draft = LaunchDraft::new(Some(1), "~".into(), None);
    draft.choose_tab(Tab::Command);
    draft.edit_command("true".into());
    draft.choose_command_yolo(false);
    draft
}

/// Submit a real launch to an existing host so other surfaces see the same destination hold as in the app.
/// Leave the create unanswered to exercise controls while the window still owns that launch.
pub(crate) fn launch_to(helm: &mut FakeHelm, cx: &mut VisualTestContext, host: i64) -> FakeCommand {
    let mut draft = command_draft();
    draft.choose_host(host, "~".into());
    draft.edit_folder("/home/user/work".into());
    cx.update(|window, cx| {
        let mark = crate::focus::Mark::take(cx);
        assert!(super::view::open(draft, &mark, window, cx).is_some());
    });
    crate::test_support::settle(cx);
    press(helm, cx, "/api/sessions")
}

/// The creates (`POST /api/sessions`) the window sent since the last call. Every other command (the catalog read, the
/// selection remembered) is answered at once, so the fake's in-order replies stay possible while a create waits; the
/// catalog read is answered with an empty catalog ([`creates_answering`]).
pub(crate) fn creates(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> Vec<FakeCommand> {
    creates_answering(helm, cx, &json!([]))
}

/// The launch history of a host that has launched nothing yet, as the helm answers it.
fn empty_history() -> serde_json::Value {
    json!({ "launches": [], "folders": [], "checkout_config_revision": 1 })
}

/// [`creates`], answering the catalog read with `catalog` and every launch-history read with [`empty_history`], round
/// after round until a round sends nothing but creates, so a create that waited for an answer (a quick launch's
/// catalog read, or New's folder default, which settles on `~` from that empty history) is among them. The templates
/// area's tests depend on both answers.
pub(crate) fn creates_answering(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    catalog: &serde_json::Value,
) -> Vec<FakeCommand> {
    creates_answering_with(helm, cx, catalog, &empty_history()).0
}

/// [`creates_answering`] with every launch-history read answered with `history`: the creates, left unanswered, and how
/// many history reads the window made, for tests that check whether a quick launch waited for the host's last folder.
/// Every other command is answered as it arrives.
pub(crate) fn creates_answering_with(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    catalog: &serde_json::Value,
    history: &serde_json::Value,
) -> (Vec<FakeCommand>, usize) {
    held_answering(helm, cx, "/api/sessions", catalog, history)
}

/// The commands to `path` (a create's `/api/sessions`, a Replace with's `/api/sessions/{id}/replace`) the window sent
/// since the last call, left unanswered, with the catalog read answered with an empty catalog and every launch-history
/// read with [`empty_history`], as [`creates`] answers them.
pub(super) fn sent_to(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    path: &str,
) -> Vec<FakeCommand> {
    held_answering(helm, cx, path, &json!([]), &empty_history()).0
}

/// The one loop behind [`creates_answering_with`] and [`sent_to`]: hold back the commands to `path` and answer every
/// other one as it arrives, round after round until a round answers nothing, so a request that waited for an answer is
/// among those held. Returns them with the number of history reads answered.
fn held_answering(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    path: &str,
    catalog: &serde_json::Value,
    history: &serde_json::Value,
) -> (Vec<FakeCommand>, usize) {
    let (mut held, mut history_reads) = (Vec::new(), 0);
    loop {
        cx.run_until_parked();
        let mut answered = false;
        for command in helm.commands() {
            if command.path == path {
                held.push(command);
            } else if command.path.ends_with("launch-catalog") {
                helm.reply(command.id, 200, Some(catalog.clone()));
                answered = true;
            } else if command.path.starts_with("/api/launch-history") {
                // The host's history: New's folder default settles from it (a quick launch waits for it).
                history_reads += 1;
                helm.reply(command.id, 200, Some(history.clone()));
                answered = true;
            } else {
                helm.reply(command.id, 200, None);
                answered = true;
            }
        }
        settle(cx);
        if !answered {
            return (held, history_reads);
        }
    }
}

/// Open the launcher on [`command_draft`], press Launch, and return the one create it sent, checking that it sent
/// exactly one and hid.
fn launched(cx: &mut gpui::TestAppContext) -> (FakeHelm, &mut VisualTestContext, FakeCommand) {
    launched_with(cx, command_draft())
}

/// [`launched`] with `draft`, which must be complete.
pub(super) fn launched_with(
    cx: &mut gpui::TestAppContext,
    draft: LaunchDraft,
) -> (FakeHelm, &mut VisualTestContext, FakeCommand) {
    let (helm, cx) = launcher_on(cx, draft);
    pressed(helm, cx)
}

/// [`launched_with`] over the fake helm's first snapshot `state` (`view_tests::launcher_over`), for tests that need
/// another fleet around the launch.
pub(super) fn launched_over(
    cx: &mut gpui::TestAppContext,
    state: Vec<CollectionState>,
    draft: LaunchDraft,
) -> (FakeHelm, &mut VisualTestContext, FakeCommand) {
    let (helm, cx) = super::view_tests::launcher_over(cx, draft, state);
    pressed(helm, cx)
}

/// Press Launch on the open launcher and return the one create it sent, checking that opening sent none, the press
/// sent exactly one, and the launcher hid.
fn pressed(
    mut helm: FakeHelm,
    cx: &mut VisualTestContext,
) -> (FakeHelm, &mut VisualTestContext, FakeCommand) {
    let create = press(&mut helm, cx, "/api/sessions");
    (helm, cx, create)
}

/// Press Launch on the open launcher and return the one request to `path` it sent ([`sent_to`]), checking that nothing
/// to `path` was waiting before the press, the press sent exactly one, and the launcher hid while it is out.
pub(crate) fn press(helm: &mut FakeHelm, cx: &mut VisualTestContext, path: &str) -> FakeCommand {
    assert!(
        sent_to(helm, cx, path).is_empty(),
        "the premise: nothing to {path} before the press"
    );
    test_support::click(cx, "launcher-launch");
    let sent = sent_to(helm, cx, path);
    let [request] = &sent[..] else {
        panic!(
            "one press sent one request to {path}, not {} (the launcher says {:?})",
            sent.len(),
            super::view_tests::name_of(cx, "launcher-refusal")
        );
    };
    assert!(!any_open(cx), "the launcher hid while its request is out");
    request.clone()
}

/// The helm lists session `key` beside `a` (as it does before answering the create that made it) and answers create
/// `id` with that session, as `POST /api/sessions` does.
pub(crate) fn created(helm: &mut FakeHelm, cx: &mut VisualTestContext, id: u64, key: &'static str) {
    created_as(helm, cx, id, &["a", key], session(key));
}

/// [`created`] for any fleet: the helm lists `made` among `order`, then answers create `id` with it.
pub(super) fn created_as(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    id: u64,
    order: &[&str],
    made: crate::session_list::tests::Fixture,
) {
    helm.push(crate::session_list::tests::change(
        crate::session_list::tests::listing_meta(order, order.len() as u64, false),
        std::slice::from_ref(&made),
        &[],
    ));
    settle(cx);
    helm.reply(id, 200, Some(made.entry().value));
    settle(cx);
}

// ---- First messages at exit ------------------------------------------------------------------------------------------

/// A complete New form on host1 that can send an initial prompt without a permissions question.
pub(crate) fn agent_draft() -> LaunchDraft {
    use farhelm_proto::{LaunchHarness, LaunchPermission};
    let mut draft = LaunchDraft::new(Some(1), "~".into(), Some(LaunchPermission::Guarded));
    let _ = draft.choose_harness(LaunchHarness::Codex, None, None);
    draft.choose_permissions(Some(LaunchPermission::Guarded));
    draft
}

/// Edit through the field. Setting the draft before opening would give it the same status as untouched
/// template text. Paste handles tabs and line breaks, and leaves the text on the clipboard.
pub(crate) fn type_prompt(cx: &mut VisualTestContext, text: &str) {
    assert!(draft(cx).prompt.is_empty());
    focus_prompt(cx);
    paste(cx, text);
    assert_eq!(draft(cx).prompt, text);
}

/// Check each count as well as whether to ask at all. Each location needs different advice in the exit question.
#[track_caller]
fn assert_loss(
    cx: &mut VisualTestContext,
    open: usize,
    pending: usize,
    returned: usize,
    unidentified: usize,
) {
    let loss = cx.update(|_, cx| super::launch::exit_loss(cx));
    assert_eq!(
        (
            loss.open(),
            loss.pending(),
            loss.returned(),
            loss.unidentified()
        ),
        (open, pending, returned, unidentified)
    );
    assert_eq!(
        loss.is_empty(),
        open + pending + returned + unidentified == 0
    );
}

/// The loaded template and the user's edit look identical. Only the latter would lose work on exit,
/// including after Redo and with Command hiding the field. Clear and whitespace alone leave nothing at risk.
#[gpui::test]
fn exit_loss_follows_edits_to_a_loaded_prompt(cx: &mut gpui::TestAppContext) {
    use super::view_tests::{Field, focused, has_node};
    use crate::components::EditCommand;
    use farhelm_proto::ui_channel::{Collection, KeyedEntry};

    let literal = "go<U+200B>";
    let edited = "go\u{200b}";
    let templates = CollectionState {
        collection: Collection::Templates,
        meta: test_support::meta(&["message"]),
        entries: vec![KeyedEntry {
            key: "message".into(),
            value: json!({"name":"message", "fields":{"prompt":literal}}),
        }],
    };
    let (mut helm, cx) =
        super::search_view_tests::launcher_with_these_templates(cx, templates, agent_draft());
    super::view_tests::answer_catalog(&mut helm, cx, Some(json!([])));
    test_support::click(cx, "launcher-template-message");
    assert_eq!(draft(cx).prompt, literal);
    assert_loss(cx, 0, 0, 0, 0);

    let edit = |cx: &mut VisualTestContext, command: EditCommand| {
        assert!(focused(cx, Field::Prompt));
        cx.update(|window, cx| window.dispatch_action(command.action(), cx));
        settle(cx);
    };
    focus_prompt(cx);
    test_support::select_all_text(cx);
    paste(cx, edited);
    assert_eq!(draft(cx).prompt, edited);
    assert_loss(cx, 1, 0, 0, 0);
    edit(cx, EditCommand::Undo);
    assert_eq!(draft(cx).prompt, literal);
    assert_loss(cx, 0, 0, 0, 0);
    edit(cx, EditCommand::Redo);
    assert_eq!(draft(cx).prompt, edited);
    assert_loss(cx, 1, 0, 0, 0);
    test_support::click(cx, "launcher-tabs-Command");
    assert!(!has_node(cx, "launcher-prompt-row"));
    assert_eq!(draft(cx).prompt, edited);
    assert_loss(cx, 1, 0, 0, 0);
    test_support::click(cx, "launcher-tabs-Agent");
    click_in_body(cx, "launcher-clear-prompt");
    assert!(draft(cx).prompt.is_empty());
    assert_loss(cx, 0, 0, 0, 0);
    type_prompt(cx, "   ");
    assert_loss(cx, 0, 0, 0, 0);
}

/// A refused Replace with can wait behind its notice while New launches. Even with identical first
/// messages, each form represents work the user can lose. Dismissing a notice keeps its form,
/// deliberately closing the form discards it, and a UI reset drops the remaining draft.
#[gpui::test]
fn exit_loss_keeps_equal_drafts_on_different_forms(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx) = super::entry_tests::window_with(cx, Some("a"));
    let text = "work on the same problem";
    assert!(cx.update(|window, cx| super::entry::open_replace_with("a", window, cx)));
    settle(cx);
    type_prompt(cx, text);
    assert_loss(cx, 1, 0, 0, 0);
    let first = cx.update(|_, cx| super::launch::exit_loss(cx));
    let replace = super::replace_with_tests::pressed(&mut helm, cx);
    assert_eq!(replace.body.unwrap()["with"]["prompt"], text);
    assert_loss(cx, 0, 1, 0, 0);
    keys(cx, "x");
    helm.reply(replace.id, 409, Some(json!("a is busy")));
    settle(cx);
    assert!(notice_posted(cx) && !any_open(cx));
    assert_loss(cx, 0, 0, 1, 0);

    cx.update(|window, cx| {
        let mark = crate::focus::Mark::take(cx);
        assert!(super::view::open(agent_draft(), &mark, window, cx).is_some());
    });
    settle(cx);
    type_prompt(cx, text);
    assert_loss(cx, 1, 0, 1, 0);
    let create = press(&mut helm, cx, "/api/sessions");
    assert_eq!(create.body.unwrap()["prompt"], text);
    assert_loss(cx, 0, 1, 1, 0);
    test_support::click(cx, "notice-open-launcher-LaunchNotStarted");
    assert_eq!(draft(cx).prompt, text);
    assert_loss(cx, 1, 1, 0, 0);

    // Keep a strong handle past Escape so a weak handle alone would still find the discarded draft.
    let closed = cx.update(|window, cx| super::entry::open_launcher(window, cx).unwrap());
    keys(cx, "escape");
    assert!(!any_open(cx));
    assert_loss(cx, 0, 1, 0, 0);
    drop(closed);
    helm.reply(create.id, 409, Some(json!("host1 is not connected")));
    settle(cx);
    assert!(notice_posted(cx) && !any_open(cx));
    test_support::click(cx, "notice-dismiss-LaunchNotStarted");
    assert!(!notice_posted(cx));
    assert_loss(cx, 0, 0, 1, 0);
    assert!(cx.update(super::entry::open_new));
    settle(cx);
    assert_eq!(draft(cx).prompt, text);
    assert_loss(cx, 1, 0, 0, 0);
    assert_ne!(first, cx.update(|_, cx| super::launch::exit_loss(cx)));
    helm.break_channel();
    helm.connect(vec![listing(&["a"], &[session("a")])]);
    settle(cx);
    assert!(!any_open(cx));
    assert_loss(cx, 0, 0, 0, 0);
}

/// Resubmitting an unchanged form doesn't create another copy until a second partial Replace.
/// While waiting, the one message belongs in the pending count. A refusal leaves the old copy alone.
#[gpui::test]
fn exit_loss_counts_an_unchanged_retry_as_pending(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx) = super::entry_tests::window_with(cx, Some("a"));
    assert!(cx.update(|window, cx| super::entry::open_replace_with("a", window, cx)));
    settle(cx);
    type_prompt(cx, "same request");
    for (partial, copies) in [(true, 1), (false, 1), (true, 2)] {
        let replace = super::replace_with_tests::pressed(&mut helm, cx);
        assert_eq!(replace.body.unwrap()["with"]["prompt"], "same request");
        assert_loss(cx, 0, 1, 0, 0);
        if partial {
            helm.reply_marked(
                replace.id,
                500,
                vec![crate::operations::HelmMarker::ReplacementExists],
                Some(json!("The old session is still here.")),
            );
        } else {
            helm.reply(replace.id, 409, Some(json!("a is busy")));
        }
        settle(cx);
        assert_eq!(draft(cx).prompt, "same request");
        assert_loss(cx, 0, 0, 0, copies);
    }
}

/// A partial Replace keeps the submitted copy even if the user edits or closes the returned form.
/// Suppress only that form's unchanged draft. A Clone with the same words is independent.
#[gpui::test]
fn exit_loss_counts_an_unidentified_submission_once(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx) = super::entry_tests::window_with(cx, Some("a"));
    let text = "original work";
    assert!(cx.update(|window, cx| super::entry::open_replace_with("a", window, cx)));
    settle(cx);
    type_prompt(cx, text);
    let replace = super::replace_with_tests::pressed(&mut helm, cx);
    assert_eq!(replace.body.unwrap()["with"]["prompt"], text);
    helm.reply_marked(
        replace.id,
        500,
        vec![crate::operations::HelmMarker::ReplacementExists],
        Some(json!("The old session is still here.")),
    );
    settle(cx);
    assert_eq!(draft(cx).prompt, text);
    assert_loss(cx, 0, 0, 0, 1);
    focus_prompt(cx);
    test_support::select_all_text(cx);
    paste(cx, "changed work");
    assert_eq!(draft(cx).prompt, "changed work");
    assert_loss(cx, 1, 0, 0, 1);
    test_support::click(cx, "copy-unidentified-0");
    assert_eq!(
        cx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some(text)
    );
    keys(cx, "escape");
    assert!(!any_open(cx));
    assert_loss(cx, 0, 0, 0, 1);
    assert!(cx.update(|window, cx| super::entry::open_clone("a", window, cx)));
    settle(cx);
    type_prompt(cx, text);
    assert_loss(cx, 1, 0, 0, 1);
}

/// The listing can report a failed launch and hide it again before the
/// reply tells the launcher which session owns the first message. The
/// offer to copy that message must survive even without a mounted view.
#[gpui::test]
fn a_filtered_launch_failure_precedes_the_create_reply(cx: &mut gpui::TestAppContext) {
    check_hidden_launch(cx, false);
}

/// A complete removal after launch beats even a reply reporting failure.
#[gpui::test]
fn a_deleted_launch_stays_gone_after_the_reply(cx: &mut gpui::TestAppContext) {
    check_hidden_launch(cx, true);
}

/// Let the listing change twice while the create reply is still in transit.
fn check_hidden_launch(cx: &mut gpui::TestAppContext, deleted: bool) {
    use crate::session_list::tests::{change, listing_meta};
    use farhelm_proto::{LaunchHarness, LaunchPermission};
    let mut draft = LaunchDraft::new(Some(1), "~".into(), Some(LaunchPermission::Guarded));
    let _ = draft.choose_harness(LaunchHarness::Codex, None, None);
    draft.choose_permissions(Some(LaunchPermission::Guarded));
    draft.edit_prompt("inspect".into());
    let (mut helm, cx, create) = launched_with(cx, draft);
    let failed = session("b")
        .status(json!({"state":"error", "detail":"launch failed"}))
        .restart_offer("not_captured")
        .terminal_missing();
    helm.push(change(
        listing_meta(&["a", "b"], 2, false),
        std::slice::from_ref(&failed),
        &[],
    ));
    // A complete update that leaves b alone gives no new status for b.
    helm.push(change(
        listing_meta(&["a", "b"], 2, false),
        &[session("a")],
        &[],
    ));
    if deleted {
        helm.push(change(listing_meta(&["a"], 1, false), &[], &["b"]));
        helm.push(change(listing_meta(&["a"], 2, true), &[], &[]));
    } else {
        helm.push(change(listing_meta(&["a"], 2, true), &[], &["b"]));
    }
    settle(cx);
    assert!(cx.update(|_, cx| crate::drafts::unfinished(cx)).is_empty());
    let reply = if deleted { failed } else { session("b") };
    helm.reply(create.id, 200, Some(reply.entry().value));
    settle(cx);
    cx.update(|_, cx| {
        assert_eq!(crate::drafts::unfinished(cx).is_empty(), deleted);
        assert_eq!(crate::drafts::replacement_loss("b", cx), !deleted);
    });
}

/// A host can accept the create and report a missing agent before the reply comes back. Recovery then
/// belongs to the session alone. Copy recovers the exact submitted text and never starts another create.
#[gpui::test]
fn an_accepted_launch_keeps_the_first_message_on_the_failure_card(cx: &mut gpui::TestAppContext) {
    let text = "inspect\n\tthis folder";
    let (mut helm, cx) = launcher_on(cx, agent_draft());
    type_prompt(cx, text);
    // The paste already put the expected text on the clipboard. Make Copy prove it works.
    cx.update(|_, cx| cx.write_to_clipboard(gpui::ClipboardItem::new_string(String::new())));
    let create = press(&mut helm, cx, "/api/sessions");
    assert_eq!(create.body.as_ref().unwrap()["prompt"], text);
    assert_loss(cx, 0, 1, 0, 0);
    let failed = session("b")
        .status(json!({"state":"error", "detail":"launch failed"}))
        .restart_offer("not_captured")
        .terminal_missing();
    created_as(&mut helm, cx, create.id, &["a", "b"], failed);
    assert_loss(cx, 0, 0, 0, 0);
    assert_eq!(selected(cx).as_deref(), Some("b"));
    assert!(
        name_of(cx, "first-message-status")
            .unwrap()
            .contains("may have been delivered")
    );
    test_support::click(cx, "copy-first-message");
    assert_eq!(
        cx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some(text)
    );
    assert!(creates(&mut helm, cx).is_empty());

    // The copy is local even if the host disappears. A captured conversation is evidence of
    // startup on ordinary exit, while the same exit code without that evidence proves nothing.
    let mut update = |row| {
        helm.push(crate::session_list::tests::change(
            crate::session_list::tests::listing_meta(&["a", "b"], 2, false),
            &[row],
            &[],
        ));
        settle(cx);
        // The unavailable card takes over from the strip until the host returns.
        let strip = name_of(cx, "first-message-status");
        let card = name_of(cx, "offline-1-b-5-first-status");
        assert!(strip.is_none() || card.is_none());
        strip.or(card)
    };
    assert!(
        update(
            session("b")
                .status(json!({"state":"error", "detail":"launch failed"}))
                .stale()
        )
        .is_some()
    );
    // An unreadable launch folder can hide the failure without resolving
    // delivery. The only copy must stay available while the host retries.
    assert!(update(session("b").status_lost()).is_some());
    let ended = || session("b").status(json!({"state":"exited", "exit_code":0}));
    assert!(update(ended().restart_offer("resume")).is_none());
    assert!(update(ended().restart_offer("not_captured")).is_some());
    cx.update(|_, cx| {
        let slot = crate::drafts::last_queue("b", cx).unwrap();
        slot.borrow_mut()
            .observe_initial("ledger", None, Some(false), cx);
    });
    helm.push(crate::session_list::tests::change(
        crate::session_list::tests::listing_meta(&["a", "b"], 2, false),
        &[session("b")],
        &[],
    ));
    settle(cx);
    assert!(name_of(cx, "first-message-status").is_none());
    helm.break_channel();
    helm.connect(vec![listing(&["b"], &[session("b")])]);
    settle(cx);
    assert!(cx.update(|_, cx| crate::drafts::last_queue("b", cx).is_none()));
}

/// The session the window has selected.
pub(super) fn selected(cx: &mut VisualTestContext) -> Option<String> {
    cx.update(|_, cx| local_state::selected(cx))
}

/// Whether the notice offering a refused launch is showing.
fn notice_posted(cx: &mut VisualTestContext) -> bool {
    cx.update(|_, cx| notices::waiting_launch(cx).is_some())
}

/// A quick launch can start without showing the agent picker. The marked template must choose
/// Codex (Farhelm) and its permissions without a second choice.
#[gpui::test]
fn a_quick_launch_keeps_the_marked_templates_direct_codex(cx: &mut gpui::TestAppContext) {
    use farhelm_proto::launcher::TemplateFields;
    use farhelm_proto::{LaunchHarness, LaunchPermission};

    let fields = TemplateFields {
        agent: Some(LaunchHarness::CodexDirect),
        host: Some("identity9".into()),
        permissions: Some(Some(LaunchPermission::Guarded)),
        ..Default::default()
    };
    let (mut helm, cx) =
        super::replace_with_tests::window_with_marked_template(cx, session("a"), fields);
    cx.update(crate::templates::quick_launch);
    let [create] = &creates(&mut helm, cx)[..] else {
        panic!("expected one quick launch");
    };
    assert!(!any_open(cx));
    let body = create.body.as_ref().unwrap();
    assert_eq!(body["launch"]["harness"], "codex-direct");
    assert_eq!(body["launch"]["permissions"], "guarded");
    assert!(body["conversation"].is_null());
}

/// R-VQ08N: one intended create "yields one session or a clear error", and R-S5F31: "A submitted launch hides the
/// launcher while pending". This is the submit path every New and Clone goes through, so its body is the contract with
/// the helm's create route. Specified: a press of Launch on a complete Command tab draft sends one `POST /api/sessions`
/// carrying the draft's host, folder and command as the shared client body, and the launcher's dialog closes at once,
/// before any reply.
#[gpui::test]
fn launching_sends_one_create_and_hides_the_launcher(cx: &mut gpui::TestAppContext) {
    let (_helm, _cx, create) = launched(cx);
    let body = create.body.expect("a create carries a body");
    assert_eq!(body["host"], json!(1));
    assert_eq!(body["cwd"], json!("~"));
    assert_eq!(body["command"]["command"], json!("true"));
    assert_eq!(body["confirm_yolo"], json!(false));
}

/// R-C6E1B: "A successful New or Clone opens its session only while the submitted launcher opening is
/// still current and the user has pressed no key or pointer button anywhere in the page since their last answer to
/// it", and then (R-9DXX9) "ordinary sidebar selection" applies. The new row can already be in the sidebar while the
/// Create reply is pending. Selection still follows the reply, which identifies the session that the user's press
/// created.
#[gpui::test]
fn a_launch_the_user_waited_for_opens_its_session(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx, create) = launched(cx);
    let prior_selection = selected(cx);
    let made = session("b");
    let order = &["a", "b"];
    helm.push(crate::session_list::tests::change(
        crate::session_list::tests::listing_meta(order, order.len() as u64, false),
        std::slice::from_ref(&made),
        &[],
    ));
    settle(cx);
    assert!(
        cx.update(|_, cx| {
            crate::session::current_store(cx)
                .expect("a store")
                .read(cx)
                .collections()
                .get::<SessionRow>("b")
                .is_some()
        }),
        "the premise: the new row arrived before the Create reply"
    );
    assert_eq!(selected(cx), prior_selection, "the row alone moves nothing");

    helm.reply(create.id, 200, Some(made.entry().value));
    settle(cx);
    assert_eq!(
        selected(cx).as_deref(),
        Some("b"),
        "the launch opened its session"
    );
    assert!(
        test_support::terminal_focused(cx),
        "as a click on its row would: its terminal took focus"
    );
    assert!(!any_open(cx), "nothing reopened over it");
}

/// The first listing need never contain the new row. A launch on host 1 under host 2 and Running must name
/// the session and keep Running in one query, then show its row selected when the helm serves it (R-9DXX9).
#[gpui::test]
fn a_launch_on_another_host_keeps_the_status_filter(cx: &mut gpui::TestAppContext) {
    use crate::session_list::host_rail::tests::{
        answer_everything, filtered, node, pressed, sent_queries, snapshot,
    };
    use crate::session_list::tests::{change, open_main};
    use crate::test_support::{click, frame};

    let (mut helm, cx) = open_main(cx, snapshot());
    answer_everything(&mut helm);
    click(cx, "host-rail-host-2");
    click(cx, "session-status-Running");
    helm.push(change(filtered(&["a", "b"], 2, 2), &[], &[]));
    assert_eq!(
        sent_queries(&mut helm),
        [
            json!({"host": 2, "selected": "a"}),
            json!({"host": 2, "status": "running", "selected": "a"}),
        ]
    );
    settle(cx);
    let create = launch_to(&mut helm, cx, 1);
    assert_eq!(create.body.unwrap()["host"], 1);
    let made = session("made").host(1);
    helm.push(change(filtered(&["a", "b"], 3, 2), &[], &[]));
    settle(cx);
    let nodes = frame(cx);
    assert!(pressed(&nodes, "host-rail-host-2"));
    assert!(pressed(&nodes, "session-status-Running"));
    assert!(node(&nodes, "session-row-made").is_none());

    helm.reply(create.id, 200, Some(made.entry().value));
    settle(cx);
    assert_eq!(selected(cx).as_deref(), Some("made"));
    helm.push(change(filtered(&["made", "a", "b"], 3, 3), &[made], &[]));
    assert_eq!(
        sent_queries(&mut helm),
        [json!({"status": "running", "selected": "made"})]
    );
    settle(cx);
    let nodes = frame(cx);
    assert!(pressed(&nodes, "host-rail-all"));
    assert!(pressed(&nodes, "session-status-Running"));
    assert_eq!(
        node(&nodes, "session-item-made").unwrap().selected,
        Some(true)
    );
}

/// A blocked mark can arrive before the create reply. The pushed row already matches Waiting, even when
/// the reply still has the create-time unknown status. Dropping Waiting would widen the list unnecessarily.
#[gpui::test]
fn a_launch_keeps_waiting_when_the_pushed_row_is_blocked(cx: &mut gpui::TestAppContext) {
    use crate::session_list::host_rail::tests::{
        answer_everything, filtered, node, pressed, sent_queries, snapshot,
    };
    use crate::session_list::tests::{carrying, change, open_main};
    use crate::test_support::{click, frame};

    let (mut helm, cx) = open_main(cx, snapshot());
    answer_everything(&mut helm);
    click(cx, "session-status-Waiting");
    helm.push(change(carrying(filtered(&[], 2, 0), "a"), &[], &["b"]));
    assert_eq!(
        sent_queries(&mut helm),
        [json!({"status": "waiting", "selected": "a"})]
    );
    settle(cx);
    let create = launch_to(&mut helm, cx, 1);
    assert_eq!(create.body.unwrap()["host"], 1);
    helm.push(change(
        carrying(filtered(&["made"], 3, 1), "a"),
        &[session("made").host(1).blocked()],
        &[],
    ));
    settle(cx);
    assert!(pressed(&frame(cx), "session-status-Waiting"));
    assert!(node(&frame(cx), "session-row-made").is_some());
    assert_eq!(selected(cx).as_deref(), Some("a"));
    let reply = session("made").host(1).status(json!({"state": "unknown"}));
    helm.reply(create.id, 200, Some(reply.entry().value));
    settle(cx);
    assert_eq!(selected(cx).as_deref(), Some("made"));
    assert_eq!(
        sent_queries(&mut helm),
        [json!({"status": "waiting", "selected": "made"})]
    );
}

/// A key press while a launch is out lets the user keep working. Its reply must leave selection alone
/// and open nothing (R-PZA4M).
#[gpui::test]
fn a_launch_the_user_moved_on_from_moves_nothing(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx, create) = launched(cx);
    let id = create.id;
    let before = selected(cx);
    keys(cx, "x");
    created(&mut helm, cx, id, "b");
    assert_eq!(
        selected(cx),
        before,
        "the selection stayed where the user left it"
    );
    assert!(!any_open(cx), "nothing opened");
}

/// Someone who writes to another agent through an input method while a launch is out may produce no key-down at all
/// (R-X3YRT). The launch must leave them there like anyone else who types (R-8E0C9, R-C6E1B), or the rest of their
/// sentence goes to the new session. Specified: a key the input method takes after Launch, then the reply naming b: the
/// selection and focus stay where they were and nothing opens.
#[gpui::test]
fn a_launch_leaves_someone_typing_through_an_input_method_alone(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx, create) = launched(cx);
    let id = create.id;
    let before = selected(cx);
    let focus_before = cx.update(|window, cx| window.focused(cx));
    cx.simulate_event(gpui::ImeConsumedKeyEvent { is_held: false });
    created(&mut helm, cx, id, "b");
    assert_eq!(
        selected(cx),
        before,
        "the selection stayed where the user is typing"
    );
    assert_eq!(
        cx.update(|window, cx| window.focused(cx)),
        focus_before,
        "and so did the keyboard"
    );
    assert!(!any_open(cx), "nothing opened");
}

/// R-1ZYR9: "A refused launch or follow-up question restores the same launcher and draft if the user has not moved on",
/// and every refused launch shows an alert with a warning icon beside Launch, starting "Not launched." before the
/// refusal's own words (R-Q8HQG). The draft must survive, or a refusal costs the user everything they typed. Specified:
/// the helm refuses the create; the same launcher returns with its command and the helm's words after "Not launched.";
/// an edit takes the alert away.
#[gpui::test]
fn a_refused_launch_brings_the_launcher_back_with_the_helms_words(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx, create) = launched(cx);
    let id = create.id;
    helm.reply(id, 409, Some(json!("the folder does not exist")));
    settle(cx);
    assert!(any_open(cx), "the launcher came back");
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Not launched. the folder does not exist")
    );
    assert_eq!(
        read(cx, |launcher, _, _| launcher.draft.command.command.clone()),
        "true",
        "with its draft"
    );
    click_in_body(cx, "launcher-name");
    keys(cx, "n");
    assert_eq!(shown_refusal(cx), None, "an edit takes the refusal away");
}

/// Specified: a 409 saying the folder does not exist brings the launcher back; fixing the folder to `/srv` and pressing
/// Launch sends that folder, and a success opens session b while the user waits. Why: preserving the form must leave it
/// usable for another attempt, not stuck after the refusal ("create dialog surfaces a precondition failure, preserves
/// the form, and creates no session", `e2e/tests/terminal.spec.ts` at `24bc0580`, its second half).
#[gpui::test]
fn a_second_press_after_a_refusal_launches_the_fixed_draft(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx, create) = launched(cx);
    helm.reply(create.id, 409, Some(json!("the folder does not exist")));
    settle(cx);
    assert!(any_open(cx), "the launcher came back");
    super::folder_default_tests::edit_draft(cx, |draft| draft.edit_folder("/srv".into()));
    let retry = press(&mut helm, cx, "/api/sessions");
    assert_eq!(retry.body.as_ref().unwrap()["cwd"], json!("/srv"));
    created(&mut helm, cx, retry.id, "b");
    assert_eq!(selected(cx).as_deref(), Some("b"));
}

/// A create that fails after the host's registry row moved to another installation while it was out comes back with
/// the old launcher's generic words, not the helm's own. Why: those words came from the earlier installation and could
/// describe a machine the draft no longer targets (launcher-enter.spec's "launcher shows a generic refusal after its
/// target changes"). Specified: host1 is retargeted (a new recorded identity) while the create is out, then the create
/// is refused; the launcher returns saying "A launch for an earlier setup was refused" after "Not launched.", never the
/// helm's text.
#[gpui::test]
fn a_refusal_after_the_host_moved_installation_is_generic(cx: &mut gpui::TestAppContext) {
    assert_eq!(
        after_the_host_moved(cx, 409, vec![]).as_deref(),
        Some("Not launched. The previous launch was refused before the host changed.")
    );
}

/// A lost answer leaves the launch in doubt even after the host changes. Don't promise a late report for a
/// request the helm has already stopped waiting for.
#[gpui::test]
fn a_timeout_after_the_host_moved_installation_is_generic(cx: &mut gpui::TestAppContext) {
    assert_eq!(
        after_the_host_moved(cx, 504, vec![]).as_deref(),
        Some(
            "The host changed before it confirmed the previous launch, so that session may still start."
        )
    );
}

/// Even when a host change hides the earlier installation's words, a user waiting for the launch still needs
/// to know where a late failure will appear.
#[gpui::test]
fn a_late_create_on_a_changed_host_still_points_to_notifications(cx: &mut gpui::TestAppContext) {
    let words = after_the_host_moved(cx, 504, vec![crate::operations::HelmMarker::HostReplyBound])
        .expect("the launcher's message");
    assert!(words.contains("Notifications"), "{words}");
    assert!(!words.contains("old-target"), "{words}");
    assert!(!words.contains("Not launched."), "{words}");
}

/// Retarget host1 during the create and check that the store has seen the change before the reply. Otherwise
/// the launcher could still legitimately show the old installation's words.
fn after_the_host_moved(
    cx: &mut gpui::TestAppContext,
    status: u16,
    markers: Vec<crate::operations::HelmMarker>,
) -> Option<String> {
    let (mut helm, cx, create) = launched(cx);
    let mut state = super::view_tests::fixture_hosts(&[0]);
    state.entries[0].value["identity"] = json!("replacement-install");
    helm.push(CollectionChanges {
        collection: state.collection,
        meta: state.meta,
        upsert: state.entries,
        remove: Vec::new(),
    });
    settle(cx);
    let identity = cx.update(|_, cx| {
        let store = crate::session::current_store(cx).expect("a store");
        store
            .read(cx)
            .collections()
            .get::<HostView>(&HostView::key(1))
            .and_then(|host| host.identity.clone())
    });
    assert_eq!(
        identity.as_deref(),
        Some("replacement-install"),
        "the premise: host1 names another installation"
    );
    helm.reply_marked(
        create.id,
        status,
        markers,
        Some(json!("old-target private words")),
    );
    settle(cx);
    assert!(any_open(cx), "the launcher came back");
    shown_refusal(cx)
}

/// A refusal after the user moved on must wait behind a notice until they ask for the launcher
/// (R-1ZYR9, R-JEQ5E). Spaces in Name ask for a generated title, so the notice should offer the
/// draft without quoting an empty name.
#[gpui::test]
fn a_refusal_the_user_moved_on_from_waits_behind_a_notice(cx: &mut gpui::TestAppContext) {
    let mut draft = command_draft();
    draft.edit_name("   ".into());
    let (mut helm, cx, create) = launched_with(cx, draft);
    assert!(create.body.as_ref().unwrap()["title"].is_null());
    let id = create.id;
    keys(cx, "x");
    helm.reply(id, 409, Some(json!("host1 is not connected")));
    settle(cx);
    assert!(
        !any_open(cx),
        "nothing opened over what the user went on to"
    );
    assert!(notice_posted(cx), "the notice offers the launcher");
    let words = test_support::notice_words(cx).expect("the refusal is visible");
    assert!(words.starts_with("Session didn't start."), "{words}");
    assert_eq!(
        name_of(cx, "notice-open-launcher-LaunchNotStarted").as_deref(),
        Some("Open launcher")
    );
    test_support::click(cx, "notice-open-launcher-LaunchNotStarted");
    assert!(any_open(cx), "Open launcher brought it back");
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Not launched. host1 is not connected")
    );
    assert!(!notice_posted(cx), "the notice went with it");
}

/// R-9RDJC: "A held Enter never launches". A single-line field reports Enter on every auto-repeat, so
/// without the launcher's own check a key held down from an earlier dialog would launch the moment the launcher
/// opened. Specified: focus in the Name field; a held Enter there sends nothing and leaves the launcher open; a fresh
/// Enter launches.
#[gpui::test]
fn a_held_enter_in_a_field_never_launches(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, command_draft());
    creates(&mut helm, cx);
    click_in_body(cx, "launcher-name");
    assert!(
        read(cx, |launcher, window, cx| launcher
            .name
            .focus_handle(cx)
            .is_focused(window)),
        "the premise: the Name field has focus"
    );
    test_support::press(cx, "enter", true);
    assert!(
        creates(&mut helm, cx).is_empty(),
        "a held Enter sent nothing"
    );
    assert!(any_open(cx), "and the launcher stayed open");
    keys(cx, "enter");
    assert_eq!(creates(&mut helm, cx).len(), 1, "a fresh Enter launches");
}

/// R-9RDJC: "A held Enter never launches". The host button handles its own Enter, so inject only the
/// repeat with the list closed. An earlier fresh key would hide a broken repeat guard behind a launch already in flight.
#[gpui::test]
fn a_held_enter_on_the_closed_host_button_never_launches(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, command_draft());
    assert!(creates(&mut helm, cx).is_empty());
    test_support::click(cx, "launcher-host");
    assert!(super::view_tests::has_node(cx, "launcher-host-list"));
    keys(cx, "escape");
    assert!(!super::view_tests::has_node(cx, "launcher-host-list"));
    assert!(
        read(cx, |launcher, window, _| launcher
            .host_focus
            .is_focused(window)),
        "the premise: Enter will reach the closed host button"
    );
    test_support::press(cx, "enter", true);
    assert!(creates(&mut helm, cx).is_empty(), "a repeat did not launch");
    assert!(any_open(cx), "the launcher stayed open");
    assert!(!super::view_tests::has_node(cx, "launcher-host-list"));
    keys(cx, "enter");
    assert_eq!(creates(&mut helm, cx).len(), 1, "a fresh Enter launches");
}

/// The notice offers a launcher that lives with the UI session (decided by the maintainer for the migration: drafts do
/// not survive a reset). After a reset there is nothing left for Open launcher to bring back, so a notice still showing
/// would offer nothing. Specified: a refusal the user moved on from posts the notice; the channel breaks and a new UI
/// session connects; the notice is gone.
#[gpui::test]
fn a_reset_withdraws_the_notice_with_its_launcher(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx, create) = launched(cx);
    keys(cx, "x");
    helm.reply(create.id, 409, Some(json!("host1 is not connected")));
    settle(cx);
    assert!(
        notice_posted(cx),
        "the premise: the notice offers the launcher"
    );
    helm.break_channel();
    helm.connect(vec![listing(&["a"], &[session("a")])]);
    settle(cx);
    assert!(
        !notice_posted(cx),
        "the reset took the notice with its launcher"
    );
}

/// Another Enter while a launch is pending counts as new input. The fake helm holds the reply so that the user
/// can tap Enter again immediately after they launch. When the result arrives, the app leaves selection alone.
#[gpui::test]
fn a_second_enter_while_launch_waits_leaves_selection_alone(cx: &mut gpui::TestAppContext) {
    let snapshot = vec![
        listing(&["a"], &[session("a")]),
        super::view_tests::fixture_hosts(&[0]),
        crate::session_list::tests::preferences(&["a"], Some("a")),
    ];
    let (mut helm, cx) = super::view_tests::launcher_over(cx, command_draft(), snapshot);
    creates(&mut helm, cx);
    click_in_body(cx, "launcher-name");
    keys(cx, "enter");
    let sent = creates(&mut helm, cx);
    let [create] = &sent[..] else {
        panic!("one Enter sent one create, not {}", sent.len());
    };
    let id = create.id;
    assert!(!any_open(cx), "the premise: the launcher hid");
    assert!(
        test_support::terminal_focused(cx),
        "a's terminal took focus"
    );
    keys(cx, "enter");
    assert!(
        creates(&mut helm, cx).is_empty(),
        "the next Enter launched nothing else"
    );
    created(&mut helm, cx, id, "b");
    assert_eq!(selected(cx).as_deref(), Some("a"));
    assert_eq!(
        name_of(cx, "launch-started-report").as_deref(),
        Some("Started “b”")
    );
}

/// Work one of the hosts area's dialogs starts, for the exclusion tests: three host-registry changes, and a host
/// settings save, which is not one.
#[derive(Clone, Copy, Debug)]
pub(crate) enum HostChange {
    /// Add host's probe of a new destination, under a fresh host-add key.
    Probe,
    /// A new host's setup, under a fresh host-add key.
    Setup,
    /// A save on a registered host's own key: host1's alias, as its settings dialog sends it.
    HostSave,
    /// Remove host for host2, which the window does not list, so only its kind of work can count it.
    Remove,
}

/// Start `change` in the window's operation store as the hosts area does, and return the path it sends, so a test
/// can find and answer it. The session list's tests use the probe too, to make New unavailable for its triggers (the
/// heading's New, the quick switcher's New row) without staging a launch.
pub(crate) fn start_host_change(cx: &mut VisualTestContext, change: HostChange) -> &'static str {
    use crate::operations::{Command, OpKey, Work};
    use farhelm_helm_client::{ApiPath, Method};
    let (key, command, path) = match change {
        HostChange::Probe => (
            OpKey::new_host_add(),
            crate::hosts::add::probe_command("builder@example.test", "", false, false).unwrap(),
            "/api/hosts/probe",
        ),
        HostChange::Setup => (
            OpKey::new_host_add(),
            Command::new(
                Work::Setup,
                Method::Post,
                ApiPath::api(&["hosts", "provision"]).unwrap(),
                Some(json!({})),
                "POST /api/hosts/provision",
            ),
            "/api/hosts/provision",
        ),
        HostChange::HostSave => (
            OpKey::host("1"),
            Command::new(
                Work::Save,
                Method::Put,
                ApiPath::api(&["hosts", "1", "alias"]).unwrap(),
                Some(json!({ "alias": "builder" })),
                "PUT /api/hosts/[host]/alias",
            ),
            "/api/hosts/1/alias",
        ),
        HostChange::Remove => (
            OpKey::host("2"),
            Command::new(
                Work::RemoveHost,
                Method::Delete,
                ApiPath::api(&["hosts", "2"]).unwrap(),
                None,
                "DELETE /api/hosts/[host]",
            ),
            "/api/hosts/2",
        ),
    };
    cx.update(|_, cx| {
        let operations = crate::session::current_operations(cx).expect("a UI session");
        operations
            .update(cx, |operations, cx| {
                operations.start(&key, command, cx, |_, _| {})
            })
            .expect("the host change started");
    });
    settle(cx);
    path
}

/// R-0762X: "Launches and host-registry changes exclude each other." A launch that picked
/// its host while the registry was changing could aim at an entry the change is about to rewrite, which is why the old
/// app held one token for both. Each kind of change counts: a new host's probe (the migration's orchestrator decided
/// it counts, though the old token left it out) and setup, and a host's removal. Specified: for each, while it is in
/// flight a press of Launch on a complete draft sends no create and says why after "Not launched."; once it is
/// answered, the same press launches.
#[gpui::test]
fn launch_waits_for_a_host_change(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, command_draft());
    assert!(
        creates(&mut helm, cx).is_empty(),
        "the premise: opening sends no create"
    );
    for change in [HostChange::Probe, HostChange::Setup, HostChange::Remove] {
        let path = start_host_change(cx, change);
        cx.run_until_parked();
        let sent = helm.commands();
        let [command] = &sent[..] else {
            panic!(
                "{change:?}: only the host change is out, not {} commands",
                sent.len()
            );
        };
        assert_eq!(
            command.path, path,
            "{change:?}: the premise: the change is in flight"
        );
        test_support::click(cx, "launcher-launch");
        assert!(
            helm.commands().is_empty(),
            "{change:?}: Launch sent nothing"
        );
        assert_eq!(
            shown_refusal(cx).as_deref(),
            Some("Not launched. Wait for the host change to finish"),
            "{change:?}"
        );
        assert!(any_open(cx), "{change:?}: the launcher stayed open");
        helm.reply(command.id, 200, Some(json!({})));
        settle(cx);
        assert_eq!(
            shown_refusal(cx),
            None,
            "{change:?}: the reason went with the change"
        );
    }
    test_support::click(cx, "launcher-launch");
    assert_eq!(
        creates(&mut helm, cx).len(),
        1,
        "with every change answered, Launch launches"
    );
}

/// The migration's orchestrator decided on 2026-11-14 that a launch does not wait for a save of a registered host's
/// settings, its destination and alias included: that window is one short save, and the hosts side is to refuse a
/// destination change during a launch instead. Host1 is a host the window lists, so the save is on a listed host's own
/// key, which an earlier version counted. Specified: while host1's alias save is in flight, a press of Launch on a
/// complete draft sends its create.
#[gpui::test]
fn launch_does_not_wait_for_a_host_settings_save(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, command_draft());
    assert!(
        creates(&mut helm, cx).is_empty(),
        "the premise: opening sends no create"
    );
    assert!(
        cx.update(|_, cx| {
            crate::session::current_store(cx).is_some_and(|store| {
                store
                    .read(cx)
                    .collections()
                    .ordered::<farhelm_proto::ui_channel::HostView>()
                    .iter()
                    .any(|host| host.id == 1)
            })
        }),
        "the premise: host1 is a host the window lists"
    );
    let path = start_host_change(cx, HostChange::HostSave);
    cx.run_until_parked();
    let sent = helm.commands();
    assert!(
        sent.iter().any(|command| command.path == path),
        "the premise: the save is in flight"
    );
    test_support::click(cx, "launcher-launch");
    cx.run_until_parked();
    let creates: Vec<_> = helm
        .commands()
        .into_iter()
        .filter(|command| command.path == "/api/sessions")
        .collect();
    assert_eq!(creates.len(), 1, "Launch launched beside the save");
}

/// Representative reply at the helm's own deadline (R-JEEEJ). The launcher
/// must preserve the message verbatim, even when the user moved on.
pub(super) const TIMED_OUT: &str = "The host didn't answer within 20 seconds. Farhelm is still waiting. \
                                   Check the session list for the result and Notifications for any problems.";

/// Only the helm's own deadline gets this marker. A supervisor can also return 504.
pub(super) fn reply_at_bound(helm: &mut FakeHelm, id: u64) {
    helm.reply_marked(
        id,
        504,
        vec![crate::operations::HelmMarker::HostReplyBound],
        Some(json!(TIMED_OUT)),
    );
}

/// A slow Restart with or Replace with leaves the user where they moved.
/// Its row keeps the helm's words and the notice reopens the launcher with
/// those words alone, since the action may yet succeed.
pub(super) fn times_out_after_moving_on(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    id: u64,
    key: &str,
    work: crate::operations::Work,
) {
    keys(cx, "x");
    reply_at_bound(helm, id);
    settle(cx);
    assert!(!any_open(cx), "nothing opened, since the user moved on");
    let line = cx.update(|_, cx| crate::session_list::outcome::current_line(key, cx));
    let line = line.expect("the row has a line while the launcher waits");
    assert_eq!((line.work, line.message.raw()), (work, TIMED_OUT));
    assert!(matches!(
        line.tone,
        crate::operations::Tone::ReplyBound { .. }
    ));
    test_support::click(cx, "notice-open-launcher-LaunchStillWaiting");
    assert!(any_open(cx), "the notice brought the launcher back");
    assert_eq!(shown_refusal(cx).as_deref(), Some(TIMED_OUT));
}

/// A create still waiting at the helm's deadline may yet start a session (R-JEEEJ).
/// Calling it "Not launched." would invite a second launch of the same draft.
/// The launcher comes back with the helm's words alone and its draft.
#[gpui::test]
fn a_timed_out_create_comes_back_without_not_launched(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx, create) = launched(cx);
    reply_at_bound(&mut helm, create.id);
    settle(cx);
    assert!(any_open(cx), "the launcher came back");
    assert_eq!(shown_refusal(cx).as_deref(), Some(TIMED_OUT));
    assert_eq!(
        read(cx, |launcher, _, _| launcher.draft.command.command.clone()),
        "true",
        "with its draft"
    );
}

/// A create the helm can prove never reached the host carries its marker, and was not launched whatever the status, so
/// it keeps the ordinary lead. Specified: a 504 marked as never accepted by the host shows "Not launched." before the
/// helm's words.
#[gpui::test]
fn a_create_the_host_never_accepted_is_not_launched(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx, create) = launched(cx);
    helm.reply_marked(
        create.id,
        504,
        vec![crate::operations::HelmMarker::CreateUnaccepted],
        Some(json!("the create did not reach host1")),
    );
    settle(cx);
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Not launched. the create did not reach host1")
    );
}

/// The helm stopped waiting when it lost the answer. The session may still start, but no late failure can
/// follow in Notifications. Keep the advice to check before launching again.
#[gpui::test]
fn a_lost_create_answer_does_not_promise_a_notification(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx, create) = launched(cx);
    keys(cx, "x");
    helm.reply(create.id, 504, Some(json!("The host disconnected.")));
    settle(cx);
    let posted = cx.update(|_, cx| notices::posted(cx));
    assert!(
        matches!(posted.as_slice(), [Notice::WaitingLaunch(launch)] if launch.kind == notices::LaunchNotice::MayStillStart)
    );
    let words = posted[0].text();
    assert!(
        words.contains("Check the session list before trying again"),
        "{words}"
    );
    assert!(!words.contains("Notifications"), "{words}");
    test_support::click(cx, "notice-open-launcher-LaunchMayStillStart");
    assert_eq!(shown_refusal(cx).as_deref(), Some("The host disconnected."));
}

/// Only a launch still waiting at the bound can report a late failure. Its notice points to Notifications
/// and brings back the draft with the helm's words when the user asks.
#[gpui::test]
fn a_timed_out_create_the_user_moved_on_from_has_its_own_notice(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx, create) = launched(cx);
    keys(cx, "x");
    reply_at_bound(&mut helm, create.id);
    settle(cx);
    let posted = cx.update(|_, cx| notices::posted(cx));
    assert!(
        matches!(posted.as_slice(), [Notice::WaitingLaunch(launch)] if launch.kind == notices::LaunchNotice::StillWaiting)
    );
    let words = posted[0].text();
    assert!(words.contains("Notifications"), "{words}");
    assert_eq!(
        name_of(cx, "notice-open-launcher-LaunchStillWaiting").as_deref(),
        Some("Open launcher"),
        "its banner offers the launcher"
    );
    test_support::click(cx, "notice-open-launcher-LaunchStillWaiting");
    assert_eq!(shown_refusal(cx).as_deref(), Some(TIMED_OUT));
    assert!(
        cx.update(|_, cx| notices::posted(cx)).is_empty(),
        "the notice went"
    );
}

// ---- The pills -------------------------------------------------------------------------------------------------------

/// Whether the frame painted the line `text` anywhere (the pill's seconds are their own text element).
fn painted(cx: &mut VisualTestContext, text: &str) -> bool {
    crate::session_list::tests::painted(&test_support::frame(cx))
        .iter()
        .any(|line| line == text)
}

/// R-E733N: after about two seconds, a small pill at the bottom of the window shows a spinner, Launching ..., the
/// captured host's name, the session name when supplied, and elapsed seconds, announced once, not every second, and
/// gone when the launcher returns (the old `launch-progress.spec.ts` case "launcher status waits two seconds, counts up
/// and ends on a real refusal"). Without it a slow launch hides the launcher with no sign that anything is happening.
/// Specified: a launch of "slow" on host1 shows nothing for 1.9 seconds; at 2.1 seconds the pill is a status named
/// "Launching “slow” on host1…" painting "2 s", and a second later "3 s" under the same name; a refusal then takes it
/// down and brings the launcher back with the refusal. The words are announced politely, and not again when the seconds
/// change: they stay the same words of the same element.
#[gpui::test]
fn a_slow_launch_shows_its_progress_pill_after_two_seconds(cx: &mut gpui::TestAppContext) {
    let mut draft = command_draft();
    draft.edit_name("slow".into());
    let (mut helm, cx, create) = launched_with(cx, draft);
    test_support::advance(cx, std::time::Duration::from_millis(1_900));
    assert_eq!(
        name_of(cx, "launch-progress"),
        None,
        "nothing before two seconds"
    );
    test_support::advance(cx, std::time::Duration::from_millis(200));
    let name = name_of(cx, "launch-progress");
    assert_eq!(name.as_deref(), Some("Launching “slow” on host1…"));
    assert!(is_status(cx, "launch-progress"));
    const WORDS: &str = "launch-progress-label";
    let said = Some((name.clone().unwrap(), gpui::accesskit::Live::Polite));
    assert_eq!(test_support::announced(cx, WORDS), said);
    let node = test_support::accessible_node(cx, WORDS);
    assert!(painted(cx, "2 s"), "it counts from the press");
    test_support::advance(cx, std::time::Duration::from_secs(1));
    assert!(painted(cx, "3 s"), "and counts up");
    assert_eq!(test_support::announced(cx, WORDS), said);
    assert_eq!(test_support::accessible_node(cx, WORDS), node);
    assert_eq!(name_of(cx, "launch-progress"), name, "under the same name");
    helm.reply(create.id, 409, Some(json!("host1 is not connected")));
    settle(cx);
    assert_eq!(
        name_of(cx, "launch-progress"),
        None,
        "the reply took it down"
    );
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Not launched. host1 is not connected")
    );
}

/// A quick reply must not flash a spinner or leave a counter behind (the old case "a launch answered below the
/// threshold keeps the ordinary refusal"). Specified: a create refused at once shows its refusal, and no pill shows
/// three seconds later.
#[gpui::test]
fn a_quick_reply_shows_no_progress_pill(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx, create) = launched(cx);
    helm.reply(create.id, 400, Some(json!("fixture launch refused")));
    settle(cx);
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Not launched. fixture launch refused"),
        "the premise: the refusal came back"
    );
    test_support::advance(cx, std::time::Duration::from_secs(3));
    assert_eq!(name_of(cx, "launch-progress"), None);
}

/// After the user types elsewhere, an unfiltered launch still needs a brief confirmation. It names the session
/// without a filter warning and disappears after four seconds (R-PZA4M, R-KYPFG).
#[gpui::test]
fn a_launch_that_does_not_open_reports_started(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx, create) = launched(cx);
    keys(cx, "x");
    created(&mut helm, cx, create.id, "made");
    assert_ne!(
        selected(cx).as_deref(),
        Some("made"),
        "the premise: the user moved on, so nothing opened"
    );
    assert_eq!(
        name_of(cx, "launch-started-report").as_deref(),
        Some("Started “made”")
    );
    test_support::advance(cx, std::time::Duration::from_millis(3_900));
    assert!(
        name_of(cx, "launch-started-report").is_some(),
        "up for four seconds"
    );
    test_support::advance(cx, std::time::Duration::from_millis(200));
    assert_eq!(name_of(cx, "launch-started-report"), None);
}

/// The shortcut may displace a success report. Its predecessor's
/// four-second deadline must leave the newer explanation intact.
#[gpui::test]
fn shortcut_wait_replaces_a_started_report(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx, create) = launched(cx);
    keys(cx, "x");
    created(&mut helm, cx, create.id, "made");
    test_support::advance(cx, std::time::Duration::from_secs(3));
    assert_eq!(
        name_of(cx, "launch-started-report").as_deref(),
        Some("Started “made”")
    );
    let wait = "Wait for the host change to finish";
    cx.update(|window, cx| super::launch::report_wait(wait, window, cx));
    test_support::advance(cx, std::time::Duration::from_secs(2));
    assert_eq!(name_of(cx, "launch-started-report").as_deref(), Some(wait));
}

/// The other half of [`a_launch_that_does_not_open_reports_started`]: a launch the user waited for opens its session,
/// and the open session is its own report. Specified: with no press meanwhile, the success opens "made" and shows no
/// "Started" report.
#[gpui::test]
fn a_launch_that_opens_its_session_reports_nothing(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx, create) = launched(cx);
    created(&mut helm, cx, create.id, "made");
    assert_eq!(
        selected(cx).as_deref(),
        Some("made"),
        "the premise: it opened"
    );
    assert_eq!(name_of(cx, "launch-started-report"), None);
}

/// The node drawn under `id` has the status role (the old pill's `role="status"`). The role by itself announces nothing
/// ([`test_support::announced`]).
pub(crate) fn is_status(cx: &mut VisualTestContext, id: &str) -> bool {
    test_support::frame(cx)
        .iter()
        .any(|node| node.element_id.as_deref() == Some(id) && node.role == Some(gpui::Role::Status))
}

/// The seconds must move on in a window behind others too, since the wait is the user's time, while the spinner stops
/// there (R-YHQG8 and R-43P5B: a looping animation runs only in the active window; a count of
/// seconds runs on the ticker's once-a-second clock regardless). Without the clock the count would freeze until
/// something else redrew the pill. Specified: with the pill up and the window deactivated, a second's advance redraws
/// the pill, which then paints "3 s".
#[gpui::test]
fn the_progress_pill_counts_in_an_inactive_window(cx: &mut gpui::TestAppContext) {
    let (_helm, cx, _create) = launched(cx);
    test_support::advance(cx, std::time::Duration::from_millis(2_100));
    assert!(
        is_status(cx, "launch-progress"),
        "the premise: the pill shows"
    );
    cx.deactivate_window();
    settle(cx);
    assert!(
        !cx.update(|window, _| window.is_window_active()),
        "the premise: the window is inactive"
    );
    cx.update(|_, cx| crate::render_count::reset(cx));
    test_support::advance(cx, std::time::Duration::from_secs(1));
    assert!(
        cx.update(|_, cx| crate::render_count::count("launch-progress", cx)) > 0,
        "the clock redrew the pill"
    );
    assert!(painted(cx, "3 s"));
}

/// A slow launch that succeeds while the user is elsewhere hands the one launch pill from its progress to its report,
/// and neither keeps New busy (R-KYPFG: the report "does not keep the launcher or its draft busy").
/// Specified: with the progress pill up and a key pressed meanwhile, the success replaces it with "Started “made”", and
/// New opens while the report shows.
#[gpui::test]
fn a_slow_success_hands_the_pill_to_its_started_report(cx: &mut gpui::TestAppContext) {
    let (mut helm, cx, create) = launched(cx);
    test_support::advance(cx, std::time::Duration::from_millis(2_100));
    assert!(
        is_status(cx, "launch-progress"),
        "the premise: the pill shows"
    );
    keys(cx, "x");
    created(&mut helm, cx, create.id, "made");
    assert_eq!(name_of(cx, "launch-progress"), None, "the progress went");
    assert!(is_status(cx, "launch-started-report"));
    assert_eq!(
        name_of(cx, "launch-started-report").as_deref(),
        Some("Started “made”")
    );
    assert!(cx.update(super::entry::open_new), "New opens meanwhile");
    settle(cx);
    assert!(any_open(cx));
}
