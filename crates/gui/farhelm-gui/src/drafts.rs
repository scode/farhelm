//! Drafts: what the user typed into an editor over pushed state, kept apart from what the helm pushes.
//!
//! The store's draft rules (R-67WK1 on). An editor opens on a value from the store (a session's title, a template's
//! fields, a preference) and the helm keeps pushing changes while it is open: the command line renames the session, an
//! agent edits the template. A [`Draft`] records whether the user touched its field. Until they do, it follows pushed
//! changes; once they have, a pushed change never overwrites what they typed. The old app got there by freezing the
//! seed when the editor opened (`rename.rs` at reference commit `24bc0580`), which also stopped an untouched field from
//! following; following is the rule now.
//!
//! Saving keeps today's API semantics: the draft's value goes to the helm exactly as it stands, through the route's
//! own [`Command`] constructor, and nothing here validates it. The save runs as an operation ([`crate::operations`]),
//! so it outlives the editor's view, and [`save`] settles the draft before the editor's own completion runs, so no
//! editor can forget to. A failed save is reported and never retried or treated as saved: the draft keeps its text
//! and its touched mark, and holds the refusal for the editor to show. That is the Rename editor's rule (R-XRY0V).
//! A checkout editor reloads its comparison base while keeping the refused edit and reason visible.
//!
//! An untouched draft holds the raw value it was loaded with, so saving it untouched sends back the helm's own bytes,
//! hidden characters included; an escaped presentation never becomes a saved value (R-3K9DF).
//!
//! Drafts live in the editor that owns them and do not survive a reset: the reset closes every dialog (the layer
//! manager's `close_all`) and drops the UI session's operations, so neither the draft nor its pending save reaches the
//! rebuilt window (R-PFA82).
//!
//! A [`Draft`] is framework-free and holds no text field. A text field over a draft is a [`DraftInput`], which binds
//! the two so no editor wires them by hand: it mirrors the field's edits into the draft (putting the field back when a
//! save in flight refuses an edit), follows a pushed value into the field while the draft allows, holds the field
//! read-only while its save is in flight, and after a refused save takes up the pushed value again if the user had not
//! touched the field. Forgetting any of those legs in one editor is the bug "a refresh changed what the user was
//! typing", or its mirror image, a field showing text the draft does not hold, and settings alone has dozens of fields.
//! The editor still reads its own value from the store (each editor knows where its field's value lives) and hands
//! every push to [`DraftInput::follow`], for as long as it is open.
//!
//! A successful Rename closes its editor even when the user moved on ([`Settled::user_moved_on`]). Past the
//! helm's reply bound the field is editable again. The editor checks [`DraftInput::edit_revision`] before
//! closing on a late success so a new edit survives (R-XRY0V).
//!
//! Extension points (`docs/gpui/foundation-ownership.md`): a new editor holds a [`Draft`] per field and saves through
//! [`save`], or a [`DraftInput`] per text field and saves through [`DraftInput::save`]. A field whose save must not
//! overwrite a newer stored value (compare-on-save) uses [`DraftInput::stored`] as the base its save compares against,
//! [`DraftInput::reload`] to adopt a fresh read, and [`DraftInput::refresh_base`] to retain an edit for correction;
//! the first such editor, the checkout settings field (`settings/checkout_field.rs`), keeps its own read generation and
//! lock, which a second editor would follow or move here. Partial saves are not built:
//! they are used only where the API already supports them or where R-P63VN's "a GUI write does not undo an agent's or
//! the command line's change" needs them, and the first editor with such a route adds them here.
//!
//! ## Answers not sent yet
//!
//! What the user has filled into a form lives and dies the same way ([`QuestionDraft`]). A blocking question can
//! interrupt an optional one. Keep each draft with its whole form, since a request ID can come back for another
//! question.
//!
//! ## Prompt drafts
//!
//! A directly integrated agent's prompt editor is not over a pushed value: nothing the helm pushes is ever its text.
//! What it shares with the drafts above is the lifetime rule. The text, what Enter does with it and the
//! attachments all outlive the editor's view for as long as the UI session does (R-F8PMQ). A view the
//! session pane makes again (a session reopened, a surface rebuilt) opens on the
//! draft where the user left it, including files that finished uploading while there was no editor
//! ([`append_attachment`]). A reset drops them with the UI session (R-PFA82), because the store remembers which UI
//! session its drafts belong to and forgets them all when another one asks.
//!
//! Up can also reach drafts that neither the editor nor the transcript holds. The same store keeps those entries
//! ([`PromptDraft`]) so dropping a view on a session switch never loses the only copy of a message or its files.
//!
//! A submitted prompt needs the same lifetime. The outbox holds the whole submission while the
//! host can still refuse it or lose its checkpoint, and while the editor accounts for a return.
//! Even saved messages can disappear on reboot. Keep the last observed queue for Copy alone.

use std::collections::{HashMap, HashSet};

use farhelm_helm_client::PathError;
use farhelm_proto::ui_channel::{HostView, SessionRow};
use farhelm_proto::{SessionStatus, StreamKind};
use gpui::{AnyWindowHandle, App, Context, EntityId, Global, Subscription, Window};

use crate::components::{TextInputEvent, TextInputState};
use crate::host_text::HostText;
use crate::operations::{Command, NotStarted, OpKey, Outcome, Settled};
use crate::session;

/// One editable field over a pushed value: its current value, whether the user touched it, and its save's state.
#[derive(Clone, Debug, PartialEq)]
pub struct Draft<T> {
    value: T,
    touched: bool,
    saving: bool,
    // A save can be refused for an ID conflict. Keep both forms together
    // so an edit or the next save retires them at the same time.
    refusal: Option<(
        HostText,
        Option<farhelm_proto::ui_channel::DuplicateIdentityRefusal>,
    )>,
}

impl<T: Clone + PartialEq> Draft<T> {
    /// A draft of `value` as the store holds it now, untouched.
    pub fn load(value: T) -> Draft<T> {
        Draft {
            value,
            touched: false,
            saving: false,
            refusal: None,
        }
    }

    /// The field's value: what the user typed once touched, the pushed value otherwise.
    pub fn value(&self) -> &T {
        &self.value
    }

    /// Whether the user changed the field since it was loaded or last saved.
    pub fn is_touched(&self) -> bool {
        self.touched
    }

    /// Whether a save is in flight. The editor's field is read-only meanwhile, so the value on screen stays the one
    /// sent, and its Save is busy ([`crate::components::Button::busy`]: it keeps focus and ignores presses).
    pub fn is_saving(&self) -> bool {
        self.saving
    }

    /// The helm's words for the last failed save, until the next save starts or the editor drops them with the text
    /// they were about ([`DraftInput::forget_refusal`]).
    pub fn refusal(&self) -> Option<&HostText> {
        self.refusal.as_ref().map(|(words, _)| words)
    }

    /// A session editor can present a conflicting ID exactly as Hosts does.
    pub(crate) fn refusal_sentence(
        &self,
        id: &'static str,
    ) -> Option<crate::host_text::HostSentence> {
        let (words, duplicate) = self.refusal.as_ref()?;
        Some(match duplicate {
            Some(duplicate) => crate::host_text::duplicate_identity_sentence(id, duplicate),
            None => crate::host_text::HostSentence::new(id).host(words),
        })
    }

    /// Show `words` as why this value was not saved, for a save that ended outside a reply to it: a sign-in the save
    /// waited for failed. The value and the touched mark stay, as after a refusal. Fixtures use it to depict a settled
    /// refusal without a second operation.
    pub(crate) fn refuse(&mut self, words: HostText) {
        self.refusal = Some((words, None));
    }

    /// The user changed the field to `value`. Marks it touched even when `value` equals what was loaded: someone who
    /// retypes a title means it, and no comparison can tell that apart from not editing. Returns whether the draft
    /// took the edit.
    ///
    /// While a save is in flight the edit is refused, and the field is put back to [`Draft::value`] ([`DraftInput`]
    /// does that for a text field). The field is read-only meanwhile ([`DraftInput`] holds it so), but an input event
    /// can be queued before that takes effect, as the old app found (`rename.rs` at reference commit `24bc0580`).
    /// Taking it would be worse than losing a keystroke: the save's success would clear the touched mark over text that
    /// was never sent, and the next push would overwrite it.
    #[must_use = "a refused edit leaves the input showing text the draft does not hold"]
    pub fn edit(&mut self, value: T) -> bool {
        if self.saving {
            return false;
        }
        self.value = value;
        self.touched = true;
        true
    }

