//! Tests of an environment session in the open session's view: the header's Suspend or Resume left of the provider's
//! Stop control, with Stop, Restart and Replace withheld while frozen and Clone and Delete kept, a pending Resume
//! refusing Delete, the header's Suspend asking under its button after the activity read, and every action and the
//! Delete shortcut refused while the environment is being deleted, with the reason in the help and the phase in the
//! details bar; and the suspended card's words, its Resume (or Resume host for an ordinary host) and a refused Resume
//! shown on the card.
//!
//! The window tests run the real main view over the helm client's fake with the session list's environment fixtures
//! (`session_list/environment_tests.rs`): host 2 is the open session's sandbox or container. The card's words are a
//! pure function ([`Notice::of`]), tested without a window. The header's control is `session-header-environment`; the
//! card's Resume `session-unavailable-resume` and its refusal `session-unavailable-resume-failure`.

use farhelm_helm_client::Method;
use farhelm_proto::ui_channel::{HostStateView, SessionRow};
use farhelm_proto::{LifecycleDirection, SessionStatus};
use gpui::TestAppContext;
use serde_json::json;

use super::details::{AGE_ID, DELETING_ID};
use super::header::{Action, ENVIRONMENT_ID};
use super::unavailable::{
    DETAIL_ID, EXPLANATION_ID, HEADING_ID, Notice, RESUME_FAILURE_ID, RESUME_ID, notice,
};
use crate::actions::DELETE_SESSION_CHORD;
use crate::host_text::HostText;
use crate::local_time::Zone;
use crate::operations::{OpKey, Work};
use crate::session as ui_session;
use crate::session_list::environment_tests::{
    Provider, changing, connected, deleting, environment_host, idle, listing, one, open, pending,
    push_host, registry, suspended_at,
};
use crate::session_list::host_rail::tests::hover_help;
use crate::session_list::menu_tests::{any_layer, drawn, label_of};
use crate::session_list::status::HostLookup;
use crate::session_list::tests::{collections, listing as sessions, selected, session};
use crate::test_support::{self, frame};

/// The left edge of the element drawn under `id`.
fn left(cx: &mut gpui::VisualTestContext, id: &str) -> f32 {
    let node = frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("{id} is drawn"));
    f32::from(node.bounds.origin.x)
}

// ---- The header ----------------------------------------------------------------------------------------------------

/// The host has no other activity to warn about. Stopping the selected agent still needs
/// consent. Only after that answer may the header send the combined action and show its spinner.
#[gpui::test]
fn tabless_stop_and_suspend_asks_about_its_own_work(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let running = session("a").status(json!({"state": "running"}));
    let (mut fake, cx) = open(cx, &[(running.clone(), 0)], false, &host);
    pending(&mut fake);
    let stop = Action::Stop.id();
    assert_eq!(label_of(cx, stop).as_deref(), Some("Stop and suspend"));
    test_support::click(cx, stop);
    let (read, _) = one(&mut fake, Method::Get, "/api/sessions?host=2");
    fake.reply(read, 200, Some(listing(&[running], false)));
    test_support::settle(cx);
    assert!(drawn(cx, "prompt-confirm"));
    assert!(pending(&mut fake).is_empty());
    test_support::click(cx, "prompt-confirm");
    let (_, body) = one(&mut fake, Method::Post, "/api/sessions/a/stop-and-suspend");
    assert_eq!(
        body,
        json!({"refuse_if_tabs_open": true, "refuse_if_agent_running": false, "refuse_if_working": false})
    );
    assert_eq!(label_of(cx, stop).as_deref(), Some("Stopping…"));
    assert_eq!(label_of(cx, ENVIRONMENT_ID).as_deref(), Some("Suspend"));
}

