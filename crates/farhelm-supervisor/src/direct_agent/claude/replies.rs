//! Join streamed text to the SDK's completed assistant blocks. A
//! message ID covers several blocks. Only the stream has indexes,
//! and Claude can publish a completion before the corresponding stop.
//! Keep the text in the transcript. All we need here are the joins.

use super::{Effects, INVALID, NoticeKind, valid};
use farhelm_proto::direct_agent::DirectAgentOutput as Event;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::VecDeque;

const LIMIT: usize = 256;
// Like Codex, leave room for the runtime to split a frame into appends.
const STEP: u64 = 256;

/// Claude reports a missing sign-in and a rejected key or token alike, so
/// the advice has to cover both. An API endpoint set in Farhelm wins over
/// any sign-in made on the host.
///
/// Claude keeps a Mac's sign-in in the login keychain. A remote Mac's
/// supervisor is a launchd Background job, which can't read or write that
/// keychain, so Claude working for someone at that Mac proves nothing. Our
/// terminals run under the same limit as the session. Claude's docs say it
/// saves the sign-in to a file when the keychain refuses, which we haven't
/// checked with a real account. The supervisor can't tell whether its Mac
/// is remote, so the text names the case.
const SIGN_IN: &str = if cfg!(target_os = "macos") {
    "Claude Code isn't signed in on this host, or its sign-in was rejected. Open a terminal tab, run claude auth login, then Restart this session. On a remote Mac, do this even if Claude already works when you use that Mac directly. If you use an API key or API endpoint, check that instead."
} else {
    "Claude Code isn't signed in on this host, or its sign-in was rejected. Open a terminal tab, run claude auth login, then Restart this session. If you use an API key or API endpoint, check that instead."
};

/// An opening with no text still occupies a position in completion
/// order. A stop closes the delta channel but leaves that position.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Partial {
    index: u64,
    item: u64,
    open: bool,
    visible: bool,
}

/// Keep a stopped stream around for completions until a new
/// message, retry or result retires it.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Attempt {
    message: String,
    stopped: bool,
    pending: VecDeque<Partial>,
}

/// Supersession names a normalized SDK event, not a model message.
/// Retain each item's owner separately from the much busier delta log.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Completed {
    uuid: String,
    item: u64,
}

/// The counters belong to the run. Retiring an attempt, including on
/// a retry, must never recycle an item ID or roll back its revision.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Replies {
    last: u64,
    revision: u64,
    attempt: Option<Attempt>,
    recent: VecDeque<String>,
    completed: VecDeque<Completed>,
}

impl Replies {
    /// Keep the pre-streaming checkpoint representation until use.
    pub(super) fn is_empty(&self) -> bool {
        self.last == 0 && self.recent.is_empty() && self.attempt.is_none()
    }

