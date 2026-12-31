//! One credential's editor, drawn in place of the Credentials overview: Back, Name, the write-only token, the line
//! naming the recipes and SSH hosts that use it, the storage warning, and Delete, Cancel and Save.
//!
//! Ported from the old app's `CredentialEditor` (`credentials_settings.rs` at reference commit `24bc0580`), with its
//! words; the rules are in the parent module's docs ([`super`]). The old editor's agent login choice, its `auth.json`
//! box and its file picker are gone with agent subscription logins.
//!
//! The answers and operation outcomes sit in Settings' pinned footer. Delete asks there too, in the buttons' place,
//! whatever **Skip session confirmations** says (R-RW2E7): Farhelm never shows a saved token again, and Delete sits
//! beside Cancel and Save, so one slip could cost the only copy. The question starts on Cancel (R-4PAGG).

use farhelm_helm_client::Method;
use farhelm_proto::credentials::{Credential, CredentialKind};
use gpui::{
    AnyElement, App, Context, Entity, FocusHandle, FontWeight, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, Role, StatefulInteractiveElement as _, Styled as _,
    Subscription, WeakEntity, Window, div, px,
};

use super::super::choices;
use super::{
    Credentials, EditorClose, Group, in_use, malformed, save_command, storage_warning, usage,
};
use crate::components::{Button, HoverHelp, TextInput, TextInputEvent, TextInputState, Tier};
use crate::drafts::DraftInput;
use crate::focus::{self, Mark};
use crate::host_text::{HostSentence, HostText};
use crate::operations::{NotStarted, OpKey, Outcome};
use crate::prompt::{self, Answer, Inline, Question};
use crate::session;
use crate::theme;

/// `.credential-editor`'s gap between its parts.
const EDITOR_GAP: f32 = 12.;

/// One credential's editor (see the parent module's docs). A view of its own, dropped by Back, Cancel, a done save or
/// delete, or the dialog closing. Back and Cancel are unavailable while a save or the Delete is out (R-32JTB:
/// waiting for the helm's round trip is expected), so while the dialog stays open the editor that sent a
/// request is still the open one when the reply comes; only closing the dialog leaves that request to finish in the
/// operation store without it.
pub(in crate::settings) struct Editor {
    pub(in crate::settings) save_receipt: crate::settings::editing::SaveReceipt,
    parent: WeakEntity<Credentials>,
    group: Group,
    kind: CredentialKind,
    /// The saved credential being replaced, or `None` for a new one.
    existing: Option<Credential>,
    name: TextInputState,
    /// The token the user enters, in a masked line.
    secret: DraftInput,
    /// Why the last Save or Delete did not happen (the editor's own check or the helm's refusal), with the secret as it
    /// stood then. Shown while the secret is unchanged ([`Editor::error`]), so an edit of the secret drops it as the old
    /// editor's `oninput` did; an edit of the name drops it outright. Replaced by the next Save or Delete.
    error: Option<(HostText, String)>,
    /// A refused Delete can leave no draft to stop Close. Remember it until the
    /// editor or overview draws the reason, even if search hides both for a while.
    unseen_delete: std::cell::Cell<bool>,
    /// Whether the editor's Delete is out.
    deleting: bool,
    /// The Delete question, while it is up in the footer's place, frozen on the credential's name.
    delete_question: Option<Inline<String>>,
    /// Delete's focus handle. The question replaces the button while it is up, and an answer returns focus to what
    /// held it when the question opened, so the handle has to outlive the frames that do not draw the button.
    delete_focus: FocusHandle,
    /// The name field's edits, which drop the last error. The secret field has no such watch of the editor's own: a
    /// text field's state takes one subscription (`TextInputState::subscribe`), which the draft holds, and a second one
    /// would never see an edit. The editor compares the draft's value for errors instead.
    _name_edits: Subscription,
}

