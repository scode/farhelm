//! Tests of the host menu's Retry, Adopt and Take over over the helm client's fake: what each sends, which installation
//! or owner the menu can authorize, where a refusal shows, and fixing the destination through Settings.
//!
//! Every test starts from the Hosts panel's harness (`hosts/tests.rs`) in a column of the sidebar's width and a window
//! as large as the reference screens', and every step ends in one of the shared harness's step helpers, so the focus
//! and layer invariants are checked after each.

use farhelm_helm_client::Method;
use farhelm_helm_client::fake::FakeHelm;
use farhelm_proto::ui_channel::{
    Collection, CollectionChanges, HostStateView, HostView, KeyedEntry,
};
use gpui::{TestAppContext, VisualTestContext, px, size};
use serde_json::{Value, json};

use crate::focus;
use crate::hosts::LAUNCH_IN_FLIGHT;
use crate::hosts::identity::phase;
use crate::hosts::tests::{
    connected, details_switch, host, hosts, open_panel_in_column, reference_hosts, start_work,
};
use crate::layers;
use crate::operations::{OpKey, Work};
use crate::session;
use crate::session_list::host_rail::tests::hover_help;
use crate::test_support::{
    any_open, click, focused_id, frame, keys, label, meta, one_command, settle,
};

/// The identity a mismatched `build-box` reports, as the menu shows it.
const REPORTED: &str = "c0ffee00-0000-4000-8000-000000000002";

/// The reference hosts with `build-box` in `state`.
fn listed_with(state: HostStateView) -> Vec<HostView> {
    let mut listed = reference_hosts();
    listed[1].state = state;
    listed
}

/// `build-box` recorded as one install and reporting `reported`.
fn mismatch(reported: &str) -> HostStateView {
    HostStateView::IdentityMismatch {
        recorded: "c1182bd3-a604-4d1e-855d-ccbf6c992b0b".into(),
        reported: reported.into(),
    }
}

/// The panel over `listed`, in a column and a window as large as the reference screens'.
fn panel<'a>(
    cx: &'a mut TestAppContext,
    listed: &[HostView],
) -> (FakeHelm, &'a mut VisualTestContext) {
    let (helm, _, cx) = open_panel_in_column(cx, vec![hosts(listed)]);
    cx.simulate_resize(size(px(1600.), px(1000.)));
    settle(cx);
    (helm, cx)
}

/// The work in flight on `build-box`'s key.
fn work(cx: &mut VisualTestContext) -> Option<Work> {
    cx.update(|_, cx| {
        session::current_operations(cx)?
            .read(cx)
            .in_flight(&OpKey::host("2"))
    })
}

/// R-JWFRY: an entry that reaches a machine another entry holds asks the user to remove that entry or
/// change this one's destination "and then press Retry"; the old menu offered Retry in every phase, first, as the
/// button it replaced. Specified: a duplicate `build-box`'s menu starts on Retry ("Try the connection again"); choosing
/// it closes the menu and sends `POST /api/hosts/2/retry` without a body under the host's key; the helm's empty answer
/// opens nothing and leaves focus on the row's toggle. A refusal belongs in the host refusal dialog, focused, as
/// opposed to a row line the user may not see, and it leaves their Details choice alone (the old "a refused
/// Retry opens a host dialog"): a second Retry refused with a 409 opens "Retry host · build-box" with the helm's words
/// and Close focused, nothing under the row, and Details still off.
#[gpui::test]
fn retry_sends_one_attempt_under_the_hosts_key(cx: &mut TestAppContext) {
    let duplicate = HostStateView::Duplicate {
        twin: 3,
        identity: "df06c6e5-a058-4377-93bb-541c9e68e940".into(),
    };
    let (mut helm, cx) = panel(cx, &listed_with(duplicate));
    click(cx, "host-menu-toggle-2");
    assert_eq!(focused_id(cx).as_deref(), Some("host-menu-retry"));
    assert_eq!(label(cx, "host-menu-retry").as_deref(), Some("Retry"));
    click(cx, "host-menu-retry");
    assert!(!any_open(cx), "the menu closed");
    let (sent, body) = one_command(&mut helm, Method::Post, "/api/hosts/2/retry");
    assert_eq!(body, Value::Null);
    assert_eq!(work(cx), Some(Work::RetryHost));
    helm.reply(sent, 200, Some(json!({})));
    settle(cx);
    assert_eq!(work(cx), None);
    assert!(
        !any_open(cx),
        "nothing to show: the pushed host list carries the outcome"
    );
    assert_eq!(focused_id(cx).as_deref(), Some("host-menu-toggle-2"));

    assert!(!details_switch(&frame(cx)), "the premise: Details is off");
    click(cx, "host-menu-toggle-2");
    click(cx, "host-menu-retry");
    let (sent, _) = one_command(&mut helm, Method::Post, "/api/hosts/2/retry");
    let words = "This host is busy with another operation. Try again after it finishes.";
    helm.reply(sent, 409, Some(json!(words)));
    settle(cx);
    assert_eq!(
        label(cx, "host-refusal-title").as_deref(),
        Some("Retry host · build-box")
    );
    assert_eq!(label(cx, "host-refusal-reason").as_deref(), Some(words));
    assert_eq!(focused_id(cx).as_deref(), Some("host-refusal-done"));
    assert_eq!(label(cx, "host-error-2"), None, "nothing under the row");
    assert!(!details_switch(&frame(cx)), "Details is still off");
}

