//! Tests of setting up an SSH host over the helm client's fake: the confirmation a probe's plan opens (what it shows,
//! where focus starts, Copy plan), what each answer sends and under which key, setup without asking, and where a
//! refused setup shows, before and after the user moved on; then the rerun of a failed setup from a host's menu, the
//! refusals of a setup and a rerun while a session launch is in flight, and the window notices about a setup that didn't
//! start and a "don't ask again" that was not saved.
//!
//! A new host's tests start where the Add host tests leave off, through the same root view and helpers
//! (`hosts/add/tests.rs`): Add host opened from its rail button, a destination typed, Add pressed, and the fake helm
//! answering the probe with [`plan_reply`]. The rerun's start from the Hosts panel's harness (`hosts/tests.rs`) with a
//! host whose setup failed. Every step ends in one of the shared harness's step helpers, so the focus and layer
//! invariants are checked after each.

use farhelm_helm_client::Method;
use farhelm_helm_client::fake::FakeHelm;
use farhelm_proto::provisioning::{PlanStep, PlanStepPath, PlanSteps};
use farhelm_proto::ui_channel::{
    Collection, CollectionChanges, CollectionState, KeyedEntry, PREFERENCES_KEY,
};
use gpui::{TestAppContext, VisualTestContext};
use serde_json::{Value, json};

use crate::focus;
use crate::hosts::HostQuestion;
use crate::hosts::add::tests::{
    alias, alias_focused, destination, dialog_key, error_line, interrupt_exit, one_probe,
    open_dialog, open_rail_with, type_text, work,
};
use crate::hosts::tests::{
    answer, hosts_panel_shown, main_view, nothing_in_flight, posted, start_work, walk_back_to,
};
use crate::notices::Notice;
use crate::operations::{OpKey, Work};
use crate::session;
use crate::test_support::{
    any_open, click, focused, focused_id, frame, keys, label, meta, notice_words, one_command,
    settle,
};

/// There is no Back on an SSH offer. A refusal after a deliberate Set up
/// proves the destination and alias survived both returns to the offer.
#[gpui::test]
fn a_card_keeps_the_new_host_offer(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail_with(cx, Vec::new());
    probe_a_plan(&mut helm, cx);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    interrupt_exit(cx, &mut helm, "prompt-cancel", "prompt-return");
    walk_back_to(cx, "prompt-confirm");
    keys(cx, "enter");
    let (id, _) = one_command(&mut helm, Method::Post, "/api/hosts/provision");
    helm.reply(id, 409, Some(json!(USED)));
    settle(cx);
    assert_eq!(destination(cx), "dev@newbox");
    assert_eq!(alias(cx), "newbox1");
    walk_back_to(cx, "add-host-cancel");
    keys(cx, "enter");
    assert!(!any_open(cx));
    assert!(helm.commands().is_empty());
}

/// The plan the fake helm offers: two steps, the first with two paths and an explanation, in the helm's own shape.
const CONFIRMATION: &str = "Farhelm will set up dev@newbox (ubuntu, x86_64):\n- Create directories\n  \
                            /home/dev/.local/lib/farhelm\n  /home/dev/.local/state/farhelm\n  Existing shared \
                            directories keep their permissions.\n- Upload the farhelm binary\n";

/// A `provisionable` probe reply offering [`CONFIRMATION`]'s plan under the one-use id `p-1`.
fn plan_reply() -> Value {
    json!({
        "result": "provisionable",
        "probe_id": "p-1",
        "plan": { "the helm's own": "plan" },
        "confirmation": CONFIRMATION,
        "steps": {
            "lead": "Farhelm will set up dev@newbox (ubuntu, x86_64):",
            "steps": [
                {
                    "id": "create-directories",
                    "name": "Create directories",
                    "paths": [
                        { "full": "/home/dev/.local/lib/farhelm", "short": "~/.local/lib/farhelm" },
                        { "full": "/home/dev/.local/state/farhelm", "short": "~/.local/state/farhelm" },
                    ],
                    "explanation": "Existing shared directories keep their permissions.",
                },
                { "id": "upload-farhelm", "name": "Upload the farhelm binary", "paths": [], "explanation": null },
            ],
            "kept": null,
        },
    })
}

/// The preference row with "Set up new hosts without asking" set to `on`.
fn preferences(on: bool) -> CollectionState {
    CollectionState {
        collection: Collection::Preferences,
        meta: meta(&[PREFERENCES_KEY]),
        entries: vec![KeyedEntry {
            key: PREFERENCES_KEY.into(),
            value: json!({ "skip_host_setup_confirmation": on }),
        }],
    }
}

/// Apply a preference change from elsewhere while the original probe is still outstanding.
fn change_skip_after_probe(helm: &mut FakeHelm, cx: &mut VisualTestContext, skip: bool) {
    assert_eq!(cx.update(|_, cx| super::asks_first(cx)), skip);
    let preference = preferences(skip);
    helm.push(CollectionChanges {
        collection: preference.collection,
        meta: preference.meta,
        upsert: preference.entries,
        remove: Vec::new(),
    });
    settle(cx);
    assert_eq!(cx.update(|_, cx| super::asks_first(cx)), !skip);
}

/// Offer setup for a Tailscale draft so a refused setup has to restore the route along with its text fields.
fn probe_a_plan(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> OpKey {
    open_dialog(cx);
    type_text(cx, "dev@newbox");
    keys(cx, "tab space tab");
    type_text(cx, "newbox1");
    let key = dialog_key(cx);
    click(cx, "add-host-submit");
    let (id, body) = one_probe(helm);
    assert_eq!(body["target"]["tailscale"], true);
    helm.reply(id, 200, Some(plan_reply()));
    settle(cx);
    key
}

/// Every line of text the window painted, joined with single spaces.
fn painted(cx: &mut VisualTestContext) -> String {
    let lines: Vec<String> = frame(cx)
        .into_iter()
        .flat_map(|node| node.texts.into_iter().map(|line| line.text.to_string()))
        .collect();
    lines
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The helm's refusal of a plan it no longer holds.
const USED: &str = "This plan is no longer valid or was already used. Start the check again.";

/// The reference screens' plan (`host-add-setup-plan`): the setup of `dev@new-box` the old app showed, now seven
/// steps with their paths and explanations, for the screenshot golden.
pub(crate) fn reference_offer(opener: gpui::FocusHandle, mark: crate::focus::Mark) -> super::Offer {
    let tmp = "farhelm-tmp-35ff1630-e1a5-4759-96d9-9303ddf6a2fa";
    let step = |id: &str, name: &str, paths: &[&str], explanation: Option<&str>| PlanStep {
        id: id.into(),
        name: name.into(),
        paths: paths
            .iter()
            .map(|short| PlanStepPath {
                full: short.replacen('~', "/home/dev", 1),
                short: (*short).into(),
            })
            .collect(),
        explanation: explanation.map(str::to_owned),
    };
    let steps = PlanSteps {
        lead: "Farhelm will set up dev@new-box (ubuntu, x86_64):".into(),
        warning: None,
        steps: vec![
            step(
                "create-directories",
                "Create directories",
                &[
                    "~/.local/lib/farhelm",
                    "~/.local/state/farhelm",
                    "~/.config/systemd/user",
                ],
                Some("Existing shared directories keep their permissions."),
            ),
            step(
                "upload-farhelm",
                "Upload the farhelm binary",
                &[&format!("~/.local/lib/farhelm/.farhelm.{tmp}")],
                None,
            ),
            step(
                "install-farhelm",
                "Install the farhelm binary",
                &[
                    "~/.local/lib/farhelm/farhelm",
                    &format!("~/.local/lib/farhelm/.farhelm.{tmp}"),
                ],
                None,
            ),
            step(
                "write-unit",
                "Write the systemd user unit",
                &[
                    "~/.config/systemd/user/farhelm-supervisor.service",
                    &format!("~/.config/systemd/user/.farhelm-supervisor.service.{tmp}"),
                ],
                Some("Unit: farhelm-supervisor.service"),
            ),
            step("reload-units", "Reload systemd user units", &[], None),
            step(
                "enable-supervisor",
                "Enable and start the supervisor",
                &["~/.config/systemd/user/farhelm-supervisor.service"],
                Some("The supervisor runs persistently under the systemd user manager"),
            ),
            step(
                "enable-linger",
                "Enable lingering, to start at boot",
                &[],
                Some(
                    "The supervisor starts at boot if lingering succeeds. If lingering is refused, the supervisor starts \
                     at login instead, and sessions may end when this account's last login closes.",
                ),
            ),
        ],
        kept: None,
    };
    super::Offer {
        key: OpKey::new_host_add(),
        probe_id: "p-reference".into(),
        confirmation: String::new(),
        steps,
        target: super::Target::New {
            destination: "dev@new-box".into(),
            alias: String::new(),
            tailscale: false,
            opener,
            from_agent: false,
        },
        mark,
    }
}

// ---- The confirmation ----------------------------------------------------------------------------------------------

/// R-KTTYS: the helm states exactly what it will do before touching the host "and proceeds only on confirmation". The
/// confirmation is where the user reads what will change on their machine, so it must show the helm's plan, steps,
/// paths and all, offer the old app's three answers in their order, and start on Cancel, because it opens only once the
/// host has been checked (R-DJG9G). Specified: a `provisionable` reply closes Add host and opens "Set up host ·
/// dev@newbox" with its summary, the plan's lead, step names, short paths and explanation, Copy plan and the footer
/// note; the answers read Cancel, "Set up, don't ask again" and Set up in that order; focus is on Cancel; nothing more
/// was sent. A screen reader can read every part of the plan (R-R6TZG), a path in full and a hidden character spelled
/// out (R-07RYQ). A preference change during the probe cannot give the earlier Add permission to install.
#[gpui::test]
fn a_plan_opens_the_setup_confirmation_in_place_of_add_host(cx: &mut TestAppContext) {
    let (mut helm, cx, _add) = open_rail_with(cx, vec![preferences(false)]);
    open_dialog(cx);
    type_text(cx, "dev@newbox");
    click(cx, "add-host-submit");
    let (probe, _) = one_probe(&mut helm);
    change_skip_after_probe(&mut helm, cx, true);
    let mut reply = plan_reply();
    reply["steps"]["steps"][1]["explanation"] = json!("To dev\u{202e}box");
    helm.reply(probe, 200, Some(reply));
    settle(cx);
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Set up host · dev@newbox")
    );
    assert_eq!(destination_open(cx), None, "Add host closed");
    let text = painted(cx);
    for shown in [
        "Farhelm is not running there yet",
        "Farhelm will set up dev@newbox (ubuntu, x86_64):",
        "Create directories",
        "~/.local/lib/farhelm",
        "~/.local/state/farhelm",
        "Existing shared directories keep their permissions.",
        "Upload the farhelm binary",
        "Copy plan",
        "Change \"don't ask again\" anytime in Settings (the gear at the bottom of the navigation rail).",
    ] {
        assert!(text.contains(shown), "{shown:?} is drawn: {text}");
    }
    let path = "/home/dev/.local/state/farhelm";
    for (part, words) in [
        ("lead", "Farhelm will set up dev@newbox (ubuntu, x86_64):"),
        ("name-create-directories", "Create directories"),
        (&format!("path-create-directories-{path}"), path),
        ("explanation-upload-farhelm", "To dev<U+202E>box"),
    ] {
        let read = label(cx, &format!("setup-plan-{part}"));
        assert_eq!(read.as_deref(), Some(words), "{part}");
    }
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
    assert_eq!(answers, ["Cancel", "Set up, don't ask again", "Set up"]);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert_eq!(helm.commands(), [], "nothing was sent before an answer");
}

/// Why this matters: the question opens when the host's check ends, seconds after Add or Re-run, so an Enter meant for
/// something else can land on it. That Enter must not install anything on the machine (R-DJG9G, R-YNKQ8).
///
/// Specified: with the question on screen, one Enter closes it and sends nothing.
#[gpui::test]
fn enter_on_a_late_host_question_changes_nothing(cx: &mut TestAppContext) {
    let (mut helm, cx, _add) = open_rail_with(cx, vec![preferences(false)]);
    probe_a_plan(&mut helm, cx);
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Set up host · dev@newbox"),
        "the premise: the question opened"
    );
    keys(cx, "enter");
    assert_eq!(label(cx, "prompt"), None, "Enter closed the question");
    assert_eq!(helm.commands(), [], "and set up nothing");
}

