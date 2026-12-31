//! Layer 3: what is Antigravity's own about Antigravity (Farhelm), on top of the
//! general ACP driver (`super::acp`).
//!
//! [Google's ACP guide](https://antigravity.google/docs/ide/extensions/acp/)
//! documents the `mode` option and its IDs (`default`, `auto`, `accept-edits`,
//! `plan`). Use [ACP v1 configuration options](https://agentclientprotocol.com/protocol/v1/session-config-options)
//! for Guarded, model and effort. A YOLO launch skips the opening mode
//! switch (R-X38P6).
//!
//! Guarded prefers `auto`, which can approve edits and safe commands but
//! asks before irreversible actions. Where unavailable, `default` asks
//! about edits and commands, subject to [permission rules](https://antigravity.google/docs/permissions/).
//! The bypass words below are a Farhelm heuristic, an explicit exception
//! to R-K9N6P for observed YOLO and rejecting conflicting names during
//! Guarded setup (R-3CZP5). Google documents no such naming convention.
//!
//! Two existing behaviors remain per the interface audit in
//! `efforts/direct-agent-experience.md`. The driver treats steering as
//! a turn boundary (R-7SXR6). It also sends Farhelm's instructions via
//! `_meta.antigravity.systemPrompt.append` (R-C30Z4). A successful opening
//! does not confirm that the agent read those instructions.

use farhelm_proto::direct_agent::ModeInfo;
use serde_json::{Value, json};

use super::driver::LaunchPlan;
use super::transcript::{MAX_KEPT_LABEL, clamp_label, clamp_text};

/// The harness-specific decisions the ACP driver asks of its adapter.
pub(crate) trait AcpAdapter: Send + Sync {
    /// Name the agent that supplied (or refused) the replay in Restart notices.
    fn display_name(&self) -> &'static str;
    /// How this client names itself in `initialize`.
    fn client_name(&self) -> &'static str;
    /// The `_meta` sent with `session/new`, `session/load` and
    /// `session/resume`, if any.
    fn session_meta(&self, plan: &LaunchPlan) -> Option<Value>;
    /// Which select controls permissions. ACP categories are optional
    /// presentation hints and cannot identify it for Guarded.
    /// With `None`, the driver advertises no modes, refuses user mode
    /// switches and cannot start a Guarded conversation.
    fn mode_config_option_id(&self) -> Option<&'static str>;
    /// Bound a mode name for the stream without losing evidence used
    /// by [`Self::is_unrestricted_mode`]. Only the bounded name survives
    /// in a checkpoint.
    fn mode_label(&self, name: &str) -> String;
    /// The mode a Guarded launch switches to, among those the agent
    /// advertises, or `None` when it advertises none that fits. Never one
    /// [`Self::is_unrestricted_mode`] flags, whatever its ID: a mode whose
    /// ID and name disagree about asking is taken as not asking.
    fn guarded_mode(&self, modes: &[ModeInfo]) -> Option<String>;
    /// Whether the mode with this ID is one Guarded accepts as asking
    /// before acting: what decides, when the switch to
    /// [`Self::guarded_mode`] cannot be made, whether the agent's current
    /// mode still keeps the launch Guarded. Judged on the ID alone; the
    /// driver also refuses a listed mode [`Self::is_unrestricted_mode`]
    /// flags, so an ID and a name that disagree fail closed
    /// (`super::acp`, `AcpDriver::current_mode_is_guarded`).
    fn is_guarded_mode(&self, mode_id: &str) -> bool;
    /// Whether switching to this mode makes the agent run without asking,
    /// which latches observed YOLO (R-X3YRS/R-P951M).
    fn is_unrestricted_mode(&self, mode: &ModeInfo) -> bool;

    /// Only an adapter can describe a documented native mode. An
    /// unfamiliar ID still has its supplied name and an unknown risk.
    fn mode_explanation(&self, _mode: &ModeInfo, _skip: bool) -> Option<&'static str> {
        None
    }
    /// Whether a conversation ID the agent names can be the session's
    /// captured conversation: what a clear checks before it switches to a
    /// new conversation, since one the capture refuses would leave Restart
    /// resuming the conversation the user left (R-BWGME, R-K32D7).
    fn accepts_conversation(&self, id: &str) -> bool;
    /// Whether the agent takes a `session/prompt` while an earlier one is
    /// still unanswered, ending the earlier turn there rather than queueing
    /// the new prompt or refusing it.
    ///
    /// ACP version 1 leaves a prompt sent during an open turn undefined, so
    /// this is each agent's own behavior. When it answers yes, the driver
    /// sends a prompt at once while a turn is open and says so in the
    /// session's metadata, so a viewer can send each prompt at once too
    /// (`CONTRACT.md`, R-S4ME6). An agent that answers no gets prompts only
    /// between turns.
    fn takes_prompt_mid_turn(&self) -> bool;
}

