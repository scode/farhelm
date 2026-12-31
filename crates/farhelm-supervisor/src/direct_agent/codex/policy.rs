//! What a Codex connection can do on behalf of this launch. Check the gateway before
//! authenticated work, the configuration before opening a thread, and the effective
//! settings before handing anything to it. A successful request alone proves none
//! of the settings took effect.
//!
//! Keep the configuration, gateway errors and account details out of diagnostics and
//! driver state. The provider ID binds later replies to the gateway check.

use farhelm_proto::GuardedReviewer;
use serde_json::Value;

use crate::direct_agent::driver::LaunchPlan;

/// A non-gateway provider still has to answer the explicit gateway check. Without
/// that answer a client can't tell whether the server supports the opt-in at all.
/// Never quote an error, which can include sign-in details.
pub(super) fn gateway(result: &Value) -> Result<&str, String> {
    let ready = match result["required"].as_bool() {
        Some(true) => result["status"] == "succeeded",
        Some(false) => result.get("status") == Some(&Value::Null),
        None => false,
    };
    if !ready || result.get("error") != Some(&Value::Null) {
        return Err(
            "Codex could not confirm gateway access. Check your Codex sign-in on this host.".into(),
        );
    }
    result["providerId"]
        .as_str()
        .filter(|id| !id.trim().is_empty() && id.len() <= 128 && !id.contains(char::is_control))
        .ok_or_else(|| {
            "Codex did not identify its gateway provider. Check the host's Codex settings.".into()
        })
}

/// Managed permission profiles can supersede the sandbox we ask for. The stable
/// opening reply's legacy projection can't establish what such a profile grants.
/// Even an empty allowlist is different from no managed profile policy.
pub(super) fn requirements(result: &Value, plan: &LaunchPlan) -> Result<(), String> {
    if !plan.guarded {
        return Ok(());
    }
    match result.get("requirements") {
        Some(Value::Null) => Ok(()),
        Some(policy)
            if policy.get("allowedPermissionProfiles") == Some(&Value::Null)
                && policy.get("defaultPermissions") == Some(&Value::Null) =>
        {
            Ok(())
        }
        _ => Err(
            "Farhelm couldn't tell whether a managed Codex permission profile overrides Guarded. \
             Check this host's Codex policy before using Guarded."
                .into(),
        ),
    }
}

/// Bind the request to the provider checked on this connection. An explicit
/// null selects Codex's default. A missing field doesn't confirm a selection.
/// A failed read also leaves Guarded unable to rule out a named profile.
pub(super) fn configure(
    result: &Value,
    plan: &LaunchPlan,
    params: &mut Value,
    provider: &str,
) -> Result<(), String> {
    let config = &result["config"];
    let selected = match config.get("model_provider") {
        Some(Value::Null) => Some("openai"),
        Some(value) => value.as_str(),
        None => None,
    };
    if selected != Some(provider) {
        return Err(
            "Codex did not confirm the same provider for this folder and the gateway check. \
                    Check the host's Codex provider settings."
                .into(),
        );
    }

    if plan.guarded {
        if plan.guarded_reviewer == Some(GuardedReviewer::User) {
            return Err(
                "Human review is unavailable for Codex (Farhelm). Choose automatic review.".into(),
            );
        }
        // Opening a writable thread may enable a previously disabled project layer.
        // Its permission profile would be invisible in the effective config above.
        if !config["default_permissions"].is_null()
            || !result["layers"].as_array().is_some_and(|layers| {
                layers
                    .iter()
                    .all(|layer| match layer["name"]["type"].as_str() {
                        Some("project") => {
                            layer["config"].is_object()
                                && layer["config"]["default_permissions"].is_null()
                        }
                        Some(_) => true,
                        None => false,
                    })
            })
        {
            return Err(
                "Farhelm could not rule out a named Codex permission profile for Guarded. \
                        Check default_permissions on this host and in the project."
                    .into(),
            );
        }
        params["approvalPolicy"] = "on-request".into();
        params["approvalsReviewer"] = "auto_review".into();
        params["sandbox"] = "workspace-write".into();
    } else {
        if plan.guarded_reviewer.is_some() {
            return Err("A Codex reviewer can only be selected with Guarded permissions.".into());
        }
        params["approvalPolicy"] = "never".into();
        params["sandbox"] = "danger-full-access".into();
    }
    params["modelProvider"] = provider.into();
    Ok(())
}

