//! The session launcher's dialog: what the user sees of a [`LaunchDraft`] and how their input reaches it.
//!
//! `CONTRACT/launcher-composer.md` and `CONTRACT/keyboard-focus.md`. Ported from
//! the old app's `list/create_form.rs` and `launch_controls.rs`, and the `.create-session-form` and `.launch-composer-*`
//! rules in its stylesheet, at reference commit `24bc0580`. Here's the TLDR:
//!
//! - **The frame.** The shared dialog frame, 960 pixels wide. The command field and Close keep their own line in the
//!   header above its guidance and bounded notices. The pinned footer holds Cancel, Reset choices (Agent tab),
//!   Save as template (where offered) and the main action. Confirmations and refusals are bounded beneath them.
//!   Save as template opens its inline panel
//!   at the end of the body (`crate::templates::save_panel`), which holds the launcher's Launch while it is open.
//! - **The body**, in reading and Tab order: the recent setups while any match
//!   ([`recents`]), the Destination card (Folder or Managed checkout, then the Host, Folder and Browse address and
//!   Name). Host also offers new environments, which put their placement controls beside Host in place of the
//!   editable folder ([`placement`]). A managed checkout puts Repository and the preview there. Next come the
//!   Agent and Command tabs, and the chosen tab's fields. The other tab's fields are not drawn, but its draft is kept
//!   (R-RCSSY: "switching keeps each tab's draft"). Where the Agent tab offers model, effort and permissions,
//!   [`choices`] keeps them together and wraps entire fields to fit the available width.
//!   [`more_options`] keeps the less common Agent settings reachable and opens their editors when the draft needs them.
//! - **Input to edits.** Every field's change becomes one of the draft's edit methods; nothing here decides a launch
//!   rule. A field the draft changes on its own (Reset choices clearing the wrapper prefix) is put back in step after
//!   the edit.
//! - **The main action.** Launch (Replace, Restart for those modes) is drawn retired while `LaunchDraft::launch_refusal`
//!   names a reason, and the reason is its hover text; a press, or Enter on the dialog, a single-line field or a
//!   choice, shows the reason beside it in the bordered alert, "Not launched." first ("Restart error." in Restart
//!   with). A press of a complete New, Clone, Replace with or Restart with launches it ([`super::launch`]): the
//!   dialog closes, and the same launcher comes back with the helm's words in that alert if the helm refuses. A new
//!   sandbox asks "Create a sandbox for this session?" before it sends anything ([`sandbox_question`]). Replace
//!   with also says beside it what replacing stops while the source has anything alive, and Restart with that it stops
//!   a working agent first, its action then reading "Stop and restart"; Restart with marks each edited setting
//!   ([`changed`]). Its accessible name keeps the
//!   operation and its target, as the old one did.
//! - **Reads.** The model catalog is read when the launcher opens (`GET /api/launch-catalog`), including a quick
//!   launch's prepared out of sight ([`prepare_unseen`]), and again on Retry after a failed read. A template batch that
//!   arrives while the read is out waits for it ([`Launcher::apply_batch`]). The Tensorlake account is read beside it
//!   (`GET /api/tensorlake`, `placement`), for New sandbox's menu tag and prerequisites, and a quick launch waits for
//!   both reads before it applies its templates. The account is read again whenever Settings closes over the launcher
//!   ([`placement::reread_account`]). Hosts, sessions and the remembered permission are read from the store while
//!   drawing, and the remembered wrapper prefixes when an agent type is chosen.
//!
//! The notices region scrolls from the keyboard whatever it shows, a question or a long failure (R-73S9R, R-4QMTF).
//! While a question is open the source warning stays outside it, above the scrolling region (R-6DWQA).
//! `checkout` says which parts of managed checkouts remain. Launch text holding invisible characters is spelled out
//! by `shown_text`. The model field is
//! `model_field`, the host picker
//! `host_picker`, Restart with's "● Changed" markers `changed`, the managed-checkout destination `checkout`, Browse
//! `browse`, recent setup edits `recents`, the escalation banner `escalation`, Save as template's side `save`. The
//! floating lists under the model, folder, search and repository fields share `field_list`, and the debounced reads
//! (the checkout's and the folder check's) share `latest`.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use farhelm_proto::custom_agents::CustomAgent;
use farhelm_proto::environment::CreationScope;
use farhelm_proto::launcher::LaunchCatalogModel;
use farhelm_proto::ui_channel::{
    Availability, Collection, HostStateView, HostView, PREFERENCES_KEY, Preferences, SessionRow,
};
use farhelm_proto::{
    DeleteGuard, FailedRun, LaunchHarness, LaunchPermission, LaunchSelection, SessionLaunch,
};
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, AnyWindowHandle, App, AppContext as _, ClickEvent, Context, Div, ElementId, Entity,
    EntityId, FontWeight, Global, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    SharedString, Stateful, StatefulInteractiveElement as _, Styled as _, Subscription, WeakEntity,
    Window, accesskit::Live, div, px, svg,
};

use super::custom_registration::{CustomRegistration, deleted_outcome, deleted_refusal};
use super::draft::{
    Catalog, FOLDER_INSTALLATION_MOVED, Field, FolderDefault, Install, LaunchDraft, Mode, Tab,
    TextOrigin, harness_label, remembered_permission,
};
use super::launch::{self, RegistrationFailure, Request, YoloTarget};
use super::read_model_catalog;
use super::request::{Account, Recipes, Refusal, SELECT_REPOSITORY, Target};
use super::words::{EXPERIMENTAL_BADGE, EXPERIMENTAL_NOTE};
use crate::components::{
    Button, Checkbox, DialogFrame, HoverHelp, RadioGroup, RadioOption, Role, Select, SelectOption,
    TabOption, TabStrip, TextInput, TextInputEvent, TextInputState, Tier, return_key_content,
    scroll_from_controls, scroll_handle, warn_badge,
};
use crate::focus::{self, Mark, ReturnTo};
use crate::host_text::{self, HostSentence, HostText, Line};
use crate::hosts::identity::{display_name, phase, row_host_name};
use crate::layers::{self, Dialog, DialogPlacement, LayerId, MainAction};
use crate::operations::OpKey;
use crate::prompt::{ActionFrame, Answer, ShownAction};
use crate::session_list::menu::LAUNCH_PENDING;
use crate::session_list::{replace, restart};
use crate::store::HelmStore;
use crate::templates::checkout_name;
use crate::templates::save_panel::SavePanel;
use crate::theme::{self, metrics};
use crate::{session, ticker};
use changed::Changed;
use model_field::RetryAfter;

mod browse;
mod changed;
mod checkout;
#[cfg(test)]
pub(super) use checkout::repository_choices as repository_choices_for_tests;
mod choices;
mod escalation;
mod field_list;
#[cfg(test)]
pub(super) use field_list::step as step_for_tests;
mod folder_check;
mod folder_list;
#[cfg(test)]
pub(super) use folder_list::{
    recent_folders as recent_folders_for_tests, tail_label as tail_label_for_tests,
};
mod history;
mod hook_question;
mod host_picker;
mod latest;
mod model_field;
mod more_options;
mod placement;
mod recents;
mod recipe_build;
mod sandbox_question;
mod save;
mod search;
mod shown_text;
pub(in crate::launcher) mod yolo_question;

/// `.launch-composer-backdrop .create-session-form`: `width: min(960px, 100%)`.
const WIDTH: f32 = 960.;
/// The gap between form fields. Each label sits close to the field it describes.
const ROW_GAP: f32 = 12.;
const LABEL_GAP: f32 = 4.;
/// Match the Model row height. The Host and Browse segments sit inside the address's one-pixel border.
const ADDRESS_HEIGHT: gpui::Pixels = choices::MODEL_ROW_CONTROL_HEIGHT;
/// Reserve room for a host mark and its name while leaving most of the address for a path.
const ADDRESS_HOST_WIDTH: f32 = 188.;
/// Leave enough path space for a short folder alongside the host and Browse before Name wraps beneath them.
const ADDRESS_MIN_WIDTH: f32 = 348.;
/// The Name column can drop beneath the address as the available form width contracts.
const DESTINATION_NAME_WIDTH: f32 = 170.;
/// The Container host menu matches its control's width. Reserve room for labels and unavailable reasons before
/// letting the held home and Name share its row.
const CONTAINER_HOST_MIN_WIDTH: f32 = 370.;
/// `.launch-composer-columns`: the destination block and the choices are 20 pixels apart.
const SECTION_GAP: f32 = 20.;
/// The Command tab's agent type select's value for no declared agent; every other value is an agent's label, which are
/// unique.
const NO_AGENT: &str = "none";
/// The initial prompt starts three rows high, as the old `<textarea rows=3>`.
const PROMPT_ROWS: usize = 3;
/// The line under a prompt shown read-only because it holds an invisible character (`shown_text`), the old launcher's.
const PROMPT_SPELLED_OUT: &str =
    "Invisible formatting is shown escaped. Clear the message to replace it.";

/// Why Launch waits in Replace with or Restart with while the source has another request in flight (see
/// [`Launcher::source_busy`]): the old app disabled Launch without a reason while its page-wide operation token was
/// held, and this sentence is worded as the host change's (`launch::HOST_CHANGE_IN_FLIGHT`), since it is the same kind
/// of wait.
const SOURCE_BUSY: &str = "Wait for the current action on this session to finish";

/// The same hold applies to a destination change and to an answer that would launch or save.
const BROWSE_PENDING: &str =
    "If the folder list is still loading, wait or cancel browsing. Then try again.";
const BROWSE_BLOCKED: &str = "Finish the current launch or save before browsing.";

/// A launcher answer can start a session without going through Launch. Check the same slot before the prompt
/// accepts the answer, including before a permanent YOLO answer writes a setting. Plain Replace has no launcher.
fn launch_answer(button: Answer, launcher: Option<EntityId>) -> Answer {
    match launcher {
        Some(id) => {
            button.disabled_while(move |cx| launch::another_busy(id, cx).then_some(LAUNCH_PENDING))
        }
        None => button,
    }
}

/// Why Launch waits while the Save as template panel is open, the old launcher's words: the panel saves a template, and
/// a launch beside it would start a session the user had not finished choosing to keep.
const TEMPLATE_PANEL_OPEN: &str = "Finish or cancel saving the template before launching.";

/// Why Launch waits while something the user chose can only be applied once the model catalog is read: a template
/// (R-4VP47) or a typed family word (R-BFTM7). The words name the list rather than a template, because a shortcut that
/// will be refused waits in the same queue.
const WAIT_FOR_MODELS: &str = "Wait for the model list to load before launching";
/// [`WAIT_FOR_MODELS`] in Restart with.
const WAIT_FOR_MODELS_TO_RESTART: &str = "Wait for the model list to load before restarting";

/// Open the launcher on `draft`, on top of everything in `window`. `mark` is the [`Mark`] taken in the handler of the
/// user's action that asked for it; nothing opens if the user moved on since (the layer manager's rule) or no UI
/// session is connected. Returns the launcher's layer.
///
/// Focus starts in the command field, or on Cancel for Restart with. Closing returns focus to the opener.
pub fn open(draft: LaunchDraft, mark: &Mark, window: &mut Window, cx: &mut App) -> Option<LayerId> {
    open_noted(draft, None, None, mark, window, cx)
}

/// [`open`], with `host_note` said under the Host row until the user picks a host: why an opening did not keep the host
/// its source names (Clone's, as the old launcher's `.create-session-host-note` said it); and `note`, if any, said
/// from the first frame until the draft is next edited or Launch is pressed: a quick launch's banner, in the notices
/// region, or its refusal below the command field ([`Note`]; `super::entry::open_with`).
pub(in crate::launcher) fn open_noted(
    draft: LaunchDraft,
    host_note: Option<&'static str>,
    note: Option<Note>,
    mark: &Mark,
    window: &mut Window,
    cx: &mut App,
) -> Option<LayerId> {
    let store = session::current_store(cx)?;
    let launcher = cx.new(|cx| {
        let mut launcher = Launcher::new(draft, &store, window, cx);
        launcher.host_picker.note = host_note;
        launcher.note = note;
        launcher
    });
    let layer = show(&launcher, mark, window, cx)?;
    read_catalog(launcher.downgrade(), window.window_handle(), cx);
    placement::check_container_hosts(cx);
    placement::read_account(launcher.downgrade(), cx);
    Some(layer)
}

/// Draw `launcher` as the launcher's dialog, on top of everything in `window`: a new launcher from [`open`], or one a
/// submit hid, brought back with its draft (`launch`), or a quick launch's never drawn before ([`prepare_unseen`]),
/// which stops being one never shown here. Refused, returning `None`, as [`open`] is: if the user moved on since
/// `mark`, or with no UI session. The layer holds the launcher from then on, and closing it drops the launcher unless
/// something else holds it too.
pub(super) fn show(
    launcher: &Entity<Launcher>,
    mark: &Mark,
    window: &mut Window,
    cx: &mut App,
) -> Option<LayerId> {
    session::current_store(cx)?;
    let start = launcher.read(cx).start_focus(cx);
    let container = cx.focus_handle();
    let weak = launcher.downgrade();
    // Enter on the dialog itself (after a click on its empty space) presses the main action.
    let dismissing = weak.clone();
    let main_action: MainAction = Rc::new(move |window, cx| {
        let _ = weak.update(cx, |launcher, cx| launcher.press(window, cx));
    });
    let layer = layers::open_dialog(
        Dialog {
            view: launcher.clone().into(),
            container: container.clone(),
            start,
            subject: None,
            main_action: Some(main_action),
            // R-K8WN2: a primary click on empty space keeps focus on the control in use in the session launcher and
            // Restart with.
            keeps_focus_on_empty_click: true,
            returns_to: ReturnTo::Opener,
            // Close and Escape dismiss results first. The template name survives that first press.
            // While a setting or template write is out, the answer keeps the launcher open.
            on_dismiss: Some(Rc::new(move |window, cx| {
                let Some(launcher) = dismissing.upgrade() else {
                    return layers::Dismissal::Close;
                };
                if launcher.read(cx).answer_saving(cx) || launcher.read(cx).template_saving(cx) {
                    return layers::Dismissal::Stay;
                }
                if launcher.update(cx, |launcher, cx| launcher.dismiss_command_pane(window, cx)) {
                    focus::note_closing(true, window, cx);
                    return layers::Dismissal::Stay;
                }
                if launcher.read(cx).save_panel.is_some() {
                    launcher.update(cx, |launcher, cx| launcher.close_save_panel(window, cx));
                    focus::note_closing(true, window, cx);
                    return layers::Dismissal::Stay;
                }
                if launcher.read(cx).browse_open() {
                    launcher.update(cx, |launcher, cx| launcher.cancel_browse(window, cx));
                    // A held Escape mustn't discard the draft after cancelling the read.
                    focus::note_closing(true, window, cx);
                    return layers::Dismissal::Stay;
                }
                launcher.update(cx, |launcher, cx| launcher.disarm_checkout_launch(cx));
                layers::Dismissal::Close
            })),
            placement: DialogPlacement::Centered,
            dismiss_on_outside_press: false,
        },
        mark,
        window,
        cx,
    )?;
    launcher.update(cx, |launcher, cx| {
        launcher.layer = Some(layer);
        launcher.follow_agent(cx);
        // A prepared form can wait behind Open launcher indefinitely.
        // Start the warning's lifetime only after its dialog opens.
        if let Some(warning) = launcher.pending_escalation.take() {
            launcher.follow_escalation(true, Some(warning), None, cx);
        }
        launcher.ask_pending_goal(mark, window, cx);
        // A launch the helm refused for YOLO comes back with its question, asked now that it can open in place.
        launcher.ask_pending_yolo(mark, window, cx);
        // So does a launch that waits for "Create a sandbox for this session?", a quick launch's out of sight included.
        launcher.ask_pending_sandbox(mark, window, cx);
        launcher.quick_launch_unseen = false;
    });
    let closed = layers::when_closed(layer, window, cx, |_, cx| {
        cx.remove_global::<Shown>();
    });
    cx.set_global(Shown {
        launcher: launcher.downgrade(),
        container,
        _closed: closed,
    });
    // Here rather than in `open`: several launchers can be alive at once, and the tests mean the one brought back.
    #[cfg(test)]
    layers::record_opened(launcher, cx);
    Some(layer)
}

/// The main window's launcher while its dialog is open. Shortcuts also require its container
/// to be topmost. Quit needs the draft even under Settings or the exit question itself.
/// The entity can outlive the dialog, so each showing replaces the close subscription too.
pub(super) struct Shown {
    pub(super) launcher: WeakEntity<Launcher>,
    pub(super) container: gpui::FocusHandle,
    _closed: Option<Subscription>,
}

impl Global for Shown {}

/// What the launcher says for a quick launch that did not start, or a template that changed nothing, until the draft is
/// next edited: a banner in the notices region or a refusal below the command field. A host sentence keeps any
/// template name escaped.
#[derive(Clone, Debug, PartialEq)]
pub enum Note {
    /// A prominent banner: a quick launch's templates need more choices before they can launch
    /// (`CONTRACT/templates-quick-launch.md`). The old `.partial-template-banner` look. It also goes on its own
    /// [`BANNER_SHOWS_FOR`] after the templates applied, as the old banner did whatever its origin.
    Banner(HostSentence),
    /// Why a quick launch opened New instead of launching (its sentence starting "Not launched."), or why a template
    /// (a shortcut's press, a sequence, a taken `tl:` row) changed nothing in this open launcher. Drawn above the search
    /// box as one plain line in the warning ink, as the box's own refusal is, where the old launcher said why a
    /// template did not apply (`view::search`), and cleared by the next press of Launch as by an edit.
    Refusal(HostSentence),
    /// Why the environment proposal was unavailable, the host could not be prepared, or a launch waiting for its
    /// checkout folder (R-QHP63) or for the setup setting (R-P8CTX) was dropped. Holds the reason only: the launcher
    /// draws it beside Launch after the mode's own lead ("Not launched." or "Restart error."). One with a link goes away
    /// when Settings closes over this launcher ([`Launcher::settings_closed`]).
    WakeRefusal(Refusal),
    /// Why an answer to the YOLO question or to the setup offer, or a press that waited for the setup setting, could no
    /// longer start the launch it was given for. Drawn where a [`Note::WakeRefusal`] is.
    StaleAnswer(yolo_question::StaleAnswer),
    /// An edit dropped the templates still waiting for the model list ([`Launcher::drop_waiting_templates`]). Drawn on
    /// [`Note::Refusal`]'s line. Unlike the others it stays through further edits, since the next typed character would
    /// otherwise take it away unread: only a press of Launch or another template does (R-4VP47).
    TemplateDropped,
}

/// [`Note::TemplateDropped`]'s words.
pub(crate) const TEMPLATE_DROPPED: &str = "Template not applied because you changed the setup.";
/// A setup change can come from elsewhere. [`Launcher::launch_canceled`] records no cause beyond the change.
pub(crate) const LAUNCH_CANCELED: &str =
    "Launch canceled because the setup changed. Launch again when you're ready.";
/// Why a launch waiting for its checkout folder was dropped when something other than the user's edit asked for a new
/// preview. It does not say that the folder changed: after a reconnect it can be the same one.
pub(crate) const PREVIEW_OVERTAKEN: &str = "Farhelm had to look up the checkout folder again because the host connection, session name, or checkout settings changed. Check the folder and launch again.";
/// One setup change dropped both, so one line says both.
pub(crate) const TEMPLATE_AND_LAUNCH_DROPPED: &str = "Template not applied and launch canceled because the setup changed. Launch again when you're ready.";

/// How long a quick launch's banner stays once its templates applied, unless an edit takes it away first: the old
/// launcher's six seconds, which R-S53ZM gives as "about six seconds".
pub(crate) const BANNER_SHOWS_FOR: Duration = Duration::from_secs(6);

/// What a quick launch prepared out of sight ([`prepare_unseen`]) does once its templates are applied.
pub enum Prepared {
    /// Start it, as a press of Launch would, still without drawing the launcher, with `notice` under the agent choices
    /// for when it comes back. If the draft's own check refuses it before anything is sent, the launcher is shown with
    /// that reason, as after a press.
    Launch { notice: Option<String> },
    /// A direct sequence can be complete and still require review.
    /// Keep that decision separate from the missing-fields hint.
    Sequence {
        notice: Option<String>,
        escalation: Option<super::draft::Escalation>,
        incomplete: Option<Note>,
    },
    /// Show the launcher saying `note`, with `notice` under the agent choices: the templates need more choices, or
    /// did not apply.
    Show { note: Note, notice: Option<String> },
}

