//! Host provisioning as the helm reports it: progress, as `GET /api/hosts/{id}/provisioning` and `GET
//! /api/provisioning` serve it and the UI channel pushes it, and what a probe (`POST /api/hosts/probe`) found, with the
//! plan's steps it offers for confirmation. The list route's wrapper object stays in the helm: the GUI decodes the
//! entries, never the wrapper.
//!
//! The helm owns provisioning (planning, runs, retained progress); this module only holds the shape of what it reports,
//! so the helm's serializer and the GUI's decoder are one type.

use serde::{Deserialize, Serialize};

/// The answer covers the helm's one-use offer, including work that may turn
/// out to be unnecessary. Keep skips distinct for admission (R-2BNDN).
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SetupConsent {
    Answered,
    Skipped,
}

/// Only billed setup requires an answer or skip. The client cannot change
/// the target, size or work kept under the probe id.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AddRequest {
    pub probe_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub consent: Option<SetupConsent>,
}

/// Whether a plan is converging an absent install, explicitly updating an existing one, or removing what provisioning
/// installed. ADD never turns into UPDATE implicitly, and neither ever turns into UNINSTALL.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum ProvisioningOperation {
    Add,
    Update,
    /// Remove the supervisor's service, its unit file and Farhelm's private lib directory from a remote host, keep the
    /// host's state directory, and forget the host. Only ever planned for a remote row; the helm's own machine is
    /// uninstalled with `farhelm uninstall`.
    Uninstall,
}

/// A completed setup or Update can leave work for the administrator.
/// Keep the original text even after dismissal so Hosts can show it again
/// under details and the helm can recognize the same warning on a later run.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProvisioningWarning {
    pub operation: ProvisioningOperation,
    pub warnings: Vec<String>,
    pub dismissed: bool,
}

/// Send back the exact list the user saw, before any display escaping.
/// A later run may have left a different administrator's command.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct DismissHostWarning {
    pub warnings: Vec<String>,
}

/// A path in the helm's plan with its complete spelling and a home-relative spelling for narrow dialog chips.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PlanStepPath {
    pub full: String,
    pub short: String,
}

/// One action's observable progress. Completed runs remain readable until a later run replaces them.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum StepStatus {
    Pending,
    Running,
    Completed,
    Skipped,
    Degraded,
    Failed,
}

/// One action's retained status and bounded explanatory message. The helm carries its plan wording into progress;
/// clients never name steps from ids.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StepView {
    pub step: String,
    pub name: String,
    pub paths: Vec<PlanStepPath>,
    pub explanation: Option<String>,
    pub status: StepStatus,
    pub message: Option<String>,
}

/// Where a host's retained run stands as a whole. `Completed` and `Failed` are final for that run; the view stays
/// readable until a later run replaces it. A failed environment launch whose cleanup removed its host is never
/// replaced: the helm keeps listing it under the removed host's id until a bounded list of such runs pushes it out or
/// the helm restarts. An idle view (no run) also says `Completed`, with no run id.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum RunStatus {
    Running,
    Completed,
    Failed,
}

/// The accepted identity of a long host operation. A desktop input mark can follow this run's setup sign-in
/// while its progress is still running.
#[derive(Debug, Serialize, Deserialize)]
pub struct RunAccepted {
    pub host_id: i64,
    pub run_id: String,
}

/// One host's retained progress, or an explicit idle view. An automatic Update
/// that failed at sign-in uses the check's id and has no steps.
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProvisioningView {
    /// The registry id of the host the run is for.
    pub host_id: i64,
    pub run_id: Option<String>,
    pub operation: Option<ProvisioningOperation>,
    pub status: RunStatus,
    pub steps: Vec<StepView>,
    /// Show a failed environment launch's message whole (R-0NTQR). It starts with "Not launched." unless
    /// [`Self::outcome_unknown`] is set, in which case it says to check Hosts.
    pub message: Option<String>,
    /// An environment launch panicked, or its dispatched session create got no usable answer and cleanup failed.
    /// The session may exist. Clients use this marker to tell those cases from a definite failure (R-0NTQR).
    /// Absent on the wire, and so false, on every other run.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub outcome_unknown: bool,
    /// A confirmed Uninstall may fail its last identity check before any
    /// step runs. Keep the evidence with this run even if the host changes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duplicate_identity: Option<crate::ui_channel::DuplicateIdentityRefusal>,
}

