//! Evidence for the note above the editor (R-A70GF). This has no handle to the stream.
//! In particular, learning that a prompt went to the agent can never send a second stop.

use super::outbox::TakeBack;
use super::transcript::{Transcript, TurnKey};
use crate::host_text::HostText;
use farhelm_proto::direct_agent::{
    ConfigCategory, DirectAgentOutput as Event, IfWaiting, PendingChange, PendingKind,
    PermissionRequest, PromptEntry, PromptState, StopTarget,
};

/// A pending pick can acknowledge a newer command even if the previous one went unverified. In that case
/// current is a placeholder and might happen to spell a real choice's ID.
fn displayed_setting<'a>(
    meta: &farhelm_proto::direct_agent::SessionMeta,
    option: &'a farhelm_proto::direct_agent::ConfigOption,
) -> Option<&'a str> {
    option.pending.as_deref().or_else(|| {
        (meta.unverified.is_none() || option.category == ConfigCategory::Other)
            .then_some(option.current.as_str())
    })
}

/// A stream break and the end of catch-up can be separated by another break, or by
/// discarding the whole surface. Only a complete record promotes an action to a note.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Live,
    Interrupted,
    Shown,
}

/// Only the part of a message needed after the outbox releases it. Keep
/// the count separate so the view can distinguish app words from host text.
#[derive(Clone, PartialEq)]
pub(super) enum PromptLabel {
    Host(HostText),
    Attachments(usize),
}

/// What the user asked for, narrowed to what we can still check. A prompt stop can
/// name two possible turns until the host tells us which way the prompt went.
#[derive(PartialEq)]
pub(super) enum Action {
    Turn(TurnKey),
    CompactStop(String),
    Request(Box<PermissionRequest>),
    Pending(PendingChange),
    Prompt {
        id: String,
        older: Option<TurnKey>,
        escape: Option<PromptLabel>,
    },
    Setting {
        id: String,
        value: String,
        category: ConfigCategory,
        during_turn: bool,
        /// Switching back before the first choice is acknowledged can leave the old
        /// value on screen. Only a fresh snapshot or a transition back proves it stuck.
        already_displayed: bool,
        /// An idle snapshot exposes the newest wait. Once it ruled this one out,
        /// a later wait belongs to another command (R-ZE9PQ).
        wait_ruled_out: bool,
        /// A wait already on screen at dispatch can end before the new
        /// request reaches the host. Its disappearance answers nothing here.
        pending_at_send: Option<u64>,
    },
    /// A native permission change is acknowledged by its command
    /// response or the same pending request in a fresh snapshot.
    Permission {
        request: [u8; 16],
        choice: String,
        conversation: u64,
    },
    Clear {
        conversation: u64,
        /// Names a `/clear` sent as a command because it restores permissions. Its reply settles only this one.
        /// An earlier clear in the same conversation can still be in doubt.
        request: Option<[u8; 16]>,
    },
    Queued {
        id: String,
        label: PromptLabel,
    },
    Sent(PromptLabel),
    SentWithStop(TurnKey, PromptLabel),
    ClearRefused(HostText),
    Refused(HostText),
}

/// Each entry is a live action, the same action awaiting a fresh snapshot,
/// or one part of the note. Moving between these keeps its original target.
#[derive(Default)]
pub(super) struct Actions {
    items: Vec<(Stage, Action)>,
    /// Losing sight of the wait when a turn opens does not settle the setting (R-ZE9PQ).
    pending: Option<PendingChange>,
    /// A turn can hide the last wait before the user sends another command.
    /// Between turns a snapshot gives us a fresh baseline even if the
    /// supervisor rebuilt the same run and reused a number (R-ZE9PQ).
    highest_wait: Option<u64>,
}

/// The state after one event, or after the entire snapshot and its prompt record.
#[derive(Clone, Copy)]
pub(super) struct Chat<'a> {
    pub transcript: &'a Transcript,
    pub pending: Option<&'a PendingChange>,
    pub conversation: u64,
    pub closed: bool,
}

impl Chat<'_> {
    fn turn(&self) -> Option<TurnKey> {
        self.transcript.turn().map(Into::into)
    }

    /// A later ID of the same kind can still cover the stop target (R-ZE9PQ).
    fn still_pending(&self, target: &PendingChange) -> bool {
        self.pending.is_some_and(|now| {
            now.id >= target.id
                && std::mem::discriminant(&now.kind) == std::mem::discriminant(&target.kind)
        })
    }
}