/// Prepare a quick launch out of sight. Hold `draft` in the launch slot while the launcher reads its model catalog
/// and the Tensorlake account, then let `finish` apply the templates and say what happens next ([`Prepared`]).
/// A direct shortcut supplies its own settled home folder (R-JAC03). It can still need a managed checkout preview
/// before going through New's ordinary submission path (R-RH01T).
///
/// The catalog read is the launcher's own, and the template rules need it (a model-only template picks the one agent
/// type that offers its model; a model the chosen agent type does not offer is refused). While it runs, the slot holds
/// the launcher as being prepared, so New and, on the page, the other shortcuts and the sequence prefix treat the
/// launcher as busy. The launcher stays marked as a quick launch never shown ([`Launcher::quick_launch_unseen`]) until
/// it is first drawn.
/// `mark` is the press: the launch's completion counts from it ("Quick launches use their dispatch as that answer"),
/// and a launcher shown after the user moved on waits behind a notice instead. A read that fails leaves the catalog
/// unread, as it does for a launcher opened by hand, and preparation goes on; a read that cannot be sent at all empties
/// the slot again, so New is not held up. The second half waits on the launcher itself ([`Launcher::after_reads`]),
/// so the slot is the launcher's only owner and a reset drops the read and the launcher with it.
///
/// It also waits for the Tensorlake account read ([`after_reads`]): a sandbox draft decided before it answers would show
/// New with "Loading Tensorlake settings…" instead of launching. Every quick launch waits, since whether the draft ends
/// in a sandbox is only known once its templates apply; the read is the helm's own state, answered without a host.
///
/// It asks every container host for a Podman check as an opened launcher does ([`open_noted`]), because a quick launch
/// may be the first thing after a helm restart to want one, and the helm has no result for a host until something
/// asks. If the hidden launch reaches Launch before that host's result is pushed, it is refused and shown with "this
/// host needs a Podman check", as the old app's was, and the launcher's place turns usable when the result arrives.
///
/// Refused, returning `false`, without a UI session, while a dialog or menu holds the keyboard (an open launcher is
/// not in the slot, so a second one would go live beside it), or while a quick launch may not start
/// (`super::entry::quick_launch_available`: the launcher is busy, a New form waits for the user, or a host change is in
/// flight). The caller brings a waiting New form back itself (`super::entry::quick_launch_or_waiting_new`).
pub fn prepare_unseen(
    draft: LaunchDraft,
    mark: Mark,
    finish: impl FnOnce(&mut LaunchDraft, Catalog<'_>, &App) -> Prepared + 'static,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    let Some(store) = session::current_store(cx) else {
        return false;
    };
    if layers::focus_layer_open(window, cx) || !super::entry::quick_launch_available(cx) {
        return false;
    }
    let handle = window.window_handle();
    let launcher = cx.new(|cx| {
        let mut launcher = Launcher::new(draft, &store, window, cx);
        launcher.quick_launch_unseen = true;
        if launcher.draft.folder_default == FolderDefault::Pending {
            launcher.pressed_beside = super::entry::open_session(cx);
        }
        launcher.after_reads = Some(Box::new(move |launcher: Entity<Launcher>, cx: &mut App| {
            prepared(launcher, mark, finish, handle, cx)
        }));
        launcher
    });
    launch::preparing(launcher.clone(), handle, cx);
    if !read_catalog(launcher.downgrade(), handle, cx) {
        launch::abandon_prepared(&launcher, handle, cx);
    }
    placement::check_container_hosts(cx);
    placement::read_account(launcher.downgrade(), cx);
    true
}

/// Why a quick launch prepared out of sight opened New instead of launching into an untouched folder: the host's
/// history could not be read, so the folder it would start in is a stand-in `~`. The old launcher's words.
const QUICK_LAUNCH_FOLDER_UNREAD: &str = "Couldn't quick-launch because this host's last folder couldn't be loaded. Check the folder below and launch manually.";

impl Launcher {
    /// Check that a pick is waiting without advancing the hover timer while the fake helm
    /// holds the catalog reply. A pending catalog read alone doesn't establish a waiting pick.
    #[cfg(test)]
    pub(super) fn has_waiting_template(&self) -> bool {
        !self.waiting_batches.is_empty()
    }

    /// Stage golden queries through GPUI Kit's real edit event and the launcher's normal input subscription.
    #[cfg(test)]
    pub(crate) fn search_for_golden(&self) -> TextInputState {
        self.search.clone()
    }

    /// Go on with a quick launch prepared out of sight. Only a draft supplied with New's pending default waits for
    /// history (R-XH3G1). Direct templates skip that wait. Then wait for a managed checkout's
    /// preview, as the old app's quick launch did (`checkout`), then start. Returns `true` while it waits out of
    /// sight; `false` when it started or refused, or needs the user. A folder the history could not settle (a failed
    /// read) needs the user: New is shown with the reason instead of launching into `~` (the old app's rule).
    fn start_or_wait_for_folder(
        &mut self,
        mark: Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        // A quick launch needs a visible draft to return to if the user cancels.
        if self.needs_claude_consent(cx) {
            self.note = Some(Note::WakeRefusal(
                "Choose Launch to review the terms for enabling Claude (Farhelm).".into(),
            ));
            return false;
        }
        // A hidden draft has no render to resolve the registration before the first host wake.
        self.refresh_custom_capabilities(cx);
        if self.begin_host_wake(None, SourceConsent::default(), mark, window, cx) {
            return true;
        }
        // The launcher is never drawn, so the history is asked for, and the default settled, here; only while Launch
        // waits for it, as the old app's quick launch did. A managed checkout's quick launch must not read it: the
        // answer's configuration revision would make the preview it waits for stale, and it would be shown instead.
        if self.draft.folder_default_waiting() {
            self.follow_history(cx);
            if self.settle_folder_default(cx) {
                self.sync_fields(window, cx);
            }
        }
        if self.draft.folder_default_waiting() && self.history_wanted(cx) {
            self.folder_wait = Some((mark, window.window_handle()));
            return true;
        }
        if self.draft.folder_default_unread() {
            self.note = Some(Note::Refusal(
                HostSentence::new("launcher-note-folder-unread").text(QUICK_LAUNCH_FOLDER_UNREAD),
            ));
            cx.notify();
            return false;
        }
        self.submit_or_wait_for_preview(None, SourceConsent::default(), mark, window, cx)
    }

    /// The chosen host's history answered: a quick launch waiting out of sight for New's folder default goes on, in
    /// its own window and after this update, since it starts the launch through the window. One that is no longer
    /// being prepared (a reset dropped it) is left alone.
    pub(super) fn history_settled_for_quick_launch(&mut self, cx: &mut Context<Self>) {
        let Some((mark, window)) = self.folder_wait.take() else {
            return;
        };
        let launcher = cx.entity();
        cx.defer(move |cx| {
            if !launch::still_preparing(&launcher, cx) {
                return;
            }
            let waiting = cx.update_window(window, |_, window, cx| {
                launcher.update(cx, |launcher, cx| {
                    launcher.start_or_wait_for_folder(mark, window, cx)
                })
            });
            if !matches!(waiting, Ok(true)) {
                launch::reveal_prepared(launcher, window, mark, cx);
            }
        });
    }
}

/// [`prepare_unseen`]'s second half, once its catalog and Tensorlake account reads have answered: apply, then start or
/// show.
fn prepared(
    launcher: Entity<Launcher>,
    mark: Mark,
    finish: impl FnOnce(&mut LaunchDraft, Catalog<'_>, &App) -> Prepared,
    window: AnyWindowHandle,
    cx: &mut App,
) {
    if !launch::still_preparing(&launcher, cx) {
        return;
    }
    let waiting = cx.update_window(window, |_, window, cx| {
        launcher.update(cx, |launcher, cx| {
            let next = finish(&mut launcher.draft, launcher.catalog.as_deref(), cx);
            // The fields were made from the initial draft; whatever happens next, a launcher that is drawn later (now,
            // or after the helm refuses the launch) must show the draft it holds.
            launcher.sync_fields(window, cx);
            match next {
                Prepared::Launch { notice } => {
                    launcher.notice = notice;
                    launcher.start_or_wait_for_folder(mark, window, cx)
                }
                Prepared::Sequence {
                    notice,
                    escalation,
                    incomplete,
                } => {
                    launcher.sequence_notice_on_command = launcher.draft.tab == Tab::Command;
                    // A change to the hidden Agent draft says nothing about
                    // the command's separate YOLO declaration.
                    launcher.notice = notice;
                    if escalation.is_some() {
                        // Enter can arrive after opening New but before the
                        // warning's first frame reaches the screen (R-2456G).
                        launcher.launch_revision += 1;
                    }
                    launcher.pending_escalation = escalation;
                    if incomplete.is_some() || launcher.pending_escalation.is_some() {
                        if let Some(note) = incomplete {
                            launcher.schedule_banner_expiry(cx);
                            launcher.note = Some(note);
                        }
                        cx.notify();
                        return false;
                    }
                    // A synchronous refusal or question still shows this form.
                    // A queued preview, wake or submitted launch can finish
                    // without ever drawing it. Report the edit now, once.
                    let waiting = launcher.start_or_wait_for_folder(mark, window, cx);
                    if (waiting || !launch::still_preparing(&cx.entity(), cx))
                        && let Some(words) = launcher.notice.take()
                    {
                        let words = if launcher.sequence_notice_on_command {
                            format!("Launch sequence (unused agent settings) — {words}")
                        } else {
                            format!("Launch sequence — {words}")
                        };
                        crate::notices::post(
                            crate::notices::Notice::TemplateChoices(words.into()),
                            cx,
                        );
                    }
                    waiting
                }
                Prepared::Show { note, notice } => {
                    if matches!(note, Note::Banner(_)) {
                        launcher.schedule_banner_expiry(cx);
                    }
                    launcher.note = Some(note);
                    launcher.notice = notice;
                    cx.notify();
                    false
                }
            }
        })
    });
    // A launch that went out moved the launcher to waiting for its reply, and one waiting for its preview stays out of
    // sight until that answers; anything else comes back to be seen.
    if !matches!(waiting, Ok(true)) {
        launch::reveal_prepared(launcher, window, mark, cx);
    }
}

/// Read the release's model catalog for `launcher`. Explicit model IDs still work after a failed read. An exact
/// family word needs the catalog to pick a concrete ID. The failure gives its reason and a Retry so the user
/// can load the catalog again without losing the draft. Save as template can open during the read, so a
/// successful reply also updates the open panel's validation without replacing its captured fields.
///
/// Once it answers, either way, model text left waiting for it in the launcher's `window` is tried again, then the
/// template batches that waited are applied in the order they arrived, and then the launcher's
/// [`Launcher::after_reads`] runs (a quick launch's preparation), if the account has answered too ([`after_reads`]).
/// The text goes first because it is always the older choice: typing after a pick drops the waiting templates
/// ([`Launcher::model_typed`]). The queue is taken before either, so applying the text drops none of it. The callback
/// holds the launcher weakly, as `operations::send` asks. Returns whether the read was sent; it is not without a UI
/// session, or if the constant path ever failed to build.
fn read_catalog(launcher: WeakEntity<Launcher>, window: AnyWindowHandle, cx: &mut App) -> bool {
    read_model_catalog(cx, move |answer, cx| {
        let waited = launcher
            .update(cx, |launcher, cx| {
                match answer {
                    Ok(catalog) => {
                        if let Some(panel) = &launcher.save_panel {
                            panel.update(cx, |panel, _| panel.set_catalog(&catalog));
                        }
                        launcher.catalog = Some(catalog);
                    }
                    Err(error) => launcher.catalog_error = Some(error),
                }
                // The new model rows affect preselection. An explicit keyboard target in the model list follows its
                // row, since the model field keeps it by what the row stands for, not by position.
                cx.notify();
                launcher.save_wait_over();
                // Even a refused batch releases the setup buttons. Do not accept a press
                // that began while the model list still held them.
                if !launcher.waiting_batches.is_empty()
                    && let Some(inline) = launcher.hook_inline(cx)
                {
                    inline.wait_for_frame(cx);
                }
                std::mem::take(&mut launcher.waiting_batches)
            })
            .unwrap_or_default();
        let _ = cx.update_window(window, |_, window, cx| {
            let _ = launcher.update(cx, |launcher, cx| {
                launcher.retry_typed_model(RetryAfter::CatalogAnswer, window, cx)
            });
        });
        for (window, batch, chosen) in waited {
            let _ = cx.update_window(window, |_, window, cx| {
                let _ = launcher.update(cx, |launcher, cx| {
                    launcher.apply_now(batch, chosen, RetryAfter::CatalogAnswer, window, cx)
                });
            });
        }
        if let Some(launcher) = launcher.upgrade() {
            after_reads(launcher, cx);
        }
    })
}

/// Run `launcher`'s [`Launcher::after_reads`] (a quick launch's second half) once both its reads have answered, the
/// model catalog and the Tensorlake account, each either way. Called as each one answers, so whichever comes last runs
/// it, once: it is taken as it runs.
pub(super) fn after_reads(launcher: Entity<Launcher>, cx: &mut App) {
    let after = launcher.update(cx, |launcher, _| {
        let answered = (launcher.catalog.is_some() || launcher.catalog_error.is_some())
            && !matches!(launcher.account, Account::Reading);
        if answered {
            launcher.after_reads.take()
        } else {
            None
        }
    });
    if let Some(after) = after {
        after(launcher, cx);
    }
}

/// What a launcher prepared out of sight does once its reads have answered ([`Launcher::after_reads`]).
type AfterReads = Box<dyn FnOnce(Entity<Launcher>, &mut App)>;

/// One template batch for [`Launcher::apply_batch`]: the edits it makes to the draft against the catalog, reading the
/// store through the `App` it is given, and what it leaves the launcher saying (the notice under the agent choices and
/// a note, [`BatchApplied`]), or the refusal to show instead.
type Batch = Box<dyn FnOnce(&mut LaunchDraft, Catalog<'_>, &App) -> BatchResult>;

/// What a [`Batch`] did: what it leaves the launcher saying ([`BatchApplied`]), or its refusal.
type BatchResult = Result<BatchApplied, HostSentence>;

/// What an applied [`Batch`] leaves the launcher saying: the agent choices' notice (`Some(None)` clears it, `None`
/// leaves it), and a note to show once it has applied, if any (a quick switcher pick's needs-more-choices banner), in
/// place of whatever the edit would otherwise have cleared.
pub(crate) struct BatchApplied {
    pub(crate) notice: Option<Option<String>>,
    pub(crate) note: Option<Note>,
    /// The last template in the successful batch, which the command pane marks as the form's source.
    pub(crate) template: Option<String>,
    /// Whether the batch switched the agent type, which takes an earlier escalation banner away
    /// (`view::escalation`).
    pub(crate) switched_agent: bool,
    /// The permission escalation the whole batch made, if any: the banner it puts up.
    pub(crate) escalation: Option<super::draft::Escalation>,
    /// Whether the batch set the folder, even to the text it already held: the folder list then stops filtering by it.
    pub(crate) folder_set: bool,
    /// Whether the batch chose the model, a harness default included, which replaces text the user left in the model
    /// field (`view::model_field`).
    pub(crate) model_set: bool,
}

/// What the user saw about the source and agreed to stop or lose. A create has no source.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct SourceConsent {
    /// An answer kept across a read, write or host wake belongs to one agent.
    agent_revision: u64,
    stop_working: bool,
    delete: Option<DeleteGuard>,
    /// A conversation can become resumable without changing `NothingAlive`. Launch and the inline answers
    /// must wait for the frame that shows the new warning even then.
    shows_replace_warning: bool,
    /// A draft or recovery copy can add a warning without changing the Delete guard.
    /// Keep it in the frame and through a wait. Only the app knows about these copies.
    loses_draft: bool,
}

/// The failed run an open YOLO or hook-setup question of Replace with may delete (R-2PHC8, R-6DWQA).
///
/// The warning beside the question is the same sentence for every failed direct agent. A source that restarts and fails
/// again while the question is open therefore looks unchanged, and a consent that followed it would let the answer kill
/// a run the user never knew about. Keep the first run seen, including across a spell in which the source works again.
/// The helm refuses the answer if that run is no longer the current one, and the next press starts from the live
/// warning.
///
/// For the same agent, the other warnings stay live. They follow a source that now runs or
/// has ended, whether tabs were shown open, and whether replacing it loses a draft.
/// Pin the consent before both the answer and the launch snapshot beside
/// it are built from it, since the permanent YOLO answer compares the two later.
#[derive(Default)]
struct FailedRunPin(Option<FailedRun>);

impl FailedRunPin {
    /// `source` with its failed run replaced by the one held, holding this one if none is held yet.
    fn apply(&mut self, source: SourceConsent) -> SourceConsent {
        let Some(DeleteGuard::FailedRun {
            run,
            refuse_if_tabs_open,
        }) = source.delete
        else {
            return source;
        };
        SourceConsent {
            delete: Some(DeleteGuard::FailedRun {
                run: *self.0.get_or_insert(run),
                refuse_if_tabs_open,
            }),
            ..source
        }
    }
}

/// The source permission this frame offers, with whether its action was available, whether it wakes the host first,
/// and which launch revision it showed. Only Replace with and Restart with have one. A press there ends the source's
/// current run and chooses what follows it. The warning alone can't tell a refused action from a ready one, a launch
/// on a connected host from one that starts a suspended host and its charges, or a launch before a template, tab
/// switch, permission increase or Claude folder resolution from the one after it (R-XRNS6).
#[derive(Clone, Copy, PartialEq)]
struct SourceAction {
    consent: SourceConsent,
    available: bool,
    /// [`Launcher::press_wakes`] as the frame was drawn.
    wakes: bool,
    launch_revision: u64,
}

/// A phase alone cannot authorize waking a replacement installation at the same address.
type WakeTarget = (Install, &'static str);

/// The automatic folder New or Clone offers for an installation, with its history state and wake eligibility.
/// An unread history reply can make Launch available without changing the displayed `~`.
type DefaultFolderTarget = (Install, String, FolderDefault, bool);

/// An answer to the YOLO question. Consent, which the guarded answer does not give, follows its original target. For a
/// checkout, the first dispatch establishes the exact connected destination all three answers can use.
struct YoloAnswer {
    consent: Option<YoloTarget>,
    checkout: Option<YoloCheckout>,
}

/// A connected retry must use this path. A wake started by a frame that showed the wake notice can obtain its own
/// allocation after connecting.
struct YoloCheckout {
    path: String,
    shown_wake: bool,
}

/// The open launcher. See the module docs.
pub(crate) struct Launcher {
    pub(super) draft: LaunchDraft,
    /// This launcher's own entity, to tell its launch in the slot from another's (`launch::another_busy`).
    id: EntityId,
    source_frame: ActionFrame<SourceAction>,
    /// The draft owns the wire id. The revision makes its transitions visible even
    /// to an old press whose warning and launch settings are still identical.
    agent_revision: u64,
    agent_changed: bool,
    /// Advance on template and recent fills, tab switches and agent picks that raise permissions.
    /// A changed Claude folder preview and the first resolution in Replace with also need a fresh frame.
    /// Even if two edits end at the same settings, a press that predates the last one can't launch them.
    launch_revision: u64,
    /// The [`Self::launch_revision`] each frame showed.
    launch_frame: ActionFrame<u64>,
    /// New and Clone need the installation shown asleep. Restart with and Replace with have
    /// no wake target here. The flag tracks whether the click wakes the host, and the source
    /// records what it can stop, delete or lose, including a draft (R-G9KB0, R-XRNS6,
    /// R-6S5D7, R-2PHC8). A change to either requires a fresh click.
    /// A new failed run can change that permission without changing the warning's words.
    /// Availability stays in `source_frame` because mouse-down itself can make the action
    /// available by applying a typed model.
    wake_frame: ActionFrame<Option<WakeTarget>, (bool, SourceConsent)>,
    /// A keyboard event can redraw the launcher and recover focus from a removed chip before the user sees the
    /// new focus. An Enter in that gap cannot authorize a launch from the unseen frame.
    custom_chips_frame: ActionFrame<Vec<String>>,
    default_folder_frame: ActionFrame<DefaultFolderTarget>,
    /// Whether [`Note::TemplateDropped`]'s line has been on screen. One Enter can both edit the draft and launch it, and
    /// launching hides the launcher, so without this the user would never see that their template is gone.
    template_dropped_frame: ActionFrame<()>,
    /// The setup changed while a launch waited for its checkout folder or the setup setting. Keep [`LAUNCH_CANCELED`]
    /// until the next press of Launch or a template. This lives apart from [`Self::note`] because applying a template
    /// can itself cancel the launch, and its banner must leave the line visible.
    launch_canceled: bool,
    /// The store, read while drawing for the hosts, the source session and the preferences.
    store: Entity<HelmStore>,
    /// The model catalog once read; `None` until then, or after a failed read.
    catalog: Option<Vec<LaunchCatalogModel>>,
    /// Why the last catalog read failed, until a retry starts.
    catalog_error: Option<HostText>,
    /// The Tensorlake account as read when the launcher opened (`placement::read_account`), the launcher's one copy.
    /// Closing Settings reads it again, which can lift a missing prerequisite but never grant the opening's skip
    /// (`placement::reread_account`).
    account: Account,
    /// Snapshot builds offered in New sandbox (`recipe_build`).
    recipe_builds: recipe_build::RecipeBuilds,
    /// The setup line's button (`placement`), where closing Settings returns if it held focus.
    open_setup: gpui::FocusHandle,
    /// The refusal alert's button. Closing Settings returns there if it had focus and the refusal still has a link.
    open_fix: gpui::FocusHandle,
    /// Keep the last sighting of each button while covered, since an import can
    /// temporarily hide a refusal before the change that resolves it arrives. Only render advances these, so a
    /// push and a saving close before the next frame both see the button that could have held focus.
    drawn_setup: bool,
    drawn_empty_recipes: bool,
    drawn_fix: bool,
    /// The container host whose Keep sessions running button could still hold focus (R-8A4M7).
    lingering_drawn: Option<i64>,
    /// A push took the button away. Until the next uncovered frame, a template can still
    /// switch tabs and leave the covering dialog pointing at the old tab's control.
    lingering_gone: bool,
    /// Track just the warning. A push can retire it in the same frame that a template removes
    /// the adjacent host selector, which still belongs to the template's search recovery.
    lingering_region: gpui::FocusHandle,
    /// Safe places for Enter on the two tabs when that button goes away.
    more_options_focus: gpui::FocusHandle,
    save_template_focus: gpui::FocusHandle,
    /// A push before the first frame of a template batch competes with the batch's own focus preference.
    template_awaits_draw: bool,
    /// What the last agent-choice edit cleared or refused, said under the agent choices until the next one.
    notice: Option<String>,
    /// Show the live refusal beside the main action after a press, including a stale permanent YOLO answer.
    /// An edit clears it. When a press left a confirmation waiting for another launch, that launch ending
    /// clears it too, so the alert doesn't pick up an unrelated refusal.
    pressed: bool,
    /// Previous observation for detecting when answers become available again. A press checks the live slot.
    another_was_busy: bool,
    _launch_slot: Subscription,
    /// A change to the source's draft can change Replace with's warning without a new listing or an edit to the form.
    _source_draft: Subscription,
    /// The helm's last refusal. Editing or retrying clears it unless the registration is still missing.
    /// The draft can't change which custom agent a restart needs.
    refused: Option<launch::RefusedLaunch>,
    /// What the folder check was about when the last launch went out: the folder, the host and the connection a refusal
    /// of that launch speaks of. The refusal marks the folder only while the form still names the same three
    /// (`folder_check`). `None` when there was no folder to check then, which marks nothing.
    launched_folder: Option<folder_check::CheckKey>,
    pub(super) folder: TextInputState,
    pub(super) name: TextInputState,
    pub(super) conversation: TextInputState,
    /// Explicit expansion is retained across redraws and tabs. A field requiring attention also sets this bit so
    /// correcting that field leaves its editor and focus in place.
    more_options_open: bool,
    /// Setup help belongs to this window. It never becomes part of a saved launch or a template.
    claude_setup_open: bool,
    pub(super) wrapper: TextInputState,
    pub(super) prompt: TextInputState,
    /// The Custom permission flags, as typed.
    pub(super) flags: TextInputState,
    /// The model field's text: the chosen model while closed, what is typed while its list is open.
    pub(super) model_input: TextInputState,
    /// The model and effort of a registered integration are literal flags with no model catalog.
    custom_model: TextInputState,
    custom_effort: TextInputState,
    /// Restart with's stored commands, locked until cleared independently of the draft's text edits.
    opened: shown_text::Opened,
    /// The model field's list and what the user is doing in it.
    model_field: model_field::ModelField,
    /// Only the control focused when the window went inactive can get a matching return.
    window_left: Option<ListControl>,
    /// A press outside the model field can apply its text and dismiss a question. Keep the footer
    /// at least as tall until release so Launch stays under the pointer.
    footer_height: Rc<Cell<gpui::Pixels>>,
    /// Reveal the warning once per wording change, even when the change grants no new permission.
    /// Clear this on leaving the question so its next opening gets a fresh reveal.
    pinned_warning: Option<String>,
    /// Each refused press beside a waiting question reveals its reason once. Further draws must let
    /// the user scroll back to Cancel even while the alert stays up.
    reveal_wait: bool,
    /// The composer search box's text: what the user is searching for, emptied when they take a row.
    pub(super) search: TextInputState,
    /// The search box's open results, highlight and last refusal (`search`).
    search_box: search::SearchBox,
    /// A side-column pick fills the draft without narrowing the user's remaining choices.
    recent_pin: Option<recents::PinnedRecentFilter>,
    /// The host picker's list, highlight and typeahead.
    host_picker: host_picker::HostPicker,
    /// The folder check: what was last asked about the folder and what the answer found (`folder_check`).
    folder_check: folder_check::FolderCheck,
    /// The folder field's dropdown of recent folders and resets (`folder_list`).
    folder_list: folder_list::FolderList,
    /// The chosen host's launch history, which the folder list and the recent setups offer again (`history`).
    history: history::LaunchHistory,
    /// The managed-checkout destination's fields, suggestions and preview (`checkout`).
    checkout: checkout::CheckoutState,
    /// The host button's focus handle; leaving it closes the host list.
    pub(super) host_focus: gpui::FocusHandle,
    /// The Command tab's command line and resume command fields; a stored value holding invisible characters shows
    /// spelled out there (`shown_text`).
    pub(super) command: TextInputState,
    pub(super) resume: TextInputState,
    /// Cancel's focus handle, where Restart with starts.
    pub(super) cancel_focus: gpui::FocusHandle,
    /// Return from an approval card without giving Enter to the command field or to Launch.
    card_return: gpui::FocusHandle,
    /// Free-form model and effort have no spelling history. Keep their opening values so a
    /// prefilled Clone or Restart with can still return to Cancel before the user edits them.
    opening_model: Option<String>,
    opening_effort: String,
    /// The same words typed for another registration are a new edit. Built-in
    /// agents sharing a catalog can carry a prefilled ID across unchanged.
    opening_owner: (Option<LaunchHarness>, Option<String>),
    layer: Option<LayerId>,
    /// The YOLO question for a launch the helm refused because its host asks first, from the refusal until it is
    /// answered or the draft changes (`yolo_question`).
    yolo: Option<yolo_question::YoloState>,
    /// A launch question can come back behind a notice, including from an unseen quick launch. Consume it
    /// on the first opening so that Cancel and a new press can never reuse an old answer.
    pub(super) pending_goal: Option<Box<(launch::Submission, farhelm_proto::ResumeGoalInspection)>>,
    /// The permanent answers' host writes still waiting for their reply. Kept apart from `yolo`, which an edit clears,
    /// so the launcher holds still until every write it started has said whether the host's setting changed
    /// (`yolo_question`, "The hold outlives the question").
    pub(in crate::launcher) yolo_writes_in_flight: usize,
    /// A host setting can outlive the launch that prompted it. Keep the result beside any later question
    /// or refusal until the draft changes or a launch goes out (R-Y0FQK).
    yolo_setting_result: Option<(Box<LaunchDraft>, yolo_question::YoloSettingResult)>,
    /// A settings read or question for the agent picked in this launcher. Templates have their own launch path.
    hook_question: Option<hook_question::HookQuestion>,
    /// Replacing the source closes the question even during a save. The
    /// preferences write still holds the form until its outcome is known.
    retired_hook_save: bool,
    /// A successful setup save with no continuation. The flag distinguishes a changed launch from one that
    /// stayed blocked. Keep this apart from `note` so a template refusal cannot erase the save acknowledgment.
    hook_setup_saved: Option<bool>,
    /// An unanswered offer to recheck when its tab restores the same agent. Agent and Command each own their pick.
    hook_offer_on_return: [Option<crate::hook_setup::HookAgent>; 2],
    hook_pick: u64,
    /// "Create a sandbox for this session?", from the press that needs it until it is answered or the draft changes
    /// (`sandbox_question`).
    sandbox: Option<sandbox_question::SandboxState>,
    /// The first billed submission spends the opening skip even if the user answered a question.
    /// A proposal refresh cannot re-enable skipping on retry (`sandbox_question`).
    sandbox_skip_spent: bool,
    /// Set while this launcher is a quick launch's that has never been drawn ([`prepare_unseen`]), and cleared for good
    /// the first time it is ([`show`]). The success path reads it to hand the new session to naming (R-PRE6K: only
    /// "When New was never shown"; `launch::settle`).
    pub(super) quick_launch_unseen: bool,
    /// Only a hidden draft supplied with a pending folder default captures the session at the press. Opening another
    /// session while it waits must not move the launch. A direct template launch never takes that snapshot (R-P2NN2).
    pressed_beside: Option<SessionRow>,
    /// A quick launch prepared out of sight that waits for the chosen host's history to settle New's folder default
    /// ([`Launcher::start_or_wait_for_folder`]), with the mark it started from and its window; it goes on when the
    /// history answers.
    folder_wait: Option<(Mark, AnyWindowHandle)>,
    /// The permission-escalation banner while it shows (`escalation`): its own state, which edits other than an agent
    /// switch leave alone, unlike [`Self::note`].
    escalation: Option<escalation::EscalationBanner>,
    /// Unseen sequences carry the comparison and Undo draft without
    /// starting the banner's timer or arming a launch.
    pending_escalation: Option<super::draft::Escalation>,
    /// Ordinary notices belong to Agent. The first view of a sequence
    /// ending on Command must also show what it dropped along the way.
    sequence_notice_on_command: bool,
    /// How many escalation banners this launcher has shown, so each new one's motion plays afresh.
    escalation_generation: u64,
    /// Browse's last request and answer (`browse`).
    browse: browse::Browse,
    /// What the launcher says for a quick launch or a template shortcut ([`Note`]), until the next edit, or for a
    /// banner until [`Launcher::banner_expiry`] if that comes first.
    note: Option<Note>,
    /// When a quick launch's banner goes on its own ([`BANNER_SHOWS_FOR`] after its templates applied). Dropped with
    /// the launcher; an edit that takes the banner away first leaves it to find nothing to clear.
    banner_expiry: Option<ticker::Deadline>,
    /// Template batches that arrived while the catalog read was out, with the window each was pressed in and the mark
    /// taken as it was pressed, applied in order once it answers ([`Launcher::apply_batch`]). A plain queue, with no
    /// fence: the read answers once, and a reset drops the launcher with it. While it holds anything, Launch and Save
    /// as template are refused ([`Launcher::refusal`], R-4VP47), so nothing is sent or saved without a template the
    /// user picked, and a launch that is out never has a batch waiting to edit its draft. The user's own edit empties it
    /// ([`Launcher::drop_waiting_templates`]).
    waiting_batches: Vec<(AnyWindowHandle, Batch, Mark)>,
    /// The draft as it stood when the last waiting batch was picked. [`Launcher::changed`] also runs for a press on the
    /// choice already shown, and only by comparing can it tell that nothing changed and the templates may stay.
    draft_at_pick: Option<Box<LaunchDraft>>,
    /// A quick launch's second half, set by [`prepare_unseen`] and run once both reads have answered ([`after_reads`],
    /// `prepared`): kept here rather than in a callback so the launch slot stays the hidden launcher's only owner.
    pub(super) after_reads: Option<AfterReads>,
    /// The Save as template panel, while it is open (`crate::templates::save_panel`): drawn at the end of the body,
    /// and holding the launcher's Launch, and while it saves, its Cancel, Close and Escape too.
    save_panel: Option<Entity<SavePanel>>,
    /// Why Save as template did not open (a wrapper prefix that does not parse, a retired container choice), said as a
    /// plain line in the notices region, not as a refused launch (R-EZ7S8: an error that is not a refused launch, such
    /// as "Save as template" refusing a wrapper, keeps the plain line), until the draft changes.
    save_refusal: Option<String>,
    /// Tracks the editors' read-only state. Admission itself always checks the live question.
    setup_inputs_held: bool,
    _fields: Vec<Subscription>,
}

/// Which text field an event came from.
#[derive(Clone, Copy)]
enum Input {
    Folder,
    Name,
    Conversation,
    Wrapper,
    Prompt,
    Flags,
    Command,
    Resume,
}

/// GPUI reports switching apps as a blur and a focus. Those events alone must leave the list untouched
/// (R-BFTM7, R-9TKH5, R-NE0C2, R-D5KC3, R-A5CD9). Keep the control's identity only, so updates while
/// away can still invalidate a choice.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ListControl {
    Model,
    Search,
    Folder,
    Host,
    Repository,
}

impl Launcher {
    /// GPUI drops redraw requests during the focus phase. Defer list changes until just after it,
    /// when the new state can show at once.
    fn watch_list(
        control: ListControl,
        handle: &gpui::FocusHandle,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> [Subscription; 2] {
        let focus = cx.on_focus(handle, window, move |launcher, window, cx| {
            if launcher.window_left == Some(control) {
                launcher.window_left = None;
                return;
            }
            cx.defer_in(window, move |launcher, window, cx| match control {
                ListControl::Model => launcher.model_focused(window, cx),
                ListControl::Folder => launcher.folder_focused(window, cx),
                ListControl::Repository => launcher.open_repository_list(window, cx),
                ListControl::Search | ListControl::Host => {}
            });
        });
        let blur = cx.on_blur(handle, window, move |launcher, window, cx| {
            if window.is_window_active() {
                launcher.leave_list(control, window, cx);
            } else {
                launcher.window_left = Some(control);
            }
        });
        [focus, blur]
    }

    /// Returning directly to a different control delivers no second blur. A click may already have
    /// settled typed text, but a programmatic move gives us only the active frame to notice it.
    fn follow_list_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(control) = self.window_left else {
            return;
        };
        if !window.is_window_active() {
            return;
        }
        let handle = match control {
            ListControl::Model => self.model_input.focus_handle(cx),
            ListControl::Search => self.search.focus_handle(cx),
            ListControl::Folder => self.folder.focus_handle(cx),
            ListControl::Host => self.host_focus.clone(),
            ListControl::Repository => self.checkout.repository.focus_handle(cx),
        };
        if !handle.is_focused(window) {
            self.window_left = None;
            self.leave_list(control, window, cx);
        }
    }

    /// Both draw and focus callbacks must settle edits after the frame so the footer redraws too (R-6A4K7).
    fn leave_list(&mut self, control: ListControl, window: &mut Window, cx: &mut Context<Self>) {
        cx.defer_in(window, move |launcher, window, cx| {
            match control {
                ListControl::Model => launcher.model_blurred(window, cx),
                ListControl::Search => launcher.close_search(window, cx),
                ListControl::Folder => launcher.folder_blurred(window, cx),
                ListControl::Host => launcher.close_host_list(window, cx),
                ListControl::Repository => launcher.checkout.list.close(window, cx),
            }
            cx.notify();
        });
    }

    fn new(
        draft: LaunchDraft,
        store: &Entity<HelmStore>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let field = |text: &str, window: &mut Window, cx: &mut Context<Self>| {
            let state = TextInputState::new(window, cx);
            state.set_text(text.to_owned(), window, cx);
            state
        };
        let opened = shown_text::Opened::of(&draft);
        let folder = TextInputState::new(window, cx);
        let name = TextInputState::new(window, cx);
        let conversation = TextInputState::new(window, cx);
        // The mode never changes while the launcher is open, so neither does this placeholder.
        conversation.set_placeholder(
            if draft.requires_conversation() {
                "Required for this restart"
            } else {
                "Optional, this start only"
            },
            window,
            cx,
        );
        let wrapper = TextInputState::new(window, cx);
        wrapper.set_placeholder("with-endpoint --profile work --", window, cx);
        let prompt = TextInputState::new_growing(PROMPT_ROWS, window, cx);
        prompt.set_placeholder(prompt_placeholder(draft.agent.harness), window, cx);
        let flags = TextInputState::new(window, cx);
        let command = TextInputState::new(window, cx);
        let resume = TextInputState::new(window, cx);
        // The model field is not a plain text edit: what is typed filters its list, and Enter, focus and blur drive it
        // (`model_field`), so it has its own subscriptions.
        let model_input = field(&model_field::model_display(&draft), window, cx);
        // What the draft holds stays in view while the field is empty for typing.
        model_input.set_placeholder(model_field::model_display(&draft), window, cx);
        let custom_model = field(draft.agent.model.as_deref().unwrap_or_default(), window, cx);
        let custom_effort = field(&draft.agent.custom_effort, window, cx);
        custom_model.set_placeholder("Agent default", window, cx);
        custom_effort.set_placeholder("Agent default", window, cx);
        // The search box is not a plain text edit either: what is typed is a query, and Enter takes a row (`search`).
        let search = TextInputState::new(window, cx);
        search.set_placeholder(
            format!(
                "{}: {}",
                search::command_title(&draft.mode),
                search::command_words(&draft.mode, draft.tab, false).placeholder
            ),
            window,
            cx,
        );
        let search_events = search.subscribe(
            window,
            cx,
            |launcher: &mut Self, event, window, cx| match event {
                TextInputEvent::Changed => launcher.search_typed(window, cx),
                TextInputEvent::Submitted { held } => launcher.search_enter(held, window, cx),
            },
        );
        let model_events = model_input.subscribe(
            window,
            cx,
            |launcher: &mut Self, event, window, cx| match event {
                TextInputEvent::Changed => launcher.model_typed(window, cx),
                TextInputEvent::Submitted { held: false } => launcher.model_enter(window, cx),
                // A held Enter applies nothing: the old launcher's model field ignored an auto-repeated Enter, so a key
                // held down from an earlier control cannot pick a row or a typed id on its own.
                TextInputEvent::Submitted { held: true } => launcher.keep_chosen_model(window, cx),
            },
        );
        let host_focus = cx.focus_handle().tab_stop(true);
        let mut fields: Vec<Subscription> = [
            (&folder, Input::Folder),
            (&name, Input::Name),
            (&conversation, Input::Conversation),
            (&wrapper, Input::Wrapper),
            (&prompt, Input::Prompt),
            (&flags, Input::Flags),
            (&command, Input::Command),
            (&resume, Input::Resume),
        ]
        .into_iter()
        .map(|(state, which)| {
            // Install the raw baseline even for an empty field, before the first paste can arrive.
            which
                .present(&draft, &opened)
                .sync(state, false, window, cx);
            let input = state.clone();
            state.subscribe(window, cx, move |launcher: &mut Self, event, window, cx| {
                match event {
                    TextInputEvent::Changed => {
                        if matches!(which, Input::Folder) {
                            // A direct edit cancels the read even if it restores the same path.
                            // Holding the editor read-only would erase the user's paste history.
                            launcher.browse.forget_pending();
                            launcher.folder_typed(window, cx);
                        }
                        let (raw, edited) = input.spelled_edit(window, cx);
                        launcher.edited(which, raw, edited, cx);
                        launcher.sync_fields(window, cx);
                    }
                    // R-9RDJC: "A held Enter never launches". A single-line field reports Submitted on every
                    // auto-repeat of Enter, and its `held` says which (buttons, the choices and the dialog's own
                    // Enter already ignore a held key). In the folder field, Enter on a row an arrow highlighted takes
                    // that row instead of launching (`folder_list`).
                    TextInputEvent::Submitted { held } => {
                        if held {
                            return;
                        }
                        if matches!(which, Input::Folder) && launcher.folder_enter(window, cx) {
                            return;
                        }
                        launcher.press(window, cx);
                    }
                }
            })
        })
        .collect();
        for (input, is_model) in [(&custom_model, true), (&custom_effort, false)] {
            let text = input.clone();
            fields.push(input.subscribe(
                window,
                cx,
                move |launcher: &mut Self, event, window, cx| {
                    match event {
                        TextInputEvent::Changed
                            if launcher
                                .draft
                                .agent
                                .harness
                                .is_some_and(LaunchHarness::uses_custom_catalog) =>
                        {
                            let value = text.text(cx).to_string();
                            if is_model {
                                launcher.draft.agent.model = (!value.is_empty()).then_some(value);
                                launcher.draft.agent.model_owner = launcher.draft.agent.harness;
                            } else {
                                launcher.draft.agent.custom_effort = value;
                            }
                            launcher.changed(cx);
                        }
                        TextInputEvent::Submitted { held: false } => launcher.press(window, cx),
                        _ => {}
                    }
                },
            ));
        }
        fields.extend([model_events, search_events]);
        for (control, handle) in [
            (ListControl::Model, model_input.focus_handle(cx)),
            (ListControl::Host, host_focus.clone()),
            (ListControl::Search, search.focus_handle(cx)),
            (ListControl::Folder, folder.focus_handle(cx)),
        ] {
            fields.extend(Self::watch_list(control, &handle, window, cx));
        }
        let repository = draft
            .checkout
            .as_ref()
            .map(|checkout| checkout.field_text())
            .unwrap_or_default();
        let checkout = checkout::CheckoutState::new(&repository, window, cx);
        Launcher {
            opening_model: draft.agent.model.clone(),
            opening_effort: draft.agent.custom_effort.clone(),
            opening_owner: (
                draft.agent.harness.map(LaunchHarness::model_catalog),
                draft.agent.custom_agent.clone(),
            ),
            card_return: cx.focus_handle(),
            draft,
            id: cx.entity_id(),
            store: store.clone(),
            catalog: None,
            catalog_error: None,
            notice: None,
            pressed: false,
            another_was_busy: launch::another_busy(cx.entity_id(), cx),
            _launch_slot: launch::observe_slot(cx, Self::follow_launch),
            _source_draft: cx.observe_global::<crate::drafts::PromptDrafts>(|launcher, cx| {
                if matches!(&launcher.draft.mode, Mode::ReplaceWith { .. }) {
                    cx.notify();
                }
            }),
            source_frame: ActionFrame::default(),
            agent_revision: 0,
            agent_changed: false,
            launch_revision: 0,
            launch_frame: ActionFrame::default(),
            wake_frame: ActionFrame::default(),
            default_folder_frame: ActionFrame::default(),
            template_dropped_frame: ActionFrame::default(),
            launch_canceled: false,
            custom_chips_frame: ActionFrame::default(),
            refused: None,
            launched_folder: None,
            folder,
            name,
            conversation,
            more_options_open: false,
            claude_setup_open: false,
            wrapper,
            prompt,
            flags,
            model_input,
            custom_model,
            custom_effort,
            opened,
            model_field: model_field::ModelField::default(),
            window_left: None,
            footer_height: Rc::default(),
            pinned_warning: None,
            reveal_wait: false,
            search,
            search_box: search::SearchBox::default(),
            recent_pin: None,
            host_picker: host_picker::HostPicker::default(),
            folder_check: folder_check::FolderCheck::default(),
            folder_list: folder_list::FolderList::default(),
            history: history::LaunchHistory::default(),
            checkout,
            host_focus,
            command,
            resume,
            cancel_focus: cx.focus_handle().tab_stop(true),
            layer: None,
            yolo: None,
            pending_goal: None,
            yolo_writes_in_flight: 0,
            yolo_setting_result: None,
            hook_question: None,
            retired_hook_save: false,
            hook_setup_saved: None,
            hook_offer_on_return: [None; 2],
            hook_pick: 0,
            sandbox: None,
            sandbox_skip_spent: false,
            quick_launch_unseen: false,
            pressed_beside: None,
            escalation: None,
            pending_escalation: None,
            sequence_notice_on_command: false,
            escalation_generation: 0,
            browse: browse::Browse::new(cx),
            folder_wait: None,
            note: None,
            banner_expiry: None,
            waiting_batches: Vec::new(),
            draft_at_pick: None,
            after_reads: None,
            account: Account::Reading,
            recipe_builds: recipe_build::RecipeBuilds::new(window, cx),
            open_setup: cx.focus_handle().tab_stop(true),
            open_fix: cx.focus_handle().tab_stop(true),
            drawn_setup: false,
            drawn_empty_recipes: false,
            drawn_fix: false,
            lingering_drawn: None,
            lingering_gone: false,
            lingering_region: cx.focus_handle(),
            more_options_focus: cx.focus_handle().tab_stop(true),
            save_template_focus: cx.focus_handle().tab_stop(true),
            template_awaits_draw: false,
            save_panel: None,
            save_refusal: None,
            setup_inputs_held: false,
            _fields: fields,
        }
    }

    /// Where focus starts: Cancel in Restart with, the search box otherwise, a managed checkout's included (R-E3V4R:
    /// New, Clone and Replace with open in the command field, "Restart with on Cancel").
    fn start_focus(&self, cx: &App) -> gpui::FocusHandle {
        match self.draft.mode {
            Mode::RestartWith(_) => self.cancel_focus.clone(),
            Mode::New | Mode::Clone { .. } | Mode::ReplaceWith { .. } => {
                self.search.focus_handle(cx)
            }
        }
    }

    /// Draft setters also serve picks, Clear and template replay, so they treat the value as loaded. Only
    /// the input owns a continuing edit, including Undo back to the untouched value with Redo still available.
    fn edited(&mut self, which: Input, text: String, edited: bool, cx: &mut Context<Self>) {
        let origin = if edited {
            TextOrigin::Edited
        } else {
            TextOrigin::Undone
        };
        match which {
            Input::Folder => {
                self.draft.edit_folder(text);
                self.draft.origins.folder = origin;
            }
            Input::Name => {
                self.draft.edit_name(text);
                self.draft.origins.name = origin;
            }
            Input::Conversation => {
                self.draft.edit_conversation(text);
                self.draft.origins.conversation = origin;
            }
            Input::Wrapper => {
                self.draft.edit_wrapper(text);
                self.draft.origins.wrapper = origin;
            }
            Input::Prompt => {
                self.draft.edit_prompt(text);
                self.draft.origins.prompt = origin;
            }
            Input::Flags => {
                self.draft.edit_permission_flags(text);
                self.draft.origins.flags = origin;
            }
            Input::Command => {
                self.draft.edit_command(text);
                self.draft.origins.command = origin;
            }
            Input::Resume => {
                self.draft.edit_command_resume(text);
                self.draft.origins.resume = origin;
            }
        }
        // Replacing a selection with the same text is still an edit (R-4VP47). Only a repeated
        // choice can use the snapshot in changed to keep a waiting template.
        self.draft_at_pick = None;
        self.changed(cx);
    }

    /// Every edit ends here. Retire the answers and warnings that belonged to the previous draft.
    fn changed(&mut self, cx: &mut Context<Self>) {
        self.invalidate_recent_filter();
        self.sequence_notice_on_command = false;
        self.pressed = false;
        self.forget_draft_refusal();
        // A choice press can leave the draft unchanged. The preview owns the pending
        // question, but the saved setting can outlive that preview.
        self.cancel_changed_checkout_launch(cx);
        if !self.checking_setting() {
            self.yolo = None;
        }
        if self
            .yolo_setting_result
            .as_ref()
            .is_some_and(|(draft, _)| !draft.same_choices(&self.draft))
        {
            self.yolo_setting_result = None;
        }
        // A sandbox question also belongs to the draft at its press.
        self.sandbox = None;
        // Before the question goes: with a new agent it takes the waiting press with it, and the user must hear of that.
        self.cancel_changed_press();
        self.retire_hook_answer(cx);
        self.hook_setup_saved = None;
        let repeated = self
            .draft_at_pick
            .as_deref()
            .is_some_and(|draft| draft.same_choices(&self.draft));
        if !repeated {
            self.drop_waiting_templates(cx);
        }
        // A quick launch's banner or refusal speaks of the draft as it opened, a shortcut's refusal of the press before.
        // That a template was dropped is news of this edit or a recent one, and has to be read.
        if self.note != Some(Note::TemplateDropped)
            && !(self.yolo_setting_result.is_some()
                && matches!(self.note, Some(Note::WakeRefusal(_))))
        {
            self.note = None;
        }
        self.save_refusal = None;
        cx.notify();
    }

    /// The user changed the setup, so drop every template still waiting for the model list, and say so. Applied later,
    /// they would overwrite the user's newer choice. All of them go: a later template was picked on top of the earlier
    /// ones, so keeping some would apply a combination nobody asked for.
    ///
    /// Only for what the user did. The catalog's answer takes the queue before it touches the draft ([`read_catalog`]),
    /// so what follows from it, kept model text applied included, never drops the templates it is about to apply.
    fn drop_waiting_templates(&mut self, cx: &mut Context<Self>) {
        if self.waiting_batches.is_empty() {
            return;
        }
        self.waiting_batches.clear();
        self.save_wait_over();
        // Typed model text comes here without `changed`. A launch still waiting, for its checkout folder or for the setup
        // setting, would go out when that arrives, or be refused, and either would take the line away.
        self.cancel_checkout_launch(cx);
        self.cancel_press_during_read();
        self.note = Some(Note::TemplateDropped);
        // An earlier drop's line may have been read. This one has not.
        self.template_dropped_frame.clear();
        if let Some(state) = &self.hook_question {
            state.wait_for_frame(cx);
        }
    }

    /// Whether the launcher still has to show that a template was dropped, so a press now would launch without the user
    /// knowing (R-4VP47).
    fn template_drop_unread(&self) -> bool {
        self.note == Some(Note::TemplateDropped)
            && self
                .template_dropped_frame
                .current()
                .is_none_or(|line| line.shown().is_none())
    }

    /// Take a quick launch's banner away [`BANNER_SHOWS_FOR`] from now, unless an edit has already (R-S53ZM: "the
    /// banner goes about six seconds after application finishes, or when the user starts editing"). Called once the
    /// templates applied, so a slow catalog read does not spend the time the banner is there to be read in. A refusal
    /// note never expires: it says why nothing launched, and stays until an edit.
    fn schedule_banner_expiry(&mut self, cx: &mut Context<Self>) {
        let launcher = cx.weak_entity();
        self.banner_expiry = Some(ticker::after(BANNER_SHOWS_FOR, cx, move |cx| {
            let _ = launcher.update(cx, |launcher, cx| {
                if matches!(launcher.note, Some(Note::Banner(_))) {
                    launcher.note = None;
                    cx.notify();
                }
            });
        }));
    }

    /// Apply one batch of template edits to the draft (one shortcut press or one completed sequence: R-KP0KP, "each
    /// completed sequence is one refusal unit"; or a quick switcher pick). `edit` makes the edits through the draft's
    /// own hand-edit methods (`crate::templates::apply`), given the catalog as read and the `App` to read the store
    /// from (a batch that waited for the catalog reads it then, not at the press), and returns what the launcher says
    /// afterwards ([`BatchApplied`]), or the refusal to show instead, having changed nothing.
    ///
    /// Model text typed before the press is applied first, whatever becomes of the batch: it is the older choice, and
    /// the focus the batch leaves alone may still be in the model field, which nothing else would then resolve
    /// (R-BFTM7).
    ///
    /// An applied batch is an edit like any other: the text fields are put back in step with the draft, and the
    /// launcher says what the batch returned (its note, if any), not what it said before. A refused one changes nothing
    /// of its own but what it says. Focus stays where it is, so a press never moves the user out of the field they are
    /// in; when the edits remove the control that held focus, focus goes to the search box rather than to the focus
    /// coordinator's closest remaining control (R-ESBSE, R-VYHXV; the coordinator decides that in the frame that draws
    /// the edits, `focus::recover_in_layer_to`). A hook setup save holds off picks through presentation of
    /// any failure. Save as template keeps its captured draft. Only YOLO lets edits retire a question during
    /// its write, and that retired question no longer holds a batch back.
    ///
    /// While the catalog read is out the batch waits for it, behind any batch already waiting, since the template rules
    /// need the catalog (the old app held shortcut batches while its catalog loaded, too). An edit made meanwhile drops
    /// it ([`Launcher::drop_waiting_templates`]). The model text applied here is no such edit, not even for the batches
    /// already waiting: picking one template after another keeps them all.
    pub(crate) fn apply_batch(
        &mut self,
        edit: impl FnOnce(&mut LaunchDraft, Catalog<'_>, &App) -> BatchResult + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.hook_save_holds_form(cx)
            || self.yolo_question_in_flight(cx)
            || self.save_panel.is_some()
        {
            return;
        }
        // The user has moved on from an earlier edit's canceled launch. If this pick cancels one, it says so itself.
        self.launch_canceled = false;
        // Taken as the user acts, before any wait: a key or click while the batch waits for the catalog is the user
        // moving on, which a mark taken when the batch finally applies would not see.
        let chosen = Mark::take(cx);
        let waiting = std::mem::take(&mut self.waiting_batches);
        self.settle_typed_model(window, cx);
        self.waiting_batches = waiting;
        if self.catalog.is_none() && self.catalog_error.is_none() {
            self.waiting_batches
                .push((window.window_handle(), Box::new(edit), chosen));
            self.draft_at_pick = Some(Box::new(self.draft.clone()));
            // The user has moved on to another template, so the last one's loss is no longer the news.
            if self.note == Some(Note::TemplateDropped) {
                self.note = None;
            }
            // Launch is refused from here on (`refusal`), and nothing else redraws for a shortcut.
            cx.notify();
            return;
        }
        self.apply_now(Box::new(edit), chosen, RetryAfter::UserAction, window, cx);
    }

    /// [`Launcher::apply_batch`] with the catalog answered. `chosen` is the mark taken when the user pressed for the
    /// batch, which decides whether its focus preference still holds (R-VYHXV). `now` is what applies it, the press or
    /// the catalog's answer to one that waited, for model text that its agent type may let through.
    fn apply_now(
        &mut self,
        edit: Batch,
        chosen: Mark,
        now: RetryAfter,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // What the agent choices said before the batch, for an escalation banner's Undo to put back.
        let notice_before = self.notice.clone();
        // An open YOLO question answers for the launch a press sends. A template that leaves that launch as it was just
        // before the batch keeps the question, as the old launcher did ("while its completed request is unchanged");
        // one that changes it retires the question with every other edit (`changed`). The old launcher compared with
        // the refused request instead. Hold the live source constant across this comparison of the draft.
        let source = self.source_consent(cx);
        let asked = self
            .yolo
            .is_some()
            .then(|| self.request(false, source, cx))
            .flatten();
        let folder_before = self.draft.folder.clone();
        let container_host = |draft: &LaunchDraft| draft.target.as_ref()?.place().container_host();
        let container_before = container_host(&self.draft);
        let agent_before = (self.draft.tab, self.draft.agent.harness);
        let typed = self.typed_model_for_custom_agent(cx);
        match edit(&mut self.draft, self.catalog.as_deref(), cx) {
            Ok(BatchApplied {
                notice,
                note,
                template,
                switched_agent,
                escalation,
                folder_set,
                model_set,
            }) => {
                // A model retry can itself call changed(). Give Undo the displaced setup offers
                // while they still belong to the choices from before the whole batch.
                self.follow_escalation(switched_agent, escalation, notice_before, cx);
                // An uncounted batch would leave an older button free to send these edits.
                self.launch_revision += 1;
                self.template_awaits_draw = true;
                // Template presses still apply during a read. Retire an old destination in this same
                // update, before another batch or a reply can see it. The batch owns focus recovery.
                self.follow_browse(window, cx);
                // A hook answer can send the launch too. Withdraw it now, before a click can reach the old answer.
                // The next render offers the edited launch through the question's usual presentation check, even if
                // the destination didn't change. Restart with holds the agent type, so it can't open that question
                // today. It is covered so the modes stay alike.
                if let Some(state) = &self.hook_question {
                    state.show_launch(self, source, false, cx);
                }
                if let Some(notice) = notice {
                    self.notice = notice;
                }
                if folder_set || self.draft.folder != folder_before {
                    self.drop_folder_highlight();
                    self.folder_picked();
                }
                if model_set {
                    self.drop_typed_model(window, cx);
                } else if let Some(typed) = typed
                    && self.draft.agent.custom_agent.is_some()
                {
                    // Choosing the same custom agent by hand gives it the text too (`choose_custom_agent`). Without
                    // this the resync below would drop the text with the field it is in.
                    self.draft.choose_custom_model(&typed, None);
                }
                self.sync_fields(window, cx);
                // A new agent type, or the Agent tab coming back, can let through model text that could not be applied.
                if (self.draft.tab, self.draft.agent.harness) != agent_before {
                    self.follow_agent_choice(agent_before.1, now, window, cx);
                }
                let unchanged = asked.is_some() && asked == self.request(false, source, cx);
                let kept = if unchanged { self.yolo.take() } else { None };
                self.changed(cx);
                if self.draft.tab != agent_before.0 {
                    self.recheck_hook_on_return(chosen, window, cx);
                }
                // During a preview there is no request to compare. In that case
                // changed already kept the question if the draft stayed the same.
                if kept.is_some() {
                    self.yolo = kept;
                }
                // Even an empty template ends the comparison. Only a template
                // that supplied fields gets a source mark (R-CHJ9S).
                self.recent_pin = None;
                if let Some(name) = template {
                    self.search_box.source = Some(search::SetupSource::Template(name));
                }
                // After the edit, which takes away what the launcher was saying. A banner (a switcher pick's) goes on its
                // own after the same while as a quick launch's, counted from now, when its template has applied.
                if matches!(note, Some(Note::Banner(_))) {
                    self.schedule_banner_expiry(cx);
                }
                self.note = note;
                // When the batch removes the control holding focus, focus goes to the search box
                // (R-ESBSE, R-VYHXV). Whether it did is known once the next frame is
                // drawn, which the coordinator judges. `chosen` was taken as the user pressed
                // ([`Launcher::apply_batch`]), after the keystroke interceptor counted that press, so only a later key
                // or click, including one while the batch waited for the catalog, refuses.
                let kept_host =
                    container_before.is_some() && container_before == container_host(&self.draft);
                if self.lingering_gone
                    && self.draft.tab != agent_before.0
                    && let Some(layer) = self.layer
                    && layers::top_layer(window, cx) != Some(layer)
                {
                    // A push already took the button away while the batch waited for the catalog.
                    // The covering dialog needs the new tab's fallback even if the batch also
                    // changed hosts (R-0ECGQ).
                    layers::return_instead_to(layer, self.lingering_fallback(), window, cx);
                } else if (self.lingering_gone || kept_host)
                    && self.lingering_region.contains_focused(window, cx)
                {
                    // A batch that keeps the host can't remove its warning. One that changes
                    // hosts can, unless a push already removed the button before this batch.
                    focus::recover_in_layer_to(
                        self.lingering_fallback(),
                        &Mark::take(cx),
                        window,
                        cx,
                    );
                } else if !self.template_keeps_build_controls(window, cx) {
                    focus::recover_in_layer_to(&self.search.focus_handle(cx), &chosen, window, cx);
                }
            }
            Err(refusal) => {
                self.note = Some(Note::Refusal(refusal));
                cx.notify();
            }
        }
    }

    /// The helm refused this launcher's launch (`refused`): show why beside the main action when the launcher is next
    /// drawn.
    pub(super) fn refused(&mut self, refused: launch::RefusedLaunch, cx: &mut Context<Self>) {
        self.pressed = false;
        // A managed checkout's create the helm proves it never accepted takes a new preview (`checkout`).
        self.checkout_refused(refused.unaccepted);
        self.refresh_claude_folder(cx);
        self.refused = Some(refused);
        self.reconcile_registration(cx);
        cx.notify();
    }

    /// The plain words used for uncertain outcomes and folder errors. A duplicate ID is neither.
    pub(super) fn refusal_words(&self) -> Option<&HostText> {
        self.refused
            .as_ref()
            .filter(|refused| refused.duplicate_identity.is_none())
            .map(|refused| &refused.words)
    }

    /// These editors can have a lock of their own that outlasts a hook setup save.
    fn spelled_fields(&self) -> [(&TextInputState, Input); 8] {
        [
            (&self.folder, Input::Folder),
            (&self.name, Input::Name),
            (&self.conversation, Input::Conversation),
            (&self.wrapper, Input::Wrapper),
            (&self.prompt, Input::Prompt),
            (&self.flags, Input::Flags),
            (&self.command, Input::Command),
            (&self.resume, Input::Resume),
        ]
    }

    /// Set the editors read-only in the answer handler itself. Input methods can commit text to the
    /// previous frame's focused field without a key-down (R-52JBW). As for other saves, the editor
    /// keeps text, caret and selection but Kit forgets its local text undo history.
    fn hold_setup_inputs(&mut self, held: bool, cx: &mut App) {
        if self.setup_inputs_held == held {
            return;
        }
        self.setup_inputs_held = held;
        for (state, which) in self.spelled_fields() {
            state.set_read_only(
                held || which.present(&self.draft, &self.opened).read_only,
                cx,
            );
        }
        for state in [
            &self.search,
            &self.model_input,
            &self.custom_model,
            &self.custom_effort,
            &self.checkout.repository,
        ] {
            state.set_read_only(held, cx);
        }
        self.checkout.hold_setup_field(held, cx);
    }

    /// Put the text fields the draft can change on its own back in step with it (after Reset choices, or a template
    /// batch, which can set the name, the command and its resume command too). A pasted prefix and a loaded
    /// one can look identical while only the latter is locked. Compare the raw text and edit state too.
    ///
    /// Model text that is not applied yet is the user's, not the draft's, so it stays unless the draft's agent type no
    /// longer has that field.
    fn sync_fields(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.drop_hidden_model(window, cx);
        self.prompt
            .set_placeholder(prompt_placeholder(self.draft.agent.harness), window, cx);
        for (state, which) in self.spelled_fields() {
            which.present(&self.draft, &self.opened).sync(
                state,
                self.setup_inputs_held,
                window,
                cx,
            );
        }
        let pairs = [
            (
                &self.custom_model,
                self.draft.agent.model.clone().unwrap_or_default(),
            ),
            (&self.custom_effort, self.draft.agent.custom_effort.clone()),
            (
                &self.checkout.repository,
                self.draft
                    .checkout
                    .as_ref()
                    .map(|checkout| checkout.field_text())
                    .unwrap_or_default(),
            ),
        ];
        for (state, value) in pairs {
            if state.text(cx).as_ref() != value {
                state.set_text(value, window, cx);
            }
        }
        self.sync_model_field(window, cx);
    }

    /// The hosts as the store holds them, the catalog as read, for the draft's launch check.
    fn hosts(&self, cx: &App) -> Vec<HostView> {
        self.store
            .read(cx)
            .collections()
            .ordered::<HostView>()
            .into_iter()
            .cloned()
            .collect()
    }

    /// The draft's chosen host as the store's registry holds it now; `None` when no host is chosen or the registry no
    /// longer lists it. Every view of the chosen host (its name, connection, installation, history) reads it here.
    pub(super) fn chosen_host<'a>(&self, cx: &'a App) -> Option<&'a HostView> {
        let id = self.draft.host?;
        self.store
            .read(cx)
            .collections()
            .ordered::<HostView>()
            .into_iter()
            .find(|host| host.id == id)
    }

    /// The source session's stored launch as the store holds it now, for Restart with's check.
    fn live_launch(&self, cx: &App) -> Option<SessionLaunch> {
        let Mode::RestartWith(restart) = &self.draft.mode else {
            return None;
        };
        self.store
            .read(cx)
            .collections()
            .get::<SessionRow>(&restart.source)
            .map(|row| row.info.launch.clone())
    }

    /// Keep following the session while the form waits behind its notice. A filter
    /// can hide the row, in which case the last displayed agent remains the target.
    /// Restart with edits a particular launch, so it needs reopening. Replace with
    /// can keep the edits and take a new press after it shows the change.
    fn follow_agent(&mut self, cx: &mut Context<Self>) {
        let Some(key) = self.agent_key() else { return };
        let Some(row) = self.store.read(cx).collections().get::<SessionRow>(key) else {
            return;
        };
        if self.draft.source_agent == row.info.agent_instance {
            return;
        }
        self.draft.source_agent = row.info.agent_instance.clone();
        self.agent_revision += 1;
        self.launch_revision += 1;
        self.agent_changed = true;
        self.pending_goal = None;
        self.yolo = None;
        self.drop_waiting_launch(cx);
        self.retired_hook_save |= self.hook_write_in_flight(cx);
        self.hook_question = None;
        cx.notify();
    }

    /// Clone leaves its source alone. Only actions that can end a run need the agent guard.
    fn agent_key(&self) -> Option<&str> {
        match &self.draft.mode {
            Mode::ReplaceWith { source } => Some(source),
            Mode::RestartWith(restart) => Some(&restart.source),
            Mode::New | Mode::Clone { .. } => None,
        }
    }

    /// Close a goal or SDK question over the launcher if the displayed agent goes away.
    fn agent_subject(&self, cx: &Context<Self>) -> layers::Subject {
        let Some(key) = self.agent_key().map(str::to_owned) else {
            return layers::Subject::of(&cx.entity());
        };
        let agent = self.draft.source_agent.clone();
        layers::Subject::when(self.store.clone(), move |store, _| {
            store
                .collections()
                .get::<SessionRow>(&key)
                .is_some_and(|row| row.info.agent_instance != agent)
        })
    }

    /// The slot and store can both report a launch ending. Hold the answers once, until the user sees them
    /// enabled. Otherwise a press aimed at a disabled button could authorize a launch or a host setting (R-45WFZ).
    pub(super) fn follow_launch(&mut self, cx: &mut Context<Self>) {
        self.follow_agent(cx);
        let busy = launch::another_busy(self.id, cx);
        if busy == self.another_was_busy {
            return;
        }
        self.another_was_busy = busy;
        if !busy {
            if let Some(inline) = self.yolo_inline(cx) {
                inline.wait_for_frame(cx);
                self.pressed = false;
            } else if let Some(inline) = self.sandbox_inline(cx) {
                inline.wait_for_frame(cx);
                self.pressed = false;
            }
        }
        cx.notify();
    }

    /// A refused Launch press must explain the wait without retiring the question the notice brought back.
    fn confirmation_waiting(&self, cx: &App) -> bool {
        launch::another_busy(self.id, cx)
            && (self.yolo_inline(cx).is_some() || self.sandbox_inline(cx).is_some())
    }

    /// Why the draft cannot launch now, if it cannot. A host change in flight comes before every other reason, in every
    /// mode: the draft may be complete, and it is the window, not the draft, that is not ready. Another launch that is
    /// still pending comes next for the same reason. Only a form opened from its notice can meet that one, since
    /// nothing else opens the launcher meanwhile.
    ///
    /// A template still waiting for the model list refuses every launch (R-4VP47), before the draft's own reasons:
    /// those speak of a draft the template is about to change. The wait always ends, since a failed read applies the
    /// waiting templates too ([`read_catalog`]).
    ///
    /// Every mode also refuses while the model field holds a model not yet applied, after the place's own reasons and
    /// before the draft's others: launching then would quietly use the old model while the field shows another
    /// (R-BFTM7). A checkout's wait for its folder is one of the others, so a launch can't start waiting for that
    /// without the typed model.
    fn refusal(&self, cx: &App) -> Option<Refusal> {
        self.launch_refusal(false, cx)
    }

    /// Mouse-down can settle a typed model before the click runs. For that press alone,
    /// check what would prevent reaching the model choice, including a busy session or
    /// unreachable host. The settled draft still has to pass every check before launch.
    fn launch_refusal(&self, allow_model_choice: bool, cx: &App) -> Option<Refusal> {
        if self.agent_changed && matches!(self.draft.mode, Mode::RestartWith(_)) {
            return Some(
                "The session's main program was replaced. Close this dialog and open Restart with… again.".into(),
            );
        }
        if self.uses_claude_sdk()
            && (self.draft.target.is_some()
                || self
                    .chosen_host(cx)
                    .is_some_and(|host| host.is_session_owned || host.environment.is_some()))
        {
            return Some("Choose a local or SSH host for Claude (Farhelm). Sandboxes and containers are unsupported.".into());
        }
        if crate::hosts::host_change_in_flight(cx) {
            return Some(launch::HOST_CHANGE_IN_FLIGHT.into());
        }
        if launch::another_busy(self.id, cx) {
            return Some(LAUNCH_PENDING.into());
        }
        if self.source_busy(cx) {
            return Some(SOURCE_BUSY.into());
        }
        if self.save_panel.is_some() {
            return Some(TEMPLATE_PANEL_OPEN.into());
        }
        let restart = matches!(self.draft.mode, Mode::RestartWith(_));
        let wait_for_models = if restart {
            WAIT_FOR_MODELS_TO_RESTART
        } else {
            WAIT_FOR_MODELS
        };
        if !self.waiting_batches.is_empty() {
            return Some(wait_for_models.into());
        }
        let hosts = self.hosts(cx);
        if let Some((id, registration)) = self.restart_registration(cx)
            && let Some(reason) = registration.restart_refusal(id, "launcher-refusal-words")
        {
            return self
                .draft
                .host_refusal(&hosts)
                .or_else(|| Some(Refusal::from(reason).fixed_at(registration.restart_fix(id))));
        }
        let recipes = Recipes::for_draft(&self.draft, self.store.read(cx).collections());
        let target = Target {
            hosts: &hosts,
            catalog: self.catalog.as_deref(),
            preview: self.checkout_preview(cx),
            recipes: &recipes,
            account: &self.account,
        };
        if self.model_pending() {
            let reason = if self.model_waits_for_catalog(cx) {
                wait_for_models
            } else if allow_model_choice {
                return self.draft.place_refusal(target);
            } else if restart {
                "Choose a model before restarting"
            } else {
                "Choose a model before launching"
            };
            return self
                .draft
                .place_refusal(target)
                .or_else(|| Some(reason.into()));
        }
        // A `gh:` query not yet answered by a pick (`checkout`), after the place's own reasons.
        if self.search_holds_repository_query(cx) {
            return self
                .draft
                .place_refusal(target)
                .or_else(|| Some(SELECT_REPOSITORY.into()));
        }
        self.draft
            .launch_refusal(target, self.live_launch(cx).as_ref())
    }

    /// Only the Agent tab needs the extra resumption check (R-H4WEE, R-XR5J9). The Command tab checks
    /// the registration on the draft in `draft_refusal`.
    fn restart_registration(&self, cx: &App) -> Option<(&str, CustomRegistration)> {
        if !matches!(self.draft.mode, Mode::RestartWith(_)) || self.draft.tab != Tab::Agent {
            return None;
        }
        let id = self.draft.agent.custom_agent.as_deref()?;
        Some((id, self.custom_registration(Some(id), cx)))
    }

    /// Why [`Self::restart_registration`] cannot restart, for More options to say above its fields.
    fn custom_restart_refusal(&self, cx: &App) -> Option<Line> {
        let (id, registration) = self.restart_registration(cx)?;
        registration.restart_refusal(id, "launcher-custom-restart-reason")
    }

    /// Name the session this action affects, even when a filter or deletion took its row away (R-9JKB8).
    /// An empty live title means the session is untitled. Only an absent row calls for the opening title.
    pub(super) fn source_title(&self, cx: &App) -> Option<HostText> {
        let source = self.agent_key()?;
        match self.store.read(cx).collections().get::<SessionRow>(source) {
            Some(row) => {
                (!row.info.title.is_empty()).then(|| HostText::from_host(row.info.title.as_str()))
            }
            None => self.draft.source_title.clone(),
        }
    }

    /// Replace with and Restart with hold the original folder and host even if the session
    /// leaves the list. Keep the host name live so the form follows aliases (R-SD8RV).
    /// Only the form uses this fallback. The notice still names titled sessions only.
    /// Return the length of the escaped values alone so the explanatory words don't
    /// count against the same wrapping allowance a titled session gets.
    fn untitled_source(&self, cx: &App) -> (HostSentence, usize) {
        let folder = HostText::from_host(self.draft.folder.value().as_str());
        let mut length = folder.drawn_characters();
        let mut source = HostSentence::new("launcher-mode-summary").text("untitled session");
        if length > 0 {
            source = source.text(" in ").host(&folder);
        }
        if let Some(host) = self.chosen_host(cx) {
            let name = display_name(host);
            length += name.drawn_characters();
            source = source.text(" on ").host(&name);
        }
        (source, length)
    }

    /// Classify a hidden launcher once, after it has recorded the outcome. A YOLO marker can leave a refusal
    /// instead of a question, and an incomplete template's banner expires even while the form waits (R-REJTJ).
    /// The YOLO and sandbox questions get their inline controls only when the form is shown.
    pub(super) fn waiting_reason(&self, cx: &App) -> crate::notices::WaitingReason {
        use crate::notices::WaitingReason;
        if self.pending_goal.is_some()
            || self.yolo.is_some()
            || self.sandbox.is_some()
            || self.hook_inline(cx).is_some()
        {
            WaitingReason::Question
        } else if self.pending_escalation.is_some() {
            WaitingReason::Review
        } else if matches!(self.note, Some(Note::Banner(_))) {
            WaitingReason::MoreChoices
        } else {
            WaitingReason::Refused
        }
    }

    /// Whether the source of a Replace with or Restart with has a request in flight under its own key (a Stop, a
    /// Rename, a plain Replace from its row): the launcher's request would share that key, and the operation store
    /// admits one request per key, so Launch waits rather than being turned away after the press.
    fn source_busy(&self, cx: &App) -> bool {
        let Some(source) = self.agent_key() else {
            return false;
        };
        session::current_operations(cx).is_some_and(|operations| {
            operations
                .read(cx)
                .in_flight(&OpKey::session(source))
                .is_some()
        })
    }

    /// What Replace with says beside its main action about its source as the store shows it now, and the Delete guard a
    /// press sends ([`replace::launcher_warning`]): the warning follows the source's state while the launcher stays open,
    /// and the guard is the one matching what is drawn. A missing row supplies no warning and the
    /// strictest guard. A filtered row can still have a separate draft warning. `None` outside Replace with.
    fn replace_warning(&self, cx: &App) -> Option<(Option<String>, DeleteGuard)> {
        let Mode::ReplaceWith { source } = &self.draft.mode else {
            return None;
        };
        let row = self.store.read(cx).collections().get::<SessionRow>(source);
        Some(row.map_or((None, DeleteGuard::NothingAlive), replace::launcher_warning))
    }

    /// Replace with deletes the source even when its row has fallen out of the listing. Restart with
    /// keeps its key, so the same draft is still there after the restart.
    fn loses_draft(&self, cx: &App) -> bool {
        matches!(&self.draft.mode, Mode::ReplaceWith { source } if crate::drafts::replacement_loss(source, cx))
    }

    /// A failed send can leave its only copy here while an answer waits. As with a new draft,
    /// check locally before dispatch and across setting writes. The helm can't guard this loss.
    fn unwarned_draft(&self, source: SourceConsent, cx: &App) -> bool {
        !source.loses_draft && self.loses_draft(cx)
    }

    /// Each live warning and its answer agree on whether the agent or tabs may be stopped. Different tab counts
    /// can carry the same permission, which the supervisor checks against its current state.
    fn source_consent(&self, cx: &App) -> SourceConsent {
        let replacement = self.replace_warning(cx);
        SourceConsent {
            stop_working: self.source_working(cx),
            agent_revision: self.agent_revision,
            shows_replace_warning: matches!(replacement, Some((Some(_), _))),
            loses_draft: self.loses_draft(cx),
            delete: replacement.map(|(_, guard)| guard),
        }
    }

    /// The words shown beside Launch and any inline question. A tab count change invalidates
    /// a held answer even when it leaves the permission in `SourceConsent` unchanged.
    /// Replace with warns because launching deletes the original session. Restart with warns
    /// while its agent is working. With nothing to warn about, both return `None`.
    fn source_warning(&self, cx: &App) -> Option<String> {
        // Restart with's warning while its source works, in the same place and look: the old launcher's
        // `.launch-composer-restart-warning`, worded as it was.
        let warning = if self.source_working(cx) {
            let warning = "The agent is working. This action stops it before restarting.";
            if self.uses_claude_sdk() {
                format!("{warning} {}", restart::CLAUDE_WARNING)
            } else {
                warning.to_owned()
            }
        } else {
            let (warning, _) = self.replace_warning(cx)?;
            if self.loses_draft(cx) {
                let loss = crate::drafts::DRAFT_LOSS_WARNING;
                match warning {
                    Some(warning) => format!("{warning} {loss}"),
                    None => loss.to_owned(),
                }
            } else {
                warning?
            }
        };
        Some(warning)
    }

    /// Announce live changes without interrupting, whether the warning is pinned or scrolls with the notices.
    fn source_warning_line(palette: &theme::Palette, warning: String) -> Stateful<Div> {
        div()
            .id("launcher-source-warning")
            .debug_selector(|| "launcher-source-warning".into())
            .role(Role::Status)
            .aria_label(SharedString::from(warning.clone()))
            .text_size(metrics::TEXT_SM)
            .text_color(theme::color(palette.warn_bright))
            .child(warning)
    }

    /// Enter on the dialog, a single-line field or a control that keeps its value presses the main action.
    /// A choice that Enter applies first goes through [`Self::press_after_choice`].
    ///
    /// A complete New or Clone sends its create, a complete Replace with its source's Replace with this draft's create,
    /// and a complete Restart with its source's restart with the edited launch ([`launch::start`]); each hides: the
    /// layer closes, and the launcher waits for the reply out of sight. The press is the user's answer the reply's
    /// moved-on check counts from, so this runs in the handler of that press, never deferred.
    pub(super) fn press(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.press_current(false, window, cx);
    }

    /// Enter on a chip or segment can complete a refused draft and launch it in one gesture.
    /// A tab reaches here only when it was already selected. Switching tabs needs a fresh press.
    /// GPUI redraws a dirty window before dispatching the key. If a background update made the action
    /// available, that new snapshot still needs presentation. The choice itself runs synchronously
    /// just before this call, so the snapshot still describes the draft before that choice.
    fn press_after_choice(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.press_current(true, window, cx);
    }

    /// Enter on the dialog, a field, a picker or a choice uses the footer's current snapshots.
    /// Only the footer button itself carries its own frame's snapshots into the handler.
    fn press_current(&mut self, after_choice: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !self.accepts_default_folder(self.default_folder_frame.current().as_ref(), cx)
            || (!self.ends_a_run() && !self.last_frame_shows_launch())
        {
            return;
        }
        let source = self
            .source_frame
            .current()
            .and_then(|action| self.shown_consent(action.shown()?, after_choice, cx));
        let wake = self.wake_frame.current();
        self.press_at(
            source,
            wake.as_ref()
                .and_then(ShownAction::shown)
                .and_then(Option::as_ref),
            Mark::take(cx),
            window,
            cx,
        );
    }

    /// Authorize Replace with or Restart with only if the presented action was available, the launch revision
    /// still matches, and a press still wakes the host or not as shown. Only these modes capture a [`SourceAction`].
    /// A click can reach the old handler before a redraw. Without permission the press can explain a live refusal,
    /// but does nothing on a valid draft.
    ///
    /// The host can go to sleep under a frame that showed it connected. The draft stays valid then, because a press on
    /// a sleeping host wakes it, so nothing else about the draft keeps that press from starting a billed sandbox
    /// unseen. A click is also held to the frame its button went down on ([`Self::wake_frame`]).
    ///
    /// A synchronous choice can itself complete a draft shown unavailable ([`Self::press_after_choice`]).
    /// A background repair instead forces a redraw before Enter and has to pass presentation first.
    fn shown_consent(
        &self,
        action: &SourceAction,
        after_choice: bool,
        cx: &App,
    ) -> Option<SourceConsent> {
        (action.launch_revision == self.launch_revision
            && action.consent.agent_revision == self.agent_revision
            && action.wakes == self.press_wakes(cx)
            && (action.available || after_choice))
            .then_some(action.consent)
    }

    /// Whether a launch now would first wake the chosen host ([`LaunchDraft::can_wake`]).
    fn press_wakes(&self, cx: &App) -> bool {
        self.chosen_host(cx)
            .is_some_and(|host| self.draft.can_wake(host))
    }

    /// The pinned disclosure for New and Clone. Source actions also guard a change in
    /// the other direction (asleep to connected) through their own source consent.
    fn wake_target(&self, cx: &App) -> Option<WakeTarget> {
        let host = self.chosen_host(cx)?;
        (!self.ends_a_run() && self.draft.can_wake(host))
            .then(|| (Install::of(host), phase::host_words(host)))
    }

    /// Whether a launch here ends the source's current run. These modes check the frame a press was made on in
    /// [`Self::shown_consent`], which refuses the launch but still lets the press explain a live refusal.
    fn ends_a_run(&self) -> bool {
        matches!(
            self.draft.mode,
            Mode::RestartWith(_) | Mode::ReplaceWith { .. }
        )
    }

    /// Require a press after presentation when a template or recent fills the form (R-TZDNA, R-Q6GC6), a tab changes
    /// or an agent choice raises permissions (R-YPHS5), or the Claude folder preview changes
    /// (R-392EN). Revision zero leaves ordinary Enter launches alone, even before the first frame.
    fn shows_launch_revision(&self, shown: Option<&u64>) -> bool {
        self.launch_revision == 0 || shown == Some(&self.launch_revision)
    }

    /// [`Self::shows_launch_revision`] for a key, which acts as it goes down on whatever the launcher showed last. Drawn
    /// is not enough: GPUI draws a changed window before it hands over a key (R-TS3VJ).
    fn last_frame_shows_launch(&self) -> bool {
        let frame = self.launch_frame.current();
        self.shows_launch_revision(frame.as_ref().and_then(ShownAction::shown))
    }

    /// The only folder a history answer can change without a new user edit. Replace and Restart have their own guards.
    fn default_folder_target(&self, cx: &App) -> Option<DefaultFolderTarget> {
        if self.draft.holds(Field::Host) || !self.draft.folder_is_the_default() {
            return None;
        }
        let host = self.chosen_host(cx)?;
        Some((
            Install::of(host),
            self.draft.folder.value().to_owned(),
            self.draft.folder_default,
            self.draft.can_wake(host),
        ))
    }

    /// GPUI can draw a new history default to handle Enter before it presents the frame. Both a button and a
    /// shortcut can launch into the automatic folder only after its own frame has shown it.
    fn accepts_default_folder(
        &self,
        action: Option<&ShownAction<DefaultFolderTarget>>,
        cx: &App,
    ) -> bool {
        match (action, self.default_folder_target(cx)) {
            (None, None) => true,
            (Some(action), Some(target)) => action.shown() == Some(&target),
            _ => false,
        }
    }

    /// A button or shortcut carries the permission it was shown. Without it a press can still explain a refusal.
    ///
    /// Every press of Launch comes here after the edit it made, if it made one (Enter on a choice button or a recent
    /// setup), so this is where a press that dropped a waiting template stops. The YOLO question's guarded answer
    /// also edits and launches. It does not come here, and stops by itself ([`Launcher::ask_pending_yolo`]).
    fn press_at(
        &mut self,
        answered_source: Option<SourceConsent>,
        shown_wake: Option<&WakeTarget>,
        mark: Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Stop before a prerequisite can remember this press and launch after the read.
        if self.hook_save_holds_form(cx)
            || self.lost_claude_preview(cx)
            || self.browse_pending()
            || self.custom_chips_changed(window, cx)
            || self.template_drop_unread()
        {
            return;
        }
        self.refresh_custom_capabilities(cx);
        // A pending folder check holds Launch alone. Closing or editing can still cancel the answer.
        // While the YOLO question's host write is out, its answer owns the launch: a press now would send a create
        // without consent beside the one the answer sends with it. The open setup question owns it the same way. Before
        // that question opens, while its setting is read, a press is kept below.
        if self.checking_setting() || self.yolo_in_flight(cx) || self.hook_inline(cx).is_some() {
            return;
        }
        // Launch normally submits anew beside a YOLO or sandbox question. While another launch is out,
        // stop here, before a submit clears the question or a pending read can remember the press.
        if self.confirmation_waiting(cx) {
            // As on submit, this press supersedes any refused shortcut (R-QR5S8).
            self.note = None;
            self.pressed = true;
            self.reveal_wait = true;
            cx.notify();
            return;
        }
        // A recent can change the destination synchronously. Compare after it fills, but before
        // a setting read or preview can keep the press. A live refusal still explains itself.
        if let Some(target) = self.wake_target(cx)
            && shown_wake != Some(&target)
            && self.refusal(cx).is_none()
        {
            // Showing the phase explains this press. If it also took back an accepted
            // launch, say why that earlier press will never start a session (R-QHP63).
            if self.checkout_launch_waits() || self.press_waits_for_read() {
                self.launch_dropped(Note::StaleAnswer(yolo_question::StaleAnswer::Wake), cx);
            } else {
                self.note = None;
                cx.notify();
            }
            return;
        }
        if self.press_waiting_checkout_launch(mark, cx) {
            // Taken here instead of by `submit`, the press still ends a refused shortcut's line (R-QR5S8).
            self.note = None;
            cx.notify();
            return;
        }
        let source = match (&self.draft.mode, answered_source) {
            (_, Some(source)) => source,
            (Mode::ReplaceWith { .. } | Mode::RestartWith(_), None)
                if self.refusal(cx).is_none() =>
            {
                return;
            }
            // A refused press grants no permission. Keep the revision so submit can
            // explain this refusal even after the form has followed a replacement.
            _ => SourceConsent {
                agent_revision: self.agent_revision,
                ..SourceConsent::default()
            },
        };
        // Last, so that a press ignored above is never kept to launch later.
        if self.hook_setting_unread() {
            self.press_during_read(source, mark, window, cx);
        } else {
            self.launch(source, mark, window, cx);
        }
    }

    /// Launch the draft for a press that has passed its checks, with the permission to stop or replace the source that
    /// the press was shown. [`Self::press_at`] checks a press by the frames it was made on. An answer to the setup
    /// question (`continue_launch`) and a press that waited for the setup setting ([`Self::launch_after_read`]) check
    /// what they were shown by themselves and come straight here.
    fn launch(
        &mut self,
        source: SourceConsent,
        mark: Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.submit(None, None, source, mark, window, cx);
    }

    /// Switching to Command leaves the previous agent choice in the draft.
    fn uses_claude_sdk(&self) -> bool {
        self.draft.tab == Tab::Agent
            && self
                .draft
                .agent
                .harness
                .is_some_and(LaunchHarness::requires_claude_consent)
    }

    /// Keep the folder shown in the trust warning in the request that
    /// survives a confirmation. An unanswered check still allows Launch.
    fn claude_folder(&self, cx: &App) -> Option<&str> {
        if !self.uses_claude_sdk() {
            return None;
        }
        self.resolved_folder(cx)
    }

    /// Read the helm preference again on each press. A saved setup can't grant consent.
    fn needs_claude_consent(&self, cx: &App) -> bool {
        self.uses_claude_sdk() && !crate::settings::claude_allowed(cx)
    }

    /// A press or answer can commit to Replace with while only a setting read or write is in flight.
    /// Record it before the outcome can withdraw the launch or take the session's key (R-8E0C9).
    fn record_pending_replacement(&self, cx: &mut App) {
        if let Mode::ReplaceWith { source } = &self.draft.mode {
            crate::operations::starting_session_end(source, cx);
        }
    }

    /// Keep the launcher underneath the disclosure. The preference applies to
    /// the whole helm, but the press that opened it applies only to this draft
    /// and installation. A later press must repeat the normal YOLO checks.
    fn enable_and_launch(
        &mut self,
        mut request: Request,
        source: SourceConsent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let target = self.chosen_host(cx).map(Install::of);
        let revision = self.launch_revision;
        let layer = self.layer;
        // A refused queue item can return while the disclosure or save is open.
        // If the editor already had a draft, loses_draft stays true even though
        // Replace would now discard another message the press didn't cover.
        let loss = match &self.draft.mode {
            Mode::ReplaceWith { source } => Some((
                source.clone(),
                crate::drafts::replacement_baseline(source, cx),
            )),
            _ => None,
        };
        let weak = cx.weak_entity();
        let handle = window.window_handle();
        let saving = weak.clone();
        crate::settings::ask_claude_consent(
            self.agent_subject(cx),
            false,
            move |cx| {
                let _ = saving.update(cx, |launcher, cx| launcher.record_pending_replacement(cx));
            },
            move |accepted, cx| {
                let _ = handle.update(cx, |_, window, cx| {
                    let _ = weak.update(cx, |launcher, cx| {
                        request.bind_folder(launcher.claude_folder(cx));
                        if launcher.layer != layer
                            || !crate::settings::claude_allowed(cx)
                            || launcher.launch_revision != revision
                            || launcher.chosen_host(cx).map(Install::of) != target
                            || launcher.source_consent(cx) != source
                            || loss.as_ref().is_some_and(|(key, baseline)| {
                                crate::drafts::has_unwarned_replacement_loss(key, baseline, cx)
                            })
                            || launcher.request(false, source, cx).as_ref() != Some(&request)
                        {
                            launcher.launch_dropped(
                                Note::StaleAnswer(yolo_question::StaleAnswer::Setup),
                                cx,
                            );
                            return;
                        }
                        launcher.launch(source, accepted, window, cx);
                    });
                });
            },
            window,
            cx,
        );
    }

    /// A press of Launch speaks for itself, so take away what an earlier press, quick launch, shortcut or canceled launch
    /// said, which would hide this press's own result. A press kept until the setup setting is read does so at once too:
    /// left up, "Not launched." would stand beside a launch about to go out.
    fn clear_press_result(&mut self) {
        self.model_field.forget_press();
        self.forget_draft_refusal();
        self.yolo = None;
        self.sandbox = None;
        self.hook_setup_saved = None;
        self.note = None;
        self.launch_canceled = false;
    }

    /// A wake or a goal inspection can still return the form without sending a launch. Only the
    /// launch itself retires the setting notice on an unchanged draft.
    pub(super) fn launch_sent(&mut self) {
        self.yolo_setting_result = None;
    }

    /// The request a press would send now, with `confirm_yolo` as the user's answer to the YOLO question, or `None`
    /// while the launcher refuses the press. Shared by the press ([`Self::submit`]) and by an applied template batch,
    /// which keeps an open YOLO question while this stays the same (`apply_now`).
    fn request(&self, confirm_yolo: bool, source: SourceConsent, cx: &App) -> Option<Request> {
        let hosts = self.hosts(cx);
        let recipes = Recipes::for_draft(&self.draft, self.store.read(cx).collections());
        let target = Target {
            hosts: &hosts,
            catalog: self.catalog.as_deref(),
            preview: self.checkout_preview(cx),
            recipes: &recipes,
            account: &self.account,
        };
        if self.refusal(cx).is_some() {
            None
        } else {
            let mut request = match &self.draft.mode {
                // A new environment's launch goes to its own route (`LaunchDraft::environment_body`).
                Mode::New | Mode::Clone { .. } if self.draft.target.is_some() => {
                    self.draft.environment_body(target).map(|mut body| {
                        body.request.confirm_yolo = confirm_yolo;
                        Request::Environment(body)
                    })
                }
                Mode::New | Mode::Clone { .. } => self.draft.create_body(target).map(|mut body| {
                    body.confirm_yolo = confirm_yolo;
                    Request::Create(body)
                }),
                Mode::ReplaceWith { source: key } => source
                    .delete
                    .and_then(|guard| self.draft.replace_body(target, guard))
                    .map(|mut body| {
                        // The helm counts either place; the shared body's rule is to set this one.
                        body.confirm_yolo = confirm_yolo;
                        Request::Replace {
                            source: key.clone(),
                            body,
                        }
                    }),
                Mode::RestartWith(restart) => self
                    .draft
                    .restart_body(target, self.live_launch(cx).as_ref(), source.stop_working)
                    .map(|mut body| {
                        body.confirm_yolo = confirm_yolo;
                        Request::Restart {
                            source: restart.source.clone(),
                            body,
                        }
                    }),
            }?;
            request.bind_folder(self.claude_folder(cx));
            Some(request)
        }
    }

    /// Whether the chosen host still matches the original dispatch that elicited the question.
    fn matches_yolo_target(&self, target: &YoloTarget, cx: &App) -> bool {
        self.draft.target.is_none()
            && self
                .chosen_host(cx)
                .is_some_and(|host| target.applies_to(host))
    }

    /// [`Launcher::press`], with the answer to the YOLO question (the installation it approves, if it does, and the
    /// checkout folder it is held to) or the scope approved by the sandbox question. A plain press carries neither.
    /// `source` carries the warning's permission across a wait and `mark` is the answer the reply's moved-on check
    /// counts from ([`launch::start`]).
    fn submit(
        &mut self,
        yolo_answer: Option<YoloAnswer>,
        confirmed_scope: Option<CreationScope>,
        source: SourceConsent,
        mark: Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.follow_agent(cx);
        if source.agent_revision != self.agent_revision {
            self.wake_refused(
                "The session's main program was replaced. Review the session and try again.",
                cx,
            );
            return;
        }
        self.refresh_custom_capabilities(cx);
        self.clear_press_result();
        // On a refused press there's no draft consent. Let the actual refusal take precedence.
        // Check a launchable request even on the hidden continuation after a host wake.
        if self.unwarned_draft(source, cx) && self.refusal(cx).is_none() {
            self.launch_dropped(Note::StaleAnswer(yolo_question::StaleAnswer::Draft), cx);
            return;
        }
        if self.needs_claude_consent(cx) {
            if self.layer.is_none() || yolo_answer.is_some() {
                self.wake_refused("Turn on Allow Claude (Farhelm) in Settings → Agents → Claude Code and try again.", cx);
            } else if let Some(request) = self.request(false, source, cx) {
                self.enable_and_launch(request, source, window, cx);
            } else {
                self.pressed = true;
                cx.notify();
            }
            return;
        }
        let answer = yolo_answer.as_ref();
        let yolo_consent = answer.and_then(|answer| answer.consent.as_ref());
        if yolo_consent.is_some_and(|target| !self.matches_yolo_target(target, cx)) {
            self.yolo_installation_changed(cx);
            return;
        }
        let checkout = answer.and_then(|answer| answer.checkout.as_ref());
        if checkout.is_some_and(|checkout| !checkout.shown_wake)
            && self.checkout_wake_notice(cx).is_some()
        {
            self.checkout_wake_changed(cx);
            return;
        }
        if self.begin_host_wake(yolo_consent, source, mark, window, cx) {
            return;
        }
        let hosts = self.hosts(cx);
        let mut request = self.request(yolo_consent.is_some(), source, cx);
        // A billed environment asks first ("Create a sandbox for this session?"), and its answer submits again.
        if let Some(Request::Environment(body)) = request.as_mut()
            && self.hold_for_creation_question(body, confirmed_scope, &mark, window, cx)
        {
            return;
        }
        // The progress pill's host, captured now for the request's life: the registry's display name, without the
        // footer's phase, or the new environment's label (the old pill named its target the same way). A request exists
        // only for a host the refusal check found among `hosts`.
        let destination = match &self.draft.target {
            Some(environment) => request.as_ref().map(|_| {
                (
                    crate::environment_ui::launch_target_label(environment, &hosts),
                    None,
                )
            }),
            None => request
                .as_ref()
                .and(self.chosen_host(cx))
                .map(|host| (display_name(host), Some(YoloTarget::of(host)))),
        };
        let (Some(request), Some((host, target))) = (request, destination) else {
            self.pressed = true;
            cx.notify();
            return;
        };
        if checkout.is_some_and(|checkout| request.checkout_path() != Some(checkout.path.as_str()))
        {
            self.checkout_changed(cx);
            return;
        }
        // Taken only here, where the launch goes out: a press that wakes the host launches on a later connection.
        self.launched_folder = self.check_key(cx);
        let submission = launch::Submission {
            request,
            host,
            target,
            source,
            confirm_yolo: yolo_consent.is_some(),
        };
        if launch::start(self, submission, mark, window, cx) {
            self.agent_changed = false;
            self.hide(window, cx);
        }
    }

    /// A goal answer can't approve different launch settings or new losses on the source. The latter includes
    /// local drafts which neither the helm nor the supervisor can see.
    pub(super) fn still_applies(
        &self,
        submission: &launch::Submission,
        answer: &farhelm_proto::ResumeGoalInspection,
        cx: &App,
    ) -> bool {
        self.source_consent(cx) == submission.source
            && self.live_launch(cx) == answer.inspection.expected_launch
            && self.chosen_host(cx).is_some_and(|host| {
                host.id == answer.host
                    && host.incarnation == answer.incarnation
                    && host.identity == answer.identity
                    && submission
                        .target
                        .as_ref()
                        .is_some_and(|target| target.applies_to(host))
            })
            && self
                .request(submission.confirm_yolo, submission.source, cx)
                .as_ref()
                == Some(&submission.request)
    }

    /// Answer above the restored form so Cancel leaves the draft editable. Launch again always inspects again.
    fn ask_pending_goal(&mut self, mark: &Mark, window: &mut Window, cx: &mut Context<Self>) {
        let Some(pending) = self.pending_goal.take() else {
            return;
        };
        let (mut submission, inspection) = *pending;
        let weak = cx.weak_entity();
        let question = crate::session_list::restart::goal_question(&submission.host, inspection);
        crate::prompt::ask(
            question,
            Some(self.agent_subject(cx)),
            mark,
            move |answer, window, cx| {
                let _ = weak.update(cx, |launcher, cx| {
                    if !launcher.still_applies(&submission, &answer, cx) {
                        launcher.launch_dropped(
                            Note::StaleAnswer(yolo_question::StaleAnswer::Setup),
                            cx,
                        );
                        return;
                    }
                    if submission.request.answer_goal(answer)
                        && launch::start(launcher, submission, Mark::take(cx), window, cx)
                    {
                        launcher.hide(window, cx);
                    }
                });
            },
            window,
            cx,
        );
    }

    /// Both the preference write and final dispatch require the folder the user approved.
    fn checkout_changed(&mut self, cx: &mut Context<Self>) {
        self.wake_refused(
            HostSentence::new("launcher-yolo-checkout-path-changed").text(
                "The checkout folder changed. Launch again to confirm the folder shown here.",
            ),
            cx,
        );
    }

    /// Close the dialog for a launch or wake that has gone out. Unlike [`Self::cancel`], this keeps the launcher itself
    /// for the reply, so everything that only a drawn launcher may hold has to go here: the recipe builds' pulse would
    /// otherwise keep the ticker running with nothing to show. A launcher that comes back takes it again when it draws.
    fn hide(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.recipe_builds.hidden();
        if let Some(layer) = self.layer.take() {
            layers::close(layer, window, cx);
        }
    }

    /// Whether a setting that an answer changes is being saved: a permanent YOLO answer's, or hook setup's. Until the
    /// reply, the launcher has to stay open to receive it (R-JGR7C), and one press on Launch, Reset choices, Undo or Save
    /// as template must not throw away the launch just confirmed, so those do nothing. Each checks this itself besides
    /// being drawn busy, because a click can reach it before the frame that draws it busy. Only YOLO keeps
    /// fields editable. Hook setup also holds the form until any refusal is shown (R-5BEXS).
    pub(super) fn answer_saving(&self, cx: &App) -> bool {
        self.yolo_in_flight(cx) || self.hook_save_holds_form(cx)
    }

    /// Browse and its search row must agree before either one changes the draft. A launch can
    /// already own a press before it takes the launch slot. A setup write can outlive its field
    /// or question, so check the preferences key as well as the visible answers. Another form's launch doesn't
    /// count: its request is already fixed, a sandbox can take minutes to start, and a form brought back from
    /// its notice meanwhile may be there to have its folder corrected (R-G2CDR).
    fn browse_blocked(&self, cx: &App) -> bool {
        self.browse_pending()
            || self.save_panel.is_some()
            || self.press_waits_for_read()
            || self.checkout_launch_waits()
            || self.folder_wait.is_some()
            || self.yolo_inline(cx).is_some()
            || self.sandbox_inline(cx).is_some()
            || self.answer_saving(cx)
            || (launch::busy(cx) && !launch::another_busy(self.id, cx))
            || session::current_operations(cx).is_some_and(|operations| {
                operations
                    .read(cx)
                    .in_flight(&OpKey::preferences())
                    .is_some()
            })
    }

    /// Reset choices: the agent choices back to New's, with the remembered permission; in Restart with, the source's
    /// own launch. Not while an answer's setting is being saved ([`Self::answer_saving`]), since the reset would drop
    /// the launch the user has just confirmed.
    fn reset_choices(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.answer_saving(cx) {
            return;
        }
        let remembered = self
            .store
            .read(cx)
            .collections()
            .get::<Preferences>(PREFERENCES_KEY)
            .and_then(|preferences| {
                remembered_permission(preferences.remembered_permissions.as_deref())
            });
        self.draft.reset_choices(remembered);
        self.recent_pin = None;
        self.search_box.source = None;
        self.search_box.refusal = None;
        self.notice = None;
        // The old Reset also emptied the search box and closed its results.
        self.search.set_text("", window, cx);
        self.close_search(window, cx);
        self.drop_typed_model(window, cx);
        self.sync_fields(window, cx);
        self.changed(cx);
    }

    /// Retry: read the catalog again, its failure cleared first so the line goes while the read is out and comes back
    /// only if it fails again.
    fn retry_catalog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.catalog_error = None;
        // A family word the failed read left unresolved goes back to waiting.
        self.retry_typed_model(RetryAfter::UserAction, window, cx);
        read_catalog(cx.weak_entity(), window.window_handle(), cx);
        cx.notify();
    }

    /// Clear initial prompt starts a fresh input. A later template load gets its own lock check (R-C4JRZ).
    fn clear_prompt(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.draft.edit_prompt(String::new());
        self.sync_fields(window, cx);
        self.changed(cx);
    }

    /// An agent switch can empty both inputs without the user typing anything.
    /// Restart with holds the agent and restores the opening values on Reset,
    /// so clearing a prefill there still counts as an edit.
    fn agent_text_edits(&self) -> (bool, bool) {
        let agent = &self.draft.agent;
        let switched = agent.harness.map(LaunchHarness::model_catalog) != self.opening_owner.0
            || agent.custom_agent != self.opening_owner.1;
        let restores = matches!(self.draft.mode, Mode::RestartWith(_));
        let model = (restores || agent.model.as_ref().is_some_and(|id| !id.is_empty()))
            && (switched || agent.model != self.opening_model);
        let effort = (restores || !agent.custom_effort.is_empty())
            && (switched || agent.custom_effort != self.opening_effort);
        (model, effort)
    }

    /// Reset clears the command query and Agent settings, including an unfinished model.
    /// Only Restart with also clears the conversation selector.
    fn reset_discards(&self, cx: &App) -> bool {
        let draft = &self.draft;
        let (model, effort) = self.agent_text_edits();
        !self.search.text(cx).is_empty()
            || self.has_model_input()
            || model
            || effort
            || draft.origins.wrapper == TextOrigin::Edited
            || draft.origins.flags == TextOrigin::Edited
            || (matches!(draft.mode, Mode::RestartWith(_)) && !draft.conversation.is_empty())
    }

    /// Both tabs survive switching, even if a field is folded or its agent no longer offers it.
    /// The first message and conversation are one-time inputs. Neither has a stored value to recover.
    fn discards_writing(&self, cx: &App) -> bool {
        let draft = &self.draft;
        self.reset_discards(cx)
            || !draft.prompt.is_empty()
            || !draft.conversation.is_empty()
            || draft.origins.command == TextOrigin::Edited
            || draft.origins.resume == TextOrigin::Edited
            || draft.name.is_touched()
            || draft.folder.is_touched()
            || draft
                .folder_aside
                .as_ref()
                .is_some_and(|(folder, _)| folder.is_touched())
            || self.repository_edited()
            || self.checkout.has_unsaved_setup(cx)
    }

    /// Footer Cancel discards the whole draft, even when header Close would only dismiss the panel.
    ///
    /// Refused while a permanent YOLO answer's host write is out, as Escape is (the dialog's dismissal hook), even after
    /// an edit retired its question: closing then would let the write change the host's setting with nothing left to
    /// say whether it did. Refused too while Save as template's save is out, as the old launcher's Cancel was, so its
    /// refusal can still be said in the panel. During a folder read the local Cancel and Escape
    /// end browsing without discarding the draft.
    fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.answer_saving(cx) || self.template_saving(cx) || self.browse_pending() {
            return;
        }
        self.disarm_checkout_launch(cx);
        if let Some(layer) = self.layer.take() {
            layers::close(layer, window, cx);
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------------------------------------------------

/// Run `act` if the launcher is still open and no hook setup save holds the form.
/// A click can reach the last frame's controls before the frame that shows the save.
/// The inline question owns its own buttons, including Cancel as soon as the save settles.
fn on_launcher(
    launcher: WeakEntity<Launcher>,
    act: impl Fn(&mut Launcher, &mut Window, &mut Context<Launcher>) + 'static,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    move |_, window, cx| {
        let _ = launcher.update(cx, |launcher, cx| {
            if !launcher.hook_save_holds_form(cx) {
                act(launcher, window, cx);
            }
        });
    }
}

impl Launcher {
    /// A text field of the launcher's, as [`TextInput::new`] makes one, where, while Save as template's panel is
    /// closed, the quick-launch sequence prefix pressed with nothing selected begins a sequence (R-NJ651: "in the
    /// launcher's own text fields the prefix starts a sequence only when no text is selected"; with a selection it
    /// keeps Cut; [`TextInput::on_unselected_prefix`]). The prefix's own action is dispatched from the field, so it
    /// reaches the main view's handler as the chord does from any control that is not a text field, and arms the
    /// launcher's form of the sequence, which applies to this draft. Every field the launcher draws is made here, so
    /// none keeps the prefix while the panel is closed.
    ///
    /// While the panel is open the fields keep the chord, as every other text field does: the old launcher let them
    /// keep Cut then, and R-Y78T9 has a template shortcut consumed without changing the draft while a template is
    /// being saved.
    pub(super) fn launcher_input(
        &self,
        id: impl Into<SharedString>,
        state: &TextInputState,
        label: impl Into<SharedString>,
        help: HoverHelp,
    ) -> TextInput {
        let input = TextInput::new(id, state, label, help);
        if self.save_panel.is_some() {
            return input;
        }
        input.on_unselected_prefix(|window, cx| {
            window.dispatch_action(Box::new(crate::actions::BeginSequence), cx)
        })
    }
}

/// A launcher field keeps its label above the control, leaving the control the full width of its column.
/// `selector` names the whole field in tests and docs captures so a crop includes the label and any note beside it.
fn row(
    selector: &'static str,
    label: impl IntoElement,
    control: impl IntoElement,
    palette: &theme::Palette,
) -> Stateful<Div> {
    div()
        .id(selector)
        .debug_selector(move || selector.into())
        .flex()
        .flex_col()
        .gap(px(LABEL_GAP))
        .min_w_0()
        .child(field_label(label, palette))
        .child(div().min_w_0().child(control))
}

/// Shared label ink for both ordinary fields and the separately aligned parts of the address field.
fn field_label(label: impl IntoElement, palette: &theme::Palette) -> Div {
    div()
        .text_size(metrics::TEXT_SM)
        .text_color(theme::color(palette.fg_1))
        .child(label)
}

/// Draw the controls that share the first destination row under one border. The second segment holds the folder,
/// repository or recipe, with its label above the segment. Keep the component IDs stable for the bridge.
fn address_line(
    host: AnyElement,
    right: AnyElement,
    (right_label, right_id): (&'static str, &'static str),
    browse: Option<Button>,
    folder_warning: Option<(AnyElement, Option<AnyElement>)>,
    ink: theme::Token,
    palette: &theme::Palette,
) -> Div {
    let address = div()
        .id("launcher-address")
        .debug_selector(|| "launcher-address".into())
        .flex()
        .items_center()
        .min_h(ADDRESS_HEIGHT)
        .border_1()
        .border_color(theme::color(ink))
        .rounded(metrics::RADIUS_SM)
        .bg(theme::color(palette.well))
        .child(
            div()
                .id("launcher-host-row")
                .debug_selector(|| "launcher-host-row".into())
                .w(px(ADDRESS_HOST_WIDTH))
                .flex_none()
                .border_r_1()
                .border_color(theme::color(palette.border_dim))
                .child(host),
        )
        .child(
            div()
                .id(right_id)
                .debug_selector(move || right_id.into())
                .flex_1()
                .min_w_0()
                .child(right),
        )
        .children(browse.map(|browse| {
            div()
                .flex_none()
                .border_l_1()
                .border_color(theme::color(palette.border_dim))
                .child(browse)
        }));
    let labels = div()
        .flex()
        .child(field_label("Host", palette).w(px(ADDRESS_HOST_WIDTH)))
        .child(field_label(right_label, palette).px(px(8.)));
    let row = div().flex().flex_col().gap(px(LABEL_GAP)).child(labels);
    let Some((warning, tracker)) = folder_warning else {
        return row.child(address);
    };
    // Either the host name or the warning can wrap. Measure both together so a
    // list opening above Folder clears the editor and one below clears the remedy.
    row.child(
        div()
            .relative()
            .flex()
            .flex_col()
            .gap(px(LABEL_GAP))
            .child(address)
            .child(warning)
            .children(tracker.map(|tracker| {
                div()
                    .absolute()
                    .debug_selector(|| "launcher-folder-warning-anchor".into())
                    .left(px(ADDRESS_HOST_WIDTH + 1.))
                    .right(px(1.))
                    .top(px(1.))
                    .bottom_0()
                    .child(tracker)
            })),
    )
}

/// Put brief guidance beside the label while the control keeps its width.
fn label_with_note(label: &'static str, note: impl IntoElement, palette: &theme::Palette) -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_baseline()
        .gap(px(4.))
        .child(format!("{label} ·"))
        .child(div().text_color(theme::color(palette.fg_2)).child(note))
}

/// A template, search pick or harness chip can change who will receive the prompt while the launcher stays open.
fn prompt_placeholder(harness: Option<LaunchHarness>) -> String {
    let name = harness.map_or("the agent", harness_label);
    format!("What should {name} start on?")
}

/// A quiet line of help under a control.
///
/// It is a labelled node named by its words, since plain text is not in the accessibility tree and a screen reader
/// would otherwise never hear it. Its id is its words: no two help lines of one launcher say the same thing.
fn help_line(text: impl Into<SharedString>, palette: &theme::Palette) -> Stateful<Div> {
    labelled_note(text).text_color(theme::color(palette.fg_1))
}

/// Keep a standalone sentence accessible wherever the form draws it, including beside a field label.
fn labelled_note(text: impl Into<SharedString>) -> Stateful<Div> {
    let text: SharedString = text.into();
    div()
        .id(ElementId::Name(text.clone()))
        .role(Role::Label)
        .aria_label(text.clone())
        .text_size(metrics::TEXT_SM)
        .child(text)
}

/// The quiet ink and size shared by ordinary help and help that names a host value.
fn help_line_container(palette: &theme::Palette) -> Div {
    div()
        .text_size(metrics::TEXT_SM)
        .text_color(theme::color(palette.fg_1))
}

/// The small heading for a group of launcher fields. The card supplies the outline.
fn section_label(text: &'static str, palette: &theme::Palette) -> Div {
    div()
        .text_size(px(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::color(palette.fg_1))
        .child(text)
}

/// Restart holds its launch kind. Keep the name and mark in the form without offering another editable choice. An
/// experimental integration keeps its amber badge here too, and its name says so (R-X7A0R): Restart with is where a
/// user re-reads what they are about to run again.
fn held_harness(
    harness: LaunchHarness,
    name: crate::host_text::Line,
    palette: &theme::Palette,
) -> AnyElement {
    let mark = crate::harness::glyph(harness);
    let experimental = harness.is_experimental();
    let label = if experimental {
        format!("Agent: {} · {EXPERIMENTAL_BADGE}", name.accessible_text())
    } else {
        format!("Agent: {}", name.accessible_text())
    };
    div()
        .id("launcher-held-harness")
        .role(Role::Label)
        .aria_label(label)
        .flex()
        .items_center()
        .gap(px(6.))
        .text_size(metrics::TEXT_MD)
        .child(
            svg()
                .path(crate::harness::icon(mark).path())
                .size(px(14.))
                .text_color(theme::color(
                    crate::harness::ink(mark, palette).unwrap_or(palette.fg_1),
                )),
        )
        .child(name)
        .when(experimental, |row| {
            row.child(warn_badge(EXPERIMENTAL_BADGE, false, palette))
        })
        .into_any_element()
}

/// The amber callout an experimental integration draws right under the agent choices (R-X7A0R), shaped like Settings'
/// Claude trust caution: a 3 px amber bar, an amber edge on the other sides and a dim amber ground, in the theme's
/// warning tokens rather than red, which the launcher keeps for permission danger (R-QXVGM).
///
/// It is a note, not an alert: it is there from the moment the agent is chosen and says nothing new later, so a live
/// region would only repeat it. It takes no Tab stop (R-E3V4R); its words are its accessible name, and the `⚠` is
/// decoration the name leaves out.
fn experimental_callout(palette: &theme::Palette) -> AnyElement {
    div()
        .id("launcher-experimental-note")
        .role(Role::Note)
        .aria_label(EXPERIMENTAL_NOTE)
        .flex()
        .border_t_1()
        .border_r_1()
        .border_b_1()
        .border_color(theme::color(palette.warn_border))
        .bg(theme::color(palette.warn_bg_dim))
        .child(div().w(px(3.)).flex_none().bg(theme::color(palette.warn)))
        .child(
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .gap(px(8.))
                .px(px(10.))
                .py(px(8.))
                .text_size(metrics::TEXT_SM)
                .text_color(theme::color(palette.warn_bright))
                .child(
                    div()
                        .flex_none()
                        .text_color(theme::color(palette.warn))
                        .child("⚠"),
                )
                .child(div().flex_1().min_w_0().child(EXPERIMENTAL_NOTE)),
        )
        .into_any_element()
}

/// What the main action would start, phrased for a screen reader.
struct TargetWords {
    /// Whether the Command tab is chosen, which the words open with.
    command: bool,
    /// The agent type, if one is named.
    harness: Option<&'static str>,
    custom_agent: Option<HostText>,
    /// The host's name (see [`Launcher::target`]).
    host: HostLabel,
    folder: HostText,
}

impl TargetWords {
    /// The words as one sentence, the host and folder escaped: "Command · Codex · host · folder".
    fn sentence(&self, id: &'static str) -> HostSentence {
        let mut sentence = HostSentence::new(id);
        if self.command {
            sentence = sentence.text("Command · ");
        }
        if let Some(custom_agent) = &self.custom_agent {
            sentence = sentence.host(custom_agent).text(" · ");
        } else if let Some(harness) = self.harness {
            sentence = sentence.text(format!("{harness} · "));
        }
        self.host.append_to(sentence).text(" · ").host(&self.folder)
    }
}

impl Launcher {
    /// The main action's visible words: Launch, Replace or Restart, and "Stop and restart" while Restart with's source
    /// reads working (R-V600X: its primary action reads "Restart", or "Stop and restart" while the shown
    /// agent is working).
    fn verb(&self, cx: &App) -> &'static str {
        match self.draft.mode {
            Mode::RestartWith(_) if self.source_working(cx) => "Stop and restart",
            Mode::RestartWith(_) => "Restart",
            Mode::ReplaceWith { .. } => "Replace",
            Mode::New | Mode::Clone { .. } => "Launch",
        }
    }

    /// Whether Restart with's source reads working in the store now, including background work while
    /// waiting for an answer. Its main action then reads "Stop and restart". The warning beside it says the
    /// agent is stopped first, and a press is the user's consent to that stop
    /// (the request's `stop_if_running`), as the plain Restart's question is. A live agent in any other status is
    /// stopped without asking, by the supervisor's own rule. `false` outside Restart with.
    fn source_working(&self, cx: &App) -> bool {
        let Mode::RestartWith(restart) = &self.draft.mode else {
            return false;
        };
        self.store
            .read(cx)
            .collections()
            .get::<SessionRow>(&restart.source)
            .is_some_and(|row| row.info.reports_work())
    }

    /// The target named by the main action: "Command" on that tab, the selected or declared agent, the host and the
    /// folder. Use the registration's name when available. Names and folders from the host are shown escaped.
    ///
    /// Restart with names the source session's own host name, as the old footer did, so it has a name even after the
    /// store stops listing the host. Otherwise a host that is not chosen, or that the store no longer lists, is
    /// "Unavailable host", the old footer's words.
    ///
    /// A registered host that is not connected carries its phase in parentheses ("host1 (Unreachable, retrying)"), as
    /// the old footer and host list did. In Restart with too: a press there can wake a sleeping host, and only this
    /// says that it sleeps.
    fn target(&self, cx: &App) -> TargetWords {
        let collections = self.store.read(cx).collections();
        let (harness, custom_agent) = match self.draft.tab {
            Tab::Agent => (
                self.draft.agent.harness,
                self.draft.agent.custom_agent.as_deref(),
            ),
            Tab::Command => (
                self.draft.command.agent,
                self.draft.command.custom_agent.as_deref(),
            ),
        };
        let chosen = self.chosen_host(cx);
        let source = match &self.draft.mode {
            Mode::RestartWith(restart) => {
                collections.get::<SessionRow>(&restart.source).map(|row| {
                    let name = row_host_name(row, Some(collections))
                        .unwrap_or_else(|| HostText::from_host(""));
                    match chosen {
                        Some(host) => HostLabel::with_phase(name, host),
                        None => name.into(),
                    }
                })
            }
            Mode::New | Mode::Clone { .. } | Mode::ReplaceWith { .. } => None,
        };
        let registered = chosen.map(host_name_with_phase);
        // A new environment is named as the old footer named it, "new <recipe> container on <host>".
        let environment = self.draft.target.as_ref().map(|target| {
            let hosts: Vec<HostView> = collections
                .ordered::<HostView>()
                .into_iter()
                .cloned()
                .collect();
            let label = crate::environment_ui::launch_target_label(target, &hosts);
            HostLabel::from(HostText::from_host(format!("new {}", label.raw())))
        });
        let host = environment
            .or(source)
            .or(registered)
            .unwrap_or_else(|| HostText::from_host("Unavailable host").into());
        TargetWords {
            command: self.draft.tab == Tab::Command,
            harness: harness.map(harness_label),
            custom_agent: custom_agent.map(|id| crate::harness::custom_name(id, collections)),
            host,
            folder: self
                .checkout_summary(cx)
                .unwrap_or_else(|| HostText::from_host(self.draft.folder.value().as_str())),
        }
    }

    /// The main action's accessible name: the operation and its target, as the old one had ("Launch Codex · Local (this
    /// machine) · ~/src"), so a screen reader hears what a press would start, not only "Launch".
    fn action_name(&self, target: &TargetWords, cx: &App) -> SharedString {
        let sentence = target.sentence("launcher-action-name");
        format!("{} {}", self.verb(cx), sentence.accessible_name()).into()
    }

    /// Keep setup beside the draft so the same action retries all launch checks. Nothing in the instructions
    /// depends on the desktop's platform. An SSH session can run on another machine.
    fn claude_setup(&self, palette: &theme::Palette, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(host) = self.chosen_host(cx) else {
            return vec![];
        };
        if self.draft.target.is_some() || host.is_session_owned || host.environment.is_some() {
            return vec![];
        }
        let name = display_name(host);
        let toggle = Button::new(
            "launcher-claude-setup",
            if self.claude_setup_open {
                "Hide setup instructions"
            } else {
                "Set up Claude on the session host"
            },
            HoverHelp::tooltip("Show or hide installation steps"),
            Role::Button,
        )
        .tier(Tier::Neutral)
        .on_click(on_launcher(cx.weak_entity(), |launcher, _, cx| {
            launcher.claude_setup_open = !launcher.claude_setup_open;
            cx.notify();
        }));
        let mut fields = vec![toggle.into_any_element()];
        if !self.claude_setup_open {
            return fields;
        }

        // Never splice the host label or a project path into commands the user might paste into a shell.
        let steps = HostSentence::new("launcher-claude-setup-host")
            .text("Claude (Farhelm) requires Linux x86-64 or an Apple silicon Mac. On ")
            .host(&name)
            .text(", open a terminal outside any project as the user who runs Claude. Install only what's missing. Farhelm won't run these commands.");
        fields.push(
            choices::status_line("launcher-claude-setup-target", steps, palette).into_any_element(),
        );
        for (id, label, url) in [
            (
                "launcher-node-link",
                "Install nvm for Node.js",
                "https://github.com/nvm-sh/nvm#installing-and-updating",
            ),
            (
                "launcher-claude-link",
                "Claude Code installation guide",
                "https://code.claude.com/docs/en/setup",
            ),
        ] {
            fields.push(
                Button::new(id, label, HoverHelp::tooltip(url), Role::Button)
                    .tier(Tier::Neutral)
                    .on_click(move |_, _, cx| cx.open_url(url))
                    .into_any_element(),
            );
        }
        for (id, label, command) in [
            (
                "launcher-node-install",
                "1. Follow the nvm instructions above, then open a new terminal and install Node.js LTS with npm.",
                "nvm install --lts",
            ),
            (
                "launcher-node-check",
                "Check for Node.js 20 or later and npm. You need write access to npm’s global folder.",
                "node --version && npm --version",
            ),
            (
                "launcher-claude-install",
                "2. Install Claude Code 2.1.354 or later. Open a new terminal and run claude to finish sign-in if needed.",
                "curl -fsSL https://claude.ai/install.sh | bash",
            ),
            (
                "launcher-sdk-install",
                "3. Install the Claude Agent SDK globally (0.3.354 or later).",
                "npm install -g @anthropic-ai/claude-agent-sdk",
            ),
        ] {
            fields.push(
                div()
                    .text_size(metrics::TEXT_SM)
                    .child(label)
                    .into_any_element(),
            );
            fields.push(
                crate::components::CommandWell::new(
                    id,
                    HostText::from_host(command),
                    "Copy",
                    HoverHelp::tooltip("Copy this command"),
                )
                .accessible_name(format!("Copy {command}"))
                .into_any_element(),
            );
        }
        fields.push(
            div().id("launcher-claude-retry").text_size(metrics::TEXT_SM)
                .child(format!("Make sure any launch wrapper can find node, npm and claude. Choose {} to try again.", self.verb(cx)))
                .into_any_element(),
        );
        fields
    }

    /// The Agent tab starts with its harness and model choices. What appears below depends on the harness and the
    /// mode. Restart with holds the agent type and prompt, and Custom permissions adds an editor for its flags.
    fn agent_fields(
        &mut self,
        model: Option<Vec<AnyElement>>,
        palette: &theme::Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let mut fields = Vec::new();
        let harness = self.draft.agent.harness;
        if self.draft.holds(Field::AgentType) {
            fields.extend(harness.map(|harness| {
                let label = self.draft.agent.custom_agent.as_deref().map_or_else(
                    || harness_label(harness).into(),
                    |id| {
                        HostSentence::new("launcher-held-custom-name")
                            .named_by_parent()
                            .host(&crate::harness::custom_name(
                                id,
                                self.store.read(cx).collections(),
                            ))
                            .into()
                    },
                );
                held_harness(harness, label, palette)
            }));
        } else {
            fields.push(self.harness_choices(palette, window, cx).into_any_element());
        }
        // A saved launch has no chip to select. Show its choices as recorded, including Custom words, without
        // offering the old agent's model, permission, prompt or conversation controls. The draft still owns the
        // choices so switching agents reconciles them just as it would for any other saved launch.
        if harness.is_some_and(LaunchHarness::is_retired)
            && let Some(selection) = self.draft.agent_selection()
        {
            // The draft's own permission, not the one this agent would have launched with: search can choose Guarded
            // over an old Cursor, and the line is all that shows the choice was taken.
            let selection = LaunchSelection {
                permissions: self.draft.agent.permissions,
                ..selection
            };
            let saved = super::recents::summary_without_wrapper(
                HostSentence::new("launcher-saved-agent"),
                &selection,
                self.store.read(cx).collections(),
            )
            .text(". This agent is no longer offered. Choose another agent or switch to Command.");
            fields.push(
                choices::status_line("launcher-retired-agent", saved, palette).into_any_element(),
            );
            fields.extend(self.more_options(harness, palette, cx));
            return fields;
        }
        // Right under the agent choices, before anything else is decided for the session, so the warning reads as
        // part of choosing this agent rather than as a footnote under the prompt (R-X7A0R).
        if harness.is_some_and(LaunchHarness::is_experimental) {
            fields.push(experimental_callout(palette));
        }
        if self.uses_claude_sdk() {
            let warning = HostSentence::new("launcher-claude-trust-folder");
            let warning = match self.claude_folder(cx) {
                Some(path) => warning
                    .text("Launching in ")
                    .host(&HostText::from_host(path)),
                None => warning.text("Launching here"),
            };
            fields.push(choices::status_line("launcher-claude-trust",
                warning.text(" lets project hooks, commands and servers run without asking. Claude (Farhelm) requires folder trust in Settings → Agents → Claude Code."), palette).into_any_element());
            fields.extend(self.claude_setup(palette, cx));
        }
        let custom = harness.is_some_and(LaunchHarness::uses_custom_catalog);
        if !custom && let Some(error) = &self.catalog_error {
            fields.push(self.catalog_error_line(error, palette, cx));
        }
        if custom {
            fields.extend(self.custom_agent_fields(palette, cx));
        } else if model.is_some() || !harness.is_some_and(LaunchHarness::is_shell) {
            fields.push(self.model_choices(model, palette, cx).into_any_element());
        }
        let prompt_offered = harness
            .filter(|harness| harness.supports_initial_prompt(false))
            .filter(|_| !self.draft.holds(Field::InitialPrompt));
        if let Some(harness) = prompt_offered {
            fields.push(
                row(
                    "launcher-prompt-row",
                    label_with_note(
                        "Initial prompt",
                        labelled_note(format!(
                            "sent once as the first message to {}",
                            harness_label(harness)
                        )),
                        palette,
                    ),
                    self.launcher_input(
                        "launcher-prompt",
                        &self.prompt,
                        "Initial prompt",
                        HoverHelp::tooltip(
                            "Initial prompt: sent once when this session starts. Restart, Clone and Replace do not send it again.",
                        ),
                    ),
                    palette,
                )
                .into_any_element(),
            );
            // The old line under a read-only prompt (`shown_text`), saying why it cannot be edited and what to do.
            if Input::Prompt.present(&self.draft, &self.opened).read_only {
                fields.push(help_line(PROMPT_SPELLED_OUT, palette).into_any_element());
            }
            if !self.draft.prompt.is_empty() {
                fields.push(
                    div()
                        .child(
                            Button::new(
                                "launcher-clear-prompt",
                                "Clear initial prompt",
                                HoverHelp::tooltip("Remove the initial prompt"),
                                Role::Button,
                            )
                            .tier(Tier::Neutral)
                            .discards(true)
                            .busy(self.hook_save_holds_form(cx))
                            .on_click(on_launcher(cx.weak_entity(), Launcher::clear_prompt)),
                        )
                        .into_any_element(),
                );
            }
        }
        if self.draft.agent.permissions == Some(LaunchPermission::Custom) {
            fields.push(self.flags_editor(harness, palette));
            fields.extend(self.changed_marker(Changed::Flags, palette));
        }
        if let Some(notice) = self.shown_notice() {
            fields.push(
                choices::status_line("launcher-choice-notice", notice.clone(), palette)
                    .into_any_element(),
            );
        }
        fields.extend(self.more_options(harness, palette, cx));
        fields
    }

    /// "Model catalog unavailable", with the read's own words, beside Retry. The words are a live region of their
    /// own and the button beside it, so a screen reader announces the failure rather than the control.
    fn catalog_error_line(
        &self,
        error: &HostText,
        palette: &theme::Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let name = HostSentence::new("launcher-catalog-error-name")
            .text("Couldn't load model list: ")
            .host(error)
            .accessible_name();
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .text_size(metrics::TEXT_SM)
            .text_color(theme::color(palette.warn))
            .child(
                div()
                    .id("launcher-catalog-error")
                    .role(Role::Status)
                    .aria_label(name)
                    .flex()
                    .min_w_0()
                    .child("Couldn't load model list: ")
                    .child(host_text::element(error)),
            )
            .child(
                Button::new(
                    "launcher-catalog-retry",
                    "Retry",
                    HoverHelp::tooltip("Try loading the model list again"),
                    Role::Button,
                )
                .tier(Tier::Neutral)
                .busy(self.hook_save_holds_form(cx))
                .on_click(on_launcher(cx.weak_entity(), Launcher::retry_catalog)),
            )
            .into_any_element()
    }

    /// The Command tab's fields: the command line, the YOLO assertion, and Resume with its command when an agent type
    /// is declared.
    fn command_fields(&self, palette: &theme::Palette, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let weak = cx.weak_entity();
        let mut fields = vec![
            row(
                "launcher-command-row",
                "Agent command",
                self.launcher_input(
                    "launcher-command",
                    &self.command,
                    "Agent command",
                    HoverHelp::paragraphs([
                        HostSentence::new("launcher-command-help-run").text(
                            "The command line Farhelm runs in non-interactive Bash after filling in placeholders.",
                        ),
                        HostSentence::new("launcher-command-help-aliases").text(
                            "Login-shell aliases and unexported shell functions aren't available — \
                             put programs on PATH or load functions in the command.",
                        ),
                    ]),
                )
                .monospace(),
                palette,
            )
            .into_any_element(),
        ];
        if self.draft.holds(Field::AgentType) {
            fields.splice(
                0..0,
                self.draft.command.agent.map(|harness| {
                    let label = self.draft.command.custom_agent.as_deref().map_or_else(
                        || harness_label(harness).into(),
                        |id| {
                            HostSentence::new("launcher-held-custom-command")
                                .named_by_parent()
                                .host(&crate::harness::custom_name(
                                    id,
                                    self.store.read(cx).collections(),
                                ))
                                .into()
                        },
                    );
                    held_harness(harness, label, palette)
                }),
            );
        }
        if Input::Command.present(&self.draft, &self.opened).read_only {
            fields.push(self.clear_button(
                "launcher-clear-command",
                "Clear agent command",
                "Clear agent command: remove this stored command before editing",
                Launcher::clear_command,
                cx,
            ));
        }
        fields.extend(self.changed_marker(Changed::Command, palette));
        // The declaration supplies Yes for this command. Leave the user's own answer alone
        // in case they switch back to a built-in agent or None (R-XR5J9).
        let yolo_lock = self
            .draft
            .command
            .agent
            .is_some_and(LaunchHarness::uses_custom_catalog)
            .then_some("Custom agents always count as YOLO.");
        let (on_yolo, on_enter) = (weak.clone(), weak.clone());
        fields.push(
            row(
                "launcher-yolo-row",
                "Runs in YOLO mode",
                RadioGroup::new(
                    "launcher-yolo",
                    "Runs in YOLO mode",
                    HoverHelp::tooltip(yolo_lock.unwrap_or(
                        "Whether this command skips safety checks. Farhelm trusts your answer.",
                    )),
                    Role::RadioGroup,
                )
                .radios()
                .option(RadioOption::new(
                    "Yes (YOLO)",
                    HoverHelp::tooltip(yolo_lock.unwrap_or(
                        "This command skips approval prompts and safety checks. Farhelm marks it as YOLO.",
                    )),
                    true,
                ))
                .option(RadioOption::new(
                    "No",
                    HoverHelp::tooltip(yolo_lock.unwrap_or(
                        "This command keeps safety checks or approval prompts enabled. Farhelm doesn't verify this.",
                    )),
                    false,
                ).disabled(yolo_lock.is_some()))
                .chosen(self.draft.command.effective_yolo())
                .when(!self.hook_save_holds_form(cx), |group| {
                    group.on_change(move |yolo, _, cx| {
                        let _ = on_yolo.update(cx, |launcher, cx| {
                            if launcher.hook_save_holds_form(cx) {
                                return;
                            }
                            launcher.draft.choose_command_yolo(*yolo);
                            launcher.changed(cx);
                        });
                    })
                    .on_enter(move |window, cx| {
                        let _ = on_enter.update(cx, |launcher, cx| launcher.press(window, cx));
                    })
                }),
                palette,
            )
            .into_any_element(),
        );
        if let Some(reason) = yolo_lock {
            fields.push(help_line(reason, palette).into_any_element());
        }
        fields.extend(self.changed_marker(Changed::Yolo, palette));
        // The declared agent type (old `.launch-command-agent`): which agent the command runs, if any, so Farhelm can
        // track and resume it. Restart with holds it, so there it is not drawn; the footer still names it. The list
        // offers only types a command may declare (R-NTGC2): create refuses the others (R-YHNGN), so offering one would
        // only lead to a refusal after Launch.
        if !self.draft.holds(Field::AgentType) {
            let (on_agent, on_agent_enter) = (weak.clone(), weak.clone());
            let collections = self.store.read(cx).collections();
            let options = std::iter::once(SelectOption::new(
                NO_AGENT,
                "None",
                HoverHelp::tooltip("Run without an agent type."),
            ))
            .chain(
                LaunchHarness::BUILT_INS
                    .iter()
                    .filter(|harness| harness.declarable_by_command())
                    .map(|harness| {
                        let label = harness_label(*harness);
                        SelectOption::new(
                            label,
                            label,
                            HoverHelp::tooltip(format!("{label}: the command runs {label}")),
                        )
                    }),
            )
            .chain(std::iter::once(SelectOption::new(
                harness_label(LaunchHarness::Custom),
                "Custom",
                HoverHelp::tooltip("Treat this command as a custom agent"),
            )))
            .chain(
                collections
                    .ordered::<CustomAgent>()
                    .into_iter()
                    .map(|agent| {
                        let label = HostSentence::new("declared-custom-agent")
                            .host(&HostText::from_host(agent.display_name.as_str()));
                        SelectOption::new(
                            format!("custom:{}", agent.id),
                            label.accessible_name(),
                            HoverHelp::tooltip(format!(
                                "Treat this command as custom agent {}",
                                agent.id
                            )),
                        )
                        .mark(crate::assets::Icon::HarnessCustom)
                    }),
            );
            let chosen = self.draft.command.custom_agent.as_ref().map_or_else(
                || {
                    self.draft
                        .command
                        .agent
                        .map_or(NO_AGENT, harness_label)
                        .to_owned()
                },
                |id| format!("custom:{id}"),
            );
            let agent_select = Select::new(
                "launcher-command-agent",
                "Agent type",
                HoverHelp::tooltip(
                    "If the command runs an agent, choose it here so Farhelm can track it. \
                     To use Restart, check Resume and enter a resume command.",
                ),
                Role::ComboBox,
            )
            .options(options)
            .chosen(chosen);
            // Keep a saved declaration visible until the user explicitly changes it. "None" clears the
            // declaration without rewriting the command or deciding what to do with its placeholders.
            let agent_select =
                if let Some(agent) = self.draft.command.agent.filter(|agent| agent.is_retired()) {
                    let label = harness_label(agent);
                    let remedy = "Choose another agent, or pick None.";
                    agent_select.options([SelectOption::new(
                        label,
                        format!("{label} · not offered"),
                        HoverHelp::tooltip(remedy),
                    )
                    .unavailable(remedy)])
                } else if let Some(id) = self.draft.command.custom_agent.as_deref()
                    && let Some(help) = choices::custom_registration_help(
                        &self.draft.command.custom_registration,
                        "Choose Custom to run this command without the deleted custom agent.",
                    )
                {
                    agent_select.retained(
                        HostSentence::new("retained-custom-agent")
                            .host(&HostText::from_host(id))
                            .accessible_name(),
                        help,
                    )
                } else {
                    agent_select
                };
            fields.push(
                row(
                    "launcher-command-agent-row",
                    "Agent type",
                    agent_select
                        .disabled(self.hook_save_holds_form(cx))
                        .on_choose(move |value, window, cx| {
                            let agent = LaunchHarness::BUILT_INS
                                .iter()
                                .copied()
                                .chain([LaunchHarness::Custom])
                                .find(|harness| {
                                    harness.declarable_by_command()
                                        && harness_label(*harness) == value.as_ref()
                                });
                            let _ = on_agent.update(cx, |launcher, cx| {
                                if launcher.hook_save_holds_form(cx) {
                                    return;
                                }
                                if let Some(id) = value.strip_prefix("custom:") {
                                    launcher
                                        .draft
                                        .choose_command_agent(Some(LaunchHarness::Custom));
                                    launcher.draft.command.custom_agent = Some(id.to_owned());
                                } else {
                                    launcher.draft.choose_command_agent(agent);
                                }
                                launcher.changed(cx);
                                launcher.check_hook_question(window, cx);
                            });
                        })
                        .on_enter(move |window, cx| {
                            let _ = on_agent_enter
                                .update(cx, |launcher, cx| launcher.press(window, cx));
                        }),
                    palette,
                )
                .into_any_element(),
            );
            if self.draft.command.agent.is_none() {
                fields.push(help_line("With no agent type, Farhelm won't track or resume conversations for this command.", palette).into_any_element());
            }
        }
        if let Some(agent) = self.draft.command.agent {
            fields.push(
                help_line(
                    "Put {farhelm_args} in the command where Farhelm adds its own arguments.",
                    palette,
                )
                .into_any_element(),
            );
            if let Some(hint) = crate::harness::command_hint(agent) {
                fields.push(help_line(hint, palette).into_any_element());
            }
            if !matches!(self.draft.mode, Mode::RestartWith(_)) {
                let (on_resume, on_resume_enter) = (weak.clone(), weak.clone());
                fields.push(
                    div()
                        .child(
                            Checkbox::new(
                                "launcher-resume",
                                "Resume",
                                HoverHelp::tooltip(
                                    "Enter a resume command so you can restart this session. \
                                     Farhelm also needs to know which conversation to resume.",
                                ),
                                Role::CheckBox,
                            )
                            .checked(self.draft.command.resume_on)
                            .disabled(self.hook_save_holds_form(cx))
                            .on_toggle(move |on, _, cx| {
                                let _ = on_resume.update(cx, |launcher, cx| {
                                    if launcher.hook_save_holds_form(cx) {
                                        return;
                                    }
                                    launcher.draft.choose_command_resume(on);
                                    launcher.changed(cx);
                                });
                            })
                            .on_enter(move |window, cx| {
                                let _ = on_resume_enter
                                    .update(cx, |launcher, cx| launcher.press(window, cx));
                            }),
                        )
                        .into_any_element(),
                );
            }
            if self.draft.command.resume_on {
                fields.push(
                    row(
                        "launcher-resume-command-row",
                        "Resume command",
                        self.launcher_input(
                            "launcher-resume-command",
                            &self.resume,
                            "Resume command",
                            HoverHelp::tooltip(
                                "Command used to resume a conversation on restart. Include {conversation} and {farhelm_args}.",
                            ),
                        )
                        .monospace(),
                        palette,
                    )
                    .into_any_element(),
                );
                if Input::Resume.present(&self.draft, &self.opened).read_only {
                    fields.push(self.clear_button(
                        "launcher-clear-resume",
                        "Clear resume command",
                        "Clear resume command: remove this stored resume command before editing",
                        Launcher::clear_resume,
                        cx,
                    ));
                }
            }
            fields.extend(self.changed_marker(Changed::Resume, palette));
        }
        fields
    }
}

impl Launcher {
    /// The agent chips can still be in view when the permission row has
    /// scrolled away. Keep high-risk modes in the same pinned frame as
    /// Launch, without exposing a hidden Agent draft on Command.
    fn footer_permission_label(&self) -> Option<String> {
        // Remembered YOLO already counts as displayed before the first pick
        // (R-YPHS5), so it must be visible even without a selected agent.
        if self.draft.tab != Tab::Agent
            || self
                .draft
                .agent
                .harness
                .is_some_and(LaunchHarness::is_shell)
        {
            return None;
        }
        let mode = self.displayed_permission();
        matches!(
            mode,
            Some(LaunchPermission::Yolo | LaunchPermission::Custom)
        )
        .then(|| {
            format!(
                "Permissions: {}",
                crate::permission::words::permission_display(mode)
            )
        })
    }

    /// Once the helm confirms deletion, a retained entry can no longer supply capabilities for this restart.
    /// More options and the action both need this answer, including on a press before the next frame.
    fn custom_registration(&self, id: Option<&str>, cx: &App) -> CustomRegistration {
        let Some(id) = id else {
            return CustomRegistration::default();
        };
        if self.registration_failure() == RegistrationFailure::Missing
            && self.draft.restart_custom_id() == Some(id)
        {
            CustomRegistration::Deleted
        } else {
            CustomRegistration::read(self.store.read(cx).collections(), id)
        }
    }

    /// Refresh after catalog pushes and before dispatch, including template launches prepared out of sight.
    fn refresh_custom_capabilities(&mut self, cx: &App) {
        self.draft.agent.custom_registration =
            self.custom_registration(self.draft.agent.custom_agent.as_deref(), cx);
        self.draft.command.custom_registration =
            self.custom_registration(self.draft.command.custom_agent.as_deref(), cx);
    }
}

impl Render for Launcher {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.follow_list_focus(window, cx);
        // Success, presentation of a refusal and the question's own Cancel all release the editors.
        let held = self.hook_save_holds_form(cx);
        let released = self.setup_inputs_held && !held;
        self.hold_setup_inputs(held, cx);
        if released {
            self.resume_model_retry(window, cx);
        }
        self.refresh_custom_capabilities(cx);
        // The folder check follows the folder and the host's connection as drawn (`folder_check`), and a managed
        // checkout's reads follow it the same way (`checkout`).
        self.follow_folder_check(cx);
        self.follow_checkout(window, cx);
        // Read environment history on the first draw and again when the helm forgets a container host's setups.
        // The chosen host's launch history follows its connection (`history`). The folder list forgets a list the
        // layer manager closed on its own, with its highlight (`folder_list`).
        self.follow_environment_history(cx);
        self.follow_history(cx);
        if self.settle_folder_default(cx) {
            self.sync_fields(window, cx);
        }
        // A history answer can change the untouched folder in this very frame.
        self.follow_browse(window, cx);
        // Farhelm itself may have changed the draft since the pick (the folder default, a checkout's next numbered name,
        // a custom agent's registration). That is no edit of the user's, and an edit has already emptied the queue, so
        // the comparison in `changed` starts again from here (R-4VP47).
        if !self.waiting_batches.is_empty() {
            self.draft_at_pick = Some(Box::new(self.draft.clone()));
        }
        let folder_action = self
            .default_folder_target(cx)
            .map(|target| self.default_folder_frame.capture(target, (), window));
        if folder_action.is_none() {
            self.default_folder_frame.clear();
        }
        self.follow_folder_list(window, cx);
        self.reflow_search(window, cx);
        let palette = theme::palette(cx);
        let weak = cx.weak_entity();
        let refusal = self.refusal(cx);
        let target = self.target(cx);
        // Both saves hold the footer. Only hook setup holds the rest of the form.
        // Busy buttons stay in the tab order. The choice controls only support disabled,
        // which also takes them out of the tab order for the duration of the save.
        let holding = self.answer_saving(cx);
        let restart = matches!(self.draft.mode, Mode::RestartWith(_));
        // The footer below follows the live source. An open question keeps the failed run it was asked about, whose
        // replacement by a newer one would not change a word of the warning (`FailedRunPin`).
        let source = self.source_consent(cx);
        let hook_source = self
            .hook_question
            .as_mut()
            .map_or(source, |state| state.pin_failed_run(source));
        if let Some(state) = &self.hook_question {
            state.show_launch(self, hook_source, refusal.is_none(), cx);
        }
        // The setup question holds Launch only once it is open. A press while its setting is read is kept, by click as by
        // key, so the button must not look or act busy then.
        let browsing = self.browse_pending();
        let launch_busy =
            holding || browsing || self.checking_setting() || self.hook_inline(cx).is_some();
        let launch_action = self.launch_frame.capture(self.launch_revision, (), window);
        let wake = self.wake_target(cx);
        let wake_action =
            self.wake_frame
                .capture(wake.clone(), (self.press_wakes(cx), source), window);
        let source_action = if self.ends_a_run() {
            // Keep this frame's listener to explain a refusal, but don't let a later
            // ready frame reuse its press (R-XRNS6). Mouse-down itself can settle a
            // typed model. A busy session or an unreachable host still needs a new click.
            let can_press = refusal.is_none()
                || (self.model_pending() && self.launch_refusal(true, cx).is_none());
            if launch_busy || !can_press {
                self.wake_frame.clear();
            }
            let action = SourceAction {
                consent: source,
                available: refusal.is_none() && !launch_busy,
                wakes: self.press_wakes(cx),
                launch_revision: self.launch_revision,
            };
            Some(self.source_frame.capture(action, (), window))
        } else {
            None
        };
        let yolo_source = self
            .yolo
            .as_mut()
            .map_or(source, |state| state.pin_failed_run(source));
        if let Some(state) = &self.yolo {
            let shown_checkout_wake = self
                .checkout_wake_notice(cx)
                .is_some_and(|(status, _)| status == "wake");
            state.show_launch(self, yolo_source, shown_checkout_wake, cx);
        }

        // A held destination (Replace with's and Restart with's) is shown, not edited: its folder as read-only text
        // (R-2YBBH: held fields' "editing controls are hidden", and "held agent type, host and folder stay visible";
        // R-8885F: "Folder is shown read-only").
        // A new environment's folder is its home, shown as a held destination is (R-G5A4N: "Folder is fixed to the
        // home, without Browse or recents").
        let managed_checkout = self.draft.checkout.is_some();
        let invalid_path = self.draft.folder_path_issue().is_some();
        let mut warning_anchor = None;
        let folder = if managed_checkout {
            None
        } else if self.draft.holds(Field::Destination) || self.draft.target.is_some() {
            Some(
                div()
                    .flex()
                    .items_center()
                    .min_h(ADDRESS_HEIGHT - px(2.))
                    .px(px(8.))
                    .font_family(crate::assets::TERMINAL_FONT)
                    .text_size(metrics::TEXT_MD)
                    .child(
                        HostSentence::new("launcher-folder-held")
                            .host(&HostText::from_host(self.draft.folder.value().as_str())),
                    )
                    .into_any_element(),
            )
        } else {
            // The list normally opens immediately under the input. While typing an invalid path that would
            // cover the remedy, so include the warning in the anchor in that case.
            let tracker = self
                .folder_list
                .list
                .track_anchor("launcher-folder-anchor", window, cx);
            let tracker = if invalid_path {
                warning_anchor = Some(tracker);
                None
            } else {
                Some(tracker)
            };
            let on_arrow = weak.clone();
            Some(div()
                .relative()
                // Escape leaves focus here. Let the input place the caret before reopening the list.
                .capture_any_mouse_down(cx.listener(|launcher, _, window, cx| {
                    if launcher.folder.focus_handle(cx).is_focused(window) {
                        cx.defer_in(window, |launcher, window, cx| {
                            if !launcher.folder_list.list.is_open(window, cx) {
                                launcher.folder_focused(window, cx);
                            }
                        });
                    }
                }))
                .child(
                    self.launcher_input(
                        "launcher-folder",
                        &self.folder,
                        "Folder",
                        HoverHelp::tooltip(
                            "An existing folder on the host (an absolute path or starting with ~).",
                        ),
                    )
                    .embedded()
                    .height(ADDRESS_HEIGHT - px(2.))
                    .monospace()
                    .on_vertical(move |arrow, window, cx| {
                        let _ = on_arrow
                            .update(cx, |launcher, cx| launcher.folder_arrow(arrow, window, cx));
                    }),
                )
                .children(tracker)
                .into_any_element())
        };
        // An unnamed managed checkout's name field reserves the placeholder for the `<repo>-N` it will get.
        let placeholder = if self.draft.checkout.is_none() {
            "Farhelm names it".to_owned()
        } else {
            self.checkout_name_placeholder(cx)
        };
        if placeholder != self.checkout.name_placeholder {
            self.name.set_placeholder(placeholder.clone(), window, cx);
            self.checkout.name_placeholder = placeholder;
        }
        let mut name = if self.draft.holds(Field::Name) {
            None
        } else {
            // In a managed checkout, a launch template's base name says so beside the label and, once taken, under
            // the field (`crate::templates::checkout_name`).
            let template_base = checkout_name::template_base(&self.draft);
            let caption = label_with_note("Name", "optional", palette).children(
                template_base
                    .as_ref()
                    .map(|_| checkout_name::pill(palette, window, cx)),
            );
            let taken = template_base
                .filter(|(_, taken)| *taken)
                .map(|(base, _)| checkout_name::taken_note(&base, palette, window, cx));
            let field = div()
                .flex()
                .flex_col()
                .gap(px(6.))
                // Named for tests, which find the field by where it is drawn: the row is taller than the field while
                // the pill wraps under its label.
                .child(
                    div().debug_selector(|| "launcher-name".into()).child(
                        self.launcher_input(
                            "launcher-name",
                            &self.name,
                            "Name (optional)",
                            HoverHelp::tooltip(
                                "Optional session name. Leave blank to let Farhelm name it.",
                            ),
                        )
                        .height(ADDRESS_HEIGHT),
                    ),
                )
                .children(taken);
            Some(
                row("launcher-name-row", caption, field, palette)
                    .flex_basis(px(DESTINATION_NAME_WIDTH))
                    .min_w(px(DESTINATION_NAME_WIDTH))
                    .flex_grow(0.3),
            )
        };
        // Host always has a segment. Recipe owns the other segment in a new environment, so Repository gets its
        // own row there. On an existing host Repository and Folder use the same slot.
        let environment = self.draft.target.clone();
        let recipe_builds = self.recipe_builds(palette, window, cx);
        let setup = self.setup_line(palette, cx);
        let covered = self
            .layer
            .is_some_and(|layer| layers::top_layer(window, cx) != Some(layer));
        self.template_awaits_draw = false;
        self.drawn_setup = setup.is_some() || (covered && self.drawn_setup);
        let empty_recipes = self.empty_recipes_line(palette, cx);
        self.drawn_empty_recipes = empty_recipes.is_some() || (covered && self.drawn_empty_recipes);
        self.lingering_drawn = None;
        if !covered {
            self.lingering_gone = false;
        }
        let destination_switch = self.destination_switch(cx);
        let host = self.host_control(palette, window, cx);
        let address = if let Some(target) = &environment {
            let controls = self.placement_controls(target, cx);
            let first_line = controls.recipe.map(|recipe| {
                address_line(
                    host,
                    recipe
                        .disabled(self.hook_save_holds_form(cx))
                        .address_segment()
                        .into_any_element(),
                    ("Recipe", "launcher-recipe-row"),
                    None,
                    None,
                    palette.border,
                    palette,
                )
            });
            let container_host = controls.container_host.map(|control| {
                div()
                    .flex()
                    .flex_col()
                    .gap(px(LABEL_GAP))
                    // Folder places this block in a horizontal row. A basis
                    // in the checkout stack would set its height.
                    .when(folder.is_some(), |block| {
                        block
                            .flex_grow_1()
                            .flex_basis(px(CONTAINER_HOST_MIN_WIDTH))
                            .min_w(px(CONTAINER_HOST_MIN_WIDTH))
                    })
                    .child(row(
                        "launcher-container-host-row",
                        "Container host",
                        control.disabled(self.hook_save_holds_form(cx)),
                        palette,
                    ))
                    .children(self.place_note(target, palette, cx))
                    .children(self.lingering_warning(target, cx).map(|warning| {
                        focus::track(div(), &self.lingering_region, focus::OnPress::Keep)
                            .flex()
                            .flex_col()
                            .min_w_0()
                            .child(warning)
                    }))
            });
            let rows = div()
                .flex()
                .flex_col()
                .gap(px(ROW_GAP))
                .children(first_line);
            if let Some(folder) = folder {
                // A new environment starts at its home. The short, held Folder segment leaves the host menu room
                // for its reasons and keeps the same edge and height as the editable fields around it.
                let held = div()
                    .bg(theme::color(palette.well))
                    .border_1()
                    .border_color(theme::color(palette.border))
                    .rounded(metrics::RADIUS_SM)
                    .child(folder);
                let folder = row("launcher-folder-row", "Folder", held, palette)
                    .w(px(60.))
                    .flex_none();
                // Recipe needs the full address row. The held home leaves enough room beside Container host
                // for Name to share the next row, which still wraps on a narrow window.
                rows.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_start()
                        .gap(px(ROW_GAP))
                        .children(container_host)
                        .child(folder)
                        .children(name.take()),
                )
                .into_any_element()
            } else {
                rows.children(container_host)
                    .child(row(
                        "launcher-repository-row",
                        "Repository",
                        self.repository_control(false, window, cx),
                        palette,
                    ))
                    .into_any_element()
            }
        } else if let Some(folder) = folder {
            let invalid = invalid_path || self.folder_problem(cx).is_some();
            let focused = !self.draft.holds(Field::Destination)
                && self.folder.focus_handle(cx).is_focused(window);
            let ink = if invalid {
                palette.warn
            } else if focused {
                palette.accent
            } else {
                palette.border
            };
            address_line(
                host,
                folder,
                ("Folder", "launcher-folder-row"),
                self.browse_button(palette, window, cx),
                invalid_path
                    .then(|| self.folder_problem_line(palette, cx))
                    .flatten()
                    .map(|warning| (warning, warning_anchor.map(IntoElement::into_any_element))),
                ink,
                palette,
            )
            .into_any_element()
        } else {
            let ink = if self.checkout.repository.focus_handle(cx).is_focused(window) {
                palette.accent
            } else {
                palette.border
            };
            address_line(
                host,
                self.repository_control(true, window, cx),
                ("Repository", "launcher-repository-row"),
                None,
                None,
                ink,
                palette,
            )
            .into_any_element()
        };
        let address_and_name = div()
            .flex()
            .flex_wrap()
            .items_start()
            .gap(px(ROW_GAP))
            .child(
                div()
                    .flex_grow_1()
                    .flex_basis(px(ADDRESS_MIN_WIDTH))
                    .min_w(px(ADDRESS_MIN_WIDTH))
                    .max_w_full()
                    // Environment editors use the address's full width for recipe names and unavailable reasons.
                    .when(environment.is_some(), |fields| {
                        fields.flex_basis(gpui::relative(1.))
                    })
                    .child(address),
            )
            .children(name);
        // Under the host, as the old launcher said it there as well as beside Launch: the folder was taken on the
        // installation this host row named before.
        let installation_moved = self
            .draft
            .folder_installation_moved(&self.hosts(cx))
            .then(|| {
                choices::status_line(
                    "launcher-folder-installation-note",
                    FOLDER_INSTALLATION_MOVED.to_owned(),
                    palette,
                )
            });
        // The id makes the whole Destination block one target for the bridge, labels included, so a docs screenshot
        // can crop to it (the rows' own ids, from `row`, cover it only piecewise).
        let destination = div()
            .id("launcher-destination-section")
            .flex()
            .flex_col()
            .gap(px(ROW_GAP))
            .p(px(12.))
            .bg(theme::color(palette.card))
            .border_1()
            .border_color(theme::color(palette.border_dim))
            .rounded(px(6.))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .justify_between()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        section_label("DESTINATION", palette)
                            .id("launcher-destination-heading")
                            .role(Role::Label)
                            .aria_label("Destination"),
                    )
                    .children(destination_switch),
            )
            .children(
                managed_checkout
                    .then(|| self.checkout_setup(palette, window, cx))
                    .flatten(),
            )
            .child(address_and_name)
            .children(managed_checkout.then(|| self.checkout_folder_line(palette, cx)))
            .children(managed_checkout.then(|| self.checkout_lifetime_note(palette)))
            .children(
                self.host_picker
                    .note
                    .filter(|_| environment.is_none())
                    .map(|note| {
                        choices::status_line("launcher-host-note", note.to_owned(), palette)
                    }),
            )
            .children(installation_moved)
            .children(self.replacement_folder_hint(palette, cx))
            .children(environment.as_ref().and_then(|target| {
                let note = crate::environment_ui::ProviderUi(target.provider()).launch_notice()?;
                Some(
                    div()
                        .id("launcher-environment-notice")
                        .role(Role::Label)
                        .aria_label(note)
                        .text_size(metrics::TEXT_SM)
                        .text_color(theme::color(palette.fg_2))
                        .child(note),
                )
            }))
            .children(self.preparation_note(palette, cx))
            .children(setup)
            .children(empty_recipes)
            .children(recipe_builds)
            .when(!invalid_path, |section| {
                section.children(self.folder_problem_line(palette, cx))
            })
            // Keep warnings beside the fields they describe even with 200 folders open below them.
            .children(self.browse_listing(palette, window, cx));
        let (on_tab, on_tab_enter) = (weak.clone(), weak.clone());
        let tabs = (!self.draft.holds(Field::LaunchKind)).then(|| {
            let shown_tab = self.draft.tab;
            let tabs = TabStrip::new(
                "launcher-tabs",
                "Launch kind",
                HoverHelp::tooltip("Launch an agent, a shell, or a custom command"),
            )
            .underlined()
            .tab(TabOption::new(
                "Agent",
                HoverHelp::tooltip("Start a supported agent, or a Bash or Zsh shell"),
                Tab::Agent,
            ))
            .tab(TabOption::new(
                "Command",
                HoverHelp::tooltip("Command: run a command line you type, as written"),
                Tab::Command,
            ))
            .chosen(shown_tab);
            // TabStrip has no busy state. Keep the tabs focusable but give them no
            // draft or launch action while the hook setup question holds the form.
            if self.hook_save_holds_form(cx) {
                return tabs;
            }
            tabs.on_choose(move |tab, window, cx| {
                let _ = on_tab.update(cx, |launcher, cx| {
                    if !launcher.hook_save_holds_form(cx) {
                        launcher.switch_tab(*tab, window, cx);
                    }
                });
            })
            .on_enter(move |window, cx| {
                let _ = on_tab_enter.update(cx, |launcher, cx| {
                    if launcher.hook_save_holds_form(cx) {
                        return;
                    }
                    // A template can leave focus on the inactive tab. The strip has already
                    // chosen it, but the user hasn't seen what that tab would launch.
                    if launcher.draft.tab != shown_tab || !launcher.last_frame_shows_launch() {
                        return;
                    }
                    launcher.press_after_choice(window, cx);
                });
            })
        });
        if self.draft.tab != Tab::Agent || self.draft.holds(Field::AgentType) {
            self.custom_chips_frame.clear();
        }
        let fields = match self.draft.tab {
            Tab::Agent => {
                let model = self.model_row(palette, window, cx);
                self.agent_fields(model, palette, window, cx)
            }
            Tab::Command => {
                let mut fields = self.command_fields(palette, cx);
                if self.sequence_notice_on_command
                    && let Some(notice) = &self.notice
                {
                    fields.insert(
                        0,
                        choices::status_line(
                            "launcher-choice-notice",
                            format!("Agent tab — {notice}"),
                            palette,
                        )
                        .into_any_element(),
                    );
                }
                fields
            }
        };
        let choices = div()
            .flex()
            .flex_col()
            .gap(px(ROW_GAP))
            .children(tabs)
            .children(fields);
        let results_open = self.search_open(window, cx);
        let body = div()
            .child(Self::model_release_watch(cx))
            .flex()
            .flex_col()
            .gap(px(SECTION_GAP))
            .children(self.setup_source(palette))
            .child(destination)
            .child(choices)
            .children(self.save_panel.clone());
        let wide = search::command_pane_fits(window);
        let body = if wide {
            let pane = self.command_pane(palette, window, cx);
            let scroll = scroll_handle("launcher-form-scroll".into(), window, cx);
            let form = div()
                .id("launcher-body")
                .debug_selector(|| "launcher-body".into())
                .flex_1()
                .min_w_0()
                .min_h_0()
                .py(metrics::DIALOG_PAD.0)
                .px(metrics::DIALOG_PAD.1)
                .overflow_y_scroll()
                .track_scroll(&scroll)
                .when(results_open, |form| form.opacity(0.55))
                .child(body);
            div()
                .flex()
                .size_full()
                .min_h_0()
                .child(pane)
                .child(crate::focus::scroll_region(
                    scroll_from_controls(form, &scroll),
                    &scroll,
                ))
                .into_any_element()
        } else {
            body.when(results_open, |form| form.opacity(0.55))
                .into_any_element()
        };

        // What a press has to say: the draft's own reason after a press it refused, or the helm's words refusing the
        // last launch. The helm's words are host text and are drawn escaped, as their own element.
        let lead = if restart {
            "Restart error."
        } else {
            "Not launched."
        };
        let unread_registration = self
            .draft
            .selected_custom_registration()
            .filter(|registration| registration.is_unread());
        let reason = self.alert_reason(refusal.as_ref(), cx);
        let fix = reason.as_ref().and_then(Refusal::fix).cloned().map(|link| {
            link.button(
                "launcher-refusal-fix",
                &self.open_fix,
                "Your draft stays here while you check Settings.",
            )
        });
        let has_fix = fix.is_some();
        let alert = match (reason.as_ref(), self.refused.as_ref()) {
            (Some(reason), _) => Some(reason.after(format!("{lead} "))),
            // A create or restart may have taken effect despite a lost reply (R-Q8HQG). Words
            // complete as they stand are shown without the lead too ([`RefusedLaunch::complete`]).
            (_, Some(refused)) => {
                let words = match &refused.duplicate_identity {
                    Some(duplicate) => {
                        host_text::duplicate_identity_sentence("launcher-refusal-words", duplicate)
                    }
                    None => HostSentence::new("launcher-refusal-words").host_lines(&refused.words),
                };
                Some(if refused.may_still_start || refused.complete {
                    words
                } else {
                    words
                        .prepend_text(format!("{lead} "))
                        .text(self.refusal_suffix())
                })
            }
            _ => None,
        };
        let alert = alert.map(|sentence| refusal_alert("launcher-refusal", sentence, fix, palette));
        let yolo_setting_result = self.yolo_setting_result.as_ref().map(|(_, result)| {
            refusal_alert(
                "launcher-yolo-setting-saved",
                result.words(lead),
                None,
                palette,
            )
        });
        let hook_saved = self.hook_setup_saved.map(|launch_changed| {
            let action = self.verb(cx);
            let words = if launch_changed {
                format!("Conversation tracking setup saved, but your session settings changed while saving. Review them and press {action} again.")
            } else {
                format!("Conversation tracking setup saved. Press {action} when you're ready.")
            };
            help_line_container(palette)
                .id("launcher-hook-setup-saved")
                .debug_selector(|| "launcher-hook-setup-saved".into())
                .role(Role::Status)
                .aria_label(SharedString::from(words.clone()))
                .child(words)
        });
        let registration_status = unread_registration.and_then(|registration| {
            let words = choices::custom_registration_words(registration, "")?;
            Some(
                choices::status_line("launcher-custom-registration-status", words, palette)
                    .when(*registration == CustomRegistration::Loading, |line| {
                        line.text_color(theme::color(palette.fg_1))
                    })
                    .into_any_element(),
            )
        });
        // A question usually takes the refusal's place. When Launch has to explain why the answers
        // are disabled, put its alert first in the scrolling messages and reveal it (R-Q8HQG).
        let words = self.source_warning(cx);
        let words = if self.agent_changed {
            let changed = if restart {
                "The session's main program was replaced. Close this dialog and open Restart with… again."
            } else {
                "The session's main program was replaced. Review the session before replacing it again."
            };
            Some(words.map_or_else(
                || changed.to_owned(),
                |warning| format!("{changed} {warning}"),
            ))
        } else {
            words
        };
        let mut warning = words
            .clone()
            .map(|text| Self::source_warning_line(palette, text));
        let note = self.note_element(palette);
        let save_refusal = self.save_refusal_line(palette);
        let panel = self.save_panel.as_ref().map(|panel| panel.read(cx));
        let save_feedback = panel.and_then(|panel| Self::save_feedback_line(panel, palette));
        let reveal_save =
            panel.is_some_and(SavePanel::take_feedback_reveal) && save_feedback.is_some();
        let question = self
            .yolo_inline(cx)
            .cloned()
            .map(IntoElement::into_any_element)
            .or_else(|| {
                self.sandbox_inline(cx)
                    .cloned()
                    .map(IntoElement::into_any_element)
            })
            .or_else(|| {
                self.hook_inline(cx)
                    .cloned()
                    .map(IntoElement::into_any_element)
            });
        let waiting = self.confirmation_waiting(cx);
        let reveal_wait = std::mem::take(&mut self.reveal_wait) && waiting;
        let show_alert = question.is_none() || waiting;
        let (wait_alert, alert) = if waiting {
            (alert, None)
        } else {
            (None, alert)
        };
        let shows_fix = has_fix && show_alert;
        self.drawn_fix = shows_fix || (covered && self.drawn_fix);
        // Reaching the answers can scroll the start of the question out of view. Keep what those
        // answers would stop or delete outside that scroll region (R-6DWQA).
        let pinned = if question.is_some() || self.agent_changed {
            warning.take()
        } else {
            None
        };
        let words = words.filter(|_| pinned.is_some());
        let reveal_warning = self.pinned_warning != words;
        self.pinned_warning = words;
        // A confirmed create can lack a usable session key. Keep these buttons in the scrollable
        // footer, outside the draft and its refusal (which disappears on the first edit).
        let messages = launch::unidentified(cx)
            .iter()
            .filter(|message| self.draft.mode == Mode::New || message.owner == cx.entity_id())
            .collect::<Vec<_>>();
        let multiple = messages.len() > 1;
        let copies = messages
            .into_iter()
            .enumerate()
            .rev()
            .map(|(index, message)| {
                crate::session_pane::copy_first_message(
                    format!("copy-unidentified-{}", message.id),
                    if multiple {
                        format!("Copy first message #{}", index + 1)
                    } else {
                        "Copy first message".to_owned()
                    },
                    &message.text,
                )
            })
            .collect::<Vec<_>>();
        let recovery = (!copies.is_empty()).then(|| {
            let help = if multiple {
                "Farhelm couldn't find the sessions from these launches. Your first messages may have been delivered. Check the session list before sending them again."
            } else {
                "Farhelm couldn't find the session from an earlier launch. Your first message may have been delivered. Check the session list before sending it again."
            };
            div().flex().flex_wrap().gap(px(6.))
                .child(help_line(help, palette))
                .children(copies)
        });
        let notices = (recovery.is_some()
            || save_feedback.is_some()
            || warning.is_some()
            || note.is_some()
            || hook_saved.is_some()
            || yolo_setting_result.is_some()
            || save_refusal.is_some()
            || question.is_some()
            || alert.is_some()
            || registration_status.is_some())
        .then(|| {
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .children(wait_alert)
                .children(save_feedback)
                .children(warning)
                .children(note)
                .children(hook_saved)
                .children(yolo_setting_result)
                .children(save_refusal)
                .children(registration_status)
                .children(alert.filter(|_| show_alert))
                .children(recovery)
                .children(question)
        });

        // Footer Cancel would discard the draft, so it waits for a folder read. Escape and the header's Close
        // reach the dismissal hook, which only cancels the read (R-KB711).
        let writing_setting = holding || self.template_saving(cx);
        let closing_held = writing_setting || browsing;
        let panel_writing = self
            .save_panel
            .as_ref()
            .is_some_and(|panel| panel.read(cx).has_name(cx));
        let writing = self.discards_writing(cx);
        // These replacements open controls without submitting. The coordinator still requires
        // a named replacement to be drawn and eligible in the current layer.
        crate::focus::card_replacement(&self.more_options_focus, window, cx);
        crate::focus::card_replacement(&self.save_template_focus, window, cx);
        crate::focus::card_replacement(&self.recipe_builds.open_settings, window, cx);
        let mut answers = vec![
            Button::new(
                "launcher-cancel",
                "Cancel",
                HoverHelp::tooltip("Close without starting anything"),
                Role::Button,
            )
            .tier(Tier::Neutral)
            .focus(&self.cancel_focus)
            .discards(!closing_held && (writing || panel_writing))
            .busy(closing_held)
            .on_click(on_launcher(weak.clone(), Launcher::cancel)),
        ];
        if self.draft.tab == Tab::Agent {
            answers.push(
                Button::new(
                    "launcher-reset",
                    "Reset choices",
                    HoverHelp::tooltip(if restart {
                        format!(
                            "Restore the session's current settings and clear the {}.",
                            self.draft.conversation_name()
                        )
                    } else {
                        "Clear the agent, model, and effort, restoring your saved default permissions and wrapper prefix."
                            .to_owned()
                    }),
                    Role::Button,
                )
                .tier(Tier::Ghost)
                .discards(!holding && self.reset_discards(cx))
                // Busy while the YOLO question's host write is out, as the old button was disabled while busy.
                .busy(holding)
                .on_click(on_launcher(weak.clone(), Launcher::reset_choices)),
            );
        }
        // Save as template, after Reset choices and before the main action (`save`).
        answers.extend(self.save_template_button(holding || browsing, cx));
        let verb = self.verb(cx);
        let key_ink = if refusal.is_some() || holding || browsing {
            palette.fg_2
        } else {
            palette.on_accent_dim
        };
        let help = match &refusal {
            Some(reason) => HoverHelp::line(reason.words().clone()),
            None => match self.draft.mode {
                Mode::RestartWith(_) => {
                    let lead = if self.source_working(cx) {
                        "Stop the working agent, then relaunch this session with these settings"
                    } else {
                        "Relaunch this session with these settings"
                    };
                    let mut help = HostSentence::new("launcher-restart-help").text(lead);
                    if self.uses_claude_sdk() {
                        help = help.text(". ").text(restart::CLAUDE_WARNING);
                    }
                    restart::with_job_warning(help)
                }
                Mode::ReplaceWith { .. } => crate::session_list::stop::cleanup_help(
                    "Start this session, then delete the old one and its state",
                ),
                Mode::New | Mode::Clone { .. } => HoverHelp::tooltip("Start the session"),
            },
        };
        answers.push(
            Button::new(
                "launcher-launch",
                self.action_name(&target, cx),
                help,
                Role::Button,
            )
            .content(return_key_content(verb, key_ink, palette))
            .tier(Tier::Primary)
            .refused(refusal.is_some())
            .busy(launch_busy)
            .on_click(on_launcher(weak.clone(), move |launcher, window, cx| {
                if !launcher.accepts_default_folder(folder_action.as_ref(), cx) {
                    return;
                }
                // GPUI runs the latest handler on release. The launch revision and consent in
                // wake_frame must predate mouse-down, even if applying a typed model on mouse-down
                // first made the action available.
                let saw_launch =
                    launcher.shows_launch_revision(launch_action.shown_before_press(cx));
                let shown_wake = wake_action.shown_before_press(cx);
                // A click authorizes only the source warning shown with this button. Using its
                // own snapshot lets `shown_consent` reject an unseen launch if the button was drawn
                // as unavailable or a template has applied since.
                if let Some(action) = &source_action {
                    if let Some(shown) = action.shown() {
                        let source = launcher
                            .shown_consent(shown, false, cx)
                            .filter(|_| saw_launch && shown_wake.is_some());
                        launcher.press_at(source, None, Mark::take(cx), window, cx);
                    }
                } else if saw_launch {
                    launcher.press_at(
                        None,
                        shown_wake.and_then(Option::as_ref),
                        Mark::take(cx),
                        window,
                        cx,
                    );
                }
            })),
        );
        let mut title =
            HostSentence::new("launcher-title").text(search::command_title(&self.draft.mode));
        if let Some(source) = self.source_title(cx) {
            title = title.text(" · ").host(&source);
        } else if matches!(
            self.draft.mode,
            Mode::ReplaceWith { .. } | Mode::RestartWith(_)
        ) {
            let (source, _) = self.untitled_source(cx);
            title = title.text(" · ").line(&source.into());
        }
        let (command, guidance, command_anchor) =
            self.command_header(writing && !panel_writing, palette, window, cx);
        let pane = self.command_pane_active(window, cx);
        // The header acts on one layer at a time. Announce the same step its
        // dismissal hook will take, even when the button stays in place.
        let (close_label, close_help) = if self.search_open(window, cx) {
            ("Close search results", "Close search results")
        } else if pane {
            ("Clear highlighted item", "Clear the highlighted item")
        } else if self.save_panel.is_some() {
            (
                "Close Save as template",
                "Return to the session launcher without saving",
            )
        } else if self.browse_open() {
            (
                "Cancel browsing",
                "Close the folder browser and keep the path in Folder",
            )
        } else {
            ("Close session launcher", "Discard this session setup")
        };
        let layer = self.layer;
        // Across the top of the launcher, pinned while the body scrolls, as the old sticky banner was.
        let escalation = self.escalation_band(holding, palette, window, cx);
        let mut frame = DialogFrame::new("launcher", title, body, answers)
            .footer_height(self.footer_height.clone(), self.model_field.press_held())
            .heading_control(command, guidance, Some(command_anchor))
            .width(px(WIDTH))
            .flat_margin_when_wide()
            .close(
                close_label,
                HoverHelp::tooltip(close_help),
                writing_setting,
                move |_, window, cx| {
                    if let Some(layer) = layer {
                        layers::dismiss(layer, window, cx);
                    }
                },
            )
            // Close puts away one part at a time, so a double-click must not go on to discard the draft.
            .close_first_click_only()
            // A Linux mouse-down would blur the field and dismiss the results before mouse-up
            // ran the hook. The narrow popover's anchor already includes Close.
            .close_keeps_focus_on_press(pane)
            .close_discards(
                !closing_held
                    && !pane
                    && if self.save_panel.is_some() {
                        panel_writing
                    } else {
                        writing && !self.browse_open()
                    },
            );
        let wake_label = self
            .chosen_host(cx)
            .filter(|host| self.draft.can_wake(host))
            .map(phase::host_words);
        let permission = self.footer_permission_label();
        if wake_label.is_some() || permission.is_some() {
            let mut labels = div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_end()
                .gap(px(8.));
            if let Some(words) = wake_label {
                // A long name or scrolled Restart with…/Replace with… body can
                // hide the host picker at the top. Keep the sleeping phase
                // visible beside the footer action in every mode that can wake
                // the host, without changing `wake_target`'s click-guard rules.
                let label = format!("Host: {words}");
                labels = labels.child(
                    div()
                        .id("launcher-wake-phase")
                        .debug_selector(|| "launcher-wake-phase".into())
                        .role(Role::Label)
                        .aria_label(label.clone())
                        .flex_none()
                        .text_size(metrics::TEXT_SM)
                        .text_color(theme::color(palette.fg_1))
                        .child(label),
                );
            }
            if let Some(label) = permission {
                labels = labels.child(
                    div()
                        .id("launcher-footer-permission")
                        .debug_selector(|| "launcher-footer-permission".into())
                        .role(Role::Label)
                        .aria_label(label.clone())
                        .flex_none()
                        .text_size(metrics::TEXT_SM)
                        .text_color(theme::color(palette.danger))
                        .child(label),
                );
            }
            frame = frame.footer_actions(labels);
        }
        if wide {
            // Two independent scroll viewports need the same finite space between the pinned header and actions.
            // Give the inline Save panel room in a tall window, and let the frame cap it to the current viewport.
            let height = if self.save_panel.is_some() {
                1000.
            } else {
                704.
            };
            frame = frame.fixed_height(px(height)).split_body();
        }
        if let Some(warning) = pinned {
            frame = frame.footer_band(warning, reveal_warning);
        }
        if let Some(notices) = notices {
            frame = frame.notices(notices).notices_below();
            if reveal_wait || reveal_save {
                frame = frame.notices_from_start();
            }
            // Name the region for what it holds when it takes focus itself. The user can also page
            // back through the question from an answer. See R-930QX if that hides the focused answer.
            frame = frame.notices_stop(if self.sandbox_inline(cx).is_some() {
                "Creation confirmation"
            } else {
                "Launch messages"
            });
        }
        if let Some(escalation) = escalation {
            frame = frame.top_band(escalation);
        }
        frame
    }
}

