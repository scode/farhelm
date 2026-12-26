//! The status-sound rules: one observation of the fleet in, at most one sound out.
//!
//! CONTRACT/notifications-alerts.md, the sounds rules, ported from the old app's `detectEvents` and `chooseSound`
//! (`assets/sounds.js`) and the history its Rust side kept between reads (`History`, `StatusScope` in `sounds.rs`).
//!
//! Here's the TLDR of the decision. An observation is compared with the one before it and yields events: every
//! approval id this UI session has never seen, every visible session that is now waiting and was not (including one
//! that was not visible before), and every visible session that went from running to idle. Of those, only the most
//! urgent kind whose switch is on and which has at least one event not about the quiet session plays. Everything else
//! is consumed silently: an observation always becomes the baseline for the next, whether or not it played, so turning
//! a switch on or moving the window's focus never replays an earlier event.
//!
//! Four things keep statuses silent while approvals are still judged:
//!
//! - The first observation of a UI session is the snapshot the window started or reset with, and records sessions
//!   and approvals without a sound.
//! - A change of the sidebar's view (its host selector or status filter) records the new view's statuses without a
//!   sound, because sessions entering the view were not seen changing. Approval requests are not filtered by the view
//!   (R-2KP80: "approval cards are always shown"), so a new one in the same observation still rings.
//! - A session of a host whose first list this UI session has not heard yet ([`Observation::unlisted`]) is recorded
//!   without a sound: that list belongs to the state already there at startup (R-J5VZS). Other sessions in the same
//!   observation are judged.
//! - A session that disappears raises nothing; only status edges of visible sessions do.
//!
//! A new SSH question can ring even in the first snapshot. It is a host request with a deadline, independent of
//! the selected session. The usual priority still limits an observation to one sound.
//!
//! The owner of a [`SoundRules`] keeps one per UI session and drops it on a reset, so the next connection's snapshot is
//! a fresh first observation. Seen approval and question ids live as long as the [`SoundRules`] does.

use std::collections::{BTreeMap, HashSet};

use farhelm_proto::SessionStatus;
use farhelm_proto::ui_channel::Preferences;

use super::Sound;

// ---- The observation ------------------------------------------------------------------------------------------------

/// A session's status, reduced to what can raise a sound.
///
/// Only edges into Waiting, and from Running to Idle, ring, so every other status (unknown, exited, failed,
/// interrupted) is one [`Status::Other`]. That is the old `status_words` reduction: exit codes, error details and the
/// rest of a row cannot manufacture a transition, and a change between two such statuses is not an edge at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Running,
    Waiting,
    Idle,
    /// Unknown, exited, failed, interrupted, or still starting up after Restart. Going idle from any
    /// of these finishes no turn, but a new wait still rings (R-5SAXR).
    Other,
}

impl From<&SessionStatus> for Status {
    /// Listed out rather than caught by a wildcard so a status added to the protocol has to be placed here on purpose.
    fn from(status: &SessionStatus) -> Status {
        match status {
            SessionStatus::Running => Status::Running,
            SessionStatus::Waiting => Status::Waiting,
            SessionStatus::Idle => Status::Idle,
            SessionStatus::Unknown
            | SessionStatus::Exited { .. }
            | SessionStatus::Error { .. }
            | SessionStatus::Interrupted => Status::Other,
        }
    }
}

/// One pending approval request, as far as the rules care: its id and the session that asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Approval {
    /// The helm's request id, unique for the helm process's life. Once seen, it never rings again in this UI session.
    pub id: String,
    /// The id of the session that asked, so the quiet session's own request stays quiet.
    pub session: String,
}

/// The sound switches, one per [`Sound`]: shared helm preferences, which the rules' owner reads when it observes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Switches {
    pub approval: bool,
    pub ssh_sign_in: bool,
    pub waiting: bool,
    pub turn_finished: bool,
}

impl Switches {
    /// Whether `sound`'s switch is on.
    pub fn enabled(self, sound: Sound) -> bool {
        match sound {
            Sound::SshSignIn => self.ssh_sign_in,
            Sound::Approval => self.approval,
            Sound::Waiting => self.waiting,
            Sound::TurnFinished => self.turn_finished,
        }
    }