/// Restoring the question while Add is checking the host takes effect before installation can start.
#[gpui::test]
fn add_asks_when_setup_confirmation_is_restored_during_the_probe(cx: &mut TestAppContext) {
    let (mut helm, cx, _add) = open_rail_with(cx, vec![preferences(true)]);
    assert!(!cx.update(|_, cx| super::asks_first(cx)));
    open_dialog(cx);
    type_text(cx, "dev@newbox");
    click(cx, "add-host-submit");
    let (probe, _) = one_probe(&mut helm);
    change_skip_after_probe(&mut helm, cx, false);
    helm.reply(probe, 200, Some(plan_reply()));
    settle(cx);
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Set up host · dev@newbox")
    );
    assert!(
        helm.commands().is_empty(),
        "installation waits for an answer"
    );
}

/// Whether Add host's destination field is drawn, and what it holds.
fn destination_open(cx: &mut VisualTestContext) -> Option<String> {
    frame(cx)
        .into_iter()
        .any(|node| node.element_id.as_deref() == Some("add-host-destination"))
        .then(|| destination(cx))
}

/// The old app had a Copy plan button so the plan could be read or kept elsewhere before anything changes; it copies
/// the helm's own text, so what is pasted is exactly what the helm will do. Specified: Copy plan puts the helm's
/// `confirmation` text on the clipboard, trailing newline included, and leaves the question open with nothing sent.
#[gpui::test]
fn copy_plan_copies_the_helms_plan_text(cx: &mut TestAppContext) {
    let (mut helm, cx, _add) = open_rail_with(cx, Vec::new());
    probe_a_plan(&mut helm, cx);
    click(cx, "setup-copy-plan");
    assert_eq!(
        cx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some(CONFIRMATION)
    );
    assert!(any_open(cx), "the question stays");
    assert_eq!(helm.commands(), []);
}

// ---- The answers ---------------------------------------------------------------------------------------------------

/// Confirming hands the helm its own one-use plan id and nothing else, so it can act only on the plan it showed; the
/// work goes through the operation store under the key the probe used, so it goes on after the question closes and a
/// second setup for the same add is refused. Specified: Set up closes the question, focus goes back to Add host, and
/// `POST /api/hosts/provision` with `{"probe_id": "p-1"}` is the dialog's key's work; the helm's 202 frees the key and
/// opens nothing.
#[gpui::test]
fn set_up_submits_the_plan_under_the_probes_key_and_closes(cx: &mut TestAppContext) {
    let (mut helm, cx, add) = open_rail_with(cx, Vec::new());
    let key = probe_a_plan(&mut helm, cx);
    click(cx, "prompt-confirm");
    assert!(!any_open(cx), "the question closed at once");
    assert!(focused(cx, &add), "focus went back to Add host");
    let (id, body) = one_command(&mut helm, Method::Post, "/api/hosts/provision");
    assert_eq!(body, json!({ "probe_id": "p-1" }));
    assert_eq!(work(&key, cx), Some(Work::Setup));

    helm.reply(id, 202, Some(json!({ "host_id": 3, "run_id": "run-3" })));
    settle(cx);
    assert_eq!(work(&key, cx), None, "accepted frees the key");
    assert!(!any_open(cx), "and opens nothing");
}

/// "Set up, don't ask again" is the old app's permanent answer: it sets this host up and turns on the shared preference
/// that skips the question next time, which Settings shows and can turn off. Specified: it sends the provision request
/// for `p-1` and `PUT /api/preferences` with only `{"skip_host_setup_confirmation": true}`, in either order, and closes
/// the question.
#[gpui::test]
fn the_permanent_answer_also_stops_asking(cx: &mut TestAppContext) {
    let (mut helm, cx, _add) = open_rail_with(cx, Vec::new());
    probe_a_plan(&mut helm, cx);
    click(cx, "prompt-alternative-0");
    assert!(!any_open(cx));
    let mut sent: Vec<(String, Option<Value>)> = helm
        .commands()
        .into_iter()
        .map(|command| {
            (
                format!("{:?} {}", command.method, command.path),
                command.body,
            )
        })
        .collect();
    // Sorted, so the assertion does not depend on which request the answer sends first.
    sent.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(
        sent,
        [
            (
                format!("{:?} /api/hosts/provision", Method::Post),
                Some(json!({ "probe_id": "p-1" }))
            ),
            (
                format!("{:?} /api/preferences", Method::Put),
                Some(json!({ "skip_host_setup_confirmation": true }))
            ),
        ]
    );
}

/// A failed save is reported, never treated as saved (the goal's rule for every save). The permanent answer's
/// preference save outlives the question that sent it, so its refusal shows on the Hosts panel's line. Specified: the
/// helm refusing the preference save puts "Set up new hosts without asking: " and its words on the panel, while the
/// setup itself goes on; opening Add host again takes the line away.
#[gpui::test]
fn a_refused_permanent_answer_shows_in_the_hosts_panel(cx: &mut TestAppContext) {
    let (mut helm, cx, _add) = open_rail_with(cx, Vec::new());
    let key = probe_a_plan(&mut helm, cx);
    click(cx, "prompt-alternative-0");
    let preference = helm
        .commands()
        .into_iter()
        .find(|command| command.path == "/api/preferences")
        .expect("the preference save was sent");
    helm.reply(
        preference.id,
        500,
        Some(json!("the helm's database refused")),
    );
    settle(cx);
    assert_eq!(
        label(cx, "hosts-stop-asking-error"),
        Some("Set up new hosts without asking: the helm's database refused".to_owned())
    );
    assert_eq!(work(&key, cx), Some(Work::Setup), "the setup goes on");
    open_dialog(cx);
    assert_eq!(
        label(cx, "hosts-stop-asking-error"),
        None,
        "a new add takes the line away"
    );
}