/// Codex takes a replacement, so only append to the effective value read for this
/// opening. A disabled project layer could become effective as Codex records
/// trust at thread start. Unless an explicit untrusted choice holds for this folder,
/// leave the whole parameter out then. Never copy text from a disabled layer.
pub(super) fn instructions(result: &Value, plan: &LaunchPlan) -> Option<String> {
    let append = plan.system_prompt_append.as_deref()?;
    let config = &result["config"];
    if config["projects"][plan.cwd.as_str()]["trust_level"] != "untrusted" {
        for layer in result["layers"].as_array()? {
            // Enabled layers can omit the nullable reason entirely. Requiring
            // an explicit null would suppress the pointer in trusted projects.
            if layer["name"]["type"].as_str()? == "project" && !layer["disabledReason"].is_null() {
                return None;
            }
        }
    }
    match config.get("developer_instructions")? {
        Value::Null => Some(append.to_owned()),
        Value::String(text) if text.is_empty() => Some(append.to_owned()),
        Value::String(text) => Some(format!("{text}\n\n{append}")),
        _ => None,
    }
}

/// Opening replies carry both the thread's recorded identity and the effective
/// settings. Resume must never silently move work to another folder or provider.
pub(super) fn opened(result: &Value, plan: &LaunchPlan, provider: &str) -> Result<(), String> {
    check_target(&result["thread"], plan, provider)?;
    effective(result, &result["sandbox"], plan, provider)
}

/// Settings notifications use a different sandbox field and explicitly report
/// profile provenance. A missing field there is not evidence of no profile.
pub(super) fn updated(settings: &Value, plan: &LaunchPlan, provider: &str) -> Result<(), String> {
    if plan.guarded && settings.get("activePermissionProfile") != Some(&Value::Null) {
        return Err(
            "Codex did not confirm that Guarded is running without a permission profile.".into(),
        );
    }
    effective(settings, &settings["sandboxPolicy"], plan, provider)
}

/// A change of folder also changes the implicit writable root.
fn check_target(settings: &Value, plan: &LaunchPlan, provider: &str) -> Result<(), String> {
    if settings["cwd"] != plan.cwd.as_str() {
        return Err(
            "Codex did not confirm the session's working folder. Check the folder on this host."
                .into(),
        );
    }
    if settings["modelProvider"] != provider {
        return Err(
            "Codex did not confirm the provider that passed the gateway check. \
                    Check this host's Codex provider settings."
                .into(),
        );
    }
    Ok(())
}

/// Check the same authority on every report. For YOLO no reviewer was selected
/// since approval is disabled. For Guarded even a switch to human review is a
/// failure, since the stable protocol can't show all the permissions at stake.
fn effective(
    settings: &Value,
    sandbox: &Value,
    plan: &LaunchPlan,
    provider: &str,
) -> Result<(), String> {
    check_target(settings, plan, provider)?;
    if plan.guarded {
        if settings["approvalPolicy"] != "on-request"
            || settings["approvalsReviewer"] != "auto_review"
        {
            return Err(
                "Codex didn't confirm automatic review of approval requests in Guarded mode. \
                 Check this host's Codex approval settings."
                    .into(),
            );
        }
        if !settings["activePermissionProfile"].is_null() || !workspace(sandbox, &plan.cwd) {
            return Err(
                "Codex did not confirm Guarded workspace access. Check the host's sandbox \
                        settings for network access, extra writable folders or permission profiles."
                    .into(),
            );
        }
    } else if settings["approvalPolicy"] != "never" || !unrestricted(sandbox) {
        return Err(
            "Codex did not confirm the requested YOLO permissions. Check the host's Codex policy."
                .into(),
        );
    }
    Ok(())
}

