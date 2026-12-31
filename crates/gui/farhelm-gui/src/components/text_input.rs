//! The text input, over GPUI Kit's single-line `Input`; for a field that must keep pasted line breaks, Kit's
//! multi-line `Textarea` held to one row; and for multi-line text, Kit's `Textarea` growing with its text up to a cap.
//!
//! Kit supplies the hard part (editing, selection, undo, input methods), which is why R-BN6N3 keeps Kit for text
//! inputs. Two things are Farhelm's: the label and hover help every control must have, and Kit's built-in right-click
//! menu, which is turned off because the old app's release builds had no right-click menu on text (the GPUI
//! migration's browser behaviors survey, `docs/gpui/browser-behaviors.md` at commit `b97cd023`, since removed; item B1). The only ways to get an input's state are [`TextInputState::new`],
//! [`TextInputState::new_masked`], [`TextInputState::new_keeping_line_breaks`], [`TextInputState::new_growing`] and
//! [`TextInputState::new_composer`], so no input can skip that.
//!
//! An editor learns what happens in the field through [`TextInputState::subscribe`]: every edit the user makes
//! ([`TextInputEvent::Changed`], which a draft mirrors) and Enter ([`TextInputEvent::Submitted`], which saves). Kit's
//! own event type stays behind this module, so the rest of the app never matches on Kit's variants. Every kind of field
//! reports edits the same way and is drawn by the same [`TextInput`]; only the growing box reports no Enter. Each Enter
//! says whether it was a held key's repeat (the section "A held Enter" below). A state takes one subscriber at a time,
//! which debug builds check ([`TextInputState::subscribe`] says why).
//!
//! ## Editable spellings
//!
//! The launcher and template editor opt their fields in with [`TextInputState::set_spelled_text`] (R-YQCPT).
//! Their ordinary pastes go through [`paste_spelled`] in the same clipboard hooks that handle line endings.
//! Spell the combined value before committing it so Kit never has a separate raw paste to undo. The owners
//! read [`TextInputState::spelled_edit`] on each change. It can give them the original raw value on Undo
//! even when a literal code and its character have exactly the same spelling on screen.
//!
//! ## Keeping the typing line in view
//!
//! A user edit in a focused field asks each enclosing [`crate::focus::scroll_region`] to show the typing line
//! (R-D4YBF). For a single line that means the whole field. A growing box may be taller than the panel, so it asks
//! for just the caret line, measured after the edit has wrapped. Marked text can wrap before the input method
//! commits anything, so growing fields also watch for changes to that text. The request lasts one draw so the
//! user can scroll away and read the rest of the form. A permission bar taking space above an open form can also ask
//! for one reveal after layout, even when the user hasn't typed another character.
//!
//! ## Line breaks
//!
//! Kit's single-line input never holds a line break. A paste turns each one into a space, as a browser's one-line field
//! does, so two pasted lines stay two words; text that arrives any other way (typing, an input method, `set_text`)
//! loses them, and tabs are dropped from both (`insert_clipboard` and `normalize_input` in gpui-base 1.1.0).
//!
//! The line end a value was copied with is the exception: this field leaves it out of the paste
//! ([`paste_without_line_end`]). As a space at the end it would be invisible and wrong: a password would be refused with
//! nothing but one more dot to show for it, and an SSH destination would be saved and never connect. It is done here
//! rather than by trimming in each owner because a password may really end in a space.
//!
//! NOTE: On Wayland, text another program copied reaches Kit through its asynchronous read, which that hook does not
//! see, so there it still arrives with the space. This is left alone while the Linux desktop app is unsupported.
//!
//! Dropping line breaks is right for a filter, and wrong for a field whose value a supervisor judges. R-EGXWB
//! refuses a supplied session title that holds a newline, and the old Rename field was a one-row textarea precisely so
//! that a pasted line feed reached the supervisor, which refuses it, rather than being repaired by the client
//! (`rename.rs` at reference commit `24bc0580`).
//!
//! [`TextInputState::new_keeping_line_breaks`] is that field. It is Kit's `TextareaState` set up to behave as a single
//! line, as the old field's stylesheet set up its textarea (`.rename-input` at the same commit): one row tall whatever
//! it holds, no soft wrap, so a long title scrolls sideways, and Enter and Shift+Enter submit instead of breaking the
//! line. Tab still moves focus, because Kit indents only in a fixed-height text area, and this one is an auto-growing
//! one held at one row. Pressing keys therefore cannot make a line break; text that arrives whole (a paste,
//! `set_text`, an input method's committed text) keeps any it holds. Like the old field, it then shows one line of the
//! value at a time, with the others out of view. The old stylesheet chose that on purpose ("a horizontal scroll for
//! the pasted case rather than a growing box"), so this field does not grow either.
//!
//! ## The growing box
//!
//! [`TextInputState::new_growing`] is the multi-line field: a launch's first message, a template's prompt, a recipe's
//! packages, the post-clone command, the ntfy alert criteria or a feedback message. The old app's were `<textarea>`s with a drag-to-resize corner, which is not rebuilt (decided by the
//! maintainer on 2026-11-13); instead the box grows with its text, from the rows its caller starts it at to
//! [`GROWING_MAX_ROWS`], and then scrolls. Lines wrap softly at the box's width. Enter and Shift+Enter type a line
//! break, while Cmd+Enter on a Mac and Ctrl+Enter on Linux do nothing, since Kit always takes those for a submission;
//! it reports no [`TextInputEvent::Submitted`], so an editor saves it with its Save. Tab moves focus, as it did
//! out of the old textarea; a tab character pasted or set into the value stays in it, as do line breaks (R-FFS9P for
//! the template prompt: "Newline and tab remain editable").
//!
//! NOTE: A tab character advances to the next stop two spaces apart, Kit's default, where the old textarea used the
//! browser's default of eight (the old stylesheet set no `tab-size`). Kit offers a tab size only for its fixed-height
//! and code-editor layouts, not for a box that grows, so this is a recorded deviation rather than something this field
//! corrects. A tab just short of a stop draws almost no gap, which is why the golden scene leaves tabs out.
//!
//! Pasted Windows line endings, and lone carriage returns, become plain line breaks (R-5W6NH). Kit would keep each `\r`:
//! it breaks no line in Kit's layout, but it counts as a hidden character, so a pasted first message would show codes
//! nobody typed. A paste is converted before Kit inserts it ([`paste_with_plain_line_breaks`]), which keeps it one step
//! for Undo. Text that another program copied on Wayland doesn't pass that hook, so [`TextInputState::subscribe`]
//! converts it in the box before the owner hears of it, and Undo then starts afresh.
//!
//! NOTE: A `\r` in a value the owner set stays, through edits too, because R-GG4C8 keeps a stored post-clone command as
//! stored. That second way of converting therefore leaves a box alone whose text held one before the change, and a
//! change that only brings such a text back, as Undo does after the user deleted the part with the `\r`.
//!
//! ## The composer
//!
//! [`TextInputState::new_composer`] is the growing box for a chat-style prompt editor (a directly integrated agent's
//! composer, `crate::direct_agent`): it grows and wraps as the growing box does, but plain Enter submits and
//! Shift+Enter types a line break, which is Kit's own `submit_on_enter` split. Plain Enter is Kit's submission, which
//! lets the key go on, so [`TextInput`] stops Enter's key-down after the field has handled it, as it does for the
//! field that keeps line breaks, or GPUI would type the key's line feed into the box. A Shift+Enter is reported to no
//! subscriber.
//!
//! It stands on a surface that stays dark in Light appearance, so its owner also gives it the color its text draws in
//! ([`TextInput::ink`]). Without one a field draws in the theme's foreground, whatever the text around it draws in.
//!
//! The composer takes its surface and line height from its owner. Set the enclosing row's line height for the
//! size passed to [`TextInput::line_text_size`]. Leave room in the gutter on the left for Kit's XSmall padding.
//! The editor extends that far into the gutter so its first character lines up with the end of the gutter.
//!
//! Two keys belong to the composer's owner rather than to Kit: Escape, whatever the box holds
//! ([`TextInput::on_escape`]), and Ctrl+C with nothing selected ([`TextInput::on_interrupt`]), the
//! terminal's interrupt key, which an agent's composer turns into cancelling the turn. Both are caught on their way
//! down to the field. Escape is Kit's `Escape` action, whose handler would otherwise only propagate it. Ctrl+C is taken
//! by its key-down. On Linux Kit binds it to Copy, which with nothing selected lets the key go on to the key listeners
//! and with a selection copies and keeps it. The action itself is no sign of Ctrl+C: Ctrl+Insert and the Edit menu's
//! Copy end in it too, and neither may interrupt anything.
//!
//! Ctrl+C with nothing selected is always taken. Escape is taken only when the owner's handler claims the key: one that
//! leaves it unclaimed (an idle agent, with nothing queued and nothing to stop) lets the key go on as Kit's own handler
//! would, so it still closes a tooltip or puts focus help away (R-X7RG1, R-MJM9P). Text an input method is still
//! composing keeps Escape for that input method, so the owner isn't asked then.
//!
//! Each has to act once per press. GPUI dispatches a binding's action again on every auto-repeat of a held key, and
//! both keys act on what the previous press left: a held Escape would take back one queued prompt per repeat and then
//! stop the turn, and a held Ctrl+C would clear the draft and then interrupt. A held Ctrl+C is taken and dropped here,
//! by what its key-down says. Escape's handler is asked about repeats too, since only the owner knows when one may go
//! on (to close an open command menu). It must claim the others and do nothing. Escape is Kit's action, which carries
//! no event, so the focus coordinator says whether the key behind it is held ([`crate::focus::key_held`]). Copying with
//! a selection keeps every repeat, as Kit has it.
//!
//! A composer's owner can take two more things from Kit. Up and Down ([`TextInput::on_vertical_if`]), each only when it
//! says so. The owner answers whether it took the arrow, e.g. to walk prompt history or change the choice of a
//! pending question. An arrow it leaves goes on to move the caret as usual. Paste ([`TextInput::on_paste`]),
//! always once it asks for it: the owner takes every paste from Kit and reads
//! the clipboard itself, asynchronously, so that files or an image (which Kit would drop, inserting at most a path) are
//! offered first and uploaded; text it leaves goes back to Kit's own Paste, unless the user moved on while the
//! clipboard was being read ([`PasteTarget::paste_via_kit`], R-DMFXM, R-5W6NH).
//!
//! The text goes back to Kit rather than in through an edit of the field's own because Kit's paste does more than
//! insert it: with several cursors (Alt+click) it puts one line of the clipboard at each cursor when the line and
//! cursor counts match. It does that in a private method, which only Kit's own Paste handler reaches. The field lets
//! exactly that one handed-back Paste past its interceptor; every other Paste still goes to the owner first.
//!
//! ## A held Enter
//!
//! Enter's event comes from Kit's binding, which runs on every auto-repeat, so a held Enter submits again on each
//! repeat. The field does not drop those repeats, since that would change every editor at once: one that saves through
//! the operation store is refused while its save is in flight, which covers the Rename editor, and R-9K1CK (a held or
//! composing Enter never answers a new question) is the prompt's, not this field's. It says instead which Enter was a
//! repeat ([`TextInputEvent::Submitted`]'s `held`), so an owner whose main action must run once per press (the
//! launcher's: "A held Enter never launches") skips the held ones, as the checkbox, the radio group and the select skip
//! held keys.
//!
//! Only a key-down says whether it was held, and Kit's binding runs before any key listener sees it (R-RP3S2, "Bindings
//! beat listeners"). [`TextInput`] records the Enter key-down as it passes the field's wrapper, after Kit has emitted
//! its event; the event reaches the owner's subscription only when GPUI flushes effects after the whole keystroke
//! (R-T7BJX, "Effects flush only after the outermost update returns"), and reads the record then.
//!
//! NOTE: Shift+Enter in the field that keeps line breaks is turned into a plain Enter at the action, which then stops
//! the keystroke, so no key listener sees its key-down. It is reported as not held, a held one included. No owner of
//! that field yet runs an action that must ignore a held Enter.
//!
//! ## Up and Down
//!
//! Kit binds Up and Down in its input context to its own caret moves, and its single-line field then does nothing with
//! them, so the keys stop at the field and never reach its ancestors (R-F0DP6). A field that drives a list beside it
//! (the quick switcher's search, whose arrows choose a result while typing stays in the field) takes them with
//! [`TextInput::on_vertical`], which catches Kit's two actions on their way down to the field, before Kit's own handler
//! runs, and hands them to the field's owner instead. Kit's action types stay inside this module, as its event type
//! does.
//!
//! ## The sequence prefix
//!
//! A text field keeps the quick-launch sequence prefix, Cmd+X on a Mac and Ctrl+Shift+X on Linux, as its own key
//! (`crate::actions`, `TEXT_FIELD_KEYS`), except that R-NJ651 has the session launcher's fields begin a sequence with
//! it when nothing is selected ("In the launcher's own text fields the prefix starts a sequence only when no text is
//! selected; with a selection it keeps that normal Cut or text-direction key"). [`TextInput::on_unselected_prefix`] is
//! that exception, for the launcher's fields alone. On a Mac the chord is Kit's Cut binding, so the field catches Kit's
//! Cut action on its way down, before Kit's handler runs, and takes it only when nothing is selected; with a selection
//! Kit cuts as usual. A Cut from the Edit menu is the same action, so with nothing selected it begins a sequence too,
//! as its Cmd+X would. On Linux the chord is not Cut (that is Ctrl+X, which this leaves alone) and Kit binds it to
//! nothing, so the field takes the chord's key-down instead, again only with nothing selected; with a selection the
//! chord keeps a field's ordinary meaning, which in Kit's fields is none.
//!
//! A held repeat that arrives with nothing selected is stopped here and begins nothing (R-22S0V). The app's own
//! once-per-press rule cannot do it, since it leaves alone a chord that a field's binding takes. Without the check, a
//! Cmd+X held a moment too long on a selection would cut it and then begin a sequence, which takes the next words
//! typed. On a Mac the check is [`crate::focus::key_held`], which cannot tell the menu's Cut from a repeat: after a
//! held key was let go, and before any other press or click, that menu item may do nothing (R-V68XJ).
//!
//! ## The Edit menu
//!
//! The Mac app's Edit menu has one action per item, whatever holds focus ([`EditCommand`]). Its Copy, Paste and Select
//! All are the terminal's actions, so that they reach a focused terminal, and [`TextInput`] turns those three back into
//! Kit's own for its field on their way up from it. A field therefore answers the menu as it answers Cmd+C, Cmd+V and
//! Cmd+A on the Mac.
//!
//! ## Copy and Cut are clipboard writes
//!
//! A file contents copy still reading must stand down for any later clipboard write in the app (R-1JGRX), and it learns
//! of one from the app's count of its clipboard writes, which every app write must move (R-KB6F9; `copy_button.rs`,
//! "Counting Farhelm's clipboard writes"). Kit writes the clipboard for a field's Copy and Cut inside its own handlers,
//! where Farhelm has no call site, so [`TextInput`] catches both actions on their way down to the field, in the capture
//! phase as it catches Cut for the sequence prefix, counts the write, and lets the action go on to Kit untouched. It
//! counts only a write Kit is about to make: Kit copies only a non-empty selection of a field that is not masked (its
//! `is_copyable`), so a Copy with nothing selected, or in a masked field, cancels nothing. The Cut listener exists only
//! while the field is editable, as Kit's own Cut handler does: a listener over a read-only field would make the Mac
//! Edit menu offer Cut there (R-C65ZF).

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

use farhelm_input_mapping::Platform;
use gpui::{
    AnyElement, App, AppContext as _, Context, ElementId, Entity, EntityInputHandler as _,
    FocusHandle, Focusable as _, Hsla, InteractiveElement, IntoElement, MouseButton, ParentElement,
    Pixels, RenderOnce, SharedString, Styled, Subscription, Window, canvas, div,
    prelude::FluentBuilder as _,
};
use gpui::{KeyBinding, KeybindingKeystroke, Keystroke};

