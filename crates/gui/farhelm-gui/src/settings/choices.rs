//! The Settings switches and idle picker over the helm's shared preference row: what each one explains, how it reads the
//! pushed preferences, the command that saves it, and how one is drawn with its help and its failure line.
//!
//! Each switch is ported from the old Settings dialog (`settings.rs` at reference commit `24bc0580`) with its label,
//! hover help and help text, except that the help no longer says other clients see the choice "when they reload": the
//! migration's orchestrator decided on 2026-11-13 that such shared changes arrive live in the new app, whose helm
//! pushes its state, and that each area rewords its own help as it ports it. The help names who else changes these
//! choices, the command line and agents, rather than other open clients: one desktop app talks to its helm (the
//! orchestrator's drift scan of 2026-11-15). The three status sounds' switches come from the old `SoundSettings`
//! (`sounds.rs` at the same commit), which saved them on the device; here they are fields of the preference row like
//! the rest (the maintainer's decision of 2026-11-13).
//!
//! A switch saves one field of the preference row with `PUT /api/preferences` and a sparse body naming only that field
//! (the helm's `put_preferences`: a field the patch leaves out is untouched), so it never overwrites another field with
//! a stale copy. Each switch always sends a value, never `null`: turning Skip session confirmations off sends `false`,
//! as the old app's `restore_session_confirmations` did.

use farhelm_helm_client::{ApiPath, Method, PathError};
use farhelm_proto::ui_channel::Preferences;
use gpui::{
    AnyWindowHandle, App, Div, ElementId, FocusHandle, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, Role, SharedString, Stateful, StatefulInteractiveElement as _, Styled as _,
    Window, div, px,
};
use serde::de::DeserializeOwned;

use super::{Refused, configured, ntfy};
use crate::assets::Icon;
use crate::components::{Button, HoverHelp, IconButton, Select, SelectOption, Tier};
use crate::drafts::Draft;
pub(super) use crate::environment_ui::IDLE_AUTO_SUSPEND;
use crate::environment_ui::idle_option_help;
use crate::focus::{self, Mark};
use crate::hook_setup::HookAgent;
use crate::host_text::{HostSentence, HostText};
use crate::layers::{self, LayerId};
use crate::operations::{Command, Work};
use crate::sounds::Sound;
use crate::sounds::rules::Switches;
use crate::theme::{self, metrics};

/// The old labels' size: the browser's default 16 pixels, which the Settings rows inherited (the stylesheet's own
/// comment calls them "the 16px field labels").
pub(super) const LABEL_TEXT: f32 = 16.;
/// The labels' line: `line-height: normal` at 16 pixels in the bundled face, which keeps a row as high as its 20-pixel
/// switch, as in the old app. GPUI's default line is taller, and would push each help paragraph down from its label.
pub(super) const LABEL_LINE_HEIGHT: f32 = 19.4;
/// `.host-settings-help`'s line height in Settings: `line-height: 1.6` at its 12 pixels.
pub(super) const HELP_LINE_HEIGHT: f32 = 19.2;
/// `.host-settings-section .setting-group`'s gap: a description sits this close under its own label.
pub(super) const GROUP_GAP: f32 = 4.;
/// `.checkout-root-label`'s gap between a field's words and the field, which every labelled text field in Settings
/// shares ([`labelled`]).
pub(super) const LABEL_GAP: f32 = 6.;
/// `.checkout-root-label input`'s `min-height`: the single-line text fields' height in Settings.
pub(super) const FIELD_HEIGHT: f32 = 36.;
/// `.checkout-root-error` and `.checkout-root-success`: `line-height: 1.5` at 12 pixels, the explicitly saved forms'
/// outcome lines and notes ([`outcome_line`]).
pub(super) const OUTCOME_LINE_HEIGHT: f32 = 18.;

/// The Refresh button that takes focus when a leftover's Delete or a container host's Keep sessions
/// running disappears. The two leftover lists use it (Tensorlake's sandboxes and Containers).
///
/// Without a named place focus goes to the closest control (R-KR9GC), which can be another item's Delete.
pub(super) struct RefreshFocus {
    /// The handle the list draws its Refresh button with.
    pub(super) refresh: FocusHandle,
    /// The Settings dialog the list is in, or `None` for a list a golden draws outside a dialog, where nothing is
    /// focused.
    surface: Option<(AnyWindowHandle, LayerId)>,
}

impl RefreshFocus {
    pub(super) fn new(surface: Option<(AnyWindowHandle, LayerId)>, cx: &App) -> Self {
        RefreshFocus {
            refresh: cx.focus_handle().tab_stop(true),
            surface,
        }
    }

    /// An answer that can change the rows was applied, or a row's question was answered: if the control that has focus
    /// goes with it, or the one focus would return to when the dialog over Settings closes, focus goes to Refresh
    /// (R-RW94D). A control that is still there keeps focus, so the caller need not know what changed or where focus is.
    pub(super) fn take_over(&self, cx: &mut App) {
        let Some((window, settings)) = self.surface else {
            return;
        };
        let now = Mark::take(cx);
        let _ = window.update(cx, |_, window, cx| {
            // Both pages keep receiving answers, but Settings has just one recovery preference.
            // A hidden page must leave it alone. A page under another dialog still draws Refresh
            // inside the window root, so it can name the control for the return.
            if !focus::root_handle(window, cx)
                .is_some_and(|root| root.contains(&self.refresh, window))
            {
                return;
            }
            if layers::top_layer(window, cx) == Some(settings) {
                focus::recover_in_layer_to(&self.refresh, &now, window, cx);
            } else {
                layers::return_instead_to(settings, &self.refresh, window, cx);
            }
        });
    }
}

