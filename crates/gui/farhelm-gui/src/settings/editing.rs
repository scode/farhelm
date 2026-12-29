//! Settings sequences explicit saves while each form owns its draft, command and outcome text, and holds a close until
//! the work out settles.
//!
//! R-V4FJX: the helm is a presumed low-latency, ordinarily reliable remote, so nothing here lets someone
//! move on before a helm round trip settles. Here's the TLDR of the mechanics:
//!
//! - **One save loop** ([`SaveLoop`]): a page Save or the close question's Save sends the drafts it approved one at a
//!   time, each after the one before it is saved, and stops at the first refusal. After the user moves on the error
//!   waits on its own page. A closing Save also says where to find it, even during search (R-MBG7X).
//! - **A close waits** ([`PendingClose`]): Close or Escape while anything that holds a close is out
//!   ([`SettingsDialog::forms_busy`]) asks nothing yet. Each Settings-owned operation's own completion resumes it,
//!   through a form receipt ([`SaveReceipt`]) after its follow-up updates or a switch completion.
//!   The operation store's notification covers preference writes from outside Settings. The resumed close
//!   shows a refused page, shows the Credentials overview after a missed delivery, or asks its question.
//!   A transfer owns its own dialog. A close during one never gets queued.
//! - **A refusal nobody saw comes before a close** ([`SettingsDialog::unseen_refusals`]): a Save's refusal that
//!   left no unsaved edit behind and whose page has not been on screen since is marked in the section list, and a close
//!   shows that page instead of closing. Even Discard and Save stop for it once they have dealt with the
//!   drafts (R-6EQWQ).

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;

use farhelm_proto::custom_agents::CustomAgent;
use gpui::{
    App, Context, Div, Entity, EntityId, FocusHandle, InteractiveElement as _, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};

use super::{
    CheckoutField, Section, SettingsDialog, Target, credentials, custom_agents,
    file_types::FileTypes,
    ntfy::NtfyAlerts,
    recipes,
    tensorlake_key::{Place, TensorlakeKey},
    transfer,
};
use crate::components::{Button, HoverHelp, Tier};
use crate::focus::{self, Mark};
use crate::host_text::HostSentence;
use crate::layers::{self, Dismissal};
use crate::operations::{OpKey, Outcome};
use crate::prompt::{self, Answer, Question};
use crate::session;
use crate::theme;

/// An unsaved marker uses inverse ink inside the selected row and accent ink anywhere else.
pub(crate) fn dot(selected: bool, palette: &theme::Palette) -> Div {
    div()
        .flex_none()
        .size(px(6.))
        .rounded_full()
        .bg(theme::color(if selected {
            palette.on_fill
        } else {
            palette.accent
        }))
}

/// The footer's lead while the shown page holds unsaved changes: the unsaved dot and "<name> has unsaved changes", a
/// status node under `id` so assistive technology reads the sentence whole. Settings and host settings draw it beside
/// their pinned Discard and Save.
pub(crate) fn unsaved_lead(
    id: &'static str,
    name: &'static str,
    palette: &theme::Palette,
) -> gpui::Stateful<Div> {
    div()
        .id(id)
        .role(gpui::Role::Status)
        .aria_label(format!("{name} has unsaved changes"))
        .flex()
        .items_center()
        .gap(px(6.))
        .text_size(px(11.))
        .text_color(theme::color(palette.fg_1))
        .child(dot(false, palette))
        .child(
            div()
                .flex()
                .gap(px(3.))
                .child(
                    div()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme::color(palette.fg_0))
                        .child(name),
                )
                .child("has unsaved changes"),
        )
}

/// Place the marker after a field's title without widening or moving the field underneath it.
pub(super) fn caption(text: &'static str, edited: Option<&theme::Palette>) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(text)
        .children(edited.map(|palette| dot(false, palette)))
}

/// Saving counts as unsaved until the operation settles, even if the draft matches the last loaded value.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum EditState {
    Clean,
    Dirty,
    Saving,
}

impl EditState {
    pub(crate) fn of(saving: bool, dirty: bool) -> Self {
        if saving {
            Self::Saving
        } else if dirty {
            Self::Dirty
        } else {
            Self::Clean
        }
    }
}

/// Remember which Edit had keyboard focus before a click replaced the list. The ordinary button handle
/// lasts only while drawn, so keep the name too. Only one row can have focus, even in a long catalog.
#[derive(Default)]
pub(super) struct FocusedEdit(Option<(String, gpui::WeakFocusHandle)>);

impl FocusedEdit {
    /// Use the incoming link's handle when present. Draw the others with ordinary keyed handles so
    /// tabbing through the list doesn't invalidate a pending link.
    pub(super) fn draw(
        &mut self,
        name: &str,
        linked: Option<&(String, FocusHandle)>,
        window: &mut Window,
        cx: &mut App,
    ) -> FocusHandle {
        let handle = match linked {
            Some((target, handle)) if target == name => handle.clone(),
            _ => focus::control_handle(
                gpui::ElementId::Name(format!("edit-focus-{name}").into()),
                window,
                cx,
            ),
        };
        if handle.is_focused(window) {
            self.0 = Some((name.to_owned(), handle.downgrade()));
        }
        handle
    }
}

/// A click can leave focus in Search or move it to the dialog on mouse-down. Remember the control that
/// preceded the latter move. Keep a different row's Edit alive across the editor only if it held focus.
pub(super) fn editor_opener(
    window: &Window,
    cx: &App,
    edited: Option<&str>,
    linked: &mut Option<(String, FocusHandle)>,
    row: &mut FocusedEdit,
) -> Option<gpui::WeakFocusHandle> {
    let focused = window.focused(cx)?;
    let prior = if crate::layers::top_container(window, cx).as_ref() == Some(&focused) {
        focus::focus_as_the_press_began(cx)?
    } else {
        focused
    };
    if let Some((name, handle)) = row.0.take()
        && handle.upgrade().as_ref() == Some(&prior)
        && Some(name.as_str()) != edited
    {
        *linked = Some((name, prior.clone()));
    }
    (!linked
        .as_ref()
        .is_some_and(|(name, handle)| Some(name.as_str()) == edited && *handle == prior))
    .then(|| prior.downgrade())
}

/// Return to the edited name, or its successor after deletion. Only the last row falls back to its
/// predecessor. Neither list needs a permanent focus handle per row.
pub(super) fn return_row<'a>(edited: &str, names: impl Iterator<Item = &'a str>) -> Option<String> {
    let mut previous = None;
    for name in names {
        if name >= edited {
            return Some(name.to_owned());
        }
        previous = Some(name);
    }
    previous.map(str::to_owned)
}

/// Stage the visible result of a rejected close after the earlier key write settles. The interaction tests drive the
/// close and receipt ordering. This fixture uses the real masked inputs and conflict reveal to pin the resulting view. The
/// message needs two typed keys that differ, so it makes the Tensorlake page's form too, by showing that page once.
/// Call it until it returns `Some`: a form takes text only once the account has been read.
#[cfg(test)]
pub(crate) fn stage_settled_key_conflict(window: &mut Window, cx: &mut App) -> Option<()> {
    let dialog = layers::last_opened::<SettingsDialog>(cx)?;
    let here = dialog.read(cx).credentials.as_ref()?.read(cx).key();
    let Some(section) = dialog.read(cx).tensorlake_section.clone() else {
        dialog.update(cx, |dialog, cx| {
            dialog.show(Section::Tensorlake, window, cx);
            dialog.show(Section::Credentials, window, cx);
        });
        return None;
    };
    let there = section.read(cx).key();
    for (key, typed) in [
        (here, "fixture-replacement-key"),
        (there, "fixture-other-key"),
    ] {
        if key.read(cx).typed_key().is_none() {
            key.read(cx)
                .replacement_input_for_golden(cx)?
                .edit_for_golden(typed, window, cx);
            return None;
        }
    }
    dialog.update(cx, |dialog, cx| dialog.reveal_key_conflict(window, cx));
    Some(())
}

/// Mark Checkouts as holding a refused save nobody has seen, for the picture of its row in the section list. The
/// interaction tests drive the actual save and refusal.
#[cfg(test)]
pub(crate) fn stage_unseen_refusal(cx: &mut App) {
    let dialog = layers::last_opened::<SettingsDialog>(cx).expect("the golden opens Settings");
    dialog.update(cx, |dialog, cx| {
        dialog
            .unseen_refusals
            .push(CloseRefusal::switch(Section::Checkouts, None));
        cx.notify();
    });
}

/// Seed the refusal once the Notifications draft exists, then let Settings reveal it at actual layout.
#[cfg(test)]
pub(crate) fn stage_ntfy_refusal(window: &mut Window, cx: &mut App) -> Option<()> {
    let dialog = layers::last_opened::<SettingsDialog>(cx)?;
    let alerts = dialog.read(cx).ntfy.clone()?;
    let form = alerts.read(cx);
    if form.search_focus(super::ntfy::Switch::Enabled).is_none() || form.save_refused() {
        return None;
    }
    if form.edit_state() == EditState::Clean {
        form.topic_input().edit_for_golden("lab/alerts", window, cx);
    } else {
        alerts.update(cx, NtfyAlerts::refuse_topic_for_golden);
        let refusal = CloseRefusal::edit(&Edit::Alerts(alerts));
        dialog.update(cx, |dialog, cx| {
            dialog.scroll_to_close_refusal(&refusal, cx);
            cx.notify();
        });
    }
    Some(())
}

type OnSaveSettled = Box<dyn FnOnce(bool, &mut App)>;

