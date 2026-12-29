//! Tests of removing a host from its menu over the helm client's fake: the confirmation (what it shows, its answers'
//! order, where focus starts and returns, its body's keyboard stop), what each answer sends and under which key, the
//! question staying up through its request, Enter on the question itself, removal without asking, where a refused
//! removal shows (inside the question, or under the row without one), a removal the helm says carries on, and the two
//! refusals before anything is sent (a session launch in flight, the host busy).
//!
//! The Hosts panel runs over the reference screens' three hosts (the local host as 1, `build-box` as 2 at
//! `dev@build-box`, `gpu-1` as 3), in a sidebar-wide column so a menu opens beside its row, and Remove is reached by
//! clicking a row's toggle and then the menu's item. Every step ends in one of the shared harness's step helpers, so
//! the focus and layer invariants are checked after each.

use farhelm_helm_client::collections::decode_changes;
use farhelm_helm_client::fake::FakeHelm;
use farhelm_helm_client::{ApiPath, Method};
use farhelm_proto::ui_channel::{
    Collection, CollectionChanges, CollectionState, HelmMarker, HostView, KeyedEntry,
    PREFERENCES_KEY, RemovalOutcome,
};
use gpui::{DriverNode, TestAppContext, VisualTestContext, px, size};
use serde_json::{Value, json};

use crate::components::Role;
use crate::focus::Mark;
use crate::host_text::tests::painted_words;
use crate::hosts::tests::{details_switch, hosts, open_panel_in_column, reference_hosts};
use crate::operations::{Command, NotStarted, OpKey, Work};
use crate::session;
use crate::settings::Refused;
use crate::test_support::{any_open, click, focused_id, frame, keys, meta, notice_words, settle};

/// The helm's refusal of a host whose setup, update or uninstall, or an earlier removal, is running, in its own words.
const BUSY: &str = "This host is busy with another operation, such as a setup, update, uninstall, or an earlier removal \
                    still in progress. Try again after it finishes.";

/// The preference row with "Remove hosts without asking" set to `on`.
pub(in crate::hosts) fn preferences(on: bool) -> CollectionState {
    CollectionState {
        collection: Collection::Preferences,
        meta: meta(&[PREFERENCES_KEY]),
        entries: vec![KeyedEntry {
            key: PREFERENCES_KEY.into(),
            value: json!({ "skip_host_remove_confirmation": on }),
        }],
    }
}

/// The panel over the reference hosts and `more` collections, in a column of the sidebar's width in a window as large
/// as the reference screens'.
pub(in crate::hosts) fn open_hosts(
    cx: &mut TestAppContext,
    more: Vec<CollectionState>,
) -> (FakeHelm, &mut VisualTestContext) {
    let mut snapshot = vec![hosts(&reference_hosts())];
    snapshot.extend(more);
    let (helm, _, cx) = open_panel_in_column(cx, snapshot);
    cx.simulate_resize(size(px(1600.), px(1000.)));
    settle(cx);
    (helm, cx)
}

/// Open `build-box`'s menu from its row's toggle and choose Remove.
pub(in crate::hosts) fn press_remove(cx: &mut VisualTestContext) {
    click(cx, "host-menu-toggle-2");
    assert!(
        node(&frame(cx), "host-menu-remove").is_some(),
        "the premise: Remove is offered"
    );
    click(cx, "host-menu-remove");
}

/// Enabling removal without asking cannot authorize a press on the earlier menu's presented action.
#[gpui::test]
fn remove_waits_for_its_changed_confirmation_choice_to_be_shown(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(false)]);
    assert!(cx.update(|_, cx| super::asks_first(cx)));
    click(cx, "host-menu-toggle-2");
    crate::test_support::show_next_frame(cx);
    let position = crate::test_support::center(cx, "host-menu-remove");
    let preference = preferences(true);
    let changes = decode_changes(CollectionChanges {
        collection: preference.collection,
        meta: preference.meta,
        upsert: preference.entries,
        remove: vec![],
    })
    .unwrap();
    cx.update(|window, cx| {
        let store = session::current_store(cx).unwrap();
        store.update(cx, |store, cx| store.apply(&changes, cx));
        assert!(!super::asks_first(cx));
        window.draw(cx).clear(cx);
        crate::test_support::click_before_redraw(position, window, cx);
    });
    settle(cx);
    assert_eq!(sent(&mut helm), []);
    crate::test_support::show_next_frame(cx);
    click(cx, "host-menu-remove");
    assert_eq!(sent(&mut helm), [("Delete /api/hosts/2".to_owned(), None)]);
}

/// The action can outlive a connection attempt. Freeze the phase when Remove opens, keeping
/// the displayed host and full address, and don't let the next reconnect rewrite the question.
#[gpui::test]
fn remove_freezes_the_current_phase_with_the_shown_target(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(false)]);
    click(cx, "host-menu-toggle-2");
    crate::test_support::show_next_frame(cx);
    let at = crate::test_support::center(cx, "host-menu-remove");
    let mut listed = reference_hosts();
    let host = listed.iter_mut().find(|host| host.id == 2).unwrap();
    host.state = crate::hosts::tests::connecting(2, None);
    let update = |listed: &[HostView]| {
        let hosts = hosts(listed);
        CollectionChanges {
            collection: hosts.collection,
            meta: hosts.meta,
            upsert: hosts.entries,
            remove: vec![],
        }
    };
    let changes = decode_changes(update(&listed)).unwrap();
    cx.update(|window, cx| {
        let store = session::current_store(cx).unwrap();
        store.update(cx, |store, cx| store.apply(&changes, cx));
        window.draw(cx).clear(cx);
        crate::test_support::click_before_redraw(at, window, cx);
    });
    settle(cx);
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Remove host · build-box")
    );
    assert_eq!(
        label(cx, "host-remove-destination").as_deref(),
        Some("dev@build-box")
    );
    assert_eq!(
        label(cx, "host-remove-summary").as_deref(),
        Some("Connecting")
    );
    helm.push(update(&reference_hosts()));
    settle(cx);
    assert_eq!(
        label(cx, "host-remove-summary").as_deref(),
        Some("Connecting")
    );
    assert!(sent(&mut helm).is_empty());
}

/// The node drawn under `id`, if any.
pub(in crate::hosts) fn node(nodes: &[DriverNode], id: &str) -> Option<DriverNode> {
    nodes
        .iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .cloned()
}

/// What a screen reader gets for what was drawn under `id` ([`crate::test_support::spoken`]), if anything.
pub(in crate::hosts) fn label(cx: &mut VisualTestContext, id: &str) -> Option<String> {
    node(&frame(cx), id).and_then(|node| crate::test_support::spoken(&node).map(str::to_owned))
}