/// Search and a refused save both need to find the picker after a page switch.
pub(super) const IDLE_ID: &str = "settings-idle-auto-suspend";
/// The picker offers these durations in minutes (R-2743Q). Zero disables Farhelm's timer. Other valid
/// API values appear as the current choice without becoming presets.
pub(super) const IDLE_PRESETS: [(u32, &str); 6] = [
    (0, "Off"),
    (15, "15 minutes"),
    (30, "30 minutes"),
    (60, "1 hour"),
    (120, "2 hours"),
    (240, "4 hours"),
];

impl super::SettingsDialog {
    /// A custom duration is a valid current choice. Retain it until another choice sticks, including when
    /// the helm refuses a preset. Sharing the preference key makes closing wait and blocks import during the save.
    pub(super) fn idle_picker(
        &self,
        preferences: Option<&Preferences>,
        cx: &gpui::Context<Self>,
    ) -> Div {
        let draft = &self.idle_auto_suspend;
        let minutes = if draft.is_saving() {
            *draft.value()
        } else {
            preferences
                .and_then(|p| p.idle_auto_suspend_minutes)
                .unwrap_or(farhelm_proto::DEFAULT_IDLE_AUTO_SUSPEND_MINUTES)
        };
        let weak = cx.weak_entity();
        let custom = format!("{minutes} minutes");
        let custom_help = HoverHelp::tooltip(idle_option_help(minutes, &custom));
        let select = Select::new(
            IDLE_ID,
            IDLE_AUTO_SUSPEND.label,
            HoverHelp::tooltip(IDLE_AUTO_SUSPEND.tooltip),
            Role::ComboBox,
        )
        .options(IDLE_PRESETS.map(|(minutes, label)| {
            SelectOption::new(
                minutes.to_string(),
                label,
                HoverHelp::tooltip(idle_option_help(minutes, label)),
            )
        }))
        .chosen(minutes.to_string())
        .retained(custom, custom_help)
        .focus(&self.idle_focus)
        .on_choose(move |value, _, cx| {
            let Ok(minutes) = value.parse::<u32>() else {
                return;
            };
            let _ = weak.update(cx, |dialog, cx| {
                dialog.save_choice(
                    IDLE_ID,
                    Some(super::Target::IdleAutoSuspend.into()),
                    super::Section::Hosts,
                    |dialog| &mut dialog.idle_auto_suspend,
                    minutes,
                    |minutes| patch("idle_auto_suspend_minutes", (*minutes).into()),
                    cx,
                );
            });
        });
        div()
            .flex()
            .flex_col()
            .gap(px(GROUP_GAP))
            .min_w_0()
            .child(labelled(
                IDLE_AUTO_SUSPEND.label,
                "settings-idle-field",
                select,
                None,
            ))
            .children(draft.refusal().map(|reason| {
                host_failure_line(
                    "settings-idle-error",
                    HostSentence::new("settings-idle-error")
                        .text("Could not save the auto-suspend setting: ")
                        .host(reason),
                    cx,
                )
            }))
            .children(busy_line(&self.refused, IDLE_ID, cx))
            // The picker's short tooltip omits the billing warning. Give the full note its own accessible name.
            .child(
                help(IDLE_AUTO_SUSPEND.help, cx)
                    .id("settings-idle-help")
                    .role(Role::Label)
                    .aria_label(IDLE_AUTO_SUSPEND.help),
            )
    }
}

/// One preference switch in Settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Choice {
    /// Sessions: Skip session confirmations, off by default.
    SkipSessionConfirmations,
    /// Sessions: Name sessions on quick launch, on by default, including when the helm never stored a choice.
    NameSessionsOnQuickLaunch,
    /// Sessions: Color terminal frames by host, off by default.
    ColorTerminalFrames,
    /// Hosts: Update remote hosts automatically, on until the user turns it off.
    AutoUpdateRemoteHosts,
    /// Hosts: Set up new hosts without asking, on when the setup confirmation is skipped.
    SkipHostSetupConfirmation,
    /// Hosts: Remove hosts without asking, on when the removal confirmation is skipped.
    SkipHostRemoveConfirmation,
    /// Claude's page shows this hint switch. It is on unless the shared dismissal is stored,
    /// so the switch is the dismissal inverted: turning it off stores `claude_trust_hint_dismissed: true`, which the
    /// band's Don't show again stores too (R-FX96Y: "a shared dismissal, reversible beside the switch").
    ShowClaudeTrustHint,
    /// Enabling opens the account disclosure. Only revocation saves directly from the switch.
    AllowClaudeDirect,
    /// Codex's page uses its own shared hint dismissal.
    ShowCodexTrustHint,
    /// Muse's page uses its own shared hint dismissal.
    ShowMuseTrustHint,
    /// Antigravity's hint covers ordinary directories and managed checkouts.
    ShowAntigravityTrustHint,
    /// Grok's page uses its own shared hint dismissal, separate from the one for its hook offers.
    ShowGrokTrustHint,
    /// Restore both hook setup offers for this agent through one shared preference.
    ShowHookSetupHint(HookAgent),
    /// Notifications, Sounds: Session waiting, on by default (the status sounds' switches read unset through
    /// [`Switches::from_preferences`], which the sounds' owner reads too).
    SoundWaiting,
    /// Notifications, Sounds: Approval request, on by default.
    SoundApproval,
    /// Notifications, Sounds: Turn finished, off by default.
    SoundTurnFinished,
    /// Notifications, Sounds: SSH sign-in, on by default.
    SoundSshSignIn,
    /// Notifications: the shared opt-out from network announcement checks.
    CheckAnnouncements,
    /// App: Show finalized highlights after the next upgrade, shared by windows on this helm.
    ShowWhatsNew,
}

