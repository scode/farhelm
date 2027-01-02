//! Tests of the main window as a whole that no one view's tests can make: here, that a window left alone sends the helm
//! nothing, and that a screen reader is told of the notices across its top and of a lost connection to the helm.
//!
//! The windows are the real main view over the helm client's fake ([`test_support::open_main`]), whose command log
//! records every command the window sends on the UI channel.

use std::rc::Rc;
use std::time::Duration;

use farhelm_helm_client::fake::FakeHelm;
use farhelm_proto::ui_channel::{CollectionState, HostStateView};
use gpui::accesskit::Live;
use gpui::{TestAppContext, VisualTestContext};

use crate::host_text::{HostSentence, HostText};
use crate::hosts::HostQuestion;
use crate::hosts::tests::{connected, host, hosts};
use crate::main_view::MainView;
use crate::notices::{
    self, DownloadEnd, DroppedTransfer, EndedDownload, FailedUpload, HostCommand, InterruptedCopy,
    InterruptedUploads, LaunchAction, LaunchNotice, Opening, WaitingLaunch, WaitingReason,
};
use crate::notices::{KeptRecording, Notice, RefusedTabClose, SkippedSessions, SkippedWhy};
use crate::session_list::menu_tests::snapshot;
use crate::session_list::tests::{Fixture, session};
use crate::session_pane::unavailable;
use crate::test_support::{self, MainWindow};

/// The helm's state for one idle case: `rows` listed, the first of them open (none with no rows), and a registry
/// holding only the helm fixture's host 2, every fixture session's host, in `state`.
fn fleet(rows: &[Fixture], state: HostStateView) -> Vec<CollectionState> {
    let rows: Vec<(Fixture, usize)> = rows.iter().cloned().map(|row| (row, 0)).collect();
    let mut fleet = snapshot(&rows, false);
    fleet.push(hosts(&[host(2, "ssh", state)]));
    fleet
}

/// The fixture's host as the helm reports it while it cannot be reached.
fn unreachable() -> HostStateView {
    HostStateView::Unreachable {
        cause: "transport-failure".into(),
        last_error: "ssh: connect to host build-box.invalid port 22: Connection refused".into(),
    }
}

/// Answer what the window sends while it settles as a healthy helm would (each host's trash listing empty and removing
/// nothing, every other command a plain success), since those reads are not polls, as the old spec counted from a mark
/// taken once the page had settled; then let ten minutes pass and assert that nothing more was sent.
fn stays_idle(main: &mut MainWindow, case: &str) {
    for _ in 0..10 {
        for command in main.helm.commands() {
            let body = (command.path == "/api/checkout-trash/list")
                .then(|| crate::trash::tests::listing(&[], false));
            main.helm.reply(command.id, 200, body);
        }
        test_support::settle(main.cx);
    }
    // Stops the animation ticks and nothing else; the test's docstring says why.
    main.cx
        .update(|_, cx| crate::ticker::set_reduced_motion(true, cx));
    test_support::advance(main.cx, Duration::from_secs(10 * 60));
    let sent = main.helm.commands();
    assert!(sent.is_empty(), "{case}: an idle window sent {sent:?}");
}

/// Why this matters: the old app polled the helm in four loops (the listing, the host registry, the open session's
/// detail and a stale session's host read), and the UI channel replaced them all with the helm's pushes (R-59V36). A
/// view that took up re-reading on a timer would bring the polling back unseen, since it still draws correctly. This
/// is the old feed spec's "a healthy feed performs no periodic reads" in its three windows.
///
/// Specified: once a window has settled and what it sent is answered, ten minutes pass and it sends the helm nothing,
/// with no session open (an empty fleet, since a listed session is opened at startup unless it is being deleted), with
/// a session open on a reachable host and its terminal live, and with one open on an unreachable host, showing the
/// unavailable card. Only the UI channel is watched, not a terminal's own stream. Each window gets an app of its own,
/// so each starts fresh.
///
/// The ten minutes run under reduced motion, which stops only the ten-a-second animation redraws (they made the test
/// take minutes); the ticker's deadlines and clocks, what a re-read would ride on, run all the same (`ticker.rs`).
#[gpui::test]
fn an_idle_window_sends_the_helm_nothing(
    no_session: &mut TestAppContext,
    session_open: &mut TestAppContext,
    unreachable_open: &mut TestAppContext,
) {
    let mut main = test_support::open_main(no_session, fleet(&[], connected()));
    stays_idle(&mut main, "no session open");

    let listed = [session("a"), session("b")];
    let mut main = test_support::open_main(session_open, fleet(&listed, connected()));
    main.terminal_live();
    stays_idle(&mut main, "a session open");

    let stale = [session("a").stale(), session("b")];
    let mut main = test_support::open_main(unreachable_open, fleet(&stale, unreachable()));
    assert!(
        main.cx.debug_bounds(unavailable::CARD_ID).is_some(),
        "the premise: the unavailable card shows"
    );
    stays_idle(&mut main, "an unreachable session open");
}

