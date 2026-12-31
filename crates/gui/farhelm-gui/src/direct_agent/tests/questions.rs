//! A form the agent waits on, as the user meets it: what opens it, which keys are its own, what it sends and what is
//! left of it afterwards.
//!
//! What the form makes of an answer is the pure model's and is tested there (`question.rs`). These tests go through the
//! drawn view, since the rules here are about what was on screen, where focus was and how long ago.

use farhelm_proto::direct_agent::{
    AnsweredField, DirectAgentOutput as Event, QuestionAction, QuestionAnswer, QuestionField,
    QuestionFieldKind, QuestionOutcome, QuestionRequest, QuestionTextFormat, QuestionValue,
    StopReason, ToolBody, ToolKind, ToolOutcome,
};
use gpui::Role;

use super::super::question::tests::{
    answer, batch, choice, chose, coffee, many, optional, request, text, text_field, whole, wrote,
};
use super::super::transcript::Transcript;
use super::super::view::question_dock::{
    DOCK_ACT_ID, DOCK_BLOCKED_ID, DOCK_BODY_ID, DOCK_BOTH_ID, DOCK_CONTROLS_ID, DOCK_GO_ID,
    DOCK_HINT_ID, DOCK_ID, DOCK_INPUT_ID, DOCK_KEYS_ID, DOCK_MORE_ID, DOCK_PROBLEM_ID, DOCK_ROW_ID,
    DOCK_TABS_ID, IDLE_AFTER, QUESTION_FIRST_TEXT, STOP_TURN_ID,
};
use super::work::drawn;
use super::*;

pub(super) const ANSWER_ID: &str = "direct-agent-question-answer";
pub(super) const MINIMIZE_ID: &str = "direct-agent-question-minimize";

/// `snapshot` with `questions` waiting, in the order asked.
fn asking(snapshot: Event, questions: Vec<QuestionRequest>) -> Event {
    let Event::Snapshot(mut snapshot) = snapshot else {
        panic!("asking() takes a snapshot");
    };
    snapshot.pending_questions = questions;
    Event::Snapshot(snapshot)
}

/// A form that stopped waiting without an answer. `outcome` says how.
pub(crate) fn settled(request: &QuestionRequest, outcome: QuestionOutcome) -> Event {
    Event::QuestionResolved {
        request_id: request.request_id.clone(),
        message: request.message.clone(),
        outcome,
        tool_call: request.tool_call.clone(),
        resolved_at_ms: Some(ORIGIN),
    }
}

/// A wall clock time for the events' examples. Zero would read as unknown.
const ORIGIN: u64 = 1_000_000;

/// What the supervisor makes of `values`, one per field of `request`.
pub(crate) fn answered_with(
    request: &QuestionRequest,
    values: Vec<Option<QuestionValue>>,
) -> Event {
    assert_eq!(request.fields.len(), values.len(), "a value for each field");
    settled(
        request,
        QuestionOutcome::Answered {
            title: request.title.clone(),
            description: request.description.clone(),
            fields: request
                .fields
                .iter()
                .cloned()
                .zip(values)
                .map(|(field, value)| AnsweredField { field, value })
                .collect(),
        },
    )
}

/// Where a screenshot has the user in the form that waits.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Staged {
    /// Just opened, with nothing picked.
    Opened,
    /// On the first field with its second option picked, and `text` in the second field.
    Both(&'static str),
    /// The third field of [`export_batch`] with two of its options picked, after an answered first and a skipped
    /// second.
    Several,
    /// The review of that batch.
    Review,
}

/// Take up the form that waits and leave it where `at` says, for a screenshot. The keys and clicks that lead there have
/// tests of their own.
pub(crate) fn stage_form(
    view: &Entity<DirectAgentView>,
    at: Staged,
    window: &mut Window,
    cx: &mut gpui::App,
) {
    view.update(cx, |view, cx| {
        view.stage_form(
            |form| match at {
                Staged::Opened => {}
                Staged::Both(text) => {
                    form.pick(1);
                    form.set_typed(1, text.into());
                }
                Staged::Several | Staged::Review => {
                    form.pick(1);
                    form.go_to(2);
                    form.pick(0);
                    form.pick(1);
                    if at == Staged::Review {
                        form.go_to(4);
                        form.pick(1);
                        form.review();
                    }
                }
            },
            window,
            cx,
        );
    });
}

/// The approved small form with the words of the reference's single question, so the two can be held side by side.
pub(crate) fn export_format(request_id: &str) -> QuestionRequest {
    let mut format = optional(choice(
        "format",
        "Which format should the export use?",
        &["CSV", "JSON", "TSV"],
    ));
    describe(
        &mut format,
        &[
            "Opens directly in spreadsheets.",
            "Keeps types and nested fields.",
            "Avoids quoting commas in addresses.",
        ],
    );
    request(request_id, vec![format, optional(text("other", "Other"))])
}

/// The same shape as Antigravity really sends it: its recommendation and explanation are part of each label, and only
/// prose says what the text belongs to.
pub(crate) fn drink(request_id: &str) -> QuestionRequest {
    let mut other = optional(text("q1_other", "Other"));
    other.description = Some("A custom answer to: Which drink would you like?".into());
    request(
        request_id,
        vec![
            optional(choice(
                "q1",
                "Which drink would you like?",
                &[
                    "Coffee (Recommended) — Rich, roasted and full of caffeine",
                    "Tea — Light, aromatic infusion",
                    "Water — Plain and refreshing",
                ],
            )),
            other,
        ],
    )
}

/// Three questions asked at once, as Antigravity sends them: six fields, none required, with a text field after each
/// choice.
pub(crate) fn export_batch(request_id: &str) -> QuestionRequest {
    let other = |id: &str, about: &str| {
        let mut field = optional(text(id, "Other"));
        field.description = Some(format!("A custom answer to: {about}"));
        field
    };
    request(
        request_id,
        vec![
            optional(choice(
                "q1",
                "Where should the export appear?",
                &["Downloads", "Project folder"],
            )),
            other("q1_other", "Where should the export appear?"),
            optional(many(
                "q2",
                "Which formats should be available?",
                &["CSV", "JSON", "TSV"],
            )),
            other("q2_other", "Which formats should be available?"),
            optional(choice(
                "q3",
                "How should dates appear in the export?",
                &["ISO 8601", "Local format"],
            )),
            other("q3_other", "How should dates appear in the export?"),
        ],
    )
}

/// Give a choice's options their descriptions, in order.
fn describe(field: &mut QuestionField, texts: &[&str]) {
    let QuestionFieldKind::Choice { options, .. } = &mut field.kind else {
        panic!("only a choice has options to describe");
    };
    for (option, text) in options.iter_mut().zip(texts) {
        option.description = Some((*text).into());
    }
}

/// One response the view sent: the form, the action and the answers. The submission's own ID is random.
#[derive(Debug, PartialEq)]
struct Response(String, QuestionAction, Vec<QuestionAnswer>);

fn submitted(request_id: &str, answers: Vec<QuestionAnswer>) -> Response {
    Response(request_id.into(), QuestionAction::Submit, answers)
}

impl<'a> Harness<'a> {
    /// A view with a turn running and focus in the empty editor, left alone for long enough that a form may open.
    fn waiting(cx: &'a mut TestAppContext) -> Self {
        let mut h = harness(cx);
        h.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
        h.choose();
        assert!(h.editor_focused(), "the premise: the editor has focus");
        advance(h.cx, IDLE_AFTER);
        h
    }

    /// The agent asks, and the frame that has the form (or its strip) is shown.
    fn ask(&mut self, request: QuestionRequest) {
        self.send(Event::QuestionRequested(request));
        self.present();
    }

    /// [`Self::ask`], with the form open by itself and its guard over.
    fn ask_open(&mut self, request: QuestionRequest) {
        self.ask(request);
        assert!(self.dock_drawn(), "the premise: the form opened");
        advance(self.cx, ASK_GUARD);
    }

    fn dock_drawn(&mut self) -> bool {
        self.has_element(DOCK_ID)
    }

    /// The responses sent since the last call, all of them through the live attachment, and the last one's submission.
    fn responses(&mut self) -> (Vec<Response>, String) {
        let mut submission = String::new();
        let responses = self
            .sent()
            .into_iter()
            .map(|(input, delivered)| {
                assert!(delivered);
                let DirectAgentInput::RespondQuestion {
                    request_id,
                    submission_id,
                    action,
                    content,
                } = input
                else {
                    panic!("not a response to a form: {input:?}");
                };
                assert!(uuid::Uuid::parse_str(&submission_id).is_ok());
                submission = submission_id;
                Response(request_id, action, content)
            })
            .collect();
        (responses, submission)
    }

    /// The supervisor did not take the answer sent as `submission`.
    fn refuse_answer(&mut self, request_id: &str, submission: &str, why: &str) {
        self.send(Event::QuestionResponseRefused {
            request_id: request_id.into(),
            submission_id: submission.into(),
            text: why.into(),
        });
        self.present();
    }

    /// The control whose id starts with `id`, in a fresh frame. A button that sends has its drawing in its id, which
    /// changes with every new guard.
    pub(super) fn control(&mut self, id: &str) -> Option<gpui::DriverNode> {
        test_support::frame(self.cx).into_iter().find(|node| {
            matches!(
                node.role,
                Some(Role::Button | Role::RadioButton | Role::CheckBox)
            ) && node
                .element_id
                .as_deref()
                .is_some_and(|have| have.starts_with(id))
        })
    }

    /// Click it where the user sees it.
    pub(super) fn click_control(&mut self, id: &str) {
        let control = self
            .control(id)
            .unwrap_or_else(|| panic!("{id} was not drawn"));
        self.click_at(control.bounds.center());
    }

    fn act(name: &str) -> String {
        format!("{DOCK_ACT_ID}-{name}")
    }

    /// Tab until the control whose id starts with `id` has focus, as someone without a mouse gets there.
    pub(super) fn tab_to(&mut self, id: &str) {
        for _ in 0..20 {
            if self.control(id).is_some_and(|node| node.flags.focused) {
                return;
            }
            keys(self.cx, "tab");
        }
        panic!("Tab never reached {id}");
    }

    /// [`Self::tab_to`] for the form's text box. Focus there is on the editor inside it, which is no control of the
    /// form's.
    fn tab_to_text_box(&mut self) {
        for _ in 0..20 {
            if let Some(state) = self.read(|view, _| view.question_input_state())
                && self
                    .cx
                    .update(|window, cx| state.focus_handle(cx).is_focused(window))
            {
                return;
            }
            keys(self.cx, "tab");
        }
        panic!("Tab never reached the text box");
    }

    /// Give the pane this size and settle.
    fn size_pane(&mut self, width: f32, height: f32) {
        let pane = self.pane.clone();
        self.cx.update(|_, cx| {
            pane.update(cx, |pane, cx| {
                pane.width = px(width);
                pane.height = px(height);
                cx.notify();
            });
        });
        settle(self.cx);
    }

    /// Whether all of the element `id` is in view.
    fn whole(&mut self, id: &str) -> bool {
        let frame = test_support::frame(self.cx);
        let node = frame
            .iter()
            .find(|node| node.element_id.as_deref() == Some(id))
            .unwrap_or_else(|| panic!("{id} was not drawn"));
        node.visible_bounds == node.bounds
    }

    /// The labels of the chosen options on screen.
    fn chosen(&mut self) -> Vec<String> {
        test_support::frame(self.cx)
            .into_iter()
            .filter(|node| node.toggled == Some(gpui::Toggled::True))
            .filter(|node| {
                node.element_id
                    .as_deref()
                    .is_some_and(|id| id.starts_with(DOCK_ROW_ID))
            })
            .filter_map(|node| node.label.map(|label| label.to_string()))
            .collect()
    }

    /// The activity line without the marks that only steer drawing.
    fn status(&mut self) -> String {
        self.activity_painted()
            .chars()
            .filter(|mark| !matches!(mark, '\u{2066}'..='\u{2069}'))
            .collect()
    }

    /// What the form says under its answers.
    fn note(&mut self) -> Option<String> {
        self.exposed("direct-agent-question-status")
            .and_then(|(_, words)| words)
    }

    /// Why Enter kept the draft.
    fn send_refusal(&mut self) -> Option<String> {
        test_support::label(self.cx, REFUSAL_ID)
    }

    pub(super) fn draft_text(&mut self) -> String {
        self.read(|view, cx| view.draft(cx)).unwrap_or_default()
    }

    /// Hide the surface as a tab in front of it does, or bring it back with focus in the same frame, as a click on its
    /// tab does.
    pub(super) fn show_tab(&mut self, shown: bool) {
        let (view, pane) = (self.view.clone(), self.pane.clone());
        self.cx.update(|window, cx| {
            if !shown {
                view.update(cx, DirectAgentView::tab_hidden);
            }
            pane.update(cx, |pane, cx| {
                pane.shown = shown;
                cx.notify();
            });
            if shown {
                let handle = view.read(cx).focus_handle().clone();
                focus::choose_terminal(&handle, &focus::Mark::take(cx), window, cx);
            }
        });
        settle(self.cx);
        self.present();
    }
}

// ---- Opening -------------------------------------------------------------------------------------------------------

/// Why: this is the whole point of the interface: a question that comes while the user waits is answered with a few
/// keys, and the transcript keeps what was asked and said.
///
/// Spec: with the empty editor focused and idle, a form opens in its place without taking focus. The line names it and
/// the agent and counts nothing else. Down and Space pick the second option, which sends nothing. Enter after the guard
/// submits it by its ID and locks the form. Once settled, the form is gone, the editor has focus again, and one row
/// holds question and answer.
#[gpui::test]
fn a_question_is_answered_in_the_editors_place(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    let asked = coffee("q1");
    h.ask(asked.clone());
    assert!(h.dock_drawn());
    assert!(h.editor_focused(), "a form takes no focus by itself");
    assert_eq!(h.status(), "◆ Question · Antigravity (Farhelm)");

    keyboard(&mut h, "down", false);
    keyboard(&mut h, "space", false);
    assert_eq!(h.chosen(), ["Cappuccino"]);
    assert!(!h.editor_focused());
    assert!(h.sent().is_empty(), "choosing sends nothing");
    keyboard(&mut h, "enter", false);
    assert!(h.sent().is_empty(), "nothing goes out within the guard");
    advance(h.cx, ASK_GUARD);
    keyboard(&mut h, "enter", false);
    assert_eq!(
        h.responses().0,
        [submitted("q1", vec![answer("drink", chose(1))])]
    );
    assert_eq!(h.note().as_deref(), Some("Sending…"));
    keyboard(&mut h, "enter", false);
    assert!(h.sent().is_empty(), "it is sent once");

    h.send(answered_with(&asked, vec![Some(chose(1)), None]));
    h.present();
    assert!(!h.dock_drawn());
    assert!(h.editor_focused());
    let (_, labels) = h.painted();
    assert!(
        labels
            .iter()
            .any(|label| label == "Which drink would you like? → Cappuccino"),
        "{labels:?}"
    );
}

/// Why: R-QTNR6 and the draft rule. A form must never land under fingers that are doing something else, and one that
/// waited politely must not jump in later.
///
/// Spec: with a draft, with the editor used less than the idle time ago, with focus outside the editor and with a
/// permission request waiting, the form is only counted on the activity line. Clearing the draft, waiting, focusing the
/// editor or answering the permission opens nothing. `Answer` opens it, on its options, and Minimize puts it back.
#[gpui::test]
fn a_form_that_would_interrupt_stays_a_strip_until_it_is_opened(cx: &mut TestAppContext) {
    enum Doing {
        Drafting,
        JustTyped,
        Elsewhere,
        Permission,
    }
    for doing in [
        Doing::Drafting,
        Doing::JustTyped,
        Doing::Elsewhere,
        Doing::Permission,
    ] {
        let mut app = cx.new_app();
        let mut h = Harness::waiting(&mut app);
        match doing {
            Doing::Drafting => {
                h.type_in("half a thought");
                advance(h.cx, IDLE_AFTER);
            }
            Doing::JustTyped => {
                h.type_in("x");
                keys(h.cx, "backspace");
            }
            Doing::Elsewhere => {
                let after = h.pane.clone();
                h.cx.update(|window, cx| {
                    let after = after.read(cx).after.clone();
                    focus::focus_control(&after, &focus::Mark::take(cx), window, cx);
                });
                settle(h.cx);
                assert!(!h.editor_focused(), "the premise: focus is elsewhere");
            }
            Doing::Permission => {
                h.send(Event::PermissionRequested(three_way_ask("r1", None)));
                h.present();
                advance(h.cx, IDLE_AFTER);
            }
        }
        h.ask(coffee("q1"));
        assert!(!h.dock_drawn());
        let status = h.status();
        assert!(status.starts_with("◆ Waiting for your answer"), "{status}");
        match doing {
            Doing::Drafting => {
                assert_eq!(h.draft_text(), "half a thought");
                keys(h.cx, "ctrl-c");
            }
            Doing::JustTyped => {}
            Doing::Elsewhere => h.choose(),
            Doing::Permission => {
                assert!(status.contains("2 waiting"), "{status}");
                assert!(h.control(ANSWER_ID).is_none(), "the permission comes first");
                tab_to_answers(&mut h);
                keyboard(&mut h, "n", false);
                assert_eq!(h.sent(), [answered("r1", "o-no")]);
                h.send(resolved("r1", "o-no"));
            }
        }
        h.present();
        advance(h.cx, IDLE_AFTER * 2);
        h.present();
        assert!(!h.dock_drawn(), "it decides once");

        h.click_control(ANSWER_ID);
        assert!(h.dock_drawn());
        assert!(!h.editor_focused());
        keyboard(&mut h, "down", false);
        keyboard(&mut h, "space", false);
        assert_eq!(h.chosen(), ["Cappuccino"]);
        h.click_control(MINIMIZE_ID);
        assert!(!h.dock_drawn());
        assert!(h.editor_focused());
        h.click_control(ANSWER_ID);
        assert_eq!(h.chosen(), ["Cappuccino"], "minimizing keeps the answers");
        assert!(h.sent().is_empty());
        app.quit();
    }
}

/// Why: a prompt begun just as a question arrives must stay that prompt. Losing its first letters, or reading its
/// digits as answers and its Enter as a submission, would tell the agent something the user never said.
///
/// Spec: with the form open over the empty editor, `2` within the guard goes on to the editor. After the first letter
/// the form is a strip again and stays one. The rest, digits after the guard included, is typed. Enter keeps the draft
/// whole, says why and sends nothing. No option was picked.
#[gpui::test]
fn a_prompt_begun_as_a_form_arrives_stays_that_prompt(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    h.ask(coffee("q1"));
    assert!(h.dock_drawn(), "the premise: the form opened");
    assert!(
        keyboard(&mut h, "2", false),
        "within the guard a digit is typing"
    );
    h.type_in("use ");
    h.present();
    assert!(!h.dock_drawn());
    advance(h.cx, ASK_GUARD);
    assert!(keyboard(&mut h, "2", false), "and it still is");
    h.type_in("2");
    keyboard(&mut h, "enter", false);
    h.present();
    assert_eq!(h.draft_text(), "use 2");
    assert_eq!(h.send_refusal().as_deref(), Some(QUESTION_FIRST_TEXT));
    assert!(h.sent().is_empty());
    h.click_control(ANSWER_ID);
    assert_eq!(h.chosen(), Vec::<String>::new());
    h.present();

    h.click_control(&Harness::act("cancel"));
    assert!(h.sent().is_empty(), "opening it began a new guard");
    advance(h.cx, ASK_GUARD);
    h.click_control(&Harness::act("cancel"));
    assert_eq!(
        h.responses().0,
        [Response("q1".into(), QuestionAction::Cancel, Vec::new())]
    );
    h.send(settled(&coffee("q1"), QuestionOutcome::Cancelled));
    h.present();
    assert_eq!(h.send_refusal(), None, "the reason went with the question");
    assert_eq!(h.draft_text(), "use 2");
    assert!(h.editor_focused());
}

/// Why: text can reach the editor without a key, and a form left open over it would hide what the user now has there.
///
/// Spec: a second key pressed before any frame shows the first is typing too, and so is one from an input method. A
/// file dropped on the pane makes the form a strip.
#[gpui::test]
fn whatever_fills_the_editor_puts_the_form_away(cx: &mut TestAppContext) {
    let mut app = cx.new_app();
    let mut h = Harness::waiting(&mut app);
    h.ask_open(coffee("q1"));
    // No native key: an input method committed it.
    keys(h.cx, "2");
    assert_eq!(h.draft_text(), "2");
    assert!(!h.dock_drawn());
    app.quit();

    let mut app = cx.new_app();
    let mut h = Harness::waiting(&mut app);
    h.ask_open(coffee("q1"));
    h.cx.update(|window, cx| {
        let composer = h.view.read(cx).composer_state().expect("the editor");
        composer.set_text("u".to_owned(), window, cx);
        window.dispatch_event(keyboard_event("2", false), cx);
        window.dispatch_event(keyboard_event("enter", false), cx);
    });
    settle(h.cx);
    assert!(h.sent().is_empty());
    assert!(!h.dock_drawn());
    app.quit();

    let mut app = cx.new_app();
    let mut h = Harness::waiting(&mut app);
    h.ask_open(coffee("q1"));
    h.drop_file(&real_file());
    h.present();
    assert!(!h.dock_drawn());
    app.quit();
}

/// Why: the maintainer's decision for a session that asked while the user was elsewhere: choosing it is the moment they
/// wait for it, so its question should be open. What was typed there before leaving is not typing now.
///
/// Spec: a form that arrives behind another tab isn't decided there. With the empty editor focused by the switch back,
/// it opens in the first frame, even right after typing, and its guard runs from that frame. With a draft it stays a
/// strip.
#[gpui::test]
fn a_form_found_on_coming_back_opens_at_once(cx: &mut TestAppContext) {
    for draft in ["", "later"] {
        let mut app = cx.new_app();
        let mut h = Harness::waiting(&mut app);
        h.type_in("x");
        keys(h.cx, "backspace");
        h.type_in(draft);
        h.show_tab(false);
        h.send(Event::QuestionRequested(coffee("q1")));
        advance(h.cx, ASK_GUARD * 2);
        h.show_tab(true);
        assert_eq!(h.dock_drawn(), draft.is_empty(), "{draft:?}");
        if draft.is_empty() {
            assert!(h.editor_focused());
            keyboard(&mut h, "down", false);
            keyboard(&mut h, "space", false);
            keyboard(&mut h, "enter", false);
            assert!(h.sent().is_empty(), "the time behind the tab doesn't count");
            advance(h.cx, ASK_GUARD);
            keyboard(&mut h, "enter", false);
            assert_eq!(
                h.responses().0,
                [submitted("q1", vec![answer("drink", chose(1))])]
            );
        }
        app.quit();
    }
}

/// An editor made again looks empty until the file becomes a chip. Its pending upload already counts as
/// work, both for a waiting form's first decision and for admission of a second offer (R-YC4WY, R-PRYFD).
#[gpui::test]
fn a_returning_chat_counts_an_upload_before_opening_a_form(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    h.drop_file(&real_file());
    let upload = h.upload(UploadSource::File(real_file()));
    let old = h.view.downgrade();
    h.show_other_session("s2");
    assert!(old.upgrade().is_none());
    h.remount();
    h.choose();
    assert!(h.editor_focused());
    assert_eq!(h.draft_text(), "");
    assert!(!upload.abandoned());
    h.attach(asking(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        vec![coffee("q1")],
    ));
    assert!(h.has_element(ANSWER_ID));
    assert!(!h.dock_drawn());
    h.drop_files(&vec![real_file(); 32]);
    h.assert_attachment_note("32 files not attached. 31/32 slots free.");
    upload.answer(Ok("/srv/up/file".into()));
    h.present();
    assert!(!h.dock_drawn());
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/up/file"]);
    h.assert_uploads_done();
}