use crate::actions::{self, THIS_PLATFORM};
use gpui_component::input::{
    self, Cut, Enter, Input, InputEvent, InputState, MoveDown, MoveUp, Textarea, TextareaState,
};
use gpui_component::{Sizable as _, Size, ThemeStyled as _};

use super::HoverHelp;
use crate::focus;
use crate::theme::{self, metrics};

/// The field owns Ctrl+F even at the end of its text, where Kit's ordinary MoveRight can propagate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, gpui::Action)]
#[action(namespace = farhelm, no_json)]
struct MoveTextCaretRight;

/// What happened in a text input, for the view that owns its state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextInputEvent {
    /// The user changed the text: typed, deleted, pasted, undid. Raised only when the text differs from what it was at
    /// the last `Changed` or [`TextInputState::set_text`], except that fields using [`TextInputState::set_spelled_text`]
    /// report replacements even when their spelling stays the same (R-YQCPT). Never raised by `set_text` itself, so
    /// a pushed value an editor puts in the field never counts as the user's edit. Kit reports
    /// a change on every edit call, including ones that change nothing (a typed line feed, which the single-line
    /// field drops), and an editor mirroring that into its draft would mark an untouched draft touched.
    ///
    /// The tests meet one such call on every Enter in the single-line field. GPUI's simulated keystrokes give Enter a
    /// line feed as its typed character (gpui 0.3.0's `Keystroke::with_simulated_ime`); Kit's single-line field
    /// reports `Submitted` and lets the key go on, so GPUI hands the line feed to the field, which strips it and
    /// inserts nothing. In tests, Enter with text selected in that field therefore deletes the selection, which a real
    /// keyboard does not do on Linux, where Enter carries no typed character; what macOS sends back for it was not
    /// established. The field that keeps line breaks stops Enter's typed character before it reaches the field, so
    /// Enter never edits it.
    Changed,
    /// The user pressed Enter in the field (with or without Shift or the platform modifier): the editor's main action.
    /// Never reported by a growing box ([`TextInputState::new_growing`]), where Enter types a line break. A subscriber
    /// that treats a held Enter like any other matches `Submitted { .. }`.
    Submitted {
        /// Whether this Enter was an auto-repeat of a key already down: the platform's `is_held`, which the checkbox,
        /// the radio group and the select read the same way. That is so wherever the key's first press went, so an
        /// Enter still down as the user clicks into this field is held here too. (One that came here by any other move
        /// of focus never arrives, R-TJPYT.) Reported, never acted on:
        /// whether a held Enter may run the editor's action is the editor's to decide (the module docs, "A held
        /// Enter"). Always `false` for a Shift+Enter in the field that keeps line breaks
        /// ([`TextInputState::new_keeping_line_breaks`]), whose key-down no listener sees (the module docs' NOTE).
        held: bool,
    },
}