/// Every line of text the window painted, joined with single spaces.
pub(in crate::hosts) fn painted(cx: &mut VisualTestContext) -> String {
    let lines: Vec<String> = frame(cx)
        .into_iter()
        .flat_map(|node| node.texts.into_iter().map(|line| painted_words(&line.text)))
        .collect();
    lines
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Only the request UUID varies between attempts. Validate it separately so path comparisons
/// keep checking the full route and reject extra query parameters.
pub(in crate::hosts) fn tagged(path: &str) -> (&str, &str) {
    let (route, request) = path.split_once("?request=").expect("a tagged removal");
    assert_eq!(uuid::Uuid::parse_str(request).unwrap().to_string(), request);
    (route, request)
}

/// Take the single SSH Remove or confirmed Forget sent for build-box. The request tag
/// goes back in the pushed host entry, the envelope id only in the command reply.
pub(in crate::hosts) fn one_removal(
    helm: &mut FakeHelm,
    method: Method,
    path: &str,
) -> (u64, String) {
    let sent = helm.commands();
    assert_eq!(sent.len(), 1, "expected just the removal: {sent:?}");
    let (route, request) = tagged(&sent[0].path);
    assert_eq!((sent[0].method, route), (method, path));
    (sent[0].id, request.to_owned())
}

/// The helm publishes the attempt and its failure on the ordinary host feed, independently
/// of the reply. Drive those two inputs in either order.
pub(in crate::hosts) fn push_report(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    request: &str,
    reason: Option<&str>,
) {
    push_action_report(
        helm,
        cx,
        request,
        reason,
        farhelm_proto::ui_channel::RemovalAction::Remove,
    );
}

/// Keep the action with the attempt when Forget follows a refused Remove.
pub(in crate::hosts) fn push_action_report(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    request: &str,
    reason: Option<&str>,
    action: farhelm_proto::ui_channel::RemovalAction,
) {
    // The main window fixture lists a sandbox beside the three reference hosts. Keep
    // that order and change only this entry, so no other host appears to have gone.
    let (mut host, meta) = cx.update(|_, cx| {
        let store = session::current_store(cx).unwrap();
        let collections = store.read(cx).collections();
        (
            collections
                .get::<HostView>(&HostView::key(2))
                .unwrap()
                .clone(),
            collections.meta(Collection::Hosts).unwrap().clone(),
        )
    });
    host.removal_outcome = Some(RemovalOutcome {
        action,
        request: request.to_owned(),
        reason: reason.map(str::to_owned),
    });
    helm.push(CollectionChanges {
        collection: Collection::Hosts,
        meta,
        upsert: hosts(&[host]).entries,
        remove: vec![],
    });
    settle(cx);
}

/// The visible text can't tell whether the row drew a progress line in the failure color.
pub(in crate::hosts) fn row_tone(cx: &mut VisualTestContext) -> Option<crate::operations::Tone> {
    cx.update(|_, cx| {
        let operations = session::current_operations(cx)?;
        Some(operations.read(cx).removal_line(&OpKey::host("2"))?.tone)
    })
}

/// Every command sent since the last call, as "<method> <path>" with its body, sorted so an assertion does not depend
/// on which of two requests an answer sends first.
fn sent(helm: &mut FakeHelm) -> Vec<(String, Option<Value>)> {
    let mut sent: Vec<(String, Option<Value>)> = helm
        .commands()
        .into_iter()
        .map(|command| {
            (
                format!(
                    "{:?} {}",
                    command.method,
                    if command.method == Method::Delete {
                        tagged(&command.path).0
                    } else {
                        &command.path
                    }
                ),
                command.body,
            )
        })
        .collect();
    sent.sort_by(|a, b| a.0.cmp(&b.0));
    sent
}

/// The work in flight on `build-box`'s key.
pub(in crate::hosts) fn host_work(cx: &mut VisualTestContext) -> Option<Work> {
    cx.update(|_, cx| {
        session::current_operations(cx)?
            .read(cx)
            .in_flight(&OpKey::host("2"))
    })
}

/// Start `work` on `key` in the operation store, as the feature that owns it would, and return the command's id.
pub(in crate::hosts) fn start_work(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    key: OpKey,
    work: Work,
) -> u64 {
    cx.update(|_, cx| {
        let operations = session::current_operations(cx).expect("a UI session");
        let command = Command::new(
            work,
            Method::Post,
            ApiPath::api(&["work"]).unwrap(),
            None,
            "POST /api/work",
        );
        operations.update(cx, |operations, cx| {
            operations.start(&key, command, cx, |_, _| {}).unwrap();
        });
    });
    settle(cx);
    let sent = helm.commands();
    assert_eq!(sent.len(), 1, "the premise: the work went out");
    sent[0].id
}

/// Push the hosts list without `build-box`, as the helm does once it has forgotten it.
pub(in crate::hosts) fn push_removed(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    let listed: Vec<HostView> = reference_hosts()
        .into_iter()
        .filter(|host| host.id != 2)
        .collect();
    let state = hosts(&listed);
    helm.push(CollectionChanges {
        collection: state.collection,
        meta: state.meta,
        upsert: Vec::new(),
        remove: vec![HostView::key(2)],
    });
    settle(cx);
}

// ---- The confirmation ----------------------------------------------------------------------------------------------

/// Reconnecting can sound like an undo. Before the first Enter can remove the host (R-YNKQ8),
/// show the full destination and distinguish the local losses from the remote work and saved
/// credentials that survive. A screen reader needs the same warning as a sighted user.
/// Keep the three answers in order and send nothing until the user chooses one.
#[gpui::test]
fn remove_asks_naming_the_host_its_destination_and_what_removal_keeps(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(false)]);
    press_remove(cx);
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Remove host · build-box")
    );
    let text = painted(cx);
    for shown in [
        "Connected · Farhelm 0.0.0-unreleased",
        "dev@build-box",
        "Farhelm will remove this host from your list. You lose its settings",
        "credential choices",
        "sessions lose their pins, groups, mutes and read marks",
        "without restoring those settings or marks",
        "container templates that use this host",
        "supervisor and sessions keep running",
        "including any credentials Farhelm sent",
        "set each choice to None in Host settings → Credentials",
        "saved credentials stay in Settings → Credentials",
        "Change \"don't ask again\" anytime in Settings (the gear at the bottom of the navigation rail).",
    ] {
        assert!(text.contains(shown), "{shown:?} is drawn: {text}");
    }
    let address = label(cx, "host-remove-destination");
    assert_eq!(address.as_deref(), Some("dev@build-box"));
    assert_eq!(
        label(cx, "host-remove-explanation").as_deref(),
        Some(super::EXPLANATION)
    );
    let answers: Vec<String> = frame(cx)
        .into_iter()
        .filter(|node| {
            node.element_id.as_deref().is_some_and(|id| {
                matches!(
                    id,
                    "prompt-cancel" | "prompt-alternative-0" | "prompt-confirm"
                )
            })
        })
        .filter_map(|node| node.label.map(|label| label.to_string()))
        .collect();
    assert_eq!(answers, ["Cancel", "Remove, don't ask again", "Remove"]);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    assert_eq!(sent(&mut helm), [], "nothing was sent before an answer");
}

