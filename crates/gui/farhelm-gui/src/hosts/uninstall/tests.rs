//! Tests of uninstalling a host over the helm client's fake: the menu's Uninstall and what it sends under which key,
//! the confirmation and its plan, the run in the row, where each refusal shows (the refusal dialog, under the row), the
//! removal notice and what withdraws it, and what a session launch holds back before and after the question opens.
//!
//! Every test starts from the Hosts panel's harness (`hosts/tests.rs`) in a column of the sidebar's width and a window as
//! large as the reference screens', and every step ends in one of the shared harness's step helpers, so the focus and
//! layer invariants are checked after each.

use farhelm_helm_client::Method;
use farhelm_helm_client::fake::FakeHelm;
use farhelm_proto::provisioning::{
    PlanStep, PlanStepPath, PlanSteps, ProvisioningOperation, ProvisioningView, RunStatus,
    StepStatus,
};
use farhelm_proto::ui_channel::{
    Collection, CollectionChanges, CollectionState, DuplicateIdentityRefusal,
    DuplicateIdentitySurface, HelmMarker, HostStateView, HostView, KeyedEntry,
};
use gpui::{TestAppContext, VisualTestContext, px, size};
use serde_json::{Value, json};

use super::{MOVED_ON, Plan};
use crate::focus::Mark;
use crate::host_text::tests::painted_words;
use crate::hosts::LAUNCH_IN_FLIGHT;
use crate::hosts::progress::tests::step;
use crate::hosts::tests::{
    hosts, open_panel_in_column, progress, reference_hosts, run, start_work,
};
use crate::operations::{OpKey, Work};
use crate::session;
use crate::session_list::host_rail::tests::hover_help;
use crate::session_list::menu::LAUNCH_PENDING;
use crate::test_support::{
    any_open, click, focused_id, frame, keys, label, meta, one_command, settle, show_next_frame,
};

// ---- Fixtures and steps ----------------------------------------------------------------------------------------------

/// The data directory the reference plan keeps.
const KEPT: &str = "/home/dev/.local/state/farhelm";

/// The helm's refusal of an uninstall while a session still runs on the host, in its own words (the reference screen's).
const SESSIONS: &str = "uninstall is refused while sessions on this host have not ended or still have terminal tabs \
                        open: \"migrate auth tokens\". Stop those sessions and close their tabs, then choose \
                        uninstall again";

/// The helm's refusal of a plan it no longer holds.
const USED: &str = "This request expired or was already used. Start the action again.";

/// The reference screens' `build-box` uninstall plan, as the helm words one for a connected Linux host: its lead, the
/// six steps a full uninstall plans, and what it keeps.
pub(crate) fn reference_steps() -> PlanSteps {
    let step = |id: &str, name: &str, paths: &[&str]| PlanStep {
        id: id.into(),
        name: name.into(),
        paths: paths
            .iter()
            .map(|short| PlanStepPath {
                full: short.replacen('~', "/home/dev", 1),
                short: (*short).into(),
            })
            .collect(),
        explanation: None,
    };
    PlanSteps {
        lead: "Farhelm will uninstall from dev@build-box (ubuntu, x86_64):".into(),
        warning: None,
        steps: vec![
            step("disable-supervisor", "Disable the supervisor", &[]),
            step(
                "remove-unit",
                "Remove the systemd user unit",
                &["~/.config/systemd/user/farhelm-supervisor.service"],
            ),
            step("reload-units", "Reload systemd user units", &[]),
            step(
                "stop-supervisor",
                "Stop Farhelm’s background service and end any remaining terminals and agents on this host",
                &[],
            ),
            step(
                "remove-directory",
                "Remove the install directory",
                &["~/.local/lib/farhelm"],
            ),
            PlanStep {
                explanation: Some(
                    "Farhelm forgets the host's name, icon, color, permissions, checkout settings, \
                     credential choices, tunnels, recent folders and recent setups. Its sessions (including \
                     ended ones) leave the session list and lose their groups, pins, mutes and read marks. \
                     For container templates that use this host, pick a host again."
                        .into(),
                ),
                ..step("forget-host", "Remove the host from the list", &[])
            },
        ],
        kept: Some(format!(
            "Farhelm data, including session data, stays on the host in {KEPT}. Deleting that folder by hand \
             removes the data too. That folder may still contain your GitHub token (github-token) and \
             Claude Code or Codex API tokens (agent-credentials). To clear them first, cancel. While \
             connected, set GitHub token, Claude Code and Codex to None in Host settings → \
             Credentials. Save and look for “Credentials saved and sent to this host”. If you can’t \
             save or confirm delivery, check the folder on the host and remove any remaining copies by \
             hand. If you used managed checkouts, any hidden .farhelm-spares folders stay inside your \
             checkout folders and you can delete them by hand after uninstalling."
        )),
    }
}

/// The reference plan for `view`, frozen as the confirmation holds it: the screenshot golden's.
pub(super) fn reference_plan(view: HostView) -> Plan {
    Plan {
        view,
        probe_id: "un-1".into(),
        confirmation: "Farhelm will uninstall from dev@build-box (ubuntu, x86_64):\n".into(),
        steps: reference_steps(),
        kept: KEPT.into(),
    }
}

