//! Installation work that needs a backend and payload source, but no host row.
//!
//! Ordinary setup owns attachment and progress. Snapshot preparation instead
//! stops before attachment, so sharing only these actions keeps credentials,
//! tunnels and host bookkeeping out of the preparer's dependencies.

use super::backend::{
    ActionOutcome, BackendFailure, PreparedPayload, ProvisioningBackend, TransferProgress,
    stage_payload,
};
use super::payloads::PayloadSource;
use super::plan::{PayloadTarget, ProvisioningAction, ProvisioningPlan};

/// The action that needs the plan's payload, and the target to get it for.
///
/// `None` for a plan that installs nothing (uninstall). Every Add and Update
/// plan uploads or installs exactly one payload, the `farhelm` binary for the
/// inspected target, so the first such action names it.
pub(super) fn payload_action(plan: &ProvisioningPlan) -> Option<(usize, PayloadTarget)> {
    plan.actions
        .iter()
        .enumerate()
        .find_map(|(index, action)| match action {
            ProvisioningAction::UploadPayload { arch, .. }
            | ProvisioningAction::InstallPayload { arch, .. } => Some((index, *arch)),
            _ => None,
        })
}

/// Resolve and stage the plan's one payload ([`payload_action`]) before any
/// host action runs, so a failure leaves the host untouched.
pub(super) async fn prepare_payloads(
    payloads: &dyn PayloadSource,
    plan: &ProvisioningPlan,
) -> Result<Option<PreparedPayload>, BackendFailure> {
    let Some((_, arch)) = payload_action(plan) else {
        return Ok(None);
    };
    let source = payloads
        .path(arch)
        .await
        .map_err(|error| BackendFailure::new(format!("{error:#}"), ""))?;
    stage_payload(&source).await.map(Some)
}

/// Execute an Add installation action without any host connection authority.
///
/// Attach, Update-only and Uninstall actions are refused. The ordinary
/// service dispatches those itself; preparation explicitly omits attachment
/// and must fail if planning ever adds an action it does not understand.
/// Only a host run has a step to receive the binary upload's progress.
pub(super) async fn execute_install_action(
    backend: &dyn ProvisioningBackend,
    plan: &ProvisioningPlan,
    action: &ProvisioningAction,
    prepared: Option<&PreparedPayload>,
    progress: Option<TransferProgress>,
) -> Result<ActionOutcome, BackendFailure> {
    match action {
        ProvisioningAction::EnsureDirectories { directories } => {
            backend.ensure_directories(&plan.target, directories).await
        }
        ProvisioningAction::UploadPayload {
            destination,
            temporary,
            ..
        } => {
            let source = prepared.ok_or_else(|| {
                BackendFailure::new("the prepared payload disappeared before upload", "")
            })?;
            match progress {
                Some(progress) => {
                    backend
                        .upload_path_with_progress(
                            &plan.target,
                            source,
                            destination,
                            temporary,
                            progress,
                        )
                        .await
                }
                None => {
                    backend
                        .upload_path(&plan.target, source, destination, temporary)
                        .await
                }
            }
        }
        ProvisioningAction::InstallPayload {
            destination,
            temporary,
            ..
        } => {
            let source = prepared.ok_or_else(|| {
                BackendFailure::new("the prepared payload disappeared before installation", "")
            })?;
            backend
                .install_path(&plan.target, source, destination, temporary, 0o755)
                .await
        }
        ProvisioningAction::WriteUnit {
            content,
            destination,
            temporary,
            ..
        } => {
            backend
                .install_bytes(
                    &plan.target,
                    content.as_bytes(),
                    destination,
                    temporary,
                    0o644,
                )
                .await
        }
        ProvisioningAction::DaemonReload => backend.daemon_reload(&plan.target).await,
        ProvisioningAction::EnableSupervisor {
            unit, unit_path, ..
        } => backend.enable_now(&plan.target, unit, unit_path).await,
        ProvisioningAction::EnableLinger { .. } => backend.enable_linger(&plan.target).await,
        _ => Err(BackendFailure::new(
            format!("{} is not a snapshot installation action", action.label()),
            "",
        )),
    }
}
