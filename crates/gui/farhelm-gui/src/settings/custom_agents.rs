//! Helm-wide custom agent registrations. The pushed catalog owns navigation, and each open editor owns its draft.
//!
//! Delete asks first with the shared inline question in the pinned footer, as a recipe's Delete does
//! (R-0WP18; `settings/recipes/editor/leaving.rs`). It starts on Cancel, because a
//! deleted registration is gone for good, and it is frozen on the registration's stable ID, which is what the Delete
//! sends, with the display name it had when asked. Escape on the question cancels it and keeps Settings open; focus
//! then returns to Delete, whose focus handle the editor keeps across the frames the question replaces it in. An
//! accepted "Save changes before closing?" takes an unanswered Delete question away and saves the draft, rather than
//! refusing the save while it is open: the newer question's answer wins (R-2805S). Keep editing
//! leaves the Delete question open. A recipe's Delete question follows the same rule, both for Settings' close and for
//! the recipe editor's own leave question (`leaving.rs`, and `Editor::started` in `settings/recipes/editor.rs`).

use farhelm_proto::custom_agents::{CustomAgent, validate_id};
use farhelm_proto::ui_channel::{ApiPath, Availability, Collection, Method};
use gpui::{
    AnyElement, App, AppContext as _, Context, Div, Entity, FocusHandle, InteractiveElement as _,
    IntoElement as _, ParentElement as _, Render, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, WeakEntity, Window, div, px,
};

use super::{
    Section, SettingsDialog, card, choices,
    editing::{self, EditState, SaveReceipt},
};
use crate::components::{
    Button, Checkbox, HoverHelp, TextInput, TextInputEvent, TextInputState, Tier,
};
use crate::focus::Mark;
use crate::host_text::{HostSentence, HostText, Line};
use crate::operations::{Command, NotStarted, OpKey, Outcome, Work};
use crate::prompt::{self, ActionFrame, Answer, Inline, Question};
use crate::{session, store::HelmStore, theme};

pub(super) const COMMAND_HELP: &str = "Program name on PATH (e.g. my-agent), absolute path (/opt/bin/my-agent), or ~/path. No spaces or arguments. Use a wrapper script to pass arguments. Farhelm uses this command as-is on every host, sandbox and container.";
pub(super) const RESUME_HELP: &str = "Pass --resume <id> to start with a conversation ID or restart a session. Sessions started from the Agent tab need this to restart. Command tab sessions use their own resume command.";
const REPORT_HELP: &str = "The agent calls farhelm custom-agent report-conversation --id <id> to report its conversation ID. Together with session resumption, this enables Restart.";
const CONTRACT_NOTE: &str = "Custom agents always run as YOLO (hosts that require confirmation for YOLO launches will ask first). Custom agent integration is still minimal and may change in future releases.";
const CUSTOM_AGENT_DOCS: &str = "https://farhelm.io/docs/agents/custom-agents/";

impl Section {
    /// A key with no ID belongs to Add. Other settings pages have no editor in this collection.
    pub(super) fn custom_agent_key(&self) -> Option<Option<String>> {
        match self {
            Self::CustomAgent(id) => Some(Some(id.clone())),
            Self::AddCustomAgent => Some(None),
            _ => None,
        }
    }

    pub(super) fn nav_button_id(&self) -> SharedString {
        match self {
            Self::CustomAgent(id) => format!("settings-section-custom-{id}").into(),
            _ => self.button_id().into(),
        }
    }

    /// The stable ID remains usable when a pushed rename changes the ordinary Settings label.
    pub(super) fn display_label(&self, cx: &App) -> Line {
        let Self::CustomAgent(id) = self else {
            return self.label().into();
        };
        HostSentence::new(SharedString::from(format!("custom-agent-name-{id}")))
            .host(&registration_name(id, cx))
            .into()
    }

    /// Explain the row's red mark by naming the page with the failed save.
    ///
    /// The registered name stays isolated from the surrounding tooltip words, including after a pushed rename.
    pub(super) fn nav_help(&self, label: &str, failed: bool, cx: &App) -> HoverHelp {
        let (before, after) = if failed {
            ("A save on the ", " page failed. Open it to see why.")
        } else {
            ("Show ", " settings")
        };
        match self {
            Self::CustomAgent(id) => HoverHelp::sentence(
                HostSentence::new(SharedString::from(format!("custom-agent-nav-help-{id}")))
                    .text(before)
                    .host(&registration_name(id, cx))
                    .text(after),
            ),
            _ => HoverHelp::tooltip(format!("{before}{label}{after}")),
        }
    }
}

/// A deleted registration's retained draft still has its stable ID to label it.
pub(super) fn registration_name(id: &str, cx: &App) -> HostText {
    let store = session::current_store(cx);
    let name = store
        .as_ref()
        .and_then(|store| store.read(cx).collections().get::<CustomAgent>(id))
        .map_or(id, |agent| agent.display_name.as_str());
    HostText::from_host(name)
}