impl Choice {
    /// Every switch, in the order the dialog keeps their state (the sections choose the order they draw them in).
    pub(super) const ALL: &[Choice] = &[
        Choice::SkipSessionConfirmations,
        Choice::NameSessionsOnQuickLaunch,
        Choice::ColorTerminalFrames,
        Choice::AutoUpdateRemoteHosts,
        Choice::SkipHostSetupConfirmation,
        Choice::SkipHostRemoveConfirmation,
        Choice::AllowClaudeDirect,
        Choice::ShowClaudeTrustHint,
        Choice::ShowCodexTrustHint,
        Choice::ShowMuseTrustHint,
        Choice::ShowAntigravityTrustHint,
        Choice::ShowGrokTrustHint,
        Choice::ShowHookSetupHint(HookAgent::Grok),
        Choice::ShowHookSetupHint(HookAgent::Antigravity),
        Choice::SoundWaiting,
        Choice::SoundApproval,
        Choice::SoundTurnFinished,
        Choice::SoundSshSignIn,
        Choice::CheckAnnouncements,
        Choice::ShowWhatsNew,
    ];

    /// Search groups these preferences in the section that owns each control.
    pub(super) fn section(self) -> super::Section {
        use super::Section;
        match self {
            Self::ShowHookSetupHint(agent) => Section::Agent(agent.harness()),
            Self::ShowWhatsNew => Section::App,
            Self::SkipSessionConfirmations
            | Self::NameSessionsOnQuickLaunch
            | Self::ColorTerminalFrames => Section::Sessions,
            Self::AutoUpdateRemoteHosts
            | Self::SkipHostSetupConfirmation
            | Self::SkipHostRemoveConfirmation => Section::Hosts,
            Self::AllowClaudeDirect | Self::ShowClaudeTrustHint => {
                Section::Agent(super::TrustAgent::Claude.harness())
            }
            Self::ShowCodexTrustHint => Section::Agent(super::TrustAgent::Codex.harness()),
            Self::ShowMuseTrustHint => Section::Agent(super::TrustAgent::Muse.harness()),
            Self::ShowAntigravityTrustHint => {
                Section::Agent(super::TrustAgent::Antigravity.harness())
            }
            Self::ShowGrokTrustHint => Section::Agent(super::TrustAgent::Grok.harness()),
            Self::SoundWaiting
            | Self::SoundApproval
            | Self::SoundTurnFinished
            | Self::SoundSshSignIn
            | Self::CheckAnnouncements => Section::Notifications,
        }
    }

