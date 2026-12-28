//! Tests of the window notice about a command on a listed host whose message only Hosts shows (R-1AZV3): which results
//! post it, what it says and where it leads, and what takes it away.
//!
//! Every test runs the real main view with Sessions showing (`hosts/tests.rs`, `main_view`), because the notice is
//! about what the user can't see from there. The commands are called as a press calls them, with a mark of their own: a
//! menu greys them while a launch is in flight, and which surface pressed them makes no difference. The notice about a
//! new host's setup has its tests with the setup's (`hosts/setup/tests.rs`).

use std::rc::Rc;

use farhelm_helm_client::Method;
use farhelm_helm_client::fake::FakeHelm;
use farhelm_proto::ui_channel::{Collection, CollectionChanges, HelmMarker, HostView, Preferences};
use gpui::{App, TestAppContext, VisualTestContext, Window};
use serde_json::{Value, json};

use crate::focus::Mark;
use crate::host_text::HostSentence;
use crate::hosts::environment_tests;
use crate::hosts::menu::tests::open_from_avatar;
use crate::hosts::remove::tests::{push_report, tagged};
use crate::hosts::tests::{
    aliased, answer, connected, host, hosts, hosts_panel_shown, main_view, posted, reference_hosts,
    start_work,
};
use crate::hosts::{
    LAUNCH_IN_FLIGHT, lifecycle, listed, remedies, remove, setup, status, uninstall, update,
};
use crate::notices::{HostCommand, Notice};
use crate::operations::{OpKey, Work};
use crate::session_list::environment_tests::{idle, listing};
use crate::test_support::{any_open, click, focused_id, keys, label, notice_words, settle};

/// The helm's words of a refusal in these tests.
const REFUSED: &str = "the host is busy with another request";

/// The main view with "Remove hosts without asking" on, so that a removal has no question to show its refusal, and a
/// sandbox `gpubox` (host 4) beside the reference hosts, which have no Suspend.
fn main(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    let preferences = Preferences {
        skip_host_remove_confirmation: Some(true),
        ..Default::default()
    };
    let (mut helm, cx) = main_view(cx, preferences, Vec::new());
    let mut all = reference_hosts();
    all.push(sandbox());
    helm.push(CollectionChanges {
        collection: Collection::Hosts,
        meta: hosts(&all).meta,
        upsert: hosts(&[sandbox()]).entries,
        remove: Vec::new(),
    });
    settle(cx);
    for command in helm.commands() {
        helm.reply(command.id, 200, None);
    }
    settle(cx);
    assert!(!hosts_panel_shown(cx), "the premise: Sessions shows");
    (helm, cx)
}

fn sandbox() -> HostView {
    aliased(
        host(4, "tensorlake", connected()),
        "gpubox",
        "gpubox.sandbox.invalid",
    )
}

/// The notice about host `id`. Two of them are equal whatever name each shows, so this one's doesn't matter.
fn about(id: i64) -> Notice {
    Notice::HostCommand(Rc::new(HostCommand::new(id, HostSentence::new("any"))))
}

/// The notice's words for a host shown as `name`.
fn words(name: &str) -> Option<String> {
    Some(format!(
        "An action on {name} didn't finish. Open Hosts for details."
    ))
}

/// Run a host's command as its press does, with a mark taken in the press.
fn press(cx: &mut VisualTestContext, command: impl FnOnce(Mark, &mut Window, &mut App)) {
    cx.update(|window, cx| {
        let mark = Mark::take(cx);
        command(mark, window, cx);
    });
    settle(cx);
}

/// Re-run the setup of host `id`.
fn rerun(id: i64, cx: &mut VisualTestContext) {
    press(cx, |mark, window, cx| {
        let host = listed(id, cx).expect("the host is listed");
        setup::rerun(&host, true, mark, window, cx);
    });
}

/// Press a key elsewhere, so that a result that arrives later opens nothing (R-V4P1S).
fn move_on(cx: &mut VisualTestContext) {
    keys(cx, "tab");
}

/// The helm's plan for a setup or an uninstall, whose question would open for a user who stayed.
fn plan() -> Value {
    json!({
        "result": "provisionable",
        "probe_id": "p-1",
        "plan": { "state_dir": "/home/dev/.local/state/farhelm" },
        "confirmation": "Farhelm will change this host:\n",
        "steps": { "lead": "Farhelm will change this host:", "steps": [], "kept": null },
    })
}

/// A Retry of `build-box` that the helm refuses after the user moved on: the plainest way to the notice.
fn refuse_a_retry_after_moving_on(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    press(cx, |mark, window, cx| {
        remedies::retry(2, false, mark, window, cx);
    });
    move_on(cx);
    answer(helm, "/api/hosts/2/retry", 404, Some(json!(REFUSED)));
    settle(cx);
}