/// What Settings' close question calls the draft of registration `id`: its display name as the helm pushes it, or,
/// when the helm no longer lists it (deleted elsewhere while a draft was kept) or lists it with no name, the name
/// `editor` last loaded, or else the stable ID. The sidebar names such a deleted draft by its ID
/// ([`registration_name`]), so the two can differ for it.
pub(super) fn close_name(id: &str, editor: &Editor, cx: &App) -> HostText {
    let store = session::current_store(cx);
    let pushed = store
        .as_ref()
        .and_then(|store| store.read(cx).collections().get::<CustomAgent>(id))
        .map(|agent| agent.display_name.clone())
        .filter(|name| !name.is_empty());
    let name = pushed
        .or_else(|| {
            editor
                .stored
                .as_ref()
                .map(|agent| agent.display_name.clone())
        })
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| id.to_owned());
    HostText::from_host(name)
}

/// Say why the list may be incomplete even while the editor can show a registration from the last successful read.
pub(super) fn catalog_notice(cx: &App) -> Option<AnyElement> {
    let store = session::current_store(cx)?;
    let meta = store
        .read(cx)
        .collections()
        .meta(Collection::CustomAgents)?;
    let Availability::Unavailable { error } = &meta.availability else {
        return None;
    };
    let sentence = HostSentence::new("custom-agent-catalog-reason")
        .text("Could not load custom agents: ")
        .host(&HostText::from_host(error.as_str()));
    Some(
        choices::outcome_line(
            "custom-agent-catalog-error",
            Role::Alert,
            theme::color(theme::palette(cx).danger),
        )
        .aria_label(sentence.accessible_name())
        .child(sentence)
        .into_any_element(),
    )
}

impl SettingsDialog {
    /// A removed registration keeps a navigation row only while this dialog still holds a draft for it.
    pub(super) fn custom_sections(&self, cx: &App) -> Vec<Section> {
        let mut sections = session::current_store(cx).map_or_else(Vec::new, |store| {
            store
                .read(cx)
                .collections()
                .ordered::<CustomAgent>()
                .into_iter()
                .map(|agent| Section::CustomAgent(agent.id.clone()))
                .collect()
        });
        sections.extend(self.custom_agents.iter().filter_map(|(key, editor)| {
            key.as_ref()
                .filter(|_| editor.read(cx).removed)
                .cloned()
                .map(Section::CustomAgent)
        }));
        sections
    }

    pub(super) fn open_custom_editor(
        &mut self,
        key: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.custom_agents.contains_key(&key) {
            return;
        }
        let definition = key.as_ref().and_then(|id| {
            let store = session::current_store(cx)?;
            store.read(cx).collections().get::<CustomAgent>(id).cloned()
        });
        if key.is_some() && definition.is_none() {
            return;
        }
        let parent = cx.weak_entity();
        let editor = cx.new(|cx| Editor::new(parent, definition, window, cx));
        cx.observe(&editor, |dialog, editor, cx| {
            if dialog.custom_editor() == Some(&editor) {
                dialog.finish_handover(cx);
            }
            cx.notify();
        })
        .detach();
        self.custom_agents.insert(key, editor);
    }

    pub(super) fn custom_editor(&self) -> Option<&Entity<Editor>> {
        self.custom_agents.get(&self.shown.custom_agent_key()?)
    }

    /// The shown custom agent page's footer row ([`Editor::footer`]), or `None` when no custom agent editor is shown.
    /// The render clears the footer's action snapshot on any frame that draws no custom agent footer, this `None`
    /// included.
    pub(super) fn custom_footer(
        &mut self,
        window: &Window,
        cx: &App,
    ) -> Option<(AnyElement, Option<AnyElement>, bool)> {
        self.custom_editor().cloned().map(|editor| {
            Editor::footer(
                &editor,
                &self.shown,
                &mut self.custom_frame,
                self.save_loop.is_some(),
                window,
                cx,
            )
        })
    }

    /// A deleted registration leaves the page, including when another app deleted it.
    /// An unavailable collection must not look like a deletion.
    pub(super) fn sync_custom_agents(
        &mut self,
        store: Option<&Entity<HelmStore>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(store) = store else { return };
        let collections = store.read(cx).collections();
        if !collections
            .meta(Collection::CustomAgents)
            .is_some_and(|meta| matches!(meta.availability, Availability::Available))
        {
            return;
        }
        let selected = self.shown.custom_agent_key().flatten();
        let mut selected_deleted = false;
        let mut updates = Vec::new();
        let mut deleted_while_deleting = Vec::new();
        self.custom_agents.retain(|key, editor| {
            let Some(id) = key else { return true };
            let draft = editor.read(cx);
            let Some(saved) = collections.get::<CustomAgent>(id) else {
                // A pushed delete can arrive before a PUT's reply. Keep the editor and the receipt it owns
                // while it has an outstanding or unsaved edit. An explicit Delete from this page discards both.
                let keep = !draft.deleting && (draft.saving || draft.dirty(cx));
                if draft.deleting {
                    deleted_while_deleting.push(editor.clone());
                }
                selected_deleted |= selected.as_ref() == Some(id) && (!keep || !draft.removed);
                if keep && !draft.removed {
                    updates.push((editor.clone(), None));
                }
                return keep;
            };
            if draft.removed || draft.stored.as_ref() != Some(saved) {
                updates.push((editor.clone(), Some(saved.clone())));
            }
            true
        });
        // The push came before the Delete's reply, and the editor goes now: a close waiting on that Delete must not
        // wait for a completion that will find no editor.
        for editor in deleted_while_deleting {
            editor.update(cx, |editor, cx| {
                editor.save_receipt.settled_other(false, cx)
            });
        }
        for (editor, saved) in updates {
            editor.update(cx, |editor, cx| {
                if let Some(saved) = saved {
                    editor.saw_saved(saved, window, cx);
                } else {
                    editor.removed = true;
                    // The registration is gone, so an open Delete question goes too, with any refusal shown beside
                    // it, and the retained draft can be registered again. An answered question stays held until the
                    // next one, so only an open one clears the error.
                    if editor
                        .delete_question
                        .take()
                        .is_some_and(|question| question.is_open(cx))
                    {
                        editor.error = None;
                    }
                    cx.notify();
                }
            });
        }
        if selected_deleted
            || selected.is_some_and(|id| !self.custom_agents.contains_key(&Some(id)))
        {
            self.show(Section::AddCustomAgent, window, cx);
        }
    }
}