/// An SSH echo can be in the message or a failed step of a confirmed
/// run. Keep both out of Debug even through a collection (R-9AFPY).
impl std::fmt::Debug for ProvisioningView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProvisioningView")
            .field("host_id", &self.host_id)
            .field("run_id", &self.run_id)
            .field("operation", &self.operation)
            .field("status", &self.status)
            .field("outcome_unknown", &self.outcome_unknown)
            .finish_non_exhaustive()
    }
}

/// One frozen action of a plan as the user sees it before and during a run. The id remains the executor's stable label;
/// the name is the helm's public wording.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PlanStep {
    pub id: String,
    pub name: String,
    pub paths: Vec<PlanStepPath>,
    pub explanation: Option<String>,
}

/// The single ordered description of a plan used for confirmation and progress: a lead line, a warning where the plan
/// has one, the steps, and for an uninstall the data it keeps, a separate note because no action touches that directory.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PlanSteps {
    pub lead: String,
    /// A consequence of confirming that the steps don't show, in the helm's words, for a client to show before them.
    /// Only an uninstall of a host whose sessions couldn't be checked has one today (R-C8FF5). Left out of the message
    /// when absent, so every other plan reads as it did before the field existed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
    pub steps: Vec<PlanStep>,
    pub kept: Option<String>,
}

