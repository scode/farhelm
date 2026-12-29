//! The Tensorlake API key form: the helm's one write-only Tensorlake key, with Save, Test and Clear, and what Settings
//! knows of the Tensorlake account in one opening ([`TensorlakeAccount`]).
//!
//! R-YX7JW (Credentials "includes the same Tensorlake API key form as the Tensorlake section") and R-1TKV9. Ported from
//! the old app's `TensorlakeKey` and `AccountState` (`tensorlake_settings.rs` at reference commit `24bc0580`), with
//! their words. Here's the TLDR of its rules:
//!
//! - **One account per opening, one draft per form.** R-YX7JW puts the same form in Credentials and in Tensorlake, and
//!   (R-1TKV9) a save or clear in either updates both forms' saved-key metadata at once while each keeps its own
//!   unsaved key. So what the helm acknowledged lives in a [`TensorlakeAccount`] the Settings dialog makes once per
//!   opening and hands to each form, and the typed key lives in the form. The account keeps the helm's whole answer,
//!   not only whether a key is saved, because Settings → Tensorlake draws its other parts (the create-without-asking
//!   switch) from it too.
//! - **Two places, one form.** Each form is made for its [`Place`]. In Credentials it is labelled "Tensorlake API key"
//!   and shows no storage warning, since the overview's names this key; in Tensorlake it is labelled "API key" and
//!   shows its own warning, worded for that one key (R-Y6DQK: "in the Tensorlake section the key form shows its own
//!   warning"). Each place's second help line points at the other.
//! - **Read once.** `/api/tensorlake` is helm configuration the helm does not push, so the account reads it when it is
//!   made, and a reply reaches only that opening. Until it answers, every control is locked and the field has no
//!   placeholder; a failed read shows the helm's reason with "Retry loading", and nothing is editable until a retry
//!   answers (the old "a failed load seeds nothing editable"). Whatever else reads the account in that opening (the
//!   Tensorlake section's switch) is locked the same way.
//! - **Write-only.** Clear asks before removing the saved key, even with a replacement in the field (R-QAZZH).
//!   The helm never returns the key. Save sends only the typed key, Clear only the clear flag, so
//!   neither can undo a change made meanwhile to the account's other fields. A done Save or Clear takes the helm's
//!   answer as the account's new metadata and empties the field; a refusal keeps the typed key with the helm's words.
//! - **Saves are the operation store's work** under [`OpKey::preferences`], as every other piece of helm configuration
//!   in Settings saves (`super::agent_trust` has the reasoning): the account has no key of its own, and the embedded
//!   helm answers a key save in milliseconds. A press the key refuses says so under the form ([`Refused`]).
//! - **Test is not a save.** It asks the helm to list sandboxes with the saved key (never the field's text) and reports
//!   how many it sees; it changes nothing, so it is a plain command, as ntfy's Send test is. It waits on Tensorlake, so
//!   it goes out beside the ordered commands ([`crate::operations::send_unordered`]) and holds none of them up.
//! - **One piece of key work at a time, over both forms.** While a Save, Clear or Test of either form is out, both are
//!   locked ([`TensorlakeAccount::key_busy`]), as they are during a replacement check or either key question
//!   ([`TensorlakeKey::waits_for_key`]). A Test runs beside a save, so a Save or Clear pressed in the other form
//!   meanwhile would otherwise leave the Test reporting on a key that is no longer the saved one. Only the form that
//!   asked holds Settings open for it ([`TensorlakeKey::working`]).

use std::cell::Cell;
use std::rc::Rc;

use farhelm_helm_client::{ApiPath, Method, PathError};
use farhelm_proto::tensorlake::{
    CheckKey, KeyCheck, RecordedEntry, SaveSettings, Settings, TestResult,
};
use gpui::{
    AnyWindowHandle, App, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    Subscription, Window, div, px,
};

use super::Refused;
use super::choices;
use crate::components::{Button, HoverHelp, TextInput, TextInputState, Tier};
use crate::drafts::DraftInput;
use crate::environment_ui::tensorlake_unconfirmed;
use crate::focus::Mark;
use crate::host_text::{HostSentence, HostText};
use crate::operations::{Command, NotStarted, OpKey, Outcome, Work};
use crate::prompt::{self, Answer, Inline, Question};
use crate::session;
use crate::theme;

/// The route the account reads and the form saves, as a refusal without words names it.
const ROUTE: &str = "/api/tensorlake";
/// The form's name for [`Refused`], and the prefix of its element ids: the field is `tensorlake-key`, its buttons
/// `tensorlake-key-save`, `-test` and `-clear`, its lines `tensorlake-key-outcome`, `-working` and `-busy`.
pub(super) const ID: &str = "tensorlake-key";

/// `/api/tensorlake`, or with `tail` a route under it (Test's `test`, Create SSH key's `ssh-key`).
pub(super) fn path(tail: &[&str]) -> Result<ApiPath, PathError> {
    let segments: Vec<&str> = std::iter::once("tensorlake")
        .chain(tail.iter().copied())
        .collect();
    ApiPath::api(&segments)
}

/// `PUT /api/tensorlake` with `save`, which names only the field it changes. Turning it into JSON cannot fail (an
/// optional string and two flags); if it ever did, the request would go without a body and the helm would refuse it.
pub(super) fn save_command(save: &SaveSettings) -> Result<Command, PathError> {
    Ok(Command::new(
        Work::Save,
        Method::Put,
        path(&[])?,
        serde_json::to_value(save).ok(),
        format!("PUT {ROUTE}"),
    ))
}

/// Save's request: the typed key and nothing else.
fn key_save(key: &str) -> SaveSettings {
    SaveSettings {
        api_key: Some(key.to_owned()),
        ..SaveSettings::default()
    }
}

