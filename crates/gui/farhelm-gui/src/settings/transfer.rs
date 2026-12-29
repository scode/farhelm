//! Settings → Export & import: saving this helm's configuration to a file, and replacing it from one, so a user can
//! move Farhelm from one machine to another without setting everything up again by hand.
//!
//! `CONTRACT/settings-and-preferences.md` has the rules this page keeps (from R-AP3N5's section list to the flow's own
//! rule), `CONTRACT/destructive-consent.md` the import question's (R-D49ES), and the helm's routes behind it are in
//! `crates/farhelm-helm/CONTRACT.md`. Here's the TLDR:
//!
//! - **Export.** Credentials and SSH host tunnels each require a separate opt-in whenever Settings opens. **Export
//!   configuration…** asks for a destination in the system's Save panel and then has the helm client write the
//!   helm's bundle there. The file is written only once the helm's whole answer has arrived; nothing is left behind on
//!   a failure (R-BX66A). A danger banner says what the file then holds in the clear, and the line under the button
//!   says where the file went, or why it was not written.
//! - **Import, step one: inspect.** **Import configuration…** asks for a file in the system's Open panel, sends it to
//!   the helm to inspect, and asks the import question only from that inspection, which is what says what the file
//!   holds and which version wrote it. Nothing changes before the user answers. The question is the centered, fallible kind
//!   ([`prompt::ask_fallible`]): it starts on Cancel (R-4PAGG), its confirming answer is danger-tier, and a refusal
//!   keeps it open with the helm's reason (R-D49ES).
//! - **Import, step two: replace.** The answer authorizes only the inspected file: the import request carries the
//!   inspection's SHA-256, frozen into the question, and accepts a version mismatch only from the question that warned
//!   about it. The operation store runs the request on its key ([`OpKey::config_import`]) as [`Work::ImportConfig`],
//!   so the launcher refuses a launch meanwhile (R-0762X) and the key is freed when the request ends even if this
//!   page is gone. In turn, the app refuses an import during a launch, a host-registry change, work a close waits
//!   for or a cache clear started since Settings opened. An unanswered recipe Delete, a Tensorlake key question
//!   or a leftover list's Delete question or pending Delete also blocks import (R-818J3). An import
//!   that did, or may have, replaced the configuration resets every lazily loaded Settings section and the choices
//!   that save at once ([`SettingsDialog::configuration_replaced`]), so each reads what the helm now holds the next
//!   time it shows. It also clears the attention list's earlier Always update failure (R-Q69SB) and closes the
//!   question. Only a refusal before anything changed keeps the question open. The line under Import keeps the reason
//!   after Cancel. Export keeps its own line even through an import.
//!
//! Everything the bundle says about itself (its version, the names of what blocks an import) and every local path is
//! untrusted display text: it reaches the screen and assistive technology only as [`HostText`] (R-07RYQ), never
//! formatted into the app's own strings.
//!
//! [`Progress`] keeps Settings modal from the button press through the native panel, the import question and
//! any terminal failure. A failure replaces progress in that same dialog. Opening another one could steal focus
//! after intervening input (R-51X61). The system can leave the panel up after a reset, so the app holds its
//! wait ([`PanelWaits`]). A choice made there after reset does nothing and posts a notice.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use farhelm_helm_client::{TransferError, Transfers};
use farhelm_proto::gui_api::config_bundle::{
    ConfigBundleCounts, ConfigBundleInspection, ConfigImportBlocker, ConfigImportResult,
    ExportConfigRequest, MAX_BUNDLE_BYTES,
};
use gpui::{
    AnyWindowHandle, App, AppContext as _, Context, Div, ElementId, Entity, FocusHandle,
    FontWeight, Global, InteractiveElement as _, IntoElement, ParentElement as _,
    PathPromptOptions, Render, Role, SharedString, Stateful, StatefulInteractiveElement as _,
    Styled as _, Task, WeakEntity, Window, div, px,
};

use super::{Section, SettingsDialog, card, choices};
use crate::components::{Button, Checkbox, DialogFrame, HoverHelp, Tier};
use crate::focus::{self, Mark};
use crate::host_text::{self, HostSentence, HostText};
use crate::layers::{self, Dialog, Dismissal, LayerId, Subject};
use crate::notices::{self, DroppedTransfer, Notice};
use crate::operations::{NotStarted, OpKey, Work};
use crate::prompt::{self, Answer, Attempt, Question};
use crate::session;
use crate::theme::{self, metrics};

// ---- Words and element ids -------------------------------------------------------------------------------------------

/// The Include credentials checkbox's element id, which settings search lands on.
pub(super) const CREDENTIALS_ID: &str = "settings-transfer-credentials";
/// The checkbox's label: the approved wording, which names the risk in the label itself.
pub(super) const CREDENTIALS_LABEL: &str = "Include credentials (unencrypted)";
/// The checkbox's hover help.
pub(super) const CREDENTIALS_TOOLTIP: &str = "Put the saved secrets in the exported file, unencrypted. Starts unchecked each time Settings opens.";
/// The danger banner drawn while the checkbox is checked: what an export with credentials holds in the clear.
pub(super) const CREDENTIALS_WARNING_TITLE: &str = "Not encrypted.";
pub(super) const CREDENTIALS_WARNING: &str = "Anyone with this file can read the saved secrets inside it. This \
     export will include:";
/// The banner's list, one line each, as the approved copy lists them.
pub(super) const CREDENTIALS_INCLUDED: [&str; 3] = [
    "Named credentials in Settings → Credentials (GitHub tokens and API endpoint tokens)",
    "Your Tensorlake API key",
    "Your ntfy access token and ntfy topic",
];
pub(super) const CREDENTIALS_DELETE: &str =
    "Delete the exported file once you have finished moving it to your new machine.";
const CREDENTIALS_WARNING_ID: &str = "settings-transfer-credentials-warning";

/// Keep the consequence visible even before opting in. The same words serve as hover help and search terms.
pub(super) const TUNNELS_HELP: &str = "After import, SSH hosts with tunnels can reach the configured local services on your new machine while connected.";
pub(super) const TUNNELS_ID: &str = "settings-transfer-tunnels";
pub(super) const TUNNELS_LABEL: &str = "Include SSH host outbound tunnels";

/// The export button's element id, which settings search lands on.
pub(super) const EXPORT_ID: &str = "settings-transfer-export";
pub(super) const EXPORT_LABEL: &str = "Export configuration…";
const EXPORT_TOOLTIP: &str = "Save this Farhelm's configuration to a file";
/// The export card's heading and its explanation: what the file holds and what it leaves out.
const EXPORT_HEADING: &str = "Export configuration";
pub(super) const EXPORT_HELP: &str = "Saves a file you can import on another machine. It includes preferences, \
     remote SSH hosts, launch templates, checkout settings, \
     custom agents, recipes, alert settings and recent GitHub repositories. The file leaves out local and remote \
     sessions (including their groups, pins and their order, mutes and read marks), recent folders, this machine's identity and \
     per-app settings such as automatic updates and window layout.";
const EXPORT_HELP_ID: &str = "settings-transfer-export-help";
/// The same-version warning's lead; [`version_warning`] adds this build's version.
pub(super) const VERSION_WARNING_TITLE: &str = "Same version only (for now):";
const VERSION_WARNING_ID: &str = "settings-transfer-version-warning";

/// The import button's element id, which settings search lands on.
pub(super) const IMPORT_ID: &str = "settings-transfer-import";
pub(super) const IMPORT_LABEL: &str = "Import configuration…";
const IMPORT_TOOLTIP: &str = "Choose an exported configuration file. Farhelm shows its contents and asks before replacing anything.";
const IMPORT_HEADING: &str = "Import configuration";
pub(super) const IMPORT_HELP: &str = "Importing replaces all configuration on this Farhelm. This machine's host \
     identity and any running local sessions stay as they are. Remote SSH hosts still managed by your old machine \
     will show Take over in Hosts.";
const IMPORT_HELP_ID: &str = "settings-transfer-import-help";

pub(super) const EXPORT_CARD_ID: &str = "settings-transfer-export-card";
pub(super) const IMPORT_CARD_ID: &str = "settings-transfer-import-card";
pub(super) const EXPORT_OUTCOME_ID: &str = "settings-transfer-export-outcome";
pub(super) const IMPORT_OUTCOME_ID: &str = "settings-transfer-import-outcome";

/// The file name the Save panel suggests. It carries the version because importing is only guaranteed on the same one.
fn suggested_name() -> String {
    format!(
        "farhelm-configuration-{}.tar.gz",
        farhelm_proto::BUILD_VERSION
    )
}

/// The same-version warning on the export card, with this build's version, which is the app's own text.
pub(super) fn version_warning() -> String {
    format!(
        "Importing is only supported on another Farhelm running version {}. Cross-version imports aren't guaranteed \
         yet.",
        farhelm_proto::BUILD_VERSION
    )
}