    /// The helm pushed `pushed` for this field. An untouched field takes it; a touched one keeps what the user typed,
    /// and so does a field whose save is in flight, whose value on screen must stay the one sent. Returns whether the
    /// value changed, so the editor knows to update its input.
    pub fn follow(&mut self, pushed: T) -> bool {
        if self.touched || self.saving || self.value == pushed {
            return false;
        }
        self.value = pushed;
        true
    }

    /// Record how the save ended. A done save counts as saved and clears the touched mark, so later pushes are
    /// followed again: the store already holds the saved value. A refused one keeps the text and the mark and records
    /// the helm's words. An accepted one (202) keeps the text and the mark too: the store does not hold the new value
    /// yet, so a push in the meantime would put the old one back, and it may never be saved. Only a container host's
    /// Destination does this today, when its new address needs an SSH sign-in first. Nothing is saved then until the
    /// feature sends the save again (`hosts::settings::new_address`).
    fn settle(&mut self, outcome: &Outcome) {
        self.saving = false;
        match outcome {
            Outcome::Done(_) => self.touched = false,
            Outcome::Accepted(_) => {}
            Outcome::Refused(refusal) => {
                self.refusal = Some((refusal.words.clone(), refusal.duplicate_identity.clone()))
            }
        }
    }
}

/// Save one draft of `view` as work on `key` (the session, template, host or preferences it saves): send `command`
/// built from the draft's value, then, once the helm answers, settle the draft and call `then` with the outcome.
///
/// `field` reaches the draft inside the view; it holds nothing of the view (a plain function, or a closure over one) so
/// the save can reach the same draft again when the reply arrives. A second Save while the first is in flight (Enter
/// pressed again) is refused by the operation store, like any work on a key with work in flight. Nothing is retried,
/// and if the view is gone when the reply arrives, only the operation store's record of a refusal remains under `key`
/// (on a session's row, for a session).
pub fn save<V: 'static, T: Clone + PartialEq + 'static>(
    view: &mut V,
    field: impl Fn(&mut V) -> &mut Draft<T> + Copy + 'static,
    key: &OpKey,
    command: impl FnOnce(&T) -> Result<Command, PathError>,
    cx: &mut Context<V>,
    then: impl FnOnce(&mut V, &Settled, &mut Context<V>) + 'static,
) -> Result<(), NotStarted> {
    let command = command(&field(view).value).map_err(NotStarted::Path)?;
    let operations = session::current_operations(cx).ok_or(NotStarted::Retired)?;
    let editor = cx.entity().downgrade();
    operations.update(cx, |operations, cx| {
        operations.start(key, command, cx, move |settled, cx| {
            let _ = editor.update(cx, |view, cx| {
                field(view).settle(&settled.outcome);
                then(view, settled, cx);
                cx.notify();
            });
        })
    })?;
    let draft = field(view);
    draft.saving = true;
    draft.refusal = None;
    cx.notify();
    Ok(())
}

// ---- A text field bound to a draft ----------------------------------------------------------------------------------

/// A text field over a [`Draft<String>`], kept in step with it: what the module docs say an editor must otherwise wire
/// by hand for each field. The editor holds one per text field, draws [`DraftInput::input`] with
/// [`crate::components::TextInput`], hands it every pushed value ([`DraftInput::follow`]) and saves through
/// [`DraftInput::save`].
pub struct DraftInput {
    draft: Draft<String>,
    input: TextInputState,
    /// Distinguishes intervening user edits even when the field has returned to the same text.
    edit_revision: u64,
    /// The raw value from the helm, before rendering. In a checkout field, unset and empty look alike but compare
    /// differently at save time. Other text fields always have a value and use this to follow pushes.
    pushed: Option<String>,
    _events: Subscription,
}

impl DraftInput {
    /// A field showing `value` (the raw value from the store) over a draft of it, untouched. `field` reaches this
    /// within the editor `V`; `on_submit` runs when the user presses Enter in the field (an editor's Save, usually),
    /// which never happens in a growing box, where Enter types a line break. It runs for held repeats too; an editor
    /// whose Enter must act once per press uses [`Self::with_submit`] instead.
    ///
    /// The draft owns `input`'s one subscription ([`TextInputState::subscribe`]): the editor must not subscribe to
    /// `input` or a clone of it, and follows the user's edits through [`DraftInput::draft`] instead.
    pub fn new<V: 'static>(
        value: &str,
        input: TextInputState,
        field: fn(&mut V) -> &mut DraftInput,
        on_submit: fn(&mut V, &mut Window, &mut Context<V>),
        window: &mut Window,
        cx: &mut Context<V>,
    ) -> DraftInput {
        Self::with_submit(
            value,
            input,
            field,
            move |view, _, window, cx| on_submit(view, window, cx),
            window,
            cx,
        )
    }

    /// As [`Self::new`], subscription rule included, for an editor that needs the Enter submission's `held` flag: a
    /// repeat still reports `held` when the first press went to another control (the button that opened the dialog,
    /// say), so the editor can act only on a fresh press.
    pub(crate) fn with_submit<V: 'static>(
        value: &str,
        input: TextInputState,
        field: fn(&mut V) -> &mut DraftInput,
        on_submit: impl Fn(&mut V, bool, &mut Window, &mut Context<V>) + 'static,
        window: &mut Window,
        cx: &mut Context<V>,
    ) -> DraftInput {
        input.set_text(value.to_owned(), window, cx);
        let events = input.subscribe(window, cx, move |view, event, window, cx| match event {
            TextInputEvent::Changed => field(view).edited(window, cx),
            TextInputEvent::Submitted { held } => on_submit(view, held, window, cx),
        });
        DraftInput {
            draft: Draft::load(value.to_owned()),
            input,
            edit_revision: 0,
            pushed: Some(value.to_owned()),
            _events: events,
        }
    }

    /// The draft: its value, whether it is touched or saving, and the last refusal.
    pub fn draft(&self) -> &Draft<String> {
        &self.draft
    }

    /// Compare across an async action on this field to tell if a user edit superseded it.
    pub(crate) fn edit_revision(&self) -> u64 {
        self.edit_revision
    }

    /// Show `words` as why the field was not saved ([`Draft::refuse`]).
    pub(crate) fn refuse(&mut self, words: HostText) {
        self.draft.refuse(words);
    }

    /// The field's state, for the editor to draw. The draft owns its subscription; the editor never subscribes to it.
    pub fn input(&self) -> &TextInputState {
        &self.input
    }

    /// The helm pushed `pushed` for this field: the field shows it if the draft follows it ([`Draft::follow`]: only
    /// while untouched and not saving). Setting the field raises no change event, so following never marks it touched.
    pub fn follow(&mut self, pushed: &str, window: &mut Window, cx: &mut App) {
        self.refresh_base(Some(pushed.to_owned()), window, cx);
    }

    /// The raw comparison base. An editor that advances this under a touched draft must show any change and
    /// obtain consent before overwriting it.
    pub fn stored(&self) -> Option<&str> {
        self.pushed.as_deref()
    }

    /// Start a new draft at a fresh read after the editor has locked the field. Adopt the raw stored value even
    /// when the visible text is identical. The reason for a refused save stays until the user tries a new save.
    pub fn reload(&mut self, stored: Option<String>, window: &mut Window, cx: &mut App) {
        self.draft.touched = false;
        self.refresh_base(stored, window, cx);
    }

    /// Follow a nullable load only while untouched. A command can be absent or explicitly disabled, both
    /// displayed as empty, so the text alone cannot supply the next save's precondition.
    pub(crate) fn refresh_base(
        &mut self,
        stored: Option<String>,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.pushed = stored;
        if self.draft.follow(self.pushed.clone().unwrap_or_default()) {
            self.input.set_text(self.draft.value().clone(), window, cx);
        }
    }

    /// Restore the latest saved value. A caller retiring the error with the edit also calls [`Self::forget_refusal`].
    pub fn discard(&mut self, window: AnyWindowHandle, cx: &mut App) {
        self.draft.touched = false;
        self.follow_after_refusal(window, cx);
    }

    /// Drop the reason for the last refused save, for an editor whose user discarded the text it was about. Changes
    /// nothing else.
    pub(crate) fn forget_refusal(&mut self) {
        self.draft.refusal = None;
    }

    /// Count a user-requested replacement (Reset to default) as an edit. Setting the text alone
    /// deliberately raises no change event, so a queued Save could otherwise spend the wrong revision.
    pub(crate) fn replace<V: 'static>(
        &mut self,
        text: &str,
        window: &mut Window,
        cx: &mut Context<V>,
    ) {
        if !self.draft.is_saving() {
            self.input.set_text(text.to_owned(), window, cx);
            self.edited(window, cx);
        }
    }

    /// The user changed the field: mirror it into the draft. While a save is in flight the field is read-only, so an
    /// edit arrives then only if it was queued before the field became read-only; the draft refuses it
    /// ([`Draft::edit`]) and the field is put back to the value being saved. That moves the caret to the end and clears
    /// the field's undo history, which is why read-only is the main guard and this only the backstop.
    fn edited<V: 'static>(&mut self, window: &mut Window, cx: &mut Context<V>) {
        let text = self.input.text(cx).to_string();
        if self.draft.edit(text) {
            self.edit_revision = self.edit_revision.wrapping_add(1);
        } else {
            self.input.set_text(self.draft.value().clone(), window, cx);
        }
        cx.notify();
    }

    /// Save the field's draft as work on `key`, as [`save`] does, holding the field read-only until the helm answers.
    /// After a refusal an untouched draft, which did not follow pushes while saving, takes up the last pushed value:
    /// saving it again must not send back a value someone else has since replaced. A touched draft keeps what the user
    /// typed. Then `then` runs with the outcome.
    pub fn save<V: 'static>(
        view: &mut V,
        field: fn(&mut V) -> &mut DraftInput,
        key: &OpKey,
        command: impl FnOnce(&str) -> Result<Command, PathError>,
        window: &mut Window,
        cx: &mut Context<V>,
        then: impl FnOnce(&mut V, &Settled, &mut Context<V>) + 'static,
    ) -> Result<(), NotStarted> {
        let handle = window.window_handle();
        let started = save(
            view,
            move |view| &mut field(view).draft,
            key,
            |value: &String| command(value),
            cx,
            move |view, settled, cx| {
                let input = field(view);
                input.input.set_read_only(false, cx);
                if let Outcome::Refused(_) = settled.outcome {
                    input.follow_after_refusal(handle, cx);
                }
                then(view, settled, cx);
            },
        );
        if started.is_ok() {
            // The text on screen must stay the text sent, and read-only keeps the caret where it is (Kit drops
            // the undo history, see `TextInputState::set_read_only`). `edited` still undoes an edit that was queued
            // before this took effect.
            field(view).input.set_read_only(true, cx);
        }
        started
    }

    /// Take up the last pushed value after a refused save, if the draft follows it. The field is set once the
    /// completion has returned, since a completion has no window at hand.
    fn follow_after_refusal(&mut self, window: AnyWindowHandle, cx: &mut App) {
        if !self.draft.follow(self.pushed.clone().unwrap_or_default()) {
            return;
        }
        let input = self.input.clone();
        let value = self.draft.value().clone();
        cx.defer(move |cx| {
            let _ = window.update(cx, |_, window, cx| input.set_text(value, window, cx));
        });
    }
}