/// The helm's plan reply, offering the one-use plan `un-1`.
fn plan_reply() -> Value {
    json!({
        "probe_id": "un-1",
        "plan": { "operation": "uninstall", "state_dir": KEPT },
        "confirmation": "Farhelm will uninstall from dev@build-box (ubuntu, x86_64):\n",
        "steps": reference_steps(),
    })
}

/// The panel over the reference hosts and an empty host progress collection (a change to a collection the snapshot did
/// not hold is not applied), in a column and a window as large as the reference screens'.
fn panel(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    panel_over(cx, vec![hosts(&reference_hosts()), progress(&[])])
}

/// [`panel`] over `snapshot`.
fn panel_over(
    cx: &mut TestAppContext,
    snapshot: Vec<CollectionState>,
) -> (FakeHelm, &mut VisualTestContext) {
    let (helm, _, cx) = open_panel_in_column(cx, snapshot);
    cx.simulate_resize(size(px(1600.), px(1000.)));
    settle(cx);
    (helm, cx)
}

/// Choose Uninstall from `build-box`'s menu and check that it sent the plan request; that request's id.
fn choose_uninstall(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> u64 {
    click(cx, "host-menu-toggle-2");
    click(cx, "host-menu-uninstall");
    let (sent, body) = one_command(helm, Method::Post, "/api/hosts/2/uninstall");
    assert_eq!(body, Value::Null, "the plan request has no body");
    sent
}

/// Choose Uninstall, answer its plan and confirm it: the confirming request's id, with its body checked.
fn confirm_uninstall(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> u64 {
    let plan = choose_uninstall(helm, cx);
    helm.reply(plan, 200, Some(plan_reply()));
    settle(cx);
    click(cx, "prompt-confirm");
    let (confirm, body) = one_command(helm, Method::Post, "/api/hosts/2/uninstall");
    assert_eq!(body, json!({ "probe_id": "un-1" }));
    confirm
}

/// Push `run` as its host's retained run.
fn push_run(helm: &mut FakeHelm, run: &ProvisioningView) {
    let key = HostView::key(run.host_id);
    helm.push(CollectionChanges {
        collection: Collection::HostProgress,
        meta: meta(&[key.as_str()]),
        upsert: vec![KeyedEntry {
            key,
            value: serde_json::to_value(run).unwrap(),
        }],
        remove: Vec::new(),
    });
}

/// Push the registry without `build-box` and its retained run, as the run's last step leaves it.
fn push_forgotten(helm: &mut FakeHelm) {
    helm.push(CollectionChanges {
        collection: Collection::HostProgress,
        meta: meta(&[]),
        upsert: Vec::new(),
        remove: vec!["2".into()],
    });
    helm.push(CollectionChanges {
        collection: Collection::Hosts,
        meta: meta(&["1", "3"]),
        upsert: Vec::new(),
        remove: vec!["2".into()],
    });
}

/// `build-box`'s uninstall run `run_id` in `status`, its six steps the first done and the second running.
fn uninstall_run(run_id: &str, status: RunStatus) -> ProvisioningView {
    let mut uninstall = run(2, ProvisioningOperation::Uninstall, status);
    uninstall.run_id = Some(run_id.into());
    uninstall.steps = reference_steps()
        .steps
        .iter()
        .enumerate()
        .map(|(n, planned)| {
            let status = match n {
                0 => StepStatus::Completed,
                1 => StepStatus::Running,
                _ => StepStatus::Pending,
            };
            step(&planned.name, status)
        })
        .collect();
    uninstall
}

/// The work in flight on `build-box`'s key.
fn work(cx: &mut VisualTestContext) -> Option<Work> {
    cx.update(|_, cx| {
        session::current_operations(cx)?
            .read(cx)
            .in_flight(&OpKey::host("2"))
    })
}

/// The result must distinguish forgotten choices from credentials that may still be on the host.
const NOTICE: &str = "Farhelm was removed from build-box. Its data, including session data, is still in \
                      /home/dev/.local/state/farhelm on that host. That folder may still contain your \
                      GitHub token (github-token) and Claude Code or Codex API tokens (agent-credentials).\n\n\
                      Farhelm forgot the host's name, icon, color, permissions, checkout settings, \
                      credential choices, tunnels, recent folders and recent setups. Its sessions (including \
                      ended ones) left the session list and lost their groups, pins, mutes and read marks. \
                      For container templates that used this host, pick a host again.";

// ---- The whole path --------------------------------------------------------------------------------------------------

/// Why this matters: the question opens when the helm's plan arrives, seconds after the user chose Uninstall, so an
/// Enter meant for something else can land on it. That Enter must not remove Farhelm from the host (R-DJG9G, R-YNKQ8).
///
/// Specified: with the question on screen, one Enter closes it and sends nothing, and the host keeps its row.
#[gpui::test]
fn enter_on_a_late_host_question_changes_nothing(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx);
    let plan = choose_uninstall(&mut helm, cx);
    helm.reply(plan, 200, Some(plan_reply()));
    settle(cx);
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Uninstall Farhelm · build-box"),
        "the premise: the question opened"
    );
    keys(cx, "enter");
    assert!(!any_open(cx), "Enter closed the question");
    assert_eq!(helm.commands(), [], "and uninstalled nothing");
    assert!(label(cx, "host-row-2").is_some(), "the host is still there");
}

