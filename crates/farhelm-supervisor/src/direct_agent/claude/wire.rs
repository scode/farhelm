//! The running adapter determines the wire version. A supervisor upgrade
//! changes neither that process nor the bytes still in the host journal.
//! Keep fixtures for each version when adding a new one (R-TA0BV).

use super::super::driver::{Effects, OutboundKind};
use super::super::json::Json;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

pub(super) const VERSION: u8 = 5;

/// The first version that takes a prompt while Claude works. It repeats each
/// one when Claude reads it and can move a running tool out of the way.
pub(super) const STEERS: u8 = 5;
const LIMIT: usize = 1024 * 1024;
const _: () = assert!(LIMIT <= agent_host::protocol::MAX_INPUT);

/// A fresh session supplies its own UUID. A resume must instead name the
/// session the SDK reported. Neither case selects the most recent chat.
#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Target<'a> {
    Session(&'a str),
    Resume(&'a str),
}

/// The adapter owns the original tool input. An ordinary grant carries
/// only a callback ID. Only a question response adds user-supplied data.
#[derive(Serialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub(super) enum Decision<'a> {
    Allow,
    Deny,
    Answer {
        answers: &'a BTreeMap<String, String>,
    },
}

/// Each operation has its own payload. In particular a literal prompt
/// cannot request a reset no matter what text the user pasted.
#[derive(Serialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub(super) enum Command<'a> {
    Load {
        root: &'a str,
        cwd: &'a str,
        #[serde(skip_serializing_if = "Option::is_none")]
        resume: Option<&'a str>,
    },
    Open {
        cli: &'a str,
        cwd: &'a str,
        #[serde(flatten)]
        target: Target<'a>,
        mode: &'a str,
        #[serde(skip_serializing_if = "Option::is_none")]
        model: Option<&'a str>,
        #[serde(skip_serializing_if = "Option::is_none")]
        effort: Option<&'a str>,
        #[serde(skip_serializing_if = "Option::is_none")]
        append: Option<&'a str>,
        exclude: &'a [&'a str],
        exclude_isolation: bool,
    },
    Auto,
    Send {
        session: &'a str,
        id: &'a str,
        text: &'a str,
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        synthetic: bool,
    },
    // Only an explicit pane action can ask for command interpretation.
    Clear {
        session: &'a str,
        id: &'a str,
    },
    Compact {
        session: &'a str,
        id: &'a str,
        reply_sequence: u64,
    },
    Summary {
        id: &'a str,
    },
    Reply {
        id: &'a str,
        #[serde(flatten)]
        decision: Decision<'a>,
    },
    Interrupt,
    /// The adapter can have seen the command finish before the
    /// supervisor learns of it. Never fall back to a bare interrupt.
    CompactInterrupt {
        id: &'a str,
    },
    /// Let these running root tools go on in the background, so that Claude
    /// gets to a prompt sent after they started. There is no reply. A tool
    /// that can't move holds the prompt up until it ends.
    Background {
        ids: &'a [&'a str],
    },
}

impl Command<'_> {
    /// Compare the saved object independent of serialization order.
    /// The original bytes still own their place in the host input stream.
    pub(super) fn value(&self, version: u8) -> Result<Value, ()> {
        if version == 1
            && matches!(
                self,
                Self::Compact { .. } | Self::Summary { .. } | Self::CompactInterrupt { .. }
            )
        {
            return Err(());
        }
        if version < STEERS && matches!(self, Self::Background { .. }) {
            return Err(());
        }
        let mut value = serde_json::to_value(self).map_err(|_| ())?;
        value["v"] = version.into();
        Ok(value)
    }

    /// Use the runtime's normal framing and charge the actual encoded
    /// size, including JSON escapes. A refusal leaves no intent to replay.
    pub(super) fn send(
        &self,
        version: u8,
        out: &mut Effects,
        kind: OutboundKind,
    ) -> Result<(), ()> {
        out.send(kind, &self.value(version)?);
        if out.outbound.last().expect("just sent").bytes.len() > LIMIT {
            out.outbound.pop();
            return Err(());
        }
        Ok(())
    }
}

