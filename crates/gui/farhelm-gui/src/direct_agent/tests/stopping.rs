//! Escape as the way to an idle agent, and what the activity line says while the agent doesn't stop (R-ATSYP).
//!
//! `/clear` refuses a busy agent, so there must be no state that repeated presses of Escape can't leave. The tests with
//! a table go through all of them with every kind of draft. The older tests of single stops, take-backs and held keys
//! are with the rest of the view's.

use farhelm_proto::direct_agent::{
    DirectAgentOutput as Event, PendingChange, PendingKind, PermissionOutcome, QuestionOutcome,
};
use farhelm_proto::ui_channel::{Collection, CollectionChanges};

use super::super::view::ACTIVITY_SAID_ID;
use super::super::view::question_dock::{DOCK_ACT_ID, DOCK_ID, IDLE_AFTER, STOP_TURN_ID};
use super::questions::{ANSWER_ID, MINIMIZE_ID, drink, settled};
use super::*;

/// The ID the change in these tests goes unanswered under.
const CHANGE: u64 = 5;

/// `Pending` for that change, as delivered.
fn give_up() -> (DirectAgentInput, bool) {
    let target = StopTarget::Pending { id: CHANGE };
    (DirectAgentInput::Stop { target }, true)
}

/// `Request` for permission request `r1`, as delivered.
fn refuse_request() -> (DirectAgentInput, bool) {
    let target = StopTarget::Request {
        request_id: "r1".into(),
    };
    (DirectAgentInput::Stop { target }, true)
}

/// The host waits for `kind`, or for nothing.
fn pending(kind: Option<PendingKind>) -> Event {
    Event::PendingChanged {
        pending: kind.map(|kind| PendingChange { id: CHANGE, kind }),
    }
}

/// A step of a `/clear` that can't be given up, which the host waits for under `id`.
fn clear_step(id: u64) -> PendingChange {
    PendingChange {
        id,
        kind: PendingKind::Clear {
            can_give_up: false,
            named: true,
        },
    }
}

/// `snapshot` of a host that waits for [`clear_step`] `id`.
fn waiting_for(id: u64, snapshot: Event) -> Event {
    let Event::Snapshot(mut snapshot) = snapshot else {
        panic!("waiting_for() takes a snapshot");
    };
    snapshot.pending = Some(clear_step(id));
    Event::Snapshot(snapshot)
}

fn idle_snapshot() -> Event {
    snapshot(Vec::new(), None, Vec::new())
}

fn withdrawn() -> Event {
    Event::PermissionResolved {
        resolved_at_ms: None,
        request_id: "r1".into(),
        outcome: PermissionOutcome::Cancelled,
    }
}

impl Harness<'_> {
    /// The activity line in words, without its glyph, which steps while the line moves, and without the marks that only
    /// steer drawing.
    fn says(&mut self) -> String {
        let painted: String = self
            .activity_painted()
            .chars()
            .filter(|mark| !matches!(mark, '\u{2066}'..='\u{2069}'))
            .collect();
        match painted.split_once(' ') {
            Some((_, words)) => words.to_owned(),
            None => painted,
        }
    }

    /// What the activity line has a screen reader told of, if anything. It must never interrupt.
    fn announces(&mut self) -> Option<String> {
        let (words, live) = test_support::announced(self.cx, ACTIVITY_SAID_ID)?;
        assert_eq!(live, gpui::accesskit::Live::Polite);
        Some(words)
    }

    /// The helm pushes session `s1` with this restart offer.
    pub(super) fn offer_restart(&mut self, offer: &str) {
        let mut listed = direct_sessions();
        listed.entries[0].value["restart_offer"] = serde_json::json!(offer);
        self.helm.push(CollectionChanges {
            collection: Collection::Sessions,
            meta: listed.meta,
            upsert: listed.entries,
            remove: Vec::new(),
        });
        settle(self.cx);
    }
}

// ---- Every state leads to idle -------------------------------------------------------------------------------------

/// What the user has in the message box when they press Escape.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Draft {
    None,
    Text,
    Chip,
    Upload,
}

/// What stands between the user and an idle agent, besides an open turn.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Waits {
    Nothing,
    Prompt,
    Form { open: bool, prompt: bool },
    Permission,
    Setting,
    Clear,
}

