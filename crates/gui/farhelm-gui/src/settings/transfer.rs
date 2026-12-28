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
//!   holds and which version wrote it. Nothing changes before the user answers. Settings can stay usable behind the
//!   panel, so a chosen file first brings this page back, or, when something else waits for an answer first,
//!   drops the import with a notice ([`come_back`], R-818J3). The question is the centered, fallible kind
//!   ([`prompt::ask_fallible`]): it starts on Cancel (R-4PAGG), its confirming answer is danger-tier, and a refusal
//!   keeps it open with the helm's reason (R-D49ES).
//! - **Import, step two: replace.** The answer authorizes only the inspected file: the import request carries the
//!   inspection's SHA-256, frozen into the question, and accepts a version mismatch only from the question that warned
//!   about it. The operation store runs the request on its key ([`OpKey::config_import`]) as [`Work::ImportConfig`],
//!   so the launcher refuses a launch meanwhile (R-0762X) and the key is freed when the request ends even if this
//!   page is gone; an import is in turn refused while a launch, a host-registry change, another Settings save, an
//!   unanswered Tensorlake key question, or a leftover list's Delete question or Delete is out (R-818J3). An import
//!   that did, or may have, replaced the configuration resets every lazily loaded Settings section and the choices
//!   that save at once ([`SettingsDialog::configuration_replaced`]), so each reads what the helm now holds the next
//!   time it shows. It also clears the attention list's earlier Always update failure (R-Q69SB) and closes the
//!   question. Only a refusal before anything changed keeps the question open. The line under Import keeps the reason
//!   after Cancel. Export keeps its own line even through an import, since an unseen export failure has to stop a
//!   close (R-6EQWQ).
//!
//! Everything the bundle says about itself (its version, the names of what blocks an import) and every local path is
//! untrusted display text: it reaches the screen and assistive technology only as [`HostText`] (R-07RYQ), never
//! formatted into the app's own strings.
//!
//! A native panel is not a Settings control: while one is open the buttons show busy, the export opt-ins are locked
//! (R-5YFKT), and a close of Settings does not wait for it. The system can leave the panel up after the page has gone,
//! so the wait for it belongs to the app ([`PanelWaits`]): a choice made there then does nothing and posts a notice.
//! The export and the inspection, once sent, are work Settings waits for before it closes (R-NR1D5, R-4EZSC); so is
//! the import, whose question already keeps Settings from closing while it is out.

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

use super::{Section, SettingsDialog, card, choices, editing};
use crate::components::{Button, Checkbox, HoverHelp, Tier};
use crate::focus::{self, Mark};
use crate::host_text::{self, HostSentence, HostText};
use crate::layers::{self, Subject};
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
/// path or a missing connection). Only an export failure guards a later close until seen.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Card {
    Export,
    Import,
}

/// Settings owns the close guard and the page scroll. The event runs once the transfer update has
/// returned, so Settings can read the button and its outcome without re-entering the page (R-0M22M).
pub(super) enum LineEvent {
    ExportStarted,
    ExportChanged {
        failed: bool,
    },
    ImportChanged,
    /// Sent after any line change, even when a successful check goes
    /// straight to a question with no line. Only a waiting close needs the refusal.
    Settled {
        refused: Option<Control>,
    },
}

impl gpui::EventEmitter<LineEvent> for Transfer {}

/// Both cards record their line's bounds, even when clipped. Only an export failure that fits the
/// visibility rule needs a hitbox checked for occlusion after the rest of the frame paints (R-6EQWQ).
#[derive(Clone, Copy)]
pub(super) struct LinePaint {
    pub(super) bounds: gpui::Bounds<gpui::Pixels>,
    visible_failure: Option<gpui::HitboxId>,
}

pub(super) type LineMeasurement = Rc<Cell<Option<LinePaint>>>;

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