// ---- The page's state ----------------------------------------------------------------------------------------------

/// A control on this page that settings search can land on ([`super::search::Target::Transfer`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Control {
    Credentials,
    Tunnels,
    Export,
    Import,
}

/// Each transfer has its own result, even for failures shared by both paths (the native panel, the chosen
/// path or a missing connection).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Card {
    Export,
    Import,
}

/// Restore focus before revealing the line. Otherwise the scroll to the opener can hide a long result.
/// Preflight failures have no dialog to close and cancellation has no new line to show.
pub(super) struct LineEvent {
    close: Option<LayerId>,
    reveal: Option<Card>,
}

impl gpui::EventEmitter<LineEvent> for Transfer {}

/// The scroll needs the whole line's bounds, including the part below the fold.
pub(super) type LineMeasurement = Rc<Cell<Option<gpui::Bounds<gpui::Pixels>>>>;

impl Card {
    fn button(self) -> Control {
        match self {
            Self::Export => Control::Export,
            Self::Import => Control::Import,
        }
    }

    fn outcome_id(self) -> &'static str {
        match self {
            Self::Export => EXPORT_OUTCOME_ID,
            Self::Import => IMPORT_OUTCOME_ID,
        }
    }
}

/// What the dialog shows. The question covers it through replacement, including any retry.
enum Phase {
    Choosing,
    Exporting,
    Inspecting,
    Asking,
    Importing,
    Failed(HostSentence),
}

/// Keep the same progress dialog underneath the import question. An uncertain replacement leaves
/// no route back to the question that authorized it. Only an acknowledgement is available here.
struct Progress {
    card: Card,
    phase: Phase,
    ok: prompt::ActionFrame<()>,
}

/// Only the progress dialog knows when the user has seen the failure. Its owner closes it.
struct Acknowledged;
impl gpui::EventEmitter<Acknowledged> for Progress {}

impl Progress {
    /// Enter on the container and a press on OK must both begin after the failure was shown.
    /// The question has its own presentation check for the answers while it covers this dialog.
    fn acknowledge(&self, cx: &mut Context<Self>) {
        if self
            .ok
            .current()
            .is_some_and(|action| action.shown_before_press(cx).is_some())
        {
            cx.emit(Acknowledged);
        }
    }
}

impl Render for Progress {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = theme::palette(cx);
        let title = match self.card {
            Card::Export => EXPORT_HEADING,
            Card::Import => IMPORT_HEADING,
        };
        let words = match &self.phase {
            Phase::Choosing => match self.card {
                Card::Export => "Choose where to save the file…",
                Card::Import => "Choose a file to import…",
            },
            Phase::Exporting => "Exporting…",
            Phase::Inspecting => "Checking the file…",
            Phase::Asking => "Review the file before importing.",
            Phase::Importing => "Importing…",
            Phase::Failed(reason) => {
                self.ok.capture((), (), window);
                let ok = Button::new(
                    "settings-transfer-ok",
                    "OK",
                    HoverHelp::tooltip("Return to Export & import"),
                    Role::Button,
                )
                .tier(Tier::Primary)
                .first_click_only(true)
                .on_click(cx.listener(|progress, _, _, cx| progress.acknowledge(cx)));
                let message = choices::outcome_line(
                    "settings-transfer-error",
                    Role::Alert,
                    theme::color(palette.danger),
                )
                .aria_label(reason.accessible_name())
                .child(
                    reason
                        .clone()
                        .with_id("settings-transfer-error-text")
                        .named_by_parent(),
                );
                return DialogFrame::new("settings-transfer-dialog", title, message, vec![ok])
                    .scroll_stop(match self.card {
                        Card::Export => "Export error",
                        Card::Import => "Import error",
                    });
            }
        };
        let message = choices::outcome_line(
            "settings-transfer-progress",
            Role::Status,
            theme::color(palette.fg_1),
        )
        .aria_label(words)
        .child(words);
        DialogFrame::new("settings-transfer-dialog", title, message, vec![])
    }
}

/// How the outcome line draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tone {
    /// Finished: the quiet ink, as a status.
    Done,
    /// Refused or failed: the danger ink, as an alert.
    Failed,
}

/// The Export & import page, made the first time the section shows in an opening of Settings
/// ([`SettingsDialog::show`]) and kept until Settings closes. An import does not reset it, since it is the page the
/// user is on.
pub(super) struct Transfer {
    /// The Settings dialog this page belongs to: what it asks whether other Settings work is out, what it names the
    /// unsaved drafts from, and what it resets after an import.
    dialog: WeakEntity<SettingsDialog>,
    /// The panel and inspection complete without a window at hand. Both check what covers this dialog.
    window: AnyWindowHandle,
    /// Both opt-ins live only for this opening of Settings.
    options: ExportConfigRequest,
    /// The choices Export was last drawn with, and whether the window has shown them. Only this page's own render
    /// replaces it, so the dialog clears it on a frame that draws something else ([`Self::undrawn`]).
    export_frame: prompt::ActionFrame<ExportConfigRequest, bool>,
    credentials_focus: FocusHandle,
    tunnels_focus: FocusHandle,
    export_focus: FocusHandle,
    import_focus: FocusHandle,
    /// Present from the button press until the native panel or question is cancelled, the operation
    /// succeeds, or the user acknowledges a terminal failure.
    progress: Option<(LayerId, Entity<Progress>)>,
    /// A new transfer replaces only its own card's outcome.
    export_outcome: Option<(HostSentence, Tone)>,
    import_outcome: Option<(HostSentence, Tone)>,
    /// Each button shares its scroll region with the line below it. The reveal needs both sets of bounds
    /// when they won't fit together.
    pub(super) export_line: LineMeasurement,
    pub(super) import_line: LineMeasurement,
    /// Cancel and Escape close the question without running an answer. Both must release the dialog underneath.
    _import_closed: Option<gpui::Subscription>,
    /// The export or inspection that is out, with its follow-up. Held here, so when the page goes it drops, and with it
    /// the helm client's request (an export then writes nothing). The wait for a panel is not here but in
    /// [`PanelWaits`], and the import itself belongs to the operation store.
    _work: Option<Task<()>>,
}

// ---- The file panels ------------------------------------------------------------------------------------------------

/// The waits for the Save and Open panels this page opened, owned by the app instead of the page (R-YBFYG).
///
/// The system can leave a panel on screen, and usable, after a reset has retired the UI session.
/// A wait that went with the page or the session would drop what the user then chooses without a word (R-97RYH). This
/// is an exception to the operation store owning the waits that outlive a view (R-6HJWY, R-PFA82). It holds no helm
/// state, not even the client the transfer will use.
///
/// There can be several: Settings can be opened again, and ask for a file again, while an old panel is still up. A
/// finished wait stays until the next one is added.
#[derive(Default)]
struct PanelWaits(Vec<Task<()>>);

impl Global for PanelWaits {}

impl PanelWaits {
    /// Keep `wait` running until its panel is answered, whatever happens to the page.
    fn hold(wait: Task<()>, cx: &mut App) {
        let waits = &mut cx.default_global::<PanelWaits>().0;
        waits.retain(|wait| !wait.is_ready());
        waits.push(wait);
    }
}

/// A panel that `page` opened was answered. Returns the page and the chosen path when the transfer can go on.
///
/// With the page still there, a cancel or a panel error settles it. With the page gone, a choice or an error posts the
/// notice for `gone`, since nothing else is left to say that nothing happened; a cancel asked for nothing and says
/// nothing. A panel that went away without an answer counts as a cancel. A page whose dialog has gone counts as gone
/// too: nothing would show what came of the transfer.
pub(super) fn answered<E: std::fmt::Display, Gone>(
    answer: Result<Result<Option<PathBuf>, E>, Gone>,
    page: &WeakEntity<Transfer>,
    gone: DroppedTransfer,
    cx: &mut App,
) -> Option<(Entity<Transfer>, PathBuf)> {
    let page = page
        .upgrade()
        .filter(|page| page.read(cx).dialog.upgrade().is_some());
    match (answer, page) {
        (Ok(Ok(Some(path))), Some(page)) => return Some((page, path)),
        (Ok(Err(error)), Some(page)) => {
            let card = match gone {
                DroppedTransfer::ExportAfterClose => Card::Export,
                DroppedTransfer::ImportAfterClose | DroppedTransfer::ImportCovered => Card::Import,
            };
            page.update(cx, |page, cx| {
                page.panel_failed(card, &error.to_string(), cx)
            });
        }
        (Ok(Ok(None)) | Err(_), Some(page)) => page.update(cx, |page, cx| page.finish(None, cx)),
        (Ok(Ok(Some(_)) | Err(_)), None) => notices::post(Notice::TransferDropped(gone), cx),
        (Ok(Ok(None)) | Err(_), None) => {}
    }
    None
}