/// R-D9RM5, R-ZCG2R and R-8E8F5: the helm plans the removal over SSH and shows it before touching the host, changing
/// nothing until confirmed; planning shows in the folded row; "Confirming closes the dialog, and the running row
/// expands once to show the helm's steps"; success removes the host from the list, and "The window that confirmed shows
/// the notice; its hover text names the kept data directory, a copy control copies that path, and × dismisses it." This
/// is the whole path, the old "uninstall-remote-host" and "uninstall-progress-inline" cases. Specified: `build-box`'s
/// menu offers Uninstall ("Remove Farhelm but keep its data on the host"); choosing it sends the plan request
/// without a body under the host's key, the row reading "Uninstalling…" with no step list; the plan opens "Uninstall
/// Farhelm · build-box" with focus on Cancel. It must show the local losses alongside the folder that stays,
/// so users can decide before they lose their settings. Uninstall closes it and sends the plan's id. With
/// the run pushed the row reads "Uninstalling: 1 of 6 steps done, now Remove the systemd user unit" and opens on
/// "Uninstall provisioning Running"; once the registry drops the host the panel shows the notice, "Removed from
/// build-box · data kept" on screen. Its accessible name includes both parts of the result.
/// Copy puts the kept path on the clipboard and × hides the notice.
#[gpui::test]
fn the_menus_uninstall_plans_asks_runs_and_leaves_a_notice(cx: &mut TestAppContext) {
    // Even for a configured host, the notice can describe only possible copies.
    // The client knows the choices, not what the last delivery left on disk.
    let mut views = reference_hosts();
    let host = views.iter_mut().find(|host| host.id == 2).unwrap();
    host.credentials = Some(farhelm_proto::ui_channel::HostCredentialsView {
        github_token_credential: Some("ci-token".into()),
        claude: Some(farhelm_proto::recipes::EndpointView {
            base_url: "https://api.example".into(),
            token_credential: Some("work-endpoint".into()),
        }),
        codex: None,
    });
    let (mut helm, cx) = panel_over(cx, vec![hosts(&views), progress(&[])]);
    click(cx, "host-menu-toggle-2");
    assert_eq!(
        label(cx, "host-menu-uninstall").as_deref(),
        Some("Uninstall")
    );
    click(cx, "host-menu-uninstall");
    assert!(!any_open(cx), "the menu closed and nothing asks yet");
    let (plan, body) = one_command(&mut helm, Method::Post, "/api/hosts/2/uninstall");
    assert_eq!(body, Value::Null);
    assert_eq!(work(cx), Some(Work::UninstallHost));
    assert_eq!(label(cx, "host-status-2").as_deref(), Some("Uninstalling…"));
    assert_eq!(
        label(cx, "host-run-title-2"),
        None,
        "planning keeps the row folded"
    );

    helm.reply(plan, 200, Some(plan_reply()));
    settle(cx);
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Uninstall Farhelm · build-box")
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert_eq!(
        label(cx, "plan-kept").as_deref(),
        reference_steps().kept.as_deref()
    );
    assert_eq!(
        label(cx, "setup-plan-explanation-forget-host").as_deref(),
        reference_steps()
            .steps
            .last()
            .unwrap()
            .explanation
            .as_deref(),
        "the local losses must be visible before confirmation"
    );
    assert_eq!(
        label(cx, "plan-warning"),
        None,
        "the helm sent no warning, so none is drawn"
    );
    click(cx, "prompt-confirm");
    assert!(!any_open(cx), "confirming closed the question");
    let (confirm, body) = one_command(&mut helm, Method::Post, "/api/hosts/2/uninstall");
    assert_eq!(body, json!({ "probe_id": "un-1" }));

    push_run(&mut helm, &uninstall_run("run-u", RunStatus::Running));
    helm.reply(
        confirm,
        202,
        Some(json!({ "host_id": 2, "run_id": "run-u" })),
    );
    settle(cx);
    assert_eq!(work(cx), None);
    assert_eq!(
        label(cx, "host-status-2").as_deref(),
        Some("Uninstalling: 1 of 6 steps done, now Remove the systemd user unit")
    );
    assert_eq!(
        label(cx, "host-run-title-2").as_deref(),
        Some("Host uninstall Running"),
        "the running row opens once"
    );
    assert_eq!(
        label(cx, "uninstall-notice-summary"),
        None,
        "no notice while it runs"
    );

    push_forgotten(&mut helm);
    settle(cx);
    assert_eq!(label(cx, "host-row-2"), None, "the row went with the host");
    assert_eq!(
        label(cx, "uninstall-notice-summary").as_deref(),
        Some(NOTICE)
    );
    click(cx, "uninstall-notice-copy");
    assert_eq!(
        cx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some(KEPT)
    );
    click(cx, "uninstall-notice-dismiss");
    assert_eq!(
        label(cx, "uninstall-notice-summary"),
        None,
        "× dismissed it"
    );
}

/// R-D9RM5: uninstall "changes nothing until confirmed", and closing a question returns focus to where it was. The old
/// case dismissed the plan by Cancel and by the header's ×, sending nothing either way. Specified: Cancel closes the
/// confirmation, sends nothing, owes no notice, and returns focus to `build-box`'s menu toggle; the host is still
/// listed, and the registry dropping it later (a Remove from the command line, say) shows no notice.
#[gpui::test]
fn cancel_sends_nothing_and_owes_no_notice(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx);
    let plan = choose_uninstall(&mut helm, cx);
    helm.reply(plan, 200, Some(plan_reply()));
    settle(cx);
    click(cx, "prompt-cancel");
    assert!(!any_open(cx));
    assert_eq!(helm.commands(), []);
    assert_eq!(focused_id(cx).as_deref(), Some("host-menu-toggle-2"));
    push_forgotten(&mut helm);
    settle(cx);
    assert_eq!(label(cx, "uninstall-notice-summary"), None);
}

