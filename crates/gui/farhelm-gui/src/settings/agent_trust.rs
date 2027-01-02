//! Trust switches govern installed and persistent hosts. Codex (Farhelm) links to terminal Codex's switch so
//! the two pages never hold separate drafts for the same choice. Disposable session hosts grant supported trust
//! during launch composition. Agents with a discovery hint have a separate switch that restores or dismisses it.
//!
//! `CONTRACT/launch-agent-options.md` (workspace trust and its hints). Ported from the old app's `ClaudeTrustSettings`
//! (`claude_trust.rs`) and `WorkspaceTrustSettings` (`workspace_trust.rs`) at reference commit `24bc0580`, with their
//! labels, help, Claude's caution box and their failure lines. Here's the TLDR of how the section talks to the helm:
//!
//! - **The trust switches are helm configuration, not preferences.** Each lives behind its own route
//!   (`/api/checkout-claude-trust` for Claude, the route the old app used, and `/api/checkout-agent-trust/<agent>` for
//!   the others), which the helm does not push. Each page reads its own choice when it is first shown in an
//!   opening of the dialog (the pattern the migration's orchestrator settled for reads that are not pushed), and a
//!   reply reaches only the opening it was sent for, since it holds that dialog weakly. A switch whose read has not
//!   answered, or failed, is unavailable rather than shown off: R-FPC4P, a failed settings read never counts as an
//!   off switch.
//! - **A trust save goes through the operation store** under [`crate::operations::OpKey::preferences`], the preference
//!   row's key, although trust is helm configuration, not a preference: the store admits one request per key, and
//!   helm configuration has no key of its own. Sharing the key means a trust save is refused while any other Settings
//!   save is in flight (and the other way round), as the module docs of [`super`] describe for the switches. This
//!   area accepted that on 2026-11-14, under its goal's instruction not to request a key for helm configuration
//!   before it is needed: the embedded helm answers these saves in milliseconds, so they rarely meet. While it is in
//!   flight the switch shows the value being saved; a done save becomes the value the section
//!   holds (the helm acknowledged it), and a refusal shows the value read before with the helm's reason under the
//!   switch. Nothing is retried or read back.
//! - **The hint switches are preferences.** Whether a hint was dismissed is a field of the pushed preference row, which
//!   the hint band reads too. The dialog builds an ordinary Settings switch ([`super::choices::Choice`]) for each
//!   hint and this block places it below the agent's trust switch.
//!   The trust routes also answer with the dismissal; the section ignores it and reads the store, which stays current.
//! - **The session view's trust hint band reads its per-agent facts here too**: which agent a session's trust question
//!   belongs to ([`TrustAgent::asking`]) and the band's words ([`TrustAgent::band_words`]).

use farhelm_helm_client::{ApiPath, PathError};
use farhelm_proto::{LaunchHarness, SessionInfo};
use gpui::{
    AnyElement, App, Div, FocusHandle, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, Styled as _, Window, div, px,
};

use super::choices::{self, Choice};
use super::configured::{self, Configured};
use super::{Refused, card};
use crate::host_text::HostText;
use crate::operations::Command;
use crate::theme::{self, metrics};

/// `.checkout-claude-trust`'s gap between its rows.
const BLOCK_GAP: f32 = 8.;
/// `.claude-trust-caution`: its padding, 12-pixel words at `line-height: 1.5`, and its paragraphs 8 pixels apart.
const CAUTION_PAD: f32 = 12.;
const CAUTION_LINE_HEIGHT: f32 = 18.;
const CAUTION_GAP: f32 = 8.;

pub(super) const CAUTION_ID: &str = "settings-claude-trust-caution";
pub(super) const CAUTION_TITLE: &str = "How this works, and why it's off by default";
const CLAUDE_TRUST_RISK: &str = "Just like answering Yes yourself, this lets the repository's Claude hooks and commands run. For a \
     folder you pick, that trust entry stays after the session ends. For a new managed checkout, Farhelm \
     tries to remove the entry when the checkout moves to trash.";