/// Take down the notices about earlier dropped exports, or imports: from here on they would stand beside what comes of
/// this one.
fn forget_dropped(earlier: &[DroppedTransfer], cx: &mut App) {
    for dropped in earlier {
        notices::withdraw(Notice::TransferDropped(*dropped), cx);
    }
}

/// Every way an export is dropped, for [`forget_dropped`].
const DROPPED_EXPORTS: &[DroppedTransfer] = &[DroppedTransfer::ExportAfterClose];
/// Every way an import is dropped.
const DROPPED_IMPORTS: &[DroppedTransfer] = &[
    DroppedTransfer::ImportCovered,
    DroppedTransfer::ImportAfterClose,
];

/// What the import question's answer acts on, frozen when it opens: the file the helm inspected, the digest that binds
/// the answer to that file (R-D49ES), and whether the question warned about a version mismatch, which is the only way
/// the request may accept one.
#[derive(Clone)]
struct Inspected {
    file: PathBuf,
    sha256: String,
    accept_version_mismatch: bool,
}

impl Transfer {
    pub(super) fn new(
        dialog: WeakEntity<SettingsDialog>,
        window: AnyWindowHandle,
        cx: &mut Context<Self>,
    ) -> Self {
        Transfer {
            dialog,
            window,
            options: ExportConfigRequest::default(),
            export_frame: prompt::ActionFrame::default(),
            credentials_focus: cx.focus_handle().tab_stop(true),
            tunnels_focus: cx.focus_handle().tab_stop(true),
            export_focus: cx.focus_handle().tab_stop(true),
            import_focus: cx.focus_handle().tab_stop(true),
            progress: None,
            export_outcome: None,
            import_outcome: None,
            export_line: Rc::default(),
            import_line: Rc::default(),
            _import_closed: None,
            _work: None,
        }
    }

    /// Search runs only while the page's controls are available.
    pub(super) fn search_focus(&self, control: Control) -> FocusHandle {
        match control {
            Control::Credentials => self.credentials_focus.clone(),
            Control::Tunnels => self.tunnels_focus.clone(),
            Control::Export => self.export_focus.clone(),
            Control::Import => self.import_focus.clone(),
        }
    }

    /// A queued press can still reach a Settings handler before the new dialog's first frame.
    pub(super) fn busy(&self) -> bool {
        self.progress.is_some()
    }

    /// This frame doesn't draw the page (search results or another section are up). Forget what Export last showed: a
    /// return with the same choices would otherwise reuse it, and Export would act before the page is on screen again
    /// (R-DT3YT, R-TS3VJ).
    pub(super) fn undrawn(&mut self) {
        self.export_frame.clear();
    }

    /// Refuse before opening a panel, where the user can see the reason and try again.
    /// In particular, an export can run with unsaved drafts but must wait for a save already in progress.
    fn start(&mut self, card: Card, window: &mut Window, cx: &mut Context<Self>) -> bool {
        // The button's old handler can also run after a section switch or a request to close.
        if self.busy()
            || !self.dialog.upgrade().is_some_and(|dialog| {
                let settings = dialog.read(cx);
                settings.shown == Section::Transfer
                    && !settings.search.active()
                    && settings.layer == layers::top_layer(window, cx)
            })
        {
            return false;
        }
        let refusal = transfer_refusal(card, &self.dialog, cx)
            .map(|reason| HostSentence::new(card.outcome_id()).text(reason))
            .or_else(|| transfers(cx).is_none().then(|| not_connected(card)));
        if let Some(line) = refusal {
            self.set_outcome(card, line, Tone::Failed, cx);
            cx.emit(LineEvent {
                close: None,
                reveal: Some(card),
            });
            return false;
        }

        self.open_progress(card, window, cx)
    }

    /// Take focus synchronously, before the native panel can answer. Escape has no pending action
    /// here. The native panel and the import question each handle their own cancellation.
    fn open_progress(&mut self, card: Card, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let progress = cx.new(|_| Progress {
            card,
            phase: Phase::Choosing,
            ok: prompt::ActionFrame::default(),
        });
        let weak = progress.downgrade();
        let container = cx.focus_handle();
        let Some(layer) = layers::open_dialog(
            Dialog {
                view: progress.clone().into(),
                start: container.clone(),
                container,
                subject: Some(Subject::of(&cx.entity())),
                main_action: Some(Rc::new(move |_, cx| {
                    let _ = weak.update(cx, |progress, cx| progress.acknowledge(cx));
                })),
                keeps_focus_on_empty_click: false,
                returns_to: focus::ReturnTo::Control(self.search_focus(card.button())),
                on_dismiss: Some(Rc::new(|_, _| Dismissal::Stay)),
                placement: layers::DialogPlacement::Centered,
                dismiss_on_outside_press: false,
            },
            &Mark::take(cx),
            window,
            cx,
        ) else {
            return false;
        };
        cx.subscribe(&progress, move |page, _, _: &Acknowledged, cx| {
            page.finish(Some(card), cx)
        })
        .detach();
        self.progress = Some((layer, progress));
        cx.notify();
        true
    }

    /// Update the same layer even if focus has since moved to an approval card.
    fn show(&self, phase: Phase, cx: &mut App) {
        if let Some((_, progress)) = &self.progress {
            progress.update(cx, |progress, cx| {
                progress.phase = phase;
                cx.notify();
            });
        }
    }

    /// Give Settings the dialog to close and, if the card has a new result, the line to reveal.
    fn finish(&mut self, reveal: Option<Card>, cx: &mut Context<Self>) {
        if let Some((layer, _)) = self.progress.take() {
            cx.emit(LineEvent {
                close: Some(layer),
                reveal,
            });
            cx.notify();
        }
    }

    /// Keep the reason both in the active dialog until OK and under the button afterwards.
    fn failed(&mut self, card: Card, line: HostSentence, cx: &mut Context<Self>) {
        self.show(Phase::Failed(line.clone()), cx);
        self.set_outcome(card, line, Tone::Failed, cx);
    }

    /// Each card keeps its own result through changes to the other card.
    fn set_outcome(
        &mut self,
        card: Card,
        sentence: HostSentence,
        tone: Tone,
        cx: &mut Context<Self>,
    ) {
        match card {
            Card::Export => self.export_outcome = Some((sentence, tone)),
            Card::Import => self.import_outcome = Some((sentence, tone)),
        }
        cx.notify();
    }

    // ---- Export ----------------------------------------------------------------------------------------------------

    /// **Export configuration…**: ask where to save, then have the helm write the bundle there.
    ///
    /// `options` are the choices in the frame that offered Export (R-DT3YT), carried through the native panel to the
    /// request. Keep the banner describing that file until the export ends.
    fn export(
        &mut self,
        options: ExportConfigRequest,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.start(Card::Export, window, cx) {
            return;
        }
        // A box clicked just before Export, with no redraw between, has changed the page but not `options`. Go back to
        // what was shown, so the locked boxes and the banner describe the file being written.
        self.options = options;
        forget_dropped(DROPPED_EXPORTS, cx);
        // The home directory is only where the panel starts; the user picks the destination.
        let directory = std::env::home_dir().unwrap_or_else(|| PathBuf::from("/"));
        let picked = cx.prompt_for_new_path(&directory, Some(&suggested_name()));
        let page = cx.weak_entity();
        let wait = App::spawn(cx, async move |cx| {
            let answer = picked.await;
            cx.update(|cx| {
                if let Some((page, destination)) =
                    answered(answer, &page, DroppedTransfer::ExportAfterClose, cx)
                {
                    page.update(cx, |page, cx| page.write_export(options, destination, cx));
                }
            });
        });
        PanelWaits::hold(wait, cx);
    }

    /// The Save panel returned `destination`: have the helm write the bundle with `options` there.
    fn write_export(
        &mut self,
        options: ExportConfigRequest,
        destination: PathBuf,
        cx: &mut Context<Self>,
    ) {
        // Again, not only at the press: an older panel can have been answered while this one was up.
        forget_dropped(DROPPED_EXPORTS, cx);
        // Refused here, before anything is sent, as the helm client would refuse it (R-039HR): the line can then name
        // the path the way the user chose it.
        if destination.to_str().is_none() {
            self.not_utf8(Card::Export, &destination, cx);
            return;
        }
        let Some(transfers) = transfers(cx) else {
            self.failed(Card::Export, not_connected(Card::Export), cx);
            return;
        };
        let ExportConfigRequest {
            include_credentials,
            include_ssh_host_tunnels,
        } = options;
        self.show(Phase::Exporting, cx);
        self.export_outcome = None;
        cx.notify();
        self._work = Some(cx.spawn(async move |this, cx| {
            let result = transfers
                .export_config(
                    include_credentials,
                    include_ssh_host_tunnels,
                    destination.clone(),
                )
                .await;
            cx.update(|cx| {
                this.update(cx, |page, cx| match result {
                    Ok(()) => {
                        page.set_outcome(
                            Card::Export,
                            exported_line(&destination, include_credentials),
                            Tone::Done,
                            cx,
                        );
                        page.finish(Some(Card::Export), cx);
                    }
                    Err(error) => page.failed(
                        Card::Export,
                        HostSentence::new(EXPORT_OUTCOME_ID)
                            .text("Not exported: ")
                            .host(&reason(&error)),
                        cx,
                    ),
                })
                .ok()
            });
        }));
    }