impl Launcher {
    /// This launcher's banner ([`Note::Banner`]) as drawn at the top of the notices region, in the old
    /// `.partial-template-banner` look (a warning-colored edge on the left, the raised background and the ordinary ink,
    /// the words in bold). A template refusal note sits below the command field (`view::search`).
    fn note_element(&self, palette: &theme::Palette) -> Option<AnyElement> {
        let sentence = match self.note.as_ref()? {
            Note::Refusal(_)
            | Note::WakeRefusal(_)
            | Note::StaleAnswer(_)
            | Note::TemplateDropped => return None,
            Note::Banner(sentence) => sentence,
        };
        Some(
            div()
                .id("launcher-banner")
                .debug_selector(|| "launcher-banner".into())
                .role(Role::Alert)
                .aria_label(sentence.accessible_name())
                .py(px(14.))
                .px(px(16.))
                .border_l(px(3.))
                .border_color(theme::color(palette.warn))
                .rounded(metrics::RADIUS_MD)
                .bg(theme::color(palette.bg_2))
                .text_color(theme::color(palette.fg_0))
                .font_weight(FontWeight::SEMIBOLD)
                .child(sentence.clone())
                .into_any_element(),
        )
    }
}

/// Browse and checkout preview both go through the host connection. A duplicate ID refusal
/// can arrive in place of a folder error, with the ID already escaped in the plain reply.
fn folder_read_error(id: &'static str, failure: &crate::operations::SendFailure) -> HostSentence {
    match &failure.duplicate_identity {
        Some(duplicate) => host_text::duplicate_identity_sentence(id, duplicate),
        None => HostSentence::new(id).host(&failure.words),
    }
}