/// Cancel keeps the host, and closing a question the user opened returns focus to where it was before it opened
/// (R-DK175): the row's menu toggle only where the click that opened the menu focused it. Both click rules run because
/// the menu names its toggle either way, and only Linux's rule makes the toggle the place focus was. Specified: under
/// macOS's click rule, Cancel closes the question with nothing sent and focus back where it was before the click on
/// `build-box`'s toggle, and Escape does the same after a second Remove; under Linux's rule both leave focus on the
/// toggle.
#[gpui::test]
fn cancel_sends_nothing_and_returns_focus_where_it_was(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(false)]);
    for click_focuses in [false, true] {
        cx.update(|_, cx| crate::focus::set_click_focuses_controls(click_focuses, cx));
        settle(cx);
        // Under Linux's rule the click on the toggle puts focus there; under macOS's focus stays where it was.
        let before = focused_id(cx);
        let expected = if click_focuses {
            Some("host-menu-toggle-2".to_string())
        } else {
            before.clone()
        };
        assert_ne!(
            before.as_deref(),
            Some("host-menu-toggle-2"),
            "the premise: the toggle is unfocused before the click"
        );
        press_remove(cx);
        assert!(any_open(cx), "the premise: the question opened");
        click(cx, "prompt-cancel");
        assert!(!any_open(cx));
        assert_eq!(
            focused_id(cx),
            expected,
            "Cancel, click focuses: {click_focuses}"
        );

        press_remove(cx);
        keys(cx, "escape");
        assert!(!any_open(cx));
        assert_eq!(
            focused_id(cx),
            expected,
            "Escape, click focuses: {click_focuses}"
        );
        assert_eq!(sent(&mut helm), []);
    }
}

/// The question is frozen on the host it named, so it must go when that host does rather than linger over a row that is
/// gone (R-2805S: a dialog goes "when the thing it is about is gone"). Specified: with the question
/// open, a pushed hosts list without `build-box` closes it, and nothing is sent.
#[gpui::test]
fn the_question_closes_when_its_host_is_gone(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(false)]);
    press_remove(cx);
    assert!(any_open(cx), "the premise: the question opened");
    push_removed(&mut helm, cx);
    assert!(!any_open(cx));
    assert_eq!(sent(&mut helm), []);
}

/// R-A06TZ: "A region whose content holds nothing focusable gets its own tab stop
/// with an accessible name." The removal question's body (the destination and what removing does)
/// is text, and a keyboard user must be able to scroll it into view before answering (the old app's "remove-host
/// scrollports have keyboard entry points" and "the remove-host explanation is keyboard-scrollable"). Specified: the
/// menu's Remove opens the question with focus on Remove, and Tab from there reaches the body's stop, a region named
/// "Host removal details" as the old dialog's was.
#[gpui::test]
fn the_removal_questions_body_has_a_stop_that_tab_reaches(cx: &mut TestAppContext) {
    let (_helm, cx) = open_hosts(cx, vec![preferences(false)]);
    press_remove(cx);
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("prompt-confirm"),
        "the premise: focus starts on Remove"
    );
    keys(cx, "tab");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("prompt-body-stop"),
        "Tab reaches the body's stop"
    );
    let stop = node(&frame(cx), "prompt-body-stop").expect("the stop is drawn");
    assert_eq!(
        (stop.role, stop.label.as_deref()),
        (Some(Role::Region), Some("Host removal details"))
    );
}

// ---- The answers ---------------------------------------------------------------------------------------------------

/// Remove sends the helm's own route for forgetting a host, naming it by registry id, under the host's key, so the
/// host's other actions wait for it. The question stays up while it runs, as the old dialog did, so a refusal has
/// somewhere to show; it goes once the helm forgets the host, which is the success. Specified: Remove sends
/// `DELETE /api/hosts/2` without a body as the host key's `RemoveHost` work and leaves the question open with focus on
/// Remove; after the pushed list drops the host the question has closed and the row is gone, and the helm's empty
/// reply frees the key with nothing open. (Where focus goes once the toggle is gone is the focus coordinator's
/// recovery; the harness checks after every step that something holds it.)
#[gpui::test]
fn remove_sends_the_delete_under_the_hosts_key(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(false)]);
    press_remove(cx);
    click(cx, "prompt-confirm");
    assert!(any_open(cx), "the question stays up while the removal runs");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    let commands = helm.commands();
    assert_eq!(commands.len(), 1, "one command: {commands:?}");
    assert_eq!(
        (commands[0].method, tagged(&commands[0].path).0),
        (Method::Delete, "/api/hosts/2")
    );
    assert_eq!(commands[0].body, None);
    assert_eq!(host_work(cx), Some(Work::RemoveHost));

    push_removed(&mut helm, cx);
    assert!(!any_open(cx), "the question went with its host");
    helm.reply(commands[0].id, 200, Some(json!({})));
    settle(cx);
    assert_eq!(host_work(cx), None, "the reply frees the key");
    assert!(node(&frame(cx), "host-row-2").is_none(), "the row is gone");
    assert!(!any_open(cx), "and nothing opened");
}

/// The old dialog stayed up through its request and showed the helm's refusal inside it, then sent focus to Cancel so
/// that Enter or Escape dismisses the refusal rather than sending the refused removal again. A question that closed
/// instead would leave the user reading the refusal somewhere else, and one that showed it under the row as well would
/// report it twice. While the request is out the answer is already sent, so a dismissal must not close the question
/// either: a refusal would have nowhere to show, and a closed question would read as a cancelled removal that may
/// still happen (the old "Remove keeps its dialog open through a refused request: ${dismissal}", which also pressed the
/// header close, which this question does not have, a recorded deviation). Specified: with the `DELETE /api/hosts/2`
/// out and focus in the question, Escape and a click on Cancel each leave the question open, send nothing and leave
/// the removal in flight. The helm's 409 leaves the question open with both lines of the reason, focus
/// on Cancel, and nothing under `build-box`'s row, whose Details switch stays off
/// and whose row stays closed (the old "a failed removal stays visible with details collapsed"); Remove pressed again
/// sends a second `DELETE /api/hosts/2`, which clears the reason, and once the helm forgets the host the question
/// closes.
#[gpui::test]
fn a_refused_removal_keeps_the_question_up_with_the_reason(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(false)]);
    assert!(
        !details_switch(&frame(cx)) && node(&frame(cx), "host-detail-2-0").is_none(),
        "the premise: Details is off and build-box's row is closed"
    );
    press_remove(cx);
    click(cx, "prompt-confirm");
    let commands = helm.commands();
    assert_eq!(commands.len(), 1, "the premise: the removal went out");
    assert_eq!(host_work(cx), Some(Work::RemoveHost));
    let focused = focused_id(cx);
    assert!(
        matches!(focused.as_deref(), Some("prompt-confirm" | "prompt-cancel")),
        "the premise: focus is in the question, where Escape goes: {focused:?}"
    );
    keys(cx, "escape");
    assert!(any_open(cx), "Escape left the question open");
    click(cx, "prompt-cancel");
    assert!(any_open(cx), "Cancel left the question open");
    assert_eq!(sent(&mut helm), [], "nothing more was sent");
    assert_eq!(
        host_work(cx),
        Some(Work::RemoveHost),
        "the removal is still out"
    );

    let reason = format!("{BUSY}\nRetry later.");
    helm.reply(commands[0].id, 409, Some(json!(reason)));
    settle(cx);
    assert!(any_open(cx), "the question stayed up");
    assert_eq!(
        label(cx, "host-remove-refused"),
        Some(format!("Couldn't remove this host: {reason}"))
    );
    let text = crate::session_list::tests::texts_within(&frame(cx), "host-remove-refused");
    for line in [BUSY, "Retry later."] {
        assert!(
            text.iter()
                .any(|t| crate::host_text::tests::paints_isolated(&t.text, line))
        );
    }
    // Focus is on Cancel because this test clicked it while the removal was out (a click focuses a control under the
    // Linux click rule), so the refusal leaves it there; the refusal's own move to Cancel is pinned by
    // `cancel_after_a_refusal_returns_focus_to_the_rows_toggle` and the prompt's refusal-focus tests.
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert_eq!(
        label(cx, "host-error-2"),
        None,
        "the row does not report it a second time"
    );
    // The old "a failed removal stays visible with details collapsed": the refusal changes no one's Details choice
    // and opens no row behind the question.
    assert!(!details_switch(&frame(cx)), "Details is still off");
    assert!(
        node(&frame(cx), "host-detail-2-0").is_none(),
        "build-box's row is still closed"
    );

    click(cx, "prompt-confirm");
    let retry = helm.commands();
    assert_eq!(
        retry
            .iter()
            .map(|command| (command.method, tagged(&command.path).0))
            .collect::<Vec<_>>(),
        [(Method::Delete, "/api/hosts/2")],
        "Remove sent the removal again"
    );
    assert_eq!(
        label(cx, "host-remove-refused"),
        None,
        "the retry cleared the reason"
    );
    push_removed(&mut helm, cx);
    helm.reply(retry[0].id, 200, Some(json!({})));
    settle(cx);
    assert!(!any_open(cx), "the retry's success closed the question");
}