    /// Change an export opt-in, unless a panel or a transfer is out.
    ///
    /// A queued click on the old enabled checkbox must not change what the page says the file will hold.
    fn choose(&mut self, change: impl FnOnce(&mut ExportConfigRequest), cx: &mut Context<Self>) {
        if self.busy() {
            return;
        }
        change(&mut self.options);
        cx.notify();
    }

    /// The system could not show its file panel.
    fn panel_failed(&mut self, card: Card, error: &str, cx: &mut Context<Self>) {
        let line = HostSentence::new(card.outcome_id())
            .text("Could not open the file dialog: ")
            .host(&HostText::from_host(error.to_owned()));
        self.failed(card, line, cx);
    }

    /// The chosen path cannot be sent: the helm's API carries paths as UTF-8 strings.
    fn not_utf8(&mut self, card: Card, path: &Path, cx: &mut Context<Self>) {
        let line = HostSentence::new(card.outcome_id())
            .text("Farhelm cannot use ")
            .mono(&HostText::from_host(path.to_string_lossy().into_owned()))
            .text(" because the path isn't valid UTF-8. Choose a different location.");
        self.failed(card, line, cx);
    }

    // ---- Import: choosing and inspecting -------------------------------------------------------------------------

    /// **Import configuration…**: unless other work rules an import out now, ask for a file, have the helm inspect
    /// it, and ask the import question from that inspection.
    fn import(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.start(Card::Import, window, cx) {
            return;
        }
        forget_dropped(DROPPED_IMPORTS, cx);
        let picked = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Import".into()),
        });
        let page = cx.weak_entity();
        let wait = App::spawn(cx, async move |cx| {
            let answer = picked
                .await
                .map(|answer| answer.map(|paths| paths.and_then(|paths| paths.into_iter().next())));
            cx.update(|cx| {
                if let Some((page, file)) =
                    answered(answer, &page, DroppedTransfer::ImportAfterClose, cx)
                {
                    let window = page.read(cx).window;
                    let _ = window.update(cx, |_, window, cx| {
                        page.update(cx, |page, cx| page.inspect(file, window, cx));
                    });
                }
            });
        });
        PanelWaits::hold(wait, cx);
    }

    /// An approval card's dialog or the exit warning can cover the transfer without closing with it.
    /// Check the top of the stack before sending the file, then again before asking about it.
    fn covered(&self, window: &Window, cx: &App) -> bool {
        self.progress
            .as_ref()
            .is_none_or(|(layer, _)| layers::top_layer(window, cx) != Some(*layer))
    }

    /// The native panel's answer starts the check. Cancellation leaves the prior result alone.
    fn inspect(&mut self, file: PathBuf, window: &Window, cx: &mut Context<Self>) {
        if self.covered(window, cx) {
            notices::post(Notice::TransferDropped(DroppedTransfer::ImportCovered), cx);
            self.finish(None, cx);
            return;
        }
        // Again, as in `write_export`.
        forget_dropped(DROPPED_IMPORTS, cx);
        if file.to_str().is_none() {
            self.not_utf8(Card::Import, &file, cx);
            return;
        }
        let Some(transfers) = transfers(cx) else {
            self.failed(Card::Import, not_connected(Card::Import), cx);
            return;
        };
        // R-P7CB7: the native panel was the user's last action, so the question may open only if nothing else happens
        // between its answer and the helm's. The mark is taken now, after the panel, not at the press.
        let mark = Mark::take(cx);
        self.show(Phase::Inspecting, cx);
        self.import_outcome = None;
        cx.notify();
        let window = self.window;
        self._work = Some(cx.spawn(async move |this, cx| {
            let inspected = transfers.inspect_config_import(file.clone()).await;
            cx.update(|cx| {
                let _ = window.update(cx, |_, window, cx| {
                    if let Some(page) = this.upgrade()
                        && let Some(inspection) = page.update(cx, |page, cx| {
                            page.inspected(&file, inspected, &mark, window, cx)
                        })
                    {
                        ask(&page, file, inspection, &mark, window, cx);
                    }
                });
            });
        }));
    }

    /// Ask only if the user waited for the check. Even Escape held back by the progress dialog
    /// counts as moving on (R-51X61). A failed check stays in that dialog either way.
    fn inspected(
        &mut self,
        file: &Path,
        inspected: Result<ConfigBundleInspection, TransferError>,
        mark: &Mark,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<ConfigBundleInspection> {
        let name = file_name(file);
        let inspection = match inspected {
            Ok(inspection) => inspection,
            Err(error) => {
                let line = HostSentence::new(IMPORT_OUTCOME_ID)
                    .text("Could not read ")
                    .mono(&name)
                    .text(": ")
                    .host(&reason(&error));
                self.failed(Card::Import, line, cx);
                return None;
            }
        };
        if focus::has_moved_on(mark, cx) || self.covered(window, cx) {
            let line = HostSentence::new(IMPORT_OUTCOME_ID)
                .text("Import cancelled because you moved to something else while Farhelm checked ")
                .mono(&name)
                .text(". Choose Import configuration… to try again.");
            self.set_outcome(Card::Import, line, Tone::Done, cx);
            self.finish(Some(Card::Import), cx);
            None
        } else {
            self.show(Phase::Asking, cx);
            Some(inspection)
        }
    }

    // ---- Import: replacing -----------------------------------------------------------------------------------------

    /// The question's confirming answer: send the import of exactly the inspected file, holding the import's key for as
    /// long as it is out, and settle `attempt` and the page's line with the helm's answer.
    ///
    /// The request goes through [`Operations::run`](crate::operations::Operations::run), which owns its task, rather
    /// than through a task kept in `_work`: the import's key must be freed when the request ends, whatever happens to
    /// this page meanwhile, or the launcher would refuse every launch until the UI session reset (R-0762X). The helm
    /// finishes an import it received whether or not anyone waits (R-TV26A), so nothing is gained by
    /// dropping the wait with the page.
    fn replace(&mut self, inspected: Inspected, attempt: Attempt, cx: &mut Context<Self>) {
        // Checked again: the question was open for a while, and a launch or a save may have started meanwhile.
        if let Some(reason) = transfer_refusal(Card::Import, &self.dialog, cx) {
            self.refused(
                HostSentence::new(IMPORT_OUTCOME_ID).text(reason),
                attempt,
                cx,
            );
            return;
        }
        let (Some(transfers), Some(operations)) = (transfers(cx), session::current_operations(cx))
        else {
            self.refused(not_connected(Card::Import), attempt, cx);
            return;
        };
        let Inspected {
            file,
            sha256,
            accept_version_mismatch,
        } = inspected;
        let dialog = self.dialog.clone();
        let page = cx.weak_entity();
        // The completion settles the attempt; a refused admission hands it back through this slot instead.
        let slot = Rc::new(Cell::new(Some(attempt)));
        let settles = slot.clone();
        let started = operations.update(cx, |operations, cx| {
            operations.run(
                &OpKey::config_import(),
                Work::ImportConfig,
                || transfers.import_config(file, &sha256, accept_version_mismatch),
                cx,
                move |result, cx| {
                    if let Some(attempt) = settles.take() {
                        imported(&page, &dialog, result, attempt, cx);
                    }
                },
            )
        });
        match started {
            Ok(()) => {
                self.show(Phase::Importing, cx);
                self.import_outcome = None;
                cx.notify();
            }
            Err(not_started) => {
                let line = match not_started {
                    NotStarted::Busy(_) => HostSentence::new(IMPORT_OUTCOME_ID)
                        .text("Not imported: ")
                        .text(NotStarted::BUSY_REASON),
                    // A retired store means the UI session was reset under the question: there is no helm to send
                    // to. `Path` cannot happen for this fixed key, which has no route segment.
                    NotStarted::Retired | NotStarted::Path(_) => not_connected(Card::Import),
                };
                if let Some(attempt) = slot.take() {
                    self.refused(line, attempt, cx);
                }
            }
        }
    }

    /// A definite refusal leaves the question open for another attempt. Preserve the reason on the
    /// page too so it stays visible if the user cancels the question.
    fn refused(&mut self, line: HostSentence, attempt: Attempt, cx: &mut Context<Self>) {
        attempt.failed(line.clone().with_id(REFUSAL_ID), cx);
        self.show(Phase::Asking, cx);
        self.set_outcome(Card::Import, line, Tone::Failed, cx);
    }
}