/// `.launch-composer-refusal-alert` under `id`, saying `sentence`: a bordered alert with a warning sign, in the warning
/// colors (red is kept for danger in the launcher). The press's reason and the helm's words use it. `action`, the button
/// that opens the setting the reason names, follows the words on their line, or goes below them when there is no room.
///
/// The sign and the words are one item, so that the button, which is taller than a line, is centered on both. The sign
/// stays at the first line when the words wrap.
///
/// The words are announced when they appear or change, not when a press is refused again for the reason already shown.
fn refusal_alert(
    id: &'static str,
    sentence: HostSentence,
    action: Option<Button>,
    palette: &theme::Palette,
) -> AnyElement {
    div()
        .id(id)
        .debug_selector(move || id.into())
        .role(Role::Alert)
        .aria_label(sentence.accessible_name())
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .py(px(8.))
        .px(px(10.))
        .border_1()
        .border_color(theme::color(palette.warn_border))
        .rounded(metrics::RADIUS_MD)
        .bg(theme::color(palette.warn_bg_dim))
        .text_size(metrics::TEXT_MD)
        .text_color(theme::color(palette.warn_bright))
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(8.))
                .min_w_0()
                .child(div().flex_none().child("⚠"))
                .child(div().min_w_0().child(sentence.announced(Live::Polite))),
        )
        .children(action)
        .into_any_element()
}

