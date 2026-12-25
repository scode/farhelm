//! How the launcher's text fields show a value holding characters that change how text reads (a direction override, a
//! zero-width space, a selector outside an emoji; [`farhelm_proto::text::shown_chars`]): with each such character
//! spelled `<U+XXXX>`. The wrapper prefix, initial prompt, Custom flags, command line, resume command, folder, and the
//! session name that Clone and Replace with copy go through here. The closed model field's display does the same
//! (`model_field`).
//!
//! Why: these values often come from somewhere other than the user's typing (a session's stored launch, which may
//! have come from another host or an agent, a host's launch history, a remembered prefix, a template), and a field
//! showing them raw could hide or reverse what the words say. The draft always holds the raw text, so an untouched
//! value is sent byte for byte; only the field shows the spelling, set by the launcher (`sync_fields`), which raises no
//! edit. Ported from the old launcher at reference commit `24bc0580`. One rule per field (`Input::spelling`) decides
//! both how it shows its value and how an edit is read back, so no field can decode an edit and then show the result
//! raw. Here's the TLDR of the three kinds:
//!
//! - **Read-only, with a Clear button**: the wrapper prefix in any mode, judged on whatever the field holds, typed text
//!   included; an initial prompt that was loaded and not edited since (R-C4JRZ), judged without its newlines and tabs,
//!   whose Clear is the prompt's own Clear initial prompt; and Restart with's stored command line and resume command
//!   while they still hold the stored value. Clear ends that for the rest of the opening, so retyping the stored
//!   command leaves the field editable, as the old field stayed after its first edit.
//! - **Editable and spelled out** while the value holds a hidden character: Custom flags and the folder in every mode
//!   (Replace with and Restart with hold their folder and draw it as text), the command line and resume command (Restart
//!   with's once cleared), an initial prompt the user has edited, without its newlines and tabs (R-C4JRZ), and the
//!   session name of Clone, a managed Clone's numbered name included, and of Replace with.
//!   An edit turns each complete spelling back into its character before the draft sees it, so typing beside a spelling
//!   never turns it into literal text (in a command, its `<` and `>` would be Bash redirections). A spelling the user
//!   types by hand stands for the same character, and so does one that stood as text in a loaded value, once its field
//!   is edited (R-YQCPT).
//! - **Raw**, shown and taken as typed: the conversation id, and New's session name (Restart with draws no name field).
//!   A template can still set a hidden character in that name unseen: any, if it was saved before R-MHSFN's check, and
//!   otherwise one that the check allows, such as a variation selector.
//!
//! `components::spelling`, which the template editor shares, writes and reads the editable spelling. A read-only one is
//! the app's full host-text spelling ([`farhelm_proto::text::escaped`]), which also marks a literal `<U+`, since it is
//! never edited.
//!
//! Old specs: `restart-with.spec.ts`'s "restart with shows an unsafe stored wrapper prefix without editing its escape
//! text" and "restart with preserves raw command bytes", and `launcher-tabs.spec.ts`'s "agent switch loads that agent's
//! remembered wrapper prefix".

use farhelm_proto::text::escaped;
use gpui::{AnyElement, App, Context, IntoElement, ParentElement as _, Window, div};

use super::{Input, Launcher, on_launcher};
use crate::components::{
    Button, HoverHelp, Role, TextInputState, Tier, needs_escaping, respelled, spelled, unspell,
};
use crate::launcher::draft::{LaunchDraft, Mode};

/// How a field shows its value: the text (spelled out while the value holds a hidden character, else the value as it
/// is), and whether the field is read-only.
pub(super) struct FieldText {
    pub(super) text: String,
    pub(super) read_only: bool,
}

/// What decides, besides a field's value, whether it is locked.
///
/// Restart with locks an unsafe opening command while its field holds that value. Clear releases the lock for the
/// rest of this opening, so a command retyped after Clear stays editable.
#[derive(Default)]
pub(super) struct Opened {
    command: Option<String>,
    resume: Option<String>,
    /// The initial prompt as the user last edited it. A prompt that differs from it was loaded and not edited since, so
    /// one holding a hidden character is locked (R-C4JRZ). Comparing the text, rather than keeping a mark, locks what a
    /// template puts there with no step in the code that applies templates.
    pub(super) prompt: Option<String>,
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
                prompt: None,
            };
        }
        Self::default()
    }
}