/// The dialog's two one-shot hooks on a form's work. The save continuation lets the save loop join an explicit Save
/// that a form already sent, or wait on one it just started. The close continuation lets a close that is waiting
/// ([`PendingClose`]) resume when the form's save, Test, Clear or Delete settles, and hears whether it was refused.
/// Both run after the entity update and the original completion's deferred field updates, so they may read the form
/// and go on without reentering the form's update.
#[derive(Default)]
pub(super) struct SaveReceipt {
    then: Option<OnSaveSettled>,
    /// With `then`, when a close's save loop sent or joined the save: the loop's latest press ([`SaveLoop::close`]),
    /// read when asked.
    then_closes: Option<Rc<Cell<Mark>>>,
    close: Option<OnSaveSettled>,
    /// With `close`: the waiting close's latest Close or Escape press ([`PendingClose::mark`]), read when asked, since
    /// a repeated press takes the earlier one's place.
    close_press: Option<Rc<Cell<Mark>>>,
}

impl SaveReceipt {
    /// Only the latest loop owns the continuation for a save that is still in flight. `closes` is a close loop's latest
    /// press ([`SaveLoop::close`]), shared so that a repeated Close or Escape updates it.
    pub(super) fn wait(
        &mut self,
        closes: Option<Rc<Cell<Mark>>>,
        then: impl FnOnce(bool, &mut App) + 'static,
    ) {
        self.then = Some(Box::new(then));
        self.then_closes = closes;
    }

    /// Arm the close continuation for the waiting close whose press is `press`. It hears `true` when the work it waits
    /// on was refused.
    pub(super) fn wait_close(
        &mut self,
        press: Rc<Cell<Mark>>,
        then: impl FnOnce(bool, &mut App) + 'static,
    ) {
        self.close = Some(Box::new(then));
        self.close_press = Some(press);
    }

    /// Whether a waiting close already armed this form.
    pub(super) fn close_armed(&self) -> bool {
        self.close_press.is_some()
    }

    /// A waiting close takes precedence over the save loop that sent or joined this save. Read before settling
    /// the receipt. An independent save uses the editor's own press for focus.
    pub(super) fn close_press(&self) -> Option<Mark> {
        self.close_press
            .as_ref()
            .or(self.then_closes.as_ref())
            .map(|press| press.get())
    }

    /// A queued action advances only after the helm confirms a save. Refusals and unexpected deferred outcomes leave
    /// the form's own error or status in charge of what the user sees next.
    pub(super) fn settle(&mut self, outcome: &Outcome, cx: &mut App) {
        self.finish(matches!(outcome, Outcome::Done(_)), cx);
    }

    /// A save settled, `saved` or not. Editors that also run outside Settings retain their own definition of an
    /// acknowledged save.
    pub(super) fn finish(&mut self, saved: bool, cx: &mut App) {
        self.then_closes = None;
        if let Some(then) = self.then.take() {
            cx.defer(move |cx| then(saved, cx));
        }
        self.settled_other(!saved, cx);
    }

    /// Work other than a save (a Test, a Clear, a Delete, or a switch's own save) settled, `refused` or not: only a
    /// waiting close hears of it. Call it last in the completion, after the form's own deferred updates are queued.
    pub(super) fn settled_other(&mut self, refused: bool, cx: &mut App) {
        self.close_press = None;
        if let Some(then) = self.close.take() {
            cx.defer(move |cx| then(refused, cx));
        }
    }
}

/// Save targets name the actual view holding an edit. Keeping that identity lets a queued save skip an editor
/// the user already left and avoids applying the old action to a replacement editor.
#[derive(Clone)]
enum Edit {
    FileTypes(Entity<FileTypes>),
    Preamble(Entity<super::voice::Preamble>),
    Alerts(Entity<NtfyAlerts>),
    Checkout(Entity<CheckoutField>),
    Key(Place, Entity<TensorlakeKey>),
    Recipe(Entity<recipes::Editor>),
    Credential(Entity<credentials::Editor>),
    CustomAgent(Section, Entity<custom_agents::Editor>),
}

/// What one Save or Discard authorized. Keep identities independent of values so closing a question does not keep
/// a detached editor alive.
#[derive(Clone, PartialEq)]
pub(super) struct ApprovedEdit {
    id: EntityId,
    version: EditVersion,
}

#[derive(Clone, PartialEq)]
enum EditVersion {
    Input(u64),
    Alerts((u64, bool)),
    Checkout((u64, u64)),
    Key((FocusHandle, u64)),
    Recipe(Box<recipes::draft::Draft>),
    Credential((u64, String)),
    CustomAgent((CustomAgent, bool, bool)),
}

impl ApprovedEdit {
    /// Compare both identity and the inputs that determine the write.
    fn permits(&self, edit: &Edit, cx: &App) -> bool {
        self.id == edit.id() && self.version == edit.version(cx)
    }
}

impl Edit {
    fn approval(&self, cx: &App) -> ApprovedEdit {
        ApprovedEdit {
            id: self.id(),
            version: self.version(cx),
        }
    }

    /// Text fields that own secrets contribute only their revision and source identity.
    fn version(&self, cx: &App) -> EditVersion {
        match self {
            Self::Preamble(view) => EditVersion::Input(view.read(cx).edit_revision()),
            Self::FileTypes(view) => EditVersion::Input(view.read(cx).edit_revision()),
            Self::Alerts(view) => EditVersion::Alerts(view.read(cx).edit_revision()),
            Self::Checkout(view) => EditVersion::Checkout(view.read(cx).edit_revision()),
            Self::Key(_, view) => EditVersion::Key(view.read(cx).edit_revision(cx)),
            Self::Recipe(view) => EditVersion::Recipe(Box::new(view.read(cx).draft(cx))),
            Self::Credential(view) => EditVersion::Credential(view.read(cx).edit_revision(cx)),
            Self::CustomAgent(_, view) => EditVersion::CustomAgent(view.read(cx).edit_revision(cx)),
        }
    }

    fn id(&self) -> EntityId {
        match self {
            Self::Preamble(view) => view.entity_id(),
            Self::FileTypes(view) => view.entity_id(),
            Self::Alerts(view) => view.entity_id(),
            Self::Checkout(view) => view.entity_id(),
            Self::Key(_, view) => view.entity_id(),
            Self::Recipe(view) => view.entity_id(),
            Self::Credential(view) => view.entity_id(),
            Self::CustomAgent(_, view) => view.entity_id(),
        }
    }

    /// The page to reveal if the form refuses the save, even when the form was hidden when it was sent.
    fn section(&self) -> Section {
        match self {
            Self::FileTypes(_) => Section::Terminal,
            Self::Preamble(_) => Section::Voice,
            Self::Alerts(_) => Section::Notifications,
            Self::Checkout(_) => Section::Checkouts,
            Self::Key(Place::Tensorlake, _) => Section::Tensorlake,
            Self::Key(Place::Credentials, _) | Self::Credential(_) => Section::Credentials,
            Self::Recipe(_) => Section::Recipes,
            Self::CustomAgent(section, _) => section.clone(),
        }
    }