/// Show Sessions again after a notice's button opened Hosts, which must not bring a notice back: the user has seen the
/// message, though it is still there.
fn back_to_sessions(cx: &mut VisualTestContext) {
    click(cx, "hosts-panel-toggle");
    assert!(!hosts_panel_shown(cx), "the premise: Sessions shows again");
    assert_eq!(posted(cx), [], "leaving Hosts posts nothing");
}

/// R-1AZV3, R-V4P1S: a result that arrives after the user moved on opens nothing and waits under the host's row. With
/// Hosts closed nobody sees that row, so the user goes on believing the command worked.
///
/// Specified, with Sessions showing and a key pressed before the answer: a refused Retry, Suspend, Uninstall and Remove
/// (without asking), and a Suspend, an Uninstall, and a Re-run of an SSH host and of a sandbox (each has a question of
/// its own) whose question could not open any more, each post one notice with the host's name as Hosts shows it, and
/// open nothing. Its button shows Hosts with the message under that host's row and focus on the row's menu button, and
/// takes the notice away.
#[gpui::test]
fn a_late_result_posts_a_notice_that_opens_the_hosts_row(cx: &mut TestAppContext) {
    let (mut helm, cx) = main(cx);
    let refused = || Some(json!(REFUSED));
    for case in [
        "Retry refused",
        "Suspend refused",
        "Suspend's question",
        "Uninstall refused",
        "Uninstall's question",
        "Re-run's question",
        "Sandbox Re-run's question",
        "Remove refused",
    ] {
        match case {
            "Retry refused" => refuse_a_retry_after_moving_on(&mut helm, cx),
            "Suspend refused" => {
                press(cx, |mark, window, cx| {
                    lifecycle::suspend(4, mark, window, cx)
                });
                let nothing_works = listing(&[idle("b").host(4)], false);
                answer(&mut helm, "/api/sessions?host=4", 200, Some(nothing_works));
                settle(cx);
                move_on(cx);
                answer(&mut helm, "/api/hosts/4/suspend", 409, refused());
            }
            "Suspend's question" => {
                press(cx, |mark, window, cx| {
                    lifecycle::suspend(4, mark, window, cx)
                });
                move_on(cx);
                answer(&mut helm, "/api/sessions?host=4", 503, refused());
            }
            "Uninstall refused" | "Uninstall's question" => {
                press(cx, |mark, window, cx| uninstall::start(2, mark, window, cx));
                move_on(cx);
                let (status, body) = match case {
                    "Uninstall refused" => (409, refused()),
                    _ => (200, Some(plan())),
                };
                answer(&mut helm, "/api/hosts/2/uninstall", status, body);
            }
            "Re-run's question" => {
                rerun(2, cx);
                move_on(cx);
                answer(&mut helm, "/api/hosts/probe", 200, Some(plan()));
            }
            "Sandbox Re-run's question" => {
                rerun(4, cx);
                // The account is read before the probe goes out, for its skip choice, and again before the question.
                let account = || Some(environment_tests::account(false));
                answer(&mut helm, "/api/tensorlake", 200, account());
                settle(cx);
                move_on(cx);
                let plan = environment_tests::plan("probe-1");
                answer(&mut helm, "/api/hosts/probe", 200, Some(plan));
                settle(cx);
                answer(&mut helm, "/api/tensorlake", 200, account());
            }
            _ => {
                press(cx, |mark, window, cx| remove::start(2, &mark, window, cx));
                move_on(cx);
                let (id, _) = removal(&mut helm);
                helm.reply(id, 409, refused());
            }
        }
        settle(cx);
        let (host, name, open, row, toggle) = if case.starts_with('S') {
            (
                4,
                "gpubox",
                "notice-open-host-4",
                "host-error-4",
                "host-menu-toggle-4",
            )
        } else {
            (
                2,
                "build-box",
                "notice-open-host-2",
                "host-error-2",
                "host-menu-toggle-2",
            )
        };
        assert_eq!(posted(cx), [about(host)], "{case}");
        assert_eq!(notice_words(cx), words(name), "{case}");
        assert!(!any_open(cx), "{case}: a dialog opened");
        assert!(!hosts_panel_shown(cx), "{case}: Hosts opened by itself");

        click(cx, open);
        assert!(hosts_panel_shown(cx), "{case}");
        assert_eq!(posted(cx), [], "{case}");
        let message = label(cx, row).expect("the row has a message");
        if case.ends_with("refused") {
            assert_eq!(message, REFUSED, "{case}");
        }
        assert_eq!(focused_id(cx).as_deref(), Some(toggle), "{case}");
        back_to_sessions(cx);
    }

    refuse_a_retry_after_moving_on(&mut helm, cx);
    click(cx, "notice-dismiss-host-2");
    assert_eq!(posted(cx), []);
    assert!(!hosts_panel_shown(cx), "Dismiss leaves Sessions showing");
}

