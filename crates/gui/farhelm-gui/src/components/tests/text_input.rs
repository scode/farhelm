//! Tests of the text input: the events it reports to its owner (a completion, which joins the undo history, reports
//! none), the growing box, the field that keeps line breaks, whether an Enter was a held repeat, the Up and Down keys it
//! hands to the owner of the list beside it, the Edit menu's Copy, Paste and Select All reaching each kind of field, a
//! field's Copy and Cut counted as the app's clipboard writes, and the sequence prefix a launcher field takes with
//! nothing selected, by each platform's rule, and where a prompt composer's block caret is drawn.

use std::cell::RefCell;
use std::rc::Rc;

use farhelm_input_mapping::Platform;
use gpui::{
    AppContext as _, Context, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    Styled as _, Subscription, TestAppContext, VisualTestContext, Window, div, px,
};

use crate::actions::THIS_PLATFORM;
use crate::components::{
    EditCommand, HoverHelp, TextInput, TextInputEvent, TextInputState, Vertical,
};
use crate::test_support::{bounds, check, click, frame, keys, open, redraw};

/// How a test makes a field's state: [`TextInputState::new`], [`TextInputState::new_keeping_line_breaks`] or a growing
/// box ([`TextInputState::new_growing`]).
type MakeState = fn(&mut Window, &mut gpui::App) -> TextInputState;

/// A view that owns a text input's state, as an editor does, and records every event the input reports. It is drawn
/// 200 pixels wide under `selector`.
struct Field {
    state: TextInputState,
    events: Rc<RefCell<Vec<TextInputEvent>>>,
    selector: &'static str,
    _events: Subscription,
}

impl Field {
    fn new(
        events: &Rc<RefCell<Vec<TextInputEvent>>>,
        window: &mut Window,
        cx: &mut Context<Field>,
    ) -> Field {
        Field::made(TextInputState::new, "field-box", events, window, cx)
    }

    /// A field whose state `make` makes, drawn under `selector`.
    fn made(
        make: MakeState,
        selector: &'static str,
        events: &Rc<RefCell<Vec<TextInputEvent>>>,
        window: &mut Window,
        cx: &mut Context<Field>,
    ) -> Field {
        let state = make(window, cx);
        let subscription = state.subscribe(window, cx, |field: &mut Field, event, _, _| {
            field.events.borrow_mut().push(event)
        });
        Field {
            state,
            events: events.clone(),
            selector,
            _events: subscription,
        }
    }
}

impl Render for Field {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let selector = self.selector;
        div()
            .debug_selector(move || selector.into())
            .w(px(200.))
            .child(TextInput::new(
                "field",
                &self.state,
                "Title",
                HoverHelp::tooltip("The title"),
            ))
    }
}

/// Why this matters: an editor keeps its draft in step with the field from the field's change events, and saves on
/// Enter; with neither reported, the Rename editor could not mark its draft touched or submit from the keyboard
/// (R-67WK1). A value the editor itself puts into the field (a rename the helm pushes) must not count as
/// the user's edit, or following a push would mark the draft touched and stop it following.
///
/// Specification: each typed character reports one `Changed`; `set_text` reports nothing, also for a value holding a
/// line break the field strips; Enter reports `Submitted` and nothing else, and leaves the text as it was (Kit's own
/// change report for Enter, which changes nothing, is not passed on).
#[gpui::test]
fn a_text_input_reports_edits_and_enter_and_not_a_value_set_by_its_owner(cx: &mut TestAppContext) {
    let events = Rc::new(RefCell::new(Vec::new()));
    let made: Rc<RefCell<Option<gpui::Entity<Field>>>> = Rc::new(RefCell::new(None));
    let (recorded, kept) = (events.clone(), made.clone());
    let cx = open(cx, move |window, cx| {
        let field = kept
            .borrow_mut()
            .get_or_insert_with(|| cx.new(|cx| Field::new(&recorded, window, cx)))
            .clone();
        field.into_any_element()
    });
    click(cx, "field-box");
    keys(cx, "a b");
    assert_eq!(
        *events.borrow(),
        [TextInputEvent::Changed, TextInputEvent::Changed]
    );

    let field = made.borrow().clone().expect("the field was drawn");
    events.borrow_mut().clear();
    cx.update(|window, cx| {
        let state = field.read(cx).state.clone();
        // With a line break, which the single-line field strips: what Enter's no-op edit is compared against below
        // must be the text the field holds, not the text it was given.
        state.set_text("pushed\n", window, cx);
    });
    cx.run_until_parked();
    check(cx);
    assert_eq!(
        *events.borrow(),
        [],
        "a value set by the owner is not an edit"
    );

    keys(cx, "enter");
    assert_eq!(
        *events.borrow(),
        [TextInputEvent::Submitted { held: false }]
    );
    let text = cx.update(|_, cx| field.read(cx).state.text(cx));
    assert_eq!(
        text.as_ref(),
        "pushed",
        "Enter submitted and inserted nothing"
    );
}

/// Why this matters: the direct agent's slash-command menu completes the draft with `set_text_at_end`, and Undo after
/// a completion must step back through it rather than find the history wiped, as `set_text` wipes it (the triage of
/// `trailing-slash-completion-undo`). The completion is still the owner's text, not the user's: the menu reads a
/// `Changed` as the user editing, which would drop the pick the completion made (R-51AQN). Kit's undo-keeping
/// replacement does emit its change event, which the field must not pass on.
///
/// Specification: in a single-line field and a growing box, `ab` typed reports two `Changed`; `set_text_at_end("abc")`
/// then holds `abc` and reports nothing; Undo brings back `ab` and reports one `Changed`, being the user's; and
/// `set_text_at_end` with the text already held reports nothing and leaves the history alone, so a second Undo still
/// takes back the typing, to an empty field.
#[gpui::test]
fn a_completion_joins_the_undo_history_and_reports_no_edit(cx: &mut TestAppContext) {
    let (cx, fields) = open_fields(cx, &[("line", TextInputState::new), ("box", growing_box)]);
    for (selector, field) in [("line", &fields[0]), ("box", &fields[1])] {
        focus_field(cx, selector, field);
        keys(cx, "a b");
        assert_eq!(
            take(cx, field),
            ("ab".into(), vec![TextInputEvent::Changed; 2]),
            "the premise: {selector} took the typing"
        );
        let complete = |cx: &mut VisualTestContext, text: &'static str| {
            cx.update(|window, cx| {
                let state = field.read(cx).state.clone();
                state.set_text_at_end(text, window, cx);
            });
            redraw(cx);
        };
        complete(cx, "abc");
        assert_eq!(
            take(cx, field),
            ("abc".into(), vec![]),
            "{selector}: a completion is no edit"
        );
        from_menu(cx, EditCommand::Undo);
        assert_eq!(
            take(cx, field),
            ("ab".into(), vec![TextInputEvent::Changed]),
            "{selector}: Undo takes the completion back, and is the user's edit"
        );
        complete(cx, "ab");
        assert_eq!(
            take(cx, field),
            ("ab".into(), vec![]),
            "{selector}: a completion that changes nothing reports nothing"
        );
        from_menu(cx, EditCommand::Undo);
        // Kit groups the run of typing into one step, so the step before the completion is the empty field.
        assert_eq!(
            take(cx, field).0,
            "",
            "{selector}: the history from before the completion is still there"
        );
    }
}

/// A growing box three rows tall, for the tests below.
fn growing_box(window: &mut Window, cx: &mut gpui::App) -> TextInputState {
    TextInputState::new_growing(3, window, cx)
}

/// The growing box holds multi-line text (a launch's first message, a template's prompt), so Enter must type a line
/// break rather than submit, as the old `<textarea>` did, and a tab in the value must stay in it (R-FFS9P: "Newline and
/// tab remain editable"); Tab itself moves focus on, as it did out of the old textarea, or a keyboard user could not
/// leave the box. Specified: typing a letter, Enter and a letter gives a two-line value reported as three edits and no
/// submission; a value set with a tab keeps it, and Tab then leaves it unchanged and moves focus to the next field.
#[gpui::test]
fn a_growing_box_takes_line_breaks_keeps_tabs_and_lets_tab_move_on(cx: &mut TestAppContext) {
    let (cx, fields) = open_fields(cx, &[("box", growing_box), ("next", TextInputState::new)]);
    let (grown, next) = (&fields[0], &fields[1]);
    click(cx, "box");
    keys(cx, "a enter b");
    assert_eq!(
        take(cx, grown),
        ("a\nb".into(), vec![TextInputEvent::Changed; 3]),
        "Enter typed a line break, reported as an edit and never as a submission"
    );
    cx.update(|window, cx| {
        let state = grown.read(cx).state.clone();
        state.set_text("one\ttwo", window, cx);
    });
    cx.run_until_parked();
    keys(cx, "tab x");
    assert_eq!(
        take(cx, grown).0,
        "one\ttwo",
        "the tab stayed in the value, and Tab typed nothing into it"
    );
    assert_eq!(take(cx, next).0, "x", "Tab moved focus to the next field");
}

/// The masked field stands in for the old `type="password"` inputs (the ntfy access token): its owner must get the text
/// as typed, or a save would send something else, while the window must not show it. Specified: "abc" typed into a
/// plain field and "xyz" into a masked one each report three edits and hold what was typed; the painted frame shows
/// "abc" (the premise that a field's text is painted at all) and nowhere "xyz". The password control remains named
/// for its field, and the frame's accessible names contain no raw secret.
#[gpui::test]
fn a_masked_input_holds_what_was_typed_and_paints_none_of_it(cx: &mut TestAppContext) {
    let (cx, fields) = open_fields(
        cx,
        &[
            ("plain", TextInputState::new),
            ("secret", TextInputState::new_masked),
        ],
    );
    click(cx, "plain");
    keys(cx, "a b c");
    click(cx, "secret");
    keys(cx, "x y z");
    let edits = vec![TextInputEvent::Changed; 3];
    assert_eq!(take(cx, &fields[0]), ("abc".into(), edits.clone()));
    assert_eq!(take(cx, &fields[1]), ("xyz".into(), edits));
    let nodes = frame(cx);
    let password = nodes
        .iter()
        .find(|node| node.role == Some(gpui::Role::PasswordInput))
        .expect("the password control is accessible");
    assert_eq!(password.label.as_deref(), Some("Title"));
    assert!(
        nodes
            .iter()
            .filter_map(|node| node.label.as_deref())
            .all(|text| !text.contains("xyz")),
        "accessible names must omit the secret"
    );
    let painted: String = nodes
        .into_iter()
        .flat_map(|node| node.texts.into_iter().map(|line| line.text.to_string()))
        .collect();
    assert!(painted.contains("abc"), "the premise: {painted:?}");
    assert!(
        !painted.contains("xyz"),
        "the secret is masked: {painted:?}"
    );
}

/// R-FFS9P's and R-EJHF8's multi-line boxes have no resize corner any more (decided by the maintainer on 2026-11-13):
/// they grow with their text up to a cap and then scroll, so a long prompt neither hides behind a fixed box nor pushes
/// a dialog's answers off the window. Specified: the box starts at its rows; five lines make it taller; it is still
/// growing one line short of the cap and stops at the cap's twelve lines, and thirty lines leave it at that height.
/// (Line breaks set the rows here, not wrapping, so the test context's stand-in text system measures the same as the
/// real one; the golden shows real wrapping.)
#[gpui::test]
fn a_growing_box_grows_with_its_lines_up_to_its_cap(cx: &mut TestAppContext) {
    let (cx, fields) = open_fields(cx, &[("box", growing_box)]);
    let grown = fields[0].clone();
    let mut height_with = |lines: usize| {
        let text: Vec<String> = (1..=lines).map(|n| format!("line {n}")).collect();
        cx.update(|window, cx| {
            let state = grown.read(cx).state.clone();
            state.set_text(text.join("\n"), window, cx);
        });
        redraw(cx);
        bounds(cx, "box").size.height
    };
    let max = crate::components::text_input::GROWING_MAX_ROWS;
    let (one, three, five) = (height_with(1), height_with(3), height_with(5));
    let (below, cap, past) = (height_with(max - 1), height_with(max), height_with(30));
    assert_eq!(one, three, "the box starts at its three rows");
    assert!(
        five > three,
        "five lines made it taller: {three:?} then {five:?}"
    );
    assert!(
        cap > below,
        "it grew up to the cap's {max} lines: {below:?} then {cap:?}"
    );
    assert_eq!(past, cap, "past the cap it stays as tall as at the cap");
}

// ---- The field that keeps line breaks -------------------------------------------------------------------------------

/// Undo, as the platform's shortcut does in a text field.
const UNDO: &str = if cfg!(target_os = "macos") {
    "cmd-z"
} else {
    "ctrl-z"
};