/// A press a test makes while the removal is out: a key or a click.
type Press = fn(&mut VisualTestContext);

/// R-HJR7J and R-53Q3V: any key press or click the user makes while the removal is out counts as moving on, and a
/// refusal arriving after that leaves focus where it is rather than taking it to Cancel; the refusal still shows in the
/// question. The Escape row is the one only that rule passes: Escape moves no focus while the answer is out, so focus
/// is still on Remove, where a rule looking only at which control holds focus would move it to Cancel. Specified: after
/// Remove sends `DELETE /api/hosts/2`, Shift-Tab to "Remove, don't ask again", in a second run a click on it, and in a
/// third Escape (which leaves focus on Remove) is pressed while the removal is out; the helm's 409 then shows "Farhelm
/// refused this action: " and the helm's words inside the still-open question, and focus stays where the press left
/// it.
#[gpui::test]
fn a_refusal_after_the_user_moved_on_leaves_focus_where_they_put_it(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(false)]);
    let moves: [(&str, Press, &str); 3] = [
        (
            "Shift-Tab",
            |cx| keys(cx, "shift-tab"),
            "prompt-alternative-0",
        ),
        (
            "a click",
            |cx| click(cx, "prompt-alternative-0"),
            "prompt-alternative-0",
        ),
        ("Escape", |cx| keys(cx, "escape"), "prompt-confirm"),
    ];
    for (how, move_on, put) in moves {
        press_remove(cx);
        click(cx, "prompt-confirm");
        let commands = helm.commands();
        assert_eq!(
            commands
                .iter()
                .map(|command| (command.method, tagged(&command.path).0))
                .collect::<Vec<_>>(),
            [(Method::Delete, "/api/hosts/2")],
            "{how}, the premise: the removal went out"
        );
        move_on(cx);
        assert_eq!(
            focused_id(cx).as_deref(),
            Some(put),
            "{how}, the premise: where the press left focus"
        );
        helm.reply(commands[0].id, 409, Some(json!(BUSY)));
        settle(cx);
        assert!(any_open(cx), "{how}: the question stayed up");
        assert_eq!(
            label(cx, "host-remove-refused"),
            Some(format!("Couldn't remove this host: {BUSY}")),
            "{how}: the reason shows in the question"
        );
        assert_eq!(
            focused_id(cx).as_deref(),
            Some(put),
            "{how}: focus stays where the user put it"
        );
        click(cx, "prompt-cancel");
        assert!(!any_open(cx), "{how}: Cancel closed it for the next run");
    }
}

/// After a refusal, focus sits on Cancel so that the refusal is dismissed rather than resent; dismissing it must then
/// close the question the way Cancel always does, back on the control that opened it, without bringing the refusal
/// back under the row it was dropped from. Specified: after the helm's 409 to Remove, Cancel closes the question with
/// focus on `build-box`'s menu toggle, nothing under its row, and nothing more sent.
#[gpui::test]
fn cancel_after_a_refusal_returns_focus_to_the_rows_toggle(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(false)]);
    press_remove(cx);
    click(cx, "prompt-confirm");
    let commands = helm.commands();
    assert_eq!(commands.len(), 1, "the premise: the removal went out");
    helm.reply(commands[0].id, 409, Some(json!(BUSY)));
    settle(cx);
    assert!(
        label(cx, "host-remove-refused").is_some(),
        "the premise: the question shows the refusal"
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));

    click(cx, "prompt-cancel");
    assert!(!any_open(cx));
    assert_eq!(focused_id(cx).as_deref(), Some("host-menu-toggle-2"));
    assert_eq!(label(cx, "host-error-2"), None, "the refusal stays dropped");
    assert_eq!(sent(&mut helm), []);
}

/// The question's subject closes it once the helm stops listing the host, but that proof needs a host list the window
/// can trust: while the hosts collection is not available (a failed refresh, say), the helm's success is the only
/// thing that can close it, and a question left frozen there would hold Escape until a reset. Specified: the helm's
/// 200 to Remove, with no host list pushed after it, closes the question with focus back on `build-box`'s menu
/// toggle, whose row is still drawn.
#[gpui::test]
fn the_helms_success_closes_the_question_without_a_host_list(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(false)]);
    press_remove(cx);
    click(cx, "prompt-confirm");
    let commands = helm.commands();
    assert_eq!(commands.len(), 1, "the premise: the removal went out");
    assert!(any_open(cx), "the premise: the question is still up");
    helm.reply(commands[0].id, 200, Some(json!({})));
    settle(cx);
    assert!(
        node(&frame(cx), "host-row-2").is_some(),
        "the premise: no host list dropped the row"
    );
    assert!(!any_open(cx), "the success closed the question");
    assert_eq!(focused_id(cx).as_deref(), Some("host-menu-toggle-2"));
}

/// R-1AZV3: with "Remove hosts without asking" on there is no question to hold a refusal, and Remove is offered in the
/// rail's menu too, where a message under the host's row in Hosts would go unseen. The short refusal dialog that the
/// host's other commands use says it to a user who is still waiting.
///
/// Specified: a 409 to Remove opens "Remove host · build-box" with the helm's words, without Remove as the way on (the
/// helm didn't mark it so). Nothing shows under the row, then or after Close, which returns focus to the row's toggle.
#[gpui::test]
fn without_asking_a_refused_removal_opens_the_refusal_dialog(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(true)]);
    press_remove(cx);
    let commands = helm.commands();
    assert_eq!(commands.len(), 1, "the premise: the removal went out");
    helm.reply(commands[0].id, 409, Some(json!(BUSY)));
    settle(cx);
    assert_eq!(
        label(cx, "host-refusal-title").as_deref(),
        Some("Remove host · build-box")
    );
    assert_eq!(label(cx, "host-refusal-reason").as_deref(), Some(BUSY));
    assert_eq!(label(cx, "host-refusal-remove"), None);
    assert_eq!(label(cx, "host-error-2"), None);
    click(cx, "host-refusal-done");
    assert!(!any_open(cx));
    assert_eq!(label(cx, "host-error-2"), None, "after Close");
    assert_eq!(focused_id(cx).as_deref(), Some("host-menu-toggle-2"));
}