impl Actions {
    pub(super) fn shown(&self) -> impl Iterator<Item = &Action> {
        self.items
            .iter()
            .filter_map(|(stage, action)| (*stage == Stage::Shown).then_some(action))
    }

    /// A new surface by itself proves no connection loss. Keep only what a
    /// break on the old surface already interrupted, including an existing note.
    pub(super) fn remount(&mut self) {
        self.items.retain(|(stage, _)| *stage != Stage::Live);
    }

    /// Preserve a genuine connection loss through a subsequent remount, even
    /// if the user leaves before the new attachment has produced a snapshot.
    pub(super) fn interrupted(&mut self) {
        for (stage, _) in &mut self.items {
            if *stage == Stage::Live {
                *stage = Stage::Interrupted;
            }
        }
    }

    /// A new action acknowledges the note and any refusal still in the live
    /// transcript. It cannot settle another send still awaiting an answer.
    pub(super) fn dismiss(&mut self) {
        self.items.retain(|(stage, action)| {
            *stage == Stage::Live && !matches!(action, Action::ClearRefused(_) | Action::Refused(_))
        });
    }

    fn track(&mut self, action: Action) {
        if !self.items.iter().any(|(_, old)| *old == action) {
            self.items.push((Stage::Live, action));
        }
    }

    /// The settings metadata can lag a local selection. Don't let Compact
    /// overtake the choice before the first pending mark reaches the strip.
    pub(super) fn awaiting_setting(&self) -> bool {
        self.items.iter().any(|(stage, action)| {
            *stage == Stage::Live && matches!(action, Action::Setting { .. })
        })
    }

    /// A send between the end of a turn and the next event also ends the
    /// grace period for the host to announce a pending setting.
    pub(super) fn acted(&mut self, chat: Chat<'_>) {
        self.settle(chat, false);
        self.dismiss();
    }

    /// The host refused this compaction, so there was nothing to stop. No
    /// metadata will ever name the request. Without this the stop would stay
    /// live and claim a later refusal that belongs to another action.
    pub(super) fn compact_refused(&mut self, request: &str) {
        self.items
            .retain(|(_, action)| !matches!(action, Action::CompactStop(id) if id == request));
    }

    /// Only an advance in the same run's conversation number proves that
    /// a clear succeeded when the host's live answer never arrived.
    pub(super) fn clear(&mut self, request: Option<[u8; 16]>, chat: Chat<'_>) {
        self.acted(chat);
        self.track(Action::Clear {
            conversation: chat.conversation,
            request,
        });
    }

    /// A reconnect can replace the command channel before the reply.
    /// Keep its identity with the other interrupted actions across remounts.
    pub(super) fn permission(&mut self, request: [u8; 16], choice: String, chat: Chat<'_>) {
        self.acted(chat);
        self.track(Action::Permission {
            request,
            choice,
            conversation: chat.conversation,
        });
    }

    /// The reply settled this permission choice or restoring `/clear`, so neither a reconnect nor a note already
    /// shown may ask about it. Returns whether it was still in question. Nothing on the stream reports a refusal of
    /// either. The caller must not call this for a reply that only says the outcome is unknown.
    pub(super) fn answered(&mut self, request: [u8; 16]) -> bool {
        let before = self.items.len();
        self.items.retain(|(_, action)| match action {
            Action::Permission { request: id, .. } => *id != request,
            Action::Clear { request: id, .. } => *id != Some(request),
            _ => true,
        });
        self.items.len() < before
    }

    /// The host recorded a choice for this viewer. That uses up the offer every earlier choice was made on, so one
    /// still in doubt either was replaced by this one or can no longer apply.
    pub(super) fn permission_recorded(&mut self) {
        self.items
            .retain(|(_, action)| !matches!(action, Action::Permission { .. }));
    }