/// Redo, as the platform's shortcut does in a text field.
const REDO: &str = if cfg!(target_os = "macos") {
    "cmd-shift-z"
} else {
    "ctrl-y"
};

/// Paste, as the platform's shortcut does in a text field.
const PASTE: &str = if cfg!(target_os = "macos") {
    "cmd-v"
} else {
    "ctrl-v"
};

/// Enter with the platform modifier, which Kit binds to its secondary Enter.
const PLATFORM_ENTER: &str = if cfg!(target_os = "macos") {
    "cmd-enter"
} else {
    "ctrl-enter"
};

/// Open a window drawing one [`Field`] per `(selector, make)` pair, in a column, and hand back the fields once drawn.
fn open_fields<'a>(
    cx: &'a mut TestAppContext,
    fields: &'static [(&'static str, MakeState)],
) -> (&'a mut VisualTestContext, Vec<gpui::Entity<Field>>) {
    let made: Rc<RefCell<Vec<gpui::Entity<Field>>>> = Rc::new(RefCell::new(Vec::new()));
    let kept = made.clone();
    let cx = open(cx, move |window, cx| {
        let mut kept = kept.borrow_mut();
        if kept.is_empty() {
            for (selector, make) in fields {
                let events = Rc::new(RefCell::new(Vec::new()));
                kept.push(cx.new(|cx| Field::made(*make, selector, &events, window, cx)));
            }
        }
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .children(kept.iter().cloned())
            .into_any_element()
    });
    let fields = made.borrow().clone();
    (cx, fields)
}

/// The text a field holds and the events it reported since the last call, which clears them.
fn take(cx: &mut VisualTestContext, field: &gpui::Entity<Field>) -> (String, Vec<TextInputEvent>) {
    cx.update(|_, cx| {
        let field = field.read(cx);
        let events = field.events.borrow_mut().drain(..).collect();
        (field.state.text(cx).to_string(), events)
    })
}

/// Why this matters: R-EGXWB refuses a supplied session title that holds a newline, and the refusal belongs to the
/// supervisor. A field that quietly repaired a pasted line break would save "fix bug" for a pasted "fix\nbug": a title
/// the user never typed, saved without a word, which is what the old Rename field's textarea existed to prevent. The
/// old field also stayed one row tall on purpose, rather than growing to show the pasted lines.
///
/// Specification: a paste of "fix\nbug" into the field from `new_keeping_line_breaks` leaves exactly that text and
/// reports one `Changed`, and the field stays as tall as before; the same paste into the single-line field leaves
/// "fix bug" (the repair this variant exists to avoid: Kit's one-line field pastes a line break as a space, as a
/// browser's does). `set_text` with a line break keeps it and reports nothing.
#[gpui::test]
fn a_pasted_line_break_is_kept_in_a_field_that_stays_one_row(cx: &mut TestAppContext) {
    let (cx, fields) = open_fields(
        cx,
        &[
            ("kept", TextInputState::new_keeping_line_breaks),
            ("spaced", TextInputState::new),
        ],
    );
    let (kept, spaced) = (&fields[0], &fields[1]);
    let one_row = bounds(cx, "kept").size.height;
    cx.update(|_, cx| cx.write_to_clipboard(gpui::ClipboardItem::new_string("fix\nbug".into())));

    click(cx, "kept");
    keys(cx, PASTE);
    assert_eq!(
        take(cx, kept),
        ("fix\nbug".into(), vec![TextInputEvent::Changed]),
        "the paste kept its line break and was reported once"
    );
    assert_eq!(
        bounds(cx, "kept").size.height,
        one_row,
        "the field stayed one row"
    );

    click(cx, "spaced");
    keys(cx, PASTE);
    assert_eq!(
        take(cx, spaced).0,
        "fix bug",
        "the single-line field turns the same paste into one line"
    );

    cx.update(|window, cx| {
        let state = kept.read(cx).state.clone();
        state.set_text("pushed\nvalue", window, cx);
    });
    cx.run_until_parked();
    check(cx);
    assert_eq!(
        take(cx, kept),
        ("pushed\nvalue".into(), vec![]),
        "a value set by the owner keeps its line break and is not an edit"
    );
}

/// Why this matters: the field keeps line breaks only so that a paste reaches the supervisor intact; typing must not
/// be able to make one, or the Rename editor would turn a user's Enter (meant to save) into a title the supervisor
/// refuses. Kit's text area breaks the line on Shift+Enter even when Enter submits, and GPUI types Enter's character
/// into the field after Kit submits, so both had to be taken away.
///
/// Specification: in the field from `new_keeping_line_breaks` holding typed text, Enter, Shift+Enter and the platform
/// modifier's Enter each report `Submitted` and nothing else and leave the text as it was, also with the whole text
/// selected; Tab moves focus on to the next field rather than typing a tab.
#[gpui::test]
fn typing_enter_in_the_field_that_keeps_line_breaks_submits_and_inserts_nothing(
    cx: &mut TestAppContext,
) {
    let (cx, fields) = open_fields(
        cx,
        &[
            ("kept", TextInputState::new_keeping_line_breaks),
            ("next", TextInputState::new),
        ],
    );
    let kept = &fields[0];
    click(cx, "kept");
    keys(cx, "a b");
    assert_eq!(
        take(cx, kept),
        (
            "ab".into(),
            vec![TextInputEvent::Changed, TextInputEvent::Changed]
        ),
        "the premise: typing reaches the field"
    );

    for chord in ["enter", "shift-enter", PLATFORM_ENTER] {
        keys(cx, chord);
        assert_eq!(
            take(cx, kept),
            ("ab".into(), vec![TextInputEvent::Submitted { held: false }]),
            "{chord} submitted and inserted nothing"
        );
        crate::test_support::select_all_text(cx);
        keys(cx, chord);
        assert_eq!(
            take(cx, kept),
            ("ab".into(), vec![TextInputEvent::Submitted { held: false }]),
            "{chord} with the text selected submitted and replaced nothing"
        );
        keys(cx, "end");
    }

    keys(cx, "tab x");
    assert_eq!(take(cx, kept).0, "ab", "Tab typed nothing into the field");
    assert_eq!(
        take(cx, &fields[1]).0,
        "x",
        "Tab moved focus on to the next field"
    );
}

// ---- A held Enter ---------------------------------------------------------------------------------------------------

/// Why this matters: Kit's field submits on every auto-repeat of a held Enter, and an owner whose main action must run
/// once per press (R-9RDJC for the launcher: "A held Enter never launches") can tell a repeat from a press only by what
/// the event says. A flag read from the wrong key-down would launch on a repeat or drop a real press.
///
/// Specification: in the single-line field and in the field that keeps line breaks, a fresh Enter reports
/// `Submitted { held: false }`, its auto-repeat `Submitted { held: true }`, and the next fresh Enter
/// `Submitted { held: false }` again, each with nothing else, and the text stays as typed.
#[gpui::test]
fn an_enter_says_whether_it_was_a_held_repeat(cx: &mut TestAppContext) {
    let (cx, fields) = open_fields(
        cx,
        &[
            ("line", TextInputState::new),
            ("kept", TextInputState::new_keeping_line_breaks),
        ],
    );
    for (selector, field) in ["line", "kept"].into_iter().zip(&fields) {
        click(cx, selector);
        keys(cx, "a");
        assert_eq!(
            take(cx, field),
            ("a".into(), vec![TextInputEvent::Changed]),
            "the premise: {selector} has focus"
        );
        for held in [false, true, false] {
            super::press(cx, "enter", held);
            assert_eq!(
                take(cx, field),
                ("a".into(), vec![TextInputEvent::Submitted { held }]),
                "{selector}: an Enter with held {held}"
            );
        }
    }
}

/// Why this matters: Enter pressed elsewhere goes on repeating into a field the user clicks while it is down, the one
/// move of focus a held Enter follows (R-TJPYT). Were that first repeat reported as a fresh press, an owner's
/// once-per-press action would run on a key the user pressed for something else. The checkbox, the radio group and the
/// select read the platform's held flag the same way, so no control disagrees about which Enter is held.
///
/// Specification: after a fresh Enter in one field and a click on a second, the held repeat that arrives in the second
/// reports `Submitted { held: true }` there, and the first field reports nothing more.
#[gpui::test]
fn a_held_enter_first_pressed_elsewhere_is_held_in_the_field(cx: &mut TestAppContext) {
    let (cx, fields) = open_fields(
        cx,
        &[
            ("first", TextInputState::new),
            ("second", TextInputState::new),
        ],
    );
    click(cx, "first");
    super::press(cx, "enter", false);
    assert_eq!(
        take(cx, &fields[0]).1,
        [TextInputEvent::Submitted { held: false }],
        "the premise: the first press was the first field's"
    );
    click(cx, "second");
    // Asserted rather than shown by typing, which would put a keystroke between the press and its repeat.
    assert!(
        cx.update(|window, cx| fields[1].read(cx).state.focus_handle(cx).is_focused(window)),
        "the premise: the second field has focus"
    );
    super::press(cx, "enter", true);
    assert_eq!(
        take(cx, &fields[1]).1,
        [TextInputEvent::Submitted { held: true }]
    );
    assert_eq!(take(cx, &fields[0]).1, [], "the first field saw no repeat");
}

/// Why this matters: an Enter chord Kit has no binding for (Alt+Enter) passes the field's key-down listener and submits
/// nothing, so its held flag stays recorded. The Shift+Enter that the field keeping line breaks rewrites at the action
/// never passes that listener; were it to read the leftover flag, a fresh press would be reported as held, and an owner
/// that skips held Enters would drop it.
///
/// Specification: in the field that keeps line breaks, a held Alt+Enter reports nothing and leaves the text, and a
/// fresh Shift+Enter after it reports `Submitted { held: false }`.
#[gpui::test]
fn a_shift_enter_never_reads_an_earlier_enter_that_submitted_nothing(cx: &mut TestAppContext) {
    let (cx, fields) = open_fields(cx, &[("kept", TextInputState::new_keeping_line_breaks)]);
    click(cx, "kept");
    keys(cx, "a");
    assert_eq!(
        take(cx, &fields[0]),
        ("a".into(), vec![TextInputEvent::Changed]),
        "the premise: kept has focus"
    );
    super::press(cx, "alt-enter", true);
    assert_eq!(
        take(cx, &fields[0]),
        ("a".into(), vec![]),
        "the premise: a held Alt+Enter submits nothing"
    );
    super::press(cx, "shift-enter", false);
    assert_eq!(
        take(cx, &fields[0]),
        ("a".into(), vec![TextInputEvent::Submitted { held: false }])
    );
}

// ---- Control-key editing --------------------------------------------------------------------------------------------

/// Both Kit field types must use the installed editing bindings, including Linux's former Select All chord.
/// Verify caret movement by inserting at the new position and check each deletion against the resulting text.
#[gpui::test]
fn control_keys_edit_text_in_fields_and_text_areas(cx: &mut TestAppContext) {
    let (cx, fields) = open_fields(
        cx,
        &[
            ("line", TextInputState::new),
            ("kept", TextInputState::new_keeping_line_breaks),
            ("growing", |window, cx| {
                TextInputState::new_growing(3, window, cx)
            }),
        ],
    );
    for (selector, field) in ["line", "kept", "growing"].into_iter().zip(&fields) {
        focus_field(cx, selector, field);
        assert_eq!(take(cx, field).0, "", "the premise: {selector} is empty");
        for (chords, expected) in [
            ("a b c ctrl-b ctrl-b x", "axbc"),
            ("ctrl-f y", "axbyc"),
            ("ctrl-a ctrl-d", "xbyc"),
            ("ctrl-e ctrl-h", "xby"),
            ("ctrl-a ctrl-f ctrl-k", "x"),
        ] {
            keys(cx, chords);
            assert_eq!(take(cx, field).0, expected, "{selector}: {chords}");
        }
    }
}

/// A text area without suggestions uses the Control keys to move and edit within individual lines.
/// Distinct lines reveal whether a key moved to a field boundary or removed text beyond the current line.
#[gpui::test]
fn control_keys_respect_line_boundaries_in_text_areas(cx: &mut TestAppContext) {
    let (cx, fields) = open_fields(
        cx,
        &[("growing", |window, cx| {
            TextInputState::new_growing(3, window, cx)
        })],
    );
    let field = &fields[0];
    focus_field(cx, "growing", field);
    keys(cx, "a b enter c d enter e f");
    assert_eq!(take(cx, field).0, "ab\ncd\nef");

    keys(cx, "ctrl-b ctrl-p x");
    assert_eq!(take(cx, field).0, "ab\ncxd\nef");
    keys(cx, "ctrl-b ctrl-n y");
    assert_eq!(take(cx, field).0, "ab\ncxd\neyf");

    keys(cx, "ctrl-p ctrl-a i ctrl-e j");
    assert_eq!(take(cx, field).0, "ab\nicxdj\neyf");
    keys(cx, "ctrl-b ctrl-b ctrl-k");
    assert_eq!(take(cx, field).0, "ab\nicx\neyf");
}