/// Workspace write includes the working directory and, by default, temporary
/// directories. Either exclusion narrows that scope. No additional roots, network
/// access or unknown sandbox fields are covered by this launch.
fn workspace(sandbox: &Value, cwd: &str) -> bool {
    sandbox["type"] == "workspaceWrite"
        && sandbox["networkAccess"] == false
        && sandbox["excludeTmpdirEnvVar"].is_boolean()
        && sandbox["excludeSlashTmp"].is_boolean()
        && sandbox["writableRoots"]
            .as_array()
            .is_some_and(|roots| roots.iter().all(|root| root == cwd))
        && sandbox.as_object().is_some_and(|fields| fields.len() == 5)
}

/// An unknown or external sandbox fails Guarded without proving that Codex
/// has unrestricted access. Only a positive report sets the YOLO warning.
pub(super) fn unrestricted(sandbox: &Value) -> bool {
    sandbox["type"] == "dangerFullAccess"
}

// ---- Native permissions on the root thread -----------------------------------

use super::{Effects, NoticeKind};
use farhelm_proto::direct_agent::permissions::{
    PendingPermissionChange, PermissionChoice, PermissionEvidence, PermissionOffer, PermissionRisk,
    PermissionScope, PermissionSummary,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

/// Stable turn overrides are combinations, never arbitrary fields from
/// the viewer. The IDs belong to Farhelm, not to a Codex profile list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Mode {
    Read,
    Workspace,
    Full,
}

impl Mode {
    fn choice(self) -> PermissionChoice {
        let (name, explanation) = match self {
            Self::Read => ("Read-only", "Read files without requesting more access."),
            Self::Workspace => (
                "Workspace write",
                "Write in the workspace. Review requests outside it automatically.",
            ),
            Self::Full => (
                "Full access",
                "Can change or delete files outside the workspace without asking.",
            ),
        };
        PermissionChoice {
            id: match self {
                Self::Read => "readOnly",
                Self::Workspace => "workspaceWrite",
                Self::Full => "dangerFullAccess",
            }
            .into(),
            name: name.into(),
            explanation: Some(explanation.into()),
            risk: if self == Self::Full {
                PermissionRisk::Unrestricted
            } else {
                PermissionRisk::Restricted
            },
        }
    }

    fn launch(plan: &LaunchPlan) -> Self {
        if plan.guarded {
            Self::Workspace
        } else {
            Self::Full
        }
    }
}

/// A staged choice belongs to one attachment. Once dispatched it belongs
/// to the one outstanding turn/start RPC. Keep the previous policy until
/// its reply, since settings notifications have no turn identifier.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Pick {
    request: [u8; 16],
    mode: Mode,
    dispatched: bool,
}

/// The two exclusions describe the verified launch workspace even while
/// another policy is active. Do not reconstruct either from the other.
/// Checkpoint only decisions and evidence, never the configuration itself.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Live {
    requirements_ok: bool,
    eligible: bool,
    candidate: bool,
    active: Option<Mode>,
    pick: Option<Pick>,
    exclude_slash: bool,
    exclude_env: bool,
    source: PermissionEvidence,
    observed: bool,
    accepted: bool,
    possible: bool,
}

impl Live {
    /// A legacy root must first pass a new opening. Its old settings
    /// say nothing about which overrides this host would honor.
    pub(super) fn empty(&self) -> bool {
        self == &Self::default()
    }

