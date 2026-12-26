//! Tests of **Forget this host** over the helm client's fake: when the question may open after a refused Remove, what
//! it says, and what its answer sends.
//!
//! The Hosts panel runs over the reference screens' hosts, as in the removal tests, whose helpers this uses. `build-box`
//! (host 2) plays the container host whose machine is gone. Which machine is offered, and what forgetting drops, is the
//! helm's to decide and is tested there.

use farhelm_helm_client::fake::FakeHelm;
use farhelm_helm_client::{ApiPath, Lane, Method};
use farhelm_proto::ui_channel::HelmMarker;
use gpui::{TestAppContext, VisualTestContext, px, size};
use serde_json::{Value, json};

use crate::components::Role;
use crate::hosts::remove::tests::{
    host_work, label, node, one_removal, open_hosts, painted, preferences, press_remove,
    push_removed, push_report, start_work, tagged,
};
use crate::operations::{self, OpKey, Work};
use crate::test_support::{any_open, click, focused_id, frame, keys, one_command, settle};

/// The helm's refusal of a Remove that it will look into, shortened.
const IN_USE: &str = "host 2 still has containers or recipe images on it (container farhelm-sess-gone). Farhelm is \
                      checking whether this host can be forgotten.";

const REMOVE: &str = "/api/hosts/2";
const CHECK: &str = "/api/hosts/2/forget-check";
const FORGET: &str = "/api/hosts/2/forget";

/// The title that tells this question from the Remove question under it.
const TITLE: &str = "Forget this host · build-box";

/// What the helm offers for a machine that did not answer.
fn offer() -> Value {
    json!({
        "entry": "entry-token",
        "destination": "dev@build-box",
        "finding": { "kind": "no_answer", "reason": "No route to host" },
        "containers": [
            { "name": "farhelm-sess-gone", "label": "parser work" },
            { "name": "farhelm-plain", "label": "farhelm-plain" },
        ],
        "recipes": ["dev", "rust nightly"],
    })
}

/// Have the helm refuse the Remove that is out, and return the check that follows.
fn refuse_remove(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> u64 {
    let (removal, _) = one_removal(helm, Method::Delete, REMOVE);
    helm.reply_marked(
        removal,
        409,
        vec![HelmMarker::CheckForgetHost],
        Some(json!(IN_USE)),
    );
    settle(cx);
    let (check, body) = one_command(helm, Method::Post, CHECK);
    assert_eq!(body, Value::Null, "the check carries nothing");
    check
}

fn answer(helm: &mut FakeHelm, cx: &mut VisualTestContext, check: u64, offer: Value) {
    helm.reply(check, 200, Some(json!({ "offer": offer })));
    settle(cx);
}

/// Remove `build-box` through its question, have it refused, and open the question for `offer`.
fn open_offer(helm: &mut FakeHelm, cx: &mut VisualTestContext, offer: Value) {
    press_remove(cx);
    click(cx, "prompt-confirm");
    let check = refuse_remove(helm, cx);
    answer(helm, cx, check, offer);
    assert_eq!(title(cx).as_deref(), Some(TITLE), "the premise: it opened");
}

/// The topmost question's title.
fn title(cx: &mut VisualTestContext) -> Option<String> {
    top_label(cx, "prompt")
}

/// What a screen reader gets for `id` in the topmost question. The Remove question under this one has the same ids, and
/// the last one drawn is on top.
fn top_label(cx: &mut VisualTestContext, id: &str) -> Option<String> {
    let top = frame(cx)
        .into_iter()
        .rfind(|node| node.element_id.as_deref() == Some(id))?;
    crate::test_support::spoken(&top).map(str::to_owned)
}

/// R-S6JK2: Remove is refused at once, and only then does the helm look at the machine. A gone machine takes seconds to
/// not answer, so the check must hold up nothing: not another host's command (R-AHFM9), and not this host's row.
///
/// Specified: the marked refusal shows in the Remove question, and the check goes out on the unordered lane without
/// taking the host's key. When the offer arrives, the question opens over the Remove question and nothing else is sent.
#[gpui::test]
fn a_refused_remove_checks_the_machine_and_then_asks(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(false)]);
    press_remove(cx);
    click(cx, "prompt-confirm");
    let (removal, _) = one_removal(&mut helm, Method::Delete, REMOVE);
    helm.reply_marked(
        removal,
        409,
        vec![HelmMarker::CheckForgetHost],
        Some(json!(IN_USE)),
    );
    settle(cx);
    assert_eq!(
        label(cx, "host-remove-refused"),
        Some(format!("Couldn't remove this host: {IN_USE}"))
    );
    assert_eq!(title(cx).as_deref(), Some("Remove host · build-box"));
    let commands = helm.commands();
    assert_eq!(commands.len(), 1, "{commands:?}");
    assert_eq!(
        (commands[0].path.as_str(), commands[0].lane),
        (CHECK, Lane::Unordered)
    );
    assert_eq!(host_work(cx), None, "the host is not busy meanwhile");

    answer(&mut helm, cx, commands[0].id, offer());
    assert_eq!(title(cx).as_deref(), Some(TITLE));
    assert!(helm.commands().is_empty());
}