// ---- A field that drives a list: the arrows handed over -------------------------------------------------------------

/// Why this matters: GPUI Kit's single-line field takes Up and Down for caret moves it then does nothing with, so
/// without the hand-over a search field could never move a selection in the list beside it (the quick switcher's
/// arrows). Taking the keys must not cost the field its text or its focus.
///
/// Specification: in a field drawn with `on_vertical`, the arrows and their Control-key equivalents reach
/// the handler once each in order. The field keeps its text and focus.
#[gpui::test]
fn up_and_down_reach_the_fields_owner_and_leave_the_field_alone(cx: &mut TestAppContext) {
    let arrows = Rc::new(RefCell::new(Vec::new()));
    let made: Rc<RefCell<Option<TextInputState>>> = Rc::new(RefCell::new(None));
    let (recorded, kept) = (arrows.clone(), made.clone());
    let cx = open(cx, move |window, cx| {
        let state = kept
            .borrow_mut()
            .get_or_insert_with(|| TextInputState::new(window, cx))
            .clone();
        let recorded = recorded.clone();
        div()
            .debug_selector(|| "field-box".into())
            .w(px(200.))
            .child(
                TextInput::new(
                    "field",
                    &state,
                    "Search",
                    HoverHelp::tooltip("A test field"),
                )
                .on_vertical(move |direction, _, _| recorded.borrow_mut().push(direction)),
            )
            .into_any_element()
    });
    click(cx, "field-box");
    let state = made.borrow().clone().expect("the field was drawn");
    assert!(cx.update(|window, cx| state.focus_handle(cx).is_focused(window)));
    keys(cx, "a b down up down ctrl-p ctrl-n");
    assert_eq!(
        *arrows.borrow(),
        [
            Vertical::Down,
            Vertical::Up,
            Vertical::Down,
            Vertical::Up,
            Vertical::Down,
        ]
    );
    assert_eq!(cx.update(|_, cx| state.text(cx)).as_ref(), "ab");
    assert!(
        cx.update(|window, cx| state.focus_handle(cx).is_focused(window)),
        "the field kept focus"
    );
}

// ---- Another program's clipboard ----------------------------------------------------------------------------------

/// The masked field the SSH sign-in prompt asks its password with ([`TextInputState::new_masked`]).
fn masked(window: &mut Window, cx: &mut gpui::App) -> TextInputState {
    TextInputState::new_masked(window, cx)
}

/// Hand the clipboard to another program holding `text`, as a copy in another app does on Wayland: the field's paste
/// can no longer read it at once and has to wait for its contents ([`TestAppContext::simulate_foreign_clipboard`]).
fn set_foreign_clipboard(cx: &mut VisualTestContext, text: &str) {
    cx.simulate_foreign_clipboard(gpui::ClipboardItem::new_string(text.into()));
}

/// What a test does between a paste and the arrival of the clipboard's contents.
type Step<'a> = Box<dyn Fn(&mut VisualTestContext) + 'a>;

/// Put `text` into the field as its owner would, and settle.
fn set_field_text(cx: &mut VisualTestContext, field: &gpui::Entity<Field>, text: &'static str) {
    cx.update(|window, cx| {
        let state = field.read(cx).state.clone();
        state.set_text(text, window, cx);
    });
    redraw(cx);
}

/// Let the other program's clipboard contents arrive for every read waiting on them, settle what that wakes, and
/// return how many reads were waiting.
fn clipboard_arrives(cx: &mut VisualTestContext) -> usize {
    let answered = cx.answer_clipboard_reads();
    redraw(cx);
    answered
}

/// Why this matters: text is often copied together with the end of its line, and Kit pastes that line end into a
/// one-line field as a space. Nobody sees it, least of all in a masked field, and it makes a right password wrong and
/// an SSH destination unusable. The owner cannot trim a password, which may really end in a space.
///
/// Specified, for a plain and a masked one-line field: a line end after the copied text (LF, CRLF or several) is not
/// pasted, a real space before it is, line breaks inside the text become spaces, and the paste replaces the selection.
/// Each paste is one `Changed`, and one undo takes it back. A paste made after a save set the field read-only, but
/// before a frame showed that, changes nothing. The growing box keeps the line end.
#[gpui::test]
fn a_one_line_field_leaves_out_the_line_end_a_value_was_copied_with(cx: &mut TestAppContext) {
    let (cx, fields) = open_fields(
        cx,
        &[
            ("line", TextInputState::new),
            ("masked", masked),
            ("area", growing_box),
        ],
    );
    for (selector, field) in ["line", "masked"].into_iter().zip(&fields) {
        for (copied, pasted) in [
            ("secret\n", "secret"),
            ("secret\r\n", "secret"),
            ("secret\n\n", "secret"),
            ("secret \n", "secret "),
            ("two\r\nlines\n", "two lines"),
            ("plain", "plain"),
        ] {
            set_field_text(cx, field, "replaced");
            take(cx, field);
            cx.update(|_, cx| {
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(copied.into()))
            });
            focus_field(cx, selector, field);
            from_menu(cx, EditCommand::SelectAll);
            keys(cx, PASTE);
            assert_eq!(
                take(cx, field),
                (pasted.into(), vec![TextInputEvent::Changed]),
                "{selector}: {copied:?}"
            );
        }
        keys(cx, UNDO);
        assert_eq!(take(cx, field).0, "replaced", "{selector}: undone at once");

        cx.update(|window, cx| {
            cx.write_to_clipboard(gpui::ClipboardItem::new_string("late\n".into()));
            field.read(cx).state.clone().set_read_only(true, cx);
            window.dispatch_action(Box::new(gpui_component::input::Paste), cx);
        });
        redraw(cx);
        assert_eq!(take(cx, field).0, "replaced", "{selector}: read-only");
    }

    cx.update(|_, cx| cx.write_to_clipboard(gpui::ClipboardItem::new_string("a line\n".into())));
    focus_field(cx, "area", &fields[2]);
    keys(cx, PASTE);
    assert_eq!(take(cx, &fields[2]).0, "a line\n");
}

/// Why this matters: on Wayland another program's clipboard arrives through a pipe that program writes when it gets
/// around to it, and a text field used to wait for it on the window's own thread, so a slow or hung program froze
/// the whole window for up to four seconds per paste (R-4YZ96: Farhelm stays responsive
/// during clipboard operations). The vendored GPUI's synchronous read now gives nothing for another program's
/// clipboard, and the field's paste must then take the async read rather than paste nothing. Both ways a user pastes
/// into a field reach that path: the keyboard's shortcut, and the Edit menu's Paste, which the field hands to Kit.
///
/// Specification: with another program holding the clipboard, in each kind of field (the single-line one, the
/// growing box, and the masked field the SSH sign-in prompt uses), the paste shortcut and the menu's Paste each
/// insert nothing at once and leave exactly one read waiting; once the contents arrive the field holds them, reported
/// as one `Changed`.
#[gpui::test]
fn a_paste_waits_for_another_programs_clipboard_from_the_keyboard_and_the_menu(
    cx: &mut TestAppContext,
) {
    let (cx, fields) = open_fields(
        cx,
        &[
            ("line", TextInputState::new),
            ("area", growing_box),
            ("masked", masked),
        ],
    );
    for (selector, field) in ["line", "area", "masked"].into_iter().zip(&fields) {
        for (way, paste) in [
            (
                "the shortcut",
                (|cx| keys(cx, PASTE)) as fn(&mut VisualTestContext),
            ),
            ("the menu", |cx| from_menu(cx, EditCommand::Paste)),
        ] {
            set_field_text(cx, field, "");
            take(cx, field);
            set_foreign_clipboard(cx, "from elsewhere");
            focus_field(cx, selector, field);
            paste(cx);
            assert_eq!(
                take(cx, field),
                (String::new(), vec![]),
                "{selector}, {way}: nothing is pasted before the contents arrive"
            );
            assert_eq!(
                clipboard_arrives(cx),
                1,
                "{selector}, {way}: the paste asked for the contents once"
            );
            assert_eq!(
                take(cx, field),
                ("from elsewhere".into(), vec![TextInputEvent::Changed]),
                "{selector}, {way}: the contents were pasted as one edit"
            );
        }
    }
}