/// Why: R-ATSYP, R-QHC43. `/clear` does nothing on a busy agent, so the user has to be able to get it idle with the
/// keyboard alone. A state in which Escape does nothing would leave them with Restart, and a draft that Escape cleared
/// on the way would be lost.
///
/// Spec: with each thing that can wait, with and without an open turn where the host allows both, Escape is pressed
/// until the agent is idle, and the host answers each press as it does. An open form goes first, then a waiting prompt
/// is taken back, and then the open turn is stopped, which withdraws its request or form. With no turn the request is
/// refused or the unanswered change given up. Each press does exactly one of these, and held repeats after it do
/// nothing. `draft` stays as it was, except that a prompt taken back goes into an empty box. The press after the last
/// sends nothing.
fn escape_reaches_idle(cx: &mut TestAppContext, draft: Draft) {
    // A form always belongs to an open turn, and the host reports an unanswered change only with none open.
    let cases = [
        (Waits::Nothing, true),
        (Waits::Nothing, false),
        (Waits::Prompt, true),
        (Waits::Prompt, false),
        (
            Waits::Form {
                open: true,
                prompt: false,
            },
            true,
        ),
        (
            Waits::Form {
                open: true,
                prompt: true,
            },
            true,
        ),
        (
            Waits::Form {
                open: false,
                prompt: false,
            },
            true,
        ),
        (
            Waits::Form {
                open: false,
                prompt: true,
            },
            true,
        ),
        (Waits::Permission, true),
        (Waits::Permission, false),
        (Waits::Setting, false),
        (Waits::Clear, false),
    ];
    for (waits, turn) in cases {
        let case = format!("{waits:?}, turn: {turn}");
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        let queued = matches!(waits, Waits::Prompt | Waits::Form { prompt: true, .. });
        h.attach(holding(
            snapshot(Vec::new(), turn_one().filter(|_| turn), Vec::new()),
            if queued { &["queued"] } else { &[] },
        ));
        h.choose();
        match draft {
            Draft::None => {}
            Draft::Text => h.type_in("my draft"),
            Draft::Chip => h.attach_file(real_file(), "/srv/up/Cargo.toml"),
            Draft::Upload => h.drop_file(&real_file()),
        }
        match waits {
            Waits::Nothing | Waits::Prompt => {}
            Waits::Form { open, .. } => {
                advance(h.cx, IDLE_AFTER);
                h.send(Event::QuestionRequested(drink("q1")));
                h.present();
                if h.has_element(DOCK_ID) != open {
                    let control = if open { ANSWER_ID } else { MINIMIZE_ID };
                    h.click_control(control);
                }
                assert_eq!(h.has_element(DOCK_ID), open, "{case}: the premise");
            }
            Waits::Permission => h.send(Event::PermissionRequested(three_way_ask("r1", None))),
            Waits::Setting => h.send(pending(Some(PendingKind::Settings))),
            Waits::Clear => h.send(pending(Some(PendingKind::Clear {
                can_give_up: true,
                named: false,
            }))),
        }
        if matches!(waits, Waits::Setting | Waits::Clear) {
            h.present();
            advance(h.cx, Duration::from_secs(1));
        }
        let box_holds = |h: &mut Harness<'_>| {
            h.read(|view, cx| {
                (
                    view.draft(cx).unwrap_or_default(),
                    view.chips().len(),
                    view.attachments().read(cx).outstanding(),
                )
            })
        };
        let mut kept = match draft {
            Draft::None => (String::new(), 0, 0),
            Draft::Text => ("my draft".to_owned(), 0, 0),
            Draft::Chip => (String::new(), 1, 0),
            Draft::Upload => (String::new(), 0, 1),
        };
        assert!(h.sent().is_empty(), "{case}: the premise");

        let press = |h: &mut Harness<'_>, expected: &[(DirectAgentInput, bool)], step: &str| {
            press_shown(h.cx, "escape", false);
            assert_eq!(h.sent(), expected, "{case}: {step}");
            press_shown(h.cx, "escape", true);
            assert!(h.sent().is_empty(), "{case}: a repeat after {step}");
            test_support::release(h.cx, "escape");
        };
        if let Waits::Form { open: true, .. } = waits {
            press(&mut h, &[], "the form goes");
            assert!(!h.has_element(DOCK_ID), "{case}: the form is still open");
            assert!(h.editor_focused(), "{case}");
            assert_eq!(box_holds(&mut h), kept, "{case}");
        }
        if queued {
            press(&mut h, &[retract(1)], "the prompt is taken back");
            h.send(retracted(&[], 1, 1));
            h.present();
            if draft == Draft::None {
                kept.0 = "queued".into();
            }
            assert_eq!(box_holds(&mut h), kept, "{case}");
        }
        if turn {
            press(&mut h, &[stop(1)], "the turn is stopped");
            match waits {
                Waits::Form { .. } => {
                    h.send(settled(&drink("q1"), QuestionOutcome::Cancelled));
                }
                Waits::Permission => h.send(withdrawn()),
                Waits::Nothing | Waits::Prompt | Waits::Setting | Waits::Clear => {}
            }
            h.send(turn_one_done());
        } else {
            match waits {
                Waits::Permission => {
                    press(&mut h, &[refuse_request()], "the request is refused");
                    h.send(withdrawn());
                }
                Waits::Setting | Waits::Clear => {
                    press(&mut h, &[give_up()], "the change is given up");
                    h.send(pending(None));
                }
                Waits::Nothing | Waits::Prompt | Waits::Form { .. } => {}
            }
        }
        h.present();
        assert!(h.idles(), "{case}: {:?}", h.activity_painted());
        press(&mut h, &[], "nothing is left to stop");
        assert_eq!(box_holds(&mut h), kept, "{case}");
        app.quit();
    }
}

/// [`escape_reaches_idle`] from an empty message box.
#[gpui::test]
fn escape_reaches_idle_with_nothing_typed(cx: &mut TestAppContext) {
    escape_reaches_idle(cx, Draft::None);
}

/// [`escape_reaches_idle`] over text.
#[gpui::test]
fn escape_reaches_idle_over_a_typed_draft(cx: &mut TestAppContext) {
    escape_reaches_idle(cx, Draft::Text);
}

/// [`escape_reaches_idle`] over an attachment.
#[gpui::test]
fn escape_reaches_idle_over_a_chip(cx: &mut TestAppContext) {
    escape_reaches_idle(cx, Draft::Chip);
}

/// [`escape_reaches_idle`] over a file still going up.
#[gpui::test]
fn escape_reaches_idle_during_an_upload(cx: &mut TestAppContext) {
    escape_reaches_idle(cx, Draft::Upload);
}

/// Why: R-REG31. Someone who taps Escape twice to be sure the command menu is gone must not stop the agent with the
/// second tap. While a draft still held Escape back that couldn't happen, since the menu is open only over one.
///
/// Spec: during a turn, `/mo` opens the menu and Escape closes it. Another Escape within half a second sends nothing,
/// and one after that stops the turn. `/mo` stays throughout.
#[gpui::test]
fn a_second_escape_right_after_the_command_menu_stops_nothing(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        settings(),
    ));
    h.choose();
    h.type_in("/mo");
    assert!(h.menu_open(), "the premise");
    keys(h.cx, "escape");
    assert!(!h.menu_open());
    keys(h.cx, "escape");
    advance(h.cx, Duration::from_millis(500));
    keys(h.cx, "escape");
    assert!(h.sent().is_empty(), "within half a second");
    advance(h.cx, Duration::from_millis(1));
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [stop(1)]);
    assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/mo"));
}

/// Why: R-N40W8, R-TS3VJ. Escape refuses a request at once, without the guard an answer waits for, so only what was on
/// screen may count. A request that came while the key traveled was never read.
///
/// Spec: with an idle agent on screen, a permission request comes and Escape beats the frame that shows it. Nothing is
/// sent and the request still waits. Escape right after that frame refuses it.
#[gpui::test]
fn escape_leaves_a_request_that_was_not_on_screen_yet(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.present();
    h.send(Event::PermissionRequested(three_way_ask("r1", None)));
    // Raw input: the press beats the frame that shows the request.
    h.cx.simulate_keystrokes("escape");
    settle(h.cx);
    assert!(h.sent().is_empty());
    assert!(h.read(|view, _| view.transcript().ask().is_some()));
    test_support::release(h.cx, "escape");
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [refuse_request()], "no guard for a refusal");
}

/// The frame behind an approval card can name a request the user has never seen (R-WSGMQ, R-N40W8).
/// Dismissing the last card must leave Escape harmless until the first uncovered presentation, even if
/// the key repeats across it.
#[gpui::test]
fn escape_waits_for_the_first_uncovered_request_frame(cx: &mut TestAppContext) {
    use crate::approvals::region_tests::waiting;
    let mut h = harness_with(cx, vec![waiting(&[])]);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.approvals(&["first", "second"], &[]);
    let ask = three_way_ask("r1", None);
    h.send(Event::PermissionRequested(ask.clone()));
    h.present();
    assert!(h.read(|view, _| view.rendered_request() == Some(&ask)));
    h.approvals(&["second"], &["first"]);
    keys(h.cx, "escape");
    assert!(h.sent().is_empty(), "one card still waits");
    h.approvals(&[], &["second"]);
    assert!(h.editor_focused());
    let _tip = h.show_tooltip();
    assert!(h.tooltip_shown());
    // Leave the covered frame on screen until after the key goes down.
    test_support::press(h.cx, "escape", false);
    assert!(h.sent().is_empty());
    assert!(h.tooltip_shown(), "the editor consumed the blocked press");
    assert!(h.read(|view, _| view.transcript().ask() == Some(&ask)));
    h.present();
    press_shown(h.cx, "escape", true);
    assert!(
        h.sent().is_empty(),
        "holding Escape cannot refuse the request"
    );
    test_support::release(h.cx, "escape");
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [refuse_request()]);
}