/// Forgetting loses sessions for good while the machine may only be switched off, so the question has to say what was
/// found and what would go, by names the user can look up on the machine later, and Enter must not agree to it
/// (R-4PAGG).
///
/// Specified: focus starts on Cancel. The question shows the destination in full though it is longer than a line
/// (R-E05H7), the finding with SSH's words, each container by its exact resource name and by what the hosts list calls
/// it where that differs, each recipe, and the lines about sessions, agents still running and credentials. A screen
/// reader can read the destination and finds the two lists by name, and Shift-Tab from Cancel reaches the text.
#[gpui::test]
fn the_question_names_everything_and_starts_on_cancel(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(false)]);
    let destination = format!("dev@{}.invalid", "a-long-host-name-".repeat(8));
    let mut long = offer();
    long["destination"] = json!(destination);
    open_offer(&mut helm, cx, long);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert_eq!(
        top_label(cx, "prompt-confirm").as_deref(),
        Some("Forget host")
    );
    let address = frame(cx)
        .into_iter()
        .flat_map(|node| node.texts)
        .find(|line| line.text.contains(&destination))
        .expect("the address is painted without being cut short");
    assert!(
        address.bounds.size.height > px(super::BODY_LINE),
        "the premise: it does not fit on one line, so it wraps: {address:?}"
    );
    // Only the height: these tests center the question on a sidebar-wide column, which cuts off its left edge.
    assert_eq!(
        (
            address.visible_bounds.top(),
            address.visible_bounds.bottom()
        ),
        (address.bounds.top(), address.bounds.bottom()),
        "every line of it shows"
    );
    let read = top_label(cx, "host-forget-destination");
    assert_eq!(read.as_deref(), Some(destination.as_str()));
    let text = painted(cx);
    for shown in [
        "This host did not answer (No route to host). The machine may only be switched off.",
        "farhelm-sess-gone (parser work)",
        "farhelm-plain",
        "rust nightly",
        "Adding the host again will not bring the containers' sessions back.",
        "Agents in the containers may still be running.",
        "The credentials Farhelm gave them stay there too, so revoke those where you got them",
    ] {
        assert!(text.contains(shown), "{shown:?} is drawn: {text}");
    }
    assert!(!text.contains("farhelm-plain (farhelm-plain)"), "{text}");
    let nodes = frame(cx);
    for (id, name) in [
        ("host-forget-containers", "Containers"),
        (
            "host-forget-recipes",
            "Recipes with images or build containers there",
        ),
    ] {
        let list = node(&nodes, id).expect(id);
        assert_eq!(
            (list.role, list.label.as_deref()),
            (Some(Role::List), Some(name))
        );
    }
    // The text comes before the answers in Tab's order.
    keys(cx, "shift-tab");
    let stop = frame(cx)
        .into_iter()
        .rfind(|node| node.element_id.as_deref() == Some("prompt-body-stop"))
        .expect("the stop is drawn");
    assert_eq!(stop.label.as_deref(), Some("What Farhelm would forget"));
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-body-stop"));
}

/// Each finding leaves a different thing the user could still do, and none proves that the machine is gone. A host with
/// only recipe images has no sessions or agents there, so lines about those would be false.
///
/// Specified: a refused sign-in says that no password was asked for and to sign in first, and an unconfirmed machine
/// says that the recorded one may still run. Without containers the question lists none and speaks only of images.
#[gpui::test]
fn the_question_says_only_what_the_check_found(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(false)]);
    let findings = [
        (
            json!({ "kind": "sign_in_refused", "reason": "Permission denied (publickey)." }),
            "or its host key was not accepted (Permission denied (publickey)). Farhelm did not ask for a password or \
             code.",
        ),
        (
            json!({ "kind": "unconfirmed" }),
            "Something answered, but Farhelm could not confirm that it is the machine and account recorded for this \
             host.",
        ),
    ];
    for (finding, words) in findings {
        let mut offer = offer();
        offer["finding"] = finding;
        offer["containers"] = json!([]);
        open_offer(&mut helm, cx, offer);
        // Remove underneath also mentions credentials. Only the foreground question
        // knows whether the machine has any containers to warn about.
        let screen = painted(cx);
        let (_, text) = screen.split_once(TITLE).expect("Forget above Remove");
        assert!(text.contains(words), "{words:?} is drawn: {text}");
        assert!(
            text.contains("will no longer clean up its images there"),
            "{text}"
        );
        assert!(!text.contains("credentials"), "{text}");
        assert!(node(&frame(cx), "host-forget-containers").is_none());
        keys(cx, "escape");
        keys(cx, "escape");
        assert!(!any_open(cx));
    }
}