impl Editor {
    pub(super) fn new(
        parent: WeakEntity<Credentials>,
        group: Group,
        existing: Option<Credential>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let kind = existing
            .as_ref()
            .map_or(group.words().kind, |credential| credential.kind);
        let name = TextInputState::new(window, cx);
        if let Some(existing) = &existing {
            name.set_text(existing.name.clone(), window, cx);
            name.set_read_only(true, cx);
        }
        let name_edits = name.subscribe(window, cx, |editor: &mut Self, event, _, cx| {
            if let TextInputEvent::Changed = event {
                editor.error = None;
                cx.notify();
            }
        });
        Editor {
            save_receipt: crate::settings::editing::SaveReceipt::default(),
            parent,
            group,
            kind,
            secret: Self::secret_input(existing.is_some(), window, cx),
            existing,
            name,
            error: None,
            unseen_delete: Default::default(),
            deleting: false,
            delete_question: None,
            delete_focus: cx.focus_handle().tab_stop(true),
            _name_edits: name_edits,
        }
    }

    /// The placeholder distinguishes a saved token from an empty new entry without revealing the token.
    fn secret_input(replacing: bool, window: &mut Window, cx: &mut Context<Self>) -> DraftInput {
        let state = TextInputState::new_masked(window, cx);
        let placeholder = if replacing {
            "Token saved; paste a new one to replace it"
        } else {
            "Paste the token"
        };
        state.set_placeholder(placeholder, window, cx);
        // Enter saves nothing: the old editor's fields sat in no form, so Enter in its token field did nothing.
        DraftInput::new(
            "",
            state,
            |editor: &mut Self| &mut editor.secret,
            |_, _, _| {},
            window,
            cx,
        )
    }

    /// The token as typed, which Save sends and the error line compares against.
    fn secret_value(&self) -> &str {
        self.secret.draft().value()
    }

    /// Record `words` as why the last action did not happen, against the secret as it stands now.
    fn fail(&mut self, words: HostText) {
        self.unseen_delete.set(false);
        self.error = Some((words, self.secret_value().to_owned()));
    }

    /// A new attempt or an edit can retire the error before the next draw.
    pub(in crate::settings) fn unseen_delete_refusal(&self) -> bool {
        self.unseen_delete.get() && self.error().is_some()
    }

    /// Search can leave the editor behind the overview. Both pages have room for the same
    /// refusal, even though only the editor gets its actions.
    pub(in crate::settings) fn draw_error(&self, cx: &App) -> Option<AnyElement> {
        let reason = self.error()?;
        self.unseen_delete.set(false);
        Some(choices::failure_outcome("credential-error", reason, cx).into_any_element())
    }

    /// The error to show: the last one, while the secret is still what it was when it came.
    fn error(&self) -> Option<&HostText> {
        self.error
            .as_ref()
            .filter(|(_, secret)| secret == self.secret_value())
            .map(|(words, _)| words)
    }

    /// Where focus starts when the editor opens: the name for a new credential, the secret for a saved one, whose name
    /// is fixed. The old editor put it on its title, which here is not a control.
    pub(in crate::settings) fn start(&self, cx: &App) -> FocusHandle {
        if self.existing.is_some() {
            self.secret.input().focus_handle(cx)
        } else {
            self.name.focus_handle(cx)
        }
    }

    /// The entry field's text and the value Save would use, read from the state: a masked field's accessible value is
    /// its mask characters.
    #[cfg(test)]
    pub(in crate::settings) fn secret(&self, cx: &App) -> (String, String) {
        (
            self.secret.input().text(cx).to_string(),
            self.secret_value().to_owned(),
        )
    }

    fn replacing(&self) -> bool {
        self.existing.is_some()
    }

    /// Whether Save, Delete, Back and Cancel take no press: while a save or the Delete is out.
    fn busy(&self) -> bool {
        self.secret.draft().is_saving() || self.deleting
    }