/// Why: looking at a shell tab isn't leaving the session, so a form that stayed a strip must not take the editor's place
/// on the way back (R-YC4WY). Only another session makes that happen.
///
/// Spec: a form arrives over a draft and stays a strip. The draft goes, the user looks at another tab and comes back, and
/// it is still a strip.
#[gpui::test]
fn another_tab_does_not_open_a_form_that_stayed_a_strip(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    h.type_in("x");
    h.send(Event::QuestionRequested(coffee("q1")));
    h.present();
    assert!(!h.dock_drawn(), "the premise: a draft holds it back");
    keys(h.cx, "backspace");
    h.show_tab(false);
    advance(h.cx, ASK_GUARD * 2);
    h.show_tab(true);
    h.present();
    assert!(
        h.editor_focused(),
        "the premise: nothing else holds it back"
    );
    assert!(!h.dock_drawn());
}

// ---- Keys ----------------------------------------------------------------------------------------------------------

/// Why: a long form is answered from the keyboard alone, and the review is there so nothing goes out unread. The key
/// that led to it must not also send it.
///
/// Spec: digits pick, Enter goes on, and in a text box both type or go on. The steps' names and place show, and Skip
/// and Review now where they apply. Enter in the review sends only after a new guard, all of it at once. The review
/// names every field, says what was skipped and leads back to one with Edit.
#[gpui::test]
fn a_batch_is_answered_by_keyboard_and_reviewed_before_it_goes(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    h.ask_open(batch("q1"));
    assert!(h.status().starts_with("◆ Questions"), "{}", h.status());
    let (_, labels) = h.painted();
    for label in [
        "Question 1 of 5",
        "Question 1: Which scope?",
        "Question 5: How many rounds?",
    ] {
        assert!(labels.iter().any(|have| have == label), "{labels:?}");
    }
    assert!(h.control(&format!("{DOCK_GO_ID}-skip")).is_none());

    // Required and empty: Enter stays and says so.
    keyboard(&mut h, "enter", false);
    let (_, labels) = h.painted();
    assert!(
        labels
            .iter()
            .any(|label| label == "This answer is required"),
        "{labels:?}"
    );
    keyboard(&mut h, "2", false);
    assert_eq!(h.chosen(), ["Large"]);
    keyboard(&mut h, "enter", false);
    // Several may be chosen, and a second press takes one back.
    for key in ["1", "2", "3", "2"] {
        keyboard(&mut h, key, false);
    }
    assert_eq!(h.chosen(), ["Parser", "Tests"]);
    assert!(h.control(&format!("{DOCK_GO_ID}-review")).is_none());
    keyboard(&mut h, "enter", false);
    keyboard(&mut h, "1", false);
    assert_eq!(h.chosen(), ["Yes"]);
    assert!(
        h.control(&format!("{DOCK_GO_ID}-review")).is_some(),
        "what is left is optional"
    );
    keyboard(&mut h, "enter", false);
    // The text box has the keys now, digits included.
    h.type_in("2 of them");
    let (texts, _) = h.painted();
    let keys_now = "Enter Continue · Shift+Enter New line · Esc Leave field";
    assert!(texts.iter().any(|text| text == keys_now), "{texts:?}");
    keys(h.cx, "enter");
    h.click_control(&format!("{DOCK_GO_ID}-skip"));
    assert!(h.status().starts_with("◆ Review answers"), "{}", h.status());

    keyboard(&mut h, "enter", false);
    assert!(h.sent().is_empty(), "the review has to be seen first");
    let (texts, labels) = h.painted();
    for words in ["Skipped", "Submit answers ↵"] {
        assert!(texts.iter().any(|have| have == words), "{texts:?}");
    }
    for words in ["Large", "Parser, Tests", "2 of them", "Edit Which areas?"] {
        assert!(
            labels.iter().any(|have| have == words),
            "{words}: {labels:?}"
        );
    }
    h.click_control(&format!("{DOCK_GO_ID}-edit-0"));
    keyboard(&mut h, "1", false);
    keyboard(&mut h, "enter", false);
    h.present();
    assert!(h.status().starts_with("◆ Review answers"), "{}", h.status());
    advance(h.cx, ASK_GUARD);
    keyboard(&mut h, "enter", false);
    assert_eq!(
        h.responses().0,
        [submitted(
            "q1",
            vec![
                answer("scope", chose(0)),
                answer(
                    "areas",
                    QuestionValue::MultiChoice {
                        options: vec!["opt-0".into(), "opt-2".into()]
                    }
                ),
                answer("rename", QuestionValue::Boolean { value: true }),
                answer("notes", wrote("2 of them")),
            ]
        )]
    );
}

/// A paste can include the spaces on either side of an address. The user must be able to review
/// the exact address the agent will get, with neither space, before explicitly sending it.
#[gpui::test]
fn review_and_submit_use_the_trimmed_email(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    let email = text_field("email", "Email", Some(QuestionTextFormat::Email));
    h.ask_open(request("q1", vec![email, optional(text("notes", "Notes"))]));
    h.tab_to_text_box();
    let padded = " ada@example.com ";
    h.paste_text(padded);
    h.read(|view, cx| {
        assert_eq!(
            view.question_input_state().unwrap().text(cx).as_ref(),
            padded
        )
    });
    keys(h.cx, "enter");
    h.click_control(&format!("{DOCK_GO_ID}-skip"));
    // The send guard starts when the review has been presented. Inspecting labels alone
    // doesn't tell the dock that the user has seen the answers.
    h.present();
    assert!(h.status().starts_with("◆ Review answers"));
    let (_, labels) = h.painted();
    assert!(
        labels.iter().any(|label| label == "ada@example.com"),
        "{labels:?}"
    );
    assert!(h.sent().is_empty());
    advance(h.cx, ASK_GUARD);
    h.click_control(&Harness::act("submit"));
    assert_eq!(
        h.responses().0,
        [submitted(
            "q1",
            vec![answer("email", wrote("ada@example.com"))]
        )]
    );
}

/// Why: R-ATSYP. Stopping the turn withdraws the question. Escape gets there one visible step at a time, so the user
/// who only wants the form out of the way keeps the question. Ctrl+C is the key that clears a draft, and one press too
/// many must not cost the question.
///
/// Spec: Escape leaves the form's text box, and holding it down does no more. Pressed again, it makes the form a strip.
/// In the editor under it, Escape takes back a queued prompt if the host has one, and then stops the turn. Ctrl+C
/// clears a draft and never stops the turn. Stop turn does, also from the open form.
#[gpui::test]
fn escape_stops_a_turn_that_waits_on_a_form_and_ctrl_c_never_does(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(holding(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        &["queued"],
    ));
    h.choose();
    advance(h.cx, IDLE_AFTER);
    h.ask_open(request("q1", vec![text("name", "Which name?")]));
    keys(h.cx, "tab");
    let in_box = |h: &mut Harness<'_>| {
        let state = h.read(|view, _| view.question_input_state()).unwrap();
        h.cx.update(|window, cx| state.focus_handle(cx).is_focused(window))
    };
    assert!(in_box(&mut h), "Tab moves into the form");
    h.type_in("main");
    keys(h.cx, "ctrl-c");
    assert!(h.sent().is_empty());
    press_shown(h.cx, "escape", false);
    assert!(h.dock_drawn() && !in_box(&mut h));
    press_shown(h.cx, "escape", true);
    assert!(h.dock_drawn(), "one step for one press");
    press_shown(h.cx, "escape", false);
    assert!(!h.dock_drawn());
    assert!(h.editor_focused());
    assert!(h.sent().is_empty());

    press_shown(h.cx, "escape", false);
    assert_eq!(h.sent(), [retract(1)]);
    h.send(retracted(&[], 1, 1));
    keys(h.cx, "ctrl-c");
    assert_eq!(h.draft_text(), "", "the premise: the prompt was cleared");
    keys(h.cx, "ctrl-c");
    assert!(h.sent().is_empty(), "Ctrl+C stops nothing");
    press_shown(h.cx, "escape", false);
    assert_eq!(h.sent(), [stop(1)]);
    h.click_control(STOP_TURN_ID);
    assert_eq!(h.sent(), [stop(1)]);
    h.click_control(ANSWER_ID);
    // A click counts only over a frame the user has seen, and the open form is a new one.
    h.present();
    h.click_control(STOP_TURN_ID);
    assert_eq!(h.sent(), [stop(1)]);
}

/// Withdrawal changes neither the turn nor the closed dock. Ctrl+C must wait until the user sees
/// the question gone, or a harmless key could end running commands (R-DBDAA, R-TS3VJ).
#[gpui::test]
fn ctrl_c_waits_for_a_minimized_questions_withdrawal_to_be_shown(cx: &mut TestAppContext) {
    for redraw in [false, true] {
        let mut app = cx.new_app();
        let mut h = Harness::waiting(&mut app);
        let form = access_question(true);
        h.ask_open(form.clone());
        h.click_control(MINIMIZE_ID);
        h.present();
        assert!(!h.dock_drawn() && h.editor_focused());
        assert_eq!(h.draft_text(), "");
        assert_eq!(h.read(|v, _| v.escape_shows_a_queued_prompt()), Some(false));
        let withdrawn = settled(&form, QuestionOutcome::Withdrawn);
        if redraw {
            h.send(withdrawn);
            test_support::redraw(h.cx);
            // None means the stop target has no presented snapshot, even though the turn is unchanged.
            assert_eq!(h.read(|v, _| v.escape_shows_a_queued_prompt()), None);
            h.cx.simulate_keystrokes("ctrl-c");
        } else {
            // Unlike ordinary key dispatch, this cannot redraw between withdrawal and Ctrl+C.
            let view = h.view.clone();
            h.cx.update(|window, cx| {
                view.update(cx, |v, cx| {
                    v.deliver_now(withdrawn, cx);
                    assert_eq!(v.escape_shows_a_queued_prompt(), Some(false));
                    v.interrupt_before_draw(window, cx);
                });
            });
        }
        settle(h.cx);
        assert!(h.sent().is_empty());
        h.present();
        keys(h.cx, "ctrl-c");
        assert_eq!(h.sent(), [stop(1)]);
        app.quit();
    }
}

/// A user stopping a question may still need a server the agent started earlier. The help must
/// explain that risk before the click, without claiming that any particular command will stop.
#[gpui::test]
fn stop_turn_help_warns_about_commands_from_earlier_turns(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    h.ask_open(coffee("q1"));
    let at = h.control(STOP_TURN_ID).expect("Stop turn").bounds.center();
    h.rest_on(at);
    advance(h.cx, crate::layers::HOVER_DELAY);
    let help =
        h.cx.update(|window, cx| crate::layers::shown_tooltip(window, cx))
            .unwrap();
    assert_eq!(
        help.text.as_ref(),
        "Stop the agent's turn and withdraw its questions.\n\nStopping a turn, including with Esc, can also end commands started in earlier turns."
    );
}

/// Why: R-HCKBW, R-G9KB0. The Stop turn button stays where it is when one turn's form gives way to the next turn's, so
/// a press that began over the first would stop the second.
///
/// Spec: the mouse goes down on Stop turn while turn 1 waits on a form. Turn 2 starts and asks one of its own, and its
/// frame is shown with the button still under the pointer. Letting go sends nothing. A whole new click stops turn 2.
#[gpui::test]
fn stop_turn_leaves_alone_a_turn_that_came_under_the_press(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
    h.choose();
    // With a draft just typed, neither form opens over the editor, so the button stays in one place.
    h.type_in("draft");
    let first = request("q1", vec![text("name", "Which name?")]);
    h.ask(first.clone());
    let button = |h: &mut Harness<'_>| h.control(STOP_TURN_ID).expect("Stop turn").bounds;
    let at = button(&mut h).center();
    h.cx.simulate_mouse_down(at, gpui::MouseButton::Left, Modifiers::none());
    settle(h.cx);

    h.fake().output(settled(&first, QuestionOutcome::Cancelled));
    h.fake().output(turn_one_done());
    h.fake().output(DirectAgentOutput::TurnStarted {
        turn: 2,
        started_at_ms: 1,
    });
    h.ask(request("q2", vec![text("name", "Which name?")]));
    assert!(
        button(&mut h).contains(&at),
        "the premise: the pointer is still over the button"
    );
    h.cx.simulate_mouse_up(at, gpui::MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert!(h.sent().is_empty(), "the press was aimed at turn 1");
    h.click_control(STOP_TURN_ID);
    assert_eq!(h.sent(), [stop(2)]);
}

/// Why: a held key and an input method's commit were never aimed at the form (R-K1HWE). A held arrow may go on moving
/// the highlight, since that decides nothing.
///
/// Spec: past the guard, repeats of Space, a digit and Enter pick and send nothing, and neither does a digit without a
/// key of its own. Repeats of Down keep moving. An arrow held since before the form opened doesn't take it up.
#[gpui::test]
fn only_fresh_presses_of_real_keys_pick_and_send(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    h.ask_open(coffee("q1"));
    keyboard(&mut h, "down", true);
    assert!(h.editor_focused(), "a held arrow takes nothing up");
    keyboard(&mut h, "down", false);
    keyboard(&mut h, "down", true);
    for key in ["space", "1", "enter"] {
        keyboard(&mut h, key, true);
    }
    keys(h.cx, "1");
    assert_eq!(h.chosen(), Vec::<String>::new());
    assert!(h.sent().is_empty());
    keyboard(&mut h, "space", false);
    assert_eq!(h.chosen(), ["Tea"], "two steps down from the first");
}

// ---- What an answer needs -------------------------------------------------------------------------------------------

/// Why: R-K1HWE. What ends the wait can't be taken back, so a press begun on something else, or on this button before
/// anyone could read the form, must not do it.
///
/// Spec: each of Submit, Decline and Cancel question: a click within the guard does nothing, nor does a press that began
/// within it and ended after. A whole click after it sends that action once. Only Submit carries answers.
#[gpui::test]
fn what_ends_the_wait_needs_a_whole_click_after_the_guard(cx: &mut TestAppContext) {
    for (name, action) in [
        ("submit", QuestionAction::Submit),
        ("decline", QuestionAction::Decline),
        ("cancel", QuestionAction::Cancel),
    ] {
        let mut app = cx.new_app();
        let mut h = Harness::waiting(&mut app);
        h.ask(coffee("q1"));
        h.click_control(&format!("{DOCK_ROW_ID}-0-0"));
        h.click_control(&Harness::act(name));
        assert!(h.sent().is_empty(), "{name}: within the guard");
        let at = h.control(&Harness::act(name)).unwrap().bounds.center();
        h.cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        advance(h.cx, ASK_GUARD);
        h.cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        settle(h.cx);
        assert!(h.sent().is_empty(), "{name}: pressed within the guard");
        h.click_control(&Harness::act(name));
        let answers = match action {
            QuestionAction::Submit => vec![answer("drink", chose(0))],
            QuestionAction::Decline | QuestionAction::Cancel => Vec::new(),
        };
        assert_eq!(
            h.responses().0,
            [Response("q1".into(), action, answers)],
            "{name}"
        );
        app.quit();
    }
}

/// Why: R-N40W8, R-K1HWE. Double-clicking Next or Review as Submit appears in the same corner—or double-clicking
/// anywhere as a form opens—can land its second click past `ASK_GUARD` (400 ms) inside macOS's 500 ms default
/// double-click window. Submit, Decline, and Cancel cannot be taken back, while stepping with Next, Back, and Skip
/// sends nothing and should stay fast.
///
/// Spec: once the 400 ms guard has elapsed, a press with `click_count: 2` on Submit, Decline, or Cancel sends nothing,
/// leaves the form open, and does not move keyboard focus onto the button regardless of whether clicks focus controls;
/// a fresh single click then sends that action once. On a multi-step form, Next, Back, and Skip still respond to a
/// `click_count: 2` click so rapid stepping stays responsive.
#[gpui::test]
fn a_double_click_never_submits_declines_or_cancels_a_form_but_steps_stay_fast(
    cx: &mut TestAppContext,
) {
    for focuses in [true, false] {
        for (name, action) in [
            ("submit", QuestionAction::Submit),
            ("decline", QuestionAction::Decline),
            ("cancel", QuestionAction::Cancel),
        ] {
            let mut app = cx.new_app();
            let mut h = Harness::waiting(&mut app);
            h.cx.update(|_, cx| crate::focus::set_click_focuses_controls(focuses, cx));
            h.ask_open(coffee("q1"));
            h.click_control(&format!("{DOCK_ROW_ID}-0-0"));
            let before_focus = test_support::focused_id(h.cx);
            let at = h.control(&Harness::act(name)).unwrap().bounds.center();

            test_support::click_again(h.cx, at);
            assert!(
                h.sent().is_empty(),
                "focuses={focuses} {name}: second click of a double-click must send nothing"
            );
            assert!(
                h.dock_drawn(),
                "focuses={focuses} {name}: form must stay open"
            );
            assert_eq!(
                test_support::focused_id(h.cx),
                before_focus,
                "focuses={focuses} {name}: ignored double-click must not move focus"
            );

            h.click_control(&Harness::act(name));
            let answers = match action {
                QuestionAction::Submit => vec![answer("drink", chose(0))],
                QuestionAction::Decline | QuestionAction::Cancel => Vec::new(),
            };
            assert_eq!(
                h.responses().0,
                [Response("q1".into(), action, answers)],
                "focuses={focuses} {name}: a fresh click answers once"
            );
            app.quit();
        }
    }

    // Navigation controls (`Next`, `Back`, `Skip`) send nothing and remain fast on rapid clicks.
    let mut app = cx.new_app();
    let mut h = Harness::waiting(&mut app);
    h.ask_open(batch("q1"));
    keyboard(&mut h, "1", false);
    let next = h
        .control(&format!("{DOCK_GO_ID}-next"))
        .expect("premise: Next button is drawn on step 1")
        .bounds
        .center();
    test_support::click_again(h.cx, next);
    let (_, labels) = h.painted();
    assert!(
        labels.iter().any(|label| label == "Question 2 of 5"),
        "Next accepts click_count: 2 ({labels:?})"
    );
    let back = h
        .control(&format!("{DOCK_GO_ID}-back"))
        .expect("premise: Back button is drawn on step 2")
        .bounds
        .center();
    test_support::click_again(h.cx, back);
    let (_, labels) = h.painted();
    assert!(
        labels.iter().any(|label| label == "Question 1 of 5"),
        "Back accepts click_count: 2 ({labels:?})"
    );
    // Advance to step 2 (required) and step 3 (required) and step 4 (optional) so Skip is offered.
    h.click_control(&format!("{DOCK_GO_ID}-next"));
    keyboard(&mut h, "1", false);
    h.click_control(&format!("{DOCK_GO_ID}-next"));
    keyboard(&mut h, "1", false);
    h.click_control(&format!("{DOCK_GO_ID}-next"));
    let skip = h
        .control(&format!("{DOCK_GO_ID}-skip"))
        .expect("premise: Skip button is drawn on optional step 4")
        .bounds
        .center();
    test_support::click_again(h.cx, skip);
    let (_, labels) = h.painted();
    assert!(
        labels.iter().any(|label| label == "Question 5 of 5"),
        "Skip accepts click_count: 2 ({labels:?})"
    );
    assert!(h.sent().is_empty(), "navigation sent no answer");
    app.quit();
}

/// Why: R-YC4WY. The first press on a form that opened by itself moves focus into it, and the editor goes away at that
/// moment. The controls once got a new identity from that, in the middle of the click, so the first click did nothing.
///
/// Spec: with focus in the editor and a form open and past its guard, one click on an option picks it and one click on
/// Decline sends it, whether or not the platform's clicks focus buttons.
#[gpui::test]
fn the_first_click_on_a_form_counts(cx: &mut TestAppContext) {
    for focuses in [true, false] {
        let mut app = cx.new_app();
        let mut h = Harness::waiting(&mut app);
        h.cx.update(|_, cx| crate::focus::set_click_focuses_controls(focuses, cx));
        h.ask_open(coffee("q1"));
        h.click_control(&format!("{DOCK_ROW_ID}-0-1"));
        assert_eq!(h.chosen().len(), 1, "clicks focus buttons: {focuses}");
        app.quit();

        let mut app = cx.new_app();
        let mut h = Harness::waiting(&mut app);
        h.cx.update(|_, cx| crate::focus::set_click_focuses_controls(focuses, cx));
        h.ask_open(coffee("q1"));
        h.click_control(&Harness::act("decline"));
        assert_eq!(
            h.responses().0,
            [Response("q1".into(), QuestionAction::Decline, Vec::new())],
            "clicks focus buttons: {focuses}"
        );
        app.quit();
    }
}

/// Why: R-P8XKC. The prompt strip's hint says that Enter sends and Escape cancels the turn. While a form waits
/// neither is true, and a user who believed it would lose the turn or wonder where their prompt went.
///
/// Spec: with nothing else to show there, the hint is up during a turn, gone while a form waits, open or as a strip,
/// and back once the form is settled.
#[gpui::test]
fn the_key_hint_goes_while_a_form_waits(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    let hinted = |h: &mut Harness<'_>| {
        let (_, labels) = h.painted();
        labels.iter().any(|label| label.contains("Enter sends"))
    };
    assert!(hinted(&mut h));
    let asked = coffee("q1");
    h.ask_open(asked.clone());
    assert!(!hinted(&mut h), "open");
    press_shown(h.cx, "escape", false);
    assert!(!h.dock_drawn());
    assert!(!hinted(&mut h), "as a strip");
    h.send(settled(&asked, QuestionOutcome::Withdrawn));
    assert!(hinted(&mut h), "settled");
}

/// Why: as for a permission request, whatever hid the form also hid what the next key would answer (R-K1HWE). Each of
/// these used to be missed once for permissions.
///
/// Spec: with an option picked and the guard over, every cover starts the guard again once it is gone. The answers stay.
#[gpui::test]
fn a_cover_restarts_the_forms_guard(cx: &mut TestAppContext) {
    use crate::approvals::region_tests::waiting;
    for (name, cover) in [
        ("veil", Cover::Veil),
        ("dialog", Cover::Dialog),
        ("inactive", Cover::Inactive),
        ("pinned inactive", Cover::PinnedInactive),
        ("tab", Cover::Tab),
        ("approval card", Cover::ApprovalCard),
    ] {
        let mut app = cx.new_app();
        let mut h = harness_with(&mut app, vec![waiting(&[])]);
        h.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
        h.choose();
        advance(h.cx, IDLE_AFTER);
        h.ask_open(coffee("q1"));
        keyboard(&mut h, "down", false);
        keyboard(&mut h, "space", false);
        let uncover = h.cover(cover);
        if matches!(
            cover,
            Cover::Inactive | Cover::PinnedInactive | Cover::Dialog
        ) {
            test_support::frame(h.cx);
            h.check_actions(AskLook::Dimmed, "Submit");
        }
        advance(h.cx, ASK_GUARD * 2);
        uncover(&mut h);
        assert!(h.dock_drawn(), "{name}: the premise: the form is back");
        keyboard(&mut h, "enter", false);
        assert!(h.sent().is_empty(), "{name}: drawn but not shown yet");
        h.present();
        advance(h.cx, ASK_GUARD - Duration::from_millis(1));
        keyboard(&mut h, "enter", false);
        assert!(
            h.sent().is_empty(),
            "{name}: the guard runs its full length"
        );
        advance(h.cx, Duration::from_millis(1));
        keyboard(&mut h, "enter", false);
        assert_eq!(
            h.responses().0,
            [submitted("q1", vec![answer("drink", chose(1))])],
            "{name}"
        );
        app.quit();
    }
}