/// A sandbox keeps Suspend immediately left of Stop and suspend. While suspended, Resume
/// replaces Suspend and the supervisor actions stay disabled. Pending Resume also excludes
/// competing actions until the host reconnects.
#[gpui::test]
fn the_header_suspends_and_resumes_beside_stop(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(idle("a"), 0)], false, &host);
    pending(&mut fake);
    let (control, stop) = (ENVIRONMENT_ID, Action::Stop.id());
    assert_eq!(label_of(cx, control).as_deref(), Some("Suspend"));
    assert!(
        left(cx, control) < left(cx, stop),
        "Suspend is left of Stop"
    );
    assert_eq!(
        hover_help(cx, "session-header-environment").as_deref(),
        Some(
            "Freeze the sandbox; its processes continue on Resume. Only snapshot storage bills while suspended."
        )
    );
    assert_eq!(
        hover_help(cx, "session-header-stop").as_deref(),
        Some(
            "Stop this session's agent, then suspend the whole sandbox. Other sessions freeze until Resume.\n\n\
             This action can stop background jobs even after the agent or shell exits.\n\n\
             If a tmux server first started in a session or one of its tabs, stopping that session \
             can end the server and work you started in it from another login."
        )
    );

    push_host(
        &mut fake,
        &environment_host(Provider::Sandbox, suspended_at(0)),
        cx,
    );
    assert_eq!(label_of(cx, control).as_deref(), Some("Resume"));
    assert_eq!(
        hover_help(cx, "session-header-environment").as_deref(),
        Some("Resume this sandbox and continue its running processes")
    );
    for frozen in [
        "session-header-stop",
        "session-header-restart",
        "session-header-replace",
    ] {
        test_support::click(cx, frozen);
        assert!(!any_layer(cx), "{frozen} opens nothing while suspended");
    }
    assert!(pending(&mut fake).is_empty(), "nothing was sent");
    test_support::click(cx, "session-header-delete");
    assert!(drawn(cx, "prompt"), "Delete stays while suspended");
    test_support::click(cx, "prompt-cancel");

    test_support::click(cx, "session-header-environment");
    let (resume, _) = one(&mut fake, Method::Post, "/api/hosts/2/resume");
    assert!(!any_layer(cx), "Resume never asks");
    let in_flight = |cx: &mut gpui::VisualTestContext, key: OpKey| {
        cx.update(|_, cx| {
            ui_session::current_operations(cx)
                .and_then(|operations| operations.read(cx).in_flight(&key))
        })
    };
    assert_eq!(
        in_flight(cx, OpKey::session("a")),
        Some(Work::Resume),
        "the session's own request, as the old per-session claim"
    );
    assert_eq!(label_of(cx, control).as_deref(), Some("Resuming…"));
    assert!(
        crate::session_list::tests::painted(&frame(cx))
            .iter()
            .any(|text| text == "Resume"),
        "the label keeps its width"
    );
    let competing = |cx: &mut gpui::VisualTestContext, why: &str| {
        for action in ["session-header-delete", "session-header-clone"] {
            test_support::click(cx, action);
            assert!(!any_layer(cx), "{action} opens nothing {why}");
        }
    };
    competing(cx, "while the Resume is pending");
    fake.reply(
        resume,
        504,
        Some(json!(
            "resuming the host did not finish within 20 seconds; it carries on"
        )),
    );
    test_support::settle(cx);
    push_host(
        &mut fake,
        &environment_host(Provider::Sandbox, changing(LifecycleDirection::Resuming)),
        cx,
    );
    competing(cx, "while the provider is still resuming");
    push_host(
        &mut fake,
        &environment_host(Provider::Sandbox, connected()),
        cx,
    );
    assert_eq!(label_of(cx, control).as_deref(), Some("Suspend"));
    test_support::click(cx, "session-header-delete");
    assert!(drawn(cx, "prompt"), "Delete asks again");
}

/// A delayed activity reply must not hang a Suspend confirmation under the next session's Suspend control. The session
/// it was for says that the check finished, since nothing else would tell the user that their press did nothing
/// (R-97RYH).
#[gpui::test]
fn a_suspend_question_waiting_on_activity_does_not_follow_the_selection(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Container, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 0), (session("b"), 0)], false, &host);
    pending(&mut fake);
    assert_eq!(selected(cx).as_deref(), Some("a"));
    test_support::click(cx, ENVIRONMENT_ID);
    let (read, _) = one(&mut fake, Method::Get, "/api/sessions?host=2");
    cx.update(|_, cx| crate::session_list::selection::open_automatically("b", cx));
    test_support::settle(cx);
    assert_eq!(selected(cx).as_deref(), Some("b"));
    assert_eq!(label_of(cx, ENVIRONMENT_ID).as_deref(), Some("Suspend"));

    fake.reply(
        read,
        200,
        Some(listing(&[session("a"), session("b")], false)),
    );
    test_support::settle(cx);
    assert!(!any_layer(cx), "the reply belonged to a's header");
    assert!(pending(&mut fake).is_empty(), "the reply sent no Suspend");
    assert_eq!(
        label_of(cx, "session-outcome-a").as_deref(),
        Some("Suspend: Session check finished in the background. Choose Suspend again to confirm.")
    );
    assert_eq!(label_of(cx, "session-outcome-b"), None);
}