/// Give the local and SSH rows the same owner so only the host kind distinguishes their cleanup warnings.
fn owned_elsewhere() -> HostStateView {
    HostStateView::OwnedElsewhere {
        suspending_observed_at: None,
        host_identity: "installation-1".into(),
        owner: farhelm_proto::HelmOwnerRefusal {
            tag: "cd34".into(),
            owner_revision: "owner-1".into(),
            connected: true,
            last_connected_at: 42,
        },
    }
}

/// This machine has no credential choices. Warn that cleanup can remove both files and may fail.
/// Enter on the initial answer must leave the previous owner and its delivered copies alone.
#[gpui::test]
fn local_takeover_warns_about_best_effort_removal_and_defaults_to_cancel(cx: &mut TestAppContext) {
    let local = host(1, "local", owned_elsewhere());
    assert!(local.credentials.is_none());
    let (mut helm, cx) = panel(cx, &[local]);
    click(cx, "host-menu-toggle-1");
    click(cx, "host-menu-take-over");
    assert_eq!(
        label(cx, "host-take-over-summary").as_deref(),
        Some(
            "Local (this machine) is managed by another Farhelm (helm cd34). That Farhelm is connected now."
        )
    );
    assert_eq!(label(cx, "prompt-confirm").as_deref(), Some("Take over"));
    let warning = label(cx, "host-take-over-credentials").unwrap();
    for phrase in ["API", "GitHub token", "try to remove", "last copies"] {
        assert!(
            warning.contains(phrase),
            "{phrase:?} missing from {warning:?}"
        );
    }
    assert!(!warning.contains("None"), "{warning}");
    assert!(helm.commands().is_empty());
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    keys(cx, "enter");
    assert!(!any_open(cx));
    assert!(helm.commands().is_empty(), "Cancel cannot start cleanup");
}