/// A request ID alone doesn't say which question the user saw. Both a changed action under that ID and
/// a new connection with the same action require another presentation before Escape can refuse it.
#[gpui::test]
fn escape_needs_a_fresh_frame_for_a_reused_request_id(cx: &mut TestAppContext) {
    for reconnect in [false, true] {
        let mut h = harness(cx);
        let mut ask = three_way_ask("r1", None);
        h.attach(snapshot(Vec::new(), None, vec![ask.clone()]));
        h.choose();
        h.present();
        assert!(h.read(|view, _| view.rendered_request() == Some(&ask)));
        if reconnect {
            reattach_undrawn(&mut h, snapshot(Vec::new(), None, vec![ask.clone()]));
            h.choose();
        } else {
            // No intervening empty frame to invalidate the old stop target.
            ask.title = "Run make clean".into();
            let view = h.view.clone();
            h.cx.update(|_, cx| {
                view.update(cx, |view, cx| {
                    view.deliver_batch_now(
                        vec![withdrawn(), Event::PermissionRequested(ask.clone())],
                        cx,
                    );
                });
            });
            settle(h.cx);
        }
        assert!(h.editor_focused());
        assert!(h.read(|view, _| view.is_live() && view.transcript().ask() == Some(&ask)));
        test_support::press(h.cx, "escape", false);
        assert!(
            h.sent().is_empty(),
            "before presentation, reconnect={reconnect}"
        );
        assert!(h.read(|view, _| view.transcript().ask() == Some(&ask)));
        test_support::release(h.cx, "escape");
        keys(h.cx, "escape");
        assert_eq!(h.sent(), [refuse_request()], "reconnect={reconnect}");
    }
}

/// Clearing the draft guards answer shortcuts again, but the request never left the screen.
/// Escape must still refuse it before the next frame.
#[gpui::test]
fn clearing_the_draft_keeps_the_visible_escape_target(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, vec![three_way_ask("r1", None)]));
    h.choose();
    h.type_in("my draft");
    h.present();
    assert!(h.editor_focused());
    assert!(h.read(|view, _| view.rendered_request().is_some()));
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some("my draft".into()));
    keys(h.cx, "ctrl-c");
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some(String::new()));
    assert!(h.sent().is_empty());
    test_support::press(h.cx, "escape", false);
    assert_eq!(h.sent(), [refuse_request()]);
}

/// Why: R-WSGMQ. While an agent approval card waits, the chat's own request can be behind it, so a key meant for the
/// card must not refuse a request that the user may not see. Escape needs no guard here, so nothing else would hold it
/// back.
///
/// Spec: an approval card invalidates even the presentation remembered across a draft clear. Escape sends
/// nothing until the request reappears. With a turn open behind a card,
/// Escape still stops the turn, since the user must always be able to stop a running agent (R-ATSYP).
#[gpui::test]
fn escape_leaves_a_request_behind_an_approval_card(cx: &mut TestAppContext) {
    use crate::approvals::region_tests::waiting;
    let mut h = harness_with(cx, vec![waiting(&[])]);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.send(Event::PermissionRequested(three_way_ask("r1", None)));
    h.type_in("my draft");
    h.present();
    assert!(h.read(|view, _| view.rendered_request().is_some()));
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some("my draft".into()));
    keys(h.cx, "ctrl-c");
    h.present();
    assert_eq!(h.read(|view, cx| view.draft(cx)), Some(String::new()));
    h.approvals(&["card"], &[]);
    h.present();
    keys(h.cx, "escape");
    assert!(h.sent().is_empty(), "a card waits");
    assert!(h.read(|view, _| view.transcript().ask().is_some()));
    h.approvals(&[], &["card"]);
    assert!(h.editor_focused());
    test_support::press(h.cx, "escape", false);
    assert!(
        h.sent().is_empty(),
        "the card invalidated the earlier presentation"
    );
    test_support::release(h.cx, "escape");
    h.present();
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [refuse_request()]);
    h.send(withdrawn());
    h.send(Event::TurnStarted {
        turn: 1,
        started_at_ms: 1,
    });
    h.send(Event::PermissionRequested(three_way_ask("r1", None)));
    h.approvals(&["card"], &[]);
    h.present();
    keys(h.cx, "escape");
    assert_eq!(
        h.sent(),
        [stop(1)],
        "a card doesn't hold back a turn's stop"
    );
}

/// Why: R-DBDAA. Ctrl+C is the key that clears a draft and interrupts a turn. It must not become a second way to refuse
/// a request or to give up a change, which nobody would expect of it.
///
/// Spec: with no turn open, Ctrl+C in an empty box sends nothing over a waiting permission request or over a change
/// that the line shows as unanswered.
#[gpui::test]
fn ctrl_c_stops_only_turns(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.send(Event::PermissionRequested(three_way_ask("r1", None)));
    keys(h.cx, "ctrl-c");
    assert!(h.sent().is_empty(), "over a request");
    h.send(withdrawn());
    h.send(pending(Some(PendingKind::Settings)));
    h.present();
    advance(h.cx, Duration::from_secs(1));
    assert_eq!(h.says(), "Waiting for the agent to confirm a setting");
    keys(h.cx, "ctrl-c");
    assert!(h.sent().is_empty(), "over a change");
}