/// The accessibility nodes of the notices' words that are announced, by element id, each with the id it has in the tree
/// the platform gets. That id is what tells a screen reader a new element from the one it already read out.
fn announced_words(cx: &mut VisualTestContext) -> Vec<(String, String)> {
    test_support::redraw(cx);
    test_support::accessibility_tree(cx)
        .iter()
        .filter(|node| !node["aria"]["live"].is_null())
        .filter_map(|node| Some((node["element_id"].as_str()?, node["accesskit_id"].as_str()?)))
        .filter(|(element, _)| element.starts_with("notice-words-"))
        .map(|(element, node)| (element.to_owned(), node.to_owned()))
        .collect()
}

/// Red must still call attention to a refused or unconfirmed open, even when the download itself worked.
#[test]
fn only_a_fully_successful_download_gets_a_neutral_banner() {
    let saved = |opening| DownloadEnd::Saved {
        path: HostText::from_host("notes.txt"),
        opening,
    };
    assert!(saved(None).neutral_banner());
    assert!(saved(Some(Opening::Opened)).neutral_banner());
    for opening in [
        Opening::NotOffered,
        Opening::Unanswered,
        Opening::Refused(HostText::from_host("No app")),
    ] {
        assert!(!saved(Some(opening)).neutral_banner());
    }
    assert!(!DownloadEnd::Failed(HostText::from_host("Not found")).neutral_banner());
}

/// A waiting form whose siblings share a notice. A host-supplied name has to be escaped for both
/// the announcement and the drawn sentence.
fn waiting(kind: LaunchNotice) -> Notice {
    Notice::WaitingLaunch(Rc::new(WaitingLaunch {
        kind,
        form: 1.into(),
        action: if kind == LaunchNotice::ReplacementStarted {
            LaunchAction::Replace
        } else {
            LaunchAction::Start
        },
        reason: WaitingReason::Refused,
        detail: (kind == LaunchNotice::EnvironmentUnknown).then(|| {
            HostText::from_host("The session may have started. Check Hosts before launching again.")
        }),
        name: Some(HostText::from_host("build\u{202e}\u{200b}")),
        more: 2,
    }))
}