// ---- Prompt drafts --------------------------------------------------------------------------------------------------

/// What a remounted editor needs to restore the draft, including what Enter will do with it.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct PromptDraft {
    /// Recall and remount must keep an agent's prompt from acquiring human authorship.
    pub(crate) synthetic: bool,
    pub(crate) draft: Kept,
    pub(crate) attachments: Vec<(HostText, String)>,
    /// The draft's own recordings, indexed into `attachments` and measured in the editor's
    /// spelling of `text`. A history walk keeps these with the text it set aside (R-04EA0).
    pub(crate) recordings: Vec<farhelm_proto::direct_agent::PromptRecording>,
}

/// The history walk and the returned-prompt note must agree on which
/// messages have something to show. Check the submitted text and paths
/// directly so drawing a note never has to rebuild the draft.
pub(crate) fn recallable_prompt(text: &str, has_files: bool) -> bool {
    !text.trim().is_empty() || has_files
}

impl PromptDraft {
    /// A blank choice is indistinguishable from the empty editor unless it has a chip.
    /// An upload alone can hold a place in history until its first chip arrives.
    pub(crate) fn recallable(&self) -> bool {
        recallable_prompt(&self.draft.text, !self.attachments.is_empty())
    }

    /// Nothing typed and nothing attached: a draft not worth keeping.
    pub(crate) fn is_empty(&self) -> bool {
        self.draft.text.is_empty() && self.attachments.is_empty()
    }
}

impl From<Kept> for PromptDraft {
    fn from(draft: Kept) -> Self {
        Self {
            draft,
            ..Self::default()
        }
    }
}

/// The part of the prompt history only the app knows about. Up needs to tell a typed `/clear` from one meant
/// for the agent, even after the view that kept it is gone (R-F8PMQ, R-51AQN).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Kept {
    pub(crate) text: String,
    pub(crate) kind: crate::direct_agent::DraftKind,
    /// There was a menu over this text and Escape hasn't dismissed it. Enter over a typed
    /// fragment can bring it back even after a history walk or switching sessions (R-51AQN).
    pub(crate) reopen: bool,
}

/// The prompt drafts of the current UI session, by the session key of the agent they are for (the module docs' "Prompt
/// drafts"). `ui` is the UI session that wrote them; a read or write from any other finds nothing and, writing, starts
/// over, so no draft crosses a reset.
#[derive(Default)]
pub(crate) struct PromptDrafts {
    ui: Option<EntityId>,
    drafts: HashMap<String, PromptDraft>,
    /// Append only until a terminal takes over. Uploads for displaced drafts keep indices here.
    /// Filtering and collapsing adjacent choices must happen on a copy.
    history: HashMap<String, Vec<PromptDraft>>,
    /// A submitted message and the outcome of an interrupted action can both outlive the view.
    /// The host ID lets a takeover find a batch even if a filter hid the row before the clear.
    outboxes: HashMap<String, (crate::direct_agent::view::SessionOutbox, Option<i64>)>,
    /// A host reboot can destroy even a saved queue. Keep the last observation apart from the outbox,
    /// which is allowed to forget a saved send and has the authority to dispatch a held one.
    waiting: HashMap<String, Waiting>,
    /// Only until the one pending launch identifies its session. A filter can
    /// hide the new row before its key is known. Keep no rows or message text.
    launching: Option<HashMap<String, Option<RecoveryOffer>>>,
    /// Bounded by the session's pending forms. Only the first of each priority can have been edited.
    questions: HashMap<String, Vec<QuestionDraft>>,
}

/// A form an agent waits on as the user left it, whether it was open, and what became of the last answer to it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct QuestionDraft {
    pub(crate) form: crate::direct_agent::question::Form,
    pub(crate) open: bool,
    pub(crate) said: Option<crate::direct_agent::question::Said>,
}

impl Global for PromptDrafts {}

/// The current UI session's prompt drafts, forgotten first if another UI session wrote them.
fn current(cx: &mut App) -> &mut PromptDrafts {
    let ui = session::current_ui_session(cx);
    let drafts = cx.default_global::<PromptDrafts>();
    if drafts.ui != ui {
        *drafts = PromptDrafts {
            ui,
            ..Default::default()
        };
    }
    drafts
}

/// Share one outbox with whichever surface currently has this session attached. Resetting
/// the UI forgets the map. A retiring view can only reach its own UI session's copy.
pub(crate) fn outbox(session: &str, cx: &mut App) -> crate::direct_agent::view::SessionOutbox {
    let host = session::current_store(cx).and_then(|store| {
        store
            .read(cx)
            .collections()
            .get::<SessionRow>(session)
            .map(|row| row.host)
    });
    current(cx)
        .outboxes
        .entry(session.to_owned())
        .or_insert_with(|| (Default::default(), host))
        .0
        .clone()
}

