//! The notice center: the one place that decides when a notice is posted to, and withdrawn from, the surfaces that
//! show it.
//!
//! R-48FS7 and R-M97AP: it is a code owner, not a new surface. The old app decided "should the
//! user hear about this now" in each feature. Here a feature reports what happened ([`post`], [`withdraw`]) and the
//! notice center alone keeps what is showing; the surfaces read [`posted`] when they draw. A notice is never shown by
//! its feature directly.
//!
//! The center holds notices for the window's approval region and banners. Session row bells and the rail's
//! Notifications panel draw the records that the helm pushes to the store. The sound owner decides when to play
//! status chimes.
//!
//! A notice can carry the host values it names. The banners for an interrupted or failed upload, an ended download,
//! an unfinished copy, a refused tab close and discarded typing keep the title, file names, saved path or host's
//! message as host text.
//! They remain safe to draw after the session row and terminal are gone. The one for a host command keeps the host's
//! name as its row in Hosts shows it. A waiting launch notice follows its source's title while the session is listed.

use std::hash::{Hash, Hasher};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use gpui::{App, AppContext as _, ElementId, Entity, Global, SharedString};

use crate::host_text::{HostSentence, HostText, Line};
use crate::hosts::HostQuestion;
pub use crate::voice::notice::KeptRecording;

/// Everything the notice center can show. Exhaustive, so adding a notice makes every surface decide about it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Notice {
    /// The connection to the helm was lost and the window was rebuilt (R-SWM7Z).
    /// Stays until the user dismisses it.
    ConnectionLost,
    /// Open launcher brings back the form shown at the press. Its owner withdraws the notice once no form
    /// waits behind it, including on a reset (R-1ZYR9, R-G2CDR).
    WaitingLaunch(Rc<WaitingLaunch>),
    /// A sequence applied without opening New. These are the launcher's
    /// own choice explanations, independent of whether the launch succeeds.
    TemplateChoices(SharedString),
    /// An answer to an agent's approval card arrived after its request had stopped waiting (answered elsewhere,
    /// expired, or its session gone), so it did not take effect. `always` is set after an Always allow, whose host
    /// setting the helm stores before it looks for the request. Drawn by the approval region above its waiting
    /// list, as the old app drew it, never as a banner; it stays until the user dismisses it, and a later late answer
    /// replaces it.
    LateAnswer { always: bool },
    /// Files whose upload was cut off with no surface to report it (R-DYVZK). The banner outlives the
    /// session and connection that held the uploads.
    InterruptedUpload(Rc<InterruptedUploads>),
    /// One file failed while its upload strip was hidden or dimmed (R-EDBS2). The banner is the only report,
    /// so it stays across resets until dismissed.
    UploadFailed(Rc<FailedUpload>),
    /// A save into Downloads that ended while the terminal or chat it was started in wasn't the one shown, or was
    /// dimmed under the unavailable card, whose status line would otherwise have said so (R-9XT34). A failure the line
    /// did say comes here too when that card hides it before the user pressed it away. Apart from
    /// [`Notice::InterruptedUpload`], which reports a batch whose end is unknown: this is one save, and its end is
    /// known.
    DownloadEnded(Rc<EndedDownload>),
    /// A file-contents copy ended without writing, and its status line can't tell the user why (R-NY7J3).
    CopyInterrupted(Rc<InterruptedCopy>),
    /// Closing a terminal tab was refused, or could not confirm its cleanup, and the strip that showed the reason, or
    /// would have, is gone or has dropped the tab (R-W9PAV, `terminal::set`). If the user comes back to the session and
    /// the tab is still listed, its line shows there as well.
    TabCloseRefused(Rc<RefusedTabClose>),
    /// The opening terminal tab couldn't tell the user that it discarded their typing (R-8E0C9).
    TypingDiscarded(Rc<DiscardedTyping>),
    /// The helm refused an explicit Don't show again after the highlights dialog closed.
    UpgradeHighlightsOptOutFailed,
    /// Setting up a host or sandbox that Hosts doesn't list yet didn't start, and only the line at the top of Hosts
    /// says why, which was closed (R-1AZV3). `hosts::status` posts it, and withdraws it when Hosts opens or that line
    /// goes.
    HostSetupNotStarted,
    /// A command on a host that Hosts lists was refused, didn't start, didn't finish in time or has to be chosen again,
    /// and only Hosts says so, which was closed (R-1AZV3). Posted and withdrawn by `hosts::status`, as
    /// [`Notice::HostSetupNotStarted`] is.
    HostCommand(Rc<HostCommand>),
    /// The same for Update all, whose message is about no one host.
    UpdateAllNotStarted,
    /// A host question's "don't ask again" was not saved while Hosts, where a line reports it, was closed (R-GP73S). It
    /// says all there is to do, so opening Hosts leaves it. `hosts` withdraws it once the question is off, or when a
    /// later "don't ask again" of the same kind goes out.
    HostQuestionStays(HostQuestion),
    /// A dictated recording that waits where the user can't see it. `voice::notice` decides which ones do and
    /// [`show_recordings`] posts, updates and withdraws them together, so nothing posts one by itself.
    KeptRecording(Rc<KeptRecording>),
    /// The microphones couldn't be listed or changed. The app's words say which, and the reason can quote macOS or
    /// the helm, so it stays host text until the banner draws [`microphone_sentence`].
    MicrophoneNotChanged(&'static str, HostText),
    /// Unconfirmed microphone shutdown and the reason a
    /// recording ended before any audio arrived can outlive the recording.
    /// The text identifies the notice to withdraw when the host confirms a
    /// suspension after the session disconnected.
    VoiceInputFailed(SharedString),
    /// A configuration export or import that Settings dropped after the user had chosen its file, at a moment when
    /// Export & import could not say so itself. Withdrawn once the user starts the same thing again, and once more
    /// when that try's file is chosen, or it would still say that nothing was exported or imported beside the result.
    TransferDropped(DroppedTransfer),
    /// A bulk action went out without sessions it was to cover, because the list stopped showing them after the user
    /// asked for it (R-G7ACS). A row the list doesn't show has nowhere to say so.
    SessionsSkipped(Rc<SkippedSessions>),
}