/// The header warns about a container host reboot before the user presses Suspend. It shares the row menu's
/// activity read and question, here under its own button. Specified:
/// with running a open on a connected container, the header's Suspend reads `GET /api/sessions?host=2`, whose answer
/// lists running a, so it asks "Suspend container?" with Cancel's help "Keep the container running"; the
/// answer sends `POST /api/hosts/2/suspend`; with the host pushed suspending, the control is named "Suspending…" and is
/// unavailable (a click reads nothing).
#[gpui::test]
fn the_headers_suspend_asks_after_its_read(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Container, connected());
    let (mut fake, cx) = open(cx, &[(session("a"), 0)], false, &host);
    pending(&mut fake);
    // An idle container can pause without a question. The reboot warning must be on the control itself.
    assert_eq!(
        hover_help(cx, "session-header-environment").as_deref(),
        Some(
            "Pausing frees CPU but keeps memory in use. Paused processes continue on Resume. \
             If the container host reboots, they stop, but saved files survive."
        )
    );
    test_support::click(cx, "session-header-environment");
    let (read, _) = one(&mut fake, Method::Get, "/api/sessions?host=2");
    fake.reply(read, 200, Some(listing(&[session("a")], false)));
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, "prompt").as_deref(),
        Some("Suspend container?")
    );
    assert_eq!(
        hover_help(cx, "prompt-cancel").as_deref(),
        Some("Keep the container running")
    );
    test_support::click(cx, "prompt-confirm");
    let (suspend, _) = one(&mut fake, Method::Post, "/api/hosts/2/suspend");
    fake.reply(suspend, 200, Some(json!({})));
    test_support::settle(cx);

    push_host(
        &mut fake,
        &environment_host(
            Provider::Container,
            changing(LifecycleDirection::Suspending),
        ),
        cx,
    );
    assert_eq!(label_of(cx, ENVIRONMENT_ID).as_deref(), Some("Suspending…"));
    test_support::click(cx, "session-header-environment");
    assert!(
        pending(&mut fake).is_empty(),
        "a changing environment offers nothing"
    );
}

/// A menu opened before a provider transition must honor the live phase. This catches a stale Replace with action
/// entering the launcher while another surface is already suspending the host.
#[gpui::test]
fn a_caret_menu_opened_before_suspending_opens_no_launcher(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, connected());
    let (mut fake, cx) = open(cx, &[(idle("a"), 0)], false, &host);
    pending(&mut fake);
    test_support::click(cx, "session-header-replace-options");
    assert!(
        drawn(cx, "session-header-replace-options-menu"),
        "the premise: the menu is open"
    );
    push_host(
        &mut fake,
        &environment_host(Provider::Sandbox, changing(LifecycleDirection::Suspending)),
        cx,
    );
    test_support::click(cx, "session-header-replace-options-with");
    assert!(
        !crate::session_list::tests::launcher_drawn(cx),
        "no launcher while another surface suspends the environment"
    );
}

/// Plain Replace still needs the running supervisor. Its edited form can be opened and can then wake the host
/// once the user accepts its source warning.
#[gpui::test]
fn the_suspended_replacement_caret_offers_the_launcher(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, suspended_at(0));
    let (mut fake, cx) = open(cx, &[(idle("a"), 0)], false, &host);
    pending(&mut fake);
    test_support::click(cx, "session-header-replace");
    assert!(!any_layer(cx), "plain Replace remains disabled");
    test_support::click(cx, "session-header-replace-options");
    assert!(drawn(cx, "session-header-replace-options-menu"));
    test_support::click(cx, "session-header-replace-options-plain");
    assert!(
        drawn(cx, "session-header-replace-options-menu"),
        "plain action left its menu open"
    );
    test_support::click(cx, "session-header-replace-options-with");
    assert!(crate::session_list::tests::launcher_drawn(cx));
    assert!(
        pending(&mut fake).is_empty(),
        "opening the launcher sends no lifecycle command"
    );
}