/// What a custom agent page's footer Save and Discard were drawn offering ([`Editor::footer`]): the page, so that a
/// switch to another registration's page always starts a snapshot nobody has seen yet, and the draft revision
/// ([`Editor::edit_revision`]) the press may act on.
#[derive(Clone, PartialEq)]
pub(super) struct FooterAction {
    section: Section,
    revision: (CustomAgent, bool, bool),
}

/// The dirty state compares the draft against the last pushed definition. Edits can be left behind on another page
/// and are still included in the dialog's common Save or Discard question.
pub(super) struct Editor {
    pub(super) save_receipt: SaveReceipt,
    parent: WeakEntity<SettingsDialog>,
    stored: Option<CustomAgent>,
    /// The helm removed the registration while this editor still held an unsaved or in-flight edit.
    removed: bool,
    name: TextInputState,
    id: TextInputState,
    command: TextInputState,
    resumption: bool,
    /// Where a link about lost resumption lands ([`Self::resumption_focus`]).
    resumption_focus: FocusHandle,
    reporting: bool,
    /// Discard restores the ID carried by Restart with. A successful Add leaves a blank form for the next agent.
    initial_id: String,
    /// Set until the user changes Add's generated ID. A carried ID counts as chosen from the start.
    generated_id: Option<String>,
    saving: bool,
    deleting: bool,
    /// The Delete question, while it is up in the footer's place, frozen on the registration's stable ID.
    delete_question: Option<Inline<String>>,
    /// Delete's focus handle. The question replaces the button while it is up, and an answer returns focus to what
    /// held it when the question opened, so the handle has to outlive the frames that do not draw the button.
    delete_focus: FocusHandle,
    error: Option<HostText>,
}

impl Editor {
    fn new(
        parent: WeakEntity<SettingsDialog>,
        stored: Option<CustomAgent>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let name = TextInputState::new(window, cx);
        let id = TextInputState::new(window, cx);
        let command = TextInputState::new(window, cx);
        name.set_placeholder("Acme Code", window, cx);
        id.set_placeholder("acme-code", window, cx);
        command.set_placeholder("~/bin/acme-code", window, cx);
        let mut this = Self {
            save_receipt: SaveReceipt::default(),
            parent,
            name,
            id,
            command,
            initial_id: String::new(),
            generated_id: None,
            stored,
            removed: false,
            resumption: false,
            resumption_focus: cx.focus_handle().tab_stop(true),
            reporting: false,
            saving: false,
            deleting: false,
            delete_question: None,
            delete_focus: cx.focus_handle().tab_stop(true),
            error: None,
        };
        this.restore(window, cx);
        this.name
            .subscribe(window, cx, |editor, event, window, cx| {
                if matches!(event, TextInputEvent::Changed) {
                    if editor.generated_id.is_some() {
                        let generated = default_id(editor.name.text(cx).as_ref());
                        editor.generated_id = Some(generated.clone());
                        editor.id.set_text(generated, window, cx);
                    }
                    editor.edited(cx);
                }
            })
            .detach();
        this.id
            .subscribe(window, cx, |editor, event, _, cx| {
                if matches!(event, TextInputEvent::Changed) {
                    if editor.generated_id.as_deref() != Some(editor.id.text(cx).as_ref()) {
                        editor.generated_id = None;
                    }
                    editor.edited(cx);
                }
            })
            .detach();
        this.command
            .subscribe(window, cx, |editor, event, _, cx| {
                if matches!(event, TextInputEvent::Changed) {
                    editor.edited(cx);
                }
            })
            .detach();
        this
    }

    fn edited(&mut self, cx: &mut Context<Self>) {
        self.error = None;
        cx.notify();
    }

    fn draft(&self, cx: &App) -> CustomAgent {
        CustomAgent {
            id: self.id.text(cx).to_string(),
            display_name: self.name.text(cx).to_string(),
            command: self.command.text(cx).to_string(),
            supports_resumption: self.resumption,
            supports_reporting: self.reporting,
        }
    }

    /// Seed only an empty Add form. Even a clean editor may already hold an ID from another session.
    pub(super) fn prefill_id(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.stored.is_some() || self.saving || self.dirty(cx) || !self.id.text(cx).is_empty() {
            return;
        }
        // The input displays raw text and strips line breaks. A malformed host value could reorder the
        // visible text or turn into a different, valid ID before Save ever sees it. Save would refuse a
        // reserved word.
        if validate_id(id).is_err() {
            return;
        }
        self.id.set_text(id.to_owned(), window, cx);
        self.initial_id = id.to_owned();
        self.generated_id = None;
        cx.notify();
    }

