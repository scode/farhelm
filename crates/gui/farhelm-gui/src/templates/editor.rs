//! The template editor: the right-hand pane of the Templates dialog, where one template is opened, edited and saved.
//!
//! R-TPMHP and R-1RSBF (the editor rules): "The editor shows only fields the template sets, with labeled
//! controls and explicit add/remove actions"; "Saving is explicit; Save is greyed out and does nothing while there are
//! no unsaved changes, and keeps keyboard focus after saving". Ported from the old app's `FieldEditor`, `Choice`,
//! `NameKindControl` and the editor half of `TemplatesDialog` (`list/templates.rs` at reference commit `24bc0580`),
//! with the `.templates-editor` rules of its stylesheet. The rules a draft follows (which fields exist, what adding and
//! removing does, why a draft cannot be saved) are [`super::fields`]'s; this module draws a draft and turns the user's
//! input into it.
//!
//! Here's the TLDR of the rules:
//!
//! - **What it holds.** The stored name (`previous`), the stored draft (`baseline`), and the draft being edited.
//!   New and detached drafts have no stored name and an empty baseline. Save compares against the raw stored
//!   fields. An inferred switch, dropped workspace trust or outer whitespace in a stored model ID thus shows as
//!   unsaved. The leave question asks only about edits the user made since opening or saving that Save would
//!   store, so those automatic changes alone never interrupt a departure.
//! - **The draft is the template as loaded.** It does not follow a change pushed while it is open: the save writes the
//!   whole template, last write wins (R-TSDZ2), and the editor never takes a pushed value into a field. The text fields
//!   are plain inputs over the draft, as the launcher's are; the drafts foundation's bound field
//!   ([`crate::drafts::DraftInput`]) follows a push only when its editor hands it one, and a whole-template save is not
//!   its one-field save, so nothing here would make it follow.
//! - **Text fields.** One input per text field the draft sets, made when the field appears and dropped when it goes, so
//!   removing a field and adding it again starts from its starting value (R-FFS9P: removing and adding a field
//!   "replaces it with a fresh value"). A field whose loaded text holds characters that change how text reads
//!   ([`Field::read_only`]) is shown escaped and read-only, and a save that is not refused for it (R-FFS9P) writes the
//!   raw value, trimming outer whitespace in a model ID. The escaped form never reaches the draft. The Custom
//!   approvals' words box is escaped by the field's rule and replaced by removing and adding Approvals. The parsed
//!   words drawn under it come from the stored words, never from the escapes it shows.
//! - **Text the user has edited** stays editable (R-FFS9P). Such an input shows each hidden character as a code as soon
//!   as it arrives, and the draft gets the characters that the codes stand for (R-YQCPT; `components::spelling`). An
//!   input follows the edit history back to its loaded value on Undo. A picked suggestion starts that history over,
//!   even when the text matches. A custom agent's effort is left out because its box shows no codes.
//! - **Saving.** The button and Enter in a one-line field share one save path (R-1RSBF).
//!   Save sends the whole draft as one write on the template's key in the operation store. Creating or
//!   replacing a template uses `PUT` at [`template_path`]. Before sending, Save checks a new or changed name against
//!   the new-name rule (R-G1759), then applies the draft's own checks ([`Draft::refusal`]), the helm's shape check
//!   and finally the check for a name another template has ([`name_refusal`]). The dialog shows the first refusal or
//!   a failed save in the pinned status line below the panes. A failed save keeps the draft for the
//!   user to correct and is never retried. While the save is in flight Save is busy (it keeps focus and ignores
//!   presses), every input is read-only, and every other edit is refused. Success makes the saved draft the baseline.
//! - **Names are read from the store.** The templates the helm pushed are the list a new name is checked against.
//!   A change this window makes is pushed before the reply to the command that made it (`ui_channel::run` in the helm
//!   crate sends a command's changes, then its reply), so the list already holds a template just saved, which closes
//!   the old dialog's gap where a reload could still lack it. While the helm reports the collection unavailable, or
//!   before its first snapshot, a new name cannot be proven free and is refused.
//! - **Renaming.** Keep the save on the old name's key until the reply succeeds (R-Y3VFW, R-HQ281). If the source
//!   disappears during a write, wait for the reply and detach on refusal. The editor
//!   needs no separate shortcut writes or retry state (R-ERVXQ, R-NE523).
//! - **Duplicate** (stored templates only) opens an unsaved copy of the template as it was opened or last saved, not of
//!   unsaved edits, named by [`duplicate_name`] over the stored names, as a new template that needs Save.
//! - **Delete** (stored templates only) sends `DELETE` to [`template_path`] at once for ordinary deletion (R-F116A)
//!   and after confirmation for permanent deletion. The footer takes its label from the stored template. One that
//!   fails the store's shape check (R-NNAQK) says "Delete permanently", since Undo restores through the ordinary save,
//!   which the helm would refuse. The enabled button must have appeared for this editor, stored name and
//!   [`DeleteKind`] together (R-95N90). On success the dialog drops the editor and offers Undo for ordinary deletions
//!   ([`Ended::Deleted`]). A refusal goes in the status line and, for permanent deletion, in the question.

use std::collections::HashMap;

use farhelm_helm_client::{ApiPath, Method};
use farhelm_proto::launcher::{
    LaunchCatalogModel, LaunchTemplate, RenameTemplateRequest, TemplateDestination, TemplateFields,
    check_new_template_name, check_template_save_values, check_template_shape,
    quick_launch_eligible,
};
use farhelm_proto::ui_channel::{Availability, Collection, HostView};
use farhelm_proto::{LaunchPermission, LaunchTarget};
use gpui::{
    AnyElement, AnyWindowHandle, App, Context, FocusHandle, FontWeight, InteractiveElement as _,
    IntoElement, ParentElement as _, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, Subscription, WeakEntity, Window, div, px,
};

use super::available_names;
use super::dialog::TemplatesDialog;
use super::fields::{Draft, Field, duplicate_name, name_refusal};
use super::shortcuts::{self, Bindings};
use crate::components::{
    Button, HoverHelp, TextInputEvent, TextInputState, Tier, capitalize_validation, spelled,
    unspell,
};
use crate::focus::{self, Mark};
use crate::host_text::{HostSentence, HostText};
use crate::launcher::draft::RunsOn;
use crate::launcher::request::Recipes;
use crate::operations::{Command, OpKey, Outcome, Work};
use crate::prompt::ActionFrame;
use crate::session;
use crate::theme::{self, Palette, metrics};

mod rows;

/// `.templates-editor`: the gap between the editor's blocks.
const EDITOR_GAP: f32 = 14.;
/// `.templates-editor-heading h3`: the heading's size.
const HEADING_TEXT: f32 = 15.;
/// `.templates-hint`, `.templates-error`: 12-pixel text at a 1.5 line height.
pub(super) const SMALL_LINE_HEIGHT: f32 = 18.;
/// `.templates-field`: the gap between a field's label and its control.
pub(super) const FIELD_GAP: f32 = 6.;
/// `.templates-add-menu`: the gap between its entries, its padding and its offset under "+ Add field".
const ADD_MENU_GAP: f32 = 4.;
const ADD_MENU_PAD: f32 = 8.;
/// The initial prompt starts four rows high, as the old `<textarea rows=4>` did.
const PROMPT_ROWS: usize = 4;

/// The fields the editor shows as a text input of their own. The others are choices, drawn without one.
const TEXT_FIELDS: [Field; 8] = [
    Field::Command,
    Field::Model,
    Field::Effort,
    Field::Wrapper,
    Field::Resume,
    Field::Prompt,
    Field::Destination,
    Field::Name,
];

/// Which text input an edit came from: the template's own name, one field's input, or the Custom permission words
/// under Approvals.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Text {
    TemplateName,
    Field(Field),
    Flags,
}

impl Text {
    /// Whether the input shows the hidden characters of a value the user has edited as codes: every one but a custom
    /// agent's effort, which R-FFS9P leaves as typed for Save to refuse.
    fn shows_codes(self) -> bool {
        self != Text::Field(Field::Effort)
    }

    /// Whether newlines and tabs are ordinary text in the input.
    fn multiline(self) -> bool {
        self == Text::Field(Field::Prompt)
    }
}

/// The sidebar and editor share one decision for this draw. A write holds
/// departures, while an idle departure can lose spelling that Save normalizes.
#[derive(Clone, Copy)]
pub(super) struct DepartureState {
    pub(super) busy: bool,
    pub(super) discards: bool,
}

/// One draw's view of the dialog's catalog. A retry can be loading with the previous error still visible.
pub(super) struct CatalogView<'a> {
    pub(super) models: Option<&'a [LaunchCatalogModel]>,
    pub(super) error: Option<&'a HostText>,
    pub(super) loading: bool,
}

/// One text input and the subscription that mirrors its edits into the draft; dropping it drops both.
struct Input {
    state: TextInputState,
    /// None until the next sync loads a fresh value, even for an empty field or an identical suggestion.
    loaded: Option<LoadedAs>,
    /// Follows the input history back to false on Undo. Always false for custom effort.
    edited: bool,
    _events: Subscription,
}

/// What the text alone can't tell us when Undo returns to a loaded value (R-YQCPT). A stored
/// empty string differs from a reset, and joining old wrapper words can lose word boundaries.
enum LoadedAs {
    Text,
    EmptyString,
    Wrapper(Vec<String>),
}

