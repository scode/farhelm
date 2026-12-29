//! Tests of the Add host dialog over the helm client's fake: what Add refuses before contacting anything, the probe it
//! sends and the key it runs under, what each kind of reply does to the dialog, and that closing stays possible and
//! harmless while a probe is out.
//!
//! The dialog is opened the way the host rail's Add host will open it: a button in a root view of the test's own,
//! whose click takes a mark and calls [`super::open`] with its own focus handle. The tests reach the open dialog
//! through [`layers::last_opened`] (test builds only). Every step ends in one of the shared harness's step
//! helpers, so the focus and layer invariants are checked after each. Typed text avoids `-` and spaces, which GPUI's
//! simulated input reads as keystroke syntax rather than characters.
//!
//! The helpers are shared with the setup tests (`hosts/setup/tests.rs`), which go on from a probe's plan; the root
//! view draws the Hosts panel beside Add host for them, since a setup refused after the user moved on shows there.

use farhelm_helm_client::Method;
use farhelm_helm_client::fake::FakeHelm;
use farhelm_proto::ui_channel::{
    Collection, CollectionChanges, CollectionState, HostView, KeyedEntry, SshConnectionPurpose,
    SshQuestion, SshQuestionTarget,
};
use gpui::{
    AppContext as _, Context, Entity, FocusHandle, IntoElement, ParentElement as _, Render,
    Styled as _, TestAppContext, VisualTestContext, Window, div, px, size,
};
use serde_json::{Value, json};

use super::{AddHostDialog, refused_before_contact};
use crate::components::{Button, HoverHelp, Role};
use crate::drafts::DraftInput;
use crate::focus::{self, Mark};
use crate::hosts::HostsPanel;
use crate::hosts::tests::{
    aliased, connected, host, hosts, nothing_in_flight, start_work, walk_back_to,
};
use crate::layers;
use crate::operations::{OpKey, Work};
use crate::test_support::{
    self, any_open, click, focused, focused_id, keys, label, one_command, settle, show_next_frame,
    started,
};
use crate::{root, session};

// ---- Helpers -------------------------------------------------------------------------------------------------------

/// The root view the tests open Add host from: the host rail's Add host as a plain button with a focus handle the test
/// holds, after another control standing in for whatever held focus before, and the Hosts panel below them.
struct Rail {
    root: root::Attachment,
    add: FocusHandle,
    panel: Entity<HostsPanel>,
}

impl Render for Rail {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let add = self.add.clone();
        let content = div()
            .size_full()
            .p(px(20.))
            .child(Button::new(
                "elsewhere",
                "Elsewhere",
                HoverHelp::tooltip("A control away from Add host"),
                Role::Button,
            ))
            .child(
                Button::new(
                    "rail-add-host",
                    "Add host",
                    HoverHelp::tooltip("Add host: connect a machine"),
                    Role::Button,
                )
                .focus(&self.add)
                .on_click(move |_, window, cx| {
                    let mark = Mark::take(cx);
                    super::open(&add, &mark, window, cx);
                }),
            )
            .child(div().w(px(340.)).h(px(400.)).child(self.panel.clone()));
        root::wrap(content, &self.root, window, cx)
    }
}

/// The destination the helm already lists, under the alias `build-box`.
const ADDED: &str = "dev@buildbox";

/// The app over the fake helm listing the local host and `build-box` at [`ADDED`], in an active window, with Add host's
/// focus handle. Nothing is open yet.
fn open_rail(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext, FocusHandle) {
    open_rail_with(cx, Vec::new())
}

/// [`open_rail`], with `more` collections in the helm's snapshot beside the hosts (the preference row, say).
pub(crate) fn open_rail_with(
    cx: &mut TestAppContext,
    more: Vec<CollectionState>,
) -> (FakeHelm, &mut VisualTestContext, FocusHandle) {
    let (mut helm, _connection) = started(cx);
    let mut snapshot = vec![hosts(&[
        host(1, "local", connected()),
        aliased(host(2, "ssh", connected()), "build-box", ADDED),
    ])];
    snapshot.extend(more);
    helm.connect(snapshot);
    cx.run_until_parked();
    let add = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let held = add.clone();
    let (_, window) = test_support::open_view(cx, move |window, cx| Rail {
        root: root::attach(window, cx),
        add: held,
        panel: cx.new(HostsPanel::new),
    });
    window.simulate_resize(size(px(1600.), px(1000.)));
    settle(window);
    (helm, window, add)
}

/// Click Add host and check that the dialog opened with focus in the destination field, where every test starts
/// typing (the module docs: "Focus starts in the destination field").
pub(crate) fn open_dialog(cx: &mut VisualTestContext) {
    click(cx, "rail-add-host");
    assert!(any_open(cx), "the premise: Add host opened");
    assert!(
        destination_focused(cx),
        "the premise: focus starts in the destination field"
    );
}

/// Whether the open dialog's destination field holds focus. Keyboard tests use this to check the handoff from the
/// opener.
pub(crate) fn destination_focused(cx: &mut VisualTestContext) -> bool {
    field_focused(cx, |dialog| &dialog.destination)
}

/// Type `text` into the focused field.
pub(crate) fn type_text(cx: &mut VisualTestContext, text: &str) {
    cx.simulate_input(text);
    test_support::check(cx);
}

/// The one command sent since the last call, which must be a probe: its id and body.
pub(crate) fn one_probe(helm: &mut FakeHelm) -> (u64, Value) {
    one_command(helm, Method::Post, "/api/hosts/probe")
}

/// The open dialog's destination field as it reads now; panics if no dialog was opened.
pub(crate) fn destination(cx: &mut VisualTestContext) -> String {
    cx.update(|_, cx| {
        let dialog = layers::last_opened::<AddHostDialog>(cx).expect("a dialog is open");
        dialog.read(cx).destination.input().text(cx).to_string()
    })
}