    /// The preference row's field this switch saves, as the wire names it.
    fn field(self) -> &'static str {
        match self {
            Choice::ShowHookSetupHint(agent) => agent.dismissal_field(),
            Choice::ShowWhatsNew => "show_whats_new",
            Choice::CheckAnnouncements => "check_announcements",
            Choice::SkipSessionConfirmations => "skip_session_confirmations",
            Choice::NameSessionsOnQuickLaunch => "name_session_on_quick_launch",
            Choice::ColorTerminalFrames => "color_terminal_frames",
            Choice::AutoUpdateRemoteHosts => "auto_update_remote_hosts",
            Choice::SkipHostSetupConfirmation => "skip_host_setup_confirmation",
            Choice::SkipHostRemoveConfirmation => "skip_host_remove_confirmation",
            Choice::AllowClaudeDirect => "allow_claude_direct",
            Choice::ShowClaudeTrustHint => "claude_trust_hint_dismissed",
            Choice::ShowCodexTrustHint => "codex_trust_hint_dismissed",
            Choice::ShowMuseTrustHint => "muse_trust_hint_dismissed",
            Choice::ShowAntigravityTrustHint => "antigravity_trust_hint_dismissed",
            Choice::ShowGrokTrustHint => "grok_trust_hint_dismissed",
            Choice::SoundWaiting => "sound_waiting",
            Choice::SoundApproval => "sound_approval",
            Choice::SoundTurnFinished => "sound_turn_finished",
            Choice::SoundSshSignIn => "sound_ssh_sign_in",
        }
    }

    /// Whether the helm's stored choice is on. An absent row and an unset field both use the default. Quick-launch
    /// naming, automatic remote-host updates and upgrade highlights stay on until the user stores `false`.
    /// A trust hint's switch shows the hint unless its dismissal is stored `true` (the field's doc: "Unset and false
    /// both allow the hint"). A sound's switch reads as the sounds' owner reads it ([`Switches::from_preferences`]),
    /// so what Settings shows is what plays.
    pub(super) fn stored(self, preferences: Option<&Preferences>) -> bool {
        let sound = |sound| Switches::from_preferences(preferences).enabled(sound);
        let field = preferences.and_then(|preferences| match self {
            Choice::ShowHookSetupHint(agent) => agent.dismissal(preferences),
            Choice::ShowWhatsNew => preferences.show_whats_new,
            Choice::CheckAnnouncements => preferences.check_announcements,
            Choice::SkipSessionConfirmations => preferences.skip_session_confirmations,
            Choice::NameSessionsOnQuickLaunch => preferences.name_session_on_quick_launch,
            Choice::ColorTerminalFrames => preferences.color_terminal_frames,
            Choice::AutoUpdateRemoteHosts => preferences.auto_update_remote_hosts,
            Choice::SkipHostSetupConfirmation => preferences.skip_host_setup_confirmation,
            Choice::SkipHostRemoveConfirmation => preferences.skip_host_remove_confirmation,
            Choice::AllowClaudeDirect => preferences.allow_claude_direct,
            Choice::ShowClaudeTrustHint => preferences.claude_trust_hint_dismissed,
            Choice::ShowCodexTrustHint => preferences.codex_trust_hint_dismissed,
            Choice::ShowMuseTrustHint => preferences.muse_trust_hint_dismissed,
            Choice::ShowAntigravityTrustHint => preferences.antigravity_trust_hint_dismissed,
            Choice::ShowGrokTrustHint => preferences.grok_trust_hint_dismissed,
            Choice::SoundWaiting
            | Choice::SoundApproval
            | Choice::SoundTurnFinished
            | Choice::SoundSshSignIn => None,
        });
        match self {
            Choice::SoundWaiting => sound(Sound::Waiting),
            Choice::SoundApproval => sound(Sound::Approval),
            Choice::SoundTurnFinished => sound(Sound::TurnFinished),
            Choice::SoundSshSignIn => sound(Sound::SshSignIn),
            Choice::NameSessionsOnQuickLaunch
            | Choice::AutoUpdateRemoteHosts
            | Choice::ShowWhatsNew
            | Choice::CheckAnnouncements => field != Some(false),
            Choice::ShowClaudeTrustHint
            | Choice::ShowCodexTrustHint
            | Choice::ShowMuseTrustHint
            | Choice::ShowAntigravityTrustHint
            | Choice::ShowGrokTrustHint
            | Choice::ShowHookSetupHint(_) => field != Some(true),
            Choice::SkipSessionConfirmations
            | Choice::AllowClaudeDirect
            | Choice::ColorTerminalFrames
            | Choice::SkipHostSetupConfirmation
            | Choice::SkipHostRemoveConfirmation => field == Some(true),
        }
    }

    /// `PUT /api/preferences` with only this switch's field, set to `on`, or for a trust hint's switch to the dismissal
    /// `!on` (see the module docs).
    pub(super) fn command(self, on: bool) -> Result<Command, PathError> {
        let stored = match self {
            Choice::ShowClaudeTrustHint
            | Choice::ShowCodexTrustHint
            | Choice::ShowMuseTrustHint
            | Choice::ShowAntigravityTrustHint
            | Choice::ShowGrokTrustHint
            | Choice::ShowHookSetupHint(_) => !on,
            Choice::SkipSessionConfirmations
            | Choice::AllowClaudeDirect
            | Choice::ShowWhatsNew
            | Choice::CheckAnnouncements
            | Choice::NameSessionsOnQuickLaunch
            | Choice::ColorTerminalFrames
            | Choice::AutoUpdateRemoteHosts
            | Choice::SkipHostSetupConfirmation
            | Choice::SkipHostRemoveConfirmation
            | Choice::SoundWaiting
            | Choice::SoundApproval
            | Choice::SoundTurnFinished
            | Choice::SoundSshSignIn => on,
        };
        patch(self.field(), serde_json::Value::Bool(stored))
    }

    /// The switch's element id, which tests and the test bridge find it by.
    pub(super) fn id(self) -> &'static str {
        match self {
            Choice::ShowHookSetupHint(agent) => agent.dismissal_id(),
            Choice::ShowWhatsNew => "settings-show-whats-new",
            Choice::CheckAnnouncements => "settings-check-announcements",
            Choice::SkipSessionConfirmations => "settings-skip-session-confirmations",
            Choice::NameSessionsOnQuickLaunch => "settings-name-quick-launches",
            Choice::ColorTerminalFrames => "settings-color-terminal-frames",
            Choice::AutoUpdateRemoteHosts => "settings-auto-update-remote-hosts",
            Choice::SkipHostSetupConfirmation => "settings-skip-host-setup",
            Choice::SkipHostRemoveConfirmation => "settings-skip-host-remove",
            Choice::AllowClaudeDirect => "settings-allow-claude-direct",
            Choice::ShowClaudeTrustHint => "settings-claude-trust-hint",
            Choice::ShowCodexTrustHint => "settings-codex-trust-hint",
            Choice::ShowMuseTrustHint => "settings-muse-trust-hint",
            Choice::ShowAntigravityTrustHint => "settings-antigravity-trust-hint",
            Choice::ShowGrokTrustHint => "settings-grok-trust-hint",
            Choice::SoundWaiting => "settings-sound-waiting",
            Choice::SoundApproval => "settings-sound-approval",
            Choice::SoundTurnFinished => "settings-sound-turn-finished",
            Choice::SoundSshSignIn => "settings-sound-ssh-sign-in",
        }
    }

    /// The failure line's element id: the switch's, with `-error`.
    pub(super) fn error_id(self) -> String {
        format!("{}-error", self.id())
    }

    pub(super) fn label(self) -> &'static str {
        match self {
            Choice::ShowHookSetupHint(_) => "Show conversation tracking reminders",
            Choice::ShowWhatsNew => "Show what's new after updates",
            Choice::CheckAnnouncements => "Check for announcements",
            Choice::SkipSessionConfirmations => "Skip session confirmations",
            Choice::NameSessionsOnQuickLaunch => "Name sessions on quick launch",
            Choice::ColorTerminalFrames => "Color terminal frames by host",
            Choice::AutoUpdateRemoteHosts => "Update remote hosts automatically",
            Choice::SkipHostSetupConfirmation => "Set up new hosts without asking",
            Choice::SkipHostRemoveConfirmation => "Remove hosts without asking",
            Choice::AllowClaudeDirect => "Allow Claude (Farhelm)",
            Choice::ShowClaudeTrustHint => "Show the hint when Claude asks about folder trust",
            Choice::ShowCodexTrustHint => "Show the hint when Codex asks about folder trust",
            Choice::ShowMuseTrustHint => "Show the hint when Muse asks about folder trust",
            Choice::ShowAntigravityTrustHint => {
                "Show the hint when Antigravity asks about folder trust"
            }
            Choice::ShowGrokTrustHint => "Show the hint when Grok asks about folder trust",
            Choice::SoundWaiting => "Session waiting",
            Choice::SoundApproval => "Approval request",
            Choice::SoundTurnFinished => "Turn finished",
            Choice::SoundSshSignIn => "SSH sign-in",
        }
    }

    /// The hover help, the old row's `data-tooltip`.
    pub(super) fn tooltip(self) -> &'static str {
        match self {
            Choice::ShowHookSetupHint(_) => {
                "Offer conversation tracking setup when choosing this agent and in sessions where setup was skipped"
            }
            Choice::ShowWhatsNew => "Show release highlights after Farhelm upgrades",
            Choice::CheckAnnouncements => {
                "Check for announcements from Farhelm at startup and every 12 hours"
            }
            Choice::SkipSessionConfirmations => {
                "Stop, delete, replace, restart and close terminal tabs on the first click, with a few exceptions"
            }
            Choice::NameSessionsOnQuickLaunch => {
                "Offer to name a quick-launched session while its agent starts"
            }
            Choice::ColorTerminalFrames => "Color each terminal's frame to match its host icon",
            Choice::AutoUpdateRemoteHosts => {
                "Update remote hosts automatically when an update is available while Farhelm is open. Never updates \
                 the helm's own machine. Sessions keep running during updates."
            }
            Choice::SkipHostSetupConfirmation => {
                "Set up a new host as soon as it has been checked, without showing the plan first"
            }
            Choice::SkipHostRemoveConfirmation => {
                "Remove a host immediately without asking. Its sessions keep running."
            }
            Choice::AllowClaudeDirect => "Use the Claude account configured on the session host",
            Choice::ShowClaudeTrustHint => {
                "Show a note above the terminal when Claude asks whether to trust the folder"
            }
            Choice::ShowCodexTrustHint => {
                "Show a note above the terminal when Codex asks whether to trust the folder"
            }
            Choice::ShowMuseTrustHint => {
                "Show a note above the terminal when Muse asks whether to trust the folder"
            }
            Choice::ShowAntigravityTrustHint => {
                "Show a note above the terminal when Antigravity asks whether to trust the folder"
            }
            Choice::ShowGrokTrustHint => {
                "Show a note above the terminal when Grok asks whether to trust the folder"
            }
            Choice::SoundWaiting => "Play a bell when a session starts waiting for your answer",
            Choice::SoundApproval => {
                "Play a ding-dong when an agent asks Farhelm to do something that needs your approval"
            }
            Choice::SoundTurnFinished => {
                "Play a soft pluck when an agent goes from running to idle"
            }
            Choice::SoundSshSignIn => "Play a chime when an SSH host needs you to sign in",
        }
    }

    /// The help under the switch, which for the two host switches explains the behavior the shown value gives
    /// (R-Y3802: "Each switch explains the current behavior"). A sound uses its tooltip as its description,
    /// except that Session waiting draws [`ntfy::waiting_sound_help`]. Settings search still indexes the
    /// static text so the agent names don't become search terms (R-JTDBW).
    pub(super) fn help(self, on: bool) -> &'static str {
        match self {
            Choice::ShowHookSetupHint(_) => self.tooltip(),
            Choice::ShowWhatsNew if on => {
                "Show release highlights after the next upgrade. Applies to all windows on this helm."
            }
            Choice::ShowWhatsNew => {
                "Don't show release highlights after upgrades. Applies to all windows on this helm."
            }
            Choice::CheckAnnouncements => self.tooltip(),
            // R-0CP42: the help names what still asks (R-CR7XB, R-HXPNJ). One of those names every
            // disposable-environment provider, so the sentence comes from the provider UI module.
            Choice::SkipSessionConfirmations => {
                crate::environment_ui::skip_session_confirmations_help()
            }
            Choice::NameSessionsOnQuickLaunch => {
                "Offer to name a quick-launched session while its agent starts. Enter keeps its default name."
            }
            Choice::ColorTerminalFrames => {
                "Match the thin frame around every session's terminal to its host icon color. The terminal \
                 background stays the same."
            }
            Choice::AutoUpdateRemoteHosts => {
                "Update remote hosts as soon as an update is available, while Farhelm is open. This never updates \
                 the helm's own machine."
            }
            Choice::SkipHostSetupConfirmation if on => {
                "Farhelm sets up a new host as soon as it has checked it, without asking."
            }
            Choice::SkipHostSetupConfirmation => {
                "Farhelm shows what setup will change on a new host and asks before doing it."
            }
            Choice::SkipHostRemoveConfirmation if on => {
                "Farhelm removes a host from your list immediately without asking. Its sessions keep running."
            }
            Choice::SkipHostRemoveConfirmation => {
                "Farhelm asks before removing a host from your list. Its sessions keep running."
            }
            Choice::AllowClaudeDirect => {
                "Requires Claude Code, Node.js and the Claude Agent SDK installed globally on the host. Turning this off leaves running sessions alone."
            }
            Choice::ShowClaudeTrustHint
            | Choice::ShowCodexTrustHint
            | Choice::ShowMuseTrustHint
            | Choice::ShowAntigravityTrustHint
            | Choice::ShowGrokTrustHint => "",
            Choice::SoundWaiting
            | Choice::SoundApproval
            | Choice::SoundTurnFinished
            | Choice::SoundSshSignIn => self.tooltip(),
        }
    }

    /// The manual preview goes to the installed player without observing session state or changing the switch.
    fn preview(self) -> Option<Sound> {
        match self {
            Self::SoundWaiting => Some(Sound::Waiting),
            Self::SoundApproval => Some(Sound::Approval),
            Self::SoundTurnFinished => Some(Sound::TurnFinished),
            Self::SoundSshSignIn => Some(Sound::SshSignIn),
            _ => None,
        }
    }

    /// The lead before the helm's reason. A failed attempt to restore confirmations also needs a separate
    /// warning about what the helm might still allow.
    fn failure(self, sent: bool) -> &'static str {
        match self {
            Choice::ShowHookSetupHint(_) => {
                "Could not save whether to show conversation tracking reminders: "
            }
            Choice::ShowWhatsNew => "Could not save whether to show upgrade highlights: ",
            Choice::CheckAnnouncements => "Could not save whether to check for announcements: ",
            Choice::SkipSessionConfirmations if !sent => "Could not save: ",
            Choice::SkipSessionConfirmations => {
                "Could not save whether to skip session confirmations: "
            }
            Choice::NameSessionsOnQuickLaunch => {
                "Could not save whether to name quick-launched sessions: "
            }
            Choice::ColorTerminalFrames => "Could not save whether to color terminal frames: ",
            Choice::AutoUpdateRemoteHosts => {
                "Could not save whether to update remote hosts automatically: "
            }
            Choice::SkipHostSetupConfirmation => {
                "Could not save whether to set up new hosts without asking: "
            }
            Choice::SkipHostRemoveConfirmation => {
                "Could not save whether to remove hosts without asking: "
            }
            Choice::AllowClaudeDirect => "Could not save whether to allow Claude (Farhelm): ",
            Choice::ShowClaudeTrustHint => "Could not save whether to show the Claude trust hint: ",
            Choice::ShowCodexTrustHint => "Could not save whether to show the Codex trust hint: ",
            Choice::ShowMuseTrustHint => "Could not save whether to show the Muse trust hint: ",
            Choice::ShowAntigravityTrustHint => {
                "Could not save whether to show the Antigravity trust hint: "
            }
            Choice::ShowGrokTrustHint => "Could not save whether to show the Grok trust hint: ",
            Choice::SoundWaiting => "Could not save whether to play the waiting sound: ",
            Choice::SoundApproval => "Could not save whether to play the approval sound: ",
            Choice::SoundTurnFinished => "Could not save whether to play the turn finished sound: ",
            Choice::SoundSshSignIn => "Could not save whether to play the SSH sign-in sound: ",
        }
    }
}