/// An invisible element that makes Kit paint `field`'s caret in `ink`, and its placeholder in the dimmed color of dark
/// chrome. It goes before the field, in the same frame.
///
/// Kit's elements have no setting for the caret of one field: each render writes the theme's caret color into the
/// field's state (`Input::render` in gpui-component 1.1.0), so a color set on the state ahead of time never lasts to
/// the paint. The state's own setter is public, though, and Kit reads the caret's color only when it paints. The field
/// and this element have one parent, so GPUI always lays both out, which is when Kit writes its colors, before it
/// prepares either for painting. This sets the colors in that second phase, whenever the field is drawn anew. It has to
/// stand before the field among their parent's children, because Kit reads the placeholder's color while it prepares the
/// field.
///
/// The placeholder is [`theme::DARK`]'s in either appearance, since a field is given an ink for a ground that stays dark
/// ([`TextInput::ink`]).
///
/// `caret` is the caret's color where it isn't the text's ([`TextInput::block_caret`]).
///
/// The setter replaces the whole style, so the colors a plain text field shows are given again as Kit gives them. What
/// only a code editor shows is left at Kit's defaults, and so are the diagnostic colors: a spelling underline would come
/// out invisible here, but no Farhelm field has a spell checker.
fn ink_caret(field: Field, ink: Hsla, caret: Option<Hsla>) -> impl IntoElement {
    canvas(
        move |_, _, cx| {
            let theme = gpui_component::Theme::global(cx);
            let style = gpui_base::input::InputEditorStyle {
                foreground: theme.foreground,
                muted_foreground: theme::color(theme::DARK.fg_1),
                background: theme.background,
                border: theme.border,
                selection: theme.selection,
                caret: caret.unwrap_or(ink),
                ..Default::default()
            };
            match field {
                Field::Line(state) => state.update(cx, |state, _| state.set_editor_style(style)),
                Field::Row(state) | Field::Area(state) | Field::Composer(state) => {
                    state.update(cx, |state, _| state.set_editor_style(style));
                }
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .size_0()
}

/// Paint a steady block over the caret Kit draws in a prompt composer ([`TextInput::block_caret`]).
///
/// Kit's caret is a thin stroke and has no other shape, so this is a second pass over it. It has to stand after the
/// field among their parent's children: what is painted later is on top, and Kit works out where its text and caret are
/// while it prepares the field for painting, so by the time this paints, the places are this frame's. Anything earlier
/// would put the block where the caret was before the last key press.
///
/// Kit's own stroke stays under the block, in the same color and at the same edge. It is what shows whenever there is
/// no block to draw.
fn block_caret(area: Entity<TextareaState>, color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |_, (), window, cx| {
            let Some(caret) = BlockCaret::of(&area, window, cx) else {
                return;
            };
            // A translucent block lets Kit's stroke through, and that one blinks. A solid edge over it keeps the caret
            // steady. It is as wide as Kit's: one pixel, rounded to whole device pixels.
            let edge = caret.over_text.then(|| {
                let scale = window.scale_factor();
                let width = gpui::px(scale.round().max(1.) / scale);
                let size = gpui::size(width, caret.bounds.size.height);
                gpui::fill(gpui::Bounds::new(caret.bounds.origin, size), color)
            });
            let color = if caret.over_text {
                color.opacity(BLOCK_CARET_OVER_TEXT)
            } else {
                color
            };
            let mask = gpui::ContentMask { bounds: caret.clip };
            window.with_content_mask(Some(mask), |window| {
                window.paint_quad(gpui::fill(caret.bounds, color));
                if let Some(edge) = edge {
                    window.paint_quad(edge);
                }
            });
        },
    )
    .absolute()
    .size_0()
}

/// The block's height as a share of the line's, and its width as a share of its height. The proportions are those of
/// the block in Farhelm's wordmark, 17.4 by 42.3.
const BLOCK_CARET_HEIGHT: f32 = 19.5 / 22.;
const BLOCK_CARET_ASPECT: f32 = 17.4 / 42.3;

/// How much of its color the block has over a character, which has to stay readable. The block is painted on top of the
/// text, since Kit paints the text itself and has no way to draw one character in another color.
const BLOCK_CARET_OVER_TEXT: f32 = 0.4;

/// Where the block goes in this frame.
struct BlockCaret {
    bounds: gpui::Bounds<Pixels>,
    /// The field's own bounds. A draft taller than the field scrolls inside it, and the caret can be out of view.
    clip: gpui::Bounds<Pixels>,
    /// A character follows the caret on its line, so the block covers it.
    over_text: bool,
}

impl BlockCaret {
    /// The block for `area`'s caret, or `None` when only Kit's own feedback should show: without focus or in an
    /// inactive window, with a selection or several carets, while an input method composes, and before the first
    /// layout.
    ///
    /// Exactly where a long line wraps, [`BlockCaret::row_at_wrap`] says which of the two rows the caret is on. If it
    /// can't tell, there is no block: one on the wrong row would be a second cursor, and Kit's stroke is in the right
    /// place.
    fn of(area: &Entity<TextareaState>, window: &Window, cx: &App) -> Option<Self> {
        let state = area.read(cx);
        let at = state.selected_range();
        if !at.is_empty()
            || state.selections().len() != 1
            || state.is_composing()
            || !state.focus_handle(cx).is_focused(window)
            || !window.is_window_active()
        {
            return None;
        }
        let (line, at_wrap_end) = Self::position(state, at.start)?;
        let next = state.text().chars_at(at.start).next();
        let over_text = !at_wrap_end && !matches!(next, None | Some('\n' | '\r'));
        // On whole device pixels, or the block's edges blur at a fractional line height.
        let scale = window.scale_factor();
        let snap = |length: Pixels| gpui::px((f32::from(length) * scale).round() / scale);
        let height = snap(line.size.height * BLOCK_CARET_HEIGHT);
        let size = gpui::size(snap(height * BLOCK_CARET_ASPECT), height);
        let origin = gpui::point(
            snap(line.left()),
            snap(line.top() + (line.size.height - height) / 2.),
        );
        Some(Self {
            bounds: gpui::Bounds::new(origin, size),
            clip: state.input_bounds(),
            over_text,
        })
    }

    /// The active caret's bounds and whether it trails the upper row at a wrap. Both the block and
    /// vertical navigation need the row Kit drew, even where the byte offset alone is ambiguous.
    /// The next character is on the lower row, so a block on the upper one covers nothing.
    fn position(state: &TextareaState, at: usize) -> Option<(gpui::Bounds<Pixels>, bool)> {
        let line = state.range_to_bounds(&(at..at))?;
        if let Some(before) = state.text().chars_at(at).reversed().next()
            && before != '\n'
        {
            let start = at - before.len_utf8();
            let before = state.range_to_bounds(&(start..start))?;
            if before.top() != line.top() {
                let row = Self::row_at_wrap(state, before, line)?;
                return Some((row, row != line));
            }
        }
        Some((line, false))
    }

    /// Where the caret is when it stands exactly at the point a long line wraps. That one offset has two places: the
    /// end of the upper row, where a click past the row's end puts the caret, and the start of the lower one, where an
    /// arrow key does. `before` is the place of the character before the caret, on the upper row, and `below` the start
    /// of the lower row, which is what `range_to_bounds` always answers for this offset. `None` if Kit's answer fits
    /// neither row.
    ///
    /// NOTE: `cursor_layout` is public but hidden from Kit's documentation, so an update can change or remove it without
    /// a word. Nothing documented tells the two places apart. The decision to use it (2026-12-24, plan
    /// `direct-agent-compact-prompt`) covers this function and this purpose, not other hidden parts of Kit. Kit is
    /// pinned to one exact version (R-N5DRS). Whoever updates it has to run
    /// `the_block_caret_follows_kits_own_over_every_wrap`, which fails if the function starts to answer differently.
    ///
    /// Only the left edge of its answer is used. Its top leaves out how far the field is scrolled, while both rows'
    /// tops are already known here.
    fn row_at_wrap(
        state: &TextareaState,
        before: gpui::Bounds<Pixels>,
        below: gpui::Bounds<Pixels>,
    ) -> Option<gpui::Bounds<Pixels>> {
        let (caret, _) = state.cursor_layout()?;
        // Half a pixel is well under a character's width and well over what adding up fractions can be off by.
        if (caret.left() - below.left()).abs() < gpui::px(0.5) {
            Some(below)
        } else if caret.left() > before.left() {
            let origin = gpui::point(caret.left(), before.top());
            Some(gpui::Bounds::new(origin, below.size))
        } else {
            None
        }
    }
}

/// Which of Kit's fields holds the text.
#[derive(Clone)]
enum Field {
    /// Kit's single-line input, which holds no line breaks (see the module docs, "Line breaks").
    Line(Entity<InputState>),
    /// Kit's multi-line text area behaving as a single line, which keeps them (see the module docs, "Line breaks").
    Row(Entity<TextareaState>),
    /// Kit's multi-line text area growing with its text up to a cap (see the module docs, "The growing box").
    Area(Entity<TextareaState>),
    /// The growing box where plain Enter submits and Shift+Enter breaks the line (see the module docs, "The
    /// composer").
    Composer(Entity<TextareaState>),
}

impl Field {
    /// Reveal only the typing line when the box can outgrow the surrounding panel. Asking for the whole box then
    /// could bring its first line into view and leave the caret below the fold.
    fn reveal_edit(&self, handle: &FocusHandle, window: &mut Window, cx: &mut App) {
        match self {
            Field::Line(_) | Field::Row(_) => focus::reveal_control(handle, window, cx),
            Field::Area(area) | Field::Composer(area) => {
                let state = area.read(cx);
                let input = state.input_bounds();
                let at = state.selected_range().end;
                let mut line = state.range_to_bounds(&(at..at)).unwrap_or(input);
                // Once the box scrolls internally, Kit owns which part of the document it shows. Keep the full
                // line inside that viewport even when Kit reports a position beyond its edge.
                line.size.height = line.size.height.min(input.size.height);
                let last_top = input.top() + (input.size.height - line.size.height);
                line.origin.y = line.top().clamp(input.top(), last_top);
                focus::reveal_bounds(handle, line, window, cx);
            }
        }
    }
}

/// How tall a growing box ([`TextInputState::new_growing`]) gets before it scrolls, in rows of text. The old boxes had
/// no cap (their resize corner let the user drag them taller); twelve rows keeps a long prompt readable inside a dialog
/// whose body scrolls anyway.
pub(crate) const GROWING_MAX_ROWS: usize = 12;

/// The editable state behind a [`TextInput`]: the text, the selection and the undo history, owned by the view that
/// shows the input for as long as it shows it.
///
/// Clones share the state, and with it the text as last observed or set, which [`TextInputEvent::Changed`] is judged
/// against, whether the field is read-only ([`TextInputState::set_read_only`]), and the held flag of the last Enter
/// key-down that passed [`TextInput`] and no submission has read yet (the module docs, "A held Enter"). An Enter that
/// submits nothing, such as Alt+Enter, leaves its flag there until the next Enter key-down overwrites it or a
/// submission reads or clears it. They also share how many of the state's subscriptions are kept, since a state takes
/// only one at a time ([`TextInputState::subscribe`]), the field's paste revision ([`PasteTarget`]) and the one
/// handed-back Paste the field's interceptor lets through to Kit, named by the revision it was handed back at
/// ([`PasteTarget::paste_via_kit`]). The last four fields hold the pending reveal and its last observed marked text
/// ([`EditReveal`]), whether Kit is reporting a programmatic completion
/// ([`TextInputState::subscribe_composer_edits`]), the loaded value for editable spellings and the composer's Undo mark.
#[derive(Clone)]
pub struct TextInputState(
    Field,
    Rc<RefCell<SharedString>>,
    Rc<Cell<bool>>,
    Rc<Cell<Option<bool>>>,
    Rc<Cell<usize>>,
    Rc<Cell<u64>>,
    Rc<Cell<Option<u64>>>,
    Rc<EditReveal>,
    Rc<Cell<bool>>,
    Rc<RefCell<Option<Spelling>>>,
    Rc<Cell<bool>>,
);

/// A growing field can wrap differently on every revision of an input method's
/// marked text. The committed value can't distinguish cancellation from no edit.
/// Keep a cheap snapshot of Kit's rope only while the mark is present.
#[derive(Default)]
struct EditReveal {
    pending: Cell<bool>,
    marked: Cell<Option<input::Rope>>,
}

impl EditReveal {
    /// Kit also notifies on selection and layout changes. Neither should undo
    /// a manual scroll. Even equal-length revisions can move a wrap boundary.
    fn observe_composition(&self, area: &TextareaState) {
        let next = area.is_composing().then(|| area.text().clone());
        let previous = self.marked.take();
        if previous != next {
            self.pending.set(true);
        }
        self.marked.set(next);
    }

    /// Neither a later focus visit nor a replacement inherits the old edit.
    fn reset(&self) {
        self.pending.set(false);
        self.marked.set(None);
    }
}

/// Kit owns the history of the visible text. Only its starting point can mean something other
/// than decoding that text (R-YQCPT). A user can type back to the original spelling any number
/// of times, so count departures from it along the current undo branch. Undo arriving there
/// cancels one departure. Only the last such Undo restores the literal codes in `loaded`.
struct Spelling {
    shown: SharedString,
    loaded: String,
    initially_edited: bool,
    multiline: bool,
    departures: usize,
    has_history: bool,
    action: Option<SpellingAction>,
    report: bool,
}

/// Kit names neither Undo nor Redo in its change events. Capture the action before Kit takes it.
#[derive(Clone, Copy, PartialEq)]
enum SpellingAction {
    Undo,
    /// Paste and Redo already have a Kit transaction, even for an unchanged spelling.
    Forward,
    Silent,
}

impl Spelling {
    /// The text behind the spelling, including whether this value still counts as a hand edit.
    fn value(&self, text: &str) -> (String, bool) {
        if self.departures == 0 {
            (self.loaded.clone(), self.initially_edited)
        } else {
            (super::unspell(text), true)
        }
    }
}

/// Where a paste the field handed to its owner ([`TextInput::on_paste`]) lands, taken as the user pasted, so that
/// text the owner reads from the clipboard later goes in only if the user has not moved on since (R-5W6NH).
///
/// Kit keeps its own document revision private (`paste_target` in gpui-base 1.1.0, which its own async paste checks),
/// so the field keeps one of its own: a count every state shares between its clones, moved by every change Kit
/// reports (an edit, an undo, an input method's committed text), by Kit's blur, by [`TextInputState::set_text`] and
/// by every paste the field hands over. A target holds while that count, the active selection, focus and
/// editability are what they were. Kit reports only its active selection, so a move of another cursor alone does not
/// count, though any edit at it does.
#[derive(Clone)]
pub(crate) struct PasteTarget {
    state: TextInputState,
    /// An attachment check begun during Replace can finish after editing resumes.
    /// It still belongs to the read-only field, even if the selection hasn't moved.
    editable: bool,
    revision: u64,
    selection: std::ops::Range<usize>,
}

impl PasteTarget {
    /// The owner may have to refuse an attachment even if editing resumed during the clipboard read.
    pub(crate) fn was_read_only(&self) -> bool {
        !self.editable
    }

    /// Whether text for this paste would still land: the field is editable and focused, no input method is composing
    /// in it, and nothing has edited it, moved its selection or superseded the paste since. An owner that is about to
    /// close the field asks this first, to tell a paste the closing cuts off from one the user had already given up
    /// (R-5W6NH).
    pub(crate) fn holds(&self, window: &mut Window, cx: &mut App) -> bool {
        let state = &self.state;
        self.editable
            && state.5.get() == self.revision
            && !state.2.get()
            && state.focus_handle(cx).is_focused(window)
            && state.selected_range(cx) == self.selection
            && !state.is_composing(window, cx)
    }

    /// Whether `other` is a copy of this target, taken for the same paste into the same field. The revision alone
    /// tells: taking a target moves it, so no two pastes share one.
    pub(crate) fn same_paste(&self, other: &PasteTarget) -> bool {
        self.revision == other.revision
    }

    /// Whether the field this paste was made in holds focus.
    #[cfg(test)]
    pub(crate) fn is_focused(&self, window: &Window, cx: &App) -> bool {
        self.state.focus_handle(cx).is_focused(window)
    }

    /// Send the field a Paste as the user's key does, through the hook the last frame drew, with nothing drawn since.
    #[cfg(test)]
    pub(crate) fn press_paste_for_test(&self, window: &mut Window, cx: &mut App) {
        self.state
            .focus_handle(cx)
            .dispatch_action(&input::Paste, window, cx);
    }

    /// Send the field Kit's own Paste past the owner's hook, whether or not the target holds, so that only Kit's
    /// checks stand between the clipboard and the text.
    #[cfg(test)]
    pub(crate) fn paste_past_the_owner_for_test(&self, window: &mut Window, cx: &mut App) {
        self.state.6.set(Some(self.state.5.get()));
        self.press_paste_for_test(window, cx);
        assert!(
            self.state.6.take().is_none(),
            "the premise: the Paste reached the field"
        );
    }

    /// Hand the paste back to Kit's own Paste, for text the owner leaves to the field, if the target still holds;
    /// answer whether Kit got it. Kit then pastes as it pastes anywhere (the module docs, "The composer"): one line per
    /// cursor when the counts match, line breaks as spaces in a single-line field, one edit that joins the undo history
    /// and raises [`TextInputEvent::Changed`] when it changes the text, so an owner's draft follows it as it follows
    /// typing. A field that holds marked text is left alone too, since Kit would put the paste in place of the input
    /// method's composition.
    ///
    /// Kit reads the clipboard again for this, which is why only text goes back: Kit's read takes text first, so it
    /// finds the text the owner's read found, short of another copy landing in between. Where its synchronous read
    /// sees nothing (another program's clipboard on Wayland) Kit reads asynchronously and drops the text itself if
    /// the user moves on before it arrives, so a `true` here means Kit took the paste, not that its text is in yet.
    ///
    /// NOTE: While Kit's own read waits, a later paste of the user's does not move the target Kit checks, since that
    /// paste goes to the owner and edits nothing. If the owner hands that paste back too, Kit has two reads waiting
    /// for the same spot and lands whichever answers first, normally the earlier, with the older clipboard's text if
    /// the user copied something new in between; the other finds the field changed and is dropped. One text lands,
    /// never both. Kit's own paste behaved the same way when it took every paste itself (accepted, R-5W6NH).
    ///
    /// The Paste is dispatched synchronously to the field's own node (`FocusHandle::dispatch_action`), which the
    /// field's interceptor passes on to Kit because it is armed for this target's revision. It is disarmed again
    /// whether or not the dispatch reached the field, so no later Paste the user makes can skip the owner's read and
    /// the files and images it offers first (R-ZT4FW, R-6KW0W). Kit takes text only from an editable field.
    pub(crate) fn paste_via_kit(&self, window: &mut Window, cx: &mut App) -> bool {
        let state = &self.state;
        if !self.holds(window, cx) {
            return false;
        }
        state.6.set(Some(self.revision));
        state
            .focus_handle(cx)
            .dispatch_action(&input::Paste, window, cx);
        // The interceptor disarms the bypass as it lets the Paste through; one still armed means it never got there.
        state.6.take().is_none()
    }
}

/// Move a state's paste revision for a Kit event that changes where a paste would land ([`PasteTarget`]): an edit or
/// leaving the field. Focus arriving and Enter change nothing a paste replaces; a submission that empties the field
/// does so through [`TextInputState::set_text`], which moves it itself.
fn count_paste_revision(revision: &Cell<u64>, event: &InputEvent) {
    match event {
        InputEvent::Change | InputEvent::Blur => revision.set(revision.get().wrapping_add(1)),
        InputEvent::PressEnter { .. } | InputEvent::Focus => {}
    }
}

impl TextInputState {
    /// A state around a new Kit `field`, with nothing reported, editable, no Enter seen, no subscription kept, no paste
    /// handed back and its paste revision counting Kit's events from now on ([`PasteTarget`]). The detached subscription
    /// and the observer of a growing box's marked text work even when the owner needs no events. Neither holds a
    /// reference to the field, so GPUI drops both with its entity.
    fn assemble(field: Field, cx: &mut App) -> Self {
        let revision = Rc::new(Cell::new(0));
        let counted = revision.clone();
        let last = Rc::new(RefCell::new(SharedString::default()));
        let kept = Rc::new(Cell::new(0));
        let reveal = Rc::new(EditReveal::default());
        // Marked text changes before Kit emits Change. Observe the field here
        // so a dialog that reads only on submission follows composition too.
        if let Field::Area(area) | Field::Composer(area) = &field {
            let edits = reveal.clone();
            cx.observe(area, move |area, cx| {
                edits.observe_composition(area.read(cx))
            })
            .detach();
        }
        let (previous, subscribers, edits) = (last.clone(), kept.clone(), reveal.clone());
        let observe = move |event: &InputEvent, text: &input::Rope| {
            count_paste_revision(&counted, event);
            match event {
                // Kit also reports edits that left the text alone and the replacement in set_text_at_end.
                // GPUI delivers events in subscription order. We see the previous value before the owner's
                // subscriber updates it. With no owner listening, keep that value current here.
                InputEvent::Change if text != previous.borrow().as_ref() => {
                    edits.pending.set(true);
                    if subscribers.get() == 0 {
                        previous.replace(SharedString::new(text.to_string()));
                    }
                }
                InputEvent::Blur => edits.reset(),
                InputEvent::Focus | InputEvent::PressEnter { .. } | InputEvent::Change => {}
            }
        };
        let events = match &field {
            Field::Line(input) => cx.subscribe(input, move |input, event: &InputEvent, cx| {
                observe(event, input.read(cx).text())
            }),
            Field::Row(area) | Field::Area(area) | Field::Composer(area) => cx
                .subscribe(area, move |area, event: &InputEvent, cx| {
                    observe(event, area.read(cx).text())
                }),
        };
        events.detach();
        TextInputState(
            field,
            last,
            Rc::new(Cell::new(false)),
            Rc::new(Cell::new(None)),
            kept,
            revision,
            Rc::new(Cell::new(None)),
            reveal,
            Rc::new(Cell::new(false)),
            Rc::new(RefCell::new(None)),
            Rc::new(Cell::new(false)),
        )
    }

    /// Include an uncommitted input-method edit in the next draw's reveal. Kit waits until commit to report a
    /// change, but the escaped copy above a question field can already have moved the field.
    pub(crate) fn request_edit_reveal(&self) {
        self.7.pending.set(true);
    }

    /// Where a paste the user makes now lands ([`PasteTarget`]). Taking it is itself a move of the revision, so every
    /// earlier target stops holding: a paste made again supersedes one whose text the owner's read has not delivered
    /// yet. Once a paste has been handed back to Kit, Kit's own reads decide instead, and they keep whichever answers
    /// first, normally the earlier ([`PasteTarget::paste_via_kit`], R-5W6NH).
    fn paste_target(&self, cx: &App) -> PasteTarget {
        let revision = self.5.get().wrapping_add(1);
        self.5.set(revision);
        PasteTarget {
            state: self.clone(),
            editable: !self.2.get(),
            revision,
            selection: self.selected_range(cx),
        }
    }

    /// A new, empty single-line input state with Kit's right-click menu turned off. It never holds a line break: one
    /// pasted inside the text becomes a space, one at its end is left out, and one set or typed is dropped (see the
    /// module docs).
    pub fn new(window: &mut Window, cx: &mut App) -> Self {
        Self::line(false, window, cx)
    }

    /// A new, empty single-line input state whose text draws masked, for a secret the user types but nobody should
    /// read over their shoulder (the old `type="password"` fields: the ntfy access token). It is [`Self::new`]'s field
    /// otherwise, with the same events, treatment of line breaks and right-click menu turned off.
    pub fn new_masked(window: &mut Window, cx: &mut App) -> Self {
        Self::line(true, window, cx)
    }

    /// The single-line field behind [`Self::new`] and [`Self::new_masked`]: Kit's input with its right-click menu off,
    /// its text drawn masked when `masked` is set.
    fn line(masked: bool, window: &mut Window, cx: &mut App) -> Self {
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .context_menu(false)
                .masked(masked)
        });
        Self::assemble(Field::Line(input), cx)
    }

    /// A new, empty input state that keeps line breaks a paste or [`Self::set_text`] puts in it, for a field whose
    /// value something else must judge as given (the Rename title). It has the same events and is drawn by the same
    /// [`TextInput`] as [`Self::new`]'s, and it too is one row tall; it differs in keeping line breaks (the module
    /// docs, "Line breaks"). Typing cannot make one: Enter and Shift+Enter submit.
    pub fn new_keeping_line_breaks(window: &mut Window, cx: &mut App) -> Self {
        let area = cx.new(|cx| {
            let mut area = TextareaState::new(window, cx)
                .auto_grow(1, 1)
                .submit_on_enter(true)
                .context_menu(false);
            area.set_soft_wrap(false, window, cx);
            area
        });
        Self::assemble(Field::Row(area), cx)
    }

    /// A new, empty multi-line box `rows` rows tall that grows with its text to [`GROWING_MAX_ROWS`] and then scrolls,
    /// wrapping lines at its width (the module docs, "The growing box"). `rows` is where the old app's `<textarea>`
    /// started (a launch's first message 3, a template's prompt 4, a credential 8); a `rows` above the cap is held to
    /// it. Enter types a line break rather than submitting.
    pub fn new_growing(rows: usize, window: &mut Window, cx: &mut App) -> Self {
        let rows = rows.clamp(1, GROWING_MAX_ROWS);
        let area = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(rows, GROWING_MAX_ROWS)
                .context_menu(false)
        });
        Self::assemble(Field::Area(area), cx)
    }

    /// A composer starts with the growing box's cap. Its owner can lower it to fit the pane.
    pub(crate) const COMPOSER_MAX_ROWS: usize = GROWING_MAX_ROWS;

    /// A new, empty composer `rows` rows tall: the growing box of [`Self::new_growing`], except that plain Enter
    /// submits ([`TextInputEvent::Submitted`]) and Shift+Enter types a line break (the module docs, "The composer").
    /// For a chat-style prompt editor, where sending is the common action and a line break the deliberate one.
    pub fn new_composer(rows: usize, window: &mut Window, cx: &mut App) -> Self {
        let rows = rows.clamp(1, Self::COMPOSER_MAX_ROWS);
        let area = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(rows, Self::COMPOSER_MAX_ROWS)
                .submit_on_enter(true)
                .context_menu(false)
        });
        Self::assemble(Field::Composer(area), cx)
    }

    /// Grow a prompt from one line to `max_rows`, then scroll. Keep the same editor, including its selection
    /// and undo history. Call only when the cap changes, since Kit asks for a redraw even on a no-op.
    pub(crate) fn set_composer_max_rows(&self, max_rows: usize, cx: &mut App) {
        if let Field::Composer(area) = &self.0 {
            area.update(cx, |state, cx| state.set_auto_grow(1, max_rows, cx));
        }
    }

    /// The field's focus handle, for a dialog whose focus starts in the field (the Rename editor's title field:
    /// R-SA17S, "focus starts in the title field"), handed to the layer manager as the dialog's start. Kit
    /// tracks the field's focus itself, so this is the handle the field takes focus through; moving focus to it stays
    /// the focus coordinator's business, as for every handle.
    pub fn focus_handle(&self, cx: &App) -> FocusHandle {
        match &self.0 {
            Field::Line(input) => input.read(cx).focus_handle(cx),
            Field::Row(area) | Field::Area(area) | Field::Composer(area) => {
                area.read(cx).focus_handle(cx)
            }
        }
    }

    /// Keep the focused typing line visible across a single layout change, such as a permission
    /// bar opening above the field. Call from the affected draw so the scroll uses the new bounds.
    /// A later manual scroll stands until another edit or explicit reveal.
    pub(crate) fn reveal_after_layout(&self, window: &mut Window, cx: &mut App) {
        let target = self.focus_handle(cx);
        if target.is_focused(window) {
            let field = self.0.clone();
            window.defer(cx, move |window, cx| {
                if target.is_focused(window) {
                    field.reveal_edit(&target, window, cx);
                }
            });
        }
    }

    /// Make the field read-only, or editable again. A read-only field keeps its look, focus, caret, selection and copy,
    /// and refuses only the user's edits; [`Self::set_text`] still replaces its text. For an editor whose value is
    /// being saved (the Rename editor holds its field read-only for the save's round trip, as the old app's field was
    /// `readonly`), so the text on screen stays the text sent without the caret being disturbed.
    ///
    /// NOTE: Turning it on erases the undo history: Kit drops it for a read-only field and has no option to keep it. So
    /// after a refused save the text is still there to correct, but Undo no longer reaches the edits made before it
    /// (accepted by the maintainer, 2026-12-23).
    ///
    /// The flag lives here as well as in Kit's state because Kit's element puts its own `readonly` setting into the
    /// state every time it is drawn: set only on the state, it lasted until the next frame. [`TextInput`] draws the
    /// element with this flag; setting the state too covers keys that arrive before that frame.
    pub fn set_read_only(&self, read_only: bool, cx: &mut App) {
        self.2.set(read_only);
        match &self.0 {
            Field::Line(input) => input.update(cx, |state, cx| state.set_readonly(read_only, cx)),
            Field::Row(area) | Field::Area(area) | Field::Composer(area) => {
                area.update(cx, |state, cx| state.set_readonly(read_only, cx))
            }
        }
    }

    /// Whether Kit's Copy or Cut in this field would write the clipboard now: some text is selected and the field is
    /// not masked (Kit's `is_copyable`, which its two handlers check before writing). For counting those writes (the
    /// module docs, "Copy and Cut are clipboard writes").
    fn copies(&self, cx: &App) -> bool {
        match &self.0 {
            Field::Line(input) => input.read(cx).is_copyable(),
            Field::Row(area) | Field::Area(area) | Field::Composer(area) => {
                area.read(cx).is_copyable()
            }
        }
    }

    /// Whether the field has no text selected (its caret alone, or several), for a key whose meaning turns on that
    /// ([`TextInput::on_unselected_prefix`], [`TextInput::on_interrupt`]). It asks every selection, as Kit's Copy and
    /// Cut do: a block selected over several lines has one per line, and the active one, which
    /// [`Self::selected_range`] reports, can be the empty part of a line the block only crosses.
    pub(crate) fn selection_empty(&self, cx: &App) -> bool {
        self.selections(cx)
            .iter()
            .all(|(range, _)| range.is_empty())
    }

    /// Leave the caret in place when the user starts selecting text outside this field.
    /// Kit's unselect collapses only the active range. Secondary ranges would still take
    /// Copy, so collapse those at their own caret ends too. Leave an input method's mark alone.
    fn unselect(&self, window: &mut Window, cx: &mut App) {
        if self.is_composing(window, cx) || self.selection_empty(cx) {
            return;
        }
        match &self.0 {
            Field::Line(input) => input.update(cx, |state, cx| state.unselect(window, cx)),
            Field::Row(area) | Field::Area(area) | Field::Composer(area) => {
                area.update(cx, |state, cx| {
                    let mut ranges = state.selections();
                    for (range, reversed) in &mut ranges {
                        let caret = if *reversed { range.start } else { range.end };
                        *range = caret..caret;
                    }
                    state.set_selections(ranges, cx);
                });
            }
        }
    }

    /// Every selection as a UTF-8 byte range of [`Self::text`] and whether it was made backwards, the active one first:
    /// the shape Kit's `set_selections` takes back.
    pub(crate) fn selections(&self, cx: &App) -> Vec<(std::ops::Range<usize>, bool)> {
        match &self.0 {
            Field::Line(input) => input.read(cx).selections(),
            Field::Row(area) | Field::Area(area) | Field::Composer(area) => {
                area.read(cx).selections()
            }
        }
    }

    /// The active selection as a UTF-8 byte range of [`Self::text`], empty at the caret. A pending paste checks
    /// this range again before handing the text back to Kit ([`PasteTarget::holds`]).
    pub(crate) fn selected_range(&self, cx: &App) -> std::ops::Range<usize> {
        match &self.0 {
            Field::Line(input) => input.read(cx).selected_range(),
            Field::Row(area) | Field::Area(area) | Field::Composer(area) => {
                area.read(cx).selected_range()
            }
        }
    }

    /// Whether an input method is composing in the field: the field holds focus and marked text the user has not
    /// committed yet. GPUI's key events do not say so, and a key that acts on an empty field (an agent composer's
    /// single-key answers) must not act on keys the input method is still turning into text.
    ///
    /// Focus is part of the answer, as it is for a terminal (`AttachedTerminal::is_composing`): an input method talks
    /// only to the focused field. Kit commits the marked text as typed when the field loses focus, but it does so from
    /// GPUI's blur, which reaches a field only with the next frame drawn in an active window. Until then, and in a
    /// window that is not active, the marked text is a leftover no key can be part of. Read without focus, it would
    /// hold back the session shortcuts and a direct agent's answer keys (R-VDCN9).
    pub(crate) fn is_composing(&self, window: &mut Window, cx: &mut App) -> bool {
        self.focus_handle(cx).is_focused(window) && self.holds_marked_text(cx)
    }

    /// Make sure that Kit lands no text it is still reading for this field, however long that read takes, for an owner
    /// that closes the field. Read-only alone holds only until the field is editable again, and Kit's own target would
    /// still fit then. Kit has no call that drops a waiting paste, so this sets the text the field already holds, which
    /// moves the document revision Kit compares. Every cursor and selection stays; Undo starts afresh.
    ///
    /// A field that holds an input method's marked text is left alone, so that no text is set under the composition.
    /// Marking that text has already moved the revision.
    pub(crate) fn abandon_paste(&self, window: &mut Window, cx: &mut App) {
        if self.holds_marked_text(cx) {
            return;
        }
        let selections = self.selections(cx);
        self.set_text(self.text(cx), window, cx);
        self.restore_selections(selections, cx);
    }

    /// Show a suffix as one undoable edit while the user keeps working elsewhere in the
    /// prompt. Restoring the byte ranges alone would scroll to the anchor, which may be
    /// many rows away from the active end. Restore both before observers see the edit.
    pub(crate) fn append_to_prompt(
        &self,
        text: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let selections = self.selections(cx);
        let scroll = match &self.0 {
            Field::Composer(area) => Some((area, area.read(cx).scroll_y_f64())),
            _ => None,
        };
        self.set_text_at_end(text, window, cx);
        self.restore_selections(selections, cx);
        if let Some((area, y)) = scroll {
            area.update(cx, |state, cx| state.set_scroll_y_f64(y, cx));
        }
    }

    /// Replace a prompt and its Undo history together. Kit scrolls to the selection's anchor
    /// against the previous prompt's height. Instead, give the next layout the active row
    /// and let it clamp the scroll against the new content, which may be much taller.
    pub(crate) fn replace_prompt(
        &self,
        text: impl Into<SharedString>,
        selections: Vec<(std::ops::Range<usize>, bool)>,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.set_text(text, window, cx);
        self.restore_selections(selections, cx);
        self.reveal_prompt_row(cx);
    }

    /// After restoring a prompt, align the active row with the viewport even when focus is elsewhere.
    /// Before Kit has measured a line, the first layout still has to do this work.
    pub(crate) fn reveal_prompt_row(&self, cx: &mut App) {
        if let Field::Composer(area) = &self.0 {
            area.update(cx, |state, cx| {
                if let Some(height) = state.line_height() {
                    let row = state
                        .display_map()
                        .offset_to_display_row(state.cursor(), false);
                    state.set_scroll_y_f64(-(row as f64) * f64::from(f32::from(height)), cx);
                }
            });
        }
    }

    /// Put back the UTF-8 byte ranges from [`Self::selections`], active one first, with each caret at
    /// its original end. The caller must already have restored the text those offsets refer to.
    /// Appending to it is fine. Call only after the input method has finished with any marked text.
    /// Kit restores a byte offset shared by two wrapped rows at the start of the lower row.
    pub(crate) fn restore_selections(
        &self,
        selections: Vec<(std::ops::Range<usize>, bool)>,
        cx: &mut App,
    ) {
        match &self.0 {
            Field::Line(input) => {
                input.update(cx, |state, cx| state.set_selections(selections, cx))
            }
            Field::Row(area) | Field::Area(area) | Field::Composer(area) => {
                area.update(cx, |state, cx| state.set_selections(selections, cx))
            }
        }
    }

    /// Marked text stays provisional even after focus moves, until Kit processes the blur.
    /// A background upload saving the draft needs that distinction without a window.
    pub(crate) fn holds_marked_text(&self, cx: &App) -> bool {
        match &self.0 {
            Field::Line(input) => input.read(cx).is_composing(),
            Field::Row(area) | Field::Area(area) | Field::Composer(area) => {
                area.read(cx).is_composing()
            }
        }
    }

    /// Remove the marked text, if there is any, as a cancelled composition does. The owner hears of no edit, since it
    /// never heard of the marked text either.
    fn discard_composition(&self, window: &mut Window, cx: &mut App) {
        if !self.holds_marked_text(cx) {
            return;
        }
        // Removing the text leaves Kit's note of what the field held before it, which its unmark then clears. Kit
        // reports a change from there only if the text is not back to what it was.
        match &self.0 {
            Field::Line(input) => input.update(cx, |state, cx| {
                state.replace_and_mark_text_in_range(None, "", None, window, cx);
                state.unmark_text(window, cx);
            }),
            Field::Row(area) | Field::Area(area) | Field::Composer(area) => {
                area.update(cx, |state, cx| {
                    state.replace_and_mark_text_in_range(None, "", None, window, cx);
                    state.unmark_text(window, cx);
                })
            }
        }
    }

    /// The caret's zero-based line and the number of lines, counting only explicit line breaks.
    /// Use [`Self::caret_visual_row`] for movement through wrapped text.
    pub(crate) fn caret_line(&self, cx: &App) -> (usize, usize) {
        let lines = self.text(cx).split('\n').count();
        let line = match &self.0 {
            Field::Line(_) => 0,
            Field::Row(area) | Field::Area(area) | Field::Composer(area) => {
                area.read(cx).cursor_position().line as usize
            }
        };
        (line.min(lines.saturating_sub(1)), lines)
    }

    /// The active end's zero-based row and the row count across the whole editor, including wraps
    /// and rows scrolled out of view. Before the first layout only explicit line breaks are known.
    /// Where a wrap's caret geometry is unavailable, use Kit's default (start of the lower row).
    pub(crate) fn caret_visual_row(&self, cx: &App) -> (usize, usize) {
        let state = match &self.0 {
            Field::Line(_) => return (0, 1),
            Field::Row(area) | Field::Area(area) | Field::Composer(area) => area.read(cx),
        };
        if state.line_height().is_none() {
            return self.caret_line(cx);
        }
        let map = state.display_map();
        let at = state.cursor();
        let at_wrap_end = BlockCaret::position(state, at).is_some_and(|(_, end)| end);
        (
            map.offset_to_display_row(at, at_wrap_end),
            map.display_row_count(),
        )
    }

    /// The current text.
    pub fn text(&self, cx: &App) -> SharedString {
        match &self.0 {
            Field::Line(input) => input.read(cx).value(),
            Field::Row(area) | Field::Area(area) | Field::Composer(area) => area.read(cx).value(),
        }
    }

    /// Replace the whole text, as when a dialog opens prefilled with the current value. Not an edit: it joins no undo
    /// history and raises no change event. A paste whose text has not arrived yet no longer lands ([`PasteTarget`]):
    /// Kit reports no change for it, but the text it would have gone into is gone.
    ///
    /// What [`TextInputEvent::Changed`] is judged against afterwards is the text the field then holds, not `text`: the
    /// single-line field strips line breaks and tabs from what it is given (see the module docs).
    pub fn set_text(&self, text: impl Into<SharedString>, window: &mut Window, cx: &mut App) {
        // Kit's set_value emits no change. Any pending reveal belonged to the old value.
        self.7.reset();
        let text: SharedString = text.into();
        match &self.0 {
            Field::Line(input) => input.update(cx, |state, cx| state.set_value(text, window, cx)),
            Field::Row(area) | Field::Area(area) | Field::Composer(area) => {
                area.update(cx, |state, cx| state.set_value(text, window, cx))
            }
        }
        self.1.replace(self.text(cx));
        self.5.set(self.5.get().wrapping_add(1));
    }

    /// Start a fresh history for a field covered by R-YQCPT, even on an identical reload.
    /// A restored draft can start with an already edited value (the permission banner's Undo).
    pub(crate) fn set_spelled_text(
        &self,
        shown: String,
        raw: String,
        edited: bool,
        multiline: bool,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.set_text(shown, window, cx);
        self.9.replace(Some(Spelling {
            shown: self.text(cx),
            loaded: raw,
            initially_edited: edited,
            multiline,
            departures: 0,
            has_history: false,
            action: None,
            report: false,
        }));
    }

    /// A redraw can keep this field's selection and history only if the raw value agrees too.
    pub(crate) fn spelling_matches(&self, shown: &str, raw: &str, edited: bool, cx: &App) -> bool {
        self.9.borrow().as_ref().is_some_and(|spelling| {
            self.text(cx).as_ref() == shown && {
                let (value, was_edited) = spelling.value(shown);
                value == raw && was_edited == edited
            }
        })
    }

    /// A fresh load also discards Redo, even if Undo has just restored the value being loaded.
    pub(crate) fn has_spelling_history(&self) -> bool {
        self.9
            .borrow()
            .as_ref()
            .is_some_and(|spelling| spelling.has_history)
    }

    /// Read a change in a field loaded by [`Self::set_spelled_text`]. Only an edit can turn
    /// literal codes into characters, so Undo to the loaded value skips respelling it.
    pub(crate) fn spelled_edit(&self, window: &mut Window, cx: &mut App) -> (String, bool) {
        let history = self.9.borrow();
        let Some(spelling) = history.as_ref() else {
            return (self.text(cx).to_string(), true);
        };
        let value = spelling.value(&self.text(cx));
        let multiline = spelling.multiline;
        if spelling.departures != 0 {
            drop(history);
            self.respell_text(|text| super::respelled(text, multiline), window, cx);
        }
        value
    }

    /// Replace the text as one undoable step and put the caret after it, without counting as the user's edit: for text
    /// the user goes on typing after, as a completion is (the direct agent's slash-command menu).
    ///
    /// Undo after the replacement brings back the text before it, and the history from before stays reachable. Text
    /// equal to what the field holds is not replaced, so it adds no undo step; only the caret moves. It raises no
    /// [`TextInputEvent::Changed`], since its owner (the slash-command menu) treats a change event as the user editing,
    /// which would drop the very pick the completion made (R-51AQN).
    ///
    /// In the composer an append must undo as an edit of the suffix alone. Undoing a voice preamble appended
    /// to a message reading `/clear` would otherwise report a replacement of the first word and make Enter
    /// run Farhelm's command (R-51AQN).
    ///
    /// Not [`Self::set_text`], which suits a restored draft: that goes through Kit's `set_value`, which clears the
    /// whole undo history (even when the text did not change, as for `/clear` and Tab, so the user's next Undo did
    /// nothing at all), and Kit's multi-line fields put the caret at the start there, which would send the next
    /// keystroke in front of a completed command.
    pub(crate) fn set_text_at_end(
        &self,
        text: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.7.reset();
        let text: SharedString = text.into();
        let before = self.text(cx);
        if before != text {
            // Kit's `replace_all` and `insert` record an undo step and emit a change event. GPUI delivers it once the
            // update in progress finishes, and the subscription drops it there because it reports the text recorded as
            // last seen. That record is taken from the field after the replacement, not from `text`: a single-line
            // field strips line breaks, so the two can differ.
            match &self.0 {
                Field::Line(input) => {
                    input.update(cx, |state, cx| state.replace_all(text, window, cx))
                }
                Field::Row(area) | Field::Area(area) => {
                    area.update(cx, |state, cx| state.replace_all(text, window, cx))
                }
                Field::Composer(area) => {
                    // The composer counts even replacements with the same bytes. GPUI delivers effects in order,
                    // so bracket just this replacement's events, leaving any user edits queued around it alone.
                    let begin = self.8.clone();
                    let end = self.8.clone();
                    cx.defer(move |_| begin.set(true));
                    area.update(cx, |state, cx| {
                        if let Some(suffix) = text.strip_prefix(&*before) {
                            // Capture all original selections before moving to the end. Undo restores them,
                            // and an append with several cursors still inserts just one copy.
                            state.begin_undo_group();
                            state.set_selected_range(before.len()..before.len(), cx);
                            state.insert(suffix.to_owned(), window, cx);
                            state.end_undo_group();
                        } else {
                            state.replace_all(text, window, cx);
                        }
                    });
                    cx.defer(move |_| end.set(false));
                }
            }
            self.1.replace(self.text(cx));
        }
        let end = self.text(cx).len();
        match &self.0 {
            Field::Line(input) => {
                input.update(cx, |state, cx| state.set_selected_range(end..end, cx))
            }
            Field::Row(area) | Field::Area(area) | Field::Composer(area) => {
                area.update(cx, |state, cx| state.set_selected_range(end..end, cx))
            }
        }
    }

    /// Show the user's own text spelled as `respell` has it, for an owner whose field writes hidden characters out as
    /// codes (`super::spelling`), with the caret after the text it was behind. Not an edit, as for [`Self::set_text`]:
    /// the owner has just mirrored the text it respells. Text that is already spelled that way is left alone.
    ///
    /// Ordinary pastes already have their spelling in Kit's history. Undo starts afresh only if this changes
    /// the text, e.g. a delayed Wayland paste or a deletion that leaves a hidden selector. If the history stayed,
    /// Undo would bring back the raw character, which the owner would respell at once.
    ///
    /// `respell` also gets the text before the caret alone, and the caret goes to the end of what it returns for it.
    pub(crate) fn respell_text(
        &self,
        respell: impl Fn(&str) -> String,
        window: &mut Window,
        cx: &mut App,
    ) {
        let text = self.text(cx);
        let respelled = respell(&text);
        if *text == *respelled {
            return;
        }
        let caret = respell(&text[..self.selected_range(cx).end]).len();
        // Spelling changes how the user's edit is displayed. It still needs its reveal.
        let pending = self.7.pending.get();
        self.set_text(respelled, window, cx);
        self.7.pending.set(pending);
        match &self.0 {
            Field::Line(input) => {
                input.update(cx, |state, cx| state.set_selected_range(caret..caret, cx))
            }
            Field::Row(area) | Field::Area(area) | Field::Composer(area) => {
                area.update(cx, |state, cx| state.set_selected_range(caret..caret, cx))
            }
        }
    }

    /// Stage an edit for a golden. Kit raises the change event so a form's usual draft binding sees it.
    #[cfg(test)]
    pub(crate) fn edit_for_golden(&self, text: &'static str, window: &mut Window, cx: &mut App) {
        assert!(!self.2.get(), "the golden's input must be ready to edit");
        match &self.0 {
            Field::Line(input) => input.update(cx, |state, cx| state.replace_all(text, window, cx)),
            Field::Row(area) | Field::Area(area) | Field::Composer(area) => {
                area.update(cx, |state, cx| state.replace_all(text, window, cx))
            }
        }
    }

    /// Drive the field as an input method does: `Some(text)` marks `text` as an uncommitted composition in place of
    /// any earlier one, and `None` commits the composition as it stands. The test platform types only committed text
    /// (`simulate_input`), so a test of a key that must wait out a composition ([`Self::is_composing`]) composes
    /// through this, the platform input handler's own entry points.
    #[cfg(test)]
    pub(crate) fn compose_for_test(&self, text: Option<&str>, window: &mut Window, cx: &mut App) {
        match (&self.0, text) {
            (Field::Line(input), Some(text)) => input.update(cx, |state, cx| {
                state.replace_and_mark_text_in_range(None, text, None, window, cx)
            }),
            (Field::Line(input), None) => {
                input.update(cx, |state, cx| state.unmark_text(window, cx))
            }
            (Field::Row(area) | Field::Area(area) | Field::Composer(area), Some(text)) => area
                .update(cx, |state, cx| {
                    state.replace_and_mark_text_in_range(None, text, None, window, cx)
                }),
            (Field::Row(area) | Field::Area(area) | Field::Composer(area), None) => {
                area.update(cx, |state, cx| state.unmark_text(window, cx))
            }
        }
    }

    /// Linux cancels a composition by replacing the marked range with an empty string.
    /// Kit reports the resulting edit even if the text is back where it started.
    #[cfg(test)]
    pub(crate) fn cancel_composition_for_test(&self, window: &mut Window, cx: &mut App) {
        match &self.0 {
            Field::Line(input) => input.update(cx, |state, cx| {
                state.replace_text_in_range(None, "", window, cx)
            }),
            Field::Row(area) | Field::Area(area) | Field::Composer(area) => area
                .update(cx, |state, cx| {
                    state.replace_text_in_range(None, "", window, cx)
                }),
        }
    }

    /// Check the drawn position, since a valid byte offset may still be outside the viewport.
    #[cfg(test)]
    pub(crate) fn check_prompt_caret_for_test(&self, cx: &App) {
        let Field::Composer(area) = &self.0 else {
            panic!("expected a composer")
        };
        let state = area.read(cx);
        let bounds = state.input_bounds();
        let at = state.cursor();
        let caret = state.range_to_bounds(&(at..at)).expect("laid-out caret");
        assert!(
            bounds.top() <= caret.top() && caret.top() < bounds.bottom(),
            "{caret:?} outside {bounds:?}"
        );
    }

    /// A long paste must scroll the caret into view during layout. Check both that the laid-out
    /// text overflows and that the caret, with Kit's actual horizontal scroll, is in the viewport.
    #[cfg(test)]
    pub(super) fn check_scrolled_caret_for_test(&self, cx: &App) {
        let Field::Line(input) = &self.0 else {
            panic!("expected a one-line field")
        };
        let state = input.read(cx);
        let bounds = state.input_bounds();
        let line = state
            .range_to_bounds(&(0..state.text().len()))
            .expect("laid-out text");
        assert!(
            line.size.width > bounds.size.width,
            "must overflow: {line:?} in {bounds:?}"
        );
        // range_to_bounds uses the scrolled text origin. input_bounds stays at the viewport.
        let caret = state
            .range_to_bounds(&state.selected_range())
            .expect("laid-out caret")
            .left();
        assert!(
            bounds.left() <= caret && caret <= bounds.right(),
            "{caret:?} outside {bounds:?}"
        );
    }

    /// Add a second cursor at byte offset `at`, keeping the ones the field has, as an Alt+click does (Kit's
    /// `add_selection`), for a test of what a paste does with several cursors that places them by offset rather than
    /// by clicking at a laid-out position. A single-line field has no second cursor: Kit moves its one caret there
    /// instead.
    #[cfg(test)]
    pub(crate) fn add_cursor_for_test(&self, at: usize, cx: &mut App) {
        match &self.0 {
            Field::Line(input) => input.update(cx, |state, cx| state.add_selection(at..at, cx)),
            Field::Row(area) | Field::Area(area) | Field::Composer(area) => {
                area.update(cx, |state, cx| state.add_selection(at..at, cx))
            }
        }
    }

    /// Select `ranges` in a multi-line field, the first as the active one, as an Alt+drag over several lines does.
    #[cfg(test)]
    pub(crate) fn select_ranges_for_test(&self, ranges: &[std::ops::Range<usize>], cx: &mut App) {
        let ranges = ranges.iter().map(|range| (range.clone(), false)).collect();
        if let Field::Row(area) | Field::Area(area) | Field::Composer(area) = &self.0 {
            area.update(cx, |state, cx| state.set_selections(ranges, cx));
        }
    }

    /// Turn the last selection of a multi-line field around, as if it had been made from its end.
    #[cfg(test)]
    pub(crate) fn reverse_last_selection_for_test(&self, cx: &mut App) {
        let mut selections = self.selections(cx);
        if let Some((_, reversed)) = selections.last_mut() {
            *reversed = !*reversed;
        }
        if let Field::Row(area) | Field::Area(area) | Field::Composer(area) = &self.0 {
            area.update(cx, |state, cx| state.set_selections(selections, cx));
        }
    }

    /// Switch a single-line secret field between masked and readable without replacing its text or focus handle.
    pub(crate) fn set_masked(&self, masked: bool, window: &mut Window, cx: &mut App) {
        if let Field::Line(input) = &self.0 {
            input.update(cx, |state, cx| state.set_masked(masked, window, cx));
        }
    }

    /// Select the whole text, as Kit's own select-all does, so the next key the user types replaces it: for a dialog
    /// that opens on a value the user is likely to replace rather than edit (the Rename editor's naming mode, which
    /// R-GSGD4 has open with "The actual created name ... focused and fully selected"). Not an edit: no change event.
    pub fn select_all(&self, window: &mut Window, cx: &mut App) {
        match &self.0 {
            Field::Line(input) => input.update(cx, |state, cx| state.select_all(window, cx)),
            Field::Row(area) | Field::Area(area) | Field::Composer(area) => {
                area.update(cx, |state, cx| state.select_all(window, cx))
            }
        }
    }

    /// Show `text` in the field while it is empty, as a hint of what goes there (the quick switcher's "Jump to a
    /// session"). It is the app's own wording, never a value: it raises no event, and [`Self::text`] never returns it.
    pub fn set_placeholder(
        &self,
        text: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let text: SharedString = text.into();
        match &self.0 {
            Field::Line(input) => {
                input.update(cx, |state, cx| state.set_placeholder(text, window, cx))
            }
            Field::Row(area) | Field::Area(area) | Field::Composer(area) => {
                area.update(cx, |state, cx| state.set_placeholder(text, window, cx))
            }
        }
    }

    /// Give the composer owner a chance to notice selection changes between history steps, including
    /// a move away and back in separate updates. Kit also notifies on unrelated changes, so the owner
    /// must compare selections. Keep the subscription for as long as those moves matter.
    pub(crate) fn observe_composer<V: 'static>(
        &self,
        cx: &mut Context<V>,
        on_notify: impl Fn(&mut V, &mut Context<V>) + 'static,
    ) -> Subscription {
        let Field::Composer(area) = &self.0 else {
            return Subscription::new(|| {});
        };
        cx.observe(area, move |view, _, cx| on_notify(view, cx))
    }

    /// Report each user edit to the composer, even a paste of exactly the selected text (R-51AQN).
    /// Finish empty preedits so Kit reports the next edit with its own range.
    /// The earliest byte edited across all cursors tells the caller whether a replacement touched a name.
    /// A marked edit reports its origin separately. Only the owner can tell whether
    /// unmarking restored the committed spelling. The flag distinguishes Undo from retyping.
    /// A clipboard read that Kit drops has no edits. The ordinary [`TextInputEvent::Changed`] drops equal
    /// replacements too, so use this in its place and keep [`Self::subscribe`] for Enter.
    pub(crate) fn subscribe_composer_edits<V: 'static>(
        &self,
        window: &mut Window,
        cx: &mut Context<V>,
        on_edit: impl Fn(&mut V, Option<usize>, Option<usize>, bool, &mut Window, &mut Context<V>)
        + 'static,
    ) -> Subscription {
        let Field::Composer(area) = &self.0 else {
            return Subscription::new(|| {});
        };
        // Kit reports a committed composition as a whole-document replacement.
        // Deleting either copy in "/clear /clear" leaves the same bytes, so
        // neither Kit's zero nor comparing words locates the deletion.
        #[derive(Clone, Copy)]
        enum Source {
            Ordinary,
            /// Byte where the visible mark begins, before a possible direct deletion.
            Marked(usize),
            /// Byte left at the caret, only for the edit emitted by unmarking.
            EmptyUpdate(usize),
        }
        let source = Rc::new(Cell::new(Source::Ordinary));
        let observed = source.clone();
        let observe = cx.observe_in(area, window, move |_, area, window, cx| {
            if area.read(cx).is_composing() {
                use input::RopeExt as _;
                area.update(cx, |state, cx| {
                    if let Some(range) = state.marked_text_range(window, cx) {
                        observed.set(Source::Marked(
                            state.text().offset_utf16_to_offset(range.start),
                        ));
                    }
                });
            } else {
                // Even a lone empty preedit leaves Kit's original text behind. Without
                // unmark the next keystroke looks like a replacement from byte zero.
                // After an ordinary edit Kit has no snapshot and unmark does nothing.
                //
                // An empty preedit over a selection can delete it. Bracket the edit
                // that unmark emits in that case, excluding already queued edits
                // such as an identical paste following a selection change.
                // Kit collapses the selection to the deletion start.
                let start = area.read(cx).selected_range().start;
                let begin = observed.clone();
                cx.defer(move |_| begin.set(Source::EmptyUpdate(start)));
                area.update(cx, |state, cx| state.unmark_text(window, cx));
                let finished = observed.clone();
                cx.defer(move |_| finished.set(Source::Ordinary));
            }
        });
        let completing = self.8.clone();
        let undo = self.10.clone();
        let edits = cx.subscribe_in(
            area,
            window,
            move |view, _area, event: &input::InputEditsEvent, window, cx| {
                if completing.get() {
                    return;
                }
                let first = event
                    .edits()
                    .iter()
                    .map(|(edit, _)| edit)
                    .filter(|edit| {
                        edit.old_end_byte != edit.start_byte || edit.new_end_byte != edit.start_byte
                    })
                    .map(|edit| edit.start_byte)
                    .min();
                if let Some(first) = first {
                    let (start, mark) = match source.get() {
                        Source::Ordinary => (Some(first), None),
                        Source::EmptyUpdate(at) => (Some(at), None),
                        // A commit can leave the caret anywhere after the mark,
                        // including past a word it replaced with itself.
                        Source::Marked(at) => (None, Some(at)),
                    };
                    on_edit(view, start, mark, undo.get(), window, cx);
                }
            },
        );
        Subscription::join(observe, edits)
    }

    /// Call `on_event` for what happens in this input, for as long as the returned subscription is kept: the view that
    /// owns the state keeps it beside the state. Focus changes are not reported; the focus coordinator owns focus.
    ///
    /// One subscriber per state, clones included, at a time. Subscriptions share the record of the last reported text
    /// and the last Enter's held flag, so the first one takes every edit and a second never hears of one (and reads
    /// every Enter as not held). Nothing on screen shows that: both Credentials editors once watched a field whose
    /// [`crate::drafts::DraftInput`] already held its subscription, and an error and a pending file read that an edit
    /// should have cleared stayed. A field a draft owns is watched through the draft.
    ///
    /// Debug builds panic, naming the call that subscribed second, when a new subscription becomes active while another
    /// to the same state is still kept. GPUI activates a subscription only once the outermost update that made it has
    /// returned, so replacing one by assignment (`self.events = state.subscribe(..)`) is fine: the old one is dropped
    /// by then. A detached subscription counts as kept for the rest of the state's life, even after its view is gone,
    /// so detaching is not for a field another view will watch later.
    #[track_caller]
    pub fn subscribe<V: 'static>(
        &self,
        window: &mut Window,
        cx: &mut Context<V>,
        on_event: impl Fn(&mut V, TextInputEvent, &mut Window, &mut Context<V>) + 'static,
    ) -> Subscription {
        let kept = self.4.clone();
        // How many others were kept as this one was made.
        let others = kept.get();
        kept.set(others + 1);
        #[cfg(debug_assertions)]
        let caller = std::panic::Location::caller();
        let last = self.1.clone();
        let history = self.9.clone();
        let held = self.3.clone();
        // Kit emits its Enter event in a growing box too, after typing the line break; there it is an edit, not a
        // submission, as is the composer's Shift+Enter. Exhaustive, so a new kind decides whether Enter submits it.
        // Given whether Shift was held.
        let submits: fn(bool) -> bool = match self.0 {
            Field::Line(_) | Field::Row(_) => |_| true,
            Field::Area(_) => |_| false,
            Field::Composer(_) => |shift| !shift,
        };
        // Kit's two states are different types emitting the same event, so each arm reads its own text and hands the
        // rest to this.
        let report = move |view: &mut V,
                           event: &InputEvent,
                           text: SharedString,
                           window: &mut Window,
                           cx: &mut Context<V>| {
            let event = match event {
                InputEvent::Change => {
                    let report = history
                        .borrow_mut()
                        .as_mut()
                        .map(|spelling| std::mem::take(&mut spelling.report));
                    if !report.unwrap_or_else(|| *last.borrow() != text) {
                        return;
                    }
                    last.replace(text);
                    TextInputEvent::Changed
                }
                // Taken, so a later Enter whose key-down this field never saw cannot read this one's.
                InputEvent::PressEnter { shift, .. } if submits(*shift) => {
                    TextInputEvent::Submitted {
                        held: held.take().unwrap_or(false),
                    }
                }
                InputEvent::PressEnter { .. } => return,
                InputEvent::Focus | InputEvent::Blur => return,
            };
            on_event(view, event, window, cx);
        };
        let before = self.1.clone();
        let events = match &self.0 {
            Field::Line(input) => cx.subscribe_in(
                input,
                window,
                move |view, input, event: &InputEvent, window, cx| {
                    report(view, event, input.read(cx).value(), window, cx)
                },
            ),
            // `before` is still the text last reported or set here. The conversion doesn't touch that record, so the
            // change is reported, once, with plain line breaks.
            Field::Area(area) => {
                // The texts that held a carriage return just before a change, so that Undo or Redo bringing one back
                // is recognized. All of them, not only the last: Kit undoes a run of Backspaces in one step, back to
                // a text from before the change that took the carriage return out.
                let with_returns = RefCell::new(HashSet::new());
                cx.subscribe_in(
                    area,
                    window,
                    move |view, area, event: &InputEvent, window, cx| {
                        if matches!(event, InputEvent::Change) {
                            if before.borrow().contains('\r') {
                                with_returns.borrow_mut().insert(before.borrow().clone());
                            } else if !with_returns.borrow().contains(&area.read(cx).value()) {
                                make_line_breaks_plain(area, window, cx);
                            }
                        }
                        report(view, event, area.read(cx).value(), window, cx)
                    },
                )
            }
            Field::Row(area) | Field::Composer(area) => cx.subscribe_in(
                area,
                window,
                move |view, area, event: &InputEvent, window, cx| {
                    report(view, event, area.read(cx).value(), window, cx)
                },
            ),
        };
        // InputEditsEvent precedes Change. Its snapshot lets the subscriber ignore intermediate
        // states of one group, and distinguish replacing the selection from inserting nothing.
        let edits = match &self.0 {
            Field::Line(input) => self.watch_spelling(input, window, cx),
            Field::Area(area) => self.watch_spelling(area, window, cx),
            Field::Row(_) | Field::Composer(_) => Subscription::new(|| {}),
        };
        let events = Subscription::join(events, edits);
        // Checked when GPUI activates the new subscription rather than now: activation is a deferred effect queued
        // just above (`App::new_subscription`), and effects run in order, so this runs right after it. Checked any
        // earlier, a replacement by assignment would still count the subscription it replaces, which is dropped only
        // once this call returns. Only a subscription made while another was kept can fail, so of two the later one
        // does, and the panic names the call that subscribed second even when both were made in one update.
        #[cfg(debug_assertions)]
        {
            let kept = kept.clone();
            cx.defer(move |_| {
                assert!(
                    others == 0 || kept.get() <= 1,
                    "TextInputState::subscribe at {caller}: the field already has a subscription, and a state takes \
                     one subscriber, since a second never hears of an edit. Keep one subscription, or watch a field \
                     a DraftInput owns through the draft"
                )
            });
        }
        // Counted down when the caller drops the subscription handed back, which also drops the callback. A detached
        // subscription is never counted down, although GPUI drops its callback once its view is released.
        Subscription::join(events, Subscription::new(move || kept.set(kept.get() - 1)))
    }

    /// Keep the loaded value in step with Kit's history without mirroring its typing groups.
    /// Each visit to the loaded spelling must end a group. Otherwise, typing through that
    /// spelling and undoing the whole run would skip a visit we counted.
    fn watch_spelling<V: 'static, M: input::InputModeKind>(
        &self,
        field: &Entity<gpui_base::input::InputBaseState<M>>,
        window: &mut Window,
        cx: &mut Context<V>,
    ) -> Subscription {
        let history = self.9.clone();
        let last = self.1.clone();
        let reveal = self.7.clone();
        // Kit reports a whole-document replacement when a composition ends. On Linux
        // cancellation takes that path too. Remember the mark until the edit arrives,
        // since Kit has already removed it by then.
        let composing = Rc::new(Cell::new(false));
        let marked = composing.clone();
        let observe = cx.observe(field, move |_, field, cx| {
            marked.set(field.read(cx).is_composing())
        });
        let edits = cx.subscribe_in(
            field,
            window,
            move |_, field, event: &input::InputEditsEvent, window, cx| {
                let mut data = history.borrow_mut();
                let Some(spelling) = data.as_mut() else {
                    return;
                };
                let Some((_, after)) = event.edits().last() else {
                    return;
                };
                if spelling.action == Some(SpellingAction::Silent)
                    || after != field.read(cx).text()
                    || !event.edits().iter().any(|(edit, _)| {
                        edit.start_byte != edit.old_end_byte || edit.start_byte != edit.new_end_byte
                    })
                {
                    return;
                }
                let previous = last.borrow();
                if composing.get() && spelling.action.is_none() && after == previous.as_ref() {
                    return;
                }
                let undo = spelling.action == Some(SpellingAction::Undo);
                if undo && after == spelling.shown.as_ref() {
                    spelling.departures = spelling.departures.saturating_sub(1);
                } else if !undo && *previous == spelling.shown {
                    spelling.departures += 1;
                }
                if spelling.action.is_none() && after == previous.as_ref() {
                    // A typed replacement can leave the display unchanged too. Kit already moved
                    // its caret. Keep that position and report only the original edit.
                    spelling.action = Some(SpellingAction::Silent);
                    let selections = field.read(cx).selections();
                    commit_spelling(field, previous.clone(), selections, window, cx);
                    let reset = history.clone();
                    cx.defer(move |_| {
                        if let Some(spelling) = reset.borrow_mut().as_mut() {
                            spelling.action = None;
                        }
                    });
                } else if spelling.action.is_none() && after == spelling.shown.as_ref() {
                    field.update(cx, |state, cx| {
                        restore_carets(state, state.selections(), window, cx)
                    });
                }
                spelling.has_history = true;
                spelling.report = true;
                reveal.pending.set(true);
            },
        );
        Subscription::join(observe, edits)
    }
}