/// The open dialog's alias field as it reads now; panics if no dialog was opened.
pub(crate) fn alias(cx: &mut VisualTestContext) -> String {
    cx.update(|_, cx| {
        let dialog = layers::last_opened::<AddHostDialog>(cx).expect("a dialog is open");
        dialog.read(cx).alias.input().text(cx).to_string()
    })
}

/// The open dialog's host-add key, which its probe runs under and its setup continues under.
pub(crate) fn dialog_key(cx: &mut VisualTestContext) -> OpKey {
    cx.update(|_, cx| {
        let dialog = layers::last_opened::<AddHostDialog>(cx).expect("a dialog is open");
        dialog.read(cx).key.clone()
    })
}

/// The work in flight on `key`. A test that closes the dialog takes [`dialog_key`] first and reads the work through
/// this, since [`probe_work`] finds the key through the open dialog.
pub(crate) fn work(key: &OpKey, cx: &mut VisualTestContext) -> Option<Work> {
    cx.update(|_, cx| session::current_operations(cx)?.read(cx).in_flight(key))
}

/// The work in flight on the open dialog's key. It panics once the dialog has closed, so that a missing dialog never
/// reads as a free key.
fn probe_work(cx: &mut VisualTestContext) -> Option<Work> {
    let key = dialog_key(cx);
    work(&key, cx)
}

/// Whether the open dialog's alias field holds focus.
pub(crate) fn alias_focused(cx: &mut VisualTestContext) -> bool {
    field_focused(cx, |dialog| &dialog.alias)
}

/// Whether the open dialog's field that `field` picks holds focus.
fn field_focused(cx: &mut VisualTestContext, field: fn(&AddHostDialog) -> &DraftInput) -> bool {
    cx.update(|window, cx| {
        let dialog = layers::last_opened::<AddHostDialog>(cx).expect("a dialog is open");
        field(dialog.read(cx))
            .input()
            .focus_handle(cx)
            .is_focused(window)
    })
}

/// The dialog's error line, as assistive technology reads it.
pub(crate) fn error_line(cx: &mut VisualTestContext) -> Option<String> {
    label(cx, "add-host-error")
}

/// Keep the card clear of the centered form in the rail fixture's 1600×1000 window.
pub(super) fn card_over_add(cx: &mut VisualTestContext) -> crate::layers_tests::Installed {
    crate::layers_tests::install_card(
        cx,
        std::rc::Rc::new(|_| Some(gpui::point(px(1300.), px(700.)))),
    )
}

/// Interrupt the focused exit both ways. Enter on the recovered control must
/// leave the form open without answering the card or starting work at the helm.
pub(in crate::hosts) fn interrupt_exit(
    cx: &mut VisualTestContext,
    helm: &mut FakeHelm,
    exit: &str,
    neutral: &str,
) {
    let card = card_over_add(cx);
    for disappear in [false, true] {
        walk_back_to(cx, exit);
        card.take_focus(cx);
        if disappear {
            card.disappear(cx);
        } else {
            keys(cx, "escape");
        }
        assert_eq!(focused_id(cx).as_deref(), Some(neutral), "from {exit}");
        keys(cx, "enter");
        assert_eq!(focused_id(cx).as_deref(), Some(neutral));
        assert_eq!(card.answers.get(), 0);
        assert!(helm.commands().is_empty(), "Enter after leaving {exit}");
    }
}

// ---- Before the probe is sent --------------------------------------------------------------------------------------

/// Before adding a host, screen reader users need to know why their forwarded key won't work
/// and where to set up either form of Git access.
#[gpui::test]
fn ssh_add_exposes_the_alternatives_to_agent_forwarding(cx: &mut TestAppContext) {
    let (_helm, cx, _) = open_rail(cx);
    open_dialog(cx);
    let help = label(cx, "add-host-forwarding-help").expect("SSH forwarding guidance");
    for phrase in [
        "disables SSH agent forwarding",
        "SSH key on the remote host",
        "GitHub token",
        "Host settings → Credentials",
    ] {
        assert!(help.contains(phrase), "{help}");
    }
}

/// Both SSH fields submit on Enter. Neither one is a safe substitute for
/// Cancel or Close once there is a draft. Deliberate cancellation still works.
#[gpui::test]
fn a_card_never_discards_or_probes_the_ssh_draft(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx);
    open_dialog(cx);
    walk_back_to(cx, "add-host-close");
    let close = test_support::focused_handle(cx);
    assert!(!cx.update(|window, cx| focus::is_destructive(&close, window, cx)));
    keys(cx, "tab tab");
    assert!(destination_focused(cx));
    type_text(cx, "dev@newbox");
    keys(cx, "tab tab");
    assert!(alias_focused(cx));
    type_text(cx, "newbox1");
    for exit in ["add-host-cancel", "add-host-close"] {
        interrupt_exit(cx, &mut helm, exit, "add-host-return");
        assert_eq!(destination(cx), "dev@newbox");
        assert_eq!(alias(cx), "newbox1");
    }
    walk_back_to(cx, "add-host-cancel");
    keys(cx, "enter");
    assert!(!any_open(cx));
    assert!(helm.commands().is_empty());
}