impl LoadedAs {
    /// The input can start from a different value than the save baseline, for instance when
    /// duplicating a template or adding a field back after removing it.
    fn capture(which: Text, fields: &TemplateFields) -> Self {
        let field = match which {
            Text::Field(Field::Model) => &fields.model,
            Text::Field(Field::Resume) => &fields.resume_command,
            Text::Field(Field::Wrapper) => {
                return fields
                    .wrapper_prefix
                    .clone()
                    .flatten()
                    .map_or(Self::Text, Self::Wrapper);
            }
            _ => return Self::Text,
        };
        if matches!(field, Some(Some(text)) if text.is_empty()) {
            Self::EmptyString
        } else {
            Self::Text
        }
    }
}

/// The id of the sentence in the editor's status line that the editor's own refusals are said in (the line around it
/// is the dialog's `templates-editor-status`). A template name's refusal brings its own sentence,
/// `template-name-refusal`, built in `fields.rs`.
const STATUS: &str = "templates-editor-status-text";

/// A refusal in the app's own words, for the status line (the dialog's own refusals of an Undo too).
pub(super) fn said(words: impl Into<SharedString>) -> HostSentence {
    HostSentence::new(STATUS).text(words)
}

/// The helm's own words may quote stored or pasted text. The draft's local
/// checks already separate quoted text from app words in [`Draft::refusal`].
pub(super) fn helm_said(message: &HostText) -> HostSentence {
    HostSentence::new(STATUS).host(message)
}

/// The write the editor has in flight. While one is, the editor takes no edits and the dialog no other write.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Writing {
    /// The name to adopt on success. On a rename this differs from the key the write runs on.
    Save { name: String },
    /// The stored template's Delete: `undo` is the copy to offer Undo for once it is deleted (none for "Delete
    /// permanently"), `mark` the user's press, which focus moves for.
    Delete {
        undo: Option<Box<LaunchTemplate>>,
        mark: Mark,
    },
}

/// How one of the editor's writes ended, for the dialog to act on what reaches beyond the editor: a departure that
/// waited for a save, or the editor's own end once its template is deleted.
pub(super) enum Ended {
    /// The draft is saved and the editor has adopted its name.
    Saved,
    /// Refused or stopped; the status line says why, and the draft is kept.
    Stopped,
    /// The stored template is deleted: Undo is offered for `undo`, if the label said it would be, and focus moves for
    /// the press at `mark`.
    Deleted {
        undo: Option<Box<LaunchTemplate>>,
        mark: Mark,
    },
}

/// Which Delete the footer offers for the stored template, decided when it is drawn: an ordinary one, which offers
/// Undo, or "Delete permanently" for a stored template that fails the store's shape check, whose Undo the helm would
/// refuse. The editor's own further refusals do not count. The label the user saw decides (R-NNAQK). A later edit of
/// the same stored name can change the next label, but must never change the Undo promise of a press on this one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DeleteKind {
    Restorable,
    Permanent,
}

/// One open template. See the module docs.
pub(super) struct Editor {
    /// The name opened or last saved, absent for a new draft or once its source disappears (R-Y3VFW).
    previous: Option<String>,
    /// A rename or deletion push can beat its reply. Remember even a brief absence until we know who removed it.
    missing_while_writing: bool,
    /// The raw stored template, empty for new and detached drafts. Differences after trimming enable Save.
    baseline: Draft,
    /// What the editor showed on opening or just after Save. Leaving asks only when the draft differs from this and
    /// from storage after ignoring retired workspace trust ([`Editor::needs_leave_confirmation`]).
    leave_baseline: Draft,
    /// The template being edited.
    draft: Draft,
    /// The last stored definition and its delete label. Draft edits redraw the
    /// footer but need not reparse the stored definition's command placeholders.
    stored_delete: Option<(LaunchTemplate, DeleteKind)>,
    /// Delete can keep keyboard focus across editors. Each editor owns its action so even reopening the same
    /// name requires the new editor to show its Delete before a key can act.
    delete_frame: ActionFrame<(String, DeleteKind), bool>,
    /// The text inputs of the fields the draft sets, and of its name. The Custom permission words live only in theirs,
    /// as typed: the draft holds them parsed, or none while they do not parse, and an input is put back to the draft's
    /// words only when its own text would not parse to them, so a half-typed quote stays as typed.
    inputs: HashMap<Text, Input>,
    /// Whether the "+ Add field" menu is open.
    add_open: bool,
    /// "+ Add field"'s focus handle, where focus returns when Escape closes its menu.
    add_focus: FocusHandle,
    // Add needs a target before the new row has drawn. Each choice keeps its handle whether the options fit in
    // segments or need a select. Text inputs (including a custom agent's Effort) own their handles.
    agent_focus: FocusHandle,
    effort_focus: FocusHandle,
    permissions_focus: FocusHandle,
    yolo_focus: FocusHandle,
    runs_on_focus: FocusHandle,
    /// Save's focus handle, so it keeps focus through a save.
    pub(super) save_focus: FocusHandle,
    /// Neutral landing on the heading when an approval card skips a discard action (R-EN4P4).
    /// Enter in Name would now save the draft.
    card_return: FocusHandle,
    /// The editor pane's own handle, never a tab stop and never focused by a press (`OnPress::Keep`): it exists only so
    /// the leave question can tell whether a control is inside the editor ([`Editor::contains`]).
    pane_focus: FocusHandle,
    /// What the dialog's status line says for the editor, until the next save, delete or Undo starts or another
    /// template opens. It hides the dialog's own sentence, so an Undo has to clear it to have its refusal seen.
    status: Option<HostSentence>,
    writing: Option<Writing>,
    /// The window the editor is drawn in: a write settles outside any window's update, and what follows it (the
    /// departure a save waited for, focus after a delete) needs the window.
    window: AnyWindowHandle,
}

impl Editor {
    /// An editor on the stored `template`: the draft is [`Draft::from_template`] (the switch its fields imply, no
    /// workspace trust), the baseline its raw stored fields, as the old editor compared them.
    pub(super) fn open(
        template: &LaunchTemplate,
        window: &mut Window,
        cx: &mut Context<TemplatesDialog>,
    ) -> Editor {
        let baseline = Draft {
            name: template.name.clone(),
            fields: template.fields.clone(),
            wrapper_input: None,
        };
        Editor::with(
            Some(template.name.clone()),
            baseline,
            Draft::from_template(template),
            window,
            cx,
        )
    }

    /// An editor on a new template: no name, the Agent switch, no fields (the old editor's new draft).
    pub(super) fn new_template(window: &mut Window, cx: &mut Context<TemplatesDialog>) -> Editor {
        Editor::with(None, Draft::default(), Draft::default(), window, cx)
    }

    /// The one constructor behind the others: `previous`, `baseline` and `draft` as their docs say, and an input for the
    /// name and for each text field the draft sets, the Custom words' input spelling the draft's stored words (joined
    /// so they parse back to the same words).
    fn with(
        previous: Option<String>,
        baseline: Draft,
        draft: Draft,
        window: &mut Window,
        cx: &mut Context<TemplatesDialog>,
    ) -> Editor {
        let mut editor = Editor {
            leave_baseline: if previous.is_some() {
                draft.clone()
            } else {
                baseline.clone()
            },
            previous,
            missing_while_writing: false,
            baseline,
            draft,
            stored_delete: None,
            delete_frame: ActionFrame::default(),
            inputs: HashMap::new(),
            add_open: false,
            add_focus: cx.focus_handle().tab_stop(true),
            agent_focus: cx.focus_handle().tab_stop(true),
            effort_focus: cx.focus_handle().tab_stop(true),
            permissions_focus: cx.focus_handle().tab_stop(true),
            yolo_focus: cx.focus_handle().tab_stop(true),
            runs_on_focus: cx.focus_handle().tab_stop(true),
            save_focus: cx.focus_handle().tab_stop(true),
            card_return: cx.focus_handle(),
            pane_focus: cx.focus_handle(),
            status: None,
            writing: None,
            window: window.window_handle(),
        };
        editor.sync_inputs(window, cx);
        editor
    }

    /// The stored template this editor holds, by name: the list's row drawn pressed.
    pub(super) fn previous(&self) -> Option<&str> {
        self.previous.as_deref()
    }

    /// The source may reappear under the same name before a refusal arrives.
    pub(super) fn mark_missing_while_writing(&mut self) {
        self.missing_while_writing = true;
    }

    /// A refused write cannot account for a disappearance, even if the catalog is unreadable by now.
    pub(super) fn take_missing_while_writing(&mut self) -> bool {
        std::mem::take(&mut self.missing_while_writing)
    }

    /// A reused name belongs to someone else's template (R-Y3VFW). Save now creates a template, but the
    /// leave question still measures edits against what the user opened. Even saving the same name again
    /// needs a fresh Delete offer before the user can act on it.
    pub(super) fn detach_deleted_original(&mut self) {
        self.previous = None;
        self.baseline = Draft::default();
        self.stored_delete = None;
        self.delete_frame.clear();
        self.missing_while_writing = false;
    }

    /// A stale footer action must replace any earlier refusal in the visible editor status line.
    pub(super) fn set_status(&mut self, message: &'static str) {
        self.status = Some(said(message));
    }

    /// Whether a write of this editor's is in flight.
    pub(super) fn is_writing(&self) -> bool {
        self.writing.is_some()
    }

    /// What the dialog's status line says for the editor.
    pub(super) fn status(&self) -> Option<&HostSentence> {
        self.status.as_ref()
    }

    /// Drop the editor's status sentence: an Undo starts, and what the line says next answers that.
    pub(super) fn clear_status(&mut self) {
        self.status = None;
    }

    /// Whether `control` is drawn inside the editor pane: where the leave question returns focus on Keep editing or
    /// Escape when the control it judges by is, rather than to the name field (R-W310D, R-1AB5B). A popover opened from
    /// the editor, such as a select's list, is drawn by the layer manager outside the pane, so a control in one counts
    /// as outside; "+ Add field"'s menu is drawn inline in the pane and counts as inside.
    pub(super) fn contains(&self, control: &FocusHandle, window: &Window) -> bool {
        self.pane_focus.contains(control, window)
    }

