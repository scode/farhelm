//! Consent is tied to the complete proposal. For permissions the viewer
//! names a subset by a local option ID. Only the supervisor constructs the
//! grant, from the same data it used to describe the scope.

use farhelm_proto::direct_agent::{
    PermissionOption, PermissionOptionKind, PermissionRequest, ToolBody,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::{Action, FILE, Proposal, ServerId, Wait, patches, unsupported};

/// A stable command callback can omit extra authority and the list of
/// permitted decisions. No stable command, including a retry or stdin
/// write, can therefore supply the evidence needed for an allow. Never
/// infer an omitted command from its parent item.
pub(super) fn deny_command(id: &ServerId, params: &Value) -> (Value, &'static str) {
    let warning = if !params["networkApprovalContext"].is_null() {
        "Farhelm refused network access. Codex can group requests by host, protocol and port without reporting the port."
    } else if params["kind"] == "writeStdin" {
        "Farhelm refused input to a running command because Codex can omit details about what you'd be approving."
    } else {
        "Farhelm refused the command because Codex can omit extra permissions when asking for approval."
    };
    let decisions = &params["availableDecisions"];
    let offered = |name: &str| {
        decisions
            .as_array()
            .is_some_and(|d| d.iter().any(|v| v == name))
    };
    let message = if decisions.is_null() || offered("decline") {
        json!({"id":id,"result":{"decision":"decline"}})
    } else if offered("cancel") {
        json!({"id":id,"result":{"decision":"cancel"}})
    } else {
        unsupported(id)
    };
    (message, warning)
}

/// Codex takes an empty turn grant on denial, even on cancellation.
pub(super) fn empty() -> Value {
    json!({"scope":"turn","permissions":{}})
}

/// Keep Codex's two independent parts intact. In particular a filesystem
/// denial must travel with the paths it restricts. Dropping entries we
/// don't understand could *increase* the grant.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Access {
    cwd: String,
    environment: Option<String>,
    reason: Option<String>,
    network: Option<Value>,
    files: Option<Value>,
}

/// Reject unexpected fields, including future changes to a request's scope.
pub(super) fn read(method: &str, p: &Value) -> Option<Action> {
    if !p["startedAtMs"].is_i64() {
        return None;
    }
    let string = |v: &Value| {
        if v.is_null() {
            Some(None)
        } else {
            Some(Some(v.as_str()?.to_owned()))
        }
    };
    let reason = string(&p["reason"])?;
    let allowed = if method == FILE {
        &["grantRoot"][..]
    } else {
        &["environmentId", "cwd", "permissions"][..]
    };
    if p.as_object()?.keys().any(|k| {
        !matches!(
            k.as_str(),
            "threadId" | "turnId" | "itemId" | "startedAtMs" | "reason"
        ) && !allowed.contains(&k.as_str())
    }) {
        return None;
    }
    if method == FILE {
        return p["grantRoot"].is_null().then_some(Action::File { reason });
    }
    let scope = p["permissions"].as_object()?;
    if scope.len() != 2 {
        return None;
    }
    let part = |name: &str| scope.get(name).map(|v| (!v.is_null()).then(|| v.clone()));
    Some(Action::Access(Access {
        cwd: p["cwd"].as_str()?.into(),
        environment: string(p.get("environmentId")?)?,
        reason,
        network: part("network")?,
        files: part("fileSystem")?,
    }))
}

impl Access {
    /// The grant choices select only whole parts the user saw. No option
    /// can change the scope to session or remove a restriction on a path.
    pub(super) fn grant(&self, id: &str) -> Value {
        let mut grant = empty();
        if matches!(id, "all" | "network")
            && let Some(network) = &self.network
        {
            grant["permissions"]["network"] = network.clone();
        }
        if matches!(id, "all" | "files")
            && let Some(files) = &self.files
        {
            grant["permissions"]["fileSystem"] = files.clone();
        }
        grant
    }