/// `raw` as a field shows it: spelled out while it holds a hidden character (read-only with the full spelling when
/// `lock`, editable with [`spelled`] otherwise), else as it is. With `multiline`, a newline or tab is no such character.
fn shown(raw: &str, multiline: bool, lock: bool) -> FieldText {
    if !needs_escaping(raw, multiline) {
        return FieldText {
            text: raw.to_owned(),
            read_only: false,
        };
    }
    FieldText {
        text: if lock {
            escaped(raw)
        } else {
            spelled(raw, multiline)
        },
        read_only: lock,
    }
}

/// `raw` shown as typed: neither spelled out nor read-only.
fn as_typed(raw: &str) -> FieldText {
    FieldText {
        text: raw.to_owned(),
        read_only: false,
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

/// A field's spelling contract in the current draft. Editable spellings must decode through the same policy that
/// put them on screen. Locked spellings are the full host-text form, with no edit path through that text.
///
/// `multiline` leaves newlines and tabs alone, for the prompt.
enum Spelling {
    Raw,
    Editable { multiline: bool },
    Lock { multiline: bool },
}

impl Input {
    /// Keep the display, edit decoding and resync on the same field policy.
    fn spelling(self, draft: &LaunchDraft, opened: &Opened) -> Spelling {
        match self {
            Self::Name if matches!(draft.mode, Mode::Clone { .. } | Mode::ReplaceWith { .. }) => {
                Spelling::Editable { multiline: false }
            }
            Self::Folder | Self::Flags => Spelling::Editable { multiline: false },
            Self::Command if opened.command.as_deref() == Some(&draft.command.command) => {
                Spelling::Lock { multiline: false }
            }
            Self::Resume if opened.resume.as_deref() == Some(&draft.command.resume) => {
                Spelling::Lock { multiline: false }
            }
            Self::Command | Self::Resume => Spelling::Editable { multiline: false },
            Self::Wrapper => Spelling::Lock { multiline: false },
            Self::Prompt if opened.prompt.as_deref() == Some(&draft.prompt) => {
                Spelling::Editable { multiline: true }
            }
            Self::Prompt => Spelling::Lock { multiline: true },
            Self::Name | Self::Conversation => Spelling::Raw,
        }
    }

    /// Render the effective draft value. A managed Clone uses the numbered checkout title until the user edits it.
    pub(super) fn present(self, draft: &LaunchDraft, opened: &Opened) -> FieldText {
        let name;
        let raw = match self {
            Self::Folder => draft.folder.value(),
            Self::Name => {
                name = draft.shown_name();
                &name
            }
            Self::Conversation => &draft.conversation,
            Self::Wrapper => &draft.agent.wrapper,
            Self::Prompt => &draft.prompt,
            Self::Flags => &draft.agent.permission_flags,
            Self::Command => &draft.command.command,
            Self::Resume => &draft.command.resume,
        };
        match self.spelling(draft, opened) {
            Spelling::Raw => as_typed(raw),
            Spelling::Editable { multiline } => shown(raw, multiline, false),
            Spelling::Lock { multiline } => shown(raw, multiline, true),
        }
    }

    /// Interpret a user edit without changing raw fields or reinterpreting values loaded directly into the draft.
    ///
    /// The prompt is asked for by name: this runs before the edit is recorded, so its first edit still finds the policy
    /// of a loaded prompt.
    pub(super) fn edited_text(self, text: String, draft: &LaunchDraft, opened: &Opened) -> String {
        let editable = matches!(self, Self::Prompt)
            || matches!(self.spelling(draft, opened), Spelling::Editable { .. });
        if editable { unspell(&text) } else { text }
    }

    /// Spell out in `field` what the edit it has just reported brought in, with the caret kept. Only for a field that
    /// stays editable; [`Launcher::sync_fields`] shows one that the edit locked.
    pub(super) fn respell(
        self,
        field: &TextInputState,
        draft: &LaunchDraft,
        opened: &Opened,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Spelling::Editable { multiline } = self.spelling(draft, opened) {
            field.respell_text(|text| respelled(text, multiline), window, cx);
        }
    }

    /// An edit can introduce a hidden character or complete a spelling. Resync any field whose policy can show one.
    pub(super) fn shown_through_text_rules(self, draft: &LaunchDraft, opened: &Opened) -> bool {
        !matches!(self.spelling(draft, opened), Spelling::Raw)
    }
}

/// A Clear button under a read-only value lets the user replace it with ordinary editable text.
pub(super) fn clear_button(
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
                .on_click(on_launcher(cx.weak_entity(), act)),
        )
        .into_any_element()
}

impl Launcher {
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