/// R-0JSSM: "Adding a destination that is already a host entry (exactly as typed) is refused, naming that entry, before
/// anything contacts it". The helm refuses it too, but only once the probe gets a planning slot; the app's own check
/// answers at once, which is the only reason it exists (the module docs). Specified: with `build-box` listed at
/// `dev@buildbox`, typing that destination and pressing Enter (Add) sends nothing and shows the helm's own words naming
/// `build-box`; the destination stays in its field; a destination that differs only by case is not a duplicate (exact
/// as typed) and is probed.
#[gpui::test]
fn a_destination_already_added_is_refused_naming_it_without_a_probe(cx: &mut TestAppContext) {
    let (mut helm, cx, _add) = open_rail(cx);
    open_dialog(cx);
    type_text(cx, ADDED);
    // Enter in the field, so focus stays there for the retyping below.
    keys(cx, "enter");
    assert_eq!(helm.commands(), [], "nothing was sent");
    assert_eq!(
        error_line(cx).as_deref(),
        Some(
            "This host is already in your list as \"build-box\". To set it up again, open its menu in Hosts."
        )
    );
    assert_eq!(destination(cx), ADDED, "the destination is kept");

    crate::test_support::select_all_text(cx);
    type_text(cx, "dev@BUILDBOX");
    keys(cx, "enter");
    let (_, body) = one_probe(&mut helm);
    assert_eq!(body["target"]["destination"], "dev@BUILDBOX");
    assert_eq!(error_line(cx), None, "starting the probe cleared the line");
}

/// The alias travels as the new entry's alias, and the old app's client-side shape rules refuse a malformed one at
/// once, in the old app's words, before any probe is sent. Blank means no alias, which the helm reads from `null`.
/// Specified: a control character or 65 characters is refused with the old app's sentence and 64 is allowed;
/// in the dialog, an alias of only spaces is sent as `null`, and Enter in the alias field with 65 characters after them
/// sends nothing and says so.
#[gpui::test]
fn a_blank_alias_is_sent_as_none_and_a_malformed_one_is_refused_before_contact(
    cx: &mut TestAppContext,
) {
    let none: [&HostView; 0] = [];
    let refusal = |alias: &str| {
        refused_before_contact("dev@newbox", alias, none)
            .map(|line| line.accessible_name().to_string())
    };
    assert_eq!(
        refusal("bad\u{7}name").as_deref(),
        Some("Host alias must not contain control characters")
    );
    assert_eq!(refusal(&"a".repeat(64)), None);
    assert_eq!(
        refusal(&"a".repeat(65)).as_deref(),
        Some("Host alias must be at most 64 characters")
    );

    let (mut helm, cx, _add) = open_rail(cx);
    open_dialog(cx);
    type_text(cx, "dev@newbox");
    keys(cx, "tab tab");
    assert!(alias_focused(cx), "the premise: Tab reached the alias");
    keys(cx, "space space enter");
    let (id, body) = one_probe(&mut helm);
    assert_eq!(
        body["new_entry"],
        json!({ "alias": null }),
        "spaces alone are no alias"
    );
    helm.reply(
        id,
        200,
        Some(json!({ "result": "manual", "reason": "no systemd" })),
    );
    settle(cx);

    assert!(
        alias_focused(cx),
        "the premise: the alias field kept focus through the probe"
    );
    type_text(cx, &"a".repeat(65));
    keys(cx, "enter");
    assert_eq!(helm.commands(), [], "Enter in the alias sent nothing");
    assert_eq!(
        error_line(cx).as_deref(),
        Some("Host alias must be at most 64 characters")
    );
}

/// What Add sends is the helm's contract for a new entry: the destination exactly as typed and a `new_entry` with the
/// alias, which is what makes the helm refuse an existing entry rather than set it up again. It runs as the operation
/// store's work under the dialog's own key, so a second Add while it is out sends nothing and the helm never holds two
/// one-use plans for one dialog. Specified: with `dev@newbox` and the alias `newbox1`, Add sends exactly `{"target":
/// {"kind": "ssh", "destination": "dev@newbox"}, "new_entry": {"alias": "newbox1"}}`; the dialog's key holds a probe
/// and Add reads "Checking…"; Add and Enter meanwhile send nothing more.
#[gpui::test]
fn add_sends_the_probe_with_its_new_entry_under_the_dialogs_key(cx: &mut TestAppContext) {
    let (mut helm, cx, _add) = open_rail(cx);
    open_dialog(cx);
    type_text(cx, "dev@newbox");
    keys(cx, "tab tab");
    type_text(cx, "newbox1");
    click(cx, "add-host-submit");
    let (_, body) = one_probe(&mut helm);
    assert_eq!(
        body,
        json!({
            "target": { "kind": "ssh", "destination": "dev@newbox" },
            "new_entry": { "alias": "newbox1" },
        })
    );
    assert_eq!(probe_work(cx), Some(Work::Probe));
    assert_eq!(label(cx, "add-host-submit").as_deref(), Some("Checking…"));

    click(cx, "add-host-submit");
    keys(cx, "enter");
    assert_eq!(
        helm.commands(),
        [],
        "a second Add while the probe is out sent nothing"
    );
}

