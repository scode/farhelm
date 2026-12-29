//! A tool drawer shows the last reported body. Keep just enough of a
//! running call's output to replace it on each update. File patches are
//! full replacements already, so they need no copy in the driver.

use farhelm_proto::direct_agent::{PatchStatus, ToolBody, ToolKind, ToolLocation, ToolOutcome};
use serde_json::Value;

use super::{Effects, Event, Item, Kind, NoticeKind, patches};
use crate::direct_agent::transcript::{
    MAX_KEPT_LABEL, clamp_label, clamp_text, fit_body, fit_locations,
};

pub(super) const MAX_COMMAND: usize = 8 * 1024;
const MAX_TAIL: usize = 8 * 1024;
const CUT: &str = "[earlier output omitted]\n";

impl Item {
    pub(super) fn call_id(&self, run_tag: u64) -> String {
        format!("c{run_tag:016x}-{}", self.number)
    }

    /// A completion without a start still has a title and action, but
    /// neither endpoint of the elapsed interval was observed. An update
    /// before the finish also picks up a final image path or search query.
    pub(super) fn tool(
        &mut self,
        run_tag: u64,
        item: &Value,
        new: bool,
        done: bool,
        room: usize,
        out: &mut Effects,
    ) {
        let id = self.call_id(run_tag);
        let (kind, title, paths) = header(item);
        let title = clamp_label(&title);
        let locations = fit_locations(
            paths
                .into_iter()
                .map(|path| ToolLocation {
                    path: path.into(),
                    line: None,
                })
                .collect(),
        );
        let outcome = outcome(item);
        let body = match self.kind {
            Kind::Command => {
                let command = item["command"].as_str().filter(|s| *s != title);
                if !done {
                    // If there isn't room to improve on the title,
                    // its own cut marker already covers the omission.
                    let limit = MAX_COMMAND.min(room - self.output.len());
                    self.command = command
                        .filter(|_| limit > MAX_KEPT_LABEL)
                        .map(|s| clamp_text(s, limit))
                        .unwrap_or_default();
                }
                // The final snapshot can use the full drawer allowance.
                self.command_body(
                    if done {
                        command.unwrap_or_default()
                    } else {
                        &self.command
                    },
                    item["aggregatedOutput"].as_str(),
                )
            }
            Kind::File => {
                let status = if !done {
                    PatchStatus::Proposed
                } else if outcome == ToolOutcome::Completed {
                    PatchStatus::Applied
                } else {
                    PatchStatus::Failed
                };
                let mut parts = file_body(&item["changes"], status, out);
                if let Some(text) = self.tail() {
                    parts.push(ToolBody::Text { text });
                }
                parts
            }
            _ => details(item),
        };
        // The first event supplies the header of an orphan. Don't
        // duplicate its entire body immediately before the finish.
        let (parts, diff_totals, omitted_parts) = fit_body(body);
        if new {
            out.event(Event::ToolCallStarted {
                id: id.clone(),
                kind,
                title,
                locations,
                started_at_ms: self.started_at_ms,
                body: if done { vec![] } else { parts.clone() },
                diff_totals: if done { None } else { diff_totals },
                omitted_parts: if done { 0 } else { omitted_parts },
            });
        } else {
            out.event(Event::ToolCallUpdated {
                id: id.clone(),
                title: Some(title),
                locations: Some(locations),
                body: (!done).then(|| parts.clone()),
                diff_totals: if done { None } else { diff_totals },
                omitted_parts: if done { 0 } else { omitted_parts },
            });
        }
        if done {
            let exit_code = (self.kind == Kind::Command)
                .then(|| {
                    item["exitCode"]
                        .as_i64()
                        .and_then(|code| i32::try_from(code).ok())
                })
                .flatten();
            out.event(Event::ToolCallFinished {
                id,
                outcome,
                exit_code,
                finished_at_ms: if new { None } else { out.event_time },
                body: Some(parts),
                diff_totals,
                omitted_parts,
            });
        }
    }

    /// A delta replaces the whole drawer. Keep any command that
    /// didn't fit the title ahead of the changing output.
    fn command_body(&self, command: &str, aggregate: Option<&str>) -> Vec<ToolBody> {
        let mut body = Vec::new();
        if !command.is_empty() {
            body.push(ToolBody::Text {
                text: command.into(),
            });
        }
        // Keep raw deltas across checkpoints so a later delta can finish
        // an escape or a progress overwrite. A front cut through an escape
        // can leave its suffix visible. Never guess what was cut (R-TVR0D).
        if aggregate.is_some() || self.output_cut || !self.output.is_empty() {
            let mut text = crate::direct_agent::ansi::output(aggregate.unwrap_or(&self.output));
            if aggregate.is_none() && self.output_cut {
                text.insert_str(0, CUT);
            }
            body.push(ToolBody::Text { text });
        }
        body
    }

