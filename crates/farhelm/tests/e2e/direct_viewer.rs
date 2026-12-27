//! The fake ACP tests and the live drift checks each use this viewer to attach
//! to their own supervisor. A timeout ends the attempt. Drop the viewer then,
//! since a cancelled write might have sent part of a frame.

use crate::harness::*;
use farhelm_proto::direct_agent::{DirectAgentInput, DirectAgentOutput};
use farhelm_proto::{DetachCode, StreamKind};
use std::collections::HashMap;
use tokio::time::timeout;

/// A helm-like connection to a supervisor that attaches direct agent
/// streams and files every message it receives by channel.
pub(crate) struct DirectViewer {
    peer: RawPeer,
    pub(crate) received: HashMap<u32, Vec<DirectAgentOutput>>,
    /// How many messages each channel had received when its
    /// `ReplayComplete` arrived.
    pub(crate) replayed: HashMap<u32, usize>,
    pub(crate) detached: HashMap<u32, DetachCode>,
    replies: HashMap<u64, ControlMsg>,
}

impl DirectViewer {
    /// The supervisor must finish its hello before it can serve an attach.
    pub(crate) async fn try_connect(
        sup: &Arc<Supervisor>,
        limit: Duration,
    ) -> Result<Self, String> {
        let peer = timeout(limit, RawPeer::try_connect_with_buffer(sup, 1 << 20))
            .await
            .map_err(|_| format!("supervisor hello timed out after {limit:?}"))?
            .map_err(|e| format!("supervisor hello failed: {e}"))?;
        Ok(Self {
            peer,
            received: HashMap::new(),
            replayed: HashMap::new(),
            detached: HashMap::new(),
            replies: HashMap::new(),
        })
    }

    /// After Create or Restart the runtime can still be adopting its host.
    /// Retry only Unavailable. The attach itself is the readiness probe.
    pub(crate) async fn try_attach_once_served(
        &mut self,
        session: &str,
        channel: u32,
        limit: Duration,
    ) -> Result<(), String> {
        self.try_attach(session, channel, limit, true).await
    }

    /// Use a fresh channel. One deadline covers the writes, any retries
    /// and the replay, so a stream of refusals cannot extend the wait.
    pub(crate) async fn try_attach(
        &mut self,
        session: &str,
        channel: u32,
        limit: Duration,
        retry_unavailable: bool,
    ) -> Result<(), String> {
        let req_id = u64::from(channel) + 1000;
        let request = ControlMsg::Attach {
            req_id,
            session_id: session.to_string(),
            channel,
            cols: 100,
            rows: 30,
            terminal: TerminalSelector::Agent,
            lease: format!("direct-viewer-{channel}"),
            if_unowned: false,
            stream: StreamKind::DirectAgent,
        };
        let mut stage = "attach reply";
        timeout(limit, async {
            loop {
                self.peer
                    .writer
                    .write_control(&request)
                    .await
                    .map_err(|e| format!("send attach: {e}"))?;
                let reply = loop {
                    if let Some(reply) = self.replies.remove(&req_id) {
                        break reply;
                    }
                    self.read_one().await?;
                };
                match reply {
                    ControlMsg::Attached { .. } => break,
                    ControlMsg::Error {
                        kind: ErrorKind::Unavailable,
                        ..
                    } if retry_unavailable => {
                        stage = "attach after Unavailable";
                        // sleep-ok: no separate readiness signal for host adoption.
                        tokio::time::sleep(Duration::from_millis(50)).await;
                    }
                    other => return Err(format!("direct agent attach refused: {other:?}")),
                }
            }
            stage = "attach replay";
            while !self.replayed.contains_key(&channel) {
                if self.detached.contains_key(&channel) {
                    return Err("viewer detached during replay".into());
                }
                self.read_one().await?;
            }
            Ok(())
        })
        .await
        .map_err(|_| {
            format!(
                "{stage} timed out after {limit:?}, detached {:?}",
                self.detached
            )
        })?
    }

    /// A successful write says nothing about the agent accepting the input.
    /// Wait for the corresponding event on this attachment.
    pub(crate) async fn try_input(
        &mut self,
        channel: u32,
        input: &DirectAgentInput,
        limit: Duration,
    ) -> Result<(), String> {
        let bytes = input
            .encode()
            .map_err(|e| format!("encode direct input: {e}"))?;
        let frame = Frame::data(channel, bytes);
        timeout(limit, self.peer.writer.write_frame(&frame))
            .await
            .map_err(|_| format!("direct input timed out after {limit:?}"))?
            .map_err(|e| format!("write direct input: {e}"))
    }