/// An SSH host's removal can outlast the helm's reply bound too. Its question has nothing left to ask then and closes,
/// but its row has no "being deleted" state to show, so without the helm's words the user would see an unchanged host
/// and no reason. Specified: with the question asked, a marked 504 closes it and shows the helm's words alone under
/// `build-box`, without the refusal's "Couldn't remove this host:". With "Remove hosts without asking" on, the 504 shows
/// the same words there.
#[gpui::test]
fn a_late_removal_closes_the_question_and_says_so_under_the_row(cx: &mut TestAppContext) {
    let words = "Removing this host is still in progress.";
    let (mut helm, cx) = open_hosts(cx, vec![preferences(false)]);
    for asks in [true, false] {
        press_remove(cx);
        assert_eq!(any_open(cx), asks, "the premise: whether Remove asks");
        if asks {
            click(cx, "prompt-confirm");
        }
        let commands = helm.commands();
        assert_eq!(commands.len(), 1, "the premise: the removal went out");
        assert_eq!(
            label(cx, "host-error-2"),
            None,
            "the premise: the row shows no earlier answer"
        );
        helm.reply_marked(
            commands[0].id,
            504,
            vec![HelmMarker::RemovalContinues],
            Some(json!(words)),
        );
        settle(cx);
        assert!(!any_open(cx), "asked {asks}: no question is left open");
        assert_eq!(
            row_tone(cx),
            Some(crate::operations::Tone::Notice { host: 2 })
        );
        assert_eq!(
            label(cx, "host-removal-2").as_deref(),
            Some(words),
            "asked {asks}: the row shows the helm's words alone"
        );
        let on = preferences(true);
        helm.push(CollectionChanges {
            collection: on.collection,
            meta: on.meta,
            upsert: on.entries,
            remove: Vec::new(),
        });
        settle(cx);
    }
}

/// The second command can start before the first one's failure is pushed. Only the
/// second tag may settle that row, including when its own failure beats the reply.
#[gpui::test]
fn only_the_current_removal_can_change_the_row(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(true)]);
    press_remove(cx);
    let (first, old) = one_removal(&mut helm, Method::Delete, "/api/hosts/2");
    helm.reply_marked(
        first,
        504,
        vec![HelmMarker::RemovalContinues],
        Some(json!("Removing this host is still in progress.")),
    );
    settle(cx);
    assert_eq!(
        row_tone(cx),
        Some(crate::operations::Tone::Notice { host: 2 })
    );
    press_remove(cx);
    let (second, current) = one_removal(&mut helm, Method::Delete, "/api/hosts/2");
    assert_ne!(current, old);
    push_report(&mut helm, cx, &old, Some("old failure"));
    assert_eq!(label(cx, "host-removal-2"), None, "new work owns the row");
    push_report(&mut helm, cx, &current, Some("Try Remove again\u{202e}."));
    helm.reply_marked(
        second,
        504,
        vec![HelmMarker::RemovalContinues],
        Some(json!("Removing this host is still in progress.")),
    );
    settle(cx);
    assert_eq!(row_tone(cx), Some(crate::operations::Tone::Danger));
    assert_eq!(
        label(cx, "host-removal-2").as_deref(),
        Some("Try Remove again<U+202E>.")
    );
    push_report(&mut helm, cx, &old, Some("old failure"));
    assert_eq!(
        label(cx, "host-removal-2").as_deref(),
        Some("Try Remove again<U+202E>.")
    );
    assert!(!any_open(cx));
    assert!(
        helm.commands().is_empty(),
        "a late failure never starts an offer check"
    );
}

/// The reply code and even the words can also come from a plain timeout. Only
/// the helm's marker establishes that anything is still running.
#[gpui::test]
fn a_timeout_without_the_marker_is_a_refusal(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(false)]);
    press_remove(cx);
    click(cx, "prompt-confirm");
    let (id, _) = one_removal(&mut helm, Method::Delete, "/api/hosts/2");
    helm.reply(id, 504, Some(json!("timed out")));
    settle(cx);
    assert_eq!(
        label(cx, "host-remove-refused").as_deref(),
        Some("Couldn't remove this host: timed out")
    );
    assert_eq!(label(cx, "host-error-2"), None);
}

/// Losing the UI session discards every local waiter. Only the new snapshot
/// may bring a report back, including a failure that occurred during the break.
#[gpui::test]
fn a_reset_rebuilds_the_removal_line_from_the_host(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(true)]);
    press_remove(cx);
    let (id, request) = one_removal(&mut helm, Method::Delete, "/api/hosts/2");
    helm.reply_marked(
        id,
        504,
        vec![HelmMarker::RemovalContinues],
        Some(json!("Removing this host is still in progress.")),
    );
    settle(cx);
    assert_eq!(
        row_tone(cx),
        Some(crate::operations::Tone::Notice { host: 2 })
    );
    helm.break_channel();
    settle(cx);
    let mut current = reference_hosts();
    current
        .iter_mut()
        .find(|host| host.id == 2)
        .unwrap()
        .removal_outcome = Some(RemovalOutcome {
        action: farhelm_proto::ui_channel::RemovalAction::Forget,
        request,
        reason: None,
    });
    helm.connect(vec![hosts(&current)]);
    settle(cx);
    assert_eq!(
        label(cx, "host-removal-2").as_deref(),
        Some("Forgetting this host is still in progress.")
    );
    helm.break_channel();
    settle(cx);
    current
        .iter_mut()
        .find(|host| host.id == 2)
        .unwrap()
        .removal_outcome
        .as_mut()
        .unwrap()
        .reason = Some("The machine answered.".into());
    helm.connect(vec![hosts(&current)]);
    settle(cx);
    assert_eq!(
        label(cx, "host-removal-2").as_deref(),
        Some("The machine answered.")
    );
    helm.break_channel();
    settle(cx);
    helm.connect(vec![hosts(&reference_hosts())]);
    settle(cx);
    assert!(node(&frame(cx), "host-row-2").is_some());
    assert_eq!(row_tone(cx), None);
}

/// "Remove, don't ask again" is the old app's permanent answer: it removes this host and turns on the shared preference
/// that skips the question next time, which Settings shows and can turn off (`settings.spec.ts`, "settings reverses a
/// permanent removal answer without reloading"). Specified: it sends `DELETE /api/hosts/2` and `PUT /api/preferences`
/// with only `{"skip_host_remove_confirmation": true}`, in either order, and the question stays up while the removal
/// runs.
#[gpui::test]
fn the_permanent_answer_also_stops_asking(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(false)]);
    press_remove(cx);
    click(cx, "prompt-alternative-0");
    assert!(any_open(cx), "the question stays up while the removal runs");
    assert_eq!(
        sent(&mut helm),
        [
            (format!("{:?} /api/hosts/2", Method::Delete), None),
            (
                format!("{:?} /api/preferences", Method::Put),
                Some(json!({ "skip_host_remove_confirmation": true }))
            ),
        ]
    );
}