    /// An override can only travel with the single pending start. A
    /// staged choice has no RPC and must expire on adoption instead.
    pub(super) fn validate(
        &self,
        starting: bool,
        root: bool,
        provider: &str,
    ) -> Result<(), String> {
        if self.active.is_some() && !root
            || self.eligible
                && (self.active.is_none() || !self.requirements_ok || provider != "openai")
            || self.pick.as_ref().is_some_and(|p| {
                !self.eligible
                    || self.uncertain()
                    || self.active == Some(p.mode)
                    || p.dispatched != starting
            })
            || self.active == Some(Mode::Full) && !(self.accepted || self.observed)
        {
            return Err("Inconsistent Codex permission checkpoint.".into());
        }
        Ok(())
    }

    pub(super) fn requirements(&mut self, result: &Value, plan: &LaunchPlan) {
        let mut guarded = plan.clone();
        guarded.guarded = true;
        // A list of managed combinations isn't an invitation to
        // approximate them. Withhold overrides unless all three
        // presets can use the unmodified sandbox and approval policies.
        let managed = &result["requirements"];
        self.requirements_ok = requirements(result, &guarded).is_ok()
            && managed["allowedSandboxModes"].is_null()
            && managed["allowedApprovalPolicies"].is_null()
            && managed["autoReview"].is_null();
    }

    /// A clear can fail after reading another configuration. Keep the
    /// candidate decision separate until the new root is committed.
    pub(super) fn configure(&mut self, config: &Value, plan: &LaunchPlan, provider: &str) {
        let mut guarded = plan.clone();
        guarded.guarded = true;
        self.candidate = self.requirements_ok
            && provider == "openai"
            && config["config"]["projects"][plan.cwd.as_str()]["trust_level"] != "untrusted"
            && configure(config, &guarded, &mut json!({}), provider).is_ok();
    }

    /// Only the verified opening reply establishes a fresh baseline.
    /// A full-access opening has no temporary directory policy to inherit.
    pub(super) fn opened(&mut self, result: &Value, plan: &LaunchPlan) {
        self.active = Some(Mode::launch(plan));
        self.pick = None;
        self.eligible = self.candidate && result["activePermissionProfile"].is_null();
        self.candidate = false;
        self.observed |= !plan.guarded;
        self.source = PermissionEvidence::Reported;
        let sandbox = &result["sandbox"];
        self.exclude_slash = sandbox["excludeSlashTmp"].as_bool().unwrap_or(true);
        self.exclude_env = sandbox["excludeTmpdirEnvVar"].as_bool().unwrap_or(true);
    }

    /// A staged permission belongs to the next prompt. Compact also
    /// waits for a known policy if a previous report was lost.
    pub(super) fn has_choice(&self) -> bool {
        self.pick.is_some() || self.uncertain()
    }

    pub(super) fn restores(&self, plan: &LaunchPlan) -> bool {
        // Clearing a staged restriction can expose the launch policy
        // even when no override has reached the server yet.
        self.pick.is_some()
            || self.active.is_some_and(|m| m != Mode::launch(plan))
            || self.uncertain()
    }

    fn uncertain(&self) -> bool {
        self.active.is_some() && self.source == PermissionEvidence::Unknown
    }