/// Visit every outbox, including those without a mounted view. The live listing wins
/// over the fallback captured before filtering.
pub(crate) fn return_held_for_host(
    host: i64,
    rows: &farhelm_helm_client::Collections,
    cx: &mut App,
) {
    let mut changed = false;
    for (key, (outbox, saved)) in &current(cx).outboxes {
        if rows.get::<SessionRow>(key).map(|row| row.host).or(*saved) == Some(host) {
            changed |= outbox.return_held();
        }
    }
    if changed {
        cx.refresh_windows();
    }
}

/// The unavailable card can open before the session has ever had an editor. Looking up its
/// submissions must neither create an outbox nor expose one from a previous UI session.
pub(crate) fn existing_outbox<'a>(
    session: &str,
    cx: &'a App,
) -> Option<&'a crate::direct_agent::view::SessionOutbox> {
    cx.try_global::<PromptDrafts>()
        .filter(|drafts| drafts.ui == session::current_ui_session(cx))?
        .outboxes
        .get(session)
        .map(|(outbox, _)| outbox)
}

/// The stream or a pending upload can still answer after the host went offline.
/// A notify on the editor alone misses the card when that editor is parked.
pub(crate) fn refresh_unavailable(key: &str, cx: &mut App) {
    if session::current_store(cx).is_some_and(|store| {
        store
            .read(cx)
            .collections()
            .get::<SessionRow>(key)
            .is_some_and(|row| row.stale)
    }) && crate::local_state::selected(cx).as_deref() == Some(key)
    {
        cx.refresh_windows();
    }
}

/// One bounded queue per session, shared with its view so a late callback after a UI reset
/// can only touch the old copy. A new run replaces the queue even when it starts empty.
pub(crate) type Waiting = std::rc::Rc<std::cell::RefCell<LastQueue>>;

/// A missing row says nothing about the agent. A row without an instance
/// identifies the original agent, including after any number of Restarts.
#[derive(Clone)]
struct Agent {
    instance: Option<String>,
    stream: StreamKind,
    /// Orders a delayed launch answer against a different listed agent.
    /// A change to this number alone is never evidence of replacement.
    generation: Option<i64>,
}

impl Agent {
    fn of(info: &farhelm_proto::SessionInfo) -> Self {
        Self {
            instance: info.agent_instance.clone(),
            stream: info.agent_kind.stream_kind(),
            generation: info.launch_order.generation(),
        }
    }

    /// A view can mount on the initial snapshot, before the first list change.
    fn listed(key: &str, cx: &App) -> Option<Self> {
        session::current_store(cx).and_then(|store| {
            store
                .read(cx)
                .collections()
                .get::<SessionRow>(key)
                .map(|row| Self::of(&row.info))
        })
    }
}

/// Replace with can supply a first message of its own. Keep each copy
/// apart from the current agent's evidence, even for identical words.
pub(crate) struct LaunchCopy {
    instance: Option<String>,
    pub(crate) text: String,
    pub(crate) not_sent: bool,
}

/// A queue snapshot and the launch message have the same lifetime across views. Replacing the queue
/// leaves the launch copy alone because that message need never appear in the ordinary queue.
#[derive(Default)]
pub(crate) struct LastQueue {
    agent: Option<Agent>,
    /// Frozen when the agent leaves. Evidence on the new stream applies
    /// only to `initial`, even before the new launch reply arrives.
    pub(crate) earlier: Vec<LaunchCopy>,
    /// A successful Replace with reply can lead the list. Its text
    /// belongs to neither the old agent nor an earlier recovery offer.
    pending: Option<LaunchCopy>,
    /// Unlike queued sends the launch message has no editor. The listing can open its stream before the
    /// launcher gets the reply, so keep evidence even while we don't have the submitted text yet.
    initial: Option<String>,
    delivery: InitialDelivery,
    /// The recovery offers and Quit labels last seen for this key. A fresh row wins.
    hidden: RecoveryOffer,
    /// Original messages in queue order, including the IDs used to exclude returned prompts.
    pub(crate) messages: Vec<farhelm_proto::direct_agent::QueuedPrompt>,
}

/// The host can prove a read or a loss, or report that someone took the message back. A launch
/// reply, a saved queue or an echo proves none of these.
#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum InitialDelivery {
    #[default]
    Unknown,
    /// The complete record at the start of this attachment still had the launch message in flight.
    Open,
    NotSent,
    /// The agent read it, or someone took it back. Either way this copy has nothing left
    /// to protect, even if the launch reply arrives later.
    Settled,
}

/// The launch slot serializes submissions. Track keys through provisioning
/// so a complete listing can settle even an earlier filtered removal.
/// Release and UI reset drop all keys.
pub(crate) fn track_launch(active: bool, cx: &mut App) {
    current(cx).launching = active.then(HashMap::new);
}

/// Only the keys are useful across provisioning. A pushed status before
/// the host lookup cannot supersede what the lookup reports.
pub(crate) fn begin_launch_lookup(cx: &mut App) {
    if let Some(launching) = &mut current(cx).launching {
        for offer in launching.values_mut() {
            *offer = None;
        }
    }
}

/// The host lookup can be the only evidence of failure for a filtered
/// environment. A pushed row can already have superseded that reply, even
/// if the row itself has since disappeared. Never infer a queue from a create.
pub(crate) fn keep_launch_message(
    info: &farhelm_proto::SessionInfo,
    host: Option<(i64, HostText)>,
    text: String,
    cx: &mut App,
) {
    let listed = Agent::listed(&info.id, cx);
    let drafts = current(cx);
    let observed = drafts
        .launching
        .as_ref()
        .and_then(|rows| rows.get(&info.id))
        .cloned()
        .flatten();
    let slot = drafts.waiting.entry(info.id.clone()).or_default();
    {
        let mut queue = slot.borrow_mut();
        // A create may never appear in the filtered list. The launcher knows its host even
        // then. A later push for this exact session supersedes the reply's title and
        // status together. Leave any queue evidence from its own attachment alone.
        let launch = observed.unwrap_or_else(|| RecoveryOffer {
            first: first_offer(info),
            label: host.map(|(id, name)| ExitLabel {
                title: HostText::from_host(info.title.as_str()),
                host: id,
                name: Some(name),
            }),
            ..Default::default()
        });
        queue.hidden = RecoveryOffer {
            queued: queue.hidden.queued,
            ..launch
        };
        let agent = Agent::of(info);
        let launch_agent = queue.hidden.agent.clone();
        let owner = queue
            .agent
            .get_or_insert_with(|| listed.or(launch_agent).unwrap_or_else(|| agent.clone()));
        if owner.instance != agent.instance {
            // A push and the launch reply can arrive in either order. Leave
            // the listed agent's read evidence alone. If this reply led the
            // push, observe_agent will pick this copy up by instance.
            let earlier = agent.instance.is_none()
                || owner
                    .generation
                    .zip(agent.generation)
                    .is_some_and(|(listed, reply)| listed > reply);
            let discarded =
                owner.stream == StreamKind::Grid && agent.stream == StreamKind::DirectAgent;
            let copy = LaunchCopy {
                instance: agent.instance,
                text,
                not_sent: false,
            };
            if !earlier {
                queue.pending = Some(copy);
            } else if !discarded {
                queue.earlier.push(copy);
            }
            drop(queue);
            cx.refresh_windows();
            return;
        }
    }
    keep_initial(&info.id, text, cx);
    // A read can beat the create reply, leaving no launch text to protect.
    prune_exit_label(&info.id, cx);
}

/// Store only an accepted launch addressed to the current agent.
/// Nothing here feeds the editor, history or dispatch.
pub(crate) fn keep_initial(session: &str, text: String, cx: &mut App) {
    if text.is_empty() {
        return;
    }
    let agent = Agent::listed(session, cx);
    let mut queue = current(cx)
        .waiting
        .entry(session.to_owned())
        .or_default()
        .borrow_mut();
    if queue.agent.is_none() {
        queue.agent = agent;
    }
    if queue.delivery != InitialDelivery::Settled {
        queue.initial = Some(text);
        drop(queue);
        // The row can already be selected and showing a failure when the create reply arrives.
        cx.refresh_windows();
    }
}

