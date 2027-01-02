//! Session notifications tell the user when Farhelm lost track of the
//! conversation or couldn't finish cleanup. When Replace changes the
//! session's agent they also keep the previous conversation's ID.
//!
//! `CONTRACT/notifications-notices.md` has the product contract and
//! `service/status/CONTRACT.md` the storage and transport. In short: a
//! problem the supervisor notices is recorded in its store
//! (`session_notifications`, at most 10 per session, at most one per
//! kind per launch), copied into the session's in-memory cell
//! ([`super::core::SessionCells::notifications`]) so every reply carries it,
//! and announced to connected helms with the ordinary `SessionsChanged` hint.
//! The helm keeps read and cleared state; nothing here knows about either.
//! The two problems that cease when Resume returns are reconciled on each
//! capture pass. Resolution keeps the history; recurrence reopens the same
//! launch/kind row with a newer sequence rather than adding another entry.
//!
//! # Who records what
//!
//! Each kind is recorded by the code that already notices the problem and
//! already logs it, so a notification is never a second, independent guess
//! at the same fact:
//!
//! - [`NotificationKind::HookSilent`]: the capture pass, when the 65-second
//!   tripwire (`capture::report_liveness_tripwire`) fires for a launch.
//! - [`NotificationKind::HookNotAdded`]: the spawn that could not configure the reporter for this launch.
//! - [`NotificationKind::ResumeWithdrawn`]: Restart withdrew the resume offer (R-8CRM9).
//! - [`NotificationKind::ThreadReadRefused`]: Codex refused the metadata read on Restart (R-8CRM9).
//! - [`NotificationKind::ReporterMismatch`]: OMP admission, when the launch's
//!   reporter is unrecorded or does not match this build.
//! - [`NotificationKind::CodexPinCorrected`]: Codex admission, when the hook's
//!   emitter is a recorded ancestor of the pinned process and corrects its conversation.
//! - [`NotificationKind::GrokPinCorrected`]: Grok admission, when an ancestor's
//!   selection corrects the conversation reported by its child.
//! - [`NotificationKind::ClaudePinCorrected`]: Claude admission, when a recorded
//!   ancestor corrects a child-first conversation choice.
//! - [`NotificationKind::MusePinCorrected`]: the same correction for Muse.
//! - [`NotificationKind::AntigravityPinCorrected`]: the same correction for Antigravity.
//! - [`NotificationKind::CustomPinCorrected`]: the same correction for a custom-agent report.
//! - [`NotificationKind::ConversationDropped`]: Restart, when it runs Claude's start
//!   command and clears the previous conversation's capture; withdrawn if a failure
//!   puts the capture back (R-NEB0H). An in-place Replace uses the same kind
//!   for any known conversation, recorded and undone with the launch itself.
//! - [`NotificationKind::PodmanStopFailed`]: Stop, Restart, tab close and
//!   failed Delete when Podman cannot confirm that a container stopped.
//!   Destroying the environment leaves nobody to read it (R-1E79V).
//!
//! A stored row may also carry a kind no variant names: earlier releases
//! recorded `old_terminal` and `old_terminal_ended` for sessions that ran in
//! their private tmux server, and those rows stay in the store as history.
//! Nothing here needs a variant for them. [`notification_wire`] can
//! forward the stored fields as is, and a kind no variant
//! matches never resolves on Resume, which neither of those ever did.
//!
//! # The wording rule
//!
//! The maintainer's rule (the plan's M5): every text names something the
//! user can actually do, or, when there is nothing, says plainly what they
//! lose. Never a pointer to a log. Tracking failures explain Restart's lost
//! ability to resume. A corrected selection explains what changed and
//! what that means for Restart (R-VFKDN). A dropped conversation is named by
//! its ID, since the session itself no longer has it.

use super::core::{SessionEntry, Supervisor};
use super::sweep::Reaped;
use crate::store::{NotificationAdmission, StoredSessionNotification};
use farhelm_proto::{AgentKind, LaunchKind, ReadinessWording, SessionLaunch};
use tracing::warn;

/// What kind of problem a notification reports.
///
/// The unit of the one-row-per-launch rule (the store's `(session, generation,
/// kind)` key) and the reason the record does not assume there is only one
/// kind of notification. Kind stays private to the supervisor. Peers can
/// display the notification without interpreting a kind enum
/// (see [`farhelm_proto::SessionInfo::notifications`] for why).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NotificationKind {
    /// A launch whose conversation hook should have reported, and has not,
    /// a minute after it was due (R-C7QWK).
    HookSilent,
    /// A launch Farhelm could not add its conversation hook or reporter to.
    HookNotAdded,
    /// A withdrawal reported by Restart (R-8CRM9).
    ResumeWithdrawn,
    /// A refused read leaves the capture and the Resume offer in place.
    /// The next capture pass would immediately mark a withdrawal resolved,
    /// even though it has no new evidence that Codex can read the thread.
    ThreadReadRefused,
    /// The conversation reporter is unrecorded or differs from this build's.
    /// Either way we cannot accept reports for this launch.
    ReporterMismatch,
    /// The Codex hook came from a recorded ancestor of the pinned reporter and
    /// selected the ancestor's verified conversation.
    /// The warning records that Restart before correction could have resumed the earlier conversation.
    CodexPinCorrected,
    /// A recorded Grok ancestor corrected the selected conversation on SessionStart.
    GrokPinCorrected,
    /// A recorded Claude ancestor corrected a conversation selected by its child.
    /// This records the prior Restart target, so later capture does not resolve it.
    ClaudePinCorrected,
    /// A recorded Muse ancestor corrected a conversation selected by its child.
    /// The prior Restart target remains relevant after successful capture.
    MusePinCorrected,
    /// An Antigravity process above the previously pinned reporter took over capture.
    AntigravityPinCorrected,
    /// A custom agent's ancestor replaced the conversation first reported by its child.
    CustomPinCorrected,
    /// Restart started Claude fresh or Replace gave up the old agent's
    /// conversation. Keep its ID available even after a new capture.
    ConversationDropped,
    /// Podman could not confirm that a container stopped while Farhelm was
    /// ending the agent or a tab (R-1E79V). Resuming a conversation does not
    /// settle it.
    PodmanStopFailed,
}

