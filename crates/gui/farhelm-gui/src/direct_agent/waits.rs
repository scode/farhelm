//! What a line under a message says the message waits for, and from when (R-P2FZ3, R-F20D9).
//!
//! The host says what each prompt waits for and since when. This only turns that into words and decides when they show,
//! so nothing here or in the view asks which agent runs. There are two kinds of message with such a line: one without a
//! place in the conversation yet, drawn below it, and one that has its row and still lacks a sign that the agent read it.
//!
//! A wait is a status and never output. It adds no row, so a selection, the count of new lines and the reader's place
//! don't know about it. Only the height of the row it stands under does ([`super::geometry`]).

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use farhelm_proto::direct_agent::{QueuedPrompt, UnreadPrompt, WaitsOn};

use super::view::{elapsed_duration, pinned_elapsed};

/// How long a message waits behind the agent's work before its line shows. Most are taken sooner, and a line that only
/// flickers by would be noise. The maintainer's choice, like [`PICKUP_AFTER`].
const BUSY_AFTER: Duration = Duration::from_secs(3);

/// How long an idle agent may take to show that it read its prompt before the line says it hasn't. An ordinary reply can
/// take several seconds to start.
const PICKUP_AFTER: Duration = Duration::from_secs(10);

/// What a message waits for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum On {
    TurnEnd,
    CurrentStep,
    /// The agent has the prompt and will say when it reads it.
    Pickup,
    /// The agent has the prompt and never says when it reads one, so there is nothing to count toward.
    Unconfirmed,
}

impl On {
    fn words(self) -> &'static str {
        match self {
            Self::TurnEnd => "Waiting for the turn to end",
            Self::CurrentStep => "Waiting for the current step",
            Self::Pickup => "Not picked up yet",
            Self::Unconfirmed => "Sent, can't confirm pickup",
        }
    }

    fn after(self) -> Duration {
        match self {
            Self::TurnEnd | Self::CurrentStep | Self::Unconfirmed => BUSY_AFTER,
            Self::Pickup => PICKUP_AFTER,
        }
    }

    /// Whether the line shows how long it has been.
    fn timed(self) -> bool {
        match self {
            Self::TurnEnd | Self::CurrentStep | Self::Pickup => true,
            Self::Unconfirmed => false,
        }
    }
}

/// One message's wait, as the host described it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Wait {
    on: On,
    since_ms: Option<u64>,
}

impl Wait {
    /// The wait of a prompt the host lists. None while the host gives no reason, as for a steer it still holds.
    pub(super) fn listed(prompt: &QueuedPrompt) -> Option<Self> {
        let wait = prompt.wait?;
        Some(Self {
            on: match wait.on {
                WaitsOn::TurnEnd => On::TurnEnd,
                WaitsOn::CurrentStep => On::CurrentStep,
            },
            since_ms: wait.since_ms,
        })
    }

    /// The wait of a prompt that is in the conversation without a sign that the agent read it.
    pub(super) fn unread(prompt: &UnreadPrompt) -> Self {
        Self {
            on: if prompt.reports_reads {
                On::Pickup
            } else {
                On::Unconfirmed
            },
            since_ms: prompt.since_ms,
        }
    }

    /// How long it has been at `now`, or `None` if the host doesn't know since when. A start in the future, from a host
    /// whose clock is ahead, counts as just now (R-3WY57).
    fn span(self, now: SystemTime) -> Option<Duration> {
        elapsed_duration(self.since_ms?, now)
    }

    /// The line at `now`. `None` while it is too early for one. Without a known start nothing says it is too early, so
    /// the words show at once and the time is left out.
    pub(super) fn text(self, now: SystemTime) -> Option<String> {
        let words = self.on.words();
        let Some(span) = self.span(now) else {
            return Some(words.to_owned());
        };
        if span < self.on.after() {
            return None;
        }
        Some(if self.on.timed() {
            // Keep the separator with the time when a narrow pane breaks between the words and the time.
            format!("{words} ·\u{a0}{}", pinned_elapsed(span))
        } else {
            words.to_owned()
        })
    }

    /// Whether the line will be another one later without anything new from the host: it is still to show, or it counts.
    pub(super) fn changes(self, now: SystemTime) -> bool {
        self.span(now)
            .is_some_and(|span| self.on.timed() || span < self.on.after())
    }