/// Why: R-ATSYP, R-X7RG1. The buttons beside a form's line can have the keyboard, and Escape there used to reach
/// nothing, so a user who tabbed to one had no way to stop the agent.
///
/// Spec: with focus on Minimize, Escape puts the open form away and focus goes to the editor. With focus on Stop turn
/// beside the form put away, held repeats do nothing, a fresh Escape takes back the waiting prompt, and the next one
/// stops the turn.
#[gpui::test]
fn escape_works_from_the_buttons_beside_a_forms_line(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(holding(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        &["queued"],
    ));
    h.choose();
    advance(h.cx, IDLE_AFTER);
    h.send(Event::QuestionRequested(drink("q1")));
    h.present();
    assert!(h.has_element(DOCK_ID), "the premise: the form opened");
    h.tab_to(MINIMIZE_ID);
    press_shown(h.cx, "escape", false);
    test_support::release(h.cx, "escape");
    assert!(!h.has_element(DOCK_ID));
    assert!(h.editor_focused());
    assert!(h.sent().is_empty());

    h.tab_to(STOP_TURN_ID);
    press_shown(h.cx, "escape", true);
    assert!(h.sent().is_empty(), "a held repeat");
    test_support::release(h.cx, "escape");
    press_shown(h.cx, "escape", false);
    test_support::release(h.cx, "escape");
    assert_eq!(h.sent(), [retract(1)]);
    h.send(retracted(&[], 1, 1));
    h.tab_to(STOP_TURN_ID);
    press_shown(h.cx, "escape", false);
    assert_eq!(h.sent(), [stop(1)]);
    assert!(h.control(DOCK_ACT_ID).is_none(), "the form was not touched");
}

// ---- What the line says of a stop ----------------------------------------------------------------------------------

/// Why: R-ATSYP, R-3XDE5. An agent can ignore a stop, and without a word about it the user presses Escape at a turn
/// that never ends. The line has to say that it didn't work, and name something that does.
///
/// Spec: five seconds into a turn with a permission request, Escape makes the line say `Stopping` with the turn's time,
/// ahead of the request. More presses and a host's refusal of the stop change nothing. Nine seconds after the first
/// press it still says so. At ten it says that the turn still runs and that Restart ends it, and, when the session
/// stops offering Restart, that Stop does. A screen reader is told of each of these politely, by the status alone, since
/// the turn's time would be read out at every tick. The turn's end leaves an idle agent, and the next turn reads as
/// working and is not announced.
#[gpui::test]
fn a_turn_that_does_not_stop_says_so_and_names_the_way_out(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let now = h.pin_timing();
    h.attach(snapshot(
        Vec::new(),
        Some(ActiveTurn {
            turn: 1,
            started_at_ms: now - 5_000,
            uncertain: false,
        }),
        Vec::new(),
    ));
    h.choose();
    h.send(Event::PermissionRequested(three_way_ask("r1", None)));
    keys(h.cx, "escape");
    assert_eq!(h.says(), "Stopping · 5s");
    assert_eq!(h.announces(), Some("Stopping".into()));
    assert!(h.animates(), "it moves while the agent is stopping");
    h.notice(NoticeKind::Warning);
    advance(h.cx, Duration::from_secs(4));
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [stop(1), stop(1)]);
    advance(h.cx, Duration::from_secs(5));
    assert_eq!(h.says(), "Stopping · 14s");
    advance(h.cx, Duration::from_secs(1));
    assert_eq!(h.says(), "Still running · Restart ends it · 15s");
    assert!(!h.animates(), "and stands still once the user has to act");
    assert_eq!(
        h.exposed(ACTIVITY_LINE_ID),
        Some((
            Some(gpui::Role::Label),
            Some("Turn 1 · Still running · Restart ends it".into())
        ))
    );
    assert_eq!(
        h.announces(),
        Some("Still running · Restart ends it".into())
    );
    h.offer_restart("no_resume_command");
    assert_eq!(h.says(), "Still running · Stop ends it · 15s");
    assert_eq!(h.announces(), Some("Still running · Stop ends it".into()));
    h.send(withdrawn());
    h.send(turn_one_done());
    assert!(h.idles());
    h.send(Event::TurnStarted {
        turn: 2,
        started_at_ms: now + 15_000,
    });
    assert_eq!(h.says(), "Working (0s)");
    assert_eq!(h.announces(), None, "ordinary work is not announced");
}

/// Why: R-AMCX3. Stopping a turn withdraws its form, and the buttons beside the line go with it. A screen reader takes
/// the same words on a new node for news, so the user would hear every such stop twice.
///
/// Spec: Escape stops a turn whose form was put away, and `Stopping` is announced. The host withdraws the form while the
/// turn still runs. The buttons go, and the announced words stay on the same node.
#[gpui::test]
fn a_withdrawn_form_does_not_repeat_the_announcement(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
    h.choose();
    advance(h.cx, IDLE_AFTER);
    h.send(Event::QuestionRequested(drink("q1")));
    h.present();
    assert!(h.has_element(DOCK_ID), "the premise: the form opened");
    for _ in 0..2 {
        press_shown(h.cx, "escape", false);
        test_support::release(h.cx, "escape");
    }
    assert_eq!(h.sent(), [stop(1)]);
    assert!(h.has_element(STOP_TURN_ID), "the premise: the buttons");
    assert_eq!(h.announces(), Some("Stopping".into()));
    let node = test_support::accessible_node(h.cx, ACTIVITY_SAID_ID);
    h.send(settled(&drink("q1"), QuestionOutcome::Withdrawn));
    assert!(!h.has_element(STOP_TURN_ID), "the premise: they went");
    assert_eq!(h.announces(), Some("Stopping".into()));
    assert_eq!(test_support::accessible_node(h.cx, ACTIVITY_SAID_ID), node);
}

/// A stop right after a send names the prompt, even during startup. The ten seconds must count from the
/// press, however long it takes the view to learn the turn number.
///
/// Spec: an idle agent gets `go`, or a starting one its first prompt, and Escape follows at once. The line says
/// `Stopping` before the turn starts and after. Ten seconds after the press it says that the turn still runs, although
/// the turn started four seconds later.
#[gpui::test]
fn a_stop_before_the_turn_starts_counts_from_the_press(cx: &mut TestAppContext) {
    for launch in [false, true] {
        let mut app = cx.new_app();
        let mut h = if launch {
            starting_agent(&mut app)
        } else {
            let mut h = harness(&mut app);
            h.attach(snapshot(Vec::new(), None, Vec::new()));
            h.choose();
            h
        };
        let now = h.pin_timing();
        if launch {
            h.send(user_prompt("go"));
        } else {
            h.submit("go");
            assert_eq!(h.sent(), [send_prompt("go")]);
        }
        keys(h.cx, "escape");
        assert_eq!(h.says(), "Stopping", "launch: {launch}");
        advance(h.cx, Duration::from_secs(4));
        if !launch {
            h.send_ours(user_prompt("go"));
        }
        h.send(Event::TurnStarted {
            turn: 1,
            started_at_ms: now + 4_000,
        });
        let expected = if launch {
            stop_prompt(&their_id("go").unwrap(), None)
        } else {
            take_back_if_waiting()
        };
        assert_eq!(h.sent(), [expected], "launch: {launch}");
        advance(h.cx, Duration::from_secs(5));
        assert_eq!(h.says(), "Stopping · 5s", "launch: {launch}");
        advance(h.cx, Duration::from_secs(1));
        assert_eq!(
            h.says(),
            "Still running · Restart ends it · 6s",
            "launch: {launch}"
        );
        app.quit();
    }
}