impl NotificationKind {
    const ALL: [Self; 13] = [
        Self::HookSilent,
        Self::HookNotAdded,
        Self::ResumeWithdrawn,
        Self::ThreadReadRefused,
        Self::ReporterMismatch,
        Self::CodexPinCorrected,
        Self::GrokPinCorrected,
        Self::ClaudePinCorrected,
        Self::MusePinCorrected,
        Self::AntigravityPinCorrected,
        Self::CustomPinCorrected,
        Self::ConversationDropped,
        Self::PodmanStopFailed,
    ];

    /// Whether Resume becoming available ends this warning's condition.
    /// Hook setup and reporter mismatch have no such resolving event: a
    /// captured conversation does not prove either of those problems ended.
    fn resolves_on_resume(self) -> bool {
        match self {
            Self::HookSilent | Self::ResumeWithdrawn => true,
            Self::HookNotAdded
            | Self::ThreadReadRefused
            | Self::ReporterMismatch
            | Self::CodexPinCorrected
            | Self::GrokPinCorrected
            | Self::ClaudePinCorrected
            | Self::MusePinCorrected
            | Self::AntigravityPinCorrected
            | Self::CustomPinCorrected
            | Self::ConversationDropped
            | Self::PodmanStopFailed => false,
        }
    }

    /// The value stored in the `kind` column. Stable: it is part of the
    /// one-row-per-launch key of rows already on disk.
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            NotificationKind::HookSilent => "hook_silent",
            NotificationKind::HookNotAdded => "hook_not_added",
            NotificationKind::ResumeWithdrawn => "resume_withdrawn",
            NotificationKind::ThreadReadRefused => "thread_read_refused",
            NotificationKind::ReporterMismatch => "reporter_mismatch",
            NotificationKind::CodexPinCorrected => "codex_pin_corrected",
            NotificationKind::GrokPinCorrected => "grok_pin_corrected",
            NotificationKind::ClaudePinCorrected => "claude_pin_corrected",
            NotificationKind::MusePinCorrected => "muse_pin_corrected",
            NotificationKind::AntigravityPinCorrected => "antigravity_pin_corrected",
            NotificationKind::CustomPinCorrected => "custom_pin_corrected",
            NotificationKind::ConversationDropped => "conversation_dropped",
            NotificationKind::PodmanStopFailed => "podman_stop_failed",
        }
    }
}

/// Describe the correction without promising that no further ancestor can report.
/// The notification remains unresolved so the store posts it once per launch.
pub(crate) const CODEX_PIN_CORRECTED_TEXT: &str = "Farhelm had been following a Codex conversation \
    reported by another process in this session. A Restart before now could have resumed that \
    conversation. Farhelm now follows the conversation reported by one of that process's ancestors.";

/// Record the previous Restart target after a Grok ancestor corrects the selection.
pub(crate) const GROK_PIN_CORRECTED_TEXT: &str = "Farhelm had been following a Grok Build 2.x conversation \
    reported by another process in this session. A Restart before now could have resumed that \
    conversation. Farhelm now follows the conversation reported by one of that process's ancestors.";

/// An old Grok selection can change even though neither target has a verified way to reopen it.
pub(crate) const OLD_GROK_PIN_CORRECTED_TEXT: &str = "Farhelm corrected the Grok (old) conversation \
    it was following. It now follows the conversation reported by an ancestor of the process that \
    reported the previous one. Restart requires proof that Grok Build 2.x can reopen the conversation \
    with the saved command and permissions.";

/// Preserve the consequence of child-first capture after the ancestor takes over.
/// Like Codex's correction, this remains unresolved and appears once per launch.
pub(crate) const CLAUDE_PIN_CORRECTED_TEXT: &str = "Farhelm had been following a Claude conversation \
    started by another Claude process in this session. A Restart before now would have resumed \
    that conversation. Farhelm now follows the conversation of the Claude process that started it.";

/// Preserve the earlier Restart consequence, once per launch, in Muse's terms.
pub(crate) const MUSE_PIN_CORRECTED_TEXT: &str = "Farhelm had been following a Muse conversation \
    started by another Muse process in this session. A Restart before now would have resumed \
    that conversation. Farhelm now follows the conversation of the Muse process that started it.";

/// Explain the earlier Restart target when an Antigravity ancestor corrects the pin.
pub(crate) const ANTIGRAVITY_PIN_CORRECTED_TEXT: &str = "Farhelm had been following a conversation \
    reported by another process in this session. A Restart before now would have resumed that \
    conversation. \
    Farhelm now follows the conversation reported by the Antigravity process that started it.";

/// Tell the user what an earlier Restart could have resumed after a custom agent's ancestor corrects the choice.
pub(crate) const CUSTOM_PIN_CORRECTED_TEXT: &str = "Farhelm had been following a conversation \
    reported by another process in this session. A Restart before now could have resumed that \
    conversation. Farhelm now follows the conversation reported by one of that process's ancestors.";

/// Leave the previous conversation's ID even when the new agent was asked to
/// open it. At the time of the claim we can't know whether that will work.
///
/// Pass the old launch and its stored capture, or a chat's last observed ID
/// when that supersedes the capture. An ID doesn't necessarily open anything
/// in Farhelm (Pi needs a file and a Codex chat needs a session owning the
/// thread), so the notice makes no claim about how to resume.
pub(crate) fn replacement_notice(
    launch: &SessionLaunch,
    conversation: Option<&str>,
) -> Option<crate::store::ReplacementNotice> {
    let conversation_id =
        crate::agent_kind::replaced_conversation_id(launch.agent_kind(), conversation?)?;
    let agent = launch
        .custom_agent()
        .or_else(|| launch.integration_display_name())?;
    Some(crate::store::ReplacementNotice {
        kind: NotificationKind::ConversationDropped.as_str(),
        text: format!(
            "Farhelm replaced {agent} in this session. Its last known conversation ID was “{conversation_id}”."
        ),
        conversation_id,
        recorded_at: crate::store::now_unix(),
    })
}