    /// Keep the marker out of the checkpoint. Otherwise it could itself
    /// be cut or repeated when another delta arrives.
    fn tail(&self) -> Option<String> {
        if self.output_cut {
            Some(format!("{CUT}{}", self.output))
        } else {
            (!self.output.is_empty()).then(|| self.output.clone())
        }
    }

    /// A delta never replaces the action under review. File apply output
    /// is separate from the proposed patch and travels with the next
    /// patch or finish. Don't echo potentially sensitive terminal input.
    pub(super) fn tool_delta(
        &mut self,
        run_tag: u64,
        method: &str,
        params: &Value,
        room: usize,
        out: &mut Effects,
    ) {
        let body = match (self.kind, method) {
            (Kind::Command, "item/commandExecution/outputDelta")
            | (Kind::File, "item/fileChange/outputDelta") => {
                let Some(delta) = params["delta"].as_str() else {
                    return;
                };
                self.append_output(delta, room);
                if self.kind == Kind::File {
                    return;
                }
                self.command_body(&self.command, None)
            }
            (Kind::Command, "item/commandExecution/terminalInteraction") => {
                self.append_output("\n[terminal interaction]\n", room);
                self.command_body(&self.command, None)
            }
            (Kind::File, "item/fileChange/patchUpdated") => {
                let mut parts = file_body(&params["changes"], PatchStatus::Proposed, out);
                if let Some(text) = self.tail() {
                    parts.push(ToolBody::Text { text });
                }
                parts
            }
            (Kind::Mcp, "item/mcpToolCall/progress") => {
                let Some(message) = params["message"].as_str() else {
                    return;
                };
                vec![ToolBody::Text {
                    text: message.into(),
                }]
            }
            _ => return,
        };
        let (body, diff_totals, omitted_parts) = fit_body(body);
        out.event(Event::ToolCallUpdated {
            id: self.call_id(run_tag),
            title: None,
            locations: None,
            body: Some(body),
            diff_totals,
            omitted_parts,
        });
    }

    /// Keep the latest output even when one delta fills the drawer. The
    /// marker counts against the displayed tail limit even though only a
    /// flag goes into the checkpoint. Copy the suffix into a new string so
    /// it can't pin a whole stdout line.
    fn append_output(&mut self, delta: &str, room: usize) {
        let available = room - self.command.len();
        if self.output.len() + delta.len() > available.min(MAX_TAIL) {
            self.output_cut = true;
        }
        let limit = available.min(if self.output_cut {
            MAX_TAIL - CUT.len()
        } else {
            MAX_TAIL
        });
        if self.output.len() + delta.len() <= limit {
            self.output.push_str(delta);
        } else if delta.len() >= limit {
            self.output = delta[delta.ceil_char_boundary(delta.len() - limit)..].to_owned();
        } else {
            let joined = format!("{}{delta}", self.output);
            let start = joined.ceil_char_boundary(joined.len() - limit);
            self.output = joined[start..].to_owned();
        }
    }
}

/// If any part is unreadable, an earlier proposal is no longer a
/// trustworthy account of what changed. Replace it, including on failure.
fn file_body(changes: &Value, status: PatchStatus, out: &mut Effects) -> Vec<ToolBody> {
    patches(changes, status).unwrap_or_else(|| {
        out.notice(
            NoticeKind::Warning,
            "Farhelm couldn't display the changes Codex reported.".into(),
        );
        vec![]
    })
}