/// Why: R-ACCKR, R-ATSYP. Prompts that waited together open one turn, and the user can press Escape on the newest of
/// them while it is still on its way, before seeing that another went with it. The stop goes out by that prompt's ID. If
/// the view looked only at the row right above the turn's start, it would lose the turn the stop is for, say that the
/// agent works, and send a second stop on the next press.
///
/// Spec: Escape right after `mine` names it. The host echoes `mine` and then another sender's `theirs`, and starts turn
/// 1 for both. The line keeps saying `Stopping` with the time from the press, and another Escape sends nothing.
#[gpui::test]
fn a_stop_of_any_prompt_in_a_group_follows_their_turn(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    let now = h.pin_timing();
    h.submit("mine");
    assert_eq!(h.sent(), [send_prompt("mine")]);
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [take_back_if_waiting()]);
    advance(h.cx, Duration::from_secs(4));
    h.send_ours(user_prompt("mine"));
    assert_eq!(h.says(), "Stopping · 4s");
    h.send(user_prompt("theirs"));
    assert_eq!(
        h.says(),
        "Stopping · 4s",
        "the other prompt's row came between"
    );
    h.send(Event::TurnStarted {
        turn: 1,
        started_at_ms: now + 4_000,
    });
    advance(h.cx, Duration::from_secs(1));
    assert_eq!(h.says(), "Stopping · 5s");
    keys(h.cx, "escape");
    assert!(h.sent().is_empty(), "the turn was asked to stop already");
}

/// Why: R-SCPF4, R-ATSYP. A turn of unknown age shows no time, so nothing else on the line keeps the clock. Under
/// reduced motion there isn't even a spinner. The view has to hold the clock itself, or the line would say `Stopping`
/// until something else happened to redraw it.
///
/// Spec: with such a turn and reduced motion, Escape makes the view hold the seconds clock. The line says `Stopping`,
/// and ten seconds later that the turn still runs, drawn without any other event. Then the clock is let go.
#[gpui::test]
fn an_undated_turns_line_changes_by_itself(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let now = h.pin_timing();
    h.cx.update(|_, cx| crate::ticker::set_reduced_motion(true, cx));
    h.attach(snapshot(
        Vec::new(),
        Some(ActiveTurn {
            turn: 1,
            started_at_ms: now - 5_000,
            uncertain: true,
        }),
        Vec::new(),
    ));
    h.choose();
    h.present();
    assert_eq!(h.clock_handles(), (0, 0), "the premise");
    keys(h.cx, "escape");
    h.present();
    assert_eq!(h.clock_handles(), (1, 0));
    assert_eq!(h.says(), "Stopping");
    for second in 1..=10 {
        h.cx.update(|_, cx| crate::render_count::reset(cx));
        advance(h.cx, Duration::from_secs(1));
        assert!(
            h.cx.update(|_, cx| crate::render_count::count("direct-agent", cx)) > 0,
            "second {second} drew nothing"
        );
    }
    assert_eq!(h.says(), "Still running · Restart ends it");
    h.present();
    assert_eq!(h.clock_handles(), (0, 0));
}

/// Why: R-HCKBW. A stop belongs to the run and the connection it was made on. A turn of the same number after a
/// reconnect can be another run's, which nobody asked to stop.
///
/// Spec: after Escape during turn 1 the link drops, and the new attachment shows turn 1. The line reads as working.
#[gpui::test]
fn a_reconnect_forgets_a_stop(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let turn = || snapshot(Vec::new(), turn_one(), Vec::new());
    h.attach(turn());
    h.choose();
    keys(h.cx, "escape");
    assert!(h.says().starts_with("Stopping"), "the premise");
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(turn());
    assert!(h.says().starts_with("Working"), "{:?}", h.says());
}

// ---- What a message is waiting for ---------------------------------------------------------------------------------

/// A new attachment can still see the reason for the wait, even though it can't know what became of Stop.
/// Check the queue and the activity line independently. A permission question can take over the wait without
/// changing either the queued message or the turn number.
#[gpui::test]
fn a_queued_message_keeps_its_reason_across_reconnect_but_not_its_stop_clock(
    cx: &mut TestAppContext,
) {
    let mut h = harness(cx);
    let running = || taking_prompts_mid_turn(snapshot(Vec::new(), turn_one(), Vec::new()));
    h.attach(running());
    h.choose();
    assert_mid_turn_premise(&mut h, Some(1), false);
    assert!(h.editor_focused());
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [stop(1)]);
    h.send(queue_updated(&["next"], 1));
    assert!(h.says().starts_with("Stopping"));
    let wait = "direct-agent-wait-1";
    let words = "Waiting for the turn to end";
    assert!(h.paints(words));
    assert_eq!(
        h.exposed(wait),
        Some((Some(gpui::Role::Label), Some(words.into())))
    );

    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(holding(running(), &["next"]));
    assert!(h.says().starts_with("Working"));
    assert_eq!(test_support::label(h.cx, wait).as_deref(), Some(words));
    h.send(Event::PermissionRequested(three_way_ask("r1", None)));
    assert_eq!(h.held(), ["next"]);
    assert_eq!(
        test_support::label(h.cx, wait).as_deref(),
        Some(PERMISSION_WAIT)
    );
    h.send(withdrawn());
    assert_eq!(test_support::label(h.cx, wait).as_deref(), Some(words));
    h.send(turn_one_done());
    assert_eq!(h.held(), ["next"]);
    assert_eq!(h.exposed(wait), None);

    h.send(queue_updated(&[], 1));
    h.send(echo("next", Some("1".into())));
    h.send(Event::TurnStarted {
        turn: 2,
        started_at_ms: 2,
    });
    assert!(h.says().starts_with("Working"));
    assert!(!h.paints(words));
    assert!(h.sent().is_empty(), "no replay or new stop");
}

/// A viewer can reattach without having seen the sends. The snapshot alone must explain
/// the wait under each message, then leave only the turn wait once the request is answered.
#[gpui::test]
fn a_permission_wait_follows_the_main_agents_request_across_reattach(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let waiting = || {
        holding(
            snapshot(Vec::new(), turn_one(), vec![three_way_ask("r1", None)]),
            &["next", "last"],
        )
    };
    h.attach(waiting());
    h.choose();
    assert_eq!(h.held(), ["next", "last"]);
    assert!(h.paints(PERMISSION_WAIT));
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(waiting());
    assert_eq!(h.held(), ["next", "last"]);
    assert_eq!(
        h.read(|view, _| view.transcript().meta().mid_turn_behavior),
        MidTurnBehavior::Wait
    );
    let rows = ["direct-agent-wait-1", "direct-agent-wait-2"];
    for id in rows {
        assert_eq!(
            test_support::label(h.cx, id).as_deref(),
            Some(PERMISSION_WAIT)
        );
    }
    h.send(resolved("r1", "o-once"));
    for id in rows {
        assert_eq!(
            test_support::label(h.cx, id).as_deref(),
            Some("Waiting for the turn to end")
        );
    }
}