/// A labeled text input, of whichever kind its state was made as. Its accessible role is the one Kit gives its field,
/// so the constructor takes no role: the single-line input is a text input, and the field that keeps line breaks is a
/// multi-line text input, as the old Rename field's `<textarea>` was (although Enter submits it), and so is the growing
/// box.
///
/// NOTE: Kit's `Input` takes an accessible name but no accessible description, so the hover help reaches assistive
/// technology only as the tooltip, unlike a button's. That is a gap in Kit, recorded rather than worked around.
#[derive(IntoElement)]
pub struct TextInput {
    id: SharedString,
    state: TextInputState,
    label: SharedString,
    help: HoverHelp,
    /// Who takes Up and Down instead of Kit, if anyone ([`TextInput::on_vertical`]).
    on_vertical: Option<VerticalHandler>,
    /// Who may take Up and Down before Kit, arrow by arrow ([`TextInput::on_vertical_if`]).
    on_vertical_if: Option<VerticalIfHandler>,
    /// Who takes every paste in place of Kit ([`TextInput::on_paste`]).
    on_paste: Option<PasteHandler>,
    /// Drawn in the monospace face ([`TextInput::monospace`]).
    monospace: bool,
    /// The field's height in place of Kit's ([`TextInput::height`]).
    height: Option<Pixels>,
    /// The primary command field uses a larger type size than ordinary form inputs.
    line_text_size: Option<Pixels>,
    /// A decorative icon before a one-row field's text, such as the Settings search magnifier.
    line_prefix: Option<AnyElement>,
    /// A decoration after a one-row field's text, such as the key cap on Settings search.
    line_suffix: Option<AnyElement>,
    /// The color of the text and its caret, in place of the theme's foreground ([`TextInput::ink`]).
    ink: Option<Hsla>,
    /// The color of the caret drawn as a block, if it is ([`TextInput::block_caret`]).
    block_caret: Option<Hsla>,
    /// Whether the surrounding address field owns the well and its border.
    embedded: bool,
    /// Drawn with the warning outline ([`TextInput::invalid`]).
    invalid: bool,
    /// What the sequence prefix does in this field with nothing selected, and by which platform's rule, if anything
    /// ([`TextInput::on_unselected_prefix`]).
    on_unselected_prefix: Option<(Platform, PrefixHandler)>,
    /// What Escape does in this field, if its owner wants the key ([`TextInput::on_escape`]).
    on_escape: Option<EscapeHandler>,
    /// What Ctrl+C does in this field with nothing selected, if anything ([`TextInput::on_interrupt`]).
    on_interrupt: Option<PrefixHandler>,
}

