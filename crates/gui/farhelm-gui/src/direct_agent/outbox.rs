//! The prompts this UI session still has a responsibility for, across views and runs.
//!
//! A row in the transcript or queue can disappear on a host rollback. Only an accepted checkpoint
//! lets us forget the text. A steering agent can refuse both starts and steers after
//! a saved write. Wait for acceptance too. Missing text in the transcript proves nothing. Use the
//! host's bounded record of IDs, including when the user asked to take one of those prompts back.
//!
//! The payload belongs to the caller. This keeps the rules here usable without a window or GPUI.

use std::time::Instant;

use farhelm_proto::FailedRun;
use farhelm_proto::direct_agent::{
    DIRECT_AGENT_SETTLED_PROMPTS, MidTurnBehavior, PromptEntry, PromptIntent, PromptState,
    Undelivered,
};

/// Why the app kept a prompt for the user. Only a known non-delivery may go back into an empty editor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HandedBack {
    Retracted,
    Refused,
    CutOff,
    /// The intended conversation opened and was replaced before this local prompt could go out.
    SkippedConversation,
    Possible,
}

/// What we know of one ID. Closure is provisional. A Restart can still tell us what happened to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Held,
    /// The clear opened this conversation. The attachment may still be catching up or inert.
    Ready,
    Sending,
    Seen(PromptState),
    /// The host has shown this ID in the recovery list, but has yet to save it.
    Listed {
        uncertain: bool,
    },
    Returned(HandedBack),
    /// The host saved the ID but had no room for the text in its undelivered list.
    History,
}

/// One submission, in the order it left the editor. A take-back of another viewer's submission
/// takes responsibility for its text too, starting with the queue listing.
pub(crate) struct Entry<T> {
    pub(crate) id: String,
    pub(crate) payload: T,
    pub(super) intent: PromptIntent,
    /// Keep the original destination for queue accounting and the refusal note.
    pub(super) steer_turn: Option<u64>,
    /// A start, including one requested through Queue, can still be refused
    /// after the write. The echo or the record's read bit settles that risk.
    awaiting_acceptance: bool,
    state: State,
    ledger: String,
    /// A take-back reconstructed from a queue listing lacks the original send count.
    accepted: Option<u64>,
    /// Time the request, not the row. A sending prompt may join the queue
    /// before the host confirms or rejects the take-back.
    take_back: Option<(TakeBack, Option<Instant>)>,
    text_missing: bool,
    /// A save can arrive while a take-back is pending. The echo ends the wait
    /// in that case, even when there will be no further save for the ID.
    saved: bool,
    /// Closure is a provisional answer. Keep the evidence for a late save
    /// or the next snapshot after Restart.
    closed: bool,
}

/// Escape on a sending row can also stop the prompt's turn. Remember which row was on
/// screen even if the host shows it queued before we hear whether Escape worked.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum TakeBack {
    Sending,
    Queued,
}

impl<T> Entry<T> {
    /// A listed queue needs its local copy until the checkpoint. Keep it after
    /// that for a possible refusal by ID, but the saved queue is safe to leave.
    /// A return counts while the recovery note offers it. A transcript warning
    /// about missing text alone leaves only Up, which never counts (R-WP6AH).
    pub(super) fn needs_local_copy(&self) -> bool {
        self.returned().is_some()
            || self.sending()
            || self.requested()
            || match self.state {
                State::Seen(PromptState::Waiting) => !self.saved,
                State::Seen(PromptState::Sent) => self.awaiting_acceptance,
                State::Listed { .. }
                | State::Seen(
                    PromptState::Refused | PromptState::Undelivered | PromptState::Uncertain,
                ) => !self.saved,
                State::History
                | State::Held
                | State::Ready
                | State::Sending
                | State::Returned(_)
                | State::Seen(PromptState::TakenBack) => false,
            }
    }

    pub(crate) fn returned(&self) -> Option<HandedBack> {
        match self.state {
            State::Returned(why) => Some(why),
            State::Listed { .. } | State::History => None,
            _ if self.closed => Some(HandedBack::Possible),
            _ => None,
        }
    }

    /// What Copy can say about a prompt still at risk. A live loss report can already
    /// rule out delivery before its checkpoint lets us forget our copy. Merely seeing
    /// the prompt waiting, even with a take-back in flight, proves nothing at disconnect.
    pub(super) fn known_not_sent(&self) -> bool {
        matches!(
            self.state,
            State::Held
                | State::Ready
                | State::Listed { uncertain: false }
                | State::Seen(
                    PromptState::Refused | PromptState::Undelivered | PromptState::TakenBack
                )
                | State::Returned(
                    HandedBack::Refused
                        | HandedBack::Retracted
                        | HandedBack::CutOff
                        | HandedBack::SkippedConversation
                )
        )
    }