/// The question's line for a refused import.
pub(super) const REFUSAL_ID: &str = "settings-import-refusal";

/// Settle the import question and show the result on the page. A possible replacement invalidates the other
/// Settings pages and the attention list's Always update failure. That failure belongs to the UI session, so
/// even if the page is gone by the time the answer arrives, the import still has work to do.
///
/// Three outcomes, because the user's next step differs:
///
/// - Imported: the question closes and the line says what came in.
/// - Refused before anything changed (the helm's 4xx refusals, or a request that never left): the question stays open
///   with the helm's reason (R-D49ES), so the user can wait out a blocker or cancel, and the page's line keeps the reason
///   after a cancel.
/// - Unknown ([`may_have_replaced`]): the question closes, so its answer cannot send a second replacement of whatever
///   the first one left, and the dialog says the configuration may have been replaced, with the helm's or the helm
///   client's own words. It never says "Not imported", which could be false.
fn imported(
    page: &WeakEntity<Transfer>,
    dialog: &WeakEntity<SettingsDialog>,
    result: Result<ConfigImportResult, TransferError>,
    attempt: Attempt,
    cx: &mut App,
) {
    let replaced = may_have_replaced(&result);
    // Before the question closes, so focus returns to a page that already shows the imported state.
    if replaced {
        crate::hosts::status::clear_auto_update_failure(cx);
        let _ = dialog.update(cx, |dialog, cx| dialog.configuration_replaced(cx));
        attempt.succeeded(cx);
        let _ = page.update(cx, |page, cx| match result {
            Ok(imported) => {
                page.set_outcome(Card::Import, imported_line(&imported), Tone::Done, cx)
            }
            Err(error) => {
                let why = reason(&error);
                let line = HostSentence::new(IMPORT_OUTCOME_ID)
                    .text("The import may have replaced this Farhelm's configuration: ")
                    .host(&why)
                    .text(host_text::sentence_gap(&why))
                    .text("Review your current settings before trying again.");
                page.failed(Card::Import, line, cx);
            }
        });
    } else if let Err(error) = result {
        let line = HostSentence::new(IMPORT_OUTCOME_ID)
            .text("Not imported: ")
            .host(&reason(&error));
        let _ = page.update(cx, |page, cx| page.refused(line, attempt, cx));
    }
}

/// The helm client of the current UI session, which carries these files over plain HTTP; `None` while the window is
/// inert.
fn transfers(cx: &App) -> Option<Transfers> {
    session::connection(cx)?
        .read(cx)
        .session()?
        .read(cx)
        .transfers()
        .cloned()
}

/// Neither transfer overlaps work that would hold Settings open. Import checks again at confirmation,
/// including launches and host-registry changes (R-0762X) that can start independently.
///
/// An unanswered Tensorlake key question, or a leftover list's Delete question or running Delete (Containers,
/// Tensorlake), refuses it too (R-818J3): the import drops those pages, which would dismiss the question unanswered
/// while the container or sandbox it asks about is still there (R-2805S), and lose a failed Delete's reason, the same
/// harm a closing Save waits on them for (R-56SP9). A cache clear has its only outcome on its page too.
///
/// Check the UI session's operations for an unanswered recipe Delete even after Settings closes and reopens
/// (R-818J3). The helm's inspection can't see a Delete still queued behind another command. Importing over HTTP
/// could get there first, leaving the queued Delete to remove an imported recipe of the same name.
fn transfer_refusal(
    card: Card,
    dialog: &WeakEntity<SettingsDialog>,
    cx: &App,
) -> Option<&'static str> {
    let dialog = dialog.upgrade()?;
    let settings = dialog.read(cx);
    if settings.forms_busy(cx) {
        Some(match card {
            Card::Export => {
                "Not exported: another action in Settings is still running. Wait for it to finish, then try again."
            }
            Card::Import => {
                "Not imported: another action in Settings is still running. Wait for it to finish, then try again."
            }
        })
    } else if card == Card::Export {
        None
    } else if settings.key_question_open(cx) {
        Some("Not imported: confirm or cancel the Tensorlake API key prompt, then import again.")
    } else if settings.leftover_delete_active(cx) {
        Some(
            "Not imported: a container or sandbox deletion is still waiting for confirmation or running. Finish it first, then try again.",
        )
    } else if settings.cache_clear_active() {
        Some(
            "Not imported: Farhelm is clearing a host's cache. Wait for it to finish, then import again.",
        )
    } else if session::current_operations(cx).is_some_and(|operations| {
        operations
            .read(cx)
            .any_in_flight(|work| work == Work::DeleteRecipe)
    }) {
        Some("Not imported: a recipe is being deleted. Wait for it to finish, then import again.")
    } else if crate::hosts::launch_in_flight(cx) {
        Some("Not imported: a session is starting. Wait for it to start, then import again.")
    } else if crate::hosts::host_change_in_flight(cx) {
        Some(
            "Not imported: a host is being added, changed or removed. Wait for it to finish, then import again.",
        )
    } else {
        None
    }
}

/// Whether an import that ended with `result` may have replaced the configuration, so Settings must read it again: it
/// did, or the helm's answer leaves it unknown (a lost connection, or the helm failing after it committed, as when it
/// cannot start connecting to the imported hosts). A refusal the helm gives before it changes anything (the file, its
/// digest, its version, a blocker; R-TV26A) and a request that never left leave the configuration as it was.
fn may_have_replaced(result: &Result<ConfigImportResult, TransferError>) -> bool {
    match result {
        Ok(_) => true,
        Err(TransferError::Refused { status, .. }) => *status >= 500,
        // Neither the file copy's short body nor the upload mark can occur here. Treat both like a lost answer.
        Err(
            TransferError::Lost(_)
            | TransferError::BodyCutShort(_)
            | TransferError::BadReply(_)
            | TransferError::UnpublishedUpload { .. },
        ) => true,
        Err(
            TransferError::NotSent(_)
            | TransferError::TooLarge { .. }
            | TransferError::File(_)
            // Only an export ends this way.
            | TransferError::NotSaved(_),
        ) => false,
    }
}

/// A transfer's failure as the user reads it: the helm's own words when it gave some (host text, escaped like any
/// other), otherwise the helm client's description of how far the request got.
fn reason(error: &TransferError) -> HostText {
    HostText::from_host(match error {
        TransferError::Refused { message, .. } if !message.is_empty() => message.clone(),
        TransferError::Refused { status, .. } => format!("the helm refused with HTTP {status}"),
        TransferError::TooLarge { .. } => format!(
            "the file exceeds Farhelm's {} MiB limit",
            MAX_BUNDLE_BYTES / (1024 * 1024)
        ),
        other => other.to_string(),
    })
}

/// The line for a press with no helm to send to.
fn not_connected(card: Card) -> HostSentence {
    let ending = match card {
        Card::Export => "Nothing was exported.",
        Card::Import => "Nothing was imported.",
    };
    HostSentence::new(card.outcome_id())
        .text("Farhelm is not connected to its helm. ")
        .text(ending)
}

/// The chosen file's name, for the lines and the question; the whole path when it has no name of its own.
fn file_name(file: &Path) -> HostText {
    let name = file
        .file_name()
        .map_or_else(|| file.as_os_str(), |name| name)
        .to_string_lossy()
        .into_owned();
    HostText::from_host(name)
}

/// The line after a successful export to `destination`, with the reminder to delete a file that holds secrets.
fn exported_line(destination: &Path, include_credentials: bool) -> HostSentence {
    let line = HostSentence::new(EXPORT_OUTCOME_ID)
        .text("Exported to ")
        .mono(&HostText::from_host(
            destination.to_string_lossy().into_owned(),
        ))
        .text(".");
    if include_credentials {
        line.text(
            " It holds your saved credentials unencrypted: delete it once you have imported it.",
        )
    } else {
        line
    }
}

/// The line after a successful import: what it brought, and what the user may still have to do in Hosts.
fn imported_line(imported: &ConfigImportResult) -> HostSentence {
    let mut line = HostSentence::new(IMPORT_OUTCOME_ID)
        .text(format!("Imported {}.", counts(&imported.imported)));
    if imported.imported.ssh_hosts > 0 {
        line = line
            .text(" Remote SSH hosts that your old machine still manages show Take over in Hosts.");
    }
    if imported.removed_ssh_hosts > 0 {
        line = line.text(format!(
            " Removed {} previous remote SSH {}.",
            imported.removed_ssh_hosts,
            plural(imported.removed_ssh_hosts, "host", "hosts"),
        ));
    }
    line
}