/// The permanent answer's preference save is separate from the removal, and the question may have closed by the time
/// it is refused, so the refusal must show somewhere or the user believes the next removal will not ask. Specified: a
/// 500 to the preference save shows "Remove hosts without asking:" and the helm's words on the Hosts panel's line; it
/// goes once the pushed preference is on.
#[gpui::test]
fn a_refused_permanent_answer_shows_on_the_panels_line(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(false)]);
    press_remove(cx);
    click(cx, "prompt-alternative-0");
    let commands = helm.commands();
    let removal = commands
        .iter()
        .find(|command| {
            command.method == Method::Delete && tagged(&command.path).0 == "/api/hosts/2"
        })
        .expect("the removal went out");
    let save = commands
        .iter()
        .find(|command| command.path == "/api/preferences")
        .expect("the preference save went out");
    // The fake answers in the order the commands were sent: the removal first, which goes ahead whatever the save says.
    helm.reply(removal.id, 200, Some(json!({})));
    helm.reply(save.id, 500, Some(json!("the helm's database refused")));
    settle(cx);
    assert_eq!(
        label(cx, "hosts-remove-stop-asking-error").as_deref(),
        Some("Remove hosts without asking: the helm's database refused")
    );

    let on = preferences(true);
    helm.push(CollectionChanges {
        collection: on.collection,
        meta: on.meta,
        upsert: on.entries,
        remove: Vec::new(),
    });
    settle(cx);
    assert_eq!(label(cx, "hosts-remove-stop-asking-error"), None);
}

/// The preference is saved once the removal is sent, so a removal the helm then refuses has already turned it on. The
/// question staying up must not hide that: it shows the refusal like Remove's, and the user's "don't ask again" stands,
/// as the old app, which stored it first, left it. A second press of the permanent answer then has nothing more to
/// save, and a second save racing the first would be refused as busy and report a failure that did not happen.
/// Specified: the permanent answer sends the removal and the preference save; the helm's 409 to the removal leaves the
/// question open with "Farhelm refused this action: " and its words, focus on Cancel, and the preference save is not
/// withdrawn (no further command goes out). Once the save succeeded and the pushed preference is on, the permanent
/// answer pressed again sends only `DELETE /api/hosts/2`.
#[gpui::test]
fn a_permanent_answer_whose_removal_the_helm_refuses_keeps_the_question_up(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(false)]);
    press_remove(cx);
    click(cx, "prompt-alternative-0");
    let commands = helm.commands();
    let removal = commands
        .iter()
        .find(|command| {
            command.method == Method::Delete && tagged(&command.path).0 == "/api/hosts/2"
        })
        .expect("the removal went out");
    assert!(
        commands
            .iter()
            .any(|command| command.path == "/api/preferences"),
        "the premise: the preference save went out with it"
    );
    helm.reply(removal.id, 409, Some(json!(BUSY)));
    settle(cx);
    assert!(any_open(cx), "the question stayed up");
    assert_eq!(
        label(cx, "host-remove-refused"),
        Some(format!("Couldn't remove this host: {BUSY}"))
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert_eq!(sent(&mut helm), [], "nothing withdrew the preference");

    let save = commands
        .iter()
        .find(|command| command.path == "/api/preferences")
        .expect("the preference save went out");
    helm.reply(save.id, 204, None);
    let on = preferences(true);
    helm.push(CollectionChanges {
        collection: on.collection,
        meta: on.meta,
        upsert: on.entries,
        remove: Vec::new(),
    });
    settle(cx);
    click(cx, "prompt-alternative-0");
    assert_eq!(
        sent(&mut helm),
        [(format!("{:?} /api/hosts/2", Method::Delete), None)],
        "the retry sent the removal and no second save"
    );
}

/// With "Remove hosts without asking" on, the menu's Remove goes ahead at once, as the old remembered answer did, and
/// focus stays on the row's toggle, where the closing menu returned it. Specified: with the preference on, Remove opens
/// no question and sends `DELETE /api/hosts/2` as the host key's work, focus on `build-box`'s toggle.
#[gpui::test]
fn with_the_preference_on_remove_goes_without_asking(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(true)]);
    click(cx, "host-menu-toggle-2");
    // The menu is the last place to hear about the loss when the question is skipped.
    assert_eq!(
        crate::test_support::spoken_description(cx, "Remove").as_deref(),
        Some(super::REMOVE_HELP)
    );
    click(cx, "host-menu-remove");
    assert!(!any_open(cx), "no question, and the menu closed");
    assert_eq!(
        sent(&mut helm),
        [(format!("{:?} /api/hosts/2", Method::Delete), None)]
    );
    assert_eq!(host_work(cx), Some(Work::RemoveHost));
    assert_eq!(focused_id(cx).as_deref(), Some("host-menu-toggle-2"));
}

// ---- Refused before anything is sent -------------------------------------------------------------------------------

/// What the Hosts panel's line says when a session launch held a Remove back.
const LAUNCH_REFUSAL: &str =
    "Remove build-box: can't start while a session is launching. Try again once it finishes.";

/// The migration's rule (decided 2026-11-14, after the old app refused a host change during a launch): a host's removal
/// is refused, with a reason, while a session launch is in flight, and the launcher refuses its side while a host
/// change is. The launcher's New or Clone creates a session, and so do a Restart and a Replace, so each counts. A press
/// that does nothing would leave the user guessing. The menu greys Remove meanwhile, so only a press on a frame drawn
/// before the launch gets this far, and the test calls the command itself. Specified: while a launch under a fresh
/// launch key, then a session's Restart, then a session's Replace is in flight, Remove opens no question, sends nothing,
/// and the Hosts panel's line reads [`LAUNCH_REFUSAL`]; once that work is answered, the menu's Remove asks as usual and
/// the line is gone.
#[gpui::test]
fn a_session_launch_in_flight_refuses_remove_with_a_reason(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(false)]);
    for (key, work) in [
        (OpKey::new_launch(), Work::Launch),
        (OpKey::session("s1"), Work::Restart),
        (OpKey::session("s1"), Work::Replace),
    ] {
        let launch = start_work(&mut helm, cx, key, work);
        cx.update(|window, cx| super::start(2, &Mark::take(cx), window, cx));
        settle(cx);
        assert!(!any_open(cx), "no question while a {work:?} runs");
        assert_eq!(sent(&mut helm), []);
        assert_eq!(
            label(cx, "hosts-remove-not-started").as_deref(),
            Some(LAUNCH_REFUSAL),
            "{work:?}"
        );

        helm.reply(launch, 200, None);
        settle(cx);
        press_remove(cx);
        assert_eq!(
            label(cx, "prompt").as_deref(),
            Some("Remove host · build-box")
        );
        assert_eq!(label(cx, "hosts-remove-not-started"), None);
        keys(cx, "escape");
    }
}