/// The operation store queues nothing, so a permanent answer given while another preference save is in flight (from
/// Settings, the templates dialog or a tunnel consent) sends nothing; dropped silently, the user would be asked again
/// next time with no word why. Specified: with a preference save of the test's own in flight, "Set up, don't ask again"
/// sends the provision request and no second preference save, and the panel shows "Set up new hosts without asking:"
/// with the words Settings uses for a press refused that way.
#[gpui::test]
fn a_permanent_answer_refused_for_another_preference_save_says_so_in_the_hosts_panel(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx, _add) = open_rail_with(cx, Vec::new());
    probe_a_plan(&mut helm, cx);
    let started = cx.update(|_, cx| {
        let operations = session::current_operations(cx).expect("a UI session");
        let command = crate::settings::skip_host_setup_command().expect("the command builds");
        operations.update(cx, |operations, cx| {
            operations.start(&OpKey::preferences(), command, cx, |_, _| {})
        })
    });
    assert_eq!(
        started,
        Ok(()),
        "the premise: another preference save is out"
    );
    let _ = helm.commands();

    click(cx, "prompt-alternative-0");
    let paths: Vec<String> = helm
        .commands()
        .into_iter()
        .map(|command| command.path)
        .collect();
    assert_eq!(paths, ["/api/hosts/provision"], "no second preference save");
    assert_eq!(
        label(cx, "hosts-stop-asking-error"),
        Some(format!(
            "Set up new hosts without asking: {}",
            crate::settings::Refused::WORDS
        ))
    );
}

/// Refuse the permanent answer's preference save with `words`, after "Set up, don't ask again" on a probed plan, and
/// check the premise: the panel shows the refusal.
fn refuse_stop_asking(helm: &mut FakeHelm, cx: &mut VisualTestContext, words: &str) {
    probe_a_plan(helm, cx);
    click(cx, "prompt-alternative-0");
    let preference = helm
        .commands()
        .into_iter()
        .find(|command| command.path == "/api/preferences")
        .expect("the preference save was sent");
    helm.reply(preference.id, 500, Some(json!(words)));
    settle(cx);
    assert_eq!(
        label(cx, "hosts-stop-asking-error"),
        Some(format!("Set up new hosts without asking: {words}")),
        "the premise: the refusal shows"
    );
}

/// R-XC6EG: a reset drops everything that came from the helm, and the permanent answer's refusal is the helm's words
/// kept outside the operation store. Specified: after the refusal shows, the channel breaking and the helm reconnecting
/// with its hosts leaves the panel without the line.
#[gpui::test]
fn a_refused_permanent_answer_is_gone_after_a_reset(cx: &mut TestAppContext) {
    let (mut helm, cx, _add) = open_rail_with(cx, Vec::new());
    refuse_stop_asking(&mut helm, cx, "the helm's database refused");
    helm.break_channel();
    settle(cx);
    helm.connect(vec![crate::hosts::tests::hosts(
        &crate::hosts::tests::reference_hosts(),
    )]);
    settle(cx);
    assert_eq!(label(cx, "hosts-stop-asking-error"), None);
}

/// Once "Set up new hosts without asking" is on, however it got there (Settings, a host dialog), a refusal to turn it
/// on no longer describes anything, and a line saying so would contradict the switch. Specified: after the refusal
/// shows, the helm pushing the preference row with the switch on takes the line away.
#[gpui::test]
fn a_refused_permanent_answer_is_gone_once_the_preference_is_on(cx: &mut TestAppContext) {
    // The preference row is in the snapshot, off, so the push below changes a collection the store holds.
    let (mut helm, cx, _add) = open_rail_with(cx, vec![preferences(false)]);
    refuse_stop_asking(&mut helm, cx, "the helm's database refused");
    let on = preferences(true);
    helm.push(CollectionChanges {
        collection: on.collection,
        meta: on.meta,
        upsert: on.entries,
        remove: Vec::new(),
    });
    settle(cx);
    assert_eq!(label(cx, "hosts-stop-asking-error"), None);
}

/// The panel's line lives in a global, which notifies no view by itself; the panel observes it. Every writer today also
/// redraws the window some other way, so only a write with nothing else going on shows the observer at work, as a
/// future writer or a cached panel would need it. Specified: with the panel drawn, an update that changes nothing
/// redraws it zero times (the premise); a bare write of a refusal to the global, with nothing else notified, redraws
/// it.
#[gpui::test]
fn the_panel_redraws_when_its_line_changes_alone(cx: &mut TestAppContext) {
    let (_helm, cx, _add) = open_rail_with(cx, Vec::new());
    let renders = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| crate::render_count::count("hosts-panel", cx))
    };
    let before = renders(cx);
    cx.update(|_, _| {});
    cx.run_until_parked();
    assert_eq!(
        renders(cx),
        before,
        "the premise: nothing redraws the panel by itself"
    );
    cx.update(|_, cx| {
        let store = crate::hosts::current_operations_id(cx);
        let words = crate::host_text::HostText::from_host("refused");
        super::show(cx, |lines| {
            lines.stop_asking = store.map(|store| (store, words))
        });
    });
    cx.run_until_parked();
    assert!(renders(cx) > before, "the write redrew the panel");
}

/// Cancel must change nothing on the host or in the preferences (`provisioning.spec.ts`, "cancel and a setup answer in
/// one burst add nothing and change no preference"). Specified: Cancel closes the question, sends nothing, and focus
/// goes back to Add host.
#[gpui::test]
fn cancel_sends_nothing(cx: &mut TestAppContext) {
    let (mut helm, cx, add) = open_rail_with(cx, Vec::new());
    probe_a_plan(&mut helm, cx);
    click(cx, "prompt-cancel");
    assert!(!any_open(cx));
    assert!(focused(cx, &add));
    assert_eq!(helm.commands(), []);
}

/// With "Set up new hosts without asking" on, the user has already answered: the old app submitted at once without
/// showing the plan. Specified: with the preference on, a `provisionable` reply opens nothing, closes Add host, and
/// sends the provision request for `p-1` under the dialog's key.
#[gpui::test]
fn with_the_preference_on_a_plan_is_submitted_without_asking(cx: &mut TestAppContext) {
    let (mut helm, cx, _add) = open_rail_with(cx, vec![preferences(true)]);
    let key = probe_a_plan(&mut helm, cx);
    assert!(!any_open(cx), "no question, and Add host closed");
    let (_, body) = one_command(&mut helm, Method::Post, "/api/hosts/provision");
    assert_eq!(body, json!({ "probe_id": "p-1" }));
    assert_eq!(work(&key, cx), Some(Work::Setup));
}

/// Why this matters: with "Set up new hosts without asking" on, the plan alone starts an install, so a plan that arrives
/// after the user closed Add host must start nothing on that machine (R-KTTYS, R-YPTV5).
/// [`with_the_preference_on_a_plan_is_submitted_without_asking`] shows the same plan being sent while the dialog is open.
///
/// Specified: with the preference on, Escape closes Add host while its check is out; the plan then opens nothing, sends
/// nothing and frees the check's key.
#[gpui::test]
fn a_plan_after_add_host_closed_sets_up_nothing_with_the_preference_on(cx: &mut TestAppContext) {
    let (mut helm, cx, _add) = open_rail_with(cx, vec![preferences(true)]);
    open_dialog(cx);
    type_text(cx, "dev@newbox");
    let key = dialog_key(cx);
    click(cx, "add-host-submit");
    let (probe, _) = one_probe(&mut helm);
    assert!(
        !cx.update(|_, cx| super::asks_first(cx)),
        "the premise: setup does not ask"
    );
    assert_eq!(work(&key, cx), Some(Work::Probe), "the premise");
    keys(cx, "escape");
    assert!(!any_open(cx), "Add host closed");
    helm.reply(probe, 200, Some(plan_reply()));
    settle(cx);
    assert!(!any_open(cx), "the plan opened nothing");
    assert_eq!(helm.commands(), [], "and set up nothing");
    assert_eq!(work(&key, cx), None, "the key is free");
}

// ---- A refused setup -----------------------------------------------------------------------------------------------

/// The old app reopened the form after a definite refusal ("a refused ADD attempt reopens the form"), so the user can
/// fix what was refused and try again; the plan is spent, so Add probes again. The reopened dialog still names the Add
/// host button that opened the first one, but R-DK175 returns focus to that button only if it held focus as the
/// dialog opened; run under macOS's click rule, where no click focused it. Specified: a 409 to the provision request
/// reopens Add host holding `dev@newbox` and `newbox1` with the helm's words in its error line, and the setup
/// confirmation does not come back; Escape then closes it with focus back where it was before the click on Add host,
/// not on Add host.
#[gpui::test]
fn a_refused_setup_reopens_add_host_with_the_destination_alias_and_reason(cx: &mut TestAppContext) {
    let (mut helm, cx, add) = open_rail_with(cx, Vec::new());
    cx.update(|_, cx| focus::set_click_focuses_controls(false, cx));
    let before = focused_id(cx);
    assert!(!focused(cx, &add), "the premise: Add host is unfocused");
    probe_a_plan(&mut helm, cx);
    click(cx, "prompt-confirm");
    let (id, _) = one_command(&mut helm, Method::Post, "/api/hosts/provision");
    helm.reply(id, 409, Some(json!(USED)));
    settle(cx);
    assert_eq!(destination_open(cx).as_deref(), Some("dev@newbox"));
    assert_eq!(error_line(cx).as_deref(), Some(USED));
    assert_eq!(label(cx, "prompt"), None, "no setup question");
    assert_eq!(alias(cx), "newbox1");
    assert!(
        frame(cx).iter().any(|node| {
            node.element_id.as_deref() == Some("add-host-tailscale")
                && node.toggled == Some(gpui::Toggled::True)
        }),
        "the reopened draft kept its Tailscale mode"
    );
    keys(cx, "escape");
    assert!(
        !any_open(cx),
        "the premise: Escape closed the reopened dialog"
    );
    assert_eq!(
        focused_id(cx),
        before,
        "focus went back where it was, not to the Add host button, which the click never focused"
    );
}