/// A moved machine can keep its containers. Suggest changing the address
/// only if the helm has an identity to compare the new address against.
#[gpui::test]
fn forget_mentions_a_move_only_when_the_new_address_can_be_verified(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(false)]);
    for can_verify in [false, true] {
        let mut offer = offer();
        offer["can_verify_new_address"] = json!(can_verify);
        open_offer(&mut helm, cx, offer);
        let finding = top_label(cx, "host-forget-finding").unwrap();
        assert_eq!(
            finding
                .contains("If the machine moved, cancel and change its address in Host settings."),
            can_verify,
            "{finding}"
        );
        keys(cx, "escape");
        keys(cx, "escape");
        assert!(!any_open(cx));
    }
}

/// "Remove hosts without asking" covers entries that adding the host again brings back. Specified: with it on, the
/// refusal shows in the host refusal dialog, and the offer still asks, over that dialog, and sends nothing by itself.
/// Cancel goes back to the dialog, and once the host has left the list the dialog closes too, since what it says is
/// settled.
#[gpui::test]
fn removing_without_asking_still_asks_before_forgetting(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(true)]);
    press_remove(cx);
    let check = refuse_remove(&mut helm, cx);
    assert_eq!(label(cx, "host-refusal-reason").as_deref(), Some(IN_USE));
    answer(&mut helm, cx, check, offer());
    assert_eq!(title(cx).as_deref(), Some(TITLE));
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert!(helm.commands().is_empty());
    click(cx, "prompt-cancel");
    assert_eq!(title(cx), None);
    assert_eq!(label(cx, "host-refusal-reason").as_deref(), Some(IN_USE));
    push_removed(&mut helm, cx);
    assert!(!any_open(cx), "the refusal went with its host");
}

/// R-V4P1S and R-8E0C9: the check can take ten seconds, and a question that opens over whatever the user is doing by
/// then would take their next key. Specified: with and without the Remove question, a key or click after the refused
/// Remove drops the offer, and so does the host leaving the list. A check that offers nothing or fails opens nothing
/// and leaves the refusal as it is.
#[gpui::test]
fn a_late_offer_opens_nothing_for_a_user_who_moved_on(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(true)]);
    press_remove(cx);
    let check = refuse_remove(&mut helm, cx);
    keys(cx, "tab");
    answer(&mut helm, cx, check, offer());
    assert_eq!(title(cx), None, "a key was pressed since");
    click(cx, "host-refusal-done");

    for reply in [
        (200, json!({ "offer": null })),
        (500, json!({ "error": "the store failed" })),
    ] {
        press_remove(cx);
        let check = refuse_remove(&mut helm, cx);
        helm.reply(check, reply.0, Some(reply.1));
        settle(cx);
        assert_eq!(title(cx), None);
        assert_eq!(label(cx, "host-refusal-reason").as_deref(), Some(IN_USE));
        click(cx, "host-refusal-done");
    }

    press_remove(cx);
    let check = refuse_remove(&mut helm, cx);
    push_removed(&mut helm, cx);
    answer(&mut helm, cx, check, offer());
    assert!(!any_open(cx), "the host is gone");
    assert!(helm.commands().is_empty());
}

/// The same with the Remove question up, where the likeliest way to move on is to close it. Specified: Cancel on the
/// Remove question while the check runs closes it, and the offer then opens nothing.
#[gpui::test]
fn cancelling_the_remove_question_drops_the_offer(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(false)]);
    press_remove(cx);
    click(cx, "prompt-confirm");
    let check = refuse_remove(&mut helm, cx);
    click(cx, "prompt-cancel");
    assert!(!any_open(cx));
    answer(&mut helm, cx, check, offer());
    assert!(!any_open(cx));
    assert!(helm.commands().is_empty());
}