/// Which file choice Settings dropped, and why.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DroppedTransfer {
    /// A question, dialog or menu covered the transfer when the Open panel answered (R-818J3).
    ImportCovered,
    /// The Save panel outlived the Settings page that opened it across a connection reset (R-5YFKT).
    ExportAfterClose,
    /// The same for the Open panel.
    ImportAfterClose,
}

impl DroppedTransfer {
    fn text(self) -> &'static str {
        match self {
            DroppedTransfer::ImportCovered => {
                "Nothing was imported because something else was open over Settings. Close it, then import again."
            }
            // The panel can also have answered with an error, so these don't say that a file was chosen.
            DroppedTransfer::ExportAfterClose => {
                "Nothing was exported because Settings had already closed. \
                 To try again, go to Settings → Export & import."
            }
            DroppedTransfer::ImportAfterClose => {
                "Nothing was imported because Settings had already closed. \
                 To try again, go to Settings → Export & import."
            }
        }
    }
}

impl Notice {
    /// The session can already be gone. Take its title from when the user opened the tab.
    /// Two such tabs in one session need separate Dismiss buttons even when the words match.
    pub(crate) fn discarded_typing(title: Option<HostText>) -> Self {
        Self::TypingDiscarded(Rc::new(DiscardedTyping {
            occurrence: next_occurrence(),
            title: title.filter(|title| !title.raw().is_empty()),
        }))
    }

    /// The notice's accessible text, with every host value in it escaped. A banner draws [`Notice::sentence`] instead,
    /// so each file name, session title and host message keeps its direction isolation.
    pub fn text(&self) -> SharedString {
        match self {
            Notice::ConnectionLost => {
                "Lost connection to the helm. Anything you did right before may or may not have \
                 gone through."
                    .into()
            }
            Notice::WaitingLaunch(launch) => launch.sentence().accessible_name(),
            Notice::LateAnswer { always: false } => {
                "That approval request had already closed before your answer arrived, so nothing \
                 changed."
                    .into()
            }
            Notice::LateAnswer { always: true } => {
                "That approval request had already closed before your answer arrived, so nothing \
                 ran. Always-allow for this kind of request may still have been turned on — check \
                 the host's settings to be sure."
                    .into()
            }
            Notice::InterruptedUpload(upload) => upload.sentence().accessible_name(),
            Notice::UploadFailed(upload) => upload.sentence.accessible_name(),
            Notice::DownloadEnded(download) => download.sentence().accessible_name(),
            Notice::CopyInterrupted(copy) => copy.sentence().accessible_name(),
            Notice::KeptRecording(kept) => kept.sentence().accessible_name(),
            Notice::TabCloseRefused(refused) => refused.sentence().accessible_name(),
            Notice::TypingDiscarded(discard) => discard.sentence().accessible_name(),
            Notice::MicrophoneNotChanged(action, reason) => {
                microphone_sentence(action, reason).accessible_name()
            }
            Notice::VoiceInputFailed(message) | Notice::TemplateChoices(message) => message.clone(),
            Notice::TransferDropped(dropped) => dropped.text().into(),
            Notice::UpgradeHighlightsOptOutFailed => {
                "Couldn't turn off What's new popups. Try again under Settings → App.".into()
            }
            Notice::HostSetupNotStarted => {
                "Host setup didn't start. Open Hosts to see why.".into()
            }
            Notice::HostCommand(command) => command.sentence().accessible_name(),
            Notice::UpdateAllNotStarted => {
                "Update all didn't start. Open Hosts to see why.".into()
            }
            Notice::HostQuestionStays(HostQuestion::Setup) => {
                "Couldn't turn on \"Set up new hosts without asking\". Try again under Settings → Hosts."
                    .into()
            }
            Notice::HostQuestionStays(HostQuestion::Remove) => {
                "Couldn't turn on \"Remove hosts without asking\". Try again under Settings → Hosts."
                    .into()
            }
            Notice::SessionsSkipped(skipped) => skipped.text(),
        }
    }