/// R-4S0RT: a session whose environment is being deleted has its actions unavailable, Delete and
/// Clone included, and the old header's disabled Stop, Clone and Delete said why in their tooltips, while its details
/// bar showed the host's phase in the age's place. The Delete shortcut is the header's Delete, so it must refuse too, or
/// it would send the helm a Delete it can only refuse. Specified: with idle a open on a container whose deletion failed,
/// the hover help of Stop, Clone and Delete is "Deleting this session's container failed, so its actions are
/// unavailable. Open Hosts to retry deleting it."; the details bar draws "Delete failed" with the same help and
/// no age; a click on Suspend, Stop, Restart, Replace, either caret, Clone or Delete, and the Delete shortcut, opens
/// nothing and sends nothing; once the host is connected, the age is back and the Delete shortcut and the header's
/// Delete each ask.
#[gpui::test]
fn every_header_action_is_refused_while_the_environment_is_being_deleted(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Container, deleting(Some("podman rm failed")));
    let (mut fake, cx) = open(cx, &[(idle("a"), 0)], false, &host);
    // Such a session is never opened automatically (R-6B2BH), but the user can still open it.
    test_support::click(cx, "session-row-a");
    pending(&mut fake);
    let reason = "Deleting this session's container failed, so its actions are unavailable. Open Hosts to retry \
                  deleting it.";
    for action in [
        "session-header-stop",
        "session-header-clone",
        "session-header-delete",
    ] {
        assert_eq!(
            hover_help(cx, action).as_deref(),
            Some(reason),
            "{action} says why"
        );
    }
    assert_eq!(label_of(cx, DELETING_ID).as_deref(), Some("Delete failed"));
    assert_eq!(hover_help(cx, DELETING_ID).as_deref(), Some(reason));
    assert!(!drawn(cx, AGE_ID), "the phase takes the age's place");

    for control in [
        ENVIRONMENT_ID,
        "session-header-stop",
        "session-header-restart",
        "session-header-replace",
        "session-header-restart-options",
        "session-header-replace-options",
        "session-header-clone",
        "session-header-delete",
    ] {
        test_support::click(cx, control);
        assert!(!any_layer(cx), "{control} opens nothing");
        assert!(
            !crate::session_list::tests::launcher_drawn(cx),
            "{control} opens no launcher"
        );
    }
    test_support::keys(cx, DELETE_SESSION_CHORD);
    assert!(!any_layer(cx), "the Delete shortcut asks nothing");
    let sent: Vec<_> = fake
        .commands()
        .into_iter()
        .map(|command| (command.method, command.path))
        .collect();
    assert_eq!(sent, [], "nothing was sent");

    push_host(
        &mut fake,
        &environment_host(Provider::Container, connected()),
        cx,
    );
    assert!(drawn(cx, AGE_ID), "the age is back");
    test_support::keys(cx, DELETE_SESSION_CHORD);
    assert!(drawn(cx, "prompt"), "the Delete shortcut asks again");
    test_support::click(cx, "prompt-cancel");
    test_support::click(cx, "session-header-delete");
    assert!(drawn(cx, "prompt"), "Delete asks again");
}

// ---- The unavailable card ------------------------------------------------------------------------------------------

/// Several environments can share the label in the list. Use it to explain the
/// outage, but keep the exact machine in diagnostics and the helm's update advice.
#[test]
fn unavailable_environment_names_the_recipe_and_troubleshoots_the_exact_host() {
    for (provider, label, alias) in [
        (Provider::Sandbox, "dev sandbox", None),
        (
            Provider::Container,
            "dev container on Build machine",
            Some("buildbox"),
        ),
    ] {
        let resource = "farhelm-sess-a12f";
        let exact = alias.unwrap_or(resource);
        let card = |state| {
            let mut host = environment_host(provider, state);
            host.environment.as_mut().unwrap().name = resource.into();
            host.alias = alias.map(str::to_owned);
            host.name = exact.into();
            let row = session("a").host(2).host_name(exact).stale();
            let store = collections(vec![sessions(&["a"], &[row]), registry(&host)]);
            Notice::of(store.get::<SessionRow>("a").unwrap(), &store, Zone::UTC)
        };
        let offline = card(HostStateView::Unreachable {
            cause: "transport-failure".into(),
            last_error: "connection refused".into(),
        });
        assert!(
            offline
                .explanation
                .accessible_name()
                .starts_with(&format!("{label} isn't responding."))
        );
        assert_eq!(
            offline.detail.unwrap().accessible_name().as_ref(),
            format!("{exact}: connection refused")
        );

        let advice = format!("Update {exact} to this helm's build.");
        let skew = card(HostStateView::VersionSkew {
            peer_protocol: 7,
            peer_build: "0.39.0".into(),
            our_protocol: 8,
            our_build: "0.40.0".into(),
            remediation: advice.clone(),
            other_manager: None,
        });
        assert_eq!(skew.explanation.accessible_name().as_ref(), advice);
        assert!(
            skew.detail
                .unwrap()
                .accessible_name()
                .starts_with(&format!("{exact}: Host runs Farhelm "))
        );

        // A suspension already has a provider-specific explanation. Its detail
        // starts directly with the suspension history, even for a container.
        let suspended = card(suspended_at(0));
        assert!(
            suspended
                .detail
                .unwrap()
                .accessible_name()
                .starts_with("Farhelm noticed the suspension at ")
        );
    }
}