/// Keep the phase outside the name's direction isolate everywhere the launcher repeats the label.
/// A recent setup can also name a new environment, which has no connection phase yet.
#[derive(Clone, Debug, PartialEq)]
pub struct HostLabel {
    name: HostText,
    phase: Option<&'static str>,
}

impl From<HostText> for HostLabel {
    fn from(name: HostText) -> Self {
        Self { name, phase: None }
    }
}

impl HostLabel {
    /// Restart with gets the name from its session even when the registry supplies the phase.
    fn with_phase(name: HostText, host: &HostView) -> Self {
        Self {
            name,
            phase: (!matches!(host.state, HostStateView::Connected { .. }))
                .then(|| phase::host_words(host)),
        }
    }

    /// Search the unescaped spelling, including matches that span the name and the phase.
    /// The combined key never reaches a display or accessible name.
    pub(super) fn matches_query(&self, lower: &str) -> bool {
        self.search_text().to_ascii_lowercase().contains(lower)
    }

    /// Recent queries can match the host and phase alongside other saved fields.
    /// Keep the raw name here so an escape drawn by the view never becomes a search term.
    pub(super) fn search_text(&self) -> String {
        let name = self.name.raw();
        match self.phase {
            Some(phase) => format!("{name} ({phase})"),
            None => name.to_owned(),
        }
    }