    /// Which prompts get a sending row. An unsaved echo needs its copy but already has a row.
    pub(crate) fn sending(&self) -> bool {
        !self.closed && (self.held() || self.state == State::Sending)
    }

    /// A checkpoint can beat every visible representation of a submission.
    /// Only that gap needs a new recall copy at save time. In particular a late
    /// save after a list eviction mustn't bring the fallback back.
    pub(super) fn awaiting_row(&self) -> bool {
        self.state == State::Sending
    }

    /// After listing, the host owns the prompt's place in history even while
    /// the outbox still needs the payload to settle a possible rollback.
    pub(super) fn listed(&self) -> bool {
        matches!(self.state, State::Listed { .. } | State::History)
    }

    /// A parked attachment can still settle an unsaved echo or queue entry.
    pub(crate) fn unsettled(&self) -> bool {
        !self.closed && !matches!(self.state, State::Returned(_) | State::History)
    }

    /// The closed surface can name this message but only a later attachment can settle it.
    pub(crate) fn provisional(&self) -> bool {
        self.closed
    }

    /// While the prompt is still local, Escape needs no round trip and the agent sees no activity.
    pub(crate) fn held(&self) -> bool {
        matches!(self.state, State::Held | State::Ready)
    }

    pub(crate) fn requested(&self) -> bool {
        self.take_back.is_some() && self.unsettled()
    }

    /// The reconnect can still answer a take-back on a closed run, even though there is
    /// nothing left to park. A confirmed return already has its own note.
    pub(super) fn take_back_kind(&self) -> Option<TakeBack> {
        self.take_back.map(|(kind, _)| kind).filter(|_| {
            matches!(
                self.state,
                State::Sending | State::Seen(PromptState::Waiting)
            )
        })
    }

    /// A closed run can still need its copy for reconciliation, but the
    /// recovery note takes over from live progress.
    pub(super) fn taking_back_since(&self) -> Option<Instant> {
        if self.closed {
            return None;
        }
        self.take_back_kind()?;
        self.take_back?.1
    }

    /// Keep the copy until the host saves the take-back, even if the original send is already safe.
    /// A snapshot ends the request either way. Escape can ask again on the new attachment.
    fn keep_after_save(&mut self, snapshot: bool) -> bool {
        self.saved = true;
        match self.state {
            State::Seen(PromptState::Refused) => {
                self.state = State::Returned(HandedBack::Refused);
                true
            }
            State::Seen(PromptState::Waiting | PromptState::Sent) | State::Sending
                if self.awaiting_acceptance =>
            {
                true
            }
            State::Seen(PromptState::TakenBack) if self.take_back.is_some() => {
                self.state = State::Returned(HandedBack::Retracted);
                true
            }
            State::Listed { .. } if self.text_missing => {
                self.state = State::History;
                true
            }
            State::Seen(PromptState::Waiting) | State::Sending
                if self.take_back.is_some() && !snapshot =>
            {
                true
            }
            State::Returned(_) | State::History | State::Held | State::Ready => true,
            _ => false,
        }
    }
}

/// All held messages share a run and conversation. Before the clear opens, that's the
/// conversation they're leaving. Once ready, it's the only one they may go to.
pub(crate) struct Outbox<T> {
    pub(crate) entries: Vec<Entry<T>>,
    opening: bool,
    /// A locally requested clear has no ID until the host reports it. A different ID
    /// proves replacement, but equal IDs alone cannot authorize a send after a rebuild.
    opening_id: Option<u64>,
    pub(super) run: Option<FailedRun>,
    conversation: u64,
    ledger: String,
    accepted: u64,
}

impl<T> Default for Outbox<T> {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            opening: false,
            opening_id: None,
            run: None,
            conversation: 0,
            ledger: String::new(),
            accepted: 0,
        }
    }
}

impl<T> Outbox<T> {
    /// The same complete snapshot identifies the launch prompt (R-QEZRK) and
    /// supplies the queue. Before it arrives there is no queue to match against.
    pub(super) fn initial_id(&self) -> String {
        format!("initial-{}", self.ledger)
    }

    /// Register before writing to the link. A false return means no write until a later snapshot
    /// proves the new conversation opened.
    pub(crate) fn send(
        &mut self,
        id: String,
        payload: T,
        intent: PromptIntent,
        steer_turn: Option<u64>,
        behavior: MidTurnBehavior,
    ) -> bool {
        self.entries.push(Entry {
            id,
            payload,
            intent,
            steer_turn,
            awaiting_acceptance: behavior == MidTurnBehavior::Steer,
            ledger: self.ledger.clone(),
            accepted: Some(self.accepted),
            state: if self.opening {
                State::Held
            } else {
                State::Sending
            },
            take_back: None,
            text_missing: false,
            saved: false,
            closed: false,
        });
        !self.opening
    }