/// A push before Enter redraws the row for a new owner. The question must still name the owner the menu showed
/// and explain what an empty selection removes. Only confirmation sends that older revision, so the helm can
/// reject the stale choice and the user can read the reason in the question.
#[gpui::test]
fn a_frozen_row_sends_the_owner_the_user_saw(cx: &mut TestAppContext) {
    let listed = listed_with(owned_elsewhere());
    assert_eq!(listed[1].credentials, Some(Default::default()));
    let (mut helm, cx) = panel(cx, &listed);
    assert_eq!(
        label(cx, "host-status-2").as_deref(),
        Some("Managed by another Farhelm")
    );
    click(cx, "host-menu-toggle-2");
    assert_eq!(
        label(cx, "host-menu-owner").as_deref(),
        Some("Managed by helm cd34")
    );
    assert_eq!(label(cx, "host-menu-retry").as_deref(), Some("Retry"));
    assert_eq!(label(cx, "host-menu-remove").as_deref(), Some("Remove"));
    assert_eq!(label(cx, "host-menu-update"), None);
    assert_eq!(label(cx, "host-menu-uninstall"), None);
    let changed = listed_with(HostStateView::OwnedElsewhere {
        suspending_observed_at: None,
        host_identity: "installation-1".into(),
        owner: farhelm_proto::HelmOwnerRefusal {
            tag: "ef56".into(),
            owner_revision: "owner-2".into(),
            connected: true,
            last_connected_at: 43,
        },
    })
    .remove(1);
    helm.push(CollectionChanges {
        collection: Collection::Hosts,
        meta: meta(&["1", "2", "3"]),
        upsert: vec![KeyedEntry {
            key: "2".into(),
            value: serde_json::to_value(&changed).unwrap(),
        }],
        remove: Vec::new(),
    });
    settle(cx);
    assert_eq!(
        label(cx, "host-detail-2-1").as_deref(),
        Some("Helm ef56, connected now"),
        "the row has received the new owner before the key press"
    );
    assert_eq!(
        label(cx, "host-menu-owner").as_deref(),
        Some("Managed by helm cd34")
    );
    keys(cx, "down");
    assert_eq!(focused_id(cx).as_deref(), Some("host-menu-take-over"));
    keys(cx, "enter");
    assert_eq!(label(cx, "prompt-confirm").as_deref(), Some("Take over"));
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    let summary = label(cx, "host-take-over-summary").unwrap();
    assert_eq!(
        summary,
        "build-box is managed by another Farhelm (helm cd34). That Farhelm is connected now."
    );
    let warning = label(cx, "host-take-over-credentials").unwrap();
    for phrase in [
        "API",
        "GitHub token",
        "None",
        "replacing",
        "remove",
        "last copies",
    ] {
        assert!(
            warning.contains(phrase),
            "{phrase:?} missing from {warning:?}"
        );
    }
    assert_eq!(work(cx), None);
    assert!(helm.commands().is_empty(), "the menu press only asks");
    click(cx, "prompt-confirm");
    let (id, body) = one_command(&mut helm, Method::Post, "/api/hosts/2/take-over");
    assert_eq!(
        body,
        json!({
            "host_identity": "installation-1",
            "owner_revision": "owner-1",
        })
    );
    assert_eq!(work(cx), Some(Work::TakeOverHost { registers: false }));
    assert_eq!(label(cx, "host-take-over-summary"), Some(summary));
    // The helm's own words don't say that this question keeps the old owner.
    let refusal =
        "This host is no longer waiting for that takeover. Check its current state in Hosts.";
    helm.reply(id, 409, Some(json!(refusal)));
    settle(cx);
    assert_eq!(
        label(cx, "host-refusal-reason"),
        Some(format!(
            "Couldn't take over this host: {refusal} If the host's owner or state changed, cancel and reopen the host menu."
        ))
    );
    assert_eq!(label(cx, "host-take-over-credentials"), Some(warning));
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
}

/// A confirmation may outlive the menu's idle check. Starting a launch or another host
/// request in that gap must leave a reason and a working Cancel without sending Take over.
#[gpui::test]
fn takeover_can_be_cancelled_when_new_work_blocks_confirmation(cx: &mut TestAppContext) {
    for (work, key, reason) in [
        (
            Work::RetryHost,
            OpKey::host("2"),
            format!(
                "Not started: {}",
                crate::operations::NotStarted::BUSY_REASON
            ),
        ),
        (
            Work::Launch,
            OpKey::new_launch(),
            "Can't take over this host while a session is launching. Try again once it finishes."
                .to_owned(),
        ),
    ] {
        let (mut helm, cx) = panel(cx, &listed_with(owned_elsewhere()));
        click(cx, "host-menu-toggle-2");
        click(cx, "host-menu-take-over");
        start_work(&mut helm, cx, work, key);
        click(cx, "prompt-confirm");
        assert!(helm.commands().is_empty());
        assert_eq!(label(cx, "prompt-reason"), Some(reason));
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
        keys(cx, "enter");
        assert!(!any_open(cx));
    }
}