/// Kit tracks the input frame separately from its editor. A click on a decoration must send typing to the
/// same editor as a click on the text itself. The move goes through the focus coordinator like every other focus move
/// the app makes for a press: inside the open dialog or menu when one holds focus (the launcher's address field), on
/// the page otherwise.
fn line_adornment(element: AnyElement, editor: FocusHandle) -> gpui::Div {
    div()
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            focus_editor_on_press(&editor, window, cx);
        })
        .child(element)
}

/// A press on the well or its decorations belongs to the editor. The layer must not treat it as empty space.
fn focus_editor_on_press(editor: &FocusHandle, window: &mut Window, cx: &mut App) {
    window.prevent_default();
    let mark = crate::focus::Mark::take(cx);
    if crate::layers::focus_layer_open(window, cx) {
        crate::focus::focus_in_layer(editor, &mark, window, cx);
    } else {
        crate::focus::focus_control(editor, &mark, window, cx);
    }
}

/// What a field runs for a key its owner takes from Kit: the sequence prefix with nothing selected
/// ([`TextInput::on_unselected_prefix`]), and the composer's interrupt ([`TextInput::on_interrupt`]).
type PrefixHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// What a field offers Escape to, whatever it holds. It answers whether the key is its own, even if it did nothing with
/// it ([`TextInput::on_escape`]).
type EscapeHandler = Rc<dyn Fn(&mut Window, &mut App) -> bool>;