/// R-C8FF5: an uninstall retried without a connection ends any session still running on the host, and nobody could check
/// for one. Agreeing to the plan agrees to that, so the confirmation has to say it where it is read first and not after
/// six steps, and a screen reader has to get it too. Specified: a plan with a warning draws it once, as a note named by
/// the helm's words, between the lead and the first step, with the question still starting on Cancel.
#[gpui::test]
fn a_plan_with_unchecked_sessions_warns_above_its_steps(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx);
    let plan = choose_uninstall(&mut helm, cx);
    let warning =
        "Farhelm couldn't check this host for running sessions. Any still running there will end.";
    let mut reply = plan_reply();
    reply["steps"]["warning"] = json!(warning);
    helm.reply(plan, 200, Some(reply));
    settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));

    let nodes = frame(cx);
    let spoken: Vec<_> = nodes
        .iter()
        .filter(|node| crate::test_support::spoken(node) == Some(warning))
        .collect();
    assert_eq!(spoken.len(), 1, "read once");
    assert_eq!(spoken[0].element_id.as_deref(), Some("plan-warning"));
    let painted = |words: &str| {
        nodes
            .iter()
            .flat_map(|node| &node.texts)
            .find(|text| painted_words(&text.text) == words)
            .unwrap_or_else(|| panic!("{words:?} is painted"))
            .bounds
    };
    let steps = reference_steps();
    let shown = painted(warning);
    assert!(painted(&steps.lead).bottom() <= shown.top());
    assert!(shown.bottom() <= painted(&steps.steps[0].name).top());
}

// ---- Refusals --------------------------------------------------------------------------------------------------------

/// Sessions or tabs can prevent Uninstall (R-SJSYW) without making Remove the remedy.
/// For broken states, including entries reporting the same Farhelm ID, the helm marks
/// the refusal to offer Remove (R-RZVT2). A refused plan opens the dialog with Close
/// focused and leaves nothing under the row. Only a marked refusal offers Remove,
/// which opens Remove host's confirmation.
#[gpui::test]
fn a_refused_plan_opens_the_refusal_dialog_with_remove_only_when_marked(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx);
    let plan = choose_uninstall(&mut helm, cx);
    helm.reply(plan, 409, Some(json!(SESSIONS)));
    settle(cx);
    assert_eq!(
        label(cx, "host-refusal-title").as_deref(),
        Some("Uninstall Farhelm · build-box")
    );
    assert_eq!(label(cx, "host-refusal-reason").as_deref(), Some(SESSIONS));
    assert_eq!(focused_id(cx).as_deref(), Some("host-refusal-done"));
    assert_eq!(
        label(cx, "host-refusal-remove"),
        None,
        "no Remove without the marker"
    );
    assert_eq!(
        label(cx, "host-error-2"),
        None,
        "the dialog showed it, so the row does not"
    );
    keys(cx, "escape");

    let plan = choose_uninstall(&mut helm, cx);
    helm.reply_marked(
        plan,
        409,
        vec![HelmMarker::RemoveHostInstead],
        Some(json!(
            "the host's identity changed; remove it from the list instead"
        )),
    );
    settle(cx);
    assert_eq!(label(cx, "host-refusal-remove").as_deref(), Some("Remove"));
    click(cx, "host-refusal-remove");
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Remove host · build-box")
    );
}

/// An escaped space in a plain reply looks like literal host text to the GUI. The dialog,
/// Copy and the row shown after moving on must all agree with Hosts about which ID collided.
/// The holder's name can't start a new line or reorder the advice around it.
#[gpui::test]
fn a_duplicate_id_matches_hosts_in_the_dialog_copy_and_row(cx: &mut TestAppContext) {
    for (raw, shown) in [
        ("prod 1", "prod<U+0020>1"),
        ("prod<U+0020>1", "prod<U+003C>U+0020>1"),
    ] {
        let [mut refused, mut holder] = crate::hosts::tests::duplicate_hosts();
        refused.state = HostStateView::Duplicate {
            twin: holder.id,
            identity: raw.into(),
        };
        holder.identity = Some(raw.into());
        let mut app = cx.new_app();
        let (mut helm, cx) = panel_over(&mut app, vec![hosts(&[refused, holder]), progress(&[])]);
        click(cx, "host-details-toggle");
        assert!(
            crate::hosts::tests::details(&frame(cx), 2)
                .join(" ")
                .contains(shown)
        );

        // Use a different name so a lookup in the GUI's own host list would fail this check.
        let duplicate = DuplicateIdentityRefusal {
            identity: raw.into(),
            holder_name: Some("אבג\nbox".into()),
            surface: DuplicateIdentitySurface::Uninstall,
        };
        let expected = format!(
            "This host reported Farhelm ID \"{shown}\", which matches the ID of \"אבג<U+000A>box\". \
             Resolve the conflict in the Hosts panel in the main window before choosing Uninstall again. {}",
            super::REMOVE_INSTEAD
        );
        for (moved_on, id) in [(false, "host-refusal-reason"), (true, "host-error-2")] {
            let plan = choose_uninstall(&mut helm, cx);
            if moved_on {
                keys(cx, "shift-tab");
            }
            helm.reply_duplicate(
                plan,
                409,
                vec![HelmMarker::RemoveHostInstead],
                Some(json!("plain reply")),
                duplicate.clone(),
            );
            settle(cx);
            assert_eq!(label(cx, id).as_deref(), Some(expected.as_str()));
            let painted = crate::session_list::tests::texts_within(&frame(cx), id);
            for part in [shown, "אבג<U+000A>box"] {
                assert!(
                    painted
                        .iter()
                        .any(|text| crate::host_text::tests::paints_isolated(&text.text, part)),
                    "{id}: {painted:?}"
                );
            }
            if moved_on {
                assert!(!any_open(cx));
            } else {
                assert_eq!(label(cx, "host-refusal-remove").as_deref(), Some("Remove"));
                click(cx, "host-refusal-copy");
                assert_eq!(
                    cx.read_from_clipboard()
                        .and_then(|item| item.text())
                        .as_deref(),
                    Some(expected.as_str())
                );
                keys(cx, "escape");
            }
        }
    }
}