    /// The ID marker and the footer agree even after the user clears the only prefilled field. There is then
    /// nothing to save or discard. Saved registrations have read-only IDs.
    fn id_edited(&self, draft: &CustomAgent) -> bool {
        !draft.id.is_empty() && draft.id != self.initial_id
    }

    fn dirty(&self, cx: &App) -> bool {
        let draft = self.draft(cx);
        self.stored.as_ref().map_or_else(
            || {
                !draft.display_name.is_empty()
                    || self.id_edited(&draft)
                    || !draft.command.is_empty()
                    || draft.supports_resumption
                    || draft.supports_reporting
            },
            |saved| draft != *saved,
        )
    }

    pub(super) fn edit_state(&self, cx: &App) -> EditState {
        EditState::of(self.saving, !self.deleting && self.dirty(cx))
    }

    /// A catalog removal can change which operation saves the same text, so include that destination in approval.
    pub(super) fn edit_revision(&self, cx: &App) -> (CustomAgent, bool, bool) {
        (self.draft(cx), self.stored.is_some(), self.removed)
    }

    /// Restore the saved registration or Add's opening draft. Only a blank Add follows Display name as it changes.
    /// Discard from the close question leaves this page and its own Delete confirmation in place (R-2805S).
    pub(super) fn restore(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let saved = self.stored.as_ref();
        self.generated_id = (saved.is_none() && self.initial_id.is_empty()).then(String::new);
        self.name.set_text(
            saved.map_or("", |agent| &agent.display_name).to_owned(),
            window,
            cx,
        );
        self.id.set_text(
            saved.map_or(&self.initial_id, |agent| &agent.id).clone(),
            window,
            cx,
        );
        self.command.set_text(
            saved.map_or("", |agent| &agent.command).to_owned(),
            window,
            cx,
        );
        self.id.set_read_only(saved.is_some(), cx);
        self.resumption = saved.is_some_and(|agent| agent.supports_resumption);
        self.reporting = saved.is_some_and(|agent| agent.supports_reporting);
        self.edited(cx);
    }

    /// Follow the pushed value when clean and no Save is pending. Its own push can make the fields match before its reply,
    /// so a later push must still leave the in-flight draft alone.
    fn saw_saved(&mut self, saved: CustomAgent, window: &mut Window, cx: &mut Context<Self>) {
        let follow = !self.saving && !self.dirty(cx);
        self.removed = false;
        self.stored = Some(saved);
        if follow {
            self.restore(window, cx);
        } else {
            cx.notify();
        }
    }

    fn busy(&self) -> bool {
        self.saving || self.deleting
    }

    /// Whether the editor's Delete is out, which holds a close ([`super::SettingsDialog::forms_busy`]).
    pub(super) fn deleting(&self) -> bool {
        self.deleting
    }