    /// The name field's focus handle, where focus goes when a template opens.
    pub(super) fn name_focus(&self, cx: &App) -> Option<FocusHandle> {
        self.inputs
            .get(&Text::TemplateName)
            .map(|input| input.state.focus_handle(cx))
    }

    /// Forget that the "+ Add field" menu is open, moving no focus: the header Close does this before it closes the
    /// dialog, since only Escape closes the menu on its own.
    pub(super) fn forget_add_menu(&mut self) {
        self.add_open = false;
    }

    /// Duplicate: an editor on an unsaved copy of the stored template this one holds, as it was opened or last saved
    /// (never its unsaved edits), with the switch inferred and workspace trust dropped as opening does, named by
    /// [`duplicate_name`] over `names`, the stored names. The copy is a new template, so it differs from its empty
    /// baseline and needs Save. `None` for a new template, which has nothing stored to copy.
    pub(super) fn duplicate(
        &self,
        names: &[&str],
        window: &mut Window,
        cx: &mut Context<TemplatesDialog>,
    ) -> Option<Editor> {
        self.previous.as_ref()?;
        // Duplicate opens the original spelling for inspection, even when Save would trim it.
        let mut copy = Draft::from_template(&LaunchTemplate {
            name: self.baseline.name.clone(),
            fields: self.baseline.fields.clone(),
        });
        copy.name = duplicate_name(&copy.name, names);
        Some(Editor::with(None, Draft::default(), copy, window, cx))
    }

    /// Escape while the "+ Add field" menu is open closes the menu first and puts focus back on "+ Add field", as the
    /// old dialog's Escape did. Returns whether the menu was open, so the dialog stays.
    pub(super) fn close_add_menu(&mut self, window: &mut Window, cx: &mut App) -> bool {
        if !self.add_open {
            return false;
        }
        self.add_open = false;
        focus::focus_in_layer(&self.add_focus, &Mark::take(cx), window, cx);
        true
    }

    /// The draft being edited, for tests that check what it holds.
    #[cfg(test)]
    pub(super) fn draft(&self) -> &Draft {
        &self.draft
    }

    /// The Custom words field's text, typed or loaded (empty without the field), for tests that check the field shows
    /// its own template's words and keeps a half-typed quote.
    #[cfg(test)]
    pub(super) fn flags_text(&self, cx: &App) -> String {
        self.box_text(Text::Flags, cx)
    }

    /// What the input `which` shows on screen, for tests that check a value is shown escaped. The draft cannot tell
    /// them: it holds the raw value whatever the input shows.
    #[cfg(test)]
    pub(super) fn input_text(&self, which: Text, cx: &App) -> String {
        self.box_text(which, cx)
    }

    /// Whether the input `which` holds focus, for tests that check where a closing question put it back; text inputs
    /// all report the same element id, so the id alone cannot tell them apart.
    #[cfg(test)]
    pub(super) fn input_focused(&self, which: Text, window: &Window, cx: &App) -> bool {
        self.inputs
            .get(&which)
            .is_some_and(|input| input.state.focus_handle(cx).is_focused(window))
    }

    /// The text the input `which` shows now, codes included, or nothing when the draft has no such input.
    fn box_text(&self, which: Text, cx: &App) -> String {
        self.inputs
            .get(&which)
            .map(|input| input.state.text(cx).to_string())
            .unwrap_or_default()
    }

    /// The text the input `which` stands for: what it shows, with the codes of an edited one read back (R-YQCPT).
    /// Used when comparing the box with the draft and when parsing Custom flags between edits.
    fn typed_text(&self, which: Text, cx: &App) -> String {
        let text = self.box_text(which, cx);
        if self.edited(which) {
            unspell(&text)
        } else {
            text
        }
    }

    /// Whether the input owns the editable spelling of its current value.
    fn edited(&self, which: Text) -> bool {
        self.inputs.get(&which).is_some_and(|input| input.edited)
    }

    /// A comment or different quoting can parse to exactly the same words.
    /// The editor still shows that spelling until the field is replaced.
    fn changed_spelling(&self, input: Text, cx: &App) -> bool {
        self.edited(input) && self.typed_text(input, cx) != self.draft_text(input)
    }

    /// Leaving asks only about changes Save can store. Noncanonical flags, wrapper
    /// spacing and a model that trims back to its saved ID can disappear immediately.
    pub(super) fn departure_discards(&self, cx: &App) -> bool {
        (self.changed_spelling(Text::Flags, cx)
            || self.changed_spelling(Text::Field(Field::Wrapper), cx)
            || (self.edited(Text::Field(Field::Model)) && self.removal_discards(Field::Model, cx)))
            && !self.needs_leave_confirmation()
    }

    /// The row's ✕ removes just that field. Compare against the last saved text, including
    /// Custom flags under Approvals. A half-typed quote can leave no parsed words at all.
    fn removal_discards(&self, field: Field, cx: &App) -> bool {
        let input = if field == Field::Permissions {
            Text::Flags
        } else {
            Text::Field(field)
        };
        if self
            .inputs
            .get(&input)
            .is_none_or(|input| input.state.text(cx).is_empty())
        {
            return false;
        }
        let current = &self.draft.fields;
        let saved = &self.baseline.fields;
        match field {
            Field::Command => current.command != saved.command,
            Field::Model => current.model != saved.model,
            Field::Effort => current.effort != saved.effort,
            Field::Permissions => {
                (current.permission_flags.is_none() && self.edited(Text::Flags))
                    || self.changed_spelling(input, cx)
                    || current.permission_flags != saved.permission_flags
            }
            Field::Wrapper => {
                self.draft.wrapper_input.is_some()
                    || self.changed_spelling(input, cx)
                    || current.wrapper_prefix != saved.wrapper_prefix
            }
            Field::Resume => current.resume_command != saved.resume_command,
            Field::Prompt => current.prompt != saved.prompt,
            Field::Destination => current.destination != saved.destination,
            Field::Name => current.name != saved.name,
            Field::Yolo | Field::Agent | Field::Container | Field::Host => false,
        }
    }

    /// Replace the draft's name, as typing it would, for the screenshot golden that shows the leave question.
    #[cfg(test)]
    pub(super) fn rename_draft(
        &mut self,
        name: &str,
        window: &mut Window,
        cx: &mut Context<TemplatesDialog>,
    ) {
        self.edit(window, cx, |editor| editor.draft.name = name.to_owned());
    }

    /// Compare what Save would write with the raw baseline. Only the draft gets trimmed, so a stored model
    /// with trailing spaces can be repaired immediately, and typing a trailing space on a clean one does nothing.
    pub(super) fn dirty(&self) -> bool {
        self.would_change(&self.baseline)
    }

    /// An incomplete wrapper edit counts even though the wire fields can't represent it. Compare whole
    /// drafts and avoid copying the prompt on every draw when the model is already trimmed.
    fn would_change(&self, baseline: &Draft) -> bool {
        if let Some(Some(id)) = &self.draft.fields.model
            && id.trim() != id
        {
            let mut draft = self.draft.clone();
            draft.fields.trim_model();
            draft != *baseline
        } else {
            self.draft != *baseline
        }
    }

    /// Leaving asks only about edits that differ from both the opening draft and storage. In particular, removing the
    /// inferred switch from a kindless template restores the stored choices even when Save would drop legacy trust.
    /// Compare the draft as typed first so an untouched stored space doesn't count as an edit but removing it
    /// does. A space added to a clean model can trim back to the opening draft even when an inferred
    /// switch still distinguishes that draft from storage.
    pub(super) fn needs_leave_confirmation(&self) -> bool {
        if self.draft == self.leave_baseline {
            return false;
        }
        let mut stored = self.baseline.clone();
        stored.fields.workspace_trust = None;
        self.draft != stored
            && self.would_change(&stored)
            && self.would_change(&self.leave_baseline)
    }

    /// Which Delete the footer offers ([`DeleteKind`]), judged on the stored template, not the draft: Delete removes
    /// the stored value even when unsaved edits have repaired it, and Undo would have to save that value back. A name
    /// the store no longer holds reads as an ordinary Delete, whose press then refuses on its own.
    fn delete_kind(&mut self, cx: &App) -> DeleteKind {
        let Some(stored) = self.stored(cx) else {
            return DeleteKind::Restorable;
        };
        if let Some((checked, kind)) = &self.stored_delete
            && checked == &stored
        {
            return *kind;
        }
        let kind = if check_template_shape(&stored).is_ok() {
            DeleteKind::Restorable
        } else {
            DeleteKind::Permanent
        };
        self.stored_delete = Some((stored, kind));
        kind
    }

    /// The stored template this editor holds, as the store has it now.
    fn stored(&self, cx: &App) -> Option<LaunchTemplate> {
        let name = self.previous.as_deref()?;
        let store = session::current_store(cx)?;
        store
            .read(cx)
            .collections()
            .get::<LaunchTemplate>(name)
            .cloned()
    }

    // ---- Edits ------------------------------------------------------------------------------------------------------