/// What the page is doing. One thing at a time: both buttons are busy while anything is out, so a second press can
/// neither start a competing transfer nor open a second panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Idle,
    /// A native Save or Open panel is open. Nothing is sent yet, so a close does not wait for it.
    Choosing,
    /// The helm is writing the export, which the helm client then saves to the chosen file.
    Exporting,
    /// The helm is inspecting the chosen file for the import question.
    Inspecting,
    /// The confirmed import is out, under the question that asked for it.
    Importing,
    /// The result has replaced progress. Keep the close and buttons on hold
    /// until Settings has received the line and can act on the result.
    Settling,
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
    /// The window Settings is drawn in, for the import question, which opens from a completion with no window at hand.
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
    phase: Phase,
    /// A new transfer replaces only its own card's outcome.
    export_outcome: Option<(HostSentence, Tone)>,
    import_outcome: Option<(HostSentence, Tone)>,
    /// Each button shares its scroll region with the line below it. The reveal needs both sets of bounds
    /// when they won't fit together.
    pub(super) export_line: LineMeasurement,
    pub(super) import_line: LineMeasurement,
    /// Restoring focus (R-DK175) can scroll a long refusal out of view again. Keep the question's
    /// close subscription until dismissal or a replacement.
    _import_closed: Option<gpui::Subscription>,
    /// The export or inspection that is out, with its follow-up. Held here, so when the page goes it drops, and with it
    /// the helm client's request (an export then writes nothing). The wait for a panel is not here but in
    /// [`PanelWaits`], and the import itself belongs to the operation store.
    _work: Option<Task<()>>,
}

// ---- The file panels ------------------------------------------------------------------------------------------------