/// One switch's state in the open dialog: its draft, which holds the value being saved and the last refusal, and the
/// focus handle the dialog keeps for it, so focus can start on it and it stays the same control while its section is
/// hidden and shown again.
pub(super) struct Switch {
    pub(super) choice: Choice,
    pub(super) draft: Draft<bool>,
    pub(super) focus: FocusHandle,
}

impl Switch {
    /// The value the switch shows: the one being saved while its save is in flight, and the helm's stored choice at
    /// every other moment (R-6XCCZ: the store already holds a saved value when the reply
    /// arrives). There is no optimistic copy, so a refused save shows the stored value again with nothing to restore.
    pub(super) fn shown(&self, preferences: Option<&Preferences>) -> bool {
        if self.draft.is_saving() {
            *self.draft.value()
        } else {
            self.choice.stored(preferences)
        }
    }
}

/// `PUT /api/preferences` with a sparse body naming only `field`, set to `value`: how every choice in Settings saves
/// its one field of the preference row (see the module docs for why the body names nothing else).
pub(super) fn patch(field: &str, value: serde_json::Value) -> Result<Command, PathError> {
    let mut body = serde_json::Map::new();
    body.insert(field.to_owned(), value);
    preference_command(serde_json::Value::Object(body))
}

/// Both upgrade fields travel together so re-enabling starts from the running release.
pub(super) fn whats_new_command(running: &str, on: bool) -> Result<Command, PathError> {
    preference_command(crate::whats_new::preferences_patch(running, Some(on)))
}