    /// The user changed the text input `which`: mirror it into the draft. A read-only input takes no edit, and while a
    /// write is in flight none does; then the input is put back to what the draft holds (an edit queued before the
    /// input became read-only, as the drafts foundation guards against too).
    ///
    /// Read the raw edit and its status together. Undo can restore literal codes without changing a single
    /// visible character, and words with a quote still open have no parsed value to recover from the draft.
    fn typed(&mut self, which: Text, window: &mut Window, cx: &mut Context<TemplatesDialog>) {
        if self.writing.is_some() || self.read_only(which) {
            self.sync_inputs(window, cx);
            return;
        }
        let Some(input) = self.inputs.get_mut(&which) else {
            return;
        };
        let text = if which.shows_codes() {
            let (raw, edited) = input.state.spelled_edit(window, cx);
            input.edited = edited;
            raw
        } else {
            input.state.text(cx).to_string()
        };
        match (&input.loaded, input.edited, which) {
            (Some(LoadedAs::Wrapper(words)), false, _) => {
                self.draft.fields.wrapper_prefix = Some(Some(words.clone()));
                self.draft.wrapper_input = None;
            }
            (Some(LoadedAs::EmptyString), false, Text::Field(Field::Model)) => {
                self.draft.fields.model = Some(Some(text));
            }
            (Some(LoadedAs::EmptyString), false, Text::Field(Field::Resume)) => {
                self.draft.fields.resume_command = Some(Some(text));
            }
            _ => apply_text(&mut self.draft, which, text),
        }
        cx.notify();
    }

    /// Make an edit that is not typing (a choice, an added or removed field, a suggestion), unless a write is in
    /// flight, and bring the inputs in step with the draft afterwards: an input appears or goes with its field, and
    /// one whose value the edit replaced shows the new value.
    fn edit(
        &mut self,
        window: &mut Window,
        cx: &mut Context<TemplatesDialog>,
        change: impl FnOnce(&mut Editor),
    ) {
        if self.writing.is_some() {
            return;
        }
        change(self);
        self.sync_inputs(window, cx);
        cx.notify();
    }

    /// Choose the "Switches launcher to" value. It never clears a field: one that no longer fits stays visible and
    /// refuses saving (R-BKGDB), and the add menu closes, as the old control closed it.
    fn choose_kind(
        &mut self,
        kind: Option<farhelm_proto::launcher::LauncherKind>,
        window: &mut Window,
        cx: &mut Context<TemplatesDialog>,
    ) {
        self.edit(window, cx, |editor| {
            editor.draft.fields.kind = kind;
            editor.add_open = false;
        });
    }

    /// Put the keyboard in the field the user just added. It can appear well above the menu, so ask the focus
    /// coordinator to reveal it once the new row has drawn. Only [`Field::add`] decides the starting value.
    fn add(&mut self, field: Field, window: &mut Window, cx: &mut Context<TemplatesDialog>) {
        if self.writing.is_some() {
            return;
        }
        let mark = Mark::take(cx);
        self.edit(window, cx, |editor| {
            field.add(&mut editor.draft.fields);
            editor.add_open = false;
        });
        let target = match field {
            Field::Agent => &self.agent_focus,
            Field::Host => &self.runs_on_focus,
            Field::Permissions => &self.permissions_focus,
            // A custom agent's Approvals row has only a hint and Remove. Leave Add ready for the next field.
            Field::Yolo if self.draft.fields.declares_custom_agent() => &self.add_focus,
            Field::Yolo => &self.yolo_focus,
            Field::Effort if !self.inputs.contains_key(&Text::Field(field)) => &self.effort_focus,
            Field::Command
            | Field::Model
            | Field::Effort
            | Field::Wrapper
            | Field::Resume
            | Field::Prompt
            | Field::Destination
            | Field::Name => {
                let Some(input) = self.inputs.get(&Text::Field(field)) else {
                    return;
                };
                &input.state.focus_handle(cx)
            }
            Field::Container => return, // Retired, never offered.
        };
        focus::focus_in_layer(target, &mark, window, cx);
    }

    /// Remove `field` ([`Field::remove`]), with the wrapper prefix's unparsed text; the Custom words' input goes with
    /// the Approvals that own it.
    fn remove(&mut self, field: Field, window: &mut Window, cx: &mut Context<TemplatesDialog>) {
        self.edit(window, cx, |editor| {
            field.remove(&mut editor.draft.fields);
            if field == Field::Wrapper {
                editor.draft.wrapper_input = None;
            }
        });
    }

    /// Choose the Approvals value. Custom takes the words typed under it, or, with no words field yet (Custom was not
    /// chosen), the words the draft still holds: a stored template that fails today's save rules can keep words beside
    /// another choice, and the old editor's seeded words brought them back on Custom. Any other choice drops them, as
    /// the old editor's `permission_words` did, so a template never stores words its choice does not use.
    ///
    /// Words the box shows escaped are kept raw when Custom is chosen again: the box then holds their escaped spelling,
    /// and parsing that would store the escapes in place of the stored words.
    fn choose_permissions(
        &mut self,
        permission: Option<LaunchPermission>,
        window: &mut Window,
        cx: &mut Context<TemplatesDialog>,
    ) {
        let words = if self.read_only(Text::Flags) {
            self.draft.fields.permission_flags.clone()
        } else {
            let typed = if self.inputs.contains_key(&Text::Flags) {
                self.typed_text(Text::Flags, cx)
            } else {
                self.stored_flags_text()
            };
            farhelm_proto::split_permission_flags(&typed).ok()
        };
        self.edit(window, cx, |editor| {
            editor.draft.fields.permissions = Some(permission);
            editor.draft.fields.permission_flags = (permission == Some(LaunchPermission::Custom))
                .then_some(words)
                .flatten();
        });
    }

    /// Choose where the template's sessions run, from the Host field's Runs on switch: `target`'s new environment, or
    /// with `None` an existing host, which starts unchosen. Either way the legacy recipe-only field goes, so the template
    /// is stored in the canonical shape. The segment already chosen changes nothing, which keeps a recipe, place or host
    /// the user chose there. The old editor's `on_target`, with its `PlacementPicker`'s rule for the chosen segment.
    fn choose_runs_on(
        &mut self,
        target: Option<LaunchTarget>,
        window: &mut Window,
        cx: &mut Context<TemplatesDialog>,
    ) {
        let current = self.draft.fields.launch_target();
        if RunsOn::of(target.as_ref()) == RunsOn::of(current.as_ref()) {
            return;
        }
        self.edit(window, cx, |editor| {
            let fields = &mut editor.draft.fields;
            fields.host = target.is_none().then(String::new);
            fields.target = target;
            fields.recipe = None;
        });
    }

    /// Change one part of the template's environment, `change` given the environment the template names (its target,
    /// or a legacy recipe read as one), which is then stored as its target with the legacy recipe gone. Nothing
    /// happens without an environment.
    fn edit_target(
        &mut self,
        window: &mut Window,
        cx: &mut Context<TemplatesDialog>,
        change: impl FnOnce(LaunchTarget) -> LaunchTarget,
    ) {
        let Some(target) = self.draft.fields.launch_target() else {
            return;
        };
        self.edit(window, cx, |editor| {
            editor.draft.fields.target = Some(change(target));
            editor.draft.fields.recipe = None;
        });
    }

    /// The name field's "Replace name": the name is cleared, so the field becomes editable, and focus goes into it.
    fn replace_name(&mut self, window: &mut Window, cx: &mut Context<TemplatesDialog>) {
        if self.writing.is_some() {
            return;
        }
        let mark = Mark::take(cx);
        self.edit(window, cx, |editor| editor.draft.name.clear());
        if let Some(name) = self.name_focus(cx) {
            focus::focus_in_layer(&name, &mark, window, cx);
        }
    }

    // ---- Inputs -----------------------------------------------------------------------------------------------------

    /// Whether the input `which` shows its value escaped and read-only ([`Field::read_only`]; the template's name by
    /// the same rule, and the Custom words box by its Approvals field's). One the user has edited never does
    /// (R-FFS9P).
    fn read_only(&self, which: Text) -> bool {
        if self.edited(which) {
            return false;
        }
        match which {
            Text::TemplateName => farhelm_proto::text::needs_spelling_out(&self.draft.name),
            Text::Field(field) => field.read_only(&self.draft.fields),
            Text::Flags => Field::Permissions.read_only(&self.draft.fields),
        }
    }

    /// Whether `field`'s text is shown escaped and read-only ([`Self::read_only`]), which the hint in its row explains.
    /// Approvals answer for their Custom words box.
    pub(super) fn field_read_only(&self, field: Field) -> bool {
        self.read_only(match field {
            Field::Permissions => Text::Flags,
            field => Text::Field(field),
        })
    }

    /// Join the stored words once for both the flags box and the parsed words below a locked box.
    /// Parsing the escapes on screen would show a different set of words.
    fn stored_flags_text(&self) -> String {
        self.draft
            .fields
            .permission_flags
            .as_deref()
            .map(farhelm_proto::join_permission_flags)
            .unwrap_or_default()
    }

    /// The text to load into an input before escaping. The draft keeps words parsed, so loading them
    /// again can lose the user's spacing. Only do that on replacement.
    fn draft_text(&self, which: Text) -> String {
        let fields = &self.draft.fields;
        match which {
            Text::TemplateName => self.draft.name.clone(),
            Text::Flags => self.stored_flags_text(),
            Text::Field(Field::Command) => fields.command.clone().unwrap_or_default(),
            Text::Field(Field::Model) => fields.model.clone().flatten().unwrap_or_default(),
            Text::Field(Field::Effort) => fields
                .effort
                .as_ref()
                .and_then(Option::as_ref)
                .map_or("", |effort| effort.as_cli_arg())
                .to_owned(),
            Text::Field(Field::Resume) => {
                fields.resume_command.clone().flatten().unwrap_or_default()
            }
            Text::Field(Field::Prompt) => fields.prompt.clone().unwrap_or_default(),
            Text::Field(Field::Name) => fields.name.clone().unwrap_or_default(),
            Text::Field(Field::Destination) => match &fields.destination {
                Some(TemplateDestination::Folder(text) | TemplateDestination::Github(text)) => {
                    text.clone()
                }
                None => String::new(),
            },
            // Text that does not split into words yet was typed here, so the input counts as edited and shows it with
            // codes like any other edited value.
            Text::Field(Field::Wrapper) => match &self.draft.wrapper_input {
                Some(text) => text.clone(),
                None => fields
                    .wrapper_prefix
                    .clone()
                    .flatten()
                    .map(|words| words.join(" "))
                    .unwrap_or_default(),
            },
            Text::Field(
                Field::Yolo | Field::Agent | Field::Permissions | Field::Container | Field::Host,
            ) => String::new(),
        }
    }