/// The text of a [`NotificationKind::ConversationDropped`] notification:
/// Restart of a session running `launch` did not resume `conversation`.
///
/// It has to stay true for every way such a Restart can end, a failure that
/// leaves unknown whether the new run started included, so it says only that
/// the old conversation was not resumed. It must not promise that Claude
/// still has the conversation either: Farhelm did not find its file.
///
/// The way to reopen it differs by launch, for the reasons in R-NEB0H. The
/// supervisor can't tell whether the session has its own sandbox or
/// container, so each text names that limit itself.
fn conversation_dropped_text(launch: &SessionLaunch, conversation: &str) -> String {
    let reopen = match launch {
        SessionLaunch::Agent { .. } => {
            "If you already sent a prompt in it, try Restart with… and enter that ID under More \
             options. If you switched to another folder, try starting a new Claude session there \
             with that ID instead. In a sandbox or container session, you can't start a new session \
             in another folder."
        }
        SessionLaunch::Command(_) | SessionLaunch::Legacy { .. } => {
            "If you already sent a prompt in it, try starting a new Claude session in this folder \
             (or the folder you switched to) and entering that ID under More options, with the same \
             wrapper if you use one. In a sandbox or container session, use Replace with…, switch \
             to the Agent tab, and choose Claude instead (Replace with… only works for the current \
             folder)."
        }
    };
    format!(
        "Restart didn't resume this session's previous Claude conversation ({conversation}) \
         because Farhelm couldn't find a saved copy of it. {reopen}"
    )
}

/// Explain the missed report and how to reopen the conversation by ID where possible (R-TPNTJ). Old Grok
/// shares the current kind but still has its original first-prompt timing.
///
/// It calls the report overdue only where Farhelm knows that it is. An agent
/// that reports with a prompt, but whose work Farhelm cannot see, may only
/// have been given a command (R-TPNTJ).
///
/// The caller has checked that this launch has a resume command and its hook should report by the first
/// prompt, so both name and timing exist. For reporters passed as launch arguments, custom-command advice names the supported
/// hook placeholder even for legacy sessions whose command predates it. Persistent configuration uses feedback
/// guidance because changing the launch arguments cannot repair those hooks. Grok Build is both: its hooks are in a
/// file, but Farhelm accepts their reports only from a private backend (R-ZWC3B), and `{farhelm_args}` is the usual
/// way a command gets one. So a command gets that advice too, and the feedback request for when it isn't the cause.
pub(crate) fn hook_silent_text(
    kind: AgentKind,
    launch_kind: LaunchKind,
    reports_before_records: bool,
) -> String {
    let agent = kind.display_name().expect("a silent-hook agent has a name");
    let readiness = kind
        .restart_readiness()
        .expect("a silent-hook agent has report timing");
    let timing = readiness.clause(ReadinessWording::ToTheUser);
    let reopen = match launch_kind {
        LaunchKind::Agent => {
            " If you have its ID, choose Restart with… in the Restart menu to reopen the conversation."
        }
        LaunchKind::Command | LaunchKind::Legacy => "",
    };
    if readiness == farhelm_proto::RestartReadiness::GrokBuild {
        if !reports_before_records {
            return "Grok (old) normally reports its conversation to Farhelm after your first prompt. \
                Farhelm hasn’t received that report. Restart needs both the report and proof that Grok Build 2.x \
                can reopen the conversation with the saved command and permissions. Please send feedback from \
                the help (?) menu.".into();
        }
        // A first turn can still be running when the timer fires. Only the
        // startup ID is overdue, even for a conversation with no records yet.
        let next = match launch_kind {
            LaunchKind::Command => {
                "Check that your custom command passes on {farhelm_args}. If it already does, please"
            }
            LaunchKind::Agent | LaunchKind::Legacy => "Please",
        };
        return format!(
            "Restart normally becomes available {timing}. Farhelm hasn’t received that ID. \
             Until it does, Restart cannot resume this conversation.{reopen} {next} send feedback from the help (?) menu."
        );
    }
    let (missed, please) = if readiness.comes_with_first_prompt()
        && !super::capture::timed_from_seen_work(kind)
    {
        // Timed from the submitted line alone, which may have been a command
        // that sends no prompt: say what is due when, not that it is late, and
        // ask for feedback only if a prompt was sent.
        (
            format!(
                "{agent} normally reports its conversation to Farhelm {timing}. Until it does, Restart cannot \
                 resume this conversation.{reopen} If you have already sent a prompt, the report is missing."
            ),
            "In that case, please",
        )
    } else {
        (
            format!(
                "{agent} normally reports its conversation to Farhelm {timing}, so it should have by now. \
                 Until it does, Restart cannot resume this conversation.{reopen}"
            ),
            "Please",
        )
    };
    if kind.offers_persistent_hooks() {
        format!("{missed} {please} send feedback from the help (?) menu.")
    } else {
        let advice = crate::agent_kind::custom_command_hook_advice(kind);
        format!(
            "{missed} If you launched {agent} with a custom command, {advice}; otherwise, please send feedback from the help (?) menu."
        )
    }
}

/// The text of a [`NotificationKind::HookNotAdded`] notification for a
/// launch that was composed with `{farhelm_args}` but whose reporter could
/// not be set up. A command refusal carries no evidence of a file error.
pub(crate) const REPORTER_UNAVAILABLE_TEXT: &str = "Farhelm couldn't set up conversation tracking \
     for this launch, so Restart can't resume this conversation.";

/// The text of a [`NotificationKind::HookNotAdded`] notification for a
/// session created before launch kinds, whose own command stopped Farhelm
/// adding its hook. `reason` is the injection's own explanation (which flag
/// or form of the command was in the way). The way out is Replace with,
/// whose launcher opens on the command with nothing else filled in: starting
/// it as an agent launch lets Farhelm compose the arguments itself.
pub(crate) fn legacy_hook_not_added_text(reason: &str) -> String {
    format!(
        "Farhelm could not add its conversation hook to this session's command ({reason}), so \
         Restart will not be able to resume this conversation. To have Farhelm follow it, use \
         Replace with and start it as an agent launch."
    )
}

/// Why a spawn did not add Farhelm's conversation hook, when the user should
/// hear about it. Turning hooks off with `FARHELM_AGENT_HOOKS` can explain
/// a missing conversation at Restart but never earns a notification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum HookSkip {
    /// A launch composed with `{farhelm_args}` whose reporter extension could
    /// not be set up. Only a failed installation supplies a file error,
    /// which must read as a standalone explanation after the Restart warning.
    ReporterUnavailable(Option<String>),
    /// Adding the hook could override the user's own `--settings`.
    /// The notice needs only the flag name, never its value.
    UserSettingsFlag,
    /// The persistent files could not be prepared on the agent's machine. The launch can continue without them.
    PersistentSetup(String),
    /// A session from before launch kinds whose own command was in the way,
    /// with the injection's reason.
    Legacy(&'static str),
}

impl HookSkip {
    /// Persistent setup reports a configuration failure even if a previous capture or another hook can still resume.
    fn requires_no_identity(&self) -> bool {
        !matches!(self, Self::PersistentSetup(_))
    }