impl Harness<'_> {
    /// Exercise Escape and withdrawal from the same button. Remove the cover even on the Escape
    /// path and verify an open form's guard expired, or it could mask Enter sending an answer.
    fn return_from_card(&mut self, id: &str, target: &str) {
        use crate::test_support::focused_id;
        let open = self.dock_drawn();
        for escape in [true, false] {
            self.tab_to(id);
            self.approvals(&["card"], &[]);
            self.present();
            // The submission buttons' IDs change with the guard, but focus must stay put.
            assert!(self.control(id).unwrap().flags.focused);
            keys(self.cx, crate::actions::FOCUS_APPROVAL_CHORD);
            assert_eq!(
                focused_id(self.cx).as_deref(),
                Some("approval-card-from-copy")
            );
            if escape {
                keys(self.cx, "escape");
                assert_eq!(focused_id(self.cx).as_deref(), Some(target));
                assert_eq!(self.has_element(DOCK_BLOCKED_ID), open);
            }
            self.approvals(&[], &["card"]);
            self.present();
            advance(self.cx, ASK_GUARD);
            if open {
                assert!(self.control(&Self::act("decline")).unwrap().flags.click);
            }
            assert_eq!(focused_id(self.cx).as_deref(), Some(target));
            keyboard(self, "enter", false);
            assert_eq!(focused_id(self.cx).as_deref(), Some(target));
            assert!(self.sent().is_empty());
            assert!(self.helm.commands().is_empty());
        }
    }
}

/// Stop turn sits outside the question and can withdraw a minimized answer. Returning
/// home isn't safe either when Enter there submits a selection. Return to the controls
/// group in both cases, leaving a deliberate Tab back to Stop and Enter effective.
#[gpui::test]
fn approval_return_skips_stop_turn_with_unsent_answers(cx: &mut TestAppContext) {
    use crate::approvals::region_tests::waiting;

    let mut h = harness_with(cx, vec![waiting(&[])]);
    h.cx.update(crate::approvals::region::install);
    h.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
    h.choose();
    advance(h.cx, IDLE_AFTER);
    h.ask_open(coffee("drink"));
    keyboard(&mut h, "2", false);
    assert_eq!(h.chosen(), ["Cappuccino"]);
    h.return_from_card(STOP_TURN_ID, DOCK_CONTROLS_ID);
    assert_eq!(h.chosen(), ["Cappuccino"]);

    h.click_control(MINIMIZE_ID);
    h.present();
    assert!(!h.dock_drawn());
    h.return_from_card(STOP_TURN_ID, DOCK_CONTROLS_ID);
    h.tab_to(STOP_TURN_ID);
    crate::layers_tests::cancel_card_warning(h.cx);
    h.present();
    assert_eq!(
        test_support::focused_id(h.cx).as_deref(),
        Some(DOCK_CONTROLS_ID)
    );
    keyboard(&mut h, "enter", false);
    assert!(!h.dock_drawn());
    assert!(h.sent().is_empty());
    h.click_control(ANSWER_ID);
    h.present();
    assert_eq!(h.chosen(), ["Cappuccino"]);
    h.tab_to(STOP_TURN_ID);
    h.present();
    keyboard(&mut h, "enter", false);
    assert_eq!(h.sent(), [stop(1)]);
}

/// A new blocking form can leave the dock empty of edits while Stop would still
/// withdraw the write-in behind it. The mark lasts until that question goes away.
#[gpui::test]
fn stop_turn_counts_a_displaced_write_in(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    let optional = access_question(false);
    h.ask(optional.clone());
    h.click_control(ANSWER_ID);
    h.tab_to_text_box();
    h.type_in("work only");
    assert_eq!(
        h.read(|view, cx| view.question_input_state().unwrap().text(cx).to_string()),
        "work only"
    );
    h.ask(coffee("urgent"));
    if !h.dock_drawn() {
        h.click_control(ANSWER_ID);
    }
    assert!(
        h.control(&Harness::act("decline")).is_some(),
        "the blocking question displaced the submit-only form"
    );
    assert!(h.chosen().is_empty());
    let marked = |h: &mut Harness<'_>| {
        h.tab_to(STOP_TURN_ID);
        let stop = test_support::focused_handle(h.cx);
        h.cx.update(|window, cx| focus::is_destructive(&stop, window, cx))
    };
    assert!(marked(&mut h));
    h.send(settled(&optional, QuestionOutcome::Withdrawn));
    h.present();
    assert!(!marked(&mut h));
}

/// Returning to Skip loses even a half-typed number. Clear selection on a write-in has the same
/// problem, and returning home instead can submit that answer once the approval is gone.
/// Both Escape and withdrawal should leave Enter harmless and the original action a Tab walk away.
#[gpui::test]
fn a_card_skips_controls_that_clear_an_optional_answer(cx: &mut TestAppContext) {
    use crate::approvals::region_tests::waiting;

    let steps = request(
        "steps",
        vec![optional(whole("count", "How many?")), text("why", "Why?")],
    );
    let mut drink = optional(choice("drink", "Which drink?", &["Tea", "Coffee"]));
    let QuestionFieldKind::Choice { other, .. } = &mut drink.kind else {
        unreachable!();
    };
    *other = true;
    let single = request("drink", vec![drink]);
    for (form, action, draft) in [(steps, "skip", "-"), (single, "clear-0", "juice")] {
        let mut app = cx.new_app();
        let mut h = harness_with(&mut app, vec![waiting(&[])]);
        h.cx.update(crate::approvals::region::install);
        h.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
        h.choose();
        advance(h.cx, IDLE_AFTER);
        h.ask_open(form);
        h.tab_to_text_box();
        h.type_in(draft);
        let field = |h: &mut Harness<'_>| {
            h.read(|view, cx| view.question_input_state().unwrap().text(cx).to_string())
        };
        assert_eq!(field(&mut h), draft);
        let id = format!("{DOCK_GO_ID}-{action}");
        h.return_from_card(&id, DOCK_ID);
        assert_eq!(field(&mut h), draft);
        h.tab_to(&id);
        keyboard(&mut h, "enter", false);
        if action == "skip" {
            h.tab_to(&format!("{DOCK_GO_ID}-back"));
            keyboard(&mut h, "enter", false);
        } else {
            assert!(h.control(&id).is_none());
        }
        assert_eq!(field(&mut h), "");
        assert!(h.sent().is_empty());
        app.quit();
    }
}

/// Decline and Cancel lose the whole form. Skip and Clear lose just one answer.
/// All four need a neutral return even when no text box has been touched.
#[gpui::test]
fn a_card_preserves_a_choice_without_writing(cx: &mut TestAppContext) {
    use crate::approvals::region_tests::waiting;

    for batch in [false, true] {
        let mut app = cx.new_app();
        let mut h = harness_with(&mut app, vec![waiting(&[])]);
        h.cx.update(crate::approvals::region::install);
        h.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
        h.choose();
        advance(h.cx, IDLE_AFTER);
        let mut form = coffee("drink");
        form.fields[1].required = batch;
        h.ask_open(form);
        keyboard(&mut h, "2", false);
        assert_eq!(h.chosen(), ["Cappuccino"]);
        let action = if batch { "skip" } else { "clear-0" };
        for id in [
            Harness::act("decline"),
            Harness::act("cancel"),
            format!("{DOCK_GO_ID}-{action}"),
        ] {
            h.return_from_card(&id, DOCK_ID);
            assert_eq!(h.chosen(), ["Cappuccino"]);
        }
        app.quit();
    }
}

/// The agent's suggestion leaves Skip and both exits
/// safe. Typing in the required field puts that answer at risk even from the review, where the
/// field is gone and the normal home is Submit.
#[gpui::test]
fn a_card_skips_decline_and_cancel_after_typing(cx: &mut TestAppContext) {
    use crate::approvals::region_tests::waiting;

    let mut h = harness_with(cx, vec![waiting(&[])]);
    h.cx.update(crate::approvals::region::install);
    h.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
    h.choose();
    advance(h.cx, IDLE_AFTER);
    let mut form = suggested("commands", "build");
    form.fields[0].required = false;
    form.fields.push(text("why", "Why?"));
    h.ask_open(form);
    h.tab_to_text_box();
    assert_eq!(
        h.read(|view, cx| view.question_input_state().unwrap().text(cx).to_string()),
        "build"
    );
    let cancel = Harness::act("cancel");
    let decline = Harness::act("decline");
    let skip = format!("{DOCK_GO_ID}-skip");
    for id in [&cancel, &decline, &skip] {
        h.tab_to(id);
        let button = test_support::focused_handle(h.cx);
        assert!(
            !h.cx
                .update(|window, cx| focus::is_destructive(&button, window, cx)),
            "{id}"
        );
    }
    keyboard(&mut h, "enter", false);
    h.tab_to_text_box();
    h.type_in("keep this");
    assert_eq!(
        h.read(|view, cx| view.question_input_state().unwrap().text(cx).to_string()),
        "keep this"
    );
    for id in [&cancel, &decline] {
        h.return_from_card(id, DOCK_ID);
        assert_eq!(
            h.read(|view, cx| view.question_input_state().unwrap().text(cx).to_string()),
            "keep this"
        );
    }
    h.tab_to_text_box();
    keys(h.cx, "enter");
    h.present();
    assert!(h.status().starts_with("◆ Review answers"));
    for id in [&decline, &cancel] {
        h.return_from_card(id, DOCK_ID);
        assert!(h.painted().1.iter().any(|label| label == "keep this"));
    }
    h.tab_to(&cancel);
    keyboard(&mut h, "enter", false);
    assert_eq!(
        h.responses().0,
        [Response(
            "commands".into(),
            QuestionAction::Cancel,
            Vec::new()
        )]
    );
}

/// A command can wait for permission while the user picks a drink. The activity line counts both
/// waits and Tab lets a number answer the permission without changing the selected drink.
#[gpui::test]
fn a_permission_request_keeps_the_open_form(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    h.ask_open(coffee("q1"));
    keyboard(&mut h, "1", false);
    h.send(Event::PermissionRequested(three_way_ask("r1", None)));
    h.present();
    assert!(h.dock_drawn());
    assert!(test_support::drawn(h.cx, ASK_BAR_ID));
    assert!(h.status().contains("2 waiting"), "{}", h.status());
    advance(h.cx, ASK_GUARD);
    keys(h.cx, "tab");
    keyboard(&mut h, "2", false);
    assert_eq!(h.sent(), [answered("r1", "o-always")]);
    h.send(resolved("r1", "o-always"));
    h.present();
    assert!(h.dock_drawn());
    assert_eq!(h.chosen(), ["Espresso"]);
}

/// A replacement request or late acknowledgement must never restore an older answer.
/// Escape and answering both return to the field immediately, even before the agent replies.
#[gpui::test]
fn permission_navigation_preserves_edits_across_requests(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    h.ask_open(request("q1", vec![text("name", "Which name?")]));
    keys(h.cx, "tab");
    h.type_in("keep");
    let input = h.read(|view, _| view.question_input_state()).unwrap();
    h.send(Event::PermissionRequested(three_way_ask("r1", None)));
    h.present();
    advance(h.cx, ASK_GUARD);
    h.type_in("a");
    keys(h.cx, "tab");
    assert!(option_node(&test_support::frame(h.cx), 0).flags.focused);
    keys(h.cx, "escape");
    assert!(h.cx.update(|window, cx| input.focus_handle(cx).is_focused(window)));
    h.type_in("b");
    assert!(h.sent().is_empty());
    h.send(resolved("r1", "o-no"));
    h.send(Event::PermissionRequested(three_way_ask("r2", None)));
    h.present();
    advance(h.cx, ASK_GUARD);
    keys(h.cx, "tab");
    pick_answer(&mut h, "down", 1);
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [answered("r2", "o-always")]);
    assert!(h.cx.update(|window, cx| input.focus_handle(cx).is_focused(window)));
    h.type_in("c");
    h.send(resolved("r2", "o-always"));
    h.present();
    assert_eq!(h.read(|_, cx| input.text(cx).to_string()), "keepabc");
}

/// Choosing the session is different from returning from a permission request. Even if the last
/// edit was in a mixed step's text box, the session's home target must still take a choice by number.
#[gpui::test]
fn choosing_the_session_returns_to_choices_after_editing_optional_text(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    h.ask_open(coffee("q1"));
    keyboard(&mut h, "2", false);
    let input = h.read(|view, _| view.question_input_state()).unwrap();
    h.cx.update(|window, cx| {
        focus::focus_control(&input.focus_handle(cx), &focus::Mark::take(cx), window, cx);
    });
    settle(h.cx);
    h.type_in("table ");
    assert!(h.cx.update(|window, cx| input.focus_handle(cx).is_focused(window)));
    assert_eq!(h.read(|_, cx| input.text(cx).to_string()), "table ");
    h.choose();
    keyboard(&mut h, "1", false);
    assert_eq!(h.chosen(), ["Espresso"]);
}

/// On a step with both choices and a text box, returning to the step alone would send the
/// next digit to the choices. A pointer answer must return to the box. Clearing the choice
/// afterwards deliberately moves back to the choices, where a digit picks again.
#[gpui::test]
fn clicking_permission_returns_to_the_mixed_steps_text_box(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    h.ask_open(coffee("q1"));
    keyboard(&mut h, "2", false);
    let input = h.read(|view, _| view.question_input_state()).unwrap();
    h.cx.update(|window, cx| {
        focus::focus_control(&input.focus_handle(cx), &focus::Mark::take(cx), window, cx);
    });
    settle(h.cx);
    h.type_in("table ");
    h.send(Event::PermissionRequested(three_way_ask("r1", None)));
    h.present();
    advance(h.cx, ASK_GUARD);
    h.click_option(0);
    assert_eq!(h.sent(), [answered("r1", "o-once")]);
    assert!(h.cx.update(|window, cx| input.focus_handle(cx).is_focused(window)));
    h.type_in("1");
    assert_eq!(h.read(|_, cx| input.text(cx).to_string()), "table 1");
    h.send(resolved("r1", "o-once"));
    h.present();
    h.click_control(&format!("{DOCK_GO_ID}-clear"));
    keyboard(&mut h, "1", false);
    assert_eq!(h.chosen(), ["Espresso"]);
}

/// Tab must still reach Submit after visiting permission answers. In an access review, returning
/// directly to Submit would also let a second Enter grant access without a deliberate focus move.
#[gpui::test]
fn permission_navigation_leaves_an_access_review_unsubmitted(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    h.ask_open(access_question(true));
    keyboard(&mut h, "1", false);
    keyboard(&mut h, "enter", false);
    h.present();
    h.send(Event::PermissionRequested(three_way_ask("r1", None)));
    h.present();
    advance(h.cx, ASK_GUARD);
    keys(h.cx, "tab");
    assert!(option_node(&test_support::frame(h.cx), 0).flags.focused);
    keys(h.cx, "escape");
    keyboard(&mut h, "enter", false);
    assert!(h.sent().is_empty());
    h.tab_to(&Harness::act("submit"));
    keys(h.cx, "tab");
    assert!(!option_node(&test_support::frame(h.cx), 0).flags.focused);
}

/// An input method can still hold a word that no edit event has reported. Keep the composing
/// field focused through the request and preserve the whole answer even across a remount.
#[gpui::test]
fn a_permission_request_keeps_the_composing_field(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    let asked = request("q1", vec![text("name", "Which name?")]);
    h.ask_open(asked.clone());
    keys(h.cx, "tab");
    h.type_in("a");
    let state = h.read(|view, _| view.question_input_state()).unwrap();
    h.cx.update(|window, cx| state.compose_for_test(Some("日本"), window, cx));
    h.send(Event::PermissionRequested(three_way_ask("r1", None)));
    h.present();
    assert!(h.cx.update(|window, cx| state.focus_handle(cx).is_focused(window)));
    h.send(resolved("r1", "o-always"));
    h.present();
    h.remount();
    h.attach(asking(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        vec![asked],
    ));
    h.choose();
    h.present();
    assert!(h.dock_drawn());
    let state = h.read(|view, _| view.question_input_state()).unwrap();
    assert_eq!(h.read(|_, cx| state.text(cx).to_string()), "a日本");
}

/// Why: a click into a form takes it up as much as a key does. It wasn't recorded, so the view made for the session on
/// coming back opened the form as if nobody had touched it, with the keys in an editor that isn't on screen (R-YC4WY).
///
/// Spec: with a form without options open by itself and a click in it, a view made again for the session has it open and
/// in use, though nothing was entered. A click on an option would prove nothing, since a pick is an answer and is kept.
#[gpui::test]
fn a_form_taken_up_by_a_click_is_still_in_use_on_coming_back(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    let asked = request("q1", vec![text("name", "Which name?")]);
    h.ask_open(asked.clone());
    let in_use = |h: &mut Harness<'_>| h.read(|view, _| view.question_input_state().is_some());
    assert!(!in_use(&mut h), "the premise: opening doesn't take it up");
    test_support::click(h.cx, DOCK_BODY_ID);
    h.present();
    assert!(in_use(&mut h), "the premise: the click does");
    h.remount();
    h.attach(asking(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        vec![asked],
    ));
    h.choose();
    h.present();
    assert!(h.dock_drawn());
    assert!(in_use(&mut h));
}

/// Why: with several forms waiting, answering one must bring the next without a detour through the editor, and never
/// let the key that answered the first answer the second.
///
/// Spec: of two forms the older shows and the line says two wait. When it is settled from the form, the second opens
/// with focus where typing goes and a guard of its own.
#[gpui::test]
fn the_next_form_follows_the_one_just_answered(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    h.ask_open(coffee("q1"));
    h.ask(request(
        "q2",
        vec![choice("size", "Which size?", &["S", "L"])],
    ));
    assert!(h.status().contains("2 waiting"), "{}", h.status());
    keyboard(&mut h, "1", false);
    keyboard(&mut h, "enter", false);
    assert_eq!(h.responses().0.len(), 1);
    h.send(answered_with(&coffee("q1"), vec![Some(chose(0)), None]));
    h.present();
    assert!(h.dock_drawn());
    let (_, labels) = h.painted();
    assert!(
        labels.iter().any(|label| label == "Which size?"),
        "{labels:?}"
    );
    assert!(!h.status().contains("waiting"), "{}", h.status());
    keyboard(&mut h, "down", false);
    keyboard(&mut h, "space", false);
    keyboard(&mut h, "enter", false);
    assert!(h.sent().is_empty(), "the second has a guard of its own");
    advance(h.cx, ASK_GUARD);
    keyboard(&mut h, "enter", false);
    assert_eq!(
        h.responses().0,
        [submitted("q2", vec![answer("size", chose(1))])]
    );
}

/// Why: R-K1HWE, R-YC4WY. The second form has the same buttons in the same places. Focus left on Decline from the first
/// would turn the Space that seems to pick an option into a Decline of a question the user has hardly read.
///
/// Spec: after Decline or Cancel question by keyboard, the next form opens with focus where typing goes. Past its
/// guard, Space picks an option and sends nothing.
#[gpui::test]
fn turning_one_form_down_leaves_the_next_alone(cx: &mut TestAppContext) {
    for (button, action) in [
        ("decline", QuestionAction::Decline),
        ("cancel", QuestionAction::Cancel),
    ] {
        let mut app = cx.new_app();
        let mut h = Harness::waiting(&mut app);
        h.ask_open(coffee("q1"));
        h.ask(coffee("q2"));
        h.tab_to(&Harness::act(button));
        keyboard(&mut h, "enter", false);
        assert_eq!(
            h.responses().0,
            [Response("q1".into(), action, Vec::new())],
            "{button}"
        );
        h.send(settled(&coffee("q1"), QuestionOutcome::Declined));
        h.present();
        assert!(h.dock_drawn(), "{button}");
        assert!(h.editor_focused(), "{button}");
        advance(h.cx, ASK_GUARD);
        keyboard(&mut h, "space", false);
        assert!(h.sent().is_empty(), "{button}");
        assert_eq!(h.chosen(), ["Espresso"], "{button}");
        app.quit();
    }
}

/// Why: the same press must not change its meaning because the guard started over. Someone who tabbed to Decline and
/// looked at another window would otherwise find their next Enter submitting.
///
/// Spec: focus on Decline is still there after the window was inactive, and Enter declines once the new guard is over.
#[gpui::test]
fn a_new_guard_leaves_focus_on_the_button_it_was_on(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    h.ask_open(coffee("q1"));
    keyboard(&mut h, "1", false);
    h.tab_to(&Harness::act("decline"));
    let uncover = h.cover(Cover::Inactive);
    uncover(&mut h);
    h.present();
    let decline = h.control(&Harness::act("decline")).unwrap();
    assert!(decline.flags.focused);
    keyboard(&mut h, "enter", false);
    assert!(h.sent().is_empty(), "the premise: there is a new guard");
    advance(h.cx, ASK_GUARD);
    keyboard(&mut h, "enter", false);
    assert_eq!(
        h.responses().0,
        [Response("q1".into(), QuestionAction::Decline, Vec::new())]
    );
}

// ---- After sending -------------------------------------------------------------------------------------------------

/// Why: an answer the supervisor didn't take is still the user's to send, with the reason in view. A refusal of an
/// earlier try must not unlock a later one, or the same answer could go twice.
///
/// Spec: a refusal naming the form and this submission shows its words and unlocks the form with everything entered,
/// under a new guard. One that names another submission or form changes nothing. An edit takes the words away, and the
/// next try has another ID.
#[gpui::test]
fn a_refused_answer_can_be_corrected_and_sent_again(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    h.ask_open(coffee("q1"));
    keyboard(&mut h, "1", false);
    keyboard(&mut h, "enter", false);
    let (sent, first) = h.responses();
    assert_eq!(sent.len(), 1);
    h.refuse_answer("q1", "another", "Not this one");
    h.refuse_answer("q2", &first, "Not this one");
    assert_eq!(h.note().as_deref(), Some("Sending…"));
    keyboard(&mut h, "2", false);
    assert_eq!(h.chosen(), ["Espresso"], "locked while it is on its way");

    h.refuse_answer("q1", &first, "Too late \u{202e}");
    assert_eq!(h.note().as_deref(), Some("Too late <U+202E>"));
    assert_eq!(h.chosen(), ["Espresso"]);
    keyboard(&mut h, "enter", false);
    assert!(h.sent().is_empty(), "the reason has to be seen first");
    keyboard(&mut h, "2", false);
    assert_eq!(h.note(), None);
    advance(h.cx, ASK_GUARD);
    keyboard(&mut h, "enter", false);
    let (sent, second) = h.responses();
    assert_eq!(sent, [submitted("q1", vec![answer("drink", chose(1))])]);
    assert_ne!(first, second);
    h.refuse_answer("q1", &first, "Old news");
    assert_eq!(h.note().as_deref(), Some("Sending…"));
}