    /// What the box shows and what it means. Locked fields use the full host spelling, which also
    /// marks literal codes. Editable spellings have to round-trip through the shared decoder.
    fn spelling(&self, which: Text) -> (String, String) {
        let raw = self.draft_text(which);
        let shown = if self.edited(which) {
            spelled(&raw, which.multiline())
        } else if self.read_only(which) {
            farhelm_proto::text::escaped(&raw)
        } else {
            raw.clone()
        };
        (shown, raw)
    }

    /// Bring the inputs in step with the draft: make the input of each text field the draft sets (and of the Custom
    /// words while Custom is chosen), drop the others, and put the draft's value into an input only where the input's
    /// own text would not give the draft that value, so the caret and spacing of what the user is typing stay put.
    /// Every input is read-only while it shows an escaped value or while a write is in flight.
    ///
    /// A replacement starts a fresh history (R-FFS9P). A keystroke that a write in flight refused is the
    /// exception. There the draft still holds what the user typed before.
    fn sync_inputs(&mut self, window: &mut Window, cx: &mut Context<TemplatesDialog>) {
        let wanted: Vec<Text> = std::iter::once(Text::TemplateName)
            .chain(
                TEXT_FIELDS
                    .into_iter()
                    .filter(|field| field.is_set(&self.draft.fields))
                    .filter(|field| {
                        *field != Field::Effort
                            || self
                                .draft
                                .fields
                                .agent
                                .is_some_and(farhelm_proto::LaunchHarness::uses_custom_catalog)
                    })
                    .map(Text::Field),
            )
            .chain(
                (self.draft.fields.permissions == Some(Some(LaunchPermission::Custom)))
                    .then_some(Text::Flags),
            )
            .collect();
        self.inputs.retain(|which, _| wanted.contains(which));
        for which in wanted {
            let input = self
                .inputs
                .entry(which)
                .or_insert_with(|| make_input(which, &self.draft.fields, window, cx));
            let in_step = if input.loaded.is_none() {
                false
            } else if !input.edited && which.shows_codes() {
                // Re-parsing the loaded spelling could discard a distinction kept by LoadedAs.
                let (shown, _) = self.spelling(which);
                self.box_text(which, cx) == shown
            } else {
                let mut probe = self.draft.clone();
                apply_text(&mut probe, which, self.typed_text(which, cx));
                probe == self.draft
            };
            if !in_step
                && self.writing.is_none()
                && let Some(input) = self.inputs.get_mut(&which)
            {
                input.loaded = Some(LoadedAs::capture(which, &self.draft.fields));
                input.edited = false;
            }
            let read_only = self.read_only(which);
            let Some(input) = self.inputs.get(&which) else {
                continue;
            };
            if !in_step {
                if which.shows_codes() {
                    let (shown, raw) = self.spelling(which);
                    input.state.set_spelled_text(
                        shown,
                        raw,
                        input.edited,
                        which.multiline(),
                        window,
                        cx,
                    );
                } else {
                    input.state.set_text(self.draft_text(which), window, cx);
                }
            }
            input
                .state
                .set_read_only(read_only || self.writing.is_some(), cx);
            // The destination's placeholder follows its kind, which a choice beside it switches.
            if which == Text::Field(Field::Destination)
                && let Some(placeholder) = spec(which, &self.draft.fields).placeholder
            {
                input.state.set_placeholder(placeholder, window, cx);
            }
        }
    }

    // ---- Saving -----------------------------------------------------------------------------------------------------

    /// Save checks the model and effort against the dialog's catalog when available. An unread or failed
    /// catalog leaves those checks to application, while the agent's own capabilities still apply.
    fn refusal(&self, catalog: Option<&[LaunchCatalogModel]>, cx: &App) -> Option<HostSentence> {
        let name = &self.draft.name;
        let renamed = self.previous.as_deref() != Some(name.as_str());
        if renamed && let Err(reason) = check_new_template_name(name) {
            return Some(said(capitalize_validation(reason)));
        }
        // Give the field's remedy before the more general custom-agent grammar error.
        if let Some(reason) = self.draft.refusal(catalog) {
            return Some(reason.with_id(STATUS));
        }
        if let Err(reason) = check_template_shape(&self.draft.template()) {
            return Some(said(capitalize_validation(reason)));
        }
        let names = available_names(cx);
        let names: Option<Vec<&str>> = names
            .as_ref()
            .map(|names| names.iter().map(String::as_str).collect());
        name_refusal(self.previous.as_deref(), name, names.as_deref())
    }

    /// Send the checked draft in one write and tell a pending departure whether to wait for its reply.
    /// The dialog has already detached any missing source. A name lookup here cannot distinguish a
    /// replacement from the original (R-Y3VFW).
    pub(super) fn save(
        &mut self,
        catalog: Option<&[LaunchCatalogModel]>,
        window: &mut Window,
        cx: &mut Context<TemplatesDialog>,
    ) -> bool {
        if self.writing.is_some() || !self.dirty() {
            return false;
        }
        if let Some(reason) = self.refusal(catalog, cx) {
            self.status = Some(reason);
            cx.notify();
            return false;
        }
        let template = self.draft.template();
        let (key, command) = match self.previous.as_deref() {
            Some(old) if old != template.name => {
                (OpKey::template(old), rename_command(old, &template))
            }
            _ => (OpKey::template(&template.name), save_command(&template)),
        };
        let Some(command) = command else {
            self.status = Some(said("This template can't be saved as written."));
            cx.notify();
            return false;
        };
        self.status = None;
        let sent = self.start(
            &key,
            command,
            Writing::Save {
                name: template.name,
            },
            cx,
        );
        if sent {
            self.sync_inputs(window, cx);
        }
        cx.notify();
        sent
    }

    /// Delete the stored template this editor holds, as the footer's `kind` of Delete said. The stored template as the
    /// store holds it now is the copy Undo restores (R-TSDZ2: "Undo of a delete restores the copy
    /// the Templates dialog had loaded rather than the one deleted"). See the module docs.
    pub(super) fn delete(
        &mut self,
        kind: DeleteKind,
        window: &mut Window,
        cx: &mut Context<TemplatesDialog>,
    ) {
        if self.writing.is_some() {
            return;
        }
        let Some(name) = self.previous.clone() else {
            return;
        };
        let Some(stored) = self.stored(cx) else {
            self.status = Some(said("This template has already been deleted."));
            cx.notify();
            return;
        };
        let Some(command) = delete_command(&name) else {
            return;
        };
        let writing = Writing::Delete {
            undo: (kind == DeleteKind::Restorable).then(|| Box::new(stored)),
            mark: Mark::take(cx),
        };
        self.status = None;
        if self.start(&OpKey::template(&name), command, writing, cx) {
            self.sync_inputs(window, cx);
        }
        cx.notify();
    }

    /// Send `command` on `key` as the editor's write `writing`, its completion reaching the dialog
    /// ([`TemplatesDialog::write_settled`]) inside the editor's window. Returns whether it was sent; the operation store
    /// refuses a key with work in flight, which the editor's own busy state keeps from happening, and a retired store
    /// sends nothing.
    fn start(
        &mut self,
        key: &OpKey,
        command: Command,
        writing: Writing,
        cx: &mut Context<TemplatesDialog>,
    ) -> bool {
        let Some(operations) = session::current_operations(cx) else {
            return false;
        };
        let weak = cx.weak_entity();
        let window = self.window;
        let started = operations.update(cx, |operations, cx| {
            operations.start(key, command, cx, move |settled, cx| {
                let outcome = settled.outcome.clone();
                // A completion runs from the store's own task, never inside a window's update, so the window is
                // free to enter. A closed window has closed the dialog with it.
                let _ = window.update(cx, |_, window, cx| {
                    weak.update(cx, |dialog, cx| {
                        dialog.write_settled(outcome, window, cx);
                        cx.notify();
                    })
                });
            })
        });
        match started {
            Ok(()) => {
                self.writing = Some(writing);
                self.missing_while_writing = false;
                true
            }
            Err(not_started) => {
                tracing::debug!(?not_started, "template write not started");
                false
            }
        }
    }

    /// Only a successful save advances the baseline. A refusal keeps the draft editable and leaves the
    /// dialog to resolve any disappearance during the write. A successful deletion retires the editor.
    pub(super) fn settled(
        &mut self,
        outcome: Outcome,
        window: &mut Window,
        cx: &mut Context<TemplatesDialog>,
    ) -> Ended {
        let Some(writing) = self.writing.take() else {
            return Ended::Stopped;
        };
        // The Accepted arms are unreachable for these commands (R-HQ281, R-JXQ38).
        let ended = match (writing, outcome) {
            (_, Outcome::Refused(refusal)) => {
                self.status = Some(helm_said(&refusal.words));
                Ended::Stopped
            }
            (Writing::Save { name }, Outcome::Done(_) | Outcome::Accepted(_)) => {
                self.finish_save(name);
                Ended::Saved
            }
            (Writing::Delete { undo, mark }, Outcome::Done(_) | Outcome::Accepted(_)) => {
                self.missing_while_writing = false;
                return Ended::Deleted { undo, mark };
            }
        };
        // A successful save can change what the Model box should show as well as unlocking the inputs.
        self.sync_inputs(window, cx);
        ended
    }