/// Opening a question needs a different invitation from diagnosing a failure. A lost reply must
/// never invite a second launch as though the first one definitely failed.
#[test]
fn waiting_notices_explain_the_next_step() {
    use LaunchAction::{Replace, Restart, Start};
    use LaunchNotice::{
        EnvironmentUnknown, MayStillStart, NotStarted, ReplacementStarted, StillWaiting,
    };
    use WaitingReason::{MoreChoices, Question, Refused, Review};

    for (kind, action, reason, named, unnamed, help) in [
        (
            NotStarted,
            Start,
            Refused,
            "“build” didn't start.",
            "Session didn't start.",
            "see why it didn't start",
        ),
        (
            NotStarted,
            Replace,
            Refused,
            "Couldn't replace “build”.",
            "Couldn't replace the session.",
            "couldn't be replaced",
        ),
        (
            NotStarted,
            Restart,
            Refused,
            "There was a problem restarting “build”.",
            "There was a problem restarting the session.",
            "see what happened",
        ),
        (
            NotStarted,
            Start,
            Question,
            "Answer a question before starting “build”.",
            "Answer a question before starting a new session.",
            "answer the question",
        ),
        (
            NotStarted,
            Replace,
            Question,
            "Answer a question before replacing “build”.",
            "Answer a question before replacing the session.",
            "answer the question",
        ),
        (
            NotStarted,
            Restart,
            Question,
            "Answer a question before restarting “build”.",
            "Answer a question before restarting the session.",
            "answer the question",
        ),
        (
            NotStarted,
            Start,
            MoreChoices,
            "Finish choosing settings before starting “build”.",
            "Finish choosing settings before starting a new session.",
            "finish choosing settings",
        ),
        (
            NotStarted,
            Start,
            Review,
            "Review permissions before starting “build”.",
            "Review permissions before starting a new session.",
            "review the permission change",
        ),
        (
            MayStillStart,
            Start,
            Refused,
            "The host didn't confirm that “build” started.",
            "The host didn't confirm that the session started",
            "see what happened",
        ),
        (
            MayStillStart,
            Restart,
            Refused,
            "“build” — The agent may already have restarted.",
            "The agent may already have restarted.",
            "see what happened",
        ),
        (
            MayStillStart,
            Replace,
            Refused,
            "The host didn't confirm that “build” was replaced.",
            "The host didn't confirm that the session was replaced.",
            "see what happened",
        ),
        (
            StillWaiting,
            Start,
            Refused,
            "Farhelm is still waiting for the host to confirm that “build” started.",
            "Farhelm is still waiting for the host to confirm that the session started.",
            "see what happened",
        ),
        (
            StillWaiting,
            Replace,
            Refused,
            "Farhelm is still waiting for the host to confirm that “build” was replaced.",
            "Farhelm is still waiting for the host to confirm that the session was replaced.",
            "see what happened",
        ),
        (
            StillWaiting,
            Restart,
            Refused,
            "Farhelm is still waiting for the host to confirm that “build” restarted.",
            "Farhelm is still waiting for the host to confirm that the session restarted.",
            "see what happened",
        ),
        (
            ReplacementStarted,
            Replace,
            Refused,
            "The new session started, but “build” may still be there.",
            "The new session started, but the old one may still be there.",
            "see what happened",
        ),
        (
            EnvironmentUnknown,
            Start,
            Refused,
            "“build” — The session may have started. Check Hosts",
            "The session may have started. Check Hosts",
            "see what happened",
        ),
    ] {
        for (name, expected) in [(Some(HostText::from_host("build")), named), (None, unnamed)] {
            let launch = WaitingLaunch {
                kind,
                form: 1.into(),
                action,
                reason,
                detail: match (kind, action) {
                    (MayStillStart, Restart) => Some(HostText::from_host(
                        "The agent may already have restarted. Check the session once its host is connected.",
                    )),
                    (EnvironmentUnknown, _) => Some(HostText::from_host(
                        "The session may have started. Check Hosts before deleting anything or launching again.",
                    )),
                    _ => None,
                },
                name,
                more: 0,
            };
            assert!(launch.help().ends_with(help), "{launch:?}");
            let words = Notice::WaitingLaunch(launch.into()).text();
            assert!(words.contains(expected), "{words}");
            let subject = match action {
                Start => "the launch",
                Replace => "Replace",
                Restart => "Restart",
            };
            assert_eq!(
                words.contains(&format!(
                    "If {subject} fails or can't be confirmed, Notifications will say why"
                )),
                kind == StillWaiting,
                "{words}"
            );
            if kind == MayStillStart && action == Restart {
                assert!(
                    words.contains("Check the session once its host is connected."),
                    "{words}"
                );
            } else if matches!(kind, MayStillStart | StillWaiting) {
                assert!(
                    words.contains("Check the session list before trying again"),
                    "{words}"
                );
            }
        }
    }
}