    pub(super) fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.busy() {
            return false;
        }
        let draft = self.draft(cx);
        let add = self.stored.is_none();
        let existing = !add && !self.removed;
        // An edit keeps the stored row's ID, which may be a word a later release reserved; only a create (Add, or
        // Save again after the row was deleted) must pass the reservation (R-7K330).
        let checked = if existing {
            draft.validate_saved()
        } else {
            draft.validate()
        };
        if let Err(reason) = checked {
            self.fail(reason, cx);
            return false;
        }
        let path = if existing {
            ApiPath::api(&["custom-agents", &draft.id])
        } else {
            ApiPath::api(&["custom-agents"])
        };
        let (Ok(path), Ok(body)) = (path, serde_json::to_value(&draft)) else {
            self.fail("Not saved: Farhelm could not build the request.", cx);
            return false;
        };
        let method = if existing { Method::Put } else { Method::Post };
        let command = Command::new(Work::Save, method, path, Some(body), "Save custom agent");
        let Some(operations) = session::current_operations(cx) else {
            self.fail_start("Not saved:", None, cx);
            return false;
        };
        let key = OpKey::custom_agent(&draft.id);
        let view = cx.weak_entity();
        let window = window.window_handle();
        let sent = operations
            .update(cx, |operations, cx| {
                operations.start(&key, command, cx, move |settled, cx| {
                    let _ = window.update(cx, |_, window, cx| {
                        let _ = view.update(cx, |editor, cx| {
                            editor.saving = false;
                            editor.set_read_only(cx);
                            let closing = editor.save_receipt.close_press();
                            editor.save_receipt.settle(&settled.outcome, cx);
                            match &settled.outcome {
                                Outcome::Done(_) if !add => {
                                    editor.stored = Some(draft);
                                    editor.removed = false;
                                    editor.edited(cx);
                                }
                                Outcome::Done(_) => {
                                    // The channel applies the new registration before the result.
                                    // Always clear the saved draft. The user may have returned to Add or
                                    // started a search over it while a closing Save was still running.
                                    editor.initial_id.clear();
                                    editor.restore(window, cx);
                                    let _ = editor.parent.update(cx, |dialog, cx| {
                                        let may_switch = closing.is_none_or(|press| {
                                            dialog.may_reveal(press, window, cx)
                                        });
                                        if may_switch && dialog.shown == Section::AddCustomAgent {
                                            dialog.show(Section::CustomAgent(draft.id), window, cx);
                                        }
                                    });
                                }
                                Outcome::Refused(refusal) => {
                                    editor.error = Some(refusal.words.clone());
                                    cx.notify();
                                }
                                Outcome::Accepted(_) => {
                                    editor.fail("Not saved: the helm did not confirm the save.", cx)
                                }
                            }
                        });
                    });
                })
            })
            .inspect_err(|reason| self.fail_start("Not saved:", Some(reason), cx))
            .is_ok();
        if sent {
            // Only Settings' "Save changes before closing?" can save while the Delete question owns the footer. Its
            // answer is the newer decision, so the question goes unanswered (the module docs).
            self.delete_question = None;
            self.saving = true;
            self.set_read_only(cx);
            self.edited(cx);
        }
        sent
    }

    /// Delete: ask the inline question in the footer's place (the module docs). Nothing for a registration not saved
    /// yet or already removed, or while a save or delete is out.
    fn ask_delete(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(saved) = self.stored.as_ref().filter(|_| !self.removed) else {
            return;
        };
        if self.busy() {
            return;
        }
        let mark = Mark::take(cx);
        let id = saved.id.clone();
        let question = Question::new(
            "Delete this custom agent?",
            Answer::new(
                "Delete",
                HoverHelp::tooltip("Delete this custom agent"),
                Tier::Danger,
            ),
            id.clone(),
        )
        .line(
            HostSentence::new("custom-agent-delete-consequence")
                .text("Delete ")
                .host(&HostText::from_host(saved.display_name.as_str()))
                .text(" (")
                .host(&HostText::from_host(id.as_str()))
                .text(")? Existing sessions keep their saved resume command."),
        )
        .cancel_answer(Answer::new(
            "Cancel",
            HoverHelp::tooltip("Keep this custom agent"),
            Tier::Neutral,
        ))
        // Starts on Cancel: deleting a registration cannot be undone. No rule names this question's start; it follows
        // R-4PAGG's start for deleting a disposable sandbox or container host, the nearest irreversible deletion the
        // spec names.
        .starts_on_cancel();
        let editor = cx.weak_entity();
        self.delete_question = Some(prompt::ask_inline(
            question,
            &mark,
            move |id, window, cx| {
                let _ = editor.update(cx, |editor, cx| editor.delete(id, window, cx));
            },
            window,
            cx,
        ));
        cx.notify();
    }

    /// The confirmed Delete of the registration `id`, the stable ID its question was frozen on. A successful Delete
    /// ends this editor's ownership of its draft, including when no frame saw the pending delete. A Delete the store
    /// or the request refuses to start keeps the draft and says why in the footer, where the question no longer is.
    /// Nothing happens, silently, for a registration already gone or while another write is out: the question is not
    /// asked then, and a save that starts takes an open one away, so only a race reaches that.
    fn delete(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        if self.stored.is_none() || self.removed || self.busy() {
            return;
        }
        let Ok(path) = ApiPath::api(&["custom-agents", &id]) else {
            self.fail("Not deleted: Farhelm could not build the request.", cx);
            return;
        };
        let Some(operations) = session::current_operations(cx) else {
            self.fail_start("Not deleted:", None, cx);
            return;
        };
        let key = OpKey::custom_agent(&id);
        let editor_key = Some(id);
        let owner = cx.entity_id();
        let parent = self.parent.clone();
        let view = cx.weak_entity();
        let window = window.window_handle();
        let command = Command::new(
            Work::Save,
            Method::Delete,
            path,
            None,
            "Delete custom agent",
        );
        let sent = operations
            .update(cx, |operations, cx| {
                operations.start(&key, command, cx, move |settled, cx| {
                    let refused = matches!(settled.outcome, Outcome::Refused(_));
                    // Before the editor can go: a close waiting on this Delete resumes after this completion.
                    let _ = view.update(cx, |editor, cx| {
                        editor.save_receipt.settled_other(refused, cx)
                    });
                    if matches!(settled.outcome, Outcome::Done(_)) {
                        // Changes precedes the reply, but a frame may see both at once. Retire our own draft
                        // before it can look like an external deletion whose unsaved edits should be kept.
                        let _ = window.update(cx, |_, window, cx| {
                            let _ = parent.update(cx, |dialog, cx| {
                                if dialog
                                    .custom_agents
                                    .get(&editor_key)
                                    .is_some_and(|current| current.entity_id() == owner)
                                {
                                    dialog.custom_agents.remove(&editor_key);
                                    if dialog.shown.custom_agent_key() == Some(editor_key) {
                                        dialog.show(Section::AddCustomAgent, window, cx);
                                    }
                                    cx.notify();
                                }
                            });
                        });
                        return;
                    }
                    let _ = view.update(cx, |editor, cx| {
                        editor.deleting = false;
                        editor.set_read_only(cx);
                        if let Outcome::Refused(refusal) = &settled.outcome {
                            editor.error = Some(refusal.words.clone());
                        }
                        cx.notify();
                    });
                })
            })
            .inspect_err(|reason| self.fail_start("Not deleted:", Some(reason), cx))
            .is_ok();
        if sent {
            self.deleting = true;
            self.set_read_only(cx);
            self.edited(cx);
        }
    }

    /// Save and Delete disable the checkbox. Search must show the top of the page while it waits
    /// for the editor to notify that the checkbox can take focus again (R-2KR14).
    pub(super) fn resumption_focus(&self) -> Option<FocusHandle> {
        (!self.busy()).then(|| self.resumption_focus.clone())
    }

    /// The Display name field, the first thing to fill in when registering an agent.
    pub(super) fn name_focus(&self, cx: &App) -> FocusHandle {
        self.name.focus_handle(cx)
    }

    /// Command has its own search entry even before the agent has been saved.
    pub(super) fn command_focus(&self, cx: &App) -> FocusHandle {
        self.command.focus_handle(cx)
    }

    fn set_read_only(&self, cx: &mut App) {
        self.name.set_read_only(self.busy(), cx);
        self.command.set_read_only(self.busy(), cx);
        self.id
            .set_read_only(self.stored.is_some() || self.busy(), cx);
    }

    /// The editor still owns its draft when a write sends nothing. Name the refused action and say what prevented it.
    fn fail_start(&mut self, lead: &str, reason: Option<&NotStarted>, cx: &mut Context<Self>) {
        let detail = match reason {
            Some(NotStarted::Busy(_)) => NotStarted::BUSY_REASON,
            Some(NotStarted::Retired) => "the connection to the helm was reset. Try again.",
            Some(NotStarted::Path(_)) => "Farhelm could not build the request.",
            None => "Farhelm is disconnected from the helm. Try again after it reconnects.",
        };
        self.fail(format!("{lead} {detail}"), cx);
    }

    fn fail(&mut self, reason: impl Into<std::sync::Arc<str>>, cx: &mut Context<Self>) {
        self.error = Some(HostText::from_host(reason));
        cx.notify();
    }

    /// Use the Settings caption so a changed field is marked without shifting the input.
    fn field(
        id: &'static str,
        input: &TextInputState,
        label: &'static str,
        hint: &'static str,
        technical: bool,
        edited: Option<&theme::Palette>,
        cx: &App,
    ) -> Div {
        let field = TextInput::new(id, input, label, HoverHelp::tooltip(hint));
        let field = if technical { field.monospace() } else { field };
        div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(choices::labelled(label, id, field, edited))
            .child(choices::help(hint, cx))
    }

    fn capability(&self, resume: bool, cx: &Context<Self>) -> Checkbox {
        let saved = self.stored.as_ref();
        let (id, label, hint, checked, before) = if resume {
            (
                "custom-agent-resumption",
                "Supports session resumption",
                RESUME_HELP,
                self.resumption,
                saved.is_some_and(|agent| agent.supports_resumption),
            )
        } else {
            (
                "custom-agent-reporting",
                "Supports session reporting",
                REPORT_HELP,
                self.reporting,
                saved.is_some_and(|agent| agent.supports_reporting),
            )
        };
        let weak = cx.weak_entity();
        let caption = editing::caption(label, (checked != before).then_some(theme::palette(cx)));
        let checkbox = Checkbox::new(id, label, HoverHelp::tooltip(hint), Role::CheckBox);
        let checkbox = if resume {
            checkbox.focus(&self.resumption_focus)
        } else {
            checkbox
        };
        checkbox
            .content(card::switch_copy(caption, hint, cx))
            .checked(checked)
            .disabled(self.busy())
            .on_toggle(move |on, _, cx| {
                let _ = weak.update(cx, |editor, cx| {
                    if resume {
                        editor.resumption = on;
                    } else {
                        editor.reporting = on;
                    }
                    editor.edited(cx);
                });
            })
    }

    /// Discard what the footer `action` offered: nothing once the draft has moved on from the revision it was drawn
    /// for, since the person never saw that Discard.
    ///
    /// Nothing either while a save or delete is out, as for Save and Delete. Starting a save does not change the
    /// revision, and the button is only drawn unavailable in the next frame, so a press can still arrive in between
    /// (before a delete, its question has already taken Discard's place). Restoring the old values under a save would
    /// leave them as a new unsaved draft once it is done, or lose the typed ones if it is refused.
    fn discard_shown(
        &mut self,
        action: &FooterAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.busy() && self.edit_revision(cx) == action.revision {
            self.restore(window, cx);
        }
    }

    /// Save what the footer `action` offered, under the same rule as [`Self::discard_shown`].
    fn save_shown(&mut self, action: &FooterAction, window: &mut Window, cx: &mut Context<Self>) {
        if self.edit_revision(cx) == action.revision {
            self.save(window, cx);
        }
    }

    /// The editor's pinned footer row: Delete, Discard and Save, or the Delete question in their place.
    ///
    /// The buttons act only on what they were shown offering, as a settings page's own footer does (R-G9KB0,
    /// R-2JC9M; [`SettingsDialog::page_answers`]). Every custom agent page and Add custom agent draw this row in the
    /// same pinned spot, so the element ids carry the page's key: GPUI finishes a click when the press and the release
    /// land on the same id, and a press held across a switch to another registration's page would otherwise complete
    /// on that page's button. Delete relies on those ids alone. Save and Discard also carry the page and draft
    /// revision shown before the press began. A new registration under the same id can turn Save again into
    /// an overwrite while the button is held, without changing its element id. [`SettingsDialog`] owns `frame` so
    /// a switch away and back cannot reuse an earlier page's shown snapshot. The Delete question clears it too.
    pub(super) fn footer(
        editor: &Entity<Self>,
        section: &Section,
        frame: &mut ActionFrame<FooterAction, (bool, bool, bool)>,
        save_loop_active: bool,
        window: &Window,
        cx: &App,
    ) -> (AnyElement, Option<AnyElement>, bool) {
        let this = editor.read(cx);
        let weak = editor.downgrade();
        let busy = this.busy();
        let dirty = this.dirty(cx);
        let key = section.key();
        // The pinned action row sizes its children by their contents. Give the whole question the available width so
        // its consequence wraps inside the footer before Cancel and Delete are laid out, as the recipe editor does.
        let question = this
            .delete_question
            .as_ref()
            .filter(|question| question.is_open(cx))
            .map(|question| div().min_w_0().w_full().child(question.clone()));
        let confirming = question.is_some();
        let mut row = div().flex().justify_end().gap(px(8.));
        if let Some(question) = question {
            frame.clear();
            row = row.child(question);
        } else {
            let shown = FooterAction {
                section: section.clone(),
                revision: this.edit_revision(cx),
            };
            let action = frame.capture(shown, (dirty, busy, save_loop_active), window);
            let dialog = this.parent.clone();
            let delete = weak.clone();
            let (discard, discard_action) = (weak.clone(), action.clone());
            row = row
                .children((this.stored.is_some() && !this.removed).then(|| {
                    button(
                        format!("custom-agent-delete-{key}"),
                        "Delete",
                        "Remove this custom agent from the session launcher",
                        Tier::DangerGhost,
                    )
                    .focus(&this.delete_focus)
                    .disabled(busy)
                    .on_click(move |_, window, cx| {
                        let _ = delete.update(cx, |editor, cx| editor.ask_delete(window, cx));
                    })
                }))
                .child(
                    button(
                        format!("custom-agent-discard-{key}"),
                        "Discard",
                        "Discard unsaved changes",
                        Tier::Ghost,
                    )
                    .discards(true)
                    .disabled(!dirty || busy)
                    .on_click(move |_, window, cx| {
                        let Some(action) = discard_action.shown_before_press(cx).cloned() else {
                            return;
                        };
                        let _ = discard
                            .update(cx, |editor, cx| editor.discard_shown(&action, window, cx));
                    }),
                )
                .child(
                    button(
                        format!("custom-agent-save-{key}"),
                        if this.removed { "Save again" } else { "Save" },
                        "Save this custom agent",
                        Tier::Primary,
                    )
                    // The catalog can match the draft before the receipt releases Save's keyboard focus.
                    .disabled(!dirty && !busy)
                    .busy(busy || (dirty && save_loop_active))
                    .on_click(move |_, window, cx| {
                        if super::editor_save_blocked(&dialog, cx) {
                            return;
                        }
                        let Some(action) = action.shown_before_press(cx).cloned() else {
                            return;
                        };
                        let _ =
                            weak.update(cx, |editor, cx| editor.save_shown(&action, window, cx));
                    }),
                );
        }
        // The question draws its own words, so a refusal stays beside it rather than in its place.
        let notice = this.error.as_ref().map(|reason| {
            choices::failure_outcome("custom-agent-error", reason, cx).into_any_element()
        });
        (row.into_any_element(), notice, confirming)
    }
}