/// The waits for the Save and Open panels this page opened, owned by the app instead of the page (R-YBFYG).
///
/// The system can leave a panel on screen, and usable, after Settings has closed or a reset has retired the UI session.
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
        (Ok(Ok(None)) | Err(_), Some(page)) => page.update(cx, |page, cx| page.idle(cx)),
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
            phase: Phase::Idle,
            export_outcome: None,
            import_outcome: None,
            export_line: Rc::default(),
            import_line: Rc::default(),
            _import_closed: None,
            _work: None,
        }
    }

    /// The handle settings search focuses for `control`, or `None` for an export opt-in while it is locked: a disabled
    /// checkbox takes no focus, so search shows the section instead. The buttons stay focusable while busy.
    pub(super) fn search_focus(&self, control: Control) -> Option<FocusHandle> {
        match control {
            Control::Credentials => (!self.busy()).then(|| self.credentials_focus.clone()),
            Control::Tunnels => (!self.busy()).then(|| self.tunnels_focus.clone()),
            Control::Export => Some(self.export_focus.clone()),
            Control::Import => Some(self.import_focus.clone()),
        }
    }

    /// Whether a close of Settings waits for this page ([`SettingsDialog::close_busy`]): an export or an inspection
    /// is out (R-NR1D5), or the import itself. An open panel does not hold the close.
    pub(super) fn holds_close(&self) -> bool {
        match self.phase {
            Phase::Exporting | Phase::Inspecting | Phase::Importing | Phase::Settling => true,
            Phase::Idle | Phase::Choosing => false,
        }
    }

    /// This frame doesn't draw the page (search results or another section are up). Forget what Export last showed: a
    /// return with the same choices would otherwise reuse it, and Export would act before the page is on screen again
    /// (R-DT3YT, R-TS3VJ).
    pub(super) fn undrawn(&mut self) {
        self.export_frame.clear();
    }

    fn busy(&self) -> bool {
        self.phase != Phase::Idle
    }

    /// Tell Settings about the new line before resuming a waiting close. A failure must keep Settings
    /// open even if no frame has drawn it yet.
    fn set_outcome(
        &mut self,
        card: Card,
        sentence: HostSentence,
        tone: Tone,
        cx: &mut Context<Self>,
    ) {
        match card {
            Card::Export => {
                self.export_outcome = Some((sentence, tone));
                self.export_line.set(None);
                cx.emit(LineEvent::ExportChanged {
                    failed: tone == Tone::Failed,
                });
            }
            Card::Import => {
                self.import_outcome = Some((sentence, tone));
                cx.emit(LineEvent::ImportChanged);
            }
        }
        cx.notify();
    }

    /// Queue completion behind the line change. An operations notification
    /// can reach Settings first, so the page must still hold the close until
    /// the subscriber can record the refusal and resume in the same update.
    fn settled(&mut self, card: Card, failed: bool, cx: &mut Context<Self>) {
        self.phase = Phase::Settling;
        cx.emit(LineEvent::Settled {
            refused: failed.then(|| card.button()),
        });
    }

    // ---- Export ----------------------------------------------------------------------------------------------------

    /// **Export configuration…**: ask where to save, then have the helm write the bundle there.
    ///
    /// `options` are the choices in the frame that offered Export (R-DT3YT), carried through the native panel to the
    /// request. Settings stays usable behind that panel on macOS, so both opt-ins are locked until the export ends
    /// (R-5YFKT, [`Self::choose`]): otherwise unchecking credentials would take the "Not encrypted." banner away while
    /// Save still wrote them.
    fn export(&mut self, options: ExportConfigRequest, cx: &mut Context<Self>) {
        if self.busy() {
            return;
        }
        if transfers(cx).is_none() {
            self.set_outcome(Card::Export, not_connected(Card::Export), Tone::Failed, cx);
            return;
        }
        // A box clicked just before Export, with no redraw between, has changed the page but not `options`. Go back to
        // what was shown, so the locked boxes and the banner describe the file being written.
        self.options = options;
        forget_dropped(DROPPED_EXPORTS, cx);
        // The home directory is only where the panel starts; the user picks the destination.
        let directory = std::env::home_dir().unwrap_or_else(|| PathBuf::from("/"));
        let picked = cx.prompt_for_new_path(&directory, Some(&suggested_name()));
        // The last result stays until an export really starts. Cancelling the panel must not forget a failure
        // nobody has seen (R-5YFKT).
        self.phase = Phase::Choosing;
        cx.notify();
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
            self.idle(cx);
            self.set_outcome(Card::Export, not_connected(Card::Export), Tone::Failed, cx);
            return;
        };
        let ExportConfigRequest {
            include_credentials,
            include_ssh_host_tunnels,
        } = options;
        self.phase = Phase::Exporting;
        self.export_outcome = None;
        self.export_line.set(None);
        cx.emit(LineEvent::ExportStarted);
        cx.emit(LineEvent::ExportChanged { failed: false });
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
                this.update(cx, |page, cx| {
                    let failed = result.is_err();
                    let line = match result {
                        Ok(()) => exported_line(&destination, include_credentials),
                        Err(error) => HostSentence::new(EXPORT_OUTCOME_ID)
                            .text("Not exported: ")
                            .host(&reason(&error)),
                    };
                    page.set_outcome(
                        Card::Export,
                        line,
                        if failed { Tone::Failed } else { Tone::Done },
                        cx,
                    );
                    page.settled(Card::Export, failed, cx);
                })
                .ok()
            });
        }));
    }

    /// Change an export opt-in, unless a panel or a transfer is out.
    ///
    /// The checkboxes are drawn disabled then, but that takes a frame: a click that follows the press of Export before
    /// the next redraw still reaches the enabled handler. It must not change what the page says the file will hold.
    fn choose(&mut self, change: impl FnOnce(&mut ExportConfigRequest), cx: &mut Context<Self>) {
        if self.busy() {
            return;
        }
        change(&mut self.options);
        cx.notify();
    }

    /// Release the buttons after cancellation or after Settings takes the result.
    fn idle(&mut self, cx: &mut Context<Self>) {
        self.phase = Phase::Idle;
        cx.notify();
    }

    /// The system could not show its file panel.
    fn panel_failed(&mut self, card: Card, error: &str, cx: &mut Context<Self>) {
        self.phase = Phase::Idle;
        let line = HostSentence::new(card.outcome_id())
            .text("Could not open the file dialog: ")
            .host(&HostText::from_host(error.to_owned()));
        self.set_outcome(card, line, Tone::Failed, cx);
    }

    /// The chosen path cannot be sent: the helm's API carries paths as UTF-8 strings.
    fn not_utf8(&mut self, card: Card, path: &Path, cx: &mut Context<Self>) {
        self.phase = Phase::Idle;
        let line = HostSentence::new(card.outcome_id())
            .text("Farhelm cannot use ")
            .mono(&HostText::from_host(path.to_string_lossy().into_owned()))
            .text(" because the path isn't valid UTF-8. Choose a different location.");
        self.set_outcome(card, line, Tone::Failed, cx);
    }

    // ---- Import: choosing and inspecting -------------------------------------------------------------------------

    /// **Import configuration…**: unless other work rules an import out now, ask for a file, have the helm inspect
    /// it, and ask the import question from that inspection.
    fn import(&mut self, cx: &mut Context<Self>) {
        if self.busy() {
            return;
        }
        if let Some(reason) = import_refusal(&self.dialog, cx) {
            self.set_outcome(
                Card::Import,
                HostSentence::new(IMPORT_OUTCOME_ID).text(reason),
                Tone::Failed,
                cx,
            );
            return;
        }
        if transfers(cx).is_none() {
            self.set_outcome(Card::Import, not_connected(Card::Import), Tone::Failed, cx);
            return;
        }
        forget_dropped(DROPPED_IMPORTS, cx);
        let picked = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Import".into()),
        });
        // Cancel leaves the last result in place. Only a new check has
        // progress to show instead.
        self.phase = Phase::Choosing;
        cx.notify();
        let page = cx.weak_entity();
        let wait = App::spawn(cx, async move |cx| {
            let answer = picked
                .await
                .map(|answer| answer.map(|paths| paths.and_then(|paths| paths.into_iter().next())));
            // Coming back is first, so that whatever comes of the file (a refusal here, a failed check, the question)
            // is in view.
            let chosen = cx.update(|cx| {
                let (page, file) = answered(answer, &page, DroppedTransfer::ImportAfterClose, cx)?;
                let window = page.read(cx).window;
                window
                    .update(cx, |_, window, cx| come_back(&page, window, cx))
                    .unwrap_or(false)
                    .then_some((page, file))
            });
            // An update of its own, so the mark taken there comes after everything that showing the page set off.
            if let Some((page, file)) = chosen {
                cx.update(|cx| page.update(cx, |page, cx| page.inspect(file, cx)));
            }
        });
        PanelWaits::hold(wait, cx);
    }

    /// The Open panel returned `file` and the page is shown again: have the helm inspect the file, then ask the import
    /// question from that inspection.
    fn inspect(&mut self, file: PathBuf, cx: &mut Context<Self>) {
        // Again, as in `write_export`.
        forget_dropped(DROPPED_IMPORTS, cx);
        if file.to_str().is_none() {
            self.not_utf8(Card::Import, &file, cx);
            return;
        }
        let Some(transfers) = transfers(cx) else {
            self.idle(cx);
            self.set_outcome(Card::Import, not_connected(Card::Import), Tone::Failed, cx);
            return;
        };
        // R-P7CB7: the native panel was the user's last action, so the question may open only if nothing else happens
        // between its answer and the helm's. The mark is taken now, after the panel, not at the press.
        let mark = Mark::take(cx);
        self.phase = Phase::Inspecting;
        self.import_outcome = None;
        cx.notify();
        // Only now does the page have the line that says the file is being checked: scrolled any earlier, it would stop
        // short of it.
        cx.emit(LineEvent::ImportChanged);
        let page = cx.weak_entity();
        self._work = Some(cx.spawn(async move |this, cx| {
            let inspected = transfers.inspect_config_import(file.clone()).await;
            cx.update(|cx| {
                // Someone who has moved on keeps the page they went to.
                if !focus::has_moved_on(&mark, cx)
                    && let Ok(dialog) = this.read_with(cx, |page, _| page.dialog.clone())
                {
                    show_again(&dialog, cx);
                }
                let asking = this
                    .update(cx, |page, cx| page.inspected(&file, inspected, &mark, cx))
                    .ok()
                    .flatten();
                // Asked outside the page's own update: the question reads the dialog's drafts as it opens.
                if let Some(inspection) = asking
                    && let Some(page) = page.upgrade()
                {
                    let window = page.read(cx).window;
                    let _ = window.update(cx, |_, window, cx| {
                        ask(&page, file, inspection, &mark, window, cx)
                    });
                }
            });
        }));
    }

    /// The helm answered the inspection of `file`. Returns the inspection to ask about, or `None` when there is
    /// nothing to ask: the inspection failed (said on the outcome line), or the user moved on while it ran (R-51X61:
    /// a question must not open over what they went on to do; the line says so instead).
    fn inspected(
        &mut self,
        file: &Path,
        inspected: Result<ConfigBundleInspection, TransferError>,
        mark: &Mark,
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
                self.set_outcome(Card::Import, line, Tone::Failed, cx);
                self.settled(Card::Import, true, cx);
                return None;
            }
        };
        let asking = if focus::has_moved_on(mark, cx) {
            let line = HostSentence::new(IMPORT_OUTCOME_ID)
                .text("Import cancelled because you moved to something else while Farhelm checked ")
                .mono(&name)
                .text(". Choose Import configuration… to try again.");
            self.set_outcome(Card::Import, line, Tone::Done, cx);
            None
        } else {
            Some(inspection)
        };
        self.settled(Card::Import, false, cx);
        asking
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
        if let Some(reason) = import_refusal(&self.dialog, cx) {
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
                self.phase = Phase::Importing;
                cx.emit(LineEvent::ImportChanged);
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

    /// The import was refused before it was sent: say why both in the question, which stays open, and on the page, so
    /// the reason is still there if the user cancels the question.
    fn refused(&mut self, line: HostSentence, attempt: Attempt, cx: &mut Context<Self>) {
        attempt.failed(line.clone().with_id(REFUSAL_ID), cx);
        self.set_outcome(Card::Import, line, Tone::Failed, cx);
    }
}