/// Keep consent frozen until the helm answers. A successful answer must release
/// the modal so the user can follow the host's connection in the panel.
#[gpui::test]
fn takeover_closes_only_when_the_helm_accepts(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx, &listed_with(owned_elsewhere()));
    click(cx, "host-menu-toggle-2");
    click(cx, "host-menu-take-over");
    click(cx, "prompt-confirm");
    let (id, _) = one_command(&mut helm, Method::Post, "/api/hosts/2/take-over");
    keys(cx, "escape");
    assert!(any_open(cx));
    helm.reply(id, 200, Some(json!({})));
    settle(cx);
    assert!(!any_open(cx));
}

/// A recycled address can point at a different machine. Enter on Adopt must first explain
/// the loss and land on Cancel, leaving the user free to correct the destination instead.
#[gpui::test]
fn adoption_explains_the_loss_and_starts_on_cancel(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx, &listed_with(mismatch(REPORTED)));
    click(cx, "host-menu-toggle-2");
    keys(cx, "down");
    assert_eq!(focused_id(cx).as_deref(), Some("host-menu-adopt"));
    keys(cx, "enter");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert!(
        label(cx, "host-adopt-recorded")
            .unwrap()
            .contains("c1182bd3-a604-4d1e-855d-ccbf6c992b0b")
    );
    assert!(label(cx, "host-adopt-reported").unwrap().contains(REPORTED));
    let sessions = label(cx, "host-adopt-sessions").unwrap();
    assert!(
        sessions.contains("disappear") && sessions.contains("still be running"),
        "{sessions}"
    );
    let settings = label(cx, "host-adopt-settings").unwrap();
    for loss in ["five permissions", "credential choices", "outbound tunnels"] {
        assert!(settings.contains(loss), "{settings}");
    }
    keys(cx, "enter");
    assert!(!any_open(cx));
    assert!(helm.commands().is_empty());
    click(cx, "host-menu-toggle-2");
    click(cx, "host-menu-adopt");
    click(cx, "prompt-alternative-0");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("host-settings-edit-destination")
    );
    assert!(
        helm.commands()
            .iter()
            .all(|command| command.method == Method::Get)
    );
}

/// Local hosts have no SSH destination to correct. A launch that wins the race
/// with confirmation must still leave the user a way out of the question.
#[gpui::test]
fn local_adoption_refuses_a_concurrent_launch(cx: &mut TestAppContext) {
    let mut listed = reference_hosts();
    listed[0].state = mismatch(REPORTED);
    let (mut helm, cx) = panel(cx, &listed);
    click(cx, "host-menu-toggle-1");
    click(cx, "host-menu-adopt");
    let settings = label(cx, "host-adopt-settings").unwrap();
    assert!(settings.contains("five permissions"));
    assert!(!settings.contains("credential") && !settings.contains("tunnels"));
    assert!(label(cx, "prompt-alternative-0").is_none());
    let _launch = start_work(&mut helm, cx, Work::Launch, OpKey::new_launch());
    click(cx, "prompt-confirm");
    assert!(helm.commands().is_empty());
    assert_eq!(
        label(cx, "prompt-reason").as_deref(),
        Some("Can't adopt this host while a session is launching. Try again once it finishes.")
    );
    keys(cx, "escape");
    assert!(!any_open(cx));
}

/// A busy host never calls the completion handler. The question must still
/// explain the refusal and let the user cancel.
#[gpui::test]
fn adoption_can_be_cancelled_after_a_busy_host_refusal(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx, &listed_with(mismatch(REPORTED)));
    click(cx, "host-menu-toggle-2");
    click(cx, "host-menu-adopt");
    let _retry = start_work(&mut helm, cx, Work::RetryHost, OpKey::host("2"));
    click(cx, "prompt-confirm");
    assert!(helm.commands().is_empty());
    assert!(
        label(cx, "prompt-reason")
            .unwrap()
            .contains(crate::operations::NotStarted::BUSY_REASON)
    );
    keys(cx, "escape");
    assert!(!any_open(cx));
}