impl LastQueue {
    /// A message taken back is settled (R-ACCKR). The outbox returns it to the viewer that asked,
    /// to an empty editor or otherwise to prompt history (R-A70GF), and protects the text until it
    /// is there. Other viewers keep nothing. Keeping this copy too would go on calling the message
    /// undelivered after the user cleared that draft or sent it again under a new ID.
    pub(crate) fn initial_taken_back(&mut self, cx: &mut App) {
        self.delivery = InitialDelivery::Settled;
        self.refresh_initial(cx);
    }

    /// A reattach can show the same queue again while a filter hides its session.
    /// Even a complete replay can predate the interruption. Keep the offer for
    /// those IDs until the listing settles it, even if the host recovered sooner.
    /// Once none of the old IDs remain, an earlier interruption says nothing
    /// about the new messages, even if someone queued the same text again.
    pub(crate) fn replace_messages(
        &mut self,
        prompts: &[farhelm_proto::direct_agent::QueuedPrompt],
    ) {
        if self.hidden.queued
            && !prompts.iter().any(|new| {
                self.messages
                    .iter()
                    .any(|old| old.prompt_id == new.prompt_id)
            })
        {
            self.hidden.queued = false;
        }
        self.messages = prompts.to_vec();
    }

    /// A live loss can fall out of recall even in the batch that brings it. Look for the supervisor's
    /// launch ID (PromptRecord::initial_id) before trimming, then apply the answer only if validation passes.
    pub(crate) fn initial_loss(
        ledger: &str,
        losses: &[farhelm_proto::direct_agent::Undelivered],
    ) -> Option<bool> {
        let id = format!("initial-{ledger}");
        losses
            .iter()
            .find(|loss| loss.prompt_id == id)
            .map(|loss| loss.uncertain)
    }

    /// Only a full record establishes which message this attachment can account for at exit. An absent
    /// entry on reattach cancels that inference. A later identical send always has a different ID.
    pub(crate) fn observe_initial(
        &mut self,
        ledger: &str,
        record: Option<&[farhelm_proto::direct_agent::PromptEntry]>,
        loss: Option<bool>,
        cx: &mut App,
    ) {
        use farhelm_proto::direct_agent::PromptState;
        if matches!(
            self.delivery,
            InitialDelivery::Settled | InitialDelivery::NotSent
        ) {
            return;
        }
        let id = format!("initial-{ledger}");
        let entry = record.and_then(|entries| entries.iter().find(|entry| entry.prompt_id == id));
        self.delivery = match (loss, entry.map(|entry| (entry.state, entry.read))) {
            (Some(false), _) | (_, Some((PromptState::Undelivered | PromptState::Refused, _))) => {
                InitialDelivery::NotSent
            }
            (Some(true), _) => InitialDelivery::Unknown,
            (_, Some((PromptState::TakenBack, _) | (PromptState::Sent, true))) => {
                InitialDelivery::Settled
            }
            (_, Some((PromptState::Waiting | PromptState::Sent, _))) => InitialDelivery::Open,
            _ if record.is_some() => InitialDelivery::Unknown,
            _ => return,
        };
        self.refresh_initial(cx);
    }

    /// R-ACCKR lists every lost or uncertain prompt before a live exit. Only an ID we saw open on
    /// this attachment and followed through that last batch can be retired by its absence.
    pub(crate) fn initial_at_exit(&mut self, cx: &mut App) {
        if self.delivery == InitialDelivery::Open {
            self.delivery = InitialDelivery::Settled;
            self.refresh_initial(cx);
        }
    }

    /// The session pane owns Copy even when the direct view is parked.
    fn refresh_initial(&mut self, cx: &mut App) {
        if self.initial.is_some() {
            if self.delivery == InitialDelivery::Settled {
                self.initial = None;
            }
            cx.refresh_windows();
        }
    }

    /// The raw message for Copy and whether the host ruled out delivery.
    pub(crate) fn initial(&self) -> Option<(&str, bool)> {
        Some((
            self.initial.as_deref()?,
            self.delivery == InitialDelivery::NotSent,
        ))
    }
}

/// The attachment writes here while live. Reading the recovery card must never create an attachment.
pub(crate) fn waiting(session: &str, cx: &mut App) -> Waiting {
    let listed = Agent::listed(session, cx);
    // Hand the observation to the new view. A late event from its predecessor can now only
    // change the old slot, even if neither attachment identified the run.
    let slot = current(cx).waiting.entry(session.to_owned()).or_default();
    let mut previous = slot.take();
    if previous.agent.is_none() {
        previous.agent = listed;
    }
    *slot = std::rc::Rc::new(std::cell::RefCell::new(previous));
    slot.clone()
}

/// Only the current UI session may expose prompts copied from a host.
pub(crate) fn last_queue(session: &str, cx: &App) -> Option<Waiting> {
    cx.try_global::<PromptDrafts>()
        .filter(|drafts| drafts.ui == session::current_ui_session(cx))?
        .waiting
        .get(session)
        .cloned()
}

/// A Restart can be requested from the sidebar even for a chat whose view is gone.
/// Only an existing draft store has a note to dismiss.
pub(crate) fn restarting(session: &str, cx: &App) {
    if let Some(outbox) = existing_outbox(session, cx) {
        outbox.restarting();
    }
}

/// The session's local history, including drafts left behind even when the editor itself is empty.
pub(crate) fn prompt_history<'a>(session: &str, cx: &'a App) -> &'a [PromptDraft] {
    cx.try_global::<PromptDrafts>()
        .filter(|drafts| drafts.ui == session::current_ui_session(cx))
        .and_then(|drafts| drafts.history.get(session))
        .map_or(&[], Vec::as_slice)
}

/// Append newest last. Write through immediately so the view can go away as soon as a send settles.
pub(crate) fn prompt_history_mut<'a>(session: &str, cx: &'a mut App) -> &'a mut Vec<PromptDraft> {
    current(cx).history.entry(session.to_owned()).or_default()
}

/// Keep `draft` as what the user has filled into the form session `session`'s agent waits on.
pub(crate) fn keep_question(session: &str, draft: QuestionDraft, cx: &mut App) {
    let kept = current(cx).questions.entry(session.to_owned()).or_default();
    kept.retain(|old| old.form.request().blocking != draft.form.request().blocking);
    kept.push(draft);
}

/// Return only answers entered for this exact form during the current UI session.
pub(crate) fn question(
    session: &str,
    request: &farhelm_proto::direct_agent::QuestionRequest,
    cx: &App,
) -> Option<QuestionDraft> {
    let drafts = cx.try_global::<PromptDrafts>()?;
    (drafts.ui == session::current_ui_session(cx)).then_some(())?;
    drafts
        .questions
        .get(session)?
        .iter()
        .find(|draft| draft.form.is_for(request))
        .cloned()
}

/// Both Quit and Stop turn can lose answers to forms outside the dock, including an
/// optional form displaced by a blocking one. Only the conversation can retire them
/// on withdrawal or exit. The session listing can still describe the previous run.
pub(crate) fn has_unsent_answers(session: &str, cx: &App) -> bool {
    cx.try_global::<PromptDrafts>()
        .filter(|drafts| drafts.ui == session::current_ui_session(cx))
        .and_then(|drafts| drafts.questions.get(session))
        .is_some_and(|forms| forms.iter().any(|draft| draft.form.has_input()))
}

/// A question that was settled must lose its answers even if it was behind another form at the time.
pub(crate) fn retain_questions(
    session: &str,
    waiting: &[farhelm_proto::direct_agent::QuestionRequest],
    cx: &mut App,
) {
    // Most agents never ask, so don't touch the store for every message they send.
    if question_kept(session, cx) {
        let drafts = current(cx);
        if let Some(kept) = drafts.questions.get_mut(session) {
            kept.retain(|draft| waiting.iter().any(|request| draft.form.is_for(request)));
            if kept.is_empty() {
                drafts.questions.remove(session);
                // The stream batch retires the label after checking for pending uploads.
            }
        }
    }
}

fn question_kept(session: &str, cx: &App) -> bool {
    cx.try_global::<PromptDrafts>()
        .is_some_and(|drafts| drafts.questions.contains_key(session))
}

/// Keep `draft` as session `session`'s prompt draft for the current UI session, or forget it when it is empty.
pub(crate) fn keep_prompt(session: &str, draft: PromptDraft, cx: &mut App) {
    let drafts = current(cx);
    if draft.is_empty() {
        if drafts.drafts.remove(session).is_some() {
            prune_exit_label(session, cx);
        }
    } else {
        drafts.drafts.insert(session.to_owned(), draft);
    }
}