/// Give the golden a refused Save through the same key admission the Settings button uses.
#[cfg(test)]
pub(crate) fn stage_custom_agent_save_refusal(window: &mut Window, cx: &mut App) {
    let editor = crate::layers::last_opened::<SettingsDialog>(cx)
        .and_then(|dialog| dialog.read(cx).custom_editor().cloned())
        .expect("the golden opens a saved custom agent");
    editor.update(cx, |editor, cx| {
        editor.reporting = !editor.reporting;
        assert!(editor.dirty(cx));
        let key = OpKey::custom_agent(&editor.draft(cx).id);
        let operations = session::current_operations(cx).expect("connected");
        operations
            .update(cx, |store, cx| store.hold(&key, Work::Save, cx))
            .expect("hold the saved registration's key");
        assert!(!editor.save(window, cx));
    });
}

/// Populate the Add draft once so the golden shows all the fields that can acquire markers, including its generated ID.
#[cfg(test)]
pub(crate) fn stage_custom_agent_draft(window: &mut Window, cx: &mut App) {
    let editor = crate::layers::last_opened::<SettingsDialog>(cx)
        .and_then(|dialog| dialog.read(cx).custom_editor().cloned())
        .expect("the golden opens Add custom agent");
    editor.update(cx, |editor, cx| {
        assert!(editor.stored.is_none());
        editor.name.edit_for_golden("Local Code", window, cx);
        editor
            .command
            .edit_for_golden("~/bin/local-code", window, cx);
        editor.resumption = true;
        editor.reporting = true;
        editor.edited(cx);
    });
}

