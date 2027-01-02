//! What to say when one of Claude's hooks blocked a prompt (R-S4ME6).
//!
//! A `UserPromptSubmit` hook can refuse or stop a prompt before Claude
//! reads it. The turn then ends in a success result that looks like an
//! empty reply, so without this the user sees their prompt go nowhere.
//! The SDK documents the shape of that result. It doesn't document the
//! headings Claude puts before the hook's words, so a message without one
//! is shown as it came.
//!
//! A hook can also block a prompt sent while Claude worked. That turn goes
//! on and its result says nothing, so a separate event reports it.

use serde_json::Value;

/// Claude's headings for a hook that blocked the prompt and for one that
/// answered `continue: false`. Seen in Claude Code 2.1.358.
const HEADINGS: [&str; 2] = [
    "UserPromptSubmit operation blocked by hook:\n",
    "Operation stopped by hook: ",
];

/// Claude ends the message with a copy of the prompt after this. It is
/// already on screen right above, and can be long.
const PROMPT_COPY: &str = "Original prompt:";

/// What Claude says for a hook that gave no reason.
const NO_REASON: &str = "Blocked by hook";

/// The most of a reason to show, in characters. The rest can't be seen
/// anywhere, which the maintainer accepted over a fold for it.
const MAX_REASON: usize = 300;

/// The warning for a turn that `result` shows a hook blocked, or None for
/// any other result. The adapter forwards `hook_message` only for the
/// documented shape, with no turn run (`blockFields` in claude-v3.mjs), and
/// older adapters never do. Check everything else it forwards here, since
/// the supervisor decides what a blocked prompt is (R-QDBET). The caller has
/// matched the prompt.
pub(super) fn warning(result: &Value) -> Option<String> {
    let message = result["hook_message"].as_str()?;
    let blocked = result["type"] == "result"
        && result["subtype"] == "success"
        && result["is_error"] == false
        && result["terminal_reason"].is_null()
        && result["local_command"].is_null();
    blocked.then(|| line(message))
}

/// The same warning for a prompt sent during a turn, or None for any other
/// event. The adapter adds the prompt's ID (`blockedFields` in claude-v5.mjs)
/// and the caller has matched it.
pub(super) fn steered_warning(event: &Value) -> Option<String> {
    let message = event["hook_message"].as_str()?;
    (event["type"] == "system" && event["subtype"] == "informational").then(|| line(message))
}

fn line(message: &str) -> String {
    match reason(message) {
        Some(reason) => format!("Blocked by a Claude hook: {reason}"),
        None => "Blocked by a Claude hook.".into(),
    }
}