    /// The notification text for this skip.
    pub(crate) fn text(self) -> String {
        match self {
            HookSkip::ReporterUnavailable(None) => REPORTER_UNAVAILABLE_TEXT.to_string(),
            HookSkip::ReporterUnavailable(Some(reason)) => format!("{REPORTER_UNAVAILABLE_TEXT} {reason}"),
            HookSkip::UserSettingsFlag => "Claude uses only the last --settings flag. \
                Farhelm kept yours and skipped conversation tracking, so Restart can’t resume this conversation. \
                To enable tracking, move those settings to Claude’s settings files and start a new session without the flag."
                .into(),
            HookSkip::PersistentSetup(reason) => format!(
                "Farhelm could not set up the agent's conversation hooks ({reason}). It may miss the conversation for Restart."
            ),
            HookSkip::Legacy(reason) => legacy_hook_not_added_text(reason),
        }
    }
}

/// The refusal and the notification reach different readers. Give both
/// the same way back. A command can declare the very same agent without
/// getting the agent launcher's conversation field.
pub(crate) fn resume_recovery_advice(launch: &SessionLaunch) -> String {
    let replace = farhelm_proto::restart_replacement_advice(launch.launch_kind());
    if let Some(selection) = launch.agent_selection()
        && selection.harness.offers_named_conversation()
    {
        let field = selection.harness.conversation_field_name();
        let path = if selection.harness.named_conversation_is_file() {
            " path"
        } else {
            ""
        };
        return format!(
            "If you have the saved conversation, use Restart with… in the app to enter its \
             {field}{path}. {replace}."
        );
    }
    format!("{replace}.")
}

/// A later report can restore Resume. Describe the missing record at
/// the time of the check, since the bell keeps resolved warnings too.
pub(crate) fn resume_withdrawn_text(launch: &SessionLaunch) -> String {
    let agent = launch.integration_display_name().unwrap_or("the agent");
    format!(
        "When Farhelm checked, {agent}'s record of this conversation was missing, so Farhelm \
         stopped offering Restart for it. {}",
        resume_recovery_advice(launch)
    )
}

/// Why an OMP launch's reports could not be accepted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReporterMismatch<'a> {
    /// The launch record can be missing after a restore, a failed write
    /// or an upgrade from a build that never recorded the reporter. The file
    /// on disk today cannot tell us which reporter the session loaded.
    UnverifiedReporter,
    /// The launch installed an older reporter than this build's (it started
    /// before an upgrade). A new launch gets the current one.
    OlderReporter,
    /// The reporter file Farhelm installed differs from this build's. The
    /// next launch writes it again only when it is empty or cut short
    /// (R-EAW2W); with any other contents a new launch does not fix this.
    FileDiffers(&'a std::path::Path),
}

/// Offer Restart only when the saved conversation can actually resume.
/// A reporter can supply an OMP locator without a session file.
pub(crate) fn reporter_mismatch_text(cause: ReporterMismatch<'_>, resumable: bool) -> String {
    match (cause, resumable) {
        (ReporterMismatch::UnverifiedReporter, true) => {
            "Farhelm can't verify how conversation tracking was set up for this OMP session, \
             so it can no longer follow conversation changes. Restart restores tracking and \
             resumes the last conversation Farhelm knew about."
        }
        (ReporterMismatch::UnverifiedReporter, false) => {
            "Farhelm can't verify how conversation tracking was set up for this OMP session, \
             so it can't follow conversation changes and Restart can't resume this conversation. \
             Use Replace with… to start a new conversation with tracking enabled."
        }
        (ReporterMismatch::OlderReporter, true) => {
            "This OMP session was started with an older conversation reporter, so Farhelm no \
             longer follows which conversation it is in. Restart starts it again with the current \
             reporter and resumes the conversation Farhelm last knew."
        }
        (ReporterMismatch::OlderReporter, false) => {
            "This OMP session was started with an older conversation reporter, so Restart will \
             not be able to resume this conversation. Replace with starts it again with the \
             current reporter, in a new conversation."
        }
        (ReporterMismatch::FileDiffers(path), _) => {
            let recovery = if resumable {
                "use Restart to restore tracking and resume the last conversation Farhelm knew about."
            } else {
                "use Replace with… to start a new conversation with tracking enabled."
            };
            return format!("Farhelm can't track this OMP conversation because {} differs from the tracking file this version installs. Remove that file so Farhelm can reinstall it, then {recovery}", path.display());
        }
    }.to_owned()
}

impl Supervisor {
    /// Keep an unresolved warning on the launch the reaper just cleaned.
    /// Restart records against the old generation before claiming the next.
    pub(crate) async fn notify_podman_cleanup(
        &self,
        entry: &SessionEntry,
        report: Option<&Reaped>,
    ) {
        if let Some(report) = report
            && let Some(text) = report.podman_notice()
        {
            self.notify_session_with_admission(
                &entry.info.id,
                entry.generation,
                NotificationKind::PodmanStopFailed,
                &text,
                NotificationAdmission::PodmanStopFailed(report.podman_container_ids()),
            )
            .await;
        }
    }

    /// Record a notification of `kind` for launch `generation` of session
    /// `id` and show it. Use the dedicated helpers for warnings with IDs
    /// to copy, including Podman warnings that can refresh.
    ///
    /// Best effort, like every diagnostic it replaces: a store failure is
    /// logged and the session carries on. A notification added or reopened
    /// is copied into the session's cell and announced with the
    /// `SessionsChanged` hint; one the store turned away (already recorded
    /// and unresolved for this launch, or the session moved on to another launch or was
    /// deleted) changes nothing.
    pub(crate) async fn notify_session(
        &self,
        id: &str,
        generation: i64,
        kind: NotificationKind,
        text: &str,
    ) {
        let admission = match kind {
            // A report can arrive while the warning is in flight, so
            // the store checks for a capture at insertion (R-QCJ51).
            NotificationKind::HookSilent => NotificationAdmission::HookSilent,
            NotificationKind::HookNotAdded => NotificationAdmission::Once {
                unless_captured: true,
            },
            NotificationKind::ResumeWithdrawn
            | NotificationKind::ThreadReadRefused
            | NotificationKind::ReporterMismatch
            | NotificationKind::CodexPinCorrected
            | NotificationKind::GrokPinCorrected
            | NotificationKind::ClaudePinCorrected
            | NotificationKind::MusePinCorrected
            | NotificationKind::AntigravityPinCorrected
            | NotificationKind::CustomPinCorrected => NotificationAdmission::Once {
                unless_captured: false,
            },
            NotificationKind::ConversationDropped | NotificationKind::PodmanStopFailed => {
                debug_assert!(
                    false,
                    "use notify_conversation_dropped or notify_podman_cleanup to supply the IDs"
                );
                warn!(session = %id, ?kind, "notification missing required IDs");
                return;
            }
        };
        self.notify_session_with_admission(id, generation, kind, text, admission)
            .await;
    }