/// Open the registered editor's Delete question, as its Delete button does, so the golden shows it in the footer.
#[cfg(test)]
pub(crate) fn ask_custom_agent_delete_for_golden(window: &mut Window, cx: &mut App) {
    let editor = crate::layers::last_opened::<SettingsDialog>(cx)
        .and_then(|dialog| dialog.read(cx).custom_editor().cloned())
        .expect("the registered custom agent is open");
    editor.update(cx, |editor, cx| {
        editor.ask_delete(window, cx);
        assert!(
            editor
                .delete_question
                .as_ref()
                .is_some_and(|question| question.is_open(cx)),
            "the golden's registration must have an open Delete question"
        );
    });
}

/// Picture the stage where an in-flight Save already matches the catalog. The interaction test drives the push.
#[cfg(test)]
pub(crate) fn hold_custom_agent_save_for_golden(window: &mut Window, cx: &mut App) {
    let editor = crate::layers::last_opened::<SettingsDialog>(cx)
        .and_then(|dialog| dialog.read(cx).custom_editor().cloned())
        .expect("the registered custom agent is open");
    editor.update(cx, |editor, cx| {
        assert!(!editor.dirty(cx));
        assert!(editor.save(window, cx));
    });
}

fn button(
    id: impl Into<SharedString>,
    label: &'static str,
    help: &'static str,
    tier: Tier,
) -> Button {
    Button::new(id, label, HoverHelp::tooltip(help), Role::Button).tier(tier)
}