/// Why this matters: a notice may be the only report of what happened while the user was elsewhere, so with a screen reader
/// it is lost unless it is read out by itself (R-AMCX3). What is read out must be only the words: a live setting
/// reaches everything inside its element, so on the banner or the whole notice area it would read out the buttons too.
///
/// Specified: with one notice of every kind that shows as a banner, each one's whole words are announced politely, and
/// they have nothing inside them. Outside them, nothing in the notice area is live, neither the area nor a button.
#[gpui::test]
fn every_window_notice_is_announced_in_its_own_words(cx: &mut TestAppContext) {
    let main = test_support::open_main(cx, fleet(&[], connected()));
    let host = |text: &str| HostText::from_host(text);
    let [kept, ..] = KeptRecording::samples();
    let failed = DownloadEnd::Failed(host("The host went away."));
    // The uploader's sentence has three host values. The banner must escape each exactly once, including
    // for the screen reader.
    let upload = Notice::UploadFailed(Rc::new(FailedUpload::new(
        HostSentence::new("failure")
            .text("Attaching ")
            .host(&host("notes\u{202e}.md"))
            .text(" to ")
            .host(&host("Fix\u{200b} login"))
            .text(" failed: ")
            .host(&host("Denied\u{200b}"))
            .text(" — not uploaded, and no path was inserted"),
    )));
    assert_eq!(
        upload.text().as_ref(),
        "Attaching notes<U+202E>.md to Fix<U+200B> login failed: Denied<U+200B> — not uploaded, and no path was inserted"
    );
    let discard = Notice::discarded_typing(Some(host("Fix\u{200b} login")));
    let untitled = Notice::discarded_typing(None);
    assert_eq!(
        discard.text().as_ref(),
        "Your input for a new terminal tab in Fix<U+200B> login couldn't be sent and was discarded. If that terminal is open, try again there."
    );
    assert_eq!(
        untitled.text().as_ref(),
        "Your input for a new terminal tab couldn't be sent and was discarded. If that terminal is open, try again there."
    );
    let posts = [
        Notice::ConnectionLost,
        Notice::TemplateChoices(
            "Launch sequence — Cleared model because a later template changed the setup.".into(),
        ),
        waiting(LaunchNotice::NotStarted),
        waiting(LaunchNotice::MayStillStart),
        waiting(LaunchNotice::StillWaiting),
        waiting(LaunchNotice::ReplacementStarted),
        waiting(LaunchNotice::EnvironmentUnknown),
        Notice::UpgradeHighlightsOptOutFailed,
        Notice::VoiceInputFailed("Recording stopped.".into()),
        Notice::MicrophoneNotChanged(
            "Couldn’t change the microphone.",
            host("Studio\u{202e} Mic is gone."),
        ),
        Notice::KeptRecording(Rc::new(kept)),
        Notice::TransferDropped(DroppedTransfer::ImportCovered),
        Notice::SessionsSkipped(Rc::new(SkippedSessions::new(
            "Archive",
            2,
            SkippedWhy::NoLongerShown,
        ))),
        Notice::InterruptedUpload(Rc::new(InterruptedUploads::new(
            Some(host("Fix login")),
            vec![host("notes\u{202e}.md")],
            true,
        ))),
        upload,
        Notice::DownloadEnded(Rc::new(EndedDownload::new(
            host("trace.json"),
            None,
            failed,
        ))),
        Notice::CopyInterrupted(Rc::new(InterruptedCopy::new(
            host("notes.txt"),
            Some(host("Review\u{202e} changes")),
            None,
        ))),
        Notice::TabCloseRefused(Rc::new(RefusedTabClose::new(
            None,
            None,
            HostSentence::new("reason").host(&host("Still running.")),
        ))),
        discard,
        untitled,
        Notice::HostSetupNotStarted,
        Notice::HostCommand(Rc::new(HostCommand::new(
            7,
            HostSentence::new("name").host(&host("build\u{202e}box")),
        ))),
        Notice::UpdateAllNotStarted,
        Notice::HostQuestionStays(HostQuestion::Setup),
        Notice::HostQuestionStays(HostQuestion::Remove),
    ];
    let count = posts.len();
    main.cx.update(|_, cx| {
        for notice in posts {
            notices::post(notice, cx);
        }
    });
    let posted = main.cx.update(|_, cx| notices::posted_with_sequence(cx));
    assert_eq!(posted.len(), count, "the premise: they all show");
    for (sequence, notice) in posted {
        if let Notice::TabCloseRefused(_) = &notice {
            assert_eq!(
                notice.text().as_ref(),
                "Problem closing a terminal tab: Still running."
            );
        }
        if let Notice::WaitingLaunch(launch) = &notice {
            assert!(notice.text().contains("build<U+202E><U+200B>"));
            assert!(!notice.text().contains("more waiting"));
            let count = format!("notice-more-{}", launch.kind.id());
            assert_eq!(
                test_support::label(main.cx, &count).as_deref(),
                Some("(+2 more waiting)")
            );
            assert_eq!(test_support::announced(main.cx, &count), None);
        }
        assert_eq!(
            test_support::announced(main.cx, &format!("notice-words-{sequence}")),
            Some((notice.text().to_string(), Live::Polite)),
            "{notice:?}"
        );
    }

    let tree = test_support::accessibility_tree(main.cx);
    let area = tree
        .iter()
        .find(|node| node["element_id"] == "window-notice-banners")
        .expect("the premise: the notice area is exposed");
    let mut left = vec![area];
    let (mut live, mut buttons) = (0, 0);
    while let Some(node) = left.pop() {
        let children = node["children"].as_array().map_or(&[][..], Vec::as_slice);
        if node["aria"]["live"].is_null() {
            buttons += usize::from(node["aria"]["role"] == "Button");
            let child = |id| tree.iter().find(|node| &node["id"] == id);
            left.extend(children.iter().filter_map(child));
        } else {
            live += 1;
            assert!(children.is_empty(), "only words are live: {node}");
        }
    }
    assert_eq!(live, count, "the words and nothing else");
    assert!(
        buttons > count,
        "a Dismiss each, and what some of them offer"
    );
}