/// Why this matters: once a field's paste waits for another program, the user can carry on before the text arrives.
/// Text that then landed in a field the user had since typed into, moved the cursor in or left would go where they no
/// longer meant it, into a password field among others. Kit drops such a late paste; this pins that it still does
/// for Farhelm's fields on the path a Wayland paste now always takes.
///
/// The same Kit check drops the second of two pastes made before the first one's text arrives (both were aimed at the
/// field as it was, and the first one changed it), so a held or doubled Ctrl+V pastes once; R-5W6NH says so.
///
/// Specification: with another program holding the clipboard, a paste into a field that holds "ab", followed before
/// the contents arrive by typing "c", by moving the cursor left, by focusing the other field, or by pasting again,
/// leaves both fields as they were after that step ("abc", "ab", "ab" and empty) or, after the second paste, the
/// contents pasted once; a paste followed by nothing pastes.
#[gpui::test]
fn a_late_clipboard_reply_is_dropped_after_an_edit_a_cursor_move_or_leaving_the_field(
    cx: &mut TestAppContext,
) {
    let (cx, fields) = open_fields(
        cx,
        &[
            ("first", TextInputState::new),
            ("second", TextInputState::new),
        ],
    );
    let (first, second) = (&fields[0], &fields[1]);
    let steps: [(&str, Step<'_>, usize, &str); 5] = [
        ("typing", Box::new(|cx| keys(cx, "c")), 1, "abc"),
        (
            "moving the cursor",
            Box::new(|cx| keys(cx, "left")),
            1,
            "ab",
        ),
        (
            "leaving the field",
            Box::new(|cx| focus_field(cx, "second", second)),
            1,
            "ab",
        ),
        (
            "pasting again",
            Box::new(|cx| keys(cx, PASTE)),
            2,
            "abfrom elsewhere",
        ),
        ("nothing", Box::new(|_| {}), 1, "abfrom elsewhere"),
    ];
    for (step, then, reads, expected) in steps {
        set_field_text(cx, first, "ab");
        focus_field(cx, "first", first);
        keys(cx, "end");
        take(cx, first);
        set_foreign_clipboard(cx, "from elsewhere");
        keys(cx, PASTE);
        then(cx);
        assert_eq!(
            clipboard_arrives(cx),
            reads,
            "{step}: the reads the pastes made"
        );
        assert_eq!(take(cx, first).0, expected, "{step}: the first field");
        assert_eq!(take(cx, second).0, "", "{step}: the second field");
    }
}

/// Why this matters: text copied on Windows, or from many web pages, ends its lines with `\r\n`. Kit keeps the `\r`,
/// which counts as a hidden character, so a pasted first message would show codes for characters the user never saw
/// (R-5W6NH). The paste has to stay one step for Undo, as any other is.
///
/// Specified, for a growing box holding "ab" with the caret between the two: pasting a text with Windows line endings
/// or with a lone carriage return inserts it with plain line breaks, reported as one `Changed`, with the caret behind
/// it; one Undo takes the paste back. A paste into a box set read-only, before a frame showed that, changes nothing.
#[gpui::test]
fn a_growing_box_takes_pasted_carriage_returns_as_line_breaks(cx: &mut TestAppContext) {
    let (cx, fields) = open_fields(cx, &[("box", growing_box)]);
    let field = &fields[0];
    for (copied, pasted) in [
        ("one\r\ntwo\r\n", "aone\ntwo\nb"),
        ("one\rtwo", "aone\ntwob"),
    ] {
        set_field_text(cx, field, "ab");
        focus_field(cx, "box", field);
        keys(cx, "end left");
        take(cx, field);
        set_clipboard(cx, copied);
        keys(cx, PASTE);
        assert_eq!(
            take(cx, field),
            (pasted.into(), vec![TextInputEvent::Changed]),
            "{copied:?}"
        );
        keys(cx, UNDO);
        assert_eq!(take(cx, field).0, "ab", "{copied:?}: undone at once");
        keys(cx, PASTE);
        keys(cx, "z");
        assert_eq!(
            take(cx, field).0,
            pasted.replace('b', "zb"),
            "{copied:?}: the caret is behind the paste"
        );
    }

    set_field_text(cx, field, "ab");
    cx.update(|window, cx| {
        field.read(cx).state.clone().set_read_only(true, cx);
        window.dispatch_action(Box::new(gpui_component::input::Paste), cx);
    });
    redraw(cx);
    assert_eq!(take(cx, field).0, "ab", "read-only");
}

/// Why this matters: on Wayland, text that another program copied reaches the box without passing the hook that
/// converts a paste, so its carriage returns are converted in the box itself. That must not touch a stored value that
/// already holds one, such as a post-clone command, which is kept as stored (R-GG4C8, R-5W6NH).
///
/// Specified, with another program holding "x\r\ny": pasted into "ab" between the two letters, the box holds
/// "ax\nyb", reported as one `Changed`, and the next letter typed lands behind the "y". Pasted at the end of a box
/// that was set to "c\rd", both carriage returns stay.
#[gpui::test]
fn carriage_returns_from_another_programs_clipboard_become_line_breaks_too(
    cx: &mut TestAppContext,
) {
    let (cx, fields) = open_fields(cx, &[("box", growing_box)]);
    let field = &fields[0];
    let paste_foreign = |cx: &mut VisualTestContext| {
        set_foreign_clipboard(cx, "x\r\ny");
        keys(cx, PASTE);
        assert_eq!(
            clipboard_arrives(cx),
            1,
            "the premise: the paste waited for the other program"
        );
    };

    set_field_text(cx, field, "ab");
    focus_field(cx, "box", field);
    keys(cx, "end left");
    take(cx, field);
    paste_foreign(cx);
    assert_eq!(
        take(cx, field),
        ("ax\nyb".into(), vec![TextInputEvent::Changed])
    );
    keys(cx, "z");
    assert_eq!(take(cx, field).0, "ax\nyzb", "the caret stayed behind");

    set_field_text(cx, field, "c\rd");
    keys(cx, "end");
    paste_foreign(cx);
    assert_eq!(
        take(cx, field).0,
        "c\rdx\r\ny",
        "a box that already held one is left as it is"
    );
}

/// Why this matters: Undo after deleting the part of a stored post-clone command that holds a carriage return is a
/// change that brings one into a text without any, just like another program's paste. Converting it would save a command
/// the user had restored as something else (R-GG4C8), and would throw away the rest of the undo history.
///
/// Specified, for a box set to "c\r\nd": select all, type "x", and Undo brings back "c\r\nd"; Redo and Undo again end on
/// the same text. In the same box set to "a\r\nbc", one Undo after Backspaces that took "bc" and the line ending out one
/// at a time brings back "a\r\nbc".
#[gpui::test]
fn undo_brings_a_stored_carriage_return_back(cx: &mut TestAppContext) {
    let (cx, fields) = open_fields(cx, &[("box", growing_box)]);
    let field = &fields[0];
    set_field_text(cx, field, "c\r\nd");
    focus_field(cx, "box", field);
    crate::test_support::select_all_text(cx);
    keys(cx, "x");
    assert_eq!(take(cx, field).0, "x", "the premise: the edit took it out");
    keys(cx, UNDO);
    assert_eq!(take(cx, field).0, "c\r\nd", "undone");
    keys(cx, REDO);
    assert_eq!(take(cx, field).0, "x", "redone: the history is still there");
    keys(cx, UNDO);
    assert_eq!(take(cx, field).0, "c\r\nd", "undone again");

    set_field_text(cx, field, "a\r\nbc");
    // Selecting everything and pressing Right puts the caret at the end on both platforms.
    crate::test_support::select_all_text(cx);
    keys(cx, "right backspace backspace backspace");
    assert_eq!(
        take(cx, field).0,
        "a",
        "the premise: the Backspaces took the line ending out"
    );
    keys(cx, UNDO);
    assert_eq!(
        take(cx, field).0,
        "a\r\nbc",
        "a run of Backspaces is one step"
    );
}

/// Why this matters: with several cursors, a paste of as many lines puts one at each. The ordinary growing
/// box recognizes that case by the same count as Kit, which Kit keeps private, so an update could make the two
/// disagree: the text would then go in whole at every cursor, or keep its carriage return.
///
/// Specified, for a growing box holding "ab" with a cursor at each end: pasting "x\r\ny" leaves "xaby".
#[gpui::test]
fn a_paste_with_a_line_for_each_cursor_puts_one_at_each(cx: &mut TestAppContext) {
    let (cx, fields) = open_fields(cx, &[("box", growing_box)]);
    let field = &fields[0];
    set_field_text(cx, field, "ab");
    focus_field(cx, "box", field);
    keys(cx, "end");
    cx.update(|_, cx| field.read(cx).state.clone().add_cursor_for_test(0, cx));
    set_clipboard(cx, "x\r\ny");
    keys(cx, PASTE);
    assert_eq!(take(cx, field).0, "xaby");
}

/// The loaded text contains no hidden character. In particular any codes in it start out literal.
fn load_literal(
    cx: &mut VisualTestContext,
    field: &gpui::Entity<Field>,
    text: &str,
    multiline: bool,
) -> TextInputState {
    let state = cx.update(|window, cx| {
        let state = field.read(cx).state.clone();
        state.set_spelled_text(text.into(), text.into(), false, multiline, window, cx);
        state
    });
    redraw(cx);
    assert_eq!(take(cx, field), (text.into(), vec![]));
    state
}

/// The owner must get exactly one event per paste or replay, including a replacement with
/// indistinguishable spelling. Read the raw value the owner would mirror into its draft.
fn check_spelling(
    cx: &mut VisualTestContext,
    field: &gpui::Entity<Field>,
    shown: &str,
    raw: &str,
    edited: bool,
) {
    assert_eq!(
        take(cx, field),
        (shown.into(), vec![TextInputEvent::Changed])
    );
    cx.update(|window, cx| {
        let state = field.read(cx).state.clone();
        assert_eq!(state.spelled_edit(window, cx), (raw.into(), edited));
        assert!(state.spelling_matches(shown, raw, edited, cx));
    });
}

/// A literal code replaced by the character it spells changes what will be sent even though Kit
/// sees the same bytes. Undo restores the literal and selection. Redo restores the decoded value.
/// Repeating the paste after typing back to that same spelling must leave the earlier edits intact.
#[gpui::test]
fn undo_distinguishes_a_literal_code_from_an_identically_spelled_edit(cx: &mut TestAppContext) {
    let (cx, fields) = open_fields(cx, &[("line", TextInputState::new), ("box", growing_box)]);
    for (selector, field) in [("line", &fields[0]), ("box", &fields[1])] {
        let literal = "<U+200B>";
        let hidden = "\u{200b}";
        let state = load_literal(cx, field, literal, selector == "box");
        focus_field(cx, selector, field);
        from_menu(cx, EditCommand::SelectAll);
        assert_eq!(
            cx.update(|_, cx| state.selected_range(cx)),
            0..literal.len()
        );
        set_clipboard(cx, hidden);
        keys(cx, PASTE);
        check_spelling(cx, field, literal, hidden, true);
        keys(cx, UNDO);
        check_spelling(cx, field, literal, literal, false);
        assert_eq!(
            cx.update(|_, cx| state.selected_range(cx)),
            0..literal.len()
        );
        keys(cx, REDO);
        check_spelling(cx, field, literal, hidden, true);
        assert_eq!(
            cx.update(|_, cx| state.selected_range(cx)),
            literal.len()..literal.len()
        );
        keys(cx, "x");
        check_spelling(cx, field, "<U+200B>x", "\u{200b}x", true);
        keys(cx, "backspace");
        check_spelling(cx, field, literal, hidden, true);
        from_menu(cx, EditCommand::SelectAll);
        keys(cx, PASTE);
        check_spelling(cx, field, literal, hidden, true);
        keys(cx, UNDO);
        check_spelling(cx, field, literal, hidden, true);
        keys(cx, UNDO);
        check_spelling(cx, field, "<U+200B>x", "\u{200b}x", true);
        keys(cx, UNDO);
        check_spelling(cx, field, literal, hidden, true);
        keys(cx, UNDO);
        check_spelling(cx, field, literal, literal, false);
        keys(cx, REDO);
        check_spelling(cx, field, literal, hidden, true);
    }
}

/// Linux cancels a composition by deleting the marked text. A cancellation that leaves the
/// value alone must leave its literal codes and the empty undo history alone too.
#[gpui::test]
fn cancelling_a_composition_keeps_loaded_codes_literal(cx: &mut TestAppContext) {
    let (cx, fields) = open_fields(cx, &[("line", TextInputState::new), ("box", growing_box)]);
    for (selector, field) in [("line", &fields[0]), ("box", &fields[1])] {
        let literal = "<U+200B>";
        let state = load_literal(cx, field, literal, selector == "box");
        focus_field(cx, selector, field);
        cx.update(|window, cx| state.compose_for_test(Some("x"), window, cx));
        redraw(cx);
        assert!(cx.update(|window, cx| state.is_composing(window, cx)));
        assert!(take(cx, field).0.contains('x'));
        cx.update(|window, cx| state.cancel_composition_for_test(window, cx));
        redraw(cx);
        assert!(!cx.update(|window, cx| state.is_composing(window, cx)));
        assert_eq!(take(cx, field), (literal.into(), vec![]));
        assert!(cx.update(|_, cx| state.spelling_matches(literal, literal, false, cx)));
        assert!(!state.has_spelling_history());
        keys(cx, UNDO);
        assert_eq!(take(cx, field), (literal.into(), vec![]));
    }
}

/// A user typing through the original spelling must be able to undo back to it, then undo the
/// edit that produced it. The coalescing boundary must never notify the owner of an extra edit.
#[gpui::test]
fn typing_through_the_loaded_spelling_preserves_the_undo_boundary(cx: &mut TestAppContext) {
    let (cx, fields) = open_fields(cx, &[("line", TextInputState::new)]);
    let field = &fields[0];
    load_literal(cx, field, "a", false);
    focus_field(cx, "line", field);
    from_menu(cx, EditCommand::SelectAll);
    keys(cx, "backspace");
    check_spelling(cx, field, "", "", true);
    keys(cx, "a");
    check_spelling(cx, field, "a", "a", true);
    keys(cx, "b");
    check_spelling(cx, field, "ab", "ab", true);
    keys(cx, UNDO);
    check_spelling(cx, field, "a", "a", true);
    keys(cx, UNDO);
    check_spelling(cx, field, "", "", true);
    keys(cx, UNDO);
    check_spelling(cx, field, "a", "a", false);
}

/// A long paste must reveal its caret even if spelling the paste changes the width. Pasting
/// before a suffix exercises caret placement in the middle of the new line too.
#[test]
fn long_pastes_reveal_the_caret_in_a_spelled_line() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (cx, fields) = open_fields(cx, &[("line", TextInputState::new)]);
        let field = &fields[0];
        for (tail, hidden) in [("", ""), ("", "\u{200b}"), ("tail", "\u{200b}")] {
            let state = load_literal(cx, field, tail, false);
            focus_field(cx, "line", field);
            from_menu(cx, EditCommand::SelectAll);
            keys(cx, "left");
            assert_eq!(cx.update(|_, cx| state.selected_range(cx)), 0..0);
            let pasted = format!("{}{hidden}", "long-path/".repeat(32));
            set_clipboard(cx, &pasted);
            keys(cx, PASTE);
            redraw(cx);
            let shown = crate::components::spelled(&pasted, false);
            check_spelling(
                cx,
                field,
                &format!("{shown}{tail}"),
                &format!("{pasted}{tail}"),
                true,
            );
            cx.update(|_, cx| {
                assert_eq!(state.selected_range(cx), shown.len()..shown.len());
                state.check_scrolled_caret_for_test(cx);
            });
        }
    });
}

/// Kit distributes clipboard lines by document order even when the last selection is active.
/// The first selector joins the preceding heart. The second and the adjacent control need codes.
/// One Undo also restores the literal outside both selections, and Redo puts both carets back.
#[gpui::test]
fn a_spelled_paste_distributes_lines_and_restores_all_selections(cx: &mut TestAppContext) {
    let (cx, fields) = open_fields(cx, &[("box", growing_box)]);
    let field = &fields[0];
    let loaded = "\u{2764}x\nyz<U+200B>";
    let state = load_literal(cx, field, loaded, true);
    focus_field(cx, "box", field);
    cx.update(|_, cx| state.select_ranges_for_test(&[6..7, 3..4], cx));
    redraw(cx);
    let selections = cx.update(|_, cx| state.selections(cx));
    assert_eq!(selections, [(6..7, false), (3..4, false)]);
    set_clipboard(cx, "\u{fe0f}\r\n\u{fe0f}\u{202e}\r\n");
    keys(cx, PASTE);
    let shown = "\u{2764}\u{fe0f}\ny<U+FE0F><U+202E><U+200B>";
    let raw = "\u{2764}\u{fe0f}\ny\u{fe0f}\u{202e}\u{200b}";
    check_spelling(cx, field, shown, raw, true);
    let carets = cx.update(|_, cx| state.selections(cx));
    assert_eq!(carets, [(24..24, false), (6..6, false)]);
    keys(cx, UNDO);
    check_spelling(cx, field, loaded, loaded, false);
    assert_eq!(cx.update(|_, cx| state.selections(cx)), selections);
    keys(cx, REDO);
    check_spelling(cx, field, shown, raw, true);
    assert_eq!(cx.update(|_, cx| state.selections(cx)), carets);
}