/// R-V4P1S: once the user has moved on, a result opens no dialog and shows where it belongs. A
/// refused new host has no row, so the Hosts panel says it, until Add host opens again, as the old panel's error went
/// when the form opened. Specified: after Set up, a key press, then a 409, no layer opens and the panel shows "Add
/// host: " and the helm's words; opening Add host again takes the line away.
#[gpui::test]
fn a_setup_refused_after_the_user_moved_on_shows_in_the_hosts_panel(cx: &mut TestAppContext) {
    let (mut helm, cx, _add) = open_rail_with(cx, Vec::new());
    probe_a_plan(&mut helm, cx);
    click(cx, "prompt-confirm");
    let (id, _) = one_command(&mut helm, Method::Post, "/api/hosts/provision");
    keys(cx, "tab");
    helm.reply(id, 409, Some(json!(USED)));
    settle(cx);
    assert!(!any_open(cx), "nothing opened");
    assert_eq!(
        label(cx, "hosts-add-error"),
        Some(format!("Add host: {USED}"))
    );
    open_dialog(cx);
    assert_eq!(
        label(cx, "hosts-add-error"),
        None,
        "a new add takes the line away"
    );
}

/// The old app reopened the form after a refused setup on the remembered-answer path too ("a refused ADD attempt reopens
/// the form"); judging that path by Add's mark must not lose it when the user did nothing since. Specified: with the
/// preference on and no input after Add, a 409 to the plan that went out without asking reopens Add host holding
/// `dev@newbox` and `newbox1` with the helm's words in its error line, and the panel shows nothing.
#[gpui::test]
fn without_asking_a_refusal_reopens_add_host_when_the_user_stayed(cx: &mut TestAppContext) {
    let (mut helm, cx, _add) = open_rail_with(cx, vec![preferences(true)]);
    probe_a_plan(&mut helm, cx);
    let (id, _) = one_command(&mut helm, Method::Post, "/api/hosts/provision");
    assert!(
        !any_open(cx),
        "the premise: the plan went out without asking"
    );
    helm.reply(id, 409, Some(json!(USED)));
    settle(cx);
    assert_eq!(destination_open(cx).as_deref(), Some("dev@newbox"));
    assert_eq!(alias(cx), "newbox1");
    assert_eq!(error_line(cx).as_deref(), Some(USED));
    assert_eq!(
        label(cx, "hosts-add-error"),
        None,
        "the panel shows nothing"
    );
}

/// Without asking, the plan goes out on the strength of the Add, so whether the user moved on is judged from the Add,
/// not from when the plan arrived: a refusal must not reopen Add host over whatever the user turned to while the probe
/// was out. Specified: with the preference on, Tab while the probe is out, a plan that goes out at once, and a 409 to
/// it, no layer opens and the panel shows "Add host: " and the helm's words.
#[gpui::test]
fn without_asking_a_refusal_after_the_user_moved_on_opens_nothing(cx: &mut TestAppContext) {
    let (mut helm, cx, _add) = open_rail_with(cx, vec![preferences(true)]);
    open_dialog(cx);
    type_text(cx, "dev@newbox");
    click(cx, "add-host-submit");
    let (id, _) = one_probe(&mut helm);
    keys(cx, "tab");
    helm.reply(id, 200, Some(plan_reply()));
    settle(cx);
    let (id, _) = one_command(&mut helm, Method::Post, "/api/hosts/provision");
    assert!(
        !any_open(cx),
        "the premise: the plan went out without asking"
    );
    helm.reply(id, 409, Some(json!(USED)));
    settle(cx);
    assert!(!any_open(cx), "nothing opened");
    assert_eq!(
        label(cx, "hosts-add-error"),
        Some(format!("Add host: {USED}"))
    );
}

/// The setup confirmation is a dialog the user did not just ask for once they have moved on, so it must not open then
/// (the goal's "No queue for results that arrive later"); the dialog still open says what Add found. Specified:
/// Shift+Tab during the probe, then a plan, opens no question and sends nothing; Add host shows that Farhelm is not
/// running there and Add shows the plan.
#[gpui::test]
fn a_plan_after_the_user_moved_on_opens_no_confirmation(cx: &mut TestAppContext) {
    let (mut helm, cx, _add) = open_rail_with(cx, Vec::new());
    open_dialog(cx);
    type_text(cx, "dev@newbox");
    click(cx, "add-host-submit");
    let (id, _) = one_probe(&mut helm);
    keys(cx, "shift-tab");
    helm.reply(id, 200, Some(plan_reply()));
    settle(cx);
    assert_eq!(label(cx, "prompt"), None, "no setup question");
    assert_eq!(error_line(cx).as_deref(), Some(super::MOVED_ON));
    assert_eq!(helm.commands(), []);
}

// ---- The rerun -----------------------------------------------------------------------------------------------------

/// The Hosts panel over the reference hosts, `build-box` (host 2) with a failed setup, in a column as the app draws it
/// and a window as large as the reference screens'; with "Set up new hosts without asking" on when `without_asking` is.
fn panel_with_a_failed_setup(
    cx: &mut TestAppContext,
    without_asking: bool,
) -> (FakeHelm, &mut VisualTestContext) {
    use crate::hosts::tests::{hosts, open_panel_in_column, progress, reference_hosts, run};
    use farhelm_proto::provisioning::{ProvisioningOperation, RunStatus};
    let snapshot = vec![
        hosts(&reference_hosts()),
        progress(&[run(2, ProvisioningOperation::Add, RunStatus::Failed)]),
        preferences(without_asking),
        crate::sign_in::tests::questions(&[]),
        CollectionState {
            collection: Collection::SshSignInCompletions,
            meta: meta(&[]),
            entries: Vec::new(),
        },
    ];
    let (helm, _, cx) = open_panel_in_column(cx, snapshot);
    cx.simulate_resize(gpui::size(gpui::px(1600.), gpui::px(1000.)));
    settle(cx);
    (helm, cx)
}

/// Re-run `build-box`'s setup by the command itself, as a press on a menu drawn before a launch started does. The menu
/// greys Re-run while a launch is in flight, so a click there reaches nothing.
fn rerun_past_the_menu(cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        let host = crate::hosts::listed(2, cx).expect("build-box is listed");
        let asks = super::asks_first(cx);
        super::rerun(&host, asks, focus::Mark::take(cx), window, cx);
    });
    settle(cx);
}

/// Choose Re-run from `build-box`'s menu and check that it sent its probe; the probe's id.
fn choose_rerun(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> u64 {
    click(cx, "host-menu-toggle-2");
    click(cx, "host-menu-rerun");
    one_probe(helm).0
}

/// Re-run `build-box`'s failed setup and leave its check waiting for the SSH question it asked, with the question's
/// popover closed so that the host's menu can be reached. The caller has to have attached [`crate::sign_in::SignIn`].
/// Returns the question's id; [`answer_registered_question`] ends the wait.
fn wait_on_registered_question(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> String {
    use farhelm_proto::ui_channel::{SshConnectionPurpose, SshQuestion};

    let probe = choose_rerun(helm, cx);
    helm.reply(probe, 202, Some(json!({"attempt": "registered-check"})));
    settle(cx);
    let key = OpKey::host("2");
    assert_eq!(work(&key, cx), Some(Work::Probe));
    let question = SshQuestion {
        attempt: "registered-check".into(),
        purpose: SshConnectionPurpose::Setup,
        ..crate::sign_in::tests::question("registered-question", 2, "Verification code:", false)
    };
    let shown = crate::sign_in::tests::questions(std::slice::from_ref(&question));
    helm.push(CollectionChanges {
        collection: shown.collection,
        meta: shown.meta,
        upsert: shown.entries,
        remove: Vec::new(),
    });
    settle(cx);
    assert!(
        cx.update(|_, cx| {
            session::current_store(cx).is_some_and(|store| {
                store
                    .read(cx)
                    .collections()
                    .get::<SshQuestion>(&question.id)
                    .is_some()
            })
        }),
        "premise: the host is waiting for its SSH answer"
    );
    assert!(helm.commands().is_empty());

    // Close the sign-in popover to reach the host menu. The SSH question stays pending until answered or cancelled.
    assert!(
        label(cx, "ssh-sign-in-send").is_some(),
        "premise: the sign-in popover is open"
    );
    keys(cx, "escape");
    assert!(label(cx, "ssh-sign-in-send").is_none());
    assert!(
        helm.commands().is_empty(),
        "closing the popover leaves the check pending"
    );
    assert_eq!(work(&key, cx), Some(Work::Probe));
    question.id
}

/// The user answered the question from [`wait_on_registered_question`]: the helm takes it away and reports the check
/// ready.
fn answer_registered_question(helm: &mut FakeHelm, question: String, cx: &mut VisualTestContext) {
    helm.push(CollectionChanges {
        collection: Collection::SshQuestions,
        meta: meta(&[]),
        upsert: Vec::new(),
        remove: vec![question],
    });
    helm.push(CollectionChanges {
        collection: Collection::SshSignInCompletions,
        meta: meta(&["registered-check"]),
        upsert: vec![KeyedEntry {
            key: "registered-check".into(),
            value: json!({"attempt": "registered-check", "result": "ready"}),
        }],
        remove: Vec::new(),
    });
    settle(cx);
}

/// A detached question must leave Remove available while the host is asking. A Ready that arrives during a refused
/// Remove still belongs to the same host and must replay once the Delete reply frees the command slot.
///
/// Remove is then the only command that can act, and the menu must not start on it: Enter pressed from habit would
/// remove the host, without a question where the user turned that off. Specified for this: the menu opened with a click,
/// and with Up on its toggle, starts on Retry.
#[gpui::test]
fn remove_starts_during_host_setup_sign_in_and_defers_ready_replay(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel_with_a_failed_setup(cx, false);
    let _sign_in = cx.update(crate::sign_in::SignIn::attach);
    let question = wait_on_registered_question(&mut helm, cx);
    let key = OpKey::host("2");
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(true, cx));
    click(cx, "host-menu-toggle-2");
    assert_eq!(focused_id(cx).as_deref(), Some("host-menu-retry"));
    keys(cx, "escape");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("host-menu-toggle-2"),
        "the premise: Up is pressed on the toggle"
    );
    keys(cx, "up");
    assert_eq!(focused_id(cx).as_deref(), Some("host-menu-retry"));
    click(cx, "host-menu-remove");
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Remove host · build-box")
    );
    click(cx, "prompt-confirm");
    let (removal, _) =
        crate::hosts::remove::tests::one_removal(&mut helm, Method::Delete, "/api/hosts/2");
    assert_eq!(work(&key, cx), Some(Work::RemoveHost));

    answer_registered_question(&mut helm, question, cx);
    assert!(
        helm.commands().is_empty(),
        "a Ready waits for the removal reply"
    );
    assert_eq!(work(&key, cx), Some(Work::RemoveHost));

    // The sign-in is over even if its completion ages out before the Remove reply arrives.
    helm.push(CollectionChanges {
        collection: Collection::SshSignInCompletions,
        meta: meta(&[]),
        upsert: Vec::new(),
        remove: vec!["registered-check".into()],
    });
    // sleep-ok: cross the sign-in inactivity deadline while the fake helm still holds the Remove reply.
    cx.executor().advance_clock(
        crate::hosts::setup_sign_in::ABANDON_AFTER + std::time::Duration::from_secs(1),
    );
    settle(cx);
    assert!(helm.commands().is_empty());
    assert_eq!(work(&key, cx), Some(Work::RemoveHost));

    helm.reply(removal, 409, Some(json!({"error": "host busy"})));
    settle(cx);
    let (replay, body) = one_probe(&mut helm);
    assert_eq!(
        body["target"],
        json!({"kind": "ssh-host", "host": 2, "destination": "dev@build-box"})
    );
    helm.reply(
        replay,
        404,
        Some(json!({"error": "host no longer registered"})),
    );
    settle(cx);
    assert_eq!(work(&key, cx), None);
}