/// Lost output takes away elapsed time, not the turn boundary. A blocking form
/// temporarily gives the same queued prompt a different reason to wait.
#[gpui::test]
fn a_queue_still_waits_for_an_uncertain_turn(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(holding(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        &["next"],
    ));
    h.choose();
    let words = "Waiting for the turn to end";
    assert!(h.paints(words));
    h.send(Event::QuestionRequested(drink("q1")));
    assert_eq!(h.exposed("direct-agent-wait-1"), None);
    h.send(settled(&drink("q1"), QuestionOutcome::Withdrawn));
    h.send(Event::TurnUncertain { turn: 1 });
    assert!(h.paints(words));
    h.fake().drop_proven_link();
    settle(h.cx);
    let mut turn = turn_one().unwrap();
    turn.uncertain = true;
    h.attach(holding(
        snapshot(Vec::new(), Some(turn), Vec::new()),
        &["next"],
    ));
    assert!(h.paints(words));
}

/// At the minimum width the explanation and pending request must both fit
/// below the queued prompt without covering each other or the activity line.
#[test]
fn a_slow_take_back_leaves_the_turn_wait_readable() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let mut prompts = queue(&[""], 1);
        prompts[0].attachments.push("/srv/voice.wav".into());
        prompts[0]
            .recordings
            .push(farhelm_proto::direct_agent::PromptRecording {
                attachment: 0,
                duration_ms: 6_000,
                instruction: None,
            });
        h.attach(holding_prompts(steering_turn(), prompts));
        h.choose();
        h.minimum_pane();
        h.present();
        keys(h.cx, "escape");
        assert_eq!(h.sent(), [retract(1)]);
        advance(h.cx, Duration::from_secs(1));
        h.present();
        let nodes = test_support::frame(h.cx);
        let pane = node_bounds(&nodes, super::super::view::TRANSCRIPT_ID);
        let mut top = pane.top();
        for id in [
            "direct-agent-held-1",
            "direct-agent-wait-1",
            "direct-agent-return-1",
        ] {
            let row = node_bounds(&nodes, id);
            assert!(row.size.width > px(0.) && row.size.height > px(0.));
            assert!(
                row.left() >= pane.left() && row.right() <= pane.right(),
                "{id} {row:?} in {pane:?}"
            );
            assert!(
                row.top() >= top && row.bottom() <= pane.bottom(),
                "{id} {row:?} below {top:?} in {pane:?}"
            );
            top = row.bottom();
        }

        // A recording's folded title has little room for a status at
        // maximum zoom. Progress must still get a line of its own.
        h.send(turn_one_done());
        h.send(queue_updated(&[], 1));
        h.send(Event::TurnStarted {
            turn: 2,
            started_at_ms: 2,
        });
        h.cx.update(|_, cx| text_size::step(30, cx));
        h.present();
        assert_eq!(
            h.read(|view, _| view.text_size()).points(),
            crate::terminal::TextSize::MAX
        );
        let nodes = test_support::frame(h.cx);
        let title = node_bounds(&nodes, "direct-agent-dispatched-1");
        let progress = node_bounds(&nodes, "direct-agent-return-1");
        let pane = node_bounds(&nodes, super::super::view::TRANSCRIPT_ID);
        assert!(title.bottom() <= progress.top() && progress.bottom() <= pane.bottom());
        assert!(progress.left() >= pane.left() && progress.right() <= pane.right());
        assert!(h.paints("Taking it back…"));
    });
}

/// A new viewer never saw how the message was sent. The host says what it waits for, so even beside an agent that takes
/// messages during a turn the line is about this message and not a general policy. Asking for it back changes nothing.
#[gpui::test]
fn a_new_viewer_learns_from_the_host_what_a_queued_message_waits_for(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(holding(steering_turn(), &["next"]));
    h.choose();
    let words = Some("Waiting for the turn to end");
    assert_eq!(
        test_support::label(h.cx, "direct-agent-wait-1").as_deref(),
        words
    );
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [retract(1)]);
    assert_eq!(
        test_support::label(h.cx, "direct-agent-wait-1").as_deref(),
        words
    );
}

/// A steer can appear in a queue listing before the agent accepts it.
/// The current turn isn't a reason for that message to wait.
#[gpui::test]
fn a_listed_steer_does_not_wait_for_the_next_turn(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(steering_turn());
    h.choose();
    h.submit("now");
    assert!(matches!(
        h.sent().as_slice(),
        [(
            DirectAgentInput::SendPrompt {
                steer_turn: Some(1),
                ..
            },
            true
        )]
    ));
    let id = h.id_of("now");
    h.send_ours(for_the_running_turn(queue_updated(&["now"], 1)));
    assert_eq!(h.held(), ["now"]);
    assert_eq!(h.exposed(&format!("direct-agent-wait-{id}")), None);
}

/// An explicit next-turn prompt waits even when Enter would steer the current turn.
#[gpui::test]
fn a_turn_wait_respects_mid_turn_delivery(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(steering_turn());
    h.choose();
    assert!(h.editor_focused());
    h.type_in("later");
    keys(h.cx, "ctrl-enter");
    assert!(matches!(
        h.sent().as_slice(),
        [(
            DirectAgentInput::SendPrompt {
                intent: PromptIntent::Queue,
                ..
            },
            true
        )]
    ));
    let id = h.id_of("later");
    h.send_ours(queue_updated(&["later"], 1));
    assert_eq!(h.held(), ["later"]);
    assert!(h.paints("Waiting for the turn to end"));

    // The next turn can start before the agent accepts this prompt. The
    // queue count follows the listing, the take-back follows the answer.
    h.present();
    keys(h.cx, "escape");
    assert_eq!(
        h.sent(),
        [(
            DirectAgentInput::Stop {
                target: StopTarget::Queued {
                    prompt_id: SENT_ID.into()
                }
            },
            true
        )]
    );
    h.send(turn_one_done());
    h.send(queue_updated(&[], 1));
    h.send(Event::TurnStarted {
        turn: 2,
        started_at_ms: 2,
    });
    advance(h.cx, Duration::from_secs(1));
    let pending = format!("direct-agent-return-{id}");
    assert_eq!(
        test_support::label(h.cx, &pending).as_deref(),
        Some("Taking it back…")
    );
    assert!(!h.paints("1 queued"));
    assert!(h.in_flight().is_empty());
    assert_eq!(h.draft_text(), "");
    h.send(echo("later", Some(id)));
    assert_eq!(h.exposed(&pending), None);
    assert!(h.sent().is_empty());
}