    /// The draft cannot change during a save, so it is also the new baseline for the leave question.
    fn finish_save(&mut self, name: String) {
        self.missing_while_writing = false;
        self.draft.fields.trim_model();
        self.baseline = self.draft.clone();
        self.leave_baseline = self.draft.clone();
        self.previous = Some(name);
    }

    // ---- Drawing ----------------------------------------------------------------------------------------------------

    /// A refresh can turn a valid stored name into an invalid new one without a keystroke (R-WNTDZ).
    /// A failed read proves no collision, and a pending save may have pushed its own target already.
    pub(super) fn name_invalid(&self, cx: &App) -> bool {
        let name = self.draft.name.as_str();
        if self.is_writing() || self.previous() == Some(name) {
            return false;
        }
        check_new_template_name(name).is_err()
            || session::current_store(cx).is_some_and(|store| {
                let collections = store.read(cx).collections();
                matches!(
                    collections
                        .meta(Collection::Templates)
                        .map(|meta| &meta.availability),
                    Some(Availability::Available)
                ) && collections.get::<LaunchTemplate>(name).is_some()
            })
    }

    /// The editor pane (`section.templates-editor`): heading, name, quick-launch line, switch, the fields it sets, the
    /// add menu, the hint and the footer with Save. `busy` is whether the dialog has any write in flight, this editor's
    /// or a ⚡ or number-key write.
    pub(super) fn render(
        &mut self,
        departure: DepartureState,
        bindings: &Bindings,
        catalog: CatalogView<'_>,
        weak: &WeakEntity<TemplatesDialog>,
        window: &mut Window,
        cx: &mut Context<TemplatesDialog>,
    ) -> AnyElement {
        let busy = departure.busy;
        let palette = theme::palette(cx);
        let hosts: Vec<HostView> = session::current_store(cx)
            .map(|store| {
                store
                    .read(cx)
                    .collections()
                    .ordered::<HostView>()
                    .into_iter()
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        let recipes =
            session::current_store(cx).map(|store| Recipes::of(store.read(cx).collections()));
        let store = session::current_store(cx);
        let custom_agents = store
            .as_ref()
            .map(|store| {
                store
                    .read(cx)
                    .collections()
                    .ordered::<farhelm_proto::custom_agents::CustomAgent>()
            })
            .unwrap_or_default();
        // The words under the Custom box are parsed from what it holds, but an escaped box holds the escapes' spelling,
        // which parses to other words than the stored ones; those are drawn from the stored words instead, each word's
        // box then escaping its own hidden characters as host text.
        let flags = if self.read_only(Text::Flags) {
            self.stored_flags_text()
        } else {
            self.typed_text(Text::Flags, cx)
        };
        // Every non-footer control's handler reaches the editor through this frame's identity of it.
        let drawn = DrawnEditor::new(weak, self, cx);
        let rows = rows::Rows {
            editor: self,
            name_invalid: self.name_invalid(cx),
            edited_model: self.writing.is_none() && self.removal_discards(Field::Model, cx),
            edited_flags: self.writing.is_none() && self.removal_discards(Field::Permissions, cx),
            drawn: &drawn,
            palette,
            hosts: &hosts,
            custom_agents: &custom_agents,
            // Preserve the read status alongside retained choices so the popup can explain an empty list.
            recipes: recipes.as_ref().unwrap_or(&Recipes::Loading),
            flags: &flags,
            catalog: catalog.models,
            catalog_error: catalog.error,
            catalog_loading: catalog.loading,
            issues: check_template_save_values(&self.draft.fields, catalog.models),
        };
        let fields = &self.draft.fields;

        // The heading needs to know whether any row can throw away writing, including text the draft
        // cannot represent yet. Delete can also lose a change made entirely with buttons.
        let mut has_discard = departure.discards || (self.previous.is_some() && self.dirty());
        let mut field_rows = Vec::new();
        for field in Field::ALL.into_iter().filter(|field| field.is_set(fields)) {
            let discards = self.writing.is_none() && self.removal_discards(field, cx);
            has_discard |= discards;
            field_rows.push(rows.field(field, discards));
        }
        // Finish drawing from the borrowed catalog and store before the heading registers its
        // approval-card return target, which needs exclusive access to the app.
        let name = rows.name_field();
        let switch = rows.switch();
        let mut pane = div()
            .id("templates-editor")
            .role(Role::Region)
            .aria_label("Template editor")
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(EDITOR_GAP))
            .child(self.heading(palette, has_discard, window, cx))
            .child(name);
        if self.read_only(Text::TemplateName) {
            pane = pane
                .child(rows::hint(
                    "templates-name-escaped",
                    "This name contains hidden formatting characters, shown as escape codes. Click Replace name to \
                     change it.",
                    palette,
                ))
                .child(
                    div().flex().child(
                        Button::new(
                            "templates-replace-name",
                            "Replace name",
                            HoverHelp::tooltip("Clear the name so you can type a new one"),
                            Role::Button,
                        )
                        .tier(Tier::Neutral)
                        .busy(busy)
                        .on_click(on_editor(&drawn, |editor, window, cx| {
                            editor.replace_name(window, cx)
                        })),
                    ),
                );
        }
        pane = pane
            .child(self.quick_state(bindings, palette, cx))
            .child(switch);
        if self.previous.is_some() && self.baseline.fields.kind.is_none() && fields.kind.is_some() {
            pane = pane.child(rows::hint(
                "templates-inferred",
                "This older template doesn't set a launch mode yet. Saving will store the Agent or Command choice \
                 shown above.",
                palette,
            ));
        }
        pane = pane.child(
            div()
                .text_size(metrics::TEXT_MD)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::color(palette.fg_1))
                .child("Sets"),
        );
        let pane = pane
            .children(field_rows)
            .child(self.add_area(busy, &drawn, palette))
            .child(rows::hint(
                "templates-fields-hint",
                "Fields not shown are left as is. Another template can supply choices this one leaves out.",
                palette,
            ))
            .child(self.footer(departure, weak, palette, window, cx));
        // Tracked only so the leave question can ask whether a control is inside the pane. `Keep` means the pane itself
        // leaves clicks beside a field to the dialog's empty-space rule (R-K8WN2).
        focus::track(pane, &self.pane_focus, focus::OnPress::Keep).into_any_element()
    }