    /// The switches as the helm's shared preference row stores them, each unset field reading as its default
    /// ([`Switches::default`]); `None` (no row pushed) is all defaults.
    ///
    /// The one place an unset field is read, so the owner that plays and the Settings switches that show the choice can
    /// never disagree about a helm that never stored one.
    pub fn from_preferences(preferences: Option<&Preferences>) -> Switches {
        let defaults = Switches::default();
        let stored = |field: fn(&Preferences) -> Option<bool>, default: bool| {
            preferences.and_then(field).unwrap_or(default)
        };
        Switches {
            approval: stored(|row| row.sound_approval, defaults.approval),
            ssh_sign_in: stored(|row| row.sound_ssh_sign_in, defaults.ssh_sign_in),
            waiting: stored(|row| row.sound_waiting, defaults.waiting),
            turn_finished: stored(|row| row.sound_turn_finished, defaults.turn_finished),
        }
    }
}

impl Default for Switches {
    /// R-5SAXR's defaults, which an unset preference means: waiting and approval on, turn finished off.
    fn default() -> Switches {
        Switches {
            approval: true,
            ssh_sign_in: true,
            waiting: true,
            turn_finished: false,
        }
    }
}

/// Everything one decision needs, built by the rules' owner from the store at the moment it observes.
///
/// The rules read nothing else, so this is also the whole contract with that owner. Session ids are the raw ids the
/// helm sends, never a display spelling, so two sessions cannot merge into one history entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observation {
    /// Names the view the statuses below answer: the sidebar's host selector and status filter. A value different from
    /// the previous observation's says the view changed, so the statuses are recorded without being judged. The owner
    /// moves it on every observation while it cannot tell which view the listing answers (a filter change not yet
    /// answered, a sessions collection the helm could not read), and once more when that is known again, so the first
    /// observation of the new view's listing is recorded rather than judged against the old view's.
    ///
    /// It is a counter rather than the query itself so that leaving a view and coming back between two observations
    /// still counts as a change: the old app's `StatusScope` kept a generation for the same reason, because statuses
    /// remembered from the first visit to a view say nothing about what happened while it was not shown.
    pub view: u64,
    /// The visible sessions' statuses, keyed by session id: exactly the sessions the sidebar's current query lists.
    pub statuses: BTreeMap<String, Status>,
    /// Every pending approval request, whatever the view shows.
    pub approvals: Vec<Approval>,
    /// Open SSH question ids. They are host-level events independent of the session filter and mute.
    pub ssh_questions: Vec<String>,
    /// The session that stays quiet: the open session while its window is active, or `None`. Its waiting, its turn
    /// finishing and its own approval requests do not ring (they are still consumed).
    pub quiet: Option<String>,
    /// Sessions whose shared mute silences the turn-finished sound only.
    pub muted: HashSet<String>,
    /// Sessions whose statuses are recorded without a sound because their host had not yet been seen connected with a
    /// session list before this observation. Which hosts those are is the owner's to know.
    pub unlisted: HashSet<String>,
    /// The switches as they are now. A disabled event is consumed like a played one.
    pub switches: Switches,
}

// ---- The rules ------------------------------------------------------------------------------------------------------

/// The history one UI session's decisions need: what the previous observation saw, and every approval id ever seen.
///
/// Approval ids are the UI session's whole seen history, not the requests still pending: a request that leaves the
/// list and is presented again (a later listing repeating it) must not ring a second time.
#[derive(Debug, Default)]
pub struct SoundRules {
    /// `None` until the first observation, which establishes the baseline for sessions and approvals.
    previous: Option<Previous>,
    /// Every approval id observed in this UI session, pending or not.
    seen_approvals: HashSet<String>,
    /// Question ids are never reused by the helm. Consume an id even when its switch is off.
    seen_questions: HashSet<String>,
}

/// The status edges the window can hear start at its last observation.
/// Mute belongs to that observation too, since two helm changes can reach
/// a window in a single listing.
#[derive(Debug)]
struct Previous {
    view: u64,
    statuses: BTreeMap<String, Status>,
    muted: HashSet<String>,
}

