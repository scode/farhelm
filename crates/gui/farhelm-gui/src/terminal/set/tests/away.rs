//! What happens to early typing when the opening tab can't report a discard itself (R-8E0C9).
//! Check the original streams too. A new set on return can hide input sent to the previous one.

use super::*;

const DISCARDED_IN_A: &str = "Your input for a new terminal tab in a couldn't be sent and was discarded. If that terminal is open, try again there.";

/// Include an Enter so a stray redirect to the prompt editor would submit a prompt.
fn type_ahead(window: &mut Window<'_>, hidden: bool) -> u64 {
    let request = window.start_opening();
    assert_opening_focused(window);
    keys(window.cx, "s e c r e t enter");
    if hidden {
        click(window.cx, AGENT_TAB_ID);
        assert!(!drawn(window.cx, "terminal-opening"));
    }
    assert!(notice_texts(window).is_empty());
    request
}

/// Even an attempt that the stream would drop counts. There should be nothing to send.
#[track_caller]
fn assert_no_input(window: &Window<'_>) {
    let streams = window.opened.borrow().len();
    for index in 0..streams {
        assert!(!window.typed_into(index), "input on stream {index}");
    }
}

/// A submitted prompt keeps the entire set alive. An idle conversation keeps only the chat,
/// and leaving a terminal agent drops both the agent and shell streams. In all three cases
/// the notice is due on departure, even when the open hasn't answered. Returning restores
/// only the tab the user saw, with none of the input.
#[gpui::test]
fn switching_sessions_discards_early_typing(cx: &mut TestAppContext) {
    #[derive(Clone, Copy)]
    enum Agent {
        Terminal,
        Idle,
        Submitted,
    }
    for agent in [Agent::Terminal, Agent::Idle, Agent::Submitted] {
        for (listed, hidden) in [(false, false), (false, true), (true, false), (true, true)] {
            let mut app = cx.new_app();
            let (mut window, agents, submitted) = match agent {
                Agent::Terminal => {
                    let mut window = open(&mut app, snapshot(&[]));
                    window.go_live(window.stream_of(None), "agent");
                    (window, None, None)
                }
                Agent::Idle => {
                    let (mut window, agents) = open_direct(&mut app, &[]);
                    attach_direct(&mut window, &agents, 0);
                    (window, Some(agents), None)
                }
                Agent::Submitted => {
                    let (window, agents, view) = sent_while_starting(&mut app);
                    (window, Some(agents), Some(view))
                }
            };
            let old = window.set().downgrade();
            let request = type_ahead(&mut window, false);
            let list_and_reply = |window: &mut Window<'_>| {
                if agents.is_some() {
                    push_direct_tabs(window, &["t1"]);
                } else {
                    window.push_tabs(&["t1"]);
                }
                window.reply_open(request, "t1");
            };
            if listed {
                list_and_reply(&mut window);
                assert_eq!(
                    window.phase(window.stream_of(Some("t1"))),
                    FakePhase::Attaching
                );
            }
            if hidden {
                click(window.cx, AGENT_TAB_ID);
            }
            assert_eq!(drawn(window.cx, "terminal-opening"), !hidden);
            assert!(notice_texts(&mut window).is_empty());
            let first = window.opened.borrow().len();
            click(window.cx, "session-row-b");
            settle(window.cx);
            assert_eq!(selected(window.cx).as_deref(), Some("b"));
            assert_eq!(old.upgrade().is_some(), submitted.is_some());
            assert_eq!(notice_texts(&mut window), [DISCARDED_IN_A]);
            assert_eq!(window.opened.borrow()[first].1.session, "b");
            window.go_live(first, "other");
            if !listed {
                list_and_reply(&mut window);
            }
            // Let a protected set actually receive the replay while the user is elsewhere.
            if let Some(view) = &submitted {
                assert!(still_holds(&mut window, view));
                if listed {
                    window.go_live(window.stream_of(Some("t1")), "shell");
                }
            }
            click(window.cx, "session-row-a");
            settle(window.cx);
            assert_eq!(selected(window.cx).as_deref(), Some("a"));
            if submitted.is_none() || !listed {
                let shell = window.reopened_stream(first, Some("t1"));
                window.go_live(shell, "shell");
            }
            assert_eq!(
                window.chosen().as_deref(),
                (listed && !hidden).then_some("t1")
            );
            assert!(!drawn(window.cx, "terminal-opening"));
            assert_eq!(notice_texts(&mut window), [DISCARDED_IN_A]);
            assert_no_input(&window);
            if let Some(agents) = agents {
                assert!(sent_prompts(&agents, 0).is_empty());
            }
        }
    }
}