/// Why: R-R6TZG. A sent form keeps its options on screen but takes no more picks, and only the state says so to a user
/// who can't see that they stopped answering the pointer.
///
/// Spec: no option reports that it is unavailable while the form can be answered; each does while the answer is on its
/// way, the chosen one still as chosen; none does once a refusal opens the form again. The listener must also
/// go away while locked or a press could survive until after a refusal (R-665XY).
#[gpui::test]
fn the_options_say_they_are_unavailable_while_an_answer_is_sent(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    h.ask_open(coffee("q1"));
    keyboard(&mut h, "1", false);
    let states = |h: &mut Harness| -> Vec<bool> {
        test_support::frame(h.cx)
            .into_iter()
            // An option's words have an id under its own, so the role tells the options apart from them.
            .filter(|node| {
                node.role == Some(Role::RadioButton)
                    && node
                        .element_id
                        .as_deref()
                        .is_some_and(|id| id.starts_with(DOCK_ROW_ID))
            })
            .map(|node| {
                assert_eq!(node.flags.click, !node.disabled);
                node.disabled
            })
            .collect()
    };
    let before = states(&mut h);
    assert!(before.len() > 1, "the premise: the options are drawn");
    assert!(before.iter().all(|disabled| !disabled), "{before:?}");

    keyboard(&mut h, "enter", false);
    let (_, submission) = h.responses();
    let sending = states(&mut h);
    assert_eq!(sending.len(), before.len());
    assert!(sending.iter().all(|disabled| *disabled), "{sending:?}");
    assert_eq!(h.chosen(), ["Espresso"]);

    h.refuse_answer("q1", &submission, "Too late");
    assert_eq!(states(&mut h), before, "the form can be answered again");
}

/// Why: R-CZFGC. An answer can be refused while the user looks at another session. Its view is dropped then, since
/// nothing is on its way any more, and a form that came back without a word would look as if the answer was never sent.
///
/// Spec: a view made again after a refusal, or after a reconnect that found the form still waiting, shows the form with
/// its answers and says what became of the last one.
#[gpui::test]
fn what_became_of_an_answer_outlives_the_view(cx: &mut TestAppContext) {
    for refused in [true, false] {
        let mut app = cx.new_app();
        let mut h = Harness::waiting(&mut app);
        h.ask_open(coffee("q1"));
        keyboard(&mut h, "1", false);
        keyboard(&mut h, "enter", false);
        let (_, submission) = h.responses();
        let waits = || {
            asking(
                snapshot(Vec::new(), turn_one(), Vec::new()),
                vec![coffee("q1")],
            )
        };
        if refused {
            h.send(Event::QuestionResponseRefused {
                request_id: "q1".into(),
                submission_id: submission,
                text: "Too late".into(),
            });
        } else {
            h.fake().drop_proven_link();
            settle(h.cx);
            h.attach(waits());
        }
        let said = h.note();
        assert!(said.is_some());
        h.remount();
        h.attach(waits());
        h.choose();
        h.present();
        assert_eq!(h.chosen(), ["Espresso"], "refused: {refused}");
        assert_eq!(h.note(), said, "refused: {refused}");
        app.quit();
    }
}

/// Why: when the connection drops with an answer on its way, nobody knows whether it arrived. The next snapshot does,
/// and the user should be told what it means rather than answer twice or think they had.
///
/// Spec: while down, the form is locked and says the answer may not have arrived. A snapshot that still has the form
/// unlocks it with a note that it didn't, answers kept, after a new guard. One without the form means it was settled:
/// the form is gone and the editor is back.
#[gpui::test]
fn a_dropped_connection_is_settled_by_the_next_snapshot(cx: &mut TestAppContext) {
    for arrived in [false, true] {
        let mut app = cx.new_app();
        let mut h = Harness::waiting(&mut app);
        h.ask_open(coffee("q1"));
        keyboard(&mut h, "1", false);
        keyboard(&mut h, "enter", false);
        assert_eq!(h.responses().0.len(), 1);
        h.fake().drop_proven_link();
        settle(h.cx);
        h.present();
        assert_eq!(
            h.note().as_deref(),
            Some("The connection dropped while sending. Your response may not have arrived.")
        );
        let (history, waiting) = if arrived {
            let row = answered_with(&coffee("q1"), vec![Some(chose(0)), None]);
            (vec![row], Vec::new())
        } else {
            (Vec::new(), vec![coffee("q1")])
        };
        h.attach(asking(snapshot(history, turn_one(), Vec::new()), waiting));
        assert_eq!(h.dock_drawn(), !arrived);
        if arrived {
            assert!(h.editor_focused());
        } else {
            assert_eq!(
                h.note().as_deref(),
                Some(
                    "Your response didn't arrive before the connection dropped. The question is still waiting."
                )
            );
            assert_eq!(h.chosen(), ["Espresso"]);
            keyboard(&mut h, "enter", false);
            assert!(h.sent().is_empty(), "a new guard");
            advance(h.cx, ASK_GUARD);
            keyboard(&mut h, "enter", false);
            assert_eq!(h.responses().0.len(), 1);
        }
        app.quit();
    }
}

/// Why: R-F8PMQ. Closing a pane and opening it again keeps a prompt draft, and half a form is more work than that. But
/// an answer kept for one question must never turn up in another that happens to have its ID.
///
/// Spec: a view made again for the session shows the waiting form open where it was left, with its answers. With
/// another question under the same ID it starts empty.
#[gpui::test]
fn a_reopened_session_keeps_the_answers_of_the_same_form_only(cx: &mut TestAppContext) {
    for same in [true, false] {
        let mut app = cx.new_app();
        let mut h = Harness::waiting(&mut app);
        h.ask_open(batch("q1"));
        keyboard(&mut h, "2", false);
        keyboard(&mut h, "enter", false);
        keyboard(&mut h, "1", false);
        h.remount();
        h.choose();
        let mut again = batch("q1");
        if !same {
            again.fields[0].title = "Which area?".into();
        }
        h.attach(asking(
            snapshot(Vec::new(), turn_one(), Vec::new()),
            vec![again],
        ));
        h.present();
        if same {
            assert_eq!(h.chosen(), ["Parser"]);
            keys(h.cx, "tab");
            h.click_control("direct-agent-question-steps-0");
            assert_eq!(h.chosen(), ["Large"]);
        } else {
            assert!(h.dock_drawn(), "a new question over an empty editor");
            assert_eq!(h.chosen(), Vec::<String>::new());
        }
        app.quit();
    }
}

/// Why: a form of an agent that is gone can't be answered, and controls that look as if it could would leave the user
/// waiting for nothing.
///
/// Spec: when the agent ends with a form open, the form is gone at once. If the agent is restarted and its first form
/// happens to have the same ID and words, that form starts empty. Only the
/// user's choice before exit puts an answer at risk on Quit, even while the session list still
/// shows the previous run's exit.
#[gpui::test]
fn a_form_goes_with_its_agent(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    // The stream can lead the listing after Restart. Keep that race in the fixture.
    assert!(h.read(
        |_, cx| crate::session::current_store(cx).is_some_and(|store| {
            store
                .read(cx)
                .collections()
                .get::<farhelm_proto::ui_channel::SessionRow>("s1")
                .is_some_and(|row| row.info.agent_known_ended())
        })
    ));
    h.ask_open(coffee("q1"));
    assert!(h.read(|_, cx| crate::drafts::unfinished(cx)).is_empty());
    keyboard(&mut h, "1", false);
    assert_eq!(h.read(|_, cx| crate::drafts::unfinished(cx)), ["s1"]);
    assert!(!h.read(|_, cx| crate::drafts::replacement_loss("s1", cx)));
    h.send(Event::Exited {
        code: Some(0),
        signal: None,
    });
    h.present();
    assert!(!h.dock_drawn());
    assert!(h.control(ANSWER_ID).is_none());
    assert!(h.sent().is_empty());
    assert!(h.read(|_, cx| crate::drafts::unfinished(cx)).is_empty());

    h.fake().drop_proven_link();
    settle(h.cx);
    h.attach(of_run(
        FailedRun::Id([8; 16]),
        asking(
            snapshot(Vec::new(), turn_one(), Vec::new()),
            vec![coffee("q1")],
        ),
    ));
    h.present();
    assert!(!h.dock_drawn(), "focus was not in the editor");
    h.click_control(ANSWER_ID);
    assert_eq!(h.chosen(), Vec::<String>::new());
}

/// A submitted setting used to leave the editor before the agent refused it.
/// A blocking question takes precedence over the value and even over a missing
/// menu. Keep the exact draft and its file for a deliberate retry (R-P8XKC).
#[gpui::test]
fn a_blocking_form_keeps_typed_setting_values(cx: &mut TestAppContext) {
    for (meta, draft) in [
        (settings(), "/model carbon"),
        (settings(), "/model unknown"),
        (settings(), "/effort high"),
        (SessionMeta::default(), "/model carbon"),
        (models_with("neon", &[]), "/model carbon"),
    ] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.attach(advertising(snapshot(vec![], turn_one(), vec![]), meta));
        h.choose();
        h.attach_file(real_file(), "/srv/keep");
        assert!(h.editor_focused());
        h.type_in(draft);
        h.present();
        if h.menu_open() {
            keys(h.cx, "escape");
        }
        let form = coffee("q1");
        h.ask(form.clone());
        assert!(h.control(ANSWER_ID).is_some());
        assert!(h.editor_focused());
        assert!(!h.menu_open());
        assert_eq!(h.read(|v, _| v.chips()), ["/srv/keep"]);
        keys(h.cx, "enter");
        h.present();
        assert_eq!(
            h.send_refusal().as_deref(),
            Some(QUESTION_FIRST_TEXT),
            "{draft}"
        );
        assert_eq!(h.draft_text(), draft);
        assert_eq!(h.read(|v, _| v.chips()), ["/srv/keep"]);
        assert!(h.sent().is_empty());
        h.send(settled(&form, QuestionOutcome::Withdrawn));
        h.present();
        assert_eq!(h.send_refusal(), None);
        assert_eq!(h.draft_text(), draft);
        assert!(
            h.sent().is_empty(),
            "settling the form cannot submit the setting"
        );
        app.quit();
    }
}

/// Why: R-QHC43. The agent can't read a prompt before the answer, and a new conversation would take the question away
/// unanswered. The reason has to say that a question waits, since its form can be put away.
///
/// Spec: with a form waiting, neither an ordinary prompt nor `/clear` typed in the editor goes out. Each stays with its
/// reason, and the form still waits. Answering it retires its advice even if another form already waits.
#[gpui::test]
fn a_waiting_form_holds_back_a_prompt_and_a_clear(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    h.ask(coffee("q1"));
    h.type_in("hello");
    keys(h.cx, "enter");
    assert!(h.sent().is_empty());
    assert_eq!(h.send_refusal().as_deref(), Some(QUESTION_FIRST_TEXT));
    keys(h.cx, "ctrl-c");
    h.submit("/clear");
    assert!(h.sent().is_empty());
    assert_eq!(h.draft_text(), "/clear");
    assert_eq!(
        test_support::label(h.cx, CLEAR_REFUSAL_ID),
        Some(clear_refused(ClearObstacle::Question.reason()))
    );
    assert!(h.control(ANSWER_ID).is_some() || h.dock_drawn());
    h.ask(coffee("q2"));
    assert!(h.has_element(CLEAR_REFUSAL_ID));
    h.send(answered_with(&coffee("q1"), vec![Some(chose(0)), None]));
    assert_eq!(
        h.read(|v, _| v.transcript().questions().to_vec()),
        [coffee("q2")]
    );
    assert!(!h.has_element(CLEAR_REFUSAL_ID));
    assert_eq!(h.draft_text(), "/clear");
    assert!(h.sent().is_empty());
}

/// A persistent microphone error holds no recording. Waiting for dismissal
/// would leave a blocking question stranded in the strip (R-YC4WY).
#[gpui::test]
fn voice_error_allows_a_blocking_question(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    h.show_recording(super::Recording::Error);
    h.ask(coffee("q1"));
    assert!(h.dock_drawn());
    assert!(h.has_element("voice-dismiss"));
    let nodes = test_support::frame(h.cx);
    h.assert_recording_fits(&nodes, true);
}

/// Why: a kept recording can wait for days. If it counted as work in the editor, every question in that session would
/// stay a strip until the user dealt with it (R-YC4WY).
///
/// Spec: a form opens by itself beside a kept recording, and the recording stays.
#[gpui::test]
fn a_form_opens_beside_a_kept_recording(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    h.keep_recording();
    h.ask(coffee("q1"));
    assert!(h.dock_drawn());
    assert!(h.has_element("voice-kept-status"));
}

/// Why: a dictated prompt normally goes by itself once its recording is uploaded. While the agent waits for an answer it
/// couldn't be read, and the user may have meant it as the answer.
///
/// Spec: a recording that finishes uploading while a form waits as a strip stays in the editor with its attachment and
/// sends nothing. Dictation doesn't start while the form is open.
#[gpui::test]
fn a_dictated_prompt_stays_a_draft_while_a_form_waits(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    let upload = h.voice_upload("Listen");
    h.ask(coffee("q1"));
    assert!(!h.dock_drawn(), "an upload is work in the editor");
    upload.answer(Ok("/srv/voice-1.wav".into()));
    h.present();
    assert!(h.sent().is_empty());
    assert_eq!(h.draft_text(), "Listen");
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/voice-1.wav"]);
    h.click_control(ANSWER_ID);
    let view = h.view.clone();
    assert!(
        !h.cx
            .update(|window, cx| view.read(cx).voice_focused(window, cx))
    );
}

/// A minimized form still blocks submission. Once it goes away, the
/// spoken hint must stop asking for an answer the user can no longer give.
#[gpui::test]
fn voice_advice_follows_a_question(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    let upload = h.voice_upload("Listen");
    let form = coffee("q1");
    h.ask(form.clone());
    assert!(!h.dock_drawn(), "an upload is work in the editor");
    upload.answer(Ok("/srv/voice-1.wav".into()));
    h.present();
    assert_eq!(
        test_support::announced(h.cx, VOICE_NOTE_ID),
        Some((
            "Dictated prompt not sent. Answer the question, then press Enter.".into(),
            gpui::accesskit::Live::Polite
        ))
    );
    // Answer disappears while the permission is pending.
    h.send(Event::PermissionRequested(three_way_ask("r1", None)));
    h.present();
    assert!(h.control(ANSWER_ID).is_none());
    assert_eq!(
        test_support::label(h.cx, VOICE_NOTE_ID).as_deref(),
        Some("Not sent. Answer the permission request, then the question.")
    );
    h.send(resolved("r1", "o-no"));
    h.send(settled(&form, QuestionOutcome::Withdrawn));
    h.present();
    assert_eq!(
        test_support::announced(h.cx, VOICE_NOTE_ID),
        Some((
            "Dictated prompt added, not sent. Press Enter to send it.".into(),
            gpui::accesskit::Live::Polite
        ))
    );
}

/// A recording can finish uploading while another viewer compacts.
/// Name the request that blocks progress without suggesting Enter
/// until the agent can take the dictated prompt again.
#[gpui::test]
fn compact_voice_advice_names_the_waiting_request(cx: &mut TestAppContext) {
    use farhelm_proto::direct_agent::{CompactOperation, CompactStatus, SessionMeta};

    let mut h = Harness::waiting(cx);
    let upload = h.voice_upload("Listen");
    h.send(Event::SessionMetaUpdated(SessionMeta {
        compact_supported: true,
        compact: Some(CompactOperation {
            request_id: "other".into(),
            status: CompactStatus::Running,
        }),
        ..Default::default()
    }));
    let form = coffee("q1");
    h.ask(form.clone());
    assert!(!h.dock_drawn());
    upload.answer(Ok("/srv/voice-1.wav".into()));
    h.present();
    assert_eq!(
        test_support::announced(h.cx, VOICE_NOTE_ID),
        Some((
            "Dictated prompt not sent. Answer the question first.".into(),
            gpui::accesskit::Live::Polite
        ))
    );
    h.send(Event::PermissionRequested(three_way_ask("r1", None)));
    h.present();
    assert_eq!(
        test_support::label(h.cx, VOICE_NOTE_ID).as_deref(),
        Some("Not sent. Answer the permission request, then the question.")
    );
    h.send(settled(&form, QuestionOutcome::Withdrawn));
    h.present();
    assert_eq!(
        test_support::label(h.cx, VOICE_NOTE_ID).as_deref(),
        Some("Dictated prompt not sent. Check the permission request.")
    );
    h.send(resolved("r1", "o-no"));
    h.present();
    assert_eq!(
        test_support::label(h.cx, VOICE_NOTE_ID).as_deref(),
        Some("Dictated prompt not sent. Wait for compaction to finish, then review your draft.")
    );
    assert!(h.sent().is_empty());
}

/// An optional form uses Enter for its own answers. Advice for the held
/// prompt must follow the editor out of view and back again.
#[gpui::test]
fn voice_advice_tracks_an_open_optional_form(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    let upload = h.voice_upload("Listen");
    let form = coffee("q1");
    h.ask(form.clone());
    upload.answer(Ok("/srv/voice-1.wav".into()));
    h.present();
    h.send(settled(&form, QuestionOutcome::Withdrawn));
    h.ask(access_question(false));
    assert_eq!(h.draft_text(), "Listen");
    h.click_control(ANSWER_ID);
    assert!(h.dock_drawn());
    assert_eq!(
        test_support::label(h.cx, VOICE_NOTE_ID).as_deref(),
        Some("Dictated prompt not sent. Minimize the question first.")
    );
    h.click_control(MINIMIZE_ID);
    assert_eq!(
        test_support::label(h.cx, VOICE_NOTE_ID).as_deref(),
        Some("Dictated prompt added, not sent. Press Enter to send it.")
    );
    assert!(h.sent().is_empty());
}

/// A single choice with its own alternative, as opposed to a second, independent text field. Its description
/// carries the scope of the grant so the review can't get by with just the answer's label.
fn access_question(blocking: bool) -> QuestionRequest {
    let mut field = choice("access", "Allow access?", &["Allow", "Refuse"]);
    let QuestionFieldKind::Choice { options, other, .. } = &mut field.kind else {
        unreachable!();
    };
    *other = true;
    options[0].description = Some("Read all shared calendars".into());
    let mut form = request("access", vec![field]);
    form.submit_only = true;
    form.consequential = true;
    form.blocking = blocking;
    form
}

/// A consequential question may grant access. No option starts selected, no generic refusal is offered and even
/// repeated fresh Enter presses can only get as far as a review showing the scope. Only Submit sends the answer.
#[gpui::test]
fn consent_requires_a_choice_and_an_explicit_submit(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    h.ask_open(access_question(true));
    assert!(h.chosen().is_empty());
    for act in ["cancel", "decline", "submit"] {
        assert!(h.control(&Harness::act(act)).is_none());
    }
    keyboard(&mut h, "enter", false);
    assert!(h.control(&Harness::act("submit")).is_none());
    keyboard(&mut h, "1", false);
    assert_eq!(h.chosen().len(), 1);
    keyboard(&mut h, "enter", false);
    h.present();
    let submit = Harness::act("submit");
    assert!(h.control(&submit).is_some());
    let (_, labels) = h.painted();
    assert!(
        labels
            .iter()
            .any(|text| text == "Read all shared calendars"),
        "{labels:?}"
    );
    advance(h.cx, ASK_GUARD);
    assert_eq!(
        test_support::focused_id(h.cx).as_deref(),
        Some(DOCK_BODY_ID)
    );
    assert_eq!(h.form_hint(), "Esc Minimize");
    keyboard(&mut h, "enter", false);
    assert!(h.sent().is_empty());
    h.click_control(&submit);
    assert_eq!(
        h.responses().0,
        [submitted("access", vec![answer("access", chose(0))])]
    );
}

/// The last edit wins within one choice. A stale text box must never override a later pick or resurrect a
/// cleared option. A blocking form can take the dock in between without eating the write-in or submitting it.
#[gpui::test]
fn a_write_in_replaces_one_option_and_survives_a_blocking_question(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    h.ask(access_question(false));
    assert!(!h.dock_drawn());
    h.click_control(ANSWER_ID);
    h.present();
    keyboard(&mut h, "2", false);
    assert_eq!(h.chosen(), ["Refuse"]);
    h.tab_to_text_box();
    h.type_in("private");
    assert!(h.chosen().is_empty());
    h.click_control(&format!("{DOCK_ROW_ID}-0-1"));
    h.present();
    assert_eq!(h.chosen(), ["Refuse"]);
    h.tab_to_text_box();
    h.type_in("work only");
    assert!(h.chosen().is_empty());
    h.click_control(MINIMIZE_ID);
    assert!(h.sent().is_empty());
    let blocking = coffee("urgent");
    h.ask(blocking.clone());
    if !h.dock_drawn() {
        h.click_control(ANSWER_ID);
    }
    assert!(h.control(&Harness::act("decline")).is_some());
    h.send(settled(&blocking, QuestionOutcome::Withdrawn));
    h.present();
    assert!(!h.dock_drawn());
    h.click_control(ANSWER_ID);
    h.present();
    h.click_control(&format!("{DOCK_GO_ID}-next"));
    h.present();
    advance(h.cx, ASK_GUARD);
    h.click_control(&Harness::act("submit"));
    assert_eq!(
        h.responses().0,
        [submitted(
            "access",
            vec![answer("access", wrote("work only"))]
        )]
    );
}

/// Optional questions don't pause a running turn. Leave both destinations available in the editor and keep
/// showing the question after each send so the user can still choose to answer.
#[gpui::test]
fn an_optional_form_leaves_steering_and_queue_available(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(steering_turn());
    h.choose();
    advance(h.cx, IDLE_AFTER);
    h.ask(access_question(false));
    assert!(h.editor_focused() && !h.dock_drawn());
    assert!(h.status().contains("Working"), "{}", h.status());
    assert!(h.control(ANSWER_ID).is_some());
    assert!(h.has_element("direct-agent-queue"));
    h.submit("guide");
    assert!(matches!(
        h.sent().as_slice(),
        [(
            DirectAgentInput::SendPrompt {
                intent: PromptIntent::Default,
                steer_turn: Some(1),
                ..
            },
            true
        )]
    ));
    h.type_in("later");
    keys(h.cx, "ctrl-enter");
    assert!(matches!(
        h.sent().as_slice(),
        [(
            DirectAgentInput::SendPrompt {
                intent: PromptIntent::Queue,
                steer_turn: None,
                ..
            },
            true
        )]
    ));
    assert!(h.control(ANSWER_ID).is_some());
}

/// A nonblocking question between turns must stay reachable even though Ready normally occupies no space.
/// Leave the prompt available and don't offer to stop a turn that isn't running.
#[gpui::test]
fn an_optional_question_between_turns_keeps_answer_in_reach(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(asking(
        snapshot(vec![], None, vec![]),
        vec![access_question(false)],
    ));
    h.choose();
    h.present();
    assert!(h.editor_focused() && !h.dock_drawn());
    assert!(h.status().contains("Ready"), "{}", h.status());
    assert!(h.control(STOP_TURN_ID).is_none());
    h.click_control(ANSWER_ID);
    assert!(h.dock_drawn());
}

/// Neither stop shortcut doubles as an answer. With an optional question on the strip they still target the
/// visible turn, where a blocking question would suppress Ctrl+C.
#[gpui::test]
fn an_optional_question_leaves_stop_keys_alone(cx: &mut TestAppContext) {
    for key in ["ctrl-c", "escape"] {
        let mut app = cx.new_app();
        let mut h = Harness::waiting(&mut app);
        h.ask(access_question(false));
        assert!(h.editor_focused() && !h.dock_drawn());
        press_shown(h.cx, key, false);
        assert_eq!(h.sent(), [stop(1)], "{key}");
    }
}