    /// The notice's words as its banner draws them, under `id`. Exhaustive, so a new notice decides whether it names
    /// host values, which must stay parts of their own (R-N9C6S), or arrives as one text already.
    pub(crate) fn sentence(&self, id: impl Into<ElementId>) -> HostSentence {
        match self {
            Notice::InterruptedUpload(upload) => upload.sentence().with_id(id),
            Notice::UploadFailed(upload) => upload.sentence.clone().with_id(id),
            Notice::WaitingLaunch(launch) => launch.sentence().with_id(id),
            Notice::DownloadEnded(download) => download.sentence().with_id(id),
            Notice::CopyInterrupted(copy) => copy.sentence().with_id(id),
            Notice::KeptRecording(kept) => kept.sentence().with_id(id),
            Notice::TabCloseRefused(refused) => refused.sentence().with_id(id),
            Notice::TypingDiscarded(discard) => discard.sentence().with_id(id),
            Notice::HostCommand(command) => command.sentence().with_id(id),
            Notice::MicrophoneNotChanged(action, reason) => {
                microphone_sentence(action, reason).with_id(id)
            }
            Notice::ConnectionLost
            | Notice::LateAnswer { .. }
            | Notice::VoiceInputFailed(_)
            | Notice::TemplateChoices(_)
            | Notice::TransferDropped(_)
            | Notice::UpgradeHighlightsOptOutFailed
            | Notice::HostSetupNotStarted
            | Notice::UpdateAllNotStarted
            | Notice::HostQuestionStays(_)
            | Notice::SessionsSkipped(_) => HostSentence::new(id).text(self.text()),
        }
    }
}

/// Each kind shares one Open launcher button. Keep warnings about a possible or confirmed start separate
/// from ordinary refusals and questions, since trying again could create a second session (R-Q8HQG).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum LaunchNotice {
    NotStarted,
    /// A sent create or restart got no usable answer within the bound. Keep this separate from
    /// [`Self::StillWaiting`] so it does not promise a later notification (R-W9SPS).
    MayStillStart,
    /// The helm was still waiting for the host at the bound, so a late failure will reach Notifications. This and
    /// [`Self::MayStillStart`] can each have drafts waiting behind them (R-G2CDR).
    StillWaiting,
    /// The host accepted the session but the desktop has no session ID for its first message.
    SessionUnreadable,
    ReplacementStarted,
    EnvironmentUnknown,
}

impl LaunchNotice {
    /// Stable across renames and across a change of which form the button opens.
    pub(crate) fn id(self) -> &'static str {
        match self {
            Self::NotStarted => "LaunchNotStarted",
            Self::MayStillStart => "LaunchMayStillStart",
            Self::StillWaiting => "LaunchStillWaiting",
            Self::SessionUnreadable => "LaunchSessionUnreadable",
            Self::ReplacementStarted => "ReplacementStarted",
            Self::EnvironmentUnknown => "EnvironmentLaunchUnknown",
        }
    }
}

/// The outcome of starting a new session (including a Clone) says nothing about an existing
/// session. Replace and Restart both act on one, with different risks if the reply is lost.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LaunchAction {
    Start,
    Replace,
    Restart,
}

impl LaunchAction {
    /// The action as the subject of a sentence, in the words the helm's own waiting message uses.
    fn noun(self) -> &'static str {
        match self {
            Self::Start => "the launch",
            Self::Replace => "Replace",
            Self::Restart => "Restart",
        }
    }

    /// What the host has yet to confirm about the session, as the end of a sentence.
    fn past(self) -> &'static str {
        match self {
            Self::Start => "started",
            Self::Replace => "was replaced",
            Self::Restart => "restarted",
        }
    }
}

/// A quick launch can need more input without anything having failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WaitingReason {
    Refused,
    Question,
    MoreChoices,
    /// The launcher needs a fresh press after showing a permission increase.
    Review,
}

/// The newest form and how many more wait behind it. Equality is by kind so a new failure can take
/// over the banner. Its buttons also need the form id to tell those failures apart (R-G2CDR).
#[derive(Debug)]
pub struct WaitingLaunch {
    pub(crate) kind: LaunchNotice,
    pub(crate) form: gpui::EntityId,
    pub(crate) action: LaunchAction,
    pub(crate) reason: WaitingReason,
    /// The full warning when the action needs more specific advice than the session-list check (R-Q8HQG).
    pub(crate) detail: Option<HostText>,
    pub(crate) name: Option<HostText>,
    pub(crate) more: usize,
}

/// Inspect the shared notice in launcher and template tests. A question and a refusal have the same
/// identity, so checking for membership alone wouldn't tell which one the user was shown.
#[cfg(test)]
pub(crate) fn waiting_launch(cx: &App) -> Option<Rc<WaitingLaunch>> {
    posted(cx).into_iter().find_map(|notice| match notice {
        Notice::WaitingLaunch(launch) if launch.kind == LaunchNotice::NotStarted => Some(launch),
        _ => None,
    })
}

impl PartialEq for WaitingLaunch {
    fn eq(&self, other: &Self) -> bool {
        self.kind == other.kind
    }
}

impl Eq for WaitingLaunch {}

impl Hash for WaitingLaunch {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.kind.hash(state);
    }
}

impl WaitingLaunch {
    /// Quote a known session name in its own direction isolate. The unnamed fallback depends on whether a
    /// session already exists, and on where in the sentence it goes.
    fn subject(&self, words: HostSentence, fallback: &'static str) -> HostSentence {
        match &self.name {
            Some(name) => words.text("“").host(name).text("”"),
            None => words.text(fallback),
        }
    }