/// R-V4P1S: a result that arrives after the user moved on opens no dialog and shows where it belongs
/// (the goal's "No queue for results that arrive later"). Specified: after Uninstall and a key press, a refused plan
/// opens nothing and stays under `build-box`'s row; a plan that arrives after the next press opens no confirmation
/// either, and the row says to choose Uninstall again ([`MOVED_ON`]).
#[gpui::test]
fn results_after_the_user_moved_on_open_nothing_and_show_under_the_row(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx);
    let plan = choose_uninstall(&mut helm, cx);
    keys(cx, "shift-tab");
    helm.reply(plan, 409, Some(json!(SESSIONS)));
    settle(cx);
    assert!(!any_open(cx), "no refusal dialog");
    assert_eq!(label(cx, "host-error-2").as_deref(), Some(SESSIONS));

    let plan = choose_uninstall(&mut helm, cx);
    keys(cx, "shift-tab");
    helm.reply(plan, 200, Some(plan_reply()));
    settle(cx);
    assert!(!any_open(cx), "no confirmation");
    assert_eq!(label(cx, "host-error-2").as_deref(), Some(MOVED_ON));
}

/// Why this matters: the old page kept a plain-text renderer for planning replies from older helms that sent the plan's
/// text without its steps (`provisioning.spec.ts`, "unstructured ${operation} plan keeps a named keyboard entry"), and
/// gave that body its own named keyboard stop. This app's helm is the one built with it and always sends the steps, so
/// the confirmation never shows a plan without them; such a reply must open no confirmation built from nothing, and
/// must still say what went wrong where the host's refusals show. Specified: a 200 plan reply with its probe id, plan
/// and text but no steps opens nothing, and `build-box`'s row says the helm's answer to the uninstall request could not
/// be read.
#[gpui::test]
fn a_plan_without_its_steps_opens_nothing_and_says_it_could_not_be_read(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx);
    let plan = choose_uninstall(&mut helm, cx);
    helm.reply(
        plan,
        200,
        Some(json!({
            "probe_id": "un-1",
            "plan": { "operation": "uninstall", "state_dir": KEPT },
            "confirmation": "Farhelm will uninstall from dev@build-box (ubuntu, x86_64):\n",
        })),
    );
    settle(cx);
    assert!(!any_open(cx), "no confirmation");
    let line = label(cx, "host-error-2").unwrap_or_default();
    assert!(
        line.starts_with("Couldn't read the helm's response to POST /api/hosts/[host]/uninstall: "),
        "{line}"
    );
}

/// The confirmation freezes the host as the registry lists it when the plan arrives, not as it was at the press, since
/// up to the helm's host-wait bound can pass between them; and a plan for a host that left the list meanwhile has
/// nowhere to show. Specified: with `build-box` renamed `builder` while its plan request is out, the confirmation is
/// titled "Uninstall Farhelm · builder"; and when the registry drops the host before the plan arrives, nothing opens
/// and nothing is recorded under its key.
#[gpui::test]
fn the_plan_shows_the_host_as_listed_when_it_arrives(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx);
    let plan = choose_uninstall(&mut helm, cx);
    let renamed =
        crate::hosts::tests::aliased(reference_hosts().remove(1), "builder", "dev@build-box");
    helm.push(CollectionChanges {
        collection: Collection::Hosts,
        meta: meta(&["1", "2", "3"]),
        upsert: vec![KeyedEntry {
            key: "2".into(),
            value: serde_json::to_value(&renamed).unwrap(),
        }],
        remove: Vec::new(),
    });
    helm.reply(plan, 200, Some(plan_reply()));
    settle(cx);
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Uninstall Farhelm · builder")
    );
    keys(cx, "escape");

    let plan = choose_uninstall(&mut helm, cx);
    push_forgotten(&mut helm);
    helm.reply(plan, 200, Some(plan_reply()));
    settle(cx);
    assert!(!any_open(cx), "no confirmation for a host that is gone");
    let recorded = cx.update(|_, cx| {
        session::current_operations(cx)
            .and_then(|operations| operations.read(cx).failure(&OpKey::host("2")).cloned())
    });
    assert!(
        recorded.is_none(),
        "no moved-on note under a row that no longer exists"
    );
}