/// The recording belongs to the prompt. An optional question arriving during upload must not turn an otherwise
/// automatic send into a draft or interpret the words as a form answer.
#[gpui::test]
fn voice_still_sends_with_an_optional_question(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(steering_turn());
    h.choose();
    h.present();
    assert!(h.has_element("direct-agent-queue"));
    assert!(h.cx.update(|window, _| window.is_window_active()));
    let upload = h.voice_upload("Listen");
    h.ask(access_question(false));
    assert!(h.editor_focused() && !h.dock_drawn());
    upload.answer(Ok("/srv/voice.wav".into()));
    h.present();
    let mut expected = recorded_prompt("Listen", "/srv/voice.wav", Some(0..6));
    let DirectAgentInput::SendPrompt { steer_turn, .. } = &mut expected.0 else {
        unreachable!()
    };
    *steer_turn = Some(1);
    assert_eq!(h.sent(), [expected]);
}

/// A blocking question that went away during upload still interrupted dictation. Losing its record
/// before the WAV arrives mustn't restore permission to steer.
#[gpui::test]
fn a_withdrawn_blocking_question_keeps_voice_in_the_draft(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(steering_turn());
    h.choose();
    h.present();
    assert!(h.has_element("direct-agent-queue"));
    assert!(h.cx.update(|window, _| window.is_window_active()));
    let upload = h.voice_upload("Listen");
    let form = access_question(true);
    h.ask(form.clone());
    assert!(!h.has_element("direct-agent-queue"));
    h.send(settled(&form, QuestionOutcome::Withdrawn));
    h.present();
    assert!(h.editor_focused() && h.has_element("direct-agent-queue"));
    upload.answer(Ok("/srv/voice.wav".into()));
    h.present();
    assert!(h.sent().is_empty());
    assert_eq!(h.draft_text(), "Listen");
    assert_eq!(h.read(|view, _| view.chips()), ["/srv/voice.wav"]);
}

// ---- What the form shows --------------------------------------------------------------------------------------------

/// Why: R-TVR0D and the secret rule. The agent's words may try to look like Farhelm's, and a form that asks for a
/// password is where one is lost.
///
/// Spec: message, title, description, field titles, option labels and descriptions are drawn escaped and whole. The
/// message isn't repeated where it equals the only field's title. A text box comes with the warning, which a screen
/// reader gets too (R-R6TZG), as it does the hints about a field, and a form without one doesn't.
#[gpui::test]
fn a_form_shows_the_agents_words_escaped_and_whole(cx: &mut TestAppContext) {
    let mut asked = coffee("q1");
    asked.message = "Pick\u{202e} one".into();
    asked.title = Some("Title\u{200b}".into());
    asked.description = Some("First\nSecond".into());
    asked.fields[0].title = "Drink\u{202e}?".into();
    let farhelm_proto::direct_agent::QuestionFieldKind::Choice { options, .. } =
        &mut asked.fields[0].kind
    else {
        panic!("not a choice");
    };
    options[0].label = "Esp\u{202e}resso".into();
    options[0].description = Some("Strong\u{202e}".into());
    let mut h = Harness::waiting(cx);
    h.ask(asked);
    let (texts, labels) = h.painted();
    for words in [
        "Pick<U+202E> one",
        "Title<U+200B>",
        "First",
        "Second",
        "Drink<U+202E>?",
        "Strong<U+202E>",
    ] {
        assert!(
            labels.iter().any(|have| have == words),
            "{words}: {labels:?}"
        );
    }
    assert!(
        labels
            .iter()
            .any(|have| have == "Esp<U+202E>resso. Strong<U+202E>"),
        "{labels:?}"
    );
    assert!(
        labels
            .iter()
            .chain(&texts)
            .all(|text| !text.contains('\u{202e}'))
    );
    let secret = "Don't enter passwords or secrets.";
    for said in [secret, "Optional"] {
        assert!(texts.iter().any(|text| text == said), "{said}: {texts:?}");
        assert!(
            labels.iter().any(|label| label == said),
            "{said}: {labels:?}"
        );
    }
    h.send(settled(&coffee("q1"), QuestionOutcome::Withdrawn));

    let mut single = request("q2", vec![choice("size", "Which size?", &["S", "L"])]);
    single.message = "Which size?".into();
    h.ask(single);
    let (texts, labels) = h.painted();
    assert_eq!(
        labels
            .iter()
            .filter(|label| *label == "Which size?")
            .count(),
        1,
        "{labels:?}"
    );
    assert!(texts.iter().all(|text| text != secret));
}

/// A form of one text field, `command`, that the agent suggests `answer` for.
fn suggested(request_id: &str, answer: &str) -> QuestionRequest {
    let mut field = text("command", "Which command?");
    let QuestionFieldKind::Text { default, .. } = &mut field.kind else {
        panic!("not a text field");
    };
    *default = Some(answer.into());
    request(request_id, vec![field])
}

/// Type without moving the caret to verify the editor opened at the end. Undo must take back
/// that edit and stop there. A second Undo must leave the initial answer intact.
fn check_continuation(h: &mut Harness<'_>, seed: &str) {
    let input = h.read(|view, _| view.question_input_state()).unwrap();
    let focus = h.cx.update(|window, cx| {
        let focus = input.focus_handle(cx);
        assert!(focus.is_focused(window));
        assert_eq!(input.text(cx).as_ref(), seed);
        focus
    });
    h.type_in("x");
    assert_eq!(
        h.read(|_, cx| input.text(cx).to_string()),
        format!("{seed}x")
    );
    for _ in 0..2 {
        h.cx.update(|window, cx| {
            assert!(focus.is_focused(window));
            focus.dispatch_action(&*crate::components::EditCommand::Undo.action(), window, cx);
        });
        settle(h.cx);
        h.read(|_, cx| assert_eq!(input.text(cx).as_ref(), seed));
    }
}

/// A single-line field can open with a value even before the user types. Treat the agent's
/// suggestion as the starting text so the first edit appends and Undo keeps the suggestion.
#[gpui::test]
fn typing_continues_a_suggested_answer(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    let mut email = text_field("email", "Email", Some(QuestionTextFormat::Email));
    let QuestionFieldKind::Text { default, .. } = &mut email.kind else {
        panic!("not a text field");
    };
    *default = Some("ada@example.com".into());
    h.ask_open(request("q1", vec![email]));
    h.tab_to_text_box();
    check_continuation(&mut h, "ada@example.com");
}

/// Returning after the old view was dropped builds a fresh editor. The next edit belongs
/// after the saved answer, even if the caret was elsewhere when the user left.
#[gpui::test]
fn typing_continues_the_answer_after_a_session_switch(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    let asked = request("q1", vec![text("notes", "Notes")]);
    h.ask_open(asked.clone());
    h.tab_to_text_box();
    let answer = "first line\ncafé";
    h.type_in(answer);
    keys(h.cx, "left");
    h.show_other_session("s2");
    h.remount();
    h.attach(asking(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        vec![asked],
    ));
    h.choose();
    h.present();
    assert!(h.dock_drawn());
    h.tab_to_text_box();
    check_continuation(&mut h, answer);
}

/// Typing scrolls the box itself. Check the end caret before the first edit so a missing
/// scroll on reopening can't pass just because the text was appended in the right place.
#[test]
fn reopening_reveals_the_end_of_a_tall_answer() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = Harness::waiting(cx);
        h.ask_open(request("q1", vec![text("notes", "Notes")]));
        h.tab_to_text_box();
        let answer = "line\n".repeat(50) + "last line";
        h.paste_text(&answer);
        h.click_control(MINIMIZE_ID);
        assert!(!h.dock_drawn());
        h.click_control(ANSWER_ID);
        h.present();
        h.read(|view, cx| {
            let input = view.question_input_state().unwrap();
            let (row, rows) = input.caret_visual_row(cx);
            assert!(rows > crate::components::TextInputState::COMPOSER_MAX_ROWS);
            assert_eq!(row + 1, rows);
            input.check_prompt_caret_for_test(cx);
        });
        check_continuation(&mut h, &answer);
    });
}

/// A blank line in a suggestion is visible in the box. It must survive
/// Submit unchanged without triggering the warning for hidden characters.
#[gpui::test]
fn a_suggested_answer_keeps_its_blank_line(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    let suggestion = "Subject\n\nBody";
    h.ask_open(suggested("q1", suggestion));
    assert!(!h.has_element("direct-agent-question-hidden-0"));
    // Opening the form leaves the keyboard in the prompt. Tab into the
    // answer before asking for its input state, without changing its text.
    h.tab_to_text_box();
    let state = h.read(|view, _| view.question_input_state()).unwrap();
    assert_eq!(h.cx.update(|_, cx| state.text(cx).to_string()), suggestion);
    h.click_control(&Harness::act("submit"));
    assert_eq!(
        h.responses().0,
        [submitted("q1", vec![answer("command", wrote(suggestion))])]
    );
}

/// Why: the text box holds the raw answer, and an agent's suggestion can carry a character that draws as nothing. A
/// form of one screen has no review, so without a second, escaped drawing the user would send what nothing showed.
///
/// Spec: a suggestion with a variation selector after a letter opens with the answer spelled out above its box, where a
/// screen reader gets it too. Replacing the text takes those lines away. Neither an answer of two ordinary lines nor a
/// real emoji brings them up, and a selector on the second line does.
#[gpui::test]
fn a_suggested_answer_with_hidden_characters_is_also_shown_escaped(cx: &mut TestAppContext) {
    let says = |labels: &[String], words: &str| labels.iter().any(|have| have == words);
    let heading = "This answer has hidden characters, spelled out above.";

    let mut h = Harness::waiting(cx);
    let first = suggested("q1", "rm\u{fe0f} -r");
    h.ask_open(first.clone());
    let (_, labels) = h.painted();
    assert!(says(&labels, heading), "{labels:?}");
    assert!(says(&labels, "rm<U+FE0F> -r"), "{labels:?}");

    h.tab_to_text_box();
    keys(h.cx, "end");
    keys(h.cx, &["backspace"; 8].join(" "));
    h.cx.simulate_input("one");
    keys(h.cx, "shift-enter");
    h.cx.simulate_input("two");
    settle(h.cx);
    let state = h.read(|view, _| view.question_input_state()).unwrap();
    let typed = h.cx.update(|_, cx| state.text(cx).to_string());
    assert_eq!(typed, "one\ntwo", "the premise: the answer was replaced");
    let (_, labels) = h.painted();
    assert!(!says(&labels, heading), "{labels:?}");
    h.send(settled(&first, QuestionOutcome::Withdrawn));

    for (id, answer, hidden) in [
        ("q2", "\u{2764}\u{fe0f}", None),
        ("q3", "one\ntwo\u{fe0f}", Some("two<U+FE0F>")),
    ] {
        let asked = suggested(id, answer);
        h.ask(asked.clone());
        assert!(h.dock_drawn(), "the premise: {id} opened");
        let (_, labels) = h.painted();
        assert_eq!(says(&labels, heading), hidden.is_some(), "{id}: {labels:?}");
        if let Some(line) = hidden {
            assert!(says(&labels, line), "{id}: {labels:?}");
        }
        h.send(settled(&asked, QuestionOutcome::Withdrawn));
    }
}

/// Why: a text box can be in view while its answer's escaped copy isn't. If nothing in view then said that the answer has
/// hidden characters, the box would show an answer that looks complete, and Enter would send it.
///
/// Spec: with a message longer than the pane, the words that point to the escaped answer are wholly in view from the
/// start, before the box is. They still are once the box has focus and is wholly in view itself, whether the form is
/// opened from its strip or the box is reached with Tab. That holds for an answer of one line, whose escaped copy comes
/// into view with the box, and for one whose copy is too long to.
#[gpui::test]
fn a_form_always_says_that_its_answer_has_hidden_characters(cx: &mut TestAppContext) {
    let long = format!("rm\u{fe0f} -r{}", "\nand another line".repeat(11));
    for (tabbed, answer) in [
        (false, "rm\u{fe0f} -r"),
        (true, "rm\u{fe0f} -r"),
        (false, long.as_str()),
        (true, long.as_str()),
    ] {
        let mut app = cx.new_app();
        let mut h = Harness::waiting(&mut app);
        h.size_pane(720., 480.);
        let mut asked = suggested("q1", answer);
        asked.message = vec!["A long line of explanation."; 60].join("\n");
        h.ask_open(asked);
        assert!(!h.whole(DOCK_INPUT_ID), "the premise: the form scrolls");
        assert!(h.whole("direct-agent-question-hidden-0"), "{answer:?}");
        if tabbed {
            h.tab_to_text_box();
        } else {
            press_shown(h.cx, "escape", false);
            assert!(!h.dock_drawn());
            h.click_control(ANSWER_ID);
        }
        h.present();
        assert!(h.whole(DOCK_INPUT_ID), "tabbed: {tabbed}, {answer:?}");
        assert!(
            h.whole("direct-agent-question-hidden-0"),
            "tabbed: {tabbed}, {answer:?}"
        );
        assert_eq!(
            h.whole(&format!("{DOCK_ID}-shown-0-0")),
            answer != long,
            "tabbed: {tabbed}, {answer:?}"
        );
        app.quit();
    }
}

/// Why: the escaped copy appears above the text box while the user is in it. In a form that already fills its pane, the
/// new lines would push the box, and what the user is typing, out of view.
///
/// Spec: with a message longer than the pane and the box in view with focus, a hidden character is typed at the end of a
/// one-line answer: the escaped copy is drawn, and the box is still wholly in view.
#[gpui::test]
fn typing_a_hidden_character_keeps_the_text_box_in_view(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    h.size_pane(720., 480.);
    let mut asked = suggested("q1", "one");
    asked.message = vec!["A long line of explanation."; 60].join("\n");
    h.ask_open(asked);
    h.tab_to_text_box();
    h.present();
    assert!(h.whole(DOCK_INPUT_ID), "the premise: the box is in view");
    keys(h.cx, "end");
    h.cx.simulate_input("rm\u{fe0f}");
    settle(h.cx);
    h.present();
    assert!(
        test_support::label(h.cx, "direct-agent-question-hidden-0").is_some(),
        "the premise: the escaped copy appeared"
    );
    assert!(h.whole(DOCK_INPUT_ID));
}

/// Start with the answer at the lower edge of a full form. Otherwise the form can grow with the answer and a test
/// would see the caret stay in view without ever needing to scroll.
fn answer_at_edge(
    h: &mut Harness<'_>,
    fields: Vec<QuestionField>,
) -> crate::components::TextInputState {
    h.cx.update(|_, cx| text_size::step(5, cx));
    h.size_pane(720., 340.);
    let mut asked = request("q1", fields);
    asked.message = vec!["A long line of explanation."; 30].join("\n");
    h.ask_open(asked);
    assert!(!h.whole(DOCK_INPUT_ID));
    h.tab_to_text_box();
    h.present();
    assert!(h.whole(DOCK_INPUT_ID));
    h.read(|view, _| view.question_input_state())
        .unwrap_or_else(|| panic!("no text box"))
}

/// These edits all append. The composer starts at one row and has no vertical padding, so the bottom of the
/// drawn box locates the last row independently of the caret geometry used to scroll it. Allow for pixel rounding
/// at the two edges. A jump to the top of a tall answer would leave that row below the viewport.
fn check_answer_end(
    h: &mut Harness<'_>,
    state: &crate::components::TextInputState,
    answer: &str,
) -> gpui::Bounds<gpui::Pixels> {
    settle(h.cx);
    let frame = test_support::frame(h.cx);
    h.cx.update(|window, cx| {
        assert!(state.focus_handle(cx).is_focused(window));
        assert_eq!(state.text(cx).as_ref(), answer);
        assert_eq!(state.selected_range(cx).end, answer.len());
    });
    let field = node_bounds(&frame, DOCK_INPUT_ID);
    let body = node_bounds(&frame, DOCK_BODY_ID);
    let gap = body.bottom() - field.bottom();
    assert!(
        gap >= px(0.) && gap <= focus::REVEAL_MARGIN + px(2.),
        "answer {field:?} in {body:?}, gap {gap:?}"
    );
    field
}

/// A box taller than the scrolling body can't be revealed whole. Pasting several lines, wrapping the last one
/// without a line break and adding a blank line with Shift+Enter must each leave that last row just in view.
#[test]
fn the_form_follows_the_typing_line_across_wraps_and_shift_enter() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = Harness::waiting(cx);
        let state = answer_at_edge(&mut h, vec![text("name", "Which name?")]);
        let mut answer = "line\n".repeat(8);
        answer.push('a');
        h.paste_text(&answer);
        let pasted = check_answer_end(&mut h, &state, &answer);
        let body = test_support::bounds(h.cx, DOCK_BODY_ID);
        assert!(pasted.top() < body.top(), "answer {pasted:?} in {body:?}");

        let more = " word".repeat(16);
        h.cx.simulate_input(&more);
        answer.push_str(&more);
        let wrapped = check_answer_end(&mut h, &state, &answer);
        assert!(wrapped.size.height > pasted.size.height, "no soft wrap");

        keys(h.cx, "shift-enter");
        answer.push('\n');
        let broken = check_answer_end(&mut h, &state, &answer);
        assert!(
            broken.size.height > wrapped.size.height,
            "already at the row cap"
        );
    });
}

/// A hidden character can add several rows above an unchanged box without adding a single newline. Both an
/// ordinary edit and an uncommitted composition that wrap the existing escaped line must leave the end of a
/// tall answer or a one-line date in view. Waiting for a committed change would lose the composition.
#[test]
fn a_wrapping_escaped_answer_keeps_the_typing_line_in_view() {
    for date in [false, true] {
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let mut h = Harness::waiting(cx);
            let field = text_field("when", "When?", date.then_some(QuestionTextFormat::Date));
            let state = answer_at_edge(&mut h, vec![field]);
            let mut answer = if date {
                String::new()
            } else {
                "line\n".repeat(8)
            };
            let copy = format!("{DOCK_ID}-shown-0-{}", answer.lines().count());
            answer.push_str("a\u{200b}");
            h.paste_text(&answer);
            let original = check_answer_end(&mut h, &state, &answer);
            let mut height = node_bounds(&test_support::frame(h.cx), &copy).size.height;
            // The spaces give the escaped copy places to wrap. The zero-width spaces cost nothing in the box.
            let more = " \u{200b}".repeat(16);
            for composing in [false, true] {
                if composing {
                    h.cx.update(|window, cx| state.compose_for_test(Some(&more), window, cx));
                } else {
                    h.cx.simulate_input(&more);
                }
                answer.push_str(&more);
                let field = check_answer_end(&mut h, &state, &answer);
                assert_eq!(
                    h.cx.update(|window, cx| state.is_composing(window, cx)),
                    composing
                );
                assert_eq!(field.size.height, original.size.height);
                let wrapped = node_bounds(&test_support::frame(h.cx), &copy).size.height;
                assert!(
                    wrapped > height,
                    "escaped line did not wrap, date={date}, composing={composing}"
                );
                height = wrapped;
                assert!(h.whole("direct-agent-question-hidden-0"));
            }
        });
    }
}

/// Plain marked text has no escaped copy to trigger a reveal. Each wrap should put the last line at the
/// bottom, and cancelling before commit should bring the original last line back at the top.
#[test]
fn the_form_follows_plain_composition_through_cancellation() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = Harness::waiting(cx);
        let fields = vec![
            optional(text("name", "Which name?")),
            choice("size", "Which size?", &["Size"; 20]),
        ];
        let state = answer_at_edge(&mut h, fields);
        let row = node_bounds(&test_support::frame(h.cx), DOCK_INPUT_ID)
            .size
            .height;
        let answer = "first\nlast";
        h.paste_text(answer);
        let original = check_answer_end(&mut h, &state, answer);

        // Each word costs six bytes either way. Even in a monospaced field the second takes twice the cells.
        let mut marked = original;
        for mark in [" ééé".repeat(72), " abcdef".repeat(72)] {
            h.cx.update(|window, cx| state.compose_for_test(Some(&mark), window, cx));
            let field = check_answer_end(&mut h, &state, &format!("{answer}{mark}"));
            assert!(h.cx.update(|window, cx| state.is_composing(window, cx)));
            assert!(!h.has_element("direct-agent-question-hidden-0"));
            assert!(
                field.size.height > marked.size.height,
                "no wrap from {marked:?} to {field:?}"
            );
            marked = field;
        }
        // Removing the mark would hide the caret above the body. Enough options follow that the scroll
        // offset will still be legal there, so only an explicit reveal can put it back in view.
        let frame = test_support::frame(h.cx);
        let body = node_bounds(&frame, DOCK_BODY_ID);
        let last = node_bounds(&frame, &format!("{DOCK_ROW_ID}-1-19"));
        let removed = marked.size.height - original.size.height;
        assert!(
            removed > body.size.height && last.bottom() - body.bottom() > removed,
            "removed {removed:?}, body {body:?}, last {last:?}"
        );
        check_cancelled_answer(&mut h, &state, answer, row);
    });
}

/// Cancelling a composition can remove the whole escaped answer without a change event. By the time the form
/// sees the shorter text the field no longer reports a composition, but the last row still needs revealing,
/// this time at the top of the viewport.
#[test]
fn cancelling_a_composition_keeps_the_typing_line_in_view() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = Harness::waiting(cx);
        let fields = vec![
            optional(text("name", "Which name?")),
            choice("size", "Which size?", &["Size"; 20]),
        ];
        let state = answer_at_edge(&mut h, fields);
        let row = node_bounds(&test_support::frame(h.cx), DOCK_INPUT_ID)
            .size
            .height;
        let answer = "line\n".repeat(8) + "last";
        h.paste_text(&answer);
        check_answer_end(&mut h, &state, &answer);
        h.cx.update(|window, cx| state.compose_for_test(Some("\u{200b}"), window, cx));
        let marked = check_answer_end(&mut h, &state, &format!("{answer}\u{200b}"));
        assert!(h.cx.update(|window, cx| state.is_composing(window, cx)));

        // Without the choices below, shrinking the content would clamp the scroll offset and put the box back
        // in view even if nothing asked for a reveal.
        let frame = test_support::frame(h.cx);
        let copy = node_bounds(&frame, &format!("{DOCK_ID}-shown-0-0"));
        let body = node_bounds(&frame, DOCK_BODY_ID);
        let last = node_bounds(&frame, &format!("{DOCK_ROW_ID}-1-19"));
        let removed = marked.top() - copy.top();
        assert!(removed > body.size.height);
        assert!(last.bottom() - body.bottom() > removed);

        check_cancelled_answer(&mut h, &state, &answer, row);
    });
}

/// Both kinds of cancellation leave the caret at the end of the original answer. Measure that row from
/// the bottom of the box so revealing the start of a multiline answer would fail the check.
fn check_cancelled_answer(
    h: &mut Harness<'_>,
    state: &crate::components::TextInputState,
    answer: &str,
    row: gpui::Pixels,
) {
    h.cx.update(|window, cx| state.compose_for_test(Some(""), window, cx));
    settle(h.cx);
    let frame = test_support::frame(h.cx);
    h.cx.update(|window, cx| {
        assert!(!state.is_composing(window, cx));
        assert!(state.focus_handle(cx).is_focused(window));
        assert_eq!(state.text(cx).as_ref(), answer);
        assert_eq!(state.selected_range(cx).end, answer.len());
    });
    assert!(!h.has_element("direct-agent-question-hidden-0"));
    let field = node_bounds(&frame, DOCK_INPUT_ID);
    let body = node_bounds(&frame, DOCK_BODY_ID);
    let gap = field.bottom() - row - body.top();
    assert!(
        gap >= px(0.) && gap <= focus::REVEAL_MARGIN + px(2.),
        "answer {field:?} in {body:?}, row {row:?}, gap {gap:?}"
    );
    assert!(h.sent().is_empty());
}