    /// What is known of the launch, without the count (R-AMCX3). Keep the warning intact even if the
    /// form has no title to put before it.
    fn sentence(&self) -> HostSentence {
        use LaunchAction::{Replace, Restart, Start};
        let words = HostSentence::new(self.kind.id());
        if let Some(detail) = &self.detail {
            let words = match &self.name {
                Some(name) => words.text("“").host(name).text("” — "),
                None => words,
            };
            return words.host_lines(detail);
        }
        match self.kind {
            LaunchNotice::NotStarted => match (self.reason, self.action) {
                (WaitingReason::Question, action) => {
                    let (fallback, verb) = match action {
                        Start => ("a new session", "starting"),
                        Replace => ("the session", "replacing"),
                        Restart => ("the session", "restarting"),
                    };
                    self.subject(words.text(format!("Answer a question before {verb} ")), fallback)
                        .text(".")
                }
                (WaitingReason::Review, _) => self
                    .subject(words.text("Review permissions before starting "), "a new session")
                    .text("."),
                (WaitingReason::MoreChoices, _) => self
                    .subject(words.text("Finish choosing settings before starting "), "a new session")
                    .text("."),
                (WaitingReason::Refused, Start) => {
                    let words = self.subject(words, "Session").text(" didn't start.");
                    if self.name.is_some() {
                        words
                    } else {
                        words.text(
                            " Open the session launcher to see why — your settings are still there.",
                        )
                    }
                }
                (WaitingReason::Refused, Replace) => self
                    .subject(words.text("Couldn't replace "), "the session")
                    .text("."),
                (WaitingReason::Refused, Restart) => self
                    .subject(words.text("There was a problem restarting "), "the session")
                    .text("."),
            },
            LaunchNotice::MayStillStart if self.name.is_none() && self.action == Start => {
                words.text("The host didn't confirm that the session started, so it may still come up. Check \
                            the session list before trying again, or open the session launcher to see the details.")
            }
            LaunchNotice::MayStillStart => {
                let verb = self.action.past();
                self.subject(words.text("The host didn't confirm that "), "the session")
                    .text(format!(" {verb}. Check the session list before trying again."))
            }
            LaunchNotice::StillWaiting => {
                let (verb, action) = (self.action.past(), self.action.noun());
                self.subject(
                    words.text("Farhelm is still waiting for the host to confirm that "),
                    "the session",
                )
                .text(format!(
                    " {verb}. Check the session list before trying again. If {action} fails or can't be \
                     confirmed, Notifications will say why."
                ))
            }
            LaunchNotice::SessionUnreadable if self.action == LaunchAction::Replace => self
                .subject(words.text("Farhelm replaced "), "the session")
                .text(" but couldn't find the new session. Open the session launcher to copy your first message. Check the session list before trying again."),
            LaunchNotice::SessionUnreadable => self
                .subject(words.text("Farhelm created "), "the session")
                .text(" but couldn't find it. Open the session launcher to copy your first message. Check the session list before trying again."),
            LaunchNotice::ReplacementStarted => {
                let words = self.subject(words.text("The new session started, but "), "the old one")
                    .text(" may still be there.");
                if self.name.is_some() {
                    words
                } else {
                    words.text(" Open the session launcher to see the details.")
                }
            }
            LaunchNotice::EnvironmentUnknown => {
                let words = words.text("Farhelm couldn't tell whether the new sandbox or container");
                let words = if self.name.is_some() {
                    self.subject(words.text(" for "), "")
                } else {
                    words
                };
                words.text(" finished starting. Check Hosts before deleting anything or launching again.")
            }
        }
    }

    /// The button leads to a draft, but inviting a retry would be wrong if a session might already be running.
    pub(crate) fn help(&self) -> &'static str {
        match (self.kind, self.reason, self.action) {
            (LaunchNotice::NotStarted, WaitingReason::Question, _) => {
                "Reopen the session launcher to answer the question"
            }
            (LaunchNotice::NotStarted, WaitingReason::MoreChoices, _) => {
                "Reopen the session launcher to finish choosing settings"
            }
            (LaunchNotice::NotStarted, WaitingReason::Review, _) => {
                "Open the session launcher to review the permission change"
            }
            (LaunchNotice::NotStarted, WaitingReason::Refused, LaunchAction::Start) => {
                "Reopen the session launcher with your settings to see why it didn't start"
            }
            (LaunchNotice::NotStarted, WaitingReason::Refused, LaunchAction::Replace) => {
                "Reopen the session launcher to see why the session couldn't be replaced"
            }
            (LaunchNotice::SessionUnreadable, _, _) => {
                "Reopen the session launcher to copy your first message"
            }
            _ => "Reopen the session launcher to see what happened",
        }
    }
}

/// The words of [`Notice::MicrophoneNotChanged`]. Its banner draws them under the post's own id ([`Notice::sentence`]),
/// so two such banners stay apart.
fn microphone_sentence(action: &'static str, reason: &HostText) -> HostSentence {
    HostSentence::new("microphone-not-changed")
        .text(format!("{action} "))
        .host(reason)
}

/// The removal line outlives unrelated commands on the same host.
/// The banner must go with the message it announced, even if a
/// different message remains visible on that row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HostMessage {
    Ordinary,
    RemovalProgress,
    RemovalFailure,
}

/// The host a [`Notice::HostCommand`] is about, which is also the notice's identity: a second message about the same
/// host replaces the first even if the host was renamed or progress gave way to a failure.
#[derive(Debug)]
pub struct HostCommand {
    host: i64,
    name: HostSentence,
    pub(crate) message: HostMessage,
}

impl PartialEq for HostCommand {
    fn eq(&self, other: &Self) -> bool {
        self.host == other.host
    }
}

impl Eq for HostCommand {}