/// The launch check holds when the removal is answered, not only when Remove is pressed in the menu: a launch can start
/// while the question is open (from another surface, or an earlier press already on its way). The question stays up
/// with the reason, as for the helm's refusal, so the user can press Remove again once the launch is done. Specified:
/// with the question open, a session's Restart starting makes Remove on the question send nothing and leaves the
/// question open with [`LAUNCH_REFUSAL`] inside it and focus on Cancel, and the Hosts panel's line stays empty.
#[gpui::test]
fn a_launch_that_started_while_the_question_was_open_refuses_its_answer(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(false)]);
    press_remove(cx);
    assert!(any_open(cx), "the premise: the question opened");
    start_work(&mut helm, cx, OpKey::session("s1"), Work::Restart);
    click(cx, "prompt-confirm");
    assert_eq!(sent(&mut helm), [], "no removal went out");
    assert!(any_open(cx), "the question stayed up");
    assert_eq!(
        label(cx, "host-remove-not-started").as_deref(),
        Some(LAUNCH_REFUSAL)
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert_eq!(label(cx, "hosts-remove-not-started"), None);
}

/// When the host turned busy between the menu and the question, the old dialog disabled Remove and its permanent
/// answer together; offering "Remove, don't ask again" then would leave a second way to remove a host the question
/// says cannot be removed now. Specified: asked while a save is in flight on `build-box`'s key, the question offers
/// Cancel and an unavailable Remove, no permanent answer and no footer note naming it, with focus on Cancel; pressing
/// Remove sends nothing and leaves it open, and Cancel closes it.
#[gpui::test]
fn asked_while_the_host_is_busy_only_cancel_acts(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(false)]);
    start_work(&mut helm, cx, OpKey::host("2"), Work::Save);
    cx.update(|window, cx| {
        let mark = Mark::take(cx);
        assert!(
            super::ask(2, &mark, window, cx).is_some(),
            "the question opened"
        );
    });
    settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert!(
        node(&frame(cx), "prompt-alternative-0").is_none(),
        "no permanent answer"
    );
    assert!(
        !painted(cx).contains("don't ask again"),
        "no footer note naming the permanent answer"
    );
    click(cx, "prompt-confirm");
    assert!(any_open(cx), "the unavailable Remove did nothing");
    assert_eq!(sent(&mut helm), []);
    click(cx, "prompt-cancel");
    assert!(!any_open(cx));
    assert_eq!(sent(&mut helm), []);
}

/// Move focus onto the open question itself, its container rather than one of its answers, and check that it holds
/// focus: where the old spec's container Enter started from. The Remove question keeps focus on the answer in use when
/// its empty space is clicked (`Question::keeps_focus_on_empty_click`), so no click gets there; focus lands there when
/// the focused answer goes, which this stands in for.
fn focus_the_question(cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        let question = crate::layers::top_container(window, cx).expect("the question is open");
        let mark = Mark::take(cx);
        crate::focus::focus_in_layer(&question, &mark, window, cx);
    });
    settle(cx);
    let on_question = cx.update(|window, cx| {
        crate::layers::top_container(window, cx).is_some_and(|question| question.is_focused(window))
    });
    assert!(on_question, "the premise: the question itself has focus");
}

/// Why this matters: Enter while a question itself holds focus presses its confirming answer (R-JM7S7), and on the
/// removal question that answer forgets a host, so Enter there must never remove a host the question shows Remove as
/// unavailable for, and must remove it once, not twice, when Remove is available. The old spec
/// `settings.spec.ts`, "host removal container Enter confirms once and respects the disabled button", pinned both.
/// Specified: asked while a save is in flight on `build-box`'s key, with focus on the question itself, Enter sends
/// nothing and leaves the question open, and Escape closes it; with the save answered and the question asked again from
/// the menu, Enter with focus on the question itself sends one `DELETE /api/hosts/2`.
#[gpui::test]
fn enter_on_the_question_itself_removes_only_while_remove_is_available(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(false)]);
    let save = start_work(&mut helm, cx, OpKey::host("2"), Work::Save);
    cx.update(|window, cx| {
        let mark = Mark::take(cx);
        assert!(
            super::ask(2, &mark, window, cx).is_some(),
            "the question opened"
        );
    });
    settle(cx);
    focus_the_question(cx);
    keys(cx, "enter");
    assert!(any_open(cx), "Enter left the question open");
    assert_eq!(sent(&mut helm), [], "and sent nothing");
    keys(cx, "escape");
    assert!(!any_open(cx), "Escape closed it");

    helm.reply(save, 200, Some(json!({})));
    settle(cx);
    assert_eq!(host_work(cx), None, "the premise: the host is idle again");
    press_remove(cx);
    assert!(any_open(cx), "the premise: the question opened again");
    focus_the_question(cx);
    keys(cx, "enter");
    let commands = helm.commands();
    assert_eq!(commands.len(), 1, "Enter sent one command: {commands:?}");
    assert_eq!(
        (commands[0].method, tagged(&commands[0].path).0),
        (Method::Delete, "/api/hosts/2")
    );
}

/// "Remove, don't ask again" answers one removal; when that removal is refused before anything is sent, the user's
/// "don't ask again" must not be stored either, or the next Remove would go ahead silently on a choice made for a
/// removal that never happened (the old app stored it first, a recorded deviation). Specified: with the question open,
/// a session's Restart starting makes the permanent answer send neither the removal nor the preference save, and the
/// question, still open, gives the launch reason, [`LAUNCH_REFUSAL`].
#[gpui::test]
fn a_permanent_answer_whose_removal_is_refused_stores_no_preference(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(false)]);
    press_remove(cx);
    assert!(any_open(cx), "the premise: the question opened");
    start_work(&mut helm, cx, OpKey::session("s1"), Work::Restart);
    click(cx, "prompt-alternative-0");
    assert_eq!(
        sent(&mut helm),
        [],
        "neither the removal nor the preference save"
    );
    assert!(any_open(cx), "the question stayed up");
    assert_eq!(
        label(cx, "host-remove-not-started").as_deref(),
        Some(LAUNCH_REFUSAL)
    );
}

/// The permanent answer's preference save shares the preference row's key with Settings' switches, the template
/// editor, ntfy's form, the checkout field and the setup confirmation, whose saves outlive their views, so one can be in
/// flight when the answer is pressed; the operation store then refuses this save, and the area's rule is that a failed
/// save is reported, never treated as saved. Specified: with a preference save in flight, "Remove, don't ask again"
/// sends the removal and no preference save, and the Hosts panel's line reads "Remove hosts without asking: " and
/// Settings' words for such a press ([`Refused::WORDS`], "Not saved: another operation was in progress. Try again.").
#[gpui::test]
fn a_permanent_answer_refused_by_another_preference_save_says_so(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(false)]);
    press_remove(cx);
    start_work(&mut helm, cx, OpKey::preferences(), Work::Save);
    click(cx, "prompt-alternative-0");
    assert_eq!(
        sent(&mut helm),
        [(format!("{:?} /api/hosts/2", Method::Delete), None)]
    );
    assert_eq!(
        label(cx, "hosts-remove-stop-asking-error"),
        Some(format!("Remove hosts without asking: {}", Refused::WORDS))
    );
}