/// Save only the preference fields the caller supplied. Each caller owns
/// admission, ordering and reply handling for its change.
pub(crate) fn preference_command(body: serde_json::Value) -> Result<Command, PathError> {
    Ok(Command::new(
        Work::Save,
        Method::Put,
        ApiPath::api(&["preferences"])?,
        Some(body),
        "PUT /api/preferences",
    ))
}

/// Read a route the helm does not push, as Settings' sections do once per opening (the pattern the migration's
/// orchestrator settled for such reads): `on_read` gets the answer decoded as `T`, or why the helm did not give one. A
/// path that does not build is a failed read too, so a control never waits on a read that was not sent.
///
/// `on_read` runs once whenever a request was sent (or the path failed), and never without a UI session, which leaves
/// nothing waiting: Settings does not open without a session, and a reset closes it. Whenever it runs, it runs on its
/// own, after the update that called this has returned, as [`crate::operations::read`]'s answers do, so a caller may
/// send the read from inside its own update and have `on_read` update it.
pub(super) fn read_route<T: DeserializeOwned + 'static>(
    path: Result<ApiPath, PathError>,
    shown: impl Into<String>,
    cx: &mut App,
    on_read: impl FnOnce(Result<T, HostText>, &mut App) + 'static,
) {
    match path {
        Ok(path) => {
            crate::operations::read(path, shown, cx, on_read);
        }
        Err(error) => not_sent(error, cx, on_read),
    }
}