/// Why: with a choice and a text both filled in, a user can take the text for a replacement of the choice. The words
/// must be there before the answer goes, and both values must go.
///
/// Spec: the small example shows both fields at once. Text alone says nothing, both say so, and clearing the choice
/// takes the words away. Clear keeps the separate text but loses the choice, so focus must
/// skip it on return from a card. Enter in the text box submits, and the key hint says so.
#[gpui::test]
fn both_answers_are_announced_before_both_go(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    h.ask_open(coffee("q1"));
    keyboard(&mut h, "2", false);
    assert!(!h.has_element(DOCK_BOTH_ID));
    let state = h.read(|view, _| view.question_input_state()).unwrap();
    h.cx.update(|window, cx| {
        focus::focus_control(&state.focus_handle(cx), &focus::Mark::take(cx), window, cx);
    });
    settle(h.cx);
    h.type_in("decaf");
    h.present();
    let (_, said) = h.exposed(DOCK_BOTH_ID).unwrap();
    assert_eq!(said.as_deref(), Some("Both answers will be sent"));
    let (texts, _) = h.painted();
    let keys_now = "Enter Submit · Shift+Enter New line · Esc Leave field";
    assert!(texts.iter().any(|text| text == keys_now), "{texts:?}");
    let clear = format!("{DOCK_GO_ID}-clear");
    h.tab_to(&clear);
    let button = test_support::focused_handle(h.cx);
    assert!(h.cx.update(|window, cx| focus::is_destructive(&button, window, cx)));
    h.click_control(&clear);
    assert!(!h.has_element(DOCK_BOTH_ID));
    assert_eq!(h.chosen(), Vec::<String>::new());
    h.click_control(&format!("{DOCK_ROW_ID}-0-1"));
    h.cx.update(|window, cx| {
        focus::focus_control(&state.focus_handle(cx), &focus::Mark::take(cx), window, cx);
    });
    settle(h.cx);
    keys(h.cx, "enter");
    let (sent, submission) = h.responses();
    assert_eq!(
        sent,
        [submitted(
            "q1",
            vec![answer("drink", chose(1)), answer("other", wrote("decaf"))]
        )]
    );
    h.refuse_answer("q1", &submission, "Try again");
    assert_eq!(h.note().as_deref(), Some("Try again"));
    assert!(h.has_element(DOCK_BOTH_ID), "the next try sends both too");
}

/// Why: the form stands on the terminal's ground, which is dark in both appearances, while GPUI Kit draws a field's text
/// and caret in the theme's own color unless told otherwise. In Light that is near-black on dark. A one-line box has a
/// fill of its own as well, which in Light would leave the form's white text on near-white.
///
/// Spec: in Dark and in Light, in a box for lines of text and in a one-line box for a number, the caret is drawn in the
/// color of the pane's plain text, on the dark well. The pictures of the forms show the text and the placeholder of the
/// first.
#[test]
fn the_text_box_reads_on_the_dark_ground_in_either_appearance() {
    use crate::theme;
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = Harness::waiting(cx);
        for (request_id, field) in [
            ("q1", text("name", "Which name?")),
            ("q2", whole("count", "How many?")),
        ] {
            let asked = request(request_id, vec![field]);
            h.ask_open(asked.clone());
            keys(h.cx, "tab");
            for (preference, palette) in [
                (theme::Preference::Dark, &theme::DARK),
                (theme::Preference::Light, &theme::LIGHT),
            ] {
                h.cx.update(|_, cx| {
                    theme::set_preference(preference, cx);
                    assert_eq!(theme::palette(cx), palette, "the premise: it switched");
                });
                settle(h.cx);
                let nodes = test_support::frame(h.cx);
                let field = nodes
                    .iter()
                    .find(|node| node.element_id.as_deref() == Some(DOCK_INPUT_ID))
                    .expect("the text box")
                    .bounds;
                let (carets, ground) = h.cx.update(|window, _| {
                    let scale = window.scale_factor();
                    let field = field.scale(scale);
                    let (carets, grounds): (Vec<_>, Vec<_>) = test_support::painted_boxes(window)
                        .into_iter()
                        .filter_map(|drawn| Some((drawn.bounds, drawn.fill?)))
                        .filter(|(bounds, _)| {
                            field.contains(&bounds.center()) || bounds.contains(&field.center())
                        })
                        .partition(|(bounds, _)| bounds.size.width == px(1.).scale(scale));
                    let fills = |boxes: Vec<(_, gpui::Background)>| {
                        boxes.into_iter().map(|(_, fill)| fill).collect::<Vec<_>>()
                    };
                    (fills(carets), fills(grounds).pop())
                });
                let color = |color| gpui::Background::from(color);
                assert_eq!(
                    carets,
                    [color(theme::color(theme::TERMINAL.foreground))],
                    "{request_id} in {preference:?}"
                );
                assert_eq!(
                    ground,
                    Some(color(theme::color(theme::DARK.well))),
                    "{request_id} in {preference:?}"
                );
            }
            // Away with this one, back to the editor, for the next to open by itself.
            h.send(settled(&asked, QuestionOutcome::Withdrawn));
            advance(h.cx, IDLE_AFTER);
        }
    });
}

/// Why: R-VDCN9, R-NZ6AQ. A key that belongs to an input method in the form's text box must not leave the box or act on
/// the session.
///
/// Spec: while composing in it, the box reports so and Escape doesn't move focus or shrink the form. Once composed,
/// the text is the answer.
#[gpui::test]
fn an_input_method_in_the_form_keeps_its_keys(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    h.ask_open(request("q1", vec![text("name", "Which name?")]));
    keys(h.cx, "tab");
    let state = h.read(|view, _| view.question_input_state()).unwrap();
    assert!(h.has_element(DOCK_INPUT_ID));
    h.cx.update(|window, cx| state.compose_for_test(Some("日本"), window, cx));
    settle(h.cx);
    assert!(h.cx.update(|window, cx| state.is_composing(window, cx)));
    press_shown(h.cx, "escape", false);
    assert!(h.dock_drawn());
    assert!(h.cx.update(|window, cx| state.focus_handle(cx).is_focused(window)));
    h.cx.update(|window, cx| state.compose_for_test(None, window, cx));
    settle(h.cx);
    keys(h.cx, "enter");
    assert_eq!(
        h.responses().0,
        [submitted("q1", vec![answer("name", wrote("日本"))])]
    );
}

/// The form takes Up before the user even touches it. Hide the shortcut for both kinds of note,
/// but leave the missing file and the reconnect note in sight even after a validation error. Putting the form away or
/// settling it must bring back the hint without a new outbox event. The same Up that
/// leaves the draft alone in the form must then recall the returned prompt and file.
#[test]
fn a_form_hides_only_the_recall_hint() {
    use super::super::view::{MISSING_FILES_ID, MISSING_FILES_ROW_ID, NOTE_ROW_ID, TRANSCRIPT_ID};
    for (width, height, quoted) in [
        (720., 480., true),
        (320., 560., false),
        (320., 560., true),
        (320., 420., true),
    ] {
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let mut h = Harness::waiting(cx);
            if !quoted {
                h.submit("first");
            }
            h.attach_file(real_file(), "/srv/up/a");
            h.submit("second");
            if quoted {
                h.type_in("draft");
            } else {
                h.refuse("first");
            }
            h.refuse("second");
            assert!(h.editor_focused());
            keys(h.cx, "ctrl-c");
            super::action_notes::with_refusal(&mut h);
            super::undelivered::missing_file(&mut h);
            h.cx.update(|_, cx| text_size::step(30, cx));
            h.size_pane(width, height);
            advance(h.cx, IDLE_AFTER);
            assert_eq!(
                h.read(|view, _| view.text_size()).points(),
                crate::terminal::TextSize::MAX
            );
            let note = |h: &mut Harness| test_support::label(h.cx, NOTE_ID).unwrap();
            let before = note(&mut h);
            assert!(
                before.contains(if quoted { "Up browses history" } else { "(Up)" }),
                "{before}"
            );
            h.sent();
            let mut asked = batch("q1");
            asked.message = vec!["A long line of explanation."; 60].join("\n");
            if height == 420. {
                h.keep_recording();
                h.send(Event::SessionMetaUpdated(strip::reported(
                    ["Neon", "Low", "Auto"].map(Some),
                )));
                h.present();
                asked.fields[1] = text("name", "Which name?");
            }
            h.ask_open(asked.clone());
            assert!(h.editor_focused());
            assert!(!note(&mut h).contains("Up"));
            h.type_in("x");
            h.present();
            assert!(!h.dock_drawn());
            assert_eq!(note(&mut h), before);
            h.click_control(ANSWER_ID);
            advance(h.cx, ASK_GUARD);
            keyboard(&mut h, "enter", false);
            assert!(h.sent().is_empty());
            assert!(h.whole(&format!("{DOCK_PROBLEM_ID}-0")));
            assert!(!note(&mut h).contains("Up"));
            let frame = test_support::frame(h.cx);
            let dock = node_bounds(&frame, DOCK_ID);
            for id in [
                Harness::act("decline"),
                Harness::act("cancel"),
                format!("{DOCK_GO_ID}-next"),
            ] {
                let button = h.control(&id).unwrap_or_else(|| panic!("no {id}"));
                assert_eq!(button.visible_bounds, button.bounds, "{id}");
                assert_eq!(
                    button.bounds.intersect(&dock),
                    button.bounds,
                    "{id} in {dock:?}"
                );
            }
            for id in [STOP_TURN_ID, MINIMIZE_ID] {
                let button = h.control(id).unwrap();
                assert_eq!(button.visible_bounds, button.bounds, "{id}");
            }
            let transcript = node_bounds(&frame, TRANSCRIPT_ID);
            assert!(
                !transcript.is_empty() && transcript.bottom() <= dock.top(),
                "{transcript:?} before {dock:?}"
            );
            let main = node_bounds(&frame, NOTE_ROW_ID);
            let reminder = check_warning(
                &frame,
                MISSING_FILES_ROW_ID,
                MISSING_FILES_ID,
                "Re-attach 1 missing file.",
                "Re-attach 1 missing file.",
            );
            assert!(dock.bottom() <= main.top() && main.bottom() == reminder.top());
            let action = node_bounds(&frame, super::super::view::ACTION_NOTE_ROW_ID);
            assert!(!action.is_empty() && reminder.bottom() <= action.top());
            assert!(action.bottom() <= node_bounds(&frame, VIEW_ID).bottom());
            if height == 420. {
                // A text step adds the secrets warning, and Back can wrap the buttons.
                h.click_control(&format!("{DOCK_TABS_ID}-1"));
                h.click_control(&format!("{DOCK_GO_ID}-next"));
                assert!(h.whole(&format!("{DOCK_PROBLEM_ID}-1")));
                let frame = test_support::frame(h.cx);
                let dock = node_bounds(&frame, DOCK_ID);
                let next = h.control(&format!("{DOCK_GO_ID}-next")).unwrap();
                // The permission bar's compact 31 px strip would hide the cost of
                // the full-size stacked values a form has to leave room for.
                let strip = node_bounds(&frame, super::super::view::STATUS_ID);
                assert_eq!(strip.size.height, px(58.));
                assert_eq!(next.bounds.intersect(&dock), next.bounds, "{dock:?}");
                assert!(dock.bottom() <= node_bounds(&frame, NOTE_ROW_ID).top());
                assert!(!node_bounds(&frame, TRANSCRIPT_ID).is_empty());
                assert!(h.has_element("voice-kept-status"));
            }
            h.click_control(MINIMIZE_ID);
            assert_eq!(note(&mut h), before);
            h.click_control(ANSWER_ID);
            assert!(!note(&mut h).contains("Up"));
            assert!(h.dock_drawn() && !h.editor_focused());
            assert_eq!(h.draft_text(), "x");
            keys(h.cx, "up");
            assert_eq!(h.draft_text(), "x", "the form kept the arrow");
            h.send(settled(&asked, QuestionOutcome::Withdrawn));
            h.present();
            assert_eq!(note(&mut h), before);
            assert!(h.editor_focused());
            keys(h.cx, "up");
            assert_eq!(h.draft_text(), "second");
            assert_eq!(h.read(|view, _| view.chips()), ["/srv/up/a"]);
        });
    }
}

/// The rows above the editor come and go independently, and the draft grows with its text. Room for the list of files
/// must come out of the conversation's share, never from the draft or the Queue button below (R-7Q1B1, R-P8XKC).
///
/// Spec: in the narrowest pane during a steerable turn, with a nonblocking form put away, a full block of chips, a full
/// upload strip and a long list of missing files, the editor and Queue are whole at every height beside the common
/// warnings and a draft of many lines. With a refused `/clear` on top of those warnings they are too, except in a pane
/// so short that the rows don't fit even after the list is down to one line and the reply to none. The list takes more
/// than one line only where the reply keeps its own. So it is at the smallest text size, where the fixed rows take the
/// largest share.
#[test]
fn a_long_draft_and_reminder_leave_queue_in_view() {
    use super::super::view::{
        ACTION_NOTE_ROW_ID, ATTACHMENT_NOTE_ROW_ID, CHIPS_ID, MISSING_FILES_ROW_ID, NOTE_ROW_ID,
        REFUSAL_ROW_ID,
    };
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = Harness::waiting(cx);
        let prompt = "review this change.".repeat(10);
        h.submit(&prompt);
        h.type_in("next");
        h.refuse(&prompt);
        super::action_notes::with_refusal(&mut h);
        super::undelivered::long_missing_files(&mut h, 1..=30);
        let mut meta = strip::reported(["Neon", "Low", "Auto"].map(Some));
        meta.mid_turn_behavior = MidTurnBehavior::Steer;
        h.send(Event::SessionMetaUpdated(meta));
        keys(h.cx, "ctrl-c");
        advance(h.cx, IDLE_AFTER);
        // A blocking form would take Queue away.
        let mut form = request("q1", vec![text("name", "Which name?")]);
        form.blocking = false;
        h.ask(form);
        if h.dock_drawn() {
            h.click_control(MINIMIZE_ID);
        }
        assert!(!h.dock_drawn() && h.has_element(ANSWER_ID));
        for n in 0..12 {
            h.attach_file(real_file(), &format!("/srv/up/{n}"));
        }
        h.fail_uploads(3);
        h.type_in(&format!("/model ultra{}", " preview".repeat(90)));
        keys(h.cx, "enter");
        h.drop_files(&vec![real_file(); 32]);
        h.below_top_row();
        let usual = h.cx.update(|_, cx| text_size::current(cx).points());
        for cleared in [false, true] {
            if cleared {
                h.cx.dispatch_action(gpui_component::input::SelectAll);
                h.type_in("/clear");
                keys(h.cx, "enter");
            }
            let mut wrapped = 0;
            let sizes = [0, -30].into_iter();
            for (step, height) in sizes.flat_map(|s| (420..=720).step_by(6).map(move |h| (s, h))) {
                h.cx.update(|_, cx| text_size::step(step, cx));
                h.size_pane(320., height as f32);
                let nodes = test_support::frame(h.cx);
                for id in [
                    NOTE_ROW_ID,
                    ACTION_NOTE_ROW_ID,
                    REFUSAL_ROW_ID,
                    ATTACHMENT_NOTE_ROW_ID,
                    STRIP_ID,
                ] {
                    assert!(h.has_element(id), "the premise: {id} at {height}");
                }
                assert_eq!(h.has_element(CLEAR_REFUSAL_ID), cleared);
                let chips = node_bounds(&nodes, CHIPS_ID);
                assert!(chips.size.height > px(75.), "the premise: {chips:?}");
                let reply = node_bounds(&nodes, super::super::view::TRANSCRIPT_ID);
                let row = node_bounds(&nodes, MISSING_FILES_ROW_ID);
                let pane = node_bounds(&nodes, VIEW_ID);
                let editor = node_bounds(&nodes, COMPOSER_ID);
                let queue = node_bounds(&nodes, "direct-agent-queue");
                let layout = format!(
                    "step {step}, cleared {cleared}: {reply:?}, {row:?}, {editor:?}, {queue:?} in {pane:?}"
                );
                if row.size.height > px(18.) {
                    wrapped += 1;
                    assert!(reply.size.height >= px(17.), "{layout}");
                }
                // In the shortest panes that many rows can't all fit, whatever the list and the reply give up.
                let yielded = row.size.height <= px(18.) && reply.size.height == px(0.);
                assert!(
                    (cleared && yielded && height < 450)
                        || !queue.is_empty()
                            && row.bottom() <= editor.top()
                            && editor.bottom() <= queue.top()
                            && queue.bottom() <= pane.bottom(),
                    "{layout}"
                );
            }
            assert!(
                wrapped > 20,
                "the premise: the list wrapped at {wrapped} heights"
            );
            let smallest = h.cx.update(|_, cx| text_size::current(cx).points());
            h.cx.update(|_, cx| text_size::step((usual - smallest) as i8, cx));
        }
    });
}

/// When a long form takes the room freed by Dismiss, its Minimize button can move under the pointer.
/// A double-click on the upload messages must leave the form open. The next click there can put it away.
#[test]
fn a_second_upload_dismiss_click_cannot_minimize_the_form() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = Harness::waiting(cx);
        h.size_pane(720., 360.);
        h.fail_uploads(4);
        advance(h.cx, IDLE_AFTER);
        let mut asked = batch("q1");
        asked.message = vec!["A long line of explanation."; 60].join("\n");
        h.ask_open(asked);

        let at = test_support::center(h.cx, UPLOAD_DISMISS);
        h.rest_on(at);
        assert!(test_support::bounds(h.cx, UPLOAD_DISMISS).contains(&at));
        h.click_at(at);
        h.present();
        assert!(!test_support::drawn(h.cx, STRIP_ID));
        let minimize = h.control(MINIMIZE_ID).unwrap().visible_bounds;
        assert!(
            minimize.contains(&at),
            "Minimize {minimize:?} must cover {at:?}"
        );
        test_support::click_again(h.cx, at);
        assert!(h.dock_drawn());
        assert!(h.sent().is_empty());

        h.click_at(at);
        assert!(!h.dock_drawn());
        assert!(h.has_element(ANSWER_ID));
    });
}

/// Why: a form with no room for its buttons can't be answered at all, and one that takes the whole pane hides what it
/// asks about. A refused Enter whose reason is out of view looks like a dead key.
///
/// Spec: in the smallest and the narrowest pane, at the largest text, with a message of many lines, the buttons of an
/// open form are wholly in view, the dock leaves part of the transcript, and the message scrolls. After Enter on a
/// required question without an answer, so is what is wrong with it, and the buttons still are.
#[gpui::test]
fn the_buttons_stay_in_view_whatever_the_form_holds(cx: &mut TestAppContext) {
    for (width, height, larger) in [(720., 480., 0), (320., 560., 0), (720., 480., 14)] {
        let mut app = cx.new_app();
        let mut h = Harness::waiting(&mut app);
        h.cx.update(|_, cx| text_size::step(larger, cx));
        h.size_pane(width, height);
        let mut asked = batch("q1");
        asked.message = vec!["A long line of explanation."; 60].join("\n");
        h.ask(asked);
        let case = format!("{width}x{height}, text {larger} larger");
        assert!(h.dock_drawn(), "{case}");
        let frame = test_support::frame(h.cx);
        let view = node_bounds(&frame, VIEW_ID);
        let dock = node_bounds(&frame, DOCK_ID);
        assert!(
            dock.bottom() <= view.bottom(),
            "{case}: {dock:?} in {view:?}"
        );
        assert!(dock.size.height < view.size.height, "{case}");
        let buttons_whole = |h: &mut Harness<'_>| {
            for id in [
                Harness::act("decline"),
                Harness::act("cancel"),
                format!("{DOCK_GO_ID}-next"),
                STOP_TURN_ID.to_owned(),
                MINIMIZE_ID.to_owned(),
            ] {
                let button = h.control(&id).unwrap_or_else(|| panic!("{case}: no {id}"));
                assert_eq!(button.visible_bounds, button.bounds, "{case}: {id}");
            }
        };
        buttons_whole(&mut h);
        advance(h.cx, ASK_GUARD);
        keyboard(&mut h, "enter", false);
        assert!(h.sent().is_empty());
        assert!(h.whole(&format!("{DOCK_PROBLEM_ID}-0")), "{case}");
        buttons_whole(&mut h);
        app.quit();
    }
}

/// Why: typing into a box that is out of view is typing blind. A step's box is new when focus moves to it, and focus alone
/// scrolls only to what already has a place.
///
/// Spec: with a message longer than the pane, the text box is wholly in view once it has focus, both when the form is
/// opened from its strip and when a step leads to it.
#[gpui::test]
fn a_text_box_that_takes_focus_is_in_view(cx: &mut TestAppContext) {
    for stepped in [false, true] {
        let mut app = cx.new_app();
        let mut h = Harness::waiting(&mut app);
        h.size_pane(720., 480.);
        let name = text("name", "Which name?");
        let mut asked = request(
            "q1",
            if stepped {
                vec![choice("size", "Which size?", &["S", "L"]), name]
            } else {
                vec![name]
            },
        );
        asked.message = vec!["A long line of explanation."; 60].join("\n");
        h.ask_open(asked);
        if stepped {
            keyboard(&mut h, "1", false);
            keyboard(&mut h, "enter", false);
        } else {
            press_shown(h.cx, "escape", false);
            assert!(!h.dock_drawn());
            h.click_control(ANSWER_ID);
        }
        h.present();
        assert!(h.whole(DOCK_INPUT_ID), "stepped: {stepped}");
        app.quit();
    }
}

/// Why: a press on Submit takes focus from the text box, and the key hint beside the buttons says something else then.
/// If the buttons wrapped differently under the press, the release would miss.
///
/// Spec: at every pane width the buttons are in the same place with focus in the text box and with focus on the
/// options.
#[gpui::test]
fn the_buttons_dont_move_when_the_text_box_loses_focus(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    h.ask_open(coffee("q1"));
    keyboard(&mut h, "1", false);
    let submit = Harness::act("submit");
    for width in (300..=900).step_by(20) {
        h.size_pane(width as f32, 560.);
        h.tab_to(&submit);
        let before = h.control(&submit).unwrap().bounds;
        let state = h.read(|view, _| view.question_input_state()).unwrap();
        h.cx.update(|window, cx| {
            focus::focus_control(&state.focus_handle(cx), &focus::Mark::take(cx), window, cx);
        });
        settle(h.cx);
        assert_eq!(h.control(&submit).unwrap().bounds, before, "{width}");
    }
}