/// A second waiting form is news even if it shares a button with an older one. A rename or a
/// count change shouldn't pull the stack away from what the user was reading (R-PNXHJ, R-AMCX3).
#[gpui::test]
fn only_a_new_waiting_form_reveals_the_notice(cx: &mut TestAppContext) {
    let main = test_support::open_main(cx, fleet(&[], connected()));
    let cx = main.cx;
    cx.simulate_accessibility_activation();
    let launch = |name, more| WaitingLaunch {
        kind: LaunchNotice::NotStarted,
        form: 1.into(),
        action: LaunchAction::Restart,
        reason: WaitingReason::Refused,
        detail: None,
        name: Some(HostText::from_host(name)),
        more,
    };
    cx.update(|_, cx| {
        notices::post(Notice::WaitingLaunch(launch("older", 0).into()), cx);
        for i in 0..32 {
            notices::post(
                Notice::InterruptedUpload(Rc::new(InterruptedUploads::new(
                    None,
                    vec![HostText::from_host(format!("report-{i}"))],
                    true,
                ))),
                cx,
            );
        }
    });
    test_support::settle(cx);
    let viewport = test_support::bounds(cx, "window-notice-banners");
    let visible = |cx: &mut VisualTestContext| {
        test_support::frame(cx).iter().any(|node| {
            node.element_id.as_deref() == Some("notice-open-launcher-LaunchNotStarted")
                && node.bounds.top() >= viewport.top()
                && node.bounds.bottom() <= viewport.bottom()
        })
    };
    assert!(
        !visible(cx),
        "the premise: other notices have scrolled it out of sight"
    );
    cx.update(|_, cx| notices::update_if_posted(launch("renamed", 0), cx));
    test_support::settle(cx);
    assert!(!visible(cx), "the rename left the stack alone");
    cx.update(|_, cx| notices::post(Notice::WaitingLaunch(launch("newer", 1).into()), cx));
    test_support::settle(cx);
    assert!(visible(cx));
    let words = announced_words(cx);
    assert_eq!(
        test_support::label(cx, "notice-more-LaunchNotStarted").as_deref(),
        Some("(+1 more waiting)")
    );
    let said = test_support::notice_words(cx).expect("the newest notice");
    assert_eq!(said, "There was a problem restarting “newer”.");
    cx.update(|_, cx| notices::update_if_posted(launch("newer", 0), cx));
    test_support::settle(cx);
    assert_eq!(
        test_support::label(cx, "notice-more-LaunchNotStarted"),
        None
    );
    assert_eq!(
        announced_words(cx),
        words,
        "the live nodes survived the count change"
    );
    assert_eq!(test_support::notice_words(cx), Some(said));
    test_support::click(cx, "notice-dismiss-LaunchNotStarted");
    assert!(cx.update(|_, cx| notices::waiting_launch(cx)).is_none());
    cx.update(|_, cx| notices::update_if_posted(launch("another rename", 0), cx));
    test_support::settle(cx);
    assert!(cx.update(|_, cx| notices::waiting_launch(cx)).is_none());
}

/// Why this matters: a screen reader reads out an element that is new to it. If a redraw or another notice made the
/// words a new element, every notice would be read out again and again. If a second report of the same failure did not,
/// nothing would say that it failed again (R-AMCX3).
///
/// Specified: a redraw and a second notice leave the first one's element as it is. Reporting the first notice again
/// keeps one banner for it, whose words are a new element, and leaves the other's alone. Focus stays on the Dismiss
/// that had it, though its banner moved.
#[gpui::test]
fn a_notice_reported_again_is_announced_again_and_nothing_else_is(cx: &mut TestAppContext) {
    let main = test_support::open_main(cx, fleet(&[], connected()));
    let cx = main.cx;
    let post = |notice: Notice, cx: &mut VisualTestContext| {
        cx.update(|_, cx| notices::post(notice, cx));
        test_support::settle(cx);
    };
    cx.simulate_accessibility_activation();
    post(waiting(LaunchNotice::NotStarted), cx);
    let first = announced_words(cx);
    assert_eq!(first.len(), 1, "the premise: one notice");
    assert_eq!(announced_words(cx), first, "a redraw");

    post(Notice::ConnectionLost, cx);
    let both = announced_words(cx);
    assert_eq!(both.len(), 2, "the premise: two notices");
    assert!(both.contains(&first[0]), "another notice: {both:?}");

    let dismiss = "notice-dismiss-LaunchNotStarted";
    for _ in 0..20 {
        if test_support::focused_id(cx).as_deref() == Some(dismiss) {
            break;
        }
        test_support::keys(cx, "tab");
    }
    assert_eq!(test_support::focused_id(cx).as_deref(), Some(dismiss));
    post(waiting(LaunchNotice::NotStarted), cx);
    let again = announced_words(cx);
    assert_eq!(again.len(), 2, "still one banner each");
    assert!(!again.contains(&first[0]), "the same notice: {again:?}");
    let other = both.iter().find(|words| **words != first[0]).unwrap();
    assert!(again.contains(other), "the other notice: {again:?}");
    assert_eq!(test_support::focused_id(cx).as_deref(), Some(dismiss));
}