/// What a field hands Up and Down to ([`TextInput::on_vertical`]).
type VerticalHandler = Rc<dyn Fn(Vertical, &mut Window, &mut App)>;

/// What a field offers Up and Down to first, which answers whether it took the arrow ([`TextInput::on_vertical_if`]).
type VerticalIfHandler = Rc<dyn Fn(Vertical, &mut Window, &mut App) -> bool>;

/// What a field hands every paste to, with where it lands ([`TextInput::on_paste`]).
type PasteHandler = Rc<dyn Fn(PasteTarget, &mut Window, &mut App)>;

/// Which arrow a field handed to its owner ([`TextInput::on_vertical`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vertical {
    Up,
    Down,
}

/// One of the Mac app's Edit menu commands (Undo, Redo, Cut, Copy, Paste, Select All, as the old app's Edit menu had
/// them), each with the action the menu dispatches for it to whatever holds focus.
///
/// Undo, Redo and Cut dispatch Kit's own text-field actions, so only a focused text field handles them. Copy, Paste and
/// Select All dispatch the terminal's actions ([`actions::CopyTerminalSelection`], [`actions::Paste`],
/// [`actions::SelectAllInTerminal`]), so they act on a focused terminal as its Cmd+C, Cmd+V and Cmd+A do, and every
/// [`TextInput`] handles those three too, by handing Kit's own Copy, Paste or Select All to its field. Either way the
/// item does what the focused element's keys do. GPUI enables a menu item only while something on the focused
/// element's path handles its action: a focused editable field enables all six, a read-only one Copy and Select
/// All (also Paste with [`TextInput::on_paste`] for attachment refusals), a focused terminal Copy, Paste and
/// Select All, and elsewhere only what the focused view handles
/// itself (Settings, Host settings and a direct agent's surface take Copy).
///
/// Beside each item the menu shows its action's first binding with no context, or failing that its first binding of
/// all. The terminal's three actions have no context-free binding, so on a Mac each shows that fallback, its single row
/// of [`actions::TERMINAL_KEYS`] (⌘C, ⌘V, ⌘A); a test pins those rows. This is the one way
/// Kit's editing actions leave this module, boxed, so the menu never names a Kit type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditCommand {
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    SelectAll,
}

impl EditCommand {
    /// The action the Edit menu dispatches for this command, which a focused text field handles for every command and
    /// a focused terminal for Copy, Paste and Select All.
    pub fn action(self) -> Box<dyn gpui::Action> {
        match self {
            Self::Undo => Box::new(input::Undo),
            Self::Redo => Box::new(input::Redo),
            Self::Cut => Box::new(input::Cut),
            Self::Copy => Box::new(actions::CopyTerminalSelection),
            Self::Paste => Box::new(actions::Paste),
            Self::SelectAll => Box::new(actions::SelectAllInTerminal),
        }
    }
}

impl TextInput {
    /// Give single-line fields and text areas the same Control-key editing on macOS and Linux. Register after
    /// Kit's defaults so Ctrl+A moves to the start of a line on Linux too. Binding to Kit's input context keeps
    /// the keys with the shell or agent when the terminal has focus. Vertical moves also reach `on_vertical`.
    pub(crate) fn control_key_bindings() -> [KeyBinding; 9] {
        let field = Some(actions::TEXT_INPUT_CONTEXT);
        [
            KeyBinding::new("ctrl-f", MoveTextCaretRight, field),
            KeyBinding::new("ctrl-b", input::MoveLeft, field),
            KeyBinding::new("ctrl-n", input::MoveDown, field),
            KeyBinding::new("ctrl-p", input::MoveUp, field),
            KeyBinding::new("ctrl-a", input::MoveHome, field),
            KeyBinding::new("ctrl-e", input::MoveEnd, field),
            KeyBinding::new("ctrl-d", input::Delete, field),
            KeyBinding::new("ctrl-h", input::Backspace, field),
            KeyBinding::new("ctrl-k", input::DeleteToEndOfLine, field),
        ]
    }

    /// An input showing `state`. `label` is its accessible name; `help` its hover help.
    pub fn new(
        id: impl Into<SharedString>,
        state: &TextInputState,
        label: impl Into<SharedString>,
        help: HoverHelp,
    ) -> Self {
        TextInput {
            id: id.into(),
            state: state.clone(),
            label: label.into(),
            help,
            on_vertical: None,
            on_vertical_if: None,
            on_paste: None,
            monospace: false,
            height: None,
            line_text_size: None,
            line_prefix: None,
            line_suffix: None,
            ink: None,
            block_caret: None,
            embedded: false,
            invalid: false,
            on_unselected_prefix: None,
            on_escape: None,
            on_interrupt: None,
        }
    }

    /// Place a decoration before a one-row field's text, outside the caret area.
    pub(crate) fn line_prefix(mut self, prefix: impl IntoElement) -> Self {
        self.line_prefix = Some(prefix.into_any_element());
        self
    }

    /// Place a decoration after a one-row field's text. Its width stays reserved while the text scrolls.
    pub(crate) fn line_suffix(mut self, suffix: impl IntoElement) -> Self {
        self.line_suffix = Some(suffix.into_any_element());
        self
    }

    /// Draw the text in the monospace face, as the old launcher drew its paths, model ids, wrapper prefix and command
    /// lines (`var(--font-mono)`, JetBrains Mono, which the app bundles for the terminal). The single-line field and
    /// the growing box take it (Settings' post-clone command is a growing box of shell text, the old
    /// `.checkout-post-clone-field textarea`); the field that keeps line breaks ignores it, since no such field has
    /// needed it.
    pub fn monospace(mut self) -> Self {
        self.monospace = true;
        self
    }

    /// Make the field `height` tall in place of Kit's 32 pixels, its text centered in it, for a form whose old fields
    /// had a height of their own. The single-line input and decorated one-row textarea take it.
    pub fn height(mut self, height: Pixels) -> Self {
        self.height = Some(height);
        self
    }

    /// Let a prominently placed one-row field set its type size while ordinary inputs keep the shared form size.
    pub(crate) fn line_text_size(mut self, text_size: Pixels) -> Self {
        self.line_text_size = Some(text_size);
        self
    }

    /// Draw the text and its caret in `ink` instead of the theme's foreground, for a field on a surface that does not
    /// follow the theme: the prompt editor stands on the terminal's background, which stays dark in Light appearance, where the
    /// theme's foreground is close to unreadable. It has to be said here because a field does not take the color of the
    /// text around it. Kit sets the foreground on every field itself.
    ///
    /// The caret takes the same color, and a placeholder the dimmed one of dark chrome ([`ink_caret`]). A single-line
    /// field, which has a fill of its own, takes the dark one. The selection keeps the theme's, a wash that reads on
    /// either ground.
    pub(crate) fn ink(mut self, ink: Hsla) -> Self {
        self.ink = Some(ink);
        self
    }