/// One status or approval change that may raise a sound, and the session it concerns (for the quiet check).
struct Event<'a> {
    sound: Sound,
    session: &'a str,
}

impl SoundRules {
    /// Rules with no history. The first observation can announce a pending SSH question.
    pub fn new() -> SoundRules {
        SoundRules::default()
    }

    /// Records `current` as the baseline for the next observation and returns the one sound it calls for, if any.
    ///
    /// The sound is the most urgent kind ([`Sound::PRIORITY`]) that is enabled and has at least one event not about
    /// the quiet session. A quiet or disabled event never hides a less urgent audible one, and however many sessions
    /// change at once, one observation plays at most one sound.
    pub fn observe(&mut self, current: Observation) -> Option<Sound> {
        let new_question = current
            .ssh_questions
            .iter()
            .any(|id| !self.seen_questions.contains(id));
        let sign_in = (new_question && current.switches.enabled(Sound::SshSignIn))
            .then_some(Sound::SshSignIn);
        let sound = sign_in.or_else(|| {
            self.previous.as_ref().and_then(|previous| {
                // A changed view has no status history to compare against: its statuses are recorded, not judged.
                let statuses = (previous.view == current.view).then_some(&previous.statuses);
                let events = self.events(statuses, &current);
                choose(&events, &current, &previous.muted)
            })
        });
        self.seen_questions.extend(current.ssh_questions);
        self.seen_approvals
            .extend(current.approvals.into_iter().map(|approval| approval.id));
        self.previous = Some(Previous {
            view: current.view,
            statuses: current.statuses,
            muted: current.muted,
        });
        sound
    }

    /// The events between `previous` statuses (`None` when the view changed) and `current`.
    ///
    /// A session absent from `previous` counts as not waiting and not running, so a newly visible session rings only
    /// when it is already waiting: idle alone is no evidence this client saw a turn finish. A session named in
    /// [`Observation::unlisted`] yields no status event; its approval requests do.
    fn events<'a>(
        &self,
        previous: Option<&BTreeMap<String, Status>>,
        current: &'a Observation,
    ) -> Vec<Event<'a>> {
        let approvals = current
            .approvals
            .iter()
            .filter(|approval| !self.seen_approvals.contains(&approval.id))
            .map(|approval| Event {
                sound: Sound::Approval,
                session: &approval.session,
            });
        let statuses = previous.into_iter().flat_map(|previous| {
            current
                .statuses
                .iter()
                .filter(|(session, _)| !current.unlisted.contains(*session))
                .filter_map(move |(session, &status)| {
                    let before = previous.get(session).copied();
                    let sound = match status {
                        Status::Waiting if before != Some(Status::Waiting) => Sound::Waiting,
                        Status::Idle if before == Some(Status::Running) => Sound::TurnFinished,
                        _ => return None,
                    };
                    Some(Event { sound, session })
                })
        });
        approvals.chain(statuses).collect()
    }
}