/// The Open panel returned a file for `page`: show Export & import again, and say whether the import may go on
/// (R-818J3).
///
/// Settings can stay usable behind the panel, so the user may have moved to another page or to search since. Choosing
/// the file is their latest action, so the page comes back for it. It does not come back over something they still have
/// to answer. With a question, dialog or menu open over Settings, an unanswered Tensorlake key question, a leftover
/// list's Delete waiting or running, or a cache clear in progress, the import stops here. A notice says so, since a
/// line on this page could be out of view and could go with Settings once that question is answered.
///
/// The top layer is compared, not the layers opened from Settings: a dialog opened from an approval card covers
/// Settings but belongs to no layer.
fn come_back(page: &Entity<Transfer>, window: &mut Window, cx: &mut App) -> bool {
    let Some(dialog) = page.read(cx).dialog.upgrade() else {
        // `answered` has just seen the dialog, so this does not happen, and needs no notice of its own.
        return false;
    };
    let settings = dialog.read(cx);
    if layers::top_layer(window, cx) != settings.layer
        || settings.leftover_delete_active(cx)
        || settings.cache_clear_active()
        || settings.key_question_open(cx)
    {
        page.update(cx, |page, cx| page.idle(cx));
        notices::post(Notice::TransferDropped(DroppedTransfer::ImportCovered), cx);
        return false;
    }
    dialog.update(cx, |dialog, cx| {
        // A close still waiting for a save is older than this choice. Left to go on, it could open its own question
        // over the import question, or close Settings over the reason a file was refused.
        dialog.take_back_close();
        dialog.show_page(Section::Transfer, window, cx);
    });
    true
}