    /// The question names the form when the page contains several controls that save separately.
    fn name(&self) -> &'static str {
        match self {
            Self::FileTypes(_) => "File types",
            Self::Preamble(_) => "Voice preamble",
            // One form draws both cards, so a change to either one is this form's.
            Self::Alerts(_) => "Blocked agents and ntfy alerts",
            Self::Checkout(_) => "Checkout settings",
            Self::Key(Place::Tensorlake, _) => "Tensorlake API key",
            Self::Key(Place::Credentials, _) => "Tensorlake API key in Credentials",
            Self::Recipe(_) => "Recipe",
            Self::Credential(_) => "Credential",
            Self::CustomAgent(_, _) => "Custom agent",
        }
    }

    fn state(&self, cx: &App) -> EditState {
        match self {
            Self::Preamble(view) => view.read(cx).edit_state(),
            Self::FileTypes(view) => view.read(cx).edit_state(),
            Self::Alerts(view) => view.read(cx).edit_state(),
            Self::Checkout(view) => view.read(cx).edit_state(),
            Self::Key(_, view) => view.read(cx).edit_state(),
            Self::Recipe(view) => view.read(cx).edit_state(cx),
            Self::Credential(view) => view.read(cx).edit_state(cx),
            Self::CustomAgent(_, view) => view.read(cx).edit_state(cx),
        }
    }

    /// A test or clear can lock the form without becoming a pending save in the close question.
    fn holds_save(&self, cx: &App) -> bool {
        match self {
            Self::Alerts(view) => view.read(cx).holds_save(),
            Self::Key(_, view) => view.read(cx).holds_save(cx),
            _ => false,
        }
    }

    /// Whether this form's work holds a close ([`SettingsDialog::forms_busy`]): a save out, a Test or Clear, or an
    /// editor's Delete. A recipe's Delete carries on without the dialog, so it does not.
    ///
    /// Only this form's own work counts: [`SettingsDialog::arm_close`] waits on every form that holds the close, and a
    /// form with nothing out never gets the answer that would end the wait. The two Tensorlake key forms hold each
    /// other's Save, so theirs differs from [`Edit::holds_save`].
    fn holds_close(&self, cx: &App) -> bool {
        self.state(cx) == EditState::Saving
            || match self {
                Self::Alerts(view) => view.read(cx).holds_save(),
                Self::Key(_, view) => view.read(cx).working(),
                Self::Credential(view) => view.read(cx).deleting(),
                Self::CustomAgent(_, view) => view.read(cx).deleting(),
                _ => false,
            }
    }

    fn close_armed(&self, cx: &App) -> bool {
        match self {
            Self::Preamble(view) => view.read(cx).save_receipt.close_armed(),
            Self::FileTypes(view) => view.read(cx).save_receipt.close_armed(),
            Self::Alerts(view) => view.read(cx).save_receipt.close_armed(),
            Self::Checkout(view) => view.read(cx).save_receipt.close_armed(),
            Self::Key(_, view) => view.read(cx).save_receipt.close_armed(),
            Self::Recipe(view) => view.read(cx).save_receipt.close_armed(),
            Self::Credential(view) => view.read(cx).save_receipt.close_armed(),
            Self::CustomAgent(_, view) => view.read(cx).save_receipt.close_armed(),
        }
    }

    /// Arm this form's close continuation for the close whose press is `press` ([`SaveReceipt::wait_close`]).
    fn wait_close(
        &self,
        press: Rc<Cell<Mark>>,
        then: impl FnOnce(bool, &mut App) + 'static,
        cx: &mut App,
    ) {
        match self {
            Self::Preamble(view) => {
                view.update(cx, |form, _| form.save_receipt.wait_close(press, then))
            }
            Self::FileTypes(view) => {
                view.update(cx, |form, _| form.save_receipt.wait_close(press, then))
            }
            Self::Alerts(view) => {
                view.update(cx, |form, _| form.save_receipt.wait_close(press, then))
            }
            Self::Checkout(view) => {
                view.update(cx, |form, _| form.save_receipt.wait_close(press, then))
            }
            Self::Key(_, view) => {
                view.update(cx, |form, _| form.save_receipt.wait_close(press, then))
            }
            Self::Recipe(view) => {
                view.update(cx, |form, _| form.save_receipt.wait_close(press, then))
            }
            Self::Credential(view) => {
                view.update(cx, |form, _| form.save_receipt.wait_close(press, then))
            }
            Self::CustomAgent(_, view) => {
                view.update(cx, |form, _| form.save_receipt.wait_close(press, then))
            }
        }
    }

    /// A replacement check or either form's key question holds this form's Save.
    fn waits_for_key(&self, cx: &App) -> bool {
        matches!(self, Self::Key(_, view) if view.read(cx).waits_for_key(cx))
    }

    /// Whether this form's own question is open: its answers are the way on, so neither the footer's Discard nor a
    /// second Save stands beside them.
    fn asks(&self, cx: &App) -> bool {
        matches!(self, Self::Key(_, view) if view.read(cx).question(cx).is_some())
    }

    fn is_form(&self) -> bool {
        !matches!(
            self,
            Self::Recipe(_) | Self::Credential(_) | Self::CustomAgent(..)
        )
    }

    /// Wait for an existing operation on this exact form. When starting a save, arm the receipt only after the
    /// form admits it. A synchronous validation failure already owns its inline error.
    fn save(
        &self,
        already_saving: bool,
        closes: Option<Rc<Cell<Mark>>>,
        window: &mut Window,
        cx: &mut App,
        then: impl FnOnce(bool, &mut App) + 'static,
    ) -> bool {
        macro_rules! settle_with {
            ($view:expr, $save:expr) => {
                $view.update(cx, |form, cx| {
                    if already_saving || ($save)(form, cx) {
                        form.save_receipt.wait(closes, then);
                        true
                    } else {
                        false
                    }
                })
            };
        }
        match self {
            Self::Preamble(view) => {
                settle_with!(view, |form: &mut super::voice::Preamble, cx| form
                    .save(window, cx))
            }
            Self::FileTypes(view) => {
                settle_with!(view, |form: &mut FileTypes, cx| form.save(window, cx))
            }
            Self::Alerts(view) => settle_with!(view, NtfyAlerts::save),
            Self::Checkout(view) => settle_with!(view, |form: &mut CheckoutField, cx| form
                .save_from_settings(window, cx)),
            Self::Key(_, view) => {
                settle_with!(view, |form: &mut TensorlakeKey, cx| form.save(window, cx))
            }
            Self::Recipe(view) => settle_with!(view, recipes::Editor::save),
            Self::Credential(view) => settle_with!(view, |form: &mut credentials::Editor, cx| form
                .save(window, cx)),
            Self::CustomAgent(_, view) => {
                settle_with!(view, |form: &mut custom_agents::Editor, cx| form
                    .save(window, cx))
            }
        }
    }

    /// Restore a draft in place. Recipe and credential editors have no clean form to return to here. Their
    /// owning sections drop them instead ([`SettingsDialog::discard_all_edits`]).
    fn discard(&self, window: &mut Window, cx: &mut App) {
        match self {
            Self::Preamble(view) => view.update(cx, |form, cx| form.discard(window, cx)),
            Self::FileTypes(view) => view.update(cx, |form, cx| form.discard(window, cx)),
            Self::Alerts(view) => view.update(cx, |form, cx| form.discard(window, cx)),
            Self::Checkout(view) => view.update(cx, CheckoutField::discard),
            Self::Key(_, view) => view.update(cx, TensorlakeKey::discard),
            Self::CustomAgent(_, view) => view.update(cx, |form, cx| form.restore(window, cx)),
            Self::Recipe(_) | Self::Credential(_) => {}
        }
    }
}

/// What the page footer's Save and Discard offered when they were drawn: the page, and the version of each of its
/// drafts then ([`SettingsDialog::page_answers`]).
#[derive(Clone, PartialEq)]
pub(super) struct PageAction {
    section: Section,
    approved: Vec<ApprovedEdit>,
}

/// One Save press, scoped to a page or to closing Settings: the approved drafts still to send, one at a time. R-V4FJX:
/// the helm is a presumed low-latency remote, so the loop simply waits for each save before sending the
/// next, and a close waits for the whole loop. There is no follow-up batch and no watch over saves already out; a
/// close asked during the loop waits for it ([`PendingClose`]).
pub(super) struct SaveLoop {
    remaining: VecDeque<ApprovedEdit>,
    /// All receipts share the close question's Save press so a fresh Close or Escape governs every save
    /// the loop sends or joins.
    close: Option<Rc<Cell<Mark>>>,
    /// For a loop that came from a page's Save: that press. A refusal shows its page only if the user has done nothing
    /// since (R-6EQWQ, [`SettingsDialog::reveal_loop_failure`]).
    page_press: Option<Mark>,
    /// Prefer the last skipped draft when showing what still needs saving. It may be discarded or saved on its
    /// own before the loop ends, so decide whether to show it only then.
    changed: Option<EntityId>,
    /// A saved credential can still miss hosts. Keep Settings open for the report on the Credentials overview.
    has_delivery_warnings: bool,
}

/// Where the closing Save stopped after the user moved on. The report belongs to the dialog, even when search
/// hides the page. Leave drafts, errors, questions and the names of missed hosts with the forms that own them.
pub(super) enum CloseOutcome {
    Refused(Box<ApprovedEdit>),
    Changed(EntityId),
    Question(EntityId),
    Busy(EntityId),
    Deliveries,
    OtherWork,
}

/// A Close or Escape that found Settings busy ([`SettingsDialog::forms_busy`]) and waits for the work to settle before
/// asking its question or closing. Each Settings-owned operation's own completion resumes it
/// ([`SettingsDialog::close_settled`]), after that completion's deferred state updates, so the resumed close never
/// sees a form between its reply and its own follow-up (a saved key's field not yet emptied, say).
pub(super) struct PendingClose {
    /// The press that asked to close. Any later input means the person moved on, and the resumed close does nothing.
    /// Shared with the receipts armed for this close ([`SaveReceipt::close_press`]), so a repeated press that takes
    /// this one's place counts for them too.
    mark: Rc<Cell<Mark>>,
    /// The Credentials overview's delivery-report count when the close was asked. A report that arrives while the close
    /// waits keeps Settings open on the overview; one already seen does not.
    delivery_generation: u64,
    /// The forms' receipts armed for this close and not yet fired ([`SaveReceipt::wait_close`]). While any is out, the
    /// operation store's own notification does not resume the close: that form's completion will.
    armed: Rc<Cell<usize>>,
    /// The first refusal met while waiting.
    refused: Option<CloseRefusal>,
}

impl PendingClose {
    /// Keep the first refusal met while waiting: it is the one the resumed close shows.
    pub(super) fn refuse(&mut self, refused: Option<CloseRefusal>) {
        if self.refused.is_none() {
            self.refused = refused;
        }
    }
}

/// What a close shows for a refusal, one it met while waiting or one from a Save that nobody has seen yet
/// ([`SettingsDialog::unseen_refusals`]): its page, and, when a form or editor was refused, that form, so the
/// form's own reveal runs (the Credentials overview's key form, say, in front of an open credential editor). The form
/// is named by its entity id, not held: a receipt holding its own form would keep it alive.
///
/// A refused switch or choice names itself ([`RefusedControl`]), so the reveal can scroll the page to it
/// ([`SettingsDialog::scroll_to_close_refusal`]): a switch's failure line sits under the switch inside the scrolling
/// page, and a page shown from its top can leave it below the fold.
#[derive(Clone)]
pub(super) struct CloseRefusal {
    section: Section,
    edit: Option<EntityId>,
    /// The refused switch or choice, when the refusal is one of those and its page can scroll to it. Appearance's
    /// theme choice names none: its page is shown from the top, which at 720 by 560 shows the whole page.
    control: Option<RefusedControl>,
}

/// A switch or choice whose refused save stopped a close, for the reveal that brings its failure line into view
/// ([`CloseScroll`]). Most are found by their search target; the Terminal link choice is not one, since search opens a
/// web link group at its section's top (R-2KR14), so it is named here on its own.
#[derive(Clone, Copy)]
pub(super) enum RefusedControl {
    /// A switch with a search target, resolved the way opening that search result resolves it.
    Searchable(Target),
    /// Terminal's web link choice: the option Tab enters it on, as last drawn.
    LinkClick,
}

impl From<Target> for RefusedControl {
    fn from(target: Target) -> Self {
        RefusedControl::Searchable(target)
    }
}

impl CloseRefusal {
    /// A refusal of a switch or choice on `section`, which has no form of its own; `control` is the refused control,
    /// when its page can scroll to it.
    pub(super) fn switch(section: Section, control: Option<RefusedControl>) -> Self {
        CloseRefusal {
            section,
            edit: None,
            control,
        }
    }

    /// A refusal of `edit`'s save, Test, Clear or Delete.
    fn edit(edit: &Edit) -> Self {
        CloseRefusal {
            section: edit.section(),
            edit: Some(edit.id()),
            control: None,
        }
    }
}

