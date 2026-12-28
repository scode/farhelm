//! How the launcher's text fields show a value holding characters that change how text reads (a direction override, a
//! zero-width space, a selector outside an emoji; [`farhelm_proto::text::shown_chars`]): with each such character
//! spelled `<U+XXXX>`. The wrapper prefix, initial prompt, Custom flags, command line, resume command, folder, session
//! name and conversation selector go through here. The closed model field's display does the same (`model_field`).
//!
//! Why: these values often come from somewhere other than the user's typing (a session's stored launch, which may
//! have come from another host or an agent, a host's launch history, a remembered prefix, a template), and a field
//! showing them raw could hide or reverse what the words say. The draft always holds the raw text, so an untouched
//! value is sent byte for byte; only the field shows the spelling, set by the launcher (`sync_fields`), which raises no
//! edit. Ported from the old launcher at reference commit `24bc0580`. A field with a hidden character can be
//! read-only or editable.
//!
//! - **Read-only, with a Clear button**: a loaded, untouched wrapper prefix or initial prompt (R-YQCPT, R-C4JRZ),
//!   ignoring newlines and tabs in the prompt, and Restart with's stored command line and resume command
//!   while they still hold the stored value. Clearing a command releases its lock for the rest of the opening.
//!   A newly loaded prompt or prefix gets its own check even after Clear, and even on identical bytes.
//! - **Editable and spelled out** while the value holds a hidden character: Custom flags and the folder in every mode
//!   (Replace with and Restart with hold their folder and draw it as text), the command line and resume command (Restart
//!   with's once cleared), a wrapper prefix or initial prompt the user has edited, the session
//!   name (a managed Clone's numbered name included) and the conversation ID or session file.
//!   An edit turns each complete spelling back into its character before the draft sees it, so typing beside a spelling
//!   never turns it into literal text (in a command, its `<` and `>` would be Bash redirections). A spelling the user
//!   types by hand stands for the same character, and so does one that stood as text in a loaded value, once its field
//!   is edited (R-YQCPT). That means typing `<U+200B>` into the conversation field gives the validator a zero-width
//!   space, which it refuses even though the spelling on screen is all ASCII (R-Q5V18).
//!
//! `components::spelling`, which the template editor shares, writes and reads the editable spelling. A read-only one is
//! the app's full host-text spelling ([`farhelm_proto::text::escaped`]), which also marks a literal `<U+`, since it is
//! never edited.
//!
//! Old specs: `restart-with.spec.ts`'s "restart with shows an unsafe stored wrapper prefix without editing its escape
//! text" and "restart with preserves raw command bytes", and `launcher-tabs.spec.ts`'s "agent switch loads that agent's
//! remembered wrapper prefix".

use std::borrow::Cow;

use farhelm_proto::text::escaped;
use gpui::{AnyElement, App, Context, IntoElement, ParentElement as _, Window, div};

use super::{Input, Launcher, on_launcher};
use crate::components::{Button, HoverHelp, Role, TextInputState, Tier, needs_escaping, spelled};
use crate::launcher::draft::{LaunchDraft, Mode, TextOrigin};

/// How a field shows its value: the text (spelled out while the value holds a hidden character, else the value as it
/// is), and whether the field is read-only.
pub(super) struct FieldText<'a> {
    raw: Cow<'a, str>,
    origin: TextOrigin,
    multiline: bool,
    pub(super) read_only: bool,
}

/// Restart with locks an unsafe opening command while its field holds that value. Clear releases the lock for the
/// rest of this opening, so a command retyped after Clear stays editable.
#[derive(Default)]
pub(super) struct Opened {
    command: Option<String>,
    resume: Option<String>,
}

impl Opened {
    /// Only Restart with can lock what was in its opening command fields.
    pub(super) fn of(draft: &LaunchDraft) -> Self {
        if matches!(draft.mode, Mode::RestartWith(_)) {
            return Self {
                command: needs_escaping(&draft.command.command, false)
                    .then(|| draft.command.command.clone()),
                resume: needs_escaping(&draft.command.resume, false)
                    .then(|| draft.command.resume.clone()),
            };
        }
        Self::default()
    }
}