/// The menu only opens the question. A confirmed request holds the host key and
/// keeps the question open so a refusal cannot look like a successful adoption.
#[gpui::test]
fn adopt_sends_the_identity_it_showed_and_keeps_a_refusal_in_the_question(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx, &listed_with(mismatch(REPORTED)));
    click(cx, "host-menu-toggle-2");
    assert_eq!(label(cx, "host-menu-adopt").as_deref(), Some("Adopt"));
    // The old order: Retry, then Adopt, then Update, as Down walks them.
    assert_eq!(focused_id(cx).as_deref(), Some("host-menu-retry"));
    keys(cx, "down");
    assert_eq!(focused_id(cx).as_deref(), Some("host-menu-adopt"));
    keys(cx, "down");
    assert_eq!(focused_id(cx).as_deref(), Some("host-menu-update"));
    let shown = format!("Accept identity {REPORTED}");
    assert_eq!(
        label(cx, "host-menu-adopt-identity").as_deref(),
        Some(shown.as_str())
    );
    click(cx, "host-menu-adopt");
    assert!(helm.commands().is_empty());
    assert!(label(cx, "host-adopt-reported").unwrap().contains(REPORTED));
    click(cx, "prompt-confirm");
    let (sent, body) = one_command(&mut helm, Method::Post, "/api/hosts/2/adopt");
    assert_eq!(body, json!({ "reported": REPORTED }));
    assert_eq!(work(cx), Some(Work::AdoptHost));
    let words = "This host now reports a different host ID than the one you approved, so nothing was adopted.";
    helm.reply(sent, 409, Some(json!(words)));
    settle(cx);
    assert_eq!(
        label(cx, "host-adopt-title").as_deref(),
        Some("Adopt host · build-box")
    );
    let refusal = label(cx, "host-adopt-refused").unwrap();
    assert!(
        refusal.starts_with(&format!("Couldn't adopt this host: {words} If the host ID")),
        "{refusal}"
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert_eq!(
        label(cx, "host-error-2"),
        None,
        "the dialog showed it, so the row does not"
    );
}

/// "It must send the identity the user was shown": the menu shows the identity the host reported when it opened and
/// sends that one, never one read at the press, so a host that reports another identity meanwhile is refused by the
/// helm rather than adopted unseen. GPUI dispatches a key press (Enter) after drawing a fresh frame, and this test
/// platform draws after every update, so an item that read the store while drawing would send the newer identity;
/// this test's push lands before the press and tells the two apart. Specified: with the menu open on `build-box`
/// reporting one identity, a push makes it report another, which the row's open details show; the item still names the
/// first, confirming sends the first and the refusal stays in the question. The menu opened again
/// names the new one.
#[gpui::test]
fn adopt_sends_the_identity_the_menu_showed_not_one_read_at_the_press(cx: &mut TestAppContext) {
    let (mut helm, panel, cx) =
        open_panel_in_column(cx, vec![hosts(&listed_with(mismatch(REPORTED)))]);
    cx.simulate_resize(size(px(1600.), px(1000.)));
    cx.update(|_, cx| panel.update(cx, |panel, cx| panel.show_details(true, cx)));
    settle(cx);
    click(cx, "host-menu-toggle-2");
    let push = |helm: &mut FakeHelm, id: &str| {
        let changed = listed_with(mismatch(id)).remove(1);
        helm.push(CollectionChanges {
            collection: Collection::Hosts,
            meta: meta(&["1", "2", "3"]),
            upsert: vec![KeyedEntry {
                key: "2".into(),
                value: serde_json::to_value(&changed).unwrap(),
            }],
            remove: Vec::new(),
        });
    };
    let since = "c0ffee00-0000-4000-8000-0000000000ff";
    push(&mut helm, since);
    settle(cx);
    assert!(
        label(cx, "host-detail-2-1")
            .unwrap_or_default()
            .contains(since),
        "the premise: the push reached the store before the press"
    );
    let first = format!("Accept identity {REPORTED}");
    assert_eq!(
        label(cx, "host-menu-adopt-identity").as_deref(),
        Some(first.as_str())
    );
    click(cx, "host-menu-adopt");
    assert!(helm.commands().is_empty());
    let since = "c0ffee00-0000-4000-8000-0000000000ee";
    push(&mut helm, since);
    settle(cx);
    assert!(label(cx, "host-detail-2-1").unwrap().contains(since));
    assert!(label(cx, "host-adopt-reported").unwrap().contains(REPORTED));
    click(cx, "prompt-confirm");
    let (sent, body) = one_command(&mut helm, Method::Post, "/api/hosts/2/adopt");
    assert_eq!(
        body,
        json!({ "reported": REPORTED }),
        "the identity shown, not the store's at the press"
    );
    keys(cx, "escape");
    assert!(any_open(cx), "a pending answer cannot be dismissed");
    helm.reply(
        sent,
        409,
        Some(json!("This host now reports a different host ID than the one you approved, so nothing was adopted.")),
    );
    settle(cx);
    assert_eq!(
        label(cx, "host-adopt-title").as_deref(),
        Some("Adopt host · build-box")
    );
    keys(cx, "escape");
    click(cx, "host-menu-toggle-2");
    let now = format!("Accept identity {since}");
    assert_eq!(
        label(cx, "host-menu-adopt-identity").as_deref(),
        Some(now.as_str()),
        "a new opening shows the store's identity"
    );
}

