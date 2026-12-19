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
//! ID or name speaks of bypassing permissions, skipping them, being dangerous
//! or YOLO runs without asking, even when its ID is `auto` or `default` (an
//! ID and a name that disagree are taken as not asking, so Guarded fails
//! closed); it answers `session/resume` and `session/load` with its modes, as
//! it answers `session/new`, so a Restart's Guarded switch and the mode a
//! supervisor restart reads the YOLO latch against are known on every path;
//! and an agent that does not know the `_meta` key ignores it, as ACP
//! requires of every `_meta` field, so the key is sent whether or not the
//! agent advertises it.
//!
//! One assumption was checked against a real `agy acp` (1.5.28) rather than
//! read from a document: a prompt sent while a turn is open ends that turn
//! as finished and starts the next, and commands the agent left running in
//! the background keep running into it
//! ([`AcpAdapter::takes_prompt_mid_turn`]). A cancel still ends them.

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
                .find(|mode| {
                    mode.id.eq_ignore_ascii_case(wanted) && !self.is_unrestricted_mode(mode)
                })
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
    /// bypass-like mode latches YOLO and `auto` does not. An `auto` named
    /// like a bypass mode is never the pick: `default` is taken in its
    /// place, and with no `default` there is no fit.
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