    /// Tell the user that Restart gave up session `id`'s previous
    /// `conversation`, on the launch that runs instead of it (R-NEB0H).
    pub(crate) async fn notify_conversation_dropped(
        &self,
        id: &str,
        generation: i64,
        launch: &SessionLaunch,
        conversation: &str,
    ) {
        self.notify_session_with_admission(
            id,
            generation,
            NotificationKind::ConversationDropped,
            &conversation_dropped_text(launch, conversation),
            NotificationAdmission::ConversationDropped(conversation.to_owned()),
        )
        .await;
    }

    /// Take back what [`Self::notify_conversation_dropped`] recorded for launch
    /// `generation`: that launch never started and the session has its
    /// conversation again. The session was off the map from the recording until
    /// just now, and its entry has not loaded the row since, so no client has
    /// seen what this removes. Best effort: if it fails, the user reads that
    /// the conversation was not resumed, which is true, and Restart still
    /// offers it.
    pub(crate) async fn withdraw_conversation_dropped(&self, id: &str, generation: i64) {
        let kind = NotificationKind::ConversationDropped.as_str();
        if let Err(error) = self
            .store
            .withdraw_session_notification(id, generation, kind)
            .await
        {
            warn!(session = %id, error = %format!("{error:#}"),
                "could not withdraw a dropped conversation's notification");
        }
    }

    /// A configuration failure is still relevant when an existing hook or prior launch supplied the resume target.
    pub(crate) async fn notify_hook_skip(&self, id: &str, generation: i64, skip: HookSkip) {
        let admission = NotificationAdmission::Once {
            unless_captured: skip.requires_no_identity(),
        };
        self.notify_session_with_admission(
            id,
            generation,
            NotificationKind::HookNotAdded,
            &skip.text(),
            admission,
        )
        .await;
    }

    /// Store a diagnostic with the condition its text requires at the moment of publication.
    async fn notify_session_with_admission(
        &self,
        id: &str,
        generation: i64,
        kind: NotificationKind,
        text: &str,
        admission: NotificationAdmission,
    ) {
        // A supervisor replaced or shutting down no longer owns diagnostic writes, just as with report admission.
        if !self.may_record() {
            return;
        }
        let added = match self
            .store
            .record_notification_with_admission(
                id,
                generation,
                kind.as_str(),
                text,
                crate::store::now_unix(),
                admission,
            )
            .await
        {
            Ok(added) => added,
            Err(error) => {
                warn!(session = %id, kind = kind.as_str(), error = %format!("{error:#}"),
                    "could not record a session notification");
                return;
            }
        };
        if added && self.reload_notification_cell(id).await {
            self.hint_sessions_changed();
        }
    }

    /// The published entry's current notifications, for a lifecycle reply
    /// built from a separate `SessionInfo` (create, restart): empty when the
    /// session is not published.
    pub(crate) async fn published_notifications(
        &self,
        id: &str,
    ) -> Vec<farhelm_proto::SessionNotification> {
        match self.sessions.lock().await.get(id) {
            Some(entry) => notification_wire(
                &entry
                    .session
                    .notifications
                    .lock()
                    .expect("notification cell poisoned"),
            ),
            None => Vec::new(),
        }
    }

    /// Reconcile current-launch warnings against the same Resume promise
    /// listing and Restart use, including identities restored during startup.
    ///
    /// This belongs to the capture pass rather than the admission transition:
    /// an accepted startup report may precede publication, and a restored
    /// vendor record can regain Resume without a new report. The store compares
    /// the exact conversation before resolving, so a concurrent withdrawal
    /// wins over an earlier Resume observation. Older launches stay history.
    /// The in-memory kind/generation snapshot skips the database entirely when
    /// no unresolved current-launch warning has a resolving event.
    pub(crate) async fn resolve_resumable_notifications(
        &self,
        entries: &[std::sync::Arc<super::core::SessionEntry>],
    ) {
        if !self.may_record() {
            return;
        }
        for entry in entries {
            if !entry
                .session
                .notifications
                .lock()
                .expect("notification cell poisoned")
                .iter()
                .any(|stored| {
                    !stored.notification.resolved
                        && stored.generation == entry.generation
                        && NotificationKind::ALL
                            .into_iter()
                            .any(|kind| kind.resolves_on_resume() && kind.as_str() == stored.kind)
                })
            {
                continue;
            }
            let continues_none = super::status::continues_no_conversation(entry);
            let conversation = {
                let capture = entry.run.capture.lock().expect("capture mutex poisoned");
                if super::status::entry_restart_offer(entry, continues_none, &capture)
                    != farhelm_proto::RestartOffer::Resume
                {
                    continue;
                }
                capture.committed_conversation().map(str::to_owned)
            };
            let Some(conversation) = conversation else {
                continue;
            };
            let kinds: Vec<&str> = NotificationKind::ALL
                .into_iter()
                .filter(|kind| kind.resolves_on_resume())
                .map(NotificationKind::as_str)
                .collect();
            match self
                .store
                .resolve_session_notifications_if_current(
                    &entry.info.id,
                    entry.generation,
                    &conversation,
                    &kinds,
                )
                .await
            {
                Ok(true) => {
                    if self.reload_notification_cell(&entry.info.id).await {
                        self.hint_sessions_changed();
                    }
                }
                Ok(false) => {}
                Err(error) => warn!(session = %entry.info.id, error = %format!("{error:#}"),
                    "could not resolve a session's notifications"),
            }
        }
    }

    /// Replace the published entry's notification cell with what the store
    /// holds for session `id`, returning whether the cell changed.
    ///
    /// Reload after recording or resolving a notice and on publication from
    /// a stored row or Create. Spawn can record before an entry exists.
    /// Reload again when an in-place Replace publishes its outcome, including
    /// an undo. An absent entry or unreadable store leaves the cell alone.
    pub(crate) async fn reload_notification_cell(&self, id: &str) -> bool {
        self.read_notifications(id)
            .await
            .is_some_and(NotificationReload::publish)
    }