/// Why this matters: the supervisor judges a typed session title as it was given (R-EGXWB), so the Rename field must
/// not repair a paste that a form's growing box does repair (R-5W6NH).
///
/// Specified: "fix\r\nbug", from this app's clipboard and from another program's, stays exactly that in the field from
/// `new_keeping_line_breaks`.
#[gpui::test]
fn the_field_that_keeps_line_breaks_keeps_carriage_returns(cx: &mut TestAppContext) {
    let (cx, fields) = open_fields(cx, &[("kept", TextInputState::new_keeping_line_breaks)]);
    let field = &fields[0];
    focus_field(cx, "kept", field);
    set_clipboard(cx, "fix\r\nbug");
    keys(cx, PASTE);
    assert_eq!(take(cx, field).0, "fix\r\nbug");

    set_field_text(cx, field, "");
    set_foreign_clipboard(cx, "fix\r\nbug");
    keys(cx, PASTE);
    assert_eq!(clipboard_arrives(cx), 1, "the premise: the paste waited");
    assert_eq!(take(cx, field).0, "fix\r\nbug");
}

// ---- The Edit menu -------------------------------------------------------------------------------------------------

/// Dispatch the Edit menu's action for `command` to the focused element, as a click on the Mac menu item does.
fn from_menu(cx: &mut VisualTestContext, command: EditCommand) {
    cx.update(|window, cx| window.dispatch_action(command.action(), cx));
    redraw(cx);
}

/// The clipboard's text, if it holds text.
fn clipboard_text(cx: &mut VisualTestContext) -> Option<String> {
    cx.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()))
}

/// Put `text` on the clipboard as this app's own copy, which a paste reads at once (unlike another program's, which
/// [`set_foreign_clipboard`] simulates).
fn set_clipboard(cx: &mut VisualTestContext, text: &str) {
    cx.update(|_, cx| cx.write_to_clipboard(gpui::ClipboardItem::new_string(text.into())));
}

/// Click the field drawn under `selector` and check that its state took focus: the premise of every menu command sent
/// after it, so that a field that never took focus fails here rather than as a broken hand-off.
fn focus_field(cx: &mut VisualTestContext, selector: &'static str, field: &gpui::Entity<Field>) {
    click(cx, selector);
    let focused = cx.update(|window, cx| field.read(cx).state.focus_handle(cx).is_focused(window));
    assert!(focused, "the premise: the click focused {selector}");
}

/// Whether the menu's item for `command` is enabled where focus is now: the app's question, which macOS asks before it
/// shows the menu.
fn enabled(cx: &mut VisualTestContext, command: EditCommand) -> bool {
    cx.cx
        .update(|cx| cx.is_action_available(command.action().as_ref()))
}

/// Why this matters: the Mac Edit menu's Copy, Paste and Select All dispatch the terminal's actions, so that they reach
/// a focused terminal, and a text field answers them only because its wrapper hands each on to Kit as Kit's own. If
/// that hand-off broke, the menu would do nothing in any field while the field's Cmd+C, Cmd+V and Cmd+A still worked,
/// and nothing on screen would say why.
///
/// Specification: in each kind of field (the single-line one, the one that keeps line breaks, the growing box), the
/// menu's Paste inserts the clipboard's text and reports exactly one `Changed`; the menu's Select All and then Copy put
/// the field's whole text on the clipboard over what another program left there, and report nothing.
#[gpui::test]
fn the_edit_menus_copy_paste_and_select_all_act_on_every_kind_of_field(cx: &mut TestAppContext) {
    let (cx, fields) = open_fields(
        cx,
        &[
            ("line", TextInputState::new),
            ("row", TextInputState::new_keeping_line_breaks),
            ("area", growing_box),
        ],
    );
    for (selector, field) in ["line", "row", "area"].into_iter().zip(&fields) {
        set_clipboard(cx, "from the menu");
        focus_field(cx, selector, field);
        from_menu(cx, EditCommand::Paste);
        assert_eq!(
            take(cx, field),
            ("from the menu".into(), vec![TextInputEvent::Changed]),
            "{selector}: Paste inserted the clipboard's text as one edit"
        );
        set_clipboard(cx, "another program's");
        from_menu(cx, EditCommand::SelectAll);
        from_menu(cx, EditCommand::Copy);
        assert_eq!(
            clipboard_text(cx).as_deref(),
            Some("from the menu"),
            "{selector}: Select All and Copy copied the whole text"
        );
        assert_eq!(
            take(cx, field).1,
            [],
            "{selector}: selecting and copying are not edits"
        );
    }
}

/// Why this matters: a read-only field (the Rename editor holds its title read-only while its save is out) still lets
/// the user select and copy its text, but nothing may paste into it. Kit offers its own Paste only while the field is
/// editable, and the wrapper's hand-off must follow it, or the menu's Paste would look usable over a field that
/// refuses it.
///
/// Specification: in each kind of field, holding text and set read-only, the menu's Paste is disabled, and Select All
/// and then Copy put the field's whole text on the clipboard.
#[gpui::test]
fn a_read_only_field_offers_the_menus_copy_and_select_all_but_not_its_paste(
    cx: &mut TestAppContext,
) {
    let (cx, fields) = open_fields(
        cx,
        &[
            ("line", TextInputState::new),
            ("row", TextInputState::new_keeping_line_breaks),
            ("area", growing_box),
        ],
    );
    for (selector, field) in ["line", "row", "area"].into_iter().zip(&fields) {
        cx.update(|window, cx| {
            let state = field.read(cx).state.clone();
            state.set_text("kept as it is", window, cx);
            state.set_read_only(true, cx);
        });
        // The read-only flag is a plain cell the field's draw reads, so the next frame is what takes Paste away.
        redraw(cx);
        focus_field(cx, selector, field);
        assert!(
            !enabled(cx, EditCommand::Paste),
            "{selector}: Paste is disabled over a read-only field"
        );
        set_clipboard(cx, "another program's");
        from_menu(cx, EditCommand::SelectAll);
        from_menu(cx, EditCommand::Copy);
        assert_eq!(
            clipboard_text(cx).as_deref(),
            Some("kept as it is"),
            "{selector}: Select All and Copy copied the whole text"
        );
    }
}

// ---- Copy and Cut count as clipboard writes -------------------------------------------------------------------------

/// The app's count of its own clipboard writes.
fn writes(cx: &mut VisualTestContext) -> u64 {
    cx.update(|_, cx| crate::components::clipboard_writes(cx))
}

/// Send Kit's own Copy to the focused field, as Cmd+C does.
fn kit_copy(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.dispatch_action(Box::new(gpui_component::input::Copy), cx));
    redraw(cx);
}

/// A secondary selection can take Copy even with an empty primary caret. Selecting help
/// must collapse all ranges at their own caret ends, leaving the editor's text intact.
#[gpui::test]
fn selecting_help_releases_both_directions_of_a_block_selection(cx: &mut TestAppContext) {
    let (cx, fields) = open_fields(cx, &[("box", growing_box)]);
    let field = &fields[0];
    set_field_text(cx, field, "one\ntwo");
    focus_field(cx, "box", field);
    let state = cx.update(|_, cx| field.read(cx).state.clone());
    cx.update(|_, cx| {
        state.select_ranges_for_test(&[0..3, 4..7], cx);
        state.reverse_last_selection_for_test(cx);
        assert_eq!(state.selections(cx), [(0..3, false), (4..7, true)]);
    });
    cx.dispatch_action(crate::actions::UnselectFieldText);
    redraw(cx);
    assert_eq!(
        cx.update(|_, cx| state.selections(cx)),
        [(3..3, false), (4..4, false)]
    );
    assert_eq!(cx.update(|_, cx| state.text(cx)), "one\ntwo");
    let before = writes(cx);
    kit_copy(cx);
    assert_eq!(writes(cx), before);
}

/// Why this matters: GPUI Kit writes the clipboard for a field's Copy and Cut inside its own handlers, so the field's
/// wrapper is the only place Farhelm can count those writes, and a file contents copy still reading stands down only
/// for a counted write (R-1JGRX). Uncounted, a slow copy would land over text the user had just copied from a field;
/// counted when Kit writes nothing, it would cancel the copy for no newer copy at all.
///
/// Specification: in each kind of field, with another app's text on the clipboard, Copy with nothing selected writes
/// nothing and leaves the count; Select All and then Copy, from Kit's own Copy (Cmd+C) and from the Edit menu, each
/// copy the text and move the count by one; Cut with the text selected cuts it and moves the count by one. In a masked
/// field, Select All (premise: the text is selected) and Copy leave the clipboard and the count alone. Over a read-only
/// field the Edit menu's Cut stays disabled.
#[gpui::test]
fn a_fields_copy_and_cut_count_as_clipboard_writes_only_when_they_write(cx: &mut TestAppContext) {
    let (cx, fields) = open_fields(
        cx,
        &[
            ("line", TextInputState::new),
            ("row", TextInputState::new_keeping_line_breaks),
            ("area", growing_box),
            ("masked", masked),
        ],
    );
    for (selector, field) in ["line", "row", "area"].into_iter().zip(&fields) {
        set_field_text(cx, field, "copy me");
        focus_field(cx, selector, field);
        set_clipboard(cx, "another program's");
        let before = writes(cx);
        kit_copy(cx);
        assert_eq!(
            clipboard_text(cx).as_deref(),
            Some("another program's"),
            "{selector}: the premise: Copy with nothing selected wrote nothing"
        );
        assert_eq!(writes(cx), before, "{selector}: and counted nothing");

        from_menu(cx, EditCommand::SelectAll);
        kit_copy(cx);
        assert_eq!(clipboard_text(cx).as_deref(), Some("copy me"), "{selector}");
        assert_eq!(writes(cx), before + 1, "{selector}: Cmd+C counted");
        from_menu(cx, EditCommand::Copy);
        assert_eq!(
            writes(cx),
            before + 2,
            "{selector}: the menu's Copy counted"
        );
        set_clipboard(cx, "another program's");
        cut(cx);
        assert_eq!(clipboard_text(cx).as_deref(), Some("copy me"), "{selector}");
        assert_eq!(take(cx, field).0, "", "{selector}: the premise: Cut cut");
        assert_eq!(writes(cx), before + 3, "{selector}: Cut counted");
    }

    let masked_field = &fields[3];
    set_field_text(cx, masked_field, "secret");
    focus_field(cx, "masked", masked_field);
    set_clipboard(cx, "another program's");
    let before = writes(cx);
    from_menu(cx, EditCommand::SelectAll);
    // Without a selection Kit would copy nothing in any field, so only a real selection makes the mask the reason.
    assert!(
        !cx.update(|_, cx| masked_field.read(cx).state.selection_empty(cx)),
        "the premise: Select All selected the masked text"
    );
    kit_copy(cx);
    assert_eq!(
        clipboard_text(cx).as_deref(),
        Some("another program's"),
        "the premise: a masked field copies nothing"
    );
    assert_eq!(writes(cx), before, "and counts nothing");

    let field = &fields[0];
    cx.update(|window, cx| {
        let state = field.read(cx).state.clone();
        state.set_text("kept as it is", window, cx);
        state.set_read_only(true, cx);
    });
    redraw(cx);
    focus_field(cx, "line", field);
    from_menu(cx, EditCommand::SelectAll);
    assert!(
        !enabled(cx, EditCommand::Cut),
        "Cut is disabled over a read-only field"
    );
}

// ---- The sequence prefix --------------------------------------------------------------------------------------------