/// Leaving before the host lists the tab preserves the previous choice. Even
/// a successful reply doesn't put an unseen shell on screen when we return.
#[gpui::test]
fn leaving_an_empty_opening_before_listing_keeps_the_previous_shell(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&["t1"]));
    window.go_live(window.stream_of(Some("t1")), "first");
    click(window.cx, T1_TAB);
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    let request = window.start_opening();
    window.reply_open(request, "t2");
    assert_opening_focused(&mut window);
    click(window.cx, "session-row-b");
    settle(window.cx);
    assert_eq!(selected(window.cx).as_deref(), Some("b"));
    window.push_tabs(&["t1", "t2"]);
    let first = window.opened.borrow().len();
    click(window.cx, "session-row-a");
    settle(window.cx);
    for id in ["t1", "t2"] {
        window.go_live(window.reopened_stream(first, Some(id)), "shell");
    }
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    assert!(!drawn(window.cx, "terminal-opening"));
    assert!(notice_texts(&mut window).is_empty());
    assert_no_input(&window);
}

/// When the session disappears there is no row left to look up. The notice must
/// still identify the session as it was when the user opened the tab.
#[gpui::test]
fn a_deleted_session_reports_its_discarded_typing(cx: &mut TestAppContext) {
    for hidden in [false, true] {
        let mut app = cx.new_app();
        let mut state = snapshot(&[]);
        state[0].entries[0].value["title"] = json!("Fix login");
        let mut window = open(&mut app, state);
        window.go_live(window.stream_of(None), "agent");
        type_ahead(&mut window, hidden);
        window.helm.push(CollectionChanges {
            collection: Collection::Sessions,
            meta: listing_meta(&["b"], 1, false),
            upsert: Vec::new(),
            remove: vec!["a".into()],
        });
        settle(window.cx);
        assert!(!drawn(window.cx, "session-row-a"));
        assert_eq!(
            notice_texts(&mut window),
            [
                "Your input for a new terminal tab in Fix login couldn't be sent and was discarded. If that terminal is open, try again there."
            ]
        );
        assert_no_input(&window);
    }
}

/// The unavailable card can go away again. While it covers a selected opening,
/// leave the explanation there. Moving on before it clears would lose that
/// explanation, so report it then. A background tab needs the notice at once.
#[gpui::test]
fn leaving_while_unavailable_reports_the_covered_discard(cx: &mut TestAppContext) {
    for hidden in [false, true] {
        let mut app = cx.new_app();
        let mut window = open(&mut app, snapshot(&[]));
        window.go_live(window.stream_of(None), "agent");
        let request = type_ahead(&mut window, hidden);
        window.push_row(session("a").stale().entry());
        assert!(drawn(window.cx, "session-unavailable"));
        assert_eq!(notice_texts(&mut window).len(), usize::from(hidden));
        click(window.cx, "session-row-b");
        settle(window.cx);
        assert_eq!(selected(window.cx).as_deref(), Some("b"));
        assert_eq!(notice_texts(&mut window), [DISCARDED_IN_A]);
        window.push_tabs(&["t1"]);
        window.reply_open(request, "t1");
        click(window.cx, "session-row-a");
        settle(window.cx);
        window.go_live(window.stream_of(Some("t1")), "shell");
        assert_no_input(&window);
        assert_eq!(notice_texts(&mut window), [DISCARDED_IN_A]);
    }
}

/// With no shells the recovery card takes over the whole pane. Even a late
/// success can't deliver what was waiting, or explain its loss on that tab.
#[gpui::test]
fn the_recovery_card_reports_only_what_was_held(cx: &mut TestAppContext) {
    for (typed, hidden) in [(true, false), (true, true), (false, false)] {
        let mut app = cx.new_app();
        let mut window = open(&mut app, snapshot(&[]));
        window.go_live(window.stream_of(None), "agent");
        let request = if typed {
            type_ahead(&mut window, hidden)
        } else {
            window.start_opening()
        };
        window.push_missing(&[]);
        assert!(drawn(window.cx, CARD));
        assert!(!drawn(window.cx, "terminal-opening"));
        let expected = if typed { vec![DISCARDED_IN_A] } else { vec![] };
        assert_eq!(notice_texts(&mut window), expected);
        window.push_missing(&["t1"]);
        window.reply_open(request, "t1");
        window.go_live(window.stream_of(Some("t1")), "shell");
        assert_no_input(&window);
        assert_eq!(notice_texts(&mut window), expected);
    }
}