/// Clear's request: remove the key, touch nothing else.
fn key_clear() -> SaveSettings {
    SaveSettings {
        clear_api_key: true,
        ..SaveSettings::default()
    }
}

/// What a successful Test says, counting every sandbox the key can see.
fn test_message(result: TestResult) -> String {
    match result.sandboxes {
        1 => "The key works. It can see 1 sandbox.".into(),
        count => format!("The key works. It can see {count} sandboxes."),
    }
}

// ---- The account --------------------------------------------------------------------------------------------------

/// What one opening of Settings knows of the helm's Tensorlake account, as the helm last said it, shared by every key
/// form of that opening and by the Tensorlake section (see the module docs). Made by the dialog when a section that
/// needs it first shows, which is when it reads the route.
///
/// Every done save through `PUT /api/tensorlake` answers with the whole settings, and the account takes that answer
/// whole. The read and the saves are all ordered commands, which the UI channel runs one at a time and answers in order
/// (R-17MA0), so the read's answer and every save's reach the account in the order they were sent, and none carries an
/// older stored value than the answer before it. That is why taking an answer whole is safe here, where the old form,
/// whose requests could overtake each other, copied only the field its control owned.
pub(super) struct TensorlakeAccount {
    /// The helm's settings: the read's answer, then each done save's. `None` until the read answers, and again after a
    /// done Save or Clear of the key whose answer did not decode, until the read that follows it answers.
    settings: Option<Settings>,
    /// Why the last read failed, until a read answers.
    unreadable: Option<HostText>,
    /// How many Saves and Clears of the key either form has had done in this opening. A replaced key can make a list
    /// read with the old one wrong even while a key stays saved, so the list of Sandboxes not on this helm reads again
    /// when this moves ([`super::tensorlake_sandboxes`]). A form hides an outcome from before it moved.
    key_saves: u64,
    /// How many answers the account has had in this opening: a read's, done or failed, or a done save's. The SSH key
    /// group tells an answer that came after a refused Create SSH key from earlier ones by it
    /// ([`super::tensorlake_ssh_key`]); the reads and saves counted here are answered in the order they were sent, so
    /// any later answer says what the helm stores now.
    answers: u64,
    /// The form checking a replacement or asking about saving or clearing the key. Both forms
    /// write the one key, so it holds Save, Clear and Test in both: another write in between would make the check and
    /// the question speak of a saved key that is gone.
    key_check: Option<KeyCheckAt>,
    /// Whether a Save, Clear or Test of the key is out from either form (the module docs).
    key_busy: bool,
}

impl TensorlakeAccount {
    /// The account, reading the helm's Tensorlake settings now.
    pub(super) fn new(cx: &mut Context<Self>) -> Self {
        Self::read(cx);
        TensorlakeAccount {
            settings: None,
            unreadable: None,
            key_saves: 0,
            answers: 0,
            key_check: None,
            key_busy: false,
        }
    }

    /// Which form holds the key for a check or question ([`TensorlakeAccount::key_check`]'s field).
    fn key_check(&self) -> Option<KeyCheckAt> {
        self.key_check
    }

    /// A form's check starts, asks its question or, with `None`, ends. Every form of the opening hears of it.
    fn set_key_check(&mut self, check: Option<KeyCheckAt>, cx: &mut Context<Self>) {
        self.key_check = check;
        cx.notify();
    }

    /// Whether a Save, Clear or Test of the key is out from either form.
    pub(super) fn key_busy(&self) -> bool {
        self.key_busy
    }

    /// A Save, Clear or Test of the key went out, or was answered. Every form redraws and locks or unlocks its field.
    fn set_key_busy(&mut self, busy: bool, cx: &mut Context<Self>) {
        self.key_busy = busy;
        cx.notify();
    }

    /// How many answers the account has had in this opening (see the field).
    pub(super) fn answers(&self) -> u64 {
        self.answers
    }

    /// The helm's settings as last answered; `None` until the read answers, while it keeps failing, and after a key
    /// save whose answer did not decode until the account is read again.
    pub(super) fn settings(&self) -> Option<&Settings> {
        self.settings.as_ref()
    }

    /// Whether the helm has an API key saved, once the account has been read: `None` before then, while the read failed,
    /// and while a key save whose answer did not decode is being read again, which each form treats in its own way (the
    /// key form stays locked; Recipes counts no key).
    pub(super) fn key_set(&self) -> Option<bool> {
        self.settings.as_ref().map(|settings| settings.api_key_set)
    }

    /// How many Saves and Clears of the key have been done in this opening ([`TensorlakeAccount::key_saves`]'s field).
    pub(super) fn key_saves(&self) -> u64 {
        self.key_saves
    }

    /// Why the account could not be read, until a read answers.
    pub(super) fn unreadable(&self) -> Option<&HostText> {
        self.unreadable.as_ref()
    }

    /// Read the account again: Retry loading after a failed read, the SSH key group after a Create SSH key the helm did
    /// not answer as done, whose key may still be on its way ([`super::tensorlake_ssh_key`]), and a key save whose answer
    /// did not decode ([`TensorlakeAccount::key_saved`]). Until the read answers, what the account showed stays shown,
    /// except after that key save, which forgets the settings first.
    pub(super) fn read_again(&mut self, cx: &mut Context<Self>) {
        self.unreadable = None;
        Self::read(cx);
        cx.notify();
    }

    /// Read `/api/tensorlake`, the answer going to this account if its opening is still open, under
    /// [`choices::read_route`]'s contract.
    fn read(cx: &mut Context<Self>) {
        let account = cx.weak_entity();
        choices::read_route(path(&[]), format!("GET {ROUTE}"), cx, move |answer, cx| {
            let _ = account.update(cx, |account, cx| account.answered(answer, cx));
        });
    }