/// A stale session can remain visible while its environment is being deleted. Its card must say why it is unavailable.
#[gpui::test]
fn a_cached_session_card_explains_deletion_in_progress(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Container, deleting(None));
    let (_fake, cx) = open(cx, &[(session("a").stale(), 0)], false, &host);
    // Such a session is never opened automatically (R-6B2BH), but the user can still open it.
    test_support::click(cx, "session-row-a");
    assert_eq!(
        label_of(cx, EXPLANATION_ID).as_deref(),
        Some("This session's container is being deleted, so its actions are unavailable.")
    );
}

/// After a failed deletion the card says where the user can try again. Retry is in Hosts (R-4S0RT) and not on the card, so
/// the card must not tell the user to choose it here. Its heading says that the deletion failed, not that the host is being
/// deleted, which would contradict the sentence below it, and its diagnostics give the provider's reason. Checked for both
/// kinds of environment, each named by its own word.
#[gpui::test]
fn a_cached_session_card_sends_a_failed_deletion_to_hosts(cx: &mut TestAppContext) {
    for (provider, place) in [
        (Provider::Sandbox, "sandbox"),
        (Provider::Container, "container"),
    ] {
        let host = environment_host(provider, deleting(Some("the provider refused")));
        let (_fake, cx) = open(cx, &[(session("a").stale(), 0)], false, &host);
        // Such a session is never opened automatically (R-6B2BH), but the user can still open it.
        test_support::click(cx, "session-row-a");
        let expected = format!(
            "Deleting this session's {place} failed, so its actions are unavailable. Open Hosts to retry deleting it."
        );
        assert_eq!(label_of(cx, EXPLANATION_ID), Some(expected));
        assert_eq!(
            label_of(cx, HEADING_ID).as_deref(),
            Some("Session unavailable — delete failed")
        );
        assert_eq!(
            label_of(cx, DETAIL_ID).as_deref(),
            Some("buildbox: Failed to delete this host: the provider refused")
        );
    }
}

/// A suspended session keeps a stale row. Its card must explain the remaining storage cost and offer Resume
/// (R-N6RSX). For an observed suspension, show when Farhelm noticed it. A refused Resume belongs on the card
/// under the explanation and must not appear a second time above the terminal. Dismissing
/// it there clears the same refusal on the row without starting another Resume.
#[gpui::test]
fn the_suspended_card_says_so_and_resumes(cx: &mut TestAppContext) {
    let host = environment_host(Provider::Sandbox, suspended_at(0));
    let shell = crate::session_list::environment_tests::bash_session("a").stale();
    let (mut fake, cx) = open(cx, &[(shell, 0)], false, &host);
    pending(&mut fake);
    assert_eq!(
        label_of(cx, HEADING_ID).as_deref(),
        Some("Session suspended")
    );
    assert_eq!(
        label_of(cx, EXPLANATION_ID).as_deref(),
        Some(
            "This session's sandbox is suspended. Its processes are preserved and continue when you resume it. \
             Only snapshot storage bills while suspended."
        )
    );
    assert!(
        label_of(cx, DETAIL_ID)
            .is_some_and(|detail| detail.starts_with("Farhelm noticed the suspension at ")),
        "{:?}",
        label_of(cx, DETAIL_ID)
    );
    assert_eq!(label_of(cx, RESUME_ID).as_deref(), Some("Resume"));
    test_support::click(cx, RESUME_ID);
    let (resume, _) = one(&mut fake, Method::Post, "/api/hosts/2/resume");
    fake.reply(resume, 409, Some(json!("Tensorlake refused the resume")));
    test_support::settle(cx);
    assert_eq!(
        label_of(cx, RESUME_FAILURE_ID).as_deref(),
        Some("Resume: Tensorlake refused the resume")
    );
    assert!(
        !drawn(cx, "session-header-outcome-a"),
        "shown once, on the card"
    );
    assert!(label_of(cx, "session-outcome-a").is_some());
    test_support::click(cx, "session-unavailable-dismiss-a");
    assert_eq!(label_of(cx, RESUME_FAILURE_ID), None);
    assert_eq!(label_of(cx, "session-outcome-a"), None);
    assert!(drawn(cx, RESUME_ID));
    assert!(pending(&mut fake).is_empty());
}