    /// The settlement tests here and in the supervisor exercise the outbox without
    /// a view clock. Only the desktop needs to time a pending request.
    #[cfg(test)]
    pub(crate) fn take_back(&mut self, id: &str, fallback: impl FnOnce() -> T) -> bool {
        self.take_back_at(id, None, fallback)
    }

    /// True asks the caller to send one stop. Escape can undo a local hold without a round trip.
    pub(super) fn take_back_at(
        &mut self,
        id: &str,
        now: Option<Instant>,
        fallback: impl FnOnce() -> T,
    ) -> bool {
        if let Some(entry) = self.entries.iter_mut().find(|entry| entry.id == id) {
            if entry.held() {
                entry.state = State::Returned(HandedBack::Retracted);
                return false;
            }
            if entry.take_back.is_some() || entry.returned().is_some() {
                return false;
            }
            let kind = if entry.sending() {
                TakeBack::Sending
            } else {
                TakeBack::Queued
            };
            entry.take_back = Some((kind, now));
        } else {
            self.entries.push(Entry {
                id: id.to_owned(),
                payload: fallback(),
                intent: PromptIntent::Default,
                steer_turn: None,
                awaiting_acceptance: false,
                ledger: self.ledger.clone(),
                accepted: None,
                state: State::Seen(PromptState::Waiting),
                take_back: Some((TakeBack::Queued, now)),
                text_missing: false,
                saved: true,
                closed: false,
            });
        }
        true
    }

    pub(crate) fn opening(&self) -> bool {
        self.opening
    }

    /// Bind an opening observed live or in a complete snapshot. At the same conversation
    /// number another viewer may have given up on one clear and started the next while
    /// we were away. Return the old batch before accepting input for the replacement.
    pub(crate) fn observe_opening(&mut self, id: u64) {
        if self.opening_id.is_some_and(|previous| previous != id) {
            self.clearing(false);
        }
        self.clearing(true);
        self.opening_id = Some(id);
    }

    /// Hold prompts until a fresh snapshot shows the switch (R-BWGME). If the clear ends
    /// without one, return them. The agent may have supplied an ID and still failed setup.
    pub(crate) fn clearing(&mut self, opening: bool) {
        self.opening = opening;
        self.opening_id = None;
        for entry in &mut self.entries {
            // A new clear overtakes a prompt still waiting for the veil to lift. Finishing
            // setup of the intended conversation, on the other hand, leaves it ready.
            if matches!(
                (entry.state, opening),
                (State::Held, false) | (State::Ready, true)
            ) {
                entry.state = State::Returned(HandedBack::CutOff);
            }
        }
    }

    /// Give back held prompts, including those ready under the veil, and report whether to redraw.
    /// Another installation's clear can reach exactly the successor number ours would have.
    /// Actual sends still need their answers even when this batch comes back.
    pub(crate) fn return_held(&mut self) -> bool {
        let mut changed = self.opening || self.opening_id.is_some();
        self.opening = false;
        self.opening_id = None;
        for entry in &mut self.entries {
            if entry.held() {
                entry.state = State::Returned(HandedBack::CutOff);
                changed = true;
            }
        }
        changed
    }

    /// A fresh agent can't roll back to the previous agent's checkpoint.
    /// Even an unsaved echo therefore retires its copy. Keep outstanding sends
    /// for the next snapshot, but never dispatch a batch held for the old run.
    pub(super) fn replaced(&mut self) {
        self.return_held();
        self.run = None;
        self.entries.retain(|entry| {
            entry.state != State::Seen(PromptState::Sent) || entry.awaiting_acceptance
        });
    }

    /// A closed run cannot take a local prompt. Only actual sends need a later answer.
    pub(crate) fn close(&mut self) {
        self.opening = false;
        self.opening_id = None;
        for entry in &mut self.entries {
            if entry.held() {
                entry.state = State::Returned(HandedBack::CutOff);
            } else if !matches!(entry.state, State::Returned(_) | State::History) {
                entry.closed = true;
            }
        }
    }

    /// The new conversation opened but the app couldn't send this held prompt. Only a refusal
    /// from the host warrants telling the user the host rejected it.
    pub(crate) fn not_sent(&mut self, id: &str) {
        if let Some(entry) = self.entries.iter_mut().find(|entry| entry.id == id) {
            entry.state = State::Returned(HandedBack::CutOff);
        }
    }