/// The hook's own words on one line, if it gave any. They are untrusted
/// text from the host. The desktop app escapes them like any other notice.
fn reason(message: &str) -> Option<String> {
    let message = HEADINGS
        .iter()
        .find_map(|heading| message.strip_prefix(heading))
        .unwrap_or(message);
    let line = message
        .lines()
        .take_while(|line| !line.starts_with(PROMPT_COPY))
        .flat_map(str::split_whitespace)
        .collect::<Vec<_>>()
        .join(" ");
    if line.is_empty() || line == NO_REASON {
        return None;
    }
    let Some((cut, _)) = line.char_indices().nth(MAX_REASON) else {
        return Some(line);
    };
    // End at a word, without the punctuation that followed it. A single
    // word longer than the limit can only be cut inside.
    let head = &line[..cut];
    let head = head.rsplit_once(' ').map_or(head, |(words, _)| {
        words.strip_suffix(['.', ',', ';', ':']).unwrap_or(words)
    });
    Some(format!("{head}…"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn result(message: &str) -> Value {
        json!({"type":"result","subtype":"success","is_error":false,"hook_message":message})
    }

    /// Why: these are the results Claude Code 2.1.358 gave for real hooks.
    /// The user should read the hook's words and nothing Claude wrapped
    /// around them.
    ///
    /// Specified: each message gives exactly this line. Without a usable
    /// reason the line says only that a hook blocked the prompt. A heading
    /// counts only at the very start.
    #[test]
    fn the_line_has_only_the_hooks_words() {
        for (message, expected) in [
            (
                "UserPromptSubmit operation blocked by hook:\nThis prompt looks wrong.\nTry another.\n\nOriginal prompt: Hello there",
                "Blocked by a Claude hook: This prompt looks wrong. Try another.",
            ),
            (
                "UserPromptSubmit operation blocked by hook:\nNo copy please.",
                "Blocked by a Claude hook: No copy please.",
            ),
            (
                "UserPromptSubmit operation blocked by hook:\nBlocked by hook\n\nOriginal prompt: Hello there",
                "Blocked by a Claude hook.",
            ),
            (
                "Operation stopped by hook: Stopped by policy.",
                "Blocked by a Claude hook: Stopped by policy.",
            ),
            (
                "Not today.\r\n\tAsk  again\u{a0}later",
                "Blocked by a Claude hook: Not today. Ask again later",
            ),
            (
                "Rule: Operation stopped by hook: x",
                "Blocked by a Claude hook: Rule: Operation stopped by hook: x",
            ),
            (
                "Say why.\nOriginal prompt: a\nOriginal prompt: b\nmore",
                "Blocked by a Claude hook: Say why.",
            ),
            (
                "The Original prompt: line stays",
                "Blocked by a Claude hook: The Original prompt: line stays",
            ),
            (
                "UserPromptSubmit operation blocked by hook:\nOriginal prompt: Hello",
                "Blocked by a Claude hook.",
            ),
            (
                "Rejected. Use this form:\n  Original prompt: <ticket>\nThen retry.",
                "Blocked by a Claude hook: Rejected. Use this form: Original prompt: <ticket> Then retry.",
            ),
            (" \n\t", "Blocked by a Claude hook."),
            ("", "Blocked by a Claude hook."),
            (
                "left\u{202e}right\u{200b}",
                "Blocked by a Claude hook: left\u{202e}right\u{200b}",
            ),
        ] {
            assert_eq!(
                warning(&result(message)).as_deref(),
                Some(expected),
                "{message:?}"
            );
        }
    }

    /// Why: there is no way to see the rest of a cut reason, so the cut has
    /// to be visible and must not leave half a word that reads as another.
    ///
    /// Specified: 300 characters are shown whole. At 301 the line ends at
    /// the last word before the limit, without its punctuation, and with
    /// `…`. One long word is cut at 300. Characters count, not bytes.
    #[test]
    fn a_long_reason_is_cut_at_a_word() {
        let shown = |message: &str| {
            let line = warning(&result(message)).unwrap();
            line.strip_prefix("Blocked by a Claude hook: ")
                .unwrap()
                .to_owned()
        };
        let exact = format!("{} end", "é".repeat(296));
        assert_eq!(exact.chars().count(), 300);
        assert_eq!(shown(&exact), exact);
        assert_eq!(shown(&format!("{exact}s")), format!("{}…", "é".repeat(296)));
        assert_eq!(
            shown(&format!("{}, endless", "a".repeat(295))),
            format!("{}…", "a".repeat(295))
        );
        assert_eq!(shown(&"w".repeat(301)), format!("{}…", "w".repeat(300)));
    }

    /// Why: an empty but ordinary reply must keep its own ending. Calling it
    /// blocked would blame a hook that never ran.
    ///
    /// Specified: with any part of the documented shape missing or
    /// different there is no warning, and neither is there for an adapter
    /// that doesn't report the message.
    #[test]
    fn only_the_documented_shape_is_a_block() {
        assert!(warning(&result("no")).is_some());
        for (field, value) in [
            ("type", json!("assistant")),
            ("subtype", json!("error_during_execution")),
            ("subtype", Value::Null),
            ("is_error", json!(true)),
            ("is_error", Value::Null),
            ("terminal_reason", json!("completed")),
            ("local_command", json!("compact")),
            ("hook_message", Value::Null),
            ("hook_message", json!(["no"])),
        ] {
            let mut other = result("no");
            other[field] = value.clone();
            assert_eq!(warning(&other), None, "{field}: {value}");
        }
    }
}