    /// The helm said what it stores: after the read, or as a done Save's or Clear's answer.
    fn answered(&mut self, answer: Result<Settings, HostText>, cx: &mut Context<Self>) {
        self.answers += 1;
        match answer {
            Ok(settings) => {
                self.settings = Some(settings);
                self.unreadable = None;
            }
            Err(reason) => self.unreadable = Some(reason),
        }
        cx.notify();
    }

    /// A done save of the account answered with `body`, the settings the helm now stores. A body that does not decode
    /// (the helm always answers with its settings, so this is a helm the GUI does not understand) reads the account
    /// again: the save is done, but what it stored is unknown, and the account is otherwise read only once per opening,
    /// so the controls would go on showing the choice from before the save until Settings is opened again.
    pub(super) fn acknowledged(&mut self, body: Option<serde_json::Value>, cx: &mut Context<Self>) {
        self.take_answer(body, cx);
    }

    /// A done Save or Clear of the key answered with `body`: one more key save counted, then the helm's settings
    /// taken whole, or, when they do not decode, forgotten and read again.
    ///
    /// Unlike [`TensorlakeAccount::acknowledged`], an answer that does not decode forgets the settings until that read
    /// answers, and says so at once. The key changed, so what the account held describes the previous key, and the
    /// list of Sandboxes not on this helm must stop offering that key's rows now, not when the read answers
    /// ([`super::tensorlake_sandboxes`]). Every control the account locks while it is unread is locked for that read
    /// too, and a load error left from an earlier failed read is dropped with it ([`TensorlakeAccount::read_again`]).
    fn key_saved(&mut self, body: Option<serde_json::Value>, cx: &mut Context<Self>) {
        self.key_saves += 1;
        match decoded(body) {
            Some(settings) => self.answered(Ok(settings), cx),
            None => {
                self.settings = None;
                self.read_again(cx);
            }
        }
    }

    /// [`TensorlakeAccount::acknowledged`]'s work.
    fn take_answer(&mut self, body: Option<serde_json::Value>, cx: &mut Context<Self>) {
        match decoded(body) {
            Some(settings) => self.answered(Ok(settings), cx),
            None => Self::read(cx),
        }
    }
}

/// The settings a done save answered with, or `None` when it answered with none or with something that does not
/// decode as them.
fn decoded(body: Option<serde_json::Value>) -> Option<Settings> {
    body.and_then(|body| serde_json::from_value(body).ok())
}

// ---- The form -----------------------------------------------------------------------------------------------------

/// Where a key form is drawn, which decides its words (the module docs). Both places' forms share their element ids,
/// which is fine because Settings draws one section at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Place {
    /// Settings → Credentials, under the overview's storage warning, which names this key.
    Credentials,
    /// Settings → Tensorlake, with a storage warning of its own.
    Tensorlake,
}

/// What the other form needs to explain the lock. Neither draft ever crosses between forms.
#[derive(Clone, Copy)]
struct KeyCheckAt {
    /// The form that holds the lock.
    place: Place,
    reason: &'static str,
}

impl Place {
    /// The field's label, which is also its accessible name: Credentials names the product to tell this key from the
    /// named secrets around it, while the Tensorlake section's heading already names it.
    pub(super) fn label(self) -> &'static str {
        match self {
            Place::Credentials => "Tensorlake API key",
            Place::Tensorlake => "API key",
        }
    }

    /// Credentials needs the account's name beside the group heading, since this page also holds other secrets.
    pub(super) fn heading_note(self) -> Option<&'static str> {
        match self {
            Place::Credentials => Some("The same key as in Settings → Tensorlake"),
            Place::Tensorlake => None,
        }
    }

    /// The form's note about its other copy.
    pub(super) fn elsewhere(self) -> &'static str {
        match self {
            Place::Credentials => "Changing it here changes it there.",
            Place::Tensorlake => "You can also change it in Settings → Credentials.",
        }
    }

    /// Why the other form is locked while this one checks its typed key, or is `asking` about it.
    fn checked_here(self, asking: bool) -> &'static str {
        match (self, asking) {
            (Place::Credentials, false) => tensorlake_unconfirmed::CHECKING_IN_CREDENTIALS,
            (Place::Credentials, true) => tensorlake_unconfirmed::ASKING_IN_CREDENTIALS,
            (Place::Tensorlake, false) => tensorlake_unconfirmed::CHECKING_IN_TENSORLAKE,
            (Place::Tensorlake, true) => tensorlake_unconfirmed::ASKING_IN_TENSORLAKE,
        }
    }

    /// Whether the form draws its own "Not encrypted on disk" warning: only where no other warning names the key.
    fn warns(self) -> bool {
        match self {
            Place::Credentials => false,
            Place::Tensorlake => true,
        }
    }
}

/// The Tensorlake section's storage warning, the old singular `StorageWarning` body.
pub(super) const STORAGE_WARNING: &str = "Farhelm stores this key in plain text on the machine running the helm. \
                               Anyone who can read Farhelm's data folder can read it. Once saved, Farhelm won't show \
                               the key again.";
pub(super) const KEY_HELP: &str = "Paste a Tensorlake API key";
pub(super) const REPLACE_HELP: &str = "Paste a new Tensorlake API key to replace the saved one";
pub(super) const DASHBOARD_HELP: &str = "Create a key in the Tensorlake dashboard, in the project you want sandboxes \
                                        in. Test lists your sandboxes to check that the saved key works.";