/// A journal entry must be exactly one complete line. A JSON parser
/// alone would accept an extra line break inside the object.
pub(super) fn saved_line(bytes: &[u8]) -> Option<Value> {
    let line = bytes.strip_suffix(b"\n")?;
    if bytes.len() > LIMIT || line.contains(&b'\n') {
        return None;
    }
    serde_json::from_slice::<Json>(line).ok().map(Value::from)
}

/// Counts are optional even on a successful command. Keep a malformed
/// estimate from failing the Query or affecting the launch model check.
#[derive(Debug, Default, Deserialize, PartialEq)]
pub(super) struct Counts {
    #[serde(rename = "totalTokens")]
    pub(super) used: Option<Json>,
    #[serde(rename = "rawMaxTokens")]
    pub(super) size: Option<Json>,
}

/// The outer discriminator is closed. SDK notifications evolve inside
/// Event. A Request stays a separate frame even when its input is malformed
/// so the driver can explicitly refuse it by the adapter's callback ID.
///
/// Keep dynamic data as Json until the driver converts it with Value::from.
/// Deserializing into Value here would let serde_json's raw_value feature
/// interpret a tool's object key as a directive to reparse its contents.
#[derive(Debug, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(super) enum Frame {
    Loaded {
        version: String,
        session: Option<String>,
        cwd: Option<String>,
    },
    LoadFailed {
        reason: String,
    },
    OpenFailed {
        reason: Option<String>,
    },
    Catalog {
        version: Option<String>,
        active: Option<String>,
        hooks: bool,
        models: Vec<Json>,
        clear: bool,
        #[serde(default)]
        compact: bool,
        #[serde(default)]
        summary: bool,
        #[serde(flatten)]
        counts: Counts,
    },
    Mode {
        mode: Option<String>,
        refused: bool,
    },
    Event {
        event: Json,
    },
    Request {
        id: String,
        #[serde(flatten)]
        fields: BTreeMap<String, Json>,
    },
    Withdraw {
        id: String,
    },
    Refused {
        reason: String,
        #[serde(rename = "toolUseID")]
        tool: Option<String>,
        #[serde(rename = "agentID")]
        agent: Option<String>,
    },
    Reply {
        id: String,
        found: bool,
        behavior: Option<String>,
    },
    Interrupt {
        failed: bool,
        queued: Option<Vec<String>>,
    },
    ClearRefused {
        id: String,
    },
    CompactRefused {
        id: String,
    },
    CompactStarted {
        id: String,
    },
    Summary {
        id: String,
        model: Option<String>,
        #[serde(flatten)]
        counts: Counts,
    },
    /// What Claude says it uses for the root, without asking. No level
    /// means that it sends none or that the adapter couldn't tell. A level
    /// never comes without its model.
    Effort {
        model: Option<String>,
        level: Option<String>,
    },
}