/// What `POST /api/hosts/probe` found: an answering supervisor, now registered as it is; a concrete plan to set one up,
/// which a later confirmation consumes by its `probe_id`; or why this host stays a manual install.
///
/// `Plan` is the helm's frozen plan, which it sends beside the steps. Only the helm reads it: a client shows the steps
/// and confirms by `probe_id`, and the helm acts only on the plan it kept under that id. So the helm fills in its own
/// plan type, and a client decodes the field as [`serde::de::IgnoredAny`], which keeps the helm's planning types (its
/// actions, targets and paths) out of this crate without a second, hand-kept copy of the reply's shape.
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "result", rename_all = "kebab-case")]
pub enum ProbeReply<Plan> {
    TensorlakeProvisionable {
        probe_id: String,
        sandbox: String,
        destination: String,
        recipe: String,
        resources: crate::tensorlake::recipes::RecipeSize,
        scope: crate::environment::CreationScope,
        skip_authorized: bool,
        confirmation: String,
        steps: Box<PlanSteps>,
    },
    Discovered {
        /// The registry id the helm filed the host under.
        host_id: i64,
        build_version: String,
        host_identity: Option<String>,
    },
    /// Add found a host managed by another helm. Only confirming this
    /// single-use probe id can register it and authorize the takeover.
    OwnedElsewhere {
        probe_id: String,
        owner: crate::HelmOwnerRefusal,
    },
    Provisionable {
        probe_id: String,
        plan: Plan,
        confirmation: String,
        /// Boxed so that the small outcomes stay small in memory; the JSON is the same.
        steps: Box<PlanSteps>,
    },
    Manual {
        reason: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A failed run whose outcome is unknown says so in its own field, which every other run leaves off the wire. Why:
    /// a client must tell an environment launch that may have started a session (R-0NTQR) from one that was
    /// not launched without reading words written for people, and adding the field must not change what any other
    /// run looks like to a client that never heard of it. Specified: false is absent from the JSON and reads back as
    /// false, true is written and read back.
    #[test]
    fn a_run_marks_an_unknown_outcome_only_when_it_has_one() {
        let run = |outcome_unknown| ProvisioningView {
            host_id: 7,
            run_id: Some("run-7".into()),
            operation: Some(ProvisioningOperation::Add),
            status: RunStatus::Failed,
            steps: Vec::new(),
            message: Some("ended".into()),
            outcome_unknown,
            duplicate_identity: None,
        };
        for unknown in [false, true] {
            let wire = serde_json::to_value(run(unknown)).unwrap();
            assert_eq!(
                wire.get("outcome_unknown"),
                unknown.then_some(&serde_json::Value::Bool(true)),
                "{wire}"
            );
            let read: ProvisioningView = serde_json::from_value(wire).unwrap();
            assert_eq!(read, run(unknown));
        }
    }

    /// A plan's warning is part of what the user agrees to, so it must reach the client that asks, and a plan without
    /// one must look the way plans always did. Specified: no warning is absent from the JSON and reads back as none; a
    /// warning is written and read back.
    #[test]
    fn a_plan_carries_a_warning_only_when_it_has_one() {
        let plan = |warning: Option<&str>| PlanSteps {
            lead: "Farhelm will uninstall from dev@box (ubuntu, x86_64):".into(),
            warning: warning.map(str::to_owned),
            steps: Vec::new(),
            kept: None,
        };
        for warning in [None, Some("Sessions may still be running there.")] {
            let wire = serde_json::to_value(plan(warning)).unwrap();
            assert_eq!(
                wire.get("warning").and_then(serde_json::Value::as_str),
                warning
            );
            assert_eq!(wire.get("warning").is_some(), warning.is_some(), "{wire}");
            let read: PlanSteps = serde_json::from_value(wire).unwrap();
            assert_eq!(read, plan(warning));
        }
    }

    /// The GUI decodes the probe's reply through [`ProbeReply`] with the plan ignored, while the helm sends its own
    /// plan in that field; a reply the helm writes that the GUI cannot read would leave Add host stuck on an unreadable
    /// answer. Specified: a provisionable reply carrying an arbitrary plan object decodes with its probe id and steps
    /// intact, and a discovered and a manual reply decode by their `result` tags.
    #[test]
    fn a_client_reads_the_probe_reply_without_the_helms_plan() {
        let steps = PlanSteps {
            lead: "Farhelm will set up dev@box (ubuntu, x86_64):".into(),
            warning: None,
            steps: vec![PlanStep {
                id: "install-farhelm".into(),
                name: "Install Farhelm".into(),
                paths: vec![PlanStepPath {
                    full: "/home/dev/.local/lib/farhelm".into(),
                    short: "~/.local/lib/farhelm".into(),
                }],
                explanation: None,
            }],
            kept: None,
        };
        let sent = ProbeReply::Provisionable {
            probe_id: "p-1".into(),
            plan: serde_json::json!({ "actions": [{ "kind": "anything the helm keeps" }] }),
            confirmation: "the plan as text".into(),
            steps: Box::new(steps.clone()),
        };
        let wire = serde_json::to_value(&sent).unwrap();
        assert_eq!(wire["result"], "provisionable");
        let read: ProbeReply<serde::de::IgnoredAny> = serde_json::from_value(wire).unwrap();
        let ProbeReply::Provisionable {
            probe_id,
            steps: read_steps,
            ..
        } = read
        else {
            panic!("the reply did not decode as provisionable");
        };
        assert_eq!((probe_id.as_str(), *read_steps), ("p-1", steps));

        let discovered = serde_json::json!({
            "result": "discovered", "host_id": 7, "build_version": "0.16.0", "host_identity": "id-1"
        });
        let read: ProbeReply<serde::de::IgnoredAny> = serde_json::from_value(discovered).unwrap();
        assert!(
            matches!(read, ProbeReply::Discovered { host_id: 7, .. }),
            "{read:?}"
        );
        let manual = serde_json::json!({ "result": "manual", "reason": "no systemd user manager" });
        let read: ProbeReply<serde::de::IgnoredAny> = serde_json::from_value(manual).unwrap();
        assert!(
            matches!(&read, ProbeReply::Manual { reason } if reason == "no systemd user manager"),
            "{read:?}"
        );
    }
}