/// The old "confirmed uninstall refusal reopens its dialog": a one-use plan can be spent or expire after the user read
/// it, and its definite refusal must be seen, while the notice that confirming owed is withdrawn because no run was
/// accepted. Specified: a refused confirmation opens "Uninstall Farhelm · build-box" with the helm's words through the
/// Uninstall answer's mark and shows nothing under the row; the registry dropping the host afterwards shows no notice.
#[gpui::test]
fn a_refused_confirmation_opens_the_refusal_and_withdraws_the_notice(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx);
    let confirm = confirm_uninstall(&mut helm, cx);
    helm.reply(confirm, 409, Some(json!(USED)));
    settle(cx);
    assert_eq!(label(cx, "host-refusal-reason").as_deref(), Some(USED));
    assert_eq!(label(cx, "host-error-2"), None);
    keys(cx, "escape");
    push_forgotten(&mut helm);
    settle(cx);
    assert_eq!(
        label(cx, "uninstall-notice-summary"),
        None,
        "nothing was owed any more"
    );
}

/// The old "confirmed uninstall refusal survives a vanished host row": an agent or the command line can remove the
/// host while the confirmation is out, and the helm then refuses it. The refusal still belongs to the host the user
/// confirmed, and since Farhelm was not removed from it, no notice may say it was, although the host did leave the
/// list. Specified: with the confirmation out, the registry drops `build-box` (the notice it owed shows for now); the
/// helm's refusal then opens the refusal dialog naming `build-box` and its destination from the frozen plan, and the
/// notice goes.
#[gpui::test]
fn a_refusal_after_the_host_vanished_still_opens_and_takes_the_notice_back(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx) = panel(cx);
    let confirm = confirm_uninstall(&mut helm, cx);
    push_forgotten(&mut helm);
    settle(cx);
    assert_eq!(
        label(cx, "host-row-2"),
        None,
        "the premise: the row is gone"
    );
    helm.reply(
        confirm,
        409,
        Some(json!("This host is no longer in your list.")),
    );
    settle(cx);
    assert_eq!(
        label(cx, "host-refusal-title").as_deref(),
        Some("Uninstall Farhelm · build-box")
    );
    assert_eq!(
        label(cx, "host-refusal-reason").as_deref(),
        Some("This host is no longer in your list.")
    );
    keys(cx, "escape");
    assert_eq!(
        label(cx, "uninstall-notice-summary"),
        None,
        "the refused uninstall removed nothing"
    );
}

// ---- A failed run ----------------------------------------------------------------------------------------------------

/// R-C8FF5: "A partly failed uninstall keeps the host listed", and "The host's steps show what is left, and choosing
/// uninstall again continues from there." The notice belongs to a run that removed the host, so a failed run withdraws
/// it, and a continuation, confirmed while the row still shows the failed run, owes a new one that the old failure must
/// not withdraw (the old app's `superseded_run`). Specified: a failed run opens the row on "Uninstall provisioning
/// Failed" and keeps Uninstall available in the menu; a continuation confirmed over the failed run, with another change
/// pushed while the store still shows that failure, then its run pushed and accepted, shows the notice once the host is
/// gone.
#[gpui::test]
fn a_failed_run_withdraws_the_notice_and_uninstall_continues_it(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx);
    let confirm = confirm_uninstall(&mut helm, cx);
    push_run(&mut helm, &uninstall_run("run-1", RunStatus::Running));
    helm.reply(
        confirm,
        202,
        Some(json!({ "host_id": 2, "run_id": "run-1" })),
    );
    settle(cx);
    push_run(&mut helm, &uninstall_run("run-1", RunStatus::Failed));
    settle(cx);
    assert_eq!(
        label(cx, "host-run-title-2").as_deref(),
        Some("Host uninstall Failed")
    );

    let confirm = confirm_uninstall(&mut helm, cx);
    // A change the store takes while the continuation is out and `build-box` still retains the failed run-1: the
    // notice must survive the failure it was owed over. Another host's run is such a change, as any push would be.
    let mut other = run(3, ProvisioningOperation::Add, RunStatus::Completed);
    other.run_id = Some("run-3".into());
    helm.push(CollectionChanges {
        collection: Collection::HostProgress,
        meta: meta(&["2", "3"]),
        upsert: vec![KeyedEntry {
            key: "3".into(),
            value: serde_json::to_value(&other).unwrap(),
        }],
        remove: Vec::new(),
    });
    settle(cx);
    assert_eq!(
        label(cx, "host-run-title-2").as_deref(),
        Some("Host uninstall Failed"),
        "the premise: the store still shows the failed run while the continuation is owed its notice"
    );
    // The helm's order: the run is pushed before the reply that accepts it.
    push_run(&mut helm, &uninstall_run("run-2", RunStatus::Running));
    helm.reply(
        confirm,
        202,
        Some(json!({ "host_id": 2, "run_id": "run-2" })),
    );
    settle(cx);
    assert_eq!(label(cx, "uninstall-notice-summary"), None);
    push_forgotten(&mut helm);
    settle(cx);
    assert_eq!(
        label(cx, "uninstall-notice-summary").as_deref(),
        Some(NOTICE)
    );
}