const FLAG_TRUST_RISK: &str = "This lets the repository's hooks, settings, and commands run just as if you approved them yourself. \
     That's why it's off by default.";
/// The ordinary trust rules (R-ZASES). Claude's page also covers an agent
/// that requires current consent on every start, so it names both separately.
const TRUST_LAUNCHES: &str = "The switch applies to agent launches, not Command launches, on local hosts, SSH hosts, and sandboxes you created \
     with Add host. That includes New session, Clone, Restart with, Replace with, Replace as guarded \
     instead, and sessions an agent asks to start. An agent whose requests are approved automatically can choose \
     any folder, and this switch applies there without asking you. A session in its own sandbox or container trusts \
     its folder automatically, even with this switch off. Plain Restart and a Replace in the app that reuses the saved command \
     keep the session's saved trust choice.";
pub(super) const CAUTION: [&str; 3] = [
    "Terminal Claude Code has no supported way to pass folder trust at launch, so Farhelm edits Claude's settings file \
     directly (usually ~/.claude.json on the host), updating only that folder's trust entry. That file also \
     holds your sign-in and per-folder state. If a wrapper points Claude at a different file, Claude may \
     still ask.",
    "Because this edits Claude's own file, a Claude session exiting at the exact same moment can occasionally \
     overwrite Farhelm's edit or lose its own update. Future Claude updates could also change the file format \
     or locking without warning, breaking this or colliding with Claude's writes. Treat this as best effort — \
     Farhelm can't guarantee it will stay safe across Claude versions.",
    CLAUDE_TRUST_RISK,
];

/// An agent with a workspace trust switch: the GUI's per-agent trust vocabulary. Everything the section and the
/// session view's trust hint band do differently per agent, which agent a session's trust question belongs to
/// included, is an exhaustive method here, so a new trust agent needs a decision at each one (AGENTS.md, "Code rules";
/// the per-harness map in `crates/farhelm-supervisor/src/agent_kind/mod.rs` names this enum).
///
/// The discriminants are each agent's place in [`TrustAgent::ALL`], where the dialog keeps its state.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TrustAgent {
    Claude = 0,
    Codex = 1,
    Muse = 2,
    Pi = 3,
    Antigravity = 4,
    Grok = 5,
}

impl TrustAgent {
    /// Every trust agent, in the order the dialog stores their switches.
    pub(super) const ALL: [TrustAgent; 6] = [
        TrustAgent::Claude,
        TrustAgent::Codex,
        TrustAgent::Muse,
        TrustAgent::Pi,
        TrustAgent::Antigravity,
        TrustAgent::Grok,
    ];

    /// Its place in [`TrustAgent::ALL`], where the dialog keeps its state.
    pub(super) fn index(self) -> usize {
        self as usize
    }

    /// A trust card is identified by the same agent mark as its session rows.
    pub(super) const fn harness(self) -> LaunchHarness {
        match self {
            Self::Claude => LaunchHarness::Claude,
            Self::Codex => LaunchHarness::Codex,
            Self::Muse => LaunchHarness::Muse,
            Self::Pi => LaunchHarness::Pi,
            Self::Antigravity => LaunchHarness::Antigravity,
            Self::Grok => LaunchHarness::GrokBuild,
        }
    }