    /// Take the published launch number *before* reading. An undo between
    /// reading and publishing advances the number past the failed launch,
    /// which would make its withdrawn notifications look like history.
    async fn read_notifications(&self, id: &str) -> Option<NotificationReload> {
        let entry = self.sessions.lock().await.get(id).cloned()?;
        let stored = match self.store.session_notification_records(id).await {
            Ok(stored) => stored,
            Err(error) => {
                warn!(session = %id, error = %format!("{error:#}"),
                    "could not read a session's notifications");
                return None;
            }
        };
        Some(NotificationReload { entry, stored })
    }
}

/// Keep each snapshot with the entry published before the read. Rename can
/// publish a different entry meanwhile, sharing the cell that still needs
/// this update. The entry's generation stays fixed across both operations.
struct NotificationReload {
    entry: std::sync::Arc<SessionEntry>,
    stored: Vec<StoredSessionNotification>,
}

impl NotificationReload {
    /// Leave the whole list alone if a later launch contributed a row.
    /// Filtering just that row could lose the oldest notice it pushed out.
    fn publish(self) -> bool {
        let Self { entry, stored } = self;
        if stored.iter().any(|n| n.generation > entry.generation) {
            return false;
        }
        let mut cell = entry
            .session
            .notifications
            .lock()
            .expect("notification cell poisoned");
        if *cell == stored || !newer_or_equal(&stored, &cell) {
            return false;
        }
        *cell = stored;
        true
    }
}

/// Project the stored history onto the protocol without leaking private kinds.
///
/// Keeping this projection shared ensures lifecycle replies and ordinary lists
/// carry identical fields even though the supervisor retains resolution metadata.
pub(crate) fn notification_wire(
    stored: &[StoredSessionNotification],
) -> Vec<farhelm_proto::SessionNotification> {
    stored
        .iter()
        .map(|stored| stored.notification.clone())
        .collect()
}