/// Only one form can own a key question. Both questions freeze the acknowledged key change
/// count for this opening. Only Save's callback also needs a copy of the proposed key.
enum KeyCheckStep {
    /// Nothing is being checked.
    None,
    /// The check is out. It counts as part of the save: the form reads as saving, and a close waits for it.
    Out,
    /// The check named entries, and the user has to choose. The draft reads as unsaved again.
    Asking(Inline<u64>),
    /// Clear stays open through the request so a refusal can be answered in place.
    Clearing(Inline<u64>),
}

/// The key form, a view of its own over the opening's [`TensorlakeAccount`]. Settings makes one with Credentials and
/// one with Tensorlake, and keeps each until the dialog closes, so its typed key survives section switches and the
/// credential editor.
pub(super) struct TensorlakeKey {
    pub(super) save_receipt: super::editing::SaveReceipt,
    account: Entity<TensorlakeAccount>,
    /// Where it is drawn ([`Place`]).
    place: Place,
    key: DraftInput,
    /// Whether this form's Clear or Test is out; Save's own flight is the draft's. Both forms' work together is the
    /// account's ([`TensorlakeAccount::key_busy`]).
    working: bool,
    /// A replacement check, its question, or a Clear question through the end of its request.
    check: KeyCheckStep,
    /// How the last Save, Clear or Test went, with the typed key it applies to: the one sent, kept or tested, or the
    /// empty field a done Save or Clear leaves. Shown while the draft still holds that key
    /// ([`TensorlakeKey::outcome`]), so an edit makes it stale, as the old form's `oninput` cleared it; replaced by the
    /// next Save, Clear or Test. The number is the account's count of key changes when the outcome arrived: once a Save
    /// or Clear in the other form moves the count, the outcome is hidden, since it came before that change.
    outcome: Option<(Result<SharedString, HostText>, String, u64)>,
    /// Whether the last Save or Clear sent nothing because another Settings save held the key.
    refused: Refused,
    /// The window the form is drawn in, where a done Save or Clear empties the field.
    window: AnyWindowHandle,
    /// The account's changes, which every form of the opening follows.
    _account: Subscription,
}

impl TensorlakeKey {
    /// The key field is present even while waiting for the account read.
    pub(super) fn search_focus(&self, cx: &App) -> gpui::FocusHandle {
        self.key.input().focus_handle(cx)
    }
    /// The form for `place` over `account`, with an empty field.
    pub(super) fn new(
        account: Entity<TensorlakeAccount>,
        place: Place,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        // A Save or Clear in any form of this opening, or the read, changes what every form shows.
        let account_changes = cx.observe_in(&account, window, |form, _, window, cx| {
            form.placeholder(window, cx);
            form.hold(cx);
        });
        let key = Self::key_input(window, cx);
        let form = TensorlakeKey {
            save_receipt: super::editing::SaveReceipt::default(),
            account,
            place,
            key,
            working: false,
            check: KeyCheckStep::None,
            outcome: None,
            refused: Refused::default(),
            window: window.window_handle(),
            _account: account_changes,
        };
        form.placeholder(window, cx);
        form.hold(cx);
        form
    }

    /// An empty key field. Enter in it saves nothing: the old field sat in no form, so Enter did nothing there. Its
    /// state's one subscription is its draft's (a text field's state takes one), so the form watches no edits itself.
    fn key_input(window: &mut Window, cx: &mut Context<Self>) -> DraftInput {
        let state = TextInputState::new_masked(window, cx);
        DraftInput::new(
            "",
            state,
            |form: &mut Self| &mut form.key,
            |_, _, _| {},
            window,
            cx,
        )
    }

    /// The outcome to show: the last one, while the draft still holds the key it applies to and the saved key has not
    /// changed since.
    fn outcome(&self, cx: &App) -> Option<&Result<SharedString, HostText>> {
        let key_saves = self.account.read(cx).key_saves();
        self.outcome
            .as_ref()
            .filter(|(_, typed, at)| typed == self.key.draft().value() && *at == key_saves)
            .map(|(outcome, ..)| outcome)
    }

    /// Whether a failed closing Save still has a reason on this form. The other form can replace
    /// the stored key and retire the error even while this one is hidden. A busy refusal has its own line.
    pub(super) fn save_refused(&self, cx: &App) -> bool {
        self.outcome(cx).is_some_and(Result::is_err) || self.refused.line(ID, |_, _| ()).is_some()
    }

    /// Keep `outcome` as the last one, shown while the field still holds `typed`. A done Save or Clear first
    /// has the account count its change ([`TensorlakeAccount::key_saved`]), or its own count would retire it at once.
    fn record(&mut self, outcome: Result<SharedString, HostText>, typed: String, cx: &App) {
        self.outcome = Some((outcome, typed, self.account.read(cx).key_saves()));
    }

    /// Empty the key field after a done Save or Clear, as the old form did, so the key is neither shown nor sent again.
    /// A fresh field, because a draft the user typed into never follows an empty value; the field needs the window,
    /// which a completion does not have, so this waits until the completion has returned.
    fn empty_later(&self, cx: &mut Context<Self>) {
        let (handle, form) = (self.window, cx.weak_entity());
        cx.defer(move |cx| {
            let _ = handle.update(cx, |_, window, cx| {
                let _ = form.update(cx, |form, cx| {
                    form.key = Self::key_input(window, cx);
                    form.placeholder(window, cx);
                    form.hold(cx);
                });
            });
        });
    }

    /// The typed key the form's draft holds, for tests: the field is masked, so what it paints says nothing.
    #[cfg(test)]
    pub(super) fn typed(&self) -> String {
        self.key.draft().value().clone()
    }

    /// Whether the helm has a key saved; `None` until the account's read answers.
    fn key_set(&self, cx: &App) -> Option<bool> {
        self.account.read(cx).key_set()
    }