/// The runtime strips LF. Reject duplicate members at any depth before
/// interpreting a request, and never quote a broken line in an error.
pub(super) fn decode(version: u8, line: &[u8]) -> Option<Frame> {
    if line.len() >= LIMIT || line.contains(&b'\n') {
        return None;
    }
    let mut value = Value::from(serde_json::from_slice::<Json>(line).ok()?);
    let object = value.as_object_mut()?;
    if object.remove("v")? != version || object.contains_key("op") {
        return None;
    }
    if version == 1
        && matches!(
            value["type"].as_str(),
            Some("summary" | "compact_refused" | "compact_started")
        )
    {
        return None;
    }
    if version < 4 && value["type"] == "effort" {
        return None;
    }
    serde_json::from_value(value).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// The original fixtures describe a surviving v1 child even when
    /// the current supervisor opens new sessions on a newer version.
    fn decode(line: &[u8]) -> Option<Frame> {
        super::decode(1, line)
    }

    /// A supervisor may still speak v1 in another pane. Selecting a version
    /// by a reply's own number would let an old Query acquire commands
    /// it cannot dispatch, including during checkpoint replay. Later
    /// versions keep every command and reply of version 2.
    #[farhelm_testtrace::test]
    fn compact_commands_and_replies_need_version_two() {
        for (request, expected) in [
            (
                Command::Compact {
                    session: "s",
                    id: "c",
                    reply_sequence: 42,
                },
                json!({"v":2,"op":"compact","session":"s","id":"c","reply_sequence":42}),
            ),
            (
                Command::CompactInterrupt { id: "c" },
                json!({"v":2,"op":"compact_interrupt","id":"c"}),
            ),
            (
                Command::Summary { id: "r" },
                json!({"v":2,"op":"summary","id":"r"}),
            ),
        ] {
            assert_eq!(request.value(2).unwrap(), expected);
            for version in [3, 4] {
                let mut current = expected.clone();
                current["v"] = version.into();
                assert_eq!(request.value(version).unwrap(), current);
            }
            assert!(request.value(1).is_err());
        }
        for mut reply in [
            json!({"v":2,"type":"compact_refused","id":"c"}),
            json!({"v":2,"type":"compact_started","id":"c"}),
            json!({"v":2,"type":"summary","id":"r"}),
            json!({"v":2,"type":"summary","id":"r","model":"m","totalTokens":8743,"rawMaxTokens":400000}),
        ] {
            let wire = serde_json::to_vec(&reply).unwrap();
            assert!(super::decode(2, &wire).is_some());
            assert!(super::decode(3, &wire).is_none());
            assert!(decode(&wire).is_none());
            for version in [3, 4] {
                reply["v"] = version.into();
                let wire = serde_json::to_vec(&reply).unwrap();
                assert!(super::decode(version, &wire).is_some());
                assert!(super::decode(2, &wire).is_none());
            }
            reply["v"] = 1.into();
            let wire = serde_json::to_vec(&reply).unwrap();
            assert!(decode(&wire).is_none());
            assert!(super::decode(2, &wire).is_none());
        }
    }

    /// Only version 4 watches Claude's effort. An older adapter that seems
    /// to name one isn't the process we started.
    #[farhelm_testtrace::test]
    fn effort_reports_need_version_four() {
        for level in [Some("high"), None] {
            let report = |version: u8| {
                json!({"v":version,"type":"effort","model":"m","level":level}).to_string()
            };
            assert_eq!(
                super::decode(4, report(4).as_bytes()),
                Some(Frame::Effort {
                    model: Some("m".into()),
                    level: level.map(str::to_owned)
                })
            );
            for old in 1..4 {
                assert_eq!(super::decode(old, report(old).as_bytes()), None);
            }
        }
        // The adapter leaves out what it doesn't know.
        assert_eq!(
            super::decode(4, br#"{"v":4,"type":"effort"}"#),
            Some(Frame::Effort {
                model: None,
                level: None
            })
        );
    }

    /// Frozen v1 input fixtures. A newer driver has to produce the same
    /// operations for a surviving child, even after its executable changes.
    #[farhelm_testtrace::test]
    fn v1_commands() {
        let answers = [("Q".to_owned(), "A".to_owned())].into();
        for (command, expected) in [
            (
                Command::Load {
                    root: "/global",
                    cwd: "/work",
                    resume: None,
                },
                json!({"v":1,"op":"load","root":"/global","cwd":"/work"}),
            ),
            (
                Command::Open {
                    cli: "/bin/claude",
                    cwd: "/work",
                    target: Target::Session("s"),
                    mode: "auto",
                    model: None,
                    effort: None,
                    append: None,
                    exclude: &[],
                    exclude_isolation: true,
                },
                json!({"v":1,"op":"open","cli":"/bin/claude","cwd":"/work","session":"s","mode":"auto","exclude":[],"exclude_isolation":true}),
            ),
            (
                Command::Open {
                    cli: "/bin/claude",
                    cwd: "/work",
                    target: Target::Resume("r"),
                    mode: "bypassPermissions",
                    model: Some("sonnet"),
                    effort: Some("high"),
                    append: Some("context"),
                    exclude: &["CronCreate"],
                    exclude_isolation: true,
                },
                json!({"v":1,"op":"open","cli":"/bin/claude","cwd":"/work","resume":"r","mode":"bypassPermissions","model":"sonnet","effort":"high","append":"context","exclude":["CronCreate"],"exclude_isolation":true}),
            ),
            (Command::Auto, json!({"v":1,"op":"auto"})),
            (
                Command::Send {
                    session: "s",
                    id: "p",
                    text: "/clear",
                    synthetic: false,
                },
                json!({"v":1,"op":"send","session":"s","id":"p","text":"/clear"}),
            ),
            (
                Command::Clear {
                    session: "s",
                    id: "c",
                },
                json!({"v":1,"op":"clear","session":"s","id":"c"}),
            ),
            (
                Command::Reply {
                    id: "a",
                    decision: Decision::Allow,
                },
                json!({"v":1,"op":"reply","id":"a","action":"allow"}),
            ),
            (
                Command::Reply {
                    id: "b",
                    decision: Decision::Deny,
                },
                json!({"v":1,"op":"reply","id":"b","action":"deny"}),
            ),
            (
                Command::Reply {
                    id: "q",
                    decision: Decision::Answer { answers: &answers },
                },
                json!({"v":1,"op":"reply","id":"q","action":"answer","answers":{"Q":"A"}}),
            ),
            (Command::Interrupt, json!({"v":1,"op":"interrupt"})),
        ] {
            let mut out = Effects::default();
            command.send(1, &mut out, OutboundKind::Protocol).unwrap();
            assert_eq!(out.outbound.len(), 1);
            let line = out.outbound[0].bytes.strip_suffix(b"\n").unwrap();
            assert_eq!(serde_json::from_slice::<Value>(line).unwrap(), expected);
        }
    }

    /// Replay can begin at any frame. Pin both request identities and
    /// distinguish a denied callback from a reply that found no callback.
    #[farhelm_testtrace::test]
    fn v1_frames() {
        for (line, expected) in [
            (
                r#"{"v":1,"type":"loaded","version":"0.3.354"}"#,
                Frame::Loaded {
                    version: "0.3.354".into(),
                    session: None,
                    cwd: None,
                },
            ),
            (
                r#"{"v":1,"type":"mode","refused":true}"#,
                Frame::Mode {
                    mode: None,
                    refused: true,
                },
            ),
            (
                r#"{"v":1,"type":"interrupt","failed":true}"#,
                Frame::Interrupt {
                    failed: true,
                    queued: None,
                },
            ),
            (
                r#"{"v":1,"type":"loaded","version":"0.3.354","session":"s","cwd":"/work"}"#,
                Frame::Loaded {
                    version: "0.3.354".into(),
                    session: Some("s".into()),
                    cwd: Some("/work".into()),
                },
            ),
            (
                r#"{"v":1,"type":"open_failed"}"#,
                Frame::OpenFailed { reason: None },
            ),
            (
                r#"{"v":1,"type":"open_failed","reason":"folder"}"#,
                Frame::OpenFailed {
                    reason: Some("folder".into()),
                },
            ),
            (
                r#"{"v":1,"type":"load_failed","reason":"missing"}"#,
                Frame::LoadFailed {
                    reason: "missing".into(),
                },
            ),
            (
                r#"{"v":1,"type":"catalog","version":"2.1.354","active":"m","hooks":true,"models":[{"value":"sonnet","supportsAutoMode":true}],"clear":true}"#,
                Frame::Catalog {
                    active: Some("m".into()),
                    hooks: true,
                    version: Some("2.1.354".into()),
                    models: vec![
                        serde_json::from_value(json!({"value":"sonnet","supportsAutoMode":true}))
                            .unwrap(),
                    ],
                    clear: true,
                    compact: false,
                    summary: false,
                    counts: Counts::default(),
                },
            ),
            (
                r#"{"v":1,"type":"mode","mode":"auto","refused":false}"#,
                Frame::Mode {
                    mode: Some("auto".into()),
                    refused: false,
                },
            ),
            (
                r#"{"v":1,"type":"event","event":{"type":"result","user_message_uuid":"p"}}"#,
                Frame::Event {
                    event: serde_json::from_value(json!({"type":"result","user_message_uuid":"p"}))
                        .unwrap(),
                },
            ),
            (
                r#"{"v":1,"type":"request","id":"a","toolUseID":"t","name":"Write","input":{"path":"x"}}"#,
                Frame::Request {
                    id: "a".into(),
                    fields: serde_json::from_value(
                        json!({"toolUseID":"t","name":"Write","input":{"path":"x"}}),
                    )
                    .unwrap(),
                },
            ),
            (
                r#"{"v":1,"type":"withdraw","id":"a"}"#,
                Frame::Withdraw { id: "a".into() },
            ),
            (
                r#"{"v":1,"type":"refused","toolUseID":"t","agentID":"child","reason":"size"}"#,
                Frame::Refused {
                    tool: Some("t".into()),
                    reason: "size".into(),
                    agent: Some("child".into()),
                },
            ),
            (
                r#"{"v":1,"type":"reply","id":"a","found":false}"#,
                Frame::Reply {
                    id: "a".into(),
                    found: false,
                    behavior: None,
                },
            ),
            (
                r#"{"v":1,"type":"reply","id":"b","found":true,"behavior":"deny"}"#,
                Frame::Reply {
                    id: "b".into(),
                    found: true,
                    behavior: Some("deny".into()),
                },
            ),
            (
                r#"{"v":1,"type":"interrupt","failed":false,"queued":["p"]}"#,
                Frame::Interrupt {
                    failed: false,
                    queued: Some(vec!["p".into()]),
                },
            ),
            (
                r#"{"v":1,"type":"clear_refused","id":"c"}"#,
                Frame::ClearRefused { id: "c".into() },
            ),
        ] {
            assert_eq!(decode(line.as_bytes()), Some(expected));
        }
    }

    /// The adapter grants the original input. Even a key with special
    /// meaning to the JSON library must reach the approval unchanged.
    #[farhelm_testtrace::test]
    fn preserves_literal_tool_input() {
        let line = br#"{"v":1,"type":"request","id":"a","input":{"nested":{"$serde_json::private::RawValue":"true"}}}"#;
        let Some(Frame::Request { mut fields, .. }) = decode(line) else {
            panic!("expected a request")
        };
        let input = Value::from(fields.remove("input").unwrap());
        assert_eq!(input["nested"]["$serde_json::private::RawValue"], "true");
    }

    /// A prompt can fill the last byte before LF. Refusing one more
    /// byte must leave previously queued messages intact.
    #[farhelm_testtrace::test]
    fn outbound_limit_includes_lf() {
        let mut out = Effects::default();
        let send = |text: &str, out: &mut Effects| {
            Command::Send {
                session: "s",
                id: "p",
                text,
                synthetic: false,
            }
            .send(1, out, OutboundKind::Prompt)
        };
        send("", &mut out).unwrap();
        let mut text = "x".repeat(LIMIT - out.outbound.pop().unwrap().bytes.len());
        send(&text, &mut out).unwrap();
        text.push('x');
        assert!(send(&text, &mut out).is_err());
        assert_eq!(out.outbound.len(), 1);
        assert_eq!(out.outbound[0].bytes.len(), LIMIT);
        assert_eq!(out.outbound[0].bytes.last(), Some(&b'\n'));
    }

    /// Neither ambiguous grants nor messages outside the negotiated
    /// protocol may enter the driver's state.
    #[farhelm_testtrace::test]
    fn rejects_ambiguous_or_unrepresentable_frames() {
        for line in [
            r#"{"v":1,"type":"request","id":"a","input":{"path":"x","path":"y"}}"#,
            r#"{"v":1,"type":"withdraw","id":"a","id":"b"}"#,
            r#"{"v":1,"type":"withdraw","id":"a","op":"reply"}"#,
            r#"{"v":2,"type":"withdraw","id":"a"}"#,
            r#"{"type":"withdraw","id":"a"}"#,
            r#"{"v":1,"type":"other"}"#,
        ] {
            assert!(decode(line.as_bytes()).is_none());
        }
        let mut line = br#"{"v":1,"type":"withdraw","id":"a"}"#.to_vec();
        line.resize(LIMIT - 1, b' ');
        assert!(decode(&line).is_some());
        line.push(b' ');
        assert!(decode(&line).is_none());

        let mut out = Effects::default();
        let prompt = Command::Send {
            session: "s",
            id: "p",
            text: &"\0".repeat(LIMIT / 4),
            synthetic: false,
        };
        assert!(prompt.send(1, &mut out, OutboundKind::Prompt).is_err());
        assert!(out.outbound.is_empty());
    }
}