/// The bundle's non-secret counts as one phrase ("3 remote SSH hosts, 2 launch templates, …").
fn counts(counts: &ConfigBundleCounts) -> String {
    let ConfigBundleCounts {
        ssh_hosts,
        launch_templates,
        recipes,
        custom_agents,
        credentials,
        ..
    } = *counts;
    format!(
        "{ssh_hosts} remote SSH {}, {launch_templates} launch {}, {recipes} {}, {custom_agents} custom {} and \
         {credentials} {}",
        plural(ssh_hosts, "host", "hosts"),
        plural(launch_templates, "template", "templates"),
        plural(recipes, "recipe", "recipes"),
        plural(custom_agents, "agent", "agents"),
        plural(credentials, "credential", "credentials"),
    )
}

fn plural(count: u32, one: &'static str, many: &'static str) -> &'static str {
    if count == 1 { one } else { many }
}

// ---- The import question -------------------------------------------------------------------------------------------

/// The title and confirming answer of the same-version question, and of the version-mismatch one, which says plainly
/// that it is not supported.
const SAME_VERSION_TITLE: &str = "Replace this Farhelm's configuration?";
const SAME_VERSION_CONFIRM: &str = "Replace configuration";
const MISMATCH_TITLE: &str = "Import configuration from a different version?";
const MISMATCH_CONFIRM: &str = "Import anyway";
/// The full-replacement banner both questions carry. It names folder trust, permissions and commands on their own,
/// because they decide what runs without asking and "checkout settings" doesn't say so (R-D49ES). The sentence is the
/// same for every file: an import replaces these whatever the file holds, and it doesn't say which ones the file turns
/// on. It says "imported SSH hosts" because this machine keeps its own permissions (R-CC2S1).
const REPLACES_ALL: &str = "This replaces your entire configuration on this Farhelm — preferences, remote SSH hosts, \
     launch templates, checkout settings, custom agents, recipes, alert settings, and saved credentials will all be \
     overwritten. It also replaces folder trust, what agents on imported SSH hosts may do without asking, and the \
     commands run in new checkouts. This cannot be undone.";
/// Import replaces every SSH entry, even when the file came from this machine. The sessions live on their
/// hosts, but their organization belongs to the old entries here (R-JM5AR).
const REMOTE_LOSSES: &str = "Even if this file includes the same hosts, remote sessions lose their groups, \
     pins and their order, mutes and read marks. Empty groups disappear. Farhelm clears the list of recent remote folders.";
/// What stays, and what the user may still have to do.
const KEEPS: &str = "Remote sessions and files stay on their hosts. This machine's host identity doesn't change, \
     and local sessions keep running with their groups, pins, mutes and read marks intact. Remote SSH hosts \
     still managed by your old machine will show Take over in Hosts.";
const MISMATCH_LEAD: &str = "Version mismatch — importing is not supported.";

/// Ask whether to replace this Farhelm's configuration with the inspected file, as the centered, fallible question
/// R-D49ES describes, unless the user has moved on since `mark`. It closes with the page on reset.
fn ask(
    page: &Entity<Transfer>,
    file: PathBuf,
    inspection: ConfigBundleInspection,
    mark: &Mark,
    window: &mut Window,
    cx: &mut App,
) {
    let mismatch = !inspection.version_matches();
    let unsaved = page.read(cx).dialog.upgrade().and_then(|dialog| {
        dialog.read(cx).unsaved_sentence(
            "settings-import-unsaved",
            "Unsaved Settings changes that will be discarded: ",
            cx,
        )
    });
    let (title, confirm, help) = if mismatch {
        (
            MISMATCH_TITLE,
            MISMATCH_CONFIRM,
            "Import this file even though it came from a different Farhelm version, replacing your current configuration",
        )
    } else {
        (
            SAME_VERSION_TITLE,
            SAME_VERSION_CONFIRM,
            "Replace this Farhelm's configuration with the contents of this file",
        )
    };
    // Deleting something, or what this machine's own host needs in Hosts, cannot be done while the question is open, so
    // offering the answer would only invite a refusal. A Busy blocker clears by itself, so that one keeps the answer,
    // which the helm checks again (R-D49ES: the user can wait out a blocker).
    let confirm_enabled = !blocks_answer(&inspection.blockers);
    let frozen = Inspected {
        file: file.clone(),
        sha256: inspection.bundle_sha256.clone(),
        accept_version_mismatch: mismatch,
    };
    let summary = HostSentence::new("settings-import-file")
        .text("File: ")
        .mono(&file_name(&file));
    let question = Question::new(
        title,
        Answer::new(confirm, HoverHelp::tooltip(help), Tier::Danger),
        frozen,
    )
    .summary(summary)
    .confirm_enabled(confirm_enabled)
    .body(move |_, _, cx| {
        cx.new(|_| ImportSummary {
            inspection,
            unsaved,
        })
    })
    .cancel_answer(Answer::new(
        "Cancel",
        HoverHelp::tooltip("Keep this Farhelm's current configuration"),
        Tier::Neutral,
    ))
    // R-4PAGG: an import irreversibly replaces the active configuration, so a stray Enter must keep it.
    .starts_on_cancel()
    // The summary is text only and can run past the dialog with several blockers, and the answers authorize what it
    // lists, so a keyboard user must be able to scroll it before answering.
    .scroll_stop("Import details")
    .width(px(QUESTION_WIDTH))
    // R-K8WN2, and what `ask_fallible` requires.
    .keeps_focus_on_empty_click();
    let replacing = page.downgrade();
    let layer = prompt::ask_fallible(
        question,
        Some(Subject::of(page)),
        mark,
        move |inspected, attempt, _, cx| {
            match replacing.upgrade() {
                Some(page) => {
                    page.update(cx, |page, cx| page.replace(inspected, attempt, cx));
                }
                // A reset retired the page. Never submit an old answer to a new session.
                None => attempt.succeeded(cx),
            }
        },
        window,
        cx,
    );

    // The question can be dismissed without telling its asker. A clean cancellation has no line to show.
    // On uncertainty the question closes too, but the progress dialog now holds the failure until OK.
    let weak = page.downgrade();
    let closed = layer.and_then(|layer| {
        layers::when_closed(layer, window, cx, move |_, cx| {
            let _ = weak.update(cx, |page, cx| {
                page._import_closed = None;
                if let Some((_, progress)) = &page.progress
                    && !matches!(progress.read(cx).phase, Phase::Failed(_))
                {
                    page.finish(page.import_outcome.is_some().then_some(Card::Import), cx);
                }
            });
        })
    });
    page.update(cx, |page, _| page._import_closed = closed);
}

/// The question's width: wider than the ordinary 480, so the version line and the banners do not wrap word by word.
const QUESTION_WIDTH: f32 = 560.;

/// The import question's body: what the helm found in the file, frozen as the question opened.
struct ImportSummary {
    inspection: ConfigBundleInspection,
    unsaved: Option<HostSentence>,
}