/// Open a field that `make` makes, whose owner takes keys from it: [`TextInput::on_unselected_prefix_on`] by
/// `platform`'s rule, and [`TextInput::on_interrupt`]. It holds `ab`, focused, with the caret at its end and nothing
/// selected; returns its state, how many times a handler ran, and how many key-downs bubbled out of the field, which a
/// key the field stops never does.
fn taking_field(
    cx: &mut TestAppContext,
    make: MakeState,
    platform: Platform,
) -> (
    &mut VisualTestContext,
    TextInputState,
    Rc<std::cell::Cell<usize>>,
    Rc<std::cell::Cell<usize>>,
) {
    let begun = Rc::new(std::cell::Cell::new(0));
    let passed = Rc::new(std::cell::Cell::new(0));
    let kept: Rc<RefCell<Option<TextInputState>>> = Rc::default();
    let (counted, bubbled, made) = (begun.clone(), passed.clone(), kept.clone());
    let cx = open(cx, move |window, cx| {
        let state = made
            .borrow_mut()
            .get_or_insert_with(|| make(window, cx))
            .clone();
        let (counted, interrupted, bubbled) = (counted.clone(), counted.clone(), bubbled.clone());
        div()
            .debug_selector(|| "prefix-box".into())
            .on_key_down(move |_, _, _| bubbled.set(bubbled.get() + 1))
            .w(px(200.))
            .child(
                TextInput::new(
                    "field",
                    &state,
                    "Folder",
                    HoverHelp::tooltip("A launcher field"),
                )
                .on_unselected_prefix_on(platform, move |_, _| counted.set(counted.get() + 1))
                .on_interrupt(move |_, _| interrupted.set(interrupted.get() + 1)),
            )
            .into_any_element()
    });
    let state = kept.borrow().clone().expect("the field was drawn");
    click(cx, "prefix-box");
    keys(cx, "a b");
    assert_eq!(text_of(cx, &state), "ab", "the keys reach the field");
    (cx, state, begun, passed)
}

/// Send Kit's Cut to the focused field, as Cmd+X or the Edit menu does on a Mac.
fn cut(cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        window.dispatch_action(crate::components::EditCommand::Cut.action(), cx)
    });
    redraw(cx);
}

/// Give the multi-line `state` an empty line above `ab` and `cd`, and select all three as an Alt+drag does: one
/// selection per line, the empty top line's as the active one.
fn select_block_below_an_empty_line(cx: &mut VisualTestContext, state: &TextInputState) {
    cx.update(|window, cx| {
        state.set_text("\nab\ncd", window, cx);
        state.select_ranges_for_test(&[0..0, 1..3, 4..6], cx);
        assert!(state.selected_range(cx).is_empty(), "the premise");
    });
}

/// Whether `state` has nothing selected.
fn nothing_selected(cx: &mut VisualTestContext, state: &TextInputState) -> bool {
    cx.update(|_, cx| state.selection_empty(cx))
}

/// The text `state` holds.
fn text_of(cx: &mut VisualTestContext, state: &TextInputState) -> String {
    cx.update(|_, cx| state.text(cx).to_string())
}

/// R-NJ651: in a launcher text field the prefix "starts a sequence only when no text is selected; with a selection it
/// keeps that normal Cut or text-direction key". On
/// a Mac the prefix is Cmd+X, Kit's Cut, so the rule must hold at Kit's Cut action, which this build's own keys cannot
/// reach on Linux. Specified, by the Mac rule: with nothing selected, Kit's Cut runs the handler once and leaves `ab`;
/// with the text selected (Select All), Cut cuts it and the handler does not run.
#[gpui::test]
fn by_the_mac_rule_cut_with_nothing_selected_runs_the_handler_and_with_a_selection_cuts(
    cx: &mut TestAppContext,
) {
    let (cx, state, begun, _) = taking_field(cx, TextInputState::new, Platform::Mac);
    assert!(
        nothing_selected(cx, &state),
        "the premise: nothing is selected"
    );
    cut(cx);
    assert_eq!(begun.get(), 1, "Cut with nothing selected ran the handler");
    assert_eq!(text_of(cx, &state), "ab", "and cut nothing");

    crate::test_support::select_all_text(cx);
    assert!(
        !nothing_selected(cx, &state),
        "the premise: Select All selected the text"
    );
    cut(cx);
    assert_eq!(begun.get(), 1, "Cut with a selection did not run it");
    assert_eq!(text_of(cx, &state), "", "and cut the text");
}

/// On Linux the prefix is Ctrl+Shift+X, not Cut, so Kit's Cut (Ctrl+X) must keep its meaning whatever is selected, and
/// the chord with a selection keeps the field's own meaning, which in Kit's fields is none. Specified, by the Linux
/// rule: with nothing selected, Kit's Cut runs nothing and the prefix chord runs the handler once, the text staying
/// `ab`; with the text selected, the chord runs nothing and leaves the text and its selection.
#[gpui::test]
fn by_the_linux_rule_only_the_chord_runs_the_handler_and_only_with_nothing_selected(
    cx: &mut TestAppContext,
) {
    let (cx, state, begun, _) = taking_field(cx, TextInputState::new, Platform::Linux);
    cut(cx);
    assert_eq!(begun.get(), 0, "Kit's Cut is not the prefix here");
    keys(cx, crate::actions::SEQUENCE_PREFIX_LINUX);
    assert_eq!(
        begun.get(),
        1,
        "the chord with nothing selected ran the handler"
    );
    assert_eq!(text_of(cx, &state), "ab");

    crate::test_support::select_all_text(cx);
    assert!(
        !nothing_selected(cx, &state),
        "the premise: Select All selected the text"
    );
    keys(cx, crate::actions::SEQUENCE_PREFIX_LINUX);
    assert_eq!(begun.get(), 1, "the chord with a selection ran nothing");
    assert_eq!(text_of(cx, &state), "ab", "and left the text");
    assert!(!nothing_selected(cx, &state), "and its selection");
}

/// Why: on a Mac, Cmd+X held a moment too long on a selection cut the text and then began a template sequence, which
/// took the next words typed, because the repeat found nothing selected. The key behind an action can only be read from
/// the latest key-down, so the test sends one, held or not, that no field uses, and then Kit's Cut. Specified, by the
/// Mac rule: with nothing selected a held repeat runs nothing and changes no text; with the text selected the first
/// press cuts it and the repeat after it runs nothing (R-22S0V); and a Cut with no held key behind it, as the Edit menu
/// sends after a click, still runs the handler.
#[gpui::test]
fn by_the_mac_rule_a_held_cut_never_runs_the_handler(cx: &mut TestAppContext) {
    const UNUSED: &str = "f13";
    let (cx, state, begun, _) = taking_field(cx, TextInputState::new, Platform::Mac);
    crate::test_support::press(cx, UNUSED, true);
    cut(cx);
    assert_eq!(begun.get(), 0, "a repeat with nothing selected");
    assert_eq!(text_of(cx, &state), "ab", "and it cut nothing");

    crate::test_support::select_all_text(cx);
    crate::test_support::press(cx, UNUSED, false);
    cut(cx);
    assert_eq!(text_of(cx, &state), "", "the first press cut the selection");
    crate::test_support::press(cx, UNUSED, true);
    cut(cx);
    assert_eq!(begun.get(), 0, "neither the cut nor its repeat ran it");

    click(cx, "prefix-box");
    cut(cx);
    assert_eq!(begun.get(), 1, "a Cut with no held key behind it ran it");
}

/// Why: the Linux chord arrives at the field as a key-down on every repeat, and a held one must not begin a sequence
/// again, for example after a click in the field cancelled the one the press began while the chord is still down
/// (R-22S0V). Specified, by the Linux rule: with nothing selected a held repeat of the chord runs nothing, both on its
/// own and after the first press ran the handler; it goes no further than the field, unlike a key the field does not
/// use; and the text stays `ab`.
#[gpui::test]
fn by_the_linux_rule_a_held_chord_runs_the_handler_once(cx: &mut TestAppContext) {
    const CHORD: &str = crate::actions::SEQUENCE_PREFIX_LINUX;
    let (cx, state, begun, passed) = taking_field(cx, TextInputState::new, Platform::Linux);
    let before = passed.get();
    crate::test_support::press(cx, CHORD, true);
    assert_eq!(begun.get(), 0, "a repeat on its own");
    crate::test_support::press(cx, CHORD, false);
    assert_eq!(begun.get(), 1, "the first press");
    crate::test_support::press(cx, CHORD, true);
    assert_eq!(begun.get(), 1, "and its repeat");
    assert_eq!(passed.get(), before, "none of the three left the field");
    assert_eq!(text_of(cx, &state), "ab");
    crate::test_support::press(cx, "f13", true);
    assert_eq!(passed.get(), before + 1, "the premise: an unused key does");
}

/// Why this matters: a block over several lines was once taken for no selection when its first line was empty, so Cmd+X
/// in the launcher began a template sequence instead of cutting (R-NJ651).
///
/// Specified, with such a block selected: the prefix never runs the handler. By the Mac rule Kit's Cut cuts the block,
/// and by the Linux rule the chord leaves it.
#[gpui::test]
fn a_block_whose_first_line_is_empty_keeps_the_prefix_from_running(cx: &mut TestAppContext) {
    for (platform, left) in [(Platform::Mac, "\n\n"), (Platform::Linux, "\nab\ncd")] {
        let mut app = cx.new_app();
        let (cx, state, begun, _) = taking_field(&mut app, growing_box, platform);
        select_block_below_an_empty_line(cx, &state);
        match platform {
            Platform::Mac => cut(cx),
            Platform::Linux => keys(cx, crate::actions::SEQUENCE_PREFIX_LINUX),
        }
        assert_eq!(begun.get(), 0, "{platform:?}: the block is a selection");
        assert_eq!(text_of(cx, &state), left, "{platform:?}");
    }
}

// ---- The interrupt key ----------------------------------------------------------------------------------------------

/// A prompt composer one row tall, for the tests below.
fn composer(window: &mut Window, cx: &mut gpui::App) -> TextInputState {
    TextInputState::new_composer(1, window, cx)
}

/// A cancelled preedit must not make the next insertion look like a whole-document
/// edit. An actual IME commit still leaves the comparison to the owner.
#[gpui::test]
fn composer_edit_after_empty_preedit_starts_at_the_caret(cx: &mut TestAppContext) {
    let (cx, fields) = open_fields(cx, &[("box", composer)]);
    let field = &fields[0];
    let starts = Rc::new(RefCell::new(Vec::new()));
    let recorded = starts.clone();
    let (state, _subscription) = cx.update(|window, cx| {
        field.update(cx, |field, cx| {
            let subscription =
                field
                    .state
                    .subscribe_composer_edits(window, cx, move |_, start, mark, _, _, _| {
                        recorded.borrow_mut().push(start.or(mark));
                    });
            (field.state.clone(), subscription)
        })
    });
    focus_field(cx, "box", field);
    cx.simulate_input("/clear");
    redraw(cx);
    starts.borrow_mut().clear();
    cx.update(|window, cx| state.compose_for_test(Some("日"), window, cx));
    redraw(cx);
    cx.update(|window, cx| state.compose_for_test(Some(""), window, cx));
    redraw(cx);
    assert_eq!(text_of(cx, &state), "/clear");
    assert!(starts.borrow().is_empty());
    cx.simulate_input(" ");
    redraw(cx);
    assert_eq!(*starts.borrow(), [Some("/clear".len())]);
    cx.update(|window, cx| state.compose_for_test(Some("日"), window, cx));
    redraw(cx);
    cx.update(|window, cx| state.compose_for_test(None, window, cx));
    redraw(cx);
    assert_eq!(text_of(cx, &state), "/clear 日");
    assert_eq!(
        *starts.borrow(),
        [Some("/clear".len()), Some("/clear ".len())]
    );

    // An empty update need not follow a visible mark. Over a selection it
    // commits a deletion, but the next insertion still owns its own range.
    for mark_first in [false, true] {
        cx.update(|_, cx| state.select_ranges_for_test(std::slice::from_ref(&(7..10)), cx));
        redraw(cx);
        starts.borrow_mut().clear();
        if mark_first {
            cx.update(|window, cx| state.compose_for_test(Some("月"), window, cx));
            redraw(cx);
        }
        cx.update(|window, cx| state.compose_for_test(Some(""), window, cx));
        redraw(cx);
        assert_eq!(text_of(cx, &state), "/clear ");
        assert_eq!(*starts.borrow(), [Some(7)]);
        cx.simulate_input("日");
        redraw(cx);
        assert_eq!(*starts.borrow(), [Some(7), Some(7)]);
    }

    // A direct cancellation after 日 reports a byte offset, not the
    // input method's UTF-16 position.
    cx.simulate_input("x");
    redraw(cx);
    cx.update(|_, cx| state.select_ranges_for_test(std::slice::from_ref(&(10..11)), cx));
    redraw(cx);
    starts.borrow_mut().clear();
    cx.update(|window, cx| state.compose_for_test(Some("月"), window, cx));
    redraw(cx);
    cx.update(|window, cx| state.cancel_composition_for_test(window, cx));
    redraw(cx);
    assert_eq!(text_of(cx, &state), "/clear 日");
    assert_eq!(*starts.borrow(), [Some(10)]);
}