    /// Only the name is host text. The app supplies the parentheses and their contents.
    pub(super) fn append_to(&self, sentence: HostSentence) -> HostSentence {
        self.append_phase(sentence.host(&self.name))
    }

    /// The compact recent row uses the terminal face for the name but shares the same suffix.
    fn append_phase(&self, sentence: HostSentence) -> HostSentence {
        match self.phase {
            Some(phase) => sentence.text(format!(" ({phase})")),
            None => sentence,
        }
    }
}

/// The registered host's display name, with its phase while disconnected.
pub(super) fn host_name_with_phase(host: &HostView) -> HostLabel {
    HostLabel::with_phase(display_name(host), host)
}

impl Launcher {
    /// A visible press or ready quick-launch shortcut authorizes waking its existing destination. The draft's other
    /// refusal checks still run first so a missing argument or invalid destination cannot start the host.
    fn begin_host_wake(
        &mut self,
        yolo_consent: Option<&YoloTarget>,
        source: SourceConsent,
        mark: Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        // A wake always ends the connection that authorized an identity-less answer.
        if matches!(yolo_consent, Some(YoloTarget::Connection { .. }))
            || launch::waking(cx)
            || self.refusal(cx).is_some()
        {
            return false;
        }
        let Some(host) = self
            .chosen_host(cx)
            .filter(|host| self.draft.can_wake(host))
            .cloned()
        else {
            return false;
        };
        if self.quick_launch_unseen
            && self.draft.folder_default_waiting()
            && self.settle_folder_default(cx)
        {
            self.sync_fields(window, cx);
        }
        if !launch::wake::start(
            cx.entity(),
            &self.draft,
            &host,
            yolo_consent.is_some(),
            source,
            mark,
            window,
            cx,
        ) {
            return false;
        }
        self.retire_checkout_root_refresh();
        // A visible press authorizes the folder shown at the time. Once the wake is sent,
        // a new connection's history must not replace that folder with a different default.
        if !self.quick_launch_unseen && self.draft.folder_default_waiting() {
            self.draft.settle_folder_default(
                Some(self.draft.folder.value().to_owned()),
                Install::of(&host),
            );
        }
        self.hide(window, cx);
        true
    }