    /// Whether the controls take no input: before the account's read has answered, while a Save, Clear or Test of either
    /// form is out, and while either form checks a replacement or asks a key question.
    fn locked(&self, cx: &App) -> bool {
        self.key_set(cx).is_none() || self.account.read(cx).key_busy() || self.waits_for_key(cx)
    }

    /// A replacement check or an unanswered key question holds Save in both forms.
    pub(super) fn waits_for_key(&self, cx: &App) -> bool {
        self.account.read(cx).key_check().is_some()
    }

    /// Both key questions exclude import and hold a closing Save, even when the field is blank.
    pub(super) fn question(&self, cx: &App) -> Option<&Inline<u64>> {
        match &self.check {
            KeyCheckStep::Asking(question) | KeyCheckStep::Clearing(question) => {
                question.is_open(cx).then_some(question)
            }
            KeyCheckStep::None | KeyCheckStep::Out => None,
        }
    }

    /// Hold the field read-only while the form is locked, and redraw. Called whenever that may have changed.
    fn hold(&self, cx: &mut Context<Self>) {
        self.key.input().set_read_only(self.locked(cx), cx);
        cx.notify();
    }

    /// Give the field the placeholder that says whether a key is saved, the form's only sign of it, and none before
    /// the read has answered, as the old field did.
    fn placeholder(&self, window: &mut Window, cx: &mut Context<Self>) {
        let placeholder = match self.key_set(cx) {
            None => "",
            Some(true) => "Key saved; paste a new one to replace it",
            Some(false) => "No key saved",
        };
        self.key.input().set_placeholder(placeholder, window, cx);
    }

    /// The Helm never reads the saved key back. An empty field therefore represents an unchanged form. The check
    /// before a save is part of it, so a close or an import waits for both.
    pub(super) fn edit_state(&self) -> super::editing::EditState {
        super::editing::EditState::of(
            self.key.draft().is_saving() || matches!(self.check, KeyCheckStep::Out),
            self.typed_key().is_some(),
        )
    }

    /// Work on the key from either form holds Save for this copy of the key field.
    pub(super) fn holds_save(&self, cx: &App) -> bool {
        self.account.read(cx).key_busy()
    }

    /// Whether this form's own Clear or Test is out, which holds a close of Settings. The other form's work does not
    /// count here: it holds the close itself, and only the form that asked gets the answer that lets the close go on.
    pub(super) fn working(&self) -> bool {
        self.working
    }

    /// This form's Save, Clear or Test was answered: first thing in every completion, so that whatever follows (a
    /// waiting close, the next form of a Save all) finds the key free.
    fn finished(&mut self, cx: &mut Context<Self>) {
        self.working = false;
        self.account
            .update(cx, |account, cx| account.set_key_busy(false, cx));
    }

    /// Compare keys using the same trimming as Save. The value stays in memory and never goes in the close question.
    pub(super) fn typed_key(&self) -> Option<&str> {
        let typed = self.key.draft().value().trim();
        (!typed.is_empty()).then_some(typed)
    }

    /// Save and Clear replace the input. Its focus identity distinguishes that replacement even when both inputs
    /// have received the same number of edits.
    pub(super) fn edit_revision(&self, cx: &App) -> (gpui::FocusHandle, u64) {
        (self.key.input().focus_handle(cx), self.key.edit_revision())
    }

    /// The settled conflict picture has a stored key and an independent draft, which must remain editable.
    #[cfg(test)]
    pub(super) fn replacement_input_for_golden(&self, cx: &App) -> Option<TextInputState> {
        (self.key_set(cx) == Some(true) && !self.locked(cx)).then(|| self.key.input().clone())
    }

    /// Clear the typed replacement without sending a Clear command for the stored key.
    pub(super) fn discard(&mut self, cx: &mut Context<Self>) {
        // Settings can stay open after Discard. Only the form that asked may release the shared lock (R-6Z0H7).
        if matches!(
            self.check,
            KeyCheckStep::Asking(_) | KeyCheckStep::Clearing(_)
        ) {
            self.set_check(KeyCheckStep::None, cx);
        }
        self.key.discard(self.window, cx);
        self.outcome = None;
        cx.notify();
    }