    /// Which Settings page owns each trust switch. Codex (Farhelm) shares terminal Codex's switch (R-8WHZV)
    /// so mapping both here would also give the direct launch a terminal hint in [`Self::asking`].
    #[warn(clippy::wildcard_enum_match_arm)]
    pub(super) const fn for_harness(harness: LaunchHarness) -> Option<Self> {
        match harness {
            LaunchHarness::Claude => Some(Self::Claude),
            LaunchHarness::Codex => Some(Self::Codex),
            LaunchHarness::Muse => Some(Self::Muse),
            LaunchHarness::Pi => Some(Self::Pi),
            LaunchHarness::Antigravity => Some(Self::Antigravity),
            LaunchHarness::GrokBuild => Some(Self::Grok),
            LaunchHarness::AntigravityAcp
            | LaunchHarness::ClaudeDirect
            | LaunchHarness::CodexDirect
            | LaunchHarness::Cursor
            | LaunchHarness::Goose
            | LaunchHarness::Omp
            | LaunchHarness::OpenCode
            | LaunchHarness::Grok
            | LaunchHarness::Bash
            | LaunchHarness::Zsh
            | LaunchHarness::Custom => None,
        }
    }

    /// Describe what the page's trust switch approves. Pi approves project resources at launch.
    pub(super) const fn page_description(self) -> &'static str {
        match self {
            Self::Pi => "Approving project settings and extensions",
            Self::Codex => "Folder trust for terminal Codex and Codex (Farhelm)",
            Self::Claude => "Claude (Farhelm) access and folder trust for both Claude agents",
            Self::Muse | Self::Antigravity | Self::Grok => {
                "Answering the agent's folder-trust questions"
            }
        }
    }

    /// The agent's name in the failure lines.
    fn name(self) -> &'static str {
        match self {
            TrustAgent::Claude => "Claude",
            TrustAgent::Codex => "Codex",
            TrustAgent::Muse => "Muse",
            TrustAgent::Pi => "Pi",
            TrustAgent::Antigravity => "Antigravity",
            TrustAgent::Grok => "Grok",
        }
    }

    /// The trust route: Claude's own, which the old app used, or the shared one with the agent's word. Both answer
    /// `{enabled, hint_dismissed}` and take `{enabled}`.
    fn path(self) -> Result<ApiPath, PathError> {
        match self {
            TrustAgent::Claude => ApiPath::api(&["checkout-claude-trust"]),
            TrustAgent::Codex => ApiPath::api(&["checkout-agent-trust", "codex"]),
            TrustAgent::Muse => ApiPath::api(&["checkout-agent-trust", "muse"]),
            TrustAgent::Pi => ApiPath::api(&["checkout-agent-trust", "pi"]),
            TrustAgent::Antigravity => ApiPath::api(&["checkout-agent-trust", "antigravity"]),
            TrustAgent::Grok => ApiPath::api(&["checkout-agent-trust", "grok-build"]),
        }
    }

    /// The trust switch's element id, which tests and the test bridge find it by.
    pub(super) fn id(self) -> &'static str {
        match self {
            TrustAgent::Claude => "settings-claude-trust",
            TrustAgent::Codex => "settings-codex-trust",
            TrustAgent::Muse => "settings-muse-trust",
            TrustAgent::Pi => "settings-pi-trust",
            TrustAgent::Antigravity => "settings-antigravity-trust",
            TrustAgent::Grok => "settings-grok-trust",
        }
    }

    /// The trust failure line's element id: the switch's, with `-error`.
    pub(super) fn error_id(self) -> &'static str {
        match self {
            TrustAgent::Claude => "settings-claude-trust-error",
            TrustAgent::Codex => "settings-codex-trust-error",
            TrustAgent::Muse => "settings-muse-trust-error",
            TrustAgent::Pi => "settings-pi-trust-error",
            TrustAgent::Antigravity => "settings-antigravity-trust-error",
            TrustAgent::Grok => "settings-grok-trust-error",
        }
    }

    /// The switch's words, which name each agent's own mechanism rather than claiming every agent asks the same
    /// question (the old `choice_label`).
    pub(super) fn label(self) -> &'static str {
        match self {
            TrustAgent::Claude => "Answer Claude's \"trust this folder?\"",
            TrustAgent::Codex => "Trust folders automatically in Codex",
            TrustAgent::Muse => "Answer Muse's workspace-trust question",
            TrustAgent::Pi => "Approve Pi project resources",
            TrustAgent::Antigravity => "Skip Antigravity's workspace trust question",
            TrustAgent::Grok => "Trust folders automatically in Grok",
        }
    }

    /// The switch's hover help, the old row's `data-tooltip`: Claude's own, and for the others their help's first part.
    pub(super) fn tooltip(self) -> &'static str {
        match self {
            TrustAgent::Claude => {
                "Mark the folder trusted in terminal Claude’s settings and let Claude (Farhelm) run project hooks, commands and servers without asking."
            }
            TrustAgent::Codex
            | TrustAgent::Muse
            | TrustAgent::Pi
            | TrustAgent::Antigravity
            | TrustAgent::Grok => self.mechanism(),
        }
    }

    /// Keep the saved-command exception scoped to terminal Claude in both
    /// the visible help and the description read with the switch.
    fn launch_scope(self) -> &'static str {
        match self {
            Self::Claude => {
                static TERMINAL: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
                    format!("These rules cover terminal Claude Code only. {TRUST_LAUNCHES}")
                });
                &TERMINAL
            }
            Self::Codex | Self::Muse | Self::Pi | Self::Antigravity | Self::Grok => TRUST_LAUNCHES,
        }
    }

    /// Keep what the switch covers and its warning with the focused switch, so a screen-reader user hears both before
    /// pressing it. The longer paragraphs also remain readable on the page.
    pub(super) fn switch_description(self) -> String {
        let risk = if self.has_caution() {
            CLAUDE_TRUST_RISK
        } else {
            FLAG_TRUST_RISK
        };
        [
            Some(self.tooltip()),
            Some(self.launch_scope()),
            Some(risk),
            self.caveat(),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ")
    }

    /// What Farhelm does for eligible launches, the old `help` for the flag-based agents and the old help
    /// paragraph for Claude.
    fn mechanism(self) -> &'static str {
        match self {
            TrustAgent::Claude => {
                "Before starting terminal Claude Code, Farhelm marks the session's folder (including a new managed checkout) \
                 as trusted in Claude's settings file. It skips your home folder and its parent folders, including /, \
                 because trusting them would trust everything inside them, so Claude may still ask there."
            }
            TrustAgent::Codex => {
                "When this is on, Farhelm tells terminal Codex to trust the folder through a temporary profile \
                 and Codex (Farhelm) through a launch option. Farhelm leaves your config.toml alone."
            }
            TrustAgent::Muse => {
                "Farhelm passes Muse a per-launch trust option. Muse keeps its saved configuration."
            }
            TrustAgent::Pi => {
                "Farhelm passes Pi a launch option to approve project settings and extensions. Pi keeps its saved configuration."
            }
            TrustAgent::Antigravity => {
                "Farhelm passes Antigravity a per-launch --settings option. Its saved configuration stays as it is."
            }
            TrustAgent::Grok => {
                "Farhelm passes Grok its --trust option at launch. Grok then trusts the folder, or the whole git repository it belongs to, and remembers that choice."
            }
        }
    }

    /// The paragraphs under the switch: the agent's mechanism, then which launches the switch covers, which stands
    /// alone so that it is not lost at the end of the mechanism. Claude's risks are in the caution box; the others'
    /// follow here (R-C8CGS: the help explains that the repository's hooks, settings and commands may run as if the
    /// user had approved them).
    pub(super) fn help(self) -> Vec<&'static str> {
        let mut paragraphs = vec![self.mechanism(), self.launch_scope()];
        if !self.has_caution() {
            paragraphs.push(FLAG_TRUST_RISK);
        }
        paragraphs.extend(self.caveat());
        paragraphs
    }

    /// A trust choice can have effects even when Farhelm makes no persistent edit. Codex can save trust
    /// itself, Antigravity's launch option replaces its saved list for that session, and Grok saves every folder
    /// it is told to trust, so turning the switch off doesn't take back what earlier sessions trusted (R-NGR7Y).
    fn caveat(self) -> Option<&'static str> {
        match self {
            TrustAgent::Antigravity => Some(
                "For sessions started with this on, Farhelm's --settings option overrides Antigravity's saved list of \
                 trusted folders for that session. If you pass your own --settings flag in Custom permission flags, \
                 Farhelm tries to detect it and leaves yours alone.",
            ),
            TrustAgent::Codex => Some(crate::harness::CODEX_TRUST_WARNING),
            TrustAgent::Claude => Some(
                "Claude (Farhelm) can't ask about folder trust, so it requires this switch on every start, even for folders Claude already trusts. That includes Restart, Replace, and sessions an agent asks to start. An agent whose requests are approved automatically can choose any folder without asking you. Claude (Farhelm) runs only on local and SSH hosts, outside sandboxes and containers. Farhelm leaves Claude's settings file alone for these sessions. Project hooks, commands, and servers may run without asking.",
            ),
            TrustAgent::Grok => Some(
                "Once trusted this way, a folder or git repository stays trusted in Grok after the session ends and \
                 when you run Grok outside Farhelm, even if you turn this switch off later. To remove trust, run \
                 /hooks-untrust in Grok. For a new managed checkout, Farhelm tries to remove that trust when the \
                 checkout moves to the trash.",
            ),
            TrustAgent::Muse | TrustAgent::Pi => None,
        }
    }

    /// Whether the block carries the caution box under its help: only Claude's, whose trust is an edit of Claude's own
    /// settings file, with the risks that brings (R-RBSN0: "The caution explains ..."). The others pass an
    /// answer with the launch (a command-line option or a temporary profile) and state the risks under the switch.
    /// That includes Grok, which saves the answer itself: its caveat says so. Farhelm's only edit of Grok's file takes
    /// out an archived checkout's entry, under Grok's own lock (R-7WKQ4).
    pub(super) fn has_caution(self) -> bool {
        match self {
            TrustAgent::Claude => true,
            TrustAgent::Codex
            | TrustAgent::Muse
            | TrustAgent::Pi
            | TrustAgent::Antigravity
            | TrustAgent::Grok => false,
        }
    }

    /// The switch that shows or hides the agent's discovery hint; Pi has no hint (R-0KRD4: "Pi has a trust switch
    /// but no hint band").
    pub(super) fn hint(self) -> Option<Choice> {
        match self {
            TrustAgent::Claude => Some(Choice::ShowClaudeTrustHint),
            TrustAgent::Codex => Some(Choice::ShowCodexTrustHint),
            TrustAgent::Muse => Some(Choice::ShowMuseTrustHint),
            TrustAgent::Antigravity => Some(Choice::ShowAntigravityTrustHint),
            TrustAgent::Grok => Some(Choice::ShowGrokTrustHint),
            TrustAgent::Pi => None,
        }
    }

    /// The agent whose current question can be answered by a Farhelm trust setting, for the terminal hint.
    ///
    /// Claude's reader supplies its own flag. The band points at a setting that applies only to structured Claude
    /// launches, including launches into new managed checkouts.
    ///
    /// Codex, Muse, Antigravity and Grok share the neutral question flag. The structured launch names the setting they use.
    /// Pi's project approval has no recognized question.
    pub(crate) fn asking(info: &SessionInfo) -> Option<TrustAgent> {
        let agent = info
            .launch
            .agent_selection()
            .and_then(|selection| Self::for_harness(selection.harness));
        if info.claude_trust_prompt && agent == Some(Self::Claude) {
            return Some(TrustAgent::Claude);
        }
        if !info.workspace_trust_prompt {
            return None;
        }
        let agent = agent?;
        match agent {
            Self::Codex | Self::Muse | Self::Antigravity | Self::Grok => Some(agent),
            // Claude uses its own flag above. Pi offers a switch without a hint.
            Self::Claude | Self::Pi => None,
        }
    }

    /// The trust hint band's words for the agent, `None` for an agent without a hint (Pi). Claude's are the old
    /// `ClaudeTrustBand`'s (`claude_trust.rs`), which point at the caveats of editing Claude's own file; Codex's and
    /// Muse's are the old `AgentTrustBand`'s (`workspace_trust.rs`), both at reference commit `24bc0580`. Muse's
    /// mechanism is still a command-line flag. Codex's answer moved into the per-session profile Farhelm passes it with
    /// `--profile` once Codex deprecated the `-c` override that carried it, so its band no longer says flag.
    pub(crate) fn band_words(self) -> Option<BandWords> {
        // Muse's explanation after its lead.
        const FLAG: &str = "Farhelm can answer it with a launch flag. It's off by default \
                            because that trusts the repository's hooks, settings, and commands.";
        match self {
            TrustAgent::Claude => Some(BandWords {
                lead: "Claude asks this for every new folder. ",
                rest: "Farhelm can answer it for you, but it's off by default: there's no supported way to do it, \
                       so Farhelm would have to edit Claude's own settings file, which comes with caveats.",
                settings: "Settings and caveats",
                settings_help: "Open Claude's folder-trust setting and its caveats",
                dismiss_help: "Hide this note in all sessions. You can turn it back on in Settings.",
            }),
            TrustAgent::Codex => Some(BandWords {
                lead: "Codex asks about trust for this folder. ",
                rest: "Farhelm can answer it in Codex's per-session settings. It's off by default \
                       because that trusts the repository's hooks, settings, and commands.",
                settings: "Settings",
                settings_help: "Open Settings at the Codex folder-trust switch",
                dismiss_help: "Hide this Codex note in all sessions. You can turn it back on in Settings.",
            }),
            TrustAgent::Muse => Some(BandWords {
                lead: "Muse asks about trust for this folder. ",
                rest: FLAG,
                settings: "Settings",
                settings_help: "Open Settings at the Muse workspace-trust switch",
                dismiss_help: "Hide this Muse note in all sessions. You can turn it back on in Settings.",
            }),
            TrustAgent::Antigravity => Some(BandWords {
                lead: "Antigravity asks whether to trust this folder. ",
                rest: "Farhelm can skip this question when starting sessions. It's off by default \
                       because that trusts the repository's hooks, settings, and commands.",
                settings: "Settings",
                settings_help: "Open Settings at the Antigravity workspace trust switch",
                dismiss_help: "Hide this Antigravity note in all sessions. You can turn it back on in Settings.",
            }),
            TrustAgent::Grok => Some(BandWords {
                lead: "Grok asks whether to trust this folder. ",
                rest: "Farhelm can pass Grok's --trust option at launch. It's off by default because that trusts the \
                       repository's hooks, settings, and commands, and Grok keeps trusting the folder (or its whole \
                       git repository) outside Farhelm too.",
                settings: "Settings",
                settings_help: "Open Settings at the Grok Build 2.x folder-trust switch",
                dismiss_help: "Hide this Grok note in all sessions. You can turn it back on in Settings.",
            }),
            TrustAgent::Pi => None,
        }
    }

    /// `PUT` of the trust route with `{enabled}`.
    pub(super) fn command(self, enabled: bool) -> Result<Command, PathError> {
        configured::enabled_command(self.path(), enabled)
    }

    /// Read the trust route; `on_read` gets whether the agent's trust is on, or why the helm did not say
    /// ([`configured::read_enabled`]). The caller is the dialog's own update, or the trust hint band's
    /// (`crate::session_pane::trust_band`), and `on_read` updates that view, which [`super::choices::read_route`]'s
    /// contract makes safe.
    pub(crate) fn read(
        self,
        cx: &mut App,
        on_read: impl FnOnce(Result<bool, HostText>, &mut App) + 'static,
    ) {
        configured::read_enabled(self.path(), cx, on_read);
    }
}