impl Render for ImportSummary {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = theme::palette(cx);
        let inspection = &self.inspection;
        let exported = HostText::from_host(inspection.exported_version.clone());
        let current = HostText::from_host(inspection.current_version.clone());
        let mismatch = !inspection.version_matches();
        let versions = if mismatch {
            HostSentence::new("settings-import-versions")
                .text("Exported from: ")
                .mono(&exported)
                .text(" · This Farhelm: ")
                .mono(&current)
        } else {
            HostSentence::new("settings-import-versions")
                .text("Exported from Farhelm ")
                .mono(&exported)
                .text(" (matches this version).")
        };
        let mismatch_banner = mismatch.then(|| {
            banner(
                "settings-import-mismatch",
                MISMATCH_LEAD,
                HostSentence::new("settings-import-mismatch-text")
                    .text("This file was exported from Farhelm ")
                    .mono(&exported)
                    .text(", not ")
                    .mono(&current)
                    .text(
                        ". Only exact-version imports are supported. Even if the import appears to succeed, settings \
                         may be misread, dropped, or behave unexpectedly. Update both machines to the same version \
                         and export again instead.",
                    ),
                cx,
            )
        });
        let counted = inspection.counts;
        let credentials = if inspection.includes_credentials {
            format!(
                "Credentials: included ({} named {}, plus any Tensorlake API key, ntfy token, and ntfy topic).",
                counted.credentials,
                plural(counted.credentials, "credential", "credentials"),
            )
        } else {
            "Credentials: not included. Importing will clear your saved credentials, Tensorlake API key, ntfy token, \
             and ntfy topic on this Farhelm."
                .to_owned()
        };
        // Give zero its own warning so the user sees what replacing the list will remove (R-D49ES, R-CC2S1).
        let tunnels = if counted.ssh_host_tunnels == 0 {
            "SSH host outbound tunnels: not included. Importing will clear all outbound tunnels configured on \
             SSH hosts on this Farhelm.".to_owned()
        } else {
            format!(
                "SSH host outbound tunnels: included ({} {} across {} {}). While connected, these imported SSH \
                 hosts can reach the configured local services on this machine.",
                counted.ssh_host_tunnels,
                plural(counted.ssh_host_tunnels, "tunnel", "tunnels"),
                counted.ssh_hosts_with_tunnels,
                plural(counted.ssh_hosts_with_tunnels, "host", "hosts"),
            )
        };
        let holds = format!(
            "Contains {} remote SSH {}, {} launch {}, {} {}, and {} custom {}.",
            counted.ssh_hosts,
            plural(counted.ssh_hosts, "host", "hosts"),
            counted.launch_templates,
            plural(counted.launch_templates, "template", "templates"),
            counted.recipes,
            plural(counted.recipes, "recipe", "recipes"),
            counted.custom_agents,
            plural(counted.custom_agents, "agent", "agents"),
        );
        let blockers = (!inspection.blockers.is_empty()).then(|| {
            div()
                .id("settings-import-blockers")
                .role(Role::Group)
                .aria_label("Before this import can run")
                .flex()
                .flex_col()
                .gap(px(2.))
                .text_color(theme::color(palette.danger))
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("Before this import can run:"),
                )
                .children(inspection.blockers.iter().map(blocker_line))
                .children(blocks_answer(&inspection.blockers).then(|| {
                    let them = if inspection.blockers.len() == 1 {
                        "this"
                    } else {
                        "these"
                    };
                    text_line(
                        "settings-import-blockers-withheld",
                        format!(
                            "Cancel, take care of {them} first, then choose Import configuration… again."
                        ),
                    )
                }))
        });
        // Lead with the replacement, version, unsaved draft and remote session warnings ahead
        // of bundle counts and blockers so the consequence of confirming stays wholly visible on open without scrolling
        // even at `MIN_WINDOW_SIZE` (R-D49ES).
        div()
            .flex()
            .flex_col()
            .gap(px(BODY_GAP))
            .text_size(metrics::TEXT_MD)
            .text_color(theme::color(palette.fg_0))
            .child(banner(
                "settings-import-replaces",
                "",
                HostSentence::new("settings-import-replaces-text").text(REPLACES_ALL),
                cx,
            ))
            .children(mismatch_banner)
            .children(self.unsaved.clone().map(|sentence| {
                div()
                    .id("settings-import-unsaved-line")
                    .role(Role::Note)
                    .aria_label(sentence.accessible_name())
                    .text_color(theme::color(palette.warn_bright))
                    .child(sentence.named_by_parent())
            }))
            .child(
                text_line("settings-import-remote-losses", REMOTE_LOSSES.to_owned())
                    .text_color(theme::color(palette.danger)),
            )
            .child(versions)
            .child(text_line("settings-import-holds", holds))
            .child(text_line("settings-import-credentials", credentials))
            .child(text_line("settings-import-tunnels", tunnels))
            .children(blockers)
            .child(
                text_line("settings-import-keeps", KEEPS.to_owned())
                    .text_color(theme::color(palette.fg_1)),
            )
    }
}

/// The gap between the body's parts.
const BODY_GAP: f32 = 10.;

/// One plain line of the body, with its words as its accessible name.
fn text_line(id: &'static str, text: String) -> Stateful<Div> {
    let text = SharedString::from(text);
    div()
        .id(id)
        .debug_selector(|| id.to_owned())
        .role(Role::Label)
        .aria_label(text.clone())
        .child(text)
}

/// Whether `blockers` hold one the open question leaves no way to clear: a sandbox, a container or a recipe's builds to
/// delete, or this machine's own host, which may need Take over or another step in Hosts. The question then offers no
/// confirming answer. That host can also connect while the question is open, but the question would not see it
/// (R-818J3). Busy blockers clear by themselves and leave the answer offered.
fn blocks_answer(blockers: &[ConfigImportBlocker]) -> bool {
    blockers.iter().any(|blocker| match blocker {
        ConfigImportBlocker::EnvironmentHost { .. }
        | ConfigImportBlocker::RecipeArtifacts { .. }
        | ConfigImportBlocker::LocalHostUnidentified => true,
        ConfigImportBlocker::Busy { .. } => false,
    })
}

/// One blocker the helm named, as an instruction; its name is the helm's untrusted text.
///
/// The element id is built from the blocker itself, never its position in the list (R-SAMRN).
fn blocker_line(blocker: &ConfigImportBlocker) -> HostSentence {
    let key = match blocker {
        ConfigImportBlocker::EnvironmentHost { name } => format!("environment-host:{name}"),
        ConfigImportBlocker::RecipeArtifacts { recipe } => format!("recipe:{recipe}"),
        ConfigImportBlocker::Busy { what } => format!("busy:{what}"),
        ConfigImportBlocker::LocalHostUnidentified => "local-host".to_owned(),
    };
    let line = HostSentence::new(ElementId::Name(
        format!("settings-import-blocker-{key}").into(),
    ));
    match blocker {
        ConfigImportBlocker::EnvironmentHost { name } => line
            .text("Delete the sandbox or container ")
            .host(&HostText::from_host(name.clone()))
            .text(" first."),
        ConfigImportBlocker::RecipeArtifacts { recipe } => line
            .text("Delete the recipe ")
            .host(&HostText::from_host(recipe.clone()))
            .text(" first: it still has built images or unfinished work."),
        ConfigImportBlocker::Busy { what } => line
            .text("Wait for ")
            .host(&HostText::from_host(what.clone()))
            .text(" to finish."),
        // The entry asks for nothing while it still connects, and for something other than Take over when it is a
        // duplicate, so neither step alone would do.
        ConfigImportBlocker::LocalHostUnidentified => line.text(
            "Your local host isn't connected to this Farhelm. Wait for it to connect, or open Hosts to see what it needs \
             (for example, Take over).",
        ),
    }
}

/// A danger banner: an optional bold lead, then `sentence`, on the danger fill, as Tensorlake's experimental warning
/// draws. The banners are why the import question needs a body rather than plain lines. The banner's own name holds the
/// whole warning, so the sentence inside adds none that a screen reader would read again.
fn banner(id: &'static str, lead: &'static str, sentence: HostSentence, cx: &App) -> Stateful<Div> {
    let palette = theme::palette(cx);
    let name = if lead.is_empty() {
        sentence.accessible_name()
    } else {
        format!("{lead} {}", sentence.accessible_name()).into()
    };
    div()
        .id(id)
        .debug_selector(|| id.to_owned())
        .role(Role::Note)
        .aria_label(name)
        .flex()
        .flex_col()
        .gap(px(4.))
        .py(px(8.))
        .px(px(12.))
        .rounded(metrics::RADIUS_LG)
        .border_2()
        .border_color(theme::color(palette.danger_strong))
        .bg(theme::color(palette.danger_bg))
        .text_color(theme::color(palette.on_fill))
        .text_size(metrics::TEXT_SM)
        .line_height(px(18.))
        .children((!lead.is_empty()).then(|| div().font_weight(FontWeight::BOLD).child(lead)))
        .child(sentence.named_by_parent())
}

// ---- Drawing the page ----------------------------------------------------------------------------------------------