    /// The heading row: "Edit template" or "New template", and "Unsaved changes" while the draft differs from its
    /// baseline. Keep the card return stop mounted while focused even if the last discard action goes away.
    fn heading(
        &self,
        palette: &Palette,
        has_discard: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let title = if self.previous.is_some() {
            "Edit template"
        } else {
            "New template"
        };
        let heading = div().id("templates-editor-title");
        let heading = if has_discard || self.card_return.is_focused(window) {
            crate::components::return_stop(
                heading,
                "templates-editor-title",
                &self.card_return,
                Role::Label,
                title.into(),
                crate::components::Ring {
                    ink: None,
                    inset_x: px(-2.),
                    inset_y: px(-2.),
                    radius: metrics::RADIUS_SM,
                },
                window,
                cx,
            )
        } else {
            heading.role(Role::Label).aria_label(title)
        };
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .child(
                heading
                    .text_size(px(HEADING_TEXT))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme::color(palette.fg_0))
                    .child(title),
            )
            .children(self.dirty().then(|| {
                div()
                    .id("templates-unsaved")
                    .role(Role::Label)
                    .aria_label("Unsaved changes")
                    .debug_selector(|| "templates-unsaved".into())
                    .text_size(metrics::TEXT_SM)
                    .text_color(theme::color(palette.warn))
                    .child("Unsaved changes")
            }))
    }

    /// The quick-launch line (`.templates-quick-state`): whether the saved template holds ⚡, and otherwise whether the
    /// draft could. A marked template is judged as the store has it now, since that is what the shortcut uses until
    /// Save, also after an agent changed it while it is open here; an unmarked one on the draft, which is what the user
    /// is preparing to mark. The bolt acts on the saved copy, so a draft may need saving first.
    fn quick_state(
        &self,
        bindings: &Bindings,
        palette: &Palette,
        cx: &App,
    ) -> impl IntoElement + use<> {
        let stored = self.stored(cx);
        let can_mark_now = stored.as_ref().is_some_and(shortcuts::may_mark);
        let stored = stored
            .as_ref()
            .map_or(&self.baseline.fields, |template| &template.fields);
        let text = match self.previous.as_deref() {
            // Even after the user repairs the draft, the shortcut still points to the stored template until Save.
            Some(previous)
                if bindings.is_marked(previous)
                    && stored.agent.is_some_and(|agent| agent.is_retired()) =>
            {
                "⚡ Marked for quick launch, but it needs fixing before you can use it.".to_owned()
            }
            Some(previous) if bindings.is_marked(previous) && !quick_launch_eligible(stored) => {
                format!(
                    "⚡ Marked for quick launch, but it can't launch on its own. {} opens the session launcher with \
                     it applied.",
                    super::QUICK_LAUNCH_SHORTCUT_NAME
                )
            }
            Some(previous) if bindings.is_marked(previous) => format!(
                "⚡ Quick launch: {} starts a session from this saved template.",
                super::QUICK_LAUNCH_SHORTCUT_NAME
            ),
            _ if self
                .draft
                .fields
                .agent
                .is_some_and(|agent| agent.is_retired()) =>
            {
                "Change or remove the agent type before using quick launch.".to_owned()
            }
            _ if quick_launch_eligible(&self.draft.fields) && !can_mark_now => {
                "Save this template, then click ⚡ in the list to mark it for quick launch."
                    .to_owned()
            }
            _ if quick_launch_eligible(&self.draft.fields) => {
                "Not marked for quick launch. Click ⚡ in the list to mark it.".to_owned()
            }
            _ => format!(
                "Can't be used for quick launch yet. {}",
                shortcuts::MARK_NEEDS
            ),
        };
        div()
            .id("templates-quick-state")
            .role(Role::Label)
            .aria_label(text.clone())
            .debug_selector(|| "templates-quick-state".into())
            .text_size(metrics::TEXT_SM)
            .text_color(theme::color(palette.fg_2))
            .child(text)
    }

    /// "+ Add field" and, while it is open, its menu (`.templates-add-menu`): every field the template's switch and
    /// agent type offer and it does not set yet, two to a line, in the editor's order. Explain how to
    /// get more choices under Don't switch, even if a location or name is still available.
    fn add_area(&self, busy: bool, drawn: &DrawnEditor, palette: &Palette) -> impl IntoElement {
        let toggle = Button::new(
            "templates-add",
            "+ Add field",
            HoverHelp::tooltip("Add a field to this template"),
            Role::Button,
        )
        .tier(Tier::Neutral)
        .focus(&self.add_focus)
        .expanded(self.add_open)
        .busy(busy)
        .on_click(on_editor(drawn, |editor, _, cx| {
            if editor.writing.is_none() {
                editor.add_open = !editor.add_open;
                cx.notify();
            }
        }));
        let area = div().flex().flex_col().child(div().flex().child(toggle));
        if !self.add_open {
            return area;
        }
        let offered: Vec<Field> = Field::ALL
            .into_iter()
            .filter(|field| !field.is_set(&self.draft.fields) && field.offered(&self.draft.fields))
            .collect();
        let items: Vec<AnyElement> = offered
            .iter()
            .map(|&field| {
                let noun = field.label().to_ascii_lowercase();
                Button::new(
                    format!("templates-add-{}", field.key()),
                    field.label(),
                    HoverHelp::tooltip(format!("Add {noun} to the template")),
                    Role::Button,
                )
                .tier(Tier::TemplateRow)
                .busy(busy)
                .on_click(on_editor(drawn, move |editor, window, cx| {
                    editor.add(field, window, cx)
                }))
                .into_any_element()
            })
            .collect();
        let mut lines = Vec::new();
        let mut items = items.into_iter();
        while let Some(first) = items.next() {
            let second = items.next().unwrap_or_else(|| div().into_any_element());
            lines.push(
                div()
                    .flex()
                    .gap(px(ADD_MENU_GAP))
                    .child(div().flex_1().min_w_0().child(first))
                    .child(div().flex_1().min_w_0().child(second)),
            );
        }
        let hint = if self.draft.fields.kind.is_none() {
            Some(rows::hint(
                "templates-add-switch-hint",
                "To add agent or command fields, choose Agent or Command above.",
                palette,
            ))
        } else if offered.is_empty() {
            Some(rows::hint(
                "templates-add-empty",
                "All available fields are already added.",
                palette,
            ))
        } else {
            None
        };
        area.child(
            div()
                .id("templates-add-menu")
                .role(Role::Group)
                .aria_label("Add field")
                .mt(px(ADD_MENU_PAD))
                .p(px(ADD_MENU_PAD))
                .flex()
                .flex_col()
                .gap(px(ADD_MENU_GAP))
                .rounded(metrics::RADIUS_SM)
                .border_1()
                .border_color(theme::color(palette.border_dialog))
                .bg(theme::color(palette.bg_1))
                .children(lines)
                .children(hint),
        )
    }

    /// The editor's own footer (`.templates-editor-footer`, the shared dialog footer's look inside the editor):
    /// Duplicate and Delete for a stored template, then Save, at its right. Save is busy, and so greyed and inert while
    /// keeping focus, when there is nothing unsaved and while any write of the dialog's is in flight (`busy`).
    fn footer(
        &mut self,
        departure: DepartureState,
        weak: &WeakEntity<TemplatesDialog>,
        palette: &Palette,
        window: &Window,
        cx: &App,
    ) -> impl IntoElement {
        let (pad_y, pad_x) = metrics::DIALOG_FOOTER_PAD;
        let busy = departure.busy;
        let band = div()
            .mt_auto()
            .py(pad_y)
            .px(pad_x)
            .flex()
            .flex_wrap()
            .justify_end()
            .gap(px(8.))
            .bg(theme::color(palette.bg_1))
            .border_t_1()
            .border_color(theme::color(palette.border_dim));
        // A row press can replace the editor before its old footer is redrawn.
        let name_focus = self.name_focus(cx);
        let save = Button::new(
            "templates-save",
            "Save",
            HoverHelp::tooltip("Save changes to this template").below(),
            Role::Button,
        )
        .tier(Tier::Primary)
        .focus(&self.save_focus)
        // `busy` is any write of the dialog's (this editor's, or a ⚡ or number-key write): they go one at a time.
        .busy(busy || !self.dirty())
        // Assistive technology hears that a busy button is unavailable, not why, so the name says when there is nothing
        // to save.
        .accessible_name(if self.dirty() {
            "Save"
        } else {
            "Save, no unsaved changes"
        })
        .on_click({
            let weak = weak.clone();
            let name_focus = name_focus.clone();
            move |_, window, cx| {
                let _ = weak.update(cx, |dialog, cx| {
                    if name_focus
                        .as_ref()
                        .is_some_and(|name| dialog.is_open_editor(name, cx))
                    {
                        dialog.save_editor(window, cx);
                    }
                });
            }
        });
        // Duplicate, for a stored template only, before Save, as the old footer ordered them.
        let duplicate = self.previous.is_some().then(|| {
            let weak = weak.clone();
            let name_focus = name_focus.clone();
            Button::new(
                "templates-duplicate",
                "Duplicate",
                HoverHelp::tooltip("Create an unsaved copy of this template").below(),
                Role::Button,
            )
            .tier(Tier::Neutral)
            .discards(departure.discards)
            .busy(busy)
            .on_click(move |_, window, cx| {
                let _ = weak.update(cx, |dialog, cx| {
                    if name_focus
                        .as_ref()
                        .is_some_and(|name| dialog.is_open_editor(name, cx))
                    {
                        dialog.duplicate(window, cx);
                    }
                });
            })
        });
        // GPUI can redraw to dispatch Enter while the user still sees a busy Delete. Capture availability too,
        // since a save can finish without changing either the stored name or the label.
        let delete = self.previous.clone().map(|name| {
            let weak = weak.clone();
            let kind = self.delete_kind(cx);
            let action = self.delete_frame.capture((name, kind), !busy, window);
            let (label, help) = match kind {
                DeleteKind::Restorable => (
                    "Delete",
                    "Delete this template. You have about 10 seconds to undo it, unless you close Templates or delete \
                     another template first.",
                ),
                DeleteKind::Permanent => (
                    "Delete permanently",
                    "Delete this template permanently. Undo isn't available because this template can't be re-saved \
                     as-is.",
                ),
            };
            Button::new("templates-delete", label, HoverHelp::tooltip(help).below(), Role::Button)
                .tier(Tier::Danger)
                // Undo restores the stored template only. Permanent deletion asks first.
                .discards(kind == DeleteKind::Restorable && (self.dirty() || departure.discards))
                .busy(busy)
                .on_click(move |_, window, cx| {
                    let (Some((name, kind)), Some(field)) = (action.shown(), name_focus.as_ref()) else {
                        return;
                    };
                    let _ = weak.update(cx, |dialog, cx| {
                        if dialog.is_open_editor(field, cx) {
                            dialog.delete_editor(name, *kind, window, cx);
                        }
                    });
                })
        });
        band.children(duplicate).children(delete).child(save)
    }
}

/// Mirror `text`, typed into the input `which`, into `draft`, as the old editor's inputs did: an empty model or resume
/// command is the reset, an empty wrapper prefix is "no prefix", a wrapper prefix that does not split stays as typed
/// beside the last one that did, Custom words that do not parse are none, and the destination keeps its kind.
fn apply_text(draft: &mut Draft, which: Text, text: String) {
    let fields = &mut draft.fields;
    match which {
        Text::TemplateName => draft.name = text,
        Text::Flags => fields.permission_flags = farhelm_proto::split_permission_flags(&text).ok(),
        Text::Field(Field::Command) => fields.command = Some(text),
        Text::Field(Field::Model) => fields.model = Some((!text.is_empty()).then_some(text)),
        Text::Field(Field::Effort) => fields.effort = Some((!text.is_empty()).then(|| text.into())),
        Text::Field(Field::Resume) => {
            fields.resume_command = Some((!text.is_empty()).then_some(text));
        }
        Text::Field(Field::Prompt) => fields.prompt = Some(text),
        Text::Field(Field::Name) => fields.name = Some(text),
        Text::Field(Field::Destination) => {
            fields.destination = Some(match fields.destination {
                Some(TemplateDestination::Github(_)) => TemplateDestination::Github(text),
                Some(TemplateDestination::Folder(_)) | None => TemplateDestination::Folder(text),
            });
        }
        Text::Field(Field::Wrapper) => {
            if text.is_empty() {
                fields.wrapper_prefix = Some(None);
                draft.wrapper_input = None;
            } else {
                match farhelm_proto::split_wrapper_prefix(&text) {
                    Ok(words) => {
                        fields.wrapper_prefix = Some(Some(words));
                        draft.wrapper_input = None;
                    }
                    Err(_) => draft.wrapper_input = Some(text),
                }
            }
        }
        Text::Field(
            Field::Yolo | Field::Agent | Field::Permissions | Field::Container | Field::Host,
        ) => {}
    }
}