impl Hash for HostCommand {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.host.hash(state);
    }
}

impl HostCommand {
    /// A notice about registered host `host`, named as its row in Hosts names it (R-3YMM2). That name is a sentence and
    /// stays one, since it can mix the app's words with the host's (R-N9C6S).
    pub(crate) fn new(host: i64, name: HostSentence) -> Self {
        Self {
            host,
            name,
            message: HostMessage::Ordinary,
        }
    }

    /// Progress needs the same neutral treatment in the window as on the row in Hosts.
    pub(crate) fn neutral_banner(&self) -> bool {
        self.message == HostMessage::RemovalProgress
    }

    /// The host's registry id, which leads the banner's button to its row and tells its controls apart.
    pub(crate) fn host(&self) -> i64 {
        self.host
    }

    /// The whole message. The words fit every reason, because the reason itself can be long text from the host and is
    /// kept in Hosts.
    pub(crate) fn sentence(&self) -> HostSentence {
        let id = SharedString::from(format!("notice-host-command-{}", self.host));
        self.name
            .clone()
            .with_id(id)
            .prepend_text("An action on ")
            .text(if self.neutral_banner() {
                " is still in progress. Open Hosts for details."
            } else {
                " didn't finish. Open Hosts for details."
            })
    }
}

/// One interruption of files with the same outcome from one session. Each occurrence has its own identity so a
/// second interruption with the same title and file names can be revealed and dismissed independently.
#[derive(Debug, PartialEq, Eq, Hash)]
pub struct InterruptedUploads {
    occurrence: u64,
    title: Option<HostText>,
    files: Vec<HostText>,
    sent: bool,
}

impl InterruptedUploads {
    /// Build a notice for a nonempty group. An empty title leaves out the session name. A sent request's
    /// outcome is unknown if the connection never answers.
    pub(crate) fn new(title: Option<HostText>, files: Vec<HostText>, sent: bool) -> Self {
        Self {
            occurrence: next_occurrence(),
            title: title.filter(|title| !title.raw().is_empty()),
            files,
            sent,
        }
    }

    /// The banner's Dismiss button keeps this identity across redraws. Its words have their own
    /// ([`Notice::sentence`]).
    pub(crate) fn key(&self) -> u64 {
        self.occurrence
    }

    /// Put the outcome before the list because the names alone can fill the visible part of the banner.
    /// Two uploads with the same name still need two entries.
    pub(crate) fn sentence(&self) -> HostSentence {
        let count = self.files.len();
        let sentence = HostSentence::new(("notice-interrupted-upload", self.key()));
        let mut sentence = match (self.sent, count) {
            (true, 1) => {
                sentence.text("1 upload was interrupted. The file may or may not have arrived.")
            }
            (true, _) => sentence.text(format!(
                "{count} uploads were interrupted. Farhelm can't tell which files arrived, if any."
            )),
            (false, 1) => sentence.text("1 upload was interrupted before it was sent."),
            (false, _) => sentence.text(format!(
                "{count} uploads were interrupted before they were sent."
            )),
        };
        sentence = if let Some(title) = &self.title {
            sentence
                .text(" Session: ")
                .host(title)
                .text(crate::host_text::sentence_gap(title))
        } else {
            sentence.text(" ")
        };
        sentence = sentence.text(if count == 1 { "File: " } else { "Files: " });
        for (index, file) in self.files.iter().enumerate() {
            if index != 0 {
                sentence = sentence.text(if index + 1 == count { " and " } else { ", " });
            }
            sentence = sentence.host(file);
        }
        sentence
    }
}

/// A number no earlier notice of this run of the app has: what tells two notices with the same words apart. Equal
/// notices show once ([`post`]), so without it a second would hide behind the first and one Dismiss would withdraw both
/// (R-HNHN8).
fn next_occurrence() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// One failed attempt, even when the user tried the same file twice and got the same answer both times (R-HNHN8).
#[derive(Debug)]
pub struct FailedUpload {
    occurrence: u64,
    sentence: HostSentence,
}

impl PartialEq for FailedUpload {
    fn eq(&self, other: &Self) -> bool {
        self.occurrence == other.occurrence
    }
}

impl Eq for FailedUpload {}

impl Hash for FailedUpload {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.occurrence.hash(state);
    }
}

impl FailedUpload {
    /// The uploader supplies the complete message, including the destination when known. Keeping the
    /// sentence preserves each host value's isolation when the banner draws it (R-V5WP6).
    pub(crate) fn new(sentence: HostSentence) -> Self {
        Self {
            occurrence: next_occurrence(),
            sentence,
        }
    }

    /// Dismiss follows this attempt across redraws and resets.
    pub(crate) fn key(&self) -> u64 {
        self.occurrence
    }
}

/// What stopped a copy. A local refusal stays app text. A message from the host must stay escaped even when the
/// failure moves from a terminal's status line to a banner.
#[derive(Debug, PartialEq, Eq, Hash)]
pub(crate) enum CopyReason {
    Ours(String),
    Hosts(HostText),
}

impl CopyReason {
    /// Use the same words and escaping when the copy first fails and when a parked
    /// surface restores the line after handing a newer failure to Downloads.
    pub(crate) fn failure_line(&self, id: impl Into<ElementId>) -> HostSentence {
        self.append(HostSentence::new(id).text("Copy failed: "))
    }