/// MainView sends bookkeeping alongside the user's command. As in `answer`, let
/// it finish and keep the removal's tag for the independent host push.
fn removal(helm: &mut FakeHelm) -> (u64, String) {
    let mut found = None;
    for command in helm.commands() {
        if command.method == Method::Delete {
            let (path, request) = tagged(&command.path);
            assert_eq!(path, "/api/hosts/2");
            assert!(found.is_none());
            found = Some((command.id, request.to_owned()));
        } else {
            helm.reply(command.id, 200, None);
        }
    }
    found.expect("the removal went out")
}

/// Skip confirmation so the banner is the only visible indication of progress.
fn continue_removal(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> String {
    press(cx, |mark, window, cx| remove::start(2, &mark, window, cx));
    let (id, request) = removal(helm);
    helm.reply_marked(
        id,
        504,
        vec![HelmMarker::RemovalContinues],
        Some(json!("Removing this host is still in progress.")),
    );
    settle(cx);
    request
}

/// R-1AZV3, R-TRBNN: an SSH host's removal can outlast the helm's reply bound. That is no refusal, so nothing opens, and
/// the row's message is the only thing that says the removal is still running.
///
/// Specified: with Sessions showing and nothing pressed since, a marked 504 to a Remove without asking opens no dialog and
/// posts the notice about that host. When the removal then ends and the host leaves the list, the notice goes.
#[gpui::test]
fn a_removal_still_running_past_its_reply_posts_a_notice(cx: &mut TestAppContext) {
    let (mut helm, cx) = main(cx);
    continue_removal(&mut helm, cx);
    assert!(!any_open(cx), "it isn't a refusal, so no dialog opens");
    assert_eq!(posted(cx), [about(2)]);
    helm.push(CollectionChanges {
        collection: Collection::Hosts,
        meta: hosts(&reference_hosts()).meta,
        upsert: Vec::new(),
        remove: vec![HostView::key(2)],
    });
    settle(cx);
    assert_eq!(posted(cx), [], "the host is gone");
}

/// A new sequence is what makes a screen reader announce the second message.
/// Check the actual banner's accessible words and its choice of style as well.
fn removal_banner(cx: &mut VisualTestContext, continuing: bool) -> u64 {
    assert_eq!(posted(cx), [about(2)]);
    let (sequence, notice) = cx
        .update(|_, cx| crate::notices::posted_with_sequence(cx))
        .pop()
        .unwrap();
    let Notice::HostCommand(command) = notice else {
        panic!("a host notice")
    };
    assert_eq!(command.neutral_banner(), continuing);
    let expected = if continuing {
        "An action on build-box is still in progress. Open Hosts for details."
    } else {
        "An action on build-box didn't finish. Open Hosts for details."
    };
    assert_eq!(notice_words(cx).as_deref(), Some(expected));
    assert_eq!(
        crate::test_support::announced(cx, &format!("notice-words-{sequence}")),
        Some((expected.to_owned(), gpui::accesskit::Live::Polite)),
    );
    sequence
}

/// Dismissing progress acknowledges only that the helm is still working. Even
/// then the failure warrants a new announcement, exactly once, with the reason
/// available on request in Hosts. Neither result opens a window or moves focus.
#[gpui::test]
fn a_late_removal_failure_replaces_or_renews_the_notice(cx: &mut TestAppContext) {
    let (mut helm, cx) = main(cx);
    for dismiss in [false, true] {
        let request = continue_removal(&mut helm, cx);
        let progress = removal_banner(cx, true);
        if dismiss {
            click(cx, "notice-dismiss-host-2");
        }
        push_report(&mut helm, cx, &request, None);
        if dismiss {
            assert_eq!(posted(cx), []);
        } else {
            assert_eq!(removal_banner(cx, true), progress);
        }
        move_on(cx);
        let focus = focused_id(cx);
        push_report(&mut helm, cx, &request, Some(REFUSED));
        let failed = removal_banner(cx, false);
        assert!(failed > progress);
        assert!(!any_open(cx));
        assert!(!hosts_panel_shown(cx));
        assert_eq!(focused_id(cx), focus);
        push_report(&mut helm, cx, &request, Some(REFUSED));
        assert_eq!(removal_banner(cx, false), failed);
        click(cx, "notice-open-host-2");
        assert!(hosts_panel_shown(cx));
        assert_eq!(label(cx, "host-removal-2").as_deref(), Some(REFUSED));
        assert_eq!(posted(cx), []);
        back_to_sessions(cx);
        push_report(&mut helm, cx, &request, Some(REFUSED));
        assert_eq!(posted(cx), []);
    }
}

/// A blocked Update can replace the progress banner without sending a command.
/// Clearing its line must retire that banner even though removal is still running.
/// A later failure of the removal gets a fresh announcement.
#[gpui::test]
fn removal_progress_does_not_keep_a_blocked_update_notice_alive(cx: &mut TestAppContext) {
    let (mut helm, cx) = main(cx);
    let request = continue_removal(&mut helm, cx);
    removal_banner(cx, true);
    let _launch = start_work(&mut helm, cx, Work::Launch, OpKey::new_launch());
    press(cx, |mark, window, cx| update::start(2, mark, window, cx));
    removal_banner(cx, false);
    click(cx, "host-rail-add");
    assert!(any_open(cx));
    assert_eq!(posted(cx), []);
    keys(cx, "escape");
    push_report(&mut helm, cx, &request, Some(REFUSED));
    let failed = removal_banner(cx, false);
    push_report(&mut helm, cx, &request, Some(REFUSED));
    assert_eq!(removal_banner(cx, false), failed);
}

/// In the opposite order, a command admitted on the host key retires
/// the progress banner even if a previous Update still has a panel line.
#[gpui::test]
fn a_blocked_update_does_not_keep_a_removal_notice_alive(cx: &mut TestAppContext) {
    let (mut helm, cx) = main(cx);
    let launch = start_work(&mut helm, cx, Work::Launch, OpKey::new_launch());
    press(cx, |mark, window, cx| update::start(2, mark, window, cx));
    helm.reply(launch, 200, None);
    settle(cx);
    assert_eq!(posted(cx), [about(2)]);
    let request = continue_removal(&mut helm, cx);
    removal_banner(cx, true);
    let _save = start_work(&mut helm, cx, Work::AdoptHost, OpKey::host("2"));
    assert_eq!(posted(cx), []);
    push_report(&mut helm, cx, &request, None);
    assert_eq!(posted(cx), []);
    click(cx, "hosts-panel-toggle");
    assert!(label(cx, "hosts-update-not-started").is_some());
}

/// An unrelated command takes down the progress banner but cannot
/// suppress the removal's eventual failure. Both reasons must survive
/// regardless of which command finishes first.
#[gpui::test]
fn removal_failure_is_independent_of_other_host_work(cx: &mut TestAppContext) {
    let (mut helm, cx) = main(cx);
    for removal_first in [false, true] {
        let request = continue_removal(&mut helm, cx);
        push_report(&mut helm, cx, &request, None);
        let work = start_work(&mut helm, cx, Work::AdoptHost, OpKey::host("2"));
        assert_eq!(posted(cx), []);
        if removal_first {
            push_report(&mut helm, cx, &request, Some(REFUSED));
            removal_banner(cx, false);
        }
        helm.reply(work, 409, Some(json!("new refusal")));
        settle(cx);
        if !removal_first {
            push_report(&mut helm, cx, &request, Some(REFUSED));
        }
        let banner = removal_banner(cx, false);
        push_report(&mut helm, cx, &request, Some(REFUSED));
        assert_eq!(removal_banner(cx, false), banner);
        click(cx, "notice-open-host-2");
        assert_eq!(label(cx, "host-error-2").as_deref(), Some("new refusal"));
        assert_eq!(label(cx, "host-removal-2").as_deref(), Some(REFUSED));
        back_to_sessions(cx);
    }
}

/// R-1AZV3: a command that a session launch holds back sends nothing, and its reason is a line at the top of Hosts. The
/// menus grey these commands during a launch, so only a press on a frame drawn before it, or a question that was open
/// when it started, gets this far; with Hosts closed it then looked as if nothing had been pressed.
///
/// Specified, with Sessions showing: Set up in a Re-run's question, and then Re-run, Retry, Update, Uninstall and
/// Remove pressed during the launch, each send nothing and post the notice about `build-box`. Update all posts its own,
/// about no one host. The button of each leads to Hosts with the line there.
#[gpui::test]
fn a_command_held_back_by_a_launch_posts_a_notice(cx: &mut TestAppContext) {
    let (mut helm, cx) = main(cx);
    rerun(2, cx);
    answer(&mut helm, "/api/hosts/probe", 200, Some(plan()));
    settle(cx);
    assert!(any_open(cx), "the premise: the setup question is open");
    let _launch = start_work(&mut helm, cx, Work::Launch, OpKey::new_launch());
    for (action, line) in [
        ("Set up build-box", "hosts-setup-not-started"),
        ("Re-run build-box", "hosts-setup-not-started"),
        ("Retry build-box", "hosts-retry-not-started"),
        ("Update build-box", "hosts-update-not-started"),
        ("Uninstall build-box", "hosts-uninstall-not-started"),
        ("Remove build-box", "hosts-remove-not-started"),
        ("Update all", "hosts-update-not-started"),
    ] {
        match action.split(' ').next().expect("a word") {
            "Set" => click(cx, "prompt-confirm"),
            "Re-run" => rerun(2, cx),
            "Retry" => press(cx, |mark, window, cx| {
                remedies::retry(2, false, mark, window, cx);
            }),
            "Uninstall" => press(cx, |mark, window, cx| uninstall::start(2, mark, window, cx)),
            "Remove" => press(cx, |mark, window, cx| remove::start(2, &mark, window, cx)),
            _ if action == "Update all" => press(cx, |mark, window, cx| {
                update::start_all(&[2, 3], mark, window, cx)
            }),
            _ => press(cx, |mark, window, cx| update::start(2, mark, window, cx)),
        }
        assert!(
            !helm
                .commands()
                .iter()
                .any(|command| command.path.starts_with("/api/hosts")),
            "{action}: it was sent"
        );
        if action == "Update all" {
            assert_eq!(posted(cx), [Notice::UpdateAllNotStarted]);
            assert_eq!(
                notice_words(cx).as_deref(),
                Some("Update all didn't start. Open Hosts to see why.")
            );
            click(cx, "notice-open-hosts-UpdateAllNotStarted");
        } else {
            assert_eq!(posted(cx), [about(2)], "{action}");
            click(cx, "notice-open-host-2");
        }
        assert!(hosts_panel_shown(cx), "{action}");
        assert_eq!(posted(cx), [], "{action}");
        assert_eq!(
            label(cx, line),
            Some(format!("{action}: {LAUNCH_IN_FLIGHT}"))
        );
        back_to_sessions(cx);
    }
}

/// R-1AZV3: a refusal that raises the host's warning mark on the rail is announced there already, and a second
/// announcement of it would be noise. The mark stands for a setup or an Update that failed, so one that already shows
/// says nothing about a later message of another kind, which still needs its notice.
///
/// Specified, with Sessions showing and the user moved on: an Update the helm refuses, and a Re-run whose check it
/// refuses, raise the mark and post nothing. With the mark still showing, a Re-run whose question could not open posts
/// the notice and leaves the mark.
#[gpui::test]
fn a_refusal_that_raises_the_warning_posts_no_notice(cx: &mut TestAppContext) {
    let (mut helm, cx) = main(cx);
    let warned = |cx: &mut VisualTestContext| cx.update(|_, cx| status::warned(2, cx));
    press(cx, |mark, window, cx| update::start(2, mark, window, cx));
    move_on(cx);
    answer(&mut helm, "/api/hosts/2/update", 409, Some(json!(REFUSED)));
    settle(cx);
    assert!(warned(cx), "the refused Update");
    assert_eq!(posted(cx), [], "the refused Update");
    click(cx, "hosts-panel-toggle");
    back_to_sessions(cx);
    assert!(!warned(cx), "the premise: opening Hosts lowered the mark");

    rerun(2, cx);
    move_on(cx);
    answer(&mut helm, "/api/hosts/probe", 409, Some(json!(REFUSED)));
    settle(cx);
    assert!(warned(cx), "the refused check");
    assert_eq!(posted(cx), [], "the refused check");

    rerun(2, cx);
    move_on(cx);
    answer(&mut helm, "/api/hosts/probe", 200, Some(plan()));
    settle(cx);
    assert!(warned(cx), "the premise: the mark still shows");
    assert_eq!(posted(cx), [about(2)]);
}

/// R-1AZV3: a notice about a message the user is looking at would only repeat it. Specified: a Retry refused late with
/// Hosts showing puts its message under the row and posts nothing, then or when Hosts closes.
#[gpui::test]
fn nothing_is_posted_while_hosts_shows(cx: &mut TestAppContext) {
    let (mut helm, cx) = main(cx);
    click(cx, "hosts-panel-toggle");
    refuse_a_retry_after_moving_on(&mut helm, cx);
    assert_eq!(label(cx, "host-error-2").as_deref(), Some(REFUSED));
    assert_eq!(posted(cx), []);
    back_to_sessions(cx);
}

/// R-1AZV3, R-0GZCQ: Update and Re-run start nothing when the host's address changed under the open menu, and say so in
/// a line at the top of Hosts. From the avatar's menu nobody sees that line, so without the notice the press would look
/// like it worked.
///
/// Specified, with Sessions showing: `build-box`'s menu is open from its avatar when its address changes. Update sends
/// nothing and posts the notice about `build-box`, whose button shows Hosts with the line. All hosts share that line, so
/// when the same happens again and an Update of `gpu-1` then starts, which clears it, the notice about `build-box` goes
/// too.
#[gpui::test]
fn an_update_stopped_by_a_new_address_posts_a_notice(cx: &mut TestAppContext) {
    let (mut helm, cx) = main(cx);
    for address in ["dev@new-box", "dev@newer-box"] {
        open_from_avatar(cx, "host-rail-host-2");
        let mut moved = reference_hosts();
        moved.retain(|host| host.id == 2);
        moved[0].destination = Some(address.into());
        helm.push(CollectionChanges {
            collection: Collection::Hosts,
            meta: hosts(&moved).meta,
            upsert: hosts(&moved).entries,
            remove: Vec::new(),
        });
        settle(cx);
        click(cx, "host-menu-update");
        assert!(helm.commands().is_empty(), "{address}: it was sent");
        assert_eq!(posted(cx), [about(2)], "{address}");
        assert!(!hosts_panel_shown(cx), "{address}: Hosts opened by itself");
        if address == "dev@new-box" {
            click(cx, "notice-open-host-2");
            assert!(hosts_panel_shown(cx));
            assert!(label(cx, "hosts-address-changed").is_some());
            assert_eq!(posted(cx), []);
            back_to_sessions(cx);
        }
    }

    press(cx, |mark, window, cx| update::start(3, mark, window, cx));
    assert_eq!(helm.commands().len(), 1, "the premise: the Update started");
    assert_eq!(posted(cx), [], "its notice went with the line");
}

/// R-1AZV3: once the user gives the host another command, a notice about the one before is old news, even though its
/// message is still in Hosts. The message here is Remove's line at the top of Hosts, which a Retry leaves alone; one
/// under the host's row would go with the Retry and take the notice along, and so prove nothing about the command.
///
/// Specified: opening the host's settings from its avatar's menu leaves the notice, since that starts nothing. Choosing
/// Retry there takes it away at once, and Hosts still shows Remove's line.
#[gpui::test]
fn choosing_another_command_takes_the_notice_away(cx: &mut TestAppContext) {
    let (mut helm, cx) = main(cx);
    let launch = start_work(&mut helm, cx, Work::Launch, OpKey::new_launch());
    press(cx, |mark, window, cx| remove::start(2, &mark, window, cx));
    helm.reply(launch, 200, None);
    settle(cx);
    assert_eq!(posted(cx), [about(2)], "the premise");
    open_from_avatar(cx, "host-rail-host-2");
    click(cx, "host-menu-settings");
    assert!(any_open(cx), "the premise: the settings opened");
    assert_eq!(posted(cx), [about(2)], "Settings leaves it");
    keys(cx, "escape");
    assert!(!any_open(cx), "the premise: the settings closed");
    open_from_avatar(cx, "host-rail-host-2");
    click(cx, "host-menu-retry");
    assert_eq!(posted(cx), []);
    click(cx, "hosts-panel-toggle");
    assert_eq!(
        label(cx, "hosts-remove-not-started").as_deref(),
        Some("Remove build-box: didn't start because a session was launching. Try again."),
        "the Retry withdrew the notice without acknowledging the message"
    );
    back_to_sessions(cx);
    click(cx, "hosts-panel-toggle");
    assert!(hosts_panel_shown(cx));
    assert_eq!(label(cx, "hosts-remove-not-started"), None);
}

/// R-1AZV3: a notice that outlives its message sends the user to a row that says nothing.
///
/// Specified: work starting on the host clears the row's message, as a save of its settings does, and the notice goes
/// with it. It also goes when the host leaves the list, and on a reset of the connection to the helm.
#[gpui::test]
fn the_notice_goes_with_its_message(cx: &mut TestAppContext) {
    let (mut helm, cx) = main(cx);
    for way in ["work on the host", "the host's removal", "a reset"] {
        if way == "a reset" {
            // `build-box` has left the list, so this one is about `gpu-1`.
            press(cx, |mark, window, cx| {
                remedies::retry(3, false, mark, window, cx);
            });
            move_on(cx);
            answer(&mut helm, "/api/hosts/3/retry", 404, Some(json!(REFUSED)));
            settle(cx);
            assert_eq!(posted(cx), [about(3)], "the premise: {way}");
        } else {
            refuse_a_retry_after_moving_on(&mut helm, cx);
            assert_eq!(posted(cx), [about(2)], "the premise: {way}");
        }
        match way {
            "work on the host" => {
                for command in helm.commands() {
                    helm.reply(command.id, 200, None);
                }
                settle(cx);
                let work = start_work(&mut helm, cx, Work::AdoptHost, OpKey::host("2"));
                assert_eq!(posted(cx), [], "{way}");
                helm.reply(work, 200, None);
                settle(cx);
            }
            "the host's removal" => {
                let mut left = reference_hosts();
                left.retain(|host| host.id != 2);
                left.push(sandbox());
                helm.push(CollectionChanges {
                    collection: Collection::Hosts,
                    meta: hosts(&left).meta,
                    upsert: Vec::new(),
                    remove: vec![HostView::key(2)],
                });
                settle(cx);
                assert_eq!(posted(cx), [], "{way}");
            }
            _ => {
                helm.break_channel();
                settle(cx);
                assert!(!posted(cx).contains(&about(3)), "{way}");
            }
        }
    }
}

/// R-1AZV3: all hosts share the lines at the top of Hosts about work a launch held back, so a command on one host can
/// take away the line about another, and the notice about that one with it. Remove has a line of its own.
///
/// Specified, during a launch: an Update of `gpu-1` replaces the line about `build-box`'s Uninstall, and the notice
/// changes hosts with it. Remove on `build-box` adds a second notice. Opening Add host clears the shared line and its
/// notice, and leaves Remove's.
#[gpui::test]
fn a_notice_goes_when_another_hosts_command_replaces_its_line(cx: &mut TestAppContext) {
    let (mut helm, cx) = main(cx);
    let _launch = start_work(&mut helm, cx, Work::Launch, OpKey::new_launch());
    press(cx, |mark, window, cx| uninstall::start(2, mark, window, cx));
    assert_eq!(posted(cx), [about(2)]);
    press(cx, |mark, window, cx| update::start(3, mark, window, cx));
    assert_eq!(posted(cx), [about(3)]);
    press(cx, |mark, window, cx| remove::start(2, &mark, window, cx));
    assert_eq!(posted(cx), [about(3), about(2)]);
    click(cx, "host-rail-add");
    assert!(any_open(cx), "the premise: Add host opened");
    assert_eq!(posted(cx), [about(2)]);
}

/// A refusal is never a queued command. MainView can send unrelated housekeeping
/// when switching panels, so check the host routes specifically at each boundary.
fn no_host_command(helm: &mut FakeHelm) {
    for command in helm.commands() {
        assert!(
            !command.path.starts_with("/api/hosts"),
            "unexpected {command:?}"
        );
        helm.reply(command.id, 200, None);
    }
}

/// Inspect the only line while Hosts stays closed. Opening it to read the
/// message would count as seeing it and change what completion should do.
fn hidden_line(cx: &mut VisualTestContext) -> String {
    assert!(!hosts_panel_shown(cx));
    cx.update(|_, cx| {
        let lines = setup::panel_lines(cx);
        assert_eq!(lines.len(), 1);
        lines[0].accessible_name().to_string()
    })
}

/// Hosts can be hidden before either operation replies. Showing the refusal
/// counts through that whole wait, even if the last launch fails.
#[gpui::test]
fn a_seen_refusal_waits_for_the_last_launch(cx: &mut TestAppContext) {
    let (mut helm, cx) = main(cx);
    let launch = start_work(&mut helm, cx, Work::Launch, OpKey::new_launch());
    let restart = start_work(&mut helm, cx, Work::Restart, OpKey::session("a"));
    rerun(2, cx);
    no_host_command(&mut helm);
    assert_eq!(posted(cx), [about(2)]);
    click(cx, "notice-open-host-2");
    let blocked = format!("Re-run build-box: {LAUNCH_IN_FLIGHT}");
    assert_eq!(label(cx, "hosts-setup-not-started"), Some(blocked.clone()));
    back_to_sessions(cx);
    helm.reply(launch, 200, None);
    settle(cx);
    assert!(cx.update(|_, cx| super::launch_in_flight(cx)));
    assert_eq!(posted(cx), []);
    assert_eq!(hidden_line(cx), blocked);
    helm.reply(restart, 409, Some(json!(REFUSED)));
    settle(cx);
    assert!(!cx.update(|_, cx| super::launch_in_flight(cx)));
    assert_eq!(posted(cx), []);
    click(cx, "hosts-panel-toggle");
    assert!(hosts_panel_shown(cx));
    assert_eq!(label(cx, "hosts-setup-not-started"), None);
    no_host_command(&mut helm);
}

/// The only explanation for a press from Sessions must survive until a visit
/// to Hosts. A later launch can't change the explanation back to a live wait.
#[gpui::test]
fn an_unseen_update_waits_for_one_hosts_visit(cx: &mut TestAppContext) {
    let (mut helm, cx) = main(cx);
    for open in ["notice-open-host-2", "hosts-panel-toggle"] {
        let launch = start_work(&mut helm, cx, Work::Launch, OpKey::new_launch());
        press(cx, |mark, window, cx| update::start(2, mark, window, cx));
        no_host_command(&mut helm);
        let sequence = removal_banner(cx, false);
        helm.reply(launch, 200, None);
        settle(cx);
        assert_eq!(removal_banner(cx, false), sequence);
        let later = start_work(&mut helm, cx, Work::Launch, OpKey::new_launch());
        click(cx, open);
        assert!(hosts_panel_shown(cx));
        assert_eq!(posted(cx), []);
        assert_eq!(
            label(cx, "hosts-update-not-started").as_deref(),
            Some("Update build-box: didn't start because a session was launching. Try again.")
        );
        back_to_sessions(cx);
        click(cx, "hosts-panel-toggle");
        assert!(hosts_panel_shown(cx));
        assert_eq!(label(cx, "hosts-update-not-started"), None);
        back_to_sessions(cx);
        helm.reply(later, 200, None);
        settle(cx);
        assert_eq!(posted(cx), []);
        no_host_command(&mut helm);
        settle(cx);
    }
}

/// Update all has a banner of its own. Dismissing it acknowledges the press
/// without hiding why the command is still unavailable during the launch.
#[gpui::test]
fn dismiss_update_all_before_or_after_completion(cx: &mut TestAppContext) {
    let (mut helm, cx) = main(cx);
    for early in [true, false] {
        let launch = start_work(&mut helm, cx, Work::Launch, OpKey::new_launch());
        press(cx, |mark, window, cx| {
            update::start_all(&[2, 3], mark, window, cx)
        });
        assert_eq!(posted(cx), [Notice::UpdateAllNotStarted]);
        no_host_command(&mut helm);
        if !early {
            helm.reply(launch, 200, None);
            settle(cx);
            assert_eq!(posted(cx), [Notice::UpdateAllNotStarted]);
        }
        let expected = if early {
            format!("Update all: {LAUNCH_IN_FLIGHT}")
        } else {
            "Update all: didn't start because a session was launching. Try again.".into()
        };
        assert_eq!(hidden_line(cx), expected);
        click(cx, "notice-dismiss-UpdateAllNotStarted");
        assert_eq!(posted(cx), []);
        assert!(!hosts_panel_shown(cx));
        if early {
            assert_eq!(hidden_line(cx), expected);
            helm.reply(launch, 200, None);
            settle(cx);
        }
        assert_eq!(posted(cx), []);
        click(cx, "hosts-panel-toggle");
        assert!(hosts_panel_shown(cx));
        assert_eq!(label(cx, "hosts-update-not-started"), None);
        back_to_sessions(cx);
        no_host_command(&mut helm);
        settle(cx);
    }
}

/// Remove and Update use separate lines but their notices compare equal.
/// A delayed Dismiss from the first frame must leave the newer post alone.
/// Dismissing the actual replacement acknowledges only its own line.
#[gpui::test]
fn only_the_shown_host_notice_acknowledges_its_line(cx: &mut TestAppContext) {
    let (mut helm, cx) = main(cx);
    let launch = start_work(&mut helm, cx, Work::Launch, OpKey::new_launch());
    press(cx, |mark, window, cx| remove::start(2, &mark, window, cx));
    let first = removal_banner(cx, false);
    let old = posted(cx).pop().unwrap();
    press(cx, |mark, window, cx| update::start(2, mark, window, cx));
    let next = removal_banner(cx, false);
    assert!(next > first);
    cx.update(|_, cx| super::dismiss_notice(first, &old, cx));
    settle(cx);
    assert_eq!(removal_banner(cx, false), next);
    helm.reply(launch, 200, None);
    settle(cx);
    assert_eq!(removal_banner(cx, false), next);
    assert_eq!(
        hidden_line(cx),
        "Update build-box: didn't start because a session was launching. Try again."
    );
    click(cx, "notice-dismiss-host-2");
    assert_eq!(posted(cx), []);
    click(cx, "hosts-panel-toggle");
    assert_eq!(label(cx, "hosts-update-not-started"), None);
    assert_eq!(
        label(cx, "hosts-remove-not-started").as_deref(),
        Some("Remove build-box: didn't start because a session was launching. Try again.")
    );
    no_host_command(&mut helm);
}

/// Reconnecting to the same hosts must not turn the interrupted launch into a
/// completed refusal that can follow the user into the next UI session.
#[gpui::test]
fn a_reset_drops_launch_refusals(cx: &mut TestAppContext) {
    let (mut helm, cx) = main(cx);
    start_work(&mut helm, cx, Work::Launch, OpKey::new_launch());
    rerun(2, cx);
    press(cx, |mark, window, cx| remove::start(3, &mark, window, cx));
    assert_eq!(posted(cx), [about(2), about(3)]);
    no_host_command(&mut helm);
    helm.break_channel();
    settle(cx);
    helm.connect(vec![hosts(&reference_hosts())]);
    settle(cx);
    assert!(cx.update(|_, cx| listed(2, cx).is_some() && listed(3, cx).is_some()));
    assert!(
        !posted(cx)
            .iter()
            .any(|post| post == &about(2) || post == &about(3))
    );
    assert!(
        cx.update(|_, cx| setup::panel_lines(cx).is_empty() && remove::panel_lines(cx).is_empty())
    );
}