    /// Draw the caret as a steady block in `color`, shaped like the one in Farhelm's wordmark, instead of Kit's
    /// blinking stroke. Solid at the end of a line, it is translucent over a character, which stays readable, but for
    /// a solid left edge.
    ///
    /// This is for the prompt editor of the Farhelm interface: a field made with [`TextInputState::new_composer`] and
    /// given an [`TextInput::ink`]. No other kind of field draws a block. It changes only what is drawn. With no focus,
    /// with text selected or while an input method composes there is no block, and what Kit shows then is untouched.
    ///
    /// NOTE: Kit's stroke remains under the block and blinks there unseen. It is what shows if the block's place can't
    /// be told ([`BlockCaret::of`]).
    pub(crate) fn block_caret(mut self, color: Hsla) -> Self {
        self.block_caret = Some(color);
        self
    }

    /// Put a single-line input inside a larger field, which supplies its border, focus and warning treatment.
    pub(crate) fn embedded(mut self) -> Self {
        self.embedded = true;
        self
    }

    /// Draw the field with a 1-pixel border in `--warn` while `invalid`: a value the feature has checked and found
    /// wrong, which a line beside the field explains (the old `input[aria-invalid="true"]` outline, as on the launcher's
    /// folder after its check). It replaces the focus ring while set, as the old outline did, so the mark stays while
    /// the user is in the field. Only the single-line field takes it; the others ignore it. It is a look, not a refusal: the field stays
    /// editable and the feature decides what the value blocks.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Run `handler` instead of the field's own handling when the sequence prefix is pressed in the field with nothing
    /// selected, and stop the key there (the module docs, "The sequence prefix"); with a selection the field keeps the
    /// chord. A held repeat with nothing selected is stopped too, but does not run `handler`, so one hold runs it at
    /// most once. For the session launcher's fields only, whose prefix begins a sequence: every other field keeps it.
    pub fn on_unselected_prefix(self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_unselected_prefix_on(THIS_PLATFORM, handler)
    }

    /// [`TextInput::on_unselected_prefix`] by `platform`'s rule rather than this build's, so that both platforms' rules
    /// can be tested on either: on a Mac Kit's Cut action, on Linux the prefix chord's key-down.
    pub(crate) fn on_unselected_prefix_on(
        mut self,
        platform: Platform,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_unselected_prefix = Some((platform, Rc::new(handler)));
        self
    }