/// [`read_route`] beside the ordered commands, for a list whose read waits on hosts or on a provider: a slow one then
/// holds up no save or launch. Two such reads can answer in either order, so a caller that can have two out at once
/// numbers them and shows only the newest.
pub(super) fn read_route_unordered<T: DeserializeOwned + 'static>(
    path: Result<ApiPath, PathError>,
    shown: impl Into<String>,
    cx: &mut App,
    on_read: impl FnOnce(Result<T, HostText>, &mut App) + 'static,
) {
    match path {
        Ok(path) => {
            crate::operations::read_unordered(path, shown, cx, on_read);
        }
        Err(error) => not_sent(error, cx, on_read),
    }
}

/// Answer a read whose path did not build as a failed read, on its own as a sent one is answered.
fn not_sent<T: 'static>(
    error: PathError,
    cx: &mut App,
    on_read: impl FnOnce(Result<T, HostText>, &mut App) + 'static,
) {
    let reason = HostText::from_host(error.to_string());
    cx.defer(move |cx| on_read(Err(reason), cx));
}

/// The button that reads a failed read again, labelled `label` (the old forms' "Retry loading", or a longer label where
/// the section reads more than one thing) with `help` as its hover help, in the neutral tier, running `on_retry` when
/// pressed. Every Settings form whose read can fail offers one; a form that draws the helm's reason above it on a line
/// of its own uses [`failure_with_retry`].
pub(super) fn retry_loading(
    id: impl Into<SharedString>,
    label: &'static str,
    help: &'static str,
    on_retry: impl Fn(&mut App) + 'static,
) -> Button {
    Button::new(id, label, HoverHelp::tooltip(help), Role::Button)
        .tier(Tier::Neutral)
        .on_click(move |_, _, cx| on_retry(cx))
}

/// A failed read's two lines: `line`, saying why (usually the helm's reason as a [`failure_outcome`]), then `retry`
/// ([`retry_loading`]) on a row of its own, as the old forms drew them.
pub(super) fn failure_with_retry(line: impl IntoElement, retry: Button) -> [gpui::AnyElement; 2] {
    [
        line.into_any_element(),
        div().flex().child(retry).into_any_element(),
    ]
}

/// The line under a choice after its save failed, drawn as an alert under the element id `id` so tests and the test
/// bridge find it next to its control: the danger ink at the help's size and line. The text is the app's own words
/// (fixed, or App's updater reason); the helm's words go through [`host_failure_line`].
pub(super) fn failure_line(id: String, text: impl Into<SharedString>, cx: &App) -> Stateful<Div> {
    let palette = theme::palette(cx);
    let text = text.into();
    div()
        .id(gpui::ElementId::Name(id.clone().into()))
        .debug_selector(move || id.clone())
        .role(Role::Alert)
        .aria_label(text.clone())
        .text_size(metrics::TEXT_SM)
        .line_height(px(HELP_LINE_HEIGHT))
        .text_color(theme::color(palette.danger))
        .child(text)
}

/// A failure line that carries the helm's words, drawn as [`failure_line`] is under the element id `id`: `sentence`
/// holds the app's words, if any, and the helm's as host text, which reach the screen and assistive technology only
/// escaped (R-BHA03). The id can come from a switch's generated error name or a picker's static name.
pub(super) fn host_failure_line(
    id: impl Into<SharedString>,
    sentence: HostSentence,
    cx: &App,
) -> Stateful<Div> {
    let palette = theme::palette(cx);
    let id: SharedString = id.into();
    div()
        .id(ElementId::Name(id.clone()))
        .debug_selector(move || id.to_string())
        .role(Role::Alert)
        .aria_label(sentence.accessible_name())
        .text_size(metrics::TEXT_SM)
        .line_height(px(HELP_LINE_HEIGHT))
        .text_color(theme::color(palette.danger))
        .child(sentence)
}

/// The line beside the Settings control `control` (its element id) when `refused` holds its press as the one refused last
/// for a save in flight ([`Refused::line`]), drawn as the choices' failure lines are.
pub(super) fn busy_line(refused: &Refused, control: &str, cx: &App) -> Option<Stateful<Div>> {
    refused.line(control, |id, words| failure_line(id, words, cx))
}

/// A help paragraph: the old `.host-settings-help` in Settings, in the quieter text color at its line height. Takes
/// fixed text or text built at run time (such as a trust read or save failure).
pub(super) fn help(text: impl Into<SharedString>, cx: &App) -> Div {
    let palette = theme::palette(cx);
    div()
        .text_size(metrics::TEXT_SM)
        .line_height(px(HELP_LINE_HEIGHT))
        .text_color(theme::color(palette.fg_1))
        .child(text.into())
}