/// Why this matters: the notices are taken off screen while the window has no connection, and one of them may be what
/// tells the user that a launch failed.
///
/// Specified: a notice posted before the connection breaks is gone while it is broken. Once the window has reconnected
/// it is drawn and announced, beside the notice about the break itself.
#[gpui::test]
fn a_notice_still_posted_after_a_reconnection_is_announced(cx: &mut TestAppContext) {
    let snapshot = fleet(&[], connected());
    let mut main = test_support::open_main(cx, snapshot.clone());
    main.cx
        .update(|_, cx| notices::post(Notice::UpgradeHighlightsOptOutFailed, cx));
    let before = main.cx.update(|_, cx| notices::posted_with_sequence(cx));
    let words = format!("notice-words-{}", before[0].0);
    let said = Some((
        Notice::UpgradeHighlightsOptOutFailed.text().to_string(),
        Live::Polite,
    ));
    assert_eq!(test_support::announced(main.cx, &words), said);

    main.helm.break_channel();
    test_support::settle(main.cx);
    assert_eq!(test_support::announced(main.cx, &words), None);

    main.helm.connect(snapshot);
    test_support::settle(main.cx);
    assert_eq!(test_support::announced(main.cx, &words), said);
    let posted = main.cx.update(|_, cx| notices::posted_with_sequence(cx));
    assert_eq!(posted.len(), 2, "the premise: the break has its own notice");
    let lost = format!("notice-words-{}", posted[1].0);
    assert_eq!(
        test_support::announced(main.cx, &lost),
        Some((Notice::ConnectionLost.text().to_string(), Live::Polite))
    );
}

/// Why this matters: these screens replace the whole window. Without an announcement someone using a screen reader only
/// notices that nothing they press works any more, and if the words are not exposed either, cannot find out why.
///
/// Specified: in every state without a connection the screen's words are announced politely, from one element whose
/// words change with the state, so each change is read out once and a redraw repeats nothing. Nothing else on the
/// screen is live, Take back and Retry included. Connecting takes the words away.
#[gpui::test]
fn every_connection_screen_is_announced(cx: &mut TestAppContext) {
    let (mut helm, _connection) = test_support::started(cx);
    let (_, cx) = test_support::open_view(cx, MainView::new);
    cx.simulate_accessibility_activation();
    // The words the screen announces, with its element's id in the platform's tree.
    let shown = |cx: &mut VisualTestContext| {
        test_support::settle(cx);
        let said = test_support::announced(cx, "connection-status");
        let tree = test_support::accessibility_tree(cx);
        let live = tree.iter().filter(|node| !node["aria"]["live"].is_null());
        assert_eq!(live.count(), usize::from(said.is_some()), "only the words");
        said.zip(test_support::accessible_node(cx, "connection-status"))
    };
    let (first, node) = shown(cx).unwrap();
    assert_eq!(first, ("Connecting to the helm…".into(), Live::Polite));

    helm.connect(fleet(&[], connected()));
    assert_eq!(shown(cx), None);

    type Enter = fn(&mut FakeHelm);
    let states: [(Enter, &str); 4] = [
        (FakeHelm::break_channel, "Reconnecting to the helm…"),
        (FakeHelm::displace, "Another window took over this helm."),
        (
            FakeHelm::refuse_credential,
            "Couldn't connect — the helm refused this window.",
        ),
        (FakeHelm::end, "The helm stopped."),
    ];
    for (enter, words) in states {
        enter(&mut helm);
        let expected = Some(((words.to_owned(), Live::Polite), node.clone()));
        assert_eq!(shown(cx), expected);
        assert_eq!(shown(cx), expected, "a redraw");
    }
}