    /// Keep the previous active choice visible while a pick waits. A
    /// warning about unrestricted access survives both rejection and clear.
    pub(super) fn offer(
        &self,
        plan: &LaunchPlan,
        unavailable: Option<String>,
        clear_refusal: Option<&str>,
    ) -> Option<Box<PermissionOffer>> {
        let active = self.active?;
        let choices = if self.eligible {
            [Mode::Read, Mode::Workspace, Mode::Full]
                .into_iter()
                .map(Mode::choice)
                .collect()
        } else {
            // Preserve the native label for the current value. The
            // unavailable reason keeps this display-only row inert.
            vec![active.choice()]
        };
        let pending = self.pick.as_ref().map(|p| PendingPermissionChange {
            request: p.request,
            choice: p.mode.choice().id,
            dispatched: p.dispatched,
        });
        let summary = PermissionSummary {
            source: self.source,
            risk: if self.uncertain() {
                PermissionRisk::Unknown
            } else {
                active.choice().risk
            },
            pending_elevation: self.pick.as_ref().is_some_and(|p| {
                p.mode == Mode::Full || active == Mode::Read && p.mode == Mode::Workspace
            }),
            accepted_unrestricted: self.accepted,
            observed_unrestricted: self.observed,
            possible_bypass: self.possible,
            ..Default::default()
        };
        Some(Box::new(PermissionOffer {
            choices,
            binding: None,
            scope: PermissionScope::NextTurn,
            current: (!self.uncertain()).then(|| active.choice().id),
            pending,
            summary,
            restore_on_clear: self.restores(plan).then(|| Mode::launch(plan).choice()),
            clear_unavailable: clear_refusal
                .filter(|_| self.restores(plan))
                .map(farhelm_proto::direct_agent::clear_refused),
            unavailable: unavailable.or_else(|| {
                (!self.eligible)
                    .then(|| "This Codex configuration does not support permission changes.".into())
            }),
        }))
    }

    /// Selecting the current policy cancels a staged change. It never
    /// sends a redundant override on the next turn.
    pub(super) fn stage(&mut self, id: &str, request: [u8; 16]) -> Result<(), String> {
        let mode = [Mode::Read, Mode::Workspace, Mode::Full]
            .into_iter()
            .find(|m| m.choice().id == id)
            .ok_or("Unknown Codex permission setting.")?;
        self.pick = (self.active != Some(mode)).then_some(Pick {
            mode,
            request,
            dispatched: false,
        });
        Ok(())
    }

    pub(super) fn dispatched(&self) -> bool {
        self.pick.as_ref().is_some_and(|p| p.dispatched)
    }

    pub(super) fn expire(&mut self) -> bool {
        self.pick.take_if(|p| !p.dispatched).is_some()
    }

    /// An autonomous turn consumes no viewer authority, even if the
    /// viewer is still connected when it starts.
    pub(super) fn intervened(&mut self, out: &mut Effects) {
        if self.expire() {
            out.notice(
                NoticeKind::Warning,
                "The permission change expired before your next turn. Choose again in Permissions."
                    .into(),
            );
        }
    }

    /// Called on a tentative copy. A failed enqueue must not leave a
    /// dispatched correlation for a request the agent never received.
    pub(super) fn start(&mut self, params: &mut Value) {
        let Some(pick) = self.pick.as_mut().filter(|p| !p.dispatched) else {
            return;
        };
        pick.dispatched = true;
        params["approvalPolicy"] = if pick.mode == Mode::Workspace {
            "on-request"
        } else {
            "never"
        }
        .into();
        params["sandboxPolicy"] = match pick.mode {
            Mode::Read => json!({"type":"readOnly","networkAccess":false}),
            Mode::Full => json!({"type":"dangerFullAccess"}),
            Mode::Workspace => {
                params["approvalsReviewer"] = "auto_review".into();
                json!({"type":"workspaceWrite","writableRoots":[],"networkAccess":false,
                    "excludeSlashTmp":self.exclude_slash,"excludeTmpdirEnvVar":self.exclude_env})
            }
        };
    }

    /// Only a matching accepted turn proves acceptance. Settings may
    /// never arrive, so distinguish that evidence from a later report.
    pub(super) fn reply(&mut self, accepted: bool, out: &mut Effects) {
        let Some(pick) = self.pick.take_if(|p| p.dispatched) else {
            return;
        };
        if accepted {
            self.active = Some(pick.mode);
            self.source = PermissionEvidence::Accepted;
            self.accepted |= pick.mode == Mode::Full;
        } else {
            out.notice(
                NoticeKind::Warning,
                "The turn didn't start. Permissions did not change.".into(),
            );
        }
    }

