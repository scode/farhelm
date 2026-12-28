//! Codex can start optional MCP servers before answering thread/start.
//! Hold their warnings until the opening reply says which thread owns
//! the transcript. A retry can resolve a failure even in that interval.

use std::collections::VecDeque;

use farhelm_proto::text;
use sha2::{Digest, Sha256};

use super::*;

pub(super) const STARTUP: &str = "mcpServer/startupStatus/updated";
const MAX_FAILURES: usize = 64;
const MAX_LABEL: usize = 96;
const HIDDEN_NAME: &str = "(name hidden)";

/// The registration scope and server name can both be long or private.
/// Keep a fixed-size identity for the pair and only a short display label.
/// The thread stays separate so we can select a candidate at commit.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Failure {
    thread: String,
    server: [u8; 32],
    label: String,
    sign_in: bool,
}

impl Failure {
    /// Only the structured failure reason can suggest signing in.
    /// The server's error string may contain credentials.
    fn publish(&self, out: &mut Effects) {
        let advice = if self.sign_in {
            "Sign in to the server again."
        } else {
            "Check the server's configuration."
        };
        let article = if self.label == HIDDEN_NAME { "An " } else { "" };
        out.notice(
            NoticeKind::Warning,
            format!("{article}MCP server {} didn't start. {advice}", self.label),
        );
    }
}

/// One entry per failed attempt. Repeated failures don't refresh the
/// eviction order. The same bound applies before and after opening.
#[derive(Debug, Default, Serialize, Deserialize)]
pub(super) struct Failures(VecDeque<Failure>);

impl Failures {
    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Return false for unfamiliar states so the root still gets the
    /// compatibility notice. A candidate has no transcript to write to.
    /// The driver sees no more reports after exit or protocol failure.
    /// Before exit it cannot distinguish a shutdown signal from ordinary
    /// operation. A turn interrupt alone does not stop a server.
    pub(super) fn observe(
        &mut self,
        thread: &str,
        params: &Value,
        out: Option<&mut Effects>,
    ) -> bool {
        let failed = match params["status"].as_str() {
            Some("starting" | "ready") => false,
            Some("failed" | "cancelled") => true,
            _ => return false,
        };
        let Some(name) = params["name"].as_str() else {
            return false;
        };
        if validate_named_conversation(thread).is_err() {
            return false;
        }
        // Length-prefix the scope so a separator in either field can't
        // alias two servers. A null scope differs from an empty one.
        let scope = match &params["environmentId"] {
            Value::Null => None,
            Value::String(id) => Some(id.as_str()),
            _ => return false,
        };
        let server: [u8; 32] = Sha256::new()
            .chain_update(scope.map_or(u64::MAX, |s| s.len() as u64).to_be_bytes())
            .chain_update(scope.unwrap_or_default())
            .chain_update(name)
            .finalize()
            .into();
        if let Some(index) = self
            .0
            .iter()
            .position(|f| f.thread == thread && f.server == server)
        {
            if !failed {
                self.0.remove(index);
            }
        } else if failed {
            let failure = Failure {
                thread: thread.to_owned(),
                server,
                label: server_label(name),
                sign_in: params["failureReason"] == "reauthenticationRequired",
            };
            if let Some(out) = out {
                failure.publish(out);
            }
            if self.0.len() == MAX_FAILURES {
                self.0.pop_front();
            }
            self.0.push_back(failure);
        }
        true
    }

    /// Restored candidates can still produce a notice. Apply the same
    /// display and identity bounds as on a live stream.
    fn valid(&self, accepts: impl Fn(&str) -> bool) -> bool {
        self.0.len() <= MAX_FAILURES
            && self.0.iter().enumerate().all(|(i, f)| {
                accepts(&f.thread)
                    && validate_named_conversation(&f.thread).is_ok()
                    && f.label.len() <= MAX_LABEL
                    && !text::needs_spelling_out(&f.label)
                    && !f.label.trim().is_empty()
                    && !self
                        .0
                        .iter()
                        .take(i)
                        .any(|p| p.server == f.server && p.thread == f.thread)
            })
    }
}

impl CodexDriver {
    /// The config read for a clear has no candidate yet. While it is
    /// pending, another thread's startup still belongs to that thread.
    pub(super) fn opening_thread(&self) -> bool {
        self.pending
            .iter()
            .any(|p| matches!(p.call, Call::Start | Call::Resume | Call::ClearStart))
    }

    /// A restored failure must belong on exactly one side of the switch.
    pub(super) fn validate_mcp_failures(&self) -> Result<(), String> {
        let current = |thread: &str| self.root.as_deref() == Some(thread);
        if !self.mcp_failures.valid(current)
            || !self
                .early_mcp_failures
                .valid(|id| !current(id) && self.opening_thread())
        {
            return Err("Invalid Codex MCP startup failures".into());
        }
        Ok(())
    }

    /// Commit only the winning thread's attempts. These have now been
    /// shown, so a duplicate after the reply must stay quiet.
    pub(super) fn publish_mcp_failures(&mut self, root: &str, out: &mut Effects) {
        self.mcp_failures = std::mem::take(&mut self.early_mcp_failures);
        self.mcp_failures.0.retain(|f| f.thread == root);
        for failure in &self.mcp_failures.0 {
            failure.publish(out);
        }
    }
}

/// Use only identifier-like names as labels. In particular a path or
/// an sk- prefix is a reason to withhold the name.
fn server_label(name: &str) -> String {
    if name.is_empty()
        || text::needs_spelling_out(name)
        || name.starts_with("sk-")
        || !name
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '.'))
    {
        return HIDDEN_NAME.into();
    }
    clamp_text(name, MAX_LABEL)
}

/// Codex documents this field as a concise warning for the user. Limit
/// it to plain prose and withhold common credential forms. No syntax
/// check can identify arbitrary secrets embedded in ordinary words.
/// Never forward the rest of the notification or log its message.
pub(super) fn warning(params: &Value) -> String {
    if let Some(message) = params["message"].as_str()
        && message.len() <= MAX_DETAIL
        && !message.trim().is_empty()
        && !text::needs_spelling_out(message)
        && message
            .chars()
            .all(|c| c.is_alphanumeric() || " .,'!?()-`:;%\"‘’“”".contains(c))
        && message.split_whitespace().all(|word| word.len() <= 48)
        && !message.split(|c: char| !c.is_alphanumeric()).any(|word| {
            ["bearer", "token", "password", "secret", "key", "sk"]
                .iter()
                .any(|s| word.eq_ignore_ascii_case(s))
        })
    {
        return format!("Codex warning — {}", clamp_text(message, 512));
    }
    "Codex sent a warning. Farhelm hid the details because they may contain sensitive information."
        .into()
}

/// Log only whole, short names in the app server's slash-separated
/// spelling. Clipping an arbitrary string might expose part of a path
/// or credential and could make it look like an actual method.
pub(super) fn method_label(method: &str) -> &str {
    if method.len() <= 64
        && method.split('/').all(|segment| {
            segment
                .as_bytes()
                .first()
                .is_some_and(u8::is_ascii_lowercase)
                && segment.len() <= 32
                && segment.bytes().all(|b| b.is_ascii_alphabetic())
        })
    {
        method
    } else {
        "unknown"
    }
}