/// R-NEN0F: instead of adopting, the user may "fix the destination", and the remedy line says so; the old
/// remedy pointed at the destination editor, which here is the host settings dialog. Specified: a mismatched
/// `build-box`'s details name both remedies, the permissions adopting resets and the credential choices and tunnels it clears
/// (R-NQMYN); its menu's Settings is available and opens the host settings dialog with its destination field.
#[gpui::test]
fn fixing_the_destination_instead_is_the_host_settings_dialog(cx: &mut TestAppContext) {
    let (_helm, panel, cx) =
        open_panel_in_column(cx, vec![hosts(&listed_with(mismatch(REPORTED)))]);
    cx.simulate_resize(size(px(1600.), px(1000.)));
    cx.update(|_, cx| panel.update(cx, |panel, cx| panel.show_details(true, cx)));
    settle(cx);
    let remedy = label(cx, "host-detail-2-2").unwrap_or_default();
    assert!(
        remedy.contains("fix its SSH destination")
            && remedy.contains("five permissions")
            && remedy.contains("credential choices")
            && remedy.contains("outbound tunnels"),
        "{remedy}"
    );
    click(cx, "host-menu-toggle-2");
    click(cx, "host-menu-settings");
    assert!(
        label(cx, "host-settings-edit-destination").is_some(),
        "the destination field and its Edit show"
    );
}

/// R-9BKQW, R-NBDPZ: a changed identity's remedy can be to fix the SSH destination in Host settings, and a button under
/// it leads there, so the user need not find the host's menu. Its help must stay off the host below (R-WN3S5).
/// Specified: with Details on, a mismatched `build-box` has "Open Host settings" below its remedy, whose spoken name adds
/// the host's, since several rows can have one, and whose help shows beside the sidebar. Pressing it opens that host's
/// settings with focus on the SSH destination's Edit and changes nothing: the helm gets only the dialog's own reads.
/// Escape gives focus back to the button. On macOS a click leaves focus where it was, so there Escape returns it to the
/// control that held it before.
#[gpui::test]
fn a_changed_identitys_remedy_opens_host_settings(cx: &mut TestAppContext) {
    let (mut helm, panel, cx) =
        open_panel_in_column(cx, vec![hosts(&listed_with(mismatch(REPORTED)))]);
    cx.simulate_resize(size(px(1600.), px(1000.)));
    cx.update(|_, cx| panel.update(cx, |panel, cx| panel.show_details(true, cx)));
    settle(cx);
    assert_eq!(
        label(cx, "host-open-settings-2").as_deref(),
        Some("Open Host settings for build-box")
    );
    let nodes = frame(cx);
    // A line of host text can be found by its element's id only, not by `bounds`.
    let drawn_at = |id: &str| {
        let node = nodes
            .iter()
            .find(|node| node.element_id.as_deref() == Some(id));
        node.expect(id).bounds
    };
    assert!(drawn_at("host-open-settings-2").top() >= drawn_at("host-detail-2-2").bottom());
    assert_eq!(
        hover_help(cx, "host-open-settings-2").as_deref(),
        Some("Fix this host's SSH destination")
    );
    let help = cx.update(|window, cx| layers::shown_tooltip(window, cx));
    assert_eq!(help.unwrap().side(), layers::TooltipSide::Beside);
    click(cx, "host-open-settings-2");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("host-settings-edit-destination")
    );
    let sent = helm.commands();
    assert!(
        sent.iter().all(|command| command.method == Method::Get),
        "it only opens the dialog, which reads: {sent:?}"
    );
    keys(cx, "escape");
    assert!(!any_open(cx));
    assert_eq!(focused_id(cx).as_deref(), Some("host-open-settings-2"));

    cx.update(|_, cx| focus::set_click_focuses_controls(false, cx));
    keys(cx, "shift-tab");
    let held = focused_id(cx);
    assert!(
        held.is_some() && held.as_deref() != Some("host-open-settings-2"),
        "the premise: focus is on another control"
    );
    click(cx, "host-open-settings-2");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("host-settings-edit-destination")
    );
    keys(cx, "escape");
    assert_eq!(focused_id(cx), held);
}