/// Save, close and a press on a marked section reveal refusals without moving focus. Start at the bottom, then
/// reveal the control by the least distance (`focus::reveal_control`) if it has a focus handle. Both transfer cards
/// show their outcomes the same way ([`SettingsDialog::show_transfer_outcome`]).
///
/// Starting from the bottom leaves room for the failure line below the control. A control above the bottom view
/// lands at the view's top. One already in the bottom view stays there, with everything below it. A transfer's
/// result may need the whole view to itself ([`Reveal::Transfer`]). ntfy's refusal and a failed Send test's line
/// sit at the very bottom of Notifications, so they take the bottom alone.
///
/// The Tensorlake key question is the other way round: its words stand above its answers, so the page starts from its
/// top, and revealing Cancel from there leaves the words on screen above it ([`PageEnd::Top`]).
/// A recipe tunnel starts there too so the field caption stays above the input when the pinned
/// error takes space away from the form.
///
/// The reveal waits for the frame that lays the page out at that end, since only a drawn control has a position to
/// reveal, so that view is on screen for one frame before the control's.
pub(super) struct CloseScroll {
    from: PageEnd,
    reveal: Option<Reveal>,
}

/// The end of the page a [`CloseScroll`] starts from. It decides which side of the revealed control stays on screen.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum PageEnd {
    Top,
    Bottom,
}