/// A text field with its words above it, as wide as its column (`.checkout-root-label`): the label at the old labels'
/// size over `field`, which is wrapped in an element drawn under `id`'s debug selector, because tests click a field by
/// where it is drawn and GPUI Kit's field draws no selector of its own. `label` should be the field's accessible name
/// too, as the old `<label>` made it.
pub(super) fn labelled(
    label: &'static str,
    id: &'static str,
    field: impl IntoElement,
    edited: Option<&theme::Palette>,
) -> Div {
    field_with_caption(
        id,
        field,
        div()
            .text_size(px(LABEL_TEXT))
            .line_height(px(LABEL_LINE_HEIGHT))
            .child(super::editing::caption(label, edited)),
    )
}

/// Keep the field's measured target stable when its owner chooses a different caption style.
pub(super) fn field_with_caption(id: &'static str, field: impl IntoElement, caption: Div) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(LABEL_GAP))
        .w_full()
        .min_w_0()
        .child(caption)
        .child(
            div()
                .w_full()
                .debug_selector(move || id.to_owned())
                .child(field),
        )
}

/// A line under an explicitly saved form (its outcome, its working line, a failure), drawn under the element id `id`
/// with `role`, in `ink`, at the forms' 12 pixels on an 18-pixel line, as wide as its column so long words wrap there.
/// The caller adds the words and their accessible name.
pub(super) fn outcome_line(id: impl Into<SharedString>, role: Role, ink: Hsla) -> Stateful<Div> {
    let id: SharedString = id.into();
    div()
        .id(ElementId::Name(id.clone()))
        .debug_selector(move || id.to_string())
        .role(role)
        .w_full()
        .text_size(metrics::TEXT_SM)
        .line_height(px(OUTCOME_LINE_HEIGHT))
        .text_color(ink)
}

/// An [`outcome_line`] holding a failure: the helm's words (or the form's own, carried the same way) as host text, so
/// they reach the screen and assistive technology only escaped, as an alert in the danger ink.
pub(super) fn failure_outcome(
    id: impl Into<SharedString>,
    reason: &HostText,
    cx: &App,
) -> Stateful<Div> {
    let id: SharedString = id.into();
    let sentence = HostSentence::new(ElementId::Name(id.clone())).host(reason);
    failure_sentence(id, sentence, cx)
}

/// [`failure_outcome`] for a failure that names several host values, each a part of `sentence`.
pub(super) fn failure_sentence(
    id: impl Into<SharedString>,
    sentence: HostSentence,
    cx: &App,
) -> Stateful<Div> {
    let id: SharedString = id.into();
    let sentence = sentence.with_id(ElementId::Name(id.clone()));
    outcome_line(id, Role::Alert, theme::color(theme::palette(cx).danger))
        .aria_label(sentence.accessible_name())
        .child(sentence)
}

/// One switch with its help under it and, after a refused save, its failure line under that, and the line saying why a
/// press sent nothing (`refused`, [`busy_line`]), all in one group so the help stays with its own label
/// (`.setting-group`). `on_toggle` is what a toggle does with the new value.
///
/// Every choice is guarded by [`configured::presented_switch`], not only the ones that skip a confirmation: the
/// maintainer chose one rule for all of them over a list of the consequential ones that someone has to keep current
/// (2026-12-22).
pub(super) fn group(
    switch: &Switch,
    preferences: Option<&Preferences>,
    refused: &Refused,
    on_toggle: impl Fn(bool, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let choice = switch.choice;
    let shown = switch.shown(preferences);
    let toggle = configured::presented_switch(
        choice.id(),
        choice.label(),
        choice.tooltip(),
        Some(shown),
        on_toggle,
        window,
        cx,
    )
    .focus(&switch.focus);
    // The tooltip also explains what happens to running sessions during an update.
    let toggle = if choice == Choice::AutoUpdateRemoteHosts {
        toggle.accessible_description(format!(
            "{} Sessions keep running during updates.",
            choice.help(shown)
        ))
    } else {
        toggle
    };
    let preview = choice.preview().map(|sound| {
        let label = format!("Preview {}", choice.label());
        IconButton::new(
            format!("{}-preview", choice.id()),
            Icon::Play,
            label.clone(),
            HoverHelp::tooltip(label),
            Role::Button,
        )
        .tier(Tier::Neutral)
        .square(px(24.))
        .on_click(move |_, _, cx| crate::sounds::play(sound, cx))
    });
    let description: SharedString = if choice == Choice::SoundWaiting {
        ntfy::waiting_sound_help().into()
    } else {
        choice.help(shown).into()
    };
    let row = super::card::switch_with_preview(choice.id(), toggle, description, preview, cx);
    let failure = switch.draft.refusal().map(|reason| {
        let sent = *switch.draft.value();
        let id = choice.error_id();
        let mut sentence = HostSentence::new(ElementId::Name(id.clone().into()))
            .text(choice.failure(sent))
            .host(reason);
        if matches!(choice, Choice::SkipSessionConfirmations) && !sent {
            sentence = sentence
                .text(crate::host_text::sentence_gap(reason))
                .text("Confirmations may still be off for this helm.");
        }
        host_failure_line(id, sentence, cx)
    });
    div()
        .flex()
        .flex_col()
        .gap(px(GROUP_GAP))
        .min_w_0()
        .child(row)
        .children(failure)
        .children(busy_line(refused, choice.id(), cx))
}