    /// Whether the editor's Delete is out, which holds a close ([`crate::settings::SettingsDialog::forms_busy`]).
    pub(in crate::settings) fn deleting(&self) -> bool {
        self.deleting
    }

    /// The name the editor saves under: the saved one, or what was typed.
    fn name(&self, cx: &App) -> String {
        match &self.existing {
            Some(existing) => existing.name.clone(),
            None => self.name.text(cx).to_string(),
        }
    }

    /// The edited golden fills the masked field with a synthetic value so Save is available.
    #[cfg(test)]
    pub(in crate::settings) fn secret_for_golden(&self) -> TextInputState {
        self.secret.input().clone()
    }

    /// The stored secret is write-only. An existing credential's only edit is a replacement paste; a new credential
    /// also has an editable name.
    pub(in crate::settings) fn edit_state(&self, cx: &App) -> crate::settings::editing::EditState {
        let dirty =
            !self.secret_value().is_empty() || (!self.replacing() && !self.name(cx).is_empty());
        crate::settings::editing::EditState::of(
            self.secret.draft().is_saving(),
            !self.deleting && dirty,
        )
    }

    /// The token's edit revision and the name it saves under, so a close question can tell a later edit apart
    /// without holding the secret's bytes.
    pub(in crate::settings) fn edit_revision(&self, cx: &App) -> (u64, String) {
        (self.secret.edit_revision(), self.name(cx))
    }

    /// Save the named credential and report whether its own operation was admitted.
    pub(in crate::settings) fn save(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let replacing = self.replacing();
        if self.busy() {
            return false;
        }
        let secret = self.secret_value().to_owned();
        let name = self.name(cx);
        let kind = self.kind;
        if let Some(problem) = malformed(&name, kind, replacing, &secret) {
            self.fail(HostText::from_host(problem));
            cx.notify();
            return false;
        }
        let mark = Mark::take(cx);
        let group = self.group;
        let saving = name.clone();
        let started = DraftInput::save(
            self,
            |editor| &mut editor.secret,
            &OpKey::credential(&name),
            move |_| save_command(&saving, kind, replacing, &secret),
            window,
            cx,
            move |editor, settled, cx| {
                editor.name.set_read_only(editor.replacing(), cx);
                // Asked before the receipt settles, which takes the close's continuations.
                let closing = editor.save_receipt.close_press();
                editor.save_receipt.settle(&settled.outcome, cx);
                match &settled.outcome {
                    Outcome::Done(body) => {
                        // Creation has no delivery report. An unreadable acknowledgement
                        // doesn't establish that a previous delivery problem cleared either.
                        let reason = if replacing {
                            body.clone()
                                .and_then(|body| serde_json::from_value(body).ok())
                                .map(EditorClose::Replaced)
                                .unwrap_or(EditorClose::SavedWithoutReport)
                        } else {
                            EditorClose::SavedWithoutReport
                        };
                        let _ = editor.parent.update(cx, |parent, cx| {
                            parent.close_editor(group, reason, closing, &mark, None, cx)
                        });
                    }
                    Outcome::Refused(refusal) => editor.fail(refusal.words.clone()),
                    Outcome::Accepted(_) => {}
                }
            },
        );
        if started.is_ok() {
            // Only Settings' "Save changes before closing?" can save while the Delete question owns the footer. Its
            // answer is the newer decision, so the question goes unanswered (R-T2QB1).
            self.delete_question = None;
            self.name.set_read_only(true, cx);
        }
        let sent = started.is_ok();
        self.started(started, cx);
        sent
    }

    /// The saved credential, while Delete is available: `None` for a new one, while busy, or while a recipe or an
    /// ordinary SSH host uses it (R-CQFT2), when Delete is drawn unavailable or not at all.
    fn deletable(&self) -> Option<&Credential> {
        self.existing
            .as_ref()
            .filter(|existing| !self.busy() && !in_use(existing))
    }