    /// Save the typed key, once the helm has checked which recorded sandboxes and snapshots it can see. Report whether
    /// that check went out. [`SaveReceipt`](super::editing::SaveReceipt) hears how the whole save ends, and hears
    /// "not saved" when it has to ask first.
    ///
    /// The check is a request of its own, outside the ordered lane: it can take 20 seconds, and an ordered command
    /// would hold every other one behind it (R-17MA0). The field stays read-only until the save settles, so the key
    /// that is saved is the key that was checked (R-7HPJ6).
    pub(super) fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.locked(cx) || self.key.draft().value().trim().is_empty() {
            return false;
        }
        // The save after the check would be refused for this, so say it now rather than after a long check.
        if let Some(work) = session::current_operations(cx)
            .and_then(|operations| operations.read(cx).in_flight(&OpKey::preferences()))
        {
            self.started(Err(NotStarted::Busy(work)), cx);
            return false;
        }
        let path = match path(&["check-key"]) {
            Ok(path) => path,
            Err(error) => {
                tracing::debug!(?error, "Tensorlake key check path not built");
                return false;
            }
        };
        let shown = format!("POST {}", path.as_str());
        let named = shown.clone();
        let key = self.key.draft().value().clone();
        let body = serde_json::to_value(CheckKey {
            api_key: key.clone(),
        })
        .ok();
        let (form, mark, handle) = (cx.weak_entity(), Mark::take(cx), window.window_handle());
        let sent = crate::operations::send_unordered(
            Method::Post,
            path,
            body,
            shown,
            cx,
            move |answer, cx| {
                let check = crate::operations::decode::<KeyCheck>(answer, &named);
                let _ = handle.update(cx, |_, window, cx| {
                    let _ = form.update(cx, |form, cx| form.checked(key, check, &mark, window, cx));
                });
            },
        );
        if sent {
            self.refused = Refused::default();
            self.outcome = None;
            self.set_check(KeyCheckStep::Out, cx);
        }
        sent
    }

    /// Move to `step`, and hold or release both forms with it.
    fn set_check(&mut self, step: KeyCheckStep, cx: &mut Context<Self>) {
        let place = self.place;
        let reason = match &step {
            KeyCheckStep::None => None,
            KeyCheckStep::Out => Some(place.checked_here(false)),
            KeyCheckStep::Asking(_) => Some(place.checked_here(true)),
            KeyCheckStep::Clearing(_) => Some(match place {
                Place::Credentials => {
                    "Finish removing the saved key or cancel in Settings → Credentials."
                }
                Place::Tensorlake => {
                    "Finish removing the saved key or cancel in Settings → Tensorlake."
                }
            }),
        };
        let check = reason.map(|reason| KeyCheckAt { place, reason });
        self.check = step;
        self.account
            .update(cx, |account, cx| account.set_key_check(check, cx));
        self.hold(cx);
    }

    /// The check of `key`, sent by the press at `mark`, answered: save the key it confirmed, ask about the entries it
    /// named, or say why there is no answer and save nothing.
    fn checked(
        &mut self,
        key: String,
        check: Result<KeyCheck, HostText>,
        mark: &Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match check {
            Ok(check) if check.unconfirmed.is_empty() => self.save_checked(&key, window, cx),
            Ok(check) => self.ask(key, &check.unconfirmed, mark, window, cx),
            Err(reason) => {
                self.record(Err(reason), key, cx);
                self.set_check(KeyCheckStep::None, cx);
                self.save_receipt.finish(false, cx);
            }
        }
    }

    /// Ask, in the form, whether to save `key` although the helm could not confirm that it sees `entries`. Nothing is
    /// saved until the user says so, and a save loop or a waiting close hears that this save stopped.
    fn ask(
        &mut self,
        key: String,
        entries: &[RecordedEntry],
        mark: &Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The check can start several saves after the close question. Let the prompt judge initial focus
        // from that answer or the latest Close or Escape, including input before this check went out.
        let mark = self.save_receipt.close_press().unwrap_or(*mark);
        let question = Question::new(
            tensorlake_unconfirmed::save_key("tensorlake-key-question", entries),
            Answer::new(
                tensorlake_unconfirmed::SAVE_KEY,
                HoverHelp::tooltip(tensorlake_unconfirmed::SAVE_KEY_HELP),
                Tier::Danger,
            ),
            self.account.read(cx).key_saves(),
        )
        .cancel_answer(Answer::new(
            "Cancel",
            HoverHelp::tooltip(tensorlake_unconfirmed::KEEP_KEY_HELP),
            Tier::Neutral,
        ))
        // A stray Enter as it opens must keep the old key, which may be the only one that sees these.
        .starts_on_cancel();
        let form = cx.weak_entity();
        let question = prompt::ask_inline(
            question,
            &mark,
            move |_, window, cx| {
                let _ = form.update(cx, |form, cx| form.save_checked(&key, window, cx));
            },
            window,
            cx,
        );
        // Cancel only releases both forms: the typed key stays for the user to change, save or discard.
        question.on_answered(cx, |form, cx| {
            if matches!(form.check, KeyCheckStep::Asking(_)) {
                form.set_check(KeyCheckStep::None, cx);
            }
        });
        self.set_check(KeyCheckStep::Asking(question), cx);
        self.save_receipt.finish(false, cx);
    }

    /// Send the save of `key`, which the check confirmed or the user chose to save anyway.
    fn save_checked(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.set_check(KeyCheckStep::None, cx);
        // The field was read-only since the check went out. Should it hold another key all the same, that key was
        // never checked and must not be saved in this one's place.
        if self.key.draft().value() != key || !self.send_key(window, cx) {
            self.save_receipt.finish(false, cx);
        }
    }

    /// Send the typed key and report whether the operation was admitted.
    fn send_key(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let started = DraftInput::save(
            self,
            |form| &mut form.key,
            &OpKey::preferences(),
            |key| save_command(&key_save(key)),
            window,
            cx,
            move |form, settled, cx| {
                form.finished(cx);
                match &settled.outcome {
                    Outcome::Done(body) => {
                        let body = body.clone();
                        form.account
                            .update(cx, |account, cx| account.key_saved(body, cx));
                        form.record(Ok("API key saved".into()), String::new(), cx);
                        form.empty_later(cx);
                    }
                    Outcome::Refused(refusal) => {
                        let typed = form.key.draft().value().clone();
                        form.record(Err(refusal.words.clone()), typed, cx);
                    }
                    Outcome::Accepted(_) => {}
                }
                form.hold(cx);
                form.save_receipt.settle(&settled.outcome, cx);
            },
        );
        let sent = started.is_ok();
        self.started(started, cx);
        sent
    }

    /// Clear removes the saved key even if someone just pasted a replacement (R-QAZZH).
    /// Carry the revision shown at the press through confirmation. The helm never returns the
    /// key itself, and the contents of the field are never the identity of the saved key.
    fn ask_clear(&mut self, saved: u64, window: &mut Window, cx: &mut Context<Self>) {
        if self.locked(cx)
            || self.key_set(cx) != Some(true)
            || self.account.read(cx).key_saves() != saved
        {
            return;
        }
        let question = Question::new(
            "Remove the saved Tensorlake API key? Clearing also discards anything in the field without saving it. \
             Without a key, Farhelm can't manage your Tensorlake sandboxes. They may keep costing money.",
            Answer::new(
                "Remove saved key",
                HoverHelp::tooltip("Remove the saved key from this helm and empty this field"),
                Tier::Danger,
            ),
            saved,
        )
        .cancel_answer(Answer::new(
            "Cancel",
            HoverHelp::tooltip("Keep the saved key and anything you typed"),
            Tier::Neutral,
        ))
        .starts_on_cancel();
        let form = cx.weak_entity();
        let question = prompt::ask_inline_fallible(
            question,
            &Mark::take(cx),
            move |saved, attempt, _, cx| {
                let _ = form.update(cx, |form, cx| form.clear(saved, attempt, cx));
            },
            window,
            cx,
        );
        question.on_answered(cx, |form, cx| {
            if matches!(form.check, KeyCheckStep::Clearing(_)) {
                form.set_check(KeyCheckStep::None, cx);
            }
        });
        self.set_check(KeyCheckStep::Clearing(question), cx);
    }

    /// Only the question holding both forms may start Clear. A refused attempt leaves
    /// the draft and the question intact so the user can retry or cancel.
    fn clear(&mut self, saved: u64, attempt: prompt::Attempt, cx: &mut Context<Self>) {
        if !matches!(&self.check, KeyCheckStep::Clearing(question) if attempt.belongs_to(question))
            || self.key_set(cx) != Some(true)
            || self.account.read(cx).key_saves() != saved
            || self.account.read(cx).key_busy()
        {
            attempt.failed("The saved key changed. Cancel and try again.", cx);
            return;
        }
        let Some(operations) = session::current_operations(cx) else {
            attempt.failed(
                "Farhelm is not connected to the helm. Try again once it reconnects.",
                cx,
            );
            return;
        };
        let command = match save_command(&key_clear()) {
            Ok(command) => command,
            Err(error) => {
                tracing::debug!(?error, "Tensorlake key clear not built");
                attempt.failed("Couldn't remove the saved key. Cancel and try again.", cx);
                return;
            }
        };
        // The store only keeps the completion when it admits the request. On rejection
        // the caller still needs the attempt to unfreeze the answers.
        let slot = Rc::new(Cell::new(Some(attempt)));
        let settling = slot.clone();
        let form = cx.weak_entity();
        let started = operations.update(cx, |operations, cx| {
            operations.start(&OpKey::preferences(), command, cx, move |settled, cx| {
                let outcome = settled.outcome.clone();
                if let Some(attempt) = settling.take() {
                    match &outcome {
                        Outcome::Refused(refusal) => attempt.failed(
                            HostSentence::new("key-clear-refusal").host(&refusal.words),
                            cx,
                        ),
                        Outcome::Done(_) | Outcome::Accepted(_) => attempt.succeeded(cx),
                    }
                }
                let _ = form.update(cx, |form, cx| {
                    form.finished(cx);
                    // The question already announces a refusal. Only success needs a new
                    // line on the form since the question goes away then.
                    let refused = matches!(outcome, Outcome::Refused(_));
                    if let Outcome::Done(body) = outcome {
                        form.account
                            .update(cx, |account, cx| account.key_saved(body, cx));
                        form.record(Ok("API key cleared".into()), String::new(), cx);
                        form.empty_later(cx);
                    }
                    form.hold(cx);
                    // After `empty_later`, so a waiting close sees the field emptied.
                    form.save_receipt.settled_other(refused, cx);
                });
            })
        });
        if started.is_ok() {
            self.working = true;
            self.started(started, cx);
        } else if let Some(attempt) = slot.take() {
            if matches!(started, Err(NotStarted::Busy(_))) {
                attempt.failed(format!("Key not removed: {}", NotStarted::BUSY_REASON), cx);
            } else {
                attempt.failed(
                    "Farhelm is not connected to the helm. Try again once it reconnects.",
                    cx,
                );
            }
        }
    }

    /// A started Save or Clear drops the last outcome and the busy line. A busy Save
    /// says so under the form ([`Refused`]), while Clear reports that in its own question.
    fn started(&mut self, started: Result<(), NotStarted>, cx: &mut Context<Self>) {
        self.refused.record(ID, &started);
        match started {
            Ok(()) => {
                self.outcome = None;
                self.account
                    .update(cx, |account, cx| account.set_key_busy(true, cx));
            }
            Err(not_started) => tracing::debug!(?not_started, "Tensorlake key not saved"),
        }
        self.hold(cx);
    }

    /// Test: list sandboxes with the saved key (the module docs). Does nothing while the form is locked, no key is
    /// saved, or there is no UI session to send through.
    fn test(&mut self, cx: &mut Context<Self>) {
        if self.locked(cx) || self.key_set(cx) != Some(true) {
            return;
        }
        let path = match path(&["test"]) {
            Ok(path) => path,
            Err(error) => {
                tracing::debug!(?error, "Tensorlake test path not built");
                return;
            }
        };
        let shown = format!("POST {}", path.as_str());
        let named = shown.clone();
        let form = cx.weak_entity();
        let sent = crate::operations::send_unordered(
            Method::Post,
            path,
            None,
            shown,
            cx,
            move |answer, cx| {
                let result = crate::operations::decode::<TestResult>(answer, &named);
                let _ = form.update(cx, |form, cx| {
                    form.finished(cx);
                    let typed = form.key.draft().value().clone();
                    form.record(result.map(|result| test_message(result).into()), typed, cx);
                    form.hold(cx);
                    let failed = matches!(form.outcome, Some((Err(_), ..)));
                    form.save_receipt.settled_other(failed, cx);
                });
            },
        );
        if sent {
            self.working = true;
            self.outcome = None;
            self.account
                .update(cx, |account, cx| account.set_key_busy(true, cx));
            self.hold(cx);
        }
    }
}