/// Show Export & import again for what came of a chosen file (R-818J3). A save that was out when the file was chosen
/// can have been refused since, and a refused save can show its own page (R-6EQWQ, R-MBG7X).
fn show_again(dialog: &WeakEntity<SettingsDialog>, cx: &mut App) {
    let Ok(window) = dialog.read_with(cx, |dialog, _| dialog.window) else {
        return;
    };
    let _ = window.update(cx, |_, window, cx| {
        dialog.update(cx, |dialog, cx| {
            dialog.show_page(Section::Transfer, window, cx)
        })
    });
}

/// The question's line for a refused import.
pub(super) const REFUSAL_ID: &str = "settings-import-refusal";

/// Settle the import question and show the result on the page. A possible replacement invalidates the other
/// Settings pages and the attention list's Always update failure. That failure belongs to the UI session, so
/// even if Settings closed and both weak handles have expired, the import still has work to do.
///
/// Three outcomes, because the user's next step differs:
///
/// - Imported: the question closes and the line says what came in.
/// - Refused before anything changed (the helm's 4xx refusals, or a request that never left): the question stays open
///   with the helm's reason (R-D49ES), so the user can wait out a blocker or cancel, and the page's line keeps the reason
///   after a cancel.
/// - Unknown ([`may_have_replaced`]): the question closes, so its answer cannot send a second replacement of whatever
///   the first one left, and the line says the configuration may have been replaced, with the helm's or the helm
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
        show_again(dialog, cx);
    }
    let (line, tone) = match &result {
        Ok(imported) => (imported_line(imported), Tone::Done),
        Err(error) if replaced => (
            HostSentence::new(IMPORT_OUTCOME_ID)
                .text("The import may have replaced this Farhelm's configuration: ")
                .host(&reason(error))
                .text(host_text::sentence_gap(&reason(error)))
                .text("Review your current settings before trying again."),
            Tone::Failed,
        ),
        Err(error) => (
            HostSentence::new(IMPORT_OUTCOME_ID)
                .text("Not imported: ")
                .host(&reason(error)),
            Tone::Failed,
        ),
    };
    if replaced {
        attempt.succeeded(cx);
    } else {
        attempt.failed(line.clone().with_id(REFUSAL_ID), cx);
    }
    let _ = page.update(cx, |page, cx| {
        // A successful or possibly committed import closes its own question and reveals its own result.
        if replaced {
            page._import_closed = None;
        }
        page.set_outcome(Card::Import, line, tone, cx);
        page.settled(Card::Import, false, cx);
    });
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