    /// Delete: ask the inline question in the footer's place (the module docs). Nothing while Delete is unavailable.
    fn ask_delete(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(name) = self.deletable().map(|existing| existing.name.clone()) else {
            return;
        };
        let mark = Mark::take(cx);
        let question = Question::new(
            "Delete this credential?",
            Answer::new(
                "Delete",
                HoverHelp::tooltip("Delete this saved credential"),
                Tier::Danger,
            ),
            name.clone(),
        )
        .line(
            HostSentence::new("credential-delete-consequence")
                .text("Delete ")
                .host(&HostText::from_host(name))
                .text("? Farhelm can't show or restore its token."),
        )
        .cancel_answer(Answer::new(
            "Cancel",
            HoverHelp::tooltip("Keep this credential"),
            Tier::Neutral,
        ))
        .starts_on_cancel();
        let editor = cx.weak_entity();
        self.delete_question = Some(prompt::ask_inline(
            question,
            &mark,
            move |name, _, cx| {
                let _ = editor.update(cx, |editor, cx| editor.delete(&name, cx));
            },
            window,
            cx,
        ));
        cx.notify();
    }

    /// The confirmed Delete of the credential `name`, the one its question was frozen on, under its key. Sends nothing
    /// if Delete became unavailable while the question was open, because a fresh read shows a recipe or SSH host using
    /// the credential now: the footer's buttons are back then, and the editor says why Delete is unavailable.
    fn delete(&mut self, name: &str, cx: &mut Context<Self>) {
        if self
            .deletable()
            .is_none_or(|existing| existing.name != name)
        {
            return;
        }
        let Some(operations) = session::current_operations(cx) else {
            return;
        };
        let command = match super::path(Some(name)) {
            Ok(path) => super::command(Method::Delete, path, None),
            Err(error) => {
                tracing::debug!(?error, "credential delete not built");
                return;
            }
        };
        let deleted = name.to_owned();
        let key = OpKey::credential(name);
        let mark = Mark::take(cx);
        let group = self.group;
        let editor = cx.weak_entity();
        let parent = self.parent.clone();
        let started = operations.update(cx, |operations, cx| {
            operations.start(&key, command, cx, move |settled, cx| {
                let refused = matches!(settled.outcome, Outcome::Refused(_));
                // Before the editor goes: a close waiting on this Delete resumes after this completion.
                let _ = editor.update(cx, |editor, cx| {
                    editor.save_receipt.settled_other(refused, cx)
                });
                match settled.outcome.clone() {
                    Outcome::Done(_) => {
                        let _ = parent.update(cx, |parent, cx| {
                            parent.close_editor(
                                group,
                                EditorClose::Deleted(deleted),
                                None,
                                &mark,
                                None,
                                cx,
                            )
                        });
                    }
                    Outcome::Refused(refusal) => {
                        let _ = editor.update(cx, |editor, cx| {
                            editor.deleting = false;
                            editor.fail(refusal.words);
                            editor.unseen_delete.set(true);
                            cx.notify();
                        });
                    }
                    Outcome::Accepted(_) => {}
                }
            })
        });
        if started.is_ok() {
            self.deleting = true;
        }
        self.started(started, cx);
    }

    /// After a Save or Delete was asked: a started one drops the last error. Nothing else works on the credential's
    /// key while the editor is open (Save and Delete wait for each other, and a close waits for both), so the store
    /// never refuses one as busy and there is no busy line to show.
    fn started(&mut self, started: Result<(), NotStarted>, cx: &mut Context<Self>) {
        match started {
            Ok(()) => self.error = None,
            Err(not_started) => tracing::debug!(?not_started, "credential not saved"),
        }
        cx.notify();
    }

    /// Back and Cancel discard only the draft. Once a write starts, its reply decides
    /// whether to close the editor or keep the draft for correction (R-PEX44).
    fn leave(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy() {
            return;
        }
        let mark = Mark::take(cx);
        let group = self.group;
        let _ = self.parent.update(cx, |parent, cx| {
            parent.close_editor(group, EditorClose::Left, None, &mark, Some(window), cx)
        });
    }