/// What the trust hint band says for one agent ([`TrustAgent::band_words`]): the explanation's bold lead and the rest
/// of it, the Settings button's label and hover help, and Don't show again's hover help. The ×, its help and the
/// failure line say the same for every agent, so they stay with the band.
pub(crate) struct BandWords {
    pub(crate) lead: &'static str,
    pub(crate) rest: &'static str,
    pub(crate) settings: &'static str,
    pub(crate) settings_help: &'static str,
    pub(crate) dismiss_help: &'static str,
}

/// One agent's trust switch in the open dialog.
pub(super) struct Trust {
    pub(super) agent: TrustAgent,
    pub(super) state: Configured,
    /// The switch's focus handle, which the dialog keeps so the trust hint's entry point can put focus on it.
    pub(super) focus: FocusHandle,
    /// Loading and navigating back to the page can overlap. Remember that its read is already in flight.
    pub(super) read_started: bool,
}

/// One agent's block: its trust switch, its help (and Claude's caution box), its hint switch, and the failure lines,
/// with the trust switch's line saying why a press sent nothing (`refused`, [`choices::busy_line`]) last. `on_toggle`
/// saves the choice the presented trust switch offered. The dialog supplies the separate hint preference where
/// the agent has one.
pub(super) fn block(
    trust: &Trust,
    refused: &Refused,
    on_toggle: impl Fn(bool, &mut Window, &mut App) + 'static,
    hint: Option<AnyElement>,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let agent = trust.agent;
    let switch = trust
        .state
        .consent_switch(
            agent.id(),
            agent.label(),
            agent.tooltip(),
            on_toggle,
            window,
            cx,
        )
        .accessible_description(agent.switch_description())
        .focus(&trust.focus);
    let failure = configured::failure(
        agent.error_id(),
        format!("Could not load or save {} trust settings: ", agent.name()),
        &trust.state,
        cx,
    );
    let trust_row = div()
        .flex()
        .flex_col()
        .gap(px(BLOCK_GAP))
        .min_w_0()
        .child(card::consent_heading(agent.harness(), switch, cx))
        .children(agent.help().into_iter().enumerate().map(|(index, text)| {
            card::consent_help(format!("{}-help-{index}", agent.id()), text, cx)
        }))
        .children(failure)
        .children(choices::busy_line(refused, agent.id(), cx))
        .children(agent.has_caution().then(|| caution(cx)));
    card::rows(
        std::iter::once(trust_row.into_any_element()).chain(hint),
        cx,
    )
}

