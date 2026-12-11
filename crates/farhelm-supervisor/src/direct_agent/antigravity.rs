//! Layer 3: what is Antigravity's own about Antigravity (ACP), on top of the
//! general ACP driver (`super::acp`).
//!
//! Antigravity runs as `agy acp`. Its launch choices reach it through ACP
//! rather than flags (`CONTRACT/harness-antigravity.md`): the model and the
//! reasoning effort through `session/set_config_option`, Guarded through
//! `session/set_mode` to its asking mode, and Farhelm's instructions through
//! `_meta.antigravity.systemPrompt.append` on the session it opens. YOLO is
//! the one choice on its command line (`--dangerously-skip-permissions`,
//! compiled by the helm), so this adapter never switches a YOLO launch's
//! mode.
//!
//! A Guarded launch whose asking mode cannot be applied (the agent offers
//! neither `auto` nor `default`, or refuses the switch) is not left looking
//! Guarded (R-QJB3P): unless the agent already runs in a mode this adapter
//! counts as asking, the driver ends the run as a failed start before its
//! first turn, sends no prompt, and names the agent's mode in the error
//! (`super::acp`, "Configure"; `CONTRACT.md`, R-3CZP5).
//!
//! What this adapter assumes about Antigravity that this repository has no
//! vendor documentation for, so a reader knows what to re-check when a real
//! `agy acp` disagrees: its asking mode's ID is `auto` (the plan's reading of
//! Antigravity's Guarded), with `default` accepted in its place; a mode whose
//! ID or name speaks of bypassing permissions, skipping them, or YOLO runs
//! without asking; it answers `session/resume` and `session/load` with its
//! modes, as it answers `session/new`, so a Restart's Guarded switch and the
//! mode a supervisor restart reads the YOLO latch against are known on
//! every path; and an agent that does not know the `_meta` key ignores it,
//! as ACP requires of every `_meta` field, so the key is sent whether or not
//! the agent advertises it.

use farhelm_proto::direct_agent::ModeInfo;
use serde_json::{Value, json};

use super::driver::LaunchPlan;

/// The harness-specific decisions the ACP driver asks of its adapter.
pub(crate) trait AcpAdapter: Send + Sync {
    /// How this client names itself in `initialize`.
    fn client_name(&self) -> &'static str;
    /// The `_meta` sent with `session/new`, `session/load` and
    /// `session/resume`, if any.
    fn session_meta(&self, plan: &LaunchPlan) -> Option<Value>;
    /// The mode a Guarded launch switches to, among those the agent
    /// advertises, or `None` when it advertises none that fits.
    fn guarded_mode(&self, modes: &[ModeInfo]) -> Option<String>;
    /// Whether the mode with this ID is one Guarded accepts as asking
    /// before acting: what decides, when the switch to
    /// [`Self::guarded_mode`] cannot be made, whether the agent's current
    /// mode still keeps the launch Guarded.
    fn is_guarded_mode(&self, mode_id: &str) -> bool;
    /// Whether switching to this mode makes the agent run without asking,
    /// which latches observed YOLO (R-X3YRS/R-P951M).
    fn is_unrestricted_mode(&self, mode: &ModeInfo) -> bool;
    /// Whether a conversation ID the agent names can be the session's
    /// captured conversation: what a clear checks before it switches to a
    /// new conversation, since one the capture refuses would leave Restart
    /// resuming the conversation the user left (R-BWGME, R-K32D7).
    fn accepts_conversation(&self, id: &str) -> bool;
}

/// Antigravity (ACP)'s adapter.
pub(crate) struct AntigravityAcp;

/// The mode IDs Guarded accepts, most preferred first (module docs say why
/// these two).
const GUARDED_MODES: [&str; 2] = ["auto", "default"];

impl AcpAdapter for AntigravityAcp {
    fn client_name(&self) -> &'static str {
        "farhelm"
    }

    fn session_meta(&self, plan: &LaunchPlan) -> Option<Value> {
        let append = plan.system_prompt_append.as_ref()?;
        Some(json!({ "antigravity": { "systemPrompt": { "append": append } } }))
    }

    fn guarded_mode(&self, modes: &[ModeInfo]) -> Option<String> {
        GUARDED_MODES.iter().find_map(|wanted| {
            modes
                .iter()
                .find(|mode| mode.id.eq_ignore_ascii_case(wanted))
                .map(|mode| mode.id.clone())
        })
    }

    fn is_guarded_mode(&self, mode_id: &str) -> bool {
        GUARDED_MODES
            .iter()
            .any(|guarded| mode_id.eq_ignore_ascii_case(guarded))
    }

    fn is_unrestricted_mode(&self, mode: &ModeInfo) -> bool {
        let words = format!("{} {}", mode.id, mode.name).to_ascii_lowercase();
        ["yolo", "bypass", "skip", "dangerous"]
            .iter()
            .any(|word| words.contains(word))
    }

    fn accepts_conversation(&self, id: &str) -> bool {
        crate::agent_kind::accepts_reported_conversation(
            farhelm_proto::AgentKind::AntigravityAcp,
            id,
        )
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
            guarded: true,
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

    /// Why: Guarded is a safety choice; picking the wrong mode would run a
    /// Guarded launch without asking.
    ///
    /// Specified: `auto` is preferred, `default` accepted, anything else is
    /// no fit, and a current mode counts as Guarded by the same IDs; a
    /// bypass-like mode latches YOLO and `auto` does not.
    #[test]
    fn guarded_is_the_auto_mode_and_bypass_modes_latch_yolo() {
        let modes = [mode("default", "Default"), mode("auto", "Auto")];
        assert_eq!(AntigravityAcp.guarded_mode(&modes).as_deref(), Some("auto"));
        assert_eq!(
            AntigravityAcp.guarded_mode(&modes[..1]).as_deref(),
            Some("default")
        );
        assert_eq!(AntigravityAcp.guarded_mode(&[mode("plan", "Plan")]), None);
        assert!(AntigravityAcp.is_guarded_mode("Default"));
        assert!(!AntigravityAcp.is_guarded_mode("plan"));
        assert!(AntigravityAcp.is_unrestricted_mode(&mode("bypassPermissions", "Bypass")));
        assert!(!AntigravityAcp.is_unrestricted_mode(&mode("auto", "Auto")));
    }
}