/// Why an import cannot start now, in the app's words, or `None` when it can. The import replaces what other work in
/// flight acts on, so it is refused while that work is out rather than racing it: another Settings save, Test, Clear or Delete (whose
/// form the import would reset under it), a launch, or a host-registry change (R-0762X).
///
/// An unanswered Tensorlake key question, or a leftover list's Delete question or running Delete (Containers,
/// Tensorlake), refuses it too (R-818J3): the import drops those pages, which would dismiss the question unanswered
/// while the container or sandbox it asks about is still there (R-2805S), and lose a failed Delete's reason, the same
/// harm a closing Save waits on them for (R-56SP9). A cache clear has its only outcome on its page too.
fn import_refusal(dialog: &WeakEntity<SettingsDialog>, cx: &App) -> Option<&'static str> {
    let dialog = dialog.upgrade();
    if dialog
        .as_ref()
        .is_some_and(|dialog| dialog.read(cx).forms_busy(cx))
    {
        Some(
            "Not imported: Settings is still saving a change. Wait for it to finish, then import again.",
        )
    } else if dialog
        .as_ref()
        .is_some_and(|dialog| dialog.read(cx).key_question_open(cx))
    {
        Some("Not imported: confirm or cancel the Tensorlake API key prompt, then import again.")
    } else if dialog
        .as_ref()
        .is_some_and(|dialog| dialog.read(cx).leftover_delete_active(cx))
    {
        Some(
            "Not imported: a container or sandbox deletion is still waiting for confirmation or running. Finish it first, then try again.",
        )
    } else if dialog
        .as_ref()
        .is_some_and(|dialog| dialog.read(cx).cache_clear_active())
    {
        Some(
            "Not imported: Farhelm is clearing a host's cache. Wait for it to finish, then import again.",
        )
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
/// R-D49ES describes, unless the user has moved on since `mark`. It closes when the page goes (Settings closed).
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
                // Settings closed under the question, which then closes with it; nothing is left to import into.
                None => attempt.succeeded(cx),
            }
        },
        window,
        cx,
    );

    // The question can be dismissed without telling its asker. Once focus has returned (R-DK175),
    // show the refusal again without moving focus. A clean cancellation has no line to show.
    let weak = page.downgrade();
    let closed = layer.and_then(|layer| {
        layers::when_closed(layer, window, cx, move |_, cx| {
            let _ = weak.update(cx, |page, cx| {
                page._import_closed = None;
                if matches!(page.import_outcome, Some((_, Tone::Failed))) {
                    cx.emit(LineEvent::ImportChanged);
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
        .on_click(move |_, _, cx| {
            if let Some(&options) = action.shown() {
                let _ = weak.update(cx, |page, cx| page.export(options, cx));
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
        .on_click(move |_, _, cx| {
            let _ = weak.update(cx, |page, cx| page.import(cx));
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

    /// Only the card doing the work replaces its previous outcome with progress.
    fn status_line(&self, card: Card, cx: &Context<Self>) -> Option<Stateful<Div>> {
        let palette = theme::palette(cx);
        let working = match (card, self.phase) {
            (Card::Export, Phase::Exporting) => Some("Exporting…"),
            (Card::Import, Phase::Inspecting) => Some("Checking the file…"),
            (Card::Import, Phase::Importing) => Some("Importing…"),
            _ => None,
        };
        let (outcome, measurement) = match card {
            Card::Export => (&self.export_outcome, &self.export_line),
            Card::Import => (&self.import_outcome, &self.import_line),
        };
        let (line, export_failed) = if let Some(words) = working {
            (
                choices::outcome_line(card.outcome_id(), Role::Status, theme::color(palette.fg_1))
                    .aria_label(words)
                    .child(words),
                false,
            )
        } else {
            let (sentence, tone) = outcome.as_ref()?;
            let (role, ink) = match tone {
                Tone::Done => (Role::Status, palette.fg_1),
                Tone::Failed => (Role::Alert, palette.danger),
            };
            (
                choices::outcome_line(card.outcome_id(), role, theme::color(ink))
                    .aria_label(sentence.accessible_name())
                    .child(sentence.clone()),
                card == Card::Export && *tone == Tone::Failed,
            )
        };
        Some(
            line.relative()
                .child(measure_line(measurement.clone(), export_failed)),
        )
    }
}

/// The button can be in view with a long path or a refusal clipped below it. Measure the text itself.
/// For a failed export taller than the viewport only its top can be required (R-6EQWQ).
fn measure_line(measurement: LineMeasurement, export_failed: bool) -> impl IntoElement {
    gpui::canvas(
        move |bounds, window, _| {
            export_failed.then(|| {
                window
                    .insert_hitbox(bounds, gpui::HitboxBehavior::Normal)
                    .id
            })
        },
        move |bounds, hitbox, window, _| {
            let clip = window.content_mask().bounds;
            let visible_failure = hitbox.filter(|_| {
                bounds.top() >= clip.top()
                    && bounds.top() < clip.bottom()
                    && (bounds.size.height > clip.size.height || bounds.bottom() <= clip.bottom())
                    && bounds.left() >= clip.left()
                    && bounds.right() <= clip.right()
            });
            measurement.set(Some(LinePaint {
                bounds,
                visible_failure,
            }));
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

impl SettingsDialog {
    /// A new export supersedes the old failure just as seeing its line
    /// settles it. Neither event acknowledges an unrelated form refusal.
    fn clear_export_failure(&mut self) {
        self.unseen_export_failure = false;
        if matches!(self.close_outcome, Some(editing::CloseOutcome::Export)) {
            self.close_outcome = None;
        }
    }

    /// A new export replaces the line and clears its mark. An import leaves both alone. Scroll to Import
    /// even under its own question, so the refusal is in view on Cancel (R-818J3). Export can finish under
    /// an unrelated question, where the page should stay put.
    pub(super) fn transfer_changed(
        &mut self,
        page: &Entity<Transfer>,
        event: &LineEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            LineEvent::ExportStarted => {
                self.clear_export_failure();
                cx.notify();
            }
            LineEvent::ExportChanged { failed } => {
                if *failed {
                    self.unseen_export_failure = true;
                    cx.notify();
                }
                if layers::top_layer(window, cx) == self.layer {
                    self.show_transfer_outcome(Control::Export, cx);
                }
            }
            LineEvent::ImportChanged => self.show_transfer_outcome(Control::Import, cx),
            LineEvent::Settled { refused } => {
                // The line event has already reached Settings, even before
                // paint. Release the page before close_settled reads it.
                page.update(cx, |page, cx| page.idle(cx));
                let refusal = refused.map(|control| {
                    editing::CloseRefusal::switch(
                        Section::Transfer,
                        Some(super::search::Target::Transfer(control).into()),
                    )
                });
                self.close_settled(refusal, window, cx);
            }
        }
    }

    /// Check only the line painted in this frame. An approval card paints later and doesn't count as a
    /// layer (R-YNWCW). Only after this frame finishes can its hitboxes tell us whether anything covered
    /// the line. That's also when we can notify Settings (R-6A4K7).
    pub(super) fn watch_failure(&self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_see_export_failure(window, cx) {
            return;
        }
        let Some(page) = &self.transfer else {
            return;
        };
        let measurement = page.read(cx).export_line.clone();
        measurement.set(None);
        let dialog = cx.weak_entity();
        window.defer(cx, move |window, cx| {
            if let Some(LinePaint {
                bounds,
                visible_failure: Some(hitbox),
            }) = measurement.get()
                && layers::pointer_covers(hitbox, bounds, window, cx) == Some(false)
            {
                let _ = dialog.update(cx, |dialog, cx| {
                    if dialog.can_see_export_failure(window, cx) {
                        dialog.clear_export_failure();
                        cx.notify();
                    }
                });
            }
        });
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