/// Why: a pick is a slightly long press for many people, and Space is also the key that pages text.
///
/// Spec: with the options scrolled into view under a long message, the repeats of a held Space leave them where they
/// are and toggle nothing.
#[gpui::test]
fn a_held_space_leaves_the_options_where_they_are(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    h.size_pane(720., 480.);
    let mut asked = request(
        "q1",
        vec![many("areas", "Which areas?", &["Parser", "Docs"])],
    );
    asked.message = vec!["A long line of explanation."; 60].join("\n");
    asked.description = Some(asked.message.clone());
    h.ask_open(asked);
    // Twice wraps around to the first of the two.
    keyboard(&mut h, "down", false);
    keyboard(&mut h, "down", false);
    let row = format!("{DOCK_ROW_ID}-0-0");
    assert!(h.whole(&row), "the premise: the highlight is in view");
    keyboard(&mut h, "space", false);
    let before = h.control(&row).unwrap().bounds;
    for _ in 0..3 {
        keyboard(&mut h, "space", true);
    }
    assert_eq!(h.control(&row).unwrap().bounds, before);
    assert_eq!(h.chosen(), ["Parser"]);
}

/// Why: R-4QMTF. The steps and the buttons stand outside the part that scrolls, and a review is read with focus on
/// Submit. Page keys that did nothing there would leave a long form to the mouse, or to a walk back to its stop.
///
/// Spec: with a message longer than the pane, Page Down and End scroll the form on, and Page Up and Home back, with
/// focus on a step above it and on a button under it.
#[gpui::test]
fn the_page_keys_scroll_the_form_from_its_controls(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    h.size_pane(720., 480.);
    let mut asked = batch("q1");
    asked.message = vec!["A long line of explanation."; 60].join("\n");
    h.ask_open(asked);
    let row = format!("{DOCK_ROW_ID}-0-0");
    for control in [
        Harness::act("decline"),
        format!("{DOCK_TABS_ID}-1"),
        format!("{DOCK_GO_ID}-next"),
    ] {
        h.tab_to(&control);
        assert_eq!(h.form_hint(), "Esc Minimize", "{control}");
        keys(h.cx, "home");
        let top = h.control(&row).unwrap().bounds.top();
        for (on, back) in [("pagedown", "pageup"), ("end", "home")] {
            keys(h.cx, on);
            assert!(
                h.control(&row).unwrap().bounds.top() < top,
                "{control}: {on}"
            );
            keys(h.cx, back);
            assert_eq!(
                h.control(&row).unwrap().bounds.top(),
                top,
                "{control}: {back}"
            );
        }
    }
}

/// Why: R-4J7VJ. An option is a row of text with a mark, and what a click on it does is not in its words.
///
/// Spec: the pointer resting on an option shows hover help, where one may be chosen and where several may.
#[gpui::test]
fn resting_on_an_option_says_what_a_click_does(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    let one = choice("size", "Which size?", &["S", "L"]);
    let several = many("areas", "Which areas?", &["Parser", "Docs"]);
    for (id, field) in [("q1", one), ("q2", several)] {
        let asked = request(id, vec![field]);
        h.ask_open(asked.clone());
        assert!(!h.tooltip_shown(), "{id}: the premise: nothing shows yet");
        let option = h.control(&format!("{DOCK_ROW_ID}-0-1")).unwrap();
        h.rest_on(option.bounds.center());
        advance(h.cx, crate::layers::HOVER_DELAY);
        assert!(h.tooltip_shown(), "{id}");
        h.rest_on(gpui::point(px(1.), px(1.)));
        h.send(settled(&asked, QuestionOutcome::Withdrawn));
    }
}

/// Why: the steps show how far along the user is, and a narrow pane can't show all of them. A form that comes back on a
/// later step would otherwise show only the first ones, none of them the step on screen.
///
/// Spec: in a pane too narrow for all the steps, the current one is wholly in view after moving to it, and again when a
/// view made again for the session shows the form where it was left.
#[gpui::test]
fn the_current_step_is_in_view_in_a_narrow_pane(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    h.size_pane(320., 560.);
    h.ask_open(export_batch("q1"));
    let third = format!("{DOCK_TABS_ID}-2");
    assert!(
        !h.whole(&third),
        "the premise: the third step doesn't fit beside the first"
    );
    keyboard(&mut h, "1", false);
    keyboard(&mut h, "enter", false);
    keyboard(&mut h, "enter", false);
    assert!(h.whole(&third), "moved to");
    h.remount();
    h.attach(asking(
        snapshot(Vec::new(), turn_one(), Vec::new()),
        vec![export_batch("q1")],
    ));
    h.choose();
    h.present();
    assert!(h.dock_drawn());
    assert!(h.whole(&third), "come back to");
}

// ---- The settled row -----------------------------------------------------------------------------------------------

/// A model that heard `events` live, after a turn's start.
fn live(events: Vec<Event>) -> Transcript {
    let mut t = Transcript::default();
    t.apply(snapshot(Vec::new(), None, Vec::new()));
    for event in events {
        t.apply(event);
    }
    t
}

/// The same history as a snapshot gives it.
fn replayed(events: Vec<Event>) -> Transcript {
    let mut t = Transcript::default();
    t.apply(snapshot(events, None, Vec::new()));
    t
}

/// Why: the row is the only lasting record of what the user told the agent, and someone reads it weeks later. What they
/// had entered in a form they then turned down was never sent and must not look as if it was.
///
/// Spec: one answer reads as question and answer, several as the answers alone, skipped ones left out. A form declined,
/// dismissed or withdrawn says which, with its message. Every row is folded to begin with, stands outside the work
/// around it, and is the same live and replayed.
#[test]
fn a_settled_form_leaves_one_row_that_says_what_came_of_it() {
    let asked = batch("q1");
    let several = answered_with(
        &asked,
        vec![
            Some(chose(0)),
            None,
            Some(QuestionValue::Boolean { value: false }),
            Some(wrote("first\nsecond")),
            None,
        ],
    );
    let one = answered_with(&coffee("q2"), vec![None, Some(wrote("Water"))]);
    let events = vec![
        several,
        one,
        settled(&coffee("q3"), QuestionOutcome::Declined),
        settled(&coffee("q4"), QuestionOutcome::Cancelled),
        settled(&coffee("q5"), QuestionOutcome::Withdrawn),
    ];
    let expected = [
        "▸ Small · No · first",
        "▸ Something else → Water",
        "▸ Question declined: The agent has a question",
        "▸ Question dismissed: The agent has a question",
        "▸ Question withdrawn, no answer sent: The agent has a question",
    ];
    assert_eq!(drawn(&live(events.clone())), expected);
    assert_eq!(drawn(&replayed(events)), expected);
}

/// Why: "Large" means nothing without what else was offered and what was asked.
///
/// Spec: opened, the row shows the form's title, message and description, and for each field its title, description,
/// options with the chosen ones marked, and the answer whole or that it was skipped.
#[test]
fn an_opened_row_shows_all_that_was_asked_and_sent() {
    let mut asked = batch("q1");
    asked.title = Some("Before I start".into());
    asked.fields[0].description = Some("How much to change".into());
    let row = answered_with(
        &asked,
        vec![
            Some(chose(1)),
            Some(QuestionValue::MultiChoice {
                options: vec!["opt-0".into(), "opt-2".into()],
            }),
            None,
            Some(wrote("first\nsecond")),
            None,
        ],
    );
    let mut t = live(vec![row]);
    let head = t.rows()[0].drawer.clone().expect("the row is a drawer");
    t.toggle(&head.key, head.open);
    assert_eq!(
        drawn(&t),
        [
            "▾ Large · Parser, Tests · first",
            "Before I start",
            "The agent has a question",
            "Which scope?",
            "How much to change",
            "○ Small",
            "● Large",
            "→ Large",
            "Which areas?",
            "■ Parser",
            "□ Docs",
            "■ Tests",
            "→ Parser, Tests",
            "Rename the module?",
            "→ skipped",
            "Any notes?",
            "→ first",
            "  second",
            "How many rounds?",
            "→ skipped",
        ]
    );
}

fn asked_through(call: &str) -> Vec<Event> {
    let mut asked = coffee("q1");
    asked.tool_call = Some(call.into());
    vec![
        Event::QuestionRequested(asked.clone()),
        answered_with(&asked, vec![Some(chose(0)), None]),
    ]
}

fn call(id: &str, kind: ToolKind, title: &str) -> Event {
    Event::ToolCallStarted {
        diff_totals: None,
        omitted_parts: 0,
        started_at_ms: None,
        id: id.into(),
        kind,
        title: title.into(),
        locations: Vec::new(),
        body: Vec::new(),
    }
}

fn done(id: &str, outcome: ToolOutcome, output: Option<&str>) -> Event {
    Event::ToolCallFinished {
        exit_code: None,
        diff_totals: None,
        omitted_parts: 0,
        finished_at_ms: None,
        id: id.into(),
        outcome,
        body: output.map(|text| vec![ToolBody::Text { text: text.into() }]),
    }
}

/// Why: the agent's own tool row for a question says nothing the answer's row doesn't, twice in a row. But hiding a row
/// by its look could hide a real call, and one that failed or said something is worth reading (R-K9N6P).
///
/// Spec: a call the supervisor names as the one that asked, completed without output, has no row, live or replayed, and
/// whichever of the two ends first. With output (even if all of it was cut), a failure or a cancellation it keeps one,
/// and so does a call with the same title that the supervisor didn't name.
#[test]
fn only_the_empty_call_that_asked_is_left_out() {
    let asked = |finish: Event| {
        let mut events = vec![call("t1", ToolKind::Other, "ask_question")];
        events.extend(asked_through("t1"));
        events.push(finish);
        events
    };
    let completed = asked(done("t1", ToolOutcome::Completed, None));
    let mut early = completed.clone();
    let end = early.pop().unwrap();
    early.insert(1, end);
    for events in [completed, early] {
        for t in [live(events.clone()), replayed(events)] {
            assert_eq!(
                drawn(&t),
                ["▸ Which drink would you like? → Espresso"],
                "the answer alone"
            );
        }
    }
    let kept = |events: Vec<Event>| {
        for t in [live(events.clone()), replayed(events)] {
            let rows = drawn(&t);
            assert!(rows.len() > 1, "{rows:?}");
        }
    };
    kept(asked(done("t1", ToolOutcome::Completed, Some("said so"))));
    kept(asked(Event::ToolCallFinished {
        exit_code: None,
        id: "t1".into(),
        outcome: ToolOutcome::Completed,
        finished_at_ms: None,
        body: Some(Vec::new()),
        omitted_parts: 1,
        diff_totals: None,
    }));
    kept(asked(done("t1", ToolOutcome::Failed, None)));
    kept(asked(done("t1", ToolOutcome::Cancelled, None)));
    let mut other = vec![call("t2", ToolKind::Other, "ask_question")];
    other.extend(asked_through("t1"));
    other.push(done("t2", ToolOutcome::Completed, None));
    kept(other);
}

/// Why: rows that go because a call is left out are no output, and the view's count of new lines below a reader who
/// scrolled up would be off by them for good (R-Q76YA).
///
/// Spec: for an asking call among other work and for one that stands alone, the rows that go when its empty end arrives
/// are all counted as folded. After the turn's end the rows are the same as if the call had never been there.
#[test]
fn leaving_the_call_out_counts_as_no_new_line() {
    let turn = |alone: bool, asks: bool| {
        let mut events = vec![Event::TurnStarted {
            turn: 1,
            started_at_ms: ORIGIN,
        }];
        if !alone {
            events.push(call("a", ToolKind::Execute, "make"));
            events.push(done("a", ToolOutcome::Completed, None));
        }
        if asks {
            events.push(call("t1", ToolKind::Other, "ask_question"));
        }
        events.extend(asked_through("t1"));
        if asks {
            events.push(done("t1", ToolOutcome::Completed, None));
        }
        events.extend([
            call("b", ToolKind::Execute, "make"),
            done("b", ToolOutcome::Completed, None),
            Event::TurnFinished {
                turn: 1,
                stop_reason: StopReason::EndTurn,
                finished_at_ms: Some(ORIGIN + 1_000),
            },
        ]);
        events
    };
    let mut went = 0;
    for alone in [false, true] {
        let (with, without) = (live(turn(alone, true)), live(turn(alone, false)));
        assert_eq!(drawn(&with), drawn(&without), "alone: {alone}");
        let mut t = Transcript::default();
        t.apply(snapshot(Vec::new(), None, Vec::new()));
        for event in turn(alone, true) {
            let hides = matches!(&event, Event::ToolCallFinished { id, .. } if id == "t1");
            let before = (t.rows().len().cast_signed(), t.fold_rows());
            t.apply(event);
            if hides {
                let after = (t.rows().len().cast_signed(), t.fold_rows());
                assert_eq!(after.0 - before.0, after.1 - before.1, "alone: {alone}");
                went += before.0 - after.0;
            }
        }
    }
    assert!(went > 0, "the premise: some rows went");
}

/// Why: a replayed question is history. If it brought its form back, the user could answer something long over. And
/// after lost output an ID can come back for another form (R-FW5K0), whose row must not open with the first one's
/// (R-W4Y0S).
///
/// Spec: a history with forms asked and settled leaves none waiting. A row for the same request ID settled at another
/// time folds by itself.
#[test]
fn history_never_brings_a_form_back() {
    let row = |at: u64| {
        let Event::QuestionResolved {
            request_id,
            message,
            outcome,
            tool_call,
            ..
        } = answered_with(&coffee("q1"), vec![Some(chose(0)), None])
        else {
            unreachable!("answered_with() makes a resolution")
        };
        Event::QuestionResolved {
            request_id,
            message,
            outcome,
            tool_call,
            resolved_at_ms: Some(at),
        }
    };
    let restart = Event::Notice {
        kind: farhelm_proto::direct_agent::NoticeKind::Info,
        text: farhelm_proto::direct_agent::RESTART_SEPARATOR.into(),
    };
    let mut t = replayed(vec![row(ORIGIN), restart, row(ORIGIN + 5_000)]);
    assert!(t.questions().is_empty());
    let first = t.rows()[0].drawer.clone().expect("a drawer");
    t.toggle(&first.key, first.open);
    let open: Vec<bool> = t
        .rows()
        .iter()
        .filter_map(|row| row.drawer.as_ref())
        .map(|head| head.open)
        .collect();
    assert_eq!(open, [true, false]);
}

// ---- Keys and scrolling -------------------------------------------------------------------------------------------

impl Harness<'_> {
    /// Read only the hint's part of the footer. The count beside it can stay while the hint goes.
    fn form_hint(&mut self) -> String {
        crate::session_list::tests::texts_within(&test_support::frame(self.cx), DOCK_HINT_ID)
            .into_iter()
            .map(|line| line.text.to_string())
            .collect()
    }

    /// Check both the input's key line and its own help. The box looks the same for a number
    /// and a free answer, but only one can take a line break.
    fn check_field_keys(&mut self, multiline: bool) {
        let input = self.read(|view, _| view.question_input_state()).unwrap();
        assert!(
            self.cx
                .update(|window, cx| input.focus_handle(cx).is_focused(window))
        );
        let expected = if multiline {
            "Enter Submit · Shift+Enter New line · Esc Leave field"
        } else {
            "Enter Submit · Esc Leave field"
        };
        assert_eq!(self.form_hint(), expected);
        assert!(self.whole(DOCK_INPUT_ID));
        let at = node_bounds(&test_support::frame(self.cx), DOCK_INPUT_ID).center();
        self.rest_on(at);
        advance(self.cx, crate::layers::HOVER_DELAY);
        let help = self
            .cx
            .update(|window, cx| crate::layers::shown_tooltip(window, cx))
            .unwrap();
        assert_eq!(
            help.text.contains("Shift+Enter"),
            multiline,
            "{}",
            help.text
        );
    }

    /// Require a visible count with the same number in the mark's accessible name.
    #[track_caller]
    fn form_more(&mut self) -> usize {
        let frame = test_support::frame(self.cx);
        let mark = crate::session_list::tests::within(&frame, DOCK_MORE_ID)[0];
        assert!(!mark.bounds.is_empty());
        assert_eq!(mark.visible_bounds, mark.bounds);
        let lines = crate::session_list::tests::texts_within(&frame, DOCK_MORE_ID);
        assert_eq!(lines.len(), 1);
        let words = &lines[0].text;
        assert_eq!(
            mark.label.as_deref(),
            Some(format!("Question: {words}").as_str())
        );
        words.split_once(" more line").unwrap().0.parse().unwrap()
    }
}

/// An ordinary choice with an alternative in the same field. Unlike the access question,
/// this form offers Clear selection and can be submitted without a separate review.
fn write_in_question() -> QuestionRequest {
    let mut field = optional(choice("drink", "Which drink?", &["Coffee", "Tea"]));
    let QuestionFieldKind::Choice { other, .. } = &mut field.kind else {
        unreachable!()
    };
    *other = true;
    request("drink", vec![field])
}

/// A Tab hint is a promise about the very next press. Verify the handoff to each kind of
/// answer and that controls with their own Space action never advertise an option pick.
#[test]
fn form_keys_follow_focus() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = Harness::waiting(cx);
        test_support::follow(h.cx, &Rc::new(Cell::new(focus::TabReach::EveryControl)));
        h.ask_open(write_in_question());
        assert!(h.editor_focused());
        let options = "↑↓ Move · Space Select · Esc Minimize";
        assert_eq!(h.form_hint(), options);
        keys(h.cx, "tab");
        assert_eq!(
            test_support::focused_id(h.cx).as_deref(),
            Some(DOCK_BODY_ID)
        );
        assert_eq!(
            h.form_hint(),
            "↑↓ Move · Space Select · Tab Other · Esc Minimize"
        );
        keys(h.cx, "tab");
        h.check_field_keys(true);
        keys(h.cx, "escape");
        h.send(Event::PermissionRequested(three_way_ask("r1", None)));
        h.present();
        advance(h.cx, ASK_GUARD);
        assert_eq!(h.form_hint(), options);
        h.send(resolved("r1", "o-no"));
        h.present();
        keyboard(&mut h, "2", false);
        assert_eq!(h.form_hint(), options);
        let clear = format!("{DOCK_GO_ID}-clear-0");
        keys(h.cx, "tab");
        assert!(h.control(&clear).unwrap().flags.focused);
        for control in [
            clear,
            Harness::act("cancel"),
            Harness::act("decline"),
            Harness::act("submit"),
        ] {
            h.tab_to(&control);
            assert_eq!(h.form_hint(), "Esc Minimize", "{control}");
        }
    });
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = Harness::waiting(cx);
        h.ask_open(request("number", vec![whole("count", "How many?")]));
        assert_eq!(h.form_hint(), "Tab Answer · Esc Minimize");
        keys(h.cx, "tab");
        h.check_field_keys(false);
    });
}

/// A request takes Tab from the options. Neither the answers nor Copy, details or the
/// transcript can minimize this form with Escape. Keep the buttons still across that walk.
#[gpui::test]
fn form_keys_go_blank_outside_the_form(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    test_support::follow(h.cx, &Rc::new(Cell::new(focus::TabReach::EveryControl)));
    h.ask_open(coffee("q1"));
    keys(h.cx, "tab");
    assert!(h.form_hint().contains("Tab Answer"));
    h.send(Event::PermissionRequested(three_way_ask("r1", None)));
    h.present();
    advance(h.cx, ASK_GUARD);
    assert_eq!(h.form_hint(), "↑↓ Move · Space Select · Esc Minimize");
    let slot = node_bounds(&test_support::frame(h.cx), DOCK_KEYS_ID);
    keys(h.cx, "tab");
    assert!(option_node(&test_support::frame(h.cx), 0).flags.focused);
    assert!(h.form_hint().is_empty());
    // The activity line's own buttons sit between the details and the transcript.
    // They still handle Escape through the form's controls group.
    for (id, hint) in [
        (ASK_COPY_ID, ""),
        (ASK_DETAILS_ID, ""),
        (MINIMIZE_ID, "Esc Minimize"),
        (STOP_TURN_ID, "Esc Minimize"),
        (TRANSCRIPT_STOP_ID, ""),
    ] {
        keys(h.cx, "shift-tab");
        assert_eq!(test_support::focused_id(h.cx).as_deref(), Some(id));
        assert_eq!(h.form_hint(), hint, "{id}");
        if hint.is_empty() {
            assert_eq!(h.exposed(DOCK_HINT_ID).unwrap().1, None);
        }
        assert_eq!(node_bounds(&test_support::frame(h.cx), DOCK_KEYS_ID), slot);
    }
    // A resolution while Copy has focus must also remember which part of the mixed
    // step lent it the keyboard. Otherwise the next number could pick an option.
    h.send(resolved("r1", "o-no"));
    h.tab_to_text_box();
    h.type_in("table ");
    h.send(Event::PermissionRequested(three_way_ask("r2", None)));
    h.present();
    keys(h.cx, "tab shift-tab");
    assert_eq!(test_support::focused_id(h.cx).as_deref(), Some(ASK_COPY_ID));
    h.send(resolved("r2", "o-no"));
    h.present();
    let input = h.read(|view, _| view.question_input_state()).unwrap();
    assert!(h.cx.update(|window, cx| input.focus_handle(cx).is_focused(window)));
    h.type_in("1");
    assert_eq!(h.read(|_, cx| input.text(cx).to_string()), "table 1");
    assert!(h.sent().is_empty());
}

/// A user can scroll up to reread a question mid-answer. A new guard must neither pull
/// the box back into view nor take the keyboard from it. Exercise the longest field hint
/// with the remaining lines beside it in the smallest pane.
#[test]
fn an_approval_leaves_the_write_in_where_the_user_scrolled() {
    use crate::approvals::region_tests::waiting;
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness_with(cx, vec![waiting(&[])]);
        h.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
        h.choose();
        h.minimum_pane();
        advance(h.cx, IDLE_AFTER);
        let mut form = access_question(true);
        form.message = "Read this line.\n".repeat(80);
        h.ask_open(form);
        h.tab_to_text_box();
        h.type_in("keep");
        let input = h.read(|view, _| view.question_input_state()).unwrap();
        assert_eq!(h.read(|_, cx| input.text(cx)), "keep");
        assert!(h.whole(DOCK_INPUT_ID));
        let full = "Enter Continue · Shift+Enter New line · Esc Leave field";
        assert_eq!(h.exposed(DOCK_HINT_ID).unwrap().1.as_deref(), Some(full));
        let at = test_support::center(h.cx, DOCK_BODY_ID);
        h.rest_on(at);
        h.cx.simulate_event(wheel_at(at, 500.));
        settle(h.cx);
        assert!(!h.whole(DOCK_INPUT_ID));
        let count = h.form_more();
        assert_eq!(h.exposed(DOCK_HINT_ID).unwrap().1.as_deref(), Some(full));
        let frame = test_support::frame(h.cx);
        let hint = &crate::session_list::tests::texts_within(&frame, DOCK_HINT_ID)[0];
        assert!(
            hint.text
                .starts_with("Enter Continue · Shift+Enter New line")
        );
        assert!(hint.visible_bounds.right() <= node_bounds(&frame, DOCK_MORE_ID).left());
        let before = node_bounds(&frame, DOCK_INPUT_ID);
        let uncover = h.cover(Cover::ApprovalCard);
        assert!(h.has_element(DOCK_BLOCKED_ID));
        uncover(&mut h);
        h.present();
        advance(h.cx, ASK_GUARD);
        assert_eq!(h.form_more(), count);
        assert_eq!(
            node_bounds(&test_support::frame(h.cx), DOCK_INPUT_ID),
            before
        );
        assert!(h.cx.update(|window, cx| input.focus_handle(cx).is_focused(window)));
    });
}