/// Planning can push a question before its 202. Only the attempt named in that reply belongs to this dialog.
/// Collection changes can carry Ready ahead of Send's receipt. Replay waits for both, so the accepted answer's
/// input mark still lets the setup confirmation open. Send addresses the question, while completion names the attempt.
#[gpui::test]
fn ssh_add_resumes_its_unchanged_probe_after_the_setup_master_answers(cx: &mut TestAppContext) {
    let (mut helm, cx, _add) = open_rail_for_setup(cx);
    open_dialog(cx);
    type_text(cx, "dev@newbox");
    keys(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some("add-host-tailscale"));
    keys(cx, "space tab");
    assert!(alias_focused(cx));
    type_text(cx, "newbox1");
    click(cx, "add-host-submit");
    let (probe, body) = one_probe(&mut helm);
    assert_eq!(body["target"]["tailscale"], true);
    push_questions(
        &mut helm,
        &[
            inline_question("this-check"),
            inline_question("other-check"),
        ],
        &[],
    );
    helm.reply(probe, 202, Some(json!({"attempt": "this-check"})));
    settle(cx);
    assert_eq!(probe_work(cx), Some(Work::Probe));
    assert!(inline_answer_has_focus(cx));
    // A draft has no earlier sessions sign-in to retry.
    assert_eq!(label(cx, "ssh-sign-in-explanation"), None);

    type_text(cx, "123456");
    keys(cx, "enter");
    let (answer, sent) = one_command(
        &mut helm,
        Method::Post,
        "/api/ssh-questions/question-this-check",
    );
    assert_eq!(sent, json!({"action": "send", "answer": "123456"}));
    push_questions(
        &mut helm,
        &[inline_question("other-check")],
        &["question-this-check"],
    );
    setup_completed(
        &mut helm,
        json!({"attempt": "this-check", "result": "ready"}),
    );
    settle(cx);
    assert!(
        helm.commands().is_empty(),
        "the ready result alone must leave the focused Send's mark pending"
    );
    assert_eq!(probe_work(cx), Some(Work::Probe));

    helm.reply(answer, 204, None);
    settle(cx);
    let (probe, replayed) = one_probe(&mut helm);
    assert_eq!(
        replayed, body,
        "discovery must use exactly the confirmed draft"
    );
    helm.reply(
        probe,
        200,
        Some(json!({
            "result": "provisionable", "probe_id": "p-1", "plan": {}, "confirmation": "the plan",
            "steps": { "lead": "lead", "steps": [], "kept": null },
        })),
    );
    settle(cx);
    assert!(
        label(cx, "setup-title").is_some(),
        "the setup confirmation opened"
    );
}

/// Cancellation answers the visible question only. The failed setup master releases the busy draft and keeps both
/// values so the operator can edit them and start an explicit retry.
#[gpui::test]
fn cancel_inline_ssh_sign_in_keeps_the_destination_and_alias(cx: &mut TestAppContext) {
    let (mut helm, cx, _add) = open_rail_for_setup(cx);
    open_dialog(cx);
    type_text(cx, "dev@newbox");
    keys(cx, "tab tab");
    type_text(cx, "newbox1");
    click(cx, "add-host-submit");
    let (probe, _) = one_probe(&mut helm);
    helm.reply(probe, 202, Some(json!({"attempt": "this-check"})));
    push_questions(&mut helm, &[inline_question("this-check")], &[]);
    settle(cx);

    assert!(
        inline_answer_has_focus(cx),
        "the draft owns the visible question"
    );
    // The same header now cancels only the SSH question. It keeps the host
    // fields but will drop an answer as soon as the user starts typing one.
    let field = test_support::focused_handle(cx);
    walk_back_to(cx, "add-host-close");
    let close = test_support::focused_handle(cx);
    assert!(!cx.update(|window, cx| focus::is_destructive(&close, window, cx)));
    test_support::request_focus(cx, &field);
    assert!(inline_answer_has_focus(cx));
    type_text(cx, "1234");
    settle(cx);
    assert!(cx.update(|window, cx| focus::is_destructive(&close, window, cx)));
    keys(cx, "escape");
    let (answer, sent) = one_command(
        &mut helm,
        Method::Post,
        "/api/ssh-questions/question-this-check",
    );
    assert_eq!(sent, json!({"action": "cancel"}));
    push_questions(&mut helm, &[], &["question-this-check"]);
    helm.reply(answer, 204, None);
    setup_completed(
        &mut helm,
        json!({"attempt": "this-check", "result": "failed", "reason": "SSH sign-in stopped"}),
    );
    settle(cx);
    assert!(any_open(cx));
    assert_eq!(destination(cx), "dev@newbox");
    assert_eq!(alias(cx), "newbox1");
    assert_eq!(probe_work(cx), None);
    assert!(helm.commands().is_empty());
}

/// The check can ask its question after a return from an approval card, while focus rests on the
/// host mark. Taking the mark's stop away would move focus to a nearby control such as Close,
/// where Enter cancels the question. Focus stays, and Enter does nothing.
#[gpui::test]
fn a_question_leaves_focus_on_the_host_mark(cx: &mut TestAppContext) {
    let (mut helm, cx, _add) = open_rail_for_setup(cx);
    open_dialog(cx);
    type_text(cx, "dev@newbox");
    click(cx, "add-host-submit");
    let (probe, _) = one_probe(&mut helm);
    helm.reply(probe, 202, Some(json!({"attempt": "this-check"})));
    settle(cx);
    interrupt_exit(cx, &mut helm, "add-host-cancel", "add-host-return");

    push_questions(&mut helm, &[inline_question("this-check")], &[]);
    settle(cx);
    assert!(
        label(cx, "ssh-sign-in-cancel").is_some(),
        "the premise: the question is shown"
    );
    assert!(!inline_answer_has_focus(cx));
    assert_eq!(focused_id(cx).as_deref(), Some("add-host-return"));
    keys(cx, "enter");
    assert!(helm.commands().is_empty(), "the question is unanswered");
    assert_eq!(destination(cx), "dev@newbox");
}