/// Why this matters: an agent that closes gives up a paste by setting its message box's own text again, and a draft the
/// user comes back to must be as they left it. Setting the text alone leaves one caret (R-F8PMQ).
///
/// Specified: a box with a caret and two selections, one made backwards, holds the same text and the same three,
/// directions included, after `abandon_paste`.
#[gpui::test]
fn giving_up_a_paste_keeps_every_selection(cx: &mut TestAppContext) {
    let (cx, state, _, _) = taking_field(cx, composer, THIS_PLATFORM);
    select_block_below_an_empty_line(cx, &state);
    cx.update(|window, cx| {
        state.reverse_last_selection_for_test(cx);
        let before = state.selections(cx);
        assert_eq!(
            before,
            [(0..0, false), (1..3, false), (4..6, true)],
            "the premise"
        );
        state.abandon_paste(window, cx);
        assert_eq!(state.selections(cx), before);
    });
    assert_eq!(text_of(cx, &state), "\nab\ncd");
}

/// The same block in an agent's message box, where Ctrl+C cleared the draft instead of copying (R-DBDAA). Specified:
/// Ctrl+C runs no interrupt, leaves the text and, where Kit binds it to Copy (not on a Mac), copies `ab` and `cd`.
#[gpui::test]
fn ctrl_c_with_a_block_whose_first_line_is_empty_does_not_interrupt(cx: &mut TestAppContext) {
    let (cx, state, interrupts, _) = taking_field(cx, composer, THIS_PLATFORM);
    select_block_below_an_empty_line(cx, &state);
    keys(cx, "ctrl-c");
    assert_eq!(interrupts.get(), 0, "the block is a selection");
    assert_eq!(text_of(cx, &state), "\nab\ncd");
    if THIS_PLATFORM == Platform::Linux {
        assert_eq!(clipboard_text(cx).as_deref(), Some("ab\ncd"));
    }
}

/// Why this matters: Kit binds Ctrl+Insert, the older copy key, to the same Copy as Ctrl+C everywhere but on a Mac. The
/// interrupt once listened for that action there, so Ctrl+Insert with nothing selected cleared the draft or stopped the
/// agent's turn (R-DBDAA leaves ordinary copying unchanged). The Mac's Edit menu's Copy ends in the same action.
///
/// Specified: with nothing selected, Ctrl+Insert, Kit's own Copy and the Edit menu's Copy leave the text and the
/// clipboard and never run the interrupt. With the text selected, each of them copies it, Ctrl+Insert where Kit binds
/// it, and still interrupts nothing.
#[gpui::test]
fn copying_by_another_way_than_ctrl_c_never_interrupts(cx: &mut TestAppContext) {
    let ways = [
        (
            "Ctrl+Insert",
            (|cx| keys(cx, "ctrl-insert")) as fn(&mut VisualTestContext),
        ),
        ("Kit's Copy", kit_copy),
        ("the Edit menu's Copy", |cx| {
            from_menu(cx, EditCommand::Copy)
        }),
    ];
    let (cx, state, interrupts, _) = taking_field(cx, composer, THIS_PLATFORM);
    for (way, copy) in ways {
        assert!(nothing_selected(cx, &state), "the premise for {way}");
        set_clipboard(cx, "another program's");
        copy(cx);
        assert_eq!(interrupts.get(), 0, "{way} with nothing selected");
        assert_eq!(text_of(cx, &state), "ab", "{way} leaves the text");
        assert_eq!(
            clipboard_text(cx).as_deref(),
            Some("another program's"),
            "{way} had nothing to copy"
        );

        crate::test_support::select_all_text(cx);
        copy(cx);
        assert_eq!(interrupts.get(), 0, "{way} with a selection");
        assert_eq!(text_of(cx, &state), "ab", "{way} leaves the text");
        if THIS_PLATFORM == Platform::Linux || way != "Ctrl+Insert" {
            assert_eq!(clipboard_text(cx).as_deref(), Some("ab"), "{way} copies");
        }
        keys(cx, "right");
    }
}

// ---- One subscriber per state ---------------------------------------------------------------------------------------

/// Why this matters: a state's subscriptions share the record of the last reported text, so a second subscriber never
/// hears of an edit, and nothing on screen shows it. Both Credentials editors once watched a field their draft already
/// watched, and an error and a pending file read that an edit should have cleared stayed; two reviews found it only by
/// reading the code. The debug build the tests run in has to fail instead.
///
/// Specified: two subscriptions to one state made in one update, the second through a clone, as an editor and its draft
/// made theirs, fail a debug build once GPUI activates them, saying that a state takes one subscriber.
#[cfg(debug_assertions)]
#[gpui::test]
#[should_panic(
    expected = "the field already has a subscription, and a state takes one subscriber, since a second never hears of \
                an edit"
)]
fn a_second_subscriber_while_the_first_is_kept_fails_a_debug_build(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| div().into_any_element());
    let events = Rc::new(RefCell::new(Vec::new()));
    // Both are handed out of the update, so they are still kept when it returns and GPUI activates them.
    let _kept = cx.update(|window, cx| {
        let mut second = None;
        let field = cx.new(|cx| {
            // `Field::new` subscribes and keeps that first subscription in the field.
            let field = Field::new(&events, window, cx);
            second = Some(
                field
                    .state
                    .clone()
                    .subscribe(window, cx, |_: &mut Field, _, _, _| {}),
            );
            field
        });
        (field, second)
    });
}

/// Replace `field`'s subscription by plain assignment, as a view rebuilding its watch would, with one that records into
/// `into` instead of the field's own record.
fn resubscribe(
    cx: &mut VisualTestContext,
    field: &gpui::Entity<Field>,
    into: &Rc<RefCell<Vec<TextInputEvent>>>,
) {
    let into = into.clone();
    cx.update(|window, cx| {
        field.update(cx, |field, cx| {
            field._events = field
                .state
                .subscribe(window, cx, move |_: &mut Field, event, _, _| {
                    into.borrow_mut().push(event)
                });
        })
    });
    check(cx);
}

/// Why this matters: the check above must catch only the case that starves a subscriber. Replacing a subscription by
/// assignment is the ordinary way to rebuild a watch, and the old one is dropped before GPUI activates the new one, so
/// the two never both receive an event; failing it would forbid that.
///
/// Specified: assigning a new subscription over a field's kept one does not panic, twice in a row; after each, the next
/// edit reaches the newest one once and the earlier ones not at all.
#[gpui::test]
fn replacing_a_subscription_by_assignment_is_allowed_and_the_replacement_hears_edits(
    cx: &mut TestAppContext,
) {
    let (cx, fields) = open_fields(cx, &[("line", TextInputState::new)]);
    let field = &fields[0];
    click(cx, "line");
    keys(cx, "a");
    assert_eq!(
        take(cx, field),
        ("a".into(), vec![TextInputEvent::Changed]),
        "the premise: the first subscription reports edits"
    );

    // Twice, so that a second replacement, which the next test relies on, is shown not to panic or starve either.
    let first = Rc::new(RefCell::new(Vec::new()));
    resubscribe(cx, field, &first);
    keys(cx, "b");
    assert_eq!(
        take(cx, field),
        ("ab".into(), vec![]),
        "the original subscription heard nothing"
    );
    assert_eq!(
        first.borrow_mut().drain(..).collect::<Vec<_>>(),
        [TextInputEvent::Changed],
        "the first replacement reports the edit"
    );

    let second = Rc::new(RefCell::new(Vec::new()));
    resubscribe(cx, field, &second);
    keys(cx, "c");
    assert_eq!(
        take(cx, field),
        ("abc".into(), vec![]),
        "the original subscription still heard nothing"
    );
    assert_eq!(
        *first.borrow(),
        [],
        "the first replacement heard nothing once replaced"
    );
    assert_eq!(
        *second.borrow(),
        [TextInputEvent::Changed],
        "the second replacement reports the edit"
    );
}

/// Why this matters: a replacement drops the old subscription while the new one is already counted, and bookkeeping
/// that lost track there would let the next second subscriber starve unnoticed. The panic also has to name the call
/// that subscribed twice, not the text input's own code, or finding the culprit takes a backtrace.
///
/// Specified: after two replacements by assignment, a further subscription kept beside the field's fails a debug build,
/// and the panic names that call's site in this file.
#[cfg(debug_assertions)]
#[gpui::test]
#[should_panic(
    expected = "TextInputState::subscribe at crates/gui/farhelm-gui/src/components/tests/text_input.rs:"
)]
fn a_second_subscriber_after_replacements_still_fails_and_names_its_caller(
    cx: &mut TestAppContext,
) {
    let (cx, fields) = open_fields(cx, &[("line", TextInputState::new)]);
    let field = &fields[0];
    let replacement = Rc::new(RefCell::new(Vec::new()));
    // Twice, because a count that went wrong in one replacement could show only at the next; the test above shows
    // that both replacements pass, so the panic expected here can only come from the subscription below.
    resubscribe(cx, field, &replacement);
    resubscribe(cx, field, &replacement);
    // Handed out of the update, so it is still kept beside the field's when GPUI activates it.
    let _second = cx.update(|window, cx| {
        field.update(cx, |field, cx| {
            field
                .state
                .clone()
                .subscribe(window, cx, |_: &mut Field, _, _, _| {})
        })
    });
}

/// Open a window on a field that asks for the block caret, on 22-pixel lines: a composer or a single-line field, as
/// `make` makes it. Gives back the field's state, and its width for the next frame.
fn open_prompt(
    cx: &mut TestAppContext,
    make: MakeState,
) -> (
    TextInputState,
    Rc<std::cell::Cell<gpui::Pixels>>,
    &mut VisualTestContext,
) {
    use crate::theme;
    let made: Rc<RefCell<Option<TextInputState>>> = Rc::default();
    let width = Rc::new(std::cell::Cell::new(px(200.)));
    let (kept, wide) = (made.clone(), width.clone());
    let cx = open(cx, move |window, cx| {
        let state = kept
            .borrow_mut()
            .get_or_insert_with(|| make(window, cx))
            .clone();
        div()
            .debug_selector(|| "prompt-box".into())
            .w(wide.get())
            .line_height(px(22.))
            .child(
                TextInput::new("prompt", &state, "Prompt", HoverHelp::tooltip("Say it"))
                    .monospace()
                    .line_text_size(px(13.))
                    .ink(theme::color(theme::TERMINAL.foreground))
                    .block_caret(theme::color(theme::PROMPT_ACCENT)),
            )
            .into_any_element()
    });
    let state = made.borrow().clone().expect("the field was drawn");
    (state, width, cx)
}

/// The green boxes of a fresh frame with the opacity of each: Kit's own thin stroke, then the blocks. A block's box
/// comes with what clips it. A thin box painted over a block is that block's edge.
#[derive(Debug)]
struct Carets {
    strokes: Vec<gpui::Bounds<gpui::ScaledPixels>>,
    edges: Vec<gpui::Bounds<gpui::ScaledPixels>>,
    blocks: Vec<(
        gpui::Bounds<gpui::ScaledPixels>,
        gpui::Bounds<gpui::ScaledPixels>,
        f32,
    )>,
}

fn carets(cx: &mut VisualTestContext) -> Carets {
    redraw(cx);
    cx.update(|window, _| {
        let thin = px(3.).scale(window.scale_factor());
        let green = crate::theme::color(crate::theme::PROMPT_ACCENT);
        let mut found = Carets {
            strokes: Vec::new(),
            edges: Vec::new(),
            blocks: Vec::new(),
        };
        for quad in window.painted_quads() {
            let Some(fill) = quad.background.as_solid() else {
                continue;
            };
            if fill.alpha(1.) != green || fill.a == 0. {
                continue;
            }
            if quad.bounds.size.width <= thin {
                let thin = if found.blocks.is_empty() {
                    &mut found.strokes
                } else {
                    &mut found.edges
                };
                thin.push(quad.bounds);
            } else {
                found
                    .blocks
                    .push((quad.bounds, quad.content_mask.bounds, fill.a));
            }
        }
        found
    })
}

/// The one caret of a fresh frame, once it is certain that the block stands on Kit's own stroke.
struct OneCaret {
    stroke: gpui::Bounds<gpui::ScaledPixels>,
    block: gpui::Bounds<gpui::ScaledPixels>,
    clip: gpui::Bounds<gpui::ScaledPixels>,
    edges: Vec<gpui::Bounds<gpui::ScaledPixels>>,
    /// The block lets a character through.
    over_text: bool,
}