/// The user's agreement covers what they were shown, so the helm must get exactly that back to compare. The
/// confirmation asks the machine once more, so it must not hold up other hosts' commands either (R-AHFM9).
///
/// Specified: Forget host sends the offer's entry, container resource names and recipes, on the unordered lane as the
/// host's `ForgetHost` work, with both questions still up. When the pushed list drops the host, both close, and the
/// reply frees the key.
#[gpui::test]
fn forgetting_sends_what_was_shown_and_closes_with_the_host(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(false)]);
    open_offer(&mut helm, cx, offer());
    click(cx, "prompt-confirm");
    let commands = helm.commands();
    assert_eq!(commands.len(), 1, "{commands:?}");
    let sent = &commands[0];
    assert_eq!(
        (sent.method, tagged(&sent.path).0, sent.lane),
        (Method::Post, FORGET, Lane::Unordered)
    );
    assert_eq!(
        sent.body,
        Some(json!({
            "entry": "entry-token",
            "containers": ["farhelm-sess-gone", "farhelm-plain"],
            "recipes": ["dev", "rust nightly"],
        }))
    );
    assert_eq!(host_work(cx), Some(Work::ForgetHost));
    assert_eq!(title(cx).as_deref(), Some(TITLE));

    push_removed(&mut helm, cx);
    assert!(!any_open(cx), "both questions went with their host");
    helm.reply(sent.id, 200, Some(json!({})));
    settle(cx);
    assert_eq!(host_work(cx), None);
    assert!(!any_open(cx));
}

/// The machine may have come back, or a container may have been added. The user must learn that nothing was forgotten
/// and be able to get to a current list. Specified: the helm's 409 leaves the question open with its words and nothing
/// under the row. Cancel then goes back to the Remove question, whose Remove asks the helm again.
#[gpui::test]
fn a_refused_forget_stays_open_with_the_reason(cx: &mut TestAppContext) {
    const CHANGED: &str =
        "what Farhelm has recorded for this host has changed since this question was shown";
    let (mut helm, cx) = open_hosts(cx, vec![preferences(false)]);
    open_offer(&mut helm, cx, offer());
    click(cx, "prompt-confirm");
    let (forget, _) = one_removal(&mut helm, Method::Post, FORGET);
    helm.reply(forget, 409, Some(json!(CHANGED)));
    settle(cx);
    assert_eq!(title(cx).as_deref(), Some(TITLE));
    assert_eq!(
        label(cx, "host-forget-refused"),
        Some(format!("Couldn't forget this host: {CHANGED}"))
    );
    assert_eq!(label(cx, "host-error-2"), None);
    assert_eq!(host_work(cx), None);

    keys(cx, "escape");
    assert_eq!(title(cx).as_deref(), Some("Remove host · build-box"));
    click(cx, "prompt-confirm");
    one_removal(&mut helm, Method::Delete, REMOVE);
}

/// A continuing Forget has taken over from the refused Remove. Both the ordinary
/// question and the skip-confirmation refusal dialog would otherwise leave an
/// obsolete refusal on screen. A later failure belongs on the same row.
#[gpui::test]
fn a_continuing_forget_closes_both_layers(cx: &mut TestAppContext) {
    use crate::hosts::remove::tests::row_tone;
    use crate::operations::Tone;

    let (mut helm, cx) = open_hosts(cx, vec![preferences(false)]);
    for skipped in [false, true] {
        let setting = preferences(skipped);
        helm.push(farhelm_proto::ui_channel::CollectionChanges {
            collection: setting.collection,
            meta: setting.meta,
            upsert: setting.entries,
            remove: vec![],
        });
        settle(cx);
        press_remove(cx);
        if !skipped {
            click(cx, "prompt-confirm");
        }
        let (id, remove) = one_removal(&mut helm, Method::Delete, REMOVE);
        helm.reply_marked(
            id,
            409,
            vec![HelmMarker::CheckForgetHost],
            Some(json!(IN_USE)),
        );
        settle(cx);
        let parent = if skipped {
            "host-refusal-reason"
        } else {
            "host-remove-refused"
        };
        assert!(label(cx, parent).unwrap().contains(IN_USE));
        let (check, _) = one_command(&mut helm, Method::Post, CHECK);
        answer(&mut helm, cx, check, offer());
        assert_eq!(title(cx).as_deref(), Some(TITLE));
        click(cx, "prompt-confirm");
        let (id, forget) = one_removal(&mut helm, Method::Post, FORGET);
        assert_ne!(remove, forget);
        let words = "Forgetting this host is still in progress.";
        helm.reply_marked(
            id,
            504,
            vec![HelmMarker::RemovalContinues],
            Some(json!(words)),
        );
        settle(cx);
        assert!(!any_open(cx), "both layers close, skipped={skipped}");
        assert_eq!(label(cx, parent), None);
        assert_eq!(host_work(cx), None);
        assert_eq!(row_tone(cx), Some(Tone::Notice { host: 2 }));
        assert_eq!(label(cx, "host-removal-2").as_deref(), Some(words));
        push_report(&mut helm, cx, &remove, Some("earlier refusal"));
        assert_eq!(label(cx, "host-removal-2").as_deref(), Some(words));
        let why = "The recorded machine answered.";
        crate::hosts::remove::tests::push_action_report(
            &mut helm,
            cx,
            &forget,
            Some(why),
            farhelm_proto::ui_channel::RemovalAction::Forget,
        );
        assert_eq!(row_tone(cx), Some(Tone::Danger));
        assert_eq!(label(cx, "host-removal-2").as_deref(), Some(why));
        assert!(!any_open(cx), "the late result can't reopen either layer");
    }
}