/// Closing a run can leave an unanswered request in the outbox for
/// recovery. Its progress must not compete with the recovery note.
#[gpui::test]
fn a_closed_run_no_longer_shows_a_take_back(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(holding(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        &["next"],
    ));
    h.choose();
    h.present();
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [retract(1)]);
    advance(h.cx, Duration::from_secs(1));
    assert!(h.paints("Taking it back…"));
    h.send(Event::Exited {
        code: Some(0),
        signal: None,
    });
    assert_eq!(h.exposed("direct-agent-return-1"), None);
}

/// The newest message gets the first Escape. Identical text rules out matching by text, and the second
/// press must neither reset the first timer nor borrow its elapsed time. Only a host reply restores a draft.
#[gpui::test]
fn slow_take_backs_follow_each_message_until_the_host_answers(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.pin_timing();
    h.cx.update(|_, cx| crate::ticker::set_reduced_motion(true, cx));
    let starting = || in_phase(DirectAgentPhase::Starting, idle_snapshot());
    let mut prompts = queue(&["same", "same"], 1);
    prompts[1].attachments.push("/srv/notes".into());
    h.attach(holding_prompts(starting(), prompts));
    h.choose();
    h.present();
    assert!(h.editor_focused());
    assert_eq!(h.held(), ["same", "same"]);
    assert!(h.paints("2 queued"));
    assert!(!h.paints("Waiting for the turn to end"));
    assert_eq!(h.clock_handles(), (0, 0));
    let first = "direct-agent-return-1";
    let second = "direct-agent-return-2";
    let progress = "Taking it back…";
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [retract(2)]);
    h.present();
    assert_eq!(h.clock_handles(), (1, 0));
    let generation = h.read(|view, _| view.transcript().generation());
    advance(h.cx, Duration::from_millis(900));
    assert!(!h.paints(progress));
    h.cx.update(|_, cx| crate::render_count::reset(cx));
    advance(h.cx, Duration::from_millis(100));
    // Reading the frame redraws it. Check the clock woke this view before any read could do that for it.
    assert!(h.cx.update(|_, cx| crate::render_count::count("direct-agent", cx)) > 0);
    assert_eq!(test_support::label(h.cx, second).as_deref(), Some(progress));
    assert_eq!(h.read(|view, _| view.transcript().generation()), generation);
    assert_eq!(h.exposed(first), None);
    h.present();
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [retract(1)]);
    assert_eq!(h.exposed(first), None);
    assert_eq!(test_support::label(h.cx, second).as_deref(), Some(progress));
    advance(h.cx, Duration::from_secs(1));
    assert_eq!(test_support::label(h.cx, first).as_deref(), Some(progress));
    assert_eq!(test_support::label(h.cx, second).as_deref(), Some(progress));
    assert!(h.paints("2 queued"));
    assert!(h.paints(&ACTIVITY_STARTING.shown()));
    assert_eq!(h.draft_text(), "");
    assert!(h.read(|view, _| view.chips()).is_empty());
    assert!(h.sent().is_empty());

    h.send(retracted(&["same"], 1, 2));
    h.present();
    assert_eq!(h.draft_text(), "same");
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/notes"]);
    assert!(h.paints("1 queued"));
    assert_eq!(h.exposed(second), None);
    assert_eq!(test_support::label(h.cx, first).as_deref(), Some(progress));
    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(holding(starting(), &["same"]));
    assert_eq!(h.held(), ["same"]);
    assert!(h.paints("1 queued"));
    assert!(!h.paints(progress));
    assert_eq!(h.clock_handles(), (0, 0));
    assert_eq!(h.draft_text(), "same");
    assert!(
        h.sent().is_empty(),
        "a reconnect cannot retry the take-back"
    );
}

/// The host can list a prompt after Escape has already named its send. Keep the same pending request on
/// the one remaining row. Delivery winning the race must not put the message back in the editor.
#[gpui::test]
fn a_slow_take_back_moves_from_sending_to_queued_then_loses_to_delivery(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
    h.choose();
    assert!(h.editor_focused());
    h.submit("next");
    assert_eq!(h.sent(), [send_prompt("next")]);
    let id = h.id_of("next");
    let pending = format!("direct-agent-return-{id}");
    h.present();
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [take_back_if_waiting()]);
    advance(h.cx, Duration::from_secs(1));
    assert_eq!(
        test_support::label(h.cx, &pending).as_deref(),
        Some("Taking it back…")
    );
    assert!(h.painted().1.iter().any(|row| row == "next  sending…"));
    h.send_ours(queue_updated(&["next"], 1));
    let (texts, labels) = h.painted();
    assert_eq!(
        labels
            .iter()
            .filter(|name| name.starts_with("next  "))
            .count(),
        1
    );
    assert!(labels.iter().any(|name| name == "next  queued"));
    assert!(texts.iter().any(|s| s.ends_with("1 queued")));
    assert_eq!(
        test_support::label(h.cx, &pending).as_deref(),
        Some("Taking it back…")
    );
    assert_eq!(h.draft_text(), "");
    h.send(queue_updated(&[], 1));
    h.send(turn_one_done());
    h.send(echo("next", Some(id)));
    h.send(Event::TurnStarted {
        turn: 2,
        started_at_ms: 2,
    });
    h.present();
    assert_eq!(h.exposed(&pending), None);
    assert!(h.held().is_empty());
    assert!(h.in_flight().is_empty());
    assert_eq!(h.draft_text(), "");
    assert!(h.sent().is_empty());
}

// ---- A change the agent doesn't answer -----------------------------------------------------------------------------

/// Why: R-0STE1, R-ATSYP, R-TS3VJ. An unanswered change of a setting makes `/clear` refuse, and used to show nowhere. A
/// change that is answered at once must not flicker by, and Escape must not give up on what the user can't see.
///
/// Spec: with a setting change or a `/clear` unanswered, the line isn't drawn before a second has passed, and Escape
/// sends nothing. Then the line names it by itself, announced and without moving, and Escape gives it up. Once the host
/// waits for nothing the agent is idle again.
#[gpui::test]
fn a_change_shows_and_can_be_given_up_after_a_second(cx: &mut TestAppContext) {
    for (kind, words) in [
        (
            PendingKind::Settings,
            "Waiting for the agent to confirm a setting",
        ),
        (
            PendingKind::Clear {
                can_give_up: true,
                named: false,
            },
            "Starting a new conversation",
        ),
    ] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.attach(snapshot(Vec::new(), None, Vec::new()));
        h.choose();
        h.send(pending(Some(kind)));
        h.present();
        advance(h.cx, Duration::from_millis(900));
        assert!(h.idles(), "{words}");
        keys(h.cx, "escape");
        assert!(h.sent().is_empty(), "{words}: not shown yet");
        advance(h.cx, Duration::from_secs(1));
        assert_eq!(
            h.exposed(ACTIVITY_LINE_ID),
            Some((Some(gpui::Role::Label), Some(words.into())))
        );
        assert_eq!(h.announces(), Some(words.into()));
        assert_eq!(h.says(), words);
        assert!(!h.animates(), "{words}");
        keys(h.cx, "escape");
        assert_eq!(h.sent(), [give_up()], "{words}");
        h.send(pending(None));
        assert!(h.idles(), "{words}");
        app.quit();
    }
}