    /// Live answers affect only the named ID. A refusal of an earlier send can still be on its way.
    pub(crate) fn refused(&mut self, id: &str) {
        if let Some(entry) = self.entries.iter_mut().find(|entry| entry.id == id) {
            entry.state = State::Returned(HandedBack::Refused);
        }
    }

    /// Only the viewer asking for the take-back restores the message to its editor.
    pub(crate) fn retracted(&mut self, id: &str) {
        self.entries.retain_mut(|entry| {
            if entry.id != id {
                return true;
            }
            entry.state = State::Returned(HandedBack::Retracted);
            entry.take_back.is_some()
        });
    }

    /// A listing can retire the sending row but never a refusal. The
    /// queue and private replies can reach the viewer on separate paths.
    pub(crate) fn queued(&mut self, id: &str) {
        if let Some(entry) = self.entries.iter_mut().find(|entry| entry.id == id)
            && entry.state == State::Sending
        {
            entry.state = State::Seen(PromptState::Waiting);
        }
    }

    /// The agent has the prompt: it was echoed, or the host lists it as an accepted steer. Both answer a pending
    /// take-back, and neither can be refused any more. Only forget the copy if the send is also safe.
    pub(crate) fn echo(&mut self, id: &str) {
        self.entries.retain_mut(|entry| {
            if entry.id != id {
                return true;
            }
            entry.state = State::Seen(PromptState::Sent);
            entry.awaiting_acceptance = false;
            entry.take_back = None;
            !entry.saved
        });
    }

    /// The list can arrive before its checkpoint. The warning in the transcript
    /// already accounts for it. Keep a copy for rollback and for missing text.
    /// A saved textless entry follows the same eviction rules as its host ID.
    pub(crate) fn listed(&mut self, list: &[Undelivered], accepted: u64) {
        self.accepted = accepted;
        self.entries.retain_mut(|entry| {
            let Some(item) = list.iter().find(|item| item.prompt_id == entry.id) else {
                // Eviction can race the checkpoint acknowledgement. Don't keep a
                // fallback once the host has stopped offering that slot in history.
                entry.text_missing = false;
                return entry.state != State::History;
            };
            entry.text_missing = item.text.is_none();
            if entry.state == State::History {
                return entry.text_missing;
            }
            entry.state = State::Listed {
                uncertain: item.uncertain,
            };
            // A submission can still have its local copy after a save. The list now
            // accounts for it, except when the host left the text out.
            !entry.awaiting_acceptance || !entry.saved || entry.keep_after_save(false)
        });
    }

    /// Only these IDs have made it across the checkpoint boundary. The count tells later sends
    /// how much of the record the host could have forgotten by the next attachment.
    pub(crate) fn saved(&mut self, ids: &[String], accepted: u64) {
        self.accepted = accepted;
        self.entries
            .retain_mut(|entry| !ids.contains(&entry.id) || entry.keep_after_save(false));
    }

    /// A single advance normally releases held sends. An unrelated reset
    /// can advance by one too. Once attached there, a new Clear can have
    /// its own held batch, which a reattach to the same number must keep.
    pub(crate) fn unexpected_reset(&mut self, conversation: u64) {
        if self.conversation.checked_add(1) == Some(conversation) {
            // End only a hold still awaiting the switch. For a batch already
            // ready under the veil, snapshot explains the second advance.
            self.clearing(false);
        }
    }