/// Antigravity (Farhelm)'s adapter.
pub(crate) struct AntigravityAcp;

/// The mode IDs Guarded accepts, most preferred first (module docs say why
/// these two).
const GUARDED_MODES: [&str; 2] = ["auto", "default"];

/// Locate a bypass word without allocating a lowercase copy of each
/// name. The input can be as large as the protocol line. Every match
/// starts with an ASCII byte, hence on a UTF-8 character boundary.
fn bypass_offset(text: &str) -> Option<usize> {
    ["yolo", "bypass", "skip", "dangerous"]
        .into_iter()
        .find_map(|word| {
            text.as_bytes()
                .windows(word.len())
                .position(|part| part.eq_ignore_ascii_case(word.as_bytes()))
        })
}

impl AcpAdapter for AntigravityAcp {
    fn display_name(&self) -> &'static str {
        "Antigravity"
    }

    fn client_name(&self) -> &'static str {
        "farhelm"
    }

    fn session_meta(&self, plan: &LaunchPlan) -> Option<Value> {
        let append = plan.system_prompt_append.as_ref()?;
        Some(json!({ "antigravity": { "systemPrompt": { "append": append } } }))
    }

    fn mode_config_option_id(&self) -> Option<&'static str> {
        Some("mode")
    }

    fn mode_label(&self, name: &str) -> String {
        let label = clamp_label(name);
        if label.len() < name.len()
            && bypass_offset(&label).is_none()
            && let Some(offset) = bypass_offset(name)
        {
            // Keep context on both sides of the word. Prefix trimming
            // alone could turn an explicitly conflicting name into one
            // Guarded accepts, including after a supervisor restart.
            let start = name.floor_char_boundary(offset.saturating_sub(MAX_KEPT_LABEL / 2));
            let marker = "… ";
            let excerpt = clamp_text(&name[start..], MAX_KEPT_LABEL - marker.len());
            return format!("{marker}{excerpt}");
        }
        label
    }

    fn guarded_mode(&self, modes: &[ModeInfo]) -> Option<String> {
        GUARDED_MODES.iter().find_map(|wanted| {
            modes
                .iter()
                .find(|mode| mode.id == *wanted && !self.is_unrestricted_mode(mode))
                .map(|mode| mode.id.clone())
        })
    }

    fn is_guarded_mode(&self, mode_id: &str) -> bool {
        GUARDED_MODES.contains(&mode_id)
    }

    fn is_unrestricted_mode(&self, mode: &ModeInfo) -> bool {
        bypass_offset(&mode.id).is_some() || bypass_offset(&mode.name).is_some()
    }

    fn mode_explanation(&self, mode: &ModeInfo, skip: bool) -> Option<&'static str> {
        if self.is_unrestricted_mode(mode) {
            return None;
        }
        Some(match (mode.id.as_str(), skip) {
            ("default", false) => "Your permission rules still apply.",
            ("default", true) => "Use the default mode.",
            ("auto", false) => {
                "Allow edits and safe commands automatically. Your permission rules still apply."
            }
            ("auto", true) => "Allow edits and safe commands automatically.",
            ("accept-edits", _) => "Allow workspace edits without asking.",
            ("plan", _) => "Access limits are unconfirmed.",
            _ => return None,
        })
    }

    fn accepts_conversation(&self, id: &str) -> bool {
        crate::agent_kind::accepts_reported_conversation(
            farhelm_proto::AgentKind::AntigravityAcp,
            id,
        )
    }

    /// Yes, for every version Farhelm supports (R-J5SR4;
    /// `CONTRACT/harness-antigravity.md`, R-7SXR6). Observed on
    /// `agy acp` 1.5.28: a `session/prompt` sent while another is held open
    /// (by a background command, or while the agent still generates) makes
    /// it answer the open one `end_turn` at once and carry on under the new
    /// one, and the commands it left running keep running into the new turn.
    /// Releases before 1.5 queued the prompt instead, and are long outside
    /// the support window, so there is no version check.
    fn takes_prompt_mid_turn(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mode(id: &str, name: &str) -> ModeInfo {
        ModeInfo {
            id: id.into(),
            name: name.into(),
            description: None,
        }
    }

    fn plan(append: Option<&str>) -> LaunchPlan {
        LaunchPlan {
            cwd: "/work".into(),
            conversation: None,
            model: None,
            effort: None,
            exact_config_overrides: false,
            guarded_reviewer: None,
            guarded: true,
            synthetic_prompt: false,
            initial_prompt: None,
            system_prompt_append: append.map(str::to_string),
            restart: false,
        }
    }

    /// Why: `FARHELM_AGENT_INSTRUCTIONS=off` must keep the instructions out
    /// of the agent entirely (R-035YF/R-2353K); the launch plan carries no
    /// text then, and the adapter must send no `_meta` at all rather than an
    /// empty append.
    ///
    /// Specified: with text, `_meta.antigravity.systemPrompt.append` carries
    /// it verbatim; without, there is no `_meta`.
    #[test]
    fn instructions_ride_in_meta_only_when_on() {
        let meta = AntigravityAcp
            .session_meta(&plan(Some("farhelm: pointer")))
            .expect("meta when instructions are on");
        assert_eq!(
            meta["antigravity"]["systemPrompt"]["append"],
            "farhelm: pointer"
        );
        assert_eq!(AntigravityAcp.session_meta(&plan(None)), None);
    }

    /// Guarded and the YOLO latch see only the name that fits the
    /// stream. A bypass word beyond the prefix must still disqualify
    /// an asking ID. Multi-byte text straddles the excerpt boundary.
    #[test]
    fn a_long_mode_name_keeps_the_bypass_word() {
        let padding = "あ".repeat(MAX_KEPT_LABEL);
        let name = format!("{padding} ByPaSs permissions {padding}");
        assert!(!clamp_label(&name).contains("ByPaSs"));
        let kept = AntigravityAcp.mode_label(&name);
        assert!(kept.len() <= MAX_KEPT_LABEL);
        assert!(kept.contains("ByPaSs permissions"));
        assert_eq!(AntigravityAcp.guarded_mode(&[mode("auto", &kept)]), None);
    }

    /// A label can disqualify an asking mode, but cannot make another
    /// ID safe for Guarded. Use the exact IDs for both choosing and
    /// checking the current mode, preferring `auto` over `default`.
    #[test]
    fn guarded_is_the_auto_mode_and_bypass_modes_latch_yolo() {
        let modes = [mode("default", "Default"), mode("auto", "Auto")];
        assert_eq!(AntigravityAcp.guarded_mode(&modes).as_deref(), Some("auto"));
        assert_eq!(
            AntigravityAcp.guarded_mode(&modes[..1]).as_deref(),
            Some("default")
        );
        assert_eq!(AntigravityAcp.mode_config_option_id(), Some("mode"));
        for id in ["Auto", "Default", "plan", "accept-edits"] {
            assert!(!AntigravityAcp.is_guarded_mode(id));
            assert_eq!(AntigravityAcp.guarded_mode(&[mode(id, "Auto")]), None);
        }
        assert!(AntigravityAcp.is_guarded_mode("auto"));
        assert!(AntigravityAcp.is_guarded_mode("default"));
        for word in ["YOLO", "ByPass", "Skip", "DANGEROUS"] {
            assert!(AntigravityAcp.is_unrestricted_mode(&mode(word, "Other")));
            assert!(AntigravityAcp.is_unrestricted_mode(&mode("other", word)));
        }
        assert!(!AntigravityAcp.is_unrestricted_mode(&mode("auto", "Auto")));
        let conflicting = mode("auto", "Bypass permissions");
        assert!(AntigravityAcp.is_unrestricted_mode(&conflicting));
        assert_eq!(
            AntigravityAcp
                .guarded_mode(&[conflicting.clone(), mode("default", "Default")])
                .as_deref(),
            Some("default")
        );
        assert_eq!(AntigravityAcp.guarded_mode(&[conflicting]), None);
    }
}