/// Escape can't cancel a clear Claude may already have read, or a Guarded ACP clear an older supervisor
/// already switched (R-BWGME). Without advice on how to end the wait the key would look dead.
///
/// Count one wait across reattachment and changes of step ID. Show Restart after ten seconds or on Escape,
/// whichever comes first, without sending a stop. Show Stop if Restart becomes unavailable. Reusing an ID
/// in a different run starts a new wait.
#[gpui::test]
fn a_clear_that_cannot_be_given_up_names_the_way_out(cx: &mut TestAppContext) {
    let waiting = "Starting a new conversation";
    let way_out = "Starting a new conversation · Restart if stuck";
    for pressed in [false, true] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.attach(snapshot(Vec::new(), None, Vec::new()));
        h.choose();
        h.send(pending(Some(PendingKind::Clear {
            can_give_up: true,
            named: false,
        })));
        h.present();
        advance(h.cx, Duration::from_secs(3));
        h.fake().drop_proven_link();
        settle(h.cx);
        h.attach(waiting_for(CHANGE + 1, idle_snapshot()));
        assert_eq!(h.says(), waiting, "the same wait goes on");
        if pressed {
            keys(h.cx, "escape");
            assert!(h.sent().is_empty(), "nothing to give up");
        } else {
            advance(h.cx, Duration::from_secs(6));
            assert_eq!(h.says(), waiting, "nine seconds in");
            advance(h.cx, Duration::from_secs(1));
        }
        assert_eq!(h.says(), way_out, "pressed: {pressed}");
        h.send(Event::PendingChanged {
            pending: Some(clear_step(CHANGE + 2)),
        });
        assert_eq!(h.says(), way_out, "pressed: {pressed}, a step later");
        h.offer_restart("no_resume_command");
        assert_eq!(h.says(), "Starting a new conversation · Stop if stuck");

        h.fake().drop_proven_link();
        settle(h.cx);
        h.attach(of_run(
            FailedRun::Id([9; 16]),
            waiting_for(CHANGE + 2, idle_snapshot()),
        ));
        assert!(h.idles(), "another run's change has only begun");
        app.quit();
    }
}

/// Why: R-ATSYP. A prompt can still be on its way when the user asks to stop twice.
/// If every press named it again, a setting or a `/clear` the agent never answers would hold `/clear` back for good,
/// and `Stopping` would hide it.
///
/// Spec: an idle agent with a setting unanswered for a second gets `mine`, and the host says nothing of it. The first
/// Escape names `mine`. The line then names the setting, and the second Escape gives it up. With the setting gone, the
/// line says `Stopping` for `mine` again.
#[gpui::test]
fn an_unconfirmed_send_holds_no_unanswered_change_back(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(idle_snapshot());
    h.choose();
    h.send(pending(Some(PendingKind::Settings)));
    h.present();
    advance(h.cx, Duration::from_secs(1));
    h.submit("mine");
    assert_eq!(h.sent(), [send_prompt("mine")]);
    assert_eq!(h.says(), "Sending");
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [take_back_if_waiting()]);
    assert_eq!(h.says(), "Waiting for the agent to confirm a setting");
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [give_up()]);
    h.send(pending(None));
    assert_eq!(h.says(), "Stopping");
}

/// Why: R-ATSYP. "Still running" tells the user that a stop failed and that Restart is what is left. Said of a turn
/// nobody asked to stop, it would make them give up the conversation where another Escape does it.
///
/// Spec: with turn 1 of an agent that takes prompts as it works, Escape right after sending `mine` names only `mine`,
/// and nothing is heard of it. Ten seconds later the line still says `Stopping`. The next Escape stops turn 1, and ten
/// seconds after that one the line says that the turn still runs.
#[gpui::test]
fn only_a_turn_asked_to_stop_is_said_to_still_run(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.pin_timing();
    h.attach(taking_prompts_mid_turn(snapshot(
        Vec::new(),
        turn_one(),
        Vec::new(),
    )));
    h.choose();
    h.submit("mine");
    assert_eq!(h.sent(), [send_prompt("mine")]);
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [take_back_if_waiting()]);
    advance(h.cx, Duration::from_secs(11));
    assert!(h.says().starts_with("Stopping"), "{:?}", h.says());
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [stop(1)]);
    assert!(h.says().starts_with("Stopping"), "{:?}", h.says());
    advance(h.cx, Duration::from_secs(10));
    assert!(h.says().starts_with("Still running"), "{:?}", h.says());
}

/// Why: R-P2FZ3. In a narrow pane the words that name the way out are what must stay, since the line is the only place
/// that says them.
///
/// Spec: in a pane of 320 pixels at the largest text size, a turn that didn't stop keeps `Restart ends it` whole and
/// a `/clear` that can't be given up keeps `Restart if stuck`. One that can reads `New conversation…`, and an unanswered
/// setting `Setting unconfirmed`.
#[test]
fn a_narrow_line_keeps_the_way_out() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        for (kind, words) in [
            (None, "Restart ends it"),
            (
                Some(PendingKind::Clear {
                    can_give_up: false,
                    named: true,
                }),
                "Restart if stuck",
            ),
            (
                Some(PendingKind::Clear {
                    can_give_up: true,
                    named: false,
                }),
                "New conversation…",
            ),
            (Some(PendingKind::Settings), "Setting unconfirmed"),
        ] {
            let mut app = cx.new_app();
            let mut h = harness(&mut app);
            let turn = turn_one().filter(|_| kind.is_none());
            h.attach(snapshot(Vec::new(), turn, Vec::new()));
            h.choose();
            let pane = h.pane.clone();
            h.cx.update(|_, cx| {
                pane.update(cx, |pane, cx| {
                    pane.width = px(320.);
                    cx.notify();
                });
                text_size::step(14, cx);
            });
            settle(h.cx);
            if kind.is_some() {
                h.send(pending(kind));
            } else {
                keys(h.cx, "escape");
            }
            h.present();
            advance(h.cx, Duration::from_secs(10));
            let said = h.says();
            assert!(said.starts_with(words), "{said:?}");
            app.quit();
        }
    });
}