    /// A complete record identifies the destination. Only the live, non-inert view can
    /// release the prompts, possibly after another attachment to that same conversation.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn snapshot(
        &mut self,
        run: FailedRun,
        conversation: u64,
        clearing: bool,
        ledger: &str,
        accepted: u64,
        record: &[PromptEntry],
        undelivered: &[Undelivered],
    ) {
        let same = run.check(self.run).is_ok();
        self.entries.retain_mut(|entry| {
            entry.closed = false;
            match entry.state {
                State::Returned(_) => return true,
                // A clear or eviction drops even the local fallback. Otherwise the next
                // view would resurrect a message the host removed.
                State::History => {
                    return undelivered
                        .iter()
                        .any(|item| item.prompt_id == entry.id && item.text.is_none());
                }
                State::Held => {
                    // Another viewer can clear again while we're disconnected. Only the immediate
                    // successor of the pre-snapshot baseline belongs to this batch (R-A70GF).
                    let target = self.conversation.checked_add(1);
                    if same && target == Some(conversation) && !clearing {
                        entry.state = State::Ready;
                    } else if same && target.is_some_and(|number| conversation > number) {
                        entry.state = State::Returned(HandedBack::SkippedConversation);
                    } else if !same || conversation != self.conversation || !clearing {
                        entry.state = State::Returned(HandedBack::CutOff);
                    }
                    return true;
                }
                State::Ready => {
                    // Once ready, the baseline is the target itself, even behind the reconnect veil.
                    if same && conversation > self.conversation {
                        entry.state = State::Returned(HandedBack::SkippedConversation);
                    } else if !same || conversation != self.conversation || clearing {
                        entry.state = State::Returned(HandedBack::CutOff);
                    }
                    return true;
                }
                _ => {}
            }
            let listed = undelivered.iter().find(|item| item.prompt_id == entry.id);
            entry.text_missing = listed.is_some_and(|item| item.text.is_none());
            if let Some(found) = record.iter().find(|item| item.prompt_id == entry.id) {
                entry.state = if let Some(item) = listed {
                    State::Listed {
                        uncertain: item.uncertain,
                    }
                } else {
                    State::Seen(found.state)
                };
                entry.saved = found.saved;
                entry.awaiting_acceptance &= !found.read;
                let keep = !found.saved || entry.keep_after_save(true);
                // A take-back that already happened but isn't saved yet still matters on rollback.
                if found.state != PromptState::TakenBack {
                    entry.take_back = None;
                }
                return keep;
            }
            // A list entry can outlive the bounded record.
            if listed.is_some() {
                entry.state = State::History;
                return entry.text_missing;
            }
            // A rollback can reduce the count. Within the window, even the oldest accepted
            // prompt would still be in the record, so the missing one couldn't have arrived.
            entry.state = State::Returned(
                if entry.ledger == ledger
                    && entry.accepted.is_some_and(|sent| {
                        accepted.saturating_sub(sent) <= DIRECT_AGENT_SETTLED_PROMPTS as u64
                    })
                {
                    HandedBack::CutOff
                } else {
                    HandedBack::Possible
                },
            );
            true
        });
        self.run = Some(run);
        self.conversation = conversation;
        // A clear that hasn't switched can still be the one we observed earlier. Keep that ID
        // for observe_opening to compare before this attachment can go live.
        self.opening = clearing;
        if !clearing {
            self.opening_id = None;
        }
        ledger.clone_into(&mut self.ledger);
        self.accepted = accepted;
    }

    /// Claim the batch once, in typing order, with the ledger and count current at the write.
    /// The caller must either hand each prompt to this attachment or call `not_sent` synchronously.
    pub(crate) fn release(&mut self) -> Vec<String> {
        let mut dispatch = Vec::new();
        for entry in &mut self.entries {
            if entry.state == State::Ready {
                entry.state = State::Sending;
                self.ledger.clone_into(&mut entry.ledger);
                entry.accepted = Some(self.accepted);
                dispatch.push(entry.id.clone());
            }
        }
        dispatch
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use farhelm_proto::direct_agent::After;

    const RUN: FailedRun = FailedRun::Id([1; 16]);

    /// Both messages read alike. Only their IDs say which file the user gets back.
    fn pair() -> Outbox<(&'static str, &'static str)> {
        let mut outbox = Outbox::default();
        outbox.snapshot(RUN, 0, false, "host", 100, &[], &[]);
        assert!(outbox.send(
            "a".into(),
            ("same", "left.txt"),
            PromptIntent::Default,
            None,
            MidTurnBehavior::Wait
        ));
        assert!(outbox.send(
            "b".into(),
            ("same", "right.txt"),
            PromptIntent::Default,
            None,
            MidTurnBehavior::Wait
        ));
        outbox
    }

    /// An unsaved echo is enough to forget a delivered message on Replace.
    /// The other send might have reached the old agent and goes to history.
    /// Neither it nor the local batch for a /clear can go to the new agent.
    #[test]
    fn replacement_keeps_only_unconfirmed_or_unsent_prompts() {
        let mut outbox = pair();
        outbox.echo("a");
        outbox.observe_opening(5);
        assert!(!outbox.send(
            "c".into(),
            ("held", "third.txt"),
            PromptIntent::Default,
            None,
            MidTurnBehavior::Wait
        ));
        assert_eq!(outbox.entries.len(), 3);
        outbox.replaced();
        outbox.snapshot(RUN, 1, false, "new", 0, &[], &[]);
        assert!(outbox.release().is_empty());
        assert_eq!(outbox.entries.len(), 2);
        assert_eq!(outbox.entries[0].id, "b");
        assert_eq!(outbox.entries[0].returned(), Some(HandedBack::Possible));
        assert_eq!(outbox.entries[1].id, "c");
        assert_eq!(outbox.entries[1].returned(), Some(HandedBack::CutOff));
    }

    /// Reattach can lose the refusal or the echo. Only the agent's read
    /// evidence lets a saved message go, even after it left the queue.
    /// Only the unconfirmed send needs a warning once the queue is saved.
    #[test]
    fn a_saved_start_or_steer_survives_until_its_answer() {
        for (intent, turn) in [
            (PromptIntent::Default, Some(1)),
            (PromptIntent::Default, None),
            (PromptIntent::Queue, None),
        ] {
            for accepted in [true, false] {
                let mut outbox = Outbox::default();
                outbox.snapshot(RUN, 0, false, "host", 0, &[], &[]);
                assert!(outbox.send(
                    "a".into(),
                    ("guide", "file"),
                    intent,
                    turn,
                    MidTurnBehavior::Steer
                ));
                for state in [PromptState::Waiting, PromptState::Sent] {
                    outbox.snapshot(RUN, 0, false, "host", 1, &[entry(state, true)], &[]);
                    assert_eq!(outbox.entries.len(), 1);
                    assert!(outbox.entries[0].unsettled());
                    assert_eq!(
                        outbox.entries[0].needs_local_copy(),
                        state == PromptState::Sent
                    );
                }
                let mut answer = entry(
                    if accepted {
                        PromptState::Sent
                    } else {
                        PromptState::Refused
                    },
                    true,
                );
                answer.read = accepted;
                outbox.snapshot(RUN, 0, false, "host", 1, &[answer], &[]);
                if accepted {
                    assert!(outbox.entries.is_empty());
                } else {
                    assert_eq!(outbox.entries[0].returned(), Some(HandedBack::Refused));
                    assert_eq!(outbox.entries[0].payload, ("guide", "file"));
                }
            }
        }
    }

    /// The save can beat the reply. If the prompt is refused, even a
    /// delayed queue listing must leave its text and files recoverable.
    /// The refusal restores the warning that the checkpoint retired.
    #[test]
    fn a_refused_queued_start_outlives_an_older_listing() {
        let mut outbox = Outbox::default();
        outbox.snapshot(RUN, 0, false, "host", 0, &[], &[]);
        assert!(outbox.send(
            "a".into(),
            ("start", "file"),
            PromptIntent::Queue,
            None,
            MidTurnBehavior::Steer
        ));
        outbox.queued("a");
        outbox.saved(&["a".into()], 1);
        assert!(outbox.entries[0].unsettled());
        assert!(!outbox.entries[0].needs_local_copy());
        outbox.refused("a");
        assert!(outbox.entries[0].needs_local_copy());
        outbox.queued("a");
        outbox.saved(&["a".into()], 1);
        assert_eq!(outbox.entries[0].returned(), Some(HandedBack::Refused));
        assert_eq!(outbox.entries[0].payload, ("start", "file"));
    }

    fn entry(state: PromptState, saved: bool) -> PromptEntry {
        PromptEntry {
            turn: None,
            prompt_id: "a".into(),
            state,
            saved,
            read: false,
        }
    }

    /// Other viewers can send while this one is inert. A missing ID is conclusive for 64
    /// acceptances after the write, even if many more have passed since the clear opened.
    #[test]
    fn release_uses_the_record_at_the_first_write() {
        let mut outbox = Outbox::default();
        outbox.snapshot(RUN, 1, true, "host", 1, &[], &[]);
        assert!(!outbox.send(
            "mine".into(),
            "message",
            PromptIntent::Default,
            None,
            MidTurnBehavior::Wait
        ));
        outbox.snapshot(RUN, 2, false, "host", 2, &[], &[]);
        assert!(outbox.entries[0].held());
        outbox.saved(&["other".into()], 100);
        assert_eq!(outbox.release(), ["mine"]);
        assert!(!outbox.entries[0].held());
        assert!(outbox.release().is_empty());
        outbox.snapshot(RUN, 2, false, "host", 164, &[], &[]);
        assert_eq!(outbox.entries[0].returned(), Some(HandedBack::CutOff));
    }

    /// A wrapped counter cannot prove which conversation opened. Even an apparent
    /// successor must not release a prompt unless both snapshots identify the run.
    #[test]
    fn a_hold_needs_a_known_run_and_a_representable_successor() {
        for (before, after, from, to) in [
            (RUN, RUN, u64::MAX, 0),
            (FailedRun::Unknown, RUN, 1, 2),
            (FailedRun::Unknown, FailedRun::Unknown, 1, 2),
            (RUN, FailedRun::Unknown, 1, 2),
        ] {
            let mut outbox = Outbox::default();
            outbox.snapshot(before, from, true, "host", 0, &[], &[]);
            assert!(!outbox.send(
                "mine".into(),
                "message",
                PromptIntent::Default,
                None,
                MidTurnBehavior::Wait
            ));
            outbox.snapshot(after, to, false, "host", 0, &[], &[]);
            assert!(outbox.release().is_empty());
            assert_eq!(outbox.entries[0].returned(), Some(HandedBack::CutOff));
        }
    }

    /// While the app waits to send, the run can end or another clear can take over.
    /// Neither leaves any doubt about delivery, even if the host has lost its record.
    #[test]
    fn a_local_prompt_never_follows_a_second_clear_or_a_restart() {
        for close in [true, false] {
            let mut outbox = Outbox::default();
            outbox.snapshot(RUN, 1, true, "host", 1, &[], &[]);
            assert!(!outbox.send(
                "mine".into(),
                "message",
                PromptIntent::Default,
                None,
                MidTurnBehavior::Wait
            ));
            outbox.snapshot(RUN, 2, false, "host", 2, &[], &[]);
            assert!(outbox.entries[0].held());
            if close {
                outbox.close();
            } else {
                outbox.clearing(true);
            }
            assert_eq!(outbox.entries[0].returned(), Some(HandedBack::CutOff));
            let run = if close { FailedRun::Id([2; 16]) } else { RUN };
            outbox.snapshot(run, 3, false, "rebuilt", 0, &[], &[]);
            assert!(outbox.release().is_empty());
            assert_eq!(outbox.entries[0].returned(), Some(HandedBack::CutOff));
        }
    }

    /// Every row of the settlement table must still hold after a closure. In particular,
    /// seeing a queue entry or an echo cannot by itself justify forgetting the local copy.
    #[test]
    fn a_snapshot_accounts_for_each_id_even_after_close() {
        use PromptState::*;
        for closed in [false, true] {
            for state in [Waiting, Sent, TakenBack, Undelivered, Uncertain, Refused] {
                for saved in [false, true] {
                    for requested in [false, true] {
                        let mut outbox = pair();
                        if requested {
                            assert!(outbox.take_back("a", || unreachable!()));
                        }
                        if closed {
                            outbox.close();
                        }
                        outbox.snapshot(RUN, 0, false, "host", 101, &[entry(state, saved)], &[]);
                        assert!(outbox.release().is_empty());
                        let right = outbox.entries.last().unwrap();
                        assert_eq!(
                            (right.id.as_str(), right.payload, right.returned()),
                            ("b", ("same", "right.txt"), Some(HandedBack::CutOff))
                        );
                        let left = outbox.entries.iter().find(|e| e.id == "a");
                        if !saved {
                            let left = left.unwrap();
                            assert_eq!(left.payload, ("same", "left.txt"));
                            assert_eq!(left.returned(), None);
                        } else if state == Refused {
                            assert_eq!(left.unwrap().returned(), Some(HandedBack::Refused));
                        } else if requested && state == TakenBack {
                            assert_eq!(left.unwrap().returned(), Some(HandedBack::Retracted));
                        } else {
                            assert!(
                                left.is_none(),
                                "{state:?} after request={requested}, closed={closed}"
                            );
                        }
                    }
                }
            }
        }
    }

    /// Before the checkpoint a queue update still leaves the local send at risk.
    /// An echo, in contrast, shows a successful send even if the outbox must
    /// retain its payload to reconcile a later reconnect.
    #[test]
    fn pending_queue_and_echo_have_distinct_loss_checks() {
        let mut outbox = pair();
        outbox.queued("a");
        assert!(outbox.entries[0].needs_local_copy());
        outbox.echo("a");
        assert!(!outbox.entries[0].needs_local_copy());
    }

    /// An undelivered ID alone cannot replace the only copy of the user's text.
    #[test]
    fn saved_list_needs_text_to_replace_the_local_copy() {
        for closed in [false, true] {
            for state in [PromptState::Undelivered, PromptState::Uncertain] {
                for text in [None, Some(String::from("same"))] {
                    let mut outbox = pair();
                    if closed {
                        outbox.close();
                    }
                    let missing = text.is_none();
                    let listed = Undelivered {
                        prompt_id: "a".into(),
                        synthetic: false,
                        text,
                        attachments: vec![],
                        missing_files: 0,
                        uncertain: state == PromptState::Uncertain,
                        after: After::First,
                    };
                    outbox.snapshot(RUN, 0, false, "host", 101, &[entry(state, true)], &[listed]);
                    let local = outbox.entries.iter().find(|e| e.id == "a");
                    assert_eq!(local.is_some(), missing);
                    if let Some(local) = local {
                        assert_eq!(local.payload, ("same", "left.txt"));
                        assert_eq!(local.returned(), None);
                        assert!(!local.unsettled());
                        assert!(
                            !local.needs_local_copy(),
                            "Up alone is not an active return"
                        );
                    }
                }
            }
        }
    }

    /// Absence proves non-delivery only within the same ledger's settled window.
    /// A rollback can leave fewer prompts than the viewer saw when it sent.
    #[test]
    fn the_window_starts_at_the_individual_send() {
        for closed in [false, true] {
            for (ledger, count, why) in [
                ("host", 99, HandedBack::CutOff),
                ("host", 164, HandedBack::CutOff),
                ("host", 165, HandedBack::Possible),
                ("other", 100, HandedBack::Possible),
            ] {
                let mut outbox = pair();
                outbox.echo("b");
                assert_eq!(outbox.entries[0].returned(), None);
                if closed {
                    outbox.close();
                    assert!(
                        outbox
                            .entries
                            .iter()
                            .all(|e| e.returned() == Some(HandedBack::Possible))
                    );
                }
                outbox.snapshot(FailedRun::Id([2; 16]), 0, false, ledger, count, &[], &[]);
                assert_eq!(outbox.entries.len(), 2);
                for e in &outbox.entries {
                    assert_eq!(e.returned(), Some(why));
                }
            }
        }
    }

    /// The two possible replies race the checkpoint. Seeing the send saved must
    /// leave the original files available until the host says which outcome won.
    #[test]
    fn saving_the_send_cannot_swallow_a_take_back() {
        for sent in [false, true] {
            let mut outbox = pair();
            assert!(outbox.take_back("a", || unreachable!()));
            outbox.queued("a");
            outbox.saved(&["a".into()], 101);
            assert!(outbox.entries[0].requested());
            if sent {
                outbox.echo("a");
                assert_eq!(outbox.entries.len(), 1);
                assert_eq!(outbox.entries[0].id, "b");
            } else {
                outbox.retracted("a");
                assert_eq!(outbox.entries[0].payload, ("same", "left.txt"));
                assert_eq!(outbox.entries[0].returned(), Some(HandedBack::Retracted));
            }
        }
    }

    /// Why: a steer the agent accepted can wait minutes for its echo. Keeping its copy that long would warn about an
    /// unsettled message on Quit, and leaving a take-back open would promise a return that can't come.
    ///
    /// Spec: once the host lists a steer as accepted, a take-back ends and the saved copy goes, whether the listing
    /// comes live before the save or in a snapshot whose record still calls the steer unread.
    #[test]
    fn acceptance_settles_a_steer_before_its_echo() {
        for live in [true, false] {
            let mut outbox = Outbox::default();
            outbox.snapshot(RUN, 0, false, "host", 0, &[], &[]);
            assert!(outbox.send(
                "a".into(),
                ("steer", "file"),
                PromptIntent::Default,
                Some(1),
                MidTurnBehavior::Steer
            ));
            if live {
                assert!(outbox.take_back("a", || unreachable!()));
                outbox.echo("a");
                assert!(!outbox.entries[0].requested());
                assert!(!outbox.entries[0].needs_local_copy());
                outbox.saved(&["a".into()], 1);
            } else {
                let unread = entry(PromptState::Sent, true);
                outbox.snapshot(RUN, 0, false, "host", 1, &[unread], &[]);
                assert!(outbox.entries[0].needs_local_copy());
                outbox.echo("a");
            }
            assert!(outbox.entries.is_empty(), "live {live}");
        }
    }

    /// A queue listing may be much older than its take-back. The current count
    /// cannot rule out eviction even if it hasn't changed since Escape.
    #[test]
    fn an_old_queue_listing_has_no_send_count() {
        let mut outbox = pair();
        assert!(outbox.take_back("old", || ("same", "third.txt")));
        outbox.snapshot(RUN, 0, false, "host", 100, &[], &[]);
        let returned = outbox.entries.last().unwrap();
        assert_eq!(returned.id, "old");
        assert_eq!(returned.returned(), Some(HandedBack::Possible));
    }

    /// Losing the live acknowledgement can cost neither the saved send nor
    /// an independent take-back of it. A reattach lets Escape ask again.
    #[test]
    fn a_saved_queue_entry_can_be_taken_back_again() {
        let mut outbox = pair();
        outbox.queued("a");
        assert!(outbox.entries[0].unsettled());
        outbox.snapshot(
            RUN,
            0,
            false,
            "host",
            101,
            &[entry(PromptState::Waiting, true)],
            &[],
        );
        assert_eq!(outbox.entries.len(), 1);
        assert!(outbox.take_back("a", || ("same", "from queue")));
        assert!(!outbox.take_back("a", || unreachable!()));
        outbox.snapshot(
            RUN,
            0,
            false,
            "host",
            101,
            &[entry(PromptState::Waiting, true)],
            &[],
        );
        assert!(outbox.take_back("a", || ("same", "from new queue")));
        outbox.retracted("a");
        let returned = outbox.entries.last().unwrap();
        assert_eq!(returned.payload, ("same", "from new queue"));
        assert_eq!(returned.returned(), Some(HandedBack::Retracted));
    }
}