/// Releasing the setup operation must not expose Add to Enter at the end of a password. Dismissal leaves the
/// destination ready for the user to try again, without a second request to the helm.
#[gpui::test]
fn expired_add_question_keeps_the_draft(cx: &mut TestAppContext) {
    let (mut helm, cx, _add) = open_rail_for_setup(cx);
    open_dialog(cx);
    type_text(cx, "dev@newbox");
    click(cx, "add-host-submit");
    let (probe, _) = one_probe(&mut helm);
    helm.reply(probe, 202, Some(json!({"attempt": "this-check"})));
    let asked = inline_question("this-check");
    push_questions(&mut helm, &[asked], &[]);
    settle(cx);
    assert!(inline_answer_has_focus(cx));
    keys(cx, "a b");
    crate::sign_in::tests::expire_question(&mut helm, "question-this-check", &[], cx);
    setup_completed(
        &mut helm,
        json!({"attempt":"this-check", "result":"failed", "reason":"SSH sign-in question expired"}),
    );
    settle(cx);
    assert_eq!(probe_work(cx), None);
    assert!(test_support::focus_in(cx, "ssh-sign-in-expired"));
    keys(cx, "c enter escape");
    assert!(any_open(cx));
    assert_eq!(destination(cx), "dev@newbox");
    assert!(label(cx, "ssh-sign-in-cancel").is_none());
    assert!(helm.commands().is_empty());

    // Recovery can leave the field outside the visible part of the dialog. Tab reveals it as it takes focus.
    for _ in 0..16 {
        if alias_focused(cx) {
            break;
        }
        keys(cx, "tab");
    }
    assert!(alias_focused(cx));
    type_text(cx, "newbox1");
    assert_eq!(alias(cx), "newbox1");
    keys(cx, "enter");
    let (_, body) = one_probe(&mut helm);
    assert_eq!(body["new_entry"]["alias"], "newbox1");
    assert_eq!(body["target"]["destination"], "dev@newbox");
}

/// No question id exists while an SSH peer is still connecting. Closing Add must cancel its attempt, including
/// when the pending reply crosses the dismissal. Otherwise its question can chime with no dialog to answer it.
#[gpui::test]
fn closing_add_before_the_first_question_cancels_its_attempt(cx: &mut TestAppContext) {
    let (mut helm, cx, _add) = open_rail_for_setup(cx);
    for reply_before_close in [false, true] {
        open_dialog(cx);
        type_text(cx, "dev@newbox");
        click(cx, "add-host-submit");
        let (probe, _) = one_probe(&mut helm);
        let key = dialog_key(cx);
        let reply = Some(json!({"attempt": "silent-check"}));
        if reply_before_close {
            helm.reply(probe, 202, reply.clone());
            settle(cx);
        }
        cx.update(|_, cx| {
            let dialog = layers::last_opened::<AddHostDialog>(cx).expect("the draft is open");
            let sign_in = dialog.read(cx).sign_in.as_ref();
            assert_eq!(
                sign_in.map(|pending| pending.attempt.as_str()),
                reply_before_close.then_some("silent-check"),
                "only the 202 associates the attempt with the draft",
            );
            assert!(
                sign_in.is_none_or(|pending| pending.form.is_none()),
                "the host has yet to ask its first question",
            );
        });
        keys(cx, "escape");
        assert!(!any_open(cx));
        if !reply_before_close {
            helm.reply(probe, 202, reply);
            settle(cx);
        }
        let commands = helm.commands();
        assert_eq!(commands.len(), 1);
        assert_eq!(commands[0].method, Method::Post);
        assert_eq!(
            commands[0].path,
            "/api/ssh-sign-in-drafts/silent-check/cancel"
        );
        helm.reply(commands[0].id, 204, None);
        settle(cx);
        assert_eq!(work(&key, cx), None);
    }
}

/// Complete the initial snapshot before pushing incremental changes to the two setup sign-in collections.
fn open_rail_for_setup(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext, FocusHandle) {
    open_rail_with(
        cx,
        vec![
            crate::sign_in::tests::questions(&[]),
            CollectionState {
                collection: Collection::SshSignInCompletions,
                meta: test_support::meta(&[]),
                entries: Vec::new(),
            },
        ],
    )
}

/// Give the question its own address so the answer route cannot pass with the attempt ID.
fn inline_question(attempt: &str) -> SshQuestion {
    SshQuestion {
        id: format!("question-{attempt}"),
        attempt: attempt.into(),
        target: SshQuestionTarget::Draft {
            draft: attempt.into(),
        },
        purpose: SshConnectionPurpose::Setup,
        startup: false,
        new_address: None,
        prompt: "Verification code:".into(),
        first_prompt: true,
        repeated_prompt: false,
        notice: false,
        link: None,
        expires_at: i64::MAX,
    }
}

fn push_questions(helm: &mut FakeHelm, shown: &[SshQuestion], gone: &[&str]) {
    let state = crate::sign_in::tests::questions(shown);
    helm.push(CollectionChanges {
        collection: state.collection,
        meta: state.meta,
        upsert: state.entries,
        remove: gone.iter().map(|id| (*id).into()).collect(),
    });
}

fn setup_completed(helm: &mut FakeHelm, value: Value) {
    helm.push(CollectionChanges {
        collection: Collection::SshSignInCompletions,
        meta: test_support::meta(&["this-check"]),
        upsert: vec![KeyedEntry {
            key: "this-check".into(),
            value,
        }],
        remove: Vec::new(),
    });
}

fn inline_answer_has_focus(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| {
        let dialog = layers::last_opened::<AddHostDialog>(cx).expect("the draft is open");
        let (_, form) = dialog
            .read(cx)
            .sign_in
            .as_ref()
            .and_then(|sign_in| sign_in.form.as_ref())
            .expect("the draft's setup question is open");
        form.read(cx).first_stop(cx).is_focused(window)
    })
}