/// The button promises that Host settings can fix the cause, so it must not show for a sandbox, whose address is
/// Farhelm's own. The other phases whose remedies mention a destination are not on R-9BKQW's list.
/// Specified: only an ordinary SSH host whose identity changed is fixed in its settings; one that is a duplicate, that
/// proved no identity, that does not answer or that is connected is not, and neither is a sandbox or the local host with
/// a changed identity.
#[test]
fn only_a_changed_identity_on_an_ssh_host_is_fixed_in_its_settings() {
    let fixed = |kind, state| phase::fixed_in_settings(&host(2, kind, state));
    assert!(fixed("ssh", mismatch(REPORTED)));
    for kind in ["local", "tensorlake", "podman"] {
        assert!(!fixed(kind, mismatch(REPORTED)), "{kind}");
    }
    for state in [
        HostStateView::Duplicate {
            twin: 3,
            identity: REPORTED.into(),
        },
        HostStateView::IdentityUnverified {
            recorded: REPORTED.into(),
        },
        HostStateView::Unreachable {
            cause: "transport-failure".into(),
            last_error: "no answer".into(),
        },
        connected(),
    ] {
        assert!(!fixed("ssh", state.clone()), "{state:?}");
    }
}

/// R-KJ5VF: the row's button and its menu's Settings are two controls for one action, so they are available together.
/// Specified: while a Retry of the mismatched host is in flight, "Open Host settings" stays and says to wait, and a press
/// of it or of the menu's Settings opens nothing; once the helm answers, the button opens Host settings.
#[gpui::test]
fn the_host_settings_button_waits_with_the_menus_settings(cx: &mut TestAppContext) {
    let (mut helm, panel, cx) =
        open_panel_in_column(cx, vec![hosts(&listed_with(mismatch(REPORTED)))]);
    cx.simulate_resize(size(px(1600.), px(1000.)));
    cx.update(|_, cx| panel.update(cx, |panel, cx| panel.show_details(true, cx)));
    let sent = start_work(&mut helm, cx, Work::RetryHost, OpKey::host("2"));
    click(cx, "host-open-settings-2");
    assert!(!any_open(cx), "greyed while the host is busy");
    assert_eq!(
        hover_help(cx, "host-open-settings-2").as_deref(),
        Some("Wait for the current work on this host to finish")
    );
    click(cx, "host-menu-toggle-2");
    click(cx, "host-menu-settings");
    assert!(
        label(cx, "host-settings-edit-destination").is_none(),
        "the menu's Settings waits as well"
    );
    keys(cx, "escape");
    assert!(!any_open(cx), "the premise: the menu is closed again");
    helm.reply(sent, 200, Some(json!({})));
    settle(cx);
    click(cx, "host-open-settings-2");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("host-settings-edit-destination")
    );
}