    /// Only another choice of this option supersedes it. Track choices made during
    /// a turn even without a visible wait (R-ZE9PQ).
    pub(super) fn setting(&mut self, id: &str, value: &str, chat: Chat<'_>) {
        self.settle(chat, false);
        // Even a change we've warned about can still take effect when
        // the turn ends. Switching back must supersede that change too.
        let replacing = self.items.iter().any(|(_, action)| {
            matches!(action, Action::Setting { id: old, wait_ruled_out: false, .. } if old == id)
        });
        self.items.retain(|(stage, action)| match action {
            Action::Setting { id: old, .. } => old != id,
            Action::ClearRefused(_) | Action::Refused(_) => *stage != Stage::Live,
            _ => true,
        });
        let option = chat
            .transcript
            .meta()
            .config_options
            .iter()
            .find(|option| option.id == id);
        let already_displayed = option
            .is_some_and(|option| displayed_setting(chat.transcript.meta(), option) == Some(value));
        if replacing || !already_displayed {
            self.track(Action::Setting {
                id: id.into(),
                value: value.into(),
                category: option.map_or(ConfigCategory::Other, |option| option.category),
                during_turn: chat.turn().is_some(),
                already_displayed,
                wait_ruled_out: false,
                pending_at_send: self.highest_wait,
            });
        }
    }

    /// Take-backs belong to the outbox until the prompt's echo or the next snapshot.
    /// Retain the identity of the target here for every other stop.
    pub(super) fn stop(&mut self, target: &StopTarget, chat: Chat<'_>) {
        self.acted(chat);
        match target {
            StopTarget::Compact { request_id } => {
                self.track(Action::CompactStop(request_id.clone()))
            }
            StopTarget::Turn { turn } => {
                if let Some(key) = chat.turn().filter(|key| key.turn == *turn) {
                    self.track(Action::Turn(key));
                }
            }
            StopTarget::Request { request_id } => {
                if let Some(ask) = chat
                    .transcript
                    .ask()
                    .filter(|ask| ask.request_id == *request_id)
                {
                    self.track(Action::Request(Box::new(ask.clone())));
                }
            }
            StopTarget::Pending { id } => {
                if let Some(pending) = chat.pending.filter(|change| change.id == *id) {
                    self.track(Action::Pending(pending.clone()));
                }
            }
            StopTarget::Queued { .. }
            | StopTarget::Prompt {
                if_waiting: Some(IfWaiting::TakeBack),
                ..
            } => {}
            StopTarget::Prompt {
                prompt_id,
                if_waiting,
            } => {
                let older = chat
                    .turn()
                    .filter(|turn| *if_waiting == Some(IfWaiting::Turn(turn.turn)));
                self.track(Action::Prompt {
                    id: prompt_id.clone(),
                    older,
                    escape: None,
                });
            }
        }
    }

    /// The echo settles the take-back. Keep the stop until we see the turn
    /// start or lose the attachment (R-6A50T).
    pub(super) fn echoed_escape(&mut self, id: &str, label: PromptLabel) {
        self.track(Action::Prompt {
            id: id.into(),
            older: None,
            escape: Some(label),
        });
    }

    /// An unnamed refusal could answer a stop, a setting or a permission choice.
    /// With one possible recipient it replaces the uncertainty. With several,
    /// keep checking each outstanding action. Never label the refusal as any
    /// one action's. Tell the editor to repeat the host's words if a setting
    /// was among the candidates and no permission answer could explain them.
    pub(super) fn refused(&mut self, text: &str, taking_back: bool, answering: bool) -> bool {
        // A single candidate is about to disappear, even if it was the setting.
        let had_live_setting = self.awaiting_setting();
        let mut candidates =
            self.items
                .iter()
                .enumerate()
                .filter_map(|(index, (stage, action))| {
                    (*stage == Stage::Live
                        && matches!(
                            action,
                            Action::Turn(_)
                                | Action::CompactStop(_)
                                | Action::Request(_)
                                | Action::Pending(_)
                                | Action::Prompt { .. }
                                | Action::SentWithStop(..)
                                | Action::Setting { .. }
                        ))
                    .then_some(index)
                });
        if let Some(index) = candidates.next() {
            if !taking_back && !answering && candidates.next().is_none() {
                self.items.remove(index);
            }
        } else if !taking_back {
            return false;
        }
        self.track(Action::Refused(HostText::from_host(text)));
        !answering && had_live_setting
    }