/// R-0762X and R-V608W: a launch may be about to use the host, so the two exclude each other as a launch and Remove do.
/// Specified: `ForgetHost` counts as a host-registry change and creates no session. With a launch in flight, Forget
/// host sends nothing and says why in the question.
#[gpui::test]
fn a_launch_in_flight_refuses_forgetting(cx: &mut TestAppContext) {
    assert!(Work::ForgetHost.changes_host_registry());
    assert!(!Work::ForgetHost.creates_a_session());
    let (mut helm, cx) = open_hosts(cx, vec![preferences(false)]);
    open_offer(&mut helm, cx, offer());
    start_work(&mut helm, cx, OpKey::new_launch(), Work::Launch);
    click(cx, "prompt-confirm");
    assert!(helm.commands().is_empty());
    assert_eq!(
        label(cx, "host-forget-not-started").as_deref(),
        Some(
            "Forget build-box: can't start while a session is launching. Try again once it finishes."
        )
    );
    assert_eq!(title(cx).as_deref(), Some(TITLE));
}

/// The channel's side of R-AHFM9: with the check out, and then with the confirmation out, an ordered command sent after
/// it is answered first. The fake enforces the lanes' reply order and panics on a reply the real helm could not send.
#[gpui::test]
fn commands_for_another_host_do_not_wait_for_either_request(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(false)]);
    press_remove(cx);
    click(cx, "prompt-confirm");
    let check = refuse_remove(&mut helm, cx);
    save_on_gpu(&mut helm, cx);
    answer(&mut helm, cx, check, offer());
    click(cx, "prompt-confirm");
    one_removal(&mut helm, Method::Post, FORGET);
    save_on_gpu(&mut helm, cx);
    assert_eq!(host_work(cx), Some(Work::ForgetHost));
}

/// Send an ordered command for `gpu-1` and answer it.
fn save_on_gpu(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let answered = std::rc::Rc::clone(&done);
    cx.update(|_, cx| {
        let command = operations::Command::new(
            Work::Save,
            Method::Put,
            ApiPath::api(&["hosts", "3", "alias"]).unwrap(),
            Some(json!({ "alias": "gpu" })),
            "PUT /api/hosts/[host]/alias",
        );
        let operations = crate::session::current_operations(cx).expect("a UI session");
        operations.update(cx, |operations, cx| {
            operations
                .start(&OpKey::host("3"), command, cx, move |_, _| {
                    answered.set(true)
                })
                .unwrap();
        });
    });
    let (save, _) = one_command(helm, Method::Put, "/api/hosts/3/alias");
    helm.reply(save, 200, Some(json!({})));
    settle(cx);
    assert!(done.get());
}

/// The user needs the containers' exact names to find them on the machine later, however many there are, and Cancel must
/// stay in reach. Specified: with forty containers in a 900 by 600 window, both answers lie inside the window and the
/// last container is in the question's scrolled body.
#[gpui::test]
fn a_long_list_leaves_the_answers_on_screen(cx: &mut TestAppContext) {
    let (mut helm, cx) = open_hosts(cx, vec![preferences(false)]);
    cx.simulate_resize(size(px(900.), px(600.)));
    settle(cx);
    let mut offer = offer();
    offer["containers"] = (0..40)
        .map(|index| {
            let name = format!("farhelm-sess-{index}");
            json!({ "name": name, "label": name })
        })
        .collect();
    open_offer(&mut helm, cx, offer);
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
        node(&frame(cx), "host-forget-containers-39").is_some(),
        "the last container is part of the body"
    );
}