/// Claude's caution box (`.claude-trust-caution`): why the switch is off by default, in the amber of a warning, with
/// the 3-pixel amber rule down its left edge.
fn caution(cx: &App) -> impl IntoElement {
    let palette = theme::palette(cx);
    let paragraph = |(index, text)| {
        card::consent_help(format!("settings-claude-trust-caution-{index}"), text, cx)
            .line_height(px(CAUTION_LINE_HEIGHT))
            .text_color(theme::color(palette.warn_bright))
    };
    div()
        .id(CAUTION_ID)
        .flex()
        .my(px(4.))
        .border_t_1()
        .border_r_1()
        .border_b_1()
        .border_color(theme::color(palette.warn_border))
        .bg(theme::color(palette.warn_bg_dim))
        .child(div().w(px(3.)).flex_none().bg(theme::color(palette.warn)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .p(px(CAUTION_PAD))
                .flex()
                .flex_col()
                .gap(px(CAUTION_GAP))
                .text_size(metrics::TEXT_SM)
                .line_height(px(CAUTION_LINE_HEIGHT))
                .text_color(theme::color(palette.warn_bright))
                .child(div().font_weight(FontWeight::BOLD).child(CAUTION_TITLE))
                .children(CAUTION.into_iter().enumerate().map(paragraph)),
        )
}