    /// Only describe a scope the viewer can approve exactly. This check
    /// also runs after adoption before a pending decision can be shown.
    fn describe(&self) -> Option<String> {
        if !absolute(&self.cwd) || self.network.is_none() && self.files.is_none() {
            return None;
        }
        let mut lines = vec![format!("Working folder: {}", json!(self.cwd))];
        if let Some(environment) = &self.environment {
            if environment.trim().is_empty() {
                return None;
            }
            lines.push(format!("Environment: {}", json!(environment)));
        }
        if let Some(network) = &self.network {
            if network != &json!({"enabled":true}) {
                return None;
            }
            lines.push("Network access".into());
        }
        if let Some(files) = &self.files {
            describe_files(files, &mut lines)?;
        }
        Some(lines.join("\n"))
    }
}

/// The legacy path field can replace invalid UTF-8. Refuse an
/// ambiguous spelling instead of silently authorizing a different path.
fn absolute(path: &str) -> bool {
    path.starts_with('/') && !path.contains(['\0', '\u{fffd}'])
}

/// Accept literal absolute paths and explicit path restrictions only.
/// Quoting makes line breaks in a path distinct from separate entries.
/// A named root, a pattern or a scan-depth limit needs a different
/// explanation of which files the user is authorizing.
fn describe_files(files: &Value, lines: &mut Vec<String>) -> Option<()> {
    let map = files.as_object()?;
    if map
        .keys()
        .any(|k| !matches!(k.as_str(), "read" | "write" | "entries"))
    {
        return None;
    }
    let mut grant = false;
    for (key, label) in [("read", "Read"), ("write", "Write")] {
        let paths = map.get(key)?;
        if !paths.is_null() {
            for path in paths.as_array()? {
                if !absolute(path.as_str()?) {
                    return None;
                }
                lines.push(format!("{label}: {path}"));
                grant = true;
            }
        }
    }
    if let Some(entries) = map.get("entries") {
        for entry in entries.as_array()? {
            let path = &entry["path"];
            if entry.as_object()?.len() != 2
                || path.as_object()?.len() != 2
                || path["type"] != "path"
                || !absolute(path["path"].as_str()?)
            {
                return None;
            }
            let label = match entry["access"].as_str()? {
                "read" => "Read",
                "write" => "Write",
                "deny" => "Deny",
                _ => return None,
            };
            lines.push(format!("{label}: {}", path["path"]));
            grant |= label != "Deny";
        }
    }
    grant.then_some(())
}

impl Wait {
    /// Rebuild the exact ask for this callback, independently of any cut
    /// or omitted tool row. No waiting choice broadens a later request.
    pub(super) fn permission(&self, proposals: &[Proposal]) -> Option<PermissionRequest> {
        let mut options = Vec::new();
        let mut choice = |id: &str, label: &str, kind| {
            options.push(PermissionOption {
                id: id.into(),
                label: label.into(),
                kind,
            })
        };
        use PermissionOptionKind::{AllowOnce, RejectOnce};
        let (title, reason, mut body) = match &self.action {
            Action::File { reason } => {
                let proposal = proposals.iter().find(|p| p.item == self.item)?;
                choice("accept", "Apply once", AllowOnce);
                choice("decline", "Decline", RejectOnce);
                choice("cancel", "Cancel turn", RejectOnce);
                ("Apply this edit?", reason, patches(&proposal.changes)?)
            }
            Action::Access(access) => {
                let text = access.describe()?;
                choice("all", "Allow for this turn", AllowOnce);
                if access.network.is_some() && access.files.is_some() {
                    choice("files", "Files only for this turn", AllowOnce);
                    choice("network", "Network only for this turn", AllowOnce);
                }
                choice("decline", "Decline", RejectOnce);
                (
                    "Grant access for this turn?",
                    &access.reason,
                    vec![ToolBody::Text { text }],
                )
            }
            Action::Form(_) => return None,
        };
        if let Some(reason) = reason {
            body.push(ToolBody::Text {
                text: format!("Reason: {}", json!(reason)),
            });
        }
        let title = match &self.child {
            Some(child) => format!(
                "Subagent {} ({}): {title}",
                json!(child),
                json!(self.item.thread)
            ),
            None => title.into(),
        };
        Some(PermissionRequest {
            request_id: self.handle.clone(),
            tool_call: None,
            title,
            locations: Vec::new(),
            body,
            options,
            requested_at_ms: self.observed,
            child: self.child.is_some(),
        })
    }
}