    /// Offer Escape to `handler`, whatever text the field holds (the module docs, "The composer"): a press it claims by
    /// answering `true` stops there (even one it acts on by doing nothing, such as a stale take-back), and one it
    /// answers `false` for goes on as if nothing had looked. For a composer whose Escape takes back or stops what its
    /// owner is doing (an agent's queued prompt or turn), and should leave the key to the window when there is nothing
    /// to stop. It runs for a held repeat too, which it has to tell apart ([`crate::focus::key_held`]). An input method
    /// composing in the field keeps the key.
    pub(crate) fn on_escape(
        mut self,
        handler: impl Fn(&mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        self.on_escape = Some(Rc::new(handler));
        self
    }

    /// Run `handler` when Ctrl+C is pressed with nothing selected, and stop the key there (the module docs, "The
    /// composer"); with a selection, Ctrl+C keeps copying where Kit binds it to Copy (Linux). For a composer whose
    /// Ctrl+C is the terminal's interrupt: its owner decides between clearing the draft and cancelling a turn. Once
    /// per press: a held repeat is stopped without running it.
    pub(crate) fn on_interrupt(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_interrupt = Some(Rc::new(handler));
        self
    }

    /// Offer Up and Down to `handler` before Kit moves the caret (the module docs, "The composer"): an arrow it answers
    /// `true` for stops there, and one it answers `false` for goes on to Kit as if nothing had looked. For a
    /// multi-line composer whose owner takes the arrows only in some states (while browsing history or while a
    /// question waits), unlike [`TextInput::on_vertical`], which takes every arrow.
    pub(crate) fn on_vertical_if(
        mut self,
        handler: impl Fn(Vertical, &mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        self.on_vertical_if = Some(Rc::new(handler));
        self
    }

    /// Hand every paste into this field to `handler` instead of Kit (the module docs, "The composer"): Cmd+V or Ctrl+V,
    /// and the Edit menu's Paste. Kit does not see the user's paste, and the field itself reads no clipboard. The owner
    /// reads the clipboard itself, asynchronously, and hands any text it leaves to the field back to Kit's Paste
    /// through the [`PasteTarget`] it is handed, which drops the paste if the user has moved on by the time the
    /// clipboard arrives (R-5W6NH). Kit's Paste then reads the clipboard again for that text
    /// ([`PasteTarget::paste_via_kit`]). A read-only field still asks the handler so it can explain a refused
    /// attachment. Its paste target cannot insert text, even if the field becomes editable during the read.
    ///
    /// The field cannot read for its owner: Kit's synchronous read sees nothing of another program's clipboard on
    /// Wayland, and on macOS it reads text first, so a screenshot that comes with a text label reads as the label. Only
    /// the payload read the owner makes (`App::read_from_clipboard_payload_async`, which an attached terminal's paste
    /// uses too) offers files and images first everywhere (R-ZT4FW, R-6KW0W, R-4YZ96).
    pub(crate) fn on_paste(
        mut self,
        handler: impl Fn(PasteTarget, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_paste = Some(Rc::new(handler));
        self
    }

    /// Hand Up and Down to `handler` instead of letting Kit take them (the module docs, "Up and Down"). Every press and
    /// held repeat reaches it, and none moves the caret or reaches anything else, so the field keeps its text, caret
    /// and focus while its owner moves a selection beside it.
    ///
    /// For single-line fields ([`TextInputState::new`]) only: on a field that keeps line breaks it would take Up and
    /// Down away from moving between its lines.
    pub fn on_vertical(
        mut self,
        handler: impl Fn(Vertical, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_vertical = Some(Rc::new(handler));
        self
    }
}

/// Send Kit's `action` to the field behind `handle`, for an Edit menu command that reached the field's wrapper as the
/// terminal's action ([`EditCommand`]), and end that command there. The stop is explicit because GPUI starts the nested
/// dispatch with propagation on, so the outer command would otherwise go on up past the field whenever nothing in the
/// nested one stopped it.
fn hand_to_field(
    handle: &FocusHandle,
    action: &dyn gpui::Action,
    window: &mut Window,
    cx: &mut App,
) {
    handle.dispatch_action(action, window, cx);
    cx.stop_propagation();
}

/// The capture handler runs before Kit has queued the edit. Queue the mark first and clear it
/// one round later, after Kit's effects, including when an empty undo stack emits nothing.
fn during_kit_edit(cx: &mut App, mark: impl Fn(bool) + 'static) {
    cx.defer(move |cx| {
        mark(true);
        cx.defer(move |_| mark(false));
    });
}

/// A spelling can be loaded again between actions. Only the current Kit edit
/// gets to interpret a return to the loaded text as Undo.
fn capture_spelling_action(
    history: &Rc<RefCell<Option<Spelling>>>,
    action: SpellingAction,
    cx: &mut App,
) {
    let history = history.clone();
    during_kit_edit(cx, move |active| {
        if let Some(spelling) = history.borrow_mut().as_mut() {
            spelling.action = active.then_some(action);
        }
    });
}

/// Place the carets and break typing coalescing. On a single line, Kit's selection setter
/// schedules a horizontal scroll based on the old layout, overriding the next paint's caret
/// reveal. An empty replacement places that caret without scrolling or adding an undo entry.
/// The empty range also lets the edit subscriber ignore the resulting notification.
fn restore_carets<M: input::InputModeKind>(
    state: &mut gpui_base::input::InputBaseState<M>,
    selections: Vec<(std::ops::Range<usize>, bool)>,
    window: &mut Window,
    cx: &mut Context<gpui_base::input::InputBaseState<M>>,
) {
    if M::MULTI_LINE {
        state.set_selections(selections, cx);
    } else {
        use input::RopeExt as _;
        let at = state.text().offset_to_offset_utf16(selections[0].0.end);
        state.replace_text_in_range(Some(at..at), "", window, cx);
    }
}

/// A paste owns one Kit transaction including all cursor positions. Kit drops a replacement
/// whose bytes didn't change. In that case insert one extra copy of the first character, then
/// replace the whole field. Rewriting the same span twice would let Kit discard the group
/// as a no-op too. Both edits stay inside the group. Neither the owner nor the next
/// frame sees the extra copy, including during Undo and Redo.
fn commit_spelling<M: input::InputModeKind>(
    field: &Entity<gpui_base::input::InputBaseState<M>>,
    text: SharedString,
    selections: Vec<(std::ops::Range<usize>, bool)>,
    window: &mut Window,
    cx: &mut App,
) {
    field.update(cx, |state, cx| {
        state.begin_undo_group();
        if state.text() == text.as_ref()
            && let Some(first) = text.chars().next()
        {
            state.insert(first.to_string(), window, cx);
        }
        // replace_all resets both scroll axes. Replace the explicit UTF-16 range instead,
        // even if an input method has a marked range of its own.
        state.replace_text_in_range(Some(0..state.text().len_utf16()), &text, window, cx);
        if state.selections() != selections {
            restore_carets(state, selections, window, cx);
        }
        state.end_undo_group();
    });
}

/// Match Kit's distribution in document order, with the active selection first again on return.
/// Spelling only what came from the clipboard would miss a selector beside the replacement.
fn paste_spelled<M: input::InputModeKind>(
    field: &Entity<gpui_base::input::InputBaseState<M>>,
    history: &Rc<RefCell<Option<Spelling>>>,
    text: &str,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    let Some(multiline) = history.borrow().as_ref().map(|s| s.multiline) else {
        return false;
    };
    if text.is_empty() {
        return true;
    }
    let before = field.read(cx).value();
    let mut selections = field.read(cx).selections();
    let active = selections[0].0.start;
    selections.sort_by_key(|(range, _)| range.start);
    let lines = if multiline {
        plain_line_breaks(text)
    } else {
        plain_line_breaks(text).replace('\n', " ").replace('\t', "")
    };
    let mut pieces = lines.split_terminator('\n');
    let distribute = selections.len() > 1 && pieces.clone().count() == selections.len();
    let mut combined = String::new();
    let mut carets = Vec::with_capacity(selections.len());
    let mut offset = 0;
    let mut primary = 0;
    for (i, (range, _)) in selections.iter().enumerate() {
        if range.start == active {
            primary = i;
        }
        combined.push_str(&before[offset..range.start]);
        combined.push_str(if distribute {
            pieces.next().unwrap_or_default()
        } else {
            &lines
        });
        carets.push(combined.len());
        offset = range.end;
    }
    combined.push_str(&before[offset..]);
    if combined == *before && selections.iter().all(|(range, _)| range.is_empty()) {
        return true;
    }
    let shown = super::spelling::spell_paste(&combined, multiline, &mut carets);
    // Leave a normal paste to Kit and the line-ending hooks whenever its edit would
    // produce exactly this spelling. The count after converting lone CRs can differ
    // from the count Kit uses for distributing lines.
    if shown == combined && combined != *before && !(selections.len() > 1 && text.contains('\r')) {
        return false;
    }
    carets[..=primary].rotate_right(1);
    let selections = carets.into_iter().map(|at| (at..at, false)).collect();
    capture_spelling_action(history, SpellingAction::Forward, cx);
    commit_spelling(field, shown.into(), selections, window, cx);
    true
}

/// Paste `copied` into a one-line field without the line end it was copied with. Outside [`paste_spelled`], a
/// clipboard that does not end in a line break is left to Kit, as is one that holds nothing else.
///
/// Kit would turn that line end into a trailing space (the module docs, "Line breaks"). Only the end is touched: Kit
/// joins the lines inside the text with spaces, so those are given to it the same way here, and a space the text really
/// ends with stays.
///
/// `read_only` is the field's current flag. A save can set it before the next frame tells Kit, and Kit's `replace`
/// writes into a read-only field, so a paste in that gap is dropped here.
fn paste_without_line_end(
    input: &Entity<InputState>,
    history: &Rc<RefCell<Option<Spelling>>>,
    read_only: bool,
    copied: &gpui::ClipboardItem,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    if read_only {
        return true;
    }
    let Some(text) = copied.text() else {
        return false;
    };
    let trimmed = text.trim_end_matches(['\r', '\n']);
    let value = if trimmed.is_empty() { &text } else { trimmed };
    if paste_spelled(input, history, value, window, cx) {
        return true;
    }
    if value.len() == text.len() {
        return false;
    }
    let value = value.replace("\r\n", " ").replace(['\r', '\n'], " ");
    input.update(cx, |input, cx| input.replace(value, window, cx));
    true
}

/// `text` with each Windows line ending and each lone carriage return as a plain line break.
fn plain_line_breaks(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

/// Paste `copied` into a growing box with plain line breaks (R-5W6NH). Outside [`paste_spelled`], a clipboard
/// without a carriage return is left to Kit. So is one with a line for each of several cursors since Kit strips
/// their carriage returns itself. `read_only` is as for [`paste_without_line_end`].
fn paste_with_plain_line_breaks(
    area: &Entity<TextareaState>,
    history: &Rc<RefCell<Option<Spelling>>>,
    read_only: bool,
    copied: &gpui::ClipboardItem,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    if read_only {
        return true;
    }
    let Some(text) = copied.text() else {
        return false;
    };
    if paste_spelled(area, history, &text, window, cx) {
        return true;
    }
    if !text.contains('\r') {
        return false;
    }
    let cursors = area.read(cx).selections().len();
    if cursors > 1 && text.split_terminator('\n').count() == cursors {
        return false;
    }
    area.update(cx, |area, cx| {
        area.replace(plain_line_breaks(&text), window, cx)
    });
    true
}

/// Turn the carriage returns that a change brought into a growing box into plain line breaks, with the caret after the
/// text it was behind: for text that reached the box past [`paste_with_plain_line_breaks`] (the module docs, "The
/// growing box"). Kit's `set_value` reports no change, so this can't call itself.
fn make_line_breaks_plain(area: &Entity<TextareaState>, window: &mut Window, cx: &mut App) {
    let (text, caret) = {
        let area = area.read(cx);
        (area.value(), area.selected_range().end)
    };
    if !text.contains('\r') {
        return;
    }
    let caret = plain_line_breaks(&text[..caret]).len();
    area.update(cx, |area, cx| {
        area.set_value(plain_line_breaks(&text), window, cx);
        area.set_selected_range(caret..caret, cx);
    });
}

impl RenderOnce for TextInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = theme::palette(cx);
        // Not described: the wrapper is not the input's accessible node, and Kit's input takes no description.
        let wrapper = div().id(ElementId::Name(self.id.clone())).w_full();
        // Kit tracks the input's focus itself; the coordinator only records where it is drawn, so a field can take over
        // focus when the control beside it disappears.
        let handle = self.state.focus_handle(cx);
        // Consume the edit even if focus has left. Later draws (including a manual scroll) must leave the panel
        // alone. Defer from this render so Kit and the surrounding regions have both laid out the edited text
        // and a scroll can request a redraw outside prepaint.
        if self.state.7.pending.take() {
            self.state.reveal_after_layout(window, cx);
        }
        let wrapper = crate::focus::record_position(wrapper, &handle);
        let wrapper = super::with_hover_help(
            wrapper,
            &self.id,
            &self.help,
            false,
            Some(&handle),
            window,
            cx,
        );
        // Whether the Enter is held, for its submission (the module docs, "A held Enter"). In the capture phase, so the
        // field's own listeners cannot stop the key-down before it is recorded.
        let (held, unheld) = (self.state.3.clone(), self.state.3.clone());
        let wrapper = wrapper.capture_key_down(move |event, _, _| {
            if event.keystroke.key == "enter" {
                held.set(Some(event.is_held));
            }
        });
        // R-54J4H can leave any field, even a dialog's. Only the focused field is on the dispatch
        // path, so it can protect its composition without the main view tracking every editor.
        let state = self.state.clone();
        let wrapper = wrapper.capture_action(move |_: &actions::FocusApprovalCard, window, cx| {
            if state.is_composing(window, cx) {
                cx.stop_propagation();
            }
        });
        // An armed sequence takes the keys the focused launcher field would otherwise get.
        let state = self.state.clone();
        let wrapper = wrapper.capture_action(move |_: &actions::DiscardComposition, window, cx| {
            state.discard_composition(window, cx);
        });
        let state = self.state.clone();
        let wrapper = wrapper.capture_action(move |_: &actions::UnselectFieldText, window, cx| {
            state.unselect(window, cx);
        });
        // The Edit menu's Copy, Paste and Select All dispatch the terminal's actions ([`EditCommand`]), which Kit's
        // field does not handle, so they bubble up to here and go back down to the field as Kit's own. The menu then
        // does in a field what Cmd+C, Cmd+V and Cmd+A do. Keep Paste enabled only while Kit or the owner handles it.
        let (copy, paste, select_all) = (handle.clone(), handle.clone(), handle.clone());
        let caret = handle.clone();
        let wrapper = wrapper
            // Kit lets MoveRight bubble at the end. Ctrl+F there would fall through to Settings search on Linux.
            .on_action(move |_: &MoveTextCaretRight, window, cx| {
                hand_to_field(&caret, &input::MoveRight, window, cx)
            })
            .on_action(move |_: &actions::CopyTerminalSelection, window, cx| {
                hand_to_field(&copy, &input::Copy, window, cx)
            })
            .on_action(move |_: &actions::SelectAllInTerminal, window, cx| {
                hand_to_field(&select_all, &input::SelectAll, window, cx)
            })
            .when(!self.state.2.get() || self.on_paste.is_some(), |wrapper| {
                wrapper.on_action(move |_: &actions::Paste, window, cx| {
                    hand_to_field(&paste, &input::Paste, window, cx)
                })
            });
        // Kit's Copy and Cut write the clipboard with no Farhelm call site, so they are counted here, on their way down
        // to the field, and go on to Kit (the module docs, "Copy and Cut are clipboard writes"). Cut is caught only while
        // the field is editable, when Kit handles it, so that a read-only field gains no Cut for the Edit menu to offer.
        let (copying, cutting) = (self.state.clone(), self.state.clone());
        let wrapper = wrapper
            .capture_action(move |_: &input::Copy, _, cx| {
                if copying.copies(cx) {
                    super::note_clipboard_write(cx);
                }
            })
            .when(!self.state.2.get(), |wrapper| {
                wrapper.capture_action(move |_: &Cut, _, cx| {
                    if cutting.copies(cx) {
                        super::note_clipboard_write(cx);
                    }
                })
            });
        // The sequence prefix with nothing selected (the module docs, "The sequence prefix"). On a Mac it is Kit's
        // Cut, caught in the capture phase, on its way down to the field, so Kit's own Cut handler never sees one taken
        // here. A held repeat is taken and dropped, as the composer's keys below do: the press it repeats may have cut
        // the selection that is now gone.
        // On Linux it is a key-down listener, because the do-nothing binding for that chord in Kit's text-field context
        // (`actions.rs`, `TEXT_FIELD_KEYS`) hides the app's binding, so no action arrives, while key listeners still
        // see the key.
        let wrapper = match self.on_unselected_prefix {
            Some((Platform::Mac, handler)) => {
                let state = self.state.clone();
                wrapper.capture_action(move |_: &Cut, window, cx| {
                    if state.selection_empty(cx) {
                        cx.stop_propagation();
                        if !crate::focus::key_held(cx) {
                            handler(window, cx);
                        }
                    }
                })
            }
            Some((Platform::Linux, handler)) => {
                let state = self.state.clone();
                let chord = Keystroke::parse(crate::actions::SEQUENCE_PREFIX_LINUX)
                    .map(KeybindingKeystroke::from_keystroke)
                    .ok();
                wrapper.capture_key_down(move |event, window, cx| {
                    let pressed = chord
                        .as_ref()
                        .is_some_and(|chord| event.keystroke.should_match(chord));
                    if pressed && state.selection_empty(cx) {
                        cx.stop_propagation();
                        if !event.is_held {
                            handler(window, cx);
                        }
                    }
                })
            }
            None => wrapper,
        };
        // The composer's two keys (the module docs, "The composer"), caught on their way down to the field. An Escape
        // the owner does not claim is left to go on, so the window's Dismiss still sees it (R-X7RG1, R-MJM9P).
        let wrapper = match self.on_escape {
            Some(handler) => {
                let state = self.state.clone();
                wrapper.capture_action(move |_: &input::Escape, window, cx| {
                    if !state.is_composing(window, cx) && handler(window, cx) {
                        cx.stop_propagation();
                    }
                })
            }
            None => wrapper,
        };
        let wrapper = match self.on_interrupt {
            Some(handler) => {
                let state = self.state.clone();
                let chord = Keystroke::parse("ctrl-c")
                    .map(KeybindingKeystroke::from_keystroke)
                    .ok();
                wrapper.capture_key_down(move |event, window, cx| {
                    let pressed = chord
                        .as_ref()
                        .is_some_and(|chord| event.keystroke.should_match(chord));
                    if pressed && state.selection_empty(cx) {
                        cx.stop_propagation();
                        if !event.is_held {
                            handler(window, cx);
                        }
                    }
                })
            }
            None => wrapper,
        };
        // Caught on the way down, in the capture phase, because Kit's own handler on the field consumes both actions
        // and stops them there (the module docs, "Up and Down").
        let wrapper = match self.on_vertical {
            Some(up) => {
                let down = up.clone();
                wrapper
                    .capture_action(move |_: &MoveUp, window, cx| {
                        cx.stop_propagation();
                        up(Vertical::Up, window, cx);
                    })
                    .capture_action(move |_: &MoveDown, window, cx| {
                        cx.stop_propagation();
                        down(Vertical::Down, window, cx);
                    })
            }
            None => wrapper,
        };
        let wrapper = match self.on_vertical_if {
            Some(up) => {
                let down = up.clone();
                wrapper
                    .capture_action(move |_: &MoveUp, window, cx| {
                        if up(Vertical::Up, window, cx) {
                            cx.stop_propagation();
                        }
                    })
                    .capture_action(move |_: &MoveDown, window, cx| {
                        if down(Vertical::Down, window, cx) {
                            cx.stop_propagation();
                        }
                    })
            }
            None => wrapper,
        };
        // Caught on the way down and stopped, so Kit's own Paste handler on the field does not read the clipboard;
        // Kit's Paste is what both the field's key and the Edit menu's Paste (handed on above) dispatch. The
        // one exception is the Paste the owner hands back with text it left to the field, armed for the revision
        // it was handed back at ([`PasteTarget::paste_via_kit`]). That one goes on to
        // Kit and disarms the bypass. A Paste that finds it unarmed, or armed for another revision, is caught as usual
        // and leaves it alone, so `paste_via_kit` never reports a paste Kit did not get; it clears the bypass itself
        // once its dispatch returns.
        let wrapper = match self.on_paste {
            Some(handler) => {
                let state = self.state.clone();
                wrapper.capture_action(move |_: &input::Paste, window, cx| {
                    if state.6.get() == Some(state.5.get()) {
                        state.6.set(None);
                        return;
                    }
                    cx.stop_propagation();
                    handler(state.paste_target(cx), window, cx);
                })
            }
            None => wrapper,
        };
        let wrapper = match self.ink {
            Some(ink) => wrapper.child(ink_caret(self.state.0.clone(), ink, self.block_caret)),
            None => wrapper,
        };
        let wrapper = wrapper.when(matches!(&self.state.0, Field::Composer(_)), |wrapper| {
            let undo = self.state.10.clone();
            wrapper.capture_action(move |_: &input::Undo, _, cx| {
                let undo = undo.clone();
                during_kit_edit(cx, move |active| undo.set(active));
            })
        });
        let wrapper = wrapper.when(
            self.state.9.borrow().is_some() && !self.state.2.get(),
            |wrapper| {
                let undo = self.state.9.clone();
                let redo = self.state.9.clone();
                wrapper
                    .capture_action(move |_: &input::Undo, _, cx| {
                        capture_spelling_action(&undo, SpellingAction::Undo, cx)
                    })
                    .capture_action(move |_: &input::Redo, _, cx| {
                        capture_spelling_action(&redo, SpellingAction::Forward, cx)
                    })
            },
        );
        // Kit fills a dark-mode input with its border color at 30%, not the old stylesheet's recessed `--well`, and
        // rounds it at its general radius; these override that with the old input's fill, corner and type size. Kit's
        // padding and height stay (a few pixels taller than the old 4-by-8 padding). Kit sizes its text area from its
        // line height and padding instead of the single-line input's fixed height; with the old Rename field's line
        // height it is 35 pixels high, as that field was (`metrics::RENAME_LINE_HEIGHT`).
        match self.state.0 {
            Field::Line(input) => wrapper.child(
                Input::new(&input)
                    .on_paste({
                        let (input, read_only) = (input.clone(), self.state.2.clone());
                        let history = self.state.9.clone();
                        move |copied, window, cx| {
                            paste_without_line_end(
                                &input,
                                &history,
                                read_only.get(),
                                copied,
                                window,
                                cx,
                            )
                        }
                    })
                    .readonly(self.state.2.get())
                    .aria_label(self.label)
                    // An ink is for a ground that stays dark, and Kit applies this fill even to an embedded field.
                    .bg(theme::color(if self.ink.is_some() {
                        theme::DARK.well
                    } else {
                        palette.well
                    }))
                    .rounded(metrics::RADIUS_SM)
                    .text_size(self.line_text_size.unwrap_or(metrics::TEXT_MD))
                    .when_some(self.ink, Styled::text_color)
                    .when_some(self.line_prefix, |input, prefix| {
                        input.prefix(line_adornment(prefix, handle.clone()))
                    })
                    .when_some(self.line_suffix, |input, suffix| {
                        input.suffix(line_adornment(suffix, handle))
                    })
                    .when(self.embedded, |input| input.appearance(false))
                    .when(self.monospace, |input| {
                        input.font_family(crate::assets::TERMINAL_FONT)
                    })
                    // Kit's focused style recolors the border with its focus ring, which would hide the mark exactly
                    // while the user is still in the field; the old warning outline won over focus, so the ring goes.
                    .when(self.invalid, |input| {
                        input
                            .border_color(theme::color(palette.warn))
                            .focus_bordered(false)
                    })
                    // Kit centers its text in whatever height the field gets, and a refinement replaces Kit's own
                    // height. Called through `Styled` on purpose: Kit's `Input` has an inherent `h` of its own, for
                    // multi-line fields only, which a single-line field ignores.
                    .when_some(self.height, Styled::h),
            ),
            Field::Row(area) => {
                let input = Textarea::new(&area)
                    .readonly(self.state.2.get())
                    .aria_label(self.label)
                    .text_size(self.line_text_size.unwrap_or(metrics::TEXT_MD))
                    .when_some(self.ink, Styled::text_color)
                    .line_height(metrics::RENAME_LINE_HEIGHT);
                let input = if self.line_prefix.is_some() || self.line_suffix.is_some() {
                    // Kit's Textarea does not expose the input's adornment slots. Put them in one well around
                    // the existing editor so it still receives the original pasted value and owns its focus.
                    let editor = handle.clone();
                    let focused = editor.is_focused(window);
                    div()
                        .flex()
                        .items_center()
                        .gap(gpui::px(2.))
                        .px(gpui::px(10.))
                        .when_some(self.height, Styled::h)
                        .bg(theme::color(palette.well))
                        .rounded(metrics::RADIUS_SM)
                        .border_1()
                        .border_color(theme::color(if focused {
                            palette.accent
                        } else {
                            palette.border
                        }))
                        .when(focused, |field| field.focus_ring_style(window, cx))
                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            // This runs after the editor's own handler, which owns caret placement.
                            if editor.is_focused(window) {
                                window.prevent_default();
                            } else {
                                focus_editor_on_press(&editor, window, cx);
                            }
                        })
                        .children(
                            self.line_prefix
                                .map(|prefix| line_adornment(prefix, handle.clone()).flex_none()),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                // Kit keeps 4px of internal editor padding at this size. The wrapper's 2px
                                // gap joins it to the tile at the command field's usual spacing.
                                .child(
                                    input
                                        .with_size(Size::XSmall)
                                        .appearance(false)
                                        .bordered(false),
                                ),
                        )
                        .children(
                            self.line_suffix
                                .map(|suffix| line_adornment(suffix, handle.clone()).flex_none()),
                        )
                        .into_any_element()
                } else {
                    input
                        .bg(theme::color(palette.well))
                        .rounded(metrics::RADIUS_SM)
                        .into_any_element()
                };
                wrapper
                    // Kit's text area breaks the line on Shift+Enter even when Enter submits. Caught on the way down,
                    // before Kit's own handler on the field sees it, it is sent on as a plain Enter, which Kit submits.
                    .capture_action(move |action: &Enter, window, cx| {
                        if action.shift {
                            // Stopped at the action, so no key-down is recorded: reported as not held, rather than as
                            // whatever an earlier Enter left (the module docs, "A held Enter").
                            unheld.set(None);
                            let plain = Enter {
                                secondary: action.secondary,
                                shift: false,
                            };
                            handle.dispatch_action(&plain, window, cx);
                            cx.stop_propagation();
                        }
                    })
                    // Kit submits Enter and lets the key go on, as its single-line field does, and GPUI then types the
                    // key's character, a line feed where the platform gives Enter one (the simulated test platform
                    // does), which this field would keep. Stopping every Enter here, after the field's own handling,
                    // keeps typing from making a line break whatever the modifiers.
                    .on_key_down(|event, _, cx| {
                        if event.keystroke.key == "enter" {
                            cx.stop_propagation();
                        }
                    })
                    .child(input)
            }
            // The prompt sits directly on the terminal background, so it needs no well or border of its own.
            // Turning off Kit's appearance leaves padding inside the editor. XSmall has no vertical padding.
            // Let its left padding sit in the prompt gutter so the text starts exactly where the gutter ends.
            // Kit also sets its own line height, so give the editor the one that the elbow beside it is placed by.
            Field::Composer(area) => wrapper
                .ml(-Size::XSmall.input_px())
                // As for the field that keeps line breaks: plain Enter is Kit's submission, which lets the key go on, and
                // its typed line feed must not reach the box. Shift+Enter's line break is Kit's own action, which stops
                // the key itself.
                .on_key_down(|event, _, cx| {
                    if event.keystroke.key == "enter" {
                        cx.stop_propagation();
                    }
                })
                .child(
                    Textarea::new(&area)
                        .readonly(self.state.2.get())
                        .aria_label(self.label)
                        .appearance(false)
                        .bordered(false)
                        .with_size(Size::XSmall)
                        .line_height(window.line_height())
                        .text_size(self.line_text_size.unwrap_or(metrics::TEXT_MD))
                        .when_some(self.ink, Styled::text_color)
                        .when(self.monospace, |area| {
                            area.font_family(crate::assets::TERMINAL_FONT)
                        }),
                )
                .children(self.block_caret.map(|color| block_caret(area, color))),
            // The old multi-line boxes' look (`.templates-field textarea`: the well, the small radius, 13-pixel text at
            // a line height of 1.45); Kit sizes the box from its rows and that line height. Each old box had its own
            // padding and minimum height (the launcher's first message: 8 by 12 pixels, at least 80 high); this kind
            // has one look, and a consumer that needs its box's own adds a builder for it.
            Field::Area(area) => wrapper.child(
                Textarea::new(&area)
                    .on_paste({
                        let (area, read_only) = (area.clone(), self.state.2.clone());
                        let history = self.state.9.clone();
                        move |copied, window, cx| {
                            paste_with_plain_line_breaks(
                                &area,
                                &history,
                                read_only.get(),
                                copied,
                                window,
                                cx,
                            )
                        }
                    })
                    .readonly(self.state.2.get())
                    .aria_label(self.label)
                    .bg(theme::color(palette.well))
                    .rounded(metrics::RADIUS_SM)
                    .text_size(metrics::TEXT_MD)
                    .line_height(metrics::GROWING_LINE_HEIGHT)
                    .when_some(self.ink, Styled::text_color)
                    .when(self.monospace, |area| {
                        area.font_family(crate::assets::TERMINAL_FONT)
                    }),
            ),
        }
    }
}