/// Why this matters: adding a host while a session is being launched is the race the old app's page-wide token kept
/// out; the migration splits that token into each side refusing its own action while the other's work is in flight, and
/// for Add host "a launch" is any work that creates a session on a host. A refusal that sent the probe anyway, or said
/// nothing, would bring the race back or leave the user pressing Add in silence. Specified: with each of a launcher
/// `Launch`, a session's `Restart` and a session's `Replace` in flight in turn, Enter on a new destination sends
/// nothing, the error line says "Add host: not started, a session launch is in progress; try again when it finishes",
/// and the destination is kept; once that work is answered, Enter sends the probe.
#[gpui::test]
fn add_refuses_while_a_session_launch_restart_or_replace_is_in_flight(cx: &mut TestAppContext) {
    let (mut helm, cx, _add) = open_rail(cx);
    open_dialog(cx);
    type_text(cx, "dev@newbox");
    for (work, key) in [
        (Work::Launch, OpKey::new_launch()),
        (Work::Restart, OpKey::session("s1")),
        (Work::Replace, OpKey::session("s2")),
    ] {
        let launch = start_work(&mut helm, cx, work, key);
        keys(cx, "enter");
        assert_eq!(
            helm.commands(),
            [],
            "nothing was sent while {work:?} is out"
        );
        assert_eq!(
            error_line(cx).as_deref(),
            Some("Add host: can't start while a session is launching. Try again once it finishes."),
            "{work:?}"
        );
        assert_eq!(destination(cx), "dev@newbox", "the destination is kept");
        helm.reply(launch, 200, None);
        settle(cx);
        assert!(nothing_in_flight(cx), "the premise: {work:?} settled");
    }
    keys(cx, "enter");
    let (_, body) = one_probe(&mut helm);
    assert_eq!(body["target"]["destination"], "dev@newbox");
    assert_eq!(error_line(cx), None, "starting the probe cleared the line");
}

/// Why this matters: only work that creates a session on a host counts as a launch for Add host; a Stop or a preference
/// save in flight elsewhere has nothing to do with the host registry, and refusing Add for them would block adding a
/// host for no reason. It also tells a refusal of launch-like work apart from a refusal of any work at all. Specified:
/// with a session's `Stop`, then a preference `Save`, in flight in turn, Enter on a new destination sends the probe and
/// shows no error line; each piece of work and its probe settle before the next starts.
#[gpui::test]
fn add_probes_while_work_that_creates_no_session_is_in_flight(cx: &mut TestAppContext) {
    let (mut helm, cx, _add) = open_rail(cx);
    open_dialog(cx);
    type_text(cx, "dev@newbox");
    for (work, key) in [
        (Work::Stop, OpKey::session("s3")),
        (Work::Save, OpKey::preferences()),
    ] {
        let other = start_work(&mut helm, cx, work, key);
        keys(cx, "enter");
        let (probe, body) = one_probe(&mut helm);
        assert_eq!(body["target"]["destination"], "dev@newbox", "{work:?}");
        assert_eq!(error_line(cx), None, "{work:?} refused nothing");
        helm.reply(other, 200, None);
        helm.reply(
            probe,
            200,
            Some(json!({ "result": "manual", "reason": "no systemd" })),
        );
        settle(cx);
        assert!(
            nothing_in_flight(cx),
            "the premise: {work:?} and its probe settled"
        );
    }
}

// ---- The outcomes --------------------------------------------------------------------------------------------------