/// Generate an editable route key from the display name. Non-ASCII names remain valid display names even where
/// they produce no suggested ID.
fn default_id(name: &str) -> String {
    let mut id = String::new();
    let mut separated = false;
    for byte in name.bytes() {
        if byte.is_ascii_alphanumeric() {
            if separated && !id.is_empty() {
                id.push('-');
            }
            id.push(char::from(byte.to_ascii_lowercase()));
            separated = false;
        } else {
            separated = true;
        }
        if id.len() >= 32 {
            break;
        }
    }
    id.truncate(32);
    id.trim_end_matches('-').to_owned()
}

impl Render for Editor {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        let draft = self.draft(cx);
        let saved = self.stored.as_ref();
        // Add's name and command start empty even when Restart with supplies an ID.
        let edited = |text: &str, before: &str| (text != before).then_some(theme::palette(cx));
        let command = HostText::from_host(if draft.command.is_empty() {
            "<cmd>"
        } else {
            &draft.command
        });
        let preview = |id: &'static str, label, tail: &str| {
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(label)
                // The registration cannot reorder Farhelm's flag words. Both parts keep the terminal face.
                .child(
                    div()
                        .debug_selector(|| id.to_owned())
                        .font_family(crate::assets::TERMINAL_FONT)
                        .child(
                            HostSentence::new(id)
                                .host(&command)
                                .text(format!(" [--model <model>] [--effort <effort>]{tail}")),
                        ),
                )
        };
        let settings = card::rows(
            [
                Self::field(
                    "custom-agent-name",
                    &self.name,
                    "Display name",
                    "Shown in the session launcher and session list",
                    false,
                    edited(
                        &draft.display_name,
                        saved.map_or("", |agent| &agent.display_name),
                    ),
                    cx,
                ),
                Self::field(
                    "custom-agent-id",
                    &self.id,
                    "ID",
                    "Used in launch templates and CLI flags. The ID stays fixed after saving.",
                    true,
                    (saved.is_none() && self.id_edited(&draft)).then_some(theme::palette(cx)),
                    cx,
                ),
                Self::field(
                    "custom-agent-command",
                    &self.command,
                    "Command",
                    COMMAND_HELP,
                    true,
                    edited(&draft.command, saved.map_or("", |agent| &agent.command)),
                    cx,
                ),
            ],
            cx,
        );
        let capabilities = card::rows([self.capability(true, cx), self.capability(false, cx)], cx);
        let guide = Button::new(
            "custom-agent-docs",
            "Custom agents guide ↗",
            HoverHelp::tooltip(
                "Open the guide to registering custom agents and setting up Restart",
            ),
            Role::Link,
        )
        .tier(Tier::Link)
        .on_click(|_, _, cx| cx.open_url(CUSTOM_AGENT_DOCS));
        let commands = card::rows(
            std::iter::once(preview("custom-agent-start-preview", "Start", "")).chain(
                self.resumption
                    .then(|| preview("custom-agent-resume-preview", "Resume", " --resume <id>")),
            ),
            cx,
        );
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .children(self.removed.then(|| {
                // This is the only explanation of why a retained draft needs to be saved again.
                let notice = "This custom agent was deleted. Save it again to keep your edits.";
                div()
                    .id("custom-agent-deleted-notice")
                    .role(Role::Status)
                    .aria_label(notice)
                    .child(notice)
            }))
            .child(card::heading("Agent command", None, None, cx))
            .child(settings)
            .child(card::heading("Capabilities", None, None, cx))
            .child(capabilities)
            .child(card::heading(
                "How Farhelm launches this agent",
                None,
                None,
                cx,
            ))
            .child(commands)
            .child(
                div()
                    .id("custom-agent-contract-note")
                    .role(Role::Label)
                    .aria_label(CONTRACT_NOTE)
                    .text_color(theme::color(theme::palette(cx).fg_1))
                    .child(CONTRACT_NOTE),
            )
            .child(div().flex().child(guide))
    }
}