/// Append a chip outside the live editor. A displaced draft owns its upload even if
/// another walk has since set a different draft aside. Return the receiving draft
/// so dictation can put its instruction beside the chip (R-04EA0). A slot was
/// reserved on admission, but if the draft is full the caller must report that
/// the file reached the host without making it into the draft. The same
/// applies when a switch to a terminal has already dropped that history.
pub(crate) fn append_attachment<'a>(
    session: &str,
    uploaded: &crate::terminal::attachments::Uploaded,
    set_aside: Option<&'a mut PromptDraft>,
    cx: &'a mut App,
) -> Option<&'a mut PromptDraft> {
    let draft = match (uploaded.history, set_aside) {
        (Some(index), _) => prompt_history_mut(session, cx).get_mut(index)?,
        (None, Some(draft)) => draft,
        (None, None) => {
            // With no editor to take the upload, this is the only update the card gets.
            refresh_unavailable(session, cx);
            current(cx).drafts.entry(session.to_owned()).or_default()
        }
    };
    if draft.attachments.len() >= farhelm_proto::direct_agent::DIRECT_AGENT_MAX_ATTACHMENTS {
        return None;
    }
    draft
        .attachments
        .push((uploaded.name().clone(), uploaded.path().to_owned()));
    Some(draft)
}

/// Session `session`'s kept prompt draft, if the current UI session kept one.
pub(crate) fn prompt(session: &str, cx: &App) -> Option<PromptDraft> {
    prompt_ref(session, cx).cloned()
}

/// Recovery cards and composer notifications can inspect a draft without
/// copying the text and every attachment path on each redraw or caret move.
pub(crate) fn prompt_ref<'a>(session: &str, cx: &'a App) -> Option<&'a PromptDraft> {
    let drafts = cx.try_global::<PromptDrafts>()?;
    (drafts.ui == session::current_ui_session(cx))
        .then(|| drafts.drafts.get(session))
        .flatten()
}

/// The unsent text belongs to the session even after its editor has gone away (R-F8PMQ).
/// Copy reads the original spelling, including whitespace, never the escaped display text or a
/// history entry the editor was showing when the agent ended.
pub(crate) fn prompt_text<'a>(session: &str, cx: &'a App) -> Option<&'a str> {
    prompt_ref(session, cx)
        .map(|prompt| prompt.draft.text.as_str())
        .filter(|text| !text.is_empty())
}

/// Warn when switching from a chat to a terminal would strand local text (R-CR7XB).
pub(crate) const DRAFT_LOSS_WARNING: &str =
    "You'll lose any unsent draft or copies of failed or unconfirmed messages.";

/// Recovery can hide a failed launch or an interruption until the supervisor
/// can read its records. An ordinary first status still pending says nothing
/// new about the delivery of messages already saved on the host.
fn delivery_uncertain(info: &farhelm_proto::SessionInfo) -> bool {
    info.status == SessionStatus::Interrupted
        || (info.status == SessionStatus::Unknown && !info.has_provisional_unknown_status())
}

/// Use the same evidence for the first-message Copy button and the loss warning.
/// Capturing a terminal agent's conversation shows that it started. Keep the copy
/// in case a later listing reports failure, but don't offer it on an ordinary exit.
pub(crate) fn offers_first_message(row: &SessionRow) -> bool {
    first_offer(&row.info)
}

/// The same session information arrives in a create reply without a list row.
fn first_offer(info: &farhelm_proto::SessionInfo) -> bool {
    if info.agent_kind.stream_kind() == farhelm_proto::StreamKind::Grid
        && info.restart_offer == farhelm_proto::RestartOffer::Resume
        && matches!(info.status, SessionStatus::Exited { .. })
    {
        return false;
    }
    info.terminal_missing
        || delivery_uncertain(info)
        || matches!(
            info.status,
            SessionStatus::Error { .. } | SessionStatus::Exited { .. }
        )
}

/// Only interrupted sessions offer the last saved queue for copying, even when the host is offline.
/// An unreliable status alone can offer the first message, but not the queue.
pub(crate) fn offers_queue(row: &SessionRow) -> bool {
    row.info.status == SessionStatus::Interrupted
}

/// The two names can change independently. The registry id lets Quit follow an alias
/// change even after the session list has stopped carrying this row.
#[derive(Clone)]
pub(crate) struct ExitLabel {
    pub(crate) title: HostText,
    host: i64,
    name: Option<HostText>,
}

impl ExitLabel {
    /// Capture only the names needed if this row disappears between pushes (R-H800G).
    pub(crate) fn from_row(row: &SessionRow, rows: &farhelm_helm_client::Collections) -> Self {
        Self {
            title: HostText::from_host(row.info.title.as_str()),
            host: row.host,
            name: crate::hosts::identity::row_host_name(row, Some(rows)),
        }
    }

    /// Host aliases can change while a filter hides this session. Registry ids
    /// identify entries even when two hosts report the same bare session id.
    pub(crate) fn host_name(&self, rows: &farhelm_helm_client::Collections) -> Option<HostText> {
        rows.get::<HostView>(&HostView::key(self.host))
            .map(crate::hosts::identity::display_name)
            .or_else(|| self.name.clone())
    }
}

/// Only a session already in the loss report needs a name. A read mustn't create a queue.
pub(crate) fn hidden_label(key: &str, cx: &App) -> Option<ExitLabel> {
    last_queue(key, cx)?.borrow().hidden.label.clone()
}

/// A file still in transit can become the first chip of an otherwise empty draft.
/// Recheck the current uploads when the editor clears or a handoff finishes.
pub(crate) fn prune_exit_label(key: &str, cx: &App) {
    if let Some(drafts) = cx.try_global::<PromptDrafts>()
        && drafts.ui == session::current_ui_session(cx)
        && drafts.waiting.contains_key(key)
        && !crate::terminal::attachments::active_targets(cx)
            .iter()
            .any(|target| target.tab.is_none() && target.session == key)
    {
        drafts.forget_unused_label(key);
    }
}

/// A parked stream can settle the last local message without another listing or editor event.
/// An old attachment may finish after a reset or remount. Only the current owner can retire a name.
pub(crate) fn settled_input(key: &str, owner: &Waiting, cx: &App) {
    if let Some(drafts) = cx.try_global::<PromptDrafts>()
        && drafts.ui == session::current_ui_session(cx)
        && drafts
            .waiting
            .get(key)
            .is_some_and(|slot| std::rc::Rc::ptr_eq(slot, owner))
    {
        drafts.forget_unused_label(key);
    }
}

/// A host can leave the registry after a rename while a filter still hides its sessions.
/// Remember its final name until the sessions collection settles their absence.
pub(crate) fn remember_removed_hosts(rows: &farhelm_helm_client::Collections, cx: &mut App) {
    let drafts = current(cx);
    let remember = |offer: &mut RecoveryOffer| {
        if let Some(label) = &mut offer.label {
            label.name = label.host_name(rows);
        }
    };
    for queue in drafts.waiting.values() {
        remember(&mut queue.borrow_mut().hidden);
    }
    if let Some(launching) = &mut drafts.launching {
        for offer in launching.values_mut().flatten() {
            remember(offer);
        }
    }
}

/// A complete list can settle absence even when no rows change. Remember that
/// verdict separately from a session with neither Copy offer and a real draft.
#[derive(Clone, Default)]
struct RecoveryOffer {
    agent: Option<Agent>,
    gone: bool,
    first: bool,
    queued: bool,
    label: Option<ExitLabel>,
}

impl RecoveryOffer {
    /// A filter can hide a session between the push announcing failure and the next frame.
    fn for_row(row: &SessionRow, rows: &farhelm_helm_client::Collections) -> Self {
        Self {
            agent: Some(Agent::of(&row.info)),
            gone: false,
            first: offers_first_message(row),
            queued: offers_queue(row),
            label: Some(ExitLabel::from_row(row, rows)),
        }
    }
}