    /// The first time after `now` at which [`Self::text`] can be another one.
    pub(super) fn next_change(self, now: SystemTime) -> Option<SystemTime> {
        let span = self.span(now).filter(|_| self.changes(now))?;
        let next = if span < self.on.after() {
            self.on.after()
        } else {
            Duration::from_secs(span.as_secs() + 1)
        };
        UNIX_EPOCH.checked_add(Duration::from_millis(self.since_ms?) + next)
    }
}

#[cfg(test)]
mod tests {
    use farhelm_proto::direct_agent::PromptWait;

    use super::*;

    /// When every wait here starts, unless a test says otherwise.
    const START_MS: u64 = 1_000_000;

    fn at(after_ms: u64) -> SystemTime {
        UNIX_EPOCH + Duration::from_millis(START_MS + after_ms)
    }

    fn listed(on: WaitsOn, since_ms: Option<u64>) -> Wait {
        Wait::listed(&QueuedPrompt {
            wait: Some(PromptWait { on, since_ms }),
            synthetic: false,
            checkpoint_bytes: 0,
            text: "next".into(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: "p".into(),
        })
        .unwrap()
    }

    fn unread(reports_reads: bool, since_ms: Option<u64>) -> Wait {
        Wait::unread(&UnreadPrompt {
            prompt_id: "p".into(),
            since_ms,
            reports_reads,
        })
    }

    /// Why: the words and the delays are the maintainer's, agreed on a mock. A line one second early would show under
    /// prompts that are picked up normally.
    ///
    /// Spec: each kind shows nothing a millisecond before its delay and its words at the delay, 3 seconds while the agent
    /// is busy and 10 for a prompt an idle agent was given. All but the last count, in the activity line's units. The
    /// clock is asked for exactly the moment the line is due.
    #[test]
    fn a_wait_shows_its_words_from_its_delay_on() {
        let since = Some(START_MS);
        for (wait, after_ms, first, later) in [
            (
                listed(WaitsOn::TurnEnd, since),
                3_000,
                "Waiting for the turn to end ·\u{a0}3s",
                "Waiting for the turn to end ·\u{a0}1m 20s",
            ),
            (
                listed(WaitsOn::CurrentStep, since),
                3_000,
                "Waiting for the current step ·\u{a0}3s",
                "Waiting for the current step ·\u{a0}1m 20s",
            ),
            (
                unread(true, since),
                10_000,
                "Not picked up yet ·\u{a0}10s",
                "Not picked up yet ·\u{a0}1m 20s",
            ),
            (
                unread(false, since),
                3_000,
                "Sent, can't confirm pickup",
                "Sent, can't confirm pickup",
            ),
        ] {
            assert_eq!(wait.text(at(after_ms - 1)), None);
            assert!(wait.changes(at(after_ms - 1)));
            assert_eq!(wait.next_change(at(0)), Some(at(after_ms)));
            assert_eq!(wait.text(at(after_ms)).as_deref(), Some(first));
            assert_eq!(wait.text(at(80_999)).as_deref(), Some(later));
        }
    }

    /// Why: a counting line has to keep the one-second clock and a still one must not, or an idle pane would redraw every
    /// second for as long as Antigravity says nothing.
    ///
    /// Spec: once shown, a counting wait changes at the next whole second and the one without a time never again.
    #[test]
    fn only_a_counting_wait_keeps_the_clock() {
        let counting = unread(true, Some(START_MS));
        assert_eq!(counting.next_change(at(12_300)), Some(at(13_000)));
        let still = unread(false, Some(START_MS));
        assert!(!still.changes(at(3_000)));
        assert_eq!(still.next_change(at(3_000)), None);
    }

    /// Why: a message from an older checkpoint has no start. Inventing one would count from when it happened to be drawn
    /// (R-3WY57). The host's clock can also be ahead of this one.
    ///
    /// Spec: without a start, or with zero for one, the words show at once without a time and nothing is due. A start in
    /// the future shows nothing and is due at its own delay.
    #[test]
    fn an_unknown_start_has_no_time_and_a_future_one_no_line() {
        for since in [None, Some(0)] {
            let wait = listed(WaitsOn::TurnEnd, since);
            assert_eq!(
                wait.text(at(0)).as_deref(),
                Some("Waiting for the turn to end")
            );
            assert!(!wait.changes(at(0)));
            assert_eq!(wait.next_change(at(0)), None);
        }
        let ahead = listed(WaitsOn::TurnEnd, Some(START_MS + 60_000));
        assert_eq!(ahead.text(at(0)), None);
        assert_eq!(ahead.next_change(at(0)), Some(at(63_000)));
    }
}