    /// Keep the editor's commands and their outcomes in the dialog footer, or the Delete question in the commands'
    /// place, which the last value says. The overview's hidden key draft keeps its state but does not take over these
    /// buttons while the editor is open.
    pub(in crate::settings) fn footer(
        editor: &Entity<Editor>,
        dialog: WeakEntity<crate::settings::SettingsDialog>,
        save_loop_active: bool,
        cx: &App,
    ) -> (AnyElement, Option<AnyElement>, bool) {
        let this = editor.read(cx);
        let weak = editor.downgrade();
        let replacing = this.replacing();
        let busy = this.busy();
        let in_use = this.existing.as_ref().is_some_and(in_use);
        let delete = replacing.then(|| {
            let weak = weak.clone();
            Button::new(
                "credential-delete",
                "Delete",
                HoverHelp::tooltip("Delete this saved credential"),
                Role::Button,
            )
            .tier(Tier::DangerGhost)
            .focus(&this.delete_focus)
            .disabled(in_use)
            .busy(busy)
            .on_click(move |_, window, cx| {
                let _ = weak.update(cx, |editor, cx| editor.ask_delete(window, cx));
            })
        });
        let cancel = {
            let weak = weak.clone();
            Button::new(
                "credential-cancel",
                "Cancel",
                HoverHelp::tooltip("Close without saving"),
                Role::Button,
            )
            .tier(Tier::Ghost)
            .discards(this.edit_state(cx) == crate::settings::editing::EditState::Dirty)
            .disabled(busy)
            .on_click(move |_, window, cx| {
                let _ = weak.update(cx, |editor, cx| editor.leave(window, cx));
            })
        };
        let blank = this.secret_value().trim().is_empty();
        let save = Button::new(
            "credential-save",
            "Save",
            HoverHelp::tooltip("Save this credential"),
            Role::Button,
        )
        .tier(Tier::Primary)
        .disabled(blank)
        // Busy, not disabled, while saving, so a clicked Save keeps focus (R-7P3DR).
        .busy(busy || (!blank && save_loop_active))
        .on_click(move |_, window, cx| {
            if crate::settings::editor_save_blocked(&dialog, cx) {
                return;
            }
            // The field can be cleared before the disabled button is drawn.
            let _ = weak.update(cx, |editor, cx| {
                if !editor.secret_value().trim().is_empty() {
                    editor.save(window, cx);
                }
            });
        });

        // The pinned action row sizes its children by their contents. Give the whole question the available width so
        // its consequence wraps inside the footer, as the recipe and custom agent editors do.
        let question = this
            .delete_question
            .as_ref()
            .filter(|question| question.is_open(cx))
            .map(|question| div().min_w_0().w_full().child(question.clone()));
        let confirming = question.is_some();
        let row = question.unwrap_or_else(|| {
            div()
                .flex()
                .justify_end()
                .gap(px(8.))
                .children(delete)
                .child(cancel)
                .child(save)
        });
        let error = this.draw_error(cx);
        let outcome = (error.is_some() || busy).then(|| {
            let palette = theme::palette(cx);
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .children(error)
                .children(busy.then(|| {
                    // The same line for both kinds of work, naming the one that is out.
                    let progress = if this.deleting {
                        "Deleting…"
                    } else {
                        "Saving…"
                    };
                    choices::outcome_line(
                        "credential-saving",
                        Role::Status,
                        theme::color(palette.fg_0),
                    )
                    .aria_label(progress)
                    .child(progress)
                }))
                .into_any_element()
        });
        (row.into_any_element(), outcome, confirming)
    }

    /// A fresh read listed `catalog`: a saved credential's editor takes its row, so the use line and Delete's
    /// availability follow it; the typed secret is untouched.
    pub(super) fn refresh(&mut self, catalog: &[Credential], cx: &mut Context<Self>) {
        let Some(existing) = &mut self.existing else {
            return;
        };
        if let Some(row) = catalog.iter().find(|row| row.name == existing.name)
            && row != existing
        {
            *existing = row.clone();
            cx.notify();
        }
    }
}