/// Capture the last status and names just before the store drops a row. An interruption and
/// a filter can arrive in consecutive pushes without a view or Quit seeing either
/// in between. A launch can also finish before its reply tells us which
/// session owns the first message, even with no chat view to hold a slot.
pub(crate) fn remember_hidden(
    removed: &[String],
    rows: &farhelm_helm_client::Collections,
    next_is_complete: bool,
    cx: &mut App,
) {
    // An upload can be the first chip in an otherwise empty draft, even after the
    // filter unmounts the editor. Keep its name through that handoff.
    let uploads = if next_is_complete || removed.is_empty() {
        Vec::new()
    } else {
        crate::terminal::attachments::active_targets(cx)
    };
    let drafts = current(cx);
    if next_is_complete {
        // A live row always wins. Before a filter can hide it again the loop
        // below replaces this fallback with that row's actual offers. Until
        // then any absent owner is gone, even after a metadata-only change.
        for key in drafts
            .drafts
            .keys()
            .chain(drafts.questions.keys())
            .chain(drafts.outboxes.keys())
        {
            if !drafts.waiting.contains_key(key) {
                drafts.waiting.entry(key.clone()).or_default();
            }
        }
        let gone = RecoveryOffer {
            gone: true,
            ..Default::default()
        };
        for queue in drafts.waiting.values() {
            queue.borrow_mut().hidden = gone.clone();
        }
        return;
    }
    for key in removed {
        let Some(row) = rows.get::<SessionRow>(key) else {
            continue;
        };
        if let Some((_, host)) = drafts.outboxes.get_mut(key) {
            host.get_or_insert(row.host);
        }
        // A draft or an answer can outlive its view. Keep its label even if
        // there was no message queue to remember.
        if drafts.drafts.contains_key(key)
            || drafts.questions.contains_key(key)
            || drafts.outboxes.contains_key(key)
        {
            drafts.waiting.entry(key.clone()).or_default();
        }
        if let Some(queue) = drafts.waiting.get(key) {
            queue.borrow_mut().hidden = RecoveryOffer::for_row(row, rows);
            if !uploads
                .iter()
                .any(|target| target.tab.is_none() && target.session == *key)
            {
                drafts.forget_unused_label(key);
            }
        }
    }
}

/// Follow changes of agent even between launches. This runs while the
/// store is borrowed, before observers can mount the next agent's view.
///
/// A filter can remove a row that predates the launcher's host lookup. Only
/// an actual update or a proven absence can supersede that lookup. The two
/// replies share no revision, so prefer a pushed status during the request.
/// Read the resulting collection so a complete but unrelated change doesn't
/// retire an offer for a session that's still listed.
pub(crate) fn observe_launch(
    changes: &farhelm_helm_client::PushedChanges,
    rows: &farhelm_helm_client::Collections,
    cx: &mut App,
) {
    let drafts = current(cx);
    for (key, _) in &changes.upsert {
        if let Some(row) = rows.get::<SessionRow>(key) {
            drafts.observe_agent(key, &row.info);
            if let Some(launching) = &mut drafts.launching {
                launching.insert(key.clone(), Some(RecoveryOffer::for_row(row, rows)));
            }
        }
    }
    let Some(launching) = &mut drafts.launching else {
        return;
    };
    let gone = RecoveryOffer {
        gone: true,
        ..Default::default()
    };
    // A filter gives us the identity but no new status. A later complete
    // listing can prove deletion without removing the same key twice.
    // Never infer deletion of an unseen launch from an earlier list that
    // may predate the new host's first refresh.
    for key in &changes.remove {
        launching.entry(key.clone()).or_default();
    }
    for (key, offer) in launching {
        if session::listing_proves_gone(rows, key) {
            *offer = Some(gone.clone());
        }
    }
}

impl PromptDrafts {
    /// Run before views see the list change, including when a filter hid the
    /// old agent and there's no editor left to notice its replacement.
    /// The list keeps the old instance through a failed start that rolls back.
    fn observe_agent(&mut self, key: &str, info: &farhelm_proto::SessionInfo) {
        let Some(slot) = self.waiting.get_mut(key) else {
            return;
        };
        let agent = Agent::of(info);
        {
            let mut queue = slot.borrow_mut();
            if queue
                .agent
                .as_ref()
                .is_none_or(|old| old.instance == agent.instance)
            {
                queue.agent = Some(agent);
                return;
            }
        }
        // New slots isolate even the last callbacks of a departing view.
        let mut old = slot.take();
        let mut next = LastQueue::default();
        if let Some(copy) = old.pending.take() {
            if copy.instance == agent.instance {
                next.initial = Some(copy.text);
            } else {
                // The list can skip an entire run while disconnected.
                old.earlier.push(copy);
            }
        }
        self.questions.remove(key);
        if agent.stream == StreamKind::Grid
            && old
                .agent
                .as_ref()
                .is_some_and(|a| a.stream == StreamKind::DirectAgent)
        {
            self.drafts.remove(key);
            self.history.remove(key);
            self.outboxes.remove(key);
        } else {
            // Delivered history lives in the old transcript. Local history
            // contains displaced drafts and messages handed back to the user.
            if let Some((outbox, _)) = self.outboxes.get_mut(key) {
                outbox.replaced();
            }
            next.earlier = old.earlier;
            if let (Some(text), Some(previous)) = (old.initial, old.agent) {
                next.earlier.push(LaunchCopy {
                    instance: previous.instance,
                    text,
                    not_sent: old.delivery == InitialDelivery::NotSent,
                });
            }
        }
        next.agent = Some(agent);
        *slot = std::rc::Rc::new(std::cell::RefCell::new(next));
    }

    /// Clearing a hidden editor shouldn't leave a label for the next edit.
    /// A send can clear that editor while handing the message to the outbox,
    /// and the first message or the saved queue can still need the name later.
    fn forget_unused_label(&self, key: &str) {
        if self.drafts.contains_key(key) || self.questions.contains_key(key) {
            return;
        }
        if let Some(queue) = self.waiting.get(key) {
            let mut queue = queue.borrow_mut();
            if queue.hidden.label.is_some()
                && queue.initial.is_none()
                && queue.earlier.is_empty()
                && queue.pending.is_none()
                && queue.messages.is_empty()
                && !self
                    .outboxes
                    .get(key)
                    .is_some_and(|(outbox, _)| outbox.has_recovery(true) || outbox.awaits_answer())
            {
                queue.hidden.label = None;
            }
        }
    }

    /// A later filter can't bring back a deleted session. Keep its inputs
    /// intact in case the same row really does return.
    fn gone(&self, key: &str, cx: &App) -> bool {
        session::proven_gone(key, cx)
            || (self
                .waiting
                .get(key)
                .is_some_and(|q| q.borrow().hidden.gone)
                && session::current_store(cx).is_some_and(|store| {
                    store
                        .read(cx)
                        .collections()
                        .get::<SessionRow>(key)
                        .is_none()
                }))
    }

    /// The retained draft is the one restored on return, even during a history
    /// walk. Copy still needs its exact whitespace. Only the loss check trims it.
    /// Replace exempts files alone, while app exit loses the whole draft (R-WP6AH).
    fn loss(&self, key: &str, include_files: bool, cx: &App) -> bool {
        self.draft_loss(key, include_files) || self.recovery(key, include_files, cx, |_| true)
    }

    /// A history walk leaves the actual draft here. The entry on display is already in history.
    fn draft_loss(&self, key: &str, include_files: bool) -> bool {
        self.drafts.get(key).is_some_and(|draft| {
            !draft.draft.text.trim().is_empty() || (include_files && !draft.attachments.is_empty())
        })
    }