    /// An attach reply can interleave with events on other channels. File
    /// both so a wait for one never consumes evidence for another.
    async fn read_one(&mut self) -> Result<(), String> {
        let frame = self
            .peer
            .reader
            .read_frame()
            .await
            .map_err(|e| format!("read supervisor frame: {e}"))?
            .ok_or("supervisor connection closed")?;
        match frame.kind {
            FrameKind::Data => {
                let message = DirectAgentOutput::decode(&frame.body)
                    .map_err(|e| format!("decode direct output: {e}"))?;
                self.received
                    .entry(frame.channel)
                    .or_default()
                    .push(message);
            }
            FrameKind::Control => {
                match parse_control(&frame).map_err(|e| format!("decode control: {e}"))? {
                    ControlMsg::ReplayComplete { channel } => {
                        let count = self.received.get(&channel).map_or(0, Vec::len);
                        self.replayed.insert(channel, count);
                    }
                    ControlMsg::Detached { channel, code, .. } => {
                        self.detached.insert(channel, code);
                    }
                    other => {
                        if let Some(req_id) = other.reply_req_id() {
                            self.replies.insert(req_id, other);
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// Check what has already arrived before blocking for another frame.
    /// The predicate is evaluated only when a frame arrives after that.
    pub(crate) async fn try_until(
        &mut self,
        what: &str,
        limit: Duration,
        done: impl Fn(&Self) -> bool,
    ) -> Result<(), String> {
        timeout(limit, async {
            while !done(self) {
                self.read_one().await?;
            }
            Ok(())
        })
        .await
        .map_err(|_| {
            format!(
                "{what} did not happen within {limit:?}, detached {:?}",
                self.detached
            )
        })?
    }

    /// Everything `channel` received, oldest first.
    pub(crate) fn on(&self, channel: u32) -> &[DirectAgentOutput] {
        self.received.get(&channel).map_or(&[], Vec::as_slice)
    }

    /// The text a reader of `channel` would see: the attach's snapshot
    /// transcript and every live event after it, flattened.
    pub(crate) fn text(&self, channel: u32) -> String {
        flatten(self.on(channel))
    }

    /// How many `TurnFinished` events `channel` has received live.
    pub(crate) fn turns_finished(&self, channel: u32) -> usize {
        self.on(channel)
            .iter()
            .filter(|event| matches!(event, DirectAgentOutput::TurnFinished { .. }))
            .count()
    }
}

/// `events` as one string a test can search: text and prompts as written,
/// other events as bracketed tags, a snapshot as its transcript.
pub(crate) fn flatten(events: &[DirectAgentOutput]) -> String {
    let mut out = String::new();
    for event in events {
        match event {
            DirectAgentOutput::Snapshot(snapshot) => {
                if snapshot.earlier_omitted {
                    out.push_str("[omitted]\n");
                }
                out.push_str(&flatten(&snapshot.transcript));
            }
            DirectAgentOutput::UserPrompt { text, .. } => {
                out.push_str(&format!("[user] {text}\n"));
            }
            DirectAgentOutput::AssistantTextDelta { text, .. } => out.push_str(text),
            DirectAgentOutput::ThoughtDelta { text, .. } => {
                out.push_str(&format!("[thought] {text}\n"))
            }
            DirectAgentOutput::Notice { kind, text } => {
                out.push_str(&format!("\n[notice {kind:?}] {text}\n"));
            }
            DirectAgentOutput::PromptRefused { text, .. }
            | DirectAgentOutput::ClearRefused { text } => {
                out.push_str(&format!("\n[refused] {text}\n"));
            }
            DirectAgentOutput::PermissionRequested(request) => {
                out.push_str(&format!("\n[ask] {}\n", request.title));
            }
            DirectAgentOutput::OutputGap { .. } => out.push_str("\n[gap]\n"),
            DirectAgentOutput::Exited { code, .. } => {
                out.push_str(&format!("\n[exited {code:?}]\n"));
            }
            DirectAgentOutput::TurnFinished { .. } => out.push_str("\n[turn finished]\n"),
            _ => {}
        }
    }
    out
}