    /// Both the line and the banner use the original reason, including its direction isolation.
    pub(crate) fn append(&self, line: HostSentence) -> HostSentence {
        match self {
            Self::Ours(words) => line.text(words.clone()),
            Self::Hosts(words) => line.host(words),
        }
    }
}

/// A copy that didn't reach the clipboard. The file and title belong to the click, even if the session has since
/// been renamed or deleted. Without a failure reason, losing the terminal or chat itself cancelled the read.
#[derive(Debug, PartialEq, Eq, Hash)]
pub struct InterruptedCopy {
    occurrence: u64,
    file: HostText,
    title: Option<HostText>,
    reason: Option<CopyReason>,
}

impl InterruptedCopy {
    /// Assign a fresh identity even for a second attempt to copy the same file.
    pub(crate) fn new(file: HostText, title: Option<HostText>, reason: Option<CopyReason>) -> Self {
        Self {
            occurrence: next_occurrence(),
            file,
            title: title.filter(|title| !title.raw().is_empty()),
            reason,
        }
    }

    /// Dismiss follows this copy across redraws, independently of the words of its notice.
    pub(crate) fn key(&self) -> u64 {
        self.occurrence
    }

    /// A long failure can fill the first line. Keep the name captured at the click on its own line,
    /// even when this copy resurfaces after a later save has left the pane.
    pub(crate) fn file_line(&self, id: impl Into<ElementId>) -> HostSentence {
        HostSentence::new(id).text("File: ").host(&self.file)
    }

    /// A parked surface can show this failure again after a newer save moves to Downloads.
    /// Cancellation on losing the surface has no line to restore.
    pub(crate) fn failure_line(&self, id: impl Into<ElementId>) -> Option<HostSentence> {
        self.reason.as_ref().map(|reason| reason.failure_line(id))
    }

    /// The visible and spoken words share the same escaped file, title and reason (R-V5WP6).
    fn sentence(&self) -> HostSentence {
        let line = HostSentence::new(("notice-copy", self.key()))
            .text("Copying ")
            .host(&self.file);
        let line = match &self.title {
            Some(title) => line.text(" from ").host(title),
            None => line,
        };
        match &self.reason {
            Some(reason) => reason.append(line.text(" failed: ")),
            None => line.text(" was cancelled. Nothing was copied."),
        }
    }
}

/// One ended save into Downloads, with what the user needs to recognize it once its terminal is out of view. The status
/// line keeps a failure in case it has to become a notice, and can keep a success in case another result replaces
/// it (R-9XT34). Each save has its own identity so two saves of one file can be dismissed separately.
#[derive(Debug, PartialEq, Eq, Hash)]
pub struct EndedDownload {
    occurrence: u64,
    file: HostText,
    title: Option<HostText>,
    end: DownloadEnd,
}

impl EndedDownload {
    /// A notice about the save of `file`, by its name, from the session titled `title` when the user clicked. An empty
    /// title is left out.
    pub(crate) fn new(file: HostText, title: Option<HostText>, end: DownloadEnd) -> Self {
        Self {
            occurrence: next_occurrence(),
            file,
            title: title.filter(|title| !title.raw().is_empty()),
            end,
        }
    }

    /// How the save ended, so the status line can keep a failure until the next press.
    pub(crate) fn end(&self) -> &DownloadEnd {
        &self.end
    }

    /// The banner's Dismiss button keeps this identity across redraws. Its words have their own
    /// ([`Notice::sentence`]).
    pub(crate) fn key(&self) -> u64 {
        self.occurrence
    }

    /// Which file, from which session, and how its save ended.
    pub(crate) fn sentence(&self) -> HostSentence {
        self.describe(("notice-download-ended", self.key()), false)
    }
}

/// One outcome supplies the words for the status line, a notice or a waiting row in Downloads (R-9XT34).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum DownloadEnd {
    /// The file is in Downloads, at `path`. `opening` is set when the click asked to open it too.
    Saved {
        path: HostText,
        opening: Option<Opening>,
    },
    /// Nothing was saved, and why.
    Failed(HostText),
}

/// What came of opening a saved file.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Opening {
    Opened,
    /// The helm didn't open it, and said why.
    Refused(HostText),
    /// The helm was asked and said nothing about it: no reason to give, and no claim either way.
    Unanswered,
    /// The hover offered no opening for this type, so the helm wasn't asked.
    NotOffered,
}

impl DownloadEnd {
    /// Saving alone is a success only if the user didn't ask to open the file as well (R-M97AP).
    pub(crate) fn neutral_banner(&self) -> bool {
        match self {
            Self::Saved {
                opening: None | Some(Opening::Opened),
                ..
            } => true,
            Self::Failed(_)
            | Self::Saved {
                opening: Some(Opening::Refused(_) | Opening::Unanswered | Opening::NotOffered),
                ..
            } => false,
        }
    }
}

impl EndedDownload {
    /// The status line is already in the right session. A successful save names its destination.
    /// On failure, draw [`Self::file_line`] separately so even a long name leaves room for the reason.
    pub(crate) fn status_line(&self, id: impl Into<ElementId>) -> HostSentence {
        self.describe(id, true)
    }

    /// The source file for a failure in the terminal or chat. A banner has room for it in the sentence itself.
    pub(crate) fn file_line(&self, id: impl Into<ElementId>) -> HostSentence {
        HostSentence::new(id).text("File: ").host(&self.file)
    }