/// Whether `stored` is at least as recent as `current`, judged by their newest
/// sequence number, then their resolved count (the lists are newest first).
///
/// Two reloads of one session can overlap (an OMP refusal and a tripwire
/// firing in the same pass): each reads the store, then publishes, and the
/// one that read first may publish last. Recording or reopening raises the
/// newest sequence; with that sequence fixed, resolution only increases the
/// resolved count. That second ordering prevents an older unresolved snapshot
/// from undoing a resolution when neither reload added an entry. Undo can
/// lower the sequence, but only by withdrawing rows that no client has
/// seen ([`NotificationReload::publish`], R-2Q321).
fn newer_or_equal(
    stored: &[StoredSessionNotification],
    current: &[StoredSessionNotification],
) -> bool {
    let version = |list: &[StoredSessionNotification]| {
        (
            list.first().map(|n| n.notification.seq),
            list.iter()
                .filter(|stored| stored.notification.resolved)
                .count(),
        )
    };
    version(stored) >= version(current)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::service::core::tests::{
        StateDir, dummy_exe, entry_with, host_terminals::host_row, named_test_launch,
    };
    use crate::store::{LastOutcome, RelaunchDecision, Replacement, TerminalKind};
    use std::sync::Arc;

    /// A notice can be the only copy of an ID, even if it can't be opened
    /// again. In particular a Codex runtime ID isn't the thread ID, and a
    /// locator's evidence path is never part of the conversation ID.
    #[farhelm_testtrace::test]
    fn replacement_names_the_old_agents_conversation_without_promising_resume() {
        use crate::agent_kind::{
            LocatorVendor, SessionLocator, codex::CodexLocator, encode_locator,
        };
        use farhelm_proto::LaunchHarness;

        let mut codex = CodexLocator::reported(
            "runtime".into(),
            Some(serde_json::json!("/transcript")),
            Some(serde_json::json!("SessionStart")),
        )
        .unwrap();
        let pending = codex.encode().unwrap();
        codex.thread_id = Some("persistent".into());
        let locator = |vendor| {
            encode_locator(
                vendor,
                SessionLocator {
                    version: 1,
                    session_id: "known".into(),
                    session_file: Some("/transcript".into()),
                },
            )
            .unwrap()
        };
        let mut launch = named_test_launch();
        assert!(replacement_notice(&launch, None).is_none());
        for (harness, stored, expected) in [
            (
                LaunchHarness::Claude,
                locator(LocatorVendor::Claude),
                "known",
            ),
            (LaunchHarness::Omp, locator(LocatorVendor::Omp), "known"),
            (LaunchHarness::Pi, locator(LocatorVendor::Pi), "known"),
            (LaunchHarness::Codex, codex.encode().unwrap(), "persistent"),
            (LaunchHarness::CodexDirect, "last-seen".into(), "last-seen"),
        ] {
            let SessionLaunch::Agent { selection, .. } = &mut launch else {
                unreachable!()
            };
            selection.harness = harness;
            let notice = replacement_notice(&launch, Some(&stored)).unwrap();
            assert_eq!(notice.conversation_id, expected);
            assert!(
                notice
                    .text
                    .contains(launch.integration_display_name().unwrap())
            );
            assert!(notice.text.contains(expected));
            assert!(notice.text.contains("replaced"));
            assert!(!notice.text.contains("/transcript"));
            assert!(!notice.text.contains("runtime"));
            assert!(!notice.text.contains("Restart with"));
            assert!(!notice.text.contains("Replace with"));
        }
        let SessionLaunch::Agent { selection, .. } = &mut launch else {
            unreachable!()
        };
        selection.harness = LaunchHarness::Codex;
        assert!(replacement_notice(&launch, Some(&pending)).is_none());
    }

    /// Keep a real row and a published entry without launching a process.
    /// This lets the tests pause precisely between reading and publishing,
    /// with no other publisher except the one each test chooses.
    async fn notification_session(state: &StateDir) -> Arc<Supervisor> {
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        let mut entry = entry_with(None, LastOutcome::Running);
        let mut row = host_row(&entry.info.id, &state.path().join("old.sock"));
        row.launch = named_test_launch();
        row.captured_conversation = Some("previous".into());
        entry.info.title.clone_from(&row.title);
        entry.info.launch.clone_from(&row.launch);
        entry.info.agent_kind = row.launch.agent_kind();
        entry.snapshot = crate::agent_kind::IntegrationSnapshot::of(&row.launch);
        sup.store.insert_session(row, None).await.unwrap();
        sup.sessions
            .lock()
            .await
            .insert(entry.info.id.clone(), Arc::new(entry));
        sup
    }

    /// Read what the helm could mark as seen, including the numbers it
    /// would remember after this launch's notifications were withdrawn.
    async fn listed_notifications(sup: &Supervisor) -> Vec<farhelm_proto::SessionNotification> {
        let mut list = crate::service::listing::list_all(sup).await.unwrap();
        assert_eq!(list.sessions.len(), 1);
        list.sessions.pop().unwrap().notifications
    }

    /// Undo advances past the failed launch. Using the launch published at
    /// the *end* of a reload would let that launch's warnings back in and
    /// hide two older ones that undo just restored.
    #[farhelm_testtrace::test]
    async fn a_reload_paused_across_undo_keeps_all_ten_earlier_notifications() {
        let state = StateDir::new();
        let sup = notification_session(&state).await;
        let id = "s1";
        for number in 1..=10 {
            assert!(
                sup.store
                    .record_session_notification(
                        id,
                        0,
                        &format!("earlier-{number}"),
                        "earlier",
                        number,
                        false,
                    )
                    .await
                    .unwrap()
            );
        }
        assert!(sup.reload_notification_cell(id).await);
        let earlier = listed_notifications(&sup).await;
        assert_eq!(earlier.len(), 10);

        let old = sup.store.session(id).await.unwrap().unwrap();
        let replacement = Replacement {
            expected_generation: old.generation,
            expected_agent_instance: old.agent_instance,
            title: None,
            canonical_cwd: old.cwd,
            launch: named_test_launch(),
            kind: TerminalKind::Host,
            setup_persistent_hooks_on_create: false,
            notification: replacement_notice(&old.launch, old.captured_conversation.as_deref()),
        };
        let RelaunchDecision::Claimed(claim) = sup
            .store
            .begin_replacement(id, replacement, false, None)
            .await
            .unwrap()
        else {
            panic!("expected to claim a replacement")
        };
        assert!(
            sup.store
                .record_session_notification(id, claim.generation, "another", "another", 12, false)
                .await
                .unwrap()
        );
        let paused = sup.read_notifications(id).await.unwrap();
        assert_eq!(paused.stored.len(), 10);
        assert_eq!(paused.stored[0].notification.text, "another");
        assert_eq!(
            paused.stored[1]
                .notification
                .dropped_conversation_id
                .as_deref(),
            Some("previous")
        );
        assert!(!sup.reload_notification_cell(id).await);
        assert_eq!(listed_notifications(&sup).await, earlier);

        let generation = sup
            .store
            .abort_relaunch_generation(id, claim.generation, &claim.prior)
            .await
            .unwrap()
            .unwrap();
        assert!(generation > claim.generation);
        // Model publication after undo. The entry changes but the session's
        // notification cell is shared with the one the paused reload holds.
        let mut restored = entry_with(None, LastOutcome::Running);
        restored.generation = generation;
        restored.session = paused.entry.session.clone();
        sup.sessions
            .lock()
            .await
            .insert(id.into(), Arc::new(restored));
        sup.reload_notification_cell(id).await;
        assert_eq!(sup.store.session_notifications(id).await.unwrap(), earlier);
        assert!(!paused.publish());
        assert_eq!(listed_notifications(&sup).await, earlier);
    }

    /// A rename publishes a new entry without changing the launch. Dropping
    /// a read just because the entry changed could hide the warning forever.
    #[farhelm_testtrace::test]
    async fn a_reload_paused_across_rename_still_shows_the_warning() {
        let state = StateDir::new();
        let sup = notification_session(&state).await;
        let id = "s1";
        assert!(
            sup.store
                .record_session_notification(id, 0, "warning", "new", 1, false)
                .await
                .unwrap()
        );
        let paused = sup.read_notifications(id).await.unwrap();
        assert_eq!(paused.stored[0].notification.text, "new");
        let permit = Arc::clone(&sup.admission).acquire_owned().await.unwrap();
        let (renamed, _) = sup.rename_session(id, "renamed".into(), None, permit).await;
        let renamed = renamed.unwrap();
        assert!(!Arc::ptr_eq(&paused.entry, &renamed));
        assert_eq!(renamed.generation, paused.entry.generation);
        assert!(listed_notifications(&sup).await.is_empty());
        assert!(paused.publish());
        assert_eq!(listed_notifications(&sup).await[0].text, "new");
    }

    /// All three sessions run Codex. Only an agent launch can name a
    /// conversation, and an older session needs the launcher to start over.
    #[farhelm_testtrace::test]
    fn resume_withdrawal_advice_depends_on_the_launch() {
        use crate::service::core::tests::declared_command;
        let mut agent = named_test_launch();
        let SessionLaunch::Agent { selection, .. } = &mut agent else {
            unreachable!()
        };
        selection.harness = farhelm_proto::LaunchHarness::Codex;
        let command = declared_command(
            "codex {farhelm_args}",
            farhelm_proto::LaunchHarness::Codex,
            Some("codex resume {conversation} {farhelm_args}"),
        );
        let legacy = SessionLaunch::Legacy {
            invocation: "codex".into(),
            agent_kind: AgentKind::Codex,
            resume_template: Some(vec![
                "codex".into(),
                "resume".into(),
                "{conversation}".into(),
            ]),
        };
        for (launch, named, replace) in [
            (agent, true, "Replace in the app"),
            (command, false, "Replace in the app"),
            (legacy, false, "Replace with… in the app"),
        ] {
            let text = resume_withdrawn_text(&launch);
            assert!(
                text.contains("Codex's record of this conversation was missing"),
                "{text}"
            );
            assert!(!text.contains("no longer matched"), "{text}");
            assert_eq!(text.contains("Restart with…"), named, "{text}");
            assert_eq!(text.contains("conversation ID"), named, "{text}");
            assert!(text.ends_with(&format!("use {replace}.")), "{text}");
        }
    }

    /// Only a changed reporter warrants removing a file. Recovery must
    /// name that file and offer an action the session can actually use.
    #[test]
    fn changed_omp_reporter_names_the_file_and_an_available_recovery() {
        let path = std::path::Path::new("/state/omp/reporter.ts");
        for captured in [true, false] {
            let text = reporter_mismatch_text(ReporterMismatch::FileDiffers(path), captured);
            assert!(text.contains("/state/omp/reporter.ts") && text.contains("Remove that file"));
            assert_eq!(text.contains("Restart"), captured);
            assert_eq!(text.contains("resume the last conversation"), captured);
            assert_eq!(text.contains("Replace with…"), !captured);
            assert_eq!(
                text.contains("new conversation with tracking enabled"),
                !captured
            );
        }
    }

    /// Losing the launch record tells us nothing about the reporter's age.
    /// Only a saved conversation gives Restart something to resume.
    #[test]
    fn unverified_omp_reporter_advice_depends_on_the_saved_conversation() {
        for captured in [true, false] {
            let text = reporter_mismatch_text(ReporterMismatch::UnverifiedReporter, captured);
            assert!(text.contains("can't verify"));
            assert!(!text.contains("older"));
            assert!(text.contains("conversation tracking"));
            assert_eq!(text.contains("Restart restores tracking"), captured);
            assert_eq!(text.contains("tracking enabled"), !captured);
            assert_eq!(text.contains("resumes the last conversation"), captured);
            assert_eq!(text.contains("Restart can't resume"), !captured);
            assert_eq!(text.contains("Replace with"), !captured);
        }
    }

    /// The conflict notice explains the cost of preserving the user's
    /// flag. A launch carrying an identity can already resume, so the
    /// store must suppress this notice for it (R-QCJ51).
    #[test]
    fn hook_flag_conflict_requires_no_identity() {
        let skip = HookSkip::UserSettingsFlag;
        assert!(skip.requires_no_identity());
        let text = skip.text();
        assert!(text.contains("only the last --settings flag"));
        assert!(text.contains("Restart can’t resume this conversation"));
        assert!(text.contains("Claude’s settings files"));
        assert!(text.contains("new session without the flag"));
        assert!(!text.contains("log"));
    }

    /// Every kind eligible for the silent-hook warning gets its own name,
    /// Restart's timing, and actionable advice. Deriving the set from the
    /// eligibility rule keeps a future integration from silently inheriting
    /// an anonymous warning or sending the user to a log. The report is called
    /// late only where Farhelm knows that it is. A command or legacy launch can have the same timing
    /// but can't use Restart with… to recover by ID.
    #[test]
    fn silent_hook_advice_follows_each_eligible_agents_restart_timing() {
        for &kind in AgentKind::ALL {
            // Direct agents report through their protocol and never wait for a terminal hook.
            if kind.stream_kind() != farhelm_proto::StreamKind::Grid {
                continue;
            }
            let Some(readiness) = kind.restart_readiness() else {
                continue;
            };
            if !readiness.due_by_first_prompt() {
                continue;
            }
            // This checks the current launch for each kind. The capture
            // tests also exercise launches with the old report timing.
            let reports_before_records = readiness == farhelm_proto::RestartReadiness::GrokBuild;
            let text = hook_silent_text(kind, LaunchKind::Agent, reports_before_records);
            assert!(text.contains("its ID, choose Restart with…"), "{text}");
            for launch in [LaunchKind::Command, LaunchKind::Legacy] {
                let text = hook_silent_text(kind, launch, reports_before_records);
                assert!(!text.contains("Restart with"), "{text}");
            }
            assert!(text.contains(kind.display_name().expect("eligible agent name")));
            assert!(text.contains(readiness.clause(ReadinessWording::ToTheUser).as_ref()));
            assert!(text.contains("Restart cannot resume this conversation"));
            assert_eq!(
                text.contains("custom command"),
                !kind.offers_persistent_hooks()
            );
            assert_eq!(
                text.contains("{farhelm_args}"),
                !kind.offers_persistent_hooks()
            );
            assert!(text.contains("feedback from the help (?) menu"));
            assert!(!text.to_lowercase().contains("log"), "{kind:?}: {text}");
            assert_eq!(
                text.contains("should have by now"),
                !matches!(kind, AgentKind::Antigravity | AgentKind::Grok),
                "only a report that is known to be due is called late: {text}"
            );
        }
        assert_eq!(
            hook_silent_text(AgentKind::Antigravity, LaunchKind::Command, false),
            "Antigravity normally reports its conversation to Farhelm after your first prompt. Until it does, \
             Restart cannot resume this conversation. If you have already sent a prompt, the report is missing. In \
             that case, please send feedback from the help (?) menu.",
            "an Enter there may have sent a command and no prompt (R-TPNTJ)"
        );
        assert!(
            hook_silent_text(AgentKind::Claude, LaunchKind::Command, false)
                .contains("passes on {farhelm_args} and doesn’t include its own --settings")
        );
        assert!(
            !hook_silent_text(AgentKind::Codex, LaunchKind::Command, false).contains("--settings")
        );
        // A composed Grok launch carries its backend option itself. Only a
        // command can lose Farhelm's on the way, and someone whose command
        // doesn't still needs a next step.
        assert!(
            hook_silent_text(AgentKind::Grok, LaunchKind::Command, true).ends_with(
                "Restart cannot resume this conversation. Check that your custom command passes on {farhelm_args}. \
                 If it already does, please send feedback from the help (?) menu."
            )
        );
        let old = hook_silent_text(AgentKind::Grok, LaunchKind::Agent, false);
        assert!(
            old.contains("Grok (old)") && !old.contains("Restart with"),
            "{old}"
        );
    }

    /// An overlapping reload may read before a resolve and publish after it.
    /// Equal sequence numbers must preserve resolution; recurrence is newer
    /// even though its resolved count falls, because its sequence advances.
    #[farhelm_testtrace::test]
    fn notification_snapshots_order_resolution_and_recurrence() {
        let unresolved = vec![StoredSessionNotification {
            notification: farhelm_proto::SessionNotification {
                seq: 2,
                at: 100,
                text: "warning".into(),
                dropped_conversation_id: None,
                podman_container_ids: vec![],
                resolved: false,
            },
            generation: 1,
            kind: NotificationKind::HookSilent.as_str().into(),
        }];
        let mut resolved = unresolved.clone();
        resolved[0].notification.resolved = true;
        assert!(newer_or_equal(&resolved, &unresolved));
        assert!(!newer_or_equal(&unresolved, &resolved));
        assert!(newer_or_equal(&resolved, &resolved));
        let mut recurrence = unresolved.clone();
        recurrence[0].notification.seq = 3;
        assert!(newer_or_equal(&recurrence, &resolved));
        assert!(!newer_or_equal(&resolved, &recurrence));
        assert!(newer_or_equal(&unresolved, &[]));
        assert!(!newer_or_equal(&[], &resolved));
    }
}
