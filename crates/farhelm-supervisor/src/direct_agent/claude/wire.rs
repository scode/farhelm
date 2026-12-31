//! Version 1 is the language of a running adapter. A supervisor upgrade
//! changes neither that process nor the bytes still in the host journal.
//! Keep fixtures for each version when adding a new one (R-TA0BV).

use super::super::driver::{Effects, OutboundKind};
use super::super::json::Json;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

pub(super) const VERSION: u8 = 1;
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
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "v1 fixtures cover grants and answers while the driver still denies every request"
    )
)]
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
    },
    // Keep the v1 reset fixture even before the driver can fence the
    // old conversation and issue the command.
    #[cfg(test)]
    Clear {
        session: &'a str,
        id: &'a str,
    },
    Reply {
        id: &'a str,
        #[serde(flatten)]
        decision: Decision<'a>,
    },
    Interrupt,
}

impl Command<'_> {
    /// Compare the saved object independent of serialization order.
    /// The original bytes still own their place in the host input stream.
    pub(super) fn value(&self) -> Result<Value, ()> {
        let mut value = serde_json::to_value(self).map_err(|_| ())?;
        value["v"] = VERSION.into();
        Ok(value)
    }

    /// Use the runtime's normal framing and charge the actual encoded
    /// size, including JSON escapes. A refusal leaves no intent to replay.
    pub(super) fn send(&self, out: &mut Effects, kind: OutboundKind) -> Result<(), ()> {
        out.send(kind, &self.value()?);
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
}

/// The runtime strips LF. Reject duplicate members at any depth before
/// interpreting a request, and never quote a broken line in an error.
pub(super) fn decode(line: &[u8]) -> Option<Frame> {
    if line.len() >= LIMIT || line.contains(&b'\n') {
        return None;
    }
    let mut value = Value::from(serde_json::from_slice::<Json>(line).ok()?);
    let object = value.as_object_mut()?;
    if object.remove("v")? != VERSION || object.contains_key("op") {
        return None;
    }
    serde_json::from_value(value).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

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
            command.send(&mut out, OutboundKind::Protocol).unwrap();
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
            }
            .send(out, OutboundKind::Prompt)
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
        };
        assert!(prompt.send(&mut out, OutboundKind::Prompt).is_err());
        assert!(out.outbound.is_empty());
    }
}