/// What sets one text input apart: its element id (which tests and the test bridge find it by), its label (its
/// accessible name, and the words above it), its hover help, its placeholder and whether it shows shell text or a path
/// in the monospace face, as the old `.templates-code` inputs did.
pub(super) struct TextSpec {
    pub(super) id: &'static str,
    pub(super) label: &'static str,
    pub(super) help: &'static str,
    pub(super) placeholder: Option<&'static str>,
    pub(super) monospace: bool,
}

/// The [`TextSpec`] of `which` while the draft holds `fields`: the destination's follows its kind (a repository or a
/// folder path).
pub(super) fn spec(which: Text, fields: &TemplateFields) -> TextSpec {
    let (id, label, help, placeholder, monospace) = match which {
        Text::TemplateName => (
            "templates-name",
            "Name",
            "Template name: use tl:name to apply it in New session",
            Some("my-claude"),
            false,
        ),
        Text::Flags => (
            "templates-flags",
            "Permission flags",
            "Your flags replace Farhelm's permission flags. Farhelm doesn't check them and treats the session as YOLO.",
            None,
            true,
        ),
        Text::Field(Field::Command) => (
            "templates-command",
            "Command",
            "Shell command to fill into the session launcher",
            Some("agent-tool {farhelm_args}"),
            true,
        ),
        Text::Field(Field::Model) => (
            "templates-model",
            "Model",
            "Type a model ID without spaces, or pick from the suggestions below.",
            Some("Default, or type a model ID"),
            false,
        ),
        Text::Field(Field::Effort) => (
            "templates-effort",
            "Effort",
            "Custom effort: lowercase letters, digits, hyphens and underscores",
            Some("Default, or type an effort"),
            true,
        ),
        Text::Field(Field::Wrapper) => (
            "templates-wrapper",
            "Wrapper prefix",
            "Wrapper prefix: Bash text before the launch command. Quotes and expansions keep their shell meaning. \
             There are no placeholders.",
            Some("with-endpoint --profile work --"),
            true,
        ),
        Text::Field(Field::Resume) => (
            "templates-resume",
            "Resume command",
            "Command used to resume a session. Leave blank to use the default.",
            Some("Default, or agent-tool --resume {conversation} {farhelm_args}"),
            true,
        ),
        Text::Field(Field::Prompt) => (
            "templates-prompt",
            "Initial prompt",
            "Initial prompt: the first message on each launch from this template",
            None,
            false,
        ),
        Text::Field(Field::Name) => (
            "templates-session-name",
            "Session name",
            "Name to give sessions started from this template",
            Some("review"),
            false,
        ),
        Text::Field(Field::Destination)
            if matches!(fields.destination, Some(TemplateDestination::Github(_))) =>
        {
            (
                "templates-destination",
                "Repository",
                "Repository: each session gets a managed checkout",
                Some("owner/name"),
                false,
            )
        }
        Text::Field(Field::Destination) => (
            "templates-destination",
            "Folder path",
            "Working folder on the selected host. Use an absolute path, ~, or a path starting with ~/.",
            Some("/path/to/project"),
            true,
        ),
        // Choices, which have no input; never asked for.
        Text::Field(
            Field::Yolo | Field::Agent | Field::Permissions | Field::Container | Field::Host,
        ) => ("templates-choice", "", "", None, false),
    };
    TextSpec {
        id,
        label,
        help,
        placeholder,
        monospace,
    }
}

/// A text input for `which`, subscribed so the user's edits reach the editor, with its [`TextSpec`]'s placeholder. The
/// prompt is the growing box, four rows at the start (R-FFS9P: "The initial prompt box grows with its text up to a
/// cap and then scrolls"); every other input is one line. Only editable one-line inputs report Enter.
fn make_input(
    which: Text,
    fields: &TemplateFields,
    window: &mut Window,
    cx: &mut Context<TemplatesDialog>,
) -> Input {
    let state = if which == Text::Field(Field::Prompt) {
        TextInputState::new_growing(PROMPT_ROWS, window, cx)
    } else {
        TextInputState::new(window, cx)
    };
    if let Some(placeholder) = spec(which, fields).placeholder {
        state.set_placeholder(placeholder, window, cx);
    }
    let events = state.subscribe(
        window,
        cx,
        move |dialog: &mut TemplatesDialog, event, window, cx| {
            let Some(editor) = dialog.editor.as_mut() else {
                return;
            };
            match event {
                TextInputEvent::Changed => editor.typed(which, window, cx),
                TextInputEvent::Submitted { held: false }
                    if !editor.is_writing() && !editor.read_only(which) && editor.dirty() =>
                {
                    // A clean Enter mustn't reach save_editor, which clears the dialog's last Undo refusal.
                    dialog.save_editor(window, cx);
                }
                TextInputEvent::Submitted { .. } => {}
            }
        },
    );
    Input {
        state,
        loaded: None,
        edited: false,
        _events: events,
    }
}

/// The path for PUT and DELETE is `/api/templates/{name}`, or `/api/templates?name=` for a name holding `/` or
/// `\`, since the UI channel refuses a path segment that encodes a separator (R-B39R9) and the helm serves both forms
/// alike (R-HQ281). New names cannot hold separators (R-G1759), but a stored one must stay editable and deletable.
/// Returns `None` for an empty name, `.` or `..`. None can identify a path segment. Save's shape check rejects all
/// three before building a path. Delete sends no command for them.
fn template_path(name: &str) -> Option<ApiPath> {
    if name.contains(['/', '\\']) {
        ApiPath::api(&["templates"])
            .and_then(|path| path.with_query(&[("name", name)]))
            .ok()
    } else {
        ApiPath::api(&["templates", name]).ok()
    }
}

/// Delete runs as a save on the stored name's key so another editor write cannot supersede it.
fn delete_command(name: &str) -> Option<Command> {
    let path = template_path(name)?;
    Some(Command::new(
        Work::Save,
        Method::Delete,
        path,
        None,
        "DELETE /api/templates/[template]",
    ))
}

/// Send both names in the body so even a stored name containing a path separator works (R-HQ281, R-B39R9).
/// Leave shortcuts out of the request so a stale preferences snapshot cannot affect the rename (R-HQ281).
fn rename_command(from: &str, template: &LaunchTemplate) -> Option<Command> {
    let body = serde_json::to_value(RenameTemplateRequest {
        from: from.to_owned(),
        to: template.name.clone(),
        fields: template.fields.clone(),
    })
    .ok()?;
    Some(Command::new(
        Work::Save,
        Method::Post,
        ApiPath::api(&["template-rename"]).ok()?,
        Some(body),
        "POST /api/template-rename",
    ))
}

/// Create or replace one template with the whole draft. PUT takes no precondition (R-TY8RF).
pub(super) fn save_command(template: &LaunchTemplate) -> Option<Command> {
    let path = template_path(&template.name)?;
    let body = serde_json::to_value(&template.fields).ok()?;
    Some(Command::new(
        Work::Save,
        Method::Put,
        path,
        Some(body),
        "PUT /api/templates/[template]",
    ))
}

/// The editor a frame drew, as that frame's controls reach it: the dialog, plus the drawn editor's identity (its name
/// field's focus handle, compared the way [`TemplatesDialog::is_open_editor`] compares it for Save and Duplicate).
///
/// A press is dispatched against the frame the user saw, and a list row's press can open another template before the
/// old editor's controls are drawn again. Reaching "the dialog's open editor" alone, a press on the old editor's ✕, a
/// radio choice or an "+ Add field" item then landed on the newly opened template's draft: an edit the user never made
/// there, which stayed in its unsaved draft until discarded or saved. Every non-footer control goes through this, so
/// one identity check covers them all (input acts on the frame shown, R-G9KB0).
#[derive(Clone)]
pub(super) struct DrawnEditor {
    dialog: WeakEntity<TemplatesDialog>,
    /// The drawn editor's name field. An open editor always has one (its inputs are made with it and never drop it);
    /// were it ever `None`, it would match no editor and the controls would simply do nothing.
    name: Option<FocusHandle>,
}

impl DrawnEditor {
    /// The editor `editor` as this frame draws it, reached through `dialog`.
    pub(super) fn new(dialog: &WeakEntity<TemplatesDialog>, editor: &Editor, cx: &App) -> Self {
        DrawnEditor {
            dialog: dialog.clone(),
            name: editor.name_focus(cx),
        }
    }

    /// The catalog belongs to the dialog, but a Retry press still belongs to the editor that drew it.
    /// Check the same identity for dialog actions as for edits.
    fn with_dialog(
        &self,
        cx: &mut App,
        act: impl FnOnce(&mut TemplatesDialog, &mut Context<TemplatesDialog>),
    ) {
        let _ = self.dialog.update(cx, |dialog, cx| {
            if self
                .name
                .as_ref()
                .is_some_and(|name| dialog.is_open_editor(name, cx))
            {
                act(dialog, cx);
            }
        });
    }
}

/// A click handler that runs `act` on the drawn editor, if the dialog still has it open.
pub(super) fn on_editor(
    drawn: &DrawnEditor,
    act: impl Fn(&mut Editor, &mut Window, &mut Context<TemplatesDialog>) + 'static,
) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
    let drawn = drawn.clone();
    move |_, window, cx| with_editor(&drawn, window, cx, &act)
}

/// Run `act` on the drawn editor and redraw, if the dialog is still open and that editor is still the one it has open.
/// A press on an editor another one has replaced does nothing (see [`DrawnEditor`]).
pub(super) fn with_editor(
    drawn: &DrawnEditor,
    window: &mut Window,
    cx: &mut App,
    act: impl FnOnce(&mut Editor, &mut Window, &mut Context<TemplatesDialog>),
) {
    drawn.with_dialog(cx, |dialog, cx| {
        if let Some(editor) = dialog.editor.as_mut() {
            act(editor, window, cx);
        }
        cx.notify();
    });
}