impl Transfer {
    /// Each opt-in explains its own consequence. The credentials banner applies only to the secrets in the file, and
    /// stays up while a checked box is locked, so an export under way keeps its warning.
    fn export_card(&mut self, window: &Window, cx: &Context<Self>) -> Div {
        let palette = theme::palette(cx);
        let weak = cx.weak_entity();
        let checkbox = Checkbox::new(
            CREDENTIALS_ID,
            CREDENTIALS_LABEL,
            HoverHelp::tooltip(CREDENTIALS_TOOLTIP),
            Role::CheckBox,
        )
        .focus(&self.credentials_focus)
        .checked(self.options.include_credentials)
        .disabled(self.busy())
        .on_toggle(move |on, _, cx| {
            let _ = weak.update(cx, |page, cx| {
                page.choose(|options| options.include_credentials = on, cx);
            });
        });
        let warning =
            self.options.include_credentials.then(|| {
                div()
                .id(CREDENTIALS_WARNING_ID)
                .role(Role::Alert)
                .aria_label(format!(
                    "{CREDENTIALS_WARNING_TITLE} {CREDENTIALS_WARNING} {}. {CREDENTIALS_DELETE}",
                    CREDENTIALS_INCLUDED.join("; ")
                ))
                .flex()
                .flex_col()
                .gap(px(4.))
                .py(px(8.))
                .px(px(12.))
                .rounded(metrics::RADIUS_LG)
                .border_2()
                .border_color(theme::color(palette.danger_strong))
                .bg(theme::color(palette.danger_bg))
                .text_color(theme::color(palette.on_fill))
                .text_size(metrics::TEXT_SM)
                .line_height(px(18.))
                .child(
                    div()
                        .child(
                            div()
                                .font_weight(FontWeight::BOLD)
                                .child(CREDENTIALS_WARNING_TITLE),
                        )
                        .child(CREDENTIALS_WARNING),
                )
                .children(
                    CREDENTIALS_INCLUDED
                        .iter()
                        .map(|item| div().pl(px(10.)).child(format!("• {item}"))),
                )
                .child(div().font_weight(FontWeight::BOLD).child(CREDENTIALS_DELETE))
            });
        let weak = cx.weak_entity();
        let tunnels = Checkbox::new(
            TUNNELS_ID,
            TUNNELS_LABEL,
            HoverHelp::tooltip(TUNNELS_HELP),
            Role::CheckBox,
        )
        .focus(&self.tunnels_focus)
        .checked(self.options.include_ssh_host_tunnels)
        .disabled(self.busy())
        .on_toggle(move |on, _, cx| {
            let _ = weak.update(cx, |page, cx| {
                page.choose(|options| options.include_ssh_host_tunnels = on, cx);
            });
        });
        let weak = cx.weak_entity();
        // A redraw can install new handlers before the window presents the changed checkboxes.
        let action = self.export_frame.capture(self.options, self.busy(), window);
        let button = Button::new(
            EXPORT_ID,
            EXPORT_LABEL,
            HoverHelp::tooltip(EXPORT_TOOLTIP),
            Role::Button,
        )
        .tier(Tier::Primary)
        .focus(&self.export_focus)
        .busy(self.busy())
        .on_click(move |_, window, cx| {
            if let Some(&options) = action.shown() {
                let _ = weak.update(cx, |page, cx| page.export(options, window, cx));
            }
        });
        let version = div()
            .id(VERSION_WARNING_ID)
            .role(Role::Note)
            .aria_label(format!("{VERSION_WARNING_TITLE} {}", version_warning()))
            .py(px(8.))
            .px(px(12.))
            .rounded(metrics::RADIUS_LG)
            .border_1()
            .border_color(theme::color(palette.warn_border))
            .bg(theme::color(palette.warn_bg_dim))
            .text_color(theme::color(palette.warn_bright))
            .text_size(metrics::TEXT_SM)
            .line_height(px(18.))
            .child(
                div()
                    .font_weight(FontWeight::BOLD)
                    .child(VERSION_WARNING_TITLE),
            )
            .child(version_warning());
        let rows = div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .min_w_0()
            .child(card::help(EXPORT_HELP_ID, EXPORT_HELP, cx))
            .child(version)
            .child(checkbox)
            .children(warning)
            .child(tunnels)
            .child(card::help(
                "settings-transfer-tunnels-help",
                TUNNELS_HELP,
                cx,
            ))
            .child(div().flex().child(button))
            .children(self.status_line(Card::Export, cx));
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(card::heading(EXPORT_HEADING, None, None, cx))
            .child(
                card::rows([rows], cx)
                    .id(EXPORT_CARD_ID)
                    .debug_selector(|| EXPORT_CARD_ID.into()),
            )
    }

    /// The import card: what importing replaces and keeps, and the import button.
    fn import_card(&self, cx: &Context<Self>) -> Div {
        let weak = cx.weak_entity();
        let button = Button::new(
            IMPORT_ID,
            IMPORT_LABEL,
            HoverHelp::tooltip(IMPORT_TOOLTIP),
            Role::Button,
        )
        .tier(Tier::Neutral)
        .focus(&self.import_focus)
        .busy(self.busy())
        .on_click(move |_, window, cx| {
            let _ = weak.update(cx, |page, cx| page.import(window, cx));
        });
        let rows = div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .min_w_0()
            .child(card::help(IMPORT_HELP_ID, IMPORT_HELP, cx))
            .child(div().flex().child(button))
            .children(self.status_line(Card::Import, cx));
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(card::heading(IMPORT_HEADING, None, None, cx))
            .child(
                card::rows([rows], cx)
                    .id(IMPORT_CARD_ID)
                    .debug_selector(|| IMPORT_CARD_ID.into()),
            )
    }

    /// Each card keeps its last result while the native panel is open.
    fn status_line(&self, card: Card, cx: &Context<Self>) -> Option<Stateful<Div>> {
        let palette = theme::palette(cx);
        let (outcome, measurement) = match card {
            Card::Export => (&self.export_outcome, &self.export_line),
            Card::Import => (&self.import_outcome, &self.import_line),
        };
        let (sentence, tone) = outcome.as_ref()?;
        let (role, ink) = match tone {
            Tone::Done => (Role::Status, palette.fg_1),
            Tone::Failed => (Role::Alert, palette.danger),
        };
        let measurement = measurement.clone();
        Some(
            choices::outcome_line(card.outcome_id(), role, theme::color(ink))
                .aria_label(sentence.accessible_name())
                .child(sentence.clone())
                .relative()
                .child(
                    gpui::canvas(
                        move |bounds, _, _| measurement.set(Some(bounds)),
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
                ),
        )
    }
}

impl SettingsDialog {
    /// Settings owns the page scroll. By the time the event arrives it can read the page again.
    pub(super) fn transfer_changed(
        &mut self,
        _: &Entity<Transfer>,
        event: &LineEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(layer) = event.close {
            layers::close(layer, window, cx);
        }
        if let Some(card) = event.reveal {
            self.show_transfer_outcome(card.button(), cx);
        }
    }
}

impl Render for Transfer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("settings-transfer")
            .role(Role::Region)
            .aria_label(SharedString::from("Export & import"))
            .flex()
            .flex_col()
            .gap(px(super::SECTION_GAP))
            .w_full()
            .min_w_0()
            .child(self.export_card(window, cx))
            .child(self.import_card(cx))
    }
}

// ---- Golden staging ------------------------------------------------------------------------------------------------

/// The open Settings dialog's Export & import page, for a golden that opened Settings there.
#[cfg(test)]
fn page_for_golden(cx: &App) -> gpui::Entity<Transfer> {
    crate::layers::last_opened::<SettingsDialog>(cx)
        .and_then(|dialog| dialog.read(cx).transfer.clone())
        .expect("the golden opens Settings at Export & import")
}

/// Check Include credentials (unencrypted), as a click does, so the golden shows the not-encrypted banner.
#[cfg(test)]
pub(crate) fn check_transfer_credentials_for_golden(cx: &mut App) {
    page_for_golden(cx).update(cx, |page, cx| {
        page.options.include_credentials = true;
        cx.notify();
    });
}

/// A long path makes the failure wrap. The reason and OK must both fit above the dimmed page.
#[cfg(test)]
pub(crate) fn fail_export_for_golden(window: &mut Window, cx: &mut App) {
    page_for_golden(cx).update(cx, |page, cx| {
        assert!(page.open_progress(Card::Export, window, cx));
        let line = HostSentence::new(EXPORT_OUTCOME_ID)
            .text("Not exported: ")
            .host(&HostText::from_host(
                "Could not save /backups/workspace/configuration/previous-installation/farhelm-configuration.tar.gz because the destination is out of space.".to_owned(),
            ));
        page.failed(Card::Export, line, cx);
    });
}

/// Open the import question as an inspection by the helm would, for the golden: a file another version wrote, with
/// credentials, holding a blocker the user must delete, so the picture shows the mismatch banner, the blockers group
/// and the withheld confirming answer together. Vary only the tunnel counts to show both access and clearing.
#[cfg(test)]
pub(crate) fn ask_import_for_golden(with_tunnels: bool, window: &mut Window, cx: &mut App) {
    use farhelm_proto::gui_api::config_bundle::ConfigBundleCounts;
    let page = page_for_golden(cx);
    let inspection = ConfigBundleInspection {
        bundle_sha256: "ab".repeat(32),
        exported_version: "1.4.0".to_owned(),
        current_version: "1.5.2".to_owned(),
        schema_version: 1,
        includes_credentials: true,
        counts: ConfigBundleCounts {
            ssh_hosts: 3,
            ssh_host_tunnels: if with_tunnels { 3 } else { 0 },
            ssh_hosts_with_tunnels: if with_tunnels { 2 } else { 0 },
            launch_templates: 4,
            recipes: 2,
            custom_agents: 1,
            credentials: 2,
        },
        blockers: vec![ConfigImportBlocker::EnvironmentHost {
            name: "review-sandbox".to_owned(),
        }],
    };
    // The question sits over the same progress layer as a real inspection. The golden's fake
    // connection has no native file transfer, so start at the dialog instead of opening a panel.
    page.update(cx, |page, cx| {
        assert!(page.open_progress(Card::Import, window, cx));
        page.show(Phase::Asking, cx);
    });
    let mark = Mark::take(cx);
    ask(
        &page,
        PathBuf::from("/fixture/moving/farhelm-configuration-1.4.0.tar.gz"),
        inspection,
        &mark,
        window,
        cx,
    );
}