/// The withdrawal half of the rule above on its own: a host whose uninstall failed and that then leaves the list some
/// other way (a Remove from the command line) did not have Farhelm removed, so no notice may claim it was. Specified:
/// after a failed run, the registry dropping the host shows no notice.
#[gpui::test]
fn a_host_gone_after_a_failed_run_shows_no_notice(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx);
    let confirm = confirm_uninstall(&mut helm, cx);
    push_run(&mut helm, &uninstall_run("run-1", RunStatus::Running));
    helm.reply(
        confirm,
        202,
        Some(json!({ "host_id": 2, "run_id": "run-1" })),
    );
    settle(cx);
    push_run(&mut helm, &uninstall_run("run-1", RunStatus::Failed));
    settle(cx);
    push_forgotten(&mut helm);
    settle(cx);
    assert_eq!(label(cx, "uninstall-notice-summary"), None);
}

// ---- A reset ---------------------------------------------------------------------------------------------------------

/// R-XC6EG: a reset drops everything that came from the helm, and the old app's reload forgot its notices too. The
/// notices live in an app global, which a reset does not clear by itself, so they are tagged with the UI session's
/// operation store; this pins that tag. Specified: a shown notice is gone once the channel breaks and the helm connects
/// again; and a notice owed over a confirmation accepted before a reset is not shown when the new UI session's registry
/// no longer lists the host.
#[gpui::test]
fn a_reset_forgets_a_shown_notice_and_an_owed_one(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx);
    let confirm = confirm_uninstall(&mut helm, cx);
    push_run(&mut helm, &uninstall_run("run-1", RunStatus::Running));
    helm.reply(
        confirm,
        202,
        Some(json!({ "host_id": 2, "run_id": "run-1" })),
    );
    settle(cx);
    push_forgotten(&mut helm);
    settle(cx);
    assert_eq!(
        label(cx, "uninstall-notice-summary").as_deref(),
        Some(NOTICE),
        "the premise: the notice shows"
    );
    helm.break_channel();
    settle(cx);
    helm.connect(vec![hosts(&reference_hosts()), progress(&[])]);
    settle(cx);
    assert_eq!(
        label(cx, "uninstall-notice-summary"),
        None,
        "the reset forgot the shown notice"
    );

    let confirm = confirm_uninstall(&mut helm, cx);
    push_run(&mut helm, &uninstall_run("run-2", RunStatus::Running));
    helm.reply(
        confirm,
        202,
        Some(json!({ "host_id": 2, "run_id": "run-2" })),
    );
    settle(cx);
    helm.break_channel();
    settle(cx);
    let mut listed = reference_hosts();
    listed.remove(1);
    helm.connect(vec![hosts(&listed), progress(&[])]);
    settle(cx);
    assert_eq!(
        label(cx, "host-row-2"),
        None,
        "the premise: the new session lists no build-box"
    );
    assert_eq!(
        label(cx, "uninstall-notice-summary"),
        None,
        "the reset forgot the owed notice"
    );
}

// ---- The kind of work ------------------------------------------------------------------------------------------------

/// The operation store's two cross-area sets decide what refuses what: a launch refuses while host registry work is in
/// flight, and host registry work refuses while a launch is. An uninstall forgets its host, so it is registry work, and
/// it starts no session (decided with the migration's rule of 2026-11-14). The rail's live work is a separate question:
/// an uninstall's requests are a plan the user may still cancel and a confirmation answered with the run already pushed,
/// so only its run shows as working (`hosts::status::live`). Specified: [`Work::UninstallHost`] changes the host
/// registry and creates no session, and with only its requests in flight a host shows no live work.
#[test]
fn an_uninstall_is_registry_work_and_only_its_run_is_live_work() {
    assert!(Work::UninstallHost.changes_host_registry());
    assert!(!Work::UninstallHost.creates_a_session());
    assert_eq!(
        crate::hosts::status::live(None, Some(Work::UninstallHost)),
        None
    );
}

// ---- During a launch -------------------------------------------------------------------------------------------------

/// The migration's rule (2026-11-14): a host registry change refuses to start while a session launch is in flight,
/// with a reason, and uninstall forgets the host it removes. The menu greys Uninstall meanwhile, so only a press on a
/// frame drawn before the launch gets this far, and the test calls the command itself. Specified: with a launcher New in
/// flight, Uninstall sends nothing, opens nothing and the Hosts panel's line says "Uninstall build-box: not started, …";
/// once the launch settles, the menu's Uninstall sends its plan request and the line goes.
#[gpui::test]
fn a_launch_in_flight_refuses_uninstall_before_sending(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx);
    let launch = start_work(&mut helm, cx, Work::Launch, OpKey::new_launch());
    cx.update(|window, cx| super::start(2, Mark::take(cx), window, cx));
    settle(cx);
    assert_eq!(helm.commands(), []);
    assert!(!any_open(cx));
    let line = format!("Uninstall build-box: {LAUNCH_IN_FLIGHT}");
    assert_eq!(
        label(cx, "hosts-uninstall-not-started").as_deref(),
        Some(line.as_str())
    );

    helm.reply(launch, 201, Some(json!({})));
    settle(cx);
    choose_uninstall(&mut helm, cx);
    assert_eq!(label(cx, "hosts-uninstall-not-started"), None);
}