    /// A banner identifies the download even after the user switches sessions.
    fn describe(&self, id: impl Into<ElementId>, inline: bool) -> HostSentence {
        let name = |line: HostSentence| {
            let line = line.host(&self.file);
            match self.title.as_ref().filter(|_| !inline) {
                Some(title) => line.text(" from ").host(title),
                None => line,
            }
        };
        let line = HostSentence::new(id);
        match &self.end {
            DownloadEnd::Failed(why) if inline => line.text("Download failed: ").host(why),
            DownloadEnd::Failed(why) => name(line.text("Downloading ")).text(" failed: ").host(why),
            DownloadEnd::Saved { path, opening } => {
                let line = if inline {
                    line.text("Saved to ")
                } else {
                    name(line.text("Saved ")).text(" to ")
                }
                .host(path);
                match opening {
                    None => line,
                    Some(Opening::Opened) => line.text(" · opened"),
                    Some(Opening::Refused(why)) => line.text(" · not opened: ").host(why),
                    Some(Opening::Unanswered) => line.text(" · not opened"),
                    Some(Opening::NotOffered) => {
                        line.text(" · not opened: this type wasn't set to open. Check Settings → Terminal → File types to open.")
                    }
                }
            }
        }
    }
}

/// Why a bulk action skipped the sessions of a [`SkippedSessions`] notice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum SkippedWhy {
    /// The list as read no longer shows them: a filter, a collapsed group or Hosts hides them.
    NoLongerShown,
    /// The helm could not read its sessions, so the list shows none at all.
    ListUnread,
}

/// The sessions one bulk action skipped. Each occurrence has its own identity, because [`post`] merges equal notices:
/// a second action that skips as many sessions for the same reason is news of its own, as a second interrupted upload
/// is (R-HNHN8).
#[derive(Debug, PartialEq, Eq, Hash)]
pub struct SkippedSessions {
    occurrence: u64,
    /// The action by the name of its button.
    action: &'static str,
    count: usize,
    why: SkippedWhy,
}

impl SkippedSessions {
    /// `count` sessions, at least one, that `action` skipped.
    pub(crate) fn new(action: &'static str, count: usize, why: SkippedWhy) -> Self {
        Self {
            occurrence: next_occurrence(),
            action,
            count,
            why,
        }
    }

    /// The banner's Dismiss button keeps this identity across redraws. Its words have their own
    /// ([`Notice::sentence`]).
    pub(crate) fn key(&self) -> u64 {
        self.occurrence
    }

    /// The whole message. It names no session: the list can't lead the user to one it doesn't show.
    fn text(&self) -> SharedString {
        let one = self.count == 1;
        let (noun, them) = if one {
            ("session", "it")
        } else {
            ("sessions", "them")
        };
        let because = match self.why {
            SkippedWhy::NoLongerShown => format!("the list no longer shows {them}"),
            SkippedWhy::ListUnread => "Farhelm couldn't load the session list".to_owned(),
        };
        format!(
            "{} skipped {} {noun} because {because}.",
            self.action, self.count
        )
        .into()
    }
}

/// One refused close of a terminal tab. The tab and session can both go away before the refusal arrives.
/// Keep the names shown when the close started. A later close can have the same names and reason, so
/// each notice still needs its own identity to be dismissed separately.
#[derive(Debug, PartialEq, Eq)]
pub struct RefusedTabClose {
    occurrence: u64,
    /// The app's own "Terminal N" label, never the host's tab id.
    label: Option<String>,
    title: Option<HostText>,
    /// A duplicate ID has several independently isolated values. Keep those parts
    /// intact when the reason moves from the strip into a window notice.
    reason: HostSentence,
}

// The occurrence alone distinguishes even two banners with identical wording.
impl Hash for RefusedTabClose {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.occurrence.hash(state);
    }
}

impl RefusedTabClose {
    /// A close against a tab that has already gone can lack a label. An absent or empty title
    /// leaves out the session too. In either case the reason still matters.
    pub(crate) fn new(
        label: Option<String>,
        title: Option<HostText>,
        reason: HostSentence,
    ) -> Self {
        Self {
            occurrence: next_occurrence(),
            label,
            title: title.filter(|title| !title.raw().is_empty()),
            reason,
        }
    }

    /// The banner's Dismiss button keeps this identity across redraws. Its words have their own
    /// ([`Notice::sentence`]).
    pub(crate) fn key(&self) -> u64 {
        self.occurrence
    }

    /// Name the session and give the host's reason. The lead-in claims only that something went wrong, not that the tab
    /// is still open: a close can also be refused after the shell ended, when what it left running could not be
    /// confirmed gone.
    pub(crate) fn sentence(&self) -> HostSentence {
        let mut sentence =
            HostSentence::new(("notice-refused-tab-close", self.key())).text(format!(
                "Problem closing {}",
                self.label.as_deref().unwrap_or("a terminal tab")
            ));
        if let Some(title) = &self.title {
            sentence = sentence.text(" in ").host(title);
        }
        sentence
            .text(": ")
            .line(&Line::Sentence(self.reason.clone()))
    }
}

/// A discard identifies the session without keeping any of what the user typed.
#[derive(Debug, PartialEq, Eq, Hash)]
pub struct DiscardedTyping {
    occurrence: u64,
    title: Option<HostText>,
}

impl DiscardedTyping {
    /// Dismiss follows this one discard across redraws and resets.
    pub(crate) fn key(&self) -> u64 {
        self.occurrence
    }