/// The migration's rule (2026-11-14): a host registry change refuses to start while a session launch is in flight, with
/// a reason, and Adopt rewrites the registry's entry. Retry changes none, but on a connected host it drops the
/// connection a launch's create may still be waiting on, so it waits too, as both did behind the old app's page-wide
/// lock (decided by the migration's settings-and-hosts area on 2026-11-15). The menu greys both meanwhile, so only a
/// press on a frame drawn before the launch gets this far, and the test calls the commands themselves. Each line stays
/// until its own action starts: another action starting does not make it untrue. Specified: with a launcher New in
/// flight, Retry sends nothing and the Hosts panel's line says "Retry build-box: not started, …", and Adopt sends
/// nothing and the line says "Adopt build-box: not started, …"; once the launch has settled, a Retry goes out and the
/// Adopt line stays, and then an Adopt goes out and the line goes.
#[gpui::test]
fn a_launch_holds_both_back_and_each_line_lasts_until_its_own_action_starts(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx) = panel(cx, &listed_with(mismatch(REPORTED)));
    let launch = start_work(&mut helm, cx, Work::Launch, OpKey::new_launch());
    cx.update(|window, cx| super::retry(2, false, focus::Mark::take(cx), window, cx));
    settle(cx);
    assert_eq!(helm.commands(), []);
    let retry_line = format!("Retry build-box: {LAUNCH_IN_FLIGHT}");
    assert_eq!(
        label(cx, "hosts-retry-not-started").as_deref(),
        Some(retry_line.as_str())
    );
    cx.update(|window, cx| {
        let view = listed_with(mismatch(REPORTED)).remove(1);
        super::adopt(&view, &cx.focus_handle(), focus::Mark::take(cx), window, cx);
    });
    settle(cx);
    assert_eq!(helm.commands(), []);
    let adopt_line = format!("Adopt build-box: {LAUNCH_IN_FLIGHT}");
    assert_eq!(
        label(cx, "hosts-adopt-not-started").as_deref(),
        Some(adopt_line.as_str())
    );

    helm.reply(launch, 201, Some(json!({})));
    settle(cx);
    click(cx, "host-menu-toggle-2");
    click(cx, "host-menu-retry");
    let (retried, _) = one_command(&mut helm, Method::Post, "/api/hosts/2/retry");
    assert_eq!(
        label(cx, "hosts-adopt-not-started").as_deref(),
        Some(adopt_line.as_str()),
        "a Retry starting leaves the Adopt line, which is still true"
    );
    helm.reply(retried, 200, Some(json!({})));
    settle(cx);
    click(cx, "host-menu-toggle-2");
    click(cx, "host-menu-adopt");
    click(cx, "prompt-confirm");
    one_command(&mut helm, Method::Post, "/api/hosts/2/adopt");
    assert_eq!(
        label(cx, "hosts-adopt-not-started"),
        None,
        "an Adopt starting ends it"
    );
}

/// R-V4P1S: a result that arrives after the user moved on opens no dialog and shows where it belongs
/// (the goal's "No queue for results that arrive later"). Specified: after Retry and a key press, the helm's refusal
/// opens nothing and shows under `build-box`'s row.
#[gpui::test]
fn a_refusal_after_the_user_moved_on_shows_under_the_row(cx: &mut TestAppContext) {
    let (mut helm, cx) = panel(cx, &reference_hosts());
    click(cx, "host-menu-toggle-2");
    click(cx, "host-menu-retry");
    let (sent, _) = one_command(&mut helm, Method::Post, "/api/hosts/2/retry");
    keys(cx, "shift-tab");
    helm.reply(
        sent,
        404,
        Some(json!("This host is no longer in your list.")),
    );
    settle(cx);
    assert!(!any_open(cx));
    assert_eq!(
        label(cx, "host-error-2").as_deref(),
        Some("This host is no longer in your list.")
    );
}

/// Retry and Adopt are host work but neither is a run, and only Adopt changes the registry's entry (the launch rule
/// above). Specified: [`Work::AdoptHost`] changes the host registry and [`Work::RetryHost`] does not, neither creates a
/// session, and neither shows as live work on the rail.
#[test]
fn adopt_is_registry_work_and_neither_is_live_work() {
    assert!(Work::AdoptHost.changes_host_registry());
    assert!(!Work::RetryHost.changes_host_registry());
    for work in [Work::AdoptHost, Work::RetryHost] {
        assert!(!work.creates_a_session());
        assert_eq!(crate::hosts::status::live(None, Some(work)), None);
    }
}