    /// A fresh connection has arrived. Use the regular folder/default/preview pipeline with the launch's original
    /// permission and focus mark. A hidden launcher that waits after this retains its wake's destination hold.
    pub(in crate::launcher) fn continue_after_wake(
        &mut self,
        yolo_consent: Option<Install>,
        source: SourceConsent,
        mark: Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if yolo_consent.is_none() && self.quick_launch_unseen && self.draft.folder_default_waiting()
        {
            return self.start_or_wait_for_folder(mark, window, cx);
        }
        let answer = yolo_consent.map(|installation| YoloAnswer {
            consent: Some(YoloTarget::Installation(installation)),
            checkout: None,
        });
        self.submit_or_wait_for_preview(answer, source, mark, window, cx)
    }

    /// An unsuccessful preparation has sent no create or restart. Keep its reason for the mode's usual alert when
    /// restoring the form for the original press.
    pub(in crate::launcher) fn wake_refused(
        &mut self,
        reason: impl Into<Refusal>,
        cx: &mut Context<Self>,
    ) {
        self.launch_dropped(Note::WakeRefusal(reason.into()), cx);
    }

    /// End the launch under way with `why` beside the action.
    fn launch_dropped(&mut self, why: Note, cx: &mut Context<Self>) {
        self.drop_waiting_launch(cx);
        self.note = Some(why);
        cx.notify();
    }