    /// A failed input handover says nothing about whether the shell itself started.
    fn sentence(&self) -> HostSentence {
        let mut line = HostSentence::new(("notice-discarded-typing", self.key()))
            .text("Your input for a new terminal tab");
        if let Some(title) = &self.title {
            line = line.text(" in ").host(title);
        }
        line.text(" couldn't be sent and was discarded. If that terminal is open, try again there.")
    }
}

/// What is showing, in the order it was posted. A notice shows at most once.
#[derive(Default)]
pub struct Notices {
    posted: Vec<(u64, Notice)>,
    /// The sequence counts repeated posts too, including a repost of the last banner.
    post_sequence: u64,
}

/// The notice center's entity, which surfaces observe so a post or a withdrawal redraws them.
struct NoticesGlobal(Entity<Notices>);

impl Global for NoticesGlobal {}

/// Install the notice center. Part of the bootstrap.
pub fn install(cx: &mut App) {
    let notices = cx.new(|_| Notices::default());
    cx.set_global(NoticesGlobal(notices));
}

/// The notice center's entity, for a surface to observe. `None` only without [`install`], a bootstrap bug (see
/// [`crate::bootstrap::installed`]); posting and withdrawing then do nothing.
pub fn entity(cx: &App) -> Option<Entity<Notices>> {
    crate::bootstrap::installed::<NoticesGlobal>(cx).map(|global| global.0.clone())
}

/// Post `notice` at the end of the stack. A repeated report stays a single entry and becomes the latest post.
pub fn post(notice: Notice, cx: &mut App) {
    post_with_sequence(notice, cx);
}

/// Keep a dismissal tied to the report the user saw, even if another post compares equal.
pub(crate) fn post_with_sequence(notice: Notice, cx: &mut App) -> Option<u64> {
    let notices = entity(cx)?;
    Some(notices.update(cx, |notices, cx| {
        notices.posted.retain(|(_, posted)| posted != &notice);
        notices.post_sequence += 1;
        notices.posted.push((notices.post_sequence, notice));
        cx.notify();
        notices.post_sequence
    }))
}

/// A rename or a change of which form waits first is no new post. Preserve the position and sequence
/// (so the stack doesn't scroll), and never put back a notice the user dismissed.
pub(crate) fn update_if_posted(next: WaitingLaunch, cx: &mut App) {
    if let Some(notices) = entity(cx) {
        notices.update(cx, |notices, cx| {
            for (_, notice) in &mut notices.posted {
                if let Notice::WaitingLaunch(shown) = notice
                    && shown.kind == next.kind
                    && (shown.form != next.form
                        || shown.name != next.name
                        || shown.more != next.more
                        || shown.action != next.action
                        || shown.detail != next.detail
                        || shown.reason != next.reason)
                {
                    *shown = Rc::new(next);
                    cx.notify();
                    break;
                }
            }
        });
    }
}

/// Another launch may already have taken over the post, even before the window redraws.
/// Dismiss leaves that report up and never removes the waiting forms.
pub(crate) fn dismiss_launch(kind: LaunchNotice, form: gpui::EntityId, cx: &mut App) {
    if let Some(notice) = posted(cx).into_iter().find(|notice| {
        matches!(notice, Notice::WaitingLaunch(launch) if launch.kind == kind && launch.form == form)
    }) {
        withdraw(notice, cx);
    }
}

/// Withdraw `notice`, because the user dismissed it or it no longer applies.
pub fn withdraw(notice: Notice, cx: &mut App) {
    if let Some(notices) = entity(cx) {
        notices.update(cx, |notices, cx| {
            let before = notices.posted.len();
            notices.posted.retain(|(_, posted)| posted != &notice);
            if notices.posted.len() != before {
                cx.notify();
            }
        });
    }
}

/// Show a notice for exactly these recordings, `wanted` being in the order to post new ones. One that is already
/// showing changes in place. It keeps its position and doesn't count as a new post, so a change of its text or
/// buttons never scrolls the banners away from what the user is reading.
pub(crate) fn show_recordings(wanted: Vec<KeptRecording>, cx: &mut App) {
    let Some(notices) = entity(cx) else {
        return;
    };
    notices.update(cx, |notices, cx| {
        let mut wanted = wanted;
        let mut changed = false;
        notices.posted.retain_mut(|(_, notice)| {
            let Notice::KeptRecording(shown) = notice else {
                return true;
            };
            let Some(index) = wanted.iter().position(|next| next.id == shown.id) else {
                changed = true;
                return false;
            };
            let next = wanted.remove(index);
            if **shown != next {
                *shown = Rc::new(next);
                changed = true;
            }
            true
        });
        for new in wanted {
            notices.post_sequence += 1;
            let notice = Notice::KeptRecording(Rc::new(new));
            notices.posted.push((notices.post_sequence, notice));
            changed = true;
        }
        if changed {
            cx.notify();
        }
    });
}

/// What is showing now, oldest first.
pub fn posted(cx: &App) -> Vec<Notice> {
    posted_with_sequence(cx)
        .into_iter()
        .map(|(_, notice)| notice)
        .collect()
}

/// Sequences let the scrolling banner region distinguish a new report from a redraw or dismissal.
pub(crate) fn posted_with_sequence(cx: &App) -> Vec<(u64, Notice)> {
    entity(cx).map_or_else(Vec::new, |notices| notices.read(cx).posted.clone())
}