impl Render for Editor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Both exits drop the draft outright. Enter in either starting field leaves it alone,
        // including a new credential for which the user has only typed a name.
        let dirty = self.edit_state(cx) == crate::settings::editing::EditState::Dirty;
        if dirty {
            focus::card_fallback(&self.start(cx), window, cx);
        }
        let palette = theme::palette(cx);
        let weak = cx.weak_entity();
        let busy = self.busy();
        let replacing = self.replacing();
        let words = self.group.words();
        let title = match &self.existing {
            Some(existing) => format!("{}: {}", words.label, existing.name),
            None => words.new_title.to_owned(),
        };
        let in_use = self.existing.as_ref().is_some_and(in_use);

        let back = {
            let weak = weak.clone();
            Button::new(
                "credential-back",
                "‹ Credentials",
                HoverHelp::tooltip("Return to credentials without saving this draft"),
                Role::Button,
            )
            .tier(Tier::Neutral)
            .compact()
            .discards(dirty)
            .disabled(busy)
            .on_click(move |_, window, cx| {
                let _ = weak.update(cx, |editor, cx| editor.leave(window, cx));
            })
        };
        let name = choices::field_with_caption(
            "credential-name",
            TextInput::new(
                "credential-name",
                &self.name,
                "Name",
                HoverHelp::tooltip(
                    "How recipes and SSH hosts refer to this credential. Can't be changed after saving.",
                ),
            )
            .height(px(choices::FIELD_HEIGHT)),
            crate::settings::card::caption(
                "Name",
                !replacing && !self.name.text(cx).is_empty(),
                palette,
            ),
        );
        let secret = choices::field_with_caption(
            "credential-secret",
            TextInput::new(
                "credential-secret",
                self.secret.input(),
                "Token",
                HoverHelp::tooltip(if replacing {
                    "Paste a new token to replace the saved one"
                } else {
                    "Paste the value to save; Farhelm never shows it again"
                }),
            )
            .height(px(choices::FIELD_HEIGHT)),
            crate::settings::card::caption("Token", !self.secret_value().is_empty(), palette),
        );

        div()
            .id("credential-editor")
            .role(Role::Region)
            .aria_label(title.clone())
            .flex()
            .flex_col()
            .gap(px(EDITOR_GAP))
            .w_full()
            .min_w_0()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(back)
                    .child(
                        div()
                            .id("credential-editor-title")
                            .debug_selector(|| "credential-editor-title".to_owned())
                            .role(Role::Heading)
                            .aria_label(title.clone())
                            .text_size(theme::metrics::TEXT_MD)
                            .line_height(px(18.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::color(palette.fg_0))
                            .child(title),
                    ),
            )
            .child(crate::settings::card::rows([
                div().flex().flex_col().gap(px(EDITOR_GAP))
                    .child(name)
                    .child(secret)
                    // The help paragraph's look, around a sentence that may carry host names.
                    .child(
                        div()
                            .text_size(theme::metrics::TEXT_SM)
                            .line_height(px(choices::HELP_LINE_HEIGHT))
                            .text_color(theme::color(palette.fg_1))
                            .child(usage("credential-usage", self.existing.as_ref())),
                    ),
            ], cx))
            .child(storage_warning(
                "credential-storage-warning",
                "Farhelm stores this credential in plain text on the machine running the helm. Anyone who can read \
                 Farhelm's data folder can read it. Once saved, Farhelm won't show the value again.",
                cx,
            ))
            .children(in_use.then(|| {
                crate::settings::card::help(
                    "credential-delete-unavailable",
                    "Delete is unavailable while a recipe or SSH host uses this credential.",
                    cx,
                )
            }))
    }
}