/// The host to forget is one that does not answer, so it may well be the one whose sign-in is still waiting (R-7G71N).
/// If only Remove could pass that wait, **Forget this host** would be offered and then refused as busy on exactly the
/// host it is for.
///
/// Specified: with a setup check waiting for its SSH answer, a Remove refused with the offer leaves the check waiting;
/// the confirmed Forget is then sent under the host's key. A Ready that arrives while it is out sends nothing, and after
/// a refused Forget the check goes out again for the same host.
#[gpui::test]
fn forget_starts_during_host_setup_sign_in_and_defers_ready_replay(cx: &mut TestAppContext) {
    use farhelm_proto::ui_channel::HelmMarker;

    let (mut helm, cx) = panel_with_a_failed_setup(cx, false);
    let _sign_in = cx.update(crate::sign_in::SignIn::attach);
    let question = wait_on_registered_question(&mut helm, cx);
    let key = OpKey::host("2");

    click(cx, "host-menu-toggle-2");
    click(cx, "host-menu-remove");
    click(cx, "prompt-confirm");
    let (removal, _) =
        crate::hosts::remove::tests::one_removal(&mut helm, Method::Delete, "/api/hosts/2");
    helm.reply_marked(
        removal,
        409,
        vec![HelmMarker::CheckForgetHost],
        Some(json!("containers are still on it")),
    );
    settle(cx);
    assert_eq!(work(&key, cx), Some(Work::Probe), "the check still waits");
    let (check, _) = one_command(&mut helm, Method::Post, "/api/hosts/2/forget-check");
    helm.reply(
        check,
        200,
        Some(json!({ "offer": {
            "entry": "entry-token",
            "destination": "dev@build-box",
            "finding": { "kind": "no_answer", "reason": "No route to host" },
            "containers": [{ "name": "farhelm-sess-gone", "label": "parser work" }],
            "recipes": [],
        }})),
    );
    settle(cx);
    click(cx, "prompt-confirm");
    let (forget, _) =
        crate::hosts::remove::tests::one_removal(&mut helm, Method::Post, "/api/hosts/2/forget");
    assert_eq!(work(&key, cx), Some(Work::ForgetHost));

    answer_registered_question(&mut helm, question, cx);
    assert!(
        helm.commands().is_empty(),
        "a Ready waits for the Forget reply"
    );
    assert_eq!(work(&key, cx), Some(Work::ForgetHost));

    helm.reply(forget, 409, Some(json!("work on recipe dev is running")));
    settle(cx);
    let (_, body) = one_probe(&mut helm);
    assert_eq!(
        body["target"],
        json!({"kind": "ssh-host", "host": 2, "destination": "dev@build-box"})
    );
}

/// R-0JSSM: "an existing entry is set up again from its own row", and the old app's rerun probed "the
/// registered destination" before asking again; the drive of the first Add host port found no way to try a failed setup
/// again. The question names the host as its row does, and confirming hands the helm its one-use plan under the host's
/// own key. Specified: the menu of a host whose setup failed starts on Retry and offers Re-run ("Run this host's
/// setup again"); choosing it closes the menu and sends `POST /api/hosts/probe` for `dev@build-box` with the recorded
/// install paths (none) and no new entry, under the host's key, while the row reads "Setting up…"; the plan opens "Set up
/// host · build-box" with focus on Cancel; Set up sends `POST /api/hosts/provision` for `p-1` under the host's key, focus
/// returns to the row's toggle, and a refusal of it shows under the row with nothing opened.
/// The preference in the Re-run frame can require a question even if skipping is enabled while the probe is out.
#[gpui::test]
fn re_run_probes_the_registered_destination_and_sets_up_under_the_hosts_key(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx) = panel_with_a_failed_setup(cx, false);
    click(cx, "host-menu-toggle-2");
    assert_eq!(focused_id(cx).as_deref(), Some("host-menu-retry"));
    assert_eq!(label(cx, "host-menu-rerun").as_deref(), Some("Re-run"));
    assert!(painted(cx).contains("Run this host's setup again"));
    click(cx, "host-menu-rerun");
    assert!(!any_open(cx), "the menu closed");
    let (probe, body) = one_probe(&mut helm);
    assert_eq!(
        body,
        json!({
            "target": { "kind": "ssh-host", "host": 2, "destination": "dev@build-box" },
            "remote_farhelm": null,
            "remote_state_dir": null,
        })
    );
    let key = OpKey::host("2");
    assert_eq!(work(&key, cx), Some(Work::Probe));
    assert_eq!(label(cx, "host-status-2").as_deref(), Some("Setting up…"));

    change_skip_after_probe(&mut helm, cx, true);
    helm.reply(probe, 200, Some(plan_reply()));
    settle(cx);
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Set up host · build-box")
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    // A registered host's setup has no draft to lose.
    let cancel = crate::test_support::focused_handle(cx);
    assert!(!cx.update(|window, cx| focus::is_destructive(&cancel, window, cx)));
    click(cx, "prompt-confirm");
    assert!(!any_open(cx), "the question closed");
    let (setup, body) = one_command(&mut helm, Method::Post, "/api/hosts/provision");
    assert_eq!(body, json!({ "probe_id": "p-1" }));
    assert_eq!(work(&key, cx), Some(Work::Setup));
    assert_eq!(focused_id(cx).as_deref(), Some("host-menu-toggle-2"));

    helm.reply(setup, 409, Some(json!(USED)));
    settle(cx);
    assert_eq!(label(cx, "host-error-2").as_deref(), Some(USED));
    assert!(!any_open(cx), "a rerun's refusal opens nothing");
}

/// The question is about a host in the list, so it must go when the host does (R-2805S). Left open, its Set up would be
/// refused under a row that no longer exists, and the user would see nothing happen.
///
/// Specified: with the question of `build-box`'s Re-run open, a pushed hosts list without `build-box` closes it and
/// nothing is sent. A sandbox's creation question does the same (`hosts/environment_tests.rs`,
/// `a_sandboxs_rerun_question_closes_when_the_sandbox_is_gone`).
#[gpui::test]
fn a_reruns_question_closes_when_its_host_is_gone(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel_with_a_failed_setup(cx, false);
    let probe = choose_rerun(&mut helm, cx);
    helm.reply(probe, 200, Some(plan_reply()));
    settle(cx);
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Set up host · build-box"),
        "the premise: the question opened"
    );
    crate::hosts::remove::tests::push_removed(&mut helm, cx);
    assert!(!any_open(cx), "the question went with its host");
    assert_eq!(helm.commands(), [], "and set up nothing");
}

/// Restoring the question during Re-run takes effect before the held plan can install on a registered host.
#[gpui::test]
fn rerun_asks_when_setup_confirmation_is_restored_during_the_probe(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel_with_a_failed_setup(cx, true);
    assert!(!cx.update(|_, cx| super::asks_first(cx)));
    let probe = choose_rerun(&mut helm, cx);
    change_skip_after_probe(&mut helm, cx, false);
    helm.reply(probe, 200, Some(plan_reply()));
    settle(cx);
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Set up host · build-box")
    );
    assert!(
        helm.commands().is_empty(),
        "installation waits for an answer"
    );
}