/// Finding another owner always asks, even when ordinary setup skips its question. Add starts with no credentials
/// selected, so the warning about losing the last copies matters even before the host has a settings page.
/// A queued key can reach Take over before GPUI presents the question, so the answer must wait for the
/// first visible frame. A click on empty space keeps focus on Cancel (R-K8WN2), so the Enter after it takes
/// nothing over, and Take over sends the displayed probe's one-use id on a separate route.
#[gpui::test]
fn a_discovered_owner_requires_takeover_confirmation(cx: &mut TestAppContext) {
    use farhelm_proto::ui_channel::{Collection, KeyedEntry, PREFERENCES_KEY};

    let preferences = CollectionState {
        collection: Collection::Preferences,
        meta: test_support::meta(&[PREFERENCES_KEY]),
        entries: vec![KeyedEntry {
            key: PREFERENCES_KEY.into(),
            value: json!({ "skip_host_setup_confirmation": true }),
        }],
    };
    let (mut helm, cx, add) = open_rail_with(cx, vec![preferences]);
    assert!(
        cx.update(|_, cx| !crate::hosts::setup::asks_first(cx)),
        "the app has read the preference to skip setup confirmation"
    );
    open_dialog(cx);
    type_text(cx, "dev@newbox");
    for probe_id in ["cancelled", "approved"] {
        click(cx, "add-host-submit");
        let (id, _) = one_probe(&mut helm);
        helm.reply(
            id,
            200,
            Some(json!({
                "result": "owned-elsewhere",
                "probe_id": probe_id,
                "owner": {
                    "tag": "ab12",
                    "owner_revision": "owner-1",
                    "connected": true,
                    "last_connected_at": 42,
                }
            })),
        );
        settle(cx);
        assert_eq!(label(cx, "prompt-confirm").as_deref(), Some("Take over"));
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
        assert_eq!(
            label(cx, "host-take-over-summary").as_deref(),
            Some(
                "dev@newbox is managed by another Farhelm (helm ab12). That Farhelm is connected now."
            )
        );
        let warning = label(cx, "host-take-over-credentials").unwrap();
        for phrase in [
            "API",
            "GitHub token",
            "No credentials are selected",
            "remove",
            "last copies",
        ] {
            assert!(
                warning.contains(phrase),
                "{phrase:?} missing from {warning:?}"
            );
        }
        assert!(
            helm.commands().is_empty(),
            "the question alone cannot register a host"
        );
        if probe_id == "cancelled" {
            // The longer disclosure has its own scroll stop. Only the footer padding
            // is empty space here, so clicking there must not arm Take over.
            let footer = cx.debug_bounds("prompt-answers").unwrap();
            cx.simulate_click(
                footer.origin + gpui::point(gpui::px(4.), gpui::px(4.)),
                gpui::Modifiers::none(),
            );
            crate::test_support::check(cx);
            assert_eq!(
                focused_id(cx).as_deref(),
                Some("prompt-cancel"),
                "the empty click kept focus on Cancel"
            );
            keys(cx, "enter");
            assert_eq!(label(cx, "prompt"), None, "Enter cancelled the question");
            assert!(helm.commands().is_empty(), "Cancel leaves the host alone");
            assert_eq!(destination(cx), "dev@newbox");
        }
    }
    // Raw keystrokes, not `keys`: that helper shows the next frame first, which would put the question on screen and
    // let the Enter through, so it could not test input that arrives before the question is presented.
    cx.simulate_keystrokes("tab");
    crate::test_support::check(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    cx.simulate_keystrokes("enter");
    crate::test_support::check(cx);
    assert!(
        helm.commands().is_empty(),
        "input before presentation cannot take over"
    );
    assert_eq!(label(cx, "prompt-confirm").as_deref(), Some("Take over"));
    show_next_frame(cx);
    click(cx, "prompt-confirm");
    let (id, body) = one_command(&mut helm, Method::Post, "/api/hosts/take-over");
    assert_eq!(body, json!({ "probe_id": "approved" }));
    helm.reply(
        id,
        200,
        Some(json!({
            "result": "discovered", "host_id": 3, "build_version": "0.16.0", "host_identity": "id-3"
        })),
    );
    settle(cx);
    assert!(!any_open(cx));
    assert!(focused(cx, &add));
}

/// Once the user moved on, the take-over question must not open (R-V4P1S), but the line in its place has to name the way
/// on (R-0GZCQ): "Another Farhelm manages this host" alone reads as the end of it, although Add would ask.
///
/// Specified: Shift+Tab during the probe, then a report of another owner, opens no question and says to press Add again;
/// pressing Add again probes, and the same report then asks.
#[gpui::test]
fn an_owner_found_after_the_user_moved_on_says_how_to_take_over(cx: &mut TestAppContext) {
    let (mut helm, cx, _add) = open_rail(cx);
    open_dialog(cx);
    type_text(cx, "dev@newbox");
    let report = json!({
        "result": "owned-elsewhere",
        "probe_id": "p-1",
        "owner": {
            "tag": "ab12", "owner_revision": "owner-1", "connected": true, "last_connected_at": 42,
        }
    });
    click(cx, "add-host-submit");
    let (id, _) = one_probe(&mut helm);
    keys(cx, "shift-tab");
    helm.reply(id, 200, Some(report.clone()));
    settle(cx);
    assert_eq!(label(cx, "prompt"), None, "no question opened");
    assert_eq!(
        error_line(cx).as_deref(),
        Some("Another Farhelm (ab12) manages this host. Press Add again to take it over.")
    );

    click(cx, "add-host-submit");
    let (id, _) = one_probe(&mut helm);
    helm.reply(id, 200, Some(report));
    settle(cx);
    assert_eq!(label(cx, "prompt-confirm").as_deref(), Some("Take over"));
    assert!(helm.commands().is_empty(), "nothing is sent unasked");
}

/// R-5JEKM: a running supervisor is registered as it is. The dialog has nothing more to ask, and the new
/// host shows in the pushed hosts list; leaving the dialog open would invite a second Add that the helm refuses as a
/// duplicate. Run under macOS's click rule, where the click on Add host leaves it unfocused: the dialog names Add host,
/// but closing returns focus to where it was before the dialog opened (R-DK175), so not to Add host.
/// Specified: a `discovered` reply closes the dialog and focus goes back to where it was before the click.
#[gpui::test]
fn a_discovered_host_closes_the_dialog(cx: &mut TestAppContext) {
    let (mut helm, cx, add) = open_rail(cx);
    cx.update(|_, cx| focus::set_click_focuses_controls(false, cx));
    let before = focused_id(cx);
    open_dialog(cx);
    type_text(cx, "dev@newbox");
    click(cx, "add-host-submit");
    let (id, _) = one_probe(&mut helm);
    let key = dialog_key(cx);
    helm.reply(
        id,
        200,
        Some(json!({ "result": "discovered", "host_id": 3, "build_version": "0.16.0", "host_identity": "id-3" })),
    );
    settle(cx);
    assert!(!any_open(cx), "the dialog closed");
    assert!(
        !focused(cx, &add) && focused_id(cx) == before,
        "focus went back where it was before the click, not to Add host, which the click never focused"
    );
    assert_eq!(work(&key, cx), None, "the key is free");
}

/// Every answer short of a registered host leaves the user something to correct or to try again, so it shows in the
/// dialog with the destination still there (the old dialog's error line, and R-MBRDM's rule that a host timeout is
/// an ordinary reply). A 200 the app cannot decode may still have registered a host, so it must say so rather
/// than be dropped silently. One such reply is a plan without its steps: the old page kept a plain-text renderer for
/// older helms that sent the plan's text alone (`provisioning.spec.ts`, "unstructured ${operation} plan keeps a named
/// keyboard entry"), but this app's helm is the one built with it and its reply type requires the steps
/// (`farhelm_proto::provisioning::ProbeReply`), so such a reply must not open a confirmation built from nothing.
///
/// For a `manual` reply, a 409 refusal, a multiline SSH failure or a 504, the dialog stays open with
/// the helm's words in its error line, `dev@newbox` still in the destination field, the key free and Add reading "Add"
/// again. For a 200 whose result the app does not know, and for a 200 `provisionable` reply with a probe id, a plan and
/// its text but no steps, no confirmation opens, the dialog stays open with the destination, and the error line says
/// the reply could not be read.
#[gpui::test]
fn manual_setup_refusals_and_the_timeout_show_in_the_dialog_with_the_destination_kept(
    cx: &mut TestAppContext,
) {
    let timeout = "the check did not finish within 20 seconds; it carries on, and if it finds a running Farhelm \
                   supervisor the host is added to the hosts list, otherwise try again";
    let replies = [
        (
            200,
            json!({ "result": "manual", "reason": "this host has no systemd user manager" }),
            "this host has no systemd user manager",
        ),
        (
            409,
            json!("a host is already displayed as \"newbox\""),
            "a host is already displayed as \"newbox\"",
        ),
        (
            502,
            json!("SSH failed\nPermission denied\u{202e}"),
            "SSH failed\nPermission denied<U+202E>",
        ),
        (504, json!(timeout), timeout),
    ];
    let (mut helm, cx, _add) = open_rail(cx);
    open_dialog(cx);
    type_text(cx, "dev@newbox");
    for (status, body, shown) in replies {
        click(cx, "add-host-submit");
        let (id, _) = one_probe(&mut helm);
        helm.reply(id, status, Some(body));
        settle(cx);
        assert!(any_open(cx), "{status}: the dialog stays");
        assert_eq!(error_line(cx).as_deref(), Some(shown), "{status}");
        assert_eq!(
            destination(cx),
            "dev@newbox",
            "{status}: the destination is kept"
        );
        assert_eq!(probe_work(cx), None, "{status}: the key is free");
        assert_eq!(label(cx, "add-host-submit").as_deref(), Some("Add"));
    }

    // Replies the app cannot read: a result newer than it knows, and an older helm's plan with its text but no steps.
    let unreadable = [
        json!({ "result": "something newer" }),
        json!({
            "result": "provisionable",
            "probe_id": "unstructured-setup-plan",
            "plan": {},
            "confirmation": "Plan line 1: inspect the complete host changes before deciding.\n",
        }),
    ];
    for body in unreadable {
        click(cx, "add-host-submit");
        let (id, _) = one_probe(&mut helm);
        helm.reply(id, 200, Some(body.clone()));
        settle(cx);
        assert!(
            cx.debug_bounds("prompt-confirm").is_none(),
            "{body}: no confirmation opened"
        );
        assert!(any_open(cx), "{body}: Add host stays open");
        assert_eq!(
            destination(cx),
            "dev@newbox",
            "{body}: the destination is kept"
        );
        let line = error_line(cx).unwrap_or_default();
        assert!(
            line.starts_with("Couldn't read the helm's response while checking this host: "),
            "{body}: {line}"
        );
    }
}

// ---- Closing while a probe is out ----------------------------------------------------------------------------------

/// The old dialog never held the user behind its probe (`provisioning.spec.ts`, "the add dialog's cancel stays live
/// while discovery is pending"), and a probe can take the helm's whole host-wait bound. Closing drops only the dialog's
/// wait: the probe stays the operation store's work, and its reply then reaches nobody. Specified: with a probe out,
/// Escape closes the dialog and focus goes back to Add host while the store still holds the probe; in a second
/// opening, Cancel does the same; each probe's `discovered` reply then opens nothing and leaves focus on Add host.
#[gpui::test]
fn escape_and_cancel_close_the_dialog_while_a_probe_is_out(cx: &mut TestAppContext) {
    let (mut helm, cx, add) = open_rail(cx);
    for close in ["escape", "add-host-cancel"] {
        open_dialog(cx);
        type_text(cx, "dev@newbox");
        click(cx, "add-host-submit");
        let (id, _) = one_probe(&mut helm);
        let key = dialog_key(cx);
        assert_eq!(work(&key, cx), Some(Work::Probe), "{close}: the premise");
        if close == "escape" {
            keys(cx, "escape");
        } else {
            click(cx, "add-host-cancel");
        }
        assert!(!any_open(cx), "{close} closed the dialog");
        assert!(focused(cx, &add), "{close}: focus went back to Add host");
        assert_eq!(
            work(&key, cx),
            Some(Work::Probe),
            "{close}: the probe goes on without the dialog"
        );

        helm.reply(
            id,
            200,
            Some(json!({ "result": "discovered", "host_id": 3, "build_version": "0.16.0", "host_identity": null })),
        );
        settle(cx);
        assert!(!any_open(cx), "{close}: the reply opened nothing");
        assert!(focused(cx, &add), "{close}: and moved no focus");
    }
}

/// R-V4P1S: once the user has moved on, a result moves no focus and opens nothing. A line in the
/// dialog that is still open does neither, so it shows; and a reply after the dialog closed must not bring anything
/// back, which is what the setup confirmation will rely on. Specified: Shift+Tab during a probe moves focus from Add to
/// Cancel; a `manual` reply then shows its line and focus stays on Cancel; a second probe whose dialog was closed with
/// Escape gets a `provisionable` reply, after which no layer is open and Add host keeps focus.
#[gpui::test]
fn an_answer_after_the_user_moved_on_opens_nothing_and_moves_no_focus(cx: &mut TestAppContext) {
    let (mut helm, cx, add) = open_rail(cx);
    open_dialog(cx);
    type_text(cx, "dev@newbox");
    click(cx, "add-host-submit");
    let (id, _) = one_probe(&mut helm);
    keys(cx, "shift-tab");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("add-host-cancel"),
        "the premise: the user moved on from Add to Cancel"
    );
    helm.reply(
        id,
        200,
        Some(json!({ "result": "manual", "reason": "no systemd" })),
    );
    settle(cx);
    assert_eq!(error_line(cx).as_deref(), Some("no systemd"));
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("add-host-cancel"),
        "the reply moved no focus"
    );

    click(cx, "add-host-submit");
    let (id, _) = one_probe(&mut helm);
    keys(cx, "escape");
    assert!(!any_open(cx), "the premise: the dialog closed");
    helm.reply(
        id,
        200,
        Some(json!({
            "result": "provisionable", "probe_id": "p-2", "plan": {}, "confirmation": "the plan",
            "steps": { "lead": "lead", "steps": [], "kept": null },
        })),
    );
    settle(cx);
    assert!(!any_open(cx), "nothing opened for the late plan");
    assert!(focused(cx, &add), "focus stayed on Add host");
}