impl FieldText<'_> {
    /// A new load must also retire Redo when the user has undone all edits to the previous value. Otherwise
    /// leave an input already in step alone, including its selection and Undo history (R-RBT5F).
    pub(super) fn sync(
        self,
        field: &TextInputState,
        held: bool,
        window: &mut Window,
        cx: &mut App,
    ) {
        let edited = self.origin == TextOrigin::Edited;
        let shown = if self.read_only {
            escaped(&self.raw)
        } else if needs_escaping(&self.raw, self.multiline) {
            spelled(&self.raw, self.multiline)
        } else {
            self.raw.to_string()
        };
        if (self.origin == TextOrigin::Loaded && field.has_spelling_history())
            || !field.spelling_matches(&shown, &self.raw, edited, cx)
        {
            field.set_spelled_text(
                shown,
                self.raw.into_owned(),
                edited,
                self.multiline,
                window,
                cx,
            );
            // A history reply can seed the folder during Restart setup. Keep the editor locked,
            // but use its ordinary spelling so the save changes nothing about the displayed path.
            field.set_read_only(held || self.read_only, cx);
        }
    }
}

/// A value shown but never edited in place (the closed model field): spelled out in full while it holds a hidden
/// character.
pub(super) fn display(raw: &str) -> String {
    if needs_escaping(raw, false) {
        escaped(raw)
    } else {
        raw.to_owned()
    }
}

impl Input {
    /// A managed Clone uses the numbered checkout title until the user edits it. Only a prompt keeps tabs
    /// and newlines unescaped. Restart with's stored command locks have a separate lifetime from draft edits.
    pub(super) fn present<'a>(self, draft: &'a LaunchDraft, opened: &Opened) -> FieldText<'a> {
        let origins = &draft.origins;
        let (raw, origin): (Cow<'a, str>, _) = match self {
            Self::Folder => (draft.folder.value().as_str().into(), origins.folder),
            Self::Name => (draft.shown_name().into(), origins.name),
            Self::Conversation => (draft.conversation.as_str().into(), origins.conversation),
            Self::Wrapper => (draft.agent.wrapper.as_str().into(), origins.wrapper),
            Self::Prompt => (draft.prompt.as_str().into(), origins.prompt),
            Self::Flags => (draft.agent.permission_flags.as_str().into(), origins.flags),
            Self::Command => (draft.command.command.as_str().into(), origins.command),
            Self::Resume => (draft.command.resume.as_str().into(), origins.resume),
        };
        let multiline = matches!(self, Self::Prompt);
        let lock = match self {
            Self::Command => opened.command.as_deref() == Some(raw.as_ref()),
            Self::Resume => opened.resume.as_deref() == Some(raw.as_ref()),
            Self::Wrapper | Self::Prompt => origin != TextOrigin::Edited,
            Self::Name | Self::Conversation | Self::Folder | Self::Flags => false,
        };
        let read_only = lock && needs_escaping(&raw, multiline);
        FieldText {
            raw,
            origin,
            multiline,
            read_only,
        }
    }
}

impl Launcher {
    /// A Clear button under a read-only value lets the user replace it with ordinary editable text.
    pub(super) fn clear_button(
        &self,
        id: &'static str,
        words: &'static str,
        help: &'static str,
        act: fn(&mut Launcher, &mut Window, &mut Context<Launcher>),
        cx: &mut Context<Launcher>,
    ) -> AnyElement {
        div()
            .child(
                Button::new(id, words, HoverHelp::tooltip(help), Role::Button)
                    .tier(Tier::Neutral)
                    .busy(self.hook_save_holds_form(cx))
                    .on_click(on_launcher(cx.weak_entity(), act)),
            )
            .into_any_element()
    }

    /// Clear wrapper prefix: the user's own (empty) choice from now on, editable.
    pub(super) fn clear_wrapper(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.draft.edit_wrapper(String::new());
        self.sync_fields(window, cx);
        self.changed(cx);
    }

    /// Clear agent command: Restart with's command emptied and editable.
    pub(super) fn clear_command(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.opened.command = None;
        self.draft.edit_command(String::new());
        self.sync_fields(window, cx);
        self.changed(cx);
    }

    /// Clear resume command: Restart with's resume command emptied and editable.
    pub(super) fn clear_resume(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.opened.resume = None;
        self.draft.edit_command_resume(String::new());
        self.sync_fields(window, cx);
        self.changed(cx);
    }
}