    /// Reject saved aliases before an incoming completion can replace
    /// the wrong row. The same event may own multiple completed rows.
    pub(super) fn validate(&self) -> Result<(), &'static str> {
        let mut items = std::collections::HashSet::new();
        let mut unique = |item| item > 0 && item <= self.last && items.insert(item);
        if self.recent.len() > LIMIT
            || self.recent.iter().any(|id| !valid(id))
            || self.completed.len() > LIMIT
            || self
                .completed
                .iter()
                .any(|c| !valid(&c.uuid) || !unique(c.item))
            || !self.revision.is_multiple_of(STEP)
        {
            return Err(INVALID);
        }
        if let Some(a) = &self.attempt {
            let mut indexes = std::collections::HashSet::new();
            if !valid(&a.message)
                || a.pending.len() > LIMIT
                || a.pending
                    .iter()
                    .any(|p| !unique(p.item) || !indexes.insert(p.index))
            {
                return Err(INVALID);
            }
        }
        Ok(())
    }

    /// Host replay uses byte positions. Also suppress recent SDK
    /// duplicates, including finals whose deltas have aged out.
    pub(super) fn accept(&mut self, e: &Value) -> Result<bool, &'static str> {
        let retry = e["type"] == "system" && e["subtype"] == "api_retry";
        if !retry && !matches!(e["type"].as_str(), Some("assistant" | "stream_event")) {
            return Ok(true);
        }
        // A replayed retry would retire the new attempt's preview.
        if !self.remember(e)? {
            return Ok(false);
        }
        // A trailing stop or delta can't establish a new turn.
        Ok(retry
            || e["type"] == "assistant"
            || e["kind"] == "message_start"
            || self.attempt.as_ref().is_some_and(|a| !a.stopped))
    }

    /// The SDK gives retry notices their own event IDs, including
    /// child retries which never pass through the root text stream.
    pub(super) fn remember(&mut self, e: &Value) -> Result<bool, &'static str> {
        let id = e["uuid"].as_str().filter(|s| valid(s)).ok_or(INVALID)?;
        if self.recent.iter().any(|s| s == id) || self.completed.iter().any(|c| c.uuid == id) {
            return Ok(false);
        }
        if self.recent.len() == LIMIT {
            self.recent.pop_front();
        }
        self.recent.push_back(id.into());
        Ok(true)
    }

    /// Leave interrupted output readable but distinguish it from a
    /// completed answer, even if no SDK abort message made it through.
    pub(super) fn finish(&mut self, out: &mut Effects) {
        if self
            .attempt
            .take()
            .is_some_and(|a| a.pending.iter().any(|p| p.visible))
        {
            out.notice(
                NoticeKind::Warning,
                "Claude's reply may be incomplete.".into(),
            );
        }
    }

    /// Project accepted root events only. A result closes the stream
    /// but its result text would repeat the assistant's answer.
    pub(super) fn observe(
        &mut self,
        run: u64,
        e: &Value,
        out: &mut Effects,
    ) -> Result<(), &'static str> {
        match e["type"].as_str() {
            Some("stream_event") => self.stream(run, e, out)?,
            Some("assistant") => {
                self.withdraw(run, &e["supersedes"], out)?;
                if e["error"].is_null() {
                    // An unstreamed answer can follow a stopped preview.
                    // Don't end a still-streaming message on that evidence.
                    if self.attempt.as_ref().is_some_and(|a| {
                        a.stopped && e["message_id"].as_str().is_some_and(|id| id != a.message)
                    }) {
                        self.finish(out);
                    }
                    for block in e["blocks"].as_array().ok_or(INVALID)? {
                        if block["type"] == "text" {
                            self.complete(run, e, block, out)?;
                        }
                    }
                }
                // The result only calls this a failed model request. Name
                // what the user can fix before it closes the turn.
                if e["error"] == "authentication_failed" {
                    out.notice(NoticeKind::Error, SIGN_IN.into());
                }
                if e["aborted"] == true {
                    self.finish(out);
                    out.notice(
                        NoticeKind::Warning,
                        "Claude stopped partway through its reply.".into(),
                    );
                }
            }
            Some("system") if e["subtype"] == "model_refusal_fallback" => {
                // A side question's fallback can arrive without child
                // attribution while an unrelated root answer streams.
                self.withdraw(run, &e["retracted_message_uuids"], out)?;
            }
            Some("system") if e["subtype"] == "api_retry" => {
                self.finish(out);
                let message = if e["waiting_for_limit"] == true {
                    "Claude is waiting for a usage limit to reset before it retries."
                } else {
                    "Claude is retrying the request."
                };
                out.notice(NoticeKind::Info, message.into());
            }
            _ => {}
        }
        Ok(())
    }

    /// Only message_start identifies the stream. Subsequent indexes
    /// have meaning within that attempt alone.
    fn stream(&mut self, run: u64, e: &Value, out: &mut Effects) -> Result<(), &'static str> {
        let kind = e["kind"].as_str().ok_or(INVALID)?;
        if kind == "message_start" {
            self.finish(out);
            self.attempt = Some(Attempt {
                message: e["message_id"]
                    .as_str()
                    .filter(|s| valid(s))
                    .ok_or(INVALID)?
                    .into(),
                stopped: false,
                pending: VecDeque::new(),
            });
            return Ok(());
        }
        let Some(a) = self.attempt.as_mut().filter(|a| !a.stopped) else {
            return Ok(());
        };
        if kind == "message_stop" {
            a.stopped = true;
            return Ok(());
        }
        let Some(index) = e["index"].as_u64() else {
            return Ok(());
        };
        if kind == "content_block_start" {
            if e["text"].is_null() && e["omitted"] != true {
                return Ok(());
            }
            if a.pending.len() == LIMIT || a.pending.iter().any(|p| p.index == index) {
                return Err(INVALID);
            }
            self.last = self.last.checked_add(1).ok_or(INVALID)?;
            a.pending.push_back(Partial {
                index,
                item: self.last,
                open: true,
                visible: false,
            });
        }
        let Some(p) = a.pending.iter_mut().find(|p| p.index == index && p.open) else {
            return Ok(());
        };
        if kind == "content_block_stop" {
            p.open = false;
        } else if matches!(kind, "content_block_start" | "content_block_delta") {
            if e["omitted"] == true {
                p.open = false;
                out.notice(
                    NoticeKind::Warning,
                    "Part of Claude's reply was too large to show.".into(),
                );
            } else if let Some(text) = e["text"].as_str().filter(|t| !t.is_empty()) {
                if !p.visible {
                    out.first_append = Some(out.events.len());
                    p.visible = true;
                }
                let item = p.item;
                self.emit(run, item, false, text, out)?;
            }
        }
        Ok(())
    }

    /// A final without a matching stream is an independent answer.
    /// In particular, two identical texts needn't be the same block.
    fn complete(
        &mut self,
        run: u64,
        e: &Value,
        block: &Value,
        out: &mut Effects,
    ) -> Result<(), &'static str> {
        let partial = self
            .attempt
            .as_mut()
            .filter(|a| e["message_id"] == a.message)
            .and_then(|a| a.pending.pop_front());
        let visible = partial.as_ref().is_some_and(|p| p.visible);
        let item = if let Some(p) = partial {
            p.item
        } else {
            self.last = self.last.checked_add(1).ok_or(INVALID)?;
            self.last
        };
        if block["omitted"] == true {
            // Omission isn't a withdrawal. Keep the preview and its
            // association in case Claude later retracts this message.
            out.notice(
                NoticeKind::Warning,
                "Claude's complete reply was too large to show.".into(),
            );
            if !visible {
                return Ok(());
            }
        } else {
            let text = block["text"].as_str().ok_or(INVALID)?;
            if !text.is_empty() || visible {
                self.emit(run, item, true, text, out)?;
            }
            if text.is_empty() {
                return Ok(());
            }
        }
        if self.completed.len() == LIMIT {
            self.completed.pop_front();
        }
        self.completed.push_back(Completed {
            uuid: e["uuid"].as_str().ok_or(INVALID)?.into(),
            item,
        });
        Ok(())
    }

    /// The same retraction can be reported by both the fallback
    /// notification and the next answer. Withdraw each item once.
    fn withdraw(&mut self, run: u64, ids: &Value, out: &mut Effects) -> Result<(), &'static str> {
        let Some(ids) = ids.as_array() else {
            return Ok(());
        };
        let ids: std::collections::HashSet<_> = ids.iter().filter_map(Value::as_str).collect();
        for i in (0..self.completed.len()).rev() {
            if ids.contains(self.completed[i].uuid.as_str()) {
                let item = self.completed.remove(i).expect("in range").item;
                self.emit(run, item, true, "", out)?;
            }
        }
        Ok(())
    }

    /// Use one revision sequence across all items, including withdrawals
    /// after the original attempt is gone.
    fn emit(
        &mut self,
        run: u64,
        item: u64,
        replace: bool,
        text: &str,
        out: &mut Effects,
    ) -> Result<(), &'static str> {
        self.revision = self.revision.checked_add(STEP).ok_or(INVALID)?;
        out.event(Event::AssistantTextDelta {
            item_id: format!("a{run:016x}-{item}"),
            revision: self.revision,
            replace,
            text: text.into(),
            observed_at_ms: out.event_time,
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Exercise the same replay filter and projection as the root
    /// after session and permission checks.
    fn apply(r: &mut Replies, e: Value) -> Vec<Event> {
        let mut out = Effects::observed(12);
        if r.accept(&e).unwrap() {
            r.observe(3, &e, &mut out).unwrap();
        }
        out.events
    }

    /// Two blocks can finish on opposite sides of message_stop.
    /// Neither their shared message ID nor identical final text is
    /// enough to tell them apart. Replay must not append either twice.
    #[farhelm_testtrace::test]
    fn completions_follow_text_openings() {
        let mut r = Replies::default();
        let partial = |id: &str, kind: &str, index: u64, text: Option<&str>| {
            json!({
                "type":"stream_event","message_id":"model","uuid":id,"kind":kind,"index":index,"text":text
            })
        };
        let answer = |id: &str| {
            json!({"type":"assistant","uuid":id,"message_id":"model",
            "blocks":[{"type":"text","text":"final"}]})
        };
        assert!(apply(&mut r, partial("a", "message_start", 0, None)).is_empty());
        assert!(apply(&mut r, partial("b", "content_block_start", 0, None)).is_empty());
        assert!(apply(&mut r, partial("c", "content_block_start", 1, Some(""))).is_empty());
        let delta = partial("d", "content_block_delta", 1, Some("preview"));
        let first = apply(&mut r, delta.clone());
        assert!(apply(&mut r, delta).is_empty());
        let final_one = apply(&mut r, answer("e"));
        assert!(apply(&mut r, partial("f", "content_block_delta", 1, Some("late"))).is_empty());
        let second = apply(&mut r, partial("g", "content_block_start", 2, Some("next")));
        assert!(apply(&mut r, partial("h", "content_block_stop", 2, None)).is_empty());
        assert!(apply(&mut r, partial("i", "content_block_delta", 2, Some("late"))).is_empty());
        apply(&mut r, partial("j", "message_stop", 0, None));
        let checkpoint = serde_json::to_string(&r).unwrap();
        assert!(!checkpoint.contains("preview") && !checkpoint.contains("next"));
        let mut r: Replies = serde_json::from_str(&checkpoint).unwrap();
        r.validate().unwrap();
        let final_two = apply(&mut r, answer("k"));
        let id = |events: Vec<Event>, replacing| {
            let [
                Event::AssistantTextDelta {
                    item_id,
                    replace,
                    text,
                    ..
                },
            ] = events.as_slice()
            else {
                panic!("expected one reply: {events:?}");
            };
            assert_eq!(*replace, replacing);
            if replacing {
                assert_eq!(text, "final");
            }
            item_id.clone()
        };
        let one = id(first, false);
        let two = id(second, false);
        assert_ne!(one, two);
        assert_eq!(one, id(final_one, true));
        assert_eq!(two, id(final_two, true));
        r.finish(&mut Effects::default());
        assert!(apply(&mut r, answer("k")).is_empty());
        let mut replacement = answer("l");
        replacement["supersedes"] = json!(["e"]);
        let events = apply(&mut r, replacement);
        assert!(matches!(events.as_slice(), [
            Event::AssistantTextDelta{item_id,replace:true,text,..},
            Event::AssistantTextDelta{item_id:new,..}
        ] if item_id == &one && text.is_empty() && new != &one && new != &two));
    }

    /// A child's fallback can't interrupt the root. Even if the
    /// final won't fit, its UUID must still retract the preview.
    #[farhelm_testtrace::test]
    fn fallback_withdraws_only_named_replies() {
        let mut r = Replies::default();
        apply(
            &mut r,
            json!({"type":"stream_event","uuid":"a","kind":"message_start","message_id":"m"}),
        );
        let preview = apply(
            &mut r,
            json!({"type":"stream_event","uuid":"b","kind":"content_block_start","index":0,"text":"part"}),
        );
        let [Event::AssistantTextDelta { item_id, .. }] = preview.as_slice() else {
            panic!("{preview:?}")
        };
        let fallback = |id| json!({"type":"system","subtype":"model_refusal_fallback","scope":"local","retracted_message_uuids":[id]});
        assert!(apply(&mut r, fallback("child")).is_empty());
        let next = apply(
            &mut r,
            json!({"type":"stream_event","uuid":"c","kind":"content_block_delta","index":0,"text":" two"}),
        );
        assert!(
            matches!(next.as_slice(),[Event::AssistantTextDelta{item_id:id,replace:false,..}] if id == item_id)
        );
        let omitted = apply(
            &mut r,
            json!({"type":"assistant","uuid":"d","message_id":"m","blocks":[{"type":"text","omitted":true}]}),
        );
        assert!(matches!(
            omitted.as_slice(),
            [Event::Notice {
                kind: NoticeKind::Warning,
                ..
            }]
        ));
        assert!(
            matches!(apply(&mut r,fallback("d")).as_slice(),[Event::AssistantTextDelta{item_id:id,replace:true,text,..}] if id == item_id && text.is_empty())
        );
        assert!(apply(&mut r, fallback("d")).is_empty());
    }

    /// A long session must make room for new answers without
    /// recycling row IDs or losing the newest retraction target.
    #[farhelm_testtrace::test]
    fn bounded_reply_history() {
        let mut r = Replies::default();
        for n in 0..=LIMIT {
            apply(
                &mut r,
                json!({"type":"assistant","uuid":n.to_string(),
                "blocks":[{"type":"text","text":"same"}]}),
            );
        }
        r.validate().unwrap();
        assert_eq!(r.recent.len(), LIMIT);
        assert_eq!(r.completed.len(), LIMIT);
        assert_eq!(r.completed.front().unwrap().item, 2);
        assert_eq!(r.completed.back().unwrap().item, LIMIT as u64 + 1);
        r.recent.push_back("extra".into());
        assert!(r.validate().is_err());
    }

    /// A retry can lose the end of a stream. Mark the abandoned
    /// preview and ignore late deltas until another attempt starts.
    #[farhelm_testtrace::test]
    fn retry_retires_the_partial() {
        let mut r = Replies::default();
        apply(
            &mut r,
            json!({"type":"stream_event","uuid":"a","kind":"message_start","message_id":"m"}),
        );
        let start = json!({"type":"stream_event","uuid":"b","kind":"content_block_start","index":0,"text":"draft"});
        assert_eq!(apply(&mut r, start).len(), 1);
        let mut bad: Replies = serde_json::from_value(serde_json::to_value(&r).unwrap()).unwrap();
        bad.last = 0;
        assert!(bad.validate().is_err());
        let event = json!({"type":"system","subtype":"api_retry","uuid":"retry"});
        let retry = apply(&mut r, event.clone());
        assert!(matches!(
            retry.as_slice(),
            [
                Event::Notice {
                    kind: NoticeKind::Warning,
                    ..
                },
                Event::Notice {
                    kind: NoticeKind::Info,
                    ..
                }
            ]
        ));
        assert!(!r.accept(&json!({"type":"stream_event","uuid":"c","kind":"content_block_delta","index":0,"text":"late"})).unwrap());
        apply(
            &mut r,
            json!({"type":"stream_event","uuid":"d","kind":"message_start","message_id":"new"}),
        );
        apply(
            &mut r,
            json!({"type":"stream_event","uuid":"e","kind":"content_block_start","index":0,"text":"new"}),
        );
        let mut r: Replies = serde_json::from_value(serde_json::to_value(r).unwrap()).unwrap();
        r.validate().unwrap();
        assert!(apply(&mut r, event).is_empty());
        assert_eq!(apply(&mut r, json!({"type":"stream_event","uuid":"f","kind":"content_block_delta","index":0,"text":" reply"})).len(), 1);
        let wait = apply(
            &mut r,
            json!({"type":"system","subtype":"api_retry","uuid":"wait","waiting_for_limit":true}),
        );
        assert!(
            matches!(wait.last(), Some(Event::Notice { kind: NoticeKind::Info, text }) if text.contains("usage limit"))
        );
    }
}