    /// A gap can hide a settings change even without an outstanding
    /// override. Keep the expected policy for checking the next report,
    /// but withdraw the evidence that would turn the shield green.
    pub(super) fn gap(&mut self, out: &mut Effects) {
        self.source = PermissionEvidence::Unknown;
        self.lost(out);
    }

    /// Losing an override's answer leaves a possible grant. A late
    /// answer after protocol failure cannot settle that request.
    pub(super) fn lost(&mut self, out: &mut Effects) {
        self.intervened(out);
        if let Some(pick) = self.pick.take() {
            self.source = PermissionEvidence::Unknown;
            self.possible |= pick.mode == Mode::Full;
            out.notice(
                NoticeKind::Warning,
                "Codex may have changed permissions. Check the session before continuing.".into(),
            );
        }
    }

    /// Notifications name the thread, not the request. Before a reply
    /// either policy may be in effect. Afterwards only the winner fits.
    pub(super) fn report(
        &mut self,
        settings: &Value,
        plan: &LaunchPlan,
        provider: &str,
    ) -> Result<(), String> {
        let Some(active) = self.active else {
            return updated(settings, plan, provider);
        };
        let sandbox = &settings["sandboxPolicy"];
        self.observed |= unrestricted(sandbox);
        let fits = |mode| {
            let mut expected = plan.clone();
            expected.guarded = mode == Mode::Workspace;
            match mode {
                Mode::Read => {
                    check_target(settings, plan, provider).is_ok()
                        && settings.get("activePermissionProfile") == Some(&Value::Null)
                        && settings["approvalPolicy"] == "never"
                        && *sandbox == json!({"type":"readOnly","networkAccess":false})
                }
                Mode::Workspace => {
                    updated(settings, &expected, provider).is_ok()
                        && sandbox["excludeSlashTmp"] == self.exclude_slash
                        && sandbox["excludeTmpdirEnvVar"] == self.exclude_env
                }
                Mode::Full => {
                    updated(settings, &expected, provider).is_ok()
                        && *sandbox == json!({"type":"dangerFullAccess"})
                }
            }
        };
        if fits(active) {
            self.source = PermissionEvidence::Reported;
            return Ok(());
        }
        if self
            .pick
            .as_ref()
            .is_some_and(|p| p.dispatched && fits(p.mode))
        {
            return Ok(());
        }
        self.source = PermissionEvidence::Unknown;
        Err("Codex reported permissions that do not match this conversation.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::direct_agent::checkpoint::tests::fixture_plan;
    use serde_json::json;

    /// The explicit read is mandatory even for a non-gateway account. An
    /// inconsistent reply or an error must never release authenticated work.
    #[test]
    fn gateway_requires_a_consistent_answer_without_repeating_errors() {
        let mut reply = json!({"providerId":"office","required":false,"status":null,"error":null});
        assert_eq!(gateway(&reply).unwrap(), "office");
        reply["required"] = true.into();
        for status in [
            Value::Null,
            json!("notReady"),
            json!("started"),
            json!("failed"),
        ] {
            reply["status"] = status;
            assert!(gateway(&reply).is_err());
        }
        reply["status"] = "succeeded".into();
        assert_eq!(gateway(&reply).unwrap(), "office");
        reply["error"] = "private details".into();
        assert!(!gateway(&reply).unwrap_err().contains("private details"));
        reply["error"] = Value::Null;
        reply["required"] = false.into();
        assert!(gateway(&reply).is_err());
        reply["status"] = Value::Null;
        reply["providerId"] = "p".repeat(129).into();
        assert!(gateway(&reply).is_err());
        assert!(gateway(&json!({"providerId":"office","required":false})).is_err());
    }

    /// The legacy workspace policy is useful only when managed settings and
    /// project trust can't select a named profile behind it.
    #[test]
    fn guarded_checks_profiles_before_opening_the_thread() {
        let plan = fixture_plan();
        assert!(plan.guarded);
        requirements(&json!({"requirements":null}), &plan).unwrap();
        let mut policy =
            json!({"requirements":{"allowedPermissionProfiles":null,"defaultPermissions":null}});
        requirements(&policy, &plan).unwrap();
        policy["requirements"]["allowedPermissionProfiles"] = json!({});
        assert!(requirements(&policy, &plan).is_err());
        policy["requirements"]["allowedPermissionProfiles"] = Value::Null;
        policy["requirements"]["defaultPermissions"] = "custom".into();
        assert!(requirements(&policy, &plan).is_err());
        assert!(requirements(&json!({}), &plan).is_err());

        let mut read = json!({"config":{"model_provider":null},"layers":[]});
        let mut request = json!({});
        configure(&read, &plan, &mut request, "openai").unwrap();
        assert_eq!(
            request,
            json!({"modelProvider":"openai","approvalPolicy":"on-request",
            "approvalsReviewer":"auto_review","sandbox":"workspace-write"})
        );
        assert!(configure(&read, &plan, &mut json!({}), "office").is_err());
        assert!(configure(&Value::Null, &plan, &mut json!({}), "openai").is_err());
        read["config"]["default_permissions"] = "custom".into();
        assert!(configure(&read, &plan, &mut json!({}), "openai").is_err());
        read["config"]["default_permissions"] = Value::Null;
        read["layers"] = json!([{"name":{"type":"project"},"disabledReason":"disabled",
            "config":{"default_permissions":"custom"}}]);
        assert!(configure(&read, &plan, &mut json!({}), "openai").is_err());
    }

    /// A missing value and explicit null have different effects. Starting a
    /// writable thread can also change which project's instructions apply.
    #[test]
    fn append_only_to_an_established_effective_value() {
        let mut plan = fixture_plan();
        plan.system_prompt_append = Some("pointer\nblocked\nextra".into());
        let mut read = json!({"config":{"model_provider":null},"layers":[{"name":{"type":"project"},
            "disabledReason":null,"config":{"developer_instructions":"never copy directly"}}]});
        assert!(instructions(&read, &plan).is_none());
        read["config"]["developer_instructions"] = Value::Null;
        assert_eq!(instructions(&read, &plan), plan.system_prompt_append);
        read["layers"][0]
            .as_object_mut()
            .unwrap()
            .remove("disabledReason");
        assert_eq!(instructions(&read, &plan), plan.system_prompt_append);
        read["config"]["developer_instructions"] = json!(false);
        assert!(instructions(&read, &plan).is_none());
        read["config"]["developer_instructions"] = "effective ".into();
        assert_eq!(
            instructions(&read, &plan).unwrap(),
            "effective \n\npointer\nblocked\nextra"
        );
        read["layers"][0]["disabledReason"] = "not enabled".into();
        assert!(instructions(&read, &plan).is_none());
        read["config"]["projects"][plan.cwd.as_str()]["trust_level"] = "untrusted".into();
        assert_eq!(
            instructions(&read, &plan).unwrap(),
            "effective \n\npointer\nblocked\nextra"
        );
        plan.system_prompt_append = None;
        assert!(instructions(&read, &plan).is_none());
    }

    /// The policy check must see the same facts however Codex spells the
    /// sandbox field. Preserve the recorded identity when varying the report.
    fn reports(plan: &LaunchPlan) -> (Value, Value) {
        let opening = json!({
            "thread":{"cwd":plan.cwd,"modelProvider":"office"},
            "cwd":plan.cwd,"modelProvider":"office",
            "approvalPolicy":"on-request","approvalsReviewer":"auto_review",
            "sandbox":{"type":"workspaceWrite","writableRoots":[],"networkAccess":false,
                "excludeTmpdirEnvVar":false,"excludeSlashTmp":false}
        });
        let mut settings = opening.clone();
        settings.as_object_mut().unwrap().remove("thread");
        settings["sandboxPolicy"] = settings.as_object_mut().unwrap().remove("sandbox").unwrap();
        settings["activePermissionProfile"] = Value::Null;
        (opening, settings)
    }

    /// Matching just the policy tag would accept network access, extra roots
    /// and partial or extended reports whose authority Farhelm cannot verify.
    #[test]
    fn guarded_checks_the_entire_sandbox_at_open_and_on_updates() {
        let plan = fixture_plan();
        let (opening, settings) = reports(&plan);
        opened(&opening, &plan, "office").unwrap();
        updated(&settings, &plan, "office").unwrap();
        let mut narrower = settings.clone();
        narrower["sandboxPolicy"]["excludeSlashTmp"] = true.into();
        narrower["sandboxPolicy"]["excludeTmpdirEnvVar"] = true.into();
        narrower["sandboxPolicy"]["writableRoots"] = json!([plan.cwd]);
        updated(&narrower, &plan, "office").unwrap();
        for (field, value) in [
            ("type", json!("externalSandbox")),
            ("type", json!("dangerFullAccess")),
            ("networkAccess", json!(true)),
            ("writableRoots", json!([plan.cwd, "/elsewhere"])),
            ("excludeTmpdirEnvVar", Value::Null),
            ("excludeSlashTmp", json!("true")),
            ("newGrant", json!(true)),
        ] {
            let mut sandbox = opening["sandbox"].clone();
            sandbox[field] = value;
            let mut start = opening.clone();
            start["sandbox"] = sandbox.clone();
            let mut change = settings.clone();
            change["sandboxPolicy"] = sandbox;
            assert!(opened(&start, &plan, "office").is_err(), "{field}");
            assert!(updated(&change, &plan, "office").is_err(), "{field}");
        }
        assert!(unrestricted(&json!({"type":"dangerFullAccess"})));
        assert!(!unrestricted(&json!({"type":"externalSandbox"})));
    }

    /// A successful opening isn't permission to change reviewers, redirect
    /// prompts to another provider or change the writable folder later.
    #[test]
    fn effective_settings_must_still_match_the_launch() {
        let plan = fixture_plan();
        let (mut opening, settings) = reports(&plan);
        for (field, value) in [
            ("approvalPolicy", json!("never")),
            ("approvalsReviewer", json!("user")),
            ("modelProvider", json!("other")),
            ("cwd", json!("/other")),
            (
                "activePermissionProfile",
                json!({"id":"custom","extends":":workspace"}),
            ),
        ] {
            let mut change = settings.clone();
            change[field] = value;
            assert!(updated(&change, &plan, "office").is_err(), "{field}");
        }
        opening["thread"]["modelProvider"] = "other".into();
        assert!(opened(&opening, &plan, "office").is_err());
    }

    /// An unavailable human reviewer cannot silently become automatic review.
    /// YOLO must request and receive unrestricted access without a reviewer choice.
    #[test]
    fn launch_choices_are_explicit() {
        let mut plan = fixture_plan();
        let read = json!({"config":{"model_provider":"office"},"layers":[]});
        let mut params = json!({});
        plan.guarded_reviewer = Some(GuardedReviewer::User);
        assert!(configure(&read, &plan, &mut params, "office").is_err());
        plan.guarded = false;
        plan.guarded_reviewer = None;
        configure(&read, &plan, &mut params, "office").unwrap();
        assert_eq!(
            params,
            json!({"modelProvider":"office","approvalPolicy":"never","sandbox":"danger-full-access"})
        );
        let (mut opening, _) = reports(&plan);
        assert!(opened(&opening, &plan, "office").is_err());
        opening["approvalPolicy"] = "never".into();
        opening["sandbox"] = json!({"type":"dangerFullAccess"});
        opened(&opening, &plan, "office").unwrap();
    }
}