/// The rerun's probe can find the host is now a manual install, and its answer outlives the menu that asked, so it has
/// to show where the host is; a refusal of the probe shows there the same way. Specified: a `manual` reply puts its
/// reason under `build-box`'s row and opens nothing; a second Re-run whose probe the helm refuses replaces it with the
/// refusal's words.
#[gpui::test]
fn a_rerun_that_leads_nowhere_says_why_under_the_row(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel_with_a_failed_setup(cx, false);
    let probe = choose_rerun(&mut helm, cx);
    helm.reply(
        probe,
        200,
        Some(json!({ "result": "manual", "reason": "no systemd user manager" })),
    );
    settle(cx);
    assert_eq!(
        label(cx, "host-error-2").as_deref(),
        Some("no systemd user manager")
    );
    assert!(!any_open(cx));

    let probe = choose_rerun(&mut helm, cx);
    helm.reply(probe, 504, Some(json!("the host timed out")));
    settle(cx);
    assert_eq!(
        label(cx, "host-error-2").as_deref(),
        Some("the host timed out")
    );
}

/// A sandbox can become suspended between the painted Re-run menu and the
/// helm's probe. Hosts must show how to continue while retaining the failure
/// that originally made Re-run available.
#[gpui::test]
fn a_refused_tensorlake_setup_rerun_keeps_the_failed_progress(cx: &mut TestAppContext) {
    use crate::hosts::tests::{connected, host, hosts, open_panel_in_column, progress, run};
    use farhelm_proto::provisioning::{ProvisioningOperation, RunStatus};

    let mut failed = run(2, ProvisioningOperation::Add, RunStatus::Failed);
    failed.message = Some("the earlier install failed".into());
    let (mut helm, _, cx) = open_panel_in_column(
        cx,
        vec![
            hosts(&[host(2, "tensorlake", connected())]),
            progress(&[failed]),
        ],
    );
    cx.simulate_resize(gpui::size(gpui::px(1600.), gpui::px(1000.)));
    settle(cx);
    let earlier = Some("the earlier install failed");
    assert_eq!(label(cx, "host-run-message-2").as_deref(), earlier);

    click(cx, "host-menu-toggle-2");
    click(cx, "host-menu-rerun");
    let (read, _) = one_command(&mut helm, Method::Get, "/api/tensorlake");
    helm.reply(read, 500, Some(json!("account unavailable")));
    settle(cx);
    let (probe, body) = one_command(&mut helm, Method::Post, "/api/hosts/probe");
    assert_eq!(
        body,
        json!({ "target": { "kind": "tensorlake-host", "host": 2 } })
    );
    let reason = "this host's Tensorlake sandbox is suspended, so Farhelm cannot reach it; resume the sandbox first, then try again";
    helm.reply(probe, 409, Some(json!(reason)));
    settle(cx);

    assert_eq!(label(cx, "host-error-2").as_deref(), Some(reason));
    assert_eq!(label(cx, "host-run-message-2").as_deref(), earlier);
    assert!(!any_open(cx));
    assert_eq!(helm.commands(), [], "the refusal sends no confirmation");
}

/// "Set up new hosts without asking" covers reruns too (the old app submitted a rerun's plan on the remembered answer).
/// Specified: with the preference on, the rerun's plan goes straight to `POST /api/hosts/provision` under the host's
/// key and no question opens.
#[gpui::test]
fn with_the_preference_on_a_rerun_sets_up_without_asking(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel_with_a_failed_setup(cx, true);
    let probe = choose_rerun(&mut helm, cx);
    helm.reply(probe, 200, Some(plan_reply()));
    settle(cx);
    assert!(!any_open(cx), "no question");
    let (_, body) = one_command(&mut helm, Method::Post, "/api/hosts/provision");
    assert_eq!(body, json!({ "probe_id": "p-1" }));
    assert_eq!(work(&OpKey::host("2"), cx), Some(Work::Setup));
}

/// R-V4P1S: a result that arrives after the user moved on opens nothing over what they are doing
/// (the goal's "No queue for results that arrive later"). The rerun's plan is such a result, and with nothing to open
/// its row is where the user learns why nothing happened. Specified: after Re-run, a key press, then the probe's plan:
/// no question opens, `build-box`'s row says "Farhelm is not running on this host. Choose Re-run again ...", and no
/// setup is sent.
#[gpui::test]
fn a_reruns_plan_after_the_user_moved_on_opens_nothing_and_says_so(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel_with_a_failed_setup(cx, false);
    let probe = choose_rerun(&mut helm, cx);
    keys(cx, "shift-tab");
    helm.reply(probe, 200, Some(plan_reply()));
    settle(cx);
    assert_eq!(label(cx, "prompt"), None, "no setup question");
    assert!(!any_open(cx));
    assert_eq!(
        label(cx, "host-error-2").as_deref(),
        Some(super::RERUN_MOVED_ON)
    );
    assert_eq!(helm.commands(), [], "nothing was provisioned");
}

// ---- During a session launch ---------------------------------------------------------------------------------------

/// The refusal every host registry change gives during a session launch, after the action's name.
fn during_launch(action: &str) -> String {
    format!("{action}: {}", crate::hosts::LAUNCH_IN_FLIGHT)
}

/// Why this matters: a setup is a host registry change, which the migration keeps out of the way of a session launch,
/// and the setup question can stay open while a launch starts, so checking only at Add would let Set up put a new host
/// beside the launch. The refusal takes the path a helm refusal of the setup takes, so the user can try again with the
/// fields as they were. Specified: with the setup question open and a launcher `Launch` in flight, Set up sends no
/// provision request and reopens Add host holding `dev@newbox` and `newbox1`, its error line reading "Add host: not
/// started, a session launch is in progress; try again when it finishes".
#[gpui::test]
fn set_up_during_a_launch_sends_nothing_and_reopens_add_host_saying_why(cx: &mut TestAppContext) {
    let (mut helm, cx, _add) = open_rail_with(cx, Vec::new());
    probe_a_plan(&mut helm, cx);
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Set up host · dev@newbox"),
        "the premise: the setup question is open"
    );
    start_work(&mut helm, cx, Work::Launch, OpKey::new_launch());
    click(cx, "prompt-confirm");
    assert_eq!(helm.commands(), [], "no setup was sent");
    assert_eq!(destination_open(cx).as_deref(), Some("dev@newbox"));
    assert_eq!(alias(cx), "newbox1");
    assert_eq!(error_line(cx), Some(during_launch("Add host")));
    assert_eq!(
        label(cx, "hosts-setup-not-started"),
        None,
        "said once, in Add host"
    );
    assert_eq!(label(cx, "hosts-add-error"), None, "said once, in Add host");
}

/// Why this matters: a permanent answer whose setup was refused must not leave half its effect behind, or the next Add
/// would skip the very question the user was answering. Specified: with the setup question open and a launcher
/// `Launch` in flight, "Set up, don't ask again" sends neither the provision request nor the preference, and Add host
/// reopens saying why.
#[gpui::test]
fn the_permanent_answer_during_a_launch_leaves_the_preference_off(cx: &mut TestAppContext) {
    let (mut helm, cx, _add) = open_rail_with(cx, Vec::new());
    probe_a_plan(&mut helm, cx);
    start_work(&mut helm, cx, Work::Launch, OpKey::new_launch());
    click(cx, "prompt-alternative-0");
    assert_eq!(
        helm.commands(),
        [],
        "neither the setup nor the preference was sent"
    );
    assert_eq!(error_line(cx), Some(during_launch("Add host")));
}

/// Why this matters: without asking, Add host closes as the plan goes out, and a submission refused at once must reopen
/// it after that close, or the close would take the reopened dialog with it and the refusal would show nowhere.
/// Specified: with "Set up new hosts without asking" on, a launcher `Launch` started (by no input) while the probe is
/// out, and then a plan, nothing is provisioned, Add host is open holding `dev@newbox` and `newbox1` with "Add host:
/// not started, …" in its error line, and the panel shows no line.
#[gpui::test]
fn without_asking_a_setup_refused_during_a_launch_reopens_add_host(cx: &mut TestAppContext) {
    let (mut helm, cx, _add) = open_rail_with(cx, vec![preferences(true)]);
    open_dialog(cx);
    type_text(cx, "dev@newbox");
    keys(cx, "tab tab");
    assert!(alias_focused(cx), "the premise: Tab reached the alias");
    type_text(cx, "newbox1");
    click(cx, "add-host-submit");
    let (probe, _) = one_probe(&mut helm);
    start_work(&mut helm, cx, Work::Launch, OpKey::new_launch());
    helm.reply(probe, 200, Some(plan_reply()));
    settle(cx);
    assert_eq!(helm.commands(), [], "no setup was sent");
    assert_eq!(destination_open(cx).as_deref(), Some("dev@newbox"));
    assert_eq!(alias(cx), "newbox1");
    assert_eq!(error_line(cx), Some(during_launch("Add host")));
    assert_eq!(label(cx, "hosts-setup-not-started"), None);
}