/// Even a form that cannot send may still need reading. Its count must follow the scroll,
/// coexist with the approval message and leave the buttons where the user pressed them.
#[test]
fn form_marks_remaining_lines_even_while_busy() {
    use crate::approvals::region_tests::waiting;
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness_with(cx, vec![waiting(&[])]);
        h.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
        h.choose();
        h.minimum_pane();
        advance(h.cx, IDLE_AFTER);
        let mut form = coffee("q1");
        form.message = "Read this line.\n".repeat(80);
        h.ask(form);
        let total = h.form_more();
        let before = h.check_actions(AskLook::Dimmed, "Submit");
        assert!(total > 1);
        advance(h.cx, ASK_GUARD);
        keys(h.cx, "tab");
        assert_eq!(
            test_support::focused_id(h.cx).as_deref(),
            Some(DOCK_BODY_ID)
        );
        assert!(h.form_hint().starts_with("↑↓ Move · Space Select"));
        keys(h.cx, "pagedown");
        assert!(h.form_more() < total);
        let uncover = h.cover(Cover::ApprovalCard);
        assert_eq!(h.check_actions(AskLook::Blocked, "Submit"), before);
        let frame = test_support::frame(h.cx);
        assert!(
            node_bounds(&frame, DOCK_BLOCKED_ID).right()
                <= node_bounds(&frame, DOCK_MORE_ID).left()
        );
        let reason = &crate::session_list::tests::texts_within(&frame, DOCK_BLOCKED_ID)[0];
        assert_eq!(reason.text.as_ref(), ASK_BLOCKED_TEXT);
        assert_eq!(reason.bounds, reason.visible_bounds);
        uncover(&mut h);
        h.present();
        advance(h.cx, ASK_GUARD);
        keys(h.cx, "end");
        assert!(!h.has_element(DOCK_MORE_ID));
        assert_eq!(h.check_actions(AskLook::Ready, "Submit"), before);
        keyboard(&mut h, "1", false);
        assert_eq!(h.chosen(), ["Espresso"]);
        keys(h.cx, "home");
        assert!(h.form_more() > 1);
        keyboard(&mut h, "enter", false);
        assert_eq!(h.responses().0.len(), 1);
        assert!(h.form_more() > 1);
        assert!(h.form_hint().is_empty());
        h.fake().drop_proven_link();
        settle(h.cx);
        h.present();
        assert!(!h.read(|view, _| view.is_live()));
        assert!(h.form_more() > 1);
        assert!(h.form_hint().is_empty());
    });
}

/// A default can be submitted without ever moving the highlight. Reveal it on opening and
/// stepping, then respect a scroll away even when a cover restarts the answer guard.
#[gpui::test]
fn a_selected_option_is_revealed_once_per_step(cx: &mut TestAppContext) {
    use crate::approvals::region_tests::waiting;
    let mut h = harness_with(cx, vec![waiting(&[])]);
    h.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
    h.choose();
    advance(h.cx, IDLE_AFTER);
    let suggested = |id| {
        let mut field = choice(id, "Which size?", &["Small", "Large"]);
        let QuestionFieldKind::Choice { default, .. } = &mut field.kind else {
            unreachable!()
        };
        *default = Some("opt-1".into());
        field
    };
    let mut form = request("sizes", vec![suggested("first"), suggested("second")]);
    form.message = "Read this line.\n".repeat(80);
    // The first draw after returning still uses the old, taller pane's budget.
    // The selected option must survive the smaller cap once the pane is measured.
    h.show_tab(false);
    h.size_pane(720., 420.);
    h.send(Event::QuestionRequested(form));
    h.show_tab(true);
    assert_eq!(test_support::bounds(h.cx, VIEW_ID).size.height, px(420.));
    let first = format!("{DOCK_ROW_ID}-0-1");
    assert!(h.whole(&first));
    assert_eq!(h.chosen(), ["Large"]);
    keys(h.cx, "tab");
    assert_eq!(
        test_support::focused_id(h.cx).as_deref(),
        Some(DOCK_BODY_ID)
    );
    keys(h.cx, "pageup");
    assert!(!h.whole(&first));
    let scrolled = h.control(&first).unwrap().bounds;
    let uncover = h.cover(Cover::ApprovalCard);
    assert!(h.has_element(DOCK_BLOCKED_ID));
    uncover(&mut h);
    h.present();
    advance(h.cx, ASK_GUARD);
    assert_eq!(h.control(&first).unwrap().bounds, scrolled);
    keyboard(&mut h, "1", false);
    assert_eq!(h.chosen(), ["Small"]);
    h.click_control(&format!("{DOCK_GO_ID}-next"));
    assert!(h.whole(&format!("{DOCK_ROW_ID}-1-1")));
    assert_eq!(h.chosen(), ["Large"]);
    h.click_control(&format!("{DOCK_GO_ID}-back"));
    let picked = format!("{DOCK_ROW_ID}-0-0");
    assert!(h.whole(&picked));
    assert_eq!(h.chosen(), ["Small"]);
    keys(h.cx, "home");
    assert!(!h.whole(&picked));
    h.click_control(MINIMIZE_ID);
    assert!(!h.dock_drawn());
    h.click_control(ANSWER_ID);
    assert!(h.whole(&picked));
    assert!(h.sent().is_empty());
}

/// Switching sessions lets an untouched form decide again whether to open. Hiding the tab alone
/// doesn't, and rebuilding the view would lose the scroll position under test.
fn switch_away(h: &mut Harness<'_>) {
    h.show_tab(false);
    h.cx.update(|_, cx| {
        h.view
            .update(cx, |view, cx| view.left_for_another_session(cx));
    });
}

/// Scroll the suggestion out of sight without taking up the form. Replace then leaves it on
/// the activity line on return, with the same view and the same scroll position.
fn retained_on_strip(cx: &mut TestAppContext) -> (Harness<'_>, String) {
    let mut h = Harness::waiting(cx);
    let mut field = choice("size", "Which size?", &["Small", "Large"]);
    let QuestionFieldKind::Choice { default, .. } = &mut field.kind else {
        unreachable!()
    };
    *default = Some("opt-1".into());
    let mut form = request("sizes", vec![field]);
    form.message = "Read this line.\n".repeat(80);
    h.ask_open(form);
    let selected = format!("{DOCK_ROW_ID}-0-1");
    assert!(h.whole(&selected));
    let at = test_support::center(h.cx, DOCK_BODY_ID);
    h.rest_on(at);
    h.cx.simulate_event(wheel_at(at, 500.));
    settle(h.cx);
    assert!(!h.whole(&selected));
    assert!(h.editor_focused());
    h.hold_replace();
    switch_away(&mut h);
    h.show_tab(true);
    assert!(!h.dock_drawn());
    (h, selected)
}

/// Answer must show the suggestion again even when the user never minimized the form.
#[gpui::test]
fn reopening_during_replace_reveals_the_retained_choice(cx: &mut TestAppContext) {
    let (mut h, selected) = retained_on_strip(cx);
    h.click_control(ANSWER_ID);
    assert!(h.whole(&selected));
    assert_eq!(h.chosen(), ["Large"]);
}

/// If Replace skips this session, the form waits until the next visit. It must reveal the
/// suggestion then even though the user never pressed Answer or moved focus into the form.
#[gpui::test]
fn reopening_after_replace_reveals_the_retained_choice(cx: &mut TestAppContext) {
    let (mut h, selected) = retained_on_strip(cx);
    h.release_replace();
    assert!(!h.dock_drawn());
    h.send(Event::SessionMetaUpdated(strip::reported([
        Some("M"),
        None,
        None,
    ])));
    h.size_pane(720., 700.);
    let before = node_bounds(&test_support::frame(h.cx), STATUS_ID)
        .size
        .height;
    switch_away(&mut h);
    // Only the width changes. The settings now stack, taking height away from the form
    // one draw after it first scrolls to the suggestion.
    h.size_pane(420., 700.);
    h.show_tab(true);
    assert!(
        node_bounds(&test_support::frame(h.cx), STATUS_ID)
            .size
            .height
            > before
    );
    assert!(h.editor_focused());
    assert!(h.whole(&selected));
    assert_eq!(h.chosen(), ["Large"]);
}

// ---- The guard as drawn --------------------------------------------------------------------------------------------

impl Harness<'_> {
    /// Check the last frame without asking for a new one. Forcing a draw here would hide a missing wake-up.
    /// Return the positions so the caller can check that a change of hint didn't move any controls.
    fn check_actions(&mut self, look: AskLook, submit: &str) -> Vec<gpui::Bounds<gpui::Pixels>> {
        let nodes = self.cx.update(|window, _| window.driver_nodes().to_vec());
        let named = |id: &str| {
            nodes
                .iter()
                .find(|node| node.element_id.as_deref() == Some(id))
        };
        let mut bounds = vec![named(DOCK_KEYS_ID).unwrap().bounds];
        let words = crate::session_list::tests::texts_within(&nodes, DOCK_HINT_ID)
            .into_iter()
            .map(|text| text.text.to_string())
            .collect::<Vec<_>>();
        match look {
            AskLook::Ready => assert!(
                !words.is_empty() && !words.iter().any(|s| s == ASK_BLOCKED_TEXT),
                "{words:?}"
            ),
            AskLook::Dimmed => assert!(words.is_empty(), "{words:?}"),
            AskLook::Blocked => {
                assert_eq!(words, [ASK_BLOCKED_TEXT]);
                let reason = named(DOCK_BLOCKED_ID).unwrap();
                assert_eq!(reason.role, Some(Role::Status));
                assert_eq!(reason.label.as_deref(), Some(ASK_BLOCKED_TEXT));
                assert_eq!(reason.bounds, named(DOCK_HINT_ID).unwrap().bounds);
            }
        }
        assert!(named(MINIMIZE_ID).unwrap().flags.click);
        for (action, label) in [
            ("submit", submit),
            ("decline", "Decline"),
            ("cancel", "Cancel question"),
        ] {
            let id = Harness::act(action);
            let button = nodes
                .iter()
                .find(|node| {
                    node.role == Some(Role::Button)
                        && node
                            .element_id
                            .as_deref()
                            .is_some_and(|name| name.starts_with(&id))
                })
                .unwrap();
            assert_eq!(
                button.flags.click,
                look == AskLook::Ready,
                "{action} {look:?}"
            );
            let name = if look == AskLook::Blocked {
                format!("{label}: {ASK_BLOCKED_TEXT}")
            } else {
                label.to_owned()
            };
            assert_eq!(button.label.as_deref(), Some(name.as_str()));
            bounds.push(button.bounds);
        }
        bounds
    }
}

/// A new form and the review each need their own redraw when the pause expires. The clock alone must restore the
/// keys and all three actions. Until then the user can already pick, type and go to the next step.
#[gpui::test]
fn form_actions_brighten_without_input(cx: &mut TestAppContext) {
    for review in [false, true] {
        let mut app = cx.new_app();
        let mut h = Harness::waiting(&mut app);
        h.ask(if review { batch("q1") } else { coffee("q1") });
        h.click_control(&format!("{DOCK_ROW_ID}-0-0"));
        let label = if review {
            h.click_control(&format!("{DOCK_GO_ID}-next"));
            h.click_control(&format!("{DOCK_GO_ID}-next"));
            keyboard(&mut h, "1", false);
            h.click_control(&format!("{DOCK_GO_ID}-review"));
            "Submit answers"
        } else {
            assert_eq!(h.chosen(), ["Espresso"]);
            h.tab_to_text_box();
            h.type_in("decaf");
            assert!(h.has_element(DOCK_BOTH_ID));
            "Submit"
        };
        h.present();
        let bounds = h.check_actions(AskLook::Dimmed, label);
        advance(h.cx, ASK_GUARD - Duration::from_millis(1));
        assert_eq!(h.check_actions(AskLook::Dimmed, label), bounds);
        advance(h.cx, Duration::from_millis(1));
        assert_eq!(h.check_actions(AskLook::Ready, label), bounds);
        assert!(h.sent().is_empty());
        app.quit();
    }
}

/// A cover can arrive after layout but before the frame reaches the screen. With the third tab offscreen, even a
/// stale tab reveal would be visible. The old callback must lose its guard before it can schedule the deadline.
#[gpui::test]
fn a_cover_cancels_a_form_still_waiting_for_presentation(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    h.size_pane(320., 560.);
    h.ask_open(export_batch("q1"));
    for key in ["1", "enter", "enter"] {
        keyboard(&mut h, key, false);
    }
    let third = format!("{DOCK_TABS_ID}-2");
    assert!(h.whole(&third));
    h.remount();
    h.fake().attach();
    deliver(
        &mut h.fake(),
        asking(
            snapshot(Vec::new(), turn_one(), Vec::new()),
            vec![export_batch("q1")],
        ),
    );
    h.fake().replay_complete();
    h.choose();
    assert!(!h.whole(&third));
    let cancelled = h.read(|view, _| view.pending_form_cancelled()).unwrap();
    assert!(!cancelled());
    h.cx.update(|_, cx| crate::ticker::set_active_override(Some(false), cx));
    test_support::redraw(h.cx);
    assert!(cancelled());
    h.present();
    advance(h.cx, ASK_GUARD);
    assert!(!h.whole(&third));
    h.cx.update(|_, cx| crate::ticker::set_active_override(Some(true), cx));
    h.present();
    assert!(h.whole(&third));
}

/// A dialog leaves the buttons in sight. Their names, help and the hint must agree on what to do next, while a
/// validation error stays visible and no button moves under the pointer.
#[gpui::test]
fn a_waiting_approval_explains_blocked_form_actions(cx: &mut TestAppContext) {
    use crate::approvals::region_tests::waiting;
    let mut h = harness_with(cx, vec![waiting(&[])]);
    h.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
    h.choose();
    advance(h.cx, IDLE_AFTER);
    h.ask_open(request(
        "q1",
        vec![choice("drink", "Which?", &["Tea", "Coffee"])],
    ));
    h.click_control(&Harness::act("submit"));
    let problem = format!("{DOCK_PROBLEM_ID}-0");
    assert!(h.whole(&problem));
    let before = h.check_actions(AskLook::Ready, "Submit");
    let uncover = h.cover(Cover::ApprovalCard);
    assert_eq!(h.check_actions(AskLook::Blocked, "Submit"), before);
    assert!(h.whole(&problem));
    for button in &before[1..] {
        h.rest_on(gpui::point(px(1.), px(1.)));
        advance(h.cx, Duration::from_secs(1));
        assert!(!h.tooltip_shown());
        h.rest_on(button.center());
        advance(h.cx, crate::layers::HOVER_DELAY);
        let help =
            h.cx.update(|window, cx| crate::layers::shown_tooltip(window, cx))
                .unwrap();
        assert_eq!(help.text.as_ref(), ASK_BLOCKED_TEXT);
    }
    h.click_control(&format!("{DOCK_ROW_ID}-0-0"));
    assert_eq!(h.chosen(), ["Tea"]);
    uncover(&mut h);
    h.present();
    assert_eq!(h.check_actions(AskLook::Dimmed, "Submit"), before);
    advance(h.cx, ASK_GUARD);
    assert_eq!(h.check_actions(AskLook::Ready, "Submit"), before);
}

/// Answering an approval cannot unlock a disconnected form or recall an answer in flight. Keep the real status,
/// suppress the advice and leave Minimize usable while the options are locked.
#[gpui::test]
fn an_approval_does_not_mask_sending_or_disconnect(cx: &mut TestAppContext) {
    use crate::approvals::region_tests::waiting;
    for sending in [true, false] {
        let mut app = cx.new_app();
        let mut h = harness_with(&mut app, vec![waiting(&[])]);
        h.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
        h.choose();
        advance(h.cx, IDLE_AFTER);
        h.ask_open(coffee("q1"));
        h.click_control(&format!("{DOCK_ROW_ID}-0-0"));
        if sending {
            keyboard(&mut h, "enter", false);
            assert_eq!(h.responses().0.len(), 1);
        } else {
            h.fake().drop_proven_link();
            settle(h.cx);
        }
        let note = h.note();
        h.approvals(&["card"], &[]);
        h.present();
        h.check_actions(AskLook::Dimmed, "Submit");
        assert_eq!(h.note(), note);
        assert!(h.control(&format!("{DOCK_ROW_ID}-0-1")).unwrap().disabled);
        h.tab_to_text_box();
        h.type_in("too late");
        assert!(h.read(|view, cx| view.question_input_state().unwrap().text(cx).is_empty()));
        h.click_control(MINIMIZE_ID);
        assert!(!h.dock_drawn());
        app.quit();
    }
}

/// An approval blocks sending but leaves a live form editable. Losing the connection with the same approval up
/// locks both the text box and the two ways of changing steps.
#[gpui::test]
fn a_live_form_can_change_steps_and_type_under_an_approval(cx: &mut TestAppContext) {
    use crate::approvals::region_tests::waiting;
    let mut h = harness_with(cx, vec![waiting(&[])]);
    h.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
    h.choose();
    advance(h.cx, IDLE_AFTER);
    h.ask(batch("q1"));
    h.approvals(&["card"], &[]);
    h.present();
    assert!(h.has_element(DOCK_BLOCKED_ID));
    h.click_control(&format!("{DOCK_TABS_ID}-3"));
    h.tab_to_text_box();
    h.type_in("keep");
    let input = h.read(|view, _| view.question_input_state()).unwrap();
    assert_eq!(h.read(|_, cx| input.text(cx)), "keep");
    let controls = [format!("{DOCK_TABS_ID}-0"), format!("{DOCK_GO_ID}-next")];
    for id in &controls {
        assert!(h.control(id).unwrap().flags.click, "{id}");
    }
    h.fake().drop_proven_link();
    settle(h.cx);
    h.present();
    assert!(!h.has_element(DOCK_BLOCKED_ID));
    for id in &controls {
        assert!(!h.control(id).unwrap().flags.click, "{id}");
    }
    h.tab_to_text_box();
    h.type_in(" out");
    assert_eq!(h.read(|_, cx| input.text(cx)), "keep");
}

/// A long request can push the field being edited below the question's scroll edge. Even at
/// maximum zoom in the smallest pane, keep that field and the form's buttons in view. The
/// request must leave room to read the action and scroll to a fully visible answer.
#[test]
fn a_long_permission_request_leaves_the_answer_in_view() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = Harness::waiting(cx);
        h.cx.update(|_, cx| text_size::step(30, cx));
        h.minimum_pane();
        let mut form = request("q1", vec![text("name", "Which name?")]);
        form.message = vec!["A long explanation."; 30].join("\n");
        h.ask_open(form);
        assert!(!h.whole(DOCK_INPUT_ID));
        h.tab_to_text_box();
        let answer = "keep\n".repeat(5);
        h.paste_text(&answer);
        let input = h.read(|view, _| view.question_input_state()).unwrap();
        check_answer_end(&mut h, &input, &answer);

        let mut ask = overflowing_ask();
        let last = ask.options.len() - 1;
        ask.body = long_edit_body();
        h.send(Event::PermissionRequested(ask));
        h.present();
        check_answer_end(&mut h, &input, &answer);
        let frame = test_support::frame(h.cx);
        let bounds = |id| node_bounds(&frame, id);
        assert!(!bounds(super::super::view::TRANSCRIPT_ID).is_empty());
        assert!(!bounds(ASK_DETAILS_ID).is_empty());
        assert!(!bounds(ASK_COPY_ID).is_empty());
        assert!(h.whole(ASK_COPY_ID));
        assert!(bounds(ASK_DETAILS_ID).right() <= bounds(ASK_COPY_ID).left());
        assert!(bounds(ASK_COPY_ID).bottom() <= bounds(ASK_OPTIONS_ID).top());
        assert!(bounds(ASK_DETAILS_ID).bottom() <= bounds(ASK_OPTIONS_ID).top());
        assert!(bounds(ASK_KEYS_ID).bottom() <= bounds(DOCK_ID).top());
        let submit = h.control(&Harness::act("submit")).unwrap();
        assert!(!submit.bounds.is_empty());
        assert_eq!(submit.visible_bounds, submit.bounds);
        let first = option_node(&frame, 0);
        assert!(!first.bounds.is_empty());
        assert_eq!(first.visible_bounds, first.bounds);
        assert!(option_node(&frame, last).visible_bounds.is_empty());
        keys(h.cx, "tab");
        assert!(option_node(&test_support::frame(h.cx), 0).flags.focused);
        keys(h.cx, "end");
        let frame = test_support::frame(h.cx);
        let answer = option_node(&frame, last);
        assert_eq!(answer.visible_bounds, answer.bounds);
        assert!(h.sent().is_empty());
    });
}

/// A displaced upload belongs to history. It cannot fill the empty editor, so it
/// must not turn the form's one chance to open automatically into a strip.
#[gpui::test]
fn an_upload_in_history_does_not_hold_back_a_question(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    h.type_in("earlier");
    keys(h.cx, "ctrl-c");
    h.drop_file(&real_file());
    let upload = h.upload(UploadSource::File(real_file()));
    keys(h.cx, "up");
    assert_eq!(h.draft_text(), "earlier");
    keys(h.cx, "ctrl-c");
    advance(h.cx, IDLE_AFTER);
    h.ask_open(coffee("q1"));
    upload.answer(Ok("/srv/up/file".into()));
    h.present();
    assert!(h.dock_drawn());
    assert!(h.read(|v, _| v.chips()).is_empty());
}

/// An idle, empty editor would normally give way to this form. Replace leaves it on
/// the activity line, but the user can still open it without losing the Replace status.
#[gpui::test]
fn replace_leaves_a_blocking_form_on_the_activity_line(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    h.hold_replace();
    advance(h.cx, IDLE_AFTER);
    assert!(h.editor_focused());
    assert_eq!(h.draft_text(), "");
    h.ask(coffee("q1"));
    assert!(!h.dock_drawn());
    assert!(h.status().starts_with("◆ Waiting for your answer"));
    assert!(h.has_element(COMPOSER_ID));
    h.click_control(ANSWER_ID);
    assert!(h.dock_drawn());
    assert!(!h.has_element(COMPOSER_ID));
    h.assert_replacing();
    // Also enter Replace with a form already engaged, so a redraw that builds the
    // status only when the editor is present can't pass on a previously drawn line.
    h.release_replace();
    assert!(h.dock_drawn());
    h.hold_replace();
    assert!(h.dock_drawn());
    assert!(!h.has_element(COMPOSER_ID));
    assert!(h.sent().is_empty());
}

/// A read-only field reports no Enter of its own, so the key could go dead on a question that opened just before
/// Replace while arrows and digits still worked. Replace can wait indefinitely, and the user would see no reason.
///
/// Spec: with a form open over the empty editor and Replace holding it, Enter within the guard does nothing. After the
/// guard it takes the form up, as it does without Replace, and the question can be answered with the keyboard. No
/// prompt goes out.
#[gpui::test]
fn enter_takes_up_an_open_form_during_replace(cx: &mut TestAppContext) {
    let mut h = Harness::waiting(cx);
    h.ask(coffee("q1"));
    assert!(h.dock_drawn(), "the premise: the form opened by itself");
    h.hold_replace();
    assert!(h.editor_focused(), "the premise: it isn't taken up yet");
    keyboard(&mut h, "enter", false);
    assert!(h.editor_focused(), "nothing happens within the guard");
    advance(h.cx, ASK_GUARD);
    keyboard(&mut h, "enter", false);
    assert!(h.dock_drawn());
    assert!(!h.editor_focused(), "the form has the keys now");
    assert!(h.sent().is_empty());
    keyboard(&mut h, "1", false);
    keyboard(&mut h, "enter", false);
    assert_eq!(
        h.responses().0,
        [submitted("q1", vec![answer("drink", chose(0))])]
    );
    h.assert_replacing();
}