/// Require one stroke and one block in a fresh frame, at the same left edge, on the same row, and in view.
fn one_caret(cx: &mut VisualTestContext, step: &str) -> OneCaret {
    let found = carets(cx);
    let ([stroke], [(block, clip, opacity)]) = (&found.strokes[..], &found.blocks[..]) else {
        panic!("{step}: one of each: {found:?}");
    };
    let near = cx.update(|window, _| px(1.).scale(window.scale_factor()));
    assert_eq!(block.left(), stroke.left(), "{step}: {found:?}");
    assert!(
        (block.center().y - stroke.center().y).as_f32().abs() <= near.as_f32(),
        "{step}: {found:?}"
    );
    assert!(clip.contains(&block.center()), "{step}: {found:?}");
    OneCaret {
        stroke: *stroke,
        block: *block,
        clip: *clip,
        over_text: *opacity < 1.,
        edges: found.edges,
    }
}

/// Why this matters: Kit draws only a thin caret, so the prompt's block is painted over it from the same layout. If the
/// block lagged a frame behind, or counted a scrolled editor's offset twice, there would be two cursors on screen and
/// the wrong one would be the bright one (R-P2FZ3).
///
/// Specification: with real fonts, the block starts at Kit's own stroke, on the same row, in the shape of the
/// wordmark's (17.4 by 42.3) and clipped to the field, after each of these in one and the same frame: first focus on an
/// empty field, typing, moving by arrow, Home and End, wrapping, a new line, scrolling inside an editor of two rows, a
/// narrower field, a wide character and a combining mark. It is solid where nothing follows on the line and lets the
/// character through where one does, except at its left edge, so that Kit's blinking stroke under it can't be seen.
#[test]
fn the_block_caret_stands_on_kits_own() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let make: MakeState = |window, cx| TextInputState::new_composer(1, window, cx);
        let (state, width, cx) = open_prompt(cx, make);
        assert!(carets(cx).blocks.is_empty(), "the premise: no focus yet");
        let check = |cx: &mut VisualTestContext, step: &str, over_text: bool| {
            let field = bounds(cx, "prompt-box");
            let OneCaret {
                stroke,
                block,
                clip,
                edges,
                over_text: see_through,
            } = one_caret(cx, step);
            let shape = block.size.height.as_f32() / block.size.width.as_f32();
            assert!((shape - 42.3 / 17.4).abs() <= 0.1, "{step}: {block:?}");
            let field = field.scale(cx.update(|window, _| window.scale_factor()));
            assert_eq!(clip.intersect(&field), clip, "{step}");
            assert_eq!(see_through, over_text, "{step}");
            // Kit's stroke blinks, so where the block lets it through, a solid edge has to cover it.
            assert_eq!(edges.len(), usize::from(over_text), "{step}");
            for edge in edges {
                assert_eq!(edge.origin, block.origin, "{step}");
                assert_eq!(edge.size.height, block.size.height, "{step}");
                assert!(edge.size.width >= stroke.size.width, "{step}");
            }
        };
        let press = |cx: &mut VisualTestContext, key| crate::test_support::press(cx, key, false);

        click(cx, "prompt-box");
        check(cx, "first focus", false);
        cx.simulate_input("hello");
        check(cx, "typed", false);
        for (key, over_text) in [("left", true), ("home", true), ("end", false)] {
            press(cx, key);
            check(cx, key, over_text);
        }
        let one_row = bounds(cx, "prompt-box").size.height;
        cx.simulate_input(" world and then more words");
        check(cx, "wrapped", false);
        assert!(bounds(cx, "prompt-box").size.height > one_row);
        press(cx, "up");
        check(cx, "the row above", true);
        press(cx, "down");
        press(cx, "end");
        press(cx, "shift-enter");
        check(cx, "a new line", false);
        cx.update(|_, cx| state.set_composer_max_rows(2, cx));
        check(cx, "scrolled", false);
        cx.simulate_input("x");
        check(cx, "typed while scrolled", false);
        width.set(px(150.));
        check(cx, "narrower", false);
        cx.simulate_input("漢e\u{301}");
        check(cx, "wide and combining", false);
        press(cx, "left");
        check(cx, "on the combined letter", true);
        press(cx, "left");
        check(cx, "on the wide one", true);
    });
}

/// Why this matters: the one offset where a long line wraps has two places, the end of the upper row and the start of the
/// lower one. A block at the wrong one would be a second cursor, brighter than the real one (R-P2FZ3). Farhelm reads the
/// right place from a function that Kit hides from its documentation, so this test is also what tells whoever updates
/// Kit that the function answers differently (`BlockCaret::row_at_wrap`).
///
/// Specification: with real fonts, in an editor as tall as its text and in one of two rows that scrolls, the block
/// stands on Kit's own stroke at every step of the left and right arrow keys through a text of several wrapped rows.
/// Arrow keys reach the start of each lower row, where the block lets the first character through. A click past the end
/// of a row that wraps puts it at the end of that row, solid, since nothing follows there. From each of those ends Up
/// and Down keep the block on the stroke. History must get the same row the user sees on both sides of
/// the wrap, or Up can replace the draft while the caret is already on the second row.
#[test]
fn the_block_caret_follows_kits_own_over_every_wrap() {
    /// Words that wrap at spaces, then one that has to break in the middle.
    const DRAFT: &str = "the quick brown fox jumps over the lazy dog and goes on ";
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let make: MakeState = |window, cx| TextInputState::new_composer(1, window, cx);
        let (state, _, cx) = open_prompt(cx, make);
        let press = |cx: &mut VisualTestContext, key| crate::test_support::press(cx, key, false);
        let draft = format!("{DRAFT}{}", "w".repeat(50));
        click(cx, "prompt-box");
        let column = one_caret(cx, "empty").stroke.left();
        cx.simulate_input(&draft);
        let line = px(22.);
        let shown = |cx: &mut VisualTestContext| {
            (bounds(cx, "prompt-box").size.height / line).floor() as usize
        };
        let rows = shown(cx);
        assert!(
            (4..12).contains(&rows),
            "the premise: {rows} rows, all shown"
        );

        for cap in [12, 2] {
            cx.update(|_, cx| state.set_composer_max_rows(cap, cx));
            redraw(cx);
            assert_eq!(shown(cx), rows.min(cap), "the premise");
            // From the end to the start and back. Every row but the first starts at a wrap.
            for key in ["left", "right"] {
                let mut starts = 0;
                for at in 0..draft.len() {
                    press(cx, key);
                    let step = format!("{cap} rows, {key} {at}");
                    let caret = one_caret(cx, &step);
                    if caret.stroke.left() == column {
                        assert!(caret.over_text, "{step}: a character follows");
                        let row = if key == "left" {
                            rows - 1 - starts
                        } else {
                            starts + 1
                        };
                        assert_eq!(
                            cx.update(|_, cx| state.caret_visual_row(cx)),
                            (row, rows),
                            "{step}"
                        );
                        starts += 1;
                    }
                }
                // Going left ends on the first row's start. Going right leaves it with the first key press.
                let expected = if key == "left" { rows } else { rows - 1 };
                assert_eq!(starts, expected, "{cap} rows, {key}");
            }
            // Off the last row, so that every row a click below reaches is one that wraps.
            press(cx, "up");
            if cap < rows {
                press(cx, "up");
            }
            let wrapping = if cap < rows { cap } else { rows - 1 };
            for row in 0..wrapping {
                for then in ["up", "down"] {
                    let step = format!("{cap} rows, past the end of row {row}");
                    // Left of the scrollbar a full field shows, where a click would leave the caret alone. On a full
                    // row that is the right half of the last character, which counts as past it.
                    let field = bounds(cx, "prompt-box");
                    let place = gpui::point(
                        field.right() - px(22.),
                        field.top() + line * (row as f32 + 0.5),
                    );
                    cx.simulate_click(place, gpui::Modifiers::none());
                    let caret = one_caret(cx, &step);
                    let scale = cx.update(|window, _| window.scale_factor());
                    assert!(caret.stroke.left() > column, "{step}");
                    let place = place.y.scale(scale);
                    assert!(
                        caret.stroke.top() < place && place < caret.stroke.bottom(),
                        "{step}: on the row clicked"
                    );
                    assert!(!caret.over_text, "{step}: nothing follows on the row");
                    // In the unscrolled field the clicked row is also its row in the draft.
                    if cap >= rows {
                        assert_eq!(
                            cx.update(|_, cx| state.caret_visual_row(cx)),
                            (row, rows),
                            "{step}"
                        );
                    }
                    press(cx, then);
                    one_caret(cx, &format!("{step}, then {then}"));
                }
            }
            // Back to the end of the text for the next walk.
            for _ in 0..rows {
                press(cx, "down");
            }
            press(cx, "end");
        }
    });
}

/// A short prompt's scroll limits must not hide the end of a long recall. On a backwards
/// selection it's the start that must be visible, even if the anchor is many rows away.
#[test]
fn replacing_a_short_prompt_reveals_the_active_end() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (state, _, cx) = open_prompt(cx, composer);
        let draft = "wrapped words ".repeat(90);
        let end = draft.len();
        for selection in [(end..end, false), (0..end, true)] {
            cx.update(|window, cx| state.set_text("short", window, cx));
            redraw(cx);
            cx.update(|window, cx| {
                state.replace_prompt(draft.clone(), vec![selection.clone()], window, cx)
            });
            redraw(cx);
            cx.update(|_, cx| {
                assert!(state.caret_visual_row(cx).1 > 12);
                assert_eq!(state.selections(cx), std::slice::from_ref(&selection));
                state.check_prompt_caret_for_test(cx);
            });
            // An upload for the same prompt must not scroll to the other end either.
            cx.update(|window, cx| state.append_to_prompt(format!("{draft}\nListen"), window, cx));
            redraw(cx);
            cx.update(|_, cx| {
                assert_eq!(state.selections(cx), [selection]);
                state.check_prompt_caret_for_test(cx);
            });
        }
    });
}

/// History uses the active caret even when a backward selection spans several wrapped rows.
/// The same byte ranges with the opposite direction must put it on the other row. Keep another
/// selection above it so taking the first range in document order would give a third answer.
#[test]
fn the_visual_row_follows_the_active_end_of_a_restored_selection() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (state, _, cx) = open_prompt(cx, composer);
        let prefix = "one\n";
        let draft = format!("{prefix}{}wide", "wide ".repeat(19));
        cx.update(|window, cx| state.set_text(draft.clone(), window, cx));
        redraw(cx);
        let rows = (bounds(cx, "prompt-box").size.height / px(22.)).floor() as usize;
        assert!(
            (4..12).contains(&rows),
            "expected a wrapped draft shown in full, got {rows} rows"
        );
        for (reversed, row) in [(true, 1), (false, rows - 1)] {
            let selections = vec![(prefix.len()..draft.len(), reversed), (0..2, true)];
            cx.update(|_, cx| state.restore_selections(selections.clone(), cx));
            redraw(cx);
            cx.update(|_, cx| {
                assert_eq!(state.selections(cx), selections);
                assert_eq!(state.caret_line(cx), (1, 2));
                assert_eq!(state.caret_visual_row(cx), (row, rows));
            });
        }
    });
}

/// Why this matters: the block says "typing goes here". Where Kit shows something else, a selection, several carets or
/// text an input method is still composing, a block on top would contradict it, and one left behind in a window that
/// keys no longer go to would be wrong as well (R-P2FZ3).
///
/// Specification: no block is drawn over a selection, with a second caret, while composing or in an inactive window. A
/// single-line field that asks for a block never gets one.
#[test]
fn the_block_caret_leaves_kits_other_feedback_alone() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        {
            let mut app = cx.new_app();
            let make: MakeState = |window, cx| TextInputState::new(window, cx);
            let (_, _, cx) = open_prompt(&mut app, make);
            click(cx, "prompt-box");
            keys(cx, "a b");
            assert!(carets(cx).blocks.is_empty(), "a single-line field");
        }
        let make: MakeState = |window, cx| TextInputState::new_composer(1, window, cx);
        let (state, _, cx) = open_prompt(cx, make);
        click(cx, "prompt-box");
        cx.simulate_input("hello");
        assert_eq!(carets(cx).blocks.len(), 1, "the premise");
        keys(cx, "shift-left");
        assert!(carets(cx).blocks.is_empty(), "a selection");
        keys(cx, "right");
        assert_eq!(carets(cx).blocks.len(), 1);
        cx.update(|window, cx| state.compose_for_test(Some("ka"), window, cx));
        assert!(carets(cx).blocks.is_empty(), "composing");
        cx.update(|window, cx| state.compose_for_test(None, window, cx));
        assert_eq!(carets(cx).blocks.len(), 1);

        cx.update(|_, cx| state.add_cursor_for_test(0, cx));
        assert!(carets(cx).blocks.is_empty(), "two carets");
        keys(cx, "escape");
        assert_eq!(carets(cx).blocks.len(), 1);
        cx.deactivate_window();
        assert!(carets(cx).blocks.is_empty(), "an inactive window");
    });
}