impl Render for TensorlakeKey {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = theme::palette(cx);
        let weak = cx.weak_entity();
        let key_set = self.key_set(cx);
        let checking = matches!(self.check, KeyCheckStep::Out);
        let working = self.account.read(cx).key_busy() || checking;
        let busy = working || self.waits_for_key(cx);
        let question = self.question(cx).cloned();
        // During Clear the inline question shows progress. The other form still needs its own line.
        let show_progress = working && !question.as_ref().is_some_and(|q| q.in_flight(cx));
        let elsewhere = self
            .account
            .read(cx)
            .key_check()
            .filter(|check| check.place != self.place)
            .map(|check| check.reason);

        let field = choices::field_with_caption(
            ID,
            TextInput::new(
                ID,
                self.key.input(),
                self.place.label(),
                HoverHelp::tooltip(if key_set == Some(true) {
                    REPLACE_HELP
                } else {
                    KEY_HELP
                }),
            )
            .height(px(choices::FIELD_HEIGHT)),
            super::card::caption(self.place.label(), self.typed_key().is_some(), palette),
        );

        let unloaded = self.account.read(cx).unreadable().cloned();
        let retry = unloaded.is_some().then(|| {
            let account = self.account.clone();
            choices::retry_loading(
                format!("{ID}-retry"),
                "Retry loading",
                "Load the saved Tensorlake settings again",
                move |cx| account.update(cx, |account, cx| account.read_again(cx)),
            )
        });