/// The menu holds Remove unavailable while the host has work in flight, but work can start on the host after the
/// question opened; the operation store then refuses the removal, and that refusal must say so rather than do nothing.
/// Specified: with the question open, a save starting on `build-box`'s key makes Remove send nothing, and the question,
/// still open, reads "Remove build-box: Not started: " and the operation store's shared reason
/// ([`NotStarted::BUSY_REASON`], "another operation was in progress. Try again.").
#[gpui::test]
fn a_busy_host_refuses_remove_with_a_reason(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(false)]);
    press_remove(cx);
    assert!(any_open(cx), "the premise: the question opened");
    start_work(&mut helm, cx, OpKey::host("2"), Work::Save);
    click(cx, "prompt-confirm");
    assert_eq!(sent(&mut helm), [], "no removal went out");
    assert!(any_open(cx), "the question stayed up");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert_eq!(
        label(cx, "host-remove-not-started"),
        Some(format!(
            "Remove build-box: Not started: {}",
            NotStarted::BUSY_REASON
        ))
    );
}

/// Why this matters: an SSH alias has no length cap, and the removal question's title names the host, so a long name
/// must not take the answers off screen or hide where the host is: the body keeps the destination whole (R-E05H7: a
/// shortened heading keeps the full destination in the body), and the old "host-remove-dialog-fits" kept the
/// answers reachable in a short window. Specified: with `build-box` under an alias of about 140 characters at a long
/// destination, in a 900 by 600 window, Remove asks with Cancel and Remove wholly inside the window and the destination
/// painted whole in the question.
#[gpui::test]
fn a_long_name_leaves_the_removal_questions_answers_on_screen(cx: &mut TestAppContext) {
    use crate::hosts::tests::{aliased, connected, host};
    let alias = "a build machine with a deliberately long alias ".repeat(3);
    let destination = "dev@a-very-long-host-name-that-goes-on-and-on-for-the-whole-test.invalid";
    let mut listed = reference_hosts();
    listed[1] = aliased(host(2, "ssh", connected()), alias.trim(), destination);
    let (_helm, _, cx) = open_panel_in_column(cx, vec![hosts(&listed), preferences(false)]);
    cx.simulate_resize(size(px(900.), px(600.)));
    settle(cx);
    press_remove(cx);
    assert!(any_open(cx), "the premise: the question opened");
    for id in ["prompt-cancel", "prompt-confirm"] {
        let shown = crate::test_support::bounds(cx, id);
        assert!(
            shown.left() >= px(0.)
                && shown.top() >= px(0.)
                && shown.right() <= px(900.)
                && shown.bottom() <= px(600.),
            "{id} lies inside the window: {shown:?}"
        );
    }
    assert!(
        painted(cx).contains(destination),
        "the destination is painted whole"
    );
}

/// R-GP73S, R-9BKQW: the same for removing: the question closes with its host, so with Hosts closed a "don't ask again"
/// that was not saved showed nowhere.
///
/// Specified, over the main view with Sessions showing and Remove chosen from `build-box`'s avatar: the helm refusing the
/// preference save posts a notice that names the question, and its button opens Settings at "Remove hosts without
/// asking". A second try whose save goes out takes the notice of the first away.
#[gpui::test]
fn an_unsaved_dont_ask_again_for_removal_posts_a_notice(cx: &mut TestAppContext) {
    use crate::hosts::HostQuestion;
    use crate::hosts::tests::{main_view, posted};
    use crate::notices::Notice;
    const OPEN_SETTINGS: &str = "notice-open-settings-HostQuestionStays(Remove)";
    let (mut helm, cx) = main_view(cx, Default::default(), Vec::new());
    let ask = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| super::start(2, &Mark::take(cx), window, cx));
        settle(cx);
        assert!(any_open(cx), "premise: the question is open");
    };
    // The removal is refused too, so the host and its question stay for the second try.
    let refuse = |helm: &mut FakeHelm, cx: &mut VisualTestContext| {
        for command in helm.commands() {
            helm.reply(command.id, 409, Some(json!("refused")));
        }
        settle(cx);
    };
    ask(cx);
    click(cx, "prompt-alternative-0");
    refuse(&mut helm, cx);
    let notice = [Notice::HostQuestionStays(HostQuestion::Remove)];
    assert_eq!(posted(cx), notice);
    click(cx, "prompt-alternative-0");
    assert_eq!(posted(cx), [], "a newer answer is on its way");
    refuse(&mut helm, cx);
    assert_eq!(posted(cx), notice, "and it was refused as well");
    keys(cx, "escape");
    assert!(!any_open(cx), "premise: the question closed");

    assert_eq!(
        notice_words(cx).as_deref(),
        Some("Couldn't turn on \"Remove hosts without asking\". Try again under Settings → Hosts.")
    );
    click(cx, OPEN_SETTINGS);
    assert_eq!(focused_id(cx).as_deref(), Some("settings-skip-host-remove"));
    assert_eq!(posted(cx), []);
}

/// A press while Hosts is already visible counts as seen. Its launch refusal
/// must clear before another press, but a refusal caused by a busy host has
/// no such dependency on the next launch.
#[gpui::test]
fn an_open_panel_retires_only_the_launch_refusal(cx: &mut TestAppContext) {
    use crate::hosts::tests::{hosts_panel_shown, main_view, posted};
    let preferences = farhelm_proto::ui_channel::Preferences {
        skip_host_remove_confirmation: Some(true),
        ..Default::default()
    };
    let (mut helm, cx) = main_view(cx, preferences, Vec::new());
    click(cx, "hosts-panel-toggle");
    assert!(hosts_panel_shown(cx));
    let launch = start_work(&mut helm, cx, OpKey::new_launch(), Work::Launch);
    cx.update(|window, cx| super::start(2, &Mark::take(cx), window, cx));
    settle(cx);
    assert_eq!(sent(&mut helm), []);
    assert_eq!(posted(cx), []);
    assert_eq!(
        label(cx, "hosts-remove-not-started").as_deref(),
        Some(LAUNCH_REFUSAL)
    );
    helm.reply(launch, 200, None);
    settle(cx);
    assert_eq!(label(cx, "hosts-remove-not-started"), None);
    assert_eq!(sent(&mut helm), []);

    let save = start_work(&mut helm, cx, OpKey::host("2"), Work::Save);
    cx.update(|window, cx| super::start(2, &Mark::take(cx), window, cx));
    settle(cx);
    let busy = format!("Remove build-box: Not started: {}", NotStarted::BUSY_REASON);
    assert_eq!(label(cx, "hosts-remove-not-started"), Some(busy.clone()));
    assert_eq!(sent(&mut helm), []);
    helm.reply(save, 200, None);
    settle(cx);
    let launch = start_work(&mut helm, cx, OpKey::new_launch(), Work::Launch);
    helm.reply(launch, 200, None);
    settle(cx);
    assert_eq!(label(cx, "hosts-remove-not-started"), Some(busy));
    assert_eq!(sent(&mut helm), []);
}