    /// A reboot makes even a saved queue uncertain. A running session's ordinary
    /// queue and launch arguments aren't recovery messages. A filter or failed
    /// listing changes neither conclusion.
    fn recovery(
        &self,
        key: &str,
        include_files: bool,
        cx: &App,
        mut matches: impl FnMut(Recovery<'_>) -> bool,
    ) -> bool {
        if self.outboxes.get(key).is_some_and(|(outbox, _)| {
            outbox.any_recovery(include_files, |id| matches(Recovery::Prompt(id)))
        }) {
            return true;
        }
        let Some(waiting) = self.waiting.get(key) else {
            return false;
        };
        let queue = waiting.borrow();
        let store = session::current_store(cx);
        let row = store
            .as_ref()
            .and_then(|store| store.read(cx).collections().get::<SessionRow>(key));
        queue
            .earlier
            .iter()
            .chain(&queue.pending)
            .any(|copy| !copy.text.trim().is_empty() && matches(Recovery::Earlier(&copy.instance)))
            || (row.map_or(queue.hidden.first, offers_first_message)
                && queue
                    .initial()
                    .is_some_and(|(text, _)| !text.trim().is_empty())
                && matches(Recovery::Initial))
            || (row.map_or(queue.hidden.queued, offers_queue)
                && queue.messages.iter().any(|message| {
                    !message.text.trim().is_empty() && matches(Recovery::Prompt(&message.prompt_id))
                }))
    }
}

/// The active launch copy is unique to the agent. Both other sources can gain
/// a new message while an earlier one disappears, leaving the count unchanged.
enum Recovery<'a> {
    Initial,
    Earlier(&'a Option<String>),
    Prompt(&'a str),
}

/// Text at risk when Replace was sent (R-WCVME). The editor stays locked,
/// so presence suffices for its draft. Match recovery copies by prompt ID
/// across the outbox and interrupted queue. A launch copy can predate the
/// first attachment, before we know its ID.
#[derive(Default)]
pub(crate) struct ReplacementLoss {
    draft: bool,
    initial: bool,
    earlier: HashSet<Option<String>>,
    prompts: HashSet<String>,
}

/// Only a dispatched request needs the full snapshot. Menu and focus checks
/// can stop at the first loss without allocating any sets.
pub(crate) fn replacement_baseline(key: &str, cx: &App) -> ReplacementLoss {
    let mut loss = ReplacementLoss::default();
    if let Some(drafts) = cx
        .try_global::<PromptDrafts>()
        .filter(|drafts| drafts.ui == session::current_ui_session(cx))
        && !drafts.gone(key, cx)
    {
        loss.draft = drafts.draft_loss(key, false);
        drafts.recovery(key, false, cx, |copy| {
            match copy {
                Recovery::Earlier(agent) => {
                    loss.earlier.insert(agent.clone());
                }
                Recovery::Initial => {
                    loss.initial = true;
                    if let Some((outbox, _)) = drafts.outboxes.get(key) {
                        loss.prompts.insert(outbox.initial_id());
                    }
                }
                Recovery::Prompt(id) => {
                    loss.prompts.insert(id.to_owned());
                }
            }
            false
        });
    }
    loss
}

/// Consent survives the removal of a warned copy, but never covers a new one.
pub(crate) fn has_unwarned_replacement_loss(
    key: &str,
    baseline: &ReplacementLoss,
    cx: &App,
) -> bool {
    cx.try_global::<PromptDrafts>()
        .filter(|drafts| drafts.ui == session::current_ui_session(cx))
        .is_some_and(|drafts| {
            !drafts.gone(key, cx)
                && ((!baseline.draft && drafts.draft_loss(key, false))
                    || drafts.recovery(key, false, cx, |copy| match copy {
                        Recovery::Earlier(agent) => !baseline.earlier.contains(agent),
                        Recovery::Initial => {
                            !baseline.initial
                                && !drafts.outboxes.get(key).is_some_and(|(outbox, _)| {
                                    baseline.prompts.contains(&outbox.initial_id())
                                })
                        }
                        Recovery::Prompt(id) => !baseline.prompts.contains(id),
                    }))
        })
}

/// Quit loses the entire editor, including attached files, and answers even to
/// minimized forms. Look through all the current UI session's drafts, including
/// those without a mounted view. Return only session keys, never the contents.
pub(crate) fn unfinished(cx: &App) -> Vec<String> {
    let Some(drafts) = cx
        .try_global::<PromptDrafts>()
        .filter(|drafts| drafts.ui == session::current_ui_session(cx))
    else {
        return Vec::new();
    };
    let mut keys: Vec<_> = drafts
        .drafts
        .keys()
        .chain(drafts.questions.keys())
        .chain(drafts.outboxes.keys())
        .chain(drafts.waiting.keys())
        .collect();
    keys.sort_unstable();
    keys.dedup();
    keys.into_iter()
        .filter(|key| unfinished_session(key, cx))
        .cloned()
        .collect()
}

/// Quit and focus return both count attachment-only drafts. Replace uses
/// [`replacement_loss`] to decide whether to ask (R-MSEN9).
pub(crate) fn unfinished_session(key: &str, cx: &App) -> bool {
    cx.try_global::<PromptDrafts>()
        .filter(|drafts| drafts.ui == session::current_ui_session(cx))
        .is_some_and(|drafts| {
            !drafts.gone(key, cx) && (drafts.loss(key, true, cx) || has_unsent_answers(key, cx))
        })
}

/// What a switch from chat to terminal would lose. Attachments alone are exempt
/// (R-MSEN9), and an ended agent no longer has a form to answer.
pub(crate) fn replacement_loss(session: &str, cx: &App) -> bool {
    cx.try_global::<PromptDrafts>()
        .filter(|drafts| drafts.ui == session::current_ui_session(cx))
        .is_some_and(|drafts| !drafts.gone(session, cx) && drafts.loss(session, false, cx))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rule the module exists for: a pushed change never overwrites a field the user touched, or the title
    /// someone is halfway through typing vanishes when an agent renames the session. Specified: an untouched draft
    /// follows a push; once edited it keeps its value through later pushes, even an edit back to the pushed spelling.
    #[test]
    fn a_pushed_change_never_overwrites_a_touched_field() {
        let mut draft = Draft::load("loaded".to_owned());
        assert!(draft.follow("pushed".to_owned()), "untouched follows");
        assert_eq!(draft.value(), "pushed");
        assert!(
            !draft.follow("pushed".to_owned()),
            "an equal push changes nothing"
        );

        assert!(draft.edit("pushed".to_owned()));
        assert!(
            draft.is_touched(),
            "retyping the same text still touches it"
        );
        assert!(draft.edit("typed".to_owned()));
        assert!(!draft.follow("pushed again".to_owned()));
        assert_eq!(
            draft.value(),
            "typed",
            "the push did not overwrite the edit"
        );
    }

    /// While a save is in flight, the value on screen is the one sent. A push that replaced it would show a title the
    /// helm is not saving, and an edit taken then would be lost: the save's success clears the touched mark over text
    /// that was never sent. Specified: a saving draft refuses edits and ignores pushes, keeping the value sent, and
    /// takes both again once its save is done.
    #[test]
    fn a_saving_draft_takes_no_edit_and_no_push_until_its_save_is_done() {
        let mut draft = Draft::load("sent".to_owned());
        draft.saving = true;
        assert!(
            !draft.edit("typed meanwhile".to_owned()),
            "the edit is refused"
        );
        assert!(!draft.follow("pushed".to_owned()), "the push is ignored");
        assert_eq!(draft.value(), "sent");
        assert!(!draft.is_touched());
        draft.settle(&Outcome::Done(None));
        assert!(draft.follow("pushed".to_owned()));
        assert!(draft.edit("typed".to_owned()));
    }

    /// A failed save must not be treated as saved (R-68T9A): R-XRY0V, the Rename rule, keeps the draft and its error
    /// visible for correction, and an accepted save (202) has not taken effect yet. Specified: a refusal keeps the
    /// value and the touched mark and records the helm's words; an accepted save keeps the value and the mark; a done
    /// save clears the mark.
    #[test]
    fn only_a_done_save_counts_as_saved() {
        let mut draft = Draft::load("old".to_owned());
        assert!(draft.edit("bad\ntitle".to_owned()));
        draft.saving = true;
        draft.settle(&Outcome::Refused(crate::operations::Refusal {
            duplicate_identity: None,
            words: HostText::from_host("titles are one line"),
            status: 400,
            markers: Vec::new(),
        }));
        assert_eq!(draft.value(), "bad\ntitle");
        assert!(draft.is_touched() && !draft.is_saving());
        assert_eq!(
            draft.refusal(),
            Some(&HostText::from_host("titles are one line"))
        );

        draft.saving = true;
        draft.settle(&Outcome::Accepted(None));
        assert_eq!(draft.value(), "bad\ntitle");
        assert!(draft.is_touched(), "accepted is not saved yet");

        draft.settle(&Outcome::Done(None));
        assert!(!draft.is_touched(), "done is saved");
    }
}