/// The card's words per host (the old `unavailable_notice` and `stale_session_notice`'s `resume_host`): only a
/// session's own suspended environment is "Session suspended", a stopped container is never called suspended, and an
/// ordinary host's card offers Resume host. Specified: an ordinary suspended host keeps "Session unavailable — host
/// suspended" and offers a Resume of host 2 with no provider, whose help promises that running processes continue; for
/// a stopped one the help says only that the host starts again, since its processes are gone; a stopped container reads
/// "Session unavailable — host stopped" and offers Resume as an action. Only after startup begins does it read "Session
/// unavailable — starting host" with "Starting the container again. Running sessions will come back exited (or
/// interrupted if the host rebooted), and you can use Restart to resume their conversations." (R-XNR62's two cases, not
/// the old card's "return as interrupted") and offers none; a suspended sandbox's Tensorlake failure leads its
/// diagnostics. A paused container warns that a reboot ends programs but preserves saved files.
#[test]
fn the_cards_words_and_resume_follow_the_host() {
    let words = |host| {
        let notice: Notice = notice(
            Some(&HostText::from_host("buildbox")),
            &SessionStatus::Running,
            HostLookup::Known(&host),
            None,
            |_| None,
            Zone::UTC,
        );
        (
            notice.heading(),
            notice.explanation.accessible_name().to_string(),
            notice
                .detail
                .map(|detail| detail.accessible_name().to_string()),
            notice
                .resume
                .map(|offer| (offer.host, offer.environment.is_some(), offer.help())),
        )
    };
    let ordinary = crate::hosts::tests::host(2, "ssh", suspended_at(0));
    let (heading, _, _, resume) = words(ordinary);
    assert_eq!(heading, "Session unavailable — host suspended");
    let resumes = "Resume this host and continue its running processes";
    assert_eq!(resume, Some((2, false, resumes)), "Resume host");

    // The warning belongs on the paused card while the user can still avoid losing work to a reboot.
    let (heading, explanation, _, _) =
        words(environment_host(Provider::Container, suspended_at(0)));
    assert_eq!(heading, "Session suspended");
    assert_eq!(
        explanation,
        "This container is suspended and still uses memory. Its processes continue when you resume it. \
         If the container host reboots, they stop, but saved files survive."
    );

    let stopped = HostStateView::Stopped { start_failed: None };
    let ordinary = crate::hosts::tests::host(2, "podman", stopped.clone());
    assert_eq!(words(ordinary).3, Some((2, false, "Start this host again")));

    let (heading, _, _, resume) = words(environment_host(Provider::Container, stopped));
    assert_eq!(heading, "Session unavailable — host stopped");
    let starts = "Start this container again. Previously running sessions will show as exited \
                  (or interrupted if the host rebooted). Use Restart where available to resume a conversation.";
    assert_eq!(resume, Some((2, true, starts)));

    let starting = HostStateView::EnvironmentChanging {
        starting: true,
        direction: LifecycleDirection::Resuming,
        requested_at: Some(0),
        observed_at: None,
    };
    let (heading, explanation, _, resume) = words(environment_host(Provider::Container, starting));
    assert_eq!(heading, "Session unavailable — starting host");
    assert_eq!(
        explanation,
        "Starting the container again. Running sessions will come back exited (or interrupted if the host rebooted), \
         and you can use Restart to resume their conversations."
    );
    assert_eq!(resume, None);

    let failed = HostStateView::Suspended {
        observed_at: 0,
        suspended_by_farhelm_at: None,
        suspend_cause: farhelm_proto::SuspendCause::Unknown,
        resume_failed: Some("quota".into()),
    };
    let (heading, _, detail, _) = words(environment_host(Provider::Sandbox, failed));
    assert_eq!(heading, "Session suspended");
    assert!(
        detail.as_deref().is_some_and(
            |detail| detail.starts_with("Tensorlake could not resume the sandbox: quota. ")
        ),
        "{detail:?}"
    );
}