/// R-X9EF2: a launch can start while one of uninstall's own dialogs is open, from another surface. An answer
/// that then closed the dialog and sent nothing would lose the user's decision, so the answer waits where the user can
/// see it wait (R-0762X, R-0GZCQ).
///
/// Specified: with the uninstall question open, a session's Restart starting greys its Uninstall, whose hover help is
/// "Wait for the pending launch to finish" and whose name says so too; a click on it sends nothing and leaves the
/// question open. With the refusal dialog that offers Remove open, the same greys Remove, which is also named with the
/// reason, while Close still closes. In both, the answer works again when the Restart ends.
#[gpui::test]
fn open_uninstall_dialogs_wait_for_a_launch_that_starts(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx);
    let plan = choose_uninstall(&mut helm, cx);
    helm.reply(plan, 200, Some(plan_reply()));
    settle(cx);
    assert_eq!(label(cx, "prompt-confirm").as_deref(), Some("Uninstall"));
    let restart = start_work(&mut helm, cx, Work::Restart, OpKey::session("s1"));
    assert_eq!(
        hover_help(cx, "prompt-confirm").as_deref(),
        Some(LAUNCH_PENDING)
    );
    assert_eq!(
        label(cx, "prompt-confirm").as_deref(),
        Some("Uninstall: wait for the pending launch to finish")
    );
    click(cx, "prompt-confirm");
    assert_eq!(helm.commands(), [], "the greyed answer sent nothing");
    assert!(any_open(cx), "the question stayed");
    helm.reply(restart, 200, None);
    settle(cx);
    click(cx, "prompt-confirm");
    let (confirm, _) = one_command(&mut helm, Method::Post, "/api/hosts/2/uninstall");

    helm.reply_marked(
        confirm,
        409,
        vec![HelmMarker::RemoveHostInstead],
        Some(json!(
            "the host's identity changed; remove it from the list instead"
        )),
    );
    settle(cx);
    assert_eq!(label(cx, "host-refusal-remove").as_deref(), Some("Remove"));
    let restart = start_work(&mut helm, cx, Work::Restart, OpKey::session("s1"));
    assert_eq!(
        label(cx, "host-refusal-remove").as_deref(),
        Some("Remove: wait for the pending launch to finish")
    );
    assert_eq!(
        hover_help(cx, "host-refusal-remove").as_deref(),
        Some(LAUNCH_PENDING)
    );
    click(cx, "host-refusal-remove");
    assert_eq!(
        label(cx, "host-refusal-title").as_deref(),
        Some("Uninstall Farhelm · build-box"),
        "the greyed Remove did nothing"
    );
    helm.reply(restart, 200, None);
    settle(cx);
    assert_eq!(label(cx, "host-refusal-remove").as_deref(), Some("Remove"));
    start_work(&mut helm, cx, Work::Restart, OpKey::session("s1"));
    click(cx, "host-refusal-done");
    assert!(!any_open(cx), "Close waits for nothing");
}

/// R-YT23K: with removals set not to ask, Remove in the refusal dialog forgets the host at once. The greyed Remove keeps
/// focus while it waits for a launch, so an Enter pressed on it can arrive just after the launch ends, before the user
/// has seen that Remove works again. That press was made on a control that couldn't act, and must not remove the host.
///
/// Specified: with focus on the greyed Remove, a Restart that ends and an Enter before the next frame shows send nothing
/// and leave the dialog open. Once a frame has shown Remove working, Enter sends the removal.
#[gpui::test]
fn an_enter_meant_for_the_greyed_remove_does_not_remove_the_host(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel_over(
        cx,
        vec![
            hosts(&reference_hosts()),
            progress(&[]),
            crate::hosts::remove::tests::preferences(true),
        ],
    );
    let confirm = confirm_uninstall(&mut helm, cx);
    helm.reply_marked(
        confirm,
        409,
        vec![HelmMarker::RemoveHostInstead],
        Some(json!(
            "the host's identity changed; remove it from the list instead"
        )),
    );
    settle(cx);
    let restart = start_work(&mut helm, cx, Work::Restart, OpKey::session("s1"));
    keys(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some("host-refusal-copy"));
    keys(cx, "tab");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("host-refusal-remove"),
        "the premise: the greyed Remove holds focus"
    );
    show_next_frame(cx);

    helm.reply(restart, 200, None);
    settle(cx);
    cx.simulate_keystrokes("enter");
    settle(cx);
    assert_eq!(helm.commands(), [], "the early Enter removed nothing");
    assert!(any_open(cx), "the dialog stayed");

    keys(cx, "enter");
    let _ = crate::hosts::remove::tests::one_removal(&mut helm, Method::Delete, "/api/hosts/2");
}

/// A sign-in failure belongs under the host. Host controls cannot
/// change the direction of the Remove advice or open a second dialog.
#[gpui::test]
fn an_uninstall_sign_in_failure_keeps_remove_advice_separate(cx: &mut TestAppContext) {
    let (_helm, cx) = panel(cx);
    cx.update(|_, cx| {
        super::note(
            2,
            crate::host_text::HostText::from_host("SSH failed\u{202e}"),
            Some(super::REMOVE_INSTEAD),
            cx,
        )
    });
    settle(cx);
    let line = label(cx, "host-error-2").unwrap();
    assert!(
        line.contains("SSH failed") && !line.contains('\u{202e}'),
        "{line}"
    );
    assert!(line.ends_with(super::REMOVE_INSTEAD), "{line}");
    assert!(!any_open(cx));
}