        let no_key = key_set != Some(true);
        let test = Button::new(
            format!("{ID}-test"),
            "Test",
            HoverHelp::tooltip(
                "List your Tensorlake sandboxes with the saved key, to check that it works",
            ),
            Role::Button,
        )
        .tier(Tier::Neutral)
        .disabled(key_set.is_none() || no_key)
        // Busy, not disabled, while working, so a clicked button keeps focus (R-7P3DR).
        .busy(busy)
        .on_click({
            let weak = weak.clone();
            move |_, _, cx| {
                let _ = weak.update(cx, |form, cx| form.test(cx));
            }
        });
        let clear = Button::new(
            format!("{ID}-clear"),
            "Clear",
            HoverHelp::tooltip("Remove the saved API key from this helm"),
            Role::Button,
        )
        .tier(Tier::Neutral)
        .disabled(key_set.is_none() || no_key)
        .busy(busy)
        .on_click({
            let weak = weak.clone();
            let saved = self.account.read(cx).key_saves();
            move |_, window, cx| {
                let _ = weak.update(cx, |form, cx| form.ask_clear(saved, window, cx));
            }
        });

        let outcome = self.outcome(cx).map(|outcome| match outcome {
            Ok(words) => choices::outcome_line(
                format!("{ID}-outcome"),
                Role::Status,
                theme::color(palette.fg_1),
            )
            .aria_label(words.clone())
            .child(words.clone()),
            Err(reason) => choices::failure_outcome(format!("{ID}-outcome"), reason, cx),
        });

        div()
            .id("tensorlake-key-form")
            .role(Role::Region)
            .aria_label("Tensorlake API key")
            .flex()
            .flex_col()
            .gap(px(14.))
            .w_full()
            .min_w_0()
            .children(
                unloaded
                    .as_ref()
                    .map(|reason| choices::failure_outcome(format!("{ID}-load-error"), reason, cx)),
            )
            .children(retry)
            // Under the load failure and above the field, as the old form drew its `StorageWarning`, so the user meets
            // it before pasting a key.
            .children(self.place.warns().then(|| {
                super::credentials::storage_warning(
                    "tensorlake-key-storage-warning",
                    STORAGE_WARNING,
                    cx,
                )
            }))
            .child(field)
            .child(choices::help(DASHBOARD_HELP, cx))
            .child(choices::help(self.place.elsewhere(), cx))
            // Test and Clear stay beside the API key field. Save lives in the Settings footer.
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.))
                    .w_full()
                    .child(test)
                    .child(clear),
            )
            .children(
                show_progress
                    .then_some(if checking {
                        tensorlake_unconfirmed::CHECKING
                    } else {
                        "Working…"
                    })
                    .or(elsewhere)
                    .map(|words| {
                        choices::outcome_line(
                            format!("{ID}-working"),
                            Role::Status,
                            theme::color(palette.fg_0),
                        )
                        .aria_label(words)
                        .child(words)
                    }),
            )
            .children(question)
            .children(outcome)
            .children(choices::busy_line(&self.refused, ID, cx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The key is write-only and the account's switch is a separate save, so each control must send only the field it
    /// owns; anything more would let a form that never saw a newer value overwrite it. The old form's
    /// `each_control_sends_only_its_own_field`, for the two controls this form has. Specified: Save sends only the key,
    /// Clear only the clear flag.
    #[test]
    fn each_control_sends_only_its_own_field() {
        let wire = |save: SaveSettings| serde_json::to_value(save).ok();
        assert_eq!(
            wire(key_save("k")),
            Some(serde_json::json!({ "api_key": "k" }))
        );
        assert_eq!(
            wire(key_clear()),
            Some(serde_json::json!({ "clear_api_key": true }))
        );
    }

    /// The count is the visible proof that the key reached the account. Specified: the message counts sandboxes with
    /// the right plural, zero included.
    #[test]
    fn the_test_message_counts_sandboxes() {
        assert_eq!(
            test_message(TestResult { sandboxes: 1 }),
            "The key works. It can see 1 sandbox."
        );
        assert_eq!(
            test_message(TestResult { sandboxes: 0 }),
            "The key works. It can see 0 sandboxes."
        );
    }
}