/// Filter each event before choosing a sound, so a quiet or muted session
/// cannot suppress an audible event from another session. A finishing
/// observation that also removes the mute stays quiet: the window may
/// have missed the finish while it was muted. The next observed unmuted
/// turn can ring normally.
fn choose(
    events: &[Event<'_>],
    current: &Observation,
    previously_muted: &HashSet<String>,
) -> Option<Sound> {
    Sound::PRIORITY.into_iter().find(|&sound| {
        current.switches.enabled(sound)
            && events.iter().any(|event| {
                event.sound == sound
                    && current.quiet.as_deref() != Some(event.session)
                    && (sound != Sound::TurnFinished
                        || (!current.muted.contains(event.session)
                            && !previously_muted.contains(event.session)))
            })
    })
}

// ---- Tests ----------------------------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    //! The rules' acceptance cases, ported from the old app's `e2e/tests/sounds.spec.ts` at the reference commit (its
    //! status, view, quiet and first-read cases) and from the rules it exercised in `sounds.js`. The old spec's touch
    //! and Web Audio cases are playback, which is not here; its "initial status baseline does not wait for the first
    //! approval reply" case answered approvals and sessions arriving in separate reads, which the pushed snapshot does
    //! not do, so it has no counterpart.

    use super::*;
    /// An observation in view 0 with the default switches, nothing quiet, and the given statuses and approvals.
    fn obs(statuses: &[(&str, Status)], approvals: &[(&str, &str)]) -> Observation {
        Observation {
            view: 0,
            statuses: statuses
                .iter()
                .map(|(id, status)| ((*id).to_owned(), *status))
                .collect(),
            approvals: approvals
                .iter()
                .map(|(id, session)| Approval {
                    id: (*id).to_owned(),
                    session: (*session).to_owned(),
                })
                .collect(),
            quiet: None,
            ssh_questions: Vec::new(),
            muted: HashSet::new(),
            unlisted: HashSet::new(),
            switches: Switches::default(),
        }
    }

    /// Rules that have already observed `first`, so the next observation is judged.
    fn after(first: Observation) -> SoundRules {
        let mut rules = SoundRules::new();
        assert_eq!(
            rules.observe(first),
            None,
            "premise: the first observation is silent"
        );
        rules
    }

    /// Every switch on, so tests about priority and quiet are not shaped by the turn-finished default.
    fn all_on() -> Switches {
        Switches {
            approval: true,
            ssh_sign_in: true,
            waiting: true,
            turn_finished: true,
        }
    }

    use Status::{Idle, Other, Running, Waiting};

    /// R-J5VZS: "Initial session and approval state is silent", whether the window has just started or has reset. A
    /// window that opens onto a waiting session and a pending approval must not ring for either, and must still ring
    /// for an approval that arrives later.
    #[test]
    fn first_observation_records_existing_attention_silently() {
        let mut rules = SoundRules::new();
        let first = obs(&[("s", Waiting)], &[("already", "s")]);
        assert_eq!(rules.observe(first), None);
        let later = obs(&[("s", Waiting)], &[("already", "s"), ("new", "s")]);
        assert_eq!(rules.observe(later), Some(Sound::Approval));
    }

    /// Specifies the status edges: into Waiting from anything else rings, Running to Idle rings turn finished, and
    /// staying put, Waiting to Idle, and Other to Idle ring nothing. These are the whole status vocabulary of sounds.
    #[test]
    fn status_edges() {
        let switches = all_on();
        let cases = [
            (Running, Waiting, Some(Sound::Waiting)),
            (Idle, Waiting, Some(Sound::Waiting)),
            (Other, Waiting, Some(Sound::Waiting)),
            (Waiting, Waiting, None),
            (Running, Idle, Some(Sound::TurnFinished)),
            (Waiting, Idle, None),
            (Other, Idle, None),
            (Idle, Idle, None),
            (Idle, Running, None),
            (Running, Other, None),
        ];
        for (before, now, expected) in cases {
            let mut rules = after(Observation {
                switches,
                ..obs(&[("s", before)], &[])
            });
            let sound = rules.observe(Observation {
                switches,
                ..obs(&[("s", now)], &[])
            });
            assert_eq!(sound, expected, "{before:?} -> {now:?}");
        }
    }

    /// What a host's first list says happened before the app could hear it, so it must not ring, and must not hide what
    /// did just happen elsewhere (R-J5VZS). Specified: a session of a host not listed yet starting to wait plays
    /// nothing alone; when another session finishes a turn in the same observation, that plays; the unlisted session's
    /// approval request plays; and its silent wait is consumed, so staying waiting once its host is listed plays
    /// nothing, while running and waiting again plays.
    #[test]
    fn a_session_of_a_host_not_listed_yet_is_recorded_silently() {
        let unlisted = |observation: Observation| Observation {
            unlisted: HashSet::from(["far".to_owned()]),
            switches: all_on(),
            ..observation
        };
        let running = || unlisted(obs(&[("far", Running), ("near", Running)], &[]));
        let mut rules = after(running());
        assert_eq!(
            rules.observe(unlisted(obs(&[("far", Waiting), ("near", Running)], &[]))),
            None
        );

        let mut rules = after(running());
        assert_eq!(
            rules.observe(unlisted(obs(&[("far", Waiting), ("near", Idle)], &[]))),
            Some(Sound::TurnFinished),
            "another session is judged"
        );
        assert_eq!(
            rules.observe(unlisted(obs(
                &[("far", Waiting), ("near", Idle)],
                &[("ask", "far")]
            ))),
            Some(Sound::Approval)
        );
        assert_eq!(
            rules.observe(obs(&[("far", Waiting), ("near", Idle)], &[("ask", "far")])),
            None,
            "still waiting is no new edge"
        );
        rules.observe(obs(&[("far", Running)], &[]));
        assert_eq!(
            rules.observe(obs(&[("far", Waiting)], &[])),
            Some(Sound::Waiting)
        );
    }

    /// A session that appears (created, or matching a status filter now) has no witnessed history: it rings only when
    /// already waiting, never turn finished for arriving idle, and a session that disappears rings nothing.
    #[test]
    fn appearing_and_disappearing_sessions() {
        let switches = all_on();
        let mut rules = after(Observation {
            switches,
            ..obs(&[("gone", Waiting)], &[])
        });
        let idle = Observation {
            switches,
            ..obs(&[("new", Idle)], &[])
        };
        assert_eq!(rules.observe(idle), None);
        let waiting = Observation {
            switches,
            ..obs(&[("new", Idle), ("newer", Waiting)], &[])
        };
        assert_eq!(rules.observe(waiting), Some(Sound::Waiting));
    }

    /// Approval ids are remembered for the UI session, not only while pending: a request that leaves the list and is
    /// presented again must not ring twice, which a comparison against the previous observation alone would miss.
    #[test]
    fn a_seen_approval_never_rings_again() {
        let mut rules = after(obs(&[], &[]));
        assert_eq!(
            rules.observe(obs(&[], &[("a", "s")])),
            Some(Sound::Approval)
        );
        assert_eq!(rules.observe(obs(&[], &[("a", "s")])), None);
        assert_eq!(rules.observe(obs(&[], &[])), None);
        assert_eq!(rules.observe(obs(&[], &[("a", "s")])), None);
    }

    /// R-2KP80: new approval requests sound regardless of the sidebar's filters. A request from a session the view
    /// does not list still rings.
    #[test]
    fn approvals_ring_for_sessions_outside_the_view() {
        let mut rules = after(obs(&[("visible", Running)], &[]));
        let ask = obs(&[("visible", Running)], &[("a", "hidden")]);
        assert_eq!(rules.observe(ask), Some(Sound::Approval));
    }

    /// R-J5VZS, R-2KP80: changing the sidebar's view silently records its existing statuses, but approvals are not
    /// filtered. Ported from the old spec's status-segment and host-selector cases: a newly visible waiting session is
    /// quiet on the change, an approval in the same observation still rings, and later edges inside the new view ring
    /// again.
    #[test]
    fn a_view_change_records_statuses_silently_but_judges_approvals() {
        let mut rules = after(obs(&[("s", Running)], &[]));
        let changed = Observation {
            view: 1,
            ..obs(&[("other", Waiting)], &[])
        };
        assert_eq!(
            rules.observe(changed),
            None,
            "newly visible waiting session"
        );

        let with_ask = Observation {
            view: 2,
            ..obs(&[("s", Waiting)], &[("a", "s")])
        };
        assert_eq!(rules.observe(with_ask), Some(Sound::Approval));

        let running = Observation {
            view: 2,
            ..obs(&[("s", Running)], &[("a", "s")])
        };
        assert_eq!(rules.observe(running), None);
        let waiting = Observation {
            view: 2,
            ..obs(&[("s", Waiting)], &[("a", "s")])
        };
        assert_eq!(rules.observe(waiting), Some(Sound::Waiting));
    }

    /// R-KTGQA: the open session stays quiet while its window is active. Its waiting and its own approval request
    /// are quiet, and once another session is the quiet one, the first session's next edge rings. Ported from the old
    /// spec's "active open session is quiet" case.
    #[test]
    fn the_quiet_session_stays_quiet() {
        let mut rules = after(obs(&[("s", Running), ("o", Running)], &[]));
        let quiet = Observation {
            quiet: Some("s".to_owned()),
            ..obs(&[("s", Waiting), ("o", Running)], &[("a", "s")])
        };
        assert_eq!(rules.observe(quiet), None);

        let moved = |status| Observation {
            quiet: Some("o".to_owned()),
            ..obs(&[("s", status), ("o", Running)], &[("a", "s")])
        };
        assert_eq!(rules.observe(moved(Running)), None);
        assert_eq!(rules.observe(moved(Waiting)), Some(Sound::Waiting));
    }

    /// R-Q0QA2: each observation plays only its most urgent enabled, non-quiet event. Specifies the priority, and
    /// that a quiet or disabled event never hides a less urgent audible one (the old `chooseSound`).
    #[test]
    fn priority_skips_quiet_and_disabled_events() {
        let start = || {
            after(Observation {
                switches: all_on(),
                ..obs(&[("w", Running), ("f", Running)], &[])
            })
        };
        let everything = |quiet: Option<&str>, switches| Observation {
            quiet: quiet.map(str::to_owned),
            switches,
            ..obs(&[("w", Waiting), ("f", Idle)], &[("a", "q")])
        };

        assert_eq!(
            start().observe(everything(None, all_on())),
            Some(Sound::Approval)
        );
        assert_eq!(
            start().observe(everything(Some("q"), all_on())),
            Some(Sound::Waiting)
        );
        let no_approval = Switches {
            approval: false,
            ..all_on()
        };
        assert_eq!(
            start().observe(everything(None, no_approval)),
            Some(Sound::Waiting)
        );
        let only_finished = Switches {
            approval: false,
            ssh_sign_in: true,
            waiting: false,
            turn_finished: true,
        };
        assert_eq!(
            start().observe(everything(None, only_finished)),
            Some(Sound::TurnFinished)
        );
        assert_eq!(
            start().observe(everything(None, Switches::default())),
            Some(Sound::Approval)
        );
        let none = Switches {
            approval: false,
            ssh_sign_in: true,
            waiting: false,
            turn_finished: false,
        };
        assert_eq!(start().observe(everything(None, none)), None);
    }

    /// Muting a session only consumes its turn-finished sound. The same
    /// session can still catch the user's attention with a wait or approval.
    #[test]
    fn mute_consumes_the_turn_finished_sound_only() {
        let start = || after(obs(&[("a", Running)], &[]));
        let muted = |status, approvals| Observation {
            muted: HashSet::from(["a".to_owned()]),
            switches: all_on(),
            ..obs(&[("a", status)], approvals)
        };
        assert_eq!(start().observe(muted(Idle, &[])), None);
        assert_eq!(start().observe(muted(Waiting, &[])), Some(Sound::Waiting));
        assert_eq!(
            start().observe(muted(Idle, &[("new", "a")])),
            Some(Sound::Approval)
        );
    }

    /// The fleet can deliver the finished turn and the end of mute
    /// together. Keep that edge quiet, then ring for a new unmuted turn.
    #[test]
    fn finish_and_end_of_mute_in_one_update_stay_quiet() {
        let at = |status| Observation {
            switches: all_on(),
            ..obs(&[("a", status)], &[])
        };
        let mut rules = after(Observation {
            muted: HashSet::from(["a".to_owned()]),
            ..at(Running)
        });
        assert_eq!(rules.observe(at(Idle)), None);
        assert_eq!(rules.observe(at(Running)), None);
        assert_eq!(rules.observe(at(Idle)), Some(Sound::TurnFinished));
    }

    /// The first question is audible even with a selected quiet session and with no previous snapshot. Repeated
    /// pushes and later preference changes do not play it again. A different question still rings.
    #[test]
    fn ssh_questions_ring_once_and_disabled_questions_are_consumed() {
        let mut rules = SoundRules::new();
        let at = |id: &str, on| Observation {
            ssh_questions: vec![id.to_owned()],
            quiet: Some("selected".to_owned()),
            switches: Switches {
                ssh_sign_in: on,
                ..Switches::default()
            },
            ..obs(&[("selected", Waiting)], &[])
        };
        assert_eq!(rules.observe(at("first", true)), Some(Sound::SshSignIn));
        assert_eq!(rules.observe(at("first", true)), None);
        assert_eq!(rules.observe(at("second", false)), None);
        assert_eq!(rules.observe(at("second", true)), None);
        assert_eq!(rules.observe(at("third", true)), Some(Sound::SshSignIn));
    }

    /// The defaults are R-5SAXR's: waiting and approval on, turn finished off. A running-to-idle edge under the
    /// default switches is therefore silent.
    #[test]
    fn turn_finished_is_off_by_default() {
        assert_eq!(
            Switches::default(),
            Switches {
                approval: true,
                ssh_sign_in: true,
                waiting: true,
                turn_finished: false,
            }
        );
        let mut rules = after(obs(&[("s", Running)], &[]));
        assert_eq!(rules.observe(obs(&[("s", Idle)], &[])), None);
    }

    /// The switches are the helm's shared preference row, and a helm that never stored a choice (every helm at the
    /// switch to the new app) must get R-5SAXR's defaults rather than everything off. Specified: no row and an empty
    /// row read as the defaults; each stored field wins over its default, in both directions.
    #[test]
    fn the_preference_row_reads_unset_fields_as_the_defaults() {
        assert_eq!(Switches::from_preferences(None), Switches::default());
        assert_eq!(
            Switches::from_preferences(Some(&Preferences::default())),
            Switches::default()
        );
        let flipped = Preferences {
            sound_approval: Some(false),
            sound_waiting: Some(false),
            sound_turn_finished: Some(true),
            ..Preferences::default()
        };
        assert_eq!(
            Switches::from_preferences(Some(&flipped)),
            Switches {
                approval: false,
                ssh_sign_in: true,
                waiting: false,
                turn_finished: true,
            }
        );
    }

    /// A disabled or quiet event is consumed like a played one (the old "silent playback refusal still consumes the
    /// transition"): turning the switch on, or the session stopping being quiet, must not replay it.
    #[test]
    fn suppressed_events_are_consumed() {
        let off = Switches {
            waiting: false,
            ..Switches::default()
        };
        let mut rules = after(obs(&[("s", Running)], &[]));
        let disabled = Observation {
            switches: off,
            ..obs(&[("s", Waiting)], &[])
        };
        assert_eq!(rules.observe(disabled), None);
        assert_eq!(rules.observe(obs(&[("s", Waiting)], &[])), None);

        let mut rules = after(obs(&[], &[]));
        let quiet = Observation {
            quiet: Some("s".to_owned()),
            ..obs(&[], &[("a", "s")])
        };
        assert_eq!(rules.observe(quiet), None);
        assert_eq!(rules.observe(obs(&[], &[("a", "s")])), None);
    }

    /// One observation consumes every event it raises, played or not: twenty sessions starting to wait at once ring
    /// once, and the same observation repeated rings nothing, so a busy fleet can neither stack sounds nor replay one.
    #[test]
    fn many_events_play_once_and_are_all_consumed() {
        let ids: Vec<String> = (0..20).map(|n| format!("s{n}")).collect();
        let all = |status| Observation {
            statuses: ids.iter().map(|id| (id.clone(), status)).collect(),
            ..obs(&[], &[])
        };
        let mut rules = after(all(Running));
        assert_eq!(rules.observe(all(Waiting)), Some(Sound::Waiting));
        assert_eq!(rules.observe(all(Waiting)), None);
    }

    /// The protocol's statuses reduce to the three that can ring and one for everything else, so an exit code or
    /// error detail can never look like a waiting or idle session.
    #[test]
    fn protocol_statuses_reduce_to_sound_words() {
        assert_eq!(Status::from(&SessionStatus::Running), Running);
        assert_eq!(Status::from(&SessionStatus::Waiting), Waiting);
        assert_eq!(Status::from(&SessionStatus::Idle), Idle);
        for other in [
            SessionStatus::Unknown,
            SessionStatus::Exited { exit_code: Some(0) },
            SessionStatus::Error {
                detail: "x".to_owned(),
                failed_run: None,
                agent_ended: false,
            },
            SessionStatus::Interrupted,
        ] {
            assert_eq!(Status::from(&other), Other, "{other:?}");
        }
    }
}