    /// Capture facts the transcript won't retain, before it consumes the event.
    ///
    /// `starting` are the prompts echoed just ahead of this event, which one turn can answer together.
    pub(super) fn before<'a>(&mut self, event: &Event, starting: impl Iterator<Item = &'a str>) {
        match event {
            Event::ClearRefused { text } => {
                self.items
                    .retain(|(_, action)| !matches!(action, Action::Clear { .. }));
                // The note supplies its own /clear outcome. Keep the entire
                // reason, including unfamiliar wording from another version.
                let prefix = farhelm_proto::direct_agent::clear_refused("");
                let reason = text
                    .strip_prefix(&prefix)
                    .filter(|s| !s.is_empty())
                    .unwrap_or(text);
                self.track(Action::ClearRefused(HostText::from_host(reason)));
            }
            // A listing settles the send, but the prompt could start before
            // Ctrl+C reaches the host. Keep both possible targets (R-DBDAA).
            Event::QueueUpdated {
                retracted: Some(prompt_id),
                ..
            } => {
                // Taking the message back rules out its own turn, but
                // says nothing about Ctrl+C on the turn it waited behind.
                self.items.retain_mut(|(_, action)| {
                    if let Action::Prompt { id, older, .. } = action
                        && id == prompt_id
                    {
                        let Some(key) = older else { return false };
                        *action = Action::Turn(*key);
                    }
                    true
                });
            }
            Event::PromptRefused { prompt_id, .. } => {
                self.items.retain(
                    |(_, action)| !matches!(action, Action::Prompt { id, .. } if id == prompt_id),
                );
            }
            Event::TurnStarted {
                turn,
                started_at_ms,
            } => {
                for id in starting {
                    self.joined(
                        id,
                        TurnKey {
                            turn: *turn,
                            started_at_ms: *started_at_ms,
                        },
                    );
                }
            }
            _ => {}
        }
    }

    /// A stop by prompt ID now names this exact turn, whether the prompt
    /// started it or joined it later. No second interrupt goes to the host.
    pub(super) fn joined(&mut self, prompt: &str, key: TurnKey) {
        for (_, action) in &mut self.items {
            if let Action::Prompt { id, escape, .. } = action
                && id == prompt
            {
                *action = escape
                    .take()
                    .map_or(Action::Turn(key), |label| Action::SentWithStop(key, label));
            }
        }
    }

    /// Called while the outbox still knows which row Escape named. Only a
    /// queued-row take-back can leave a lasting delivery report after the turn.
    pub(super) fn take_back(
        &mut self,
        kind: TakeBack,
        entry: &PromptEntry,
        label: PromptLabel,
        record: &[PromptEntry],
        chat: Chat<'_>,
    ) {
        let action = match (entry.state, kind) {
            (PromptState::Waiting, _) => Action::Queued {
                id: entry.prompt_id.clone(),
                label,
            },
            (PromptState::Sent, TakeBack::Queued) => Action::Sent(label),
            (PromptState::Sent, TakeBack::Sending) => {
                let Some(turn) = own_turn(&entry.prompt_id, record, &chat) else {
                    return;
                };
                Action::SentWithStop(turn, label)
            }
            _ => return,
        };
        self.items.push((Stage::Interrupted, action));
    }

    /// The only point that turns interrupted actions into a note. The snapshot alone
    /// cannot distinguish two prompts whose transcript rows were trimmed.
    pub(super) fn snapshot(&mut self, chat: Chat<'_>, same_run: bool, record: &[PromptEntry]) {
        if !same_run || chat.turn().is_none() {
            self.highest_wait = None;
        }
        if !same_run {
            self.pending = None;
            self.items
                .retain(|(_, action)| matches!(action, Action::Sent(_)));
        }
        for (stage, action) in &mut self.items {
            *stage = Stage::Shown;
            if let Action::Setting {
                already_displayed, ..
            } = action
            {
                *already_displayed = false;
            }
            if let Action::Prompt { id, older, escape } = action {
                if let Some(turn) = own_turn(id, record, &chat) {
                    *action = escape.take().map_or(Action::Turn(turn), |label| {
                        Action::SentWithStop(turn, label)
                    });
                } else if let Some(key) = older {
                    *action = Action::Turn(*key);
                }
            }
        }
        self.settle(chat, false);
    }

    /// An already shown note remains until contradicted. Live changes that the
    /// host showed as pending have a stronger answer when that wait ends.
    /// Return true if a setting's own wait ended without its value appearing.
    /// The end of a turn alone says nothing about the fate of a change.
    pub(super) fn settle(&mut self, chat: Chat<'_>, between_turns: bool) -> bool {
        let mut unconfirmed = false;
        self.highest_wait = self.highest_wait.max(chat.pending.map(|p| p.id));
        let previous = std::mem::replace(&mut self.pending, chat.pending.cloned());
        let pending = chat.pending.map(|p| p.kind);
        self.items.retain_mut(|(stage, action)| {
            if chat.closed {
                return matches!(action, Action::Sent(_));
            }
            match action {
                Action::Turn(key) | Action::SentWithStop(key, _) => chat.turn() == Some(*key),
                // The user can press Stop before the host accepts the
                // request. Until then no metadata names it, and an
                // unrelated event says nothing about the stop.
                Action::CompactStop(id) => {
                    let meta = chat.transcript.meta();
                    match &meta.compact {
                        Some(op) if op.request_id == *id => meta.compacting(),
                        _ => *stage == Stage::Live,
                    }
                }
                Action::Request(ask) => chat
                    .transcript
                    .ask()
                    .is_some_and(|now| ask.same_ask_content(now)),
                Action::Pending(target) => chat.still_pending(target),
                Action::Prompt { .. } => *stage == Stage::Live,
                Action::Queued { id, .. } => {
                    chat.transcript.held().iter().any(|p| p.prompt_id == *id)
                }
                Action::Setting {
                    id,
                    value,
                    during_turn,
                    pending_at_send,
                    already_displayed,
                    wait_ruled_out,
                    ..
                } => {
                    if chat.transcript.meta().config_options.iter().any(|option| {
                        option.id == *id
                            && displayed_setting(chat.transcript.meta(), option)
                                == Some(value.as_str())
                    }) {
                        if !*already_displayed {
                            return false;
                        }
                    } else {
                        *already_displayed = false;
                    }
                    // The turn can first appear after we send the setting. Keep
                    // tracking it even if its wait disappears here (R-ZE9PQ).
                    *during_turn |= chat.turn().is_some();
                    if *wait_ruled_out {
                        return true;
                    }
                    // The newest wait can finish first, revealing an older ID.
                    // Only a higher ID can belong to this send (R-ZE9PQ).
                    if chat.pending.is_some_and(|p| {
                        p.kind == PendingKind::Settings && Some(p.id) > *pending_at_send
                    }) {
                        *stage = Stage::Live;
                    } else if *stage == Stage::Shown && chat.turn().is_none() && !between_turns {
                        *wait_ruled_out = true;
                    } else if *stage == Stage::Live && chat.turn().is_none() && !between_turns {
                        let wait_ended = previous.as_ref().is_some_and(|p| {
                            p.kind == PendingKind::Settings && Some(p.id) > *pending_at_send
                        });
                        if wait_ended || *during_turn {
                            unconfirmed |= wait_ended && !*already_displayed;
                            return false;
                        }
                    }
                    true
                }
                Action::Permission { request, choice, conversation } => {
                    // A choice belongs to its conversation. A new one starts with the launch permissions.
                    if chat.conversation != *conversation {
                        return false;
                    }
                    // After reconnect the effect can settle the uncertainty note.
                    // It cannot acknowledge the command or consume the draft.
                    !chat.transcript.meta().permissions.as_deref().is_some_and(|offer| {
                        match &offer.pending {
                            Some(pending) => pending.request == *request,
                            None => *stage == Stage::Shown
                                && offer.current.as_ref() == Some(&*choice)
                                && offer.summary.source == farhelm_proto::direct_agent::permissions::PermissionEvidence::Reported,
                        }
                    })
                }
                Action::Clear { conversation, .. } => {
                    if chat.conversation > *conversation {
                        return false;
                    }
                    if matches!(pending, Some(PendingKind::Clear { .. })) {
                        *stage = Stage::Live;
                    } else if *stage == Stage::Live
                        && matches!(
                            previous.as_ref().map(|p| p.kind),
                            Some(PendingKind::Clear { .. })
                        )
                    {
                        return false;
                    }
                    true
                }
                Action::Sent(_) | Action::ClearRefused(_) | Action::Refused(_) => true,
            }
        });
        unconfirmed
    }
}

/// The complete record can identify the open turn even if the row is
/// gone (R-6A50T). Only a single-prompt turn can use the last send.
fn own_turn(id: &str, record: &[PromptEntry], chat: &Chat<'_>) -> Option<TurnKey> {
    // The last send could be a different steer, even one the agent refused.
    if chat.transcript.meta().mid_turn_behavior
        == farhelm_proto::direct_agent::MidTurnBehavior::Steer
    {
        return chat.turn().filter(|turn| {
            record.iter().any(|entry| {
                entry.prompt_id == id
                    && entry.state == PromptState::Sent
                    && entry.turn == Some(turn.turn)
            })
        });
    }
    let sent = record
        .iter()
        .rfind(|entry| entry.state == PromptState::Sent)?;
    chat.turn().filter(|_| sent.prompt_id == id)
}