    /// End every launch still waiting, for its folder, its checkout (R-QHP63) or the setup setting (R-P8CTX), because the
    /// user is about to read that their last press started nothing. After that only a new press may start a session. It
    /// says nothing itself: the caller shows the reason, where that press was made. An edit goes through
    /// [`Launcher::cancel_checkout_launch`] and [`Launcher::cancel_press_during_read`] instead, which say that the launch
    /// was canceled.
    fn drop_waiting_launch(&mut self, cx: &mut App) {
        self.folder_wait = None;
        self.disarm_checkout_launch(cx);
        self.drop_press_during_read();
    }

    fn registration_failure(&self) -> RegistrationFailure {
        self.refused
            .as_ref()
            .map_or(RegistrationFailure::Unrelated, |reply| reply.registration)
    }

    /// Neither an edit nor a new press changes the held ID. Keep the helm's evidence until the ID returns.
    fn forget_draft_refusal(&mut self) {
        if self.registration_failure() != RegistrationFailure::Missing {
            self.refused = None;
        }
    }

    /// The push can precede the reply (R-6XCCZ). Check on both, even while hidden. A failed read retains
    /// the old entry, so finding the ID alone cannot tell us that the user has registered the agent again.
    fn reconcile_registration(&mut self, cx: &App) {
        let Some(reply) = &mut self.refused else {
            return;
        };
        if reply.registration != RegistrationFailure::Missing {
            return;
        }
        let catalog = self.store.read(cx).collections();
        if catalog
            .meta(Collection::CustomAgents)
            .is_some_and(|meta| meta.availability == Availability::Available)
            && self
                .draft
                .restart_custom_id()
                .is_some_and(|id| catalog.get::<CustomAgent>(id).is_some())
        {
            reply.registration = RegistrationFailure::Restored;
        }
    }

    /// Which refusal owns the alert and its Settings link. An ended preparation takes precedence over the draft.
    /// The catalog has its own status even before a press, so leave that reason out of the alert.
    fn alert_reason(&self, refusal: Option<&Refusal>, cx: &App) -> Option<Refusal> {
        match &self.note {
            Some(Note::WakeRefusal(reason)) => Some(reason.clone()),
            Some(Note::StaleAnswer(stale)) => Some(stale.refusal(self.verb(cx))),
            _ if self.pressed => {
                let registration_reason = self
                    .draft
                    .selected_custom_registration()
                    .filter(|registration| registration.is_unread())
                    .and_then(|registration| registration.refusal(""));
                refusal
                    .filter(|reason| {
                        Some(reason.words()) != registration_reason.map(Line::from).as_ref()
                    })
                    .cloned()
            }
            _ if self.registration_failure() == RegistrationFailure::Missing => {
                let id = self.draft.restart_custom_id()?;
                let reason = deleted_refusal(id, "launcher-refusal-words", self.draft.tab);
                Some(Refusal::from(reason).fixed_at(CustomRegistration::Deleted.restart_fix(id)))
            }
            // A notice still owes the user the last error (R-G2CDR). Give the session row's short
            // explanation and offer only the fix the live draft still needs, if any.
            _ if self.registration_failure() == RegistrationFailure::Restored => {
                let id = self.draft.restart_custom_id()?;
                let reason = HostSentence::new("launcher-refusal-words")
                    .text(deleted_outcome(self.draft.tab))
                    .text(" ")
                    .mono(&HostText::from_host(id));
                Some(Refusal::from(reason).fixed_at(refusal.and_then(Refusal::fix).cloned()))
            }
            _ => None,
        }
    }

    /// Check the last frame against the state that will draw the next one. In particular, a push can take the link
    /// away under Settings just before a saving close. The layer's fallback may not even be drawn yet, so the close
    /// must get to name it again for the next frame (R-RW94D).
    fn check_settings_buttons(&mut self, window: AnyWindowHandle, cx: &mut Context<Self>) {
        self.reconcile_registration(cx);
        if self.layer.is_none() {
            return;
        }
        // Once the user has seen the error or tried again, the current refusal owns the alert.
        if (self.drawn_fix || self.pressed)
            && self.registration_failure() == RegistrationFailure::Restored
        {
            self.refused = None;
            self.pressed = true;
            cx.notify();
        }
        if self.drawn_fix {
            // Refresh after retiring the marker. Otherwise the Command tab would still see Deleted on the
            // draft when deciding whether the Settings button will disappear.
            self.refresh_custom_capabilities(cx);
            let reason = self.alert_reason(self.refusal(cx).as_ref(), cx);
            if reason.as_ref().and_then(Refusal::fix).is_none() {
                self.prefer_safe_control(window, cx);
                return;
            }
        }
        if (self.drawn_setup && self.setup_needed(theme::palette(cx), cx).is_none())
            || (self.drawn_empty_recipes && self.empty_recipes(cx).is_none())
        {
            self.prefer_safe_control(window, cx);
        }
    }

    /// Settings closed, whoever opened it: bring what it may have changed up to date (R-9BKQW). Recipes, custom agents
    /// and hosts are pushed, so a refusal about them follows on its own. What is left:
    ///
    /// - The Tensorlake account is not pushed, so it is read again ([`placement::reread_account`]).
    /// - A wake refusal is not worked out again, since the press it answers is over. One that names a setting has served
    ///   its purpose once the user has been there, and the next Launch says it again if it still holds. A launcher
    ///   hidden behind its waiting notice keeps it: the notice sends the user there to read why
    ///   (R-G2CDR).
    /// - The checkout folder is read again only while a managed checkout is waiting for one to be set, because every
    ///   reread makes Launch wait for a new preview. It never focuses the inline field. Without a managed checkout,
    ///   `needs_root` still answers for a plain folder's host.
    ///
    /// Settings returns focus itself. If the button is going away, name a fallback before the next draw.
    fn settings_closed(&mut self, window: AnyWindowHandle, cx: &mut Context<Self>) {
        placement::reread_account(cx.weak_entity(), window, cx);
        if self.layer.is_some()
            && matches!(&self.note, Some(Note::WakeRefusal(reason)) if reason.fix().is_some())
        {
            self.note = None;
            cx.notify();
        }
        if self.draft.checkout.is_some() && self.needs_root(cx) == Some(true) {
            self.recheck_checkout_root(cx);
        }
        self.check_settings_buttons(window, cx);
    }
}