/// Only the structured action of an unambiguous command can make it a
/// read or search. The command line itself is solely for display.
fn header(item: &Value) -> (ToolKind, String, Vec<&str>) {
    let mut paths = Vec::new();
    let tool = item["tool"].as_str().unwrap_or("tool");
    let nonblank = |field: &str| item[field].as_str().filter(|s| !s.trim().is_empty());
    let (kind, title) = match item["type"].as_str().unwrap_or_default() {
        "commandExecution" => {
            let mut kind = ToolKind::Execute;
            if let Some([action]) = item["commandActions"].as_array().map(Vec::as_slice) {
                kind = match action["type"].as_str() {
                    Some("read") => ToolKind::Read,
                    Some("search" | "listFiles") => ToolKind::Search,
                    _ => ToolKind::Execute,
                };
                paths.extend(action["path"].as_str());
            }
            // A relative action path needs the directory in which Codex ran the command.
            paths.extend(item["cwd"].as_str());
            (
                kind,
                item["command"].as_str().unwrap_or("Run command").into(),
            )
        }
        "fileChange" => (ToolKind::Edit, "Change files".into()),
        "mcpToolCall" => (
            ToolKind::Other,
            format!("{} · {tool}", item["server"].as_str().unwrap_or("MCP")),
        ),
        "dynamicToolCall" => (ToolKind::Other, tool.into()),
        "webSearch" => {
            let title = match nonblank("query") {
                Some(query) => format!("Search the web for {query}"),
                None => "Search the web".into(),
            };
            (ToolKind::Fetch, title)
        }
        "imageView" => {
            paths.extend(item["path"].as_str());
            (ToolKind::Read, "View image".into())
        }
        "imageGeneration" => {
            paths.extend(item["savedPath"].as_str());
            (ToolKind::Other, "Generate image".into())
        }
        "collabAgentToolCall" => (ToolKind::Other, format!("Subagent · {tool}")),
        "subAgentActivity" => {
            let title = match (nonblank("kind"), nonblank("agentPath")) {
                (Some(kind), Some(path)) => format!("Subagent {kind} · {path}"),
                (Some(kind), None) => format!("Subagent {kind}"),
                (None, Some(path)) => format!("Subagent · {path}"),
                (None, None) => "Subagent".into(),
            };
            (ToolKind::Other, title)
        }
        "sleep" => (ToolKind::Other, "Wait".into()),
        "hookPrompt" => (ToolKind::Other, "Run hook".into()),
        "enteredReviewMode" => (ToolKind::Other, "Enter review mode".into()),
        "exitedReviewMode" => (ToolKind::Other, "Leave review mode".into()),
        _ => (ToolKind::Other, "Compact context".into()),
    };
    (kind, title, paths)
}

/// Only a reported successful change can be called applied. For items
/// without a status (e.g. image view) completion is all Codex reports.
fn outcome(item: &Value) -> ToolOutcome {
    match item["status"].as_str() {
        Some("declined" | "interrupted") => ToolOutcome::Cancelled,
        _ if item["success"] == false || !item["failure"].is_null() => ToolOutcome::Failed,
        Some("completed") => ToolOutcome::Completed,
        None if !matches!(
            item["type"].as_str(),
            Some(
                "fileChange"
                    | "commandExecution"
                    | "mcpToolCall"
                    | "dynamicToolCall"
                    | "collabAgentToolCall"
                    | "imageGeneration"
            )
        ) =>
        {
            ToolOutcome::Completed
        }
        _ => ToolOutcome::Failed,
    }
}

/// Allowlist textual tool results. Opaque result objects, image bytes,
/// MCP metadata, arguments and messages from child threads stay private.
fn details(item: &Value) -> Vec<ToolBody> {
    let mut body = Vec::new();
    let mut add = |text: &str| {
        body.push(ToolBody::Text {
            text: text.to_owned(),
        })
    };
    match item["type"].as_str() {
        Some("mcpToolCall" | "dynamicToolCall") => {
            if let Some(error) = item["error"]["message"].as_str() {
                add(error);
            }
            if let Some(parts) = item["result"]["content"]
                .as_array()
                .or_else(|| item["contentItems"].as_array())
            {
                for part in parts {
                    if matches!(part["type"].as_str(), Some("text" | "inputText"))
                        && let Some(text) = part["text"].as_str()
                    {
                        add(text);
                    }
                }
            }
        }
        Some("webSearch") => {
            for field in ["url", "pattern"] {
                if let Some(value) = item["action"][field].as_str() {
                    add(value);
                }
            }
        }
        _ => {}
    }
    body
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A checkpoint may bisect a repaint or an escape. Only the drawer
    /// sees the cleaned stream, and neither path can rewrite the command.
    #[test]
    fn command_output_survives_split_progress_and_style() {
        let mut item = Item {
            key: "k".into(),
            number: 1,
            kind: Kind::Command,
            revision: 0,
            parts: 0,
            preview_cut: false,
            closed: false,
            started_at_ms: None,
            command: "raw\r\x1b[31m".into(),
            output_cut: false,
            output: String::new(),
        };
        let text = |s: &str| ToolBody::Text { text: s.to_owned() };
        for delta in ["10%\r", "20%\x1b[3", "1m!"] {
            item.append_output(delta, MAX_TAIL);
            item = serde_json::from_value(serde_json::to_value(&item).unwrap()).unwrap();
        }
        assert_eq!(item.tail().unwrap(), "10%\r20%\x1b[31m!");
        assert_eq!(
            item.command_body(&item.command, None),
            [text("raw\r\x1b[31m"), text("20%!")]
        );
        item.output_cut = true;
        assert_eq!(item.command_body("", None), [text(&format!("{CUT}20%!"))]);
        assert_eq!(
            item.command_body("", Some("start\r\x1b[2Kdone")),
            [text("done")]
        );
    }
}