/// Why this matters: the same rule for a registered host's setup, which has no Add host to reopen, so the Hosts panel's
/// line says it, naming the host as Remove's line does. Specified: with a rerun's setup question open for `build-box`
/// and a session's `Restart` in flight, Set up sends no provision request, opens nothing, and the panel's line says
/// "Set up build-box: not started, a session launch is in progress; try again when it finishes", with nothing under the
/// row.
#[gpui::test]
fn set_up_of_a_rerun_during_a_launch_says_why_on_the_panel(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel_with_a_failed_setup(cx, false);
    let probe = choose_rerun(&mut helm, cx);
    helm.reply(probe, 200, Some(plan_reply()));
    settle(cx);
    assert!(
        label(cx, "prompt").is_some(),
        "the premise: the setup question is open"
    );
    start_work(&mut helm, cx, Work::Restart, OpKey::session("s1"));
    click(cx, "prompt-confirm");
    assert_eq!(helm.commands(), [], "no setup was sent");
    assert!(!any_open(cx), "nothing opened");
    assert_eq!(
        label(cx, "hosts-setup-not-started"),
        Some(during_launch("Set up build-box"))
    );
    assert_eq!(label(cx, "host-error-2"), None, "no record under the row");
}

/// Why this matters: Re-run starts a host registry change too (its probe can register an answering supervisor, and its
/// plan leads to a setup), so it waits for a launch as Add does, and says why. Specified: with a session's `Replace` in
/// flight, a Re-run of `build-box` from a menu drawn before the Replace sends nothing, and the panel's line says "Re-run
/// build-box: not started, a session launch is in progress; try again when it finishes"; once the Replace settles,
/// Re-run sends its probe and the line goes.
#[gpui::test]
fn re_run_during_a_launch_sends_nothing_and_says_why_on_the_panel(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel_with_a_failed_setup(cx, false);
    let replace = start_work(&mut helm, cx, Work::Replace, OpKey::session("s1"));
    rerun_past_the_menu(cx);
    assert_eq!(helm.commands(), [], "no probe was sent");
    assert_eq!(
        label(cx, "hosts-setup-not-started"),
        Some(during_launch("Re-run build-box"))
    );

    helm.reply(replace, 200, None);
    settle(cx);
    assert!(nothing_in_flight(cx), "the premise: the Replace settled");
    choose_rerun(&mut helm, cx);
    assert_eq!(label(cx, "hosts-setup-not-started"), None, "the line went");
}

/// Why this matters: once the user has moved on, a new host's setup refused during a launch has no dialog to reopen, so
/// the Hosts panel says it, and in the words the panel gives a helm refusal of the same setup ("Add host: "), so one add
/// does not read two ways depending on who refused it. Specified: with "Set up new hosts without asking" on, a key press
/// while the probe is out, a launcher `Launch` in flight, and then a plan, nothing is provisioned, no layer opens, and
/// the panel's line reads "Add host: not started, a session launch is in progress; try again when it finishes".
#[gpui::test]
fn a_setup_refused_during_a_launch_after_the_user_moved_on_says_add_host_on_the_panel(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx, _add) = open_rail_with(cx, vec![preferences(true)]);
    open_dialog(cx);
    type_text(cx, "dev@newbox");
    click(cx, "add-host-submit");
    let (probe, _) = one_probe(&mut helm);
    keys(cx, "tab");
    start_work(&mut helm, cx, Work::Launch, OpKey::new_launch());
    helm.reply(probe, 200, Some(plan_reply()));
    settle(cx);
    assert_eq!(helm.commands(), [], "no setup was sent");
    assert!(!any_open(cx), "nothing opened");
    assert_eq!(
        label(cx, "hosts-setup-not-started"),
        Some(during_launch("Add host"))
    );
}

/// Why this matters: the panel's line says a setup was not started, which stops being true once one is, so a setup that
/// goes out must take it away, as a rerun that goes out does. Specified: after a Re-run refused during a session's
/// `Replace` put "Re-run build-box: not started, …" on the panel, and the Replace settled, a setup submission that the
/// operation store starts takes the line away.
#[gpui::test]
fn a_setup_that_goes_out_takes_the_not_started_line_away(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel_with_a_failed_setup(cx, false);
    let replace = start_work(&mut helm, cx, Work::Replace, OpKey::session("s1"));
    rerun_past_the_menu(cx);
    assert!(
        label(cx, "hosts-setup-not-started").is_some(),
        "the premise: the line shows"
    );
    helm.reply(replace, 200, None);
    settle(cx);
    assert!(nothing_in_flight(cx), "the premise: the Replace settled");

    cx.update(|window, cx| {
        let offer = reference_offer(cx.focus_handle(), focus::Mark::take(cx));
        super::submit(offer, window.window_handle(), cx);
    });
    settle(cx);
    one_command(&mut helm, Method::Post, "/api/hosts/provision");
    assert_eq!(label(cx, "hosts-setup-not-started"), None, "the line went");
}

// ---- The window notices --------------------------------------------------------------------------------------------

/// The notice's Open Hosts, and its Dismiss.
const OPEN_HOSTS: &str = "notice-open-hosts-HostSetupNotStarted";
const DISMISS: &str = "notice-dismiss-HostSetupNotStarted";

/// What the line at the top of Hosts says for a refused setup ([`USED`]) under its element id.
fn refused_line() -> Option<String> {
    Some(format!("Add host: {USED}"))
}

/// From the main view: open Add host from the rail, probe `dev@newbox`, and return with the helm's plan answered: the
/// setup question is open, or, with "Set up new hosts without asking" on, the setup was submitted.
fn probe_from_the_rail(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    click(cx, "host-rail-add");
    type_text(cx, "dev@newbox");
    click(cx, "add-host-submit");
    answer(helm, "/api/hosts/probe", 200, Some(plan_reply()));
    settle(cx);
}

/// A new host's setup refused by the helm after the user moved on, over the main view as it stands: Set up is pressed, a
/// key press goes elsewhere, and the helm refuses.
fn refuse_a_setup_after_moving_on(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    probe_from_the_rail(helm, cx);
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Set up host · dev@newbox"),
        "premise: the setup question is open"
    );
    click(cx, "prompt-confirm");
    assert!(!any_open(cx), "premise: the question closed");
    keys(cx, "tab");
    answer(helm, "/api/hosts/provision", 409, Some(json!(USED)));
    settle(cx);
    assert!(!any_open(cx), "premise: nothing opened");
}

/// R-1AZV3, R-V4P1S: a new host has no row and no avatar, so with Hosts closed a refusal of its setup showed nowhere the
/// user was looking, and they went on believing the machine was being set up.
///
/// Specified, with Sessions showing: a setup refused after the user moved on posts one notice, whose words a screen
/// reader gets, and opens nothing. Its Open Hosts, pressed by a click and by Enter, shows Hosts with the refusal at the
/// top, sends nothing and takes the notice away. Dismiss takes it away and leaves Sessions showing.
#[gpui::test]
fn a_refused_setup_of_a_new_host_posts_a_notice_that_opens_hosts(cx: &mut TestAppContext) {
    let (mut helm, cx) = main_view(cx, Default::default(), Vec::new());
    for way in ["click", "enter", "dismiss"] {
        refuse_a_setup_after_moving_on(&mut helm, cx);
        assert_eq!(posted(cx), [Notice::HostSetupNotStarted], "{way}");
        assert_eq!(
            notice_words(cx).as_deref(),
            Some("Host setup didn't start. Open Hosts to see why."),
            "{way}"
        );
        assert!(!hosts_panel_shown(cx), "{way}: Hosts opened by itself");
        let _ = helm.commands();
        match way {
            "click" => click(cx, OPEN_HOSTS),
            "enter" => {
                walk_back_to(cx, OPEN_HOSTS);
                keys(cx, "enter");
            }
            _ => click(cx, DISMISS),
        }
        assert_eq!(posted(cx), [], "{way}");
        assert_eq!(hosts_panel_shown(cx), way != "dismiss", "{way}");
        if way != "dismiss" {
            assert_eq!(label(cx, "hosts-add-error"), refused_line(), "{way}");
            click(cx, "hosts-panel-toggle");
            assert!(!hosts_panel_shown(cx), "premise: Sessions show again");
        }
        assert_eq!(posted(cx), [], "{way}: leaving Hosts posts nothing");
        assert!(
            !helm
                .commands()
                .iter()
                .any(|command| command.path.starts_with("/api/hosts")),
            "{way}: the press changed a host"
        );
    }
}

/// R-1AZV3: a notice about a message the user is looking at would only repeat it. Specified: the same refusal with Hosts
/// showing puts the line there and posts nothing.
#[gpui::test]
fn a_refused_setup_posts_no_notice_while_hosts_shows(cx: &mut TestAppContext) {
    let (mut helm, cx) = main_view(cx, Default::default(), Vec::new());
    click(cx, "hosts-panel-toggle");
    assert!(hosts_panel_shown(cx), "premise: Hosts shows");
    refuse_a_setup_after_moving_on(&mut helm, cx);
    assert_eq!(label(cx, "hosts-add-error"), refused_line());
    assert_eq!(posted(cx), []);
}