/// A reset or a takeover ends all waits silently. A new connection restores
/// the shown tab, but must never send a command from the old connection.
#[gpui::test]
fn early_typing_ends_silently_with_the_connection(cx: &mut TestAppContext) {
    for (displaced, hidden) in [(false, false), (false, true), (true, false), (true, true)] {
        let mut app = cx.new_app();
        let mut window = open(&mut app, snapshot(&[]));
        window.go_live(window.stream_of(None), "agent");
        let request = type_ahead(&mut window, hidden);
        window.push_tabs(&["t1"]);
        window.reply_open(request, "t1");
        let shell = window.stream_of(Some("t1"));
        assert_eq!(window.phase(shell), FakePhase::Attaching);
        assert_eq!(window.remembered().as_deref(), (!hidden).then_some("t1"));
        if displaced {
            window.helm.displace();
        } else {
            window.helm.break_channel();
        }
        settle(window.cx);
        assert_eq!(window.phase(shell), FakePhase::Closed);
        assert!(notice_texts(&mut window).is_empty());
        if !displaced {
            let first = window.opened.borrow().len();
            window.helm.connect(snapshot(&["t1"]));
            settle(window.cx);
            window.go_live(window.reopened_stream(first, Some("t1")), "shell");
            assert_eq!(window.chosen().as_deref(), (!hidden).then_some("t1"));
            assert!(!drawn(window.cx, "terminal-opening"));
            assert_eq!(
                window.cx.update(|_, cx| notices::posted(cx)),
                [Notice::ConnectionLost]
            );
        }
        assert_no_input(&window);
    }
}

/// A single Stop can discard commands for several tabs of the same session.
/// Both notices must survive a reset with their own Dismiss, even when the words match.
#[gpui::test]
fn discarded_typing_posts_one_notice_per_tab(cx: &mut TestAppContext) {
    let mut state = skipping(&[]);
    state.push(crate::session_list::menu_tests::plain_hosts());
    let mut window = open(cx, state);
    window.go_live(window.stream_of(None), "agent");
    let mut tabs = Vec::new();
    for id in ["t1", "t2"] {
        let request = type_ahead(&mut window, true);
        tabs.push(id);
        window.push_tabs(&tabs);
        window.reply_open(request, id);
        assert_eq!(
            window.phase(window.stream_of(Some(id))),
            FakePhase::Attaching
        );
    }
    assert!(notice_texts(&mut window).is_empty());
    assert!(test_support::terminal_focused(window.cx));
    click(window.cx, "session-header-stop");
    let stop = window
        .helm
        .commands()
        .into_iter()
        .find(|command| command.path == "/api/sessions/a/stop")
        .expect("Stop went out without a question");
    let posted = window.cx.update(|_, cx| notices::posted(cx));
    let [Notice::TypingDiscarded(one), Notice::TypingDiscarded(two)] = posted.as_slice() else {
        panic!("expected two discards, got {posted:?}");
    };
    assert_ne!(one.key(), two.key());
    assert_eq!(notice_texts(&mut window), [DISCARDED_IN_A, DISCARDED_IN_A]);
    for id in tabs {
        window.go_live(window.stream_of(Some(id)), "shell");
    }
    assert_no_input(&window);
    window.helm.reply(stop.id, 200, Some(json!({})));
    settle(window.cx);
    window.helm.break_channel();
    settle(window.cx);
    assert_eq!(window.cx.update(|_, cx| notices::posted(cx)), posted);
    window.helm.connect(snapshot(&[]));
    settle(window.cx);
    for (index, key) in [one.key(), two.key()].into_iter().enumerate() {
        let dismiss = format!("notice-dismiss-discarded-typing-{key}").leak();
        click(window.cx, dismiss);
        let remaining = window.cx.update(|_, cx| notices::posted(cx));
        assert_eq!(remaining.len(), 2 - index);
        assert!(remaining.contains(&Notice::ConnectionLost));
        assert!(!remaining.contains(&posted[index]));
    }
}