/// The invisible canvas follows the group's complete layout, including its caption. The anchor
/// identifies the scroll container only. It need not be anywhere near the measured group.
pub(super) fn measured_group(measurement: &transfer::LineMeasurement) -> Div {
    let measurement = measurement.clone();
    div().relative().child(
        gpui::canvas(
            move |bounds, _, _| measurement.set(Some(bounds)),
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full(),
    )
}

impl CloseScroll {
    /// Search starts from the top so a long group keeps its heading in view.
    pub(super) fn region(anchor: FocusHandle, bounds: transfer::LineMeasurement) -> Self {
        Self {
            from: PageEnd::Top,
            reveal: Some(Reveal::Region(anchor, bounds)),
        }
    }

    pub(super) fn from(&self) -> PageEnd {
        self.from
    }

    /// The control to reveal after the page is scrolled to the end it starts from, if any.
    pub(super) fn reveal(self) -> Option<Reveal> {
        self.reveal
    }
}

/// The control a [`CloseScroll`] reveals, named in a way that still holds once the page is drawn.
pub(super) enum Reveal {
    /// A search result with no focus target. Revealing the anchor first would scroll to an unrelated field.
    Region(FocusHandle, transfer::LineMeasurement),
    /// A control with a focus handle of its own, the same in every frame.
    Control(FocusHandle),
    /// A long message takes precedence over its button (R-5YFKT).
    Transfer(FocusHandle, transfer::LineMeasurement),
    /// The link choice's option that Tab enters it on, read only once the page is drawn. Which option that is changes
    /// with the drawing: the refused choice goes back to the stored option, and only the entry option's position is
    /// recorded, so a handle read when the refusal arrived could name an option the reveal cannot find.
    LinkEntry(Rc<RefCell<Option<FocusHandle>>>),
}

impl Reveal {
    /// Scroll without moving focus. A transfer's line can still be clipped after revealing its button.
    /// Both reveals use this frame's coordinates. The second accounts for the first one's scroll, so it
    /// moves only as far as the text needs. Cancel the focus ring margin for the text, which can be
    /// exactly as tall as the viewport.
    pub(super) fn show(self, window: &mut Window, cx: &mut App) {
        let (control, line) = match self {
            Reveal::Region(anchor, measurement) => {
                if let Some(bounds) = measurement.get() {
                    focus::reveal_bounds(&anchor, bounds, window, cx);
                }
                return;
            }
            Reveal::Control(control) => (control, None),
            Reveal::Transfer(control, measurement) => (control, measurement.get()),
            Reveal::LinkEntry(entry) => {
                let Some(control) = entry.borrow().clone() else {
                    return;
                };
                (control, None)
            }
        };
        focus::reveal_control(&control, window, cx);
        if let Some(line) = line {
            focus::reveal_bounds(&control, line.inset(focus::REVEAL_MARGIN), window, cx);
        }
    }
}

/// One armed close receipt, counted in [`PendingClose::armed`] for as long as it lives: until its callback runs, or
/// until the form holding it goes without running it (a custom agent editor a push removed, say), so a lost receipt
/// cannot leave the count up and stop the operation store's notification from resuming the close.
struct Armed(Rc<Cell<usize>>);

impl Armed {
    fn new(count: &Rc<Cell<usize>>) -> Self {
        count.set(count.get() + 1);
        Armed(Rc::clone(count))
    }
}

impl Drop for Armed {
    fn drop(&mut self) {
        self.0.set(self.0.get().saturating_sub(1));
    }
}

impl SettingsDialog {
    /// Every loaded form and editor, clean or not, hidden or not. Include both Tensorlake key fields because they hold
    /// separate drafts, although a successful write changes the same stored account.
    fn loaded(&self, cx: &App) -> Vec<Edit> {
        let mut edits = Vec::new();
        edits.extend(self.file_types.iter().cloned().map(Edit::FileTypes));
        edits.extend(self.preamble.iter().cloned().map(Edit::Preamble));
        edits.extend(self.ntfy.iter().cloned().map(Edit::Alerts));
        if let Some(fields) = &self.checkout_fields {
            edits.push(Edit::Checkout(fields.folder.clone()));
            edits.push(Edit::Checkout(fields.post_clone.clone()));
        }
        if let Some(view) = &self.recipes
            && let Some(editor) = view.read(cx).editor()
        {
            edits.push(Edit::Recipe(editor));
        }
        if let Some(view) = &self.tensorlake_section {
            edits.push(Edit::Key(Place::Tensorlake, view.read(cx).key()));
        }
        if let Some(view) = &self.credentials {
            edits.push(Edit::Key(Place::Credentials, view.read(cx).key()));
            edits.extend(view.read(cx).editor().map(Edit::Credential));
        }
        edits.extend(self.custom_agents.iter().map(|(key, editor)| {
            let section = key.as_ref().map_or(Section::AddCustomAgent, |id| {
                Section::CustomAgent(id.clone())
            });
            Edit::CustomAgent(section, editor.clone())
        }));
        edits
    }

    /// The loaded drafts that are unsaved or saving: what the close question and the dirty markers name.
    fn edits(&self, cx: &App) -> Vec<Edit> {
        let mut edits = self.loaded(cx);
        edits.retain(|edit| edit.state(cx) != EditState::Clean);
        edits
    }

    pub(super) fn section_edited(&self, section: &Section, cx: &App) -> bool {
        self.edits(cx).iter().any(|edit| &edit.section() == section)
    }

    /// An editor owns its actions, but its dirty marker follows the same draft as the section and close question.
    pub(super) fn editor_note(&self, cx: &App) -> Option<&'static str> {
        self.edits(cx)
            .into_iter()
            .find(|edit| !edit.is_form() && edit.section() == self.shown)
            .map(|edit| edit.name())
    }

    /// Discard what the footer `action` offered: the dirty forms of its page whose drafts are still the versions it
    /// showed. Nothing when another page is shown now. A save in flight still belongs to the form that sent it, and a
    /// draft edited since the footer was shown stays for a fresh action.
    pub(super) fn discard_page(
        &mut self,
        action: &PageAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if action.section != self.shown {
            return;
        }
        for edit in self.edits(cx) {
            if edit.is_form()
                && edit.section() == self.shown
                && edit.state(cx) == EditState::Dirty
                && action
                    .approved
                    .iter()
                    .any(|approval| approval.permits(&edit, cx))
            {
                edit.discard(window, cx);
            }
        }
        self.key_conflict = false;
        cx.notify();
    }

    /// Discard while staying open to show an unseen failure. The caller has checked every current draft against
    /// the question (R-7HPJ6). Going through the same list here leaves a clean editor's unanswered question alone
    /// and keeps a recipe whose Delete is still out (R-NS0X3).
    fn discard_all_edits(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(self.close_outcome, Some(CloseOutcome::Refused(_))) {
            self.close_outcome = None;
        }
        for edit in self.edits(cx) {
            match edit {
                Edit::Recipe(_) => {
                    if let Some(recipes) = &self.recipes {
                        recipes.update(cx, recipes::Recipes::discard_editor);
                    }
                }
                Edit::Credential(_) => {
                    if let Some(credentials) = &self.credentials {
                        credentials.update(cx, credentials::Credentials::discard_editor);
                    }
                }
                _ => edit.discard(window, cx),
            }
        }
        self.key_conflict = false;
    }

    /// Save what the footer `action` offered, through the save loop, whose approval check skips a draft edited since
    /// the footer was shown. Nothing when another page is shown now.
    pub(super) fn save_page(
        &mut self,
        action: &PageAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if action.section == self.shown {
            self.start_loop(action.approved.clone(), Mark::take(cx), false, window, cx);
        }
    }

    /// The current page has only one Save even when it holds several fields, as Checkouts does. Its identity
    /// survives the first field settling so keyboard focus stays on Save until the loop ends.
    ///
    /// The buttons act only on what they were shown offering (R-G9KB0): each press carries the
    /// page and the draft versions captured for this footer ([`PageAction`]), used only once the window has presented
    /// it ([`prompt::ActionFrame`]), and the buttons' element ids name the page, so a pointer press held across a page
    /// change cannot finish as a click on the next page's Save. With nothing to offer, the snapshot is cleared.
    pub(super) fn page_answers(
        &mut self,
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<(&'static str, Vec<Button>)> {
        let edits: Vec<_> = self
            .edits(cx)
            .into_iter()
            .filter(|edit| edit.is_form() && edit.section() == self.shown)
            .collect();
        let Some(name) = edits.first().map(Edit::name) else {
            self.page_frame.clear();
            return None;
        };
        let saving = edits.iter().any(|edit| edit.state(cx) == EditState::Saving);
        let busy = self.save_loop.is_some()
            || saving
            || edits.iter().any(|edit| {
                edit.holds_save(cx)
                    || edit.waits_for_key(cx)
                    || matches!(edit, Edit::Checkout(field) if field.read(cx).needs_review())
            });
        let discards = !saving && !edits.iter().any(|edit| edit.asks(cx));
        let shown = PageAction {
            section: self.shown.clone(),
            approved: edits.iter().map(|edit| edit.approval(cx)).collect(),
        };
        let action = self.page_frame.capture(shown, (discards, busy), window);
        let key = self.shown.key();
        let mut answers = Vec::new();
        if discards {
            let (dialog, action) = (cx.weak_entity(), action.clone());
            answers.push(
                Button::new(
                    format!("settings-footer-discard-{key}"),
                    "Discard",
                    HoverHelp::tooltip("Restore the saved values on this page"),
                    gpui::Role::Button,
                )
                .discards(true)
                .tier(Tier::Ghost)
                .on_click(move |_, window, cx| {
                    let Some(action) = action.shown_before_press(cx).cloned() else {
                        return;
                    };
                    let _ =
                        dialog.update(cx, |dialog, cx| dialog.discard_page(&action, window, cx));
                }),
            );
        }
        let dialog = cx.weak_entity();
        answers.push(
            Button::new(
                format!("settings-footer-save-{key}"),
                if saving { "Saving…" } else { "Save" },
                HoverHelp::tooltip("Save the changes on this page"),
                gpui::Role::Button,
            )
            .accessible_name("Save")
            .tier(Tier::Primary)
            .busy(busy)
            .on_click(move |_, window, cx| {
                let Some(action) = action.shown_before_press(cx).cloned() else {
                    return;
                };
                let _ = dialog.update(cx, |dialog, cx| dialog.save_page(&action, window, cx));
            }),
        );
        Some((name, answers))
    }

    // ---- The save loop ----------------------------------------------------------------------------------------------

    /// Send `approved` one at a time, each after the one before it is saved. `press` is the input that asked: the close
    /// question's Save when the loop `closes` Settings, a page's Save otherwise. A close Save first stays on an open
    /// Tensorlake key question, which only its own answers settle, and refuses two different replacement keys, since it
    /// cannot pick one of them for the one account.
    fn start_loop(
        &mut self,
        approved: Vec<ApprovedEdit>,
        press: Mark,
        closes: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.save_loop.is_some() {
            return;
        }
        self.key_conflict = false;
        if closes
            || matches!(&self.close_outcome, Some(CloseOutcome::Refused(failed))
            if approved.iter().any(|edit| edit.id == failed.id))
        {
            self.close_outcome = None;
            self.drawn_close_outcome = None;
        }
        if closes && let Some(edit) = self.loaded(cx).into_iter().find(|edit| edit.asks(cx)) {
            self.reveal_edit_failure(&edit, window, cx);
            self.scroll_to_close_refusal(&CloseRefusal::edit(&edit), cx);
            return;
        }
        if closes && self.keys_disagree(cx) {
            self.reveal_key_conflict(window, cx);
            return;
        }
        self.save_loop = Some(SaveLoop {
            remaining: approved.into(),
            close: closes.then(|| Rc::new(Cell::new(press))),
            page_press: (!closes).then_some(press),
            changed: None,
            has_delivery_warnings: false,
        });
        self.advance_loop(window, cx);
    }

    /// Send the next approved draft that is still loaded, or finish the loop. One with nothing left to save
    /// (discarded before its turn, saved by its own editor or being deleted, say) is skipped without a word, whatever
    /// version was approved and whatever else its form has out: sending it would save a value nobody asked for, or be
    /// refused by the form with no reason to show. A draft changed since its approval is left in Settings for a fresh
    /// action (R-7HPJ6). One that a Test or Clear now holds stops the loop as a refusal
    /// does ([`Self::reveal_loop_failure`]), since its save could not start.
    fn advance_loop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        while let Some(save_loop) = &mut self.save_loop {
            let Some(approval) = save_loop.remaining.pop_front() else {
                self.finish_loop(window, cx);
                break;
            };
            let Some(next) = self
                .loaded(cx)
                .into_iter()
                .find(|edit| edit.id() == approval.id)
            else {
                continue;
            };
            if next.state(cx) == EditState::Clean {
                continue;
            }
            if !approval.permits(&next, cx) {
                if let Some(saving) = &mut self.save_loop {
                    saving.changed = Some(next.id());
                }
                continue;
            }
            if next.holds_save(cx) {
                self.reveal_loop_failure(&next, window, cx);
                break;
            }
            self.dispatch_edit(next, window, cx);
            break;
        }
        cx.notify();
    }

    /// Send `edit`'s save, or join the one it already has out (its editor's own Save, pressed while the loop ran).
    fn dispatch_edit(&mut self, edit: Edit, window: &mut Window, cx: &mut Context<Self>) {
        let dialog = cx.weak_entity();
        let handle = window.window_handle();
        let reports = self.delivery_generation(cx);
        let finished = edit.clone();
        let already_saving = edit.state(cx) == EditState::Saving;
        let closes = self
            .save_loop
            .as_ref()
            .and_then(|save_loop| save_loop.close.clone());
        let started = edit.save(already_saving, closes, window, cx, move |saved, cx| {
            let _ = handle.update(cx, |_, window, cx| {
                let _ = dialog.update(cx, |dialog, cx| {
                    dialog.edit_finished(&finished, saved, reports, window, cx)
                });
            });
        });
        if !started {
            self.edit_finished(&edit, false, reports, window, cx);
        }
    }

    /// `edit`'s save, sent by the loop when the overview's delivery reports stood at `reports`, settled: go on after a
    /// done save, and stop after a refused one, showing its page unless the user moved on from Save
    /// ([`Self::reveal_loop_failure`]).
    fn edit_finished(
        &mut self,
        edit: &Edit,
        saved: bool,
        reports: u64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let missed_hosts =
            matches!(edit, Edit::Credential(_)) && self.delivery_generation(cx) > reports;
        let Some(save_loop) = &mut self.save_loop else {
            return;
        };
        save_loop.has_delivery_warnings |= missed_hosts;
        if saved {
            self.advance_loop(window, cx);
            return;
        }
        self.reveal_loop_failure(edit, window, cx);
    }

    /// Every approved draft was sent or skipped. Delivery failures take precedence over newer drafts and work.
    /// Only then does [`Self::finish_close`] check for a newer dialog and an unseen refusal. Input alone
    /// never keeps Settings open after a successful Save (R-51X61).
    fn finish_loop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(save_loop) = self.save_loop.take() else {
            return;
        };
        if save_loop.has_delivery_warnings {
            if save_loop
                .close
                .is_some_and(|press| self.may_reveal(press.get(), window, cx))
            {
                self.show_delivery_reports(window, cx);
            } else {
                self.close_outcome = Some(CloseOutcome::Deliveries);
            }
        } else if let Some(close) = save_loop.close {
            let press = close.get();
            let loaded = self.loaded(cx);
            let changed = loaded
                .iter()
                .filter(|edit| edit.state(cx) == EditState::Dirty)
                .max_by_key(|edit| Some(edit.id()) == save_loop.changed);
            if let Some(question) = loaded
                .iter()
                .find(|edit| edit.asks(cx) && !edit.holds_save(cx))
            {
                // A Clear question with a blank field leaves no draft in edits().
                self.show_or_report(
                    question,
                    press,
                    CloseOutcome::Question(question.id()),
                    window,
                    cx,
                );
            } else if let Some(edit) = changed {
                self.show_or_report(edit, press, CloseOutcome::Changed(edit.id()), window, cx);
            } else if self.forms_busy(cx)
                || self.leftover_delete_active(cx)
                || self.cache_clear_active()
            {
                if self.may_reveal(press, window, cx)
                    && let Some(section) = self.work_page(cx)
                {
                    self.show_page(section, window, cx);
                }
                self.close_outcome = Some(CloseOutcome::OtherWork);
            } else {
                self.finish_close(Some(press), window, cx);
            }
        }
        self.close_settled(None, window, cx);
    }

    /// Whether a leftover list (Tensorlake's sandboxes, Containers' containers) has an inline Delete question open or a
    /// Delete out. Those questions are inline, not layers (R-4F46F), so [`Self::finish_close`]'s check for a newer
    /// dialog cannot see them; a closing Save checks this instead (R-56SP9). Only the closing Save does: it finishes on
    /// its own after the person may have moved on, while a waiting close gives up once they move on, and the close
    /// question's Discard is their own answer, given while the modal question kept the lists out of reach.
    /// [`Self::forms_busy`] leaves it out, so an ordinary close does not wait for leftover cleanup (R-NR1D5). An import
    /// is refused while it holds, since the import drops those lists' pages (R-818J3).
    pub(super) fn leftover_delete_active(&self, cx: &App) -> bool {
        self.leftover_page(cx).is_some()
    }

    /// The list that holds the closing Save, even if another page or search has taken its place.
    fn leftover_page(&self, cx: &App) -> Option<Section> {
        if self
            .tensorlake_section
            .as_ref()
            .is_some_and(|section| section.read(cx).leftover_delete_active(cx))
        {
            return Some(Section::Tensorlake);
        }
        self.containers
            .as_ref()
            .is_some_and(|section| section.read(cx).delete_active(cx))
            .then_some(Section::Containers)
    }

    /// Whether Save or Clear waits for an answer in either key form. An import would drop the form and
    /// the question with it (R-818J3).
    pub(super) fn key_question_open(&self, cx: &App) -> bool {
        self.loaded(cx).iter().any(|edit| edit.asks(cx))
    }

    /// Both forms write the same key. Refuse the close Save before any writes if the two drafts disagree.
    fn key_drafts<'a>(&self, cx: &'a App) -> Option<(&'a str, &'a str)> {
        let lake = self.tensorlake_section.as_ref()?.read(cx).key();
        let credentials = self.credentials.as_ref()?.read(cx).key();
        Some((
            lake.read(cx).typed_key()?,
            credentials.read(cx).typed_key()?,
        ))
    }

    /// Whether both Tensorlake key forms hold a typed key and the two differ.
    pub(super) fn keys_disagree(&self, cx: &App) -> bool {
        self.key_drafts(cx)
            .is_some_and(|(lake, credentials)| lake != credentials)
    }

    fn reveal_key_conflict(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.key_conflict = true;
        self.show_credential_key(cx);
        self.show_page(Section::Credentials, window, cx);
    }

    pub(super) fn show_credential_key(&mut self, cx: &mut Context<Self>) {
        if let Some(credentials) = &self.credentials {
            credentials.update(cx, credentials::Credentials::reveal_key);
        }
    }

    /// A closing Save can still succeed after the user moves on. Only revealing a result depends on whether
    /// they waited. Check before changing anything, including which editor is visible behind search.
    pub(super) fn may_reveal(&self, press: Mark, window: &Window, cx: &App) -> bool {
        !focus::has_moved_on(&press, cx)
            && !self
                .layer
                .is_some_and(|layer| layers::has_interactive_child(layer, window, cx))
    }

    /// The frame points back to the affected form when navigating there would displace newer input.
    fn show_or_report(
        &mut self,
        edit: &Edit,
        press: Mark,
        outcome: CloseOutcome,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.may_reveal(press, window, cx) {
            self.show_close_refusal(&CloseRefusal::edit(edit), window, cx);
            // A changed recipe skipped by this close can still show a field error from a previous
            // Save. Reveal only the field that stopped this Save, once the pinned error has
            // taken its share of the page. Closing Settings asks for no change of focus.
            if let (CloseOutcome::Refused(_), Edit::Recipe(editor)) = (&outcome, edit)
                && let Some(input) = editor.read(cx).invalid_tunnel(cx)
            {
                let field = input.focus_handle(cx);
                self.close_scroll = Some(CloseScroll {
                    from: PageEnd::Top,
                    reveal: Some(Reveal::Control(field)),
                });
            }
        } else {
            self.close_outcome = Some(outcome);
        }
    }

    /// Stop at the first failed save, even one the form declined to start. A page Save keeps its own input mark
    /// and leaves a key question in its form. A close waiting on either still gets its turn in [`Self::close_settled`].
    fn reveal_loop_failure(&mut self, edit: &Edit, window: &mut Window, cx: &mut Context<Self>) {
        let Some(saving) = self.save_loop.take() else {
            return;
        };
        // Either key form can hold the other. In that case the question lives on the page that asked it.
        let question = if edit.waits_for_key(cx) {
            self.loaded(cx).into_iter().find(|form| form.asks(cx))
        } else {
            None
        };
        let asking = question.is_some();
        if let Some(page) = saving.page_press {
            if !asking && !focus::has_moved_on(&page, cx) {
                self.reveal_edit_failure(edit, window, cx);
                self.scroll_to_close_refusal(&CloseRefusal::edit(edit), cx);
            }
        } else if let Some(close) = saving.close {
            let edit = question.as_ref().unwrap_or(edit);
            // A confirmed Clear keeps its question while the request is out. The user has already answered it.
            let outcome = if edit.holds_save(cx) {
                CloseOutcome::Busy(edit.id())
            } else if asking {
                CloseOutcome::Question(edit.id())
            } else {
                CloseOutcome::Refused(Box::new(edit.approval(cx)))
            };
            self.show_or_report(edit, close.get(), outcome, window, cx);
        }
        // The checkout read can still turn a dirty refusal into a clean one. Remember it now, and check
        // whether the draft still protects the failure when drawing the sidebar or deciding a later Close.
        if !asking && (edit.state(cx) == EditState::Clean || matches!(edit, Edit::Checkout(_))) {
            self.unseen_refusals.retain(|r| r.edit != Some(edit.id()));
            self.unseen_refusals.push(CloseRefusal::edit(edit));
        }
        self.close_settled(Some(CloseRefusal::edit(edit)), window, cx);
        cx.notify();
    }

    /// The frame may cover a different page, an editor with its own notices, or search results. Name the page as
    /// it appears in the sidebar. Only a registration name comes from the host, and it stays a host part.
    pub(super) fn close_outcome(&mut self, cx: &App) -> Option<HostSentence> {
        if matches!(self.drawn_close_outcome, Some((_, false))) && self.showing_close_result(cx) {
            self.close_outcome = None;
        }
        let outcome = self.close_outcome.as_ref()?;
        let sentence = HostSentence::new("settings-close-outcome-text");
        let page = |section: Section, before: &'static str, after: &'static str| {
            let sentence = sentence.text(before);
            match section {
                Section::CustomAgent(id) => {
                    sentence.host(&custom_agents::registration_name(&id, cx))
                }
                Section::AddCustomAgent => sentence.text("Add custom agent"),
                _ => sentence.text(section.label()),
            }
            .text(after)
        };
        let form = |id| self.loaded(cx).into_iter().find(|edit| edit.id() == id);
        let line = match *outcome {
            CloseOutcome::Refused(ref failed) => form(failed.id)
                .filter(|edit| match edit {
                    // A key change in the other form can retire this refusal without showing its page.
                    Edit::Key(_, view) => view.read(cx).save_refused(cx),
                    // A checkout reload changes the version even when the refusal and draft survive.
                    // A press refused locally still depends on the original approval below.
                    Edit::Checkout(view) if view.read(cx).refusal().is_some() => true,
                    _ => edit.state(cx) == EditState::Dirty && failed.permits(edit, cx),
                })
                .map(|edit| page(edit.section(), "Save failed. See ", ".")),
            CloseOutcome::Changed(id) => form(id)
                .filter(|edit| edit.state(cx) == EditState::Dirty)
                .map(|edit| page(edit.section(), "Changes need saving. See ", ".")),
            CloseOutcome::Question(id) => form(id).filter(|edit| edit.asks(cx)).map(|edit| {
                page(
                    edit.section(),
                    "Confirm or cancel the API key change in ",
                    ".",
                )
            }),
            CloseOutcome::Busy(id) => form(id).filter(|edit| edit.holds_save(cx)).map(|edit| {
                page(
                    edit.section(),
                    "Another action is running in ",
                    ". Try saving again when it finishes.",
                )
            }),
            CloseOutcome::Deliveries => self
                .credentials
                .as_ref()
                .filter(|credentials| credentials.read(cx).has_delivery_failures())
                .map(|_| {
                    page(
                        Section::Credentials,
                        "Credential saved. See ",
                        " for hosts that missed it.",
                    )
                }),
            CloseOutcome::OtherWork => {
                if let Some(section) = self.leftover_page(cx) {
                    Some(page(section, "A deletion is still pending. See ", "."))
                } else if let Some(section) = self.work_page(cx) {
                    Some(page(
                        section,
                        "An action in ",
                        " is still running. Close again when it finishes.",
                    ))
                } else if self.forms_busy(cx) {
                    Some(
                        HostSentence::new("settings-close-outcome-text")
                            .text("Another setting is saving. Close again when it finishes."),
                    )
                } else {
                    None
                }
            }
        };
        // Check on every render, including during search. A later Test or key question on the same form must
        // not bring back the explanation for the one that ended.
        if line.is_none() {
            self.close_outcome = None;
        }
        line
    }

    /// Work started after the close question can keep Settings open without leaving a draft. The preference
    /// row can be busy even when the writer has no page in Settings.
    fn work_page(&self, cx: &App) -> Option<Section> {
        if let Some(section) = self.leftover_page(cx) {
            return Some(section);
        }
        if self.cache_clear_active() {
            return Some(Section::Checkouts);
        }
        if self
            .tensorlake_section
            .as_ref()
            .is_some_and(|view| view.read(cx).holds_close())
        {
            return Some(Section::Tensorlake);
        }
        self.loaded(cx)
            .iter()
            .find(|edit| edit.holds_close(cx))
            .map(Edit::section)
            .or_else(|| self.pending_choice.clone())
    }

    /// A retained edit already has a dot and a close question. Only a clean form needs the extra warning.
    pub(super) fn has_unseen_refusal(&self, section: &Section, cx: &App) -> bool {
        self.unseen_refusal_for(section, cx).is_some()
    }

    /// The sidebar mark and a press on it must agree about which refusal still needs showing.
    pub(super) fn unseen_refusal_for(&self, section: &Section, cx: &App) -> Option<CloseRefusal> {
        self.unseen_refusals
            .iter()
            .find(|r| &r.section == section && self.needs_warning(r, cx))
            .cloned()
            .or_else(|| {
                // Navigation is built before the footer clears the mark. Don't show a warning
                // in the very frame that shows the reason. Close still waits for the actual draw.
                if *section != Section::Credentials
                    || (self.shown == Section::Credentials && !self.search.active())
                {
                    return None;
                }
                match self.unseen_credential_refusal(cx)? {
                    (credentials::FailedAction::Save, refusal) => Some(refusal),
                    (credentials::FailedAction::Delete, _) => None,
                }
            })
    }

    /// The reload can leave the draft clean. Discard or a later save can also do that without drawing
    /// Checkouts, but both retire the reason and leave nothing to reveal.
    fn needs_warning(&self, refusal: &CloseRefusal, cx: &App) -> bool {
        if let Some(fields) = &self.checkout_fields {
            for field in [&fields.folder, &fields.post_clone] {
                if Some(field.entity_id()) == refusal.edit {
                    let view = field.read(cx);
                    return view.edit_state() == EditState::Clean && view.refusal().is_some();
                }
            }
        }
        true
    }

    /// Close reveals the first unseen clean failure, even if a later save failed with a dirty draft.
    fn unseen_clean_refusal(&self, cx: &App) -> Option<CloseRefusal> {
        self.unseen_refusals
            .iter()
            .find(|r| self.needs_warning(r, cx))
            .cloned()
            .or_else(|| {
                self.unseen_credential_refusal(cx)
                    .map(|(_, refusal)| refusal)
            })
    }

    /// Direct Save and Delete bypass the page save loop. Both the sidebar and Close need to
    /// check the editor itself when search can hide the reply and there's no draft to mark.
    fn unseen_credential_refusal(
        &self,
        cx: &App,
    ) -> Option<(credentials::FailedAction, CloseRefusal)> {
        let editor = self.credentials.as_ref()?.read(cx).editor()?;
        let view = editor.read(cx);
        let action = view.unseen_error()?;
        (view.edit_state(cx) == EditState::Clean)
            .then(|| (action, CloseRefusal::edit(&Edit::Credential(editor))))
    }

    /// The shown page is being drawn, not covered by search results, so a refusal waiting on it counts as seen. Called
    /// before the section list is drawn, so its mark goes in the same frame.
    pub(super) fn page_drawn(&mut self) {
        self.unseen_refusals.retain(|r| r.section != self.shown);
    }

    /// A page already on screen can have a result below the fold. Retire the frame explanation
    /// when the user returns to the affected form, never for a repaint alone (R-MBG7X).
    pub(super) fn showing_close_result(&self, cx: &App) -> bool {
        if self.search.active() {
            return false;
        }
        // The Credentials key and missed deliveries live on the overview. Drawing an editor on that same
        // page doesn't show either. The overview can show the error, but only the editor offers its actions.
        let visible = |editor| {
            self.credentials
                .as_ref()
                .and_then(|view| view.read(cx).visible_editor())
                .map(|view| view.entity_id())
                == editor
        };
        let id = match &self.close_outcome {
            Some(CloseOutcome::Deliveries) => {
                return self.shown == Section::Credentials && visible(None);
            }
            Some(CloseOutcome::Refused(approval)) => approval.id,
            Some(CloseOutcome::Question(id)) => *id,
            _ => return false,
        };
        self.loaded(cx).iter().any(|edit| {
            edit.id() == id
                && edit.section() == self.shown
                && match edit {
                    Edit::Credential(_) => visible(Some(id)),
                    Edit::Key(Place::Credentials, _) => visible(None),
                    _ => true,
                }
        })
    }

    /// Show the page of a refusal that a close stops for, scrolled to it.
    fn show_close_refusal(
        &mut self,
        refusal: &CloseRefusal,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let refused = refusal
            .edit
            .and_then(|id| self.loaded(cx).into_iter().find(|edit| edit.id() == id));
        match refused {
            Some(edit) => self.reveal_edit_failure(&edit, window, cx),
            None => self.show_page(refusal.section.clone(), window, cx),
        }
        self.scroll_to_close_refusal(refusal, cx);
    }

    /// Show the form an edit belongs to, after a save of it failed or, from the close question's Discard, after it
    /// changed under the question. A key edit can belong to the Credentials overview even while its separate editor is
    /// open, and a credential editor's draft brings that editor back in front of the overview, so the shown page always
    /// carries that form (with the error of a save that failed).
    fn reveal_edit_failure(&mut self, edit: &Edit, window: &mut Window, cx: &mut Context<Self>) {
        match edit {
            Edit::Key(Place::Credentials, _) => self.show_credential_key(cx),
            Edit::Credential(editor) => {
                if let Some(credentials) = &self.credentials {
                    credentials.update(cx, |credentials, cx| credentials.reveal_editor(editor, cx));
                }
            }
            _ => {}
        }
        self.show_page(edit.section(), window, cx);
    }

    /// Show `section`, leaving search if its results are up. A page already shown stays where it is scrolled. Focus on
    /// a control this takes off the screen goes to the closest one left, by the focus coordinator's own recovery.
    pub(super) fn show_page(
        &mut self,
        section: Section,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.search.clear(window, cx);
        if self.shown != section {
            self.show(section, window, cx);
        }
        cx.notify();
    }

    /// Bring a failed Save, a marked section's refusal or the reason a close stopped into view without moving focus.
    /// The scroll waits for render, after the section is selected, so the layout it measures is the full page with the
    /// new failure line in it.
    ///
    /// Reveal only the requested refusal. A refused Sounds switch at the top of Notifications must not scroll
    /// the page to an older ntfy error at its bottom. A switch or choice that names no control scrolls nothing.
    /// Each form decides for itself ([`SettingsDialog::form_scroll`]).
    pub(super) fn scroll_to_close_refusal(&mut self, refusal: &CloseRefusal, cx: &App) {
        self.close_scroll = match (refusal.edit, refusal.control) {
            (Some(id), _) => self
                .loaded(cx)
                .into_iter()
                .find(|edit| edit.id() == id)
                .and_then(|edit| self.form_scroll(&edit, cx)),
            (None, Some(control)) => self.reveal_refused(control, cx),
            (None, None) => None,
        };
    }

    /// The scroll that shows `edit`'s refusal, for each kind of form. Forms whose words sit in the scrolling page
    /// reveal their own control, with the line drawn under it; ntfy's refusal and a failed Send test's line are the
    /// last lines of Notifications, so they take the bottom alone. The recipe and credential editors pin their refusals
    /// beside the dialog's footer (R-A0269), and the custom agent editor pins its own there too. Only
    /// [`Self::show_or_report`] knows whether a recipe tunnel field stopped this Save and needs revealing.
    fn form_scroll(&self, edit: &Edit, cx: &App) -> Option<CloseScroll> {
        match edit {
            Edit::Alerts(alerts) => {
                let alerts = alerts.read(cx);
                (alerts.save_refused() || alerts.test_failed()).then_some(CloseScroll {
                    from: PageEnd::Bottom,
                    reveal: None,
                })
            }
            Edit::FileTypes(_) => self.reveal_scroll(Target::FileTypes, cx),
            Edit::Preamble(_) => self.reveal_scroll(Target::VoicePreamble, cx),
            Edit::Checkout(field) => {
                let folder = self
                    .checkout_fields
                    .as_ref()
                    .is_some_and(|fields| &fields.folder == field);
                let target = if folder {
                    Target::CheckoutFolder
                } else {
                    Target::PostClone
                };
                self.reveal_scroll(target, cx)
            }
            Edit::Key(place, view) => match view.read(cx).question(cx) {
                Some(question) => Some(CloseScroll {
                    from: PageEnd::Top,
                    reveal: Some(Reveal::Control(question.cancel_handle(cx))),
                }),
                None => self.reveal_scroll(Target::TensorlakeKey(*place), cx),
            },
            Edit::Recipe(_) | Edit::Credential(_) | Edit::CustomAgent(..) => None,
        }
    }

    /// Scroll to the bottom, then reveal the control `target` resolves to. A control with no position now (a switch
    /// that became unavailable) gets no scroll at all: the bottom alone would only move the page away from wherever it
    /// is.
    fn reveal_scroll(&self, target: Target, cx: &App) -> Option<CloseScroll> {
        let control = self.search_target(target, cx)?;
        let measurement = match target {
            Target::Transfer(transfer::Control::Export) => {
                Some(&self.transfer.as_ref()?.read(cx).export_line)
            }
            Target::Transfer(transfer::Control::Import) => {
                Some(&self.transfer.as_ref()?.read(cx).import_line)
            }
            _ => None,
        };
        let reveal = if let Some(bounds) = measurement {
            // Only the next paint can tell us where this line is, or whether there's one at all.
            bounds.set(None);
            Reveal::Transfer(control, bounds.clone())
        } else {
            Reveal::Control(control)
        };
        Some(CloseScroll {
            from: PageEnd::Bottom,
            reveal: Some(reveal),
        })
    }

    /// [`SettingsDialog::reveal_scroll`] for a refused switch or choice. The link choice reveals the option Tab enters
    /// it on (the stored one, once the refused choice is undone): revealed from the bottom it lands at the view's top,
    /// with the options after it and the failure line under the group below it. Which option that is is known only once
    /// the page is drawn, so unlike [`SettingsDialog::reveal_scroll`] it always scrolls: a group drawn with no option
    /// Tab can enter (every one disabled) is left at the page's bottom.
    fn reveal_refused(&self, control: RefusedControl, cx: &App) -> Option<CloseScroll> {
        match control {
            RefusedControl::Searchable(target) => self.reveal_scroll(target, cx),
            RefusedControl::LinkClick => Some(CloseScroll {
                from: PageEnd::Bottom,
                reveal: Some(Reveal::LinkEntry(self.link_click_entry.clone())),
            }),
        }
    }

    /// The Credentials overview's count of delivery reports in this opening ([`credentials::Credentials`]).
    fn delivery_generation(&self, cx: &App) -> u64 {
        self.credentials
            .as_ref()
            .map_or(0, |credentials| credentials.read(cx).delivery_generation())
    }

    /// Stay open on the top of the Credentials overview, where a save's missed hosts are listed.
    fn show_delivery_reports(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.show_credential_key(cx);
        self.show_page(Section::Credentials, window, cx);
        self.page_scroll.set_offset(gpui::Point::default());
    }

    /// Reveal the result under its own button, leaving focus with the layer manager.
    pub(super) fn show_transfer_outcome(
        &mut self,
        button: transfer::Control,
        cx: &mut Context<Self>,
    ) {
        self.close_scroll = self.reveal_scroll(Target::Transfer(button), cx);
        cx.notify();
    }

    /// A checkout reload can match a draft while the close question is up. That field then drops out
    /// of both answers, so check again for an unseen refusal before closing.
    fn finish_close(&mut self, saving: Option<Mark>, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(layer) = self.layer
            && !layers::has_interactive_child(layer, window, cx)
        {
            let moved = saving.is_some_and(|press| focus::has_moved_on(&press, cx));
            if let Some(refusal) = self.unseen_clean_refusal(cx) {
                if moved
                    && let Some(edit) = self
                        .loaded(cx)
                        .into_iter()
                        .find(|edit| Some(edit.id()) == refusal.edit)
                {
                    self.close_outcome = Some(CloseOutcome::Refused(Box::new(edit.approval(cx))));
                } else if !moved {
                    self.show_close_refusal(&refusal, window, cx);
                }
            } else {
                layers::close(layer, window, cx);
            }
        }
    }

    // ---- Closing ----------------------------------------------------------------------------------------------------

    /// A close waits for this work and both configuration transfers refuse to start (R-5YFKT).
    /// Include the whole save loop, even between writes, and preference writes from outside Settings.
    /// Recipe builds and deletes, leftover cleanup, Clear cache and Create SSH key can outlive Settings.
    /// Import has further checks for work whose outcome would be lost on replacement (R-818J3).
    /// Both buttons ask from inside the transfer page's update, so this must never read that page.
    pub(super) fn forms_busy(&self, cx: &App) -> bool {
        self.save_loop.is_some()
            || self.loaded(cx).iter().any(|edit| edit.holds_close(cx))
            || session::current_operations(cx).is_some_and(|operations| {
                operations
                    .read(cx)
                    .in_flight(&OpKey::preferences())
                    .is_some()
            })
    }

    /// One sentence naming every loaded form or editor with unsaved changes, after `lead`, under the sentence id `id`;
    /// `None` when there are none. Each custom agent draft is named on its own, by the name the person knows it by (a
    /// host value, so a sentence part of its own), and every other kind of form once. The close question and the
    /// configuration import question name the drafts at stake this way.
    pub(super) fn unsaved_sentence(
        &self,
        id: &'static str,
        lead: &'static str,
        cx: &App,
    ) -> Option<HostSentence> {
        let edits = self.edits(cx);
        if edits.is_empty() {
            return None;
        }
        Some(self.name_edits(&edits, HostSentence::new(id).text(lead), cx))
    }

    /// `sentence` followed by the names of `edits`, as [`SettingsDialog::unsaved_sentence`] names them.
    fn name_edits(&self, edits: &[Edit], mut sentence: HostSentence, cx: &App) -> HostSentence {
        let mut named: Vec<&'static str> = Vec::new();
        let mut parts = 0;
        for edit in edits {
            if !matches!(edit, Edit::CustomAgent(..)) {
                if named.contains(&edit.name()) {
                    continue;
                }
                named.push(edit.name());
            }
            if parts > 0 {
                sentence = sentence.text(", ");
            }
            parts += 1;
            sentence = match edit {
                Edit::CustomAgent(Section::CustomAgent(id), view) => {
                    sentence.host(&custom_agents::close_name(id, view.read(cx), cx))
                }
                Edit::CustomAgent(..) => sentence.text("Add custom agent"),
                _ => sentence.text(edit.name()),
            };
        }
        sentence
    }

    /// All three close routes ask the same question about the loaded drafts, including the ones hidden by search or
    /// another section. While work is out the close waits for it instead ([`PendingClose`]). A close Save already
    /// running decides whether to close when it finishes. A refused Save nobody has seen yet comes first
    /// when its form kept no draft for the question to name (R-6EQWQ).
    pub(super) fn ask_to_close(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Dismissal {
        // Ignore a press queued before the transfer dialog was drawn. Nothing should close Settings
        // on the user's behalf when the transfer ends.
        if self.transfer_busy(cx) {
            return Dismissal::Stay;
        }
        self.voice.disarm(cx);
        if let Some(press) = self
            .save_loop
            .as_ref()
            .and_then(|save_loop| save_loop.close.as_ref())
        {
            // Pressing Close or Escape again while the close's own Save runs is still that close, not moving on.
            press.set(Mark::take(cx));
            return Dismissal::Stay;
        }
        if self.forms_busy(cx) {
            self.wait_to_close(window, cx);
            return Dismissal::Stay;
        }
        self.close_waiting = None;
        // Kept until the page is drawn: a second Close before that frame must stop here too, not close unseen.
        if let Some(refusal) = self.unseen_clean_refusal(cx) {
            self.show_close_refusal(&refusal, window, cx);
            return Dismissal::Stay;
        }
        let edits = self.edits(cx);
        if edits.is_empty() {
            return Dismissal::Close;
        }
        // One line names every affected form ([`SettingsDialog::name_edits`]).
        let unsaved = self.name_edits(
            &edits,
            HostSentence::new("settings-close-unsaved").text("Unsaved: "),
            cx,
        );
        // Show the affected page only when there is one; with several, stay where the person is.
        let section = edits[0].section();
        if edits.iter().all(|edit| edit.section() == section) {
            self.show_page(section, window, cx);
        }
        let approved: Vec<_> = edits.iter().map(|edit| edit.approval(cx)).collect();
        let discard = cx.weak_entity();
        let question = Question::new(
            "Save changes before closing?",
            Answer::new(
                "Save",
                HoverHelp::tooltip("Save all the listed changes"),
                Tier::Primary,
            ),
            approved,
        )
        .line(unsaved)
        .cancel_answer(Answer::new(
            "Keep editing",
            HoverHelp::tooltip("Stay in Settings and keep editing"),
            Tier::Neutral,
        ))
        .alternative(
            Answer::new(
                "Discard",
                HoverHelp::tooltip("Discard all the listed changes"),
                Tier::Ghost,
            )
            .discard(),
            move |approved, window, cx| {
                let _ = discard.update(cx, |dialog, cx| {
                    // Closing drops every draft, so a draft that is new or changed since the question opened needs
                    // its own answer (R-7HPJ6). Settings stays open on that draft's page, as the question's Save
                    // shows a draft it skips: a Discard that only closed the question would look like it did nothing.
                    let changed = dialog.edits(cx).into_iter().find(|edit| {
                        edit.state(cx) != EditState::Dirty
                            || !approved.iter().any(|approval| approval.permits(edit, cx))
                    });
                    match changed {
                        // An independent preference write can start even while the question is up.
                        None if dialog.forms_busy(cx) => dialog.wait_to_close(window, cx),
                        None => {
                            if dialog.unseen_clean_refusal(cx).is_some() {
                                dialog.discard_all_edits(window, cx);
                            }
                            dialog.finish_close(None, window, cx);
                        }
                        Some(edit) => dialog.reveal_edit_failure(&edit, window, cx),
                    }
                });
            },
        );
        let save = cx.weak_entity();
        let mark = Mark::take(cx);
        prompt::ask(
            question,
            None,
            &mark,
            move |approved, window, cx| {
                let _ = save.update(cx, |dialog, cx| {
                    dialog.start_loop(approved, Mark::take(cx), true, window, cx)
                });
            },
            window,
            cx,
        );
        Dismissal::Stay
    }

    /// Hold this close until the work out settles: remember the press (a repeated Close or Escape takes its place) and
    /// arm the receipts of the forms whose work is out.
    fn wait_to_close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mark = Mark::take(cx);
        match &mut self.close_waiting {
            Some(pending) => pending.mark.set(mark),
            None => {
                self.close_waiting = Some(PendingClose {
                    mark: Rc::new(Cell::new(mark)),
                    delivery_generation: self.delivery_generation(cx),
                    armed: Rc::default(),
                    refused: None,
                });
            }
        }
        self.arm_close(window, cx);
    }

    /// Arm a close receipt on every form whose work holds the close and has none armed yet. The Tensorlake section's
    /// switch saves the preference row from a view of its own, so it gets one too.
    fn arm_close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((armed, press)) = self
            .close_waiting
            .as_ref()
            .map(|pending| (Rc::clone(&pending.armed), Rc::clone(&pending.mark)))
        else {
            return;
        };
        let handle = window.window_handle();
        let dialog = cx.weak_entity();
        let receipt = move |refusal: CloseRefusal| {
            let (guard, dialog) = (Armed::new(&armed), dialog.clone());
            move |refused: bool, cx: &mut App| {
                drop(guard);
                let _ = handle.update(cx, |_, window, cx| {
                    let _ = dialog.update(cx, |dialog, cx| {
                        dialog.close_settled(refused.then_some(refusal), window, cx)
                    });
                });
            }
        };
        for edit in self.loaded(cx) {
            if edit.holds_close(cx) && !edit.close_armed(cx) {
                edit.wait_close(Rc::clone(&press), receipt(CloseRefusal::edit(&edit)), cx);
            }
        }
        if let Some(view) = &self.tensorlake_section
            && view.read(cx).holds_close()
            && !view.read(cx).save_receipt.close_armed()
        {
            let then = receipt(CloseRefusal::switch(
                Section::Tensorlake,
                Some(Target::TensorlakeAsk.into()),
            ));
            view.update(cx, |view, _| view.save_receipt.wait_close(press, then));
        }
    }

    /// Something a waiting close may depend on settled, with the page of its refusal when it was refused. Once nothing
    /// holds the close, it goes on: it does nothing if the person moved on since asking, shows the first refused page,
    /// shows the Credentials overview if a credential save reported missed hosts meanwhile, and otherwise asks again
    /// from the start ([`SettingsDialog::ask_to_close`]).
    pub(super) fn close_settled(
        &mut self,
        refused: Option<CloseRefusal>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(pending) = &mut self.close_waiting else {
            return;
        };
        pending.refuse(refused);
        if pending.armed.get() > 0 {
            return;
        }
        if self.forms_busy(cx) {
            self.arm_close(window, cx);
            return;
        }
        let Some(pending) = self.close_waiting.take() else {
            return;
        };
        if focus::has_moved_on(&pending.mark.get(), cx) {
            return;
        }
        if let Some(refusal) = pending.refused {
            self.show_close_refusal(&refusal, window, cx);
        } else if self.delivery_generation(cx) > pending.delivery_generation {
            self.show_delivery_reports(window, cx);
        } else if self.ask_to_close(window, cx) == Dismissal::Close {
            self.finish_close(None, window, cx);
        }
    }

    /// The operation store changed. A close waiting on a preference save that no Settings form owns (a switch outside
    /// Settings, another writer) has no completion of its own to resume it, so this does; while any armed receipt is
    /// out it leaves the close to that form's completion, which runs after the form's own follow-up.
    pub(super) fn operations_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self
            .close_waiting
            .as_ref()
            .is_some_and(|pending| pending.armed.get() == 0)
            && !self.forms_busy(cx)
        {
            self.close_settled(None, window, cx);
        }
    }
}