/// R-1AZV3: the app's own refusal during a launch ends at the same line, so it needs the notice as much as the helm's.
///
/// Specified, with "Set up new hosts without asking" on: the user moves on while the probe is out and a launch starts, so
/// the plan is not submitted; the notice shows, and Open Hosts leads to the line that names the launch. An Update of a
/// listed host refused by the same launch replaces that line, and the notice about the new host goes with it.
#[gpui::test]
fn a_setup_held_back_by_a_launch_posts_the_notice(cx: &mut TestAppContext) {
    let without_asking = farhelm_proto::ui_channel::Preferences {
        skip_host_setup_confirmation: Some(true),
        ..Default::default()
    };
    let (mut helm, cx) = main_view(cx, without_asking, Vec::new());
    let mut launch = None;
    for replaced in [true, false] {
        click(cx, "host-rail-add");
        type_text(cx, "dev@newbox");
        // The launch of the first round is still out, and Add itself waits for it, so it ends before the next Add.
        if let Some(launch) = launch.take() {
            helm.reply(launch, 200, None);
            settle(cx);
        }
        click(cx, "add-host-submit");
        let (probe, _) = one_command(&mut helm, Method::Post, "/api/hosts/probe");
        keys(cx, "tab");
        launch = Some(start_work(&mut helm, cx, Work::Launch, OpKey::new_launch()));
        helm.reply(probe, 200, Some(plan_reply()));
        settle(cx);
        assert!(helm.commands().is_empty(), "premise: no setup was sent");
        assert!(!any_open(cx), "premise: Add host closed");
        assert_eq!(posted(cx), [Notice::HostSetupNotStarted]);
        if replaced {
            cx.update(|window, cx| {
                crate::hosts::update::start_all(&[2], focus::Mark::take(cx), window, cx);
            });
            settle(cx);
            assert_eq!(
                posted(cx),
                [Notice::UpdateAllNotStarted],
                "its line was replaced, and the new one has a notice of its own"
            );
        }
    }
    click(cx, OPEN_HOSTS);
    assert_eq!(
        label(cx, "hosts-setup-not-started"),
        Some(during_launch("Add host"))
    );
}

/// R-1AZV3: a notice whose line has gone would send the user to a page that says nothing about it. Specified: opening Add
/// host again, a later setup that goes out, and a reset of the connection to the helm each take the notice away.
#[gpui::test]
fn the_setup_notice_goes_with_its_line(cx: &mut TestAppContext) {
    let (mut helm, cx) = main_view(cx, Default::default(), Vec::new());
    for way in ["add host", "a later setup", "a reset"] {
        refuse_a_setup_after_moving_on(&mut helm, cx);
        assert_eq!(posted(cx), [Notice::HostSetupNotStarted], "premise: {way}");
        match way {
            "add host" => {
                click(cx, "host-rail-add");
                assert!(any_open(cx), "premise: Add host opened");
                assert_eq!(posted(cx), [], "{way}");
                keys(cx, "escape");
            }
            "a later setup" => {
                cx.update(|window, cx| {
                    let offer = reference_offer(cx.focus_handle(), focus::Mark::take(cx));
                    super::submit(offer, window.window_handle(), cx);
                });
                settle(cx);
                assert_eq!(posted(cx), [], "{way}");
                answer(&mut helm, "/api/hosts/provision", 200, None);
                settle(cx);
            }
            _ => {
                helm.break_channel();
                settle(cx);
                assert!(!posted(cx).contains(&Notice::HostSetupNotStarted), "{way}");
            }
        }
    }
}

/// R-GP73S, R-9BKQW: "don't ask again" closes the question that offered it, so with Hosts closed its failed save showed
/// nowhere, and the next setup asked again without a word why.
///
/// Specified, with Sessions showing: a save the helm refuses, and one not sent because another preference save is out,
/// each post the notice, whose words and button name the setting, while the setup itself goes out. Opening Hosts leaves
/// the notice. Its button, pressed by a click and by Enter, opens Settings at "Set up new hosts without asking", changes
/// no setting and takes the notice away.
#[gpui::test]
fn an_unsaved_dont_ask_again_posts_a_notice_that_opens_its_setting(cx: &mut TestAppContext) {
    const OPEN_SETTINGS: &str = "notice-open-settings-HostQuestionStays(Setup)";
    let (mut helm, cx) = main_view(cx, Default::default(), Vec::new());
    let notice = Notice::HostQuestionStays(HostQuestion::Setup);
    for refused in [true, false] {
        probe_from_the_rail(&mut helm, cx);
        let other = (!refused).then(|| start_work(&mut helm, cx, Work::Save, OpKey::preferences()));
        click(cx, "prompt-alternative-0");
        let sent = helm.commands();
        assert!(
            sent.iter().any(|sent| sent.path == "/api/hosts/provision"),
            "the setup went out"
        );
        assert_eq!(
            sent.iter().any(|sent| sent.path == "/api/preferences"),
            refused,
            "the helm refuses the first save, and the store the second"
        );
        // The fake helm answers in the order it was asked, and the other save went out first.
        if let Some(other) = other {
            helm.reply(other, 200, None);
        }
        for command in sent {
            let save = command.path == "/api/preferences";
            let words = json!("the helm's database refused");
            helm.reply(
                command.id,
                if save { 500 } else { 200 },
                save.then_some(words),
            );
        }
        settle(cx);
        assert_eq!(
            posted(cx),
            std::slice::from_ref(&notice),
            "refused={refused}"
        );
        assert_eq!(
            notice_words(cx).as_deref(),
            Some(
                "Couldn't turn on \"Set up new hosts without asking\". Try again under Settings → Hosts."
            )
        );
        assert_eq!(
            label(cx, OPEN_SETTINGS).as_deref(),
            Some("Open Settings → Hosts")
        );

        click(cx, "hosts-panel-toggle");
        assert!(hosts_panel_shown(cx), "premise: Hosts shows");
        assert_eq!(posted(cx), std::slice::from_ref(&notice), "Hosts leaves it");
        click(cx, "hosts-panel-toggle");

        if refused {
            click(cx, OPEN_SETTINGS);
        } else {
            walk_back_to(cx, OPEN_SETTINGS);
            keys(cx, "enter");
        }
        assert_eq!(
            focused_id(cx).as_deref(),
            Some("settings-skip-host-setup"),
            "refused={refused}"
        );
        assert_eq!(posted(cx), [], "refused={refused}");
        assert!(
            !helm
                .commands()
                .iter()
                .any(|command| command.path == "/api/preferences" && command.method == Method::Put),
            "opening the setting changed it"
        );
        keys(cx, "escape");
        assert!(!any_open(cx), "premise: Settings closed");
    }
}

/// R-GP73S: with the choice on, however it got there, the notice would contradict the switch. Specified: the helm pushing
/// "Set up new hosts without asking" as on takes the notice away; and with Hosts showing, where the line says it, the
/// refusal posts no notice.
#[gpui::test]
fn the_unsaved_dont_ask_again_notice_goes_once_the_choice_is_on(cx: &mut TestAppContext) {
    let (mut helm, cx) = main_view(cx, Default::default(), Vec::new());
    let refuse = |helm: &mut FakeHelm, cx: &mut VisualTestContext| {
        probe_from_the_rail(helm, cx);
        click(cx, "prompt-alternative-0");
        for command in helm.commands() {
            let status = if command.path == "/api/preferences" {
                500
            } else {
                200
            };
            helm.reply(
                command.id,
                status,
                (status == 500).then(|| json!("refused")),
            );
        }
        settle(cx);
    };
    click(cx, "hosts-panel-toggle");
    refuse(&mut helm, cx);
    assert!(
        label(cx, "hosts-stop-asking-error").is_some(),
        "premise: the line says it"
    );
    assert_eq!(posted(cx), [], "with Hosts showing");
    click(cx, "hosts-panel-toggle");

    refuse(&mut helm, cx);
    assert_eq!(
        posted(cx),
        [Notice::HostQuestionStays(HostQuestion::Setup)],
        "premise: the notice shows"
    );
    let on = preferences(true);
    helm.push(CollectionChanges {
        collection: on.collection,
        meta: on.meta,
        upsert: on.entries,
        remove: Vec::new(),
    });
    settle(cx);
    assert_eq!(posted(cx), []);
}

/// A skipped Restart can release the last reservation in the same turn as
/// Set up. The deferred fallback must explain the missed press even though
/// there won't be another launch reply to retire the active wording.
#[gpui::test]
fn a_deferred_add_refusal_can_outlive_its_launch(cx: &mut TestAppContext) {
    let (mut helm, cx) = main_view(cx, Default::default(), Vec::new());
    let offer = cx.update(|_, cx| reference_offer(cx.focus_handle(), focus::Mark::take(cx)));
    keys(cx, "tab");
    cx.update(|window, cx| {
        assert!(focus::has_moved_on(&offer.mark, cx));
        let operations = session::current_operations(cx).unwrap();
        let key = OpKey::session("a");
        operations.update(cx, |ops, cx| ops.hold(&key, Work::Restart, cx).unwrap());
        assert!(crate::hosts::launch_in_flight(cx));
        super::submit(offer, window.window_handle(), cx);
        assert!(
            super::panel_lines(cx).is_empty(),
            "the fallback is deferred"
        );
        operations.update(cx, |ops, cx| ops.release(&key, cx));
        assert!(!crate::hosts::launch_in_flight(cx));
    });
    settle(cx);
    assert!(!any_open(cx));
    assert_eq!(posted(cx), [Notice::HostSetupNotStarted]);
    assert_eq!(helm.commands(), [], "no provisioning after the hold ended");
    click(cx, OPEN_HOSTS);
    assert_eq!(posted(cx), []);
    assert_eq!(
        label(cx, "hosts-setup-not-started").as_deref(),
        Some("Add host: didn't start because a session was launching. Try again.")
    );
    click(cx, "hosts-panel-toggle");
    assert!(!hosts_panel_shown(cx));
    click(cx, "hosts-panel-toggle");
    assert!(hosts_panel_shown(cx));
    assert_eq!(label(cx, "hosts-setup-not-started"), None);
}
