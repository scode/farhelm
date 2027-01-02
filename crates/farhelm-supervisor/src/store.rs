//! SQLite session persistence: the durable half of the split introduced
//! by M2 (PLAN_M2.md, "Supervisor SQLite"). The terminal host stays the
//! truth for whether a session's terminal is alive; this module is the
//! truth for the coarser fact that a session exists at all and what its
//! metadata is, which must survive the supervisor process even though the
//! terminal hosts (or the whole host) might not have restarted alongside
//! it.
//!
//! WAL with NORMAL sync preserves consistency and process-crash durability,
//! but an OS crash or power loss may lose the last commits. Journal conversion
//! belongs to an owning open; a claimless handoff opener cannot change it.
//!
//! Schema versioning uses SQLite's `PRAGMA user_version` rather than a
//! separate version-tracking table. A version table was considered and
//! rejected: until a migration needs its own per-step metadata (applied
//! timestamps, checksums, ...), the pragma is atomic with the database
//! file itself, needs no bootstrap ordering (there is no chicken-and-egg
//! "which table records that the version table exists"), and — unlike a
//! table — cannot itself be missing from an otherwise-valid database.
//!
//! One more durable fact sits beside the metadata, and it is easy to
//! read as a contradiction of the paragraph above — the distinction
//! matters. Liveness is still never persisted: the terminal host remains
//! the only truth for "is this agent running right now". What [`LastOutcome`]
//! records is the supervisor's own last WITNESSED transition (PLAN_M3.md
//! item 2), which is a different kind of fact: it is what lets a reboot —
//! the one event that ends every terminal host, taking every probe-able
//! answer with it — be classified as **interrupted** instead of guessed
//! at. A stored outcome answers the question a vanished host leaves
//! unanswerable, and otherwise defers to the live probe — with ONE
//! exception, `LastOutcome::Error`, which outranks probing entirely
//! because "the agent never execed" is not something a terminal can show:
//! a failed exec leaves an ordinary dead terminal, indistinguishable from a
//! command that ran and finished (`service::session_status` spells the
//! full precedence out).
//!
//! A second kind of durable fact, [`Reservation`] (PLAN_M3.md item 6), records
//! that a client-supplied create INTENT was claimed, so a create retried
//! after an ambiguous failure replays its original outcome instead of
//! launching a second agent. A reservation and its launching row are
//! committed TOGETHER, so neither predates the other; what makes the
//! reservation its own table is that it is keyed by the CLIENT's intent
//! key rather than by a session id (the lookup a replay performs happens
//! before any session is known), that it can exist with no session row at
//! all (a create refused before it ever launched). Accepted keys live until
//! Delete removes their session. Refusals without a session retain their
//! original request and error for 24 hours, then a keyed admission or writable
//! open prunes them. No timer or schema change is needed for that policy.
//!
//! The per-session integration snapshot and the conversation identity
//! captured against it form the capture half of the schema (PLAN_M3.md
//! items 7 and 8).
//! Restart with can change the launch but keeps the agent's kind. An in-place
//! Replace changes agents, so even the kind can change. Both write the launch
//! as they open the generation, before any report from it can arrive.
//! Identity writes go through [`SessionStore::record_reported_conversation`].
//! A repeated report is idempotent; a different id replaces the old one because
//! `/clear` or `/new` can change conversation without changing process. The
//! generation fence prevents a late report from changing a replacement launch.
//! Historical stored identities remain valid regardless of their provenance.
//!
//! Each session row keeps the resolved invocation and integration fields
//! needed to relaunch that session without consulting a helm.
//!
//! Ordinary renames ([`SessionStore::set_session_title`]) are unconditional.
//! An in-place Replace can also set the title. It holds the same lifecycle
//! lock as Rename through any undo, so restoring the previous agent's
//! title cannot lose a concurrent edit.
//!
//! The crash-safety/atomicity policy for directly written state files
//! (PLAN_M3.md item 5, implemented in `crate::files`) is separate from
//! SQLite's commit policy. Shared [`crate::db::configure_durability`]
//! selects WAL/NORMAL when available and retains FULL if conversion fails.

use anyhow::Context;
use base64::Engine as _;
use farhelm_proto::{PersistentHookSetup, TrackingSkip};
use rusqlite::{Connection, OptionalExtension};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;
use subtle::ConstantTimeEq;

/// The schema's current shape. Bumping this requires a matching migration
/// step in `apply_schema`: version 2 (PLAN_M3.md item 2 — the durable
/// last-known outcome and the boot id) is the first real migration this
/// database has ever had, and the template every later one follows.
///
/// The number itself is [`farhelm_proto::SUPERVISOR_SCHEMA_VERSION`], so a
/// bump edits the proto crate together with the migration step here. It
/// lives there because the supervisor's hello reports it and the helm's
/// Update refuses a host whose reported schema is above this build's, and the
/// helm reads it without linking the supervisor (R-8F135).
pub(crate) use farhelm_proto::SUPERVISOR_SCHEMA_VERSION as SCHEMA_VERSION;

/// The supervisor remembers its owner even with no live helm connection.
pub(crate) struct StoredHelmOwner {
    pub(crate) id: String,
    pub(crate) tag: String,
    /// A new value every time a different helm takes ownership.
    pub(crate) revision: String,
    pub(crate) last_connected_at: i64,
}

/// Random payload size behind one URL-safe session bearer.
const SESSION_TOKEN_BYTES: usize = 32;

/// Mint the recoverable bearer value injected into one session.
///
/// The token has the session row's lifetime. It is intentionally plaintext:
/// a later launch of the same session must be able to inject the same value,
/// so a one-way digest could not satisfy the restart contract.
fn mint_session_token() -> anyhow::Result<String> {
    let mut bytes = [0u8; SESSION_TOKEN_BYTES];
    getrandom::fill(&mut bytes)
        .map_err(|error| anyhow::anyhow!("reading operating-system randomness: {error}"))?;
    Ok(base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes))
}

/// The sole row id of [`supervisor_meta`](apply_schema) — the table is
/// single-row by construction (a `CHECK` on this value), so every read and
/// write names it explicitly rather than scanning.
const META_ROW_ID: i64 = 0;

/// What the supervisor last WITNESSED about a session's agent, durably
/// (PLAN_M3.md item 2). Not a cached liveness probe: see the module docs
/// for why persisting this is not a contradiction of "liveness is never
/// persisted".
///
/// The states form a deliberate ordering from least to most committed —
/// `Launching` → `Running` → a terminal state (`Exited`, `Interrupted`,
/// `Error`) — and the crash-ordering rule that shapes every writer is that
/// the stored value may LAG reality toward the earlier state but must
/// never LEAD it. That is why `Launching` is committed before the
/// terminal side effect it describes rather than after: a crash straddling a launch
/// then leaves a record that under-claims (a session that may in fact be
/// running is recorded as merely starting, and reload reconciles it
/// against reality) instead of one that over-claims, or — worse — one that
/// still shows the PREVIOUS run's outcome for a session that has since
/// been relaunched.
///
/// Terminal states are sticky, and the rule is enforced HERE — in
/// [`Transition::apply`], evaluated inside the same SQLite transaction
/// that writes the result — rather than by callers. That location is the
/// point: a caller that reads the outcome, decides, and writes later is a
/// TOCTOU, and the concrete loss it produced was a stop's annotation being
/// erased by a concurrent list's plain-exit write (both authorized from
/// `Running`, and the later write won). Once `Exited`, `Interrupted`, or
/// `Error`, an outcome only ever accepts MONOTONIC enrichment: a missing
/// exit code may be filled in by an observation that has one, and a plain
/// exit may gain a stop annotation, but nothing ever loses information
/// (R-CZ0W6's no-guessing rule: retained knowledge is not a guess).
///
/// One transition crosses terminal classes anyway, and it is not an
/// exception to that rule so much as its sharpest application: a launch
/// sentinel (`Transition::SentinelError`) reclassifies an `Interrupted` or
/// an UNANNOTATED `Exited` straight to `Error`, because both are
/// themselves just INFERENCES from an ordinary dead-or-vanished terminal —
/// exactly the evidence class a sentinel is defined to outrank — and
/// protecting a wrong inference with terminal-stickiness would defeat the
/// reason the sentinel is read at all. A genuinely ANNOTATED `Exited` (a
/// real stop) is retained knowledge, not an inference, and is the one
/// terminal state a sentinel still cannot cross; see `Transition::apply`'s
/// own docs for the full rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LastOutcome {
    /// A launch was begun but never confirmed. Written before the terminal
    /// it describes exists at all, so a row in this state carries an empty
    /// address (see [`StoredSession::terminal_address`]).
    ///
    /// Deliberately NOT terminal and deliberately never converted to one
    /// by the mere absence of side effects: PLAN_M3.md item 2 sends a
    /// launching row whose side effects cannot be found to error-or-retry
    /// territory (item 3's sentinel, item 6's reservation), and R-158VX's
    /// an unannotated `Exited` means the agent RAN. A launch that may never have started
    /// is reported as `Unknown` until one of those PRs can say which.
    Launching,
    /// The launch was confirmed: the session's terminal host, or the agent
    /// host of a directly integrated agent, existed at the moment this was
    /// written.
    Running,
    /// The user asked for this session to be stopped and the kill sweep
    /// has not yet reported back (PLAN_M3.md item 4).
    ///
    /// A durable INTENT, not an outcome, and it exists because the window
    /// it covers is seconds long: `kill_process_tree` sends SIGTERM, waits
    /// out a grace period, re-enumerates, and only then SIGKILLs. A crash
    /// anywhere in there used to leave a session that the next startup
    /// classified as a plain exit — silently converting "the user stopped
    /// this" into "the agent finished on its own". With the intent stored
    /// first, reload reconciles it: a dead (or vanished) terminal means the
    /// stop landed and the exit is annotated; a still-live terminal means
    /// the kill never happened and the intent is cleared; a reboot
    /// straddling it interrupts like any other live session.
    ///
    /// It is also what makes the annotation immune to the concurrent-list
    /// race: a list observing the terminal die mid-stop transitions from THIS
    /// state, and [`Transition::ObservedExit`] from `StopRequested` is
    /// defined to produce the annotated exit.
    StopRequested,
    /// The agent ended, or the user stopped its startup, and the supervisor
    /// saw it. `exit_code` is the code the terminal host recorded for its
    /// child when it had one to give — `None` covers a signal death and the
    /// case where no terminal survived to be asked.
    /// `annotation` is R-ZKTPS's user-legible qualifier, set only by a
    /// user-initiated stop. The ordinary and stopped-before-start proto
    /// annotations both survive supervisor restarts and reboots as the
    /// first committed annotation, independent of later artifact cleanup.
    Exited {
        exit_code: Option<i32>,
        annotation: Option<String>,
    },
    /// The host rebooted while this session was still live — `Launching`,
    /// `Running`, or `StopRequested` — or the row was a live one an earlier
    /// release ran in its private tmux server, which no terminal of this
    /// release can reach: nothing can ever be probed about this agent again
    /// (PLAN_M3.md item 2). Written only by the boot-id conversion in
    /// [`SessionStore::record_boot`] and by the schema 42 step
    /// ([`migrate_off_tmux_terminals`]), and
    /// otherwise cleared only by a restart or a delete — the one other
    /// route out is a launch sentinel discovered AFTER the conversion
    /// already ran, which reclassifies straight to `Error` rather than
    /// leaving a reboot's mere inference (nothing could be probed) stand
    /// in for a fact this process can actually now name (`Transition`'s
    /// `SentinelError` docs).
    Interrupted,
    /// The agent could not be started at all — the launch shim's
    /// exec-failure sentinel (PLAN_M3.md item 3), read by
    /// `crate::launch::read_launch_sentinel` and committed via
    /// [`Transition::SentinelError`]. `detail` is the shim's own recorded
    /// report (errno, argv0, or which pre-exec step failed), surfaced
    /// verbatim on the wire as `SessionStatus::Error`'s `detail`.
    ///
    /// Or its create failed, no host of the launch is left, and the session
    /// was kept
    /// ([`SessionStore::settle_create_refusal_retaining_session`]). The
    /// program may have run then, and `detail` is the create's error
    /// (R-NDD3T, R-158VX).
    Error { detail: String },
}

impl LastOutcome {
    /// Whether this state is final for the current launch: no observation
    /// can move it to a different class, only enrich it in place. Public
    /// because `service.rs` needs it to decide what to OBSERVE (a
    /// terminal-outcome session with no terminal is not re-observed at all),
    /// never to decide what to write — that decision belongs to
    /// [`Transition::apply`] alone.
    pub fn is_terminal(&self) -> bool {
        matches!(
            self,
            LastOutcome::Exited { .. } | LastOutcome::Interrupted | LastOutcome::Error { .. }
        )
    }

    /// Split into the four columns that store it.
    ///
    /// The state text is a STABLE on-disk vocabulary, deliberately spelled
    /// out here rather than derived from the Rust variant names: renaming
    /// a variant must not silently invalidate every database in the field,
    /// and `from_columns` below is the exact inverse of this table.
    fn columns(&self) -> (&'static str, Option<i32>, Option<&str>, Option<&str>) {
        match self {
            LastOutcome::Launching => ("launching", None, None, None),
            LastOutcome::Running => ("running", None, None, None),
            LastOutcome::StopRequested => ("stop_requested", None, None, None),
            LastOutcome::Exited {
                exit_code,
                annotation,
            } => ("exited", *exit_code, annotation.as_deref(), None),
            LastOutcome::Interrupted => ("interrupted", None, None, None),
            LastOutcome::Error { detail } => ("error", None, None, Some(detail.as_str())),
        }
    }

    /// Reassemble from the four columns.
    ///
    /// An unrecognized `state` is refused rather than defaulted: the
    /// schema version already gates every shape this build understands
    /// (`apply_schema`), so a value outside the vocabulary means the row
    /// is corrupt, and guessing a state for it would be exactly the
    /// fabricated claim `SessionStatus`'s own docs forbid. `Error` with a
    /// missing detail is refused for the same reason — the wire type's
    /// `detail` is a required `String`, so there is no honest value to
    /// substitute.
    fn from_columns(
        state: &str,
        exit_code: Option<i32>,
        annotation: Option<String>,
        error_detail: Option<String>,
    ) -> anyhow::Result<LastOutcome> {
        Ok(match state {
            "launching" => LastOutcome::Launching,
            "running" => LastOutcome::Running,
            "stop_requested" => LastOutcome::StopRequested,
            "exited" => LastOutcome::Exited {
                exit_code,
                annotation,
            },
            "interrupted" => LastOutcome::Interrupted,
            "error" => LastOutcome::Error {
                detail: error_detail.ok_or_else(|| {
                    anyhow::anyhow!("session row has outcome 'error' but no error_detail")
                })?,
            },
            other => anyhow::bail!("session row has unrecognized outcome state {other:?}"),
        })
    }
}

/// Something the supervisor witnessed, offered to a session's durable
/// outcome. The store — never the caller — decides what it means for the
/// state already recorded (see [`Transition::apply`]).
///
/// The split matters: callers observe (a terminal died, the user asked for a
/// stop, a launch was confirmed) and the store arbitrates, all inside one
/// transaction. That is what makes two concurrent observers safe without
/// either of them holding a lock across an await.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Transition {
    /// The session's agent terminal exists and is alive. Carries the
    /// terminal's address ([`StoredSession::terminal_address`]: a terminal
    /// host's socket name) because a launch is only
    /// confirmed once that address exists, and the two facts must land
    /// together (a `Running` row with no address is exactly what reload
    /// treats as an unconfirmed launch).
    ///
    /// Also the reconciliation for a stop that never happened: a live
    /// terminal under a `StopRequested` row means the kill did not land
    /// before the crash, so the intent is cleared. Only reload may send this
    /// — a concurrent list observing a still-live terminal mid-stop must NOT
    /// clear an intent whose kill sweep is still running, so the list path
    /// never sends `ConfirmRunning` at all.
    ConfirmRunning { address: String },
    /// The user asked for this session to be stopped, before any killing
    /// starts. See [`LastOutcome::StopRequested`].
    StopRequested,
    /// The agent's process is gone, as observed by anything other than a
    /// stop the supervisor performed: a dead terminal, or a terminal that no
    /// longer exists at all (`exit_code: None`).
    ///
    /// From `StopRequested` this yields the ANNOTATED exit — the observer
    /// need not know a stop was in flight, which is precisely why the
    /// annotation can no longer be raced away. `stopped_before_start` is
    /// evidence from the stopped launch's unread spec, collected even if this
    /// observer has not yet seen a concurrent Stop's intent.
    ObservedExit {
        exit_code: Option<i32>,
        stopped_before_start: bool,
    },
    /// A stop's kill sweep completed against a terminal this supervisor
    /// observed ALIVE when the stop began. Yields the annotated exit,
    /// choosing startup wording only when the stopped launch's spec was
    /// still readable; inconclusive evidence keeps the ordinary wording.
    StopCompleted {
        exit_code: Option<i32>,
        stopped_before_start: bool,
    },
    /// A launching row whose terminal was rediscovered (a host by its
    /// tag), found dead: the terminal's address
    /// and the exit it evidences, recorded together so no crash window can
    /// leave the address written but the outcome not (the gap that would
    /// resurrect the row as `Running` on the next reload).
    RediscoveredExit {
        address: String,
        exit_code: Option<i32>,
        /// Whether the dead launch still had its unread spec. Carries the
        /// annotation choice in the same transaction as the recovered address.
        stopped_before_start: bool,
    },
    /// The launch shim's exec-failure sentinel was found for this
    /// session's CURRENT launch (`crate::launch::read_launch_sentinel`).
    /// `detail` is the shim's own recorded report, carried straight
    /// through to [`LastOutcome::Error`] and from there to the wire's
    /// `SessionStatus::Error` (PLAN_M3.md item 3).
    /// Also used for inferred wrapper or checkout-preparation failures after
    /// an accepted terminal stops. Those callers set `inferred`: their
    /// evidence outranks an ordinary exit but not a pending Stop, whose own
    /// kill leaves the same terminal and launch artifacts behind.
    ///
    /// `address`, when `Some`, is whatever terminal address the CALLER
    /// already had in hand for this row at the moment it read the sentinel
    /// — mirrors [`RediscoveredExit`]'s reasoning for why the address rides
    /// the SAME commit as the outcome it accompanies, even though `Error`'s
    /// status computation (`service::session_status`) does not itself
    /// consult it. Every call site fills this differently: `reload_sessions`
    /// passes whatever its own terminal lookup found (by tag for a row with
    /// no stored address yet, by socket name otherwise — either shape, not
    /// only the empty-address `Launching` case); `ListSessions`
    /// passes `None` outright (it only ever visits sessions it already
    /// tracks a terminal for, so there is nothing new to rediscover);
    /// `StopSession` passes the address its own already-loaded
    /// `SessionEntry` carries. Recording it anyway keeps the stored row
    /// internally consistent with the terminal that actually exists, for
    /// whatever later reads the `terminal_address` column directly
    /// (diagnostics, a future migration) — it is never load-bearing for
    /// `Error`'s own classification.
    SentinelError {
        detail: String,
        address: Option<String>,
        /// Terminal-based wrapper or preparation evidence, rather than a
        /// report from the shim. A concurrent Stop owns that same
        /// dead-terminal shape, so only direct evidence may override its
        /// pending intent.
        inferred: bool,
    },
}

impl Transition {
    /// The one place the transition policy lives: given the outcome
    /// currently committed, what — if anything — should replace it.
    ///
    /// `None` means "no change", which is a first-class answer here, not a
    /// failure: refusing a transition is how retained knowledge survives a
    /// later, poorer observation.
    ///
    /// The rules, and why each exists:
    ///
    /// - **Terminal classes never change class from an ORDINARY
    ///   observation.** `Interrupted` and `Error` describe something no
    ///   `ObservedExit`/`RediscoveredExit`/`StopCompleted` can contradict —
    ///   a reboot destroyed the evidence, or the launch or its create failed
    ///   for good (R-NDD3T).
    ///   `SentinelError` is the one transition that still crosses this
    ///   boundary, and only into `Interrupted` or an unannotated `Exited`
    ///   (never into `Error` itself, which stays genuinely immutable); see
    ///   its own bullet below for why that is not a contradiction of this
    ///   one.
    /// - **`Exited` enriches monotonically.** A terminal can read as dead
    ///   before its exit code is known (a host's exit record arrives after
    ///   the child is gone), so the FIRST observer of an
    ///   exit routinely has no code while a later one does; R-RSKP3
    ///   requires showing the code when it is known, so a known code
    ///   replaces a missing one and never the reverse. The stop annotation
    ///   is the same shape of enrichment on the other field.
    /// - **A stop in flight owns the annotation.** Both `ObservedExit`
    ///   from `StopRequested` and `StopCompleted` carry the unread-spec
    ///   choice. The first annotation committed stays, including when a
    ///   later read can no longer find the launch's artifacts.
    /// - **Nothing resurrects.** `ConfirmRunning` against a terminal
    ///   outcome is refused rather than reopening a closed session.
    /// - **A sentinel wins over every state EXCEPT a genuine stop
    ///   annotation or an already-recorded error.** `SentinelError`
    ///   reclassifies `Launching`, `Running`, or `StopRequested` straight
    ///   to `Error` (PLAN_M3.md item 3: "the agent never started" outranks
    ///   any exit inference, because a failed exec and a command that ran
    ///   and died leave an identical dead terminal behind) — that much needs no
    ///   special case, since none of those are terminal yet. What DOES
    ///   need a special case, and is handled by the two `SentinelError`
    ///   arms placed BEFORE the general terminal-class catch-all below,
    ///   is that a sentinel discovered late (a stop or a list committed an
    ///   INFERRED `Exited` or the reboot conversion committed
    ///   `Interrupted` before anything ever read the file) must still win:
    ///   both were themselves just inferences from an ordinary dead or
    ///   vanished terminal, exactly the evidence a sentinel is
    ///   defined to outrank, and letting terminal-stickiness protect a
    ///   WRONG terminal classification would defeat the entire point of
    ///   reading the sentinel at all. The one thing that DOES block it: an
    ///   `Exited` carrying a stop annotation: the completed Stop is final,
    ///   even when it interrupted startup. Direct shim evidence still wins
    ///   while Stop is pending, but a terminal-based inference never does:
    ///   Stop's own kill leaves that same dead-terminal shape. An already-`Error` row is simply
    ///   unchanged (idempotent), and `Interrupted`/unannotated-`Exited`
    ///   fall out of the same two arms rather than needing their own.
    ///   The one case this policy does NOT cover on its own — a sentinel
    ///   that must outrank the reboot-interrupted conversion AS IT HAPPENS,
    ///   not just arrive after it — is handled a level up, by
    ///   `SessionStore::record_boot` applying sentinel overrides before
    ///   its blanket interrupt `UPDATE` runs; see that function's docs.
    pub fn apply(&self, current: &LastOutcome) -> Option<LastOutcome> {
        /// Merge into an existing `Exited`, keeping every fact either side
        /// has. Returns `None` when the merge changes nothing.
        fn enrich(
            code: Option<i32>,
            annotation: Option<String>,
            current_code: Option<i32>,
            current_annotation: &Option<String>,
        ) -> Option<LastOutcome> {
            let merged = LastOutcome::Exited {
                exit_code: current_code.or(code),
                annotation: current_annotation.clone().or(annotation),
            };
            (merged
                != LastOutcome::Exited {
                    exit_code: current_code,
                    annotation: current_annotation.clone(),
                })
            .then_some(merged)
        }

        let stopped = |before_start: bool| {
            Some(
                if before_start {
                    farhelm_proto::STOP_BEFORE_START_ANNOTATION
                } else {
                    farhelm_proto::STOP_ANNOTATION
                }
                .to_string(),
            )
        };
        let ended = |exit_code: &Option<i32>, annotation: Option<String>| {
            Some(LastOutcome::Exited {
                exit_code: *exit_code,
                annotation,
            })
        };
        use LastOutcome as O;
        use Transition as T;
        match (self, current) {
            (T::SentinelError { inferred: true, .. }, O::StopRequested) => None,
            // A sentinel supersedes an INFERRED terminal state — `Interrupted`
            // (the reboot conversion) or an `Exited` with NO stop annotation
            // (nothing but a dead-or-vanished terminal ever backed either one).
            // Placed before the general terminal-class catch-all below so
            // these two arms see `current` first; every other transition
            // still hits that catch-all unchanged.
            (
                T::SentinelError { detail, .. },
                O::Launching
                | O::Running
                | O::StopRequested
                | O::Interrupted
                | O::Exited {
                    annotation: None, ..
                },
            ) => Some(O::Error {
                detail: detail.clone(),
            }),
            // ...but a completed Stop keeps its chosen annotation, including
            // when it interrupted startup. This path never reads a sentinel
            // as part of Stop's kill, so a later report cannot revise it. An
            // already-`Error` row is simply unchanged (idempotent).
            (
                T::SentinelError { .. },
                O::Exited {
                    annotation: Some(_),
                    ..
                }
                | O::Error { .. },
            ) => None,

            // Nothing else may reopen or reclassify these.
            (_, O::Interrupted | O::Error { .. }) => None,

            // A confirmed launch never resurrects a closed session, and
            // re-confirming an already-running one writes nothing.
            (T::ConfirmRunning { .. }, O::Exited { .. } | O::Running) => None,
            (T::ConfirmRunning { .. }, O::Launching | O::StopRequested) => Some(O::Running),

            (T::StopRequested, O::Launching | O::Running) => Some(O::StopRequested),
            (T::StopRequested, O::StopRequested | O::Exited { .. }) => None,

            (
                T::ObservedExit { exit_code, .. } | T::RediscoveredExit { exit_code, .. },
                O::Launching | O::Running,
            ) => ended(exit_code, None),
            (
                T::ObservedExit {
                    exit_code,
                    stopped_before_start,
                }
                | T::RediscoveredExit {
                    exit_code,
                    stopped_before_start,
                    ..
                },
                O::StopRequested,
            ) => ended(exit_code, stopped(*stopped_before_start)),
            (
                T::ObservedExit { exit_code, .. } | T::RediscoveredExit { exit_code, .. },
                O::Exited {
                    exit_code: current_code,
                    annotation,
                },
            ) => enrich(*exit_code, None, *current_code, annotation),

            (
                T::StopCompleted {
                    exit_code,
                    stopped_before_start,
                },
                O::Launching | O::Running | O::StopRequested,
            ) => ended(exit_code, stopped(*stopped_before_start)),
            (
                T::StopCompleted {
                    exit_code,
                    stopped_before_start,
                },
                O::Exited {
                    exit_code: current_code,
                    annotation,
                },
            ) => enrich(
                *exit_code,
                stopped(*stopped_before_start),
                *current_code,
                annotation,
            ),
        }
    }

    /// The terminal address this transition also commits, if any. Kept
    /// beside [`Transition::apply`] so the store writes both halves in one
    /// statement rather than rediscovering which variants carry one.
    fn address(&self) -> Option<&str> {
        match self {
            Transition::ConfirmRunning { address }
            | Transition::RediscoveredExit { address, .. } => Some(address),
            Transition::SentinelError { address, .. } => address.as_deref(),
            _ => None,
        }
    }
}

/// The four columns that spell out one [`LastOutcome`] on disk: the state
/// text, and the three optional fields only some states carry. Named
/// because it is the shape both `LastOutcome::columns` and every read path
/// pass around, not because callers reason about the tuple itself.
type OutcomeColumns = (String, Option<i32>, Option<String>, Option<String>);

/// One client-supplied create intent, durably claimed (PLAN_M3.md item 6).
///
/// The reservation is what makes a retried create idempotent across a
/// dropped reply, a crash, and a supervisor restart alike: it is committed
/// BEFORE any side effect of the launch it describes, and it carries the
/// identities that launch will use — so a retry that finds one still
/// `Pending` knows exactly which session and which terminal to look
/// for rather than having to guess whether the previous attempt got
/// anywhere.
///
/// Every new row uses `SessionLifetime`: Delete prunes it in the same
/// transaction as its session, including a still-pending claim. A later
/// request under that key is fresh and receives a new session identity.
/// Writable open converts legacy live `Permanent` rows and removes settled
/// successful records of already-deleted sessions without a schema bump.
///
/// A refusal with no session instead lives for 24 hours from `created_at`.
/// Its full fingerprint and error detail remain unchanged throughout that
/// window, so replay and definite-refusal proof agree. Retained Error
/// sessions still own their keys and do not expire by age. The table holds
/// live keyed sessions, a day of refusals, and unresolved legacy recovery
/// evidence; it no longer grows with every deleted session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reservation {
    pub intent_key: String,
    /// The canonical encoding of every session-shaping request field this
    /// key was claimed with; see `service::create_fingerprint`. Ordinary
    /// requests compare verbatim. A managed checkout may later record a
    /// direct wrapper Allow in this snapshot; that one consent bit does not
    /// change the accepted create's identity or the launch it can recover.
    pub fingerprint: String,
    /// The session id assigned when the reservation was made, not when the
    /// session was created — the two are the same id, which is the point:
    /// reconciliation looks this up instead of searching for a session it
    /// has no name for. Every settlement is additionally CONDITIONED on
    /// this id (see [`Settlement`]), so a settlement computed against one
    /// attempt can never land on a reservation that has since been
    /// re-pointed.
    ///
    /// There is no second, terminal-specific identity beside it: a
    /// terminal host is found by the tag that names this id. Schema 34
    /// dropped the stored tmux name that used to sit here (it was always
    /// derived from this id).
    pub session_id: String,
    /// Stored scope of the original claim. New creates and refusals use
    /// `SessionLifetime`; legacy pending recovery may still carry `Permanent`.
    pub dedup_scope: DedupScope,
    pub outcome: ReservationOutcome,
}

/// The lifetime policy attached to one create reservation (PLAN_M7.md
/// item 2).
///
/// New creates all use session lifetime. Both SQLite spellings stay readable
/// because the retention change does not raise the schema version, and a
/// legacy pending orphan may still need its original recovery evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DedupScope {
    /// Legacy spelling retained for decoding and unresolved crash recovery.
    Permanent,
    /// The key belongs to its session, or to a session-free refusal for one day.
    SessionLifetime,
}

impl DedupScope {
    /// Stable SQLite spelling, independent of Rust variant names.
    fn column(self) -> &'static str {
        match self {
            DedupScope::Permanent => "permanent",
            DedupScope::SessionLifetime => "session_lifetime",
        }
    }

    /// Decode the stored policy without guessing at corrupt or future data.
    fn from_column(text: &str) -> anyhow::Result<Self> {
        Ok(match text {
            "permanent" => DedupScope::Permanent,
            "session_lifetime" => DedupScope::SessionLifetime,
            other => anyhow::bail!("reservation row has unrecognized dedup scope {other:?}"),
        })
    }
}

/// A create intent being claimed, and the fingerprint that binds it to one
/// request.
///
/// The same type on both sides of the boundary: `service` builds it from
/// the request, [`SessionStore::insert_session`] commits it beside the
/// launching row it reserves. The reservation's `session_id` is taken from
/// that row rather than carried here, so the two can never be committed
/// disagreeing about which session this intent produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntentClaim {
    pub intent_key: String,
    pub fingerprint: String,
    /// Derived from the creating connection, never from request fields.
    pub dedup_scope: DedupScope,
}

/// One reservation's outcome, addressed by BOTH identities it must match.
///
/// `session_id` is not redundant with `intent_key`: it is the condition
/// that keeps a settlement computed for one attempt from landing on a
/// reservation some other attempt has since re-pointed (see
/// [`SessionStore::settle_reservations`]). Every settlement in this module
/// carries it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settlement {
    pub intent_key: String,
    pub session_id: String,
    pub outcome: ReservationOutcome,
}

/// The one rollback boundary whose transaction atomicity needs direct
/// evidence: the membership deletion has been attempted, but no durable
/// row may disappear until the plan, session, and keyed refusal can commit
/// together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreMkdirRollbackStage {
    /// Immediately after the transaction removed the plan's membership.
    /// An injected failure must roll that removal back with every later
    /// change, leaving the original evidence intact.
    AfterMemberRemoval,
}

/// Optional fault at the pre-mkdir rollback transaction's real membership
/// deletion. Production supplies none; the seam proves SQLite rollback
/// rather than a hand-written best-effort cleanup sequence.
pub type PreMkdirRollbackFault =
    Arc<dyn Fn(PreMkdirRollbackStage) -> anyhow::Result<()> + Send + Sync>;

/// A fault after a retained-refusal transaction updates the session but
/// before it can settle the key. Transaction rollback must preserve the
/// original launching evidence and pending reservation together.
pub type RetainedRefusalFault = Arc<dyn Fn() -> anyhow::Result<()> + Send + Sync>;

/// What [`SessionStore::insert_session`] found when it tried to claim an
/// intent key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Claimed {
    /// The key was free (or the create carried none): the launching row is
    /// committed and this process owns the intent.
    Ours {
        session_token: String,
        creation_seq: u64,
    },
    /// The key was already claimed. NOTHING was committed — the session row
    /// is rolled back with the refused claim — and the existing reservation
    /// is returned so the caller can answer from it rather than guessing.
    ///
    /// Reachable only by a racer that bypassed `service`'s per-key lock (a
    /// second supervisor process, which the state-directory claim already
    /// excludes), which is exactly why it is a returned VALUE and not an
    /// error: the caller's honest response is to resolve the existing
    /// reservation, not to fail.
    TakenBy(Box<Reservation>),
}

/// The outcome of trying to take over a pending reservation for a relaunch
/// ([`SessionStore::restart_pending_launch`]).
///
/// The variants distinguish surviving reservations at the takeover boundary;
/// a vanished reservation returns an error instead. These checks keep a
/// racing delete from being resurrected: the caller decided to relaunch
/// against evidence it gathered a moment earlier, and this is the atomic
/// re-check of that decision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RetryClaim {
    /// The reservation was still pending and its row still un-launched:
    /// a fresh launching row is committed under the same identities and
    /// this process now owns the relaunch.
    ///
    /// `created_at` is the PREVIOUS attempt's value, not the caller's
    /// freshly minted one — see `restart_pending_launch`'s own docs for
    /// why the crashed attempt's timestamp must be preserved rather than
    /// re-minted, and `StoredSession::created_at`'s docs for the
    /// reload-then-list window that makes it client-observable. The
    /// caller threads this value into the `SessionInfo` it replies with,
    /// so a retried create's reply always matches whatever a concurrent
    /// `ListSessions` could already have shown for the row.
    ///
    /// `title` is handed back for the SAME reason and it is the sharper of
    /// the two, because a title is the one field a user can change after
    /// creation. The takeover already preserves a rename that landed
    /// between the crash and the retry (see `restart_pending_launch`), but
    /// preserving it only in SQLite is half a fix: the caller builds both
    /// its reply and the replacement in-memory entry from the snapshot it
    /// resolved before the race, so an unreported preserved title means
    /// every list served by this process shows the pre-rename label until
    /// the next reload — the user's rename accepted, acknowledged, and then
    /// apparently reverted. Returning it here is what lets the caller adopt
    /// the committed value instead of its own stale one. `generation` is
    /// returned so every artifact, transition, and in-memory fence uses the
    /// committed row's value; a takeover only happens at generation zero.
    Acquired {
        /// The full launching row committed by the takeover. Retention
        /// failures publish this rather than reconstructing metadata from
        /// the retry request or issuing a second fallible read.
        snapshot: Box<StoredSession>,
        created_at: i64,
        creation_seq: u64,
        title: String,
        session_token: String,
        /// The generation already assigned to the row being retried, always
        /// zero: a keyed retry repeats the interrupted create and allocates
        /// none, and a row a restart moved past zero is refused before
        /// takeover (`RetryClaim::Launched`).
        generation: i64,
    },
    /// The reservation was settled or claimed by another session before
    /// takeover. Answer from that outcome; never launch from the stale row.
    /// A Delete that removed the reservation instead makes takeover fail.
    Resolved(Box<Reservation>),
    /// The reserved session row moved past `Launching` while the caller was
    /// deciding, or a restart has moved it past generation zero since the
    /// interrupted attempt: evidence of a launch appeared after all, so the
    /// caller replays instead of relaunching.
    Launched,
}

/// The mutable inputs to a session's restart offer, as the caller read
/// them when it validated that the session can resume — the condition
/// [`SessionStore::begin_relaunch`] claims under.
///
/// The offer check covers identity and ownership evidence, since either can
/// change whether, and into which conversation, a restart resumes. The
/// integration kind stays fixed, while restart-with may replace the template
/// only as part of a relaunch. Conditioning on capture evidence keeps an
/// unrelated row write from rejecting the relaunch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferBasis {
    /// The stored conversation used for Resume, if one is known.
    /// Accepted reports replace this value within the same launch generation.
    /// Historical identities remain usable regardless of conversation_source.
    pub captured_conversation: Option<String>,
    /// The ownership provenance beside the identity: a version flip with
    /// an unchanged conversation still changes the offer (an unproven
    /// binding newly proven, or a proven one replaced across the
    /// boundary), so the relaunch claim conditions on it exactly as on
    /// the identity itself.
    pub capture_ownership_version: i64,
}

/// Choice IDs for plain Restart of this direct agent. Keeping them outside
/// the launch lets Clone, Replace and inheritance keep copying the launch.
///
/// The pair replaces both launch selectors. Even two absent IDs are a
/// choice (leave both settings to the agent). Only SQL NULL means to use
/// the launch selectors again.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct DirectConfigOverrides {
    pub model: Option<String>,
    pub effort: Option<String>,
    /// Host output offset when the runtime finishes reading the reply
    /// that established this pair. Zero for choices carried into a fresh host.
    /// Catching up across a gap can miss a newer reply, so the current
    /// read position would overstate how recent these choices are.
    #[serde(default)]
    pub accepted_at: u64,
}

/// What a session's row said about its PREVIOUS run, handed back by
/// [`SessionStore::begin_relaunch`] so a failed relaunch can put it back
/// ([`SessionStore::abort_relaunch`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PriorRun {
    /// Only an in-place Replace changes agents. Its undo has to put back
    /// the old identity and the history its first notifications displaced.
    replaced_agent: Option<PriorAgent>,
    /// The prior identity withdrawn by a fresh Claude start, or by a named restart that might receive no replacement
    /// report. An in-place Replace always withdraws the old capture.
    /// Restored only when the existing abort boundary proves no external start.
    pub cleared_capture: Option<(Option<String>, Option<String>, i64)>,
    pub outcome: LastOutcome,
    /// The terminal address the previous run confirmed
    /// ([`StoredSession::terminal_address`]), or empty for a launch that
    /// never confirmed one. Restored alongside the outcome so an aborted
    /// restart leaves the row describing the same terminal it did before.
    pub terminal_address: String,
    /// Whether the previous run was scope-wrapped
    /// ([`StoredSession::launch_scoped`]).
    ///
    /// Restored with the rest for the same reason the address is: an aborted
    /// restart must leave the row describing the run that is (or was)
    /// actually there. Dropping it would leave a session whose stop silently
    /// degraded to sweep-only, because the row would then describe the
    /// abandoned generation — whose scope never existed — rather than the
    /// live run, whose does.
    pub scoped: bool,
    /// Finality proof for the prior external run, restored only when the
    /// failed restart provably started nothing outside the database.
    pub launch_boot_ended: bool,
    /// The previous run's hook diagnostic, restored with its setup result.
    launch_hooked: bool,
    /// The previous launch's reason in its stored form. Only that launch can get it back.
    tracking_skip: Option<String>,
    /// Whether the prior launch's shim was responsible for a handoff marker.
    handoff_marker_expected: bool,
    /// Setup result of the previous run in its stored form, restored with the previous terminal on a definitive abort.
    persistent_hook_setup: Option<String>,
    /// The kind of terminal the previous run's `terminal_address` names
    /// ([`StoredSession::terminal_kind`]). Restored with the address: a
    /// Restart writes its new launch's kind as it opens the generation, and
    /// a definitive failure of that restart must leave the row as it was,
    /// its restored socket name read in the directory its own kind says.
    pub terminal_kind: TerminalKind,
    /// The exact stored launch overwritten by Restart with or by an
    /// in-place Replace. A definitive abort puts it back. Plain Restart
    /// leaves the column alone and needs no copy.
    replaced_launch: Option<String>,
    /// A definitive abort brings the previous host back under the new
    /// generation. Restore its exact JSON, including its reply position.
    direct_config_overrides: Option<String>,
    /// Whether the previous launch provably left no host
    /// ([`StoredSession::failed_before_host`]). A Restart of a retained
    /// create refusal that itself starts nothing puts the proof back.
    failed_before_host: bool,
}

impl PriorRun {
    /// Once a relaunch claims a number past a host the backup never saw,
    /// restoring the backup's address would mark that host superseded.
    /// Leave the chooser at startup free to recover its screen or transcript.
    pub(crate) fn keep_later_host(&mut self) {
        self.outcome = LastOutcome::Launching;
        self.terminal_address.clear();
        self.failed_before_host = false;
        self.launch_boot_ended = false;
        self.tracking_skip = None;
    }
}

/// An in-place Replace starts with Create's choices even when the user
/// chose to reuse the launch settings. The caller has checked the folder
/// and holds the lifecycle lock through publication or recovery.
pub(crate) struct Replacement {
    pub expected_generation: i64,
    pub expected_agent_instance: Option<String>,
    pub title: Option<String>,
    /// For a session without a recorded real path, hold directory admission
    /// through the claim and any undo. Otherwise another member could leave
    /// the checkout to this session and undo could remove its last reference.
    pub canonical_cwd: String,
    pub launch: farhelm_proto::SessionLaunch,
    pub kind: TerminalKind,
    pub setup_persistent_hooks_on_create: bool,
    pub notification: Option<ReplacementNotice>,
}

/// The last conversation seen can differ from the one safe to resume.
/// Take the user-facing ID from the caller, independently of the capture
/// the transaction saves for undo.
pub(crate) struct ReplacementNotice {
    /// The service supplies the stored spelling, as for other notifications.
    pub kind: &'static str,
    pub text: String,
    pub conversation_id: String,
    pub recorded_at: i64,
}

/// The two claims depend on different observations. A new agent can start
/// even when a late report changed the previous agent's Restart offer.
enum Relaunch {
    Restart {
        basis: OfferBasis,
        clear_capture: bool,
        kind: Option<TerminalKind>,
        launch: Option<String>,
    },
    Replace(Box<Replacement>),
}

/// What Replace can overwrite in addition to Restart with's rollback state.
#[derive(Debug, Clone, PartialEq, Eq)]
struct PriorAgent {
    agent_instance: Option<String>,
    title: String,
    canonical_cwd: Option<String>,
    added_memberships: Vec<String>,
    setup_persistent_hooks_on_create: bool,
    notifications: Vec<PriorNotification>,
}

/// Keep the stored representation of the (at most ten) earlier notifications.
/// The listing loses the resolution time and folds missing container IDs
/// into an empty list. An undo has to preserve both distinctions.
#[derive(Debug, Clone, PartialEq, Eq)]
struct PriorNotification {
    seq: i64,
    generation: i64,
    kind: String,
    recorded_at: i64,
    text: String,
    resolved_at: Option<i64>,
    dropped_conversation_id: Option<String>,
    podman_container_ids: Option<String>,
}

impl Replacement {
    /// The new ID is the one the caller will put in the host tag. Keep
    /// the session's established folder identity, even for a new agent.
    fn install(
        self,
        tx: &rusqlite::Transaction<'_>,
        id: &str,
        generation: i64,
    ) -> anyhow::Result<String> {
        let agent = uuid::Uuid::new_v4().to_string();
        let updated = tx.execute(
            "UPDATE sessions SET agent_instance = ?3, title = COALESCE(?4, title), \
             canonical_cwd = COALESCE(canonical_cwd, ?5), setup_persistent_hooks_on_create = ?6 \
             WHERE id = ?1 AND generation = ?2",
            rusqlite::params![
                id,
                generation,
                agent,
                self.title,
                self.canonical_cwd,
                self.setup_persistent_hooks_on_create
            ],
        )?;
        anyhow::ensure!(updated == 1, "could not record the new agent");
        if let Some(notice) = self.notification {
            let saved = record_notification_within(
                tx,
                id,
                generation,
                notice.kind,
                &notice.text,
                notice.recorded_at,
                NotificationAdmission::ConversationDropped(notice.conversation_id),
            )?;
            anyhow::ensure!(
                saved,
                "could not save the previous conversation's notification"
            );
        }
        Ok(agent)
    }
}

impl PriorAgent {
    /// Protect a newly resolved directory and save what undo needs before
    /// the claim can displace any history. Even a claim without a notice
    /// can produce warnings at spawn.
    fn prepare(
        tx: &rusqlite::Transaction<'_>,
        id: &str,
        agent_instance: Option<String>,
        replacement: &Replacement,
    ) -> anyhow::Result<Self> {
        let (title, canonical_cwd, setup_persistent_hooks_on_create) = tx.query_row(
            "SELECT title, canonical_cwd, setup_persistent_hooks_on_create FROM sessions WHERE id = ?1",
            [id],
            |r| Ok((r.get(0)?, r.get::<_, Option<String>>(1)?, r.get(2)?)),
        )?;
        // A legacy session's listed folder can be a symlink into a
        // checkout. Commit the reference with the path as Create does.
        // Allocation may already have attached the session by its listed
        // folder, so only the difference belongs to this claim.
        let added_memberships = if canonical_cwd.is_none() {
            let memberships = || crate::working_copies::member_working_copies(tx, id);
            let before: HashSet<_> = memberships()?.into_iter().map(|row| row.id).collect();
            crate::working_copies::attach_existing_ancestors(tx, id, &replacement.canonical_cwd)
                .context("protecting the new agent's working directory")?;
            memberships()?
                .into_iter()
                .map(|row| row.id)
                .filter(|id| !before.contains(id))
                .collect()
        } else {
            Vec::new()
        };
        let notifications = tx.prepare(
            "SELECT seq, generation, kind, recorded_at, text, resolved_at, dropped_conversation_id, \
             podman_container_ids FROM session_notifications WHERE session_id = ?1",
        )?.query_map([id], |r| Ok(PriorNotification {
            seq: r.get(0)?,
            generation: r.get(1)?,
            kind: r.get(2)?,
            recorded_at: r.get(3)?,
            text: r.get(4)?,
            resolved_at: r.get(5)?,
            dropped_conversation_id: r.get(6)?,
            podman_container_ids: r.get(7)?,
        }))?.collect::<rusqlite::Result<_>>()?;
        Ok(Self {
            agent_instance,
            title,
            canonical_cwd,
            added_memberships,
            setup_persistent_hooks_on_create,
            notifications,
        })
    }

    /// Once the common restore has matched the failed generation, move
    /// past it and remove anything the failed agent could have authorized.
    /// A late report can then match neither the generation nor a saved pin.
    fn restore(
        &self,
        tx: &rusqlite::Transaction<'_>,
        id: &str,
        failed: i64,
    ) -> anyhow::Result<i64> {
        let generation = failed
            .checked_add(1)
            .context("no launch number left for undo")?;
        let restored = tx.execute(
            "UPDATE sessions SET generation = ?3, agent_instance = ?4, title = ?5, canonical_cwd = ?6, \
             setup_persistent_hooks_on_create = ?7, codex_report_pin = NULL, grok_at_rest = NULL, \
             omp_reporter_asset = NULL, omp_launch_program = NULL WHERE id = ?1 AND generation = ?2",
            rusqlite::params![id, failed, generation, self.agent_instance, self.title, self.canonical_cwd,
                              self.setup_persistent_hooks_on_create],
        )?;
        anyhow::ensure!(restored == 1, "could not restore the previous agent");
        for checkout in &self.added_memberships {
            crate::working_copies::remove_member(tx, id, checkout)
                .context("undoing checkout membership for the failed replacement")?;
        }
        tx.execute(
            "DELETE FROM session_notifications WHERE session_id = ?1 AND generation = ?2",
            rusqlite::params![id, failed],
        )?;
        // Recording and resolving both check the current generation.
        // Earlier rows can only have aged out, never changed in place.
        let mut restore = tx.prepare(
            "INSERT INTO session_notifications \
             (session_id, seq, generation, kind, recorded_at, text, resolved_at, dropped_conversation_id, podman_container_ids) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9) ON CONFLICT(session_id, seq) DO NOTHING",
        )?;
        for n in &self.notifications {
            restore.execute(rusqlite::params![
                id,
                n.seq,
                n.generation,
                n.kind,
                n.recorded_at,
                n.text,
                n.resolved_at,
                n.dropped_conversation_id,
                n.podman_container_ids
            ])?;
        }
        Ok(generation)
    }
}

/// The columns [`SessionStore::begin_relaunch`] reads before deciding
/// whether it may open a new generation: the outcome quartet, the terminal
/// address, the current generation, the captured conversation, the current
/// launch's scope selection, ownership provenance, boot-finality proof and
/// terminal kind, persistent hook setup, hook diagnostic, handoff expectation,
/// direct-agent choices, the no-host proof, the tracking skip reason and
/// the agent's ID in that order.
///
/// Named only because the tuple is wide enough that clippy (rightly) asks
/// for it; it has exactly one producer and one consumer, both inside that
/// function's transaction.
type RelaunchBasisColumns = (
    OutcomeColumns,
    String,
    i64,
    Option<String>,
    i64,
    i64,
    i64,
    String,
    Option<String>,
    i64,
    i64,
    Option<String>,
    bool,
    Option<String>,
    Option<String>,
);

/// The columns [`SessionStore::restart_pending_launch`] reads inside its
/// transaction: the outcome state, the terminal address, `created_at`, the
/// title, the session token, the creation sequence, `last_activity_at`, the
/// generation, `conversation_source` and `terminal_kind` — in that
/// positional order.
///
/// The first two and the last two are the takeover's CONDITIONS (evidence
/// that a launch happened, and the kind of terminal it would have happened
/// in); the rest are the values a takeover must carry across its
/// delete-and-reinsert. They are read as one tuple in one statement
/// deliberately, so the row the transaction refuses is provably the same row
/// whose timestamps and title it would otherwise have preserved.
///
/// Named only because the tuple is wide enough that clippy (rightly) asks
/// for it; it has exactly one producer and one consumer.
type LaunchTakeoverColumns = (
    String,
    String,
    i64,
    String,
    String,
    i64,
    i64,
    i64,
    Option<String>,
    String,
);

/// The new launch generation a relaunch claimed, and what it replaced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelaunchClaim {
    pub generation: i64,
    /// Tag the new host with this ID. Restart keeps the current agent's
    /// ID and an in-place Replace mints one in the claim (R-6F34G).
    pub agent_instance: Option<String>,
    /// Keep the rollback state out of the inline size of every
    /// [`RelaunchDecision`], including refusals.
    pub prior: Box<PriorRun>,
    /// The choices this generation kept, read under the same transaction
    /// that fenced out any further reports from the old run.
    pub direct_config_overrides: Option<DirectConfigOverrides>,
    /// Whether this new generation committed to running under a scope
    /// ([`StoredSession::launch_scoped`]), handed back so the launch that
    /// follows wraps itself exactly as the row now says it did.
    pub scoped: bool,
}

/// What [`SessionStore::begin_relaunch`] found when it tried to open a new
/// launch generation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RelaunchDecision {
    /// The generation is open and this caller owns the relaunch.
    Claimed(RelaunchClaim),
    /// The session's captured identity or ownership provenance changed since
    /// the caller validated the requested mode against them, so the mode
    /// may no longer be the one the session's offer authorizes. For an
    /// in-place Replace the launch number or agent ID changed. Nothing
    /// was written.
    OfferChanged,
    /// The row is gone — a delete committed while the restart was being
    /// prepared. Nothing was written, and nothing may be recreated.
    Gone,
}

/// Where a [`Reservation`] stands: claimed, or resolved one way or the
/// other.
///
/// Terminal states are monotonic — [`SessionStore::settle_reservations`]
/// only ever moves a `Pending` row — so an outcome, once recorded, is what
/// every replay of that retained claim reports. Delete or refusal expiry
/// removes the claim; later use of the same key is a new intent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReservationOutcome {
    /// Claimed, with the create still in flight — or interrupted by a
    /// crash, which is indistinguishable from in-flight after the fact and
    /// is exactly why reconciliation exists.
    Pending,
    /// The session named by [`Reservation::session_id`] was created. Delete
    /// removes this reservation transactionally; a replay that already read
    /// it still checks the session table rather than returning a dead id.
    Created,
    /// The create failed, with the error the first attempt reported.
    /// Without a surviving session, this outcome replays for one day from
    /// the claim's timestamp. A retained Error session owns its key until Delete.
    ///
    /// `kind` rides along with the message because replaying an
    /// `InvalidRequest` as an `Internal` would turn the first attempt's 400
    /// into a 500 for a byte-identical request — the replay must be the
    /// same answer, not merely a similar one.
    Failed {
        kind: farhelm_proto::ErrorKind,
        message: String,
    },
}

impl ReservationOutcome {
    /// Split into the three columns that store it. Like
    /// [`LastOutcome::columns`], the state text is a STABLE on-disk
    /// vocabulary spelled out here rather than derived from variant names.
    fn columns(&self) -> (&'static str, Option<&'static str>, Option<&str>) {
        match self {
            ReservationOutcome::Pending => ("pending", None, None),
            ReservationOutcome::Created => ("created", None, None),
            ReservationOutcome::Failed { kind, message } => {
                ("failed", Some(error_kind_column(*kind)), Some(message))
            }
        }
    }

    /// Reassemble from the three columns, refusing anything outside the
    /// vocabulary rather than defaulting — same no-guessing stance as
    /// [`LastOutcome::from_columns`], and for the same reason: a value this
    /// build does not recognize means the row is corrupt, and a guessed
    /// outcome here would either replay a fabricated success or launch a
    /// duplicate.
    fn from_columns(
        state: &str,
        error_kind: Option<String>,
        error_detail: Option<String>,
    ) -> anyhow::Result<ReservationOutcome> {
        Ok(match state {
            "pending" => ReservationOutcome::Pending,
            "created" => ReservationOutcome::Created,
            "failed" => {
                let kind = error_kind.ok_or_else(|| {
                    anyhow::anyhow!("reservation row is 'failed' but carries no error kind")
                })?;
                ReservationOutcome::Failed {
                    kind: error_kind_from_column(&kind)?,
                    message: error_detail.ok_or_else(|| {
                        anyhow::anyhow!("reservation row is 'failed' but carries no error text")
                    })?,
                }
            }
            other => anyhow::bail!("reservation row has unrecognized state {other:?}"),
        })
    }
}

/// The on-disk spelling of an [`ErrorKind`](farhelm_proto::ErrorKind), for
/// a failed reservation's replay.
///
/// Deliberately its own vocabulary rather than the wire's serde
/// representation: the two happen to agree today, but the wire encoding is
/// free to change with a protocol bump while every database in the field
/// keeps the rows it already has.
fn error_kind_column(kind: farhelm_proto::ErrorKind) -> &'static str {
    use farhelm_proto::ErrorKind as K;
    match kind {
        K::NotFound => "not_found",
        K::InvalidRequest => "invalid_request",
        K::Internal => "internal",
        K::Conflict => "conflict",
        K::CheckoutConflict => "checkout_conflict",
        K::Unauthorized => "unauthorized",
        // Reachable only if a create ever starts producing them. Neither
        // is a create outcome today: both belong to the agent relay, which
        // reserves nothing and replays nothing. They get column spellings
        // anyway rather than an `unreachable!`, because the alternative is
        // a panic in the one place a persisted row is being written.
        K::Unavailable => "unavailable",
        K::Timeout => "timeout",
        // An attach refusal, never a create outcome; spelled for the same
        // no-panic-on-write reason as the two above.
        K::TakenOver => "taken_over",
        // A sealed supervisor's create refusal records nothing, so this is
        // never written today; spelled for the same no-panic reason.
        K::Sealed => "sealed",
        // Neither Delete nor Restart reserves a create key. Keep the column
        // vocabulary exhaustive for the same reason as the relay errors above.
        K::DeleteNeedsUnconditional => "delete_needs_unconditional",
        K::DeleteNeedsForce => "delete_needs_force",
        K::RestartNeedsStopConsent => "restart_needs_stop_consent",
    }
}

/// The inverse of [`error_kind_column`]; see
/// [`ReservationOutcome::from_columns`] for why an unrecognized value is
/// refused rather than defaulted to `Internal`.
fn error_kind_from_column(text: &str) -> anyhow::Result<farhelm_proto::ErrorKind> {
    use farhelm_proto::ErrorKind as K;
    Ok(match text {
        "not_found" => K::NotFound,
        "invalid_request" => K::InvalidRequest,
        "internal" => K::Internal,
        "conflict" => K::Conflict,
        "checkout_conflict" => K::CheckoutConflict,
        "unauthorized" => K::Unauthorized,
        "unavailable" => K::Unavailable,
        "timeout" => K::Timeout,
        "taken_over" => K::TakenOver,
        "sealed" => K::Sealed,
        "delete_needs_unconditional" => K::DeleteNeedsUnconditional,
        "delete_needs_force" => K::DeleteNeedsForce,
        "restart_needs_stop_consent" => K::RestartNeedsStopConsent,
        other => anyhow::bail!("reservation row has unrecognized error kind {other:?}"),
    })
}

/// The on-disk spelling of an [`AgentKind`](farhelm_proto::AgentKind).
///
/// A STABLE vocabulary owned here, spelled out rather than derived from the
/// Rust variant names, for the same reason [`LastOutcome::columns`] is: a
/// variant rename must not invalidate every database in the field.
///
/// Schema 26 dropped the column. We still need the spelling for
/// diagnostics and to reconstruct older databases in migration tests.
pub(crate) fn agent_kind_column(kind: farhelm_proto::AgentKind) -> &'static str {
    use farhelm_proto::AgentKind as K;
    match kind {
        K::Claude => "claude",
        K::ClaudeDirect => "claude-direct",
        K::Codex => "codex",
        K::CodexDirect => "codex-direct",
        K::Goose => "goose",
        K::Pi => "pi",
        K::Omp => "omp",
        K::Grok => "grok",
        K::Antigravity => "antigravity",
        K::AntigravityAcp => "antigravity-acp",
        K::Muse => "muse",
        K::Custom => "custom",
        K::Generic => "generic",
    }
}

/// Decode the column on upgrade to schema 26. Don't extend this list
/// for new integrations. Direct Claude didn't exist when these rows
/// were written. An unknown kind must fail the upgrade (R-0FPGP).
///
/// An unrecognized value is refused rather than defaulted to `Generic`,
/// matching every other decoder in this module: the schema version already
/// gates which shapes this build understands, so a value outside the
/// vocabulary means the row is corrupt — and silently downgrading such a
/// session to "no integration" would discard a captured conversation
/// identity that may be sitting in the very next column.
///
/// The message names no row: each caller adds its own row identity as
/// context.
fn agent_kind_from_column(text: &str) -> anyhow::Result<farhelm_proto::AgentKind> {
    use farhelm_proto::AgentKind as K;
    Ok(match text {
        "claude" => K::Claude,
        "codex" => K::Codex,
        "codex-direct" => K::CodexDirect,
        "goose" => K::Goose,
        "pi" => K::Pi,
        "omp" => K::Omp,
        "grok" => K::Grok,
        "antigravity" => K::Antigravity,
        "antigravity-acp" => K::AntigravityAcp,
        "muse" => K::Muse,
        "custom" => K::Custom,
        "generic" => K::Generic,
        other => anyhow::bail!("row has unrecognized agent kind {other:?}"),
    })
}

/// Decode a pre-26 `resume_template` column (a JSON string array, or NULL),
/// for the migration to launch kinds. A present value that is not a JSON
/// string array is refused rather than dropped, since a session silently
/// losing its resume command would lose its Restart with no explanation.
fn resume_template_from_column(text: Option<String>) -> anyhow::Result<Option<Vec<String>>> {
    text.map(|text| {
        serde_json::from_str::<Vec<String>>(&text).context("decoding a stored resume template")
    })
    .transpose()
}

/// A failure injected INSIDE [`SessionStore::record_boot`]'s transaction,
/// between the sentinel overrides and the blanket interrupted conversion —
/// only ever called when `interrupt_live` is true, since that is the only
/// case where either of those two statements runs at all.
///
/// This exists for tests that cannot be written any other way: the
/// crash-boundary case PLAN_M3.md item 2 calls out, where a crash between
/// the new boot id and the interrupted conversion would — if they were not
/// one transaction — let the next startup see the new boot id already
/// stored, take the same-boot path, and misclassify every session the
/// reboot actually interrupted; and the sharper version PLAN_M3.md item 3
/// adds, where a crash between the sentinel overrides and the blanket
/// conversion must roll BOTH back together, not leave a partially-applied
/// mix of `error` and `interrupted` rows behind. Returning an error rolls
/// the whole transaction back, which is exactly what a crash at that
/// instant does. Production always passes `None`.
pub type BootTxFault = Arc<dyn Fn() -> anyhow::Result<()> + Send + Sync>;

/// Where a session's agent lives: in a terminal host of its own (R-12JQZ),
/// or, for a directly integrated agent, in an agent host.
///
/// Stored per row as `sessions.terminal_kind` (schema 32), because a
/// terminal never changes kind while it lives and a restarted supervisor
/// must look for it in the right place: a terminal host by its socket and
/// tag, an agent host in the agent socket directory. The kind also says how
/// to read [`StoredSession::terminal_address`].
///
/// Earlier releases also had a `tmux` kind, for a pane in the private tmux
/// server they ran. Schema 42 rewrote every such row to `host` with no
/// address ([`migrate_off_tmux_terminals`]) and narrowed the column's
/// `CHECK` to the two kinds here, so no row this build reads can name one.
///
/// The schema bump that added the column makes a supervisor from before it
/// refuse the database (it refuses any newer schema) rather than take a
/// host's socket name for a tmux pane, find no such pane, and record a live
/// session as exited. That bump alone was not the whole fence: builds at
/// schema 32 decode the kind but do not act on it everywhere (they were
/// built while the host arms were still being added, and none of them can
/// be started with host terminals on), and would misread a host row the
/// same way. So the change that let `farhelm supervisor run` turn host
/// terminals on (its since-removed `--new-terminals host`) bumped the
/// schema again, to 33,
/// with nothing else in the step: every build at 32 refuses a database a
/// supervisor that may have created host rows has opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalKind {
    /// A terminal host process that owns the pty and the agent in it.
    Host,
    /// An agent host (`crates/agent-host`) that owns a directly integrated
    /// agent's standard streams (`crate::direct_agent`): the session has no
    /// terminal for its agent, and `terminal_address` names the host's
    /// socket in the agent socket directory (`<state>/agents/`), not the
    /// terminal hosts' (schema 41).
    AgentHost,
}

impl TerminalKind {
    /// Stable SQLite spelling, independent of Rust variant names. The
    /// table's `CHECK` constraint names exactly these values, so a new kind
    /// needs a schema change, not just a new arm here.
    fn column(self) -> &'static str {
        match self {
            TerminalKind::Host => "host",
            TerminalKind::AgentHost => "agent_host",
        }
    }

    /// Decode the stored kind, refusing rather than guessing: the `CHECK`
    /// keeps anything else out of a database this build wrote (schema 42
    /// rewrote the old `tmux` rows), so another value means a hand edit or
    /// damage, and treating an unknown terminal as either kind would misread
    /// its `terminal_address`.
    fn from_column(text: &str) -> anyhow::Result<Self> {
        Ok(match text {
            "host" => TerminalKind::Host,
            "agent_host" => TerminalKind::AgentHost,
            other => anyhow::bail!("unrecognized terminal kind {other:?}"),
        })
    }
}

/// The stored fields the supervisor actually consumes: wire metadata plus
/// where the session's agent terminal is.
///
/// Not the whole `sessions` row — `outcome_state`/`exit_code`/etc. fold
/// into [`LastOutcome`] below rather than appearing as their own fields.
/// `created_at` DOES appear here as of PLAN_M6.md item 1: it was write-only
/// from this type's perspective before that (a human-inspection column and
/// a future migration's foothold, per the note that used to live here),
/// but M6's `SessionInfo::created_at` — the creation order every listing
/// sorts by — needs the value a live session was actually inserted with, so
/// it is load-bearing now. The caller decides the value (`insert_session`
/// no longer mints it internally) and `insert_session_row` simply persists
/// what it is given — see that function's own docs for why the decision
/// moved to the call site rather than staying inside the store.
///
/// This is the store's own type rather than a reuse of `SessionInfo`
/// (the wire type) or `service::SessionEntry` (the live in-memory type):
/// the database additionally needs `terminal_address`, which `SessionInfo`
/// has no reason to carry over the wire, and must not depend on
/// `SessionEntry`'s shape, which is free to keep evolving (e.g. gaining
/// the restart-gap `terminal: Option<Terminal>` field) independently of
/// what is stored on disk.
///
/// Deliberately missing: `SessionInfo::status`. Liveness is never
/// persisted — the terminal host is its only truth (module docs above), and a status
/// written at some past moment would be stale the instant the process it
/// described changed state, with nothing to invalidate it on the way
/// back out of SQLite. `service::Supervisor::reload_sessions` always
/// recomputes a freshly loaded row's terminal from the live hosts, and
/// `ListSessions` recomputes `status` itself on every reply
/// (`service::session_status`) — a persisted status column would be
/// redundant at best and actively misleading at worst. [`LastOutcome`] is
/// not that column: it records witnessed transitions, not probe results
/// (module docs).
///
/// [`StoredSession::last_activity_at`] is NOT a counterexample to that
/// paragraph, and the difference is worth naming because the two look
/// alike from a distance — both are downstream of the same activity
/// sampler. A status is a claim about NOW ("this agent is running"), so it
/// rots the moment the process it describes moves on and there is nothing
/// in SQLite to notice. `last_activity_at` is a claim about THEN ("the
/// last moment this supervisor saw the terminal change"), which the passage of
/// time cannot falsify: an hour later it is the same true statement about
/// the same past instant, merely an hour older. That is what makes it
/// storable when a status is not, and it is also why a restart RESTORES it
/// rather than re-minting it — a fresh supervisor did not witness that
/// moment, but the record of it is still the best answer anyone has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredSession {
    pub id: String,
    /// Identifies the current agent across launches. The first agent has
    /// no ID, however many times it has restarted (R-6F34G).
    pub agent_instance: Option<String>,
    pub title: String,
    /// Seconds since the Unix epoch when this row was inserted (`now_unix`,
    /// called once by the caller so the exact instant matches what
    /// `insert_session_row` persists — see that function's docs).
    ///
    /// A crash-interrupted create's RETRY (`SessionStore::
    /// restart_pending_launch`, taken only when the earlier attempt left no
    /// evidence of ever reaching a terminal — see that method's own docs)
    /// PRESERVES the dead attempt's value rather than minting a fresh one.
    /// An earlier version of this doc argued mint-fresh was fine because
    /// "the reply that would have carried it never went out" — true, but
    /// beside the point: the dead attempt's row was still committed and
    /// durable before the crash, and `service::Supervisor::reload_sessions`
    /// loads and lists EVERY stored row unconditionally, `Launching`
    /// included, with no filter on whether a reply for it ever shipped
    /// (see that method's own docs). A supervisor restart between the
    /// crash and the retry therefore CAN serve this row through
    /// `ListSessions` before the retry ever runs, making the original
    /// timestamp client-observable — an observation a re-minted value on
    /// retry would silently move within PLAN_M6.md's creation-time-
    /// descending pagination order, changing where the caller's own
    /// earlier reload placed it. Preserving avoids exactly that. Once a
    /// `SessionCreated`/`SessionRestarted` reply has actually shipped a
    /// `created_at`, this field is immutable either way — nothing later
    /// in this session's life re-derives or overwrites it.
    pub created_at: i64,
    /// Latest published activity in Unix seconds, seeded at creation
    /// (R-K16QN). This records a past observation even after the agent
    /// exits, so it says nothing about liveness (R-8XQ6X).
    ///
    /// [`SessionStore::record_activity`] enforces monotonicity in SQL
    /// (R-2Y4WV). Only the ticker knows whether a write is part of a
    /// periodic flush. Its minute limit would lose short answers if
    /// applied here (R-RRR6Z).
    ///
    /// Carried across a crash-interrupted create's retry for the same
    /// reason `created_at` is: the dead attempt's row was durable and
    /// listable, so re-minting would move a value a client may already
    /// have seen.
    pub last_activity_at: i64,
    /// Millisecond ordering key for the last confirmed work burst.
    ///
    /// Separate from [`StoredSession::last_activity_at`]: continued output
    /// and completion must leave the session's list position alone. Fresh
    /// rows start at creation in milliseconds; the sampler advances this
    /// only after changed output crosses a known idle or waiting boundary.
    /// [`SessionStore::record_work_started`] also fences the write by launch
    /// generation so a delayed observation cannot stamp a replacement run.
    pub last_work_started_at: i64,
    /// Strict creation order within this supervisor installation.
    ///
    /// Unlike `created_at`, this cannot tie. Retries preserve the original
    /// value, so one logical create keeps one place in the sequence.
    pub creation_seq: u64,
    pub cwd: String,
    /// What this session runs and how it resumes (`CONTRACT/session-creation.md`'s launch kinds),
    /// JSON in one column. The integration kind and the displayed command
    /// are derived from it ([`StoredSession::agent_kind`],
    /// [`farhelm_proto::SessionLaunch::display_command`]) rather than stored
    /// beside it, so the three can never disagree. Restart with and an
    /// in-place Replace can change the launch as they open the generation.
    /// Only Replace can change the launch kind and agent type.
    pub launch: farhelm_proto::SessionLaunch,
    /// Where the agent's terminal is, read by
    /// [`StoredSession::terminal_kind`]: the terminal host's socket name for
    /// a [`TerminalKind::Host`] row, the agent host's for a
    /// [`TerminalKind::AgentHost`] row. EMPTY for a row whose launch is not yet
    /// confirmed: neither address exists until the launch has created it,
    /// which by PLAN_M3.md item 2's ordering happens strictly after this
    /// row is committed. Empty is therefore "not yet confirmed", never "no
    /// terminal": `service::Supervisor::reload_sessions` rediscovers the
    /// terminal (a host by its tag) when
    /// the launch did in fact happen before a crash.
    ///
    /// One field for both kinds rather than one per kind, because every
    /// rule about it (written with the confirmation, emptied by a relaunch,
    /// restored by an abort together with the kind) is the same for both.
    /// Schema 34 renamed the column from `pane`, which held a host's socket
    /// name under a tmux name, and dropped the stored tmux session name,
    /// which was always `fh-` and the id. Schema 42 emptied it on every row
    /// an earlier release ran in tmux, whose pane id nothing could look up.
    pub terminal_address: String,
    /// Whether the agent this row describes runs in a terminal host or an
    /// agent host.
    ///
    /// Written with the launching row of the launch that starts the
    /// terminal, never at confirm, so a crash before the launch is confirmed
    /// is reconciled against the right kind: when the row is inserted for a
    /// create, and when a relaunch opens its generation
    /// ([`SessionStore::begin_relaunch_named`]). The relaunch saves
    /// the prior kind with the rest of [`PriorRun`], and
    /// [`SessionStore::abort_relaunch`] restores it together with the
    /// address, so a restored address is read the way it was written.
    pub terminal_kind: TerminalKind,
    /// The last transition the supervisor witnessed for this session.
    pub outcome: LastOutcome,
    /// Working directory resolved at create, used to refuse a relaunch if a
    /// symlink now points elsewhere. The user-facing `cwd` retains its spelling.
    /// In-place Replace fills this in for a session that predates the
    /// integration snapshot. Its undo restores the absence.
    pub canonical_cwd: Option<String>,
    /// The stored conversation used for Resume, if known. Accepted reports may
    /// replace it within the same launch; historical identities remain usable
    /// regardless of their provenance.
    pub captured_conversation: Option<String>,
    /// Which LAUNCH of this session the row currently describes: 0 for the
    /// session's original launch. A relaunch advances past the row and
    /// any launch artifacts. Undo of an in-place Replace advances again
    /// to fence out the failed agent's reports and files.
    ///
    /// The fence every durable write about the current run carries. Two
    /// failures it exists to exclude, both real races rather than
    /// theoretical ones: a `ListSessions` pass holding an entry from before
    /// a restart must not record the OLD terminal's death as the new run's
    /// outcome, and a capture pass that started against the previous launch
    /// must not commit that launch's identity onto the new one. Every
    /// generation-conditioned write ([`SessionStore::transition_many`],
    /// the capture writers) simply does nothing when the generation it
    /// carries is no longer current.
    ///
    /// Monotonic and never reused, which is also what makes it safe to name
    /// files after (`launch::spec_path_for_launch`): a stale sentinel from
    /// generation N can never be mistaken for generation N+1's, because the
    /// two are different paths rather than the same path written twice.
    pub generation: i64,
    /// Whether this LAUNCH was wrapped in its own systemd transient scope
    /// (PLAN_M3.md item 10), as opposed to relying on the portable sweep
    /// alone. Always true for a launch a shipped build makes on Linux, and never
    /// on macOS; a Linux row that says false was written by an earlier
    /// release on a host whose user manager was unusable then.
    ///
    /// The SELECTION only — never the unit's name. The name is a pure
    /// function of [`StoredSession::id`] and [`StoredSession::generation`]
    /// (`crate::scope::unit_name`) and is re-derived at every use, so no
    /// value this database holds can aim a kill at a unit belonging to
    /// another session; see the version-6 migration for the full argument.
    ///
    /// Per-launch, like the generation it is derived alongside, and
    /// recorded anew by every create and every relaunch: the Restart of such
    /// an older session moves it into a scope, and a stale claim would leave
    /// stop unaware of it.
    ///
    /// Durable so that stop still knows what a launch this supervisor never
    /// performed chose — a restarted supervisor has no memory of the probe
    /// that produced it. `true` is not a promise the unit still EXISTS: the
    /// manager is asked before any signal is aimed at it, so a scope systemd
    /// already collected costs nothing but a fall through to the sweep.
    /// `false` is never a degradation — it is exactly M2's stop.
    pub launch_scoped: bool,
    /// Whether this launch received Farhelm's conversation hook in argv or through successful setup in the agent's home.
    ///
    /// Recorded before the host starts, fenced by generation, and reset when a
    /// relaunch opens its new generation. Reload restores this fact so the
    /// silent-hook warning can start at the next qualifying Enter. Rows from
    /// before schema 29 default false; their argv cannot be reconstructed.
    pub launch_hooked: bool,
    /// Why this launch skipped tracking, when the spawn knew. An unhooked
    /// launch need not have a reason, and a saved conversation can still
    /// make this session resumable despite a skip.
    pub tracking_skip: Option<TrackingSkip>,
    /// Whether this launch's shim publishes a marker when preparation ends.
    /// Recorded before starting the host. A migrated row can belong to a live
    /// shim that never writes this marker, so its default preserves Enter timing.
    pub handoff_marker_expected: bool,
    /// What Farhelm did to install the vendor's persistent hooks for this launch.
    pub persistent_hook_setup: PersistentHookSetup,
    /// The accepted create's opt-in, retained so recovery uses the same
    /// consent after a supervisor stops mid-create. In-place Replace
    /// records the new agent's own choice.
    pub setup_persistent_hooks_on_create: bool,
    /// A recorded host reboot ended every possible writer of this launch.
    /// This is finality proof, not a cached negative read: existing launch
    /// failures still need inspection. New launches clear it; a definitive
    /// aborted restart restores it with the previous external run's facts.
    pub launch_boot_ended: bool,
    /// This launch failed and provably left no host: it never started one,
    /// or confirmed that the one it started had ended.
    ///
    /// Stored because nothing else in the row proves it. An `Error` with an
    /// empty address also describes a launch whose host started but was never
    /// confirmed, and that host may still run. So a row without the proof,
    /// which includes every row from before schema 44, says no. Only
    /// [`SessionStore::settle_create_refusal_retaining_session`] sets it, a
    /// relaunch clears it as it opens its generation, and a definitive abort
    /// puts it back.
    pub failed_before_host: bool,
    /// Provenance of the stored identity: `hook` for accepted reports, absent
    /// for historical identities or an empty binding. Resume does not reject an
    /// identity because its source is absent. This column also serves as launch
    /// evidence: only a launched process can supply an accepted report. A
    /// restart preserves it with the identity it resumes.
    pub conversation_source: Option<String>,
    /// Ownership provenance of the current capture binding: 0 means the
    /// binding was NOT established under the foreground-ownership
    /// contract — every historical capture, hook or scan. Codex retains
    /// its exact-record-verified historical v1 locator exception at 0;
    /// kinds without ownership proofs retain their legacy offer rules.
    /// Version 1 means the
    /// binding was admitted with discriminator, live runtime proof,
    /// vendor root proof, and generation/CAS protection. Unknown future
    /// values preserve their data but refuse exact Resume and readiness
    /// promotion for kinds with ownership proofs. Only the authoritative admission
    /// transaction establishes 1; exact-record refresh may preserve it
    /// across readiness changes of the same binding but never blesses
    /// history or switches bindings. File existence or a valid header
    /// cannot upgrade it — see the migration 20 comment for why the
    /// backfill direction is 0, unconditionally.
    pub capture_ownership_version: i64,
    /// Which gated reporter asset this session's CURRENT launch installed,
    /// or `None` when unknown — every pre-proof launch, every launch whose
    /// injection was skipped, every launch that never got past its spec
    /// publish (which provably started nothing), and every relaunch whose
    /// provenance write has not landed yet (a relaunch opens its
    /// generation with both provenance columns cleared).
    ///
    /// The value is the asset's file name (today
    /// `farhelm-conversation-v2.ts` for OMP), written pre-spawn — after
    /// the launch spec publishes, before the host can start anything — by
    /// the one place that decides injection, fenced on the launch
    /// generation. Publishing before the first process can exist is
    /// what closes the startup-report race. OMP admission requires it
    /// to name the current binary's asset AND the file to re-read
    /// byte-identical: a session launched under the old gateless asset
    /// carries `None` (or a stale name) and fails closed — runnable, no
    /// capture. Preserved across supervisor reload like the rest of the
    /// row, and re-proven at each admission rather than trusted, which
    /// is what makes a reload a proven reload. Only OMP uses this
    /// column today; later kinds must not reinterpret it without their
    /// own per-kind meaning recorded here.
    pub omp_reporter_asset: Option<String>,
    /// The launch PROGRAM this session's CURRENT launch started — the
    /// installation descriptor the OMP corridor must find live — or
    /// `None` when unknown (every pre-proof launch, every launch whose
    /// provenance write never landed).
    ///
    /// The value is
    /// [`OmpLaunchProgram`](crate::agent_kind::omp::OmpLaunchProgram)'s
    /// column spelling, classified from the argv this generation
    /// actually started (a restart's resume argv, or the create's) and written
    /// beside the asset marker by the same fenced provenance write.
    /// The resume template is a future resume's command, not this
    /// launch's, and says nothing about what runs now; admission reads
    /// this column instead. Decoded leniently: anything unrecognized
    /// is `Unknown` and fails closed at the corridor. Only OMP uses
    /// this column today.
    pub omp_launch_program: Option<String>,
}

/// What [`SessionStore::delete_session_archiving_memberships`] settled.
pub struct DeleteSettlement {
    /// Checkout IDs whose last membership and ownership record went with
    /// this Delete.
    pub retired: Vec<String>,
    /// Checkouts the teardown saw as missing whose absence could not be
    /// re-proved at commit time, released unarchived instead. The Delete
    /// owes the user a notice for each (R-74JV4).
    pub late_released: Vec<LateRelease>,
}

/// One checkout released at commit time: the folder's recorded path and
/// why its absence could not be re-proved.
pub struct LateRelease {
    pub path: String,
    pub reason: String,
}

/// What [`SessionStore::seal_unless_other_sessions`] found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SealCount {
    /// Other session rows exist (this many); nothing was written.
    Others(u32),
    /// No other row existed, and the seal is now committed.
    Sealed,
}

/// The supervisor's session database.
///
/// Wraps the connection in `Arc<Mutex<..>>` (a std, not tokio, mutex —
/// every hold is confined to a single synchronous `spawn_blocking`
/// closure, so there is never an await point inside the critical
/// section) so the store can be cloned into request handlers freely while
/// every actual query still runs serialized against the one connection.
/// rusqlite calls are synchronous, and a commit's fsync can block for
/// real disk-flush time; running them inline on an async worker thread
/// would stall that thread's entire share of the runtime — every other
/// session's terminal forwarding included — for the duration of one
/// session's write. `spawn_blocking` is what keeps that cost off the
/// async workers.
#[derive(Clone, Debug)]
pub struct SessionStore {
    // The serving owner retains this connection through runtime drain for
    // the final WAL checkpoint. Service tests also use it to plant registry
    // fixtures with the same `working_copies` primitives production uses.
    pub(crate) conn: crate::db::Db,
}

/// A notification's private resolution metadata beside its wire representation.
///
/// The supervisor keeps all three fields in one snapshot so it can identify an
/// eligible current-launch warning without a database read on each capture pass.
/// Kind and generation never go onto the wire, where a future kind must remain
/// readable by an older helm.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct StoredSessionNotification {
    pub(crate) notification: farhelm_proto::SessionNotification,
    pub(crate) generation: i64,
    pub(crate) kind: String,
}

/// Gate a notification at the same commit that assigns its sequence. Most
/// kinds describe one condition for a launch. Podman can report a different
/// container for each cleanup, even while the previous warning is unresolved.
pub(crate) enum NotificationAdmission {
    Once {
        unless_captured: bool,
    },
    /// Refused for a launch that has ended, whatever ended it: its agent can
    /// report nothing any more (R-C7QWK).
    HookSilent,
    /// Once for this launch. Keep the ID even though the launch itself
    /// no longer has the conversation.
    ConversationDropped(String),
    /// Refresh when the warning changes, including the IDs it names.
    PodmanStopFailed(Vec<String>),
}

/// Bring the database up to [`SCHEMA_VERSION`], creating it from scratch
/// (`user_version` 0, SQLite's default for a database that has never set
/// it) or migrating it forward one step at a time.
///
/// A `user_version` already at [`SCHEMA_VERSION`] is left untouched — the
/// tables are assumed to match, since this build wrote them. A version
/// ABOVE it still means a schema this build does not understand (a
/// downgrade, or a future migration this build predates), and is refused
/// rather than silently misread; that refusal is unchanged by M3, and only
/// its lower boundary moved. Every migration runs in its OWN transaction
/// together with the `user_version` bump that claims it (SQLite journals
/// the pragma with the rest of the write, so an interrupted upgrade leaves
/// the database at the version it actually has, never at a version whose
/// columns are missing).
///
/// Version history:
/// - 1: M2's `sessions` table (metadata and tmux handles only).
/// - 2: PLAN_M3.md item 2 — the durable last-known outcome on `sessions`,
///   and `supervisor_meta` as the home for the last-seen boot id. The
///   metadata table is new rather than a column beside an existing host
///   identity because no host identity is stored anywhere yet; this is
///   that home, and whatever host identity M6's multi-host work needs
///   belongs in the same row.
/// - 3: PLAN_M3.md item 6 — `create_reservations`, the durable half of
///   create idempotency (see [`Reservation`]). Its own table rather than
///   columns on `sessions` because it is keyed by the client's intent key
///   (the lookup a replay runs before any session is known), because it
///   can exist with no session row at all. Originally these keys outlived
///   their sessions as tombstones; the retention policy now prunes them on
///   Delete and retains session-free refusals for one day, without a schema bump.
/// - 4: PLAN_M3.md items 7 and 8 — the per-session integration snapshot
///   (`agent_kind`, `resume_template`), the conversation identity captured
///   against it, and the first-input timestamp the former scan correlated on.
///   Columns on `sessions` rather than a side table because all four have
///   exactly the session's lifetime and are read on the same paths that
///   already load the row; a join would buy nothing and would let a
///   snapshot outlive (or predate) the session it describes.
/// - 5: PLAN_M3.md item 9 — `sessions.generation`, the launch counter a
///   restart bumps.
/// - 6: PLAN_M3.md item 10 — `sessions.launch_scoped`, whether that launch
///   ran inside its own transient cgroup scope.
/// - 7: PLAN_M6.md item 2 — `supervisor_meta.host_identity`, the UUID
///   [`SessionStore::ensure_host_identity`] mints on the row's first read
///   and never touches again. Alongside `boot_id` on the SAME row rather
///   than a table of its own, exactly as version 2's own entry above
///   anticipated: both are process-independent facts about this HOST's
///   install, not about any one session.
/// - 8: PLAN_M6_75.md item 4 — the `profiles` catalog together with its
///   starter rows (seeded by the migration rather than a startup check), and
///   `sessions.source_profile_
///   id`/`source_profile_name`, the immutable identity of the profile a
///   session was created from. One step for both, and nothing backfilled;
///   the step's own comment carries the reasoning for each.
/// - 9: PLAN_M7.md item 2 — `create_reservations.dedup_scope`, defaulting
///   existing interactive reservations to their historical `permanent`
///   policy. Spawn begins writing `session_lifetime` in item 4.
/// - 10: PLAN_M7.md item 4 — plaintext per-session spawn credentials and
///   direct-parent metadata. Every existing row receives a credential in
///   the migration transaction; parent is absent for pre-spawn rows.
/// - 11: PR #118's spawn review — a supervisor-monotonic creation sequence.
///   The counter lives in `supervisor_meta`, so deleting the newest session
///   cannot make its value reusable the way a bare SQLite rowid could.
/// - 12: PLAN_M7.md item 5 — `sessions.archived`, durable metadata kept
///   separate from the recorded exit outcome it accompanies.
/// - 13: `sessions.last_activity_at`, the persisted "last time output was
///   observed" a most-recently-active sort orders by. Backfilled from
///   `created_at` rather than left at the column default: a reader that
///   sees 0 does fall back to `created_at` (that IS the wire contract —
///   `farhelm_proto::SessionInfo::last_activity_at`), so the backfill is
///   not what keeps old sessions off the epoch. What it buys is that this
///   build's rows carry a real value and this build's replies therefore
///   stop emitting the compatibility sentinel at all, which keeps the
///   fallback where it belongs: a concession to OLDER senders, not
///   something every local read has to keep applying forever. See
///   [`StoredSession::last_activity_at`].
/// - 14: `sessions.conversation_source` — which writer last set the identity.
///   Originally this let reports fence out the scan. Report provenance still
///   serves as launch evidence and controls exact-file reconciliation, while
///   a historical identity remains resumable without that provenance.
/// - 18: the working-copy registry — `working_copies` (one row per
///   supervisor-managed directory under a canonical repo root) and
///   `working_copy_members` (which sessions currently own its lifetime).
///   Storage only; the state machine that drives it lives in
///   `crate::working_copies`. See the version-17→18 rung below for why the
///   pair is additive and why membership is a table.
/// - 19: remove session archive state. Existing rows retain all other
///   metadata and relationships and become visible through the ordinary
///   session listing; the migration does not launch or recreate anything.
/// - 20: capture ownership provenance. Historical bindings remain intact
///   with version 0 because their writers did not establish ownership.
/// - 24: remove the scan's record locator, ambiguity flag, and first-input
///   timestamp. The conversation identity, source, and ownership proof remain;
///   the no-report diagnostic now keeps its own launch-scoped timer in memory.
/// - 25: drop `source_profile_id`/`source_profile_name`: profiles were
///   removed, and with them every session's snapshot of the profile it came
///   from (R-TJR3D). Nothing else read
///   them; the session's own stored launch is unaffected.
/// - 28: notification resolution. A nullable timestamp preserves unresolved
///   history from older versions; reopening retains the unique launch/kind row.
/// - 30: retain proof that a launch's boot ended, so already-exited rows
///   can settle negative evidence across later supervisor restarts without
///   treating same-boot pane absence as final.
/// - 32: `sessions.terminal_kind`, whether the row's agent terminal is a tmux
///   pane or a terminal host ([`TerminalKind`]). Existing rows become `tmux`.
///   An older supervisor refuses this database instead of misreading host
///   rows.
/// - 33: no change to any table. A marker that the database belongs to a
///   build whose `farhelm supervisor run` can create host terminals: builds
///   at 32 hold the column but do not handle host rows everywhere, and this
///   bump makes them refuse such a database (see [`TerminalKind`]).
/// - 34: no tmux concepts stored for terminals that are not tmux ones.
///   `sessions.tmux_name` and `create_reservations.tmux_name` go: every
///   value ever stored was `fh-` and the session's id, so the name is
///   derived from the id where tmux code needs it (a tmux row's agent, the
///   old tmux tabs of a session moved into a host) and stored nowhere.
///   `sessions.pane` becomes `terminal_address`, which a host row fills with
///   its socket name and a tmux row with its pane id, and `terminal_kind`
///   loses its `'tmux'` default. One-way like every step: a build at 33
///   refuses the database (R-K25S1).
/// - 35: `supervisor_meta.sealed`, the environment seal
///   ([`SessionStore::seal_unless_other_sessions`]). A column rather than a
///   file beside the database so that a build from before the seal, which
///   would accept creates on a sealed supervisor, refuses the database.
/// - 41: `'agent_host'` joins `sessions.terminal_kind`'s values
///   ([`TerminalKind::AgentHost`], R-GYJQN): a directly integrated agent's
///   session runs in an agent host. SQLite cannot change a column's `CHECK`
///   in place, so the table is rebuilt with every row kept
///   ([`migrate_to_agent_host_kind`]). A build at 40 refuses the database,
///   which is the fence: it would read an agent host's socket name as a
///   terminal host's and record the session exited (R-BPV4V).
/// - 42: `'tmux'` leaves `sessions.terminal_kind`'s values
///   ([`migrate_off_tmux_terminals`]). Every `tmux` row becomes a `host`
///   row with no address, a live one interrupted, after the pending create
///   reservations of those rows are settled; the table is rebuilt with the
///   narrowed `CHECK`. A build at 41 refuses the database (R-BPV4V).
/// - 43: direct agents' model and effort choices for plain Restart
///   (R-ZRWZT). Older rows have no recorded choices.
/// - 44: whether a failed launch provably left no host
///   (R-N0C8H). Older rows say no, since nothing recorded it.
/// - 45: `sessions.parent`, the session a `farhelm spawn --parent` came
///   from, is dropped with whatever it held. Nothing reads or records it any
///   more. The steps below 45 still add and copy the column, because each
///   one works on the table as it was then.
/// - 46: keep the IDs the session bell offers to copy. Older rows have
///   no reliable source for those IDs (R-1WTF6).
/// - 47: keep the reason the launch skipped tracking. Earlier launches
///   have no such record, even if the host currently disables tracking.
/// - 48: keep the current agent's ID across launches (R-6F34G). Every
///   existing session still has its first agent, so all start at NULL.
///
/// `may_migrate` is the caller's assertion that it holds this state
/// directory's exclusivity (see `service::StateDirOwnership`). Upgrading a
/// database another supervisor is CURRENTLY SERVING is not a harmless
/// no-op: the incumbent is by definition an older build, and the moment it
/// restarts it will refuse its own database as "a schema this build does
/// not understand" — a candidate that then loses the exclusivity race has
/// bricked a supervisor it never replaced. So a process without the lock
/// opens a current-version database read/write (it may still serve
/// requests) but refuses to migrate an older one at all. A newer version is
/// refused as one this build doesn't understand, with the lock or without.
fn apply_schema(conn: &Connection, may_migrate: bool) -> anyhow::Result<()> {
    let mut version: i64 = conn
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .context("reading schema version")?;
    // Only an older database asks for an upgrade. A newer one matches no step
    // below and gets the message at the end: this build doesn't understand it.
    if version < SCHEMA_VERSION && !may_migrate {
        anyhow::bail!(
            "supervisor.db is at schema version {version} and needs upgrading to \
             {SCHEMA_VERSION}, but another supervisor holds this state directory; refusing \
             to upgrade a database that is not this process's to change"
        );
    }
    if version == 0 {
        // A fresh database is created directly in its final shape rather
        // than built up by replaying every historical migration: the
        // migrations below exist to preserve DATA, and there is none to
        // preserve here. The two paths must agree on the result, which
        // `migrated_and_fresh_schemas_agree` pins.
        conn.execute_batch(
            "BEGIN;
             CREATE TABLE sessions (
                 id            TEXT PRIMARY KEY,
                 title         TEXT NOT NULL,
                 cwd           TEXT NOT NULL,
                 terminal_address TEXT NOT NULL,
                 created_at    INTEGER NOT NULL,
                 outcome_state TEXT NOT NULL DEFAULT 'launching',
                 exit_code     INTEGER,
                 annotation    TEXT,
                 error_detail  TEXT,
                 canonical_cwd         TEXT,
                 captured_conversation TEXT,
                 generation            INTEGER NOT NULL DEFAULT 0,
                 launch_scoped         INTEGER NOT NULL DEFAULT 0,
                 session_token         TEXT,
                 creation_seq          INTEGER,
                 last_activity_at      INTEGER NOT NULL DEFAULT 0,
                 conversation_source   TEXT,
                 last_work_started_at  INTEGER NOT NULL DEFAULT 0,
                 fresh_checkout_id     TEXT,
                 capture_ownership_version INTEGER NOT NULL DEFAULT 0,
                 omp_reporter_asset TEXT,
                 omp_launch_program TEXT,
                 session_launch     TEXT,
                 launch_hooked      INTEGER NOT NULL DEFAULT 0,
                 launch_boot_ended  INTEGER NOT NULL DEFAULT 0,
                 codex_report_pin TEXT,
                 terminal_kind TEXT NOT NULL
                     CHECK (terminal_kind IN ('host', 'agent_host')),
                 persistent_hook_setup TEXT,
                 setup_persistent_hooks_on_create INTEGER NOT NULL DEFAULT 0,
                 handoff_marker_expected INTEGER NOT NULL DEFAULT 0,
                 direct_config_overrides TEXT,
                 failed_before_host INTEGER NOT NULL DEFAULT 0
                     CHECK (failed_before_host IN (0, 1)),
                 tracking_skip TEXT,
                 agent_instance TEXT,
                 grok_at_rest TEXT
             ) STRICT;

             CREATE TABLE supervisor_meta (
                 id            INTEGER PRIMARY KEY CHECK (id = 0),
                 boot_id       TEXT,
                 host_identity TEXT,
                 last_creation_seq INTEGER NOT NULL DEFAULT 0,
                 sealed        INTEGER NOT NULL DEFAULT 0 CHECK (sealed IN (0, 1)),
                 helm_owner_id TEXT,
                 helm_owner_tag TEXT,
                 helm_owner_revision TEXT,
                 helm_last_connected_at INTEGER
                     CHECK ((helm_owner_id IS NULL) = (helm_owner_tag IS NULL)
                        AND (helm_owner_id IS NULL) = (helm_owner_revision IS NULL)
                        AND (helm_owner_id IS NULL) = (helm_last_connected_at IS NULL))
             ) STRICT;
             CREATE TABLE create_reservations (
                 intent_key   TEXT PRIMARY KEY,
                 fingerprint  TEXT NOT NULL,
                 state        TEXT NOT NULL,
                 session_id   TEXT NOT NULL,
                 error_kind   TEXT,
                 error_detail TEXT,
                 created_at   INTEGER NOT NULL,
                 dedup_scope  TEXT NOT NULL DEFAULT 'permanent'
             ) STRICT;
             CREATE INDEX create_reservations_pending
                 ON create_reservations (session_id) WHERE state = 'pending';
             CREATE TABLE working_copies (
                 id                   TEXT PRIMARY KEY,
                 canonical_root       TEXT NOT NULL,
                 canonical_path       TEXT,
                 repo_owner           TEXT NOT NULL,
                 repo_name            TEXT NOT NULL,
                 original_basename    TEXT NOT NULL,
                 origin_session_id    TEXT NOT NULL,
                 root_device          INTEGER,
                 root_inode           INTEGER,
                 path_device          INTEGER,
                 path_inode           INTEGER,
                 allocation_state     TEXT NOT NULL,
                 archive_destination  TEXT,
                 preparation_snapshot TEXT,
                 created_at           INTEGER NOT NULL,
                 root_birth_ns        INTEGER,
                 path_birth_ns        INTEGER
             ) STRICT;
             CREATE TABLE working_copy_members (
                 session_id      TEXT NOT NULL,
                 working_copy_id TEXT NOT NULL,
                 PRIMARY KEY (session_id, working_copy_id)
             ) STRICT;
             CREATE TABLE session_notifications (
                 session_id  TEXT NOT NULL,
                 seq         INTEGER NOT NULL,
                 kind        TEXT NOT NULL,
                 generation  INTEGER NOT NULL,
                 recorded_at INTEGER NOT NULL,
                 text        TEXT NOT NULL,
                 resolved_at INTEGER,
                 dropped_conversation_id TEXT,
                 podman_container_ids TEXT,
                 PRIMARY KEY (session_id, seq),
                 UNIQUE (session_id, generation, kind)
             ) STRICT;
             CREATE TRIGGER session_notifications_follow_sessions
                 AFTER DELETE ON sessions
                 BEGIN DELETE FROM session_notifications WHERE session_id = OLD.id; END;
             CREATE TABLE pending_scope_cleanups (
                 session_id TEXT NOT NULL,
                 generation INTEGER NOT NULL,
                 PRIMARY KEY (session_id, generation)
             ) STRICT;
             PRAGMA user_version = 49;
             COMMIT;",
        )
        .context("creating schema")?;
        version = SCHEMA_VERSION;
    }
    if version == 1 {
        // In place, preserving every row: M2-era sessions have no
        // recorded outcome at all, and they adopt `launching` — the
        // EARLIEST state, not a flattering one. That is the conservative
        // direction the crash-ordering rule demands (see `LastOutcome`):
        // claiming `running` for a session that may well have exited
        // during the upgrade would be the record leading reality.
        // `launching` preserves the earliest durable outcome.
        // These were tmux rows; schema 42 interrupts them without probing.
        //
        // `DEFAULT 'launching'` on the added column is what backfills
        // those rows; it is repeated in the fresh-database DDL above so a
        // migrated and a freshly created database have identical schemas.
        conn.execute_batch(
            "BEGIN;
             ALTER TABLE sessions ADD COLUMN outcome_state TEXT NOT NULL DEFAULT 'launching';
             ALTER TABLE sessions ADD COLUMN exit_code     INTEGER;
             ALTER TABLE sessions ADD COLUMN annotation    TEXT;
             ALTER TABLE sessions ADD COLUMN error_detail  TEXT;
             CREATE TABLE supervisor_meta (
                 id      INTEGER PRIMARY KEY CHECK (id = 0),
                 boot_id TEXT
             ) STRICT;
             PRAGMA user_version = 2;
             COMMIT;",
        )
        .context("migrating schema from version 1 to 2")?;
        version = 2;
    }
    if version == 2 {
        // Purely additive: there is no pre-M3 data to migrate INTO this
        // table, because no build before item 6 ever accepted an intent
        // key. Sessions that already exist simply have no reservation, and
        // a create for one is impossible — a key is claimed at create time
        // or never.
        //
        // Reload's recovery worklist needs only pending claims. Keep its
        // index partial rather than indexing every live session and recent
        // refusal. Session-lifetime retention now bounds the table itself;
        // the original keep-forever policy is no longer in force.
        conn.execute_batch(
            "BEGIN;
             CREATE TABLE create_reservations (
                 intent_key   TEXT PRIMARY KEY,
                 fingerprint  TEXT NOT NULL,
                 state        TEXT NOT NULL,
                 session_id   TEXT NOT NULL,
                 tmux_name    TEXT NOT NULL,
                 error_kind   TEXT,
                 error_detail TEXT,
                 created_at   INTEGER NOT NULL
             ) STRICT;
             CREATE INDEX create_reservations_pending
                 ON create_reservations (session_id) WHERE state = 'pending';
             PRAGMA user_version = 3;
             COMMIT;",
        )
        .context("migrating schema from version 2 to 3")?;
        version = 3;
    }
    if version == 3 {
        // Purely additive, and the DEFAULTS are the whole design decision.
        // A pre-item-7 row has no recorded kind, and there is no honest way
        // to invent one: deriving it now from the stored invocation would
        // be exactly the "re-guess it later" that item 7 forbids — the
        // basename that would be recognized today is not necessarily what
        // the session was launched against, and a session that silently
        // acquired an integration would then be offered a resume it can
        // never fill (no first-input time was ever recorded for it either,
        // so capture could not run for it in any case). `generic` with no
        // template is the honest reading: this session predates the
        // snapshot, so it has nothing to resume and Restart is unavailable.
        conn.execute_batch(
            "BEGIN;
             ALTER TABLE sessions ADD COLUMN agent_kind TEXT NOT NULL DEFAULT 'generic';
             ALTER TABLE sessions ADD COLUMN resume_template       TEXT;
             ALTER TABLE sessions ADD COLUMN canonical_cwd         TEXT;
             ALTER TABLE sessions ADD COLUMN captured_conversation TEXT;
             ALTER TABLE sessions ADD COLUMN captured_record       TEXT;
             ALTER TABLE sessions ADD COLUMN capture_ambiguous     INTEGER NOT NULL DEFAULT 0;
             ALTER TABLE sessions ADD COLUMN first_input_at        INTEGER;
             PRAGMA user_version = 4;
             COMMIT;",
        )
        .context("migrating schema from version 3 to 4")?;
        version = 4;
    }
    if version == 4 {
        // The launch generation (PLAN_M3.md item 9's restart): a monotonic
        // counter, bumped once per relaunch, that every durable write about
        // a session's CURRENT run is conditioned on.
        //
        // `DEFAULT 0` backfills every existing row with the generation its
        // one and only launch has always implicitly had — a session that
        // has never been restarted is on its first launch by definition, so
        // this migration invents nothing. The counter is also what makes
        // the per-launch spec and sentinel paths distinguishable
        // (`launch::spec_path_for_launch`), which is why a pre-generation
        // row's files, named for generation 0, are exactly where this
        // build looks for them.
        conn.execute_batch(
            "BEGIN;
             ALTER TABLE sessions ADD COLUMN generation INTEGER NOT NULL DEFAULT 0;
             PRAGMA user_version = 5;
             COMMIT;",
        )
        .context("migrating schema from version 4 to 5")?;
        version = 5;
    }
    if version == 5 {
        // The cgroup SELECTION one launch made (PLAN_M3.md item 10): 1 for a
        // launch wrapped in its own transient scope, 0 for one that fell
        // back to the process-tree sweep alone.
        //
        // A boolean rather than the unit's name, deliberately. The name is a
        // pure function of the session id and generation
        // (`crate::scope::unit_name`), and this database is a trust boundary
        // like any other input — a row is whatever the last writer, a crash,
        // a downgrade, or a hand-edit left behind. A stored NAME could
        // therefore aim a `systemctl kill` at a unit belonging to some other
        // session (or to something else entirely); a stored BOOLEAN cannot
        // say anything except "this launch was scoped", and the name is
        // re-derived from the row's own identity at every use.
        //
        // 0 is the right backfill and not merely the convenient one: every
        // row predating this column was launched by a build that had no
        // scopes at all, so no unit exists for it and none ever will. Stop
        // for those sessions is sweep-only — exactly what 0 means for a row
        // this build writes too, so old and new fallback rows are
        // indistinguishable by design rather than by accident.
        conn.execute_batch(
            "BEGIN;
             ALTER TABLE sessions ADD COLUMN launch_scoped INTEGER NOT NULL DEFAULT 0;
             PRAGMA user_version = 6;
             COMMIT;",
        )
        .context("migrating schema from version 5 to 6")?;
        version = 6;
    }
    if version == 6 {
        // PLAN_M6.md item 2's host identity: R-VDHBP's promise that a
        // supervisor is "generated by its supervisor at install time" and
        // immutable thereafter. Nullable, and deliberately backfilled with
        // NOTHING (unlike `launch_scoped`'s `DEFAULT 0` above) — there is no
        // honest value to invent for a pre-existing row, only a real one to
        // MINT, and minting is `ensure_host_identity`'s job, not this
        // migration's: this step only makes room for the column. A migrated
        // database therefore opens with `host_identity` still NULL, exactly
        // like a freshly created one before its own first `ensure_host_
        // identity` call, so the two paths converge on identical behavior
        // (`migrated_and_fresh_schemas_agree`) rather than one silently
        // skipping the mint that gives every supervisor its identity.
        conn.execute_batch(
            "BEGIN;
             ALTER TABLE supervisor_meta ADD COLUMN host_identity TEXT;
             PRAGMA user_version = 7;
             COMMIT;",
        )
        .context("migrating schema from version 6 to 7")?;
        version = 7;
    }
    if version == 7 {
        // PLAN_M6_75.md item 4: the profiles catalog, its starter rows, and
        // the two columns a session uses to remember which profile it came
        // from.
        //
        // ONE step for both halves rather than two, because they are not
        // independently useful: a catalog with no session columns cannot
        // record a profile-backed create, and session columns with no
        // catalog name profiles that could not exist. Splitting them would
        // buy a database state — either half without the other — that no
        // code path in this build is written for, and every future reader
        // would have to reason about it anyway.
        //
        // The columns are NULLABLE with no default and are backfilled with
        // NOTHING, which is the honest reading rather than merely the easy
        // one: every session predating this migration was created from an
        // invocation, by a build that had no catalog at all, so there is no
        // profile it "really" came from and none to invent. NULL is exactly
        // what `farhelm_proto::SessionInfo::source_profile`'s absent case
        // already means — raw-created — so migrated rows and rows this
        // build writes for raw creates are indistinguishable by design.
        //
        // The catalog is created here only as historical migration state.
        // Version 15 drops it after the session snapshot columns have
        // survived every intermediate schema shape.
        conn.execute_batch(
            "BEGIN;
             ALTER TABLE sessions ADD COLUMN source_profile_id   TEXT;
             ALTER TABLE sessions ADD COLUMN source_profile_name TEXT;
             CREATE TABLE profiles (
                 id              TEXT PRIMARY KEY,
                 name            TEXT NOT NULL,
                 invocation      TEXT NOT NULL,
                 agent_kind      TEXT NOT NULL,
                 resume_template TEXT
             ) STRICT;
             INSERT INTO profiles
                 (id, name, invocation, agent_kind, resume_template) VALUES
                 ('starter-claude', 'claude', 'claude', 'claude', NULL),
                 ('starter-claude-yolo', 'claude-yolo',
                  'claude --dangerously-skip-permissions', 'claude',
                  '[\"claude\",\"--dangerously-skip-permissions\",\"--resume\",\"{conversation}\"]'),
                 ('starter-codex', 'codex', 'codex', 'codex', NULL),
                 ('starter-codex-yolo', 'codex-yolo', 'codex --yolo', 'codex',
                  '[\"codex\",\"--yolo\",\"resume\",\"{conversation}\"]');
             PRAGMA user_version = 8;
             COMMIT;",
        )
        .context("migrating schema from version 7 to 8")?;
        version = 8;
    }
    if version == 8 {
        // PLAN_M7.md item 2's per-reservation deduplication window. Every
        // existing row came from an interactive create, so `permanent` is
        // both the compatibility default and its actual historical policy.
        // Spawn starts writing `session_lifetime` in item 4, when the
        // authenticated creating connection exists to derive it from.
        conn.execute_batch(
            "BEGIN;
             ALTER TABLE create_reservations
                 ADD COLUMN dedup_scope TEXT NOT NULL DEFAULT 'permanent';
             PRAGMA user_version = 9;
             COMMIT;",
        )
        .context("migrating schema from version 8 to 9")?;
        version = 9;
    }
    if version == 9 {
        // A credential is recoverable launch state, not an authentication
        // digest: restart has to inject the SAME value into the replacement
        // process. The nullable add is only an intermediate shape inside
        // this transaction. Every existing row is filled before the final
        // table shape is claimed by user_version 10, and all later readers
        // refuse NULL through their ordinary String decode.
        let migration = conn
            .unchecked_transaction()
            .context("starting schema migration from version 9 to 10")?;
        migration
            .execute_batch(
                "ALTER TABLE sessions ADD COLUMN parent TEXT;
                 ALTER TABLE sessions ADD COLUMN session_token TEXT;",
            )
            .context("adding spawn columns during schema migration from version 9 to 10")?;
        {
            let ids = {
                let mut stmt = migration
                    .prepare("SELECT id FROM sessions")
                    .context("preparing migrated-session credential scan")?;
                stmt.query_map([], |row| row.get::<_, String>(0))
                    .context("querying sessions that need credentials")?
                    .collect::<Result<Vec<_>, _>>()
                    .context("decoding sessions that need credentials")?
            };
            for id in ids {
                migration
                    .execute(
                        "UPDATE sessions SET session_token = ?2 WHERE id = ?1",
                        rusqlite::params![id, mint_session_token()?],
                    )
                    .context("minting a migrated session credential")?;
            }
        }
        migration
            .pragma_update(None, "user_version", 10)
            .context("recording schema version 10")?;
        migration
            .commit()
            .context("committing schema migration from version 9 to 10")?;
        version = 10;
    }
    if version == 10 {
        // Seconds are display data, not chronology: concurrent creates can
        // share one timestamp. The explicit counter remains monotonic even
        // after the newest session is deleted, unlike a sessions-table
        // rowid whose maximum value SQLite is allowed to reuse.
        //
        // Existing rows receive the old stable ordering: `created_at`
        // ascending, then id descending, so the previous newest ordering
        // (`created_at DESC, id ASC`) maps to the greatest sequence.
        let migration = conn
            .unchecked_transaction()
            .context("starting schema migration from version 10 to 11")?;
        migration
            .execute_batch(
                "ALTER TABLE sessions ADD COLUMN creation_seq INTEGER;
                 ALTER TABLE supervisor_meta
                     ADD COLUMN last_creation_seq INTEGER NOT NULL DEFAULT 0;",
            )
            .context("adding creation-sequence storage")?;
        let ids = {
            let mut stmt = migration
                .prepare("SELECT id FROM sessions ORDER BY created_at ASC, id DESC")
                .context("preparing migrated-session sequence scan")?;
            stmt.query_map([], |row| row.get::<_, String>(0))
                .context("querying sessions that need creation sequences")?
                .collect::<Result<Vec<_>, _>>()
                .context("decoding sessions that need creation sequences")?
        };
        for (index, id) in ids.iter().enumerate() {
            let sequence = i64::try_from(index + 1).context("too many migrated sessions")?;
            migration
                .execute(
                    "UPDATE sessions SET creation_seq = ?2 WHERE id = ?1",
                    rusqlite::params![id, sequence],
                )
                .context("assigning a migrated session creation sequence")?;
        }
        let last = i64::try_from(ids.len()).context("too many migrated sessions")?;
        migration
            .execute(
                "INSERT INTO supervisor_meta (id, last_creation_seq) VALUES (0, ?1)
                 ON CONFLICT(id) DO UPDATE SET last_creation_seq = excluded.last_creation_seq",
                rusqlite::params![last],
            )
            .context("initializing the session creation counter")?;
        migration
            .pragma_update(None, "user_version", 11)
            .context("recording schema version 11")?;
        migration
            .commit()
            .context("committing schema migration from version 10 to 11")?;
        version = 11;
    }
    if version == 11 {
        conn.execute_batch(
            "BEGIN;
             ALTER TABLE sessions ADD COLUMN archived INTEGER NOT NULL DEFAULT 0;
             PRAGMA user_version = 12;
             COMMIT;",
        )
        .context("migrating schema from version 11 to 12")?;
        version = 12;
    }
    if version == 12 {
        // Backfilled from `created_at` rather than left at the column
        // default. Not because a 0 would be MISREAD — the wire contract
        // says 0 means "unknown, fall back to `created_at`", so a reader
        // handles it correctly — but because normalizing here is what
        // stops this build ever emitting that sentinel about its own
        // rows. The fallback then stays what it is meant to be: a
        // concession to senders older than the field, rather than a rule
        // every consumer must keep applying to local data forever. The
        // value chosen says exactly what a brand-new session's seed says
        // — nothing has been observed here yet — which is the truthful
        // historical answer for a row written by a build that never
        // looked. One `UPDATE` over the table: this runs once per
        // install, on a table bounded by how many sessions a person has
        // ever created.
        conn.execute_batch(
            "BEGIN;
             ALTER TABLE sessions ADD COLUMN last_activity_at INTEGER NOT NULL DEFAULT 0;
             UPDATE sessions SET last_activity_at = created_at;
             PRAGMA user_version = 13;
             COMMIT;",
        )
        .context("migrating schema from version 12 to 13")?;
        version = 13;
    }
    if version == 13 {
        // No backfill, unlike 12->13's `last_activity_at`: NULL already
        // means exactly what an un-migrated row should say (`captured_
        // conversation`, if any, came from the scan, never from a report
        // this build predates), so the column default carries every
        // existing row's correct meaning with no UPDATE needed.
        conn.execute_batch(
            "BEGIN;
             ALTER TABLE sessions ADD COLUMN conversation_source TEXT;
             PRAGMA user_version = 14;
             COMMIT;",
        )
        .context("migrating schema from version 13 to 14")?;
        version = 14;
    }
    if version == 14 {
        // Profiles moved to helm.db. Sessions retain their immutable
        // source-profile snapshots, but a supervisor must not keep a second
        // mutable catalog that could diverge from the helm's authority.
        conn.execute_batch(
            "BEGIN;
             DROP TABLE profiles;
             PRAGMA user_version = 15;
             COMMIT;",
        )
        .context("migrating schema from version 14 to 15")?;
        version = 15;
    }
    if version == 15 {
        // Old rows have no structured origin. NULL preserves that fact;
        // parsing an old raw invocation would invent metadata the user did
        // not submit and would make later lifecycle behavior depend on a
        // heuristic.
        conn.execute_batch(
            "BEGIN;
             ALTER TABLE sessions ADD COLUMN launch TEXT;
             PRAGMA user_version = 16;
             COMMIT;",
        )
        .context("migrating schema from version 15 to 16")?;
        version = 16;
    }
    if version == 16 {
        // SQLite silently promotes an overflowing INTEGER multiplication to
        // REAL. Bound the seconds-to-milliseconds conversion first so the
        // authoritative key remains an INTEGER on every upgraded row.
        conn.execute_batch(
            "BEGIN;
             ALTER TABLE sessions ADD COLUMN last_work_started_at INTEGER NOT NULL DEFAULT 0;
             UPDATE sessions SET last_work_started_at = CASE
                 WHEN (CASE WHEN last_activity_at > 0 THEN last_activity_at ELSE created_at END) > 9223372036854775 THEN 9223372036854775807
                 WHEN (CASE WHEN last_activity_at > 0 THEN last_activity_at ELSE created_at END) < -9223372036854775 THEN -9223372036854775808
                 ELSE (CASE WHEN last_activity_at > 0 THEN last_activity_at ELSE created_at END) * 1000
             END;
             PRAGMA user_version = 17;
             COMMIT;",
        )
        .context("migrating schema from version 16 to 17")?;
        version = 17;
    }
    if version == 17 {
        // The supervisor-side durable working-copy registry (the storage
        // half of Design C for owned GitHub checkouts). Both tables are
        // purely additive: no pre-18 session ever allocated a managed
        // working copy, so there is nothing to backfill and no honest
        // value to invent.
        //
        // `working_copy_members` is a membership TABLE rather than a
        // column on `sessions` because the association's lifetime is the
        // working copy's, not the session's: a session can end (its row
        // deleted) while the directory it allocated must survive teardown
        // and cleanup diagnostics, and several sessions can share one
        // working copy. The repo's no-foreign-keys convention holds —
        // inserts and removals are explicit and transactional, and the
        // callers that touch session rows use the `*_within` helpers in
        // `crate::working_copies` to keep membership and session writes
        // in ONE SQLite transaction.
        //
        // The session's separate fresh_checkout_id survives a missing or
        // corrupt registry row: recovery must refuse instead of silently
        // reclassifying the original fresh create as an Existing borrower.
        // `origin_session_id` is provenance and immutable: which session
        // first allocated the directory. Membership, by contrast, is the
        // CURRENT lifetime association and changes as sessions attach
        // and detach — that separation is the reason both exist.
        conn.execute_batch(
            "BEGIN;
             ALTER TABLE sessions ADD COLUMN fresh_checkout_id TEXT;
             CREATE TABLE working_copies (
                 id                   TEXT PRIMARY KEY,
                 canonical_root       TEXT NOT NULL,
                 canonical_path       TEXT,
                 repo_owner           TEXT NOT NULL,
                 repo_name            TEXT NOT NULL,
                 original_basename    TEXT NOT NULL,
                 origin_session_id    TEXT NOT NULL,
                 root_device          INTEGER,
                 root_inode           INTEGER,
                 path_device          INTEGER,
                 path_inode           INTEGER,
                 allocation_state     TEXT NOT NULL,
                 archive_destination  TEXT,
                 preparation_snapshot TEXT,
                 created_at           INTEGER NOT NULL
             ) STRICT;
             CREATE TABLE working_copy_members (
                 session_id      TEXT NOT NULL,
                 working_copy_id TEXT NOT NULL,
                 PRIMARY KEY (session_id, working_copy_id)
             ) STRICT;
             PRAGMA user_version = 18;
             COMMIT;",
        )
        .context("migrating schema from version 17 to 18")?;
        version = 18;
    }
    if version == 18 {
        conn.execute_batch(
            "BEGIN;
             ALTER TABLE sessions DROP COLUMN archived;
             PRAGMA user_version = 19;
             COMMIT;",
        )
        .context("migrating schema from version 18 to 19")?;
        version = 19;
    }
    if version == 19 {
        // Historical capture records do not establish foreground ownership.
        // Even a hook source only identifies the writer, not what it proved;
        // preserve those records but require fresh evidence before Codex Resume.
        conn.execute_batch(
            "BEGIN;
             ALTER TABLE sessions ADD COLUMN capture_ownership_version INTEGER NOT NULL DEFAULT 0;
             PRAGMA user_version = 20;
             COMMIT;",
        )
        .context("migrating schema from version 19 to 20")?;
        version = 20;
    }
    if version == 20 {
        // Launch provenance for the OMP ownership proof: which gated
        // reporter asset the session's current launch installed. Every
        // pre-21 row adopts NULL — launched before any binary recorded
        // this — so old launches fail closed rather than being
        // grandfathered. The column is nullable `TEXT`, repeated in the
        // fresh-database DDL above so a migrated and a freshly created
        // database have identical schemas.
        conn.execute_batch(
            "BEGIN;
             ALTER TABLE sessions ADD COLUMN omp_reporter_asset TEXT;
             PRAGMA user_version = 21;
             COMMIT;",
        )
        .context("migrating schema from version 20 to 21")?;
        version = 21;
    }
    if version == 21 {
        // The launch PROGRAM beside the asset marker: the classification
        // of the argv this generation actually started, retained so
        // admission binds the live chain to the current launch rather
        // than to the resume template (a future resume's command, not
        // this launch's). Every pre-22 row adopts NULL — launched
        // before any binary recorded this — so old launches fail
        // closed. The column is nullable `TEXT`, repeated in the
        // fresh-database DDL above so a migrated and a freshly created
        // database have identical schemas.
        conn.execute_batch(
            "BEGIN;
             ALTER TABLE sessions ADD COLUMN omp_launch_program TEXT;
             PRAGMA user_version = 22;
             COMMIT;",
        )
        .context("migrating schema from version 21 to 22")?;
        version = 22;
    }
    if version == 22 {
        // Birth times beside each working copy's `(device, inode)`, because
        // inode numbers are reused: a checkout removed and recreated at the
        // same path can carry the old pair, and matching on it alone let
        // Delete archive a folder Farhelm did not create. Every pre-23 row
        // adopts NULL, which keeps the old `(device, inode)` comparison for
        // that row (see `working_copies::same_directory`). Nullable
        // INTEGER nanoseconds, repeated in the fresh-database DDL above so a
        // migrated and a freshly created database have identical schemas.
        conn.execute_batch(
            "BEGIN;
             ALTER TABLE working_copies ADD COLUMN root_birth_ns INTEGER;
             ALTER TABLE working_copies ADD COLUMN path_birth_ns INTEGER;
             PRAGMA user_version = 23;
             COMMIT;",
        )
        .context("migrating schema from version 22 to 23")?;
        version = 23;
    }
    if version == 23 {
        // Reports own conversation identity now. These columns described the
        // removed scan, not the stored identity or its ownership proof; dropping
        // them must leave every historical Resume target intact.
        conn.execute_batch(
            "BEGIN;
             ALTER TABLE sessions DROP COLUMN captured_record;
             ALTER TABLE sessions DROP COLUMN capture_ambiguous;
             ALTER TABLE sessions DROP COLUMN first_input_at;
             PRAGMA user_version = 24;
             COMMIT;",
        )
        .context("migrating schema from version 23 to 24")?;
        version = 24;
    }
    if version == 24 {
        // Profiles are gone, built-in and stored, with no conversion
        // (R-TJR3D); a session no longer remembers which one it came from.
        conn.execute_batch(
            "BEGIN;
             ALTER TABLE sessions DROP COLUMN source_profile_id;
             ALTER TABLE sessions DROP COLUMN source_profile_name;
             PRAGMA user_version = 25;
             COMMIT;",
        )
        .context("migrating schema from version 24 to 25")?;
        version = 25;
    }
    if version == 25 {
        migrate_to_launch_kinds(conn).context("migrating schema from version 25 to 26")?;
        version = 26;
    }
    if version == 26 {
        // Session notifications (`CONTRACT/notifications-notices.md`;
        // R-X3CFR). A new table and nothing else: no
        // existing row changes. The once-per-launch rule IS the unique key,
        // so it holds across a supervisor restart with no separate latch,
        // and the trigger deletes a session's notifications with it on every
        // one of the store's several delete paths instead of trusting each
        // of them to remember. A future migration that rebuilds `sessions`
        // (create a copy, drop, rename) must recreate this trigger, which
        // SQLite drops with the table. `IF NOT EXISTS` because the store's own
        // migration tests build an older database by rewinding a fresh one,
        // which leaves tables a version added in place; a real older
        // database never has it.
        conn.execute_batch(
            "BEGIN;
             CREATE TABLE IF NOT EXISTS session_notifications (
                 session_id  TEXT NOT NULL,
                 seq         INTEGER NOT NULL,
                 kind        TEXT NOT NULL,
                 generation  INTEGER NOT NULL,
                 recorded_at INTEGER NOT NULL,
                 text        TEXT NOT NULL,
                 PRIMARY KEY (session_id, seq),
                 UNIQUE (session_id, generation, kind)
             ) STRICT;
             CREATE TRIGGER IF NOT EXISTS session_notifications_follow_sessions
                 AFTER DELETE ON sessions
                 BEGIN DELETE FROM session_notifications WHERE session_id = OLD.id; END;
             PRAGMA user_version = 27;
             COMMIT;",
        )
        .context("migrating schema from version 26 to 27")?;
        version = 27;
    }
    if version == 27 {
        // Existing warnings remain unresolved until a capture pass proves
        // Resume is available. The timestamp is storage only, not a wire clock.
        conn.execute_batch(
            "BEGIN;
             ALTER TABLE session_notifications ADD COLUMN resolved_at INTEGER;
             PRAGMA user_version = 28;
             COMMIT;",
        )
        .context("migrating schema from version 27 to 28")?;
        version = 28;
    }
    if version == 28 {
        // An older launch's hook policy is unknowable. The false default
        // preserves its unchecked behavior; only new spawns record this fact.
        conn.execute_batch(
            "BEGIN;
             ALTER TABLE sessions ADD COLUMN launch_hooked INTEGER NOT NULL DEFAULT 0;
             PRAGMA user_version = 29;
             COMMIT;",
        )
        .context("migrating schema from version 28 to 29")?;
        version = 29;
    }
    if version == 29 {
        // Old rows have no per-launch reboot proof. Defaulting false preserves
        // same-boot absence retries; the next observed reboot establishes it.
        conn.execute_batch(
            "BEGIN;
             ALTER TABLE sessions ADD COLUMN launch_boot_ended INTEGER NOT NULL DEFAULT 0;
             PRAGMA user_version = 30;
             COMMIT;",
        )
        .context("migrating schema from version 29 to 30")?;
        version = 30;
    }
    if version == 30 {
        // A conversation is not evidence of its reporting process. Old rows
        // remain unpinned until an admitted report establishes that evidence.
        conn.execute_batch(
            "BEGIN;
             ALTER TABLE sessions ADD COLUMN codex_report_pin TEXT;
             PRAGMA user_version = 31;
             COMMIT;",
        )
        .context("migrating schema from version 30 to 31")?;
        version = 31;
    }
    if version == 31 {
        // Every terminal before this version is a tmux pane, so the default
        // is the truth for existing rows rather than a guess. `ALTER TABLE`
        // can add the CHECK only as a column constraint, and the fresh DDL
        // uses the same form so both paths build the same table. A column's
        // own CHECK does not block `DROP COLUMN`, which the test fixtures
        // that rewind a current database to an older version rely on.
        conn.execute_batch(
            "BEGIN;
             ALTER TABLE sessions ADD COLUMN terminal_kind TEXT NOT NULL DEFAULT 'tmux'
                 CHECK (terminal_kind IN ('tmux', 'host'));
             PRAGMA user_version = 32;
             COMMIT;",
        )
        .context("migrating schema from version 31 to 32")?;
        version = 32;
    }
    if version == 32 {
        // Nothing to change: every table is as 32 left it. The bump itself
        // is the step, because what it fences out is a build, not a shape.
        // Builds at 32 store the terminal kind but cannot all act on a host
        // row, and from this version on a supervisor may create host
        // terminals, so a database this
        // build has opened may hold host rows. Those builds refuse anything
        // above 32, which is exactly the downgrade this must stop.
        conn.execute_batch(
            "BEGIN;
             PRAGMA user_version = 33;
             COMMIT;",
        )
        .context("migrating schema from version 32 to 33")?;
        version = 33;
    }
    if version == 33 {
        migrate_to_terminal_address(conn).context("migrating schema from version 33 to 34")?;
        version = 34;
    }
    if version == 34 {
        // Every existing supervisor is unsealed. The CHECK keeps the flag a
        // flag, which matters because nothing ever clears it: a stray value
        // would otherwise read as sealed (or not) by whichever rule a later
        // reader guessed.
        //
        // Added only when missing. No database written at 34 has the
        // column, so for every real database this is the plain step. The
        // schema tests, though, build their older databases from a current
        // one and rewind only the tables each is about, so their metadata
        // table already has it; tolerating that here keeps those fixtures
        // about their own tables instead of each learning to undo this step.
        let has_column: bool = conn
            .query_row(
                "SELECT COUNT(*) FROM pragma_table_info('supervisor_meta') WHERE name = 'sealed'",
                [],
                |row| row.get::<_, i64>(0),
            )
            .context("checking for the seal column")?
            > 0;
        let add = if has_column {
            ""
        } else {
            "ALTER TABLE supervisor_meta
                 ADD COLUMN sealed INTEGER NOT NULL DEFAULT 0 CHECK (sealed IN (0, 1));"
        };
        conn.execute_batch(&format!(
            "BEGIN;
             {add}
             PRAGMA user_version = 35;
             COMMIT;"
        ))
        .context("migrating schema from version 34 to 35")?;
        version = 35;
    }
    if version == 35 {
        // Like the seal migration, this tolerates current-schema fixtures
        // that rewind the version without rebuilding supervisor_meta.
        let has_owner_columns: bool = conn.query_row(
            "SELECT EXISTS(
                 SELECT 1 FROM pragma_table_info('supervisor_meta') WHERE name = 'helm_owner_id'
             )",
            [],
            |row| row.get(0),
        )?;
        let add = if has_owner_columns {
            ""
        } else {
            "ALTER TABLE supervisor_meta ADD COLUMN helm_owner_id TEXT;
             ALTER TABLE supervisor_meta ADD COLUMN helm_owner_tag TEXT;
             ALTER TABLE supervisor_meta ADD COLUMN helm_owner_revision TEXT;
             ALTER TABLE supervisor_meta ADD COLUMN helm_last_connected_at INTEGER
                 CHECK ((helm_owner_id IS NULL) = (helm_owner_tag IS NULL)
                    AND (helm_owner_id IS NULL) = (helm_owner_revision IS NULL)
                    AND (helm_owner_id IS NULL) = (helm_last_connected_at IS NULL));"
        };
        conn.execute_batch(&format!(
            "BEGIN;
             {add}
             PRAGMA user_version = 36;
             COMMIT;"
        ))
        .context("migrating schema from version 35 to 36")?;
        version = 36;
    }
    if version == 36 {
        // Historical fixtures can rewind the schema stamp. Real version 36 rows gain the unset result.
        let has_setup: bool = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('sessions') WHERE name = 'persistent_hook_setup')",
            [],
            |row| row.get(0),
        )?;
        let add = if has_setup {
            ""
        } else {
            "ALTER TABLE sessions ADD COLUMN persistent_hook_setup TEXT;
             ALTER TABLE sessions ADD COLUMN setup_persistent_hooks_on_create INTEGER NOT NULL DEFAULT 0;"
        };
        conn.execute_batch(&format!("BEGIN; {add} PRAGMA user_version = 37; COMMIT;"))
            .context("migrating schema from version 36 to 37")?;
        version = 37;
    }
    if version == 37 {
        // Cleanup can outlive its session row. Keep the identity here so a gone terminal host cannot
        // erase the evidence of a scope that still needs checking.
        conn.execute_batch(
            "BEGIN;
             CREATE TABLE IF NOT EXISTS pending_scope_cleanups (
                 session_id TEXT NOT NULL,
                 generation INTEGER NOT NULL,
                 PRIMARY KEY (session_id, generation)
             ) STRICT;
             PRAGMA user_version = 38;
             COMMIT;",
        )
        .context("migrating schema from version 37 to 38")?;
        version = 38;
    }
    if version == 38 {
        migrate_unclassified_agent_permissions(conn)
            .context("migrating schema from version 38 to 39")?;
        version = 39;
    }
    if version == 39 {
        // A running pre-upgrade shim cannot publish the marker. Some
        // migration fixtures rewind only the version stamp on a newer table.
        let has_marker: bool = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('sessions') WHERE name = 'handoff_marker_expected')",
            [],
            |row| row.get(0),
        )?;
        let add = if has_marker {
            ""
        } else {
            "ALTER TABLE sessions ADD COLUMN handoff_marker_expected INTEGER NOT NULL DEFAULT 0;"
        };
        conn.execute_batch(&format!("BEGIN; {add} PRAGMA user_version = 40; COMMIT;"))
            .context("migrating schema from version 39 to 40")?;
        version = 40;
    }
    if version == 40 {
        migrate_to_agent_host_kind(conn).context("migrating schema from version 40 to 41")?;
        version = 41;
    }
    if version == 41 {
        migrate_off_tmux_terminals(conn).context("migrating schema from version 41 to 42")?;
        version = 42;
    }
    if version == 42 {
        let tx = conn.unchecked_transaction()?;
        // As at step 40, some older migration fixtures rewind only the
        // version stamp. A real schema 42 never has this column.
        let present: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('sessions') WHERE name = 'direct_config_overrides')",
            [],
            |row| row.get(0),
        )?;
        if !present {
            tx.execute_batch("ALTER TABLE sessions ADD COLUMN direct_config_overrides TEXT;")
                .context("adding saved model and effort settings for Restart")?;
        }
        tx.pragma_update(None, "user_version", 43)?;
        tx.commit()
            .context("migrating schema from version 42 to 43")?;
        version = 43;
    }
    if version == 43 {
        let tx = conn.unchecked_transaction()?;
        // Same allowance as step 42's, for fixtures that rewind only the
        // version stamp. A real schema 43 never has this column.
        let present: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('sessions') WHERE name = 'failed_before_host')",
            [],
            |row| row.get(0),
        )?;
        if !present {
            // An existing row stays 0 even when it looks like a retained
            // create refusal (Error, no address): a launch whose host did
            // start could end up looking the same, and that guess is what
            // this column replaces.
            tx.execute_batch(
                "ALTER TABLE sessions ADD COLUMN failed_before_host INTEGER NOT NULL DEFAULT 0 \
                     CHECK (failed_before_host IN (0, 1));",
            )
            .context("adding the record of launches that left no host")?;
        }
        tx.pragma_update(None, "user_version", 44)?;
        tx.commit()
            .context("migrating schema from version 43 to 44")?;
        version = 44;
    }
    if version == 44 {
        let tx = conn.unchecked_transaction()?;
        // Same allowance as step 42's, for fixtures that rewind only the
        // version stamp. A real schema 44 always has this column.
        let present: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('sessions') WHERE name = 'parent')",
            [],
            |row| row.get(0),
        )?;
        if present {
            tx.execute_batch("ALTER TABLE sessions DROP COLUMN parent;")
                .context("dropping the record of which session started another")?;
        }
        tx.pragma_update(None, "user_version", 45)?;
        tx.commit()
            .context("migrating schema from version 44 to 45")?;
        version = 45;
    }
    if version == 45 {
        let tx = conn.unchecked_transaction()?;
        // Like step 42, allow fixtures that rewind only the version stamp.
        // A real schema 45 has neither column.
        let present: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('session_notifications')
                           WHERE name = 'dropped_conversation_id')",
            [],
            |row| row.get(0),
        )?;
        if !present {
            tx.execute_batch(
                "ALTER TABLE session_notifications ADD COLUMN dropped_conversation_id TEXT;
                 ALTER TABLE session_notifications ADD COLUMN podman_container_ids TEXT;",
            )
            .context("adding IDs to session notifications")?;
        }
        tx.pragma_update(None, "user_version", 46)?;
        tx.commit()
            .context("migrating schema from version 45 to 46")?;
        version = 46;
    }
    if version == 46 {
        let tx = conn.unchecked_transaction()?;
        // As at step 45, some fixtures rewind only the version stamp.
        // A real schema 46 has no reason to carry forward. Leave it NULL.
        let present: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('sessions') WHERE name = 'tracking_skip')",
            [],
            |row| row.get(0),
        )?;
        if !present {
            tx.execute_batch("ALTER TABLE sessions ADD COLUMN tracking_skip TEXT;")
                .context("adding the reason a launch skipped tracking")?;
        }
        tx.pragma_update(None, "user_version", 47)?;
        tx.commit()
            .context("migrating schema from version 46 to 47")?;
        version = 47;
    }
    if version == 47 {
        let tx = conn.unchecked_transaction()?;
        // As at step 47, a fixture can have the column already if it
        // rewound only the version stamp.
        let present: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('sessions') WHERE name = 'agent_instance')",
            [],
            |row| row.get(0),
        )?;
        if !present {
            tx.execute_batch("ALTER TABLE sessions ADD COLUMN agent_instance TEXT;")
                .context("adding the session's current agent ID")?;
        }
        tx.pragma_update(None, "user_version", 48)?;
        tx.commit()
            .context("migrating schema from version 47 to 48")?;
        version = 48;
    }
    if version == 48 {
        let tx = conn.unchecked_transaction()?;
        // As at step 48, a fixture can have the column already if it
        // rewound only the version stamp.
        let present: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('sessions') WHERE name = 'grok_at_rest')",
            [],
            |row| row.get(0),
        )?;
        if !present {
            // NULL for a running Grok means that no prompt can select yet.
            // Its next `SessionStart` starts the record.
            tx.execute_batch("ALTER TABLE sessions ADD COLUMN grok_at_rest TEXT;")
                .context("adding the Grok conversations at rest")?;
        }
        tx.pragma_update(None, "user_version", 49)?;
        tx.commit()
            .context("migrating schema from version 48 to 49")?;
        version = 49;
    }
    if version == SCHEMA_VERSION {
        return Ok(());
    }
    anyhow::bail!(
        "supervisor.db has schema version {version}, but this build only understands \
         version {SCHEMA_VERSION}; refusing to open it rather than risk misreading it"
    )
}

/// The `CHECK` on `sessions.terminal_kind` before schema 41, from 41, and
/// from 42. Every database at 40 has the first exactly once: it was created
/// by the fresh schema with it, or rebuilt with it by the step to 34. Every
/// database at 41 has the second exactly once, by the same reasoning one
/// step later.
const TERMINAL_KIND_CHECK_40: &str = "CHECK (terminal_kind IN ('tmux', 'host'))";
const TERMINAL_KIND_CHECK_41: &str = "CHECK (terminal_kind IN ('tmux', 'host', 'agent_host'))";
const TERMINAL_KIND_CHECK_42: &str = "CHECK (terminal_kind IN ('host', 'agent_host'))";

/// The `sessions` table's `CREATE TABLE` text as SQLite stores it: the
/// input [`replace_sessions_terminal_kind_check`] edits, and what the two
/// steps that call it read to tell a rewound fixture from a real database.
fn sessions_table_ddl(conn: &Connection) -> anyhow::Result<String> {
    conn.query_row(
        "SELECT sql FROM sqlite_schema WHERE type = 'table' AND name = 'sessions'",
        [],
        |row| row.get(0),
    )
    .context("reading the sessions table's definition")
}

/// Rebuild `sessions` with the `CHECK` on `terminal_kind` replaced, `from`
/// becoming `to`, keeping every row; the caller's transaction holds it
/// together with the schema stamp. Shared by the steps to 41 and 42, the
/// two that changed which kinds the column admits; nothing else uses it.
///
/// SQLite cannot alter a column's `CHECK`, so the table is rebuilt the way
/// the step to 34 rebuilt it: renamed aside (`sessions_before_<schema>`),
/// created again, every row copied, the old one dropped and the
/// notification trigger recreated. The trigger is dropped first because a
/// rename would carry it to the table aside, whose drop would then take it
/// along; the notification rows themselves are never touched. The new
/// table's DDL is the old one's own text with only the `CHECK` replaced, so
/// the columns that later steps appended with `ALTER TABLE` keep their
/// order and `SELECT *` copies each row whole.
///
/// A table that does not have `from` exactly once is refused rather than
/// guessed at: it is not one a build at the previous schema wrote. The copy
/// checks every row against `to`, so a row the narrowed `CHECK` refuses
/// fails the step instead of being dropped.
fn replace_sessions_terminal_kind_check(
    conn: &Connection,
    ddl: &str,
    from: &str,
    to: &str,
    schema: i64,
) -> anyhow::Result<()> {
    if ddl.matches(from).count() != 1 {
        anyhow::bail!(
            "the sessions table does not have the terminal kind check this step replaces; \
             refusing to rebuild a table this build did not write"
        );
    }
    let rebuilt = ddl.replacen(from, to, 1);
    let aside = format!("sessions_before_{schema}");
    conn.execute_batch(&format!(
        "DROP TRIGGER IF EXISTS session_notifications_follow_sessions;
         ALTER TABLE sessions RENAME TO {aside};
         {rebuilt};
         INSERT INTO sessions SELECT * FROM {aside};
         DROP TABLE {aside};
         CREATE TRIGGER session_notifications_follow_sessions
             AFTER DELETE ON sessions
             BEGIN DELETE FROM session_notifications WHERE session_id = OLD.id; END;"
    ))
    .context("rebuilding the sessions table")
}

/// Schema 41: let `sessions.terminal_kind` hold `'agent_host'`, by
/// rebuilding the table ([`replace_sessions_terminal_kind_check`]) in one
/// transaction with the stamp.
///
/// A table that already allows the kind, or already has schema 42's
/// narrower `CHECK` (a test fixture that rewound only the version stamp of
/// a current database), is left as it is and only the stamp moves; a table
/// with none of those `CHECK`s is refused rather than guessed at.
fn migrate_to_agent_host_kind(conn: &Connection) -> anyhow::Result<()> {
    let tx = conn.unchecked_transaction()?;
    let ddl = sessions_table_ddl(&tx)?;
    if ddl.contains(TERMINAL_KIND_CHECK_41) || ddl.contains(TERMINAL_KIND_CHECK_42) {
        tx.pragma_update(None, "user_version", 41)?;
        return tx.commit().context("committing the schema stamp");
    }
    replace_sessions_terminal_kind_check(
        &tx,
        &ddl,
        TERMINAL_KIND_CHECK_40,
        TERMINAL_KIND_CHECK_41,
        41,
    )
    .context("allowing agent hosts")?;
    tx.pragma_update(None, "user_version", 41)?;
    tx.commit().context("committing the migration")
}

/// The error a create retry replays when schema 42 settled its pending
/// reservation `Failed`, after `session <id>`. A retry under that key gets
/// this as a `Conflict`, the answer earlier releases gave a retry that took
/// over a tmux launch, rather than a second launch in a terminal host.
/// The session launcher shows it after "Not launched.", so it names what
/// the user does next in plain words (R-0GZCQ) rather than the mechanism.
const TMUX_CREATE_NOT_RETRIED: &str = " was still starting in an old tmux terminal when an \
    earlier supervisor stopped. This release no longer uses tmux, so Farhelm didn't retry it. \
    Start the session again";

/// Schema 42: no row names a tmux terminal any more.
///
/// Releases before terminal hosts ran sessions in a private tmux server,
/// and the releases that followed ended it at startup; every update now
/// starts from one of those (the upgrade floor), so a `tmux` row describes
/// a terminal no supervisor can reach. The step, one transaction with the
/// stamp and touching nothing outside the database (R-ST22X), in this
/// order:
///
/// 1. Settles every `Pending` create reservation of a `tmux` row, while its
///    address is still there to read: `Created` when the row has a
///    terminal address or a conversation report (the launch evidence
///    reconciliation reads from a row), `Failed` as a `Conflict` otherwise,
///    with [`TMUX_CREATE_NOT_RETRIED`]. Either way a retried create replays
///    instead of taking the row over, so it never starts a second agent
///    beside one an old launch may have started (R-VQ08N, R-FBJMY); left
///    pending, an unconfirmed row would read as a host row nothing
///    launched, and the retry would launch it.
/// 2. Marks a still-live `tmux` row (launching, running, stop requested)
///    [`LastOutcome::Interrupted`], in the encoding the store writes for it,
///    as the reboot conversion does: nothing can say how it ended.
/// 3. Rewrites every `tmux` row to `host` with an empty address: an old
///    pane id is never looked up, and the session keeps its history,
///    conversation and launch for a Restart or Delete.
/// 4. Rebuilds `sessions` with `CHECK (terminal_kind IN ('host',
///    'agent_host'))` ([`replace_sessions_terminal_kind_check`]).
///
/// `session_notifications` is left as it is, the `old_terminal` and
/// `old_terminal_ended` rows earlier releases wrote included: their text is
/// shown as stored, and no code reads their kind. A table that already has
/// the narrowed `CHECK` (a fixture that rewound a current database's
/// stamp) cannot hold a `tmux` row, so only the stamp moves.
fn migrate_off_tmux_terminals(conn: &Connection) -> anyhow::Result<()> {
    let tx = conn.unchecked_transaction()?;
    let ddl = sessions_table_ddl(&tx)?;
    if ddl.contains(TERMINAL_KIND_CHECK_42) {
        tx.pragma_update(None, "user_version", 42)?;
        return tx.commit().context("committing the schema stamp");
    }
    let pending: Vec<(String, String, bool)> = tx
        .prepare(
            "SELECT r.intent_key, r.session_id, \
                    s.terminal_address != '' OR s.conversation_source IS NOT NULL \
             FROM create_reservations r JOIN sessions s ON s.id = r.session_id \
             WHERE r.state = 'pending' AND s.terminal_kind = 'tmux'",
        )?
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
        .collect::<Result<_, _>>()
        .context("reading the pending reservations of tmux rows")?;
    for (intent_key, session_id, launched) in pending {
        let outcome = if launched {
            ReservationOutcome::Created
        } else {
            ReservationOutcome::Failed {
                kind: farhelm_proto::ErrorKind::Conflict,
                message: format!("session {session_id}{TMUX_CREATE_NOT_RETRIED}"),
            }
        };
        let (state, error_kind, error_detail) = outcome.columns();
        tx.execute(
            "UPDATE create_reservations SET state = ?1, error_kind = ?2, error_detail = ?3 \
             WHERE intent_key = ?4 AND state = 'pending'",
            rusqlite::params![state, error_kind, error_detail, intent_key],
        )
        .context("settling a pending reservation of a tmux row")?;
    }
    let (state, exit_code, annotation, error_detail) = LastOutcome::Interrupted.columns();
    tx.execute(
        "UPDATE sessions SET outcome_state = ?1, exit_code = ?2, annotation = ?3, \
         error_detail = ?4 \
         WHERE terminal_kind = 'tmux' \
         AND outcome_state IN ('launching', 'running', 'stop_requested')",
        rusqlite::params![state, exit_code, annotation, error_detail],
    )
    .context("interrupting the live tmux rows")?;
    tx.execute(
        "UPDATE sessions SET terminal_kind = 'host', terminal_address = '' \
         WHERE terminal_kind = 'tmux'",
        [],
    )
    .context("rewriting the tmux rows as host rows")?;
    replace_sessions_terminal_kind_check(
        &tx,
        &ddl,
        TERMINAL_KIND_CHECK_41,
        TERMINAL_KIND_CHECK_42,
        42,
    )
    .context("narrowing the terminal kinds to hosts")?;
    tx.pragma_update(None, "user_version", 42)?;
    tx.commit().context("committing the migration")
}

/// Schema 39 gives saved agent launches an explicit permission classification.
/// Replace and Restart may reuse these commands, so the migration preserves
/// every argument and changes only the missing permission and schema stamp.
fn migrate_unclassified_agent_permissions(conn: &Connection) -> anyhow::Result<()> {
    use farhelm_proto::SessionLaunch;

    let tx = conn.unchecked_transaction()?;
    let launches: Vec<(String, String)> = tx
        .prepare("SELECT id, session_launch FROM sessions WHERE session_launch IS NOT NULL")?
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<Result<_, _>>()?;
    for (id, json) in launches {
        let mut launch: SessionLaunch = serde_json::from_str(&json)
            .with_context(|| format!("session {id} has an unreadable launch"))?;
        let SessionLaunch::Agent { selection, .. } = &mut launch else {
            continue;
        };
        if selection.permissions.is_none()
            && let Some(permission) = selection.harness.stored_permission(None)
        {
            selection.permissions = Some(permission);
            tx.execute(
                "UPDATE sessions SET session_launch = ?1 WHERE id = ?2",
                rusqlite::params![serde_json::to_string(&launch)?, id],
            )?;
        }
    }
    tx.pragma_update(None, "user_version", 39)?;
    tx.commit()
        .context("committing agent permission classification")
}

/// Schema 26: every session's launch becomes one `session_launch` value
/// (`CONTRACT/session-creation.md`'s launch kinds), and the four columns it
/// replaces go.
///
/// A row created from structured choices (its `launch` column holds the
/// selection) becomes an agent launch and every other row stays legacy,
/// by [`farhelm_proto::SessionLaunch::from_pre_launch_kinds`], the rule the
/// helm's session cache shares. A row whose old columns no longer decode
/// is refused, failing the upgrade, rather than converted by a guess: the
/// load path already refused such rows, so this cannot strand one that
/// used to open. One transaction, so a crash leaves the old schema whole.
/// One pre-schema-26 session's launch columns, as stored: `id`,
/// `invocation`, `agent_kind`, `resume_template` JSON, `launch` selection
/// JSON.
type PreLaunchKindsRow = (String, String, String, Option<String>, Option<String>);

fn migrate_to_launch_kinds(conn: &Connection) -> anyhow::Result<()> {
    let tx = conn
        .unchecked_transaction()
        .context("beginning the migration")?;
    let rows: Vec<PreLaunchKindsRow> = tx
        .prepare("SELECT id, invocation, agent_kind, resume_template, launch FROM sessions")
        .context("preparing the session read")?
        .query_map([], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
        })
        .context("reading sessions")?
        .collect::<Result<_, _>>()
        .context("reading sessions")?;
    tx.execute("ALTER TABLE sessions ADD COLUMN session_launch TEXT", [])
        .context("adding the launch column")?;
    for (id, invocation, kind, template, selection) in rows {
        let agent_kind = agent_kind_from_column(&kind).with_context(|| format!("session {id}"))?;
        let resume_template =
            resume_template_from_column(template).with_context(|| format!("session {id}"))?;
        let selection: Option<farhelm_proto::LaunchSelection> = selection
            .map(|json| serde_json::from_str(&json))
            .transpose()
            .with_context(|| format!("session {id} has an invalid structured launch selection"))?;
        let launch = farhelm_proto::SessionLaunch::from_pre_launch_kinds(
            &invocation,
            agent_kind,
            resume_template,
            selection,
        );
        tx.execute(
            "UPDATE sessions SET session_launch = ?1 WHERE id = ?2",
            rusqlite::params![
                serde_json::to_string(&launch).context("serializing a migrated launch")?,
                id
            ],
        )
        .with_context(|| format!("recording session {id}'s launch"))?;
    }
    tx.execute_batch(
        "ALTER TABLE sessions DROP COLUMN invocation;
         ALTER TABLE sessions DROP COLUMN agent_kind;
         ALTER TABLE sessions DROP COLUMN resume_template;
         ALTER TABLE sessions DROP COLUMN launch;
         PRAGMA user_version = 26;",
    )
    .context("dropping the replaced launch columns")?;
    tx.commit().context("committing the migration")
}

/// Schema 34: no stored tmux session names, and a neutral terminal address
/// (see [`StoredSession::terminal_address`]).
///
/// Both tables' `tmux_name` columns are redundant: since sessions were first
/// persisted, every value written was `fh-` and the session's id
/// (the name tmux code derived from the id). The step checks that before it
/// drops anything, and refuses the upgrade naming the first row that breaks
/// it rather than derive a name that is not the one stored: a tmux row whose
/// stored name differed would then point at a tmux session it never had and
/// read as gone. Only a hand edit can produce such a row. Of the
/// reservations only pending ones are checked, because only a pending
/// reservation's name was ever read again (the reconciliation of an
/// interrupted create); a settled one's was dead data, and refusing the
/// upgrade over it would leave the machine unreachable to protect nothing.
///
/// `sessions` is rebuilt, because SQLite's `DROP COLUMN` refuses a `UNIQUE`
/// column, and the rebuild renames `pane` to `terminal_address` on the way.
/// The old table is renamed aside and copied by column name (a migrated
/// table's column order differs from a fresh one's), and the notification
/// trigger, which SQLite would otherwise carry along to the renamed table and
/// drop with it, is dropped first and recreated on the new table. The new
/// table's DDL is frozen here as it stood at 34, apart from the fresh
/// database's, so that a later change to the fresh DDL cannot change what
/// this step builds; `migrated_and_fresh_schemas_agree` holds the two equal.
/// The rebuilt `terminal_kind` has no default any more: every writer names
/// the kind, so a writer that forgot it now fails at its insert instead of
/// quietly writing a tmux row. The reservations table loses its column with
/// a plain `DROP COLUMN`. One transaction with the version bump, so a crash
/// leaves the database at 33.
fn migrate_to_terminal_address(conn: &Connection) -> anyhow::Result<()> {
    let tx = conn
        .unchecked_transaction()
        .context("beginning the migration")?;
    let stray_session: Option<(String, String)> = tx
        .query_row(
            "SELECT id, tmux_name FROM sessions WHERE tmux_name IS NOT 'fh-' || id LIMIT 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .context("checking the sessions' stored tmux names")?;
    if let Some((id, name)) = stray_session {
        anyhow::bail!(
            "session {id} has the stored tmux name {name:?} where fh-{id} was expected; refusing \
             to drop a tmux name this build would not derive"
        );
    }
    let stray_reservation: Option<(String, String, String)> = tx
        .query_row(
            "SELECT intent_key, session_id, tmux_name FROM create_reservations \
             WHERE state = 'pending' AND tmux_name IS NOT 'fh-' || session_id LIMIT 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()
        .context("checking the reservations' stored tmux names")?;
    if let Some((key, session, name)) = stray_reservation {
        anyhow::bail!(
            "create reservation {key} has the stored tmux name {name:?} where fh-{session} was \
             expected; refusing to drop a tmux name this build would not derive"
        );
    }
    tx.execute_batch(
        "DROP TRIGGER IF EXISTS session_notifications_follow_sessions;
         ALTER TABLE sessions RENAME TO sessions_before_34;
         CREATE TABLE sessions (
             id            TEXT PRIMARY KEY,
             title         TEXT NOT NULL,
             cwd           TEXT NOT NULL,
             terminal_address TEXT NOT NULL,
             created_at    INTEGER NOT NULL,
             outcome_state TEXT NOT NULL DEFAULT 'launching',
             exit_code     INTEGER,
             annotation    TEXT,
             error_detail  TEXT,
             canonical_cwd         TEXT,
             captured_conversation TEXT,
             generation            INTEGER NOT NULL DEFAULT 0,
             launch_scoped         INTEGER NOT NULL DEFAULT 0,
             parent                TEXT,
             session_token         TEXT,
             creation_seq          INTEGER,
             last_activity_at      INTEGER NOT NULL DEFAULT 0,
             conversation_source   TEXT,
             last_work_started_at  INTEGER NOT NULL DEFAULT 0,
             fresh_checkout_id     TEXT,
             capture_ownership_version INTEGER NOT NULL DEFAULT 0,
             omp_reporter_asset TEXT,
             omp_launch_program TEXT,
             session_launch     TEXT,
             launch_hooked      INTEGER NOT NULL DEFAULT 0,
             launch_boot_ended  INTEGER NOT NULL DEFAULT 0,
             codex_report_pin TEXT,
             terminal_kind TEXT NOT NULL
                 CHECK (terminal_kind IN ('tmux', 'host'))
         ) STRICT;
         INSERT INTO sessions
             (id, title, cwd, terminal_address, created_at, outcome_state, exit_code,
              annotation, error_detail, canonical_cwd, captured_conversation, generation,
              launch_scoped, parent, session_token, creation_seq, last_activity_at,
              conversation_source, last_work_started_at, fresh_checkout_id,
              capture_ownership_version, omp_reporter_asset, omp_launch_program,
              session_launch, launch_hooked, launch_boot_ended, codex_report_pin,
              terminal_kind)
         SELECT id, title, cwd, pane, created_at, outcome_state, exit_code,
              annotation, error_detail, canonical_cwd, captured_conversation, generation,
              launch_scoped, parent, session_token, creation_seq, last_activity_at,
              conversation_source, last_work_started_at, fresh_checkout_id,
              capture_ownership_version, omp_reporter_asset, omp_launch_program,
              session_launch, launch_hooked, launch_boot_ended, codex_report_pin,
              terminal_kind
         FROM sessions_before_34;
         DROP TABLE sessions_before_34;
         CREATE TRIGGER session_notifications_follow_sessions
             AFTER DELETE ON sessions
             BEGIN DELETE FROM session_notifications WHERE session_id = OLD.id; END;
         ALTER TABLE create_reservations DROP COLUMN tmux_name;
         PRAGMA user_version = 34;",
    )
    .context("rebuilding the sessions table without tmux names")?;
    tx.commit().context("committing the migration")
}

/// Seconds since the Unix epoch, for [`StoredSession::created_at`] and the
/// `create_reservations` table's refusal-retention clock. Public
/// so a `StoredSession` builder in `service` can mint the SAME value it
/// hands to `insert_session`/`restart_pending_launch`, which is what keeps
/// a freshly created `SessionInfo`'s `created_at` (PLAN_M6.md item 1)
/// consistent with the row that actually lands in SQLite rather than a
/// second, independently-timed reading. Never fails the caller over a
/// clock reading: a pre-epoch system clock — the only way `duration_since`
/// errors — degrades to `0` instead of rejecting an otherwise-successful
/// session creation.
///
/// DECISION (accepted, not built around): a pre-epoch clock's `0` is the
/// same bit pattern `SessionInfo::created_at`'s wire doc assigns "sender
/// predates the field" — a real pre-epoch host and an old sender that
/// never sent this column are indistinguishable to any reader. Accepted
/// as-is rather than given a fallible signature or a sentinel floor: a
/// pre-epoch system clock is not a configuration this system supports
/// running under at all, the worst case of the collision is one session's
/// row sorting as if it were legacy-shaped (last, in the pagination
/// order's descending-by-`created_at` walk), and total order survives
/// regardless because the `id` tiebreak never depends on `created_at`
/// being distinct.
///
/// The supervisor's one wall-clock reading in whole seconds: every row stamp,
/// and working-copy record reads it through here (the records module
/// re-exports it as `agent_kind::now_unix` for the e2e harness and the
/// fake agent).
pub fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

/// Apply one [`Settlement`] inside a transaction the caller owns; see
/// [`SessionStore::settle_reservations`] for what the two `WHERE`
/// conditions protect and why a non-matching row is a silent no-op.
///
/// Shared with `delete_session`'s rollback path, which has to settle in
/// the same transaction as the row removal it accompanies.
/// A legacy pending orphan retains its recovery policy until this boundary.
/// Once proven failed, it adopts the common refusal scope so a current
/// request's strict scope match can still prove non-acceptance. The original
/// timestamp and fingerprint remain unchanged; settlement is not a new claim.
fn settle_within(conn: &Connection, settlement: &Settlement) -> anyhow::Result<()> {
    let (state, error_kind, error_detail) = settlement.outcome.columns();
    conn.execute(
        "UPDATE create_reservations \
         SET state = ?3, error_kind = ?4, error_detail = ?5, \
             dedup_scope = CASE WHEN ?3 = 'failed' THEN 'session_lifetime' ELSE dedup_scope END \
         WHERE intent_key = ?1 AND session_id = ?2 AND state = 'pending'",
        rusqlite::params![
            settlement.intent_key,
            settlement.session_id,
            state,
            error_kind,
            error_detail
        ],
    )
    .context("settling a create reservation")?;
    Ok(())
}

/// Insert one session row through whatever transaction the caller owns.
///
/// Shared by the first-time insert and the relaunch takeover, which write
/// the SAME row shape under the same identities — keeping one statement
/// is what stops a column added for one path from being silently absent on
/// the other (a relaunch that dropped the integration snapshot would leave
/// a session that could never resume, with nothing to point at).
///
/// `row.created_at` is persisted VERBATIM rather than minted here with
/// `now_unix()` (as this function did before PLAN_M6.md item 1): the
/// caller — `Supervisor::launch_reserved` — reads `now_unix()` itself once
/// and reuses that same value for the `SessionInfo` it hands back in its
/// create reply, so the timestamp the client sees always matches the one
/// this row actually gets. Computing it twice (once here, once at the
/// call site) would let the two drift by however long launch took.
/// Values minted with a session row and needed by its first launch.
struct InsertedSession {
    session_token: String,
    creation_seq: u64,
}

/// Advance the durable supervisor-wide creation counter.
///
/// The caller owns a transaction. Keeping allocation inside that same
/// transaction means a failed insert consumes no sequence and a committed
/// row can never exist without one.
fn next_creation_seq(conn: &Connection) -> anyhow::Result<u64> {
    conn.execute(
        "INSERT INTO supervisor_meta (id, last_creation_seq) VALUES (0, 0)
         ON CONFLICT(id) DO NOTHING",
        [],
    )
    .context("ensuring the session creation counter exists")?;
    conn.execute(
        "UPDATE supervisor_meta SET last_creation_seq = last_creation_seq + 1 WHERE id = 0",
        [],
    )
    .context("advancing the session creation counter")?;
    let value: i64 = conn
        .query_row(
            "SELECT last_creation_seq FROM supervisor_meta WHERE id = 0",
            [],
            |row| row.get(0),
        )
        .context("reading the advanced session creation counter")?;
    u64::try_from(value).context("session creation counter became negative")
}

#[cfg(test)]
impl StoredSession {
    /// The command this row displays, for tests that assert on it.
    pub(crate) fn invocation(&self) -> String {
        self.launch.display_command()
    }

    /// The resume command the launch holds, for tests that assert on it.
    pub(crate) fn resume_template(&self) -> Option<Vec<String>> {
        self.launch.resume_argv().ok().flatten()
    }
}

impl StoredSession {
    /// The integration this session's launch runs under (see
    /// [`farhelm_proto::SessionLaunch::agent_kind`]).
    pub fn agent_kind(&self) -> farhelm_proto::AgentKind {
        self.launch.agent_kind()
    }
}

fn insert_session_row(
    conn: &Connection,
    row: &StoredSession,
    preserved: Option<(&str, u64)>,
) -> anyhow::Result<InsertedSession> {
    let (state, exit_code, annotation, error_detail) = row.outcome.columns();
    let (session_token, creation_seq) = match preserved {
        Some((token, sequence)) => (token.to_string(), sequence),
        None => (mint_session_token()?, next_creation_seq(conn)?),
    };
    let stored_creation_seq = i64::try_from(creation_seq).context("creation sequence overflow")?;
    conn.execute(
        "INSERT INTO sessions \
         (id, title, cwd, terminal_address, created_at, creation_seq, \
          outcome_state, exit_code, annotation, error_detail, \
          canonical_cwd, captured_conversation, \
          generation, launch_scoped, session_token, \
          last_activity_at, last_work_started_at, conversation_source, session_launch, \
          capture_ownership_version, omp_reporter_asset, omp_launch_program, launch_hooked, launch_boot_ended, \
          terminal_kind, persistent_hook_setup, setup_persistent_hooks_on_create, handoff_marker_expected, \
          failed_before_host, tracking_skip, agent_instance) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, \
                 ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27, ?28, ?29, ?30, ?31)",
        rusqlite::params![
            row.id,
            row.title,
            row.cwd,
            row.terminal_address,
            row.created_at,
            stored_creation_seq,
            state,
            exit_code,
            annotation,
            error_detail,
            row.canonical_cwd,
            row.captured_conversation,
            row.generation,
            i64::from(row.launch_scoped),
            session_token,
            row.last_activity_at,
            row.last_work_started_at,
            row.conversation_source,
            serde_json::to_string(&row.launch).context("serializing the session's launch")?,
            row.capture_ownership_version,
            row.omp_reporter_asset,
            row.omp_launch_program,
            i64::from(row.launch_hooked),
            i64::from(row.launch_boot_ended),
            row.terminal_kind.column(),
            encode_persistent_hook_setup(&row.persistent_hook_setup)?,
            row.setup_persistent_hooks_on_create,
            row.handoff_marker_expected,
            row.failed_before_host,
            row.tracking_skip.as_ref().map(serde_json::to_string).transpose()?,
            row.agent_instance,
        ],
    )
    .context("inserting session row")?;
    Ok(InsertedSession {
        session_token,
        creation_seq,
    })
}

/// What Trash can say about a session from its stored row alone. A membership
/// can outlive the row in a damaged registry, in which case only the ID is known.
#[derive(Debug)]
pub(crate) struct TrashSession {
    pub id: String,
    pub title: String,
    pub ended: bool,
}

impl TrashSession {
    /// Both queries read the saved outcome. Only an exit calls for the reminder about
    /// stopped sessions. An error or an interruption can leave the program running,
    /// and even an exit can belong to an older launch after a restore.
    pub(crate) fn from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            title: row.get::<_, Option<String>>(1)?.unwrap_or_default(),
            ended: row.get::<_, Option<String>>(2)?.as_deref() == Some("exited"),
        })
    }
}

/// Keep both spellings together so matching both counts as one blocking session.
#[derive(Debug)]
pub(crate) struct SessionPathEntry {
    pub session: TrashSession,
    pub paths: Vec<std::path::PathBuf>,
}

/// Collect every retained session's directory spellings for destructive cleanup.
/// Stopped rows matter because Restart reuses their cwd. Keep both the raw path
/// and the canonical path recorded at admission so a recovery session reached
/// through a symlink is visible. Resolving unrelated session folders here could
/// let a hung remote mount hold up all directory admissions on the host.
/// The caller holds directory admission through this read and the later mutation.
pub(crate) fn session_directory_entries(
    conn: &Connection,
) -> anyhow::Result<Vec<SessionPathEntry>> {
    let mut statement =
        conn.prepare("SELECT id, title, outcome_state, cwd, canonical_cwd FROM sessions")?;
    let rows = statement.query_map([], |row| {
        let cwd: String = row.get(3)?;
        let canonical: Option<String> = row.get(4)?;
        let mut paths = vec![cwd.into()];
        paths.extend(canonical.map(std::path::PathBuf::from));
        Ok(SessionPathEntry {
            session: TrashSession::from_row(row)?,
            paths,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// The column list every session read shares, in the order
/// [`decode_session_row`] expects. Named so the two readers cannot drift
/// apart by one column and start decoding each other's fields.
///
/// New columns are appended here; removing obsolete columns requires updating
/// every later positional read in the same change. This order need not match
/// the table: `created_at` sits near the end even though the schema places it
/// after `terminal_address`. It must match [`read_session_columns`]'s
/// positional reads, since one misplaced column shifts every later field.
const SESSION_COLUMNS: &str = "id, title, cwd, terminal_address, \
                               outcome_state, exit_code, annotation, error_detail, \
                               canonical_cwd, \
                               captured_conversation, generation, launch_scoped, created_at, \
                               creation_seq, \
                               last_activity_at, last_work_started_at, conversation_source, \
                               session_launch, \
                               capture_ownership_version, omp_reporter_asset, omp_launch_program, launch_hooked, launch_boot_ended, \
                               terminal_kind, persistent_hook_setup, setup_persistent_hooks_on_create, handoff_marker_expected, \
                               failed_before_host, tracking_skip, agent_instance";

/// The raw columns of one session row, before the fallible decoding that
/// cannot happen inside a rusqlite row mapper (whose error type is
/// rusqlite's own — see `load_all`'s two-stage comment).
///
/// The trailing members are the raw creation sequence, the raw launch JSON,
/// the raw terminal kind and the optional hook setup and tracking skip JSON.
/// Every other column is already in place on the partially built `StoredSession`.
type SessionColumns = (
    StoredSession,
    OutcomeColumns,
    i64,
    Option<String>,
    String,
    Option<String>,
    Option<String>,
);

/// Read one row's columns positionally, matching [`SESSION_COLUMNS`].
///
/// The `StoredSession` this produces carries PLACEHOLDER values for every
/// field that needs fallible decoding; [`decode_session_row`] is what
/// replaces them. Splitting the two is what keeps a corrupt outcome or a
/// malformed template refusable with its own message instead of being
/// flattened into a generic rusqlite decode failure.
fn read_session_columns(r: &rusqlite::Row<'_>) -> rusqlite::Result<SessionColumns> {
    Ok((
        StoredSession {
            id: r.get(0)?,
            agent_instance: r.get(29)?,
            title: r.get(1)?,
            cwd: r.get(2)?,
            launch: farhelm_proto::SessionLaunch::plain_command(""),
            terminal_address: r.get(3)?,
            // A placeholder like `launch` and `outcome`: the raw kind is
            // the tuple's fifth member, decoded by `decode_session_row`.
            terminal_kind: TerminalKind::Host,
            outcome: LastOutcome::Launching,
            canonical_cwd: r.get(8)?,
            captured_conversation: r.get(9)?,
            generation: r.get(10)?,
            launch_scoped: r.get::<_, i64>(11)? != 0,
            created_at: r.get(12)?,
            last_activity_at: r.get(14)?,
            last_work_started_at: r.get(15)?,
            creation_seq: 0,
            conversation_source: r.get(16)?,
            capture_ownership_version: r.get(18)?,
            omp_reporter_asset: r.get(19)?,
            omp_launch_program: r.get(20)?,
            launch_hooked: r.get::<_, i64>(21)? != 0,
            tracking_skip: None,
            handoff_marker_expected: r.get(26)?,
            persistent_hook_setup: PersistentHookSetup::default(),
            setup_persistent_hooks_on_create: r.get(25)?,
            launch_boot_ended: r.get::<_, i64>(22)? != 0,
            failed_before_host: r.get(27)?,
        },
        (r.get(4)?, r.get(5)?, r.get(6)?, r.get(7)?),
        r.get::<_, i64>(13)?,
        r.get(17)?,
        r.get(23)?,
        r.get(24)?,
        r.get(28)?,
    ))
}

/// Finish decoding a row read by [`read_session_columns`], refusing rather
/// than guessing on anything outside this build's vocabulary.
///
/// The database is a trust boundary like any other input: a row is whatever
/// the last process to write it left behind, plus whatever a crash, a
/// downgrade, or a hand-edit did to it. So the stored launch is held to the
/// rules a create enforces before anything can relaunch from it: an agent
/// launch must still pass [`farhelm_proto::SessionLaunch::validate_new`]; a
/// command retains its original stored-shape checks, with shell placement
/// checked only when saving or spawning it. An old quoted placeholder must
/// refuse that launch, not prevent the supervisor from loading its sessions.
/// A legacy launch retains the
/// checks this module has always applied to its stored fields — a resume
/// command a restart could exec, no `{cwd}` as a program, and an
/// integrated kind's resume command carrying `{conversation}` (without it a
/// session could capture an identity and then be unable to resume with it,
/// R-75ND8's exact-conversation promise silently false).
fn decode_session_row(columns: SessionColumns) -> anyhow::Result<StoredSession> {
    let (
        mut row,
        (state, exit_code, annotation, error_detail),
        creation_seq,
        launch,
        kind,
        hook_setup,
        tracking_skip,
    ) = columns;
    if let Some(reason) = tracking_skip {
        row.tracking_skip = Some(serde_json::from_str(&reason).with_context(|| {
            format!("session {} has an unreadable tracking skip reason", row.id)
        })?);
    }
    if let Some(hook_setup) = hook_setup {
        row.persistent_hook_setup = serde_json::from_str(&hook_setup)
            .with_context(|| format!("session {} has an unreadable hook setup result", row.id))?;
    }
    row.terminal_kind =
        TerminalKind::from_column(&kind).with_context(|| format!("session {}", row.id))?;
    row.creation_seq = u64::try_from(creation_seq)
        .with_context(|| format!("session {} has a negative creation sequence", row.id))?;
    row.outcome = LastOutcome::from_columns(&state, exit_code, annotation, error_detail)
        .with_context(|| format!("session {}", row.id))?;
    let Some(launch) = launch else {
        anyhow::bail!("session {} has no recorded launch", row.id);
    };
    row.launch = serde_json::from_str(&launch)
        .with_context(|| format!("session {} has an unreadable launch", row.id))?;
    match &row.launch {
        farhelm_proto::SessionLaunch::Agent { .. } => {
            if let Err(message) = row.launch.validate_new() {
                anyhow::bail!("session {}: {message}", row.id);
            }
        }
        farhelm_proto::SessionLaunch::Command(command) => {
            if let Err(message) = command.validate_stored() {
                anyhow::bail!("session {}: {message}", row.id);
            }
        }
        farhelm_proto::SessionLaunch::Legacy {
            invocation,
            agent_kind,
            resume_template,
        } => check_legacy_launch(invocation, *agent_kind, resume_template.as_deref())
            .with_context(|| format!("session {}", row.id))?,
    }
    Ok(row)
}

/// Older rows and launches that never requested setup share the empty form.
fn encode_persistent_hook_setup(setup: &PersistentHookSetup) -> anyhow::Result<Option<String>> {
    if setup.is_not_requested() {
        Ok(None)
    } else {
        Ok(Some(serde_json::to_string(setup)?))
    }
}

/// The load-time checks a legacy session's stored launch has always had
/// (see [`decode_session_row`]).
///
/// A stored invocation that does NOT split as a command line is
/// deliberately tolerated: a legacy session is never started from it again
/// (Restart runs the resume command, and Replace refuses legacy sessions),
/// so refusing it at load would make a row unreadable for no reason.
fn check_legacy_launch(
    invocation: &str,
    agent_kind: farhelm_proto::AgentKind,
    resume_template: Option<&[String]>,
) -> anyhow::Result<()> {
    if let Some(template) = resume_template
        && let Err(message) = crate::agent_kind::ensure_resume_template(template)
    {
        anyhow::bail!("{message}");
    }
    if let Ok(argv) = shell_words::split(invocation)
        && let Err(message) = crate::agent_kind::ensure_no_cwd_program("session invocation", &argv)
    {
        anyhow::bail!("{message}");
    }
    if crate::agent_kind::integration_for(agent_kind).is_some()
        && !crate::agent_kind::template_has_placeholder(resume_template)
    {
        anyhow::bail!(
            "recorded with the integrated agent kind {} but a resume template carrying no {} \
             element; that combination cannot be honored at restart",
            agent_kind_column(agent_kind),
            crate::agent_kind::CONVERSATION_PLACEHOLDER
        );
    }
    Ok(())
}

/// Whether a session's row has none of the signs that its first launch happened:
/// no terminal address, no conversation report, still its first generation, and
/// an outcome that an attempt can have without its agent ever starting.
///
/// Two transactions ask this about the row of a create left pending: a retry
/// before it launches over the attempt, and a refused retry before it removes the
/// session. A refusal that keeps the session has a condition of its own
/// (`settle_create_refusal_retaining_session`). `interrupted` is no sign because a reboot
/// gives it to rows that never launched too, and `error` because a refused create
/// writes it (R-N0C8H).
///
/// `true` doesn't prove that nothing ran (R-DS43B names the known gap). The
/// caller's probes of hosts, scopes, sentinels and launch records are
/// separate evidence.
fn shows_no_launch(
    outcome_state: &str,
    terminal_address: &str,
    conversation_source: Option<&str>,
    generation: i64,
) -> bool {
    terminal_address.is_empty()
        && matches!(outcome_state, "launching" | "interrupted" | "error")
        && conversation_source.is_none()
        && generation == 0
}

/// Read one reservation through the caller's existing connection or transaction.
///
/// Claim insertion and relaunch takeover need this read inside their atomic
/// decision. Acquiring the store connection again there would deadlock, and
/// reading independently could answer from a different claim under a reused key.
fn read_reservation(conn: &Connection, intent_key: &str) -> anyhow::Result<Option<Reservation>> {
    let row = conn
        .query_row(
            "SELECT fingerprint, state, session_id, error_kind, error_detail, dedup_scope \
             FROM create_reservations WHERE intent_key = ?1",
            rusqlite::params![intent_key],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, Option<String>>(3)?,
                    r.get::<_, Option<String>>(4)?,
                    r.get::<_, String>(5)?,
                ))
            },
        )
        .optional()
        .context("reading a create reservation")?;
    let Some((fingerprint, state, session_id, error_kind, error_detail, dedup_scope)) = row else {
        return Ok(None);
    };
    let outcome = ReservationOutcome::from_columns(&state, error_kind, error_detail)
        .with_context(|| format!("create reservation {intent_key}"))?;
    Ok(Some(Reservation {
        intent_key: intent_key.to_string(),
        fingerprint,
        session_id,
        dedup_scope: DedupScope::from_column(&dedup_scope)
            .with_context(|| format!("create reservation {intent_key}"))?,
        outcome,
    }))
}

/// Point session `id`'s row at launch `to`, if it is still at `from`: launching, with no confirmed address, and with
/// every column that describes one launch cleared (R-N0C8H, R-CMP9H). Returns how many rows changed.
///
/// Shared by the two ways a row takes a later generation, a Restart opening one
/// ([`SessionStore::begin_relaunch_named`]) and a reload finding one that already runs
/// ([`SessionStore::adopt_later_launch`]), so a new launch-scoped column cannot be cleared by one and missed by the
/// other. The report pin (`codex_report_pin`, shared by every pinned kind), the pinned Grok's conversations at rest,
/// OMP's launch provenance,
/// the hook flag and any skip reason describe one launch. A new launch must never inherit them. What each caller keeps
/// or clears beside these (conversation, launch settings, a direct agent's choices) is its own.
///
/// `kind`, when given, is the kind of host the launch runs in; `None` keeps the row's.
fn open_launch_generation(
    tx: &rusqlite::Transaction<'_>,
    id: &str,
    from: i64,
    to: i64,
    scoped: bool,
    kind: Option<&'static str>,
) -> rusqlite::Result<usize> {
    let (state, exit_code, annotation, error_detail) = LastOutcome::Launching.columns();
    tx.execute(
        "UPDATE sessions SET outcome_state = ?3, exit_code = ?4, annotation = ?5, error_detail = ?6, \
         terminal_address = '', generation = ?7, launch_scoped = ?8, \
         omp_reporter_asset = NULL, omp_launch_program = NULL, launch_hooked = 0, launch_boot_ended = 0, \
         persistent_hook_setup = NULL, tracking_skip = NULL, handoff_marker_expected = 1, codex_report_pin = NULL, \
         grok_at_rest = NULL, terminal_kind = COALESCE(?9, terminal_kind), failed_before_host = 0 \
         WHERE id = ?1 AND generation = ?2",
        rusqlite::params![
            id,
            from,
            state,
            exit_code,
            annotation,
            error_detail,
            to,
            i64::from(scoped),
            kind,
        ],
    )
}

/// Decode one durable row while the caller owns the connection lock.
///
/// Keeping decoding shared preserves the same corruption refusal for ordinary
/// reads and preparation observation. Splitting raw SQLite decoding from outcome
/// validation retains the specific diagnostic for a corrupt stored outcome.
/// Only the prepared statement is cached: every call still reads current rows,
/// including when reached through another transaction on this connection.
fn read_session(conn: &Connection, id: &str) -> anyhow::Result<Option<StoredSession>> {
    let raw = conn
        .prepare_cached(&format!(
            "SELECT {SESSION_COLUMNS} FROM sessions WHERE id = ?1"
        ))?
        .query_row([id], read_session_columns)
        .optional()
        .context("reading a session row")?;
    raw.map(decode_session_row).transpose()
}

/// Check independent fresh-create provenance against the checkout registry.
///
/// Mutation and recovery callers fail closed even if the session is absent:
/// an origin registry row alone cannot authorize another launch. Observers may
/// first establish that a current accepted session exists under the same lock.
fn read_origin_working_copy(
    conn: &Connection,
    session_id: &str,
) -> anyhow::Result<Option<crate::working_copies::WorkingCopyRow>> {
    let recorded: Option<String> = conn
        .prepare_cached("SELECT fresh_checkout_id FROM sessions WHERE id = ?1")?
        .query_row([session_id], |row| row.get(0))
        .optional()?
        .flatten();
    let origin = crate::working_copies::origin_working_copy(conn, session_id)
        .context("reading the session's original checkout")?;
    match (recorded, origin) {
        (None, None) => Ok(None),
        (Some(id), Some(origin)) if id == origin.id => Ok(Some(origin)),
        _ => anyhow::bail!(
            "the session's fresh-checkout provenance does not match its registry evidence"
        ),
    }
}

impl SessionStore {
    /// Open (or create) the database at `path`, applying the schema if it
    /// is fresh.
    ///
    /// Confidentiality of the rows this stores (an invocation may embed
    /// credentials passed on an agent's command line, exactly like the
    /// launch specs in `crate::write_durable_private_file`) rests on the state
    /// directory's 0700 mode (`ensure_private_dir`), which every caller of
    /// this function is required to have already established. The
    /// `set_permissions` call below narrows the file's own mode too, but
    /// it is a repair for whatever the ambient umask left behind, not the
    /// boundary: rusqlite creates the file itself before this function
    /// gets a chance to touch it, so a permissive umask leaves a
    /// create-then-chmod window that only the private directory actually
    /// closes.
    ///
    /// Creates the database when it does not exist and MIGRATES it when it
    /// is older than this build — but only with `may_migrate`, which the
    /// caller sets from its exclusivity over the state directory; see
    /// `apply_schema` for why upgrading another supervisor's database is a
    /// destructive act rather than a courtesy.
    /// The same exclusive authority runs the one-way reservation retention
    /// cleanup: convert legacy live keys, drop deleted-session records and
    /// expire session-free refusals. Nonexclusive opens leave those rows alone.
    /// Owning opens also attempt WAL conversion before schema work; every
    /// connection selects its sync policy from the journal mode actually in use.
    pub async fn open(path: &Path, may_migrate: bool) -> anyhow::Result<SessionStore> {
        let path = path.to_path_buf();
        let conn = tokio::task::spawn_blocking(move || -> anyhow::Result<Connection> {
            // Flags, 0600 permissions, and the busy timeout: see
            // `db::open_private`.
            let conn = crate::db::open_private(&path, "session database")?;
            crate::db::configure_durability(&conn, "session database", may_migrate)?;
            apply_schema(&conn, may_migrate)?;
            if may_migrate {
                apply_reservation_retention(&conn, now_unix())?;
                crate::db::maintain_on_owning_open(&conn, "session database");
            }
            Ok(conn)
        })
        .await
        .context("session store open task panicked")??;
        Ok(SessionStore {
            conn: crate::db::Db::new(conn, "session db"),
        })
    }

    /// Record a scope the supervisor could not confirm gone after its session row was deleted.
    /// The generation identifies the replacement launch, so recording the same obligation twice is harmless.
    pub(crate) async fn record_pending_scope_cleanup(
        &self,
        session_id: &str,
        generation: i64,
    ) -> anyhow::Result<()> {
        let session_id = session_id.to_owned();
        self.conn
            .call("recording pending scope cleanup", move |conn| {
                conn.execute(
                    "INSERT INTO pending_scope_cleanups (session_id, generation)
                     VALUES (?1, ?2) ON CONFLICT(session_id, generation) DO NOTHING",
                    rusqlite::params![session_id, generation],
                )?;
                Ok(())
            })
            .await
    }

    /// Read startup's explicit cleanup obligations. They have no foreign key to sessions because Delete
    /// has already taken those rows away.
    pub(crate) async fn pending_scope_cleanups(&self) -> anyhow::Result<Vec<(String, i64)>> {
        self.conn
            .call("listing pending scope cleanups", |conn| {
                let mut rows = conn.prepare(
                    "SELECT session_id, generation FROM pending_scope_cleanups
                     ORDER BY session_id, generation",
                )?;
                let pending = rows.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
                Ok(pending.collect::<rusqlite::Result<_>>()?)
            })
            .await
    }

    /// Retire the exact generation whose scope is settled or whose identity cannot name a scope.
    pub(crate) async fn retire_pending_scope_cleanup(
        &self,
        session_id: &str,
        generation: i64,
    ) -> anyhow::Result<()> {
        let session_id = session_id.to_owned();
        self.conn
            .call("retiring pending scope cleanup", move |conn| {
                conn.execute(
                    "DELETE FROM pending_scope_cleanups WHERE session_id = ?1 AND generation = ?2",
                    rusqlite::params![session_id, generation],
                )?;
                Ok(())
            })
            .await
    }

    /// Persist a freshly created session's metadata.
    ///
    /// As of PLAN_M3.md item 2 this runs BEFORE the terminal exists,
    /// with `outcome: LastOutcome::Launching` and an empty
    /// `terminal_address` — the
    /// inversion of M2's ordering, and the whole point of the launching
    /// state: a crash between this commit and the terminal's start must leave
    /// evidence that a launch was attempted, not silence. A failure here
    /// therefore fails the create before anything external has happened
    /// at all (see `service::Supervisor::create_session`).
    ///
    /// `reservation` claims a client-supplied intent key for this same
    /// launch (PLAN_M3.md item 6), in ONE transaction with the row above.
    /// The atomicity is why the two are not separate calls: a reservation
    /// without its launching row would send a retry hunting for the side
    /// effects of an attempt that was never even recorded, and a launching
    /// row without its reservation would let a retry launch a SECOND
    /// session for the same intent — the exact duplicate this whole
    /// mechanism exists to exclude. `None` is a create with no intent key
    /// (pre-M3 behavior, unchanged) and touches the reservation table not
    /// at all.
    ///
    /// A key already claimed is reported as [`Claimed::TakenBy`] with
    /// NOTHING committed — not as an error and not as an overwrite. The
    /// caller reaches here only after finding no reservation for the key,
    /// so a claim that loses means a racer bypassed `service`'s per-key
    /// collapse; the honest answer is then to resolve the winner's
    /// reservation, which needs the winner's row rather than a failure.
    pub async fn insert_session(
        &self,
        row: StoredSession,
        claim: Option<IntentClaim>,
    ) -> anyhow::Result<Claimed> {
        self.insert_session_with_plan(row, claim, None).await
    }

    /// [`SessionStore::insert_session`] for a FRESH GitHub-checkout create:
    /// the planned registry row and the origin-session membership are
    /// inserted in the SAME transaction as the launching row and the intent
    /// claim. Splitting them across commits would let a crash leave a
    /// launching session with no plan (the checkout destination is then
    /// unrecoverable — only the registry row knows where it was going) or
    /// a planned checkout with no session (an unowned planned row nothing
    /// will ever allocate). The plan is inserted in the `planned` state:
    /// no filesystem claim or checkout identity — the exclusive mkdir
    /// happens later, under directory admission, via
    /// `working_copies::allocate`. Without a plan, an existing-directory
    /// session joins every managed ancestor in this same transaction. Callers
    /// hold directory admission through validation and this commit so the
    /// ancestor set cannot race last-reference archival.
    pub async fn insert_session_with_plan(
        &self,
        row: StoredSession,
        claim: Option<IntentClaim>,
        plan: Option<crate::working_copies::PlannedWorkingCopy>,
    ) -> anyhow::Result<Claimed> {
        self.conn
            .call(
                "session insert task panicked",
                move |conn: &mut Connection| -> anyhow::Result<Claimed> {
                    let tx = conn
                        .transaction()
                        .context("beginning the session insert transaction")?;
                    if let Some(claim) = &claim {
                        // The claim goes FIRST so a lost race costs nothing: the
                        // session row is only written once the key is provably
                        // ours. `DO NOTHING` (rather than a bare insert) is what
                        // turns "someone else has it" into an answer instead of a
                        // constraint error there would be no way to inspect.
                        let (state, error_kind, error_detail) =
                            ReservationOutcome::Pending.columns();
                        let claimed = tx
                            .execute(
                                "INSERT INTO create_reservations \
                         (intent_key, fingerprint, state, session_id, \
                          error_kind, error_detail, created_at, dedup_scope) \
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8) \
                         ON CONFLICT(intent_key) DO NOTHING",
                                rusqlite::params![
                                    claim.intent_key,
                                    claim.fingerprint,
                                    state,
                                    row.id,
                                    error_kind,
                                    error_detail,
                                    now_unix(),
                                    claim.dedup_scope.column(),
                                ],
                            )
                            .context("claiming the create reservation")?;
                        if claimed == 0 {
                            let winner = read_reservation(&tx, &claim.intent_key)?.ok_or_else(|| {
                        anyhow::anyhow!(
                            "intent key {} refused the claim but has no reservation row",
                            claim.intent_key
                        )
                    })?;
                            // Rolled back, not committed: no session row, no claim.
                            return Ok(Claimed::TakenBy(Box::new(winner)));
                        }
                    }
                    let inserted = insert_session_row(&tx, &row, None)?;
                    if let Some(plan) = &plan {
                        crate::working_copies::record_planned(&tx, plan).context(
                            "recording the planned working-copy row with the launching session",
                        )?;
                        tx.execute(
                            "UPDATE sessions SET fresh_checkout_id = ?2 WHERE id = ?1",
                            rusqlite::params![row.id, plan.id],
                        )
                        .context("recording independent fresh-create provenance")?;
                        // Origin-session membership, committed with the plan. It
                        // duplicates `allocate`'s own origin insert (which no-ops
                        // on conflict) so that a crash BETWEEN the plan and the
                        // allocation still leaves the ownership link in place —
                        // the ambiguous-Planned recovery reads it.
                        crate::working_copies::add_member(&tx, &row.id, &plan.id)
                            .context("recording the origin-session membership")?;
                    } else if let Some(cwd) = row.canonical_cwd.as_deref() {
                        // A crash must not expose the session without the reference
                        // that prevents last-member deletion from archiving its cwd.
                        crate::working_copies::attach_existing_ancestors(&tx, &row.id, cwd)
                            .context("recording managed ancestors with the session")?;
                    }
                    tx.commit().context("committing the session insert")?;
                    Ok(Claimed::Ours {
                        session_token: inserted.session_token,
                        creation_seq: inserted.creation_seq,
                    })
                },
            )
            .await
    }

    /// [`working_copies::allocate`] through the store's connection: the
    /// exclusive mkdir, identity capture, and origin membership commit as
    /// one step on the connection every other session write serializes
    /// through. Only the create path calls this, under directory
    /// admission.
    pub async fn allocate_working_copy(
        &self,
        working_copy_id: &str,
        expected_root_identity: Option<crate::working_copies::DirectoryIdentity>,
        fault: Option<crate::working_copies::AllocationFault>,
    ) -> std::result::Result<
        crate::working_copies::AcceptedDirectory,
        crate::working_copies::AllocationFailure,
    > {
        let conn = self.conn.clone();
        let working_copy_id = working_copy_id.to_string();
        tokio::task::spawn_blocking(
            move || -> std::result::Result<
                crate::working_copies::AcceptedDirectory,
                crate::working_copies::AllocationFailure,
            > {
                let conn = conn.lock();
                crate::working_copies::allocate_with_fault(
                    &conn,
                    &working_copy_id,
                    expected_root_identity,
                    fault.as_ref(),
                )
            },
        )
        .await
        .map_err(|error| {
            crate::working_copies::AllocationFailure::Uncertain(
                anyhow::Error::new(error).context("working-copy allocation task panicked"),
            )
        })?
    }

    /// Original allocation provenance, independent of lifetime membership.
    /// A borrower has no origin record even when its cwd is a managed
    /// checkout. Recovery must never treat that membership as a fresh plan.
    pub async fn origin_working_copy(
        &self,
        session_id: &str,
    ) -> anyhow::Result<Option<crate::working_copies::WorkingCopyRow>> {
        let session_id = session_id.to_string();
        self.conn
            .call("working-copy origin read task panicked", move |conn| {
                read_origin_working_copy(conn, &session_id)
            })
            .await
    }

    /// Preparation provenance for a still-current accepted terminal.
    ///
    /// Periodic and startup observation can race Delete. Read the session
    /// and its origin under one connection lock: Delete may retain an origin
    /// registry row for borrowers after removing the session, which the strict
    /// mutation reader correctly treats as a mismatch. An observer instead has
    /// nothing to classify once the session is gone. Stale generations and rows
    /// without an accepted terminal also supply no preparation evidence; genuine
    /// provenance damage on a current accepted row remains an error.
    pub(crate) async fn preparation_origin(
        &self,
        session_id: &str,
        generation: i64,
    ) -> anyhow::Result<Option<crate::working_copies::WorkingCopyRow>> {
        let session_id = session_id.to_string();
        self.conn
            .call("preparation origin read task panicked", move |conn| {
                let Some(row) = read_session(conn, &session_id)? else {
                    return Ok(None);
                };
                if row.generation != generation || row.terminal_address.is_empty() {
                    return Ok(None);
                }
                read_origin_working_copy(conn, &session_id)
            })
            .await
    }

    /// Claim the only initial preparation publication before touching its
    /// file. A crash after this commit may refuse recovery, but can never
    /// authorize a second clone because its earlier state file disappeared.
    /// Returns false when an earlier attempt already crossed this boundary.
    pub async fn claim_preparation_publication(&self, id: &str) -> anyhow::Result<bool> {
        let id = id.to_string();
        self.conn
            .call(
                "preparation publication claim task panicked",
                move |conn: &mut Connection| -> anyhow::Result<bool> {
                    let row = crate::working_copies::get_working_copy(conn, &id)?
                        .context("missing checkout registry evidence")?;
                    let mut snapshot: crate::working_copies::PreparationSnapshot =
                        serde_json::from_str(
                            row.preparation_snapshot
                                .as_deref()
                                .context("missing checkout preparation snapshot")?,
                        )
                        .context("invalid checkout preparation snapshot")?;
                    if snapshot.publication_started {
                        return Ok(false);
                    }
                    snapshot.publication_started = true;
                    let updated = conn.execute(
                        "UPDATE working_copies SET preparation_snapshot = ?2 WHERE id = ?1",
                        rusqlite::params![id, serde_json::to_string(&snapshot)?],
                    )?;
                    anyhow::ensure!(
                        updated == 1,
                        "checkout vanished before preparation publication"
                    );
                    Ok(true)
                },
            )
            .await
    }

    /// First lifetime membership in stable creation order. This does not
    /// identify an origin; use `origin_working_copy` for fresh recovery and
    /// `member_working_copies_all` for lifetime or archive decisions.
    pub async fn member_working_copy(
        &self,
        session_id: &str,
    ) -> anyhow::Result<Option<crate::working_copies::WorkingCopyRow>> {
        let conn = self.conn.clone();
        let session_id = session_id.to_string();
        tokio::task::spawn_blocking(
            move || -> anyhow::Result<Option<crate::working_copies::WorkingCopyRow>> {
                let conn = conn.lock();
                let mut rows = crate::working_copies::member_working_copies(&conn, &session_id)
                    .context("reading the session's working-copy membership")?;
                Ok(if rows.is_empty() {
                    None
                } else {
                    Some(rows.remove(0))
                })
            },
        )
        .await
        .context("working-copy membership read task panicked")?
    }

    /// Project checkout provenance and current membership from one database
    /// snapshot onto wire replies. Entry caches cannot own these fields:
    /// allocating a managed ancestor can attach an already-existing session.
    ///
    /// Only the origin receives `github_repo`. A borrower receives association
    /// metadata without acquiring fresh-create intent. Where memberships nest,
    /// the innermost allocated checkout is the singular display association;
    /// lifetime decisions still enumerate every membership. An unresolved plan
    /// has no canonical allocated path and therefore no display association.
    pub async fn project_checkout_metadata(
        &self,
        mut sessions: Vec<farhelm_proto::SessionInfo>,
    ) -> anyhow::Result<Vec<farhelm_proto::SessionInfo>> {
        self.conn
            .call(
                "checkout reply projection task panicked",
                move |conn: &mut Connection| -> anyhow::Result<_> {
                    let tx = conn.transaction()?;
                    for session in &mut sessions {
                        let origin = crate::working_copies::origin_working_copy(&tx, &session.id)?;
                        session.github_repo = origin.map(|row| farhelm_proto::GithubRepo {
                            owner: row.repo_owner,
                            name: row.repo_name,
                        });
                        session.working_copy =
                            crate::working_copies::member_working_copies(&tx, &session.id)?
                                .into_iter()
                                .filter_map(|row| {
                                    row.canonical_path.map(|canonical_path| {
                                        farhelm_proto::WorkingCopyInfo {
                                            id: row.id,
                                            repo: farhelm_proto::GithubRepo {
                                                owner: row.repo_owner,
                                                name: row.repo_name,
                                            },
                                            canonical_path,
                                            origin_session_id: row.origin_session_id,
                                        }
                                    })
                                })
                                .max_by(|a, b| {
                                    std::path::Path::new(&a.canonical_path)
                                        .components()
                                        .count()
                                        .cmp(
                                            &std::path::Path::new(&b.canonical_path)
                                                .components()
                                                .count(),
                                        )
                                        .then_with(|| a.id.cmp(&b.id))
                                });
                    }
                    tx.commit()?;
                    Ok(sessions)
                },
            )
            .await
    }

    /// Atomically undo a fresh create that positively failed before mkdir.
    ///
    /// The plan, its origin membership, session row, and keyed refusal are
    /// one decision: splitting them could leave an uncounted session or a
    /// reservation replaying an outcome that no longer has matching
    /// evidence. A failed transaction leaves every original row intact for
    /// explicit inspection instead of deleting a subset.
    pub async fn rollback_pre_mkdir_create(
        &self,
        session_id: &str,
        working_copy_id: &str,
        settlement: Option<Settlement>,
        fault: Option<PreMkdirRollbackFault>,
    ) -> anyhow::Result<()> {
        let session_id = session_id.to_string();
        let working_copy_id = working_copy_id.to_string();
        self.conn
            .call(
                "pre-mkdir create rollback task panicked",
                move |conn: &mut Connection| -> anyhow::Result<()> {
                    let tx = conn
                        .transaction()
                        .context("beginning the pre-mkdir create rollback transaction")?;
                    crate::working_copies::remove_member(&tx, &session_id, &working_copy_id)
                        .context("removing the refused plan's origin membership")?;
                    if let Some(fault) = fault {
                        fault(PreMkdirRollbackStage::AfterMemberRemoval)?;
                    }
                    crate::working_copies::delete_planned(&tx, &working_copy_id)
                        .context("deleting the refused create's planned checkout row")?;
                    tx.execute(
                        "DELETE FROM sessions WHERE id = ?1",
                        rusqlite::params![session_id],
                    )
                    .context("deleting the pre-mkdir refused session row")?;
                    if let Some(settlement) = &settlement {
                        settle_within(&tx, settlement)?;
                    }
                    tx.commit()
                        .context("committing the pre-mkdir create rollback transaction")?;
                    Ok(())
                },
            )
            .await
    }

    /// Every registry row this session is a member of — the delete path's
    /// membership enumeration (Design E: the teardown decides per row
    /// whether this session is the checkout's last reference). Unlike
    /// [`SessionStore::member_working_copy`] this returns ALL memberships,
    /// which ancestor attachment (working_copies::attach_existing_ancestors)
    /// makes plural.
    pub async fn member_working_copies_all(
        &self,
        session_id: &str,
    ) -> anyhow::Result<Vec<crate::working_copies::WorkingCopyRow>> {
        let conn = self.conn.clone();
        let session_id = session_id.to_string();
        tokio::task::spawn_blocking(
            move || -> anyhow::Result<Vec<crate::working_copies::WorkingCopyRow>> {
                let conn = conn.lock();
                crate::working_copies::member_working_copies(&conn, &session_id)
                    .context("reading the session's working-copy memberships")
            },
        )
        .await
        .context("working-copy membership read task panicked")?
    }

    /// Every registry row, any state. Startup reconciliation filters for
    /// `archive_pending`; delete-time archival filters for the
    /// corrupt-evidence overlap check. Read-only.
    pub async fn working_copy_rows(
        &self,
    ) -> anyhow::Result<Vec<crate::working_copies::WorkingCopyRow>> {
        let conn = self.conn.clone();
        tokio::task::spawn_blocking(
            move || -> anyhow::Result<Vec<crate::working_copies::WorkingCopyRow>> {
                let conn = conn.lock();
                crate::working_copies::all_working_copies(&conn)
                    .context("reading the working-copy registry")
            },
        )
        .await
        .context("working-copy registry read task panicked")?
    }

    /// [`working_copies::archive_move`] through the store's connection:
    /// the delete path's last-reference move (journal, rename, fsync).
    pub async fn archive_move_working_copy(
        &self,
        working_copy_id: &str,
        parent_sync: Option<crate::working_copies::ArchiveParentSync>,
    ) -> anyhow::Result<crate::working_copies::ArchiveOutcome> {
        let conn = self.conn.clone();
        let working_copy_id = working_copy_id.to_string();
        tokio::task::spawn_blocking(
            move || -> anyhow::Result<crate::working_copies::ArchiveOutcome> {
                let conn = conn.lock();
                crate::working_copies::archive_move_with_parent_sync(
                    &conn,
                    &working_copy_id,
                    parent_sync.as_ref(),
                )
                .context("archiving the checkout directory")
            },
        )
        .await
        .context("archive-move task panicked")?
    }

    /// [`working_copies::reconcile_archive`] through the store's
    /// connection: startup recovery and the delete retry's resolution of a
    /// row left `archive_pending` by a crash.
    pub async fn reconcile_working_copy_archive(
        &self,
        working_copy_id: &str,
        parent_sync: Option<crate::working_copies::ArchiveParentSync>,
    ) -> anyhow::Result<crate::working_copies::ReconcileOutcome> {
        let conn = self.conn.clone();
        let working_copy_id = working_copy_id.to_string();
        tokio::task::spawn_blocking(
            move || -> anyhow::Result<crate::working_copies::ReconcileOutcome> {
                let conn = conn.lock();
                crate::working_copies::reconcile_archive_with_parent_sync(
                    &conn,
                    &working_copy_id,
                    parent_sync.as_ref(),
                )
                .context("reconciling the pending archive")
            },
        )
        .await
        .context("archive-reconcile task panicked")?
    }

    /// [`working_copies::attach_existing_ancestors`] through the store's
    /// connection: the create path's membership attachment for a session
    /// accepted into (or under) an active managed checkout. MUST be called
    /// under directory admission (Design C's `working_copy_operations`) —
    /// that is what makes the ancestor read and the inserts one decision
    /// rather than a race with a concurrent last-reference archive.
    pub async fn attach_working_copy_ancestors(
        &self,
        session_id: &str,
        canonical_cwd: &str,
    ) -> anyhow::Result<usize> {
        let session_id = session_id.to_string();
        let canonical_cwd = canonical_cwd.to_string();
        self.conn
            .call(
                "ancestor-attachment task panicked",
                move |conn: &mut Connection| -> anyhow::Result<usize> {
                    crate::working_copies::attach_existing_ancestors(
                        conn,
                        &session_id,
                        &canonical_cwd,
                    )
                    .context("attaching the create to its managed ancestor checkouts")
                },
            )
            .await
    }

    /// [`working_copies::member_count`] through the store's connection:
    /// the delete path's last-reference check, counted from ACTUAL
    /// membership rows (never a counter column).
    pub async fn working_copy_member_count(&self, working_copy_id: &str) -> anyhow::Result<i64> {
        let working_copy_id = working_copy_id.to_string();
        self.conn
            .call(
                "member-count task panicked",
                move |conn: &mut Connection| -> anyhow::Result<i64> {
                    crate::working_copies::member_count(conn, &working_copy_id)
                        .context("counting the checkout's membership rows")
                },
            )
            .await
    }

    /// The delete path's FINAL transaction (Design E step 5), one commit
    /// for: this session's create-reservation settlement, the session row
    /// itself, every membership the session held, and the retirement of
    /// any membership's registry row left with zero members AND a settled
    /// archive outcome. Per-row settlement:
    ///
    /// - `archive_pending` → [`working_copies::retire`] (the rename
    ///   committed and is durable; the journal may die).
    /// - `planned` → [`working_copies::delete_planned`] (the ambiguous
    ///   unresolved plan an explicit Delete retires without touching the
    ///   unknown directory).
    /// - `allocated` → [`working_copies::retire_missing`], which re-proves
    ///   the source absent before deleting. A zero-member `allocated` row
    ///   that still HAS its directory can only be reached by a caller that
    ///   skipped the archival decision, so `retire_missing`'s own
    ///   identity re-check fails the transaction closed rather than
    ///   dropping live ownership evidence.
    ///
    /// Any row error rolls the WHOLE transaction back: the session row is
    /// retained (partial deletion is the accepted contract) and a retry
    /// re-decides everything.
    ///
    /// ## Reservation lifetime
    ///
    /// Every reservation for this session is removed in the same transaction,
    /// including pending and legacy permanent claims. A failed transaction
    /// keeps both the session and its key; a committed Delete permits a fresh
    /// create under the same key with a new identity. Create rollback uses
    /// [`SessionStore::delete_session`] instead: its proven failure retains
    /// a refusal for one day rather than acting as an explicit user Delete.
    ///
    /// `released` names checkouts the caller already decided to give up
    /// unarchived; their records are deleted without any filesystem proof.
    ///
    /// Returns the checkout IDs whose last membership and ownership record
    /// were settled by this commit. After process teardown, the caller may
    /// remove their private preparation files; a failed transaction returns
    /// no cleanup authority, including for confirmed-missing directories.
    /// It also returns the confirmed-missing checkouts whose absence no
    /// longer held at commit time, which were released instead and need a
    /// notice of their own.
    pub async fn delete_session_archiving_memberships(
        &self,
        id: &str,
        released: &[String],
        discard: &[String],
    ) -> anyhow::Result<DeleteSettlement> {
        let id = id.to_string();
        let released = released.to_vec();
        let discard = discard.to_vec();
        self.conn
            .call(
                "session delete task panicked",
                move |conn: &mut Connection| -> anyhow::Result<DeleteSettlement> {
                    let tx = conn
                        .transaction()
                        .context("beginning the session delete transaction")?;
                    settle_create_reservations_for_delete(&tx, &id)?;
                    let membership_ids: Vec<String> = {
                        let mut stmt = tx
                    .prepare(
                        "SELECT working_copy_id FROM working_copy_members WHERE session_id = ?1",
                    )
                    .context("listing the deleted session's memberships")?;
                        stmt.query_map(rusqlite::params![id], |row| row.get(0))
                            .context("reading the deleted session's memberships")?
                            .collect::<std::result::Result<Vec<_>, _>>()
                            .context("reading the deleted session's memberships")?
                    };
                    let mut retired = Vec::new();
                    let mut late_released = Vec::new();
                    for working_copy_id in membership_ids {
                        crate::working_copies::remove_member(&tx, &id, &working_copy_id)
                            .context("removing the deleted session's membership")?;
                        if crate::working_copies::member_count(&tx, &working_copy_id)
                            .context("counting the checkout's remaining members")?
                            == 0
                        {
                            let state = crate::working_copies::get_working_copy(
                                &tx,
                                &working_copy_id,
                            )
                            .context("reading the zero-member registry row")?
                            .ok_or_else(|| {
                                anyhow::anyhow!(
                                    "membership {working_copy_id} names a missing registry row"
                                )
                            })?;
                            // Delete could not archive this checkout safely and gives it up instead
                            // (R-0H21T: archiving never blocks Delete).
                            if released.contains(&working_copy_id) {
                                crate::working_copies::release_unarchived(&tx, &working_copy_id)
                                    .context("releasing the unarchived checkout's record")?;
                                retired.push(working_copy_id);
                                continue;
                            }
                            match state.allocation_state {
                                crate::working_copies::AllocationState::ArchivePending => {
                                    crate::working_copies::retire(&tx, &working_copy_id)
                                        .context("retiring the archived checkout's record")?;
                                    // A discarded checkout (an environment
                                    // Delete keeping its environment) is
                                    // journaled for removal in this same
                                    // transaction, never left an archive.
                                    if discard.contains(&working_copy_id) {
                                        crate::checkout_trash::journal_removal(
                                            &tx,
                                            &working_copy_id,
                                        )
                                        .context("journaling the discarded checkout's removal")?;
                                    }
                                }
                                crate::working_copies::AllocationState::Planned => {
                                    crate::working_copies::delete_planned(&tx, &working_copy_id)
                                        .context("retiring the unresolved plan's record")?;
                                }
                                crate::working_copies::AllocationState::Allocated => {
                                    match crate::working_copies::retire_missing(
                                        &tx,
                                        &working_copy_id,
                                    ) {
                                        Ok(()) => {}
                                        // The filesystem changed since the
                                        // teardown saw the source missing (a
                                        // folder reappeared, the root went
                                        // away, a stat failed). That is still
                                        // an archive outcome, which never
                                        // blocks Delete: give the record up
                                        // and tell the caller, rather than
                                        // rolling the whole Delete back.
                                        Err(
                                            error @ (crate::working_copies::WorkingCopyError::IdentityMismatch {
                                                ..
                                            }
                                            | crate::working_copies::WorkingCopyError::Io(_)),
                                        ) => {
                                            crate::working_copies::release_unarchived(
                                                &tx,
                                                &working_copy_id,
                                            )
                                            .context("releasing the unarchived checkout's record")?;
                                            late_released.push(LateRelease {
                                                path: state.canonical_path.clone().unwrap_or_else(
                                                    || state.canonical_root.clone(),
                                                ),
                                                reason: format!(
                                                    "its folder changed while the session was \
                                                     being deleted: {error:#}"
                                                ),
                                            });
                                        }
                                        Err(error) => {
                                            return Err(anyhow::Error::from(error).context(
                                                "retiring the confirmed-missing checkout's record",
                                            ));
                                        }
                                    }
                                }
                                crate::working_copies::AllocationState::Retired => {}
                            }
                            retired.push(working_copy_id);
                        }
                    }
                    tx.execute("DELETE FROM sessions WHERE id = ?1", rusqlite::params![id])
                        .context("deleting session row")?;
                    tx.commit().context("committing the session delete")?;
                    Ok(DeleteSettlement {
                        retired,
                        late_released,
                    })
                },
            )
            .await
    }

    /// Record a fresh create's ACCEPTED directory on its launching row:
    /// the exclusive mkdir won, so the session's working directory moves
    /// from the planned candidate to the allocated, identity-captured
    /// path. Gated on `outcome_state = 'launching'` so it can only ever
    /// advance a row that is still mid-create — a settled, deleted, or
    /// already-confirmed row is refused (zero rows updated) rather than
    /// silently rewritten.
    pub async fn accept_working_directory(
        &self,
        session_id: &str,
        cwd: &str,
        canonical_cwd: &str,
    ) -> anyhow::Result<()> {
        let session_id = session_id.to_string();
        let cwd = cwd.to_string();
        let canonical_cwd = canonical_cwd.to_string();
        self.conn
            .call(
                "accept-working-directory task panicked",
                move |conn: &mut Connection| -> anyhow::Result<()> {
                    let updated = conn
                        .execute(
                            "UPDATE sessions SET cwd = ?2, canonical_cwd = ?3 \
                     WHERE id = ?1 AND outcome_state = 'launching'",
                            rusqlite::params![session_id, cwd, canonical_cwd],
                        )
                        .context("recording the accepted working directory")?;
                    if updated == 0 {
                        anyhow::bail!(
                            "session {session_id} is not launching; its accepted working directory \
                     cannot be recorded"
                        );
                    }
                    Ok(())
                },
            )
            .await
    }

    /// The R1.2 retained-create-refusal settlement: ONE transaction that
    /// (a) turns the launching row into a VISIBLE Error row (retained, not
    /// deleted — the user's handle for inspecting and deleting the checkout,
    /// or for retrying a process cleanup that could not be confirmed),
    /// (b) leaves the working-copy registry rows and memberships exactly
    /// as they are (this session may be the last ownership record of an
    /// allocated checkout), and (c) settles the pending intent as `Failed`
    /// with the same refusal, so a retry replays the error instead of
    /// relaunching. Used for failures AFTER an allocation (spec write, host
    /// start, confirmation), for the ambiguous-Planned refusal on
    /// recovery, and, with or without a checkout, for a failed host start or
    /// confirmation whose process cleanup could not be confirmed. Never for
    /// a launch whose host may still be running (those stay `Launching` and
    /// pending).
    ///
    /// The row update is gated on `outcome_state IN ('launching',
    /// 'interrupted')` and on generation 0, and must affect exactly one row: a
    /// row that has already moved on is not ours to fail. The generation is
    /// what tells the create's own launch from a Restart's. A Restart that
    /// could not confirm its result leaves the row launching as well, and its
    /// agent may run, so marking that row as failed with no host left would
    /// let Delete end the agent without a warning (R-N0C8H). Then this
    /// changes nothing and fails, and the caller must leave the session and
    /// the pending create as they are. The session row is left with
    /// an empty terminal address, which the launch-evidence predicates read as
    /// NOT-launch-evidence for Error rows (see `reserved_launch_evidence`):
    /// a separately written Error must never imply Created.
    /// No launch was confirmed. Clear the hook diagnostics so a later supervisor
    /// neither expects a report nor attributes a missing report to this attempt.
    /// This is the only writer that sets [`StoredSession::failed_before_host`],
    /// so a caller must know that the launch left no host: it never started
    /// one, or it confirmed that the one it started has ended.
    /// Returns the exact row committed by this transaction so the caller can
    /// publish its live Delete handle without another fallible database read.
    pub async fn settle_create_refusal_retaining_session(
        &self,
        session_id: &str,
        refusal_detail: &str,
        settlement: Option<Settlement>,
        fault: Option<RetainedRefusalFault>,
    ) -> anyhow::Result<StoredSession> {
        let session_id = session_id.to_string();
        let refusal_detail = refusal_detail.to_string();
        self.conn
            .call(
                "retained-create-refusal task panicked",
                move |conn: &mut Connection| -> anyhow::Result<StoredSession> {
                    let tx = conn
                        .transaction()
                        .context("beginning the retained-create-refusal transaction")?;
                    let updated = tx
                        .execute(
                            "UPDATE sessions SET outcome_state = 'error', error_detail = ?2, launch_hooked = 0, \
                         persistent_hook_setup = NULL, tracking_skip = NULL, failed_before_host = 1 \
                     WHERE id = ?1 AND generation = 0 AND outcome_state IN ('launching', 'interrupted')",
                            rusqlite::params![session_id, refusal_detail],
                        )
                        .context("retaining the refused create's session row as a visible error")?;
                    if updated == 0 {
                        anyhow::bail!(
                            "session {session_id} is not an un-launched launching row; refusing to \
                     turn it into a retained error"
                        );
                    }
                    if let Some(fault) = fault {
                        fault()?;
                    }
                    if let Some(settlement) = &settlement {
                        settle_within(&tx, settlement)?;
                    }
                    // Read through the transaction before committing. The caller
                    // needs the exact row this decision made visible, while a later
                    // independent read could fail and leave that durable row absent
                    // from this supervisor's live session map.
                    let raw = tx
                        .query_row(
                            &format!("SELECT {SESSION_COLUMNS} FROM sessions WHERE id = ?1"),
                            rusqlite::params![session_id],
                            read_session_columns,
                        )
                        .context("reading the retained-create-refusal session snapshot")?;
                    let row = decode_session_row(raw).context(
                        "decoding the committed retained-create-refusal session snapshot",
                    )?;
                    tx.commit()
                        .context("committing the retained-create-refusal transaction")?;
                    Ok(row)
                },
            )
            .await
    }

    /// Record an intent that failed BEFORE it ever had a session row —
    /// a create refused by validation (PLAN_M3.md item 6's replay contract
    /// has no validation exception: acceptance 7's "a failed create
    /// replays its original error" covers a bad working directory exactly
    /// like a failed launch).
    ///
    /// The reserved session id is still stored, even though nothing was
    /// ever launched under it, because the column describes the intent's
    /// assigned identity rather than a session that exists — and a `Failed`
    /// row is never reconciled against it.
    ///
    /// A key claimed concurrently wins: `DO NOTHING` leaves the existing
    /// row alone, and the caller finds it on its next lookup. Recording a
    /// failure over someone else's live claim would be strictly worse than
    /// letting this one attempt's error go unrecorded.
    /// Every scope records the original fingerprint and detail unchanged.
    /// Admission and writable open expire session-free failures after one day;
    /// recording or replaying one never extends its original `created_at`.
    pub async fn record_failed_intent(
        &self,
        claim: IntentClaim,
        session_id: &str,
        kind: farhelm_proto::ErrorKind,
        message: &str,
    ) -> anyhow::Result<()> {
        // A refusal has no session to bound its lifetime. The shared age
        // prune retains it for one day, including a spawn's refusal, so
        // repairing a directory does not silently change an immediate retry.
        let session_id = session_id.to_string();
        let message = message.to_string();
        self.conn
            .call(
                "failed-intent record task panicked",
                move |conn: &mut Connection| -> anyhow::Result<()> {
                    let outcome = ReservationOutcome::Failed { kind, message };
                    let (state, error_kind, error_detail) = outcome.columns();
                    conn.execute(
                        "INSERT INTO create_reservations \
                 (intent_key, fingerprint, state, session_id, \
                  error_kind, error_detail, created_at, dedup_scope) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8) \
                 ON CONFLICT(intent_key) DO NOTHING",
                        rusqlite::params![
                            claim.intent_key,
                            claim.fingerprint,
                            state,
                            session_id,
                            error_kind,
                            error_detail,
                            now_unix(),
                            claim.dedup_scope.column(),
                        ],
                    )
                    .context("recording a refused create against its intent key")?;
                    Ok(())
                },
            )
            .await
    }

    /// Take over a pending reservation for a RELAUNCH, atomically
    /// re-checking the decision the caller made against evidence it
    /// gathered a moment ago (PLAN_M3.md item 6).
    ///
    /// The caller decides to relaunch by observing that nothing was ever
    /// launched under the reserved identities. Between that observation and
    /// this call, two things can have changed, and both must lose: a
    /// concurrent DELETE can have removed the reservation (relaunching
    /// then would resurrect a session the user threw away), and the
    /// reserved row can have moved past `Launching` (evidence appeared, so
    /// the honest answer is a replay). Both conditions are re-tested INSIDE
    /// this transaction, which is what makes the takeover a real state
    /// transition rather than a check followed by a hopeful write.
    ///
    /// On [`RetryClaim::Acquired`] the previous launching row — which by
    /// the conditions above described nothing — is replaced by `row`, under
    /// the same id the reservation already carries. `row`'s
    /// OWN `created_at` is discarded in favor of the row it replaces: see
    /// [`StoredSession::created_at`]'s docs for why the crashed attempt's
    /// timestamp already durable a moment ago must survive the takeover
    /// rather than being re-minted, and the returned [`RetryClaim::Acquired`]
    /// carries that preserved value back to the caller for its reply.
    ///
    /// The same applies to `title`, and there it protects a USER action
    /// rather than an ordering property: a rename committed between the two
    /// attempts would otherwise be undone by this reinsert. It is handed
    /// back on `Acquired` for the same reason `created_at` is — the caller's
    /// reply and its replacement in-memory entry are built from a snapshot
    /// resolved before the race, so preserving the rename in SQLite alone
    /// would leave every list this process serves showing the old label
    /// until the next reload. A row a restart moved past generation zero is
    /// never taken over: it returns `Launched`, so the retry replays it.
    /// Neither is a row whose terminal kind differs from `row`'s, because the
    /// evidence that it never launched was gathered for its own kind only.
    /// Fresh-checkout provenance also survives independently
    /// of registry membership: deleting it here would let a later damaged
    /// registry silently change this session's recovery and Restart contract.
    pub async fn restart_pending_launch(
        &self,
        row: StoredSession,
        intent_key: &str,
    ) -> anyhow::Result<RetryClaim> {
        let intent_key = intent_key.to_string();
        self.conn
            .call(
                "relaunch takeover task panicked",
                move |conn: &mut Connection| -> anyhow::Result<RetryClaim> {
                    let tx = conn
                        .transaction()
                        .context("beginning the relaunch takeover transaction")?;
                    let reservation = read_reservation(&tx, &intent_key)?.ok_or_else(|| {
                        anyhow::anyhow!(
                            "create reservation {intent_key} vanished before its relaunch"
                        )
                    })?;
                    if reservation.outcome != ReservationOutcome::Pending
                        || reservation.session_id != row.id
                    {
                        return Ok(RetryClaim::Resolved(Box::new(reservation)));
                    }
                    let current: Option<LaunchTakeoverColumns> = tx
                        .query_row(
                            "SELECT outcome_state, terminal_address, created_at, title, session_token, \
                     creation_seq, last_activity_at, generation, conversation_source, \
                     terminal_kind FROM sessions \
                     WHERE id = ?1",
                            rusqlite::params![row.id],
                            |r| {
                                Ok((
                                    r.get(0)?,
                                    r.get(1)?,
                                    r.get(2)?,
                                    r.get(3)?,
                                    r.get(4)?,
                                    r.get(5)?,
                                    r.get(6)?,
                                    r.get(7)?,
                                    r.get(8)?,
                                    r.get(9)?,
                                ))
                            },
                        )
                        .optional()
                        .context("reading the reserved session's current state")?;
                    // Row-shape launch evidence, rechecked inside this
                    // transaction because this is where it becomes a TRANSITION
                    // rather than a reading. Even after the caller's checks
                    // (R-FHJE0), we must refuse to take over a row whose
                    // outcome is anything but `launching`, `interrupted`, or
                    // `error` (so `running`, `stop_requested`, or `exited` with no
                    // address and no report). `interrupted` is exempt because the
                    // reboot conversion blankets it over never-launched rows too,
                    // so it proves nothing on its own; `error` for the reason in
                    // the next paragraph. Stricter is the safe direction: anything
                    // showing evidence refuses the takeover, so the caller
                    // replays instead of starting a second agent. Loosening this
                    // to match the service check would need its own reason, not
                    // just symmetry.
                    //
                    // R1.2's retained-create-refusal rows are the one exception:
                    // an `error` outcome with an EMPTY address (and no conversation
                    // report) is a refusal the refusal transaction wrote over a
                    // launch that left no host (R-N0C8H) — it is NOT launch
                    // evidence, and a retry whose durability was unresolved may
                    // still take the launch over. Anything the shim actually ran
                    // leaves an address, a sentinel, a scope, or a conversation report
                    // behind, and those all still refuse the takeover below.
                    //
                    // A non-NULL `conversation_source` is evidence of the same
                    // kind, arriving by a different road: only the launch hook
                    // writes it, and that hook runs INSIDE the agent process this
                    // reservation started. A report is therefore proof the launch
                    // happened even when the address column has not been written yet
                    // — the agent reached the point of announcing its conversation
                    // before anything recorded where it lives. Rechecking it here,
                    // in the transaction, is what covers the report landing between
                    // the caller's evidence probe and this takeover; a takeover
                    // that ignored it would start a second agent against a session
                    // that already has a live one.
                    //
                    // `created_at` and `generation` ride along in the same read as
                    // a matched pair with `outcome_state`/`terminal_address`:
                    // whichever row this transaction is about to act on (refuse, or
                    // replace) is also the row whose timestamp and launch fence the
                    // caller must honor. Reading them from one committed snapshot
                    // rules out a second query disagreeing about which row it saw.
                    //
                    // The terminal kind is a condition too. The evidence above,
                    // and the caller's probes, only show that the crashed attempt
                    // left nothing in the kind of terminal it was started in. A
                    // retry in the other kind would rewrite the row to that kind,
                    // and an agent the crashed attempt did start (a host the
                    // caller's probes of the other kind cannot see, say) would then belong to a
                    // session row that no longer describes it, which no orphan or
                    // superseded-host cleanup reclaims. So a kind mismatch replays
                    // instead, the same conservative direction as every other
                    // refusal here.
                    let (
                        preserved_created_at,
                        preserved_title,
                        preserved_token,
                        preserved_sequence,
                        preserved_last_activity_at,
                        preserved_generation,
                    ) = match current {
                        Some((
                            state,
                            address,
                            created_at,
                            title,
                            token,
                            sequence,
                            last_activity_at,
                            generation,
                            conversation_source,
                            terminal_kind,
                        )) => {
                            // A Restart since the crashed attempt (generation past
                            // zero) owns the row now; replay it rather than take it
                            // over. The refused-retry rollback asks the same question
                            // of the row, without the terminal kind.
                            if !shows_no_launch(
                                &state,
                                &address,
                                conversation_source.as_deref(),
                                generation,
                            ) || terminal_kind != row.terminal_kind.column()
                            {
                                return Ok(RetryClaim::Launched);
                            }
                            (
                                created_at,
                                title,
                                Some(token),
                                Some(
                                    u64::try_from(sequence)
                                        .context("negative creation sequence")?,
                                ),
                                last_activity_at,
                                generation,
                            )
                        }
                        // Contradicts `SessionStore::insert_session`'s own
                        // invariant — a Pending reservation's row is committed in
                        // the SAME transaction as the reservation itself, so one
                        // can never durably exist without the other. Handled
                        // rather than asserted for the same reason the relaunch
                        // takeover as a whole re-checks its conditions instead of
                        // trusting the caller's evidence: "cannot happen" is a
                        // poor thing to stake a duplicate agent on, and here that
                        // would extend to a lost timestamp too. Falls back to the
                        // caller's own freshly minted `row.created_at` — the
                        // least-wrong answer when the row this takeover was
                        // supposed to preserve cannot be found at all. (The
                        // original `current.is_some_and(..)` check this replaces
                        // took the same "nothing found, proceed anyway" branch for
                        // `None`, so this preserves that behavior rather than
                        // introducing a new refusal path.)
                        None => (
                            row.created_at,
                            row.title.clone(),
                            None,
                            None,
                            row.last_activity_at,
                            row.generation,
                        ),
                    };
                    // Provenance belongs to the original create, not this launch
                    // generation. Preserve it even when its registry is damaged.
                    let preserved_checkout: Option<String> = tx
                        .query_row(
                            "SELECT fresh_checkout_id FROM sessions WHERE id = ?1",
                            [&row.id],
                            |row| row.get(0),
                        )
                        .optional()?
                        .flatten();
                    tx.execute(
                        "DELETE FROM sessions WHERE id = ?1",
                        rusqlite::params![row.id],
                    )
                    .context("clearing the interrupted attempt's launching row")?;
                    // The title comes from the ROW being replaced, not from the
                    // caller's snapshot, and for a sharper reason than `created_at`
                    // above: `title` is the one field a USER can change after
                    // creation (`set_session_title`), and this takeover is a
                    // delete-and-reinsert. A rename that landed between the crashed
                    // attempt and this retry would otherwise be silently undone —
                    // the user's rename accepted, acknowledged, and then reverted
                    // by a relaunch that had no idea it happened. Taking it from
                    // the same committed snapshot the other two conditions are
                    // read from is what makes that atomic rather than a second
                    // read racing the first.
                    // This retry reuses the generation but will make its own
                    // hook decision. A replay above keeps the original row.
                    let mut row = StoredSession {
                        conversation_source: None,
                        capture_ownership_version: 0,
                        omp_reporter_asset: None,
                        omp_launch_program: None,
                        launch_hooked: false,
                        tracking_skip: None,
                        launch_boot_ended: false,
                        failed_before_host: false,
                        created_at: preserved_created_at,
                        // Carried for `created_at`'s reason and with the same
                        // reach: the replaced row provably never launched (an
                        // empty address is what let the takeover happen at all), so
                        // this is its seed value — but reading it rather than
                        // re-deriving it keeps the two columns preserved by one
                        // rule instead of by a coincidence a later change could
                        // break.
                        last_activity_at: preserved_last_activity_at,
                        last_work_started_at: 0,
                        creation_seq: 0,
                        title: preserved_title,
                        // Always zero here: a restarted row returned `Launched`
                        // above. Kept from the row rather than re-derived.
                        generation: preserved_generation,
                        ..row
                    };
                    let inserted = insert_session_row(
                        &tx,
                        &row,
                        preserved_token.as_deref().zip(preserved_sequence),
                    )
                    .context("re-inserting the launching row for a relaunch")?;
                    tx.execute(
                        "UPDATE sessions SET fresh_checkout_id = ?2 WHERE id = ?1",
                        rusqlite::params![row.id, preserved_checkout],
                    )
                    .context("preserving fresh-create provenance during takeover")?;
                    if let Some(cwd) = row.canonical_cwd.as_deref() {
                        crate::working_copies::attach_existing_ancestors(&tx, &row.id, cwd)
                            .context("preserving managed ancestors during launch takeover")?;
                    }
                    tx.commit().context("committing the relaunch takeover")?;
                    // Insertion assigns the ordering key independently of the input
                    // placeholder. Retention must mirror that committed value too.
                    row.creation_seq = inserted.creation_seq;
                    let snapshot = row.clone();
                    let preserved_title = std::mem::take(&mut row.title);
                    Ok(RetryClaim::Acquired {
                        snapshot: Box::new(snapshot),
                        created_at: preserved_created_at,
                        creation_seq: inserted.creation_seq,
                        title: preserved_title,
                        session_token: inserted.session_token,
                        generation: preserved_generation,
                    })
                },
            )
            .await
    }

    /// Open a NEW launch generation on an existing session (PLAN_M3.md item
    /// 9's restart), committed BEFORE the relaunch touches anything
    /// external — and only if the session still looks the way the caller
    /// validated it.
    ///
    /// This is the one write in this module that deliberately moves a
    /// TERMINAL outcome backwards, which is why it is a method of its own
    /// rather than a [`Transition`]: `Transition::apply` arbitrates
    /// OBSERVATIONS, and no observation may ever reopen an `Exited`,
    /// `Interrupted`, or `Error` row (see its docs). A restart is not an
    /// observation — it is a user-authorized new run of the same session,
    /// and the previous run's outcome stops describing anything the moment
    /// it begins.
    ///
    /// ## The offer condition
    ///
    /// `basis` is what the caller's offer validation was decided against:
    /// the captured identity and its ownership provenance. These can change
    /// as report evidence arrives; a template replacement belongs to a relaunch
    /// instead. The claim is CONDITIONAL
    /// on that evidence still holding, which makes "validate the offer, then relaunch"
    /// atomic rather than merely sequential: a report that replaces or
    /// withdraws the identity in between turns this into
    /// [`RelaunchDecision::OfferChanged`] (a newer selection time for the
    /// same Grok conversation doesn't) and the caller refuses with a
    /// conflict, instead of resuming a conversation other than the one the
    /// user was shown.
    ///
    /// ## What the new generation clears, and why each
    ///
    /// - `generation` itself increments, monotonically. Every durable write
    ///   about the current run carries it (see [`StoredSession::generation`]),
    ///   so this single increment is what invalidates every in-flight
    ///   observation of the run being replaced.
    /// - the outcome becomes `Launching`, the same pre-side-effect
    ///   generation a create commits, so a crash straddling the relaunch
    ///   can never leave the PREVIOUS run's outcome standing over a session
    ///   that has since been relaunched (item 2's ordering rule);
    /// - the stop annotation goes with it, because it describes how the
    ///   previous run ended (item 4). The prior outcome is RETURNED rather
    ///   than merely dropped, so a relaunch that fails before touching
    ///   anything external can put it back verbatim
    ///   ([`SessionStore::abort_relaunch`]) — item 4's "only a SUCCESSFUL
    ///   restart clears it" is enforced by that pair, not by this call
    ///   alone;
    /// - the exit code and the error detail go for the same reason;
    /// - the terminal address is emptied, because the relaunch has not
    ///   confirmed one yet. `terminal_kind` is KEPT: this spelling relaunches in the kind
    ///   the row already records. [`Self::begin_relaunch_named`] can write
    ///   another, for a Restart whose new launch runs in the other kind of
    ///   host; the prior kind is returned in [`PriorRun`] either
    ///   way, and an abort restores it with the address, so the address it
    ///   puts back is read as it was written ([`StoredSession::terminal_kind`]).
    /// - boot-finality proof clears because a new shim can write. A definitive
    ///   abort restores that proof with the prior external run's facts.
    /// - Codex's process pin clears: it authorizes one launch's reports, not
    ///   the conversation Resume carries forward. An abort does not restore it.
    /// - the captured identity, its ownership and its source are KEPT: every
    ///   restart resumes, and preserves the exact identity it will enter,
    ///   whether historical or reported.
    /// - `omp_reporter_asset` and `omp_launch_program` clear, even though
    ///   the conversation is kept. They describe the
    ///   LAUNCH (which argv started, which reporter it installed), not the
    ///   conversation being resumed, so preserving them would lend the
    ///   previous run's capture authority to this one. The pre-spawn
    ///   provenance write republishes the new generation's pair; if that
    ///   write fails, the columns stay unknown and admission fails closed
    ///   instead of reading stale authority.
    /// - `launch_scoped` is recorded anew from `scope_available`, because the
    ///   selection belongs to a launch and not to a session (PLAN_M3.md item
    ///   10): a session an earlier release started without a scope gets one
    ///   at its Restart, and Stop has to know to look for it.
    ///
    /// The stored launch is untouched here. Restart with replaces it through
    /// [`Self::begin_relaunch_named`], in this same transaction; the kind
    /// and cwd remain fixed either way.
    pub async fn begin_relaunch(
        &self,
        id: &str,
        basis: OfferBasis,
        scope_available: bool,
    ) -> anyhow::Result<RelaunchDecision> {
        self.begin_relaunch_named(id, basis, scope_available, false, None, None, None)
            .await
    }

    /// Open a generation and optionally withdraw a capture it will no longer describe.
    ///
    /// A named restart may never report its destination, for example when the target Goose conversation has no
    /// saved Farhelm reporter. Clearing in this transaction keeps the prior conversation out of reload.
    /// Its old columns are carried for definitive-abort restoration.
    ///
    /// `kind`, when given, is the kind of terminal the new launch starts in,
    /// written in the same transaction as the generation (`None` keeps the
    /// row's). A Restart passes its new launch's kind here rather than at its confirmation, for
    /// the reason a create writes its kind with its launching row: from the
    /// moment the generation is open a host may start for it, and a
    /// supervisor that dies before the confirmation must look for that
    /// launch where it ran, by its host's tag. The previous kind rides in
    /// [`PriorRun`] for an abort to restore.
    ///
    /// `replacement_launch`, when given, is Restart with's edited launch,
    /// stored as the session's launch in this same transaction. It has to be
    /// in the row before the new generation's program can run: report
    /// admission reads the launch's conversation-reporting setting from the
    /// row, and a startup report from the new program judged under the
    /// previous launch's setting would be admitted or refused wrongly. The
    /// overwritten launch rides in [`PriorRun`], so a definitive abort
    /// restores it; any other outcome keeps the replacement, because its
    /// program has started or may have. Even submitting the same launch
    /// clears the direct agent's choices, subject to that same abort rule.
    /// A plain Restart carries the choices into a fresh host, so only
    /// their reply position starts over.
    ///
    /// The caller lists launch artifacts while settling the previous hosts.
    /// Their highest number is a floor even if settlement removed the files.
    #[allow(clippy::too_many_arguments)]
    pub async fn begin_relaunch_named(
        &self,
        id: &str,
        basis: OfferBasis,
        scope_available: bool,
        clear_capture: bool,
        kind: Option<TerminalKind>,
        replacement_launch: Option<&farhelm_proto::SessionLaunch>,
        min_generation_floor: Option<i64>,
    ) -> anyhow::Result<RelaunchDecision> {
        let launch = replacement_launch
            .map(serde_json::to_string)
            .transpose()
            .context("serializing the restart-with launch")?;
        self.claim_relaunch(
            id,
            Relaunch::Restart {
                basis,
                clear_capture,
                kind,
                launch,
            },
            scope_available,
            min_generation_floor,
        )
        .await
    }

    /// Commit the new agent and the old conversation's notification before
    /// starting a host. Even a crash at that boundary must leave the two
    /// together. The floor includes artifacts retired during settlement.
    ///
    /// Undo can withdraw notifications and reuse their numbers. Pair this
    /// claim with the publication check in R-2Q321 so a client's read mark
    /// can't hide an unrelated warning.
    pub(crate) async fn begin_replacement(
        &self,
        id: &str,
        replacement: Replacement,
        scope_available: bool,
        min_generation_floor: Option<i64>,
    ) -> anyhow::Result<RelaunchDecision> {
        self.claim_relaunch(
            id,
            Relaunch::Replace(Box::new(replacement)),
            scope_available,
            min_generation_floor,
        )
        .await
    }

    /// The generation fence, prior run and per-launch resets are common
    /// to both claims. Only Restart can carry a conversation or model
    /// choices into the newly opened launch.
    async fn claim_relaunch(
        &self,
        id: &str,
        relaunch: Relaunch,
        scope_available: bool,
        min_generation_floor: Option<i64>,
    ) -> anyhow::Result<RelaunchDecision> {
        let id = id.to_string();
        self.conn
            .call(
                "relaunch generation task panicked",
                move |conn: &mut Connection| -> anyhow::Result<RelaunchDecision> {
                    let tx = conn
                        .transaction()
                        .context("beginning the relaunch generation transaction")?;
                    let current: Option<RelaunchBasisColumns> = tx
                        .query_row(
                            "SELECT outcome_state, exit_code, annotation, error_detail, \
                     terminal_address, generation, captured_conversation, launch_scoped, \
                     capture_ownership_version, launch_boot_ended, terminal_kind, persistent_hook_setup, launch_hooked, \
                     handoff_marker_expected, direct_config_overrides, failed_before_host, tracking_skip, agent_instance \
                     FROM sessions WHERE id = ?1",
                            rusqlite::params![id],
                            |r| {
                                Ok((
                                    (r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?),
                                    r.get(4)?,
                                    r.get(5)?,
                                    r.get(6)?,
                                    r.get(7)?,
                                    r.get(8)?,
                                    r.get(9)?,
                                    r.get(10)?,
                                    r.get(11)?,
                                    r.get(12)?,
                                    r.get(13)?,
                                    r.get(14)?,
                                    r.get(15)?,
                                    r.get(16)?,
                                    r.get(17)?,
                                ))
                            },
                        )
                        .optional()
                        .context(match &relaunch {
                            Relaunch::Restart { .. } => "reading the session a restart is about to relaunch",
                            Relaunch::Replace(_) => "reading the session whose agent is being replaced",
                        })?;
                    let Some((
                        (state, exit_code, annotation, error_detail),
                        terminal_address,
                        generation,
                        captured_conversation,
                        scoped,
                        capture_ownership_version,
                        launch_boot_ended,
                        prior_kind,
                        persistent_hook_setup,
                        launch_hooked,
                        handoff_marker_expected,
                        direct_config_overrides,
                        failed_before_host,
                        tracking_skip,
                        agent_instance,
                    )) = current
                    else {
                        return Ok(RelaunchDecision::Gone);
                    };
                    let (kind, clear_capture, replacement_launch, replacement) = match relaunch {
                        Relaunch::Restart { basis, clear_capture, kind, launch } => {
                            if !crate::agent_kind::same_restart_target(
                                basis.captured_conversation.as_deref(),
                                captured_conversation.as_deref(),
                            ) || capture_ownership_version != basis.capture_ownership_version
                            {
                                return Ok(RelaunchDecision::OfferChanged);
                            }
                            (kind, clear_capture, launch, None)
                        }
                        Relaunch::Replace(new) => {
                            if generation != new.expected_generation || agent_instance != new.expected_agent_instance {
                                return Ok(RelaunchDecision::OfferChanged);
                            }
                            let launch = serde_json::to_string(&new.launch).context("serializing the new agent's launch")?;
                            (Some(new.kind), true, Some(launch), Some(new))
                        }
                    };
                    let replaced_agent = if let Some(new) = &replacement {
                        Some(PriorAgent::prepare(&tx, &id, agent_instance.clone(), new)?)
                    } else {
                        None
                    };
                    let prior = PriorRun {
                        replaced_agent,
                        direct_config_overrides,
                        failed_before_host,
                        tracking_skip,
                        cleared_capture: if clear_capture {
                            let source: Option<String> = tx.query_row("SELECT conversation_source FROM sessions WHERE id = ?1", [&id], |r| r.get(0))?;
                            Some((captured_conversation.clone(), source, capture_ownership_version))
                        } else { None },
                        outcome: LastOutcome::from_columns(
                            &state,
                            exit_code,
                            annotation,
                            error_detail,
                        )
                        .with_context(|| format!("session {id}"))?,
                        terminal_address,
                        scoped: scoped != 0,
                        launch_boot_ended: launch_boot_ended != 0,
                        persistent_hook_setup,
                        launch_hooked: launch_hooked != 0,
                        handoff_marker_expected: handoff_marker_expected != 0,
                        terminal_kind: TerminalKind::from_column(&prior_kind)
                            .with_context(|| format!("session {id}"))?,
                        replaced_launch: if replacement_launch.is_some() {
                            Some(
                                tx.query_row(
                                    "SELECT session_launch FROM sessions WHERE id = ?1",
                                    [&id],
                                    |r| r.get(0),
                                )
                                .context(if replacement.is_some() {
                                    "reading the previous agent's launch"
                                } else {
                                    "reading the launch a restart-with replaces"
                                })?,
                            )
                        } else {
                            None
                        },
                    };
                    let opened_from = generation;
                    let generation = opened_from.max(min_generation_floor.unwrap_or(opened_from))
                        .checked_add(1)
                        .context("no higher launch number is available for this session")?;
                    if replacement.is_some() {
                        // Reserve room for the undo before opening the launch.
                        generation.checked_add(1).context("no launch number left for undo")?;
                    }
                    open_launch_generation(
                        &tx,
                        &id,
                        opened_from,
                        generation,
                        scope_available,
                        kind.map(TerminalKind::column),
                    )
                    .context(if replacement.is_some() {
                        "opening a launch generation for the new agent"
                    } else {
                        "opening a new launch generation for a restart"
                    })?;
                    if clear_capture {
                        tx.execute("UPDATE sessions SET captured_conversation = NULL, conversation_source = NULL, capture_ownership_version = 0 WHERE id = ?1", [&id])?;
                    }
                    let direct_config_overrides = if let Some(launch) = &replacement_launch {
                        tx.execute(
                            "UPDATE sessions SET session_launch = ?2, direct_config_overrides = NULL WHERE id = ?1",
                            rusqlite::params![id, launch],
                        )
                        .context(if replacement.is_some() {
                            "storing the new agent's launch with its generation"
                        } else {
                            "storing the restart-with launch with its generation"
                        })?;
                        None
                    } else if let Some(json) = &prior.direct_config_overrides {
                        // Fail plain Restart on unreadable choices. Falling
                        // back to launch settings could silently switch models.
                        let mut choices: DirectConfigOverrides = serde_json::from_str(json)
                            .context("reading the saved model and effort")?;
                        // A fresh host's output starts over at byte zero.
                        // Its first reply must be able to replace this pair.
                        choices.accepted_at = 0;
                        tx.execute(
                            "UPDATE sessions SET direct_config_overrides = ?2 WHERE id = ?1",
                            rusqlite::params![id, serde_json::to_string(&choices)?],
                        ).context("keeping the saved model and effort for the restarted session")?;
                        Some(choices)
                    } else {
                        None
                    };
                    let agent_instance = match replacement {
                        Some(new) => Some(new.install(&tx, &id, generation)?),
                        None => agent_instance,
                    };
                    tx.commit().context("committing the launch generation")?;
                    Ok(RelaunchDecision::Claimed(RelaunchClaim {
                        generation,
                        agent_instance,
                        prior: Box::new(prior),
                        direct_config_overrides,
                        scoped: scope_available,
                    }))
                },
            )
            .await
    }

    /// Record a later launch found during reload. If the row has moved or disappeared, return None.
    ///
    /// Only a database that went backwards has such a launch: an older `supervisor.db` put back from a backup
    /// describes the session as it was before a Restart whose agent still runs (R-PJ6RK, R-HQJ57). The row is
    /// left as [`Self::begin_relaunch_named`] leaves one between opening a generation and confirming it, so
    /// the reload's ordinary recovery of an unconfirmed launch does the rest. `scoped` is what to record as
    /// [`StoredSession::launch_scoped`], since the host carries no record of it.
    ///
    /// The launch settings and the conversation stay the backup's. The later launch's own were in the database
    /// that was replaced, and the running agent reports its conversation again by itself.
    ///
    /// A direct agent's saved model and effort clear to SQL `NULL` instead (R-ZRWZT). The later launch may run
    /// with a pair this row never saw, and one it carried over from its Restart reports position zero
    /// ([`DirectConfigOverrides::accepted_at`]), which would never replace a stored pair.
    pub async fn adopt_later_launch(
        &self,
        id: &str,
        from: i64,
        to: i64,
        scoped: bool,
    ) -> anyhow::Result<Option<StoredSession>> {
        let id = id.to_string();
        self.conn
            .call(
                "later launch task panicked",
                move |conn: &mut Connection| -> anyhow::Result<Option<StoredSession>> {
                    let tx = conn
                        .transaction()
                        .context("beginning the later launch transaction")?;
                    if open_launch_generation(&tx, &id, from, to, scoped, None)
                        .context("moving a session to a later launch")?
                        == 0
                    {
                        return Ok(None);
                    }
                    tx.execute(
                        "UPDATE sessions SET direct_config_overrides = NULL WHERE id = ?1",
                        [&id],
                    )
                    .context("clearing the saved model and effort of a session's earlier launch")?;
                    // Read before the commit, so a row this cannot read back
                    // is not moved either.
                    let moved = read_session(&tx, &id)?;
                    tx.commit().context("committing a session's later launch")?;
                    Ok(moved)
                },
            )
            .await
    }

    /// Put back the outcome a [`SessionStore::begin_relaunch`] replaced,
    /// for a relaunch that failed BEFORE it could change anything outside
    /// this database.
    ///
    /// This is the other half of item 4's contract: a restart clears the
    /// previous run's annotation (and exit code, and error detail) only if
    /// it SUCCEEDS, and the generation has to be opened before any side
    /// effect for the ordering rule — so the only way to have both is to
    /// restore on the failures that are provably harmless to restore on.
    /// The caller decides which those are: a launch artifact that could not
    /// be cleared, a spec that never landed, a host start refused with the
    /// terminal CONFIRMED absent. An ambiguous failure — anything that may
    /// have left an agent running — must NOT restore, because the row would
    /// then describe a run that is not the one actually alive; those stay
    /// `Launching` for reload to reconcile.
    ///
    /// Conditional on `generation` still being current, so a restore can
    /// never step on a LATER restart that has since claimed the session:
    /// by the time this loses that race, the newer generation's own outcome
    /// is the truth and this one's prior run is ancient history.
    ///
    /// Restore any withdrawn capture or overwritten launch, the model
    /// choices and the outcome with its address, kind, scope and finality
    /// proof. Never restore the old reporting-process pin, OMP reporter
    /// asset or launch program. They authorized only the old launch.
    /// In-place Replace also clears anything the failed launch wrote in
    /// those columns. Its caller needs [`Self::abort_relaunch_generation`]
    /// to learn which generation now owns the row.
    ///
    /// The generation itself is deliberately NOT rolled back — it is monotonic,
    /// and a reused number is exactly what would let a stale sentinel or a
    /// stale observation land on a future launch.
    ///
    /// `Ok(false)` means the restore did not apply (the row is gone, or a
    /// newer generation owns it); the caller reports its original failure
    /// either way.
    pub async fn abort_relaunch(
        &self,
        id: &str,
        generation: i64,
        prior: &PriorRun,
    ) -> anyhow::Result<bool> {
        debug_assert!(prior.replaced_agent.is_none());
        Ok(self
            .abort_relaunch_generation(id, generation, prior)
            .await?
            .is_some())
    }

    /// Return the generation a reopened runtime must use, or None if the
    /// launch no longer owns the row. Restart keeps its claimed number.
    /// A Replace advances again, so even a late write from the failed
    /// agent cannot touch the restored one. Cleanup of that failed agent
    /// still uses the number the caller passed in.
    pub(crate) async fn abort_relaunch_generation(
        &self,
        id: &str,
        generation: i64,
        prior: &PriorRun,
    ) -> anyhow::Result<Option<i64>> {
        let replaced_agent = prior.replaced_agent.clone();
        let id = id.to_string();
        let (state, exit_code, annotation, error_detail) = prior.outcome.columns();
        let (state, annotation, error_detail) = (
            state.to_string(),
            annotation.map(str::to_string),
            error_detail.map(str::to_string),
        );
        let address = prior.terminal_address.clone();
        let kind = prior.terminal_kind.column();
        let scoped = i64::from(prior.scoped);
        let launch_boot_ended = i64::from(prior.launch_boot_ended);
        let launch_hooked = i64::from(prior.launch_hooked);
        let handoff_marker_expected = prior.handoff_marker_expected;
        let persistent_hook_setup = prior.persistent_hook_setup.clone();
        let cleared_capture = prior.cleared_capture.clone();
        let replaced_launch = prior.replaced_launch.clone();
        let direct_config_overrides = prior.direct_config_overrides.clone();
        let failed_before_host = prior.failed_before_host;
        let tracking_skip = prior.tracking_skip.clone();
        self.conn
            .call(
                "relaunch abort task panicked",
                move |conn: &mut Connection| -> anyhow::Result<Option<i64>> {
                    let context = if replaced_agent.is_some() {
                        "restoring the previous agent after a failed replacement"
                    } else {
                        "restoring the outcome a failed restart replaced"
                    };
                    let tx = conn.transaction().context(context)?;
                    let restored = tx
                .execute(
                    "UPDATE sessions SET outcome_state = ?2, exit_code = ?3, annotation = ?4, \
                     error_detail = ?5, terminal_address = ?6, launch_scoped = ?8, launch_boot_ended = ?9, \
                     captured_conversation = CASE WHEN ?10 THEN ?11 ELSE captured_conversation END, \
                     conversation_source = CASE WHEN ?10 THEN ?12 ELSE conversation_source END, \
                     capture_ownership_version = CASE WHEN ?10 THEN ?13 ELSE capture_ownership_version END, \
                     terminal_kind = ?14, persistent_hook_setup = ?15, launch_hooked = ?16, handoff_marker_expected = ?17, \
                     session_launch = COALESCE(?18, session_launch), direct_config_overrides = ?19, \
                     failed_before_host = ?20, tracking_skip = ?21 \
                     WHERE id = ?1 AND generation = ?7",
                    rusqlite::params![
                        id,
                        state,
                        exit_code,
                        annotation,
                        error_detail,
                        address,
                        generation,
                        scoped,
                        launch_boot_ended,
                        cleared_capture.is_some(),
                        cleared_capture.as_ref().and_then(|capture| capture.0.as_deref()),
                        cleared_capture.as_ref().and_then(|capture| capture.1.as_deref()),
                        cleared_capture.as_ref().map_or(0, |capture| capture.2),
                        kind,
                        persistent_hook_setup,
                        launch_hooked,
                        handoff_marker_expected,
                        replaced_launch,
                        direct_config_overrides,
                        failed_before_host,
                        tracking_skip,
                    ],
                )
                .context(context)?;
                    if restored == 0 {
                        return Ok(None);
                    }
                    let restored_generation = match replaced_agent {
                        Some(agent) => agent.restore(&tx, &id, generation).context(context)?,
                        None => generation,
                    };
                    tx.commit().context(context)?;
                    Ok(Some(restored_generation))
                },
            )
            .await
    }

    /// Record a settled pair only if its run still owns the row and
    /// its reply is newer than any saved for this host. Return false
    /// for either kind of stale report, including an equal-position
    /// replay that reconstructed the other setting from incomplete output.
    pub async fn record_direct_config_overrides(
        &self,
        id: &str,
        generation: i64,
        overrides: &DirectConfigOverrides,
    ) -> anyhow::Result<bool> {
        let id = id.to_string();
        let json = serde_json::to_string(overrides)?;
        let accepted_at = overrides.accepted_at;
        self.conn
            .call("recording direct-agent choices panicked", move |conn: &mut Connection| {
                let tx = conn.transaction()?;
                // SQLite's signed integers can't compare the whole u64
                // range exactly. Keep the comparison inside the transaction.
                let saved: Option<String> = tx.query_row(
                    "SELECT direct_config_overrides FROM sessions WHERE id = ?1 AND generation = ?2",
                    rusqlite::params![id, generation],
                    |row| row.get::<_, Option<String>>(0),
                ).optional()?.flatten();
                if let Some(saved) = saved
                    && serde_json::from_str::<DirectConfigOverrides>(&saved)?.accepted_at >= accepted_at
                {
                    return Ok(false);
                }
                let changed = tx.execute(
                    "UPDATE sessions SET direct_config_overrides = ?3 WHERE id = ?1 AND generation = ?2",
                    rusqlite::params![id, generation, json],
                ).context("updating the saved model and effort")?;
                tx.commit()?;
                Ok(changed > 0)
            })
            .await
    }

    /// One session's stored row, if it still exists.
    ///
    /// The DURABLE answer to "does this session exist", which every replay
    /// asks: the in-memory session map is a mirror that a delete updates
    /// only after its own commit, so a replay landing in that window would
    /// otherwise hand back a live-looking session whose row is already
    /// gone.
    pub async fn session(&self, id: &str) -> anyhow::Result<Option<StoredSession>> {
        let id = id.to_string();
        self.conn
            .call(
                "session read task panicked",
                move |conn: &mut Connection| -> anyhow::Result<Option<StoredSession>> {
                    read_session(conn, &id)
                },
            )
            .await
    }

    /// Every session id this database still knows of: each session row's,
    /// and each create reservation's, in whatever state it is.
    ///
    /// The startup reclaim of orphaned terminal hosts
    /// (`service::core::host_reclaim`) ends a host only when its tag names a
    /// session outside this set. A reservation counts on its own, without
    /// a row, because a create claims its reservation before anything else
    /// and a retry of it finds its host by the tag; a settled reservation
    /// counts too, since telling which settled ones a retry could still
    /// reach is not this reader's to decide. Reads only ids, so a row other
    /// readers would refuse to decode still counts as a session.
    pub async fn known_session_ids(&self) -> anyhow::Result<HashSet<String>> {
        self.conn
            .call(
                "known session id read task panicked",
                move |conn: &mut Connection| -> anyhow::Result<HashSet<String>> {
                    let mut stmt = conn
                        .prepare(
                            "SELECT id FROM sessions \
                             UNION SELECT session_id FROM create_reservations",
                        )
                        .context("preparing the known session id query")?;
                    let ids = stmt
                        .query_map([], |row| row.get::<_, String>(0))
                        .context("querying known session ids")?
                        .collect::<Result<HashSet<_>, rusqlite::Error>>()
                        .context("decoding known session ids")?;
                    Ok(ids)
                },
            )
            .await
    }

    /// Whether a row exists for `id`, whatever its other columns hold.
    ///
    /// A separate projection rather than a call to [`Self::session`] on
    /// purpose: that reader refuses a row whose other columns cannot be
    /// honored (an integrated agent kind without a usable resume template, a
    /// corrupt outcome), which is the right answer for anything that would
    /// relaunch or describe the session and the wrong one for a teardown.
    /// Delete must be able to find and end the terminal hosts of exactly
    /// such a row (by the tags that name its id) — a row it cannot decode
    /// is one the user can only get rid of by deleting it.
    pub async fn has_session_row(&self, id: &str) -> anyhow::Result<bool> {
        let id = id.to_string();
        self.conn
            .call(
                "session row probe task panicked",
                move |conn: &mut Connection| -> anyhow::Result<bool> {
                    conn.query_row(
                        "SELECT EXISTS (SELECT 1 FROM sessions WHERE id = ?1)",
                        rusqlite::params![id],
                        |row| row.get(0),
                    )
                    .context("reading whether a session row exists")
                },
            )
            .await
    }

    /// Recover the credential one session's current and future launches use.
    ///
    /// This is intentionally a separate projection from [`Self::session`]:
    /// callers describing sessions never need the bearer value, so keeping
    /// it out of `StoredSession` prevents an innocent `Debug` or log of that
    /// metadata type from exposing it.
    pub async fn session_token(&self, id: &str) -> anyhow::Result<Option<String>> {
        let id = id.to_string();
        self.conn
            .call(
                "session credential read task panicked",
                move |conn: &mut Connection| -> anyhow::Result<Option<String>> {
                    conn.query_row(
                        "SELECT session_token FROM sessions WHERE id = ?1",
                        rusqlite::params![id],
                        |row| row.get(0),
                    )
                    .optional()
                    .context("reading a session credential")
                },
            )
            .await
    }

    /// Validate a hello's session attribution without exposing the stored
    /// bearer value to the connection layer.
    pub async fn authenticates_session(&self, id: &str, token: &str) -> anyhow::Result<bool> {
        let Some(expected) = self.session_token(id).await? else {
            return Ok(false);
        };
        Ok(expected.as_bytes().ct_eq(token.as_bytes()).into())
    }

    /// The reservation for `intent_key`, if this state directory has ever
    /// seen it — the one lookup `service::Supervisor::create_session`'s
    /// state machine runs before deciding whether a create is a first
    /// attempt, a replay, or a retry with reconciling to do.
    pub async fn reservation(&self, intent_key: &str) -> anyhow::Result<Option<Reservation>> {
        let intent_key = intent_key.to_string();
        self.conn
            .call(
                "reservation read task panicked",
                move |conn: &mut Connection| -> anyhow::Result<Option<Reservation>> {
                    read_reservation(conn, &intent_key)
                },
            )
            .await
    }

    /// Expire refusals before a keyed create or reconciliation resolves its key.
    ///
    /// The caller supplies the clock so boundary tests can backdate stored
    /// rows without changing process time or sleeping. A retained Error
    /// session still owns its key: only failures with no session can expire.
    pub async fn prune_expired_create_refusals(&self, now: i64) -> anyhow::Result<()> {
        self.conn
            .call("create-refusal prune task panicked", move |conn| {
                prune_expired_create_refusals(conn, now)
            })
            .await
    }

    /// Retain a direct wrapper Allow on the exact pending checkout attempt.
    ///
    /// The caller holds intent admission while it checks the old fingerprint
    /// and immediately resumes recovery. This compare-and-swap also refuses
    /// an unexpected writer rather than silently attaching consent elsewhere.
    pub async fn replace_pending_reservation_fingerprint(
        &self,
        intent_key: &str,
        expected: &str,
        approved: &str,
    ) -> anyhow::Result<()> {
        let intent_key = intent_key.to_owned();
        let expected = expected.to_owned();
        let approved = approved.to_owned();
        self.conn
            .call(
                "pending reservation approval task panicked",
                move |conn: &mut Connection| -> anyhow::Result<()> {
                    let changed = conn.execute(
                        "UPDATE create_reservations SET fingerprint = ?1 \
                         WHERE intent_key = ?2 AND fingerprint = ?3 AND state = 'pending'",
                        rusqlite::params![approved, intent_key, expected],
                    )?;
                    anyhow::ensure!(
                        changed == 1,
                        "the inspected checkout attempt changed before its wrapper approval"
                    );
                    Ok(())
                },
            )
            .await
    }

    /// Every reservation still `Pending` — the reconciliation worklist
    /// `service::Supervisor::reload_sessions` resolves against the session
    /// map it has just rebuilt from the hosts.
    ///
    /// Only pending rows, because a settled outcome is final: nothing a
    /// reload observes could move a `Created` or `Failed` row, and loading
    /// them anyway would mean scanning every create this state directory
    /// has ever done, on every startup, forever.
    pub async fn pending_reservations(&self) -> anyhow::Result<Vec<Reservation>> {
        self.conn
            .call(
                "pending reservation query task panicked",
                move |conn: &mut Connection| -> anyhow::Result<Vec<Reservation>> {
                    let mut stmt = conn
                        .prepare(
                            "SELECT intent_key, fingerprint, session_id, dedup_scope \
                     FROM create_reservations WHERE state = 'pending'",
                        )
                        .context("preparing the pending-reservation query")?;
                    let rows = stmt
                        .query_map([], |r| {
                            Ok(Reservation {
                                intent_key: r.get(0)?,
                                fingerprint: r.get(1)?,
                                session_id: r.get(2)?,
                                dedup_scope: DedupScope::from_column(&r.get::<_, String>(3)?)
                                    .map_err(|error| {
                                        rusqlite::Error::FromSqlConversionFailure(
                                            3,
                                            rusqlite::types::Type::Text,
                                            error.into(),
                                        )
                                    })?,
                                outcome: ReservationOutcome::Pending,
                            })
                        })
                        .context("querying pending reservations")?
                        .collect::<Result<Vec<_>, rusqlite::Error>>()
                        .context("decoding pending reservations")?;
                    Ok(rows)
                },
            )
            .await
    }

    /// Record the outcome of one or more reservations, in ONE transaction.
    ///
    /// Two conditions guard every write, and both are about a settlement
    /// arriving later than the world it was computed against:
    ///
    /// - **`state = 'pending'`** makes settlement MONOTONIC: an outcome,
    ///   once recorded, is what every replay of that retained claim reports. What this
    ///   protects against is not a live create racing a reload — a reload
    ///   only ever runs before this process serves anything, so that race
    ///   cannot happen — but the repeated and STALE settlements that
    ///   genuinely do occur: a retry re-settling what a previous attempt
    ///   already recorded, and a settlement computed before a concurrent
    ///   delete removed the same row.
    /// - **`session_id = ?`** ([`Settlement`]) keeps a settlement from
    ///   landing on a reservation that has since been re-pointed at a
    ///   different attempt's identities.
    ///
    /// A row matching neither is left alone rather than reported: there is
    /// no honest repair for "the reservation I was told about is not the
    /// one that is there", and inventing one would be worse than the no-op.
    ///
    /// Batched for the same reason [`SessionStore::transition_many`] is:
    /// one reload can settle a whole startup's worth of interrupted
    /// creates, and a journal sync per row buys nothing. The batch is
    /// atomic — a failure part-way through settles NONE of them, so a
    /// reload never leaves half its reconciliation recorded.
    pub async fn settle_reservations(&self, settlements: Vec<Settlement>) -> anyhow::Result<()> {
        if settlements.is_empty() {
            return Ok(());
        }
        self.conn
            .call(
                "reservation settlement task panicked",
                move |conn: &mut Connection| -> anyhow::Result<()> {
                    let tx = conn
                        .transaction()
                        .context("beginning the reservation settlement transaction")?;
                    for settlement in settlements {
                        settle_within(&tx, &settlement)?;
                    }
                    tx.commit().context("committing reservation settlements")?;
                    Ok(())
                },
            )
            .await
    }

    /// Preserve a generation-zero sentinel's accepted-create evidence before
    /// the service removes the file.
    ///
    /// The caller must have read the actual sentinel for this session's first
    /// launch. An Error row alone is not acceptance evidence: preterminal
    /// refusals also retain Error rows. The transaction checks that the same
    /// generation is durably Error, then closes only Pending reservations for
    /// that session. Already-settled outcomes remain final.
    ///
    /// `false` means the row disappeared, moved to a later generation, or has
    /// not durably recorded the error. The caller must retain its sentinel in
    /// those cases, and on any write failure. After `true`, a crash before
    /// unlink is harmless because replay no longer depends on the file.
    pub(crate) async fn settle_sentinel_create_before_cleanup(
        &self,
        session_id: &str,
    ) -> anyhow::Result<bool> {
        let session_id = session_id.to_string();
        self.conn
            .call(
                "sentinel create settlement task panicked",
                move |conn: &mut Connection| -> anyhow::Result<bool> {
                    let tx = conn
                        .transaction()
                        .context("beginning sentinel create settlement")?;
                    let matches: bool = tx
                        .query_row(
                            "SELECT EXISTS(SELECT 1 FROM sessions \
                     WHERE id = ?1 AND generation = 0 AND outcome_state = 'error')",
                            [&session_id],
                            |row| row.get(0),
                        )
                        .context("checking the sentinel's durable error generation")?;
                    if !matches {
                        return Ok(false);
                    }
                    tx.execute(
                        "UPDATE create_reservations SET state = 'created' \
                 WHERE session_id = ?1 AND state = 'pending'",
                        [&session_id],
                    )
                    .context("preserving the sentinel's accepted create before cleanup")?;
                    tx.commit()
                        .context("committing sentinel create settlement")?;
                    Ok(true)
                },
            )
            .await
    }

    /// Test fixture: the reservation settlement of the real delete path,
    /// [`SessionStore::delete_session_archiving_memberships`] (the same
    /// [`settle_create_reservations_for_delete`]), without its working-copy
    /// membership retirement.
    ///
    /// Kept because a large body of existing tests model "the row is gone"
    /// with it. Production never calls it: the user-visible DELETE goes
    /// through `delete_session_archiving_memberships` in teardown. Compiled
    /// only for tests and the `test-seams` feature so it cannot silently
    /// become a second production path.
    #[cfg(any(test, feature = "test-seams"))]
    pub async fn delete_session_settling_reservations(&self, id: &str) -> anyhow::Result<()> {
        let id = id.to_string();
        self.conn
            .call(
                "session delete task panicked",
                move |conn: &mut Connection| -> anyhow::Result<()> {
                    let tx = conn
                        .transaction()
                        .context("beginning the session delete transaction")?;
                    settle_create_reservations_for_delete(&tx, &id)?;
                    tx.execute("DELETE FROM sessions WHERE id = ?1", rusqlite::params![id])
                        .context("deleting session row")?;
                    tx.commit().context("committing the session delete")?;
                    Ok(())
                },
            )
            .await
    }

    /// Test fixture: record that session `id`'s agent terminal is of
    /// `kind`, at `address` as that kind reads it
    /// ([`StoredSession::terminal_address`]: a terminal or agent host's
    /// socket name).
    ///
    /// Production writes the kind with the launching row of the create
    /// that starts the terminal; tests that need a row whose address names
    /// a host they started themselves set it here. Compiled only for tests and the `test-seams` feature so it cannot
    /// become a production way to change a row's kind.
    #[cfg(any(test, feature = "test-seams"))]
    pub async fn set_terminal_for_test(
        &self,
        id: &str,
        kind: TerminalKind,
        address: &str,
    ) -> anyhow::Result<()> {
        let id = id.to_string();
        let address = address.to_string();
        self.conn
            .call(
                "terminal kind write task panicked",
                move |conn: &mut Connection| -> anyhow::Result<()> {
                    let changed = conn
                        .execute(
                            "UPDATE sessions SET terminal_kind = ?2, terminal_address = ?3 \
                             WHERE id = ?1",
                            rusqlite::params![id, kind.column(), address],
                        )
                        .context("writing a session's terminal kind")?;
                    anyhow::ensure!(changed == 1, "no session {id} to write a terminal kind for");
                    Ok(())
                },
            )
            .await
    }

    /// Offer one witnessed [`Transition`] to a session, returning the
    /// outcome that is COMMITTED afterwards — whether or not this call is
    /// what put it there.
    ///
    /// Read-decide-write happens inside a single SQLite transaction, so
    /// two observers racing (the classic being a `ListSessions` seeing the
    /// terminal die while a `StopSession` is mid-sweep) can never both
    /// authorize from a stale reading. Callers update their in-memory
    /// mirror FROM the returned value rather than from what they intended
    /// to write, which is what keeps the mirror equal to the database even
    /// when a concurrent writer won.
    ///
    /// `generation` is the launch this observation is ABOUT — the value the
    /// caller read from the row or the session entry it observed. A
    /// transition whose generation is no longer the row's current one is
    /// silently dropped (the committed outcome is still returned), because
    /// it describes a run this session has already moved past: the classic
    /// case is a `ListSessions` pass that cloned an entry, read its terminal,
    /// and came back with the PREVIOUS terminal's death after a restart replaced it
    /// (see [`StoredSession::generation`]).
    ///
    /// `Ok(None)` means the row no longer exists (a concurrent delete);
    /// that is not an error, exactly as `delete_session` tolerates a
    /// missing row.
    pub async fn transition(
        &self,
        id: &str,
        generation: i64,
        transition: Transition,
    ) -> anyhow::Result<Option<LastOutcome>> {
        let committed = self
            .transition_many(vec![(id.to_string(), generation, transition)])
            .await?;
        Ok(committed.into_values().next())
    }

    /// [`SessionStore::transition`] for a whole reconciliation pass, in ONE
    /// transaction.
    ///
    /// Batched because the alternative is one autocommit — and therefore
    /// one journal sync — per session: the first startup after the schema-2
    /// migration reconciles every migrated row at once, and a periodic pass
    /// on a busy host can observe many exits in the same terminal snapshot. The returned
    /// map holds the committed outcome for every id that still exists;
    /// ids deleted concurrently are simply absent.
    pub async fn transition_many(
        &self,
        transitions: Vec<(String, i64, Transition)>,
    ) -> anyhow::Result<HashMap<String, LastOutcome>> {
        if transitions.is_empty() {
            return Ok(HashMap::new());
        }
        self.conn
            .call(
                "outcome transition task panicked",
                move |conn: &mut Connection| -> anyhow::Result<HashMap<String, LastOutcome>> {
                    let tx = conn
                        .transaction()
                        .context("beginning outcome transition transaction")?;
                    let mut committed = HashMap::new();
                    for (id, generation, transition) in transitions {
                        let current: Option<(OutcomeColumns, i64)> = tx
                    .query_row(
                        "SELECT outcome_state, exit_code, annotation, error_detail, generation \
                             FROM sessions WHERE id = ?1",
                        rusqlite::params![id],
                        |r| Ok(((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?), r.get(4)?)),
                    )
                    .optional()
                    .context("reading the current outcome")?;
                        let Some((
                            (state, exit_code, annotation, error_detail),
                            current_generation,
                        )) = current
                        else {
                            continue;
                        };
                        let current =
                            LastOutcome::from_columns(&state, exit_code, annotation, error_detail)
                                .with_context(|| format!("session {id}"))?;
                        // The generation fence (see `StoredSession::generation`).
                        // Reported as the CURRENT outcome rather than as an error
                        // or an absence: the caller's observation was simply about
                        // a run this session has moved past, and what it should
                        // mirror is what is true now.
                        if generation != current_generation {
                            committed.insert(id, current);
                            continue;
                        }
                        let next = transition.apply(&current);
                        // The address rides the same statement as the outcome
                        // it belongs to (see `Transition::address`), and is
                        // written even when the outcome itself does not move:
                        // a rediscovered terminal is still worth recording
                        // under an outcome that already knew how the session
                        // ended.
                        match (&next, transition.address()) {
                            (Some(next), Some(address)) => {
                                let (state, code, ann, detail) = next.columns();
                                tx.execute(
                                    "UPDATE sessions SET terminal_address = ?2, outcome_state = ?3, \
                                 exit_code = ?4, annotation = ?5, error_detail = ?6 \
                                 WHERE id = ?1",
                                    rusqlite::params![id, address, state, code, ann, detail],
                                )
                                .context("recording a transition with its terminal address")?;
                            }
                            (Some(next), None) => {
                                let (state, code, ann, detail) = next.columns();
                                tx.execute(
                                    "UPDATE sessions SET outcome_state = ?2, exit_code = ?3, \
                                 annotation = ?4, error_detail = ?5 WHERE id = ?1",
                                    rusqlite::params![id, state, code, ann, detail],
                                )
                                .context("recording a transition")?;
                            }
                            (None, Some(address)) => {
                                tx.execute(
                                    "UPDATE sessions SET terminal_address = ?2 WHERE id = ?1",
                                    rusqlite::params![id, address],
                                )
                                .context("recording a rediscovered terminal address")?;
                            }
                            (None, None) => {}
                        }
                        committed.insert(id, next.unwrap_or(current));
                    }
                    tx.commit()
                        .context("committing outcome transitions")
                        .map(|()| committed)
                },
            )
            .await
    }

    /// Set a session's title (PLAN_M5.md item 3's durable half), reporting
    /// whether a row was there to update.
    ///
    /// The title is the one piece of session metadata a user may change
    /// after creation, which is why this is the store's only unconditional
    /// metadata UPDATE: identity reports and
    /// launch settings change only through a generation-fenced relaunch write,
    /// but a rename is a
    /// deliberate overwrite of a label whose previous value carries no
    /// authority. Concurrent renames are therefore last-write-wins, with no
    /// version token to make one of them fail — `ControlMsg::RenameSession`
    /// argues that choice out.
    ///
    /// Deliberately NOT fenced by `generation`, unlike every capture and
    /// outcome write: those record something witnessed about ONE launch, so
    /// a write from a pass that straddled a restart would attach the
    /// previous run's conclusion to the new one. A title belongs to the
    /// SESSION across all of its launches, so fencing it would make a
    /// rename issued moments before a restart silently vanish.
    ///
    /// `false` means no such row — a session deleted out from under the
    /// caller. Reported rather than swallowed so the handler can answer
    /// `NotFound` instead of confirming a rename that changed nothing.
    pub async fn set_session_title(&self, id: &str, title: &str) -> anyhow::Result<bool> {
        let id = id.to_string();
        let title = title.to_string();
        self.conn
            .call(
                "session rename task panicked",
                move |conn: &mut Connection| -> anyhow::Result<bool> {
                    Ok(conn
                        .execute(
                            "UPDATE sessions SET title = ?2 WHERE id = ?1",
                            rusqlite::params![id, title],
                        )
                        .context("renaming a session")?
                        > 0)
                },
            )
            .await
    }

    /// Move a session's [`StoredSession::last_activity_at`] forward to
    /// `at_unix`, if that is actually forward.
    ///
    /// The SQL predicate protects the row against both a backwards
    /// clock step and a stale in-memory value. Either could otherwise
    /// undo evidence of unseen activity (R-2Y4WV).
    ///
    /// Deliberately not generation-fenced: activity belongs to the session
    /// across its launches. Output observed from the just-replaced generation
    /// still happened here, so dropping that observation would lose evidence.
    ///
    /// Two publishes can be a second apart. The ticker owns the
    /// rate limit for ongoing work (R-RRR6Z).
    pub async fn record_activity(&self, id: &str, at_unix: i64) -> anyhow::Result<()> {
        let id = id.to_string();
        self.conn
            .call(
                "activity record task panicked",
                move |conn: &mut Connection| -> anyhow::Result<()> {
                    conn.execute(
                        "UPDATE sessions SET last_activity_at = ?2 \
                 WHERE id = ?1 AND last_activity_at < ?2",
                        rusqlite::params![id, at_unix],
                    )
                    .context("recording a session's last observed activity")?;
                    Ok(())
                },
            )
            .await
    }

    /// Persist a sampler-observed work burst only for the generation that
    /// produced it. A delayed sample must never stamp a replacement launch.
    pub async fn record_work_started(
        &self,
        id: &str,
        generation: i64,
        at_millis: i64,
    ) -> anyhow::Result<()> {
        let id = id.to_string();
        self.conn
            .call(
                "waiting for work-start write",
                move |conn: &mut Connection| {
                    conn.execute(
                        "UPDATE sessions SET last_work_started_at = ?3
                     WHERE id = ?1 AND generation = ?2 AND last_work_started_at < ?3",
                        rusqlite::params![id, generation, at_millis],
                    )
                    .context("recording work-start time")?;
                    Ok(())
                },
            )
            .await
    }

    /// Record the identity the agent itself reported through its
    /// per-launch `SessionStart` hook.
    ///
    /// This replaces the prior identity (fenced only by `generation`,
    /// never by an existing value in `captured_conversation` or
    /// `conversation_source`). A second report from the same launch is not
    /// by itself proof of a new conversation — the hook fires on several
    /// vendor events, and `startup`, `resume` and `compact` all re-announce
    /// the SAME id, which this write simply lands again with no effect
    /// worth noticing. What the unconditional overwrite is for is the case
    /// where the id DIFFERS: the agent opened a different conversation
    /// inside its own process (`/clear`, `/new`), and the identity being
    /// replaced is then exactly the one that must never be resumed again.
    /// Making the write idempotent in the first case is what makes it
    /// correct in the second, without this method having to know which
    /// event it is serving.
    ///
    /// The vendor event name is logged, not persisted. `conversation_source`
    /// records report provenance, independent of which event sent it. Every
    /// write is generation-fenced so an old process cannot change a new run.
    ///
    /// Returns whether the row was actually updated: `true` means a row
    /// with this id AND this generation took the write, `false` means it
    /// did not — either the session row is gone (a concurrent delete) or
    /// the generation moved on (the launch that reported has already been
    /// relaunched past). The caller cannot tell those apart from the bool
    /// alone and does not need to: in both cases the report describes a
    /// launch that is no longer current, so it must not be mirrored into
    /// memory either.
    pub async fn record_reported_conversation(
        &self,
        id: &str,
        generation: i64,
        conversation: &str,
    ) -> anyhow::Result<bool> {
        let id = id.to_string();
        let conversation = conversation.to_string();
        self.conn
            .call(
                "reported-conversation record task panicked",
                move |conn: &mut Connection| -> anyhow::Result<bool> {
                    let changed = conn
                        .execute(
                            "UPDATE sessions SET captured_conversation = ?2, \
                     conversation_source = 'hook' \
                     WHERE id = ?1 AND generation = ?3",
                            rusqlite::params![id, conversation, generation],
                        )
                        .context("recording a reported conversation identity")?;
                    Ok(changed > 0)
                },
            )
            .await
    }

    /// Once viewers can see the new conversation, even a machine reboot
    /// must leave Restart unable to resume the old one. An unconfirmed
    /// root has the same durable representation as no report. Only the
    /// driver's checkpoint knows its ID until it can be resumed.
    pub(crate) async fn withdraw_direct_conversation(
        &self,
        id: &str,
        generation: i64,
    ) -> anyhow::Result<bool> {
        let id = id.to_owned();
        self.conn
            .call(
                "direct conversation withdrawal task panicked",
                move |conn: &mut Connection| {
                    crate::db::with_full_sync(conn, |conn| {
                        let changed = conn
                            .execute(
                                "UPDATE sessions SET captured_conversation = NULL, \
                             conversation_source = NULL, capture_ownership_version = 0 \
                             WHERE id = ?1 AND generation = ?2 AND terminal_kind = 'agent_host'",
                                rusqlite::params![id, generation],
                            )
                            .context("withdrawing a direct agent's previous conversation")?;
                        Ok(changed != 0)
                    })
                },
            )
            .await
    }

    /// Commit a reported locator only if its complete prior capture still matches.
    ///
    /// Pi uses this to withdraw a stale file, and Codex uses it for both refresh
    /// and reports verified against a previous binding. Generation alone cannot
    /// fence those writers: refresh can bind a pending locator without relaunching.
    /// `None` compares against SQL NULL, so initial reports cannot overwrite a
    /// capture established while their evidence was being verified.
    pub async fn replace_reported_conversation_if_current(
        &self,
        id: &str,
        generation: i64,
        expected: Option<&str>,
        replacement: &str,
    ) -> anyhow::Result<bool> {
        let id = id.to_string();
        let expected = expected.map(str::to_owned);
        let replacement = replacement.to_string();
        self.conn
            .call(
                "stale reported-conversation replacement task panicked",
                move |conn: &mut Connection| -> anyhow::Result<bool> {
                    let changed = conn
                        .execute(
                            "UPDATE sessions SET captured_conversation = ?4, \
                     conversation_source = 'hook' \
                     WHERE id = ?1 AND generation = ?2 AND captured_conversation IS ?3",
                            rusqlite::params![id, generation, expected, replacement],
                        )
                        .context("replacing a stale reported conversation locator")?;
                    Ok(changed > 0)
                },
            )
            .await
    }

    /// Commit an ownership-proven identity: conversation, exact locator,
    /// proof version and source, atomically.
    ///
    /// Together with [`Self::admit_pinned_conversation`], this is the only
    /// admission writer that establishes `capture_ownership_version = 1`.
    /// Only the authoritative admission path calls it, after the
    /// kind's live runtime proof, vendor root proof, and repeat
    /// attribution have all passed mutation-free. The CAS compares the
    /// COMPLETE prior binding — generation plus exact locator plus proof
    /// version — so a readiness refresh, a concurrent report, or a
    /// relaunch that landed between verification and commit invalidates
    /// the write instead of blessing stale evidence. `false` is that
    /// invalidation, never a malfunction, and the caller mirrors nothing
    /// on it.
    pub async fn admit_ownership_proven_conversation(
        &self,
        id: &str,
        generation: i64,
        expected_conversation: Option<&str>,
        expected_version: i64,
        replacement: &str,
    ) -> anyhow::Result<bool> {
        let id = id.to_string();
        let expected_conversation = expected_conversation.map(str::to_owned);
        let replacement = replacement.to_string();
        self.conn
            .call(
                "ownership-proven admission task panicked",
                move |conn: &mut Connection| -> anyhow::Result<bool> {
                    let changed = conn
                        .execute(
                            "UPDATE sessions SET captured_conversation = ?5, \
                     conversation_source = 'hook', \
                     capture_ownership_version = 1 \
                     WHERE id = ?1 AND generation = ?2 AND captured_conversation IS ?3 \
                     AND capture_ownership_version = ?4",
                            rusqlite::params![
                                id,
                                generation,
                                expected_conversation,
                                expected_version,
                                replacement
                            ],
                        )
                        .context("admitting an ownership-proven conversation identity")?;
                    Ok(changed > 0)
                },
            )
            .await
    }

    /// Read a launch's reporting-process pin without a second in-memory copy.
    /// Admission reads this under its capture claim alongside the session row;
    /// the write below fences both snapshots against concurrent lifecycle changes.
    /// The SQL column keeps its historical Codex name to preserve schema 31.
    pub(crate) async fn report_pin(&self, id: &str) -> anyhow::Result<Option<String>> {
        let id = id.to_owned();
        self.conn
            .call(
                "Report pin read task panicked",
                move |conn: &mut Connection| {
                    conn.query_row(
                        "SELECT codex_report_pin FROM sessions WHERE id = ?1",
                        [id],
                        |r| r.get(0),
                    )
                    .context("reading the reporting-process pin")
                },
            )
            .await
    }

    /// What the pinned Grok last said about its conversations, as its admission encoded it (`agent_kind::grok::AtRest`), or `None`
    /// until that process has sent a `SessionStart`. Like the pin, they are read under the capture claim and never
    /// mirrored in memory.
    pub(crate) async fn grok_at_rest(&self, id: &str) -> anyhow::Result<Option<String>> {
        let id = id.to_owned();
        self.conn
            .call(
                "Grok at-rest read task panicked",
                move |conn: &mut Connection| {
                    conn.query_row(
                        "SELECT grok_at_rest FROM sessions WHERE id = ?1",
                        [id],
                        |r| r.get(0),
                    )
                    .context("reading the Grok conversations at rest")
                },
            )
            .await
    }

    /// Replace the record [`Self::grok_at_rest`] reads, for a report that changes neither the pin nor the selection.
    /// One that does goes through [`Self::admit_pinned_grok_conversation`]. The capture claim keeps other reports out,
    /// so only a relaunch has to be fenced: it starts another process, whose record this must not fill. Returns whether
    /// the launch was still current. If not, nothing was written, and the caller must not say that the report was noted.
    pub(crate) async fn set_grok_at_rest(
        &self,
        id: &str,
        generation: i64,
        at_rest: &str,
    ) -> anyhow::Result<bool> {
        let id = id.to_owned();
        let at_rest = at_rest.to_owned();
        self.conn
            .call(
                "Grok at-rest write task panicked",
                move |conn: &mut Connection| -> anyhow::Result<bool> {
                    let changed = conn
                        .execute(
                            "UPDATE sessions SET grok_at_rest = ?3 WHERE id = ?1 AND generation = ?2",
                            rusqlite::params![id, generation, at_rest],
                        )
                        .context("recording the Grok conversations at rest")?;
                    Ok(changed > 0)
                },
            )
            .await
    }

    /// Adopt a conversation and its process pin in one CAS after vendor admission.
    /// A correction's `(kind, text)` notification commits in that same transaction:
    /// this one-shot transition cannot reconstruct a lost warning on a later pass.
    /// The row snapshot and exact previous pin are both preconditions. A failed
    /// adoption cannot pin a process, and a concurrent correction cannot be
    /// overwritten by evidence verified against the earlier conversation.
    /// The caller supplies the replacement ownership version independently of
    /// the prior version in the CAS: a process pin alone does not establish a
    /// vendor's versioned ownership proof. The SQL column retains its Codex name.
    pub(crate) async fn admit_pinned_conversation(
        &self,
        expected: &StoredSession,
        expected_pin: Option<&str>,
        replacement: &str,
        replacement_pin: &str,
        replacement_version: i64,
        correction_notification: Option<(&str, &str)>,
    ) -> anyhow::Result<bool> {
        self.admit_pinned_grok_conversation(
            expected,
            expected_pin,
            replacement,
            replacement_pin,
            replacement_version,
            correction_notification,
            None,
        )
        .await
    }

    /// [`Self::admit_pinned_conversation`] for Grok, which also keeps a record of the pinned process's conversations at
    /// rest. It is replaced in the same CAS, because it describes the process the pin names: a pin that committed alone
    /// would leave the old process's record under the new one. `None` clears it.
    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn admit_pinned_grok_conversation(
        &self,
        expected: &StoredSession,
        expected_pin: Option<&str>,
        replacement: &str,
        replacement_pin: &str,
        replacement_version: i64,
        correction_notification: Option<(&str, &str)>,
        grok_at_rest: Option<&str>,
    ) -> anyhow::Result<bool> {
        let grok_at_rest = grok_at_rest.map(str::to_owned);
        let id = expected.id.clone();
        let generation = expected.generation;
        let conversation = expected.captured_conversation.clone();
        let version = expected.capture_ownership_version;
        let pin = expected_pin.map(str::to_owned);
        let replacement = replacement.to_owned();
        let replacement_pin = replacement_pin.to_owned();
        let correction_notification =
            correction_notification.map(|(kind, text)| (kind.to_owned(), text.to_owned()));
        self.conn.call("Pinned admission task panicked", move |conn: &mut Connection| {
            let tx = conn.transaction().context("beginning pinned admission")?;
            let changed = tx.execute(
                "UPDATE sessions SET captured_conversation = ?6, conversation_source = 'hook', \
                 capture_ownership_version = ?8, codex_report_pin = ?7, grok_at_rest = ?9 \
                 WHERE id = ?1 AND generation = ?2 AND captured_conversation IS ?3 \
                 AND capture_ownership_version = ?4 AND codex_report_pin IS ?5",
                rusqlite::params![id, generation, conversation, version, pin, replacement, replacement_pin, replacement_version, grok_at_rest],
            ).context("admitting a conversation and reporting-process pin")?;
            if changed > 0 && let Some((kind, text)) = correction_notification {
                record_notification_within(
                    &tx, &id, generation, &kind, &text, now_unix(),
                    NotificationAdmission::Once { unless_captured: false },
                )?;
            }
            tx.commit().context("committing pinned admission and correction notification")?;
            Ok(changed > 0)
        }).await
    }

    /// Record one OMP launch's provenance: which gated reporter asset it
    /// installed (`None` when it installed none) and which program its
    /// argv started. The write is fenced on the launch generation, so a
    /// slow spawn records against the run it actually launched rather
    /// than one a relaunch has since replaced.
    ///
    /// Called pre-spawn — after the launch spec publishes, before the host
    /// can start anything — by the one place that decides injection,
    /// for every OMP launch that gets that far. Publishing before the
    /// first process can exist is what closes the startup-report race:
    /// a report requires a live agent, which requires the host start
    /// this write precedes. Only a spec-publish failure records
    /// nothing, and that failure provably started nothing. A host start
    /// failure records the decided values: the argv was fixed, so an
    /// ambiguous survivor runs exactly what the row describes. Only
    /// OMP writes here today.
    ///
    /// `program` is the launch classification's column spelling, not
    /// the enum: the store keeps plain strings at its boundary the
    /// way it does for the asset name, and the caller owns the
    /// mapping.
    pub async fn record_omp_launch_provenance(
        &self,
        id: &str,
        generation: i64,
        asset: Option<&str>,
        program: &str,
    ) -> anyhow::Result<()> {
        let id = id.to_string();
        let asset = asset.map(str::to_owned);
        let program = program.to_owned();
        self.conn
            .call(
                "OMP provenance record task panicked",
                move |conn: &mut Connection| -> anyhow::Result<()> {
                    conn.execute(
                        "UPDATE sessions SET omp_reporter_asset = ?3, omp_launch_program = ?4 \
                 WHERE id = ?1 AND generation = ?2",
                        rusqlite::params![id, generation, asset, program],
                    )
                    .context("recording the launch's OMP provenance")?;
                    Ok(())
                },
            )
            .await
    }

    /// Change whether a generation may warn about a silent hook. A retained create can disarm the diagnostic
    /// while keeping the persistent setup result.
    pub async fn record_launch_hooked(
        &self,
        id: &str,
        generation: i64,
        hooked: bool,
    ) -> anyhow::Result<()> {
        let id = id.to_string();
        self.conn
            .call(
                "launch hook record task panicked",
                move |conn: &mut Connection| -> anyhow::Result<()> {
                    conn.execute(
                        "UPDATE sessions SET launch_hooked = ?3 WHERE id = ?1 AND generation = ?2",
                        rusqlite::params![id, generation, i64::from(hooked)],
                    )
                    .context("recording the launch's conversation hook policy")?;
                    Ok(())
                },
            )
            .await
    }

    /// Record the whole decision before the terminal starts. A superseded
    /// spawn must not overwrite any part of its replacement's decision.
    pub(crate) async fn record_persistent_hook_setup(
        &self,
        id: &str,
        generation: i64,
        hooked: bool,
        setup: &PersistentHookSetup,
        tracking_skip: Option<TrackingSkip>,
    ) -> anyhow::Result<()> {
        let id = id.to_string();
        let setup = encode_persistent_hook_setup(setup)?;
        let tracking_skip = tracking_skip
            .as_ref()
            .map(serde_json::to_string)
            .transpose()?;
        self.conn
            .call(
                "launch hook setup task panicked",
                move |conn: &mut Connection| -> anyhow::Result<()> {
                    conn.execute(
                        "UPDATE sessions SET launch_hooked = ?3, persistent_hook_setup = ?4, tracking_skip = ?5 \
                         WHERE id = ?1 AND generation = ?2",
                        rusqlite::params![id, generation, i64::from(hooked), setup, tracking_skip],
                    )
                    .context("recording the launch's conversation hook setup")?;
                    Ok(())
                },
            )
            .await
    }

    /// Record or reopen this launch's one notification of `kind`.
    ///
    /// Returns whether a notification was added or reopened. Nothing changes, and
    /// `false` returned, when the session is gone or has moved on to another
    /// launch, or when its existing warning is still unresolved. A resolved
    /// warning reopens in place with a new sequence, time and text, so the
    /// helm's old read/cleared marks cannot hide the recurrence. The unique
    /// `(session, generation, kind)` key bounds repeated flips to one row.
    /// The sequence number is one past the largest the session's rows hold, so
    /// it stays unique after older entries aged out. Only the number of a
    /// withdrawn row, which no client saw, can be used again (R-2Q321). Adding
    /// one beyond [`farhelm_proto::SESSION_NOTIFICATION_CAP`] drops the
    /// oldest in the same transaction.
    ///
    /// With `unless_captured`, nothing is added either when the row already
    /// holds a captured conversation: a notification that says Farhelm never
    /// learned the conversation must be true when written, and checking the
    /// row in the same statement as the insert is what closes the race with a
    /// report committed a moment earlier (R-QCJ51, the tripwire).
    pub async fn record_session_notification(
        &self,
        id: &str,
        generation: i64,
        kind: &str,
        text: &str,
        recorded_at: i64,
        unless_captured: bool,
    ) -> anyhow::Result<bool> {
        self.record_notification_with_admission(
            id,
            generation,
            kind,
            text,
            recorded_at,
            NotificationAdmission::Once { unless_captured },
        )
        .await
    }

    /// A notification that reports distinct events can refresh its one row
    /// when the text changes. The new sequence prevents the helm's marks on
    /// the previous report from hiding this one.
    pub(crate) async fn record_notification_with_admission(
        &self,
        id: &str,
        generation: i64,
        kind: &str,
        text: &str,
        recorded_at: i64,
        admission: NotificationAdmission,
    ) -> anyhow::Result<bool> {
        let id = id.to_string();
        let kind = kind.to_string();
        let text = text.to_string();
        self.conn
            .call(
                "session notification record task panicked",
                move |conn: &mut Connection| -> anyhow::Result<bool> {
                    let tx = conn.transaction()?;
                    let changed = record_notification_within(
                        &tx,
                        &id,
                        generation,
                        &kind,
                        &text,
                        recorded_at,
                        admission,
                    )?;
                    tx.commit()?;
                    Ok(changed)
                },
            )
            .await
    }

    /// Resolve only warnings justified by this exact current conversation.
    ///
    /// Verification can withdraw Resume without holding the capture claim.
    /// Comparing the opaque conversation on the row prevents an earlier
    /// Resume reading from resolving that newer withdrawal. Generation also
    /// fences old launches; nonmatching kinds and already-resolved rows stay
    /// untouched. Returns whether any row changed, for cell reload and hinting.
    pub async fn resolve_session_notifications_if_current(
        &self,
        id: &str,
        generation: i64,
        conversation: &str,
        kinds: &[&str],
    ) -> anyhow::Result<bool> {
        let id = id.to_owned();
        let conversation = conversation.to_owned();
        let kinds: Vec<String> = kinds.iter().map(|kind| (*kind).to_owned()).collect();
        self.conn
            .call(
                "session notification resolve task panicked",
                move |conn: &mut Connection| -> anyhow::Result<bool> {
                    let tx = conn.transaction()?;
                    let at = now_unix();
                    let mut changed = 0;
                    for kind in kinds {
                        changed += tx
                            .execute(
                                "UPDATE session_notifications SET resolved_at = ?5 \
                         WHERE session_id = ?1 AND generation = ?2 AND kind = ?4 \
                         AND resolved_at IS NULL \
                         AND EXISTS (SELECT 1 FROM sessions WHERE id = ?1 AND generation = ?2 \
                                     AND captured_conversation = ?3)",
                                rusqlite::params![id, generation, conversation, kind, at],
                            )
                            .context("resolving a session notification")?;
                    }
                    tx.commit()?;
                    Ok(changed > 0)
                },
            )
            .await
    }

    /// Delete launch `generation`'s notification of `kind`, for one recorded
    /// ahead of an outcome that then did not happen. Not for a condition that
    /// ended: that is resolved, which keeps it in the history.
    pub async fn withdraw_session_notification(
        &self,
        id: &str,
        generation: i64,
        kind: &str,
    ) -> anyhow::Result<()> {
        let id = id.to_string();
        let kind = kind.to_string();
        self.conn
            .call(
                "session notification withdrawal task panicked",
                move |conn: &mut Connection| -> anyhow::Result<()> {
                    conn.execute(
                        "DELETE FROM session_notifications \
                         WHERE session_id = ?1 AND generation = ?2 AND kind = ?3",
                        rusqlite::params![id, generation, kind],
                    )
                    .context("withdrawing a session notification")?;
                    Ok(())
                },
            )
            .await
    }

    /// Whether launch `generation` of session `id` already has a
    /// notification of `kind`.
    pub async fn has_session_notification(
        &self,
        id: &str,
        generation: i64,
        kind: &str,
    ) -> anyhow::Result<bool> {
        let id = id.to_string();
        let kind = kind.to_string();
        self.conn
            .call(
                "session notification probe task panicked",
                move |conn: &mut Connection| -> anyhow::Result<bool> {
                    conn.query_row(
                        "SELECT EXISTS (SELECT 1 FROM session_notifications \
                         WHERE session_id = ?1 AND generation = ?2 AND kind = ?3)",
                        rusqlite::params![id, generation, kind],
                        |row| row.get(0),
                    )
                    .context("probing for a session notification")
                },
            )
            .await
    }

    /// Session `id`'s notifications as the listing carries them, newest first.
    /// Empty for a session with none, or one that does not exist. Internal
    /// resolution metadata stays out of lifecycle replies and protocol fields.
    pub async fn session_notifications(
        &self,
        id: &str,
    ) -> anyhow::Result<Vec<farhelm_proto::SessionNotification>> {
        Ok(self
            .session_notification_records(id)
            .await?
            .into_iter()
            .map(|stored| stored.notification)
            .collect())
    }

    /// Load wire history and resolution metadata from the same database snapshot.
    ///
    /// Current-generation, unresolved, resolving kinds are the only warnings a
    /// capture pass can change. Retaining their metadata with the wire history
    /// avoids a per-pass probe, while the resolve SQL still validates identity
    /// and generation at the moment it writes.
    pub(crate) async fn session_notification_records(
        &self,
        id: &str,
    ) -> anyhow::Result<Vec<StoredSessionNotification>> {
        let id = id.to_string();
        self.conn
            .call(
                "session notification read task panicked",
                move |conn: &mut Connection| -> anyhow::Result<Vec<StoredSessionNotification>> {
                    let mut statement = conn.prepare_cached(
                        "SELECT seq, recorded_at, text, resolved_at IS NOT NULL, generation, kind, \
                                dropped_conversation_id, podman_container_ids FROM session_notifications \
                         WHERE session_id = ?1 ORDER BY seq DESC",
                    )?;
                    let rows = statement
                        .query_map([&id], |row| {
                            Ok(StoredSessionNotification {
                                notification: farhelm_proto::SessionNotification {
                                    seq: row.get::<_, i64>(0)?.max(0) as u64,
                                    at: row.get(1)?,
                                    text: row.get(2)?,
                                    resolved: row.get(3)?,
                                    dropped_conversation_id: row.get(6)?,
                                    podman_container_ids: row.get::<_, Option<String>>(7)?
                                        .map(|json| serde_json::from_str(&json).map_err(|error| {
                                            rusqlite::Error::FromSqlConversionFailure(
                                                7, rusqlite::types::Type::Text, Box::new(error),
                                            )
                                        }))
                                        .transpose()?.unwrap_or_default(),
                                },
                                generation: row.get(4)?,
                                kind: row.get(5)?,
                            })
                        })?
                        .collect::<Result<Vec<_>, _>>()
                        .context("reading a session's notifications")?;
                    Ok(rows)
                },
            )
            .await
    }

    /// The boot id stored by the last supervisor that ran against this
    /// database, or `None` for a database written before PLAN_M3.md item 2
    /// existed (or by a build whose host offers no boot id at all).
    ///
    /// `None` is load-bearing, not merely empty: it is the case that must
    /// NOT be read as a reboot. There is no evidence either way, and the
    /// no-guessing rule cuts both ways, so the caller takes the same-boot
    /// path and stores the id from then on (PLAN_M3.md item 2).
    pub async fn boot_id(&self) -> anyhow::Result<Option<String>> {
        self.conn
            .call(
                "boot id read task panicked",
                move |conn: &mut Connection| -> anyhow::Result<Option<String>> {
                    let stored: Option<Option<String>> = conn
                        .query_row(
                            "SELECT boot_id FROM supervisor_meta WHERE id = ?1",
                            rusqlite::params![META_ROW_ID],
                            |r| r.get(0),
                        )
                        .optional()
                        .context("reading stored boot id")?;
                    Ok(stored.flatten())
                },
            )
            .await
    }

    /// Whether this supervisor is sealed (schema 35): a Delete found its
    /// environment's last session and closed it to new sessions for good.
    /// A database whose metadata row does not exist yet is unsealed.
    ///
    /// Read once, at construction, into the supervisor's in-memory flag;
    /// the flag is what every refusal checks. Nothing clears the column.
    pub async fn is_sealed(&self) -> anyhow::Result<bool> {
        self.conn
            .call(
                "seal read task panicked",
                move |conn: &mut Connection| -> anyhow::Result<bool> {
                    let stored: Option<i64> = conn
                        .query_row(
                            "SELECT sealed FROM supervisor_meta WHERE id = ?1",
                            rusqlite::params![META_ROW_ID],
                            |r| r.get(0),
                        )
                        .optional()
                        .context("reading the seal")?;
                    Ok(stored == Some(1))
                },
            )
            .await
    }

    /// Seal this supervisor unless a session other than `deleting` has a
    /// row, in one transaction, and say which happened
    /// ([`ControlMsg::DeleteSessionOrSeal`](farhelm_proto::ControlMsg)).
    ///
    /// The count is of rows in `sessions`, in any state, never of the
    /// in-memory map: a `Launching` row is written before its terminal
    /// starts, and a Restart or a keyed retry's takeover keeps its row while
    /// its entry is off the map. A pending create reservation with no row
    /// is not a session yet; once sealed, its retry is refused at the
    /// create door. Counting and writing the seal in one transaction keeps
    /// the decision whole even if a future create path forgot the directory
    /// admission that the caller holds today, under which a create is
    /// either already counted or will be refused.
    ///
    /// Writes nothing when other sessions remain. An error leaves the
    /// supervisor unsealed, and the caller must not have destroyed anything
    /// yet. Sealing an already sealed supervisor answers [`SealCount::Sealed`].
    pub async fn seal_unless_other_sessions(&self, deleting: &str) -> anyhow::Result<SealCount> {
        let deleting = deleting.to_string();
        self.conn
            .call(
                "seal task panicked",
                move |conn: &mut Connection| -> anyhow::Result<SealCount> {
                    let tx = conn
                        .transaction()
                        .context("beginning the seal transaction")?;
                    // A seal is never undone, so a repeat answers sealed
                    // whatever has rows: a sealed supervisor's leftover row
                    // (a teardown that failed after the seal) must not read
                    // as "others remain".
                    let already: Option<i64> = tx
                        .query_row(
                            "SELECT sealed FROM supervisor_meta WHERE id = ?1",
                            rusqlite::params![META_ROW_ID],
                            |r| r.get(0),
                        )
                        .optional()
                        .context("reading the seal")?;
                    if already == Some(1) {
                        return Ok(SealCount::Sealed);
                    }
                    let others: i64 = tx
                        .query_row(
                            "SELECT COUNT(*) FROM sessions WHERE id <> ?1",
                            rusqlite::params![deleting],
                            |r| r.get(0),
                        )
                        .context("counting the environment's other sessions")?;
                    if others > 0 {
                        // Read-only so far; dropping the transaction rolls nothing back.
                        return Ok(SealCount::Others(u32::try_from(others).unwrap_or(u32::MAX)));
                    }
                    // The metadata row is created lazily by whichever writer
                    // comes first, so this upserts like `record_boot` does.
                    tx.execute(
                        "INSERT INTO supervisor_meta (id, sealed) VALUES (?1, 1) \
                         ON CONFLICT(id) DO UPDATE SET sealed = 1",
                        rusqlite::params![META_ROW_ID],
                    )
                    .context("recording the seal")?;
                    tx.commit().context("committing the seal")?;
                    Ok(SealCount::Sealed)
                },
            )
            .await
    }

    /// Read this host's identity, minting and persisting a fresh UUIDv4 on
    /// the row's first read — R-VDHBP's promise that a supervisor's
    /// identity is "generated by its supervisor at install time" and, per
    /// the same passage, immutable thereafter. Idempotent across any number
    /// of calls, in this process or any other: a supervisor calls this once
    /// at construction (`Supervisor::new`) and every later hello just
    /// reports the field that call already resolved, but a second caller —
    /// a test asserting stability, or two supervisors racing to open a
    /// genuinely fresh database — reads back the SAME identity rather than
    /// minting a second one.
    ///
    /// Callers must hold the state directory's exclusivity
    /// (`service::StateDirOwnership`) before calling this — minting is a
    /// durable write, and a process without the claim has no standing to
    /// perform one (see `Supervisor::host_identity`'s own docs). A
    /// claimless process calls [`Self::read_host_identity`] instead, which
    /// never mints.
    ///
    /// The database, not this process, is the source of truth for whether
    /// minting has happened: wiping the state directory (and therefore this
    /// database) is indistinguishable from a genuine first run, which is
    /// exactly R-VDHBP's reinstall semantics — a fresh install gets a fresh
    /// identity because nothing durable says otherwise.
    ///
    /// Minting commits at least at FULL synchronous durability before returning,
    /// though ordinary WAL writes use NORMAL. A helm can persist the reported
    /// identity independently; losing only this database's copy after that
    /// would make an intact install look replaced and can brick desktop startup.
    /// An already stored identity needs no write or durability change.
    ///
    /// The identity is an OPAQUE token: every consumer compares it for
    /// equality only, and nothing anywhere parses it as a UUID even though
    /// minting happens to use one. A row hand-edited to some other non-NULL
    /// string is therefore served as-is, not rejected — the panel that
    /// settled this deliberately rejected read-back validation (checking
    /// the stored value still parses as a UUID before trusting it): a
    /// human editing this row already has full filesystem access to the
    /// database, so validation would only ever catch accidental corruption,
    /// and this build has no story for repairing a corrupted identity
    /// short of a fresh install anyway — a startup failure over a value
    /// this function never needed to understand in the first place would
    /// be a worse outcome than simply serving what is there.
    ///
    /// The write is a conditional upsert (`... WHERE host_identity IS
    /// NULL`), not an unconditional one, which is the mechanism behind
    /// "never regenerated while the row exists": if some other writer won
    /// the race between this call's read and its write, the condition
    /// simply matches nothing and this call's own candidate UUID is
    /// discarded — the trailing `SELECT` below reports whatever actually
    /// landed, never the value this call merely proposed. There is no
    /// transaction spanning the leading read and the write below it — they
    /// are two separate statements, and both racers' leading reads can
    /// equally well observe `NULL`. What actually decides the race is
    /// SQLite's own single-writer serialization of the CONDITIONAL WRITE
    /// itself: only one of the two `INSERT ... ON CONFLICT ... WHERE`
    /// statements can be the one whose `WHERE` clause still matches, so
    /// exactly one candidate lands, and the trailing re-`SELECT` — run
    /// fresh by BOTH callers, after their own write attempt — is what lets
    /// each one observe the actual winner rather than trust its own
    /// (possibly losing) candidate.
    pub async fn ensure_host_identity(&self) -> anyhow::Result<String> {
        self.conn
            .call(
                "host identity mint task panicked",
                move |conn: &mut Connection| -> anyhow::Result<String> {
                    let existing: Option<Option<String>> = conn
                        .query_row(
                            "SELECT host_identity FROM supervisor_meta WHERE id = ?1",
                            rusqlite::params![META_ROW_ID],
                            |r| r.get(0),
                        )
                        .optional()
                        .context("reading stored host identity")?;
                    if let Some(Some(id)) = existing {
                        return Ok(id);
                    }
                    // The helm may persist this value independently. Losing the
                    // supervisor's copy afterwards would change the host's identity
                    // and can prevent the desktop app from starting. Only minting
                    // needs this barrier; an existing identity remains a read.
                    crate::db::with_full_sync(conn, |conn| {
                        let candidate = uuid::Uuid::new_v4().to_string();
                        conn.execute(
                            "INSERT INTO supervisor_meta (id, host_identity) VALUES (?1, ?2) \
                     ON CONFLICT(id) DO UPDATE SET host_identity = excluded.host_identity \
                     WHERE supervisor_meta.host_identity IS NULL",
                            rusqlite::params![META_ROW_ID, candidate],
                        )
                        .context("minting host identity")?;
                        // The conditional write may have lost to another connection.
                        // Return its winner, never this call's proposed identity.
                        conn.query_row(
                            "SELECT host_identity FROM supervisor_meta WHERE id = ?1",
                            rusqlite::params![META_ROW_ID],
                            |r| r.get(0),
                        )
                        .context("reading back host identity after minting")
                    })
                },
            )
            .await
    }

    /// Read this host's identity WITHOUT minting one — `Ok(None)` when the
    /// row has never been written, rather than the fresh UUID
    /// `ensure_host_identity` would conjure and persist.
    ///
    /// For the one caller with no standing to mint: a claimless supervisor
    /// (`Supervisor::new_with_seams`, when `StateDirOwnership::claim`
    /// returned `None`) must not perform ANY durable write — see
    /// `Supervisor::host_identity`'s own docs for why minting here would be
    /// exactly that write, smuggled in as a side effect of merely reading a
    /// value for its own hello. A claimless process still reports whatever
    /// identity is already there (so a losing racer's clients see the same
    /// value the eventual owner will), but leaves the row alone — including
    /// leaving it `NULL` — when nothing has been minted yet.
    pub async fn read_host_identity(&self) -> anyhow::Result<Option<String>> {
        self.conn
            .call(
                "host identity read task panicked",
                move |conn: &mut Connection| -> anyhow::Result<Option<String>> {
                    let stored: Option<Option<String>> = conn
                        .query_row(
                            "SELECT host_identity FROM supervisor_meta WHERE id = ?1",
                            rusqlite::params![META_ROW_ID],
                            |r| r.get(0),
                        )
                        .optional()
                        .context("reading stored host identity")?;
                    Ok(stored.flatten())
                },
            )
            .await
    }

    /// Read the ownership record without claiming an unowned host.
    pub(crate) async fn read_helm_owner(&self) -> anyhow::Result<Option<StoredHelmOwner>> {
        self.conn
            .call("helm owner read task panicked", |conn: &mut Connection| {
                conn.query_row(
                    "SELECT helm_owner_id, helm_owner_tag, helm_owner_revision, helm_last_connected_at
                     FROM supervisor_meta WHERE id = ?1 AND helm_owner_id IS NOT NULL",
                    [META_ROW_ID],
                    |row| {
                        Ok(StoredHelmOwner {
                            id: row.get(0)?,
                            tag: row.get(1)?,
                            revision: row.get(2)?,
                            last_connected_at: row.get(3)?,
                        })
                    },
                )
                .optional()
                .context("reading stored helm owner")
            })
            .await
    }

    /// Record an admitted host connection. The caller serializes admission
    /// with the live links so changing the record and displacing the former
    /// owner are one decision. A new owner is durable before it is admitted.
    pub(crate) async fn record_helm_connection(
        &self,
        owner: farhelm_proto::HelmIdentity,
        revision: String,
        changes_owner: bool,
    ) -> anyhow::Result<()> {
        self.conn
            .call(
                "helm owner write task panicked",
                move |conn: &mut Connection| {
                    let write = |conn: &Connection| {
                        conn.execute(
                            "INSERT INTO supervisor_meta
                             (id, helm_owner_id, helm_owner_tag, helm_owner_revision, helm_last_connected_at)
                         VALUES (?1, ?2, ?3, ?4, ?5)
                         ON CONFLICT(id) DO UPDATE SET
                             helm_owner_id = excluded.helm_owner_id,
                             helm_owner_tag = excluded.helm_owner_tag,
                             helm_owner_revision = excluded.helm_owner_revision,
                             helm_last_connected_at = excluded.helm_last_connected_at",
                        rusqlite::params![META_ROW_ID, owner.id, owner.tag, revision, now_unix()],
                        )
                        .context("recording helm connection")?;
                        Ok(())
                    };
                    if changes_owner {
                    let mut committed = false;
                    let result = crate::db::with_full_sync(conn, |conn| {
                        write(conn)?;
                        committed = true;
                        Ok(())
                    });
                    // A failure restoring the connection's previous SQLite
                    // setting leaves the owner write committed. Admission
                    // must still retire the old links in that case.
                    if committed && let Err(error) = &result {
                        tracing::warn!(%error, "helm owner committed with SQLite sync still raised");
                        return Ok(());
                    }
                    result
                    } else {
                        write(conn)
                    }
                },
            )
            .await
    }

    /// Store `boot_id` and — when `interrupt_live` — convert every session
    /// that was still live (launching, running, or with a stop in flight)
    /// to [`LastOutcome::Interrupted`], in ONE transaction.
    ///
    /// A stop that was mid-sweep when the host went down is interrupted
    /// like any other live session: the reboot destroyed the evidence of
    /// whether the kill ever landed, and inventing "stopped by user" for
    /// it would be a claim about a process nothing observed. Sessions
    /// already `Exited` or `Error` keep their outcome and metadata. Every
    /// retained launch gains `launch_boot_ended` proof in this transaction,
    /// because none of its old-boot writers can survive. Negative reads still
    /// happen before caching, and this proof survives later same-boot reloads.
    /// First-boot adoption establishes no such fact.
    ///
    /// The atomicity is the entire contract, and PLAN_M3.md item 2 spells
    /// out the failure it exists to exclude: were the boot id committed
    /// first and the conversion second, a crash in between would leave the
    /// next startup comparing against the ALREADY-UPDATED id, concluding
    /// same-boot, and probing sessions whose terminals a reboot had
    /// already destroyed — every one of them silently misclassified as
    /// exited-unknown rather than interrupted, permanently. Rolling both
    /// back together instead means the next startup simply sees the old id
    /// again and redoes the whole conversion.
    ///
    /// `fault` is the injection point that makes that boundary testable;
    /// see [`BootTxFault`]. Production passes `None`.
    ///
    /// `sentinel_overrides` is PLAN_M3.md item 3's supersession of this
    /// same conversion: a row about to be blanket-converted to
    /// `Interrupted` may instead have a launch sentinel on disk proving
    /// its agent never started at all, and "never started" outranks "lost
    /// to a reboot" (`Transition::apply`'s docs on `SentinelError`).
    ///
    /// A later [`Transition::SentinelError`] would correct an `Interrupted`
    /// row too, so this is not the only chance to get it right. What the
    /// override buys is that `Error` is written together with the new boot
    /// id, so nobody sees the wrong status in between:
    ///
    /// - A crash right after this transaction cannot leave the row stored as
    ///   `Interrupted` until a later startup or background pass reads the
    ///   sentinel.
    /// - A directly integrated agent never lists as `Interrupted` between
    ///   the reload and the background pass that finds its host gone and
    ///   reads the sentinel. The reload itself rereads the sentinels of
    ///   terminal agents only.
    ///
    /// This method applies each override first (flipping that row straight
    /// to `error`), and the blanket `UPDATE`'s
    /// `WHERE outcome_state IN (...)` then simply no longer matches it — no
    /// `NOT IN` clause needed, because the row already left the states that
    /// clause selects. A crash between the overrides and the blanket update
    /// rolls the whole transaction back with the rest of `record_boot`'s
    /// atomicity guarantee, so the next startup simply redoes both steps
    /// together. Empty for every caller that is not converting a reboot
    /// (`interrupt_live == false`) or has no sentinel-bearing rows to
    /// override.
    pub async fn record_boot(
        &self,
        boot_id: &str,
        interrupt_live: bool,
        sentinel_overrides: HashMap<String, String>,
        fault: Option<BootTxFault>,
    ) -> anyhow::Result<()> {
        let boot_id = boot_id.to_string();
        self.conn
            .call(
                "boot record task panicked",
                move |conn: &mut Connection| -> anyhow::Result<()> {
                    let tx = conn.transaction().context("beginning boot transaction")?;
                    tx.execute(
                        "INSERT INTO supervisor_meta (id, boot_id) VALUES (?1, ?2) \
                 ON CONFLICT(id) DO UPDATE SET boot_id = excluded.boot_id",
                        rusqlite::params![META_ROW_ID, boot_id],
                    )
                    .context("storing boot id")?;
                    if interrupt_live {
                        // Even already-exited rows lose their possible evidence
                        // writers in a reboot. Persist this with the boot id, or
                        // the next same-boot startup would lose that proof.
                        tx.execute("UPDATE sessions SET launch_boot_ended = 1", [])
                            .context("recording launch boot finality")?;
                        // Sentinel overrides FIRST: each affected row leaves the
                        // 'launching'/'running'/'stop_requested' states before the
                        // blanket UPDATE below ever runs, which is what makes the
                        // two statements mutually exclusive without an explicit
                        // `NOT IN` — see this method's own docs.
                        for (id, detail) in &sentinel_overrides {
                            tx.execute(
                                "UPDATE sessions SET outcome_state = 'error', exit_code = NULL, \
                         annotation = NULL, error_detail = ?2 \
                         WHERE id = ?1 \
                         AND outcome_state IN ('launching', 'running', 'stop_requested')",
                                rusqlite::params![id, detail],
                            )
                            .context("applying a sentinel override ahead of the boot conversion")?;
                        }
                        // The fault seam's exact position: after the overrides have
                        // been applied, before the blanket conversion runs — see
                        // `BootTxFault`'s own docs for why this specific boundary
                        // is the one worth a dedicated injection point.
                        if let Some(fault) = fault {
                            fault()?;
                        }
                        tx.execute(
                            "UPDATE sessions SET outcome_state = 'interrupted', exit_code = NULL, \
                     annotation = NULL, error_detail = NULL \
                     WHERE outcome_state IN ('launching', 'running', 'stop_requested')",
                            [],
                        )
                        .context("converting live sessions to interrupted")?;
                    }
                    tx.commit().context("committing boot transaction")?;
                    Ok(())
                },
            )
            .await
    }

    /// Remove a session's row, if any. Deleting an id with no matching row
    /// is success, not an error — `DELETE` affecting zero rows is simply
    /// what SQLite already does, not a promise this module has to keep on
    /// the product spec's behalf — and the supervisor's delete handler relies on
    /// exactly that to call this unconditionally rather than checking
    /// existence first (a check-then-delete would just be a second query
    /// racing nothing, since this connection is already serialized
    /// through one mutex).
    ///
    /// This is the CREATE-ROLLBACK delete, not the user-facing one. A supplied
    /// failure settlement keeps the original refusal for 24 hours, including
    /// for a spawn. No settlement preserves pending recovery evidence rather
    /// than guessing whether an interrupted launch reached its terminal.
    ///
    /// The reservation change rides the SAME transaction as the removal.
    /// `None` touches no reservation, whether the attempt was keyed or not.
    /// Memberships are removed atomically too, but a last reference to a
    /// non-retired checkout refuses the entire rollback. Such a row is evidence
    /// for explicit cleanup; removing it would orphan the allocation. Proven
    /// pre-mkdir failures use `rollback_pre_mkdir_create` instead.
    pub async fn delete_session(
        &self,
        id: &str,
        settlement: Option<Settlement>,
    ) -> anyhow::Result<()> {
        self.rollback_delete(id, settlement, false).await.map(drop)
    }

    /// [`delete_session`](Self::delete_session) for a refused create retry,
    /// only while the row is still the untouched attempt: its reservation
    /// still `Pending` for this session, and the row (if any) without a sign
    /// of a launch ([`shows_no_launch`], R-DS43B). Returns `false`, having
    /// changed nothing, when that check fails. The store sees only the row's
    /// signs. The caller checks the launch records first (R-DS43B).
    ///
    /// The pending reservation alone doesn't mean that nothing ran: a launch
    /// whose confirmation was never recorded leaves it pending too, and the
    /// session may have been used since. The retry also holds no lifecycle
    /// lock, so a Restart can run first; it opens generation 1
    /// (`begin_relaunch`) and leaves the reservation pending as well. Checking
    /// in the deleting transaction keeps either from losing the session's row.
    pub async fn delete_untouched_retry(&self, settlement: Settlement) -> anyhow::Result<bool> {
        let id = settlement.session_id.clone();
        self.rollback_delete(&id, Some(settlement), true).await
    }

    /// The one rollback transaction behind both deletes above.
    async fn rollback_delete(
        &self,
        id: &str,
        settlement: Option<Settlement>,
        untouched_only: bool,
    ) -> anyhow::Result<bool> {
        let id = id.to_string();
        self.conn.call("session delete task panicked", move |conn: &mut Connection| -> anyhow::Result<bool> {
            let tx = conn
                .transaction()
                .context("beginning the launch rollback transaction")?;
            let key = settlement.as_ref().map_or("", |s| s.intent_key.as_str());
            if untouched_only {
                let pending: bool = tx.query_row(
                    "SELECT EXISTS(SELECT 1 FROM create_reservations \
                       WHERE intent_key = ?1 AND session_id = ?2 AND state = 'pending')",
                    [key, id.as_str()], |row| row.get(0),
                ).context("checking the retried attempt is still pending")?;
                let untouched = tx.query_row(
                    "SELECT outcome_state, terminal_address, conversation_source, generation \
                     FROM sessions WHERE id = ?1",
                    [&id],
                    |row| Ok(shows_no_launch(
                        &row.get::<_, String>(0)?,
                        &row.get::<_, String>(1)?,
                        row.get::<_, Option<String>>(2)?.as_deref(),
                        row.get(3)?,
                    )),
                ).optional().context("checking the retried attempt is untouched")?;
                // No row at all leaves no session to lose; the refusal still settles.
                if !pending || !untouched.unwrap_or(true) {
                    return Ok(false);
                }
            }
            // Ordinary rollback may remove a borrower, but cannot discard
            // the last reference to an allocation whose filesystem outcome
            // still needs explicit archival or reconciliation.
            let last_reference: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM working_copy_members m \
                 JOIN working_copies w ON w.id = m.working_copy_id \
                 WHERE m.session_id = ?1 AND w.allocation_state != 'retired' \
                 AND NOT EXISTS(SELECT 1 FROM working_copy_members other \
                   WHERE other.working_copy_id = m.working_copy_id AND other.session_id != ?1))",
                [&id], |row| row.get(0),
            ).context("checking ownership evidence before launch rollback")?;
            if last_reference {
                anyhow::bail!("launch rollback would discard the checkout's last reference; retained for explicit cleanup");
            }
            tx.execute("DELETE FROM working_copy_members WHERE session_id = ?1", [&id])
                .context("removing the rolled-back session's memberships")?;
            tx.execute("DELETE FROM sessions WHERE id = ?1", rusqlite::params![id])
                .context("deleting session row")?;
            if let Some(settlement) = &settlement {
                // Rollback proves this attempt failed; it is not the user's
                // Delete. Keep the refusal for the same bounded replay window
                // as validation failures that never acquired a session row.
                settle_within(&tx, settlement)?;
            }
            tx.commit().context("committing the launch rollback")?;
            Ok(true)
        })
.await
    }

    /// Remove an orphaned pending or successful session-lifetime claim.
    ///
    /// The absence check and deletion are one SQLite statement, closing
    /// the replay-versus-delete race: either the child still exists and
    /// this does nothing, or the key is free before a fresh claim begins.
    /// Failed rows without a session are refusals and survive replay until
    /// the separate 24-hour prune; absence alone must not free those keys.
    pub async fn prune_orphaned_bounded_reservation(
        &self,
        intent_key: &str,
        session_id: &str,
    ) -> anyhow::Result<bool> {
        let intent_key = intent_key.to_string();
        let session_id = session_id.to_string();
        self.conn
            .call(
                "bounded-reservation prune task panicked",
                move |conn: &mut Connection| -> anyhow::Result<bool> {
                    let removed = conn
                        .execute(
                            "DELETE FROM create_reservations
                     WHERE intent_key = ?1 AND session_id = ?2
                       AND dedup_scope = 'session_lifetime' AND state != 'failed'
                       AND NOT EXISTS (SELECT 1 FROM sessions WHERE id = ?2)",
                            rusqlite::params![intent_key, session_id],
                        )
                        .context("pruning an orphaned bounded reservation")?;
                    Ok(removed != 0)
                },
            )
            .await
    }

    /// Load every persisted session, for `Supervisor::reload_sessions`
    /// (called both from construction and again from `serve`) to turn into
    /// `SessionEntry`s — live if its host still runs, terminal-
    /// less (the restart gap) otherwise. Order is unspecified; the
    /// in-memory map this feeds is keyed by id anyway.
    pub async fn load_all(&self) -> anyhow::Result<Vec<StoredSession>> {
        self.conn
            .call(
                "session load task panicked",
                move |conn: &mut Connection| -> anyhow::Result<Vec<StoredSession>> {
                    let mut stmt = conn
                        .prepare_cached(&format!("SELECT {SESSION_COLUMNS} FROM sessions"))
                        .context("preparing session load query")?;
                    // Two stages, not one: the outcome, kind, and template columns
                    // are reassembled by functions that return `anyhow::Error` for
                    // a corrupt row and so cannot live inside a rusqlite row mapper
                    // (whose error type is rusqlite's own). Collecting the raw
                    // tuples first keeps the refusal-to-guess behavior and its
                    // message intact instead of flattening it into a generic decode
                    // failure.
                    let raw = stmt
                        .query_map([], read_session_columns)
                        .context("querying sessions")?
                        .collect::<Result<Vec<_>, rusqlite::Error>>()
                        .context("decoding session rows")?;
                    raw.into_iter().map(decode_session_row).collect()
                },
            )
            .await
    }
}

/// Record a warning within its caller's atomic operation, retaining the common policy.
/// Codex correction cannot rediscover a lost warning after its pin moves, so it
/// uses this helper before committing adoption. Ordinary warnings use the same
/// sequence, recurrence and bounded-history rules in their own transaction.
fn record_notification_within(
    tx: &rusqlite::Transaction<'_>,
    id: &str,
    generation: i64,
    kind: &str,
    text: &str,
    recorded_at: i64,
    admission: NotificationAdmission,
) -> anyhow::Result<bool> {
    // Each write replaces the text and its copy targets together. In
    // particular a refresh must never leave the previous container IDs.
    let mut dropped = None;
    let mut containers = None;
    let (unless_captured, refresh_changed, unless_ended) = match admission {
        NotificationAdmission::Once { unless_captured } => (unless_captured, false, false),
        NotificationAdmission::HookSilent => (true, false, true),
        NotificationAdmission::ConversationDropped(id) => {
            dropped = Some(id);
            (false, false, false)
        }
        NotificationAdmission::PodmanStopFailed(ids) => {
            containers = Some(serde_json::to_string(&ids)?);
            (false, true, false)
        }
    };
    let reopened = tx.execute(
                        "UPDATE session_notifications SET \
                         seq = (SELECT MAX(seq) + 1 FROM session_notifications WHERE session_id = ?1), \
                         recorded_at = ?4, text = ?5, resolved_at = NULL, \
                         dropped_conversation_id = ?9, podman_container_ids = ?10 \
                         WHERE session_id = ?1 AND generation = ?2 AND kind = ?3 \
                         AND (resolved_at IS NOT NULL OR (?7 AND text <> ?5)) \
                         AND EXISTS (SELECT 1 FROM sessions WHERE id = ?1 AND generation = ?2 \
                                     AND (?6 = 0 OR captured_conversation IS NULL) \
                                     AND (?8 = 0 OR outcome_state IN ('launching', 'running', 'stop_requested')))",
                        rusqlite::params![id, generation, kind, recorded_at, text, unless_captured, refresh_changed, unless_ended, dropped, containers],
                    ).context("refreshing a session notification")?;
    // Reopening adds no row, so it must not trim history.
    if reopened > 0 {
        return Ok(true);
    }
    let added = tx
        .execute(
            "INSERT OR IGNORE INTO session_notifications \
                             (session_id, seq, kind, generation, recorded_at, text, dropped_conversation_id, podman_container_ids) \
                             SELECT ?1, \
                                    COALESCE((SELECT MAX(seq) FROM session_notifications \
                                              WHERE session_id = ?1), 0) + 1, \
                                    ?3, ?2, ?4, ?5, ?8, ?9 \
                             WHERE EXISTS (SELECT 1 FROM sessions \
                                           WHERE id = ?1 AND generation = ?2 \
                                           AND (?6 = 0 OR captured_conversation IS NULL) \
                                           AND (?7 = 0 OR outcome_state IN ('launching', 'running', 'stop_requested')))",
            rusqlite::params![
                id,
                generation,
                kind,
                recorded_at,
                text,
                unless_captured,
                unless_ended,
                dropped,
                containers
            ],
        )
        .context("recording a session notification")?;
    if added > 0 {
        tx.execute(
            "DELETE FROM session_notifications WHERE session_id = ?1 \
                             AND seq NOT IN (SELECT seq FROM session_notifications \
                                             WHERE session_id = ?1 \
                                             ORDER BY seq DESC LIMIT ?2)",
            rusqlite::params![id, farhelm_proto::SESSION_NOTIFICATION_CAP as i64],
        )
        .context("dropping a session's oldest notifications")?;
    }

    Ok(added > 0)
}

/// The create-reservation half of deleting a session, shared by the real
/// delete path ([`SessionStore::delete_session_archiving_memberships`], whose
/// "Reservation settlement" docs carry the rationale) and its test fixture
/// (`SessionStore::delete_session_settling_reservations`, test-only), so the
/// fixture cannot drift from what production deletes do.
///
/// Every key becomes reusable at the same commit that removes its session,
/// including a pending create interrupted by Delete. Legacy scope spellings
/// do not extend the lifetime after an explicit user deletion.
fn settle_create_reservations_for_delete(
    tx: &rusqlite::Transaction<'_>,
    id: &str,
) -> anyhow::Result<()> {
    tx.execute(
        "DELETE FROM create_reservations WHERE session_id = ?1",
        rusqlite::params![id],
    )
    .context("pruning the deleted session's create reservations")?;
    Ok(())
}

/// Refusals protect one day of retries; accepted sessions protect their own life.
const CREATE_REFUSAL_RETENTION_SECS: i64 = 24 * 60 * 60;

/// Delete only expired failures that no retained session still needs to replay.
fn prune_expired_create_refusals(conn: &Connection, now: i64) -> anyhow::Result<()> {
    conn.execute(
        "DELETE FROM create_reservations AS r \
         WHERE r.state = 'failed' AND r.created_at <= ?1 \
         AND NOT EXISTS (SELECT 1 FROM sessions AS s WHERE s.id = r.session_id)",
        [now.saturating_sub(CREATE_REFUSAL_RETENTION_SECS)],
    )
    .context("pruning expired create refusals")?;
    Ok(())
}

/// Apply the accepted one-way lifetime change without changing the database schema.
///
/// Run only under writable-open authority. Existing live rows become bounded,
/// and deleted sessions' successful tombstones disappear permanently. Pending
/// orphan evidence is left intact for reconciliation rather than guessed away.
/// Repeating this on later opens also expires refusals in an otherwise idle host.
fn apply_reservation_retention(conn: &Connection, now: i64) -> anyhow::Result<()> {
    let tx = conn
        .unchecked_transaction()
        .context("beginning create-key retention cleanup")?;
    tx.execute(
        "DELETE FROM create_reservations AS r WHERE r.state = 'created' \
         AND NOT EXISTS (SELECT 1 FROM sessions AS s WHERE s.id = r.session_id)",
        [],
    )
    .context("dropping deleted sessions' legacy retry records")?;
    tx.execute(
        "UPDATE create_reservations SET dedup_scope = 'session_lifetime' \
         WHERE dedup_scope = 'permanent' AND (state = 'failed' \
         OR EXISTS (SELECT 1 FROM sessions WHERE id = create_reservations.session_id))",
        [],
    )
    .context("adopting session lifetime for existing create keys")?;
    prune_expired_create_refusals(&tx, now)?;
    tx.commit()
        .context("committing create-key retention cleanup")
}

/// Prefix of a legacy fingerprint reduced to a digest. Live fingerprints
/// are JSON (see `service::create_fingerprint`), so they never start with it.
const TOMBSTONE_PREFIX: &str = "sha256:";

/// Reconstruct the legacy deletion digest for compatibility matching.
/// A SHA-256 digest of the original still tells a retry of the same
/// request (answered with the deleted session's "gone" error) from a key
/// reused for a different one, without keeping the command line the
/// original holds. New Delete removes the reservation instead of writing one.
///
/// A fresh-checkout fingerprint also keeps a digest of its client identity
/// (`;identity=<hex>`): fresh-checkout reconciliation is asked with the
/// identity alone, not the whole request, and must still refuse a key reused
/// by a different request (see `service`'s `reconcile_github_checkout`).
pub(crate) fn tombstone_fingerprint(fingerprint: &str) -> String {
    // A completed agent retry follows the original request even if a
    // template's prompt changed. Only pending recovery needs that prompt's
    // hash; deletion retains request identity alone, as before prompts existed.
    let request_only = agent_request_parts(fingerprint).map(|(digest, _)| {
        serde_json::to_string(&("agent_request_v1", digest)).expect("request identity serializes")
    });
    let mut tombstone = format!(
        "{TOMBSTONE_PREFIX}{}",
        sha256_hex(request_only.as_deref().unwrap_or(fingerprint))
    );
    if let Some(identity) = fresh_checkout_identity(fingerprint) {
        tombstone.push_str(IDENTITY_MARKER);
        tombstone.push_str(&identity_digest(&identity));
    }
    tombstone
}

/// Split the frozen agent request identity from optional pending-launch text
/// identity. The prompt hash is deliberately absent from a deletion tombstone
/// and from completed replay matching, but required before relaunching pending work.
pub(crate) fn agent_request_parts(fingerprint: &str) -> Option<(String, Option<String>)> {
    if let Ok((tag, digest)) = serde_json::from_str::<(String, String)>(fingerprint)
        && tag == "agent_request_v1"
    {
        return Some((digest, None));
    }
    let (tag, digest, prompt) =
        serde_json::from_str::<(String, String, String)>(fingerprint).ok()?;
    (tag == "agent_prompt_request_v1").then_some((digest, Some(prompt)))
}

/// Separates a fresh-checkout tombstone's identity digest from the rest.
const IDENTITY_MARKER: &str = ";identity=";

/// The digest a fresh-checkout tombstone keeps of a client identity.
pub(crate) fn identity_digest(identity: &str) -> String {
    sha256_hex(identity)
}

/// The identity digest a tombstone keeps, or `None` for one that did not
/// come from a fresh-checkout request.
pub(crate) fn tombstone_identity_digest(tombstone: &str) -> Option<&str> {
    tombstone
        .strip_prefix(TOMBSTONE_PREFIX)?
        .split_once(IDENTITY_MARKER)
        .map(|(_, identity)| identity)
}

/// The client identity of a live fresh-checkout fingerprint, read from its
/// JSON without the service's types.
///
/// Both encodings count: `github_checkout_v4` is what launch kinds write,
/// and `github_checkout_v3` is a reservation left from before them. A v3 row
/// can no longer be recovered, but a legacy digest may still be compared after
/// the upgrade. Its encoded identity lets such a retry still be
/// told the session was deleted (or that the key belongs to another
/// request) rather than getting the generic no-snapshot refusal. Both put
/// the identity at `checkout.client_identity`.
fn fresh_checkout_identity(fingerprint: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(fingerprint).ok()?;
    if !matches!(
        value.get("kind")?.as_str()?,
        "github_checkout_v3" | "github_checkout_v4"
    ) {
        return None;
    }
    Some(
        value
            .get("checkout")?
            .get("client_identity")?
            .as_str()?
            .to_owned(),
    )
}

/// Lowercase hex SHA-256 of `text`.
fn sha256_hex(text: &str) -> String {
    use sha2::Digest as _;
    sha2::Sha256::digest(text.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Whether `fingerprint` is a deleted session's digest rather than a live
/// request (see [`tombstone_fingerprint`]).
pub(crate) fn is_tombstone_fingerprint(fingerprint: &str) -> bool {
    fingerprint.starts_with(TOMBSTONE_PREFIX)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Credential strength is measured on the decoded random payload, not
    /// the encoded string length that base64 formatting can inflate.
    #[farhelm_testtrace::test]
    fn minted_session_credentials_carry_a_32_byte_random_payload() {
        let token = mint_session_token().expect("mint session credential");
        let payload = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .decode(token)
            .expect("minted credential is URL-safe base64");
        assert_eq!(payload.len(), 32);
    }

    /// The v1 schema, verbatim as this crate shipped it before M3 — the
    /// only way to produce a genuine pre-migration database to upgrade,
    /// since `apply_schema` itself no longer knows how to create one.
    /// Copied rather than referenced on purpose: a migration test that
    /// built its "old" fixture from today's code would silently stop
    /// testing the migration the moment today's code changed.
    const V1_SCHEMA: &str = "CREATE TABLE sessions (
             id         TEXT PRIMARY KEY,
             title      TEXT NOT NULL,
             cwd        TEXT NOT NULL,
             invocation TEXT NOT NULL,
             tmux_name  TEXT NOT NULL UNIQUE,
             pane       TEXT NOT NULL,
             created_at INTEGER NOT NULL
         ) STRICT;";

    /// Plant a schema-1 database holding `rows` — an M2-era database as it
    /// would be found on an upgrading host.
    ///
    /// Every column is given a DISTINCT value per row (not a shared
    /// literal), because the migration's contract is that it preserves
    /// data it never mentions: a rebuild-and-copy that dropped or
    /// transposed a column would still pass a check that only looked at
    /// ids.
    fn plant_v1_database(path: &Path, rows: &[(&str, &str, &str)]) {
        let conn = Connection::open(path).expect("create raw db");
        conn.execute_batch(V1_SCHEMA).expect("v1 schema");
        for (index, (id, tmux_name, pane)) in rows.iter().enumerate() {
            conn.execute(
                "INSERT INTO sessions (id, title, cwd, invocation, tmux_name, pane, created_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                rusqlite::params![
                    id,
                    format!("title-{id}"),
                    format!("/work/{id}"),
                    format!("agent --for {id}"),
                    tmux_name,
                    pane,
                    1_700_000_000 + index as i64,
                ],
            )
            .expect("insert v1 row");
        }
        conn.pragma_update(None, "user_version", 1).expect("stamp");
    }

    /// The v6 schema, verbatim as `apply_schema`'s version-1-through-6
    /// migrations leave it — the shape immediately BEFORE PLAN_M6.md item
    /// 2's `supervisor_meta.host_identity` column exists. Written out
    /// directly rather than replayed migration-by-migration from
    /// `V1_SCHEMA`: `sessions` and `create_reservations` are already in
    /// their FINAL (v7) shape here because neither table changes between
    /// v6 and v7 — only `supervisor_meta` does, and this constant's whole
    /// job is to omit exactly the one column that migration adds. Kept
    /// independent of `apply_schema`'s own DDL for the same reason
    /// `V1_SCHEMA` is: a fixture built from today's migration code would
    /// silently stop testing that code the moment it changed.
    const V6_SCHEMA: &str = "CREATE TABLE sessions (
             id            TEXT PRIMARY KEY,
             title         TEXT NOT NULL,
             cwd           TEXT NOT NULL,
             invocation    TEXT NOT NULL,
             tmux_name     TEXT NOT NULL UNIQUE,
             pane          TEXT NOT NULL,
             created_at    INTEGER NOT NULL,
             outcome_state TEXT NOT NULL DEFAULT 'launching',
             exit_code     INTEGER,
             annotation    TEXT,
             error_detail  TEXT,
             agent_kind    TEXT NOT NULL DEFAULT 'generic',
             resume_template       TEXT,
             canonical_cwd         TEXT,
             captured_conversation TEXT,
             captured_record       TEXT,
             capture_ambiguous     INTEGER NOT NULL DEFAULT 0,
             first_input_at        INTEGER,
             generation            INTEGER NOT NULL DEFAULT 0,
             launch_scoped         INTEGER NOT NULL DEFAULT 0
         ) STRICT;
         CREATE TABLE supervisor_meta (
             id      INTEGER PRIMARY KEY CHECK (id = 0),
             boot_id TEXT
         ) STRICT;
         CREATE TABLE create_reservations (
             intent_key   TEXT PRIMARY KEY,
             fingerprint  TEXT NOT NULL,
             state        TEXT NOT NULL,
             session_id   TEXT NOT NULL,
             tmux_name    TEXT NOT NULL,
             error_kind   TEXT,
             error_detail TEXT,
             created_at   INTEGER NOT NULL
         ) STRICT;
         CREATE INDEX create_reservations_pending
             ON create_reservations (session_id) WHERE state = 'pending';";

    /// Plant a schema-6 database with `boot_id` already populated — the
    /// shape a real upgrading host has AFTER PLAN_M3.md item 2's boot-id
    /// tracking has run at least once, but before PLAN_M6.md item 2's
    /// identity column exists. `host_identity_v6_to_v7_migration_*` below
    /// needs exactly this POPULATED starting point: every other migration
    /// test in this module starts `supervisor_meta` empty, which cannot
    /// tell "the migration preserves an existing row" apart from "the
    /// migration merely tolerates a table with no rows at all".
    fn plant_v6_database(path: &Path, boot_id: &str) {
        let conn = Connection::open(path).expect("create raw db");
        conn.execute_batch(V6_SCHEMA).expect("v6 schema");
        conn.execute(
            "INSERT INTO supervisor_meta (id, boot_id) VALUES (0, ?1)",
            rusqlite::params![boot_id],
        )
        .expect("insert v6 supervisor_meta row");
        conn.pragma_update(None, "user_version", 6).expect("stamp");
    }

    /// Plant a schema-7 database holding one session — the shape a host
    /// running the build immediately BEFORE PLAN_M6_75.md item 4 has.
    ///
    /// Built from [`V6_SCHEMA`] plus exactly the one column version 7 adds,
    /// rather than by replaying `apply_schema`: a fixture built from
    /// today's migration code stops testing that code the moment it
    /// changes, which is the same reason `V1_SCHEMA` and `V6_SCHEMA` are
    /// written out by hand.
    ///
    /// The session row is what makes the migration's DATA promise testable:
    /// version 8 adds two nullable columns to a table that already has
    /// rows, and a rebuild-and-copy that dropped or transposed a column
    /// would still pass a schema comparison.
    fn plant_v7_database(path: &Path, session_id: &str) {
        let conn = Connection::open(path).expect("create raw db");
        conn.execute_batch(V6_SCHEMA).expect("v6 schema");
        conn.execute_batch("ALTER TABLE supervisor_meta ADD COLUMN host_identity TEXT;")
            .expect("v7 column");
        conn.execute(
            "INSERT INTO sessions (id, title, cwd, invocation, tmux_name, pane, created_at, \
             outcome_state, agent_kind, resume_template) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'running', 'claude', ?8)",
            rusqlite::params![
                session_id,
                format!("title-{session_id}"),
                "/work",
                "claude",
                format!("fh-{session_id}"),
                "%0",
                1_700_000_000_i64,
                // An integrated kind must carry a placeholder-bearing
                // template or the row is refused at load — the same
                // invariant a create enforces, so the fixture has to
                // satisfy it to be a realistic pre-migration row at all.
                r#"["claude","--resume","{conversation}"]"#,
            ],
        )
        .expect("insert v7 session row");
        conn.pragma_update(None, "user_version", 7).expect("stamp");
    }

    /// Plant the last pre-spawn schema with two credential-less sessions.
    ///
    /// Written from the older schema fixtures and the historical DDL, not
    /// from today's migration, so a credential-minting regression cannot
    /// accidentally update both the implementation and its starting point.
    fn plant_v9_database(path: &Path) {
        let conn = Connection::open(path).expect("create raw db");
        conn.execute_batch(V6_SCHEMA).expect("v6 schema");
        conn.execute_batch(
            "ALTER TABLE supervisor_meta ADD COLUMN host_identity TEXT;
             ALTER TABLE sessions ADD COLUMN source_profile_id TEXT;
             ALTER TABLE sessions ADD COLUMN source_profile_name TEXT;
             ALTER TABLE create_reservations
                 ADD COLUMN dedup_scope TEXT NOT NULL DEFAULT 'permanent';",
        )
        .expect("v7 through v9 columns");
        conn.execute_batch(
            "CREATE TABLE profiles (
                 id TEXT PRIMARY KEY,
                 name TEXT NOT NULL,
                 invocation TEXT NOT NULL,
                 agent_kind TEXT NOT NULL,
                 resume_template TEXT
             ) STRICT;",
        )
        .expect("v8 profile catalog");
        for (index, id) in ["old-a", "old-b"].into_iter().enumerate() {
            conn.execute(
                "INSERT INTO sessions (id, title, cwd, invocation, tmux_name, pane, created_at, \
                 outcome_state, agent_kind) \
                 VALUES (?1, ?1, '/work', 'agent', ?2, ?3, ?4, 'running', 'generic')",
                rusqlite::params![
                    id,
                    format!("fh-{id}"),
                    format!("%{index}"),
                    1_700_000_000_i64 + index as i64,
                ],
            )
            .expect("insert v9 session");
        }
        conn.pragma_update(None, "user_version", 9).expect("stamp");
    }

    /// A store on a fresh temp database, with the temp directory returned
    /// alongside it because dropping it would delete the database out from
    /// under the store.
    async fn fresh_store() -> (tempfile::TempDir, SessionStore) {
        let dir = tempfile::tempdir().expect("tempdir");
        let store = SessionStore::open(&dir.path().join("supervisor.db"), true)
            .await
            .expect("open");
        (dir, store)
    }

    /// Seed a session in the shape a confirmed launch leaves behind: a
    /// terminal address and `Running`. The starting point for every transition test,
    /// since that is the state a real session spends its life in.
    async fn insert_running(store: &SessionStore, id: &str) {
        insert_running_with_scope(store, id, false).await;
    }

    /// Give the direct agent a launch selector so even a saved pair
    /// with no model has a different meaning from the original launch.
    fn direct_launching_row(id: &str) -> StoredSession {
        let mut row = launching_row(id);
        row.terminal_kind = TerminalKind::AgentHost;
        row.launch = farhelm_proto::SessionLaunch::Agent {
            selection: farhelm_proto::LaunchSelection {
                guarded_reviewer: None,
                harness: farhelm_proto::LaunchHarness::AntigravityAcp,
                custom_agent: None,
                model: Some("original".into()),
                effort: None,
                permissions: Some(farhelm_proto::LaunchPermission::Yolo),
                permission_flags: None,
                wrapper_prefix: None,
                container: None,
                workspace_trust: None,
            },
            start: vec![
                "agy".into(),
                "acp".into(),
                "--dangerously-skip-permissions".into(),
            ],
            resume: None,
            custom_reporting: None,
        };
        row
    }

    /// Upgrade must leave old sessions using their launch selectors. Once
    /// saved, even a pair of absent IDs overrides those selectors until
    /// Restart with. Submitting the very same launch must clear the pair
    /// atomically with the generation change, so a late report from the
    /// old run cannot put it back. Only a definitive abort can do that.
    #[farhelm_testtrace::test]
    async fn schema_43_keeps_direct_choices_until_restart_with() {
        let (dir, store) = fresh_store().await;
        let path = dir.path().join("supervisor.db");
        let id = "direct";
        let row = direct_launching_row(id);
        let launch = row.launch.clone();
        store.insert_session(row, None).await.unwrap();
        drop(store);
        Connection::open(&path)
            .unwrap()
            .execute_batch(
                "ALTER TABLE sessions DROP COLUMN direct_config_overrides;
                 PRAGMA user_version = 42;",
            )
            .unwrap();
        assert!(
            !column_names(&path, "sessions")
                .iter()
                .any(|name| name == "direct_config_overrides")
        );
        let store = SessionStore::open(&path, true).await.unwrap();
        assert_eq!(
            store
                .conn
                .lock()
                .query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))
                .unwrap(),
            SCHEMA_VERSION
        );
        // Read the column independently of the relaunch result. Returning
        // None while leaving yesterday's choices on disk would look fine
        // until the next Restart.
        let saved = || {
            store
                .conn
                .lock()
                .query_row(
                    "SELECT direct_config_overrides FROM sessions WHERE id = ?1",
                    [id],
                    |row| row.get::<_, Option<String>>(0),
                )
                .unwrap()
                .map(|json| serde_json::from_str::<DirectConfigOverrides>(&json).unwrap())
        };
        let open = async |replacement: Option<&farhelm_proto::SessionLaunch>| {
            claimed(
                store
                    .begin_relaunch_named(
                        id,
                        uncaptured_basis(),
                        false,
                        false,
                        None,
                        replacement,
                        None,
                    )
                    .await
                    .unwrap(),
            )
        };
        assert_eq!(saved(), None);
        let first = open(None).await;
        assert_eq!(first.direct_config_overrides, None);
        let empty = DirectConfigOverrides {
            model: None,
            effort: None,
            accepted_at: 0,
        };
        assert!(
            store
                .record_direct_config_overrides(id, first.generation, &empty)
                .await
                .unwrap()
        );
        assert_eq!(saved().as_ref(), Some(&empty));
        let plain = open(None).await;
        assert_eq!(plain.direct_config_overrides, Some(empty.clone()));
        assert_eq!(saved(), Some(empty.clone()));
        let choices = DirectConfigOverrides {
            model: Some("another".into()),
            effort: Some("high".into()),
            accepted_at: u64::MAX,
        };
        assert!(
            store
                .record_direct_config_overrides(id, plain.generation, &choices)
                .await
                .unwrap()
        );
        assert_eq!(saved().as_ref(), Some(&choices));
        assert_eq!(store.session(id).await.unwrap().unwrap().launch, launch);
        let edited = open(Some(&launch)).await;
        assert_eq!(edited.direct_config_overrides, None);
        assert!(
            !store
                .record_direct_config_overrides(id, plain.generation, &empty)
                .await
                .unwrap()
        );
        assert_eq!(saved(), None);
        assert!(
            store
                .abort_relaunch(id, edited.generation, &edited.prior)
                .await
                .unwrap()
        );
        assert_eq!(saved().as_ref(), Some(&choices));
        let carried = DirectConfigOverrides {
            accepted_at: 0,
            ..choices
        };
        assert_eq!(
            open(None).await.direct_config_overrides,
            Some(carried.clone())
        );
        assert_eq!(saved(), Some(carried));

        let stale = open(Some(&launch)).await;
        assert_eq!(open(None).await.direct_config_overrides, None);
        assert!(
            !store
                .abort_relaunch(id, stale.generation, &stale.prior)
                .await
                .unwrap()
        );
        assert_eq!(saved(), None);
    }

    /// Why: before schema 44, an Error with no address was read as a launch
    /// that never had a host, but a launch whose host still runs can be
    /// recorded in the same shape. Guessing for rows written then would let
    /// Delete and Uninstall treat a running agent as ended (R-N0C8H).
    ///
    /// Specified: a schema 43 database holding a direct agent's Error row
    /// with no address, and another still launching, upgrades to the current
    /// schema with neither marked as having left no host.
    #[farhelm_testtrace::test]
    async fn schema_44_does_not_guess_that_an_older_error_left_no_host() {
        let (dir, store) = fresh_store().await;
        let path = dir.path().join("supervisor.db");
        let mut failed = direct_launching_row("failed");
        failed.outcome = LastOutcome::Error {
            detail: "the launch failed".into(),
        };
        assert!(failed.terminal_address.is_empty(), "premise: no address");
        for row in [failed, direct_launching_row("launching")] {
            store.insert_session(row, None).await.unwrap();
        }
        drop(store);
        Connection::open(&path)
            .unwrap()
            .execute_batch(
                "ALTER TABLE sessions DROP COLUMN failed_before_host;
                 PRAGMA user_version = 43;",
            )
            .unwrap();
        assert!(
            !column_names(&path, "sessions")
                .iter()
                .any(|name| name == "failed_before_host"),
            "premise: the column is gone"
        );

        let store = SessionStore::open(&path, true).await.unwrap();
        assert_eq!(
            store
                .conn
                .lock()
                .query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))
                .unwrap(),
            SCHEMA_VERSION
        );
        for id in ["failed", "launching"] {
            let row = store.session(id).await.unwrap().unwrap();
            assert!(!row.failed_before_host, "{row:?}");
        }
    }

    /// Why: every session lives in the table this step rewrites, and a
    /// session whose stored credential changed could no longer ask Farhelm
    /// for anything. Dropping the parent must cost only the parent.
    ///
    /// Specified: a schema 44 database with one session that has a parent
    /// and one that has none opens at the current schema with the column
    /// gone, and with both rows, credentials included, as they were.
    #[farhelm_testtrace::test]
    async fn schema_45_drops_the_parent_and_nothing_else() {
        let (dir, store) = fresh_store().await;
        let path = dir.path().join("supervisor.db");
        for id in ["child", "root"] {
            store
                .insert_session(direct_launching_row(id), None)
                .await
                .unwrap();
        }
        let snapshot = async |store: &SessionStore| {
            let mut rows = Vec::new();
            for id in ["child", "root"] {
                let row = store.session(id).await.unwrap().expect("row present");
                let token = store.session_token(id).await.unwrap();
                rows.push((row, token.expect("credential present")));
            }
            rows
        };
        let before = snapshot(&store).await;
        drop(store);
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch(
            "ALTER TABLE sessions ADD COLUMN parent TEXT;
             UPDATE sessions SET parent = 'root' WHERE id = 'child';
             PRAGMA user_version = 44;",
        )
        .unwrap();
        assert_eq!(
            conn.query_row(
                "SELECT COUNT(*) FROM sessions WHERE parent = 'root'",
                [],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
            1,
            "premise: one stored session has a parent"
        );
        drop(conn);

        let store = SessionStore::open(&path, true).await.unwrap();
        assert_eq!(
            store
                .conn
                .lock()
                .query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))
                .unwrap(),
            SCHEMA_VERSION
        );
        assert!(
            !column_names(&path, "sessions")
                .iter()
                .any(|name| name == "parent"),
            "the column is gone"
        );
        assert_eq!(snapshot(&store).await, before);
    }

    /// Why: the mark is what lets a failed direct agent read as ended, so it
    /// must describe the row's current launch. Left on through a Restart, it
    /// would call the new agent ended while that agent may run; lost on an
    /// abort, it would leave the retained checkout looking as if an agent
    /// might still be in it (R-N0C8H, R-C0AHZ).
    ///
    /// Specified: retaining a refused create marks the row, in the returned
    /// snapshot and on disk; opening a new launch clears the mark; an abort
    /// of a launch that is no longer the newest leaves it cleared; the
    /// newest launch's abort restores what that launch replaced, which is
    /// the mark only when the replaced row had it.
    #[farhelm_testtrace::test]
    async fn a_retained_refusals_no_host_mark_follows_its_launch() {
        let (_dir, store) = fresh_store().await;
        let id = "refused";
        store
            .insert_session(direct_launching_row(id), None)
            .await
            .unwrap();
        let marked = async || store.session(id).await.unwrap().unwrap().failed_before_host;
        let open = async || {
            claimed(
                store
                    .begin_relaunch_named(id, uncaptured_basis(), false, false, None, None, None)
                    .await
                    .unwrap(),
            )
        };
        let abort = async |claim: &RelaunchClaim| {
            store
                .abort_relaunch(id, claim.generation, &claim.prior)
                .await
                .unwrap()
        };
        assert!(!marked().await, "premise: a launching row is not marked");

        let retained = store
            .settle_create_refusal_retaining_session(id, "no host was started", None, None)
            .await
            .unwrap();
        assert!(retained.failed_before_host);
        assert!(marked().await);

        let first = open().await;
        assert!(!marked().await, "a new launch clears the mark");
        assert!(abort(&first).await);
        assert!(marked().await, "a definitive abort restores the mark");

        let stale = open().await;
        let newer = open().await;
        assert!(!abort(&stale).await, "premise: a newer launch owns the row");
        assert!(!marked().await, "a stale abort restores nothing");
        assert!(abort(&newer).await);
        assert!(
            !marked().await,
            "the launch this one replaced was not known to have left no host"
        );
    }

    /// Why: a create whose supervisor died can be retried after the user
    /// restarted the session, and a Restart that could not confirm its result
    /// leaves the row launching just as the create did. Turning that row into
    /// a failed create would say that nothing of it is left, and Delete would
    /// then end the restarted agent without a warning (R-N0C8H, R-CF6Z6).
    ///
    /// Specified: of two launching sessions with pending creates, one was
    /// moved to generation 1 by a Restart. Refusing its create fails and
    /// leaves its row and its reservation as they were. Refusing the other's,
    /// still at generation 0, retains it as an error with the no-host mark and
    /// settles its reservation as failed. Any skip recorded before the start
    /// must clear with the refusal because no launch was confirmed.
    #[farhelm_testtrace::test]
    async fn a_refused_create_leaves_a_restarted_session_alone() {
        let (_dir, store) = fresh_store().await;
        insert_reserved(&store, "restarted", "restarted-key", "fp").await;
        insert_reserved(&store, "untouched", "untouched-key", "fp").await;
        claimed(
            store
                .begin_relaunch_named(
                    "restarted",
                    uncaptured_basis(),
                    false,
                    false,
                    None,
                    None,
                    None,
                )
                .await
                .unwrap(),
        );
        let before = store.session("restarted").await.unwrap().unwrap();
        assert_eq!(
            (before.generation, &before.outcome),
            (1, &LastOutcome::Launching),
            "premise: the Restart's own launch is unconfirmed"
        );
        let failed = || ReservationOutcome::Failed {
            kind: farhelm_proto::ErrorKind::Conflict,
            message: "refused".into(),
        };
        let refuse = async |id: &str, key: &str| {
            store
                .settle_create_refusal_retaining_session(
                    id,
                    "refused",
                    Some(settlement(key, id, failed())),
                    None,
                )
                .await
        };

        refuse("restarted", "restarted-key")
            .await
            .expect_err("the row is a Restart's, not the refused create's");
        assert_eq!(store.session("restarted").await.unwrap(), Some(before));
        assert_eq!(
            reservation_of(&store, "restarted-key").await.outcome,
            ReservationOutcome::Pending
        );

        let policy = Some(TrackingSkip::HostPolicy);
        store
            .record_persistent_hook_setup(
                "untouched",
                0,
                false,
                &PersistentHookSetup::NotRequested,
                policy,
            )
            .await
            .unwrap();
        assert_eq!(
            store
                .session("untouched")
                .await
                .unwrap()
                .unwrap()
                .tracking_skip,
            policy
        );
        let retained = refuse("untouched", "untouched-key").await.unwrap();
        assert!(matches!(retained.outcome, LastOutcome::Error { .. }));
        assert!(retained.failed_before_host);
        assert_eq!(retained.tracking_skip, None);
        assert_eq!(store.session("untouched").await.unwrap(), Some(retained));
        assert_eq!(
            reservation_of(&store, "untouched-key").await.outcome,
            failed()
        );
    }

    /// After a backup restore, neither adopting a later launch nor undoing
    /// a Restart that kept that launch can attribute the backup's skip to it.
    #[farhelm_testtrace::test]
    async fn a_later_host_never_inherits_the_backups_skip() {
        let (_dir, store) = fresh_store().await;
        for id in ["adopt", "undo"] {
            let mut row = launching_row(id);
            row.tracking_skip = Some(TrackingSkip::HostPolicy);
            store.insert_session(row, None).await.unwrap();
            assert_eq!(
                store.session(id).await.unwrap().unwrap().tracking_skip,
                Some(TrackingSkip::HostPolicy)
            );
        }
        let moved = store
            .adopt_later_launch("adopt", 0, 1, false)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(moved.tracking_skip, None);
        assert_eq!(store.session("adopt").await.unwrap(), Some(moved));

        let mut claim = claimed(
            store
                .begin_relaunch_named(
                    "undo",
                    uncaptured_basis(),
                    false,
                    false,
                    None,
                    None,
                    Some(1),
                )
                .await
                .unwrap(),
        );
        assert_eq!(claim.generation, 2);
        claim.prior.keep_later_host();
        assert!(
            store
                .abort_relaunch("undo", claim.generation, &claim.prior)
                .await
                .unwrap()
        );
        assert_eq!(
            store.session("undo").await.unwrap().unwrap().tracking_skip,
            None
        );
    }

    /// A gap can leave an adopted host reporting choices older than the
    /// ones on disk. Even a repeat of the same choice advances the reply
    /// position. A failed Restart must restore that position for the old
    /// host, while a fresh host gets to start counting from zero.
    #[farhelm_testtrace::test]
    async fn direct_choices_follow_reply_order_within_one_host() {
        let (_dir, store) = fresh_store().await;
        let id = "direct";
        let row = direct_launching_row(id);
        let generation = row.generation;
        store.insert_session(row, None).await.unwrap();
        let save = async |generation, model: &str, accepted_at| {
            store
                .record_direct_config_overrides(
                    id,
                    generation,
                    &DirectConfigOverrides {
                        model: Some(model.into()),
                        effort: None,
                        accepted_at,
                    },
                )
                .await
                .unwrap()
        };
        let restart = async || {
            claimed(
                store
                    .begin_relaunch_named(id, uncaptured_basis(), false, false, None, None, None)
                    .await
                    .unwrap(),
            )
        };
        let latest = u64::MAX - 1;
        assert!(save(generation, "a", latest - 2).await);
        assert!(save(generation, "a", latest).await);
        assert!(!save(generation, "b", latest - 1).await);
        assert!(!save(generation, "b", latest).await);

        let failed = restart().await;
        let carried = failed.direct_config_overrides.unwrap();
        assert_eq!(carried.model.as_deref(), Some("a"));
        assert_eq!(carried.accepted_at, 0);
        assert!(
            store
                .abort_relaunch(id, failed.generation, &failed.prior)
                .await
                .unwrap()
        );
        assert!(!save(failed.generation, "b", latest).await);
        assert!(save(failed.generation, "b", latest + 1).await);

        let fresh = restart().await;
        assert_eq!(
            fresh.direct_config_overrides.unwrap().model.as_deref(),
            Some("b")
        );
        assert!(save(fresh.generation, "a", 1).await);
        assert_eq!(restart().await.direct_config_overrides.unwrap(), carried);
    }

    /// Why: an older database put back from a backup has a session at the
    /// launch before its last Restart. The reload moves it to the one that
    /// runs, and what the row recorded about the earlier launch must not
    /// describe that one: a report admitted on the old launch's proof, or an
    /// agent called gone on the old launch's mark, would act on the wrong run
    /// (R-N0C8H). Only the row that was read may be moved, since another
    /// writer's launch is newer evidence. The saved model and effort go too:
    /// the running agent reports the pair it was started with at position
    /// zero, which could never replace a stored one (R-ZRWZT).
    ///
    /// Specified: a row at launch 0 with every mark of its launch set and a
    /// saved pair at position 5. Moving it from launch 1 changes nothing and
    /// says so. Moving it from launch 0 to launch 2 returns the stored row:
    /// launching with no address, at launch 2, recorded as scoped, with the
    /// launch's marks cleared and everything else as it was, the conversation
    /// and launch settings included. A pair reported at position zero is then
    /// saved, and the next Restart carries it.
    #[farhelm_testtrace::test]
    async fn a_row_moves_to_a_later_launch_only_from_the_one_that_was_read() {
        let (_dir, store) = fresh_store().await;
        let id = "restored";
        store
            .insert_session(
                StoredSession {
                    outcome: LastOutcome::Error {
                        detail: "the launch failed".into(),
                    },
                    terminal_address: "ABCDEFGH".into(),
                    captured_conversation: Some("pi:c-1".into()),
                    omp_reporter_asset: Some("reporter".into()),
                    omp_launch_program: Some("omp".into()),
                    launch_hooked: true,
                    launch_boot_ended: true,
                    failed_before_host: true,
                    ..direct_launching_row(id)
                },
                None,
            )
            .await
            .unwrap();
        let before = store.session(id).await.unwrap().unwrap();
        assert!(
            before.launch_hooked && before.launch_boot_ended && before.failed_before_host,
            "premise: the row keeps its launch's marks: {before:?}"
        );
        let pair = |model: &str, accepted_at| DirectConfigOverrides {
            model: Some(model.into()),
            effort: None,
            accepted_at,
        };
        assert!(
            store
                .record_direct_config_overrides(id, 0, &pair("old", 5))
                .await
                .unwrap()
        );

        let stale = store.adopt_later_launch(id, 1, 2, true).await.unwrap();
        assert_eq!(stale, None, "the row was not at launch 1");
        assert_eq!(store.session(id).await.unwrap().as_ref(), Some(&before));

        let moved = store.adopt_later_launch(id, 0, 2, true).await.unwrap();
        assert_eq!(
            moved,
            Some(StoredSession {
                outcome: LastOutcome::Launching,
                terminal_address: String::new(),
                generation: 2,
                launch_scoped: true,
                omp_reporter_asset: None,
                omp_launch_program: None,
                launch_hooked: false,
                tracking_skip: None,
                launch_boot_ended: false,
                failed_before_host: false,
                handoff_marker_expected: true,
                persistent_hook_setup: Default::default(),
                ..before
            })
        );
        assert_eq!(store.session(id).await.unwrap(), moved);

        assert!(
            store
                .record_direct_config_overrides(id, 2, &pair("running", 0))
                .await
                .unwrap(),
            "the running agent's pair, at position zero, is saved"
        );
        let basis = OfferBasis {
            captured_conversation: moved.unwrap().captured_conversation,
            capture_ownership_version: 0,
        };
        let restarted = claimed(
            store
                .begin_relaunch_named(id, basis, false, false, None, None, None)
                .await
                .unwrap(),
        );
        assert_eq!(restarted.direct_config_overrides, Some(pair("running", 0)));
    }

    /// An undo must recover the user's settings without reviving the
    /// backup's proof that no host survived. That proof describes another run.
    #[farhelm_testtrace::test]
    async fn undo_with_a_later_host_clears_both_finality_marks() {
        let (_dir, store) = fresh_store().await;
        let id = "restored";
        store
            .insert_session(
                StoredSession {
                    outcome: LastOutcome::Error {
                        detail: "earlier failure".into(),
                    },
                    terminal_address: "ABCDEFGH".into(),
                    captured_conversation: Some("pi:c-1".into()),
                    launch_boot_ended: true,
                    failed_before_host: true,
                    ..direct_launching_row(id)
                },
                None,
            )
            .await
            .unwrap();
        let choices = DirectConfigOverrides {
            model: Some("chosen".into()),
            effort: Some("high".into()),
            accepted_at: 0,
        };
        assert!(
            store
                .record_direct_config_overrides(id, 0, &choices)
                .await
                .unwrap()
        );
        let before = store.session(id).await.unwrap().unwrap();
        assert!(before.failed_before_host && before.launch_boot_ended);
        let basis = OfferBasis {
            captured_conversation: before.captured_conversation.clone(),
            capture_ownership_version: before.capture_ownership_version,
        };
        let mut claim = claimed(
            store
                .begin_relaunch_named(
                    id,
                    basis.clone(),
                    false,
                    true,
                    None,
                    Some(&before.launch),
                    Some(1),
                )
                .await
                .unwrap(),
        );
        assert_eq!(claim.generation, 2);
        claim.prior.keep_later_host();
        assert!(
            store
                .abort_relaunch(id, claim.generation, &claim.prior)
                .await
                .unwrap()
        );
        let row = store.session(id).await.unwrap().unwrap();
        assert_eq!(row.outcome, LastOutcome::Launching);
        assert!(
            row.terminal_address.is_empty() && !row.failed_before_host && !row.launch_boot_ended
        );
        assert_eq!(row.launch, before.launch);
        assert_eq!(row.captured_conversation, before.captured_conversation);
        let next = claimed(store.begin_relaunch(id, basis, false).await.unwrap());
        assert_eq!(next.direct_config_overrides, Some(choices));
    }

    /// Restart with's launch is stored with the generation that will run it,
    /// and only a definitive abort of that same generation takes it back.
    ///
    /// Why: report admission reads the launch's conversation-reporting
    /// setting from this row, so the replacement has to be there before its
    /// program can report, and a Restart with that started nothing must leave
    /// the session's settings as they were. Spec: opening a generation with a
    /// replacement launch stores it (with the derived invocation and resume
    /// template) in the same transaction; aborting that generation restores
    /// the previous launch; an abort fenced out by a newer generation changes
    /// nothing, so the launch stays the replacement that newer run kept; and a
    /// relaunch without a replacement, aborted, leaves the launch alone.
    #[farhelm_testtrace::test]
    async fn restart_with_launch_is_stored_with_its_generation_and_restored_by_its_abort() {
        let (_dir, store) = fresh_store().await;
        let id = "restart-with-launch";
        insert_running(&store, id).await;
        let read = || async {
            store
                .session(id)
                .await
                .expect("read the row")
                .expect("the row exists")
        };
        let before = read().await;
        let selection = farhelm_proto::LaunchSelection {
            guarded_reviewer: None,
            custom_agent: None,
            permission_flags: None,
            harness: farhelm_proto::LaunchHarness::Claude,
            model: None,
            effort: None,
            permissions: Some(farhelm_proto::LaunchPermission::Yolo),
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        };
        let replacement = farhelm_proto::SessionLaunch::from_pre_launch_kinds(
            "claude --dangerously-skip-permissions",
            farhelm_proto::AgentKind::Claude,
            Some(vec![
                "claude".to_string(),
                "--resume".to_string(),
                crate::agent_kind::CONVERSATION_PLACEHOLDER.to_string(),
            ]),
            Some(selection),
        );
        assert_ne!(before.launch, replacement, "premise: the launch changes");

        let open = async |launch: Option<&farhelm_proto::SessionLaunch>| {
            claimed(
                store
                    .begin_relaunch_named(id, uncaptured_basis(), false, false, None, launch, None)
                    .await
                    .expect("open a generation"),
            )
        };
        let claim = open(Some(&replacement)).await;
        let opened = read().await;
        assert_eq!(opened.generation, claim.generation);
        assert_eq!(opened.launch, replacement);
        assert_eq!(opened.invocation(), replacement.display_command());
        assert_eq!(
            opened.resume_template(),
            replacement
                .resume_argv()
                .expect("the resume command splits")
        );
        assert!(
            store
                .abort_relaunch(id, claim.generation, &claim.prior)
                .await
                .expect("abort the generation")
        );
        assert_eq!(read().await.launch, before.launch, "the abort restores it");

        let stale = open(Some(&replacement)).await;
        let newer = open(None).await;
        assert!(
            !store
                .abort_relaunch(id, stale.generation, &stale.prior)
                .await
                .expect("a fenced-out abort")
        );
        assert_eq!(
            read().await.launch,
            replacement,
            "a stale abort restores nothing"
        );
        assert!(
            store
                .abort_relaunch(id, newer.generation, &newer.prior)
                .await
                .expect("abort a relaunch that kept its launch")
        );
        assert_eq!(
            read().await.launch,
            replacement,
            "no replacement, nothing restored"
        );
    }

    /// Seed a running session with an explicit `launch_scoped` value —
    /// `insert_running`'s twin, needed because every other fixture in this
    /// module hardcodes `false` and the PLAN_M3.md item 10 tests below need
    /// to start from either side (a prior scoped launch, or a prior
    /// unscoped one) before driving a relaunch across it.
    async fn insert_running_with_scope(store: &SessionStore, id: &str, scoped: bool) {
        store
            .insert_session(
                StoredSession {
                    persistent_hook_setup: Default::default(),
                    setup_persistent_hooks_on_create: false,
                    conversation_source: None,
                    capture_ownership_version: 0,
                    omp_reporter_asset: None,
                    omp_launch_program: None,
                    launch_hooked: false,
                    tracking_skip: None,
                    handoff_marker_expected: false,
                    launch_boot_ended: false,
                    failed_before_host: false,
                    id: id.to_string(),
                    title: id.to_string(),
                    created_at: now_unix(),
                    last_activity_at: now_unix(),
                    last_work_started_at: 0,
                    creation_seq: 0,
                    cwd: "/tmp/work".to_string(),
                    launch: farhelm_proto::SessionLaunch::Legacy {
                        invocation: "agent".to_string(),
                        agent_kind: farhelm_proto::AgentKind::Generic,
                        resume_template: None,
                    },
                    terminal_address: "%0".to_string(),
                    terminal_kind: TerminalKind::Host,
                    outcome: LastOutcome::Running,
                    canonical_cwd: None,
                    captured_conversation: None,
                    agent_instance: None,
                    generation: 0,
                    launch_scoped: scoped,
                },
                None,
            )
            .await
            .expect("insert");
    }

    /// Force a session to `outcome` regardless of what the transition
    /// policy would allow — a test fixture, not a code path: seeding an
    /// `Interrupted` or `Error` row through legal transitions alone is
    /// either impossible (nothing writes `Error` yet) or would smuggle the
    /// behavior under test into the setup.
    fn force_outcome(store: &SessionStore, id: &str, outcome: &LastOutcome) {
        let conn = store.conn.lock();
        let (state, code, annotation, detail) = outcome.columns();
        conn.execute(
            "UPDATE sessions SET outcome_state = ?2, exit_code = ?3, annotation = ?4, \
             error_detail = ?5 WHERE id = ?1",
            rusqlite::params![id, state, code, annotation, detail],
        )
        .expect("force outcome");
    }

    /// Read one session's outcome back THROUGH the on-disk round trip, so
    /// every assertion in this module is about what a later process would
    /// see rather than about an in-memory value that never reached SQLite.
    async fn outcome_of(store: &SessionStore, id: &str) -> LastOutcome {
        store
            .load_all()
            .await
            .expect("load")
            .into_iter()
            .find(|row| row.id == id)
            .unwrap_or_else(|| panic!("session {id} must still exist"))
            .outcome
    }

    /// The columns of the application tables as SQLite describes them.
    ///
    /// Planner statistics can appear on a populated store's owning open.
    /// They tell us nothing about whether a migration created the right columns.
    fn columns_of(path: &Path) -> Vec<(String, String, String, i64, Option<String>, i64)> {
        let conn = Connection::open(path).expect("open raw");
        let tables: Vec<String> = conn
            .prepare(
                "SELECT name FROM sqlite_schema WHERE type = 'table' \
                 AND name NOT GLOB 'sqlite_stat[0-9]*' ORDER BY name",
            )
            .expect("prepare")
            .query_map([], |r| r.get(0))
            .expect("query")
            .collect::<Result<_, _>>()
            .expect("collect");
        let mut out = Vec::new();
        for table in tables {
            let mut stmt = conn
                .prepare(&format!("PRAGMA table_info({table})"))
                .expect("prepare table_info");
            let rows = stmt
                .query_map([], |r| {
                    Ok((
                        table.clone(),
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, i64>(3)?,
                        r.get::<_, Option<String>>(4)?,
                        r.get::<_, i64>(5)?,
                    ))
                })
                .expect("query table_info")
                .collect::<Result<Vec<_>, _>>()
                .expect("collect table_info");
            out.extend(rows);
        }
        out
    }

    /// Every index, as SQLite itself describes it: the creating DDL (which
    /// is the only place a PARTIAL index's `WHERE` clause appears) plus the
    /// columns and uniqueness `index_list`/`index_info` report.
    ///
    /// Both, not either: the DDL alone would not notice a difference in
    /// what SQLite actually built from it, and the pragmas alone cannot see
    /// the predicate that makes an index partial in the first place.
    fn indexes_of(path: &Path) -> Vec<(String, Option<String>, i64, Vec<String>)> {
        let conn = Connection::open(path).expect("open raw");
        let named: Vec<(String, Option<String>)> = conn
            .prepare("SELECT name, sql FROM sqlite_schema WHERE type = 'index' ORDER BY name")
            .expect("prepare")
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .expect("query")
            .collect::<Result<_, _>>()
            .expect("collect");
        let tables: Vec<String> = conn
            .prepare("SELECT name FROM sqlite_schema WHERE type = 'table' ORDER BY name")
            .expect("prepare")
            .query_map([], |r| r.get(0))
            .expect("query")
            .collect::<Result<_, _>>()
            .expect("collect");
        let mut unique: HashMap<String, i64> = HashMap::new();
        for table in tables {
            let mut stmt = conn
                .prepare(&format!("PRAGMA index_list({table})"))
                .expect("prepare index_list");
            for row in stmt
                .query_map([], |r| Ok((r.get::<_, String>(1)?, r.get::<_, i64>(2)?)))
                .expect("query index_list")
            {
                let (name, is_unique) = row.expect("index_list row");
                unique.insert(name, is_unique);
            }
        }
        named
            .into_iter()
            .map(|(name, sql)| {
                let mut stmt = conn
                    .prepare(&format!("PRAGMA index_info({name})"))
                    .expect("prepare index_info");
                let columns: Vec<String> = stmt
                    .query_map([], |r| r.get::<_, Option<String>>(2))
                    .expect("query index_info")
                    .map(|c| c.expect("index_info row").unwrap_or_default())
                    .collect();
                let is_unique = unique.get(&name).copied().unwrap_or(-1);
                (name, sql, is_unique, columns)
            })
            .collect()
    }

    /// The transition policy in one table, because the RELATIONSHIPS are
    /// the contract: each rule looks obvious alone, and only side by side
    /// do the two that matter stand out — a stop in flight owning the
    /// annotation no matter which observer commits first, and terminal
    /// outcomes accepting enrichment but never reclassification.
    ///
    /// The table is written by hand and holds every pair of a transition and
    /// a state. Nothing makes the compiler ask for more: a new state or
    /// transition needs its rows added here.
    #[farhelm_testtrace::test]
    fn transition_policy_covers_every_state_and_transition() {
        let stopped = || Some(farhelm_proto::STOP_ANNOTATION.to_string());
        let exited = |code, annotation| LastOutcome::Exited {
            exit_code: code,
            annotation,
        };
        let failed = || LastOutcome::Error {
            detail: "ENOENT".into(),
        };
        let stop_completed = |exit_code| Transition::StopCompleted {
            stopped_before_start: false,
            exit_code,
        };
        let rediscovered = |exit_code| Transition::RediscoveredExit {
            stopped_before_start: false,
            address: "%2".into(),
            exit_code,
        };
        let cases: Vec<(LastOutcome, Transition, Option<LastOutcome>)> = vec![
            // A confirmed launch fills in a launching row and clears a
            // stop intent whose kill evidently never landed.
            (
                LastOutcome::Launching,
                Transition::ConfirmRunning {
                    address: "%1".into(),
                },
                Some(LastOutcome::Running),
            ),
            (
                LastOutcome::StopRequested,
                Transition::ConfirmRunning {
                    address: "%1".into(),
                },
                Some(LastOutcome::Running),
            ),
            // ...but never reopens a session that already ended.
            (
                exited(Some(1), None),
                Transition::ConfirmRunning {
                    address: "%1".into(),
                },
                None,
            ),
            (
                LastOutcome::Interrupted,
                Transition::ConfirmRunning {
                    address: "%1".into(),
                },
                None,
            ),
            (
                failed(),
                Transition::ConfirmRunning {
                    address: "%1".into(),
                },
                None,
            ),
            // Re-confirming an unchanged running session writes nothing.
            (
                LastOutcome::Running,
                Transition::ConfirmRunning {
                    address: "%1".into(),
                },
                None,
            ),
            // A stop is only requestable against something still live.
            (
                LastOutcome::Running,
                Transition::StopRequested,
                Some(LastOutcome::StopRequested),
            ),
            (
                LastOutcome::Launching,
                Transition::StopRequested,
                Some(LastOutcome::StopRequested),
            ),
            (exited(None, None), Transition::StopRequested, None),
            (LastOutcome::StopRequested, Transition::StopRequested, None),
            (LastOutcome::Interrupted, Transition::StopRequested, None),
            (failed(), Transition::StopRequested, None),
            // THE race: a list observing the terminal die mid-stop yields the
            // annotated exit without knowing a stop was in flight.
            (
                LastOutcome::StopRequested,
                Transition::ObservedExit {
                    stopped_before_start: false,
                    exit_code: Some(0),
                },
                Some(exited(Some(0), stopped())),
            ),
            // A plain observed exit stays plain, also when the launch was
            // never confirmed.
            (
                LastOutcome::Launching,
                Transition::ObservedExit {
                    stopped_before_start: false,
                    exit_code: Some(3),
                },
                Some(exited(Some(3), None)),
            ),
            (
                LastOutcome::Running,
                Transition::ObservedExit {
                    stopped_before_start: false,
                    exit_code: Some(3),
                },
                Some(exited(Some(3), None)),
            ),
            // Monotonic enrichment: a code fills a gap, never the reverse.
            (
                exited(None, None),
                Transition::ObservedExit {
                    stopped_before_start: false,
                    exit_code: Some(3),
                },
                Some(exited(Some(3), None)),
            ),
            (
                exited(Some(3), None),
                Transition::ObservedExit {
                    stopped_before_start: false,
                    exit_code: None,
                },
                None,
            ),
            (
                exited(Some(3), stopped()),
                Transition::ObservedExit {
                    stopped_before_start: false,
                    exit_code: Some(9),
                },
                None,
            ),
            // A completed stop annotates, whether or not its request was
            // recorded, keeping a code already observed.
            (
                LastOutcome::Launching,
                stop_completed(Some(143)),
                Some(exited(Some(143), stopped())),
            ),
            (
                LastOutcome::Running,
                stop_completed(Some(143)),
                Some(exited(Some(143), stopped())),
            ),
            (
                LastOutcome::StopRequested,
                Transition::StopCompleted {
                    stopped_before_start: false,
                    exit_code: None,
                },
                Some(exited(None, stopped())),
            ),
            (
                exited(Some(143), None),
                Transition::StopCompleted {
                    stopped_before_start: false,
                    exit_code: None,
                },
                Some(exited(Some(143), stopped())),
            ),
            (
                exited(Some(143), stopped()),
                Transition::StopCompleted {
                    stopped_before_start: false,
                    exit_code: None,
                },
                None,
            ),
            // Reload's rediscovered terminal, dead: plain from running,
            // annotated from an intent that evidently did land.
            (
                LastOutcome::Launching,
                Transition::RediscoveredExit {
                    stopped_before_start: false,
                    address: "%2".into(),
                    exit_code: Some(7),
                },
                Some(exited(Some(7), None)),
            ),
            (
                LastOutcome::StopRequested,
                Transition::RediscoveredExit {
                    stopped_before_start: false,
                    address: "%2".into(),
                    exit_code: None,
                },
                Some(exited(None, stopped())),
            ),
            (
                LastOutcome::Running,
                rediscovered(Some(7)),
                Some(exited(Some(7), None)),
            ),
            // ...and it fills in a missing code, like any observed exit.
            (
                exited(None, None),
                rediscovered(Some(7)),
                Some(exited(Some(7), None)),
            ),
            // Nothing reclassifies a reboot or a failed exec.
            (LastOutcome::Interrupted, rediscovered(Some(7)), None),
            (failed(), rediscovered(Some(7)), None),
            (
                LastOutcome::Interrupted,
                Transition::ObservedExit {
                    stopped_before_start: false,
                    exit_code: Some(1),
                },
                None,
            ),
            (
                LastOutcome::Interrupted,
                Transition::StopCompleted {
                    stopped_before_start: false,
                    exit_code: Some(1),
                },
                None,
            ),
            (
                LastOutcome::Error {
                    detail: "ENOENT".into(),
                },
                Transition::ObservedExit {
                    stopped_before_start: false,
                    exit_code: Some(1),
                },
                None,
            ),
            (
                LastOutcome::Error {
                    detail: "ENOENT".into(),
                },
                Transition::StopCompleted {
                    stopped_before_start: false,
                    exit_code: None,
                },
                None,
            ),
            // A sentinel reclassifies every non-terminal state to `Error`
            // — "never started" outranks the inference each of these
            // states would otherwise be probed against (PLAN_M3.md item
            // 3).
            (
                LastOutcome::Launching,
                Transition::SentinelError {
                    inferred: false,
                    detail: "exec_failed errno=2".into(),
                    address: None,
                },
                Some(LastOutcome::Error {
                    detail: "exec_failed errno=2".into(),
                }),
            ),
            (
                LastOutcome::Running,
                Transition::SentinelError {
                    inferred: false,
                    detail: "exec_failed errno=13".into(),
                    address: Some("%3".into()),
                },
                Some(LastOutcome::Error {
                    detail: "exec_failed errno=13".into(),
                }),
            ),
            (
                LastOutcome::StopRequested,
                Transition::SentinelError {
                    inferred: false,
                    detail: "exec_failed errno=2".into(),
                    address: None,
                },
                Some(LastOutcome::Error {
                    detail: "exec_failed errno=2".into(),
                }),
            ),
            // ...and — the sharper half of PLAN_M3.md item 3 — a sentinel
            // discovered LATE still wins against an `Interrupted` or an
            // UNANNOTATED `Exited`, because both are themselves only
            // inferences from an ordinary dead-or-vanished terminal: exactly
            // the evidence a sentinel is defined to outrank. This is what
            // stops a stop or a list from locking in a wrong classification
            // by committing an inferred exit before anything ever read the
            // sentinel file.
            (
                exited(Some(0), None),
                Transition::SentinelError {
                    inferred: false,
                    detail: "exec_failed errno=2".into(),
                    address: None,
                },
                Some(LastOutcome::Error {
                    detail: "exec_failed errno=2".into(),
                }),
            ),
            (
                LastOutcome::Interrupted,
                Transition::SentinelError {
                    inferred: false,
                    detail: "exec_failed errno=2".into(),
                    address: None,
                },
                Some(LastOutcome::Error {
                    detail: "exec_failed errno=2".into(),
                }),
            ),
            // ...but a completed Stop retains its annotation, including a
            // stopped startup. Only a still-pending Stop accepts a direct
            // shim report; the completed outcome is not revised later. An
            // already-`Error` row is simply unchanged (idempotent).
            (
                exited(Some(0), stopped()),
                Transition::SentinelError {
                    inferred: false,
                    detail: "exec_failed errno=2".into(),
                    address: None,
                },
                None,
            ),
            (
                LastOutcome::Error {
                    detail: "ENOENT".into(),
                },
                Transition::SentinelError {
                    inferred: false,
                    detail: "exec_failed errno=2".into(),
                    address: None,
                },
                None,
            ),
        ];
        for (current, transition, expected) in cases {
            assert_eq!(
                transition.apply(&current),
                expected,
                "{transition:?} against {current:?}"
            );
        }
    }

    /// All stop-writing transitions preserve the same unread-spec choice.
    /// Once one writer commits its annotation, a later read with less evidence
    /// must neither replace it nor let a late shim report turn it into Error.
    #[farhelm_testtrace::test]
    fn stopped_startup_annotation_is_chosen_once_across_exit_writers() {
        for before_start in [false, true] {
            let expected = if before_start {
                farhelm_proto::STOP_BEFORE_START_ANNOTATION
            } else {
                farhelm_proto::STOP_ANNOTATION
            };
            let transitions = [
                Transition::ObservedExit {
                    exit_code: Some(3),
                    stopped_before_start: before_start,
                },
                Transition::RediscoveredExit {
                    address: "%1".into(),
                    exit_code: Some(3),
                    stopped_before_start: before_start,
                },
                Transition::StopCompleted {
                    exit_code: Some(3),
                    stopped_before_start: before_start,
                },
            ];
            for transition in transitions {
                let first = transition.apply(&LastOutcome::StopRequested).unwrap();
                assert_eq!(
                    first,
                    LastOutcome::Exited {
                        exit_code: Some(3),
                        annotation: Some(expected.into()),
                    }
                );
                assert_eq!(
                    Transition::StopCompleted {
                        exit_code: Some(3),
                        stopped_before_start: !before_start,
                    }
                    .apply(&first),
                    None,
                    "the first annotation remains final"
                );
                assert_eq!(
                    Transition::SentinelError {
                        detail: "late shim report".into(),
                        address: None,
                        inferred: false,
                    }
                    .apply(&first),
                    None
                );
            }
        }
    }

    /// Store-time precedence closes the await window between evidence and its
    /// commit. Stop first rejects an old inference, error first remains final,
    /// and direct shim evidence still wins while Stop is only pending.
    #[farhelm_testtrace::test]
    fn pending_stop_arbitrates_inferred_and_direct_launch_errors_at_commit() {
        let inferred = Transition::SentinelError {
            detail: "wrapper exited".into(),
            address: None,
            inferred: true,
        };
        let pending = Transition::StopRequested
            .apply(&LastOutcome::Running)
            .unwrap();
        assert_eq!(inferred.apply(&pending), None);
        let stopped = Transition::ObservedExit {
            exit_code: Some(9),
            stopped_before_start: true,
        }
        .apply(&pending)
        .unwrap();
        assert_eq!(
            stopped,
            LastOutcome::Exited {
                exit_code: Some(9),
                annotation: Some(farhelm_proto::STOP_BEFORE_START_ANNOTATION.into()),
            }
        );
        let failed = inferred.apply(&LastOutcome::Running).unwrap();
        assert!(matches!(failed, LastOutcome::Error { .. }));
        assert_eq!(Transition::StopRequested.apply(&failed), None);
        assert!(matches!(
            Transition::SentinelError {
                detail: "exec_failed errno=2".into(),
                address: None,
                inferred: false,
            }
            .apply(&pending),
            Some(LastOutcome::Error { .. })
        ));
    }

    /// The upgrade path M3 owes every host that already ran M2: a
    /// schema-1 database must open in place, keep every session it held
    /// (nothing recreated, nothing dropped, no column silently lost), and
    /// land its rows on the CONSERVATIVE outcome. Step 2 gives them
    /// `Launching`, not `Running`: an M2-era row records nothing about
    /// whether its agent was still alive. Every M2-era row ran in tmux, so
    /// the ladder's last tmux step (schema 42) then interrupts them and
    /// drops their pane ids, which is what a full open observes.
    ///
    /// `created_at` is asserted directly through SQL because
    /// `StoredSession` deliberately does not carry it — a migration that
    /// dropped it would be invisible to every other test in this file.
    ///
    /// The migrated database must also have NO stored boot id, which is
    /// what makes its first M3 startup take the same-boot path rather
    /// than claiming a reboot it has no evidence for (PLAN_M3.md item 2).
    #[farhelm_testtrace::test]
    async fn schema_1_database_migrates_in_place_preserving_every_session() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db_path = dir.path().join("supervisor.db");
        plant_v1_database(&db_path, &[("s1", "fh-s1", "%0"), ("s2", "fh-s2", "%1")]);

        let store = SessionStore::open(&db_path, true)
            .await
            .expect("migrating open");
        let mut rows = store.load_all().await.expect("load");
        rows.sort_by(|a, b| a.id.cmp(&b.id));
        assert_eq!(
            rows.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
            vec!["s1", "s2"],
            "the migration must preserve every M2-era session"
        );
        assert_eq!(rows[0].title, "title-s1");
        assert_eq!(rows[0].cwd, "/work/s1");
        assert_eq!(rows[0].invocation(), "agent --for s1");
        assert!(
            rows.iter().all(|r| r.terminal_kind == TerminalKind::Host
                && r.terminal_address.is_empty()
                && r.outcome == LastOutcome::Interrupted),
            "schema 42 left the tmux rows as interrupted host rows: {rows:?}"
        );
        assert_eq!(
            store.boot_id().await.expect("boot id"),
            None,
            "a migrated database must not pretend to know which boot it came from"
        );

        let created_at: Vec<i64> = {
            let conn = store.conn.lock();
            let mut stmt = conn
                .prepare("SELECT created_at FROM sessions ORDER BY id")
                .expect("prepare");
            stmt.query_map([], |r| r.get(0))
                .expect("query")
                .collect::<Result<_, _>>()
                .expect("collect")
        };
        assert_eq!(
            created_at,
            vec![1_700_000_000, 1_700_000_001],
            "a column this build never reads must still survive the migration untouched"
        );
    }

    /// The migration must be DURABLE, not merely applied in memory: a
    /// forgotten `user_version` bump would leave the second open trying to
    /// migrate an already-migrated database, whose `ALTER TABLE` would
    /// fail on the duplicate column — so reopening is what proves the
    /// version was actually committed alongside the columns.
    #[farhelm_testtrace::test]
    async fn a_migrated_database_reopens_at_the_new_version() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db_path = dir.path().join("supervisor.db");
        plant_v1_database(&db_path, &[("s1", "fh-s1", "%0")]);
        SessionStore::open(&db_path, true).await.expect("migrate");

        let reopened = SessionStore::open(&db_path, true).await.expect("reopen");
        assert_eq!(reopened.load_all().await.expect("load").len(), 1);
        let version: i64 = {
            let conn = reopened.conn.lock();
            conn.query_row("PRAGMA user_version", [], |r| r.get(0))
                .expect("read version")
        };
        assert_eq!(version, SCHEMA_VERSION);
    }

    /// Upgrading a running pre-spawn installation gives every existing
    /// session a distinct, durable credential inside the migration itself.
    #[farhelm_testtrace::test]
    async fn schema_9_migration_mints_stable_credentials_for_every_existing_session() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db_path = dir.path().join("supervisor.db");
        plant_v9_database(&db_path);

        let store = SessionStore::open(&db_path, true).await.expect("migrate");
        let a = store
            .session_token("old-a")
            .await
            .expect("read token")
            .expect("old-a received a token");
        let b = store
            .session_token("old-b")
            .await
            .expect("read token")
            .expect("old-b received a token");
        assert!(!a.is_empty() && !b.is_empty());
        assert_ne!(
            a, b,
            "credentials are per session, not one migration secret"
        );
        assert!(store.authenticates_session("old-a", &a).await.unwrap());
        drop(store);

        let reopened = SessionStore::open(&db_path, true).await.expect("reopen");
        let mut migrated = reopened.load_all().await.unwrap();
        migrated.sort_by(|a, b| a.id.cmp(&b.id));
        assert_eq!(
            migrated
                .iter()
                .map(|row| row.creation_seq)
                .collect::<Vec<_>>(),
            vec![1, 2],
            "migration preserves the former timestamp/id chronology"
        );
        assert_eq!(
            reopened.session_token("old-a").await.unwrap().as_deref(),
            Some(a.as_str()),
            "a relaunch reuses the durable credential"
        );
    }

    /// A live key survives the schema ladder and adopts the current lifetime.
    /// The historical 8-to-9 migration adds the scope column; writable open
    /// then converts its permanent value without losing the session identity.
    #[farhelm_testtrace::test]
    async fn schema_8_live_reservations_adopt_session_lifetime() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db_path = dir.path().join("supervisor.db");
        plant_v7_database(&db_path, "s1");
        let conn = Connection::open(&db_path).expect("open v7 fixture");
        conn.execute_batch(
            "ALTER TABLE sessions ADD COLUMN source_profile_id TEXT;
             ALTER TABLE sessions ADD COLUMN source_profile_name TEXT;
             CREATE TABLE profiles (
                 id TEXT PRIMARY KEY,
                 name TEXT NOT NULL,
                 invocation TEXT NOT NULL,
                 agent_kind TEXT NOT NULL,
                 resume_template TEXT
             ) STRICT;
             PRAGMA user_version = 8;",
        )
        .expect("v8 schema");
        conn.execute(
            "INSERT INTO create_reservations
             (intent_key, fingerprint, state, session_id, tmux_name, created_at)
             VALUES ('old-key', 'fp', 'created', 's1', 'fh-s1', 1700000000)",
            [],
        )
        .expect("insert v8 reservation");
        drop(conn);

        let store = SessionStore::open(&db_path, true)
            .await
            .expect("migrate v8 reservation");
        let reservation = store
            .reservation("old-key")
            .await
            .expect("read migrated reservation")
            .expect("the migration must preserve the row");
        assert_eq!(reservation.dedup_scope, DedupScope::SessionLifetime);
        assert_eq!(reservation.session_id, "s1");
    }

    /// The v6-to-v7 migration (PLAN_M6.md item 2's `host_identity` column)
    /// against a database that ALREADY HAS `supervisor_meta` data — every
    /// other migration test in this module starts that table empty
    /// (`plant_v1_database` never rows it), which cannot distinguish
    /// "preserves an existing row" from "merely tolerates zero rows".
    /// `plant_v6_database` seeds a boot id, matching a real host that has
    /// been through at least one PLAN_M3.md item 2 reboot check before this
    /// build's identity column ever existed.
    ///
    /// Four things must all hold once the migrating `open` and a following
    /// mint have run: the schema actually reached version 7 (not silently
    /// stuck partway); the pre-existing `boot_id` survived untouched (the
    /// migration only ADDS a column — see `apply_schema`'s own version-6
    /// entry for why it deliberately backfills nothing); `ensure_host_
    /// identity` can mint into the now-existing column on a migrated row,
    /// not just a freshly created one; and that minted value is DURABLE —
    /// a reopen must read the same identity back, not remint (mirroring
    /// `a_migrated_database_reopens_at_the_new_version`'s own durability
    /// check, extended to the identity this migration's column exists
    /// for).
    #[farhelm_testtrace::test]
    async fn host_identity_v6_to_v7_migration_preserves_boot_id_and_mints_cleanly() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db_path = dir.path().join("supervisor.db");
        plant_v6_database(&db_path, "boot-abc-123");

        let migrated = SessionStore::open(&db_path, true)
            .await
            .expect("migrating open");
        let version: i64 = {
            let conn = migrated.conn.lock();
            conn.query_row("PRAGMA user_version", [], |r| r.get(0))
                .expect("read version")
        };
        assert_eq!(
            version, SCHEMA_VERSION,
            "the ladder must run all the way to the current version, not stall at v6"
        );
        assert_eq!(
            migrated.boot_id().await.expect("boot id"),
            Some("boot-abc-123".to_string()),
            "the pre-existing boot id must survive a migration that only ADDS a column"
        );

        let minted = migrated
            .ensure_host_identity()
            .await
            .expect("mint into the migrated row");
        uuid::Uuid::parse_str(&minted).expect("minted identity must be a real UUID");
        drop(migrated);

        let reopened = SessionStore::open(&db_path, true).await.expect("reopen");
        assert_eq!(
            reopened.boot_id().await.expect("boot id after reopen"),
            Some("boot-abc-123".to_string()),
            "the boot id must still be there after a reopen, not just immediately post-migration"
        );
        assert_eq!(
            reopened
                .read_host_identity()
                .await
                .expect("read back after reopen"),
            Some(minted),
            "the minted identity must be durable, not reminted on the next open"
        );
    }

    /// A migration that cannot finish must leave NOTHING behind — the
    /// whole point of running it in one transaction with its own version
    /// bump. Provoked with a `supervisor_meta` table already present (a
    /// database some other tool or a half-finished upgrade touched), which
    /// makes the migration's `CREATE TABLE` fail partway through, AFTER
    /// its `ALTER TABLE`s have already run.
    ///
    /// The database must still be a working version 1: same version, no
    /// new columns. Without the transaction it would be a hybrid — new
    /// columns, old version — that the next open would try to migrate
    /// again and fail on forever.
    #[farhelm_testtrace::test]
    async fn a_failed_migration_leaves_the_database_at_its_old_version() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db_path = dir.path().join("supervisor.db");
        plant_v1_database(&db_path, &[("s1", "fh-s1", "%0")]);
        {
            let conn = Connection::open(&db_path).expect("raw open");
            conn.execute_batch("CREATE TABLE supervisor_meta (nonsense TEXT);")
                .expect("plant a conflicting table");
        }

        SessionStore::open(&db_path, true)
            .await
            .expect_err("the migration must fail on the conflicting table");

        let conn = Connection::open(&db_path).expect("raw open");
        let version: i64 = conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .expect("read version");
        assert_eq!(
            version, 1,
            "a rolled-back migration must not claim version 2"
        );
        let has_outcome_column = conn.prepare("SELECT outcome_state FROM sessions").is_ok();
        assert!(
            !has_outcome_column,
            "the ALTER TABLEs must have rolled back with the rest of the migration"
        );
    }

    /// The same rule at the 2 → 3 step, which is where every FUTURE
    /// migration will live: a failure leaves the database at the version it
    /// actually has, with none of the step's objects half-created.
    ///
    /// Worth pinning separately from the 1 → 2 test because this step
    /// creates an INDEX as well as a table, and an index is exactly the
    /// kind of object it is tempting to add outside the transaction. The
    /// conflict is planted on the index name rather than the table so the
    /// rollback has to undo a `CREATE TABLE` that itself succeeded.
    #[farhelm_testtrace::test]
    async fn a_failed_schema_3_migration_leaves_the_database_at_version_2() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db_path = dir.path().join("supervisor.db");
        plant_v1_database(&db_path, &[("s1", "fh-s1", "%0")]);
        {
            // Migrate to 2 only, then block the 3 step. `PRAGMA
            // user_version = 2` is what stops `apply_schema` from
            // continuing past the step under test.
            let conn = Connection::open(&db_path).expect("raw open");
            conn.execute_batch(
                "ALTER TABLE sessions ADD COLUMN outcome_state TEXT NOT NULL DEFAULT 'launching';
                 ALTER TABLE sessions ADD COLUMN exit_code     INTEGER;
                 ALTER TABLE sessions ADD COLUMN annotation    TEXT;
                 ALTER TABLE sessions ADD COLUMN error_detail  TEXT;
                 CREATE TABLE supervisor_meta (
                     id      INTEGER PRIMARY KEY CHECK (id = 0),
                     boot_id TEXT
                 ) STRICT;
                 CREATE TABLE decoy (x TEXT);
                 CREATE INDEX create_reservations_pending ON decoy (x);
                 PRAGMA user_version = 2;",
            )
            .expect("plant a version-2 database with a conflicting index name");
        }

        SessionStore::open(&db_path, true)
            .await
            .expect_err("the migration must fail on the conflicting index name");

        let conn = Connection::open(&db_path).expect("raw open");
        let version: i64 = conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .expect("read version");
        assert_eq!(
            version, 2,
            "a rolled-back migration must not claim version 3"
        );
        assert!(
            conn.prepare("SELECT intent_key FROM create_reservations")
                .is_err(),
            "the table must have rolled back with the index that failed after it"
        );
    }

    /// Upgrading a database that belongs to a RUNNING supervisor is
    /// destructive, not neighbourly: that supervisor is an older build, so
    /// the moment it restarts it will refuse the schema this process
    /// wrote. A process without the state directory's claim must therefore
    /// refuse to migrate at all — while still opening a database that is
    /// already current, since a supervisor may legitimately read and serve
    /// during a handoff.
    #[farhelm_testtrace::test]
    async fn opening_without_the_right_to_migrate_refuses_an_old_database() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db_path = dir.path().join("supervisor.db");
        plant_v1_database(&db_path, &[("s1", "fh-s1", "%0")]);

        let err = SessionStore::open(&db_path, false)
            .await
            .expect_err("an unclaimed state dir must not be upgraded");
        assert!(
            format!("{err:#}").contains("another supervisor"),
            "the refusal must say why: {err:#}"
        );
        let conn = Connection::open(&db_path).expect("raw open");
        let version: i64 = conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .expect("read version");
        assert_eq!(version, 1, "the incumbent's database must be untouched");

        // An already-current database opens fine without the right to
        // migrate: there is nothing to change.
        SessionStore::open(&db_path, true).await.expect("migrate");
        SessionStore::open(&db_path, false)
            .await
            .expect("a current database needs no migration rights");
    }

    /// Why: during a handoff an older supervisor can find a database that
    /// the newer one already upgraded. It used to say that the database
    /// "needs upgrading" to its own, lower version, which sends the reader
    /// after the wrong program. It is this supervisor that is too old.
    ///
    /// Specified: a database one version above this build's, opened without
    /// the right to migrate, is refused as one this build does not
    /// understand, with no word of upgrading it, and the file stays as it
    /// was.
    #[farhelm_testtrace::test]
    async fn opening_a_newer_database_without_the_right_to_migrate_says_it_is_newer() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db_path = dir.path().join("supervisor.db");
        drop(SessionStore::open(&db_path, true).await.expect("create"));
        let newer = SCHEMA_VERSION + 1;
        let conn = Connection::open(&db_path).expect("raw open");
        conn.pragma_update(None, "user_version", newer)
            .expect("stamp a newer version");
        // Everything is in the one file, so that its bytes say whether the
        // refused open changed anything.
        conn.query_row("PRAGMA journal_mode=DELETE", [], |_| Ok(()))
            .expect("fold the journal in");
        drop(conn);
        let before = std::fs::read(&db_path).expect("read the database file");

        let error = SessionStore::open(&db_path, false)
            .await
            .expect_err("a newer database must be refused");
        let error = format!("{error:#}");
        assert!(
            error.contains(&format!("schema version {newer}"))
                && error.contains(&format!("only understands version {SCHEMA_VERSION}")),
            "{error}"
        );
        assert!(!error.contains("upgrad"), "{error}");
        assert!(
            std::fs::read(&db_path).expect("read it again") == before,
            "the refused open must leave the file as it was"
        );
    }

    /// Why: the environment seal is decided from this count, and a wrong
    /// count either seals an environment over a live session or leaves an
    /// empty one running (and billing). Spec: a row in any state other than
    /// the deleted session's own counts, and with one present nothing is
    /// written; with none, the seal is committed (on a database whose
    /// metadata row does not exist yet, too) and survives reopening; sealing
    /// again answers sealed.
    #[farhelm_testtrace::test]
    async fn the_seal_counts_every_other_row_and_is_written_only_when_none_remain() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("supervisor.db");
        let store = SessionStore::open(&path, true).await.expect("open");
        assert!(
            !store.is_sealed().await.unwrap(),
            "a fresh database is unsealed"
        );
        let mut exited = launching_row("exited");
        exited.outcome = LastOutcome::Exited {
            exit_code: Some(0),
            annotation: None,
        };
        store.insert_session(exited, None).await.unwrap();
        store
            .insert_session(launching_row("deleting"), None)
            .await
            .unwrap();

        assert_eq!(
            store.seal_unless_other_sessions("deleting").await.unwrap(),
            SealCount::Others(1),
            "an exited session still counts"
        );
        assert!(
            !store.is_sealed().await.unwrap(),
            "nothing is written while others remain"
        );

        store.delete_session("exited", None).await.unwrap();
        store
            .insert_session(launching_row("starting"), None)
            .await
            .unwrap();
        assert_eq!(
            store.seal_unless_other_sessions("deleting").await.unwrap(),
            SealCount::Others(1),
            "a session that is still starting counts"
        );
        assert!(
            !store.is_sealed().await.unwrap(),
            "nothing is written while a session is starting"
        );

        store.delete_session("starting", None).await.unwrap();
        assert_eq!(
            store.seal_unless_other_sessions("deleting").await.unwrap(),
            SealCount::Sealed
        );
        assert_eq!(
            store.seal_unless_other_sessions("anything").await.unwrap(),
            SealCount::Sealed,
            "sealing again answers sealed"
        );
        drop(store);
        let reopened = SessionStore::open(&path, true).await.expect("reopen");
        assert!(reopened.is_sealed().await.unwrap(), "the seal is durable");

        // Whatever first writes to the metadata table creates its row; above,
        // that was inserting a session. Nothing has written to this store,
        // so here the seal has to create it.
        let path = dir.path().join("never-used.db");
        let store = SessionStore::open(&path, true).await.expect("open");
        let rows: i64 = Connection::open(&path)
            .expect("open raw")
            .query_row("SELECT COUNT(*) FROM supervisor_meta", [], |r| r.get(0))
            .expect("count metadata rows");
        assert_eq!(rows, 0, "a new database has no metadata row yet");
        assert_eq!(
            store.seal_unless_other_sessions("deleting").await.unwrap(),
            SealCount::Sealed
        );
        drop(store);
        let reopened = SessionStore::open(&path, true).await.expect("reopen");
        assert!(
            reopened.is_sealed().await.unwrap(),
            "the seal is durable without an earlier session"
        );
    }

    /// An upgrade leaves ownership unset while preserving the host
    /// identity and the seal. An upgraded host can then accept its first
    /// owner without rewriting the other fields in the singleton row.
    #[farhelm_testtrace::test]
    async fn schema_36_leaves_upgraded_host_unclaimed() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("supervisor.db");
        let store = SessionStore::open(&path, true).await.unwrap();
        let host = store.ensure_host_identity().await.unwrap();
        drop(store);
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(
                "ALTER TABLE supervisor_meta DROP COLUMN helm_last_connected_at;
                 ALTER TABLE supervisor_meta DROP COLUMN helm_owner_revision;
                 ALTER TABLE supervisor_meta DROP COLUMN helm_owner_tag;
                 ALTER TABLE supervisor_meta DROP COLUMN helm_owner_id;
                 UPDATE supervisor_meta SET sealed = 1;
                 PRAGMA user_version = 35;",
            )
            .unwrap();
            assert_eq!(
                conn.query_row(
                    "SELECT COUNT(*) FROM pragma_table_info('supervisor_meta')
                     WHERE name LIKE 'helm_%'",
                    [],
                    |row| row.get::<_, i64>(0),
                )
                .unwrap(),
                0,
            );
        }
        let migrated = SessionStore::open(&path, true).await.unwrap();
        assert!(migrated.read_helm_owner().await.unwrap().is_none());
        assert_eq!(
            migrated.read_host_identity().await.unwrap().as_ref(),
            Some(&host)
        );
        assert!(migrated.is_sealed().await.unwrap());
        migrated
            .record_helm_connection(
                farhelm_proto::HelmIdentity {
                    id: "a".repeat(64),
                    tag: "ab12".into(),
                },
                "owner-1".into(),
                true,
            )
            .await
            .unwrap();
        assert_eq!(
            migrated.read_helm_owner().await.unwrap().unwrap().tag,
            "ab12"
        );
        assert_eq!(
            migrated.read_host_identity().await.unwrap().as_ref(),
            Some(&host)
        );
        assert!(migrated.is_sealed().await.unwrap());
    }

    /// A version 37 database keeps its session rows and gains the same empty cleanup table as a new database.
    /// The fixture removes the only table added at version 38 before setting the old stamp.
    #[farhelm_testtrace::test]
    async fn schema_37_gains_pending_scope_cleanups_without_changing_sessions() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("supervisor.db");
        let fresh = SessionStore::open(&path, true).await.expect("fresh store");
        fresh
            .insert_session(launching_row("existing"), None)
            .await
            .expect("seed session");
        let before = fresh
            .session("existing")
            .await
            .expect("read session")
            .expect("fixture row");
        let fresh_columns = columns_of(&path);
        drop(fresh);

        {
            let conn = Connection::open(&path).expect("open migration fixture");
            conn.execute_batch("DROP TABLE pending_scope_cleanups; PRAGMA user_version = 37;")
                .expect("create the version 37 layout");
        }
        let migrated = SessionStore::open(&path, true)
            .await
            .expect("migrate from 37");
        assert_eq!(columns_of(&path), fresh_columns);
        let after = migrated
            .session("existing")
            .await
            .expect("read migrated session")
            .expect("preserved row");
        assert_eq!(
            (after.id, after.generation, after.terminal_address),
            (before.id, before.generation, before.terminal_address)
        );
        assert!(
            migrated
                .pending_scope_cleanups()
                .await
                .expect("list obligations")
                .is_empty()
        );
    }

    /// A v38 session can be replaced or resumed using its saved argv. The
    /// upgrade records the conservative classification without recomposing
    /// those commands or assigning a permission mode to shells or legacy rows.
    #[farhelm_testtrace::test]
    async fn schema_38_classifies_old_agent_permissions_without_changing_argv() {
        use crate::agent_kind::{CONVERSATION_PLACEHOLDER, FARHELM_ARGS_PLACEHOLDER};
        use farhelm_proto::{LaunchHarness, LaunchPermission, LaunchSelection, SessionLaunch};

        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("supervisor.db");
        let fresh = SessionStore::open(&path, true).await.expect("fresh store");
        let agent = |harness, permissions, start: &[&str], resume: Option<&[&str]>| {
            let words = |argv: &[&str]| argv.iter().map(ToString::to_string).collect();
            SessionLaunch::Agent {
                custom_reporting: None,
                selection: LaunchSelection {
                    guarded_reviewer: None,
                    custom_agent: None,
                    harness,
                    permissions,
                    model: None,
                    effort: None,
                    permission_flags: None,
                    wrapper_prefix: None,
                    container: None,
                    workspace_trust: None,
                },
                start: words(start),
                resume: resume.map(words),
            }
        };
        let old_codex = agent(
            LaunchHarness::Codex,
            None,
            &[
                "codex",
                "--model",
                "a saved model",
                FARHELM_ARGS_PLACEHOLDER,
            ],
            Some(&[
                "codex",
                "resume",
                CONVERSATION_PLACEHOLDER,
                FARHELM_ARGS_PLACEHOLDER,
            ]),
        );
        let old_cursor = agent(
            LaunchHarness::Cursor,
            None,
            &["cursor-agent", FARHELM_ARGS_PLACEHOLDER],
            None,
        );
        let fixtures = [
            ("old-codex", old_codex, true),
            ("old-cursor", old_cursor, true),
            (
                "guarded-codex",
                agent(
                    LaunchHarness::Codex,
                    Some(LaunchPermission::Guarded),
                    &["codex", "-s", "workspace-write", FARHELM_ARGS_PLACEHOLDER],
                    None,
                ),
                false,
            ),
            (
                "shell",
                agent(
                    LaunchHarness::Bash,
                    None,
                    &["bash", FARHELM_ARGS_PLACEHOLDER],
                    None,
                ),
                false,
            ),
            ("legacy", launching_row("legacy").launch, false),
        ];
        for (id, launch, _) in &fixtures {
            let mut row = launching_row(id);
            row.launch = launch.clone();
            fresh.insert_session(row, None).await.expect("seed session");
            let stored = fresh.session(id).await.unwrap().expect("fixture row");
            assert_eq!(&stored.launch, launch, "premise: {id}");
        }
        drop(fresh);

        Connection::open(&path)
            .expect("open migration fixture")
            .pragma_update(None, "user_version", 38)
            .expect("restore the v38 stamp without changing its layout");

        let migrated = SessionStore::open(&path, true)
            .await
            .expect("migrate from 38");
        let conn = Connection::open(&path).expect("read migrated stamp");
        let version: i64 = conn
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        assert_eq!(version, SCHEMA_VERSION);
        for (id, mut expected, changes) in fixtures {
            if changes {
                let SessionLaunch::Agent { selection, .. } = &mut expected else {
                    panic!("expected an agent fixture for {id}");
                };
                assert_eq!(selection.permissions, None);
                selection.permissions = Some(LaunchPermission::Yolo);
            }
            let stored = migrated.session(id).await.unwrap().expect("migrated row");
            assert_eq!(stored.launch, expected, "{id}");
        }
    }

    /// A deleted session needs no live row for cleanup. Two generations remain distinct even when one write is
    /// retried, and confirming one cleanup must leave the other intact.
    #[farhelm_testtrace::test]
    async fn pending_scope_cleanups_are_idempotent_and_retire_by_generation() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("supervisor.db");
        let id = uuid::Uuid::new_v4().to_string();
        let store = SessionStore::open(&path, true).await.expect("open");
        for generation in [4, 3, 4] {
            store
                .record_pending_scope_cleanup(&id, generation)
                .await
                .expect("record");
        }
        drop(store);

        let store = SessionStore::open(&path, true).await.expect("reopen");
        assert_eq!(
            store.pending_scope_cleanups().await.expect("list"),
            [(id.clone(), 3), (id.clone(), 4)]
        );
        store
            .retire_pending_scope_cleanup(&id, 4)
            .await
            .expect("retire generation 4");
        assert_eq!(
            store.pending_scope_cleanups().await.expect("list"),
            [(id, 3)]
        );
    }

    /// A migrated database and a freshly created one must end up with the
    /// SAME schema, or every later migration has two divergent starting
    /// points to reason about — the classic way a migration ladder rots.
    ///
    /// Scope, stated rather than implied: this compares `PRAGMA table_info`
    /// (tables, column order, type, nullability, DEFAULT, primary key) and
    /// separately asserts the properties that pragma does NOT report and
    /// that this schema depends on — `STRICT` typing,
    /// `supervisor_meta`'s single-row `CHECK`, its `CHECK`s on the seal and on
    /// the owner record (all of its fields or none), and the `CHECK`s on
    /// `sessions.terminal_kind` and `sessions.failed_before_host`. DDL text is
    /// deliberately not compared: `ALTER TABLE ADD COLUMN` produces
    /// differently punctuated SQL for an identical result.
    #[farhelm_testtrace::test]
    async fn migrated_and_fresh_schemas_agree() {
        let dir = tempfile::tempdir().expect("tempdir");
        let migrated = dir.path().join("migrated.db");
        plant_v1_database(&migrated, &[]);
        let _migrated_store = SessionStore::open(&migrated, true).await.expect("migrate");
        let fresh = dir.path().join("fresh.db");
        let _fresh_store = SessionStore::open(&fresh, true).await.expect("create");

        assert_eq!(columns_of(&migrated), columns_of(&fresh));
        // Indexes too, not just columns: the reservation table's index is
        // PARTIAL, so a migration that created an unqualified one would
        // still match column-for-column while quietly indexing an immortal
        // table in full. `sqlite_schema.sql` is what carries the `WHERE`
        // clause at all — `index_list`/`index_info` describe the columns
        // and uniqueness but not the predicate — so both are compared.
        assert_eq!(indexes_of(&migrated), indexes_of(&fresh));

        for path in [&migrated, &fresh] {
            let conn = Connection::open(path).expect("open raw");
            // SQLite creates its own statistics tables without STRICT.
            let ddl: Vec<String> = conn
                .prepare(
                    "SELECT sql FROM sqlite_schema WHERE type = 'table' \
                     AND name NOT GLOB 'sqlite_stat[0-9]*' ORDER BY name",
                )
                .expect("prepare")
                .query_map([], |r| r.get(0))
                .expect("query")
                .collect::<Result<_, _>>()
                .expect("collect");
            assert!(
                ddl.iter().all(|sql| sql.contains("STRICT")),
                "both tables must keep STRICT typing in {}: {ddl:?}",
                path.display()
            );
            // `sessions` carries a CHECK of its own (the terminal kind's), so
            // only the metadata table's DDL can say whether this one survived.
            let meta_ddl: String = conn
                .query_row(
                    "SELECT sql FROM sqlite_schema WHERE type = 'table' AND name = 'supervisor_meta'",
                    [],
                    |r| r.get(0),
                )
                .expect("supervisor_meta exists");
            assert!(
                meta_ddl.contains("CHECK"),
                "supervisor_meta must keep its single-row CHECK in {}",
                path.display()
            );
            // The CHECK is not decoration: it is what makes "the metadata
            // row" a single row rather than a convention.
            conn.execute(
                "INSERT INTO supervisor_meta (id, boot_id) VALUES (1, 'x')",
                [],
            )
            .expect_err("a second metadata row must be refused");
            // Fresh databases can have no metadata row yet. Updating the
            // singleton on both paths isolates the seal's own CHECK.
            conn.execute(
                "INSERT INTO supervisor_meta (id, sealed) VALUES (0, 0) ON CONFLICT(id) DO NOTHING",
                [],
            )
            .expect("ensure the metadata singleton exists");
            let refused_by_check = |update: &str| {
                let error = conn.execute(update, []).expect_err(update);
                assert!(
                    matches!(error, rusqlite::Error::SqliteFailure(code, _)
                        if code.extended_code == rusqlite::ffi::SQLITE_CONSTRAINT_CHECK),
                    "{update} in {}: {error:?}",
                    path.display()
                );
            };
            refused_by_check("UPDATE supervisor_meta SET sealed = 2 WHERE id = 0");
            // One owner field at a time, so that each is seen to be part of
            // the all-or-none rule.
            for owner_field in [
                "helm_owner_tag = 'ab12'",
                "helm_owner_revision = 'r1'",
                "helm_last_connected_at = 1",
            ] {
                refused_by_check(&format!(
                    "UPDATE supervisor_meta SET {owner_field} WHERE id = 0"
                ));
            }
            // `table_info` cannot see the CHECKs on `sessions` either, and
            // an upgrade adds each in a step of its own, so they are easily
            // lost on that path.
            conn.execute(
                "INSERT INTO sessions (id, title, cwd, terminal_address, created_at, terminal_kind) \
                 VALUES ('s', 't', '/', '', 0, 'screen')",
                [],
            )
            .expect_err("a terminal kind outside the vocabulary must be refused");
            conn.execute(
                "INSERT INTO sessions (id, title, cwd, terminal_address, created_at, terminal_kind) \
                 VALUES ('s', 't', '/', '', 0, 'host')",
                [],
            )
            .expect("a host row is accepted");
            refused_by_check("UPDATE sessions SET failed_before_host = 2 WHERE id = 's'");
        }
    }

    /// Removing scan bookkeeping must not erase the identities users already
    /// resume. A frozen v23 schema supplies reported, historical scan-claimed,
    /// and ambiguous rows; all retained values and their offers survive, while
    /// the three obsolete columns disappear and fresh/migrated schemas agree.
    #[farhelm_testtrace::test]
    async fn migration_24_preserves_identities_and_drops_only_scan_bookkeeping() {
        use crate::agent_kind::IntegrationSnapshot;
        use farhelm_proto::{AgentKind, RestartOffer};
        use rusqlite::types::Value;

        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("supervisor.db");
        let before = {
            let conn = Connection::open(&path).expect("create v23 fixture");
            conn.execute_batch(include_str!("../tests/fixtures/supervisor-v23.sql"))
                .expect("frozen v23 DDL");
            for (sequence, (id, identity, source, ambiguous)) in [
                ("reported", Some("reported-id"), Some("hook"), 0),
                ("historical", Some("historical-id"), None, 0),
                ("ambiguous", None, None, 1),
            ]
            .into_iter()
            .enumerate()
            {
                conn.execute(
                    "INSERT INTO sessions
                     (id,title,cwd,invocation,tmux_name,pane,created_at,outcome_state,
                      agent_kind,resume_template,canonical_cwd,captured_conversation,
                      captured_record,capture_ambiguous,first_input_at,generation,
                      launch_scoped,session_token,creation_seq,last_activity_at,
                      conversation_source,last_work_started_at,capture_ownership_version)
                     VALUES (?1,?1,'/work','claude','fh-' || ?1,'',123,'exited','claude',
                             '[\"claude\",\"--resume\",\"{conversation}\"]','/work',?2,
                             CASE WHEN ?3 = 'hook' OR ?4 = 1 THEN NULL ELSE '/records/old.jsonl' END,
                             ?4,124,7,1,?1,?5,125,?3,125000,0)",
                    rusqlite::params![id, identity, source, ambiguous, sequence as i64 + 1],
                )
                .expect("seed historical row");
            }
            assert_eq!(
                conn.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
                    .unwrap(),
                23
            );
            let old_columns = columns_of(&path);
            for name in ["captured_record", "capture_ambiguous", "first_input_at"] {
                assert!(
                    old_columns
                        .iter()
                        .any(|column| column.0 == "sessions" && column.1 == name)
                );
            }
            assert_eq!(
                conn.query_row(
                    "SELECT capture_ambiguous FROM sessions WHERE id = 'ambiguous'",
                    [],
                    |r| r.get::<_, i64>(0)
                )
                .unwrap(),
                1
            );
            // Named columns are independent of table order. Compare every
            // retained session value, not only the identity under discussion.
            let retained = old_columns
                .iter()
                .filter(|column| {
                    column.0 == "sessions"
                        && !matches!(
                            column.1.as_str(),
                            // Dropped on purpose by later schemas: the
                            // scan bookkeeping (24), the profile
                            // snapshot (25), the launch columns 26
                            // folds into one launch, checked below, the
                            // stored tmux name (34) and the parent (45).
                            "tmux_name"
                                | "parent"
                                | "captured_record"
                                | "capture_ambiguous"
                                | "first_input_at"
                                | "source_profile_id"
                                | "source_profile_name"
                                | "invocation"
                                | "agent_kind"
                                | "resume_template"
                                | "launch"
                        )
                })
                .map(|column| column.1.clone())
                .collect::<Vec<_>>()
                .join(",");
            let mut statement = conn
                .prepare(&format!("SELECT {retained} FROM sessions ORDER BY id"))
                .unwrap();
            let count = statement.column_count();
            let values = statement
                .query_map([], |row| {
                    (0..count)
                        .map(|i| row.get(i))
                        .collect::<rusqlite::Result<Vec<Value>>>()
                })
                .unwrap()
                .collect::<rusqlite::Result<Vec<_>>>()
                .unwrap();
            (retained, values)
        };
        let migrated = SessionStore::open(&path, true).await.expect("migrate v23");
        assert_eq!(migrated.load_all().await.unwrap().len(), 3);
        for (id, identity, offer) in [
            ("reported", Some("reported-id"), RestartOffer::Resume),
            ("historical", Some("historical-id"), RestartOffer::Resume),
            ("ambiguous", None, RestartOffer::NotCaptured),
        ] {
            let row = migrated.session(id).await.unwrap().expect("row survives");
            assert_eq!(row.captured_conversation.as_deref(), identity);
            assert_eq!(
                row.launch,
                farhelm_proto::SessionLaunch::Legacy {
                    invocation: "claude".to_string(),
                    agent_kind: AgentKind::Claude,
                    resume_template: Some(
                        ["claude", "--resume", "{conversation}"]
                            .map(String::from)
                            .to_vec()
                    ),
                },
                "a typed command from before launch kinds stays legacy"
            );
            let integration = IntegrationSnapshot {
                custom_reporting: None,
                restart_compatibility_refusal: None,
                kind: AgentKind::Claude,
                wrapper_prefix_words: 0,
                resume_template: row.resume_template(),
            };
            assert_eq!(
                integration.restart_offer(
                    row.captured_conversation.as_deref(),
                    row.capture_ownership_version
                ),
                offer
            );
            if let Some(identity) = identity {
                assert_eq!(
                    integration.filled_resume_argv(identity).unwrap(),
                    ["claude", "--resume", identity]
                );
            }
        }
        {
            let conn = Connection::open(&path).unwrap();
            // Schema 34 renamed `pane`; its values are retained under the
            // new name.
            let renamed = before
                .0
                .split(',')
                .map(|column| match column {
                    "pane" => "terminal_address",
                    other => other,
                })
                .collect::<Vec<_>>()
                .join(",");
            let mut statement = conn
                .prepare(&format!("SELECT {renamed} FROM sessions ORDER BY id"))
                .unwrap();
            let count = statement.column_count();
            let after = statement
                .query_map([], |row| {
                    (0..count)
                        .map(|i| row.get(i))
                        .collect::<rusqlite::Result<Vec<Value>>>()
                })
                .unwrap()
                .collect::<rusqlite::Result<Vec<_>>>()
                .unwrap();
            assert_eq!(after, before.1, "every retained value survives");
            assert_eq!(
                conn.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
                    .unwrap(),
                SCHEMA_VERSION,
                "the v23 fixture migrates all the way to the current schema"
            );
        }
        let fresh_path = dir.path().join("fresh.db");
        let _fresh = SessionStore::open(&fresh_path, true).await.unwrap();
        assert_eq!(columns_of(&path), columns_of(&fresh_path));
        assert_eq!(indexes_of(&path), indexes_of(&fresh_path));
        for name in ["captured_record", "capture_ambiguous", "first_input_at"] {
            assert!(
                !columns_of(&path)
                    .iter()
                    .any(|column| column.0 == "sessions" && column.1 == name)
            );
        }
    }

    /// Migration 20 lands ownership provenance at 0 for every old row
    /// and preserves the identity and source byte-for-byte.
    ///
    /// Why this test matters: this is the converted pre-fix
    /// reproduction — before the column existed, a historical capture
    /// was byte-identical to a freshly validated one, so no offer gate
    /// could tell them apart. The migration must adopt 0 (ownership NOT
    /// established) for history whatever `conversation_source` says: a
    /// historical `hook` value records which writer last set the column,
    /// not what that writer proved, and backfilling any of them to 1
    /// would bless captures admitted before the contract existed.
    #[farhelm_testtrace::test]
    async fn migration_20_lands_ownership_provenance_at_zero_for_old_rows() {
        let (dir, store) = fresh_store().await;
        let db_path = dir.path().join("supervisor.db");
        let mut row = launching_row("old-capture");
        row.captured_conversation = Some("conv-old".to_string());
        row.conversation_source = Some("hook".to_string());
        store
            .insert_session(row, None)
            .await
            .expect("insert migration fixture");
        drop(store);
        {
            let conn = Connection::open(&db_path).expect("open raw v19 fixture");
            restore_pre_v26_launch_columns(&conn);
            restore_pre_v25_session_profile_columns(&conn);
            conn.execute_batch(
                "ALTER TABLE sessions DROP COLUMN capture_ownership_version;
                 ALTER TABLE sessions DROP COLUMN omp_reporter_asset;
                 ALTER TABLE sessions DROP COLUMN omp_launch_program;
                 ALTER TABLE working_copies DROP COLUMN root_birth_ns;
                 ALTER TABLE working_copies DROP COLUMN path_birth_ns;
                 ALTER TABLE sessions ADD COLUMN captured_record TEXT;
                 ALTER TABLE sessions ADD COLUMN capture_ambiguous INTEGER NOT NULL DEFAULT 0;
                 ALTER TABLE sessions ADD COLUMN first_input_at INTEGER;
                 PRAGMA user_version = 19;",
            )
            .expect("downgrade the fixture to the pre-provenance schema");
            let downgraded: i64 = conn
                .query_row("PRAGMA user_version", [], |row| row.get(0))
                .expect("read downgraded version");
            assert_eq!(
                downgraded, 19,
                "the fixture premise: a genuine pre-20 database"
            );
        }

        let migrated = SessionStore::open(&db_path, true)
            .await
            .expect("migrate v19");
        let row = migrated
            .session("old-capture")
            .await
            .expect("read migrated row")
            .expect("row survives");
        assert_eq!(
            row.capture_ownership_version, 0,
            "history adopts 0 even with a historical `hook` source"
        );
        assert_eq!(
            row.captured_conversation.as_deref(),
            Some("conv-old"),
            "the identity migrates byte-preserved"
        );
        assert_eq!(
            row.conversation_source.as_deref(),
            Some("hook"),
            "the source migrates byte-preserved"
        );
        let version: i64 = Connection::open(&db_path)
            .expect("open raw")
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .expect("read user version");
        assert_eq!(
            version, SCHEMA_VERSION,
            "the migration replays the whole ladder to the current version"
        );
    }

    /// Only the authoritative admission writer establishes version 1,
    /// and its CAS compares the complete prior binding — generation,
    /// exact locator, AND proof version.
    ///
    /// Why this test matters: the atomic commit is what makes
    /// repeat-attribution-before-commit meaningful. If the CAS compared
    /// the generation alone, a readiness refresh or a concurrent report
    /// landing between verification and commit would be silently
    /// overwritten by stale evidence — including its version. If it left
    /// the generation out, a report from before a Restart could replace the
    /// conversation the new launch resumed.
    #[farhelm_testtrace::test]
    async fn admitting_a_proven_binding_commits_version_atomically_with_cas() {
        let (_dir, store) = fresh_store().await;
        store
            .insert_session(launching_row("proven"), None)
            .await
            .expect("insert admission fixture");

        assert!(
            store
                .admit_ownership_proven_conversation("proven", 0, None, 0, "conv-new")
                .await
                .expect("admit"),
            "the first admission against the pristine binding must commit"
        );
        let row = store
            .session("proven")
            .await
            .expect("read admitted row")
            .expect("row survives");
        assert_eq!(
            row.captured_conversation.as_deref(),
            Some("conv-new"),
            "the admitted identity commits"
        );
        assert_eq!(
            row.capture_ownership_version, 1,
            "only this writer establishes 1"
        );
        assert_eq!(
            row.conversation_source.as_deref(),
            Some("hook"),
            "the source commits alongside"
        );

        // A stale locator no longer matches the binding verification saw.
        assert!(
            !store
                .admit_ownership_proven_conversation("proven", 0, None, 0, "conv-stale")
                .await
                .expect("stale admission"),
            "a superseded locator must not overwrite the committed binding"
        );
        // Neither does a stale version: the CAS sees the whole binding.
        assert!(
            !store
                .admit_ownership_proven_conversation("proven", 0, Some("conv-new"), 0, "conv-new")
                .await
                .expect("stale version"),
            "a superseded version must not re-bless the binding"
        );
        let row = store
            .session("proven")
            .await
            .expect("reread admitted row")
            .expect("row survives");
        assert_eq!(
            row.captured_conversation.as_deref(),
            Some("conv-new"),
            "both stale attempts leave the committed binding alone"
        );
        assert_eq!(
            row.capture_ownership_version, 1,
            "both stale attempts leave the committed version alone"
        );

        // A relaunch keeps the conversation and its version, so after one the
        // same call differs between the launches only in the generation.
        let basis = OfferBasis {
            captured_conversation: Some("conv-new".to_string()),
            capture_ownership_version: 1,
        };
        let claim = claimed(
            store
                .begin_relaunch("proven", basis, false)
                .await
                .expect("begin relaunch"),
        );
        let relaunched = store
            .session("proven")
            .await
            .expect("read relaunched row")
            .expect("row survives");
        assert!(
            !store
                .admit_ownership_proven_conversation("proven", 0, Some("conv-new"), 1, "conv-late")
                .await
                .expect("admission from the earlier launch"),
            "an earlier launch's report must not replace the conversation"
        );
        assert_eq!(
            store.session("proven").await.expect("reread").as_ref(),
            Some(&relaunched),
            "the refused report changes nothing"
        );
        assert!(
            store
                .admit_ownership_proven_conversation(
                    "proven",
                    claim.generation,
                    Some("conv-new"),
                    1,
                    "conv-late",
                )
                .await
                .expect("admission from the current launch"),
            "the same report from the current launch commits"
        );
    }

    /// Schema 31 adds no process authority to an existing captured conversation.
    /// Populated migration and reopen distinguish preserving historical data
    /// from merely accepting an empty database; the next real admission pins it.
    #[farhelm_testtrace::test]
    async fn codex_pin_migration_preserves_old_capture_without_backfill() {
        let (dir, store) = fresh_store().await;
        let path = dir.path().join("supervisor.db");
        let mut row = launching_row("old-codex");
        row.captured_conversation = Some("historical-locator".into());
        row.capture_ownership_version = 1;
        row.conversation_source = Some("hook".into());
        store.insert_session(row, None).await.unwrap();
        drop(store);
        {
            let conn = Connection::open(&path).unwrap();
            restore_pre_v34_terminal_columns(&conn);
            conn.execute_batch(
                "ALTER TABLE sessions DROP COLUMN terminal_kind; ALTER TABLE sessions DROP COLUMN codex_report_pin; PRAGMA user_version = 30;",
            )
            .unwrap();
        }
        for _ in 0..2 {
            let reopened = SessionStore::open(&path, true).await.unwrap();
            let row = reopened.session("old-codex").await.unwrap().unwrap();
            assert_eq!(
                row.captured_conversation.as_deref(),
                Some("historical-locator")
            );
            assert_eq!(row.capture_ownership_version, 1);
            assert_eq!(row.conversation_source.as_deref(), Some("hook"));
            assert_eq!(reopened.report_pin("old-codex").await.unwrap(), None);
        }
    }

    // -----------------------------------------------------------------
    // Schema 32: the stored terminal kind
    // -----------------------------------------------------------------

    /// Every session that existed before schema 32 ran in tmux, and the
    /// upgrade must say so: a row that came out of the step as a host row
    /// would have its tmux pane id read as a socket name, and schema 42,
    /// which converts the tmux rows, would leave it alone.
    ///
    /// The step can only be watched through the rest of the ladder, which
    /// ends at schema 42's conversion, so the conversion is what shows the
    /// mark: had step 32 marked the rows `host`, step 42 would have kept the
    /// running row's address and outcome.
    ///
    /// Specified: a schema-31 database holding a confirmed running session
    /// (with an address) and a not-yet-confirmed launching one migrates
    /// through version 32 to [`SCHEMA_VERSION`] with both rows kept field for
    /// field except what schema 42 changes in a tmux row (stored `host`, no
    /// address, interrupted, [`as_schema_42_leaves_tmux_rows`]), and a second
    /// open of the migrated database reads the same rows.
    #[farhelm_testtrace::test]
    async fn terminal_kind_migration_marks_existing_sessions_tmux() {
        let (dir, store) = fresh_store().await;
        let path = dir.path().join("supervisor.db");
        insert_running(&store, "old-running").await;
        store
            .insert_session(launching_row("old-launching"), None)
            .await
            .unwrap();
        let mut before = store.load_all().await.unwrap();
        before.sort_by(|a, b| a.id.cmp(&b.id));
        assert!(
            before
                .iter()
                .any(|row| row.outcome == LastOutcome::Running && !row.terminal_address.is_empty()),
            "the fixture premise: a running row with an address, which only a tmux row loses"
        );
        let expected = as_schema_42_leaves_tmux_rows(before, &["old-launching", "old-running"]);
        drop(store);
        {
            let conn = Connection::open(&path).unwrap();
            restore_pre_v34_terminal_columns(&conn);
            conn.execute_batch(
                "ALTER TABLE sessions DROP COLUMN terminal_kind; PRAGMA user_version = 31;",
            )
            .unwrap();
            assert!(
                conn.prepare("SELECT terminal_kind FROM sessions").is_err(),
                "the fixture premise: a genuine schema-31 table without the column"
            );
        }

        for _ in 0..2 {
            let reopened = SessionStore::open(&path, true).await.unwrap();
            let mut after = reopened.load_all().await.unwrap();
            after.sort_by(|a, b| a.id.cmp(&b.id));
            assert_eq!(
                after, expected,
                "step 32 marked both rows tmux, which step 42 converted"
            );
            let conn = reopened.conn.lock();
            let raw: Vec<String> = conn
                .prepare("SELECT terminal_kind FROM sessions ORDER BY id")
                .unwrap()
                .query_map([], |r| r.get(0))
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap();
            assert_eq!(raw, vec!["host"; 2]);
            let version: i64 = conn
                .query_row("PRAGMA user_version", [], |r| r.get(0))
                .unwrap();
            assert_eq!(version, SCHEMA_VERSION);
        }
    }

    // -----------------------------------------------------------------
    // Schemas 41 and 42: the terminal kind's CHECK, rewound for fixtures
    // -----------------------------------------------------------------

    /// Rebuild the current `sessions` table on `conn` with `check` in place
    /// of schema 42's terminal kind `CHECK`, and stamp the database
    /// `version`: the way the steps to 41 and 42 rebuild it, in reverse.
    /// A fresh database cannot hold a `tmux` row; one rewound to 40 or 41
    /// can, which is how a fixture plants the rows an older build left.
    fn rewind_terminal_kind_check(conn: &Connection, check: &str, version: i64) {
        let ddl: String = conn
            .query_row(
                "SELECT sql FROM sqlite_schema WHERE type = 'table' AND name = 'sessions'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(ddl.matches(TERMINAL_KIND_CHECK_42).count(), 1, "{ddl}");
        let older = ddl.replacen(TERMINAL_KIND_CHECK_42, check, 1);
        conn.execute_batch(&format!(
            "BEGIN;
             DROP TRIGGER session_notifications_follow_sessions;
             ALTER TABLE sessions RENAME TO sessions_current;
             {older};
             INSERT INTO sessions SELECT * FROM sessions_current;
             DROP TABLE sessions_current;
             CREATE TRIGGER session_notifications_follow_sessions
                 AFTER DELETE ON sessions
                 BEGIN DELETE FROM session_notifications WHERE session_id = OLD.id; END;
             PRAGMA user_version = {version};
             COMMIT;"
        ))
        .unwrap();
    }

    /// Rewrite the current `sessions` table at `path` to schema 40's shape
    /// (its terminal kind `CHECK` with `'tmux'` and without `'agent_host'`)
    /// and stamp the database 40.
    fn rewind_to_schema_40(path: &Path) {
        rewind_terminal_kind_check(&Connection::open(path).unwrap(), TERMINAL_KIND_CHECK_40, 40);
    }

    /// Rewrite the current `sessions` table at `path` to schema 41's shape
    /// (its terminal kind `CHECK` with `'tmux'` back) and stamp the
    /// database 41.
    fn rewind_to_schema_41(path: &Path) {
        rewind_terminal_kind_check(&Connection::open(path).unwrap(), TERMINAL_KIND_CHECK_41, 41);
    }

    /// Mark the sessions `ids` at `path` as `tmux` rows, as an earlier
    /// release wrote them, in a database rewound to a schema before 42
    /// (a fresh one refuses the value).
    fn mark_tmux_rows(path: &Path, ids: &[&str]) {
        let conn = Connection::open(path).unwrap();
        for id in ids {
            let changed = conn
                .execute(
                    "UPDATE sessions SET terminal_kind = 'tmux' WHERE id = ?1",
                    [id],
                )
                .unwrap();
            assert_eq!(changed, 1, "the fixture premise: session {id} exists");
        }
    }

    /// `rows` as schema 42 leaves them when the sessions `tmux` were `tmux`
    /// rows before it: each of those a host row with no address, and
    /// interrupted when it was launching, running or being stopped. The
    /// expected state for a fixture that plants tmux rows below 42 and
    /// opens the database at [`SCHEMA_VERSION`], since no open stops short
    /// of the last step.
    fn as_schema_42_leaves_tmux_rows(
        rows: Vec<StoredSession>,
        tmux: &[&str],
    ) -> Vec<StoredSession> {
        rows.into_iter()
            .map(|mut row| {
                if tmux.contains(&row.id.as_str()) {
                    row.terminal_kind = TerminalKind::Host;
                    row.terminal_address = String::new();
                    if matches!(
                        row.outcome,
                        LastOutcome::Launching | LastOutcome::Running | LastOutcome::StopRequested
                    ) {
                        row.outcome = LastOutcome::Interrupted;
                    }
                }
                row
            })
            .collect()
    }

    /// Why: a directly integrated agent's session is stored with the
    /// terminal kind `agent_host` (R-GYJQN), which schema 40's `CHECK`
    /// refuses. The step to 41 is a table rebuild, the kind of migration
    /// that loses a row, a column's position or a trigger when it goes
    /// wrong, and the version bump is what fences a build at 40 off a
    /// database that may hold a row it would misread (R-VMF9S).
    ///
    /// Specified: a schema-40 database refuses an `agent_host` row; holding
    /// a tmux and a host session, it is refused by a process without the
    /// state directory's claim and migrates to [`SCHEMA_VERSION`] for one
    /// with it, keeping both rows field for field (except what schema 42
    /// changes in the tmux row) and ending with the same
    /// definition of every table, index and trigger as a fresh database;
    /// the migrated table then stores and reads back an `agent_host` row and
    /// still refuses a kind outside the vocabulary; a second open changes
    /// nothing.
    #[farhelm_testtrace::test]
    async fn the_agent_host_kind_migration_rebuilds_sessions_and_keeps_every_row() {
        let (dir, store) = fresh_store().await;
        let path = dir.path().join("supervisor.db");
        insert_running(&store, "tmux-running").await;
        let mut host = launching_row("host-running");
        host.terminal_kind = TerminalKind::Host;
        host.terminal_address = "abcd2345".to_string();
        host.outcome = LastOutcome::Running;
        store.insert_session(host, None).await.unwrap();
        let mut before = store.load_all().await.unwrap();
        before.sort_by(|a, b| a.id.cmp(&b.id));
        drop(store);
        // Whitespace in the stored DDL is not compared: the rebuild writes
        // the trigger's text with its own indentation, which SQLite keeps
        // verbatim and which means nothing.
        let definitions = |conn: &Connection| -> Vec<(String, String, Option<String>)> {
            conn.prepare(
                "SELECT type, name, sql FROM sqlite_schema \
                 WHERE name NOT GLOB 'sqlite_stat[0-9]*' ORDER BY type, name",
            )
            .unwrap()
            .query_map([], |r| {
                let sql: Option<String> = r.get(2)?;
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    sql.map(|sql| sql.split_whitespace().collect::<Vec<_>>().join(" ")),
                ))
            })
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
        };
        let current = definitions(&Connection::open(&path).unwrap());
        rewind_to_schema_40(&path);
        mark_tmux_rows(&path, &["tmux-running"]);
        let before = as_schema_42_leaves_tmux_rows(before, &["tmux-running"]);
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute(
                "INSERT INTO sessions (id, title, cwd, terminal_address, created_at, terminal_kind) \
                 VALUES ('a', 't', '/', 'abcd2345', 0, 'agent_host')",
                [],
            )
            .expect_err("the fixture premise: schema 40 refuses an agent host row");
        }

        let err = SessionStore::open(&path, false)
            .await
            .expect_err("a process without the claim must not migrate");
        assert!(
            format!("{err:#}").contains("schema version 40"),
            "the refusal names the version it found: {err:#}"
        );

        for _ in 0..2 {
            let reopened = SessionStore::open(&path, true).await.unwrap();
            let mut after = reopened.load_all().await.unwrap();
            after.sort_by(|a, b| a.id.cmp(&b.id));
            assert_eq!(after, before, "the rebuild changes no session's fields");
            let conn = reopened.conn.lock();
            let version: i64 = conn
                .query_row("PRAGMA user_version", [], |r| r.get(0))
                .unwrap();
            assert_eq!(version, SCHEMA_VERSION);
            assert_eq!(
                definitions(&conn),
                current,
                "the rebuilt schema is the fresh one"
            );
            conn.execute(
                "INSERT INTO sessions (id, title, cwd, terminal_address, created_at, terminal_kind) \
                 VALUES ('bad', 't', '/', '', 0, 'screen')",
                [],
            )
            .expect_err("a terminal kind outside the vocabulary is still refused");
        }

        let migrated = SessionStore::open(&path, true).await.unwrap();
        let mut agent = launching_row("agent-running");
        agent.terminal_kind = TerminalKind::AgentHost;
        agent.terminal_address = "efgh6789".to_string();
        agent.outcome = LastOutcome::Running;
        migrated.insert_session(agent.clone(), None).await.unwrap();
        let stored = migrated
            .load_all()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == "agent-running")
            .expect("the agent host row is stored");
        assert_eq!(stored.terminal_kind, TerminalKind::AgentHost);
        assert_eq!(stored.terminal_address, "efgh6789");
        let raw: String = migrated
            .conn
            .lock()
            .query_row(
                "SELECT terminal_kind FROM sessions WHERE id = 'agent-running'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(raw, "agent_host");
    }

    // -----------------------------------------------------------------
    // Schema 42: no tmux rows
    // -----------------------------------------------------------------

    /// Why: schema 42 removes the last stored trace of earlier releases'
    /// tmux terminals, and it does so by rewriting rows and settling create
    /// reservations, the two things a keyed create retry reads to decide
    /// whether to launch (R-HSF8C, R-FBJMY). Settled the wrong way, or after
    /// the address it reads was cleared, a pending reservation would let a
    /// retry launch a second agent, or replay a session that never ran; a
    /// lost row, notification or trigger would lose history the maintainer
    /// chose to keep (R-2Q321). The step also rebuilds `sessions`, the kind
    /// of migration that loses a row or a column's position when it goes
    /// wrong, and the version bump is what fences a build at 41 off a
    /// database it would misread (R-BPV4V).
    ///
    /// Specified: a schema-41 database holding `tmux` rows (a pending
    /// create confirmed by its address, one confirmed only by a
    /// conversation report, one with neither, an exited row with an
    /// address, a running row with an address), a running `host` row with a
    /// pending reservation and a running `agent_host` row, and resolved and
    /// unresolved `old_terminal` and `old_terminal_ended` notifications, is
    /// refused by a process without the state directory's claim, and for
    /// one with it opens at [`SCHEMA_VERSION`] with:
    /// - the pending reservations of the two confirmed tmux rows `Created`,
    ///   the unconfirmed one's `Failed` as a `Conflict` naming its session
    ///   and the old terminal and telling the user to create it again, and
    ///   the host row's still `Pending`;
    /// - every tmux row a `host` row with no address, the live ones
    ///   interrupted and the exited one still exited with its code, and the
    ///   host and agent host rows unchanged, every other field kept
    ///   ([`as_schema_42_leaves_tmux_rows`]);
    /// - every notification row byte for byte as it was, readable through
    ///   the store with its text and resolved flag;
    /// - the same definition of every table, index and trigger as a fresh
    ///   database, so `tmux` is refused as a kind and the trigger still
    ///   deletes a session's notifications with it;
    ///
    /// and a second open changes nothing.
    #[farhelm_testtrace::test]
    async fn schema_42_settles_and_rewrites_the_tmux_rows_and_keeps_the_rest() {
        let (dir, store) = fresh_store().await;
        let path = dir.path().join("supervisor.db");
        let claim = |key: &str| IntentClaim {
            intent_key: key.to_string(),
            fingerprint: format!("fp-{key}"),
            dedup_scope: DedupScope::SessionLifetime,
        };
        for (id, key) in [
            ("tmux-by-address", "address-key"),
            ("tmux-by-report", "report-key"),
            ("tmux-unconfirmed", "unconfirmed-key"),
        ] {
            store
                .insert_session(launching_row(id), Some(claim(key)))
                .await
                .unwrap();
        }
        let mut exited = launching_row("tmux-exited");
        exited.terminal_address = "%2".to_string();
        exited.outcome = LastOutcome::Exited {
            exit_code: Some(3),
            annotation: None,
        };
        store.insert_session(exited, None).await.unwrap();
        let mut live = launching_row("tmux-live");
        live.terminal_address = "%3".to_string();
        live.outcome = LastOutcome::Running;
        store.insert_session(live, None).await.unwrap();
        let mut host = launching_row("host-running");
        host.terminal_address = "abcd2345".to_string();
        host.outcome = LastOutcome::Running;
        store
            .insert_session(host, Some(claim("host-key")))
            .await
            .unwrap();
        let mut agent = launching_row("agent-running");
        agent.terminal_kind = TerminalKind::AgentHost;
        agent.terminal_address = "efgh6789".to_string();
        agent.outcome = LastOutcome::Running;
        store.insert_session(agent, None).await.unwrap();
        // What a crashed create left before its confirmation: an address
        // recorded with no confirmation, and a report that arrived first.
        store
            .conn
            .lock()
            .execute_batch(
                "UPDATE sessions SET terminal_address = '%1' WHERE id = 'tmux-by-address';
                 UPDATE sessions SET conversation_source = 'hook' WHERE id = 'tmux-by-report';",
            )
            .unwrap();
        let mut before = store.load_all().await.unwrap();
        before.sort_by(|a, b| a.id.cmp(&b.id));
        assert_eq!(
            store.pending_reservations().await.unwrap().len(),
            4,
            "the fixture premise: four pending reservations"
        );
        let tmux = [
            "tmux-by-address",
            "tmux-by-report",
            "tmux-exited",
            "tmux-live",
            "tmux-unconfirmed",
        ];
        let expected = as_schema_42_leaves_tmux_rows(before, &tmux);
        drop(store);
        let definitions = |conn: &Connection| -> Vec<(String, String, Option<String>)> {
            conn.prepare(
                "SELECT type, name, sql FROM sqlite_schema \
                 WHERE name NOT GLOB 'sqlite_stat[0-9]*' ORDER BY type, name",
            )
            .unwrap()
            .query_map([], |r| {
                let sql: Option<String> = r.get(2)?;
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    sql.map(|sql| sql.split_whitespace().collect::<Vec<_>>().join(" ")),
                ))
            })
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
        };
        let current = definitions(&Connection::open(&path).unwrap());
        rewind_to_schema_41(&path);
        mark_tmux_rows(&path, &tmux);
        // Every column, so a migration that reset a generation or a
        // recorded time would show here too.
        type NotificationRow = (String, i64, String, i64, i64, String, Option<i64>);
        let notifications = |conn: &Connection| -> Vec<NotificationRow> {
            conn.prepare(
                "SELECT session_id, seq, kind, generation, recorded_at, text, resolved_at \
                 FROM session_notifications ORDER BY session_id, seq",
            )
            .unwrap()
            .query_map([], |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                    r.get(6)?,
                ))
            })
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
        };
        let notifications_before = {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(
                "INSERT INTO session_notifications
                     (session_id, seq, kind, generation, recorded_at, text, resolved_at)
                 VALUES
                     ('tmux-exited', 1, 'old_terminal', 0, 10, 'an old warning', 20),
                     ('tmux-exited', 2, 'old_terminal_ended', 0, 30, 'an old notice', NULL),
                     ('tmux-live', 1, 'old_terminal', 2, 40, 'an open warning', NULL);",
            )
            .unwrap();
            notifications(&conn)
        };

        let err = SessionStore::open(&path, false)
            .await
            .expect_err("a process without the claim must not migrate");
        assert!(
            format!("{err:#}").contains("schema version 41"),
            "the refusal names the version it found: {err:#}"
        );

        for _ in 0..2 {
            let reopened = SessionStore::open(&path, true).await.unwrap();
            let outcome = |key: &'static str| {
                let reopened = &reopened;
                async move {
                    reopened
                        .reservation(key)
                        .await
                        .unwrap()
                        .unwrap_or_else(|| panic!("reservation {key} is kept"))
                        .outcome
                }
            };
            assert_eq!(outcome("address-key").await, ReservationOutcome::Created);
            assert_eq!(outcome("report-key").await, ReservationOutcome::Created);
            match outcome("unconfirmed-key").await {
                ReservationOutcome::Failed { kind, message } => {
                    assert_eq!(kind, farhelm_proto::ErrorKind::Conflict);
                    assert!(
                        message.contains("session tmux-unconfirmed")
                            && message.contains("old tmux terminal")
                            && message.ends_with(". Start the session again"),
                        "{message}"
                    );
                }
                other => panic!("the unconfirmed create must be refused: {other:?}"),
            }
            assert_eq!(outcome("host-key").await, ReservationOutcome::Pending);

            let mut after = reopened.load_all().await.unwrap();
            after.sort_by(|a, b| a.id.cmp(&b.id));
            assert_eq!(
                after, expected,
                "only the tmux rows change, as schema 42 says"
            );
            assert_eq!(
                reopened
                    .session_notification_records("tmux-exited")
                    .await
                    .unwrap()
                    .iter()
                    .map(|n| (n.notification.text.as_str(), n.notification.resolved))
                    .collect::<Vec<_>>(),
                vec![("an old notice", false), ("an old warning", true)],
                "an old notification still loads with its text and resolved flag"
            );
            let conn = reopened.conn.lock();
            let version: i64 = conn
                .query_row("PRAGMA user_version", [], |r| r.get(0))
                .unwrap();
            assert_eq!(version, SCHEMA_VERSION);
            assert_eq!(notifications(&conn), notifications_before);
            assert_eq!(
                definitions(&conn),
                current,
                "the rebuilt schema is the fresh one"
            );
            conn.execute(
                "UPDATE sessions SET terminal_kind = 'tmux' WHERE id = 'host-running'",
                [],
            )
            .expect_err("the narrowed CHECK refuses a tmux row");
        }

        let conn = Connection::open(&path).unwrap();
        conn.execute("DELETE FROM sessions WHERE id = 'tmux-exited'", [])
            .unwrap();
        let left: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM session_notifications WHERE session_id = 'tmux-exited'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            left, 0,
            "the rebuilt table still deletes a session's notifications with it"
        );
    }

    // -----------------------------------------------------------------
    // Schema 33: the marker that host terminals can be turned on
    // -----------------------------------------------------------------

    /// Schema 33 changes no table: it only makes every build at 32 refuse a
    /// database that a supervisor able to create host terminals has opened.
    /// A marker step that touched rows or tables, or skipped the version,
    /// would be a migration nobody reviewed as one, or would leave a database
    /// that a build at 32 still opens and misreads.
    ///
    /// Specified: two copies of one database in the shape schemas 32 and 33
    /// share, holding a running tmux session and a running host session (its
    /// socket name in `pane`), one stamped 32 and the other 33, both open at
    /// [`SCHEMA_VERSION`] with every row kept field for field and the same
    /// definition of every table, index and trigger, so the 32-to-33 step
    /// adds nothing to what the later steps do (the tmux row changed only
    /// as schema 42 changes one); a second open reads the
    /// same; a process that does not hold the state directory's claim
    /// refuses to take the schema-32 copy anywhere, as for any other step.
    /// (Since schema 34 rebuilds `sessions`, the step can no longer be
    /// watched alone: comparing against the copy that starts at 33 is what
    /// isolates it.)
    #[farhelm_testtrace::test]
    async fn the_schema_33_marker_changes_no_table_and_keeps_every_row() {
        let (dir, store) = fresh_store().await;
        let at_33 = dir.path().join("supervisor.db");
        insert_running(&store, "tmux-running").await;
        let mut host = launching_row("host-running");
        host.terminal_kind = TerminalKind::Host;
        host.terminal_address = "abcd2345".to_string();
        host.outcome = LastOutcome::Running;
        store.insert_session(host, None).await.unwrap();
        let mut before = store.load_all().await.unwrap();
        before.sort_by(|a, b| a.id.cmp(&b.id));
        drop(store);
        // Preserve the comparison of implicit indexes and triggers. Only
        // planner statistics vary with the data each owning open finds.
        let definitions = |conn: &Connection| -> Vec<(String, String, Option<String>)> {
            conn.prepare(
                "SELECT type, name, sql FROM sqlite_schema \
                 WHERE name NOT GLOB 'sqlite_stat[0-9]*' ORDER BY type, name",
            )
            .unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
        };
        let at_32 = dir.path().join("at-32.db");
        {
            let conn = Connection::open(&at_33).unwrap();
            rewind_terminal_kind_check(&conn, TERMINAL_KIND_CHECK_40, 33);
            restore_pre_v34_terminal_columns(&conn);
            conn.execute_batch("PRAGMA user_version = 33;").unwrap();
        }
        mark_tmux_rows(&at_33, &["tmux-running"]);
        let before = as_schema_42_leaves_tmux_rows(before, &["tmux-running"]);
        Connection::open(&at_33)
            .unwrap()
            .execute("VACUUM INTO ?1", [at_32.to_str().unwrap()])
            .unwrap();
        Connection::open(&at_32)
            .unwrap()
            .execute_batch("PRAGMA user_version = 32;")
            .unwrap();

        let err = SessionStore::open(&at_32, false)
            .await
            .expect_err("a process without the claim must not migrate");
        assert!(
            format!("{err:#}").contains("schema version 32"),
            "the refusal names the version it found: {err:#}"
        );

        for _ in 0..2 {
            let mut opened = Vec::new();
            for path in [&at_32, &at_33] {
                let reopened = SessionStore::open(path, true).await.unwrap();
                let mut after = reopened.load_all().await.unwrap();
                after.sort_by(|a, b| a.id.cmp(&b.id));
                assert_eq!(after, before, "the steps change no session's fields");
                let conn = reopened.conn.lock();
                let version: i64 = conn
                    .query_row("PRAGMA user_version", [], |r| r.get(0))
                    .unwrap();
                assert_eq!(version, SCHEMA_VERSION);
                opened.push(definitions(&conn));
            }
            assert_eq!(
                opened[0], opened[1],
                "the marker adds no table, index or trigger change of its own"
            );
        }
    }

    // -----------------------------------------------------------------
    // Schema 34: no stored tmux names, a neutral terminal address
    // -----------------------------------------------------------------

    /// Build a schema-33 database at `path` holding the rows schema 34 has
    /// to carry across, and return them as this build reads them once the
    /// whole ladder ran (the tmux rows as schema 42 leaves them,
    /// [`as_schema_42_leaves_tmux_rows`]).
    ///
    /// The rows: a running tmux session (pane `%3`), a tmux session whose
    /// launch is unconfirmed (no pane, a pending reservation keyed
    /// `pending-key`), a running host session (its socket name in `pane`,
    /// with one notification), and a refusal reserved under `refused-key`
    /// with no session row. Built by writing a current database and then
    /// rebuilding both tables in their exact schema-33 shape
    /// ([`V33_TERMINAL_TABLES`]: `tmux_name` `UNIQUE` between `cwd` and
    /// `pane`, the very column the step cannot drop in place), so every value
    /// in the pre-34 columns is the `fh-<id>` every earlier build wrote.
    async fn plant_v33_terminal_rows(path: &Path) -> Vec<StoredSession> {
        let store = SessionStore::open(path, true).await.unwrap();
        let mut tmux = launching_row("tmux-running");
        tmux.terminal_address = "%3".to_string();
        tmux.outcome = LastOutcome::Running;
        store.insert_session(tmux, None).await.unwrap();
        let claim = |key: &str| IntentClaim {
            intent_key: key.to_string(),
            fingerprint: format!("fp-{key}"),
            dedup_scope: DedupScope::SessionLifetime,
        };
        store
            .insert_session(launching_row("tmux-launching"), Some(claim("pending-key")))
            .await
            .unwrap();
        let mut host = launching_row("host-running");
        host.terminal_kind = TerminalKind::Host;
        host.terminal_address = "abcd2345".to_string();
        host.outcome = LastOutcome::Running;
        store.insert_session(host, None).await.unwrap();
        store
            .record_failed_intent(
                claim("refused-key"),
                "refused-session",
                farhelm_proto::ErrorKind::InvalidRequest,
                "refused before launch",
            )
            .await
            .unwrap();
        let mut rows = store.load_all().await.unwrap();
        rows.sort_by(|a, b| a.id.cmp(&b.id));
        drop(store);
        let conn = Connection::open(path).unwrap();
        conn.execute(
            "INSERT INTO session_notifications \
             (session_id, seq, kind, generation, recorded_at, text) \
             VALUES ('host-running', 1, 'kind', 0, 1, 'text')",
            [],
        )
        .unwrap();
        conn.execute_batch(V33_TERMINAL_TABLES).unwrap();
        conn.execute_batch(
            "UPDATE sessions SET terminal_kind = 'tmux' \
             WHERE id IN ('tmux-running', 'tmux-launching');
             PRAGMA user_version = 33;",
        )
        .unwrap();
        as_schema_42_leaves_tmux_rows(rows, &["tmux-running", "tmux-launching"])
    }

    /// Rebuild a current database's `sessions` and `create_reservations` in
    /// the shape schema 33 gave them, verbatim as that build's fresh DDL
    /// wrote them, with every row and the derived `fh-<id>` names. `parent`,
    /// which schema 45 dropped, comes back empty. Frozen here like
    /// `V1_SCHEMA`, so that it keeps testing the step after the current DDL
    /// moves on. The pending index is recreated with the fresh DDL's exact
    /// text, whitespace included, because schema 34 leaves the index alone
    /// and the test compares its stored text with a fresh database's.
    const V33_TERMINAL_TABLES: &str = "
        DROP TRIGGER session_notifications_follow_sessions;
        ALTER TABLE sessions RENAME TO sessions_at_34;
        CREATE TABLE sessions (
            id            TEXT PRIMARY KEY,
            title         TEXT NOT NULL,
            cwd           TEXT NOT NULL,
            tmux_name     TEXT NOT NULL UNIQUE,
            pane          TEXT NOT NULL,
            created_at    INTEGER NOT NULL,
            outcome_state TEXT NOT NULL DEFAULT 'launching',
            exit_code     INTEGER,
            annotation    TEXT,
            error_detail  TEXT,
            canonical_cwd         TEXT,
            captured_conversation TEXT,
            generation            INTEGER NOT NULL DEFAULT 0,
            launch_scoped         INTEGER NOT NULL DEFAULT 0,
            parent                TEXT,
            session_token         TEXT,
            creation_seq          INTEGER,
            last_activity_at      INTEGER NOT NULL DEFAULT 0,
            conversation_source   TEXT,
            last_work_started_at  INTEGER NOT NULL DEFAULT 0,
            fresh_checkout_id     TEXT,
            capture_ownership_version INTEGER NOT NULL DEFAULT 0,
            omp_reporter_asset TEXT,
            omp_launch_program TEXT,
            session_launch     TEXT,
            launch_hooked      INTEGER NOT NULL DEFAULT 0,
            launch_boot_ended  INTEGER NOT NULL DEFAULT 0,
            codex_report_pin TEXT,
            terminal_kind TEXT NOT NULL DEFAULT 'tmux'
                CHECK (terminal_kind IN ('tmux', 'host'))
        ) STRICT;
        INSERT INTO sessions
            (id, title, cwd, tmux_name, pane, created_at, outcome_state, exit_code,
             annotation, error_detail, canonical_cwd, captured_conversation, generation,
             launch_scoped, parent, session_token, creation_seq, last_activity_at,
             conversation_source, last_work_started_at, fresh_checkout_id,
             capture_ownership_version, omp_reporter_asset, omp_launch_program,
             session_launch, launch_hooked, launch_boot_ended, codex_report_pin,
             terminal_kind)
        SELECT id, title, cwd, 'fh-' || id, terminal_address, created_at, outcome_state,
             exit_code, annotation, error_detail, canonical_cwd, captured_conversation,
             generation, launch_scoped, NULL, session_token, creation_seq,
             last_activity_at, conversation_source, last_work_started_at,
             fresh_checkout_id, capture_ownership_version, omp_reporter_asset,
             omp_launch_program, session_launch, launch_hooked, launch_boot_ended,
             codex_report_pin, terminal_kind
        FROM sessions_at_34;
        DROP TABLE sessions_at_34;
        CREATE TRIGGER session_notifications_follow_sessions
            AFTER DELETE ON sessions
            BEGIN DELETE FROM session_notifications WHERE session_id = OLD.id; END;
        DROP INDEX create_reservations_pending;
        ALTER TABLE create_reservations RENAME TO reservations_at_34;
        CREATE TABLE create_reservations (
            intent_key   TEXT PRIMARY KEY,
            fingerprint  TEXT NOT NULL,
            state        TEXT NOT NULL,
            session_id   TEXT NOT NULL,
            tmux_name    TEXT NOT NULL,
            error_kind   TEXT,
            error_detail TEXT,
            created_at   INTEGER NOT NULL,
            dedup_scope  TEXT NOT NULL DEFAULT 'permanent'
        ) STRICT;
        INSERT INTO create_reservations
            (intent_key, fingerprint, state, session_id, tmux_name, error_kind,
             error_detail, created_at, dedup_scope)
        SELECT intent_key, fingerprint, state, session_id, 'fh-' || session_id, error_kind,
             error_detail, created_at, dedup_scope
        FROM reservations_at_34;
        DROP TABLE reservations_at_34;
        CREATE INDEX create_reservations_pending
                 ON create_reservations (session_id) WHERE state = 'pending';";

    /// The names of `table`'s columns in `path`'s database.
    fn column_names(path: &Path, table: &str) -> Vec<String> {
        columns_of(path)
            .into_iter()
            .filter(|column| column.0 == table)
            .map(|column| column.1)
            .collect()
    }

    /// Schema 34 is the migration that takes tmux out of what a session
    /// stores for a terminal that is not a tmux one (goal criterion 6): the
    /// two `tmux_name` columns go, and `pane`, which held a host's socket
    /// name under a tmux name, becomes `terminal_address`. It rebuilds
    /// `sessions`, the one table every session lives in, so it is the step
    /// most able to lose a row, a column's value, a reservation, or the
    /// trigger that deletes a session's notifications with it.
    ///
    /// Specified: a schema-33 database ([`plant_v33_terminal_rows`]) opens at
    /// [`SCHEMA_VERSION`] with every session field for field as before, its
    /// address being the old `pane` (a socket name), except what schema 42
    /// changes in the tmux rows (no address, interrupted);
    /// neither `sessions` nor `create_reservations` has a `tmux_name` column
    /// and `sessions` has no `pane`; both reservations keep their fingerprint
    /// and session, the pending one settled by schema 42;
    /// the columns and indexes are those of a fresh database; the host session's notification survives the upgrade
    /// and disappears when its session is deleted; and a second open
    /// reads the same rows.
    #[farhelm_testtrace::test]
    async fn schema_34_drops_tmux_names_and_keeps_every_session_and_reservation() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("supervisor.db");
        let before = plant_v33_terminal_rows(&path).await;
        assert!(
            column_names(&path, "sessions").contains(&"tmux_name".to_string())
                && column_names(&path, "create_reservations").contains(&"tmux_name".to_string()),
            "the fixture premise: a schema-33 database with its tmux names"
        );
        assert!(
            indexes_of(&path)
                .iter()
                .any(|index| index.2 != 0 && index.3 == ["tmux_name".to_string()]),
            "the fixture premise: `sessions.tmux_name` is UNIQUE, as at 33: {:?}",
            indexes_of(&path)
        );
        let reservations_before = {
            let conn = Connection::open(&path).unwrap();
            let rows: Vec<(String, String, String, String)> = conn
                .prepare(
                    "SELECT intent_key, fingerprint, state, session_id FROM create_reservations \
                     ORDER BY intent_key",
                )
                .unwrap()
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap();
            rows
        };
        assert_eq!(
            reservations_before.len(),
            2,
            "the fixture premise: two reservations"
        );

        for _ in 0..2 {
            let store = SessionStore::open(&path, true).await.unwrap();
            let mut after = store.load_all().await.unwrap();
            after.sort_by(|a, b| a.id.cmp(&b.id));
            assert_eq!(after, before, "the migration changes no session's fields");
            assert_eq!(
                after
                    .iter()
                    .map(|row| (
                        row.id.as_str(),
                        row.terminal_kind,
                        row.terminal_address.as_str()
                    ))
                    .collect::<Vec<_>>(),
                vec![
                    ("host-running", TerminalKind::Host, "abcd2345"),
                    ("tmux-launching", TerminalKind::Host, ""),
                    ("tmux-running", TerminalKind::Host, ""),
                ]
            );
            for key in ["pending-key", "refused-key"] {
                let reservation = store.reservation(key).await.unwrap().expect("kept");
                let (_, fingerprint, _, session_id) =
                    reservations_before.iter().find(|row| row.0 == key).unwrap();
                assert_eq!(
                    (&reservation.fingerprint, &reservation.session_id),
                    (fingerprint, session_id),
                    "reservation {key}"
                );
            }
            assert!(
                store.pending_reservations().await.unwrap().is_empty(),
                "schema 42 settled the unconfirmed tmux row's pending reservation"
            );
            drop(store);
            assert!(!column_names(&path, "sessions").contains(&"tmux_name".to_string()));
            assert!(!column_names(&path, "sessions").contains(&"pane".to_string()));
            assert!(!column_names(&path, "create_reservations").contains(&"tmux_name".to_string()));
        }
        let fresh = dir.path().join("fresh.db");
        drop(SessionStore::open(&fresh, true).await.unwrap());
        assert_eq!(columns_of(&path), columns_of(&fresh));
        assert_eq!(indexes_of(&path), indexes_of(&fresh));

        let conn = Connection::open(&path).unwrap();
        let retained: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM session_notifications WHERE session_id = 'host-running'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            retained, 1,
            "premise: the notification survived the upgrade"
        );
        conn.execute("DELETE FROM sessions WHERE id = 'host-running'", [])
            .unwrap();
        let notifications: i64 = conn
            .query_row("SELECT COUNT(*) FROM session_notifications", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(
            notifications, 0,
            "the rebuilt table still deletes a session's notifications with it"
        );
    }

    /// Schema 34 derives a tmux row's session name from its id instead of
    /// storing it, which is only sound because every stored name already is
    /// `fh-<id>`. A database where one is not (only a hand edit makes one)
    /// must not be migrated by a guess: the tmux row would then point at a
    /// tmux session it never had and read as gone.
    ///
    /// Specified: a schema-33 database in which one session's stored tmux
    /// name, or one pending reservation's, is not `fh-` and its session's id
    /// refuses to open, naming that session or reservation, and stays at
    /// version 33 with its `tmux_name` and `pane` columns and the edited value
    /// intact. A settled reservation's name, which nothing ever read again,
    /// does not stop the upgrade.
    #[farhelm_testtrace::test]
    async fn schema_34_refuses_a_stored_tmux_name_it_would_not_derive() {
        for (table, edit, named) in [
            (
                "sessions",
                "UPDATE sessions SET tmux_name = 'fh-renamed' WHERE id = 'tmux-running'",
                "session tmux-running",
            ),
            (
                "create_reservations",
                "UPDATE create_reservations SET tmux_name = 'fh-renamed' \
                 WHERE intent_key = 'pending-key'",
                "create reservation pending-key",
            ),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("supervisor.db");
            plant_v33_terminal_rows(&path).await;
            Connection::open(&path).unwrap().execute(edit, []).unwrap();

            let err = SessionStore::open(&path, true)
                .await
                .expect_err("a tmux name the build would not derive refuses the upgrade");
            let message = format!("{err:#}");
            assert!(
                message.contains(named) && message.contains("fh-renamed"),
                "the refusal names the {table} row and its name: {message}"
            );

            let conn = Connection::open(&path).unwrap();
            let version: i64 = conn
                .query_row("PRAGMA user_version", [], |r| r.get(0))
                .unwrap();
            assert_eq!(version, 33, "the refused migration left the database at 33");
            let edited: i64 = conn
                .query_row(
                    &format!("SELECT COUNT(*) FROM {table} WHERE tmux_name = 'fh-renamed'"),
                    [],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(edited, 1, "the stored name is still there");
            assert!(conn.prepare("SELECT pane FROM sessions").is_ok());
        }

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("supervisor.db");
        plant_v33_terminal_rows(&path).await;
        Connection::open(&path)
            .unwrap()
            .execute(
                "UPDATE create_reservations SET tmux_name = 'fh-renamed' \
                 WHERE intent_key = 'refused-key'",
                [],
            )
            .unwrap();
        let store = SessionStore::open(&path, true)
            .await
            .expect("a settled reservation's name does not stop the upgrade");
        assert!(store.reservation("refused-key").await.unwrap().is_some());
    }

    /// A row written without naming its terminal kind is refused, rather than
    /// quietly becoming a tmux row. Schema 34's rebuild dropped the column's
    /// old `'tmux'` default: every writer names the kind, so the default could
    /// only ever turn a writer's mistake into a row read in the wrong place
    /// (a host's socket name taken for a pane id).
    ///
    /// Specified: an `INSERT` into `sessions` that leaves `terminal_kind` out
    /// fails, and the same insert naming the kind succeeds and reads back
    /// with that kind.
    #[farhelm_testtrace::test]
    async fn a_row_written_without_a_terminal_kind_is_refused() {
        let (_dir, store) = fresh_store().await;
        store
            .insert_session(launching_row("original"), None)
            .await
            .unwrap();
        {
            let conn = store.conn.lock();
            conn.execute(
                "INSERT INTO sessions \
                 (id, title, cwd, terminal_address, created_at, creation_seq, session_launch) \
                 SELECT 'copy', title, cwd, terminal_address, created_at, 99, session_launch \
                 FROM sessions WHERE id = 'original'",
                [],
            )
            .expect_err("a row without its terminal kind must be refused");
            conn.execute(
                "INSERT INTO sessions \
             (id, title, cwd, terminal_address, created_at, creation_seq, session_launch, \
              terminal_kind) \
             SELECT 'copy', title, cwd, terminal_address, created_at, 99, session_launch, 'host' \
             FROM sessions WHERE id = 'original'",
                [],
            )
            .expect("the premise: the same row naming its kind is accepted");
        }
        let copy = store
            .session("copy")
            .await
            .unwrap()
            .expect("the copy exists");
        assert_eq!(copy.terminal_kind, TerminalKind::Host);
    }

    /// A host row must come back as a host row, with its socket name as its
    /// terminal address, through every read path and across a restart that
    /// is aborted.
    /// A create writes `host`, and its own tests read the row back through
    /// the service; this
    /// round trip pins the store's half of that on its own.
    ///
    /// Specified: a [`TerminalKind::Host`] row inserted with a socket name
    /// for its address reads back unchanged through `session` and
    /// `load_all`; a relaunch keeps the kind while it empties the address;
    /// aborting that relaunch restores the socket name under the same kind.
    #[farhelm_testtrace::test]
    async fn a_host_terminal_kind_round_trips_and_survives_an_aborted_relaunch() {
        let (_dir, store) = fresh_store().await;
        let mut row = launching_row("host-row");
        row.terminal_kind = TerminalKind::Host;
        row.terminal_address = "abcd2345".to_string();
        row.outcome = LastOutcome::Running;
        store.insert_session(row.clone(), None).await.unwrap();

        let read = store
            .session("host-row")
            .await
            .unwrap()
            .expect("row exists");
        assert_eq!(read.terminal_kind, TerminalKind::Host);
        assert_eq!(read.terminal_address, "abcd2345");
        let loaded = store.load_all().await.unwrap();
        assert_eq!(loaded, vec![read.clone()], "both read paths agree");
        assert_eq!(
            read,
            StoredSession {
                creation_seq: read.creation_seq,
                ..row
            },
            "every field round-trips, not just the kind"
        );

        let RelaunchDecision::Claimed(claim) = store
            .begin_relaunch(
                "host-row",
                OfferBasis {
                    captured_conversation: None,
                    capture_ownership_version: 0,
                },
                false,
            )
            .await
            .unwrap()
        else {
            panic!("the relaunch must be claimed");
        };
        let relaunching = store.session("host-row").await.unwrap().unwrap();
        assert_eq!(
            relaunching.terminal_address, "",
            "the fixture premise: the relaunch emptied the address"
        );
        assert_eq!(relaunching.terminal_kind, TerminalKind::Host);

        assert!(
            store
                .abort_relaunch("host-row", claim.generation, &claim.prior)
                .await
                .unwrap()
        );
        let restored = store.session("host-row").await.unwrap().unwrap();
        assert_eq!(restored.terminal_address, "abcd2345");
        assert_eq!(restored.terminal_kind, TerminalKind::Host);
    }

    /// A relaunch into the other kind of host writes the new kind with its
    /// generation, and an abort puts the old kind back with the old address.
    ///
    /// Why: from the generation claim on, a supervisor that dies must look
    /// for the new launch where it runs (a terminal host by its tag, an
    /// agent host in the agent socket directory), so the kind cannot wait
    /// for the confirmation; but a restart that fails definitively restores
    /// the old address, which must then be read in the directory of the kind
    /// that wrote it (R-D2PVJ). Specified: a running host row with socket
    /// `abcd2345`, relaunched with `Some(AgentHost)`, reads as an agent host
    /// row with an empty address at the next generation, and its claim's
    /// prior run says host; aborting restores `abcd2345` under the host kind.
    /// A relaunch with `None` keeps the kind.
    #[farhelm_testtrace::test]
    async fn a_relaunch_into_another_kind_writes_it_and_an_abort_restores_the_old_one() {
        let (_dir, store) = fresh_store().await;
        let mut row = launching_row("moving");
        row.terminal_address = "abcd2345".to_string();
        row.outcome = LastOutcome::Running;
        store.insert_session(row, None).await.unwrap();
        let basis = || OfferBasis {
            captured_conversation: None,
            capture_ownership_version: 0,
        };

        let RelaunchDecision::Claimed(claim) = store
            .begin_relaunch_named(
                "moving",
                basis(),
                false,
                false,
                Some(TerminalKind::AgentHost),
                None,
                None,
            )
            .await
            .unwrap()
        else {
            panic!("the relaunch must be claimed");
        };
        assert_eq!(claim.prior.terminal_kind, TerminalKind::Host);
        assert_eq!(claim.prior.terminal_address, "abcd2345");
        let moving = store.session("moving").await.unwrap().unwrap();
        assert_eq!(
            (
                moving.terminal_kind,
                moving.terminal_address.as_str(),
                moving.generation
            ),
            (TerminalKind::AgentHost, "", claim.generation)
        );

        assert!(
            store
                .abort_relaunch("moving", claim.generation, &claim.prior)
                .await
                .unwrap()
        );
        let restored = store.session("moving").await.unwrap().unwrap();
        assert_eq!(
            (restored.terminal_kind, restored.terminal_address.as_str()),
            (TerminalKind::Host, "abcd2345")
        );

        let RelaunchDecision::Claimed(_) = store
            .begin_relaunch_named("moving", basis(), false, false, None, None, None)
            .await
            .unwrap()
        else {
            panic!("the relaunch must be claimed");
        };
        assert_eq!(
            store
                .session("moving")
                .await
                .unwrap()
                .unwrap()
                .terminal_kind,
            TerminalKind::Host,
            "no kind keeps the row's"
        );
    }

    /// The `CHECK` keeps the kind to the two values this build can act on,
    /// and the decoder refuses anything that gets past it (a hand edit with
    /// checks off) instead of guessing a kind and misreading
    /// `terminal_address`.
    ///
    /// Specified: writing any other kind is refused by SQLite; a row holding
    /// one anyway makes reading that session fail with an error naming the
    /// session and the value.
    #[farhelm_testtrace::test]
    async fn an_unknown_terminal_kind_is_refused_on_write_and_on_read() {
        let (_dir, store) = fresh_store().await;
        store
            .insert_session(launching_row("odd-kind"), None)
            .await
            .unwrap();
        {
            let conn = store.conn.lock();
            conn.execute(
                "UPDATE sessions SET terminal_kind = 'screen' WHERE id = 'odd-kind'",
                [],
            )
            .expect_err("the CHECK refuses a kind outside the vocabulary");
            conn.execute_batch(
                "PRAGMA ignore_check_constraints = ON;
                 UPDATE sessions SET terminal_kind = 'screen' WHERE id = 'odd-kind';
                 PRAGMA ignore_check_constraints = OFF;",
            )
            .unwrap();
        }
        let error = store
            .session("odd-kind")
            .await
            .expect_err("an unknown kind must not decode");
        let message = format!("{error:#}");
        assert!(
            message.contains("odd-kind") && message.contains("screen"),
            "the refusal names the session and the value: {message}"
        );
        store
            .load_all()
            .await
            .expect_err("loading every session refuses the same row");
    }

    /// Real Claude and Codex launches exercise the same pin persistence contract.
    /// Each case carries its ownership version, durable warning spelling, and a
    /// resumable capture in its vendor's vocabulary. A generic row would miss
    /// Claude's version-0 Restart compatibility, while a bare Codex id is not a
    /// resumable locator even at ownership version 1.
    fn report_pin_rows(id: &str) -> [(StoredSession, i64, &'static str, &'static str); 2] {
        use farhelm_proto::AgentKind;

        [
            (
                AgentKind::Claude,
                "claude",
                "--resume",
                0,
                "claude_pin_corrected",
                "first",
            ),
            (
                AgentKind::Codex,
                "codex",
                "resume",
                1,
                "codex_pin_corrected",
                r#"codex:{"version":1,"runtime_session_id":"first","session_file":"/records/first.jsonl","thread_id":"first","resumable":true}"#,
            ),
        ]
        .map(|(kind, program, resume_arg, version, notification, capture)| {
            let mut row = launching_row(id);
            row.launch = legacy_launch(
                program,
                kind,
                Some(vec![
                    program.to_string(),
                    resume_arg.to_string(),
                    crate::agent_kind::CONVERSATION_PLACEHOLDER.to_string(),
                ]),
            );
            (row, version, notification, capture)
        })
    }

    /// Both vendors retain a resumable binding on reopen, but no launch inherits
    /// a prior process pin. Claude must keep Restart at ownership version 0.
    /// Stale pin or binding snapshots cannot partially adopt, and aborting a
    /// relaunch restores external-run facts without restoring process authority.
    /// A report from before the relaunch changes nothing even when it expects
    /// the binding, version and pin the row now has (R-BT97N): the generation
    /// alone refuses it.
    #[farhelm_testtrace::test]
    async fn report_pin_cas_reload_and_relaunch_share_the_launch_contract() {
        for (seed, version, _, capture) in report_pin_rows("pinned") {
            let (dir, store) = fresh_store().await;
            let path = dir.path().join("supervisor.db");
            let launch = seed.launch.clone();
            store.insert_session(seed, None).await.unwrap();
            let initial = store.session("pinned").await.unwrap().unwrap();
            assert_eq!(initial.launch, launch);
            let pin = r#"{"process":{"pid":41,"start":99},"ancestors":[]}"#;
            assert!(
                store
                    .admit_pinned_conversation(&initial, None, capture, pin, version, None)
                    .await
                    .unwrap()
            );
            assert!(
                !store
                    .admit_pinned_conversation(&initial, None, "stale", "other-pin", version, None)
                    .await
                    .unwrap()
            );
            let row = store.session("pinned").await.unwrap().unwrap();
            // Every other CAS field is current: this refusal exercises the
            // prior-pin fence independently of the binding and its version.
            assert!(
                !store
                    .admit_pinned_conversation(
                        &row,
                        Some("stale-pin"),
                        "wrong",
                        "other-pin",
                        version,
                        None
                    )
                    .await
                    .unwrap()
            );
            assert_eq!(
                store.report_pin("pinned").await.unwrap().as_deref(),
                Some(pin)
            );
            assert_eq!(
                store
                    .session("pinned")
                    .await
                    .unwrap()
                    .unwrap()
                    .captured_conversation
                    .as_deref(),
                Some(capture)
            );
            drop(store);
            let store = SessionStore::open(&path, true).await.unwrap();
            assert_eq!(
                store.report_pin("pinned").await.unwrap().as_deref(),
                Some(pin)
            );
            let reloaded = store.session("pinned").await.unwrap().unwrap();
            assert_eq!(reloaded.launch, launch);
            assert_eq!(reloaded.capture_ownership_version, version);
            assert_eq!(reloaded.captured_conversation.as_deref(), Some(capture));
            assert_eq!(reloaded.conversation_source.as_deref(), Some("hook"));
            assert_eq!(
                crate::agent_kind::IntegrationSnapshot::of(&reloaded.launch).restart_offer(
                    reloaded.captured_conversation.as_deref(),
                    reloaded.capture_ownership_version,
                ),
                farhelm_proto::RestartOffer::Resume,
            );
            let basis = OfferBasis {
                captured_conversation: Some(capture.into()),
                capture_ownership_version: version,
            };
            let RelaunchDecision::Claimed(claim) =
                store.begin_relaunch("pinned", basis, false).await.unwrap()
            else {
                panic!("relaunch should claim the current offer")
            };
            assert_eq!(claim.generation, row.generation + 1);
            assert_eq!(store.report_pin("pinned").await.unwrap(), None);
            assert!(
                store
                    .abort_relaunch("pinned", claim.generation, &claim.prior)
                    .await
                    .unwrap()
            );
            assert_eq!(store.report_pin("pinned").await.unwrap(), None);
            let aborted = store.session("pinned").await.unwrap().unwrap();
            assert!(
                !store
                    .admit_pinned_conversation(&row, Some(pin), "late", pin, version, None)
                    .await
                    .unwrap()
            );
            // The relaunch cleared the pin, so expecting none leaves only the
            // generation out of date. The admission under the current one
            // below is the control.
            assert!(
                !store
                    .admit_pinned_conversation(&row, None, "late", pin, version, None)
                    .await
                    .unwrap(),
                "an earlier launch's report must not replace the conversation"
            );
            assert_eq!(store.report_pin("pinned").await.unwrap(), None);
            let current = store.session("pinned").await.unwrap().unwrap();
            assert_eq!(current, aborted, "refused reports change nothing");
            assert_eq!(current.capture_ownership_version, version);
            assert_eq!(current.captured_conversation.as_deref(), Some(capture));
            assert!(
                store
                    .admit_pinned_conversation(
                        &current,
                        None,
                        "new-launch",
                        "new-pin",
                        version,
                        None
                    )
                    .await
                    .unwrap()
            );
            assert_eq!(
                store.report_pin("pinned").await.unwrap().as_deref(),
                Some("new-pin")
            );
        }
    }

    /// A process pin does not imply versioned conversation ownership.
    /// The replacement version is the caller's policy, while the prior version
    /// remains an independent CAS fence even when conversation and pin match.
    #[farhelm_testtrace::test]
    async fn report_pin_replacement_version_is_independent_of_the_prior_cas_version() {
        let (_dir, store) = fresh_store().await;
        let mut initial = launching_row("unproven-pin");
        initial.captured_conversation = Some("old".into());
        initial.capture_ownership_version = 1;
        store.insert_session(initial, None).await.unwrap();
        let before = store.session("unproven-pin").await.unwrap().unwrap();
        assert_eq!(before.capture_ownership_version, 1);
        assert!(
            store
                .admit_pinned_conversation(&before, None, "current", "pin", 0, None)
                .await
                .unwrap()
        );
        let admitted = store.session("unproven-pin").await.unwrap().unwrap();
        assert_eq!(admitted.capture_ownership_version, 0);
        assert_eq!(admitted.captured_conversation.as_deref(), Some("current"));
        let mut stale_version = admitted.clone();
        stale_version.capture_ownership_version = 1;
        assert!(
            !store
                .admit_pinned_conversation(
                    &stale_version,
                    Some("pin"),
                    "stale",
                    "stale-pin",
                    0,
                    None,
                )
                .await
                .unwrap()
        );
        let after = store.session("unproven-pin").await.unwrap().unwrap();
        assert_eq!(after.capture_ownership_version, 0);
        assert_eq!(after.captured_conversation, admitted.captured_conversation);
        assert_eq!(
            store.report_pin("unproven-pin").await.unwrap().as_deref(),
            Some("pin")
        );
    }

    /// Neither vendor can move process authority without its correction warning.
    /// A real SQLite insert failure rolls back the prior successful UPDATE;
    /// successful adoption, the vendor's ownership version, and its unresolved
    /// once-per-launch warning all survive reopen.
    #[farhelm_testtrace::test]
    async fn report_pin_correction_notification_is_atomic_and_survives_reopen() {
        for (seed, version, notification_kind, _) in report_pin_rows("atomic-correction") {
            let (dir, store) = fresh_store().await;
            let path = dir.path().join("supervisor.db");
            let launch = seed.launch.clone();
            store.insert_session(seed, None).await.unwrap();
            let initial = store.session("atomic-correction").await.unwrap().unwrap();
            assert_eq!(initial.launch, launch);
            assert!(
                store
                    .admit_pinned_conversation(&initial, None, "child", "child-pin", version, None)
                    .await
                    .unwrap()
            );
            let child = store.session("atomic-correction").await.unwrap().unwrap();
            assert_eq!(child.captured_conversation.as_deref(), Some("child"));
            assert_eq!(child.capture_ownership_version, version);
            assert_eq!(child.conversation_source.as_deref(), Some("hook"));
            assert_eq!(
                store
                    .report_pin("atomic-correction")
                    .await
                    .unwrap()
                    .as_deref(),
                Some("child-pin")
            );
            let notification = Some((notification_kind, "earlier Restart followed the child"));
            {
                let conn = store.conn.lock();
                conn.execute_batch(&format!("CREATE TRIGGER refuse_correction_warning BEFORE INSERT ON session_notifications
                WHEN NEW.kind = '{notification_kind}' BEGIN SELECT RAISE(ABORT, 'controlled warning failure'); END;")).unwrap();
            }
            // The trigger sees a correction insert only after the binding UPDATE.
            // Its error must undo that UPDATE as well as leave the notification absent.
            assert!(
                store
                    .admit_pinned_conversation(
                        &child,
                        Some("child-pin"),
                        "parent",
                        "parent-pin",
                        version,
                        notification
                    )
                    .await
                    .is_err()
            );
            let after = store.session("atomic-correction").await.unwrap().unwrap();
            assert_eq!(after.captured_conversation, child.captured_conversation);
            assert_eq!(
                after.capture_ownership_version,
                child.capture_ownership_version
            );
            assert_eq!(after.conversation_source, child.conversation_source);
            assert_eq!(
                store
                    .report_pin("atomic-correction")
                    .await
                    .unwrap()
                    .as_deref(),
                Some("child-pin")
            );
            assert!(
                store
                    .session_notifications("atomic-correction")
                    .await
                    .unwrap()
                    .is_empty()
            );
            store
                .conn
                .lock()
                .execute_batch("DROP TRIGGER refuse_correction_warning;")
                .unwrap();
            assert!(
                !store
                    .admit_pinned_conversation(
                        &initial,
                        None,
                        "stale",
                        "stale-pin",
                        version,
                        notification
                    )
                    .await
                    .unwrap()
            );
            assert!(
                store
                    .session_notifications("atomic-correction")
                    .await
                    .unwrap()
                    .is_empty()
            );
            assert!(
                store
                    .admit_pinned_conversation(
                        &child,
                        Some("child-pin"),
                        "parent",
                        "parent-pin",
                        version,
                        notification
                    )
                    .await
                    .unwrap()
            );
            drop(store);
            let store = SessionStore::open(&path, true).await.unwrap();
            let parent = store.session("atomic-correction").await.unwrap().unwrap();
            assert_eq!(parent.launch, launch);
            assert_eq!(parent.captured_conversation.as_deref(), Some("parent"));
            assert_eq!(parent.capture_ownership_version, version);
            assert_eq!(parent.conversation_source.as_deref(), Some("hook"));
            assert_eq!(
                store
                    .report_pin("atomic-correction")
                    .await
                    .unwrap()
                    .as_deref(),
                Some("parent-pin")
            );
            let warnings = store
                .session_notifications("atomic-correction")
                .await
                .unwrap();
            assert_eq!(warnings.len(), 1);
            assert_eq!(warnings[0].text, "earlier Restart followed the child");
            assert!(!warnings[0].resolved);
            let records = store
                .session_notification_records("atomic-correction")
                .await
                .unwrap();
            assert_eq!(records.len(), 1);
            assert_eq!(records[0].kind, notification_kind);
            assert_eq!(records[0].generation, parent.generation);
            assert!(
                store
                    .admit_pinned_conversation(
                        &parent,
                        Some("parent-pin"),
                        "higher-parent",
                        "higher-pin",
                        version,
                        notification
                    )
                    .await
                    .unwrap()
            );
            assert_eq!(
                store
                    .session_notifications("atomic-correction")
                    .await
                    .unwrap(),
                warnings
            );
        }
    }

    /// A relaunch preserves the captured identity together with its
    /// ownership provenance, and refuses when the provenance it was offered
    /// against has moved.
    ///
    /// Why this test matters: every restart resumes, so version 1 must
    /// survive the relaunch with the conversation it proves — clearing it
    /// would strand a proven binding its own restart could no longer offer.
    /// The restart must actually claim a new generation: a refused claim
    /// leaves the same capture intact without exercising preservation.
    /// And a restart claim read at an older version must not resume a
    /// binding whose provenance changed underneath it.
    #[farhelm_testtrace::test]
    async fn relaunch_preserves_capture_and_provenance_together() {
        let (_dir, store) = fresh_store().await;
        let mut row = launching_row("proven-resume");
        row.captured_conversation = Some("conv-proven".to_string());
        row.conversation_source = Some("hook".to_string());
        row.capture_ownership_version = 1;
        store
            .insert_session(row, None)
            .await
            .expect("insert proven fixture");

        let basis = OfferBasis {
            captured_conversation: Some("conv-proven".to_string()),
            capture_ownership_version: 1,
        };
        let RelaunchDecision::Claimed(claim) = store
            .begin_relaunch("proven-resume", basis, true)
            .await
            .expect("resume relaunch")
        else {
            panic!("a valid resume must claim the relaunch");
        };
        assert_eq!(claim.generation, 1, "the claim must advance generation 0");
        let preserved = store
            .session("proven-resume")
            .await
            .expect("read preserved row")
            .expect("row survives");
        assert_eq!(
            preserved.generation, claim.generation,
            "the new generation must be durable before preservation is checked"
        );
        assert_eq!(
            preserved.captured_conversation.as_deref(),
            Some("conv-proven"),
            "a relaunch resumes, so it keeps the conversation"
        );
        assert_eq!(
            preserved.capture_ownership_version, 1,
            "a relaunch preserves provenance with the capture"
        );

        // A version difference under an unchanged conversation still moves
        // the offer: a restart claim read at version 0 must refuse once
        // the row stands at 1, like an identity change.
        let stale = OfferBasis {
            captured_conversation: Some("conv-proven".to_string()),
            capture_ownership_version: 0,
        };
        assert!(
            matches!(
                store
                    .begin_relaunch("proven-resume", stale, true)
                    .await
                    .expect("relaunch against a changed version"),
                RelaunchDecision::OfferChanged
            ),
            "a provenance difference must invalidate the restart claim like an identity change"
        );
    }

    /// Schema 28 rows have no evidence of their launch's hook policy.
    /// Upgrading must preserve the session while defaulting that flag false;
    /// fabricating true would warn about an agent that received no hook.
    #[farhelm_testtrace::test]
    async fn launch_hook_migration_keeps_preexisting_launches_unhooked() {
        let (dir, store) = fresh_store().await;
        let mut row = launching_row("old-launch");
        row.launch_hooked = true;
        store.insert_session(row, None).await.unwrap();
        assert!(
            store
                .session("old-launch")
                .await
                .unwrap()
                .unwrap()
                .launch_hooked
        );
        drop(store);
        let path = dir.path().join("supervisor.db");
        {
            let conn = Connection::open(&path).unwrap();
            restore_pre_v34_terminal_columns(&conn);
            conn.execute_batch(
                "ALTER TABLE sessions DROP COLUMN terminal_kind; ALTER TABLE sessions DROP COLUMN codex_report_pin; ALTER TABLE sessions DROP COLUMN launch_boot_ended; ALTER TABLE sessions DROP COLUMN launch_hooked; PRAGMA user_version = 28;",
            )
            .unwrap();
            assert!(
                conn.prepare("SELECT launch_hooked FROM sessions").is_err(),
                "the fixture must lack the new column"
            );
        }
        let migrated = SessionStore::open(&path, true).await.unwrap();
        let row = migrated.session("old-launch").await.unwrap().unwrap();
        assert!(!row.launch_hooked);
        assert_eq!(row.tracking_skip, None);
        assert_eq!(row.generation, 0);
        drop(migrated);
        let reopened = SessionStore::open(&path, true).await.unwrap();
        assert_eq!(reopened.session("old-launch").await.unwrap().unwrap(), row);
    }

    /// An upgraded supervisor can pick up a live launch from the previous
    /// build. Preserve its hook policy without requiring a marker its shim
    /// doesn't write.
    #[farhelm_testtrace::test]
    async fn handoff_migration_keeps_older_hooked_launches_eligible() {
        let (dir, store) = fresh_store().await;
        let mut row = launching_row("older-shim");
        row.launch_hooked = true;
        row.handoff_marker_expected = true;
        store.insert_session(row, None).await.unwrap();
        let saved = store.session("older-shim").await.unwrap().unwrap();
        assert!(saved.launch_hooked && saved.handoff_marker_expected);
        drop(store);

        let path = dir.path().join("supervisor.db");
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(
                "ALTER TABLE sessions DROP COLUMN handoff_marker_expected; PRAGMA user_version = 39;",
            )
            .unwrap();
            assert!(
                conn.prepare("SELECT handoff_marker_expected FROM sessions")
                    .is_err()
            );
        }
        let migrated = SessionStore::open(&path, true).await.unwrap();
        let row = migrated.session("older-shim").await.unwrap().unwrap();
        assert!(row.launch_hooked);
        assert!(!row.handoff_marker_expected);
    }

    /// Schema 29 cannot distinguish an old-boot exit from same-boot absence.
    /// Migration must retain the row and leave finality unknown, rather than
    /// inventing reboot evidence that would suppress a late launch failure.
    #[farhelm_testtrace::test]
    async fn launch_boot_finality_migration_preserves_unknown_rows() {
        let (dir, store) = fresh_store().await;
        let row = launching_row("old-boot-proof");
        store.insert_session(row, None).await.unwrap();
        let before = store.session("old-boot-proof").await.unwrap().unwrap();
        drop(store);
        let path = dir.path().join("supervisor.db");
        {
            let conn = Connection::open(&path).unwrap();
            restore_pre_v34_terminal_columns(&conn);
            conn.execute_batch(
                "ALTER TABLE sessions DROP COLUMN terminal_kind; ALTER TABLE sessions DROP COLUMN codex_report_pin; ALTER TABLE sessions DROP COLUMN launch_boot_ended; PRAGMA user_version = 29;",
            )
            .unwrap();
            assert!(
                conn.prepare("SELECT launch_boot_ended FROM sessions")
                    .is_err()
            );
        }
        let migrated = SessionStore::open(&path, true).await.unwrap();
        let after = migrated.session("old-boot-proof").await.unwrap().unwrap();
        // Dropping `terminal_kind` makes step 32 re-add it as `tmux`, the
        // kind every pre-32 row had, so schema 42 then converts the row.
        assert_eq!(
            vec![after.clone()],
            as_schema_42_leaves_tmux_rows(vec![before], &["old-boot-proof"])
        );
        assert!(!after.launch_boot_ended);
        drop(migrated);
        let reopened = SessionStore::open(&path, true).await.unwrap();
        assert_eq!(
            reopened.session("old-boot-proof").await.unwrap().unwrap(),
            after
        );
    }

    /// Reboot proof follows the external run, including a harmless abort.
    /// A newly claimed launch clears it, while rollback restores it under
    /// the advanced generation fence. A stale rollback cannot settle a newer
    /// launch that may still write; first-boot adoption supplies no proof.
    #[farhelm_testtrace::test]
    async fn launch_boot_finality_resets_on_relaunch_and_restores_on_abort() {
        let (_dir, store) = fresh_store().await;
        insert_running(&store, "boot-proof").await;
        store
            .record_boot("boot-a", false, HashMap::new(), None)
            .await
            .unwrap();
        assert!(
            !store
                .session("boot-proof")
                .await
                .unwrap()
                .unwrap()
                .launch_boot_ended
        );
        let exited = LastOutcome::Exited {
            exit_code: Some(7),
            annotation: None,
        };
        force_outcome(&store, "boot-proof", &exited);
        let fault: BootTxFault = Arc::new(|| anyhow::bail!("reboot rollback"));
        assert!(
            store
                .record_boot("boot-b", true, HashMap::new(), Some(fault))
                .await
                .is_err()
        );
        assert_eq!(store.boot_id().await.unwrap().as_deref(), Some("boot-a"));
        assert!(
            !store
                .session("boot-proof")
                .await
                .unwrap()
                .unwrap()
                .launch_boot_ended
        );
        store
            .record_boot("boot-b", true, HashMap::new(), None)
            .await
            .unwrap();
        let ended = store.session("boot-proof").await.unwrap().unwrap();
        assert!(ended.launch_boot_ended);
        assert_eq!(ended.outcome, exited);
        let first = claimed(
            store
                .begin_relaunch("boot-proof", uncaptured_basis(), false)
                .await
                .unwrap(),
        );
        assert!(first.prior.launch_boot_ended);
        assert!(
            !store
                .session("boot-proof")
                .await
                .unwrap()
                .unwrap()
                .launch_boot_ended
        );
        assert!(
            store
                .abort_relaunch("boot-proof", first.generation, &first.prior)
                .await
                .unwrap()
        );
        let restored = store.session("boot-proof").await.unwrap().unwrap();
        assert!(restored.launch_boot_ended);
        assert_eq!(restored.outcome, exited);
        assert_eq!(restored.generation, first.generation);
        let second = claimed(
            store
                .begin_relaunch("boot-proof", uncaptured_basis(), false)
                .await
                .unwrap(),
        );
        assert!(
            !store
                .abort_relaunch("boot-proof", first.generation, &first.prior)
                .await
                .unwrap()
        );
        let fresh = store.session("boot-proof").await.unwrap().unwrap();
        assert_eq!(fresh.generation, second.generation);
        assert_eq!(fresh.outcome, LastOutcome::Launching);
        assert!(!fresh.launch_boot_ended);
    }

    /// A pre-opt-in session keeps its hook diagnostic but gains neither consent nor a setup result on upgrade.
    #[farhelm_testtrace::test]
    async fn persistent_hook_setup_migration_leaves_old_sessions_unset() {
        let (dir, store) = fresh_store().await;
        let path = dir.path().join("supervisor.db");
        let mut row = launching_row("old-session");
        row.launch_hooked = true;
        store.insert_session(row, None).await.unwrap();
        let before = store.session("old-session").await.unwrap().unwrap();
        drop(store);
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(
                "ALTER TABLE sessions DROP COLUMN persistent_hook_setup;
                 ALTER TABLE sessions DROP COLUMN setup_persistent_hooks_on_create;
                 PRAGMA user_version = 36;",
            )
            .unwrap();
            assert!(
                conn.prepare("SELECT persistent_hook_setup FROM sessions")
                    .is_err()
            );
            assert!(
                conn.prepare("SELECT setup_persistent_hooks_on_create FROM sessions")
                    .is_err()
            );
        }
        let store = SessionStore::open(&path, true).await.unwrap();
        let migrated = store.session("old-session").await.unwrap().unwrap();
        assert_eq!(migrated, before);
        assert!(migrated.launch_hooked);
        assert_eq!(
            migrated.persistent_hook_setup,
            PersistentHookSetup::NotRequested
        );
        assert!(!migrated.setup_persistent_hooks_on_create);
    }

    /// An unhooked row in schema 46 cannot tell us why tracking was absent.
    /// Neither value of the old flag should produce a reason or change on upgrade.
    #[farhelm_testtrace::test]
    async fn schema_47_keeps_the_hook_flag_without_inventing_a_skip() {
        let (dir, store) = fresh_store().await;
        for (id, hooked) in [("hooked", true), ("unhooked", false)] {
            let mut row = launching_row(id);
            row.launch_hooked = hooked;
            store.insert_session(row, None).await.unwrap();
        }
        let before = store.load_all().await.unwrap();
        assert_eq!(before.len(), 2);
        assert_eq!(before.iter().filter(|row| row.launch_hooked).count(), 1);
        drop(store);
        let path = dir.path().join("supervisor.db");
        Connection::open(&path)
            .unwrap()
            .execute_batch(
                "ALTER TABLE sessions DROP COLUMN tracking_skip;
                 PRAGMA user_version = 46;",
            )
            .unwrap();
        assert!(
            !column_names(&path, "sessions")
                .iter()
                .any(|name| name == "tracking_skip")
        );
        let migrated = SessionStore::open(&path, true).await.unwrap();
        for row in before {
            assert_eq!(row.tracking_skip, None);
            assert_eq!(migrated.session(&row.id).await.unwrap(), Some(row));
        }
    }

    /// Schema 47 could restart an agent any number of times without ever
    /// replacing it. Even a later generation must still match a host that
    /// predates agent IDs.
    #[farhelm_testtrace::test]
    async fn schema_48_keeps_a_restarted_session_on_its_first_agent() {
        let (dir, store) = fresh_store().await;
        let path = dir.path().join("supervisor.db");
        let mut row = launching_row("old");
        row.generation = 3;
        store.insert_session(row, None).await.unwrap();
        let before = store.session("old").await.unwrap().unwrap();
        assert_eq!(before.generation, 3);
        assert_eq!(before.agent_instance, None);
        drop(store);
        let fresh_columns = columns_of(&path);
        Connection::open(&path)
            .unwrap()
            .execute_batch(
                "ALTER TABLE sessions DROP COLUMN grok_at_rest;
                 ALTER TABLE sessions DROP COLUMN agent_instance;
                 PRAGMA user_version = 47;",
            )
            .unwrap();
        assert!(
            !column_names(&path, "sessions")
                .iter()
                .any(|name| name == "agent_instance")
        );
        let migrated = SessionStore::open(&path, true).await.unwrap();
        assert_eq!(columns_of(&path), fresh_columns);
        assert_eq!(migrated.load_all().await.unwrap(), vec![before]);
    }

    /// Which Grok conversations are at rest describes one running process.
    /// Specified: schema 49 adds the record empty to an existing row and
    /// matches a fresh database; a write for another generation changes
    /// nothing and says so; and a relaunch clears it, also when that relaunch
    /// is undone.
    ///
    /// Why: a record carried into another process would vouch for
    /// conversations that process never reported on.
    #[farhelm_testtrace::test]
    async fn schema_49_keeps_grok_conversations_at_rest_for_one_launch() {
        let (dir, store) = fresh_store().await;
        let path = dir.path().join("supervisor.db");
        store
            .insert_session(launching_row("grok"), None)
            .await
            .unwrap();
        let before = store.load_all().await.unwrap();
        drop(store);
        let fresh_columns = columns_of(&path);
        Connection::open(&path)
            .unwrap()
            .execute_batch(
                "ALTER TABLE sessions DROP COLUMN grok_at_rest;
                 PRAGMA user_version = 48;",
            )
            .unwrap();
        let store = SessionStore::open(&path, true).await.unwrap();
        assert_eq!(columns_of(&path), fresh_columns);
        assert_eq!(store.load_all().await.unwrap(), before);
        assert_eq!(store.grok_at_rest("grok").await.unwrap(), None);

        let generation = before[0].generation;
        assert!(
            !store
                .set_grok_at_rest("grok", generation + 1, "other launch")
                .await
                .unwrap()
        );
        assert_eq!(store.grok_at_rest("grok").await.unwrap(), None);
        assert!(
            store
                .set_grok_at_rest("grok", generation, "rested")
                .await
                .unwrap()
        );
        assert_eq!(
            store.grok_at_rest("grok").await.unwrap().as_deref(),
            Some("rested")
        );
        let basis = OfferBasis {
            captured_conversation: before[0].captured_conversation.clone(),
            capture_ownership_version: before[0].capture_ownership_version,
        };
        let RelaunchDecision::Claimed(claim) =
            store.begin_relaunch("grok", basis, false).await.unwrap()
        else {
            panic!("the relaunch claims the row");
        };
        assert_eq!(store.grok_at_rest("grok").await.unwrap(), None);
        assert!(
            store
                .abort_relaunch("grok", claim.generation, &claim.prior)
                .await
                .unwrap()
        );
        assert_eq!(store.grok_at_rest("grok").await.unwrap(), None);
    }

    /// A new generation changes the launch, but the host still has to
    /// identify the same agent. Seed a nonempty ID so clearing it on
    /// Restart, undo or recovery would be visible.
    #[farhelm_testtrace::test]
    async fn the_agent_id_survives_restart_undo_and_adoption() {
        let (_dir, store) = fresh_store().await;
        let id = "restarted";
        let mut row = launching_row(id);
        row.generation = 3;
        row.agent_instance = Some("second".into());
        store.insert_session(row, None).await.unwrap();
        let read = async || store.session(id).await.unwrap().unwrap();
        assert_eq!(read().await.agent_instance.as_deref(), Some("second"));
        let claim = claimed(
            store
                .begin_relaunch(id, uncaptured_basis(), false)
                .await
                .unwrap(),
        );
        assert_eq!(claim.generation, 4);
        assert_eq!(claim.agent_instance.as_deref(), Some("second"));
        assert_eq!(read().await.agent_instance, claim.agent_instance);
        assert!(
            store
                .abort_relaunch(id, claim.generation, &claim.prior)
                .await
                .unwrap()
        );
        assert_eq!(read().await.agent_instance, claim.agent_instance);
        let moved = store
            .adopt_later_launch(id, 4, 6, false)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(moved.generation, 6);
        assert_eq!(moved.agent_instance, claim.agent_instance);
        assert_eq!(read().await, moved);
    }

    /// Compare the database itself. StoredSession leaves out the report
    /// pin and the model choice, and a listing loses notification fields.
    fn raw_rows(
        store: &SessionStore,
        query: &str,
        id: &str,
    ) -> Vec<HashMap<String, rusqlite::types::Value>> {
        store
            .conn
            .lock()
            .prepare(query)
            .unwrap()
            .query_map([id], |r| {
                r.as_ref()
                    .column_names()
                    .into_iter()
                    .map(|name| Ok((name.to_owned(), r.get(name)?)))
                    .collect::<rusqlite::Result<_>>()
            })
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap()
    }

    /// Require exactly one session, including when verifying a refused claim.
    fn replacement_row(store: &SessionStore, id: &str) -> HashMap<String, rusqlite::types::Value> {
        let mut rows = raw_rows(store, "SELECT * FROM sessions WHERE id = ?1", id);
        assert_eq!(rows.len(), 1);
        rows.pop().unwrap()
    }

    /// Use a different last observation from the durable capture. Only
    /// the former belongs in the notice, only the latter in an undo.
    fn replacement() -> Replacement {
        Replacement {
            expected_generation: 0,
            expected_agent_instance: None,
            title: Some("new title".into()),
            canonical_cwd: "/resolved".into(),
            launch: farhelm_proto::SessionLaunch::plain_command("new-agent"),
            kind: TerminalKind::Host,
            setup_persistent_hooks_on_create: true,
            notification: Some(ReplacementNotice {
                kind: "test-replacement",
                text: "Previous conversation: observed".into(),
                conversation_id: "observed".into(),
                recorded_at: 123,
            }),
        }
    }

    /// Classify every real column. A new column must get an explicit
    /// decision here, including ones omitted by both the session projection
    /// and Create's insert. Compare the new agent with a fresh row inserted
    /// through the store. A failed launch restores everything except launch
    /// authority and generation.
    #[farhelm_testtrace::test]
    async fn replacement_and_undo_account_for_every_session_column() {
        use rusqlite::types::Value;
        let (dir, store) = fresh_store().await;
        let id = "original";
        let old = StoredSession {
            outcome: LastOutcome::Exited {
                exit_code: Some(13),
                annotation: Some("stopped".into()),
            },
            created_at: 10,
            last_activity_at: 90,
            last_work_started_at: 45_000,
            terminal_address: "prior-host".into(),
            captured_conversation: Some("saved".into()),
            conversation_source: Some("hook".into()),
            capture_ownership_version: 1,
            launch_hooked: true,
            launch_boot_ended: true,
            persistent_hook_setup: PersistentHookSetup::Installed,
            omp_reporter_asset: Some("asset".into()),
            omp_launch_program: Some("program".into()),
            ..direct_launching_row(id)
        };
        store.insert_session(old, None).await.unwrap();
        // Mix facts from different integrations to make leakage visible
        // without needing a separate fixture for each possible old agent.
        store
            .conn
            .lock()
            .execute(
                "UPDATE sessions SET fresh_checkout_id = 'origin', codex_report_pin = 'old-pin', \
             grok_at_rest = 'old-rest' WHERE id = ?1",
                [id],
            )
            .unwrap();
        let choices = DirectConfigOverrides {
            model: Some("old-model".into()),
            effort: Some("high".into()),
            accepted_at: 55,
        };
        assert!(
            store
                .record_direct_config_overrides(id, 0, &choices)
                .await
                .unwrap()
        );
        let new = replacement();
        // Stand in for the row launch_reserved builds before spawning.
        // The insert itself supplies the database defaults.
        let fresh = StoredSession {
            launch: new.launch.clone(),
            setup_persistent_hooks_on_create: true,
            handoff_marker_expected: true,
            launch_scoped: true,
            title: "new title".into(),
            canonical_cwd: Some("/resolved".into()),
            ..launching_row("create")
        };
        store.insert_session(fresh, None).await.unwrap();
        let before = replacement_row(&store, id);
        let create = replacement_row(&store, "create");
        assert_eq!(before["fresh_checkout_id"], Value::Text("origin".into()));
        assert_eq!(before["codex_report_pin"], Value::Text("old-pin".into()));
        assert_eq!(before["grok_at_rest"], Value::Text("old-rest".into()));
        assert_eq!(before["captured_conversation"], Value::Text("saved".into()));
        assert_ne!(before["direct_config_overrides"], Value::Null);
        assert_eq!(before["canonical_cwd"], Value::Null);
        assert_eq!(before["agent_instance"], Value::Null);
        let claim = claimed(
            store
                .begin_replacement(id, new, true, Some(6))
                .await
                .unwrap(),
        );
        assert_eq!(claim.generation, 7);
        assert_eq!(claim.direct_config_overrides, None);
        assert!(claim.scoped);
        let agent = claim.agent_instance.as_ref().unwrap();
        assert_eq!(uuid::Uuid::parse_str(agent).unwrap().get_version_num(), 4);
        let opened = replacement_row(&store, id);

        // Let the failed launch write its own capture and authorization
        // before the abort. Leaving those fields untouched would leak both.
        assert!(
            store
                .record_reported_conversation(id, 7, "failed")
                .await
                .unwrap()
        );
        store
            .conn
            .lock()
            .execute(
                "UPDATE sessions SET codex_report_pin = 'new-pin', grok_at_rest = 'new-rest', \
             omp_reporter_asset = 'new-asset', omp_launch_program = 'new-program' WHERE id = ?1",
                [id],
            )
            .unwrap();
        let failed = replacement_row(&store, id);
        assert_eq!(
            failed["captured_conversation"],
            Value::Text("failed".into())
        );
        for column in [
            "codex_report_pin",
            "grok_at_rest",
            "omp_reporter_asset",
            "omp_launch_program",
        ] {
            assert_ne!(failed[column], Value::Null);
            assert_ne!(failed[column], before[column]);
        }
        assert_eq!(
            store
                .abort_relaunch_generation(id, 7, &claim.prior)
                .await
                .unwrap(),
            Some(8)
        );
        assert!(
            !store
                .record_reported_conversation(id, 7, "late")
                .await
                .unwrap()
        );
        // A newer report position would win on this host. Only the
        // generation check can reject the failed host's choices.
        let late = DirectConfigOverrides {
            model: Some("failed-model".into()),
            accepted_at: 56,
            ..choices
        };
        assert!(
            !store
                .record_direct_config_overrides(id, 7, &late)
                .await
                .unwrap()
        );
        let restored = replacement_row(&store, id);
        let new_agent = Value::Text(agent.clone());
        for column in column_names(&dir.path().join("supervisor.db"), "sessions") {
            let name = column.as_str();
            let (on_claim, on_undo) = match name {
                "id"
                | "created_at"
                | "creation_seq"
                | "session_token"
                | "fresh_checkout_id"
                | "cwd"
                | "last_activity_at"
                | "last_work_started_at" => (&before[name], &before[name]),
                "generation" => (&Value::Integer(7), &Value::Integer(8)),
                "agent_instance" => (&new_agent, &before[name]),
                "codex_report_pin" | "grok_at_rest" | "omp_reporter_asset"
                | "omp_launch_program" => {
                    assert_eq!(create[name], Value::Null, "{name}");
                    (&create[name], &Value::Null)
                }
                "title"
                | "canonical_cwd"
                | "terminal_kind"
                | "terminal_address"
                | "session_launch"
                | "outcome_state"
                | "exit_code"
                | "annotation"
                | "error_detail"
                | "failed_before_host"
                | "captured_conversation"
                | "conversation_source"
                | "capture_ownership_version"
                | "direct_config_overrides"
                | "launch_scoped"
                | "launch_hooked"
                | "launch_boot_ended"
                | "persistent_hook_setup"
                | "setup_persistent_hooks_on_create"
                | "handoff_marker_expected"
                | "tracking_skip" => (&create[name], &before[name]),
                _ => panic!("decide what replacement and undo do with sessions.{name}"),
            };
            assert_eq!(&opened[name], on_claim, "claim: {name}");
            assert_eq!(&restored[name], on_undo, "undo: {name}");
        }
    }

    /// A conversation ID may live only in the oldest notification. Both
    /// the replacement notice and a second warning displace history. Undo
    /// must remove both and recover every field, even after a store reopen.
    #[farhelm_testtrace::test]
    async fn replacement_undo_recovers_the_whole_notification_history() {
        let (dir, store) = fresh_store().await;
        let id = "full";
        store.insert_session(launching_row(id), None).await.unwrap();
        for n in 1..=10 {
            assert!(
                store
                    .record_session_notification(
                        id,
                        0,
                        &format!("problem-{n}"),
                        &format!("notice {n}"),
                        n,
                        false,
                    )
                    .await
                    .unwrap()
            );
        }
        store.conn.lock().execute_batch(
            "UPDATE session_notifications SET dropped_conversation_id = 'older' WHERE seq = 1;
             UPDATE session_notifications SET resolved_at = 999, podman_container_ids = '[\"container\"]' WHERE seq = 2;",
        ).unwrap();
        let history = |store: &SessionStore| {
            raw_rows(
                store,
                "SELECT * FROM session_notifications WHERE session_id = ?1 ORDER BY seq",
                id,
            )
        };
        let before = history(&store);
        assert_eq!(before.len(), 10);
        assert_eq!(
            before[0]["dropped_conversation_id"],
            rusqlite::types::Value::Text("older".into())
        );
        assert_eq!(
            before[1]["resolved_at"],
            rusqlite::types::Value::Integer(999)
        );
        assert_ne!(
            before[1]["podman_container_ids"],
            rusqlite::types::Value::Null
        );
        let claim = claimed(
            store
                .begin_replacement(id, replacement(), false, None)
                .await
                .unwrap(),
        );
        assert_eq!(claim.generation, 1);
        drop(store);
        let store = SessionStore::open(&dir.path().join("supervisor.db"), true)
            .await
            .unwrap();
        assert_eq!(
            store.session(id).await.unwrap().unwrap().agent_instance,
            claim.agent_instance
        );
        let saved = store.session_notification_records(id).await.unwrap();
        assert_eq!(saved.len(), 10);
        assert_eq!(saved[0].generation, 1);
        assert_eq!(saved[0].kind, "test-replacement");
        assert_eq!(saved[0].notification.seq, 11);
        assert_eq!(saved[0].notification.at, 123);
        assert_eq!(
            saved[0].notification.dropped_conversation_id.as_deref(),
            Some("observed")
        );
        assert_eq!(
            saved[0].notification.text,
            "Previous conversation: observed"
        );
        assert!(
            store
                .record_session_notification(id, 1, "failed", "another", 124, false)
                .await
                .unwrap()
        );
        let during = history(&store);
        assert_eq!(during.len(), 10);
        assert_eq!(&during[..8], &before[2..]);
        let opened = replacement_row(&store, id);

        // Fail after the row restore and withdrawal. Neither may commit
        // if a displaced warning couldn't be put back.
        store.conn.lock().execute_batch(
            "CREATE TRIGGER reject_restore BEFORE INSERT ON session_notifications WHEN NEW.seq = 2
             BEGIN SELECT RAISE(ABORT, 'refused restoration'); END;",
        ).unwrap();
        let err = store
            .abort_relaunch_generation(id, 1, &claim.prior)
            .await
            .unwrap_err();
        assert!(format!("{err:#}").contains("refused restoration"));
        assert_eq!(replacement_row(&store, id), opened);
        assert_eq!(history(&store), during);
        store
            .conn
            .lock()
            .execute_batch("DROP TRIGGER reject_restore")
            .unwrap();
        assert_eq!(
            store
                .abort_relaunch_generation(id, 1, &claim.prior)
                .await
                .unwrap(),
            Some(2)
        );
        assert_eq!(history(&store), before);
        assert_eq!(
            store
                .session(id)
                .await
                .unwrap()
                .unwrap()
                .captured_conversation,
            None
        );
    }

    /// A stale caller, an exhausted generation counter or an unsavable
    /// notification must never leave the session half replaced. The last
    /// usable number is reserved for undo even when settlement set the floor.
    #[farhelm_testtrace::test]
    async fn a_refused_replacement_commits_nothing() {
        let (_dir, store) = fresh_store().await;
        let id = "refused";
        assert_eq!(
            store
                .begin_replacement(id, replacement(), false, None)
                .await
                .unwrap(),
            RelaunchDecision::Gone
        );
        store.insert_session(launching_row(id), None).await.unwrap();
        let before = replacement_row(&store, id);
        for stale in [
            Replacement {
                expected_generation: 1,
                ..replacement()
            },
            Replacement {
                expected_agent_instance: Some("different".into()),
                ..replacement()
            },
        ] {
            assert_eq!(
                store
                    .begin_replacement(id, stale, false, None)
                    .await
                    .unwrap(),
                RelaunchDecision::OfferChanged
            );
            assert_eq!(replacement_row(&store, id), before);
        }
        let err = store
            .begin_replacement(id, replacement(), false, Some(i64::MAX - 1))
            .await
            .unwrap_err();
        assert!(err.to_string().contains("no launch number left for undo"));
        assert_eq!(replacement_row(&store, id), before);
        store
            .conn
            .lock()
            .execute_batch(
                "CREATE TRIGGER reject_notice BEFORE INSERT ON session_notifications
             BEGIN SELECT RAISE(ABORT, 'refused notice'); END;",
            )
            .unwrap();
        let err = store
            .begin_replacement(id, replacement(), false, None)
            .await
            .unwrap_err();
        assert!(format!("{err:#}").contains("refused notice"));
        assert_eq!(replacement_row(&store, id), before);
        assert!(store.session_notifications(id).await.unwrap().is_empty());
    }

    /// Reusing the exact same launch still changes agents. Undo of the
    /// second claim restores the first agent's ID, tracking decision and
    /// title. The earlier claim cannot undo its successor or its notice.
    #[farhelm_testtrace::test]
    async fn only_the_latest_replacement_can_restore_an_agent() {
        let (_dir, store) = fresh_store().await;
        let id = "again";
        let row = StoredSession {
            launch: replacement().launch,
            canonical_cwd: Some("/established".into()),
            ..launching_row(id)
        };
        store.insert_session(row, None).await.unwrap();
        let first = claimed(
            store
                .begin_replacement(
                    id,
                    Replacement {
                        title: None,
                        notification: None,
                        ..replacement()
                    },
                    false,
                    None,
                )
                .await
                .unwrap(),
        );
        assert_eq!(first.generation, 1);
        assert!(first.agent_instance.is_some());
        assert!(store.session_notifications(id).await.unwrap().is_empty());
        store
            .record_persistent_hook_setup(
                id,
                1,
                false,
                &PersistentHookSetup::NotRequested,
                Some(TrackingSkip::HostPolicy),
            )
            .await
            .unwrap();
        let previous = store.session(id).await.unwrap().unwrap();
        assert_eq!(previous.tracking_skip, Some(TrackingSkip::HostPolicy));
        assert_eq!(previous.title, id);
        assert_eq!(previous.canonical_cwd.as_deref(), Some("/established"));
        assert_eq!(previous.agent_instance, first.agent_instance);
        let second = claimed(
            store
                .begin_replacement(
                    id,
                    Replacement {
                        expected_generation: 1,
                        expected_agent_instance: first.agent_instance.clone(),
                        ..replacement()
                    },
                    false,
                    None,
                )
                .await
                .unwrap(),
        );
        assert_eq!(second.generation, 2);
        assert!(second.agent_instance.is_some());
        assert_ne!(first.agent_instance, second.agent_instance);
        let current = store.session(id).await.unwrap().unwrap();
        assert_eq!(current.tracking_skip, None);
        assert_eq!(current.agent_instance, second.agent_instance);
        let notices = store.session_notifications(id).await.unwrap();
        assert_eq!(notices.len(), 1);
        assert_eq!(
            store
                .abort_relaunch_generation(id, 1, &first.prior)
                .await
                .unwrap(),
            None
        );
        assert_eq!(store.session(id).await.unwrap().unwrap(), current);
        assert_eq!(store.session_notifications(id).await.unwrap(), notices);
        assert_eq!(
            store
                .abort_relaunch_generation(id, 2, &second.prior)
                .await
                .unwrap(),
            Some(3)
        );
        assert_eq!(
            store.session(id).await.unwrap().unwrap(),
            StoredSession {
                generation: 3,
                ..previous
            }
        );
        assert!(store.session_notifications(id).await.unwrap().is_empty());
    }

    /// The no-host proof is about one launch. Restore it on a definitive
    /// failure unless the session kept a later host the backup never saw.
    /// In that case startup still has to look for the host.
    #[farhelm_testtrace::test]
    async fn replacement_undo_restores_only_the_retained_launchs_finality() {
        let (_dir, store) = fresh_store().await;
        for (id, later) in [("refusal", false), ("backup", true)] {
            let old = StoredSession {
                outcome: LastOutcome::Error {
                    detail: "no host".into(),
                },
                failed_before_host: true,
                launch_boot_ended: true,
                ..direct_launching_row(id)
            };
            store.insert_session(old, None).await.unwrap();
            let mut previous = store.session(id).await.unwrap().unwrap();
            assert!(previous.failed_before_host && previous.launch_boot_ended);
            let mut claim = claimed(
                store
                    .begin_replacement(id, replacement(), false, Some(8))
                    .await
                    .unwrap(),
            );
            assert_eq!(claim.generation, 9);
            let opened = store.session(id).await.unwrap().unwrap();
            assert!(!opened.failed_before_host && !opened.launch_boot_ended);
            assert_eq!(opened.outcome, LastOutcome::Launching);
            if later {
                claim.prior.keep_later_host();
                previous.outcome = LastOutcome::Launching;
                previous.failed_before_host = false;
                previous.launch_boot_ended = false;
            }
            assert_eq!(
                store
                    .abort_relaunch_generation(id, 9, &claim.prior)
                    .await
                    .unwrap(),
                Some(10)
            );
            previous.generation = 10;
            assert_eq!(store.session(id).await.unwrap().unwrap(), previous);
        }
    }

    /// A hook belongs to one launch, even when Restart preserves its identity.
    /// New generations clear the flag atomically, and late writes from the old
    /// spawn must not re-arm it or replace a new skip. Undo must recover
    /// the displaced decision, including a skip from before a reopen.
    #[farhelm_testtrace::test]
    async fn launch_hook_policy_is_fenced_and_reset_on_relaunch() {
        let (dir, store) = fresh_store().await;
        let mut row = launching_row("hook-policy");
        row.launch_hooked = true;
        row.persistent_hook_setup = PersistentHookSetup::Installed;
        store.insert_session(row, None).await.unwrap();
        assert!(
            store
                .session("hook-policy")
                .await
                .unwrap()
                .unwrap()
                .launch_hooked
        );
        let claim = claimed(
            store
                .begin_relaunch("hook-policy", uncaptured_basis(), false)
                .await
                .unwrap(),
        );
        let reset = store.session("hook-policy").await.unwrap().unwrap();
        assert_eq!(reset.generation, claim.generation);
        assert!(!reset.launch_hooked);
        assert!(reset.handoff_marker_expected);
        assert_eq!(
            reset.persistent_hook_setup,
            PersistentHookSetup::NotRequested
        );
        store
            .record_persistent_hook_setup(
                "hook-policy",
                0,
                true,
                &PersistentHookSetup::Installed,
                None,
            )
            .await
            .unwrap();
        let fenced = store.session("hook-policy").await.unwrap().unwrap();
        assert!(
            !fenced.launch_hooked,
            "the old generation must not overwrite the reset"
        );
        assert_eq!(
            fenced.persistent_hook_setup,
            PersistentHookSetup::NotRequested
        );
        store
            .record_launch_hooked("hook-policy", claim.generation, true)
            .await
            .unwrap();
        assert!(
            store
                .session("hook-policy")
                .await
                .unwrap()
                .unwrap()
                .launch_hooked
        );
        store
            .record_launch_hooked("hook-policy", claim.generation, false)
            .await
            .unwrap();
        assert!(
            !store
                .session("hook-policy")
                .await
                .unwrap()
                .unwrap()
                .launch_hooked
        );
        assert!(
            store
                .abort_relaunch("hook-policy", claim.generation, &claim.prior)
                .await
                .unwrap()
        );
        let restored = store.session("hook-policy").await.unwrap().unwrap();
        assert!(restored.launch_hooked);
        assert!(!restored.handoff_marker_expected);
        assert_eq!(
            restored.persistent_hook_setup,
            PersistentHookSetup::Installed
        );

        let id = "skipped";
        store.insert_session(launching_row(id), None).await.unwrap();
        let setup = PersistentHookSetup::NotRequested;
        let policy = Some(TrackingSkip::HostPolicy);
        store
            .record_persistent_hook_setup(id, 0, false, &setup, policy)
            .await
            .unwrap();
        drop(store);
        let store = SessionStore::open(&dir.path().join("supervisor.db"), true)
            .await
            .unwrap();
        let read = async || store.session(id).await.unwrap().unwrap();
        assert_eq!(read().await.tracking_skip, policy);
        let claim = claimed(
            store
                .begin_relaunch(id, uncaptured_basis(), false)
                .await
                .unwrap(),
        );
        assert_eq!(read().await.tracking_skip, None);
        let conflict = Some(TrackingSkip::UserSettingsFlag);
        store
            .record_persistent_hook_setup(id, claim.generation, false, &setup, conflict)
            .await
            .unwrap();
        assert_eq!(read().await.tracking_skip, conflict);
        store
            .record_persistent_hook_setup(id, 0, false, &setup, policy)
            .await
            .unwrap();
        assert_eq!(read().await.tracking_skip, conflict);
        assert!(
            store
                .abort_relaunch(id, claim.generation, &claim.prior)
                .await
                .unwrap()
        );
        assert_eq!(read().await.tracking_skip, policy);
    }

    /// A replay preserves a launch's decision. A takeover clears the old
    /// decision before spawning again, even though it reuses the generation.
    /// Reopening must see each replacement, including the absence of a reason on success.
    #[farhelm_testtrace::test]
    async fn a_create_retry_rewrites_its_launch_hook_policy() {
        let (dir, store) = fresh_store().await;
        let id = "hook-retry";
        let read = async || store.session(id).await.unwrap().unwrap();
        let mut row = launching_row(id);
        row.launch_hooked = true;
        store
            .insert_session(
                row.clone(),
                Some(IntentClaim {
                    intent_key: "hook-retry-intent".into(),
                    fingerprint: "hook-retry-fingerprint".into(),
                    dedup_scope: DedupScope::Permanent,
                }),
            )
            .await
            .unwrap();
        assert!(read().await.launch_hooked);
        let setup = PersistentHookSetup::NotRequested;
        let skip = Some(TrackingSkip::ReporterUnavailable);
        let retry = store
            .restart_pending_launch(row, "hook-retry-intent")
            .await
            .unwrap();
        let RetryClaim::Acquired { snapshot, .. } = retry else {
            panic!("the retry must acquire the interrupted create");
        };
        assert!(!snapshot.launch_hooked);
        assert!(!read().await.launch_hooked);
        store
            .record_persistent_hook_setup(id, snapshot.generation, false, &setup, skip)
            .await
            .unwrap();
        let skipped = read().await;
        assert_eq!(skipped.tracking_skip, skip);
        let mut replay = launching_row(id);
        // A different terminal kind makes the retry's evidence inapplicable.
        // Even without a confirmed address this must replay the earlier attempt.
        replay.terminal_kind = TerminalKind::AgentHost;
        assert_eq!(
            store
                .restart_pending_launch(replay, "hook-retry-intent")
                .await
                .unwrap(),
            RetryClaim::Launched
        );
        assert_eq!(read().await, skipped);

        let retry = store
            .restart_pending_launch(skipped, "hook-retry-intent")
            .await
            .unwrap();
        let RetryClaim::Acquired { snapshot, .. } = retry else {
            panic!("a matching retry must acquire the interrupted create");
        };
        assert_eq!(snapshot.tracking_skip, None);
        assert_eq!(read().await.tracking_skip, None);
        let generation = snapshot.generation;
        store
            .record_persistent_hook_setup(
                id,
                generation,
                false,
                &setup,
                Some(TrackingSkip::HostPolicy),
            )
            .await
            .unwrap();
        drop(store);
        let path = dir.path().join("supervisor.db");
        let store = SessionStore::open(&path, true).await.unwrap();
        assert_eq!(
            store.session(id).await.unwrap().unwrap().tracking_skip,
            Some(TrackingSkip::HostPolicy)
        );
        store
            .record_persistent_hook_setup(id, generation, true, &setup, None)
            .await
            .unwrap();
        drop(store);
        let store = SessionStore::open(&path, true).await.unwrap();
        let hooked = store.session(id).await.unwrap().unwrap();
        assert!(hooked.launch_hooked);
        assert_eq!(hooked.tracking_skip, None);
    }

    /// A relaunch opens its generation with UNKNOWN OMP launch provenance
    /// even when it preserves the captured conversation: the asset marker
    /// and the program describe the LAUNCH (which argv started, which
    /// reporter it installed), not the conversation being resumed, so
    /// carrying them across would lend the previous run's capture
    /// authority to this one. If the new generation's provenance publish
    /// then fails, the columns stay unknown and admission fails closed
    /// instead of evaluating this launch's reporters as its predecessor.
    ///
    /// Why this test matters: the pre-spawn provenance write is
    /// best-effort — a transient storage failure warns and launches
    /// anyway. Starting from non-NULL old provenance is what makes the
    /// test discriminate: without the atomic clear, the failed publish
    /// would leave the preceding generation's pair on the new
    /// generation's row. The relaunch keeps its conversation while losing
    /// its launch provenance.
    ///
    /// What stands in for the failed write: a provenance write through
    /// the real function against a superseded generation, which the
    /// fence provably drops. A failed write's observable contract is
    /// that nothing lands, and this is a write — carrying values
    /// distinct from both the old and the new pair — that lands
    /// nothing. Afterwards the new generation's own publish lands,
    /// proving the clear did not wedge the columns.
    #[farhelm_testtrace::test]
    async fn relaunch_clears_omp_provenance_when_the_publish_lands_nothing() {
        let (_dir, store) = fresh_store().await;
        let id = "omp-resume";
        let mut row = launching_row(id);
        row.captured_conversation = Some("conv-old".to_string());
        row.conversation_source = Some("hook".to_string());
        row.omp_reporter_asset = Some("farhelm-conversation-v2.ts".to_string());
        row.omp_launch_program = Some("omp".to_string());
        store
            .insert_session(row, None)
            .await
            .expect("insert stale-provenance fixture");
        let basis = OfferBasis {
            captured_conversation: Some("conv-old".to_string()),
            capture_ownership_version: 0,
        };
        let kept_conversation = Some("conv-old");
        let claim = claimed(
            store
                .begin_relaunch(id, basis.clone(), false)
                .await
                .expect("relaunch"),
        );
        let row = store
            .session(id)
            .await
            .expect("read reopened row")
            .expect("row survives");
        assert_eq!(
            row.omp_reporter_asset, None,
            "{id}: the new generation must not inherit the previous run's asset marker"
        );
        assert_eq!(
            row.omp_launch_program, None,
            "{id}: the new generation must not inherit the previous run's program"
        );
        assert_eq!(
            row.captured_conversation.as_deref(),
            kept_conversation,
            "{id}: the clear must not disturb the capture-preservation arm it rides with"
        );
        // The failed publish: a write through the real function that
        // lands nothing — the fence drops a superseded generation.
        store
            .record_omp_launch_provenance(
                id,
                claim.generation - 1,
                Some("farhelm-conversation-v2.ts"),
                "shell",
            )
            .await
            .expect("a fenced-out write is still a successful call");
        let row = store
            .session(id)
            .await
            .expect("read after the failed publish")
            .expect("row survives");
        assert_eq!(
            (
                row.omp_reporter_asset.as_deref(),
                row.omp_launch_program.as_deref()
            ),
            (None, None),
            "{id}: a publish that lands nothing must leave unknown provenance, not stale authority"
        );
        // And the new generation's own publish lands on the cleared
        // columns — here the finding's resumed-shell shape, whose
        // authority differs from the direct-`omp` launch it replaces.
        store
            .record_omp_launch_provenance(id, claim.generation, None, "shell")
            .await
            .expect("the new generation publishes");
        let row = store
            .session(id)
            .await
            .expect("read after the new publish")
            .expect("row survives");
        assert_eq!(
            (
                row.omp_reporter_asset.as_deref(),
                row.omp_launch_program.as_deref()
            ),
            (None, Some("shell")),
            "{id}: the new generation's pair must publish onto the cleared columns"
        );
    }

    /// Every outcome shape must survive the on-disk round trip — the stop
    /// annotation and the exit code especially, since those are exactly
    /// what R-CZ0W6 promises a user still sees after a supervisor restart
    /// or a reboot. `Error`'s detail rides along even though nothing
    /// writes that state yet (PLAN_M3.md item 3 does), so the column is
    /// proven before its writer exists rather than after.
    #[farhelm_testtrace::test]
    async fn every_outcome_shape_round_trips() {
        let (_dir, store) = fresh_store().await;
        insert_running(&store, "s1").await;
        for outcome in [
            LastOutcome::Launching,
            LastOutcome::Running,
            LastOutcome::StopRequested,
            LastOutcome::Exited {
                exit_code: Some(7),
                annotation: None,
            },
            LastOutcome::Exited {
                exit_code: None,
                annotation: Some(farhelm_proto::STOP_ANNOTATION.to_string()),
            },
            LastOutcome::Interrupted,
            LastOutcome::Error {
                detail: "No such file or directory".to_string(),
            },
        ] {
            force_outcome(&store, "s1", &outcome);
            assert_eq!(outcome_of(&store, "s1").await, outcome);
        }
    }

    /// The committed-result contract: `transition` returns what is
    /// actually stored afterwards, which is what callers copy into their
    /// in-memory mirror. A refused transition must therefore return the
    /// UNCHANGED outcome rather than nothing — a caller that treated
    /// "refused" as "no answer" would leave its mirror stale.
    #[farhelm_testtrace::test]
    async fn transition_returns_the_committed_outcome_even_when_it_refuses() {
        let (_dir, store) = fresh_store().await;
        insert_running(&store, "s1").await;
        force_outcome(&store, "s1", &LastOutcome::Interrupted);

        let committed = store
            .transition(
                "s1",
                0,
                Transition::ObservedExit {
                    stopped_before_start: false,
                    exit_code: Some(1),
                },
            )
            .await
            .expect("transition");
        assert_eq!(committed, Some(LastOutcome::Interrupted));
        assert_eq!(outcome_of(&store, "s1").await, LastOutcome::Interrupted);

        // A row deleted concurrently is not an error and has no committed
        // outcome to report.
        store.delete_session("s1", None).await.expect("delete");
        assert_eq!(
            store
                .transition(
                    "s1",
                    0,
                    Transition::ObservedExit {
                        stopped_before_start: false,
                        exit_code: None
                    }
                )
                .await
                .expect("transition"),
            None
        );
    }

    /// `ConfirmRunning` is the launch-confirmed transition: it must fill
    /// in the terminal address a launching row could not know yet AND move
    /// the outcome, since reload treats a running row without an address as
    /// an unconfirmed launch to go hunting for.
    #[farhelm_testtrace::test]
    async fn confirming_a_launch_fills_in_the_terminal_address_and_moves_the_outcome() {
        let (_dir, store) = fresh_store().await;
        store
            .insert_session(
                StoredSession {
                    persistent_hook_setup: Default::default(),
                    setup_persistent_hooks_on_create: false,
                    conversation_source: None,
                    capture_ownership_version: 0,
                    omp_reporter_asset: None,
                    omp_launch_program: None,
                    launch_hooked: false,
                    tracking_skip: None,
                    handoff_marker_expected: false,
                    launch_boot_ended: false,
                    failed_before_host: false,
                    id: "s1".to_string(),
                    title: "demo".to_string(),
                    created_at: now_unix(),
                    last_activity_at: now_unix(),
                    last_work_started_at: 0,
                    creation_seq: 0,
                    cwd: "/tmp/work".to_string(),
                    launch: farhelm_proto::SessionLaunch::Legacy {
                        invocation: "agent".to_string(),
                        agent_kind: farhelm_proto::AgentKind::Generic,
                        resume_template: None,
                    },
                    terminal_address: String::new(),
                    terminal_kind: TerminalKind::Host,
                    outcome: LastOutcome::Launching,
                    canonical_cwd: None,
                    captured_conversation: None,
                    agent_instance: None,
                    generation: 0,
                    launch_scoped: false,
                },
                None,
            )
            .await
            .expect("insert");

        store
            .transition(
                "s1",
                0,
                Transition::ConfirmRunning {
                    address: "%4".into(),
                },
            )
            .await
            .expect("confirm");
        let rows = store.load_all().await.expect("load");
        assert_eq!(rows[0].terminal_address, "%4");
        assert_eq!(rows[0].outcome, LastOutcome::Running);
    }

    /// A rediscovered dead terminal commits its address AND the exit it
    /// evidences in one operation. Split across two writes, a crash in
    /// between would leave an address recorded under a still-`Running` row —
    /// which the next reload reads as a live session and, finding the
    /// terminal dead again,
    /// only then records: harmless once, but the same window reopens on
    /// every restart, and a reboot landing in it interrupts a session that
    /// had actually exited.
    #[farhelm_testtrace::test]
    async fn a_rediscovered_dead_terminal_commits_its_address_with_its_outcome() {
        let (_dir, store) = fresh_store().await;
        store
            .insert_session(
                StoredSession {
                    persistent_hook_setup: Default::default(),
                    setup_persistent_hooks_on_create: false,
                    conversation_source: None,
                    capture_ownership_version: 0,
                    omp_reporter_asset: None,
                    omp_launch_program: None,
                    launch_hooked: false,
                    tracking_skip: None,
                    handoff_marker_expected: false,
                    launch_boot_ended: false,
                    failed_before_host: false,
                    id: "s1".to_string(),
                    title: "demo".to_string(),
                    created_at: now_unix(),
                    last_activity_at: now_unix(),
                    last_work_started_at: 0,
                    creation_seq: 0,
                    cwd: "/tmp/work".to_string(),
                    launch: farhelm_proto::SessionLaunch::Legacy {
                        invocation: "agent".to_string(),
                        agent_kind: farhelm_proto::AgentKind::Generic,
                        resume_template: None,
                    },
                    terminal_address: String::new(),
                    terminal_kind: TerminalKind::Host,
                    outcome: LastOutcome::Launching,
                    canonical_cwd: None,
                    captured_conversation: None,
                    agent_instance: None,
                    generation: 0,
                    launch_scoped: false,
                },
                None,
            )
            .await
            .expect("insert");

        store
            .transition(
                "s1",
                0,
                Transition::RediscoveredExit {
                    stopped_before_start: false,
                    address: "%9".into(),
                    exit_code: Some(2),
                },
            )
            .await
            .expect("rediscover");
        let rows = store.load_all().await.expect("load");
        assert_eq!(rows[0].terminal_address, "%9");
        assert_eq!(
            rows[0].outcome,
            LastOutcome::Exited {
                exit_code: Some(2),
                annotation: None
            }
        );
    }

    /// The list-versus-stop race, at the store boundary where it is
    /// decided: whichever observer commits first, the stop annotation
    /// survives. This is the concrete loss seven review lenses converged
    /// on — a list observing the terminal die mid-stop used to write a plain
    /// exit over the annotation, so a session the user stopped listed as
    /// one that merely finished.
    ///
    /// Both orders are exercised because the fix is not "the stop wins" —
    /// it is that the STATE, not the caller, decides: a plain exit
    /// observed from a stop-in-flight row is annotated on the spot, and a
    /// completed stop annotates an exit already recorded.
    #[farhelm_testtrace::test]
    async fn a_stop_annotation_survives_a_concurrent_plain_exit_in_either_order() {
        let (_dir, store) = fresh_store().await;

        // Order A: the stop's intent lands first, then the list observes
        // the terminal die and knows nothing about the stop.
        insert_running(&store, "a").await;
        store
            .transition("a", 0, Transition::StopRequested)
            .await
            .expect("intent");
        store
            .transition(
                "a",
                0,
                Transition::ObservedExit {
                    stopped_before_start: false,
                    exit_code: Some(0),
                },
            )
            .await
            .expect("list observation");
        assert_eq!(
            outcome_of(&store, "a").await,
            LastOutcome::Exited {
                exit_code: Some(0),
                annotation: Some(farhelm_proto::STOP_ANNOTATION.to_string()),
            }
        );

        // Order B: the list gets there first with a plain exit, and the
        // stop's completion annotates it afterwards without losing the
        // code the list had already captured.
        insert_running(&store, "b").await;
        store
            .transition(
                "b",
                0,
                Transition::ObservedExit {
                    stopped_before_start: false,
                    exit_code: Some(0),
                },
            )
            .await
            .expect("list observation");
        store
            .transition(
                "b",
                0,
                Transition::StopCompleted {
                    stopped_before_start: false,
                    exit_code: None,
                },
            )
            .await
            .expect("stop completion");
        assert_eq!(
            outcome_of(&store, "b").await,
            LastOutcome::Exited {
                exit_code: Some(0),
                annotation: Some(farhelm_proto::STOP_ANNOTATION.to_string()),
            }
        );
    }

    /// The other half of the same rule, against REAL rows rather than the
    /// pure policy table: a completed stop must not paint over an outcome
    /// it did not cause. Seeded through the store and re-read after, so
    /// what is asserted is what a later process would load.
    #[farhelm_testtrace::test]
    async fn a_completed_stop_leaves_outcomes_it_did_not_cause_alone() {
        let (_dir, store) = fresh_store().await;
        let annotated = LastOutcome::Exited {
            exit_code: Some(1),
            annotation: Some("stopped by user".to_string()),
        };
        let error = LastOutcome::Error {
            detail: "ENOENT".to_string(),
        };
        for (id, seeded) in [
            (
                "plain",
                LastOutcome::Exited {
                    exit_code: Some(5),
                    annotation: None,
                },
            ),
            ("annotated", annotated.clone()),
            ("interrupted", LastOutcome::Interrupted),
            ("error", error.clone()),
        ] {
            insert_running(&store, id).await;
            force_outcome(&store, id, &seeded);
            store
                .transition(
                    id,
                    0,
                    Transition::StopCompleted {
                        stopped_before_start: false,
                        exit_code: None,
                    },
                )
                .await
                .expect("stop");
        }

        assert_eq!(
            outcome_of(&store, "plain").await,
            LastOutcome::Exited {
                exit_code: Some(5),
                annotation: Some(farhelm_proto::STOP_ANNOTATION.to_string()),
            },
            "only the plain exit gains the annotation, keeping its code"
        );
        assert_eq!(outcome_of(&store, "annotated").await, annotated);
        assert_eq!(
            outcome_of(&store, "interrupted").await,
            LastOutcome::Interrupted
        );
        assert_eq!(outcome_of(&store, "error").await, error);
    }

    /// The reboot conversion in its normal (uninterrupted) form: a changed
    /// boot id stores the new id AND converts every still-live session —
    /// launching, running, or with a stop in flight — to interrupted,
    /// while leaving already-ended sessions completely alone. R-CZ0W6's
    /// retained knowledge is not something a reboot gets to overwrite.
    ///
    /// A stop that was mid-sweep is interrupted rather than annotated on
    /// purpose: the reboot destroyed the evidence of whether the kill ever
    /// landed, so "stopped by user" would be a claim about a process
    /// nothing observed.
    #[farhelm_testtrace::test]
    async fn record_boot_interrupts_live_sessions_and_spares_ended_ones() {
        let (_dir, store) = fresh_store().await;
        for id in ["live", "starting", "stopping", "done", "failed", "already"] {
            insert_running(&store, id).await;
        }
        force_outcome(&store, "starting", &LastOutcome::Launching);
        force_outcome(&store, "stopping", &LastOutcome::StopRequested);
        let done = LastOutcome::Exited {
            exit_code: Some(3),
            annotation: Some(farhelm_proto::STOP_ANNOTATION.to_string()),
        };
        force_outcome(&store, "done", &done);
        let failed = LastOutcome::Error {
            detail: "Permission denied".to_string(),
        };
        force_outcome(&store, "failed", &failed);
        force_outcome(&store, "already", &LastOutcome::Interrupted);

        store
            .record_boot("boot-b", true, HashMap::new(), None)
            .await
            .expect("record boot");

        for id in ["live", "starting", "stopping", "already"] {
            assert_eq!(
                outcome_of(&store, id).await,
                LastOutcome::Interrupted,
                "{id} was live when the host rebooted"
            );
        }
        assert_eq!(outcome_of(&store, "done").await, done);
        assert_eq!(
            outcome_of(&store, "failed").await,
            failed,
            "an exec failure is not something a reboot reclassifies"
        );
        assert_eq!(
            store.boot_id().await.expect("boot id").as_deref(),
            Some("boot-b")
        );
    }

    /// PLAN_M3.md item 3's precedence, pinned at the exact boundary it is
    /// hardest to get right: a row about to be blanket-converted to
    /// `Interrupted` by THIS SAME call must land on `Error` instead when a
    /// sentinel override names it, and every OTHER live row still becomes
    /// `Interrupted` normally. Without `record_boot` applying overrides
    /// before its blanket `UPDATE`, this row would be stored as
    /// `Interrupted` until something read the sentinel again and corrected
    /// it with a `SentinelError` transition (that method's docs say when
    /// that would be).
    #[farhelm_testtrace::test]
    async fn record_boot_prefers_a_sentinel_override_over_interrupting_that_row() {
        let (_dir, store) = fresh_store().await;
        insert_running(&store, "crashed-launch").await;
        force_outcome(&store, "crashed-launch", &LastOutcome::Launching);
        insert_running(&store, "plain-live").await;

        let mut overrides = HashMap::new();
        overrides.insert(
            "crashed-launch".to_string(),
            "exec_failed argv0=/nope errno=2".to_string(),
        );
        store
            .record_boot("boot-b", true, overrides, None)
            .await
            .expect("record boot with a sentinel override");

        assert_eq!(
            outcome_of(&store, "crashed-launch").await,
            LastOutcome::Error {
                detail: "exec_failed argv0=/nope errno=2".to_string()
            },
            "a sentinel-bearing row must classify error, never interrupted, even though a \
             reboot happened"
        );
        assert_eq!(
            outcome_of(&store, "plain-live").await,
            LastOutcome::Interrupted,
            "a row with no override still gets the ordinary reboot conversion"
        );
    }

    /// The override must win regardless of WHICH non-terminal state a row
    /// was in when the reboot landed — `Launching` (the crash-before-
    /// confirmation case above), but also `Running` (the ordinary case: a
    /// launch that DID confirm before its agent's exec failed) and
    /// `StopRequested` (a stop whose kill sweep never got to report back).
    /// All three are states `record_boot`'s blanket conversion would
    /// otherwise sweep into `Interrupted` in one `UPDATE`, so the override
    /// has to beat that same statement from every one of them, not just
    /// the one case the test above happens to pin.
    #[farhelm_testtrace::test]
    async fn record_boot_override_wins_from_every_non_terminal_state() {
        for seed in [
            LastOutcome::Launching,
            LastOutcome::Running,
            LastOutcome::StopRequested,
        ] {
            let (_dir, store) = fresh_store().await;
            insert_running(&store, "row").await;
            force_outcome(&store, "row", &seed);

            let mut overrides = HashMap::new();
            overrides.insert("row".to_string(), "exec_failed errno=2".to_string());
            store
                .record_boot("boot-b", true, overrides, None)
                .await
                .expect("record boot with a sentinel override");

            assert_eq!(
                outcome_of(&store, "row").await,
                LastOutcome::Error {
                    detail: "exec_failed errno=2".to_string()
                },
                "a sentinel override must win starting from {seed:?}"
            );
        }
    }

    /// PLAN_M3.md item 3's crash-boundary sibling to the item-2 test above:
    /// a fault injected AFTER the sentinel overrides have been applied but
    /// BEFORE the blanket interrupt conversion runs must roll back BOTH —
    /// the override included — not just the conversion. Without this, a
    /// crash at exactly that instant could leave an override applied (a row
    /// durably `error`) while the boot id itself never committed, and the
    /// next startup — seeing the OLD boot id again — would redo the whole
    /// reboot classification from a store that already disagreed with
    /// itself about which sessions were live.
    #[farhelm_testtrace::test]
    async fn a_fault_between_overrides_and_the_blanket_conversion_rolls_back_both() {
        let (_dir, store) = fresh_store().await;
        insert_running(&store, "sentinel-row").await;
        force_outcome(&store, "sentinel-row", &LastOutcome::Launching);
        insert_running(&store, "plain-row").await;

        let mut overrides = HashMap::new();
        overrides.insert(
            "sentinel-row".to_string(),
            "exec_failed errno=2".to_string(),
        );
        let fault: BootTxFault = Arc::new(|| anyhow::bail!("simulated crash after overrides"));
        let err = store
            .record_boot("boot-b", true, overrides.clone(), Some(fault))
            .await
            .expect_err("the injected failure must fail the call");
        assert!(format!("{err:#}").contains("simulated crash"));

        assert_eq!(
            store.boot_id().await.expect("boot id"),
            None,
            "a rolled-back transaction must not leave the new boot id behind either"
        );
        assert_eq!(
            outcome_of(&store, "sentinel-row").await,
            LastOutcome::Launching,
            "the override itself must roll back, not just the blanket conversion"
        );
        assert_eq!(
            outcome_of(&store, "plain-row").await,
            LastOutcome::Running,
            "no half-applied conversion"
        );

        // The retry, with no injected failure: both the override and the
        // ordinary conversion land together.
        store
            .record_boot("boot-b", true, overrides, None)
            .await
            .expect("retry");
        assert_eq!(
            outcome_of(&store, "sentinel-row").await,
            LastOutcome::Error {
                detail: "exec_failed errno=2".to_string()
            }
        );
        assert_eq!(
            outcome_of(&store, "plain-row").await,
            LastOutcome::Interrupted
        );
    }

    /// The store persists a `SentinelError`'s terminal address alongside its
    /// outcome in ONE statement, exactly like `RediscoveredExit` — a
    /// `Launching` row's address is empty until something writes it, and a
    /// crash between an outcome write and a separate address write would
    /// resurrect the row as `Running` (empty address) on the next reload.
    /// Pinned at the store level (not just via `Transition::apply`'s pure
    /// function, which never touches SQLite) because `Transition::address`'s
    /// wiring into the actual `UPDATE` statement is exactly what a
    /// pure-function test cannot exercise.
    #[farhelm_testtrace::test]
    async fn sentinel_error_commits_its_terminal_address_with_its_outcome() {
        let (_dir, store) = fresh_store().await;
        insert_running(&store, "row").await;
        force_outcome(&store, "row", &LastOutcome::Launching);

        store
            .transition(
                "row",
                0,
                Transition::SentinelError {
                    inferred: false,
                    detail: "exec_failed errno=2".to_string(),
                    address: Some("%9".to_string()),
                },
            )
            .await
            .expect("transition");

        let row = store
            .load_all()
            .await
            .expect("load")
            .into_iter()
            .find(|r| r.id == "row")
            .expect("row must still exist");
        assert_eq!(
            row.outcome,
            LastOutcome::Error {
                detail: "exec_failed errno=2".to_string()
            }
        );
        assert_eq!(
            row.terminal_address, "%9",
            "the terminal address must commit in the SAME statement as the Error outcome"
        );
    }

    /// PLAN_M3.md item 3's addition-18 regression: a sentinel-bearing row
    /// that was ALREADY (mis)classified as an inferred `Exited` or
    /// `Interrupted` — reachable in this unmerged stack's own dev databases
    /// from before the sentinel reader existed, since PR4 shipped
    /// `Interrupted`/inferred-`Exited` writers with no reader yet to
    /// supersede them — must still reclassify to `Error` once a later pass
    /// reads the sentinel. Seeded both ways in one test since both are the
    /// same rule.
    #[farhelm_testtrace::test]
    async fn a_sentinel_reclassifies_a_row_already_recorded_as_inferred_exited_or_interrupted() {
        let (_dir, store) = fresh_store().await;
        insert_running(&store, "already-exited").await;
        force_outcome(
            &store,
            "already-exited",
            &LastOutcome::Exited {
                exit_code: Some(1),
                annotation: None,
            },
        );
        insert_running(&store, "already-interrupted").await;
        force_outcome(&store, "already-interrupted", &LastOutcome::Interrupted);

        for id in ["already-exited", "already-interrupted"] {
            store
                .transition(
                    id,
                    0,
                    Transition::SentinelError {
                        inferred: false,
                        detail: "exec_failed errno=2".to_string(),
                        address: None,
                    },
                )
                .await
                .expect("transition");
            assert_eq!(
                outcome_of(&store, id).await,
                LastOutcome::Error {
                    detail: "exec_failed errno=2".to_string()
                },
                "{id} must reclassify from an INFERRED terminal state to Error"
            );
        }
    }

    /// The one terminal state a sentinel still cannot cross: a GENUINE stop
    /// annotation, because it is retained knowledge (a real run was
    /// observed alive) rather than an inference a sentinel could outrank.
    #[farhelm_testtrace::test]
    async fn a_sentinel_never_overrides_a_genuinely_annotated_exit() {
        let (_dir, store) = fresh_store().await;
        insert_running(&store, "stopped").await;
        force_outcome(
            &store,
            "stopped",
            &LastOutcome::Exited {
                exit_code: Some(0),
                annotation: Some(farhelm_proto::STOP_ANNOTATION.to_string()),
            },
        );

        let committed = store
            .transition(
                "stopped",
                0,
                Transition::SentinelError {
                    inferred: false,
                    detail: "exec_failed errno=2".to_string(),
                    address: None,
                },
            )
            .await
            .expect("transition");
        assert_eq!(
            committed,
            Some(LastOutcome::Exited {
                exit_code: Some(0),
                annotation: Some(farhelm_proto::STOP_ANNOTATION.to_string()),
            }),
            "a genuinely annotated exit must survive a sentinel unchanged"
        );
    }

    /// The same-boot half of the same call: adopting a boot id (a pre-M3
    /// database's first M3 startup) must store it and change NOTHING else.
    /// A conversion that ran unconditionally would interrupt every live
    /// session on a host that never rebooted.
    #[farhelm_testtrace::test]
    async fn record_boot_without_a_reboot_leaves_every_outcome_untouched() {
        let (_dir, store) = fresh_store().await;
        insert_running(&store, "live").await;
        insert_running(&store, "starting").await;
        force_outcome(&store, "starting", &LastOutcome::Launching);

        store
            .record_boot("boot-a", false, HashMap::new(), None)
            .await
            .expect("adopt");

        assert_eq!(outcome_of(&store, "live").await, LastOutcome::Running);
        assert_eq!(outcome_of(&store, "starting").await, LastOutcome::Launching);
        assert_eq!(
            store.boot_id().await.expect("boot id").as_deref(),
            Some("boot-a")
        );
    }

    /// The crash boundary PLAN_M3.md item 2 requires pinned: a failure
    /// BETWEEN the boot-id write and the interrupted conversion must roll
    /// BOTH back. If the id survived alone, the next startup would compare
    /// against it, conclude same-boot, and quietly misclassify every
    /// session the reboot really did interrupt — permanently, since
    /// nothing ever revisits that decision. Instead the next startup must
    /// still see the OLD id and redo the conversion, which is what the
    /// second half of this test drives.
    #[farhelm_testtrace::test]
    async fn a_failure_inside_the_boot_transaction_leaves_the_next_startup_correct() {
        let (_dir, store) = fresh_store().await;
        store
            .record_boot("boot-a", false, HashMap::new(), None)
            .await
            .expect("first boot");
        insert_running(&store, "live").await;

        let fault: BootTxFault = Arc::new(|| anyhow::bail!("simulated crash mid-transaction"));
        let err = store
            .record_boot("boot-b", true, HashMap::new(), Some(fault))
            .await
            .expect_err("the injected failure must fail the call");
        assert!(format!("{err:#}").contains("simulated crash"));

        assert_eq!(
            store.boot_id().await.expect("boot id").as_deref(),
            Some("boot-a"),
            "a rolled-back conversion must not leave the new boot id behind"
        );
        assert_eq!(
            outcome_of(&store, "live").await,
            LastOutcome::Running,
            "no half-applied conversion"
        );

        // The next startup: same reboot, no injected failure.
        store
            .record_boot("boot-b", true, HashMap::new(), None)
            .await
            .expect("retry");
        assert_eq!(outcome_of(&store, "live").await, LastOutcome::Interrupted);
    }

    /// A row whose `outcome_state` is not in this build's vocabulary is
    /// corruption, and `load_all` must refuse it by name rather than
    /// invent a state for it — the same no-guessing stance `apply_schema`
    /// takes toward an unrecognized schema version. Reachable only by
    /// hand-editing the database (the schema version gates every shape
    /// this build writes), which is exactly why it is worth pinning: the
    /// tempting alternative is a silent `_ => Launching` fallback.
    ///
    /// The `error`-without-detail case is the same refusal for a
    /// half-written row: the wire type's `detail` is a required string, so
    /// there is no honest value to substitute, and the diagnosis must name
    /// the session so a human can find it.
    #[farhelm_testtrace::test]
    async fn load_all_refuses_rows_it_cannot_honestly_decode() {
        let (dir, store) = fresh_store().await;
        insert_running(&store, "s1").await;
        drop(store);
        let db_path = dir.path().join("supervisor.db");

        {
            let conn = Connection::open(&db_path).expect("raw open");
            conn.execute("UPDATE sessions SET outcome_state = 'teleported'", [])
                .expect("corrupt the row");
        }
        let store = SessionStore::open(&db_path, true).await.expect("reopen");
        let err = store.load_all().await.expect_err("must refuse");
        assert!(
            format!("{err:#}").contains("teleported") && format!("{err:#}").contains("s1"),
            "the error must name the value it refused and the session it came from: {err:#}"
        );

        {
            let conn = Connection::open(&db_path).expect("raw open");
            conn.execute(
                "UPDATE sessions SET outcome_state = 'error', error_detail = NULL",
                [],
            )
            .expect("corrupt the row");
        }
        let store = SessionStore::open(&db_path, true).await.expect("reopen");
        let err = store.load_all().await.expect_err("must refuse");
        assert!(
            format!("{err:#}").contains("error_detail") && format!("{err:#}").contains("s1"),
            "an error state with no detail must be diagnosed, not defaulted: {err:#}"
        );
    }

    /// The whole point of this module: a session inserted before the
    /// store is dropped must read back byte-identical from a fresh
    /// `SessionStore` opened on the same path — the on-disk round-trip
    /// `Supervisor::reload_sessions` depends on, both at construction and
    /// again from `serve`.
    #[farhelm_testtrace::test]
    async fn insert_then_reopen_round_trips_a_session() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db_path = dir.path().join("supervisor.db");

        let store = SessionStore::open(&db_path, true).await.expect("open");
        store
            .insert_session(
                StoredSession {
                    persistent_hook_setup: Default::default(),
                    setup_persistent_hooks_on_create: false,
                    conversation_source: None,
                    capture_ownership_version: 0,
                    omp_reporter_asset: None,
                    omp_launch_program: None,
                    launch_hooked: false,
                    tracking_skip: None,
                    handoff_marker_expected: false,
                    launch_boot_ended: false,
                    failed_before_host: false,
                    id: "s1".to_string(),
                    title: "demo".to_string(),
                    created_at: now_unix(),
                    last_activity_at: now_unix(),
                    last_work_started_at: 0,
                    creation_seq: 0,
                    cwd: "/tmp/work".to_string(),
                    launch: farhelm_proto::SessionLaunch::Legacy {
                        invocation: "agent --flag".to_string(),
                        agent_kind: farhelm_proto::AgentKind::Generic,
                        resume_template: None,
                    },
                    terminal_address: "%3".to_string(),
                    terminal_kind: TerminalKind::Host,
                    outcome: LastOutcome::Running,
                    canonical_cwd: None,
                    captured_conversation: None,
                    agent_instance: None,
                    generation: 0,
                    launch_scoped: false,
                },
                None,
            )
            .await
            .expect("insert");
        drop(store);

        let reopened = SessionStore::open(&db_path, true).await.expect("reopen");
        let rows = reopened.load_all().await.expect("load");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].id, "s1");
        assert_eq!(rows[0].title, "demo");
        assert_eq!(rows[0].cwd, "/tmp/work");
        assert_eq!(rows[0].invocation(), "agent --flag");
        assert_eq!(rows[0].terminal_address, "%3");
        assert_eq!(rows[0].outcome, LastOutcome::Running);
    }

    /// Appending adjacent session columns must not shift the fallible launch
    /// decoder onto conversation provenance or lose the structured snapshot.
    ///
    /// Distinct nonempty values pin the positional boundary introduced by the
    /// work-start column. Both public readers are checked because a single-row
    /// lookup and the startup bulk load must decode the same projection.
    #[farhelm_testtrace::test]
    async fn work_start_provenance_and_launch_survive_both_session_readers() {
        let (_dir, store) = fresh_store().await;
        let launch = farhelm_proto::LaunchSelection {
            guarded_reviewer: None,
            custom_agent: None,
            permission_flags: None,
            harness: farhelm_proto::LaunchHarness::Codex,
            model: Some("gpt-6-astra".to_string()),
            effort: Some(farhelm_proto::LaunchEffort::High.into()),
            permissions: Some(farhelm_proto::LaunchPermission::Yolo),
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        };
        let session_launch = farhelm_proto::SessionLaunch::from_pre_launch_kinds(
            "codex --model gpt-6-astra",
            farhelm_proto::AgentKind::Codex,
            Some(vec![
                "codex".to_string(),
                "resume".to_string(),
                crate::agent_kind::CONVERSATION_PLACEHOLDER.to_string(),
            ]),
            Some(launch.clone()),
        );
        assert!(
            matches!(session_launch, farhelm_proto::SessionLaunch::Agent { .. }),
            "the fixture is an agent launch"
        );
        let expected_work_start = 1_700_000_123_456;
        store
            .insert_session(
                StoredSession {
                    persistent_hook_setup: Default::default(),
                    setup_persistent_hooks_on_create: false,
                    conversation_source: Some("hook".to_string()),
                    capture_ownership_version: 0,
                    omp_reporter_asset: None,
                    omp_launch_program: None,
                    launch_hooked: false,
                    tracking_skip: None,
                    handoff_marker_expected: false,
                    launch_boot_ended: false,
                    failed_before_host: false,
                    id: "s1".to_string(),
                    title: "structured".to_string(),
                    created_at: 1_700_000_000,
                    last_activity_at: 1_700_000_123,
                    last_work_started_at: expected_work_start,
                    creation_seq: 0,
                    cwd: "/tmp/work".to_string(),
                    launch: session_launch.clone(),
                    terminal_address: "%3".to_string(),
                    terminal_kind: TerminalKind::Host,
                    outcome: LastOutcome::Running,
                    canonical_cwd: Some("/tmp/work".to_string()),
                    captured_conversation: Some("conversation-7".to_string()),
                    agent_instance: None,
                    generation: 0,
                    launch_scoped: false,
                },
                None,
            )
            .await
            .expect("insert positional fixture");

        let assert_columns = |row: &StoredSession| {
            assert_eq!(row.last_work_started_at, expected_work_start);
            assert_eq!(row.conversation_source.as_deref(), Some("hook"));
            assert_eq!(row.launch, session_launch);
        };
        let row = store.session("s1").await.expect("read").expect("present");
        assert_columns(&row);

        let rows = store.load_all().await.expect("bulk read");
        assert_columns(rows.iter().find(|row| row.id == "s1").expect("present"));
    }

    /// Archive-era launches must not prevent an upgraded supervisor from loading
    /// its sessions. Both row readers retain isolation with a missing image.
    #[farhelm_testtrace::test]
    async fn container_archive_session_loads_with_an_empty_image() {
        let (dir, store) = fresh_store().await;
        insert_running(&store, "s1").await;
        let old = serde_json::json!({
            "kind": "agent", "selection": {
                "harness": "codex", "model": null, "effort": null, "permissions": null,
                "container": {"engine": "podman", "image_file": "/images/old.oci", "api_proxy_port": 42000}
            }, "start": ["codex", "{farhelm_args}"], "resume": null
        });
        {
            let conn = Connection::open(dir.path().join("supervisor.db")).unwrap();
            conn.execute(
                "UPDATE sessions SET session_launch = ?1 WHERE id = 's1'",
                rusqlite::params![old.to_string()],
            )
            .unwrap();
        }
        let single = store.session("s1").await.unwrap().unwrap();
        let rows = store.load_all().await.unwrap();
        let bulk = rows.iter().find(|row| row.id == "s1").unwrap();
        for row in [&single, bulk] {
            let container = row
                .launch
                .agent_selection()
                .unwrap()
                .container
                .as_ref()
                .unwrap();
            assert!(container.image.is_empty());
            assert_eq!(container.api_proxy_port, 42000);
        }
    }

    /// Structured launches retain their integration kind across storage. OMP
    /// needs its resume template; Muse has its own kind without a resume
    /// template, and Cursor must remain Generic without one.
    /// Coercing either half would silently reclassify a durable launch.
    #[farhelm_testtrace::test]
    async fn structured_launches_round_trip_with_their_matching_kind() {
        for (harness, kind, model, effort, permissions, invocation, resume_template) in [
            (
                farhelm_proto::LaunchHarness::Omp,
                farhelm_proto::AgentKind::Omp,
                "x-ai/grok-4.6",
                Some(farhelm_proto::LaunchEffort::Max),
                farhelm_proto::LaunchPermission::Approve,
                "omp --provider openrouter --model x-ai/grok-4.6 --thinking max --approval-mode always-ask",
                Some(vec![
                    "omp".to_string(),
                    "--resume".to_string(),
                    crate::agent_kind::CONVERSATION_PLACEHOLDER.to_string(),
                ]),
            ),
            (
                farhelm_proto::LaunchHarness::Muse,
                farhelm_proto::AgentKind::Muse,
                "muse-spark-1.3-contributor",
                Some(farhelm_proto::LaunchEffort::High),
                farhelm_proto::LaunchPermission::Yolo,
                "muse --model muse-spark-1.3-contributor --reasoning-effort high --yolo",
                None,
            ),
            (
                farhelm_proto::LaunchHarness::Cursor,
                farhelm_proto::AgentKind::Generic,
                "composer-2.5",
                None,
                farhelm_proto::LaunchPermission::Yolo,
                "agent --model composer-2.5 --force",
                None,
            ),
        ] {
            let (_dir, store) = fresh_store().await;
            let launch = farhelm_proto::LaunchSelection {
                guarded_reviewer: None,
                custom_agent: None,
                permission_flags: None,
                harness,
                model: Some(model.to_string()),
                effort: effort.map(Into::into),
                permissions: Some(permissions),
                wrapper_prefix: None,
                container: None,
                workspace_trust: None,
            };
            // This round trip exercises today's launch format. The historical
            // converter validates old kind spellings, which differ for Muse.
            let mut start = shell_words::split(invocation).expect("fixture invocation");
            start.push(crate::agent_kind::FARHELM_ARGS_PLACEHOLDER.to_string());
            let session_launch = farhelm_proto::SessionLaunch::Agent {
                custom_reporting: None,
                selection: launch,
                start,
                resume: resume_template.map(|mut argv| {
                    argv.push(crate::agent_kind::FARHELM_ARGS_PLACEHOLDER.to_string());
                    argv
                }),
            };
            session_launch.validate_new().expect("valid current launch");
            store
                .insert_session(
                    StoredSession {
                        persistent_hook_setup: Default::default(),
                        setup_persistent_hooks_on_create: false,
                        conversation_source: None,
                        capture_ownership_version: 0,
                        id: "s-structured".to_string(),
                        omp_reporter_asset: None,
                        omp_launch_program: None,
                        launch_hooked: false,
                        tracking_skip: None,
                        handoff_marker_expected: false,
                        launch_boot_ended: false,
                        failed_before_host: false,
                        title: "structured launch".to_string(),
                        created_at: now_unix(),
                        last_activity_at: now_unix(),
                        last_work_started_at: 0,
                        creation_seq: 0,
                        cwd: "/tmp/work".to_string(),
                        launch: session_launch.clone(),
                        terminal_address: String::new(),
                        terminal_kind: TerminalKind::Host,
                        outcome: LastOutcome::Exited {
                            exit_code: Some(0),
                            annotation: None,
                        },
                        canonical_cwd: None,
                        captured_conversation: None,
                        agent_instance: None,
                        generation: 0,
                        launch_scoped: false,
                    },
                    None,
                )
                .await
                .expect("insert structured fixture");
            let row = store
                .session("s-structured")
                .await
                .expect("read")
                .expect("present");
            assert_eq!(row.launch, session_launch);
            assert_eq!(row.agent_kind(), kind);
            assert_eq!(row.launch.agent_type(), Some(harness));
        }
    }

    /// Checkout storage must preserve sessions written by the OMP release.
    /// An empty migration fixture misses the failure where the schema opens
    /// but startup's bulk session decode rejects a previously supported kind.
    /// Exercise both the pre-checkout schema and a second open after migration,
    /// retaining the structured launch and exact-resume identity in each.
    #[farhelm_testtrace::test]
    async fn checkout_migration_preserves_persisted_omp_sessions() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("supervisor.db");
        let store = SessionStore::open(&path, true)
            .await
            .expect("create fixture");
        let launch = farhelm_proto::LaunchSelection {
            guarded_reviewer: None,
            custom_agent: None,
            permission_flags: None,
            harness: farhelm_proto::LaunchHarness::Omp,
            model: Some("provider/model".into()),
            effort: Some(farhelm_proto::LaunchEffort::High.into()),
            permissions: Some(farhelm_proto::LaunchPermission::Approve),
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        };
        let locator = r#"omp:{"version":1,"session_id":"persisted-omp","session_file":"/work/conversation.jsonl"}"#;
        let mut row = launching_row("persisted-omp");
        row.launch = farhelm_proto::SessionLaunch::from_pre_launch_kinds(
            "omp --provider openrouter --model provider/model",
            farhelm_proto::AgentKind::Omp,
            Some(vec![
                "omp".into(),
                "--resume".into(),
                crate::agent_kind::CONVERSATION_PLACEHOLDER.into(),
            ]),
            Some(launch.clone()),
        );
        let session_launch = row.launch.clone();
        row.captured_conversation = Some(locator.into());
        row.conversation_source = Some("hook".into());
        assert!(matches!(
            store
                .insert_session(row, None)
                .await
                .expect("insert OMP row"),
            Claimed::Ours { .. }
        ));
        {
            // Restore the exact pre-checkout additions boundary. This fixture
            // tests preservation across 17 -> 18, not historical schema parity;
            // the separate migration-ladder tests cover the latter. Restore
            // archived too, since schema 17 still carried that column.
            let conn = store.conn.lock();
            restore_pre_v26_launch_columns(&conn);
            restore_pre_v25_session_profile_columns(&conn);
            conn.execute_batch(
                "DROP TABLE working_copy_members;
                 DROP TABLE working_copies;
                 ALTER TABLE sessions DROP COLUMN fresh_checkout_id;
                 ALTER TABLE sessions ADD COLUMN archived INTEGER NOT NULL DEFAULT 0;
                 ALTER TABLE sessions DROP COLUMN capture_ownership_version;
                 ALTER TABLE sessions DROP COLUMN omp_reporter_asset;
                 ALTER TABLE sessions DROP COLUMN omp_launch_program;
                 ALTER TABLE sessions ADD COLUMN captured_record TEXT;
                 ALTER TABLE sessions ADD COLUMN capture_ambiguous INTEGER NOT NULL DEFAULT 0;
                 ALTER TABLE sessions ADD COLUMN first_input_at INTEGER;
                 PRAGMA user_version = 17;",
            )
            .expect("restore pre-checkout schema");
            assert_eq!(
                conn.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
                    .unwrap(),
                17
            );
            assert_eq!(
                conn.query_row("SELECT agent_kind FROM sessions", [], |r| r
                    .get::<_, String>(0))
                    .unwrap(),
                "omp"
            );
        }
        drop(store);

        for phase in ["migration", "reopen"] {
            let store = SessionStore::open(&path, true).await.expect(phase);
            let rows = store.load_all().await.expect("startup bulk decode");
            assert_eq!(rows.len(), 1, "{phase} must preserve the session");
            assert_eq!(rows[0].agent_kind(), farhelm_proto::AgentKind::Omp);
            assert_eq!(rows[0].launch, session_launch);
            assert_eq!(rows[0].captured_conversation.as_deref(), Some(locator));
            assert_eq!(rows[0].conversation_source.as_deref(), Some("hook"));
            assert!(store.working_copy_rows().await.unwrap().is_empty());
        }
    }

    /// Store entry points must pass their ownership into shared journal setup.
    /// A handoff beside an old rollback-mode store keeps FULL, while both fresh
    /// and existing owning opens use WAL/NORMAL and later readers set NORMAL too.
    /// The size event makes the separate owning-only maintenance visible.
    #[farhelm_testtrace::test]
    async fn open_selects_durability_without_converting_for_a_non_owner() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("supervisor.db");
        let settings = |store: &SessionStore| {
            let conn = store.conn.lock();
            let mode: String = conn
                .query_row("PRAGMA journal_mode", [], |r| r.get(0))
                .unwrap();
            let sync: i64 = conn
                .query_row("PRAGMA synchronous", [], |r| r.get(0))
                .unwrap();
            (mode, sync)
        };
        let capture = farhelm_testtrace::current_capture().unwrap();
        let size_reports = || capture.matching("sqlite store size").unwrap().len();
        let owner = SessionStore::open(&path, true).await.unwrap();
        assert_eq!(settings(&owner), ("wal".into(), 1));
        assert_eq!(size_reports(), 1);
        drop(owner);
        {
            let legacy = Connection::open(&path).unwrap();
            let mode: String = legacy
                .query_row("PRAGMA journal_mode=DELETE", [], |r| r.get(0))
                .unwrap();
            assert_eq!(
                mode, "delete",
                "the existing-schema file must model an old store"
            );
        }
        let non_owner = SessionStore::open(&path, false).await.unwrap();
        assert_eq!(settings(&non_owner), ("delete".into(), 2));
        assert_eq!(size_reports(), 1);
        drop(non_owner);
        let owner = SessionStore::open(&path, true).await.unwrap();
        assert_eq!(settings(&owner), ("wal".into(), 1));
        assert_eq!(size_reports(), 2);
        let non_owner = SessionStore::open(&path, false).await.unwrap();
        assert_eq!(settings(&non_owner), ("wal".into(), 1));
        assert_eq!(size_reports(), 2);
    }

    /// A fresh database (`user_version` 0) must come up on `user_version`
    /// [`SCHEMA_VERSION`] after `open` — the invariant every other
    /// `SessionStore` method assumes without re-checking on each call.
    #[farhelm_testtrace::test]
    async fn open_stamps_schema_version_on_a_fresh_database() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db_path = dir.path().join("supervisor.db");
        let store = SessionStore::open(&db_path, true).await.expect("open");
        let conn = store.conn.clone();
        let version: i64 = tokio::task::spawn_blocking(move || {
            conn.lock()
                .query_row("PRAGMA user_version", [], |r| r.get(0))
                .unwrap()
        })
        .await
        .unwrap();
        assert_eq!(version, SCHEMA_VERSION);
    }

    /// Removing archive state must preserve the complete retained record.
    ///
    /// A successfully archived row had no terminal address and carried an ended outcome;
    /// using that real shape prevents the migration from being validated by a
    /// contradictory running fixture. Metadata, attachment bytes, and checkout
    /// membership are separate durability promises, so each gets an explicit
    /// witness here rather than being inferred from the session row surviving.
    #[farhelm_testtrace::test]
    async fn schema_18_rows_become_ordinary_sessions_without_relaunching() {
        let (dir, store) = fresh_store().await;
        insert_running(&store, "retained").await;
        let attachment = dir.path().join("attachments/retained/note.txt");
        std::fs::create_dir_all(attachment.parent().expect("attachment parent"))
            .expect("create attachment directory");
        std::fs::write(&attachment, b"retained attachment").expect("write attachment");
        {
            let conn = store.conn.lock();
            restore_pre_v26_launch_columns(&conn);
            restore_pre_v25_session_profile_columns(&conn);
            conn.execute_batch(
                "ALTER TABLE sessions ADD COLUMN archived INTEGER NOT NULL DEFAULT 0;
                 ALTER TABLE sessions DROP COLUMN capture_ownership_version;
                 ALTER TABLE sessions DROP COLUMN omp_reporter_asset;
                 ALTER TABLE sessions DROP COLUMN omp_launch_program;
                 ALTER TABLE working_copies DROP COLUMN root_birth_ns;
                 ALTER TABLE working_copies DROP COLUMN path_birth_ns;
                 UPDATE sessions SET archived = 1,
                     title = 'retained title', pane = '', outcome_state = 'exited',
                     exit_code = 0, annotation = 'archived by user',
                     captured_conversation = 'conversation-42', conversation_source = 'hook'
                 WHERE id = 'retained';
                 INSERT INTO working_copies (
                     id, canonical_root, canonical_path, repo_owner, repo_name,
                     original_basename, origin_session_id, allocation_state, created_at
                 ) VALUES (
                     'checkout', '/tmp', '/tmp/work', 'owner', 'repo', 'work',
                     'retained', 'allocated', 1
                 );
                 INSERT INTO working_copy_members (session_id, working_copy_id)
                 VALUES ('retained', 'checkout');
                 ALTER TABLE sessions ADD COLUMN captured_record TEXT;
                 ALTER TABLE sessions ADD COLUMN capture_ambiguous INTEGER NOT NULL DEFAULT 0;
                 ALTER TABLE sessions ADD COLUMN first_input_at INTEGER;
                 PRAGMA user_version = 18;",
            )
            .expect("restore the schema-18 archive column");
            let premise: (i64, i64, String, String) = conn
                .query_row(
                    "SELECT (SELECT user_version FROM pragma_user_version), archived, pane, outcome_state
                     FROM sessions WHERE id = 'retained'",
                    [],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
                )
                .expect("read schema-18 premise");
            assert_eq!(premise, (18, 1, String::new(), "exited".to_string()));
        }
        drop(store);

        let migrated = SessionStore::open(&dir.path().join("supervisor.db"), true)
            .await
            .expect("migrate schema 18");
        let row = migrated
            .session("retained")
            .await
            .expect("read retained row")
            .expect("session survives migration");
        assert_eq!(row.title, "retained title");
        assert_eq!(
            row.outcome,
            LastOutcome::Exited {
                exit_code: Some(0),
                annotation: Some("archived by user".to_string()),
            }
        );
        assert_eq!(
            row.terminal_address, "",
            "migration must preserve terminal absence"
        );
        assert_eq!(
            row.captured_conversation.as_deref(),
            Some("conversation-42")
        );
        assert_eq!(row.conversation_source.as_deref(), Some("hook"));
        assert_eq!(
            std::fs::read(&attachment).expect("read retained attachment"),
            b"retained attachment"
        );
        assert_eq!(
            migrated
                .member_working_copies_all("retained")
                .await
                .expect("read retained membership")
                .iter()
                .map(|working_copy| working_copy.id.as_str())
                .collect::<Vec<_>>(),
            vec!["checkout"]
        );
        let conn = migrated.conn.lock();
        let columns: Vec<String> = conn
            .prepare("PRAGMA table_info(sessions)")
            .expect("prepare schema read")
            .query_map([], |row| row.get(1))
            .expect("read schema")
            .collect::<Result<_, _>>()
            .expect("decode schema");
        assert!(!columns.iter().any(|column| column == "archived"));
        assert_eq!(
            conn.query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))
                .expect("read version"),
            SCHEMA_VERSION
        );
    }

    /// A database claiming a schema version this build does not
    /// understand must be refused outright rather than opened and
    /// silently misread — the honest failure mode for a version this
    /// build has no migration for (a downgrade, or a future version this
    /// build predates).
    ///
    /// Both a far-future version and version 3 — the very next one, the
    /// realistic downgrade case where an older binary meets a database a
    /// newer one already upgraded — are covered: now that `apply_schema`
    /// has a real migration ladder, the refusal is a fall-through at the
    /// END of that ladder rather than a lone `match` arm, and an
    /// off-by-one there would let exactly the adjacent version through.
    ///
    /// Earlier builds carry the same fall-through, which is what the
    /// terminal-host downgrade fences (schemas 32 and 33, [`TerminalKind`])
    /// rely on: a supervisor from before terminal hosts, or from before they
    /// could be turned on, refuses the database rather than reading host
    /// rows as tmux rows.
    #[farhelm_testtrace::test]
    async fn open_refuses_an_unrecognized_schema_version() {
        for version in [SCHEMA_VERSION + 1, 99] {
            let dir = tempfile::tempdir().expect("tempdir");
            let db_path = dir.path().join("supervisor.db");
            {
                let conn = Connection::open(&db_path).expect("create raw db");
                conn.pragma_update(None, "user_version", version).unwrap();
            }
            let err = SessionStore::open(&db_path, true)
                .await
                .expect_err("unrecognized schema version must be refused");
            assert!(
                format!("{err:#}").contains(&version.to_string()),
                "error must name the unrecognized version: {err:#}"
            );
        }
    }

    /// A fresh database has no identity until asked for one — pinning that
    /// `ensure_host_identity` is what actually mints it, not `open` or
    /// `apply_schema` on their own (a reader who only skimmed the schema
    /// migration could otherwise assume the column is populated the moment
    /// the table exists).
    #[farhelm_testtrace::test]
    async fn host_identity_is_null_until_ensure_host_identity_is_called() {
        let (_dir, store) = fresh_store().await;
        let conn = store.conn.clone();
        let stored: Option<Option<String>> = tokio::task::spawn_blocking(move || {
            conn.lock()
                .query_row(
                    "SELECT host_identity FROM supervisor_meta WHERE id = ?1",
                    rusqlite::params![META_ROW_ID],
                    |r| r.get(0),
                )
                .optional()
                .unwrap()
        })
        .await
        .unwrap();
        assert_eq!(
            stored.flatten(),
            None,
            "a database nobody has minted an identity for must report no row, or a NULL \
             column — never a value this test never asked for"
        );
    }

    /// Observe the actual mint statement at FULL, before the value can escape
    /// to a helm that remembers it independently. A final NORMAL assertion
    /// alone would also pass if minting had never raised durability at all.
    /// The repeat call must read the same value without another write.
    #[farhelm_testtrace::test]
    async fn host_identity_mint_is_full_sync_and_restores_normal() {
        let (_dir, store) = fresh_store().await;
        {
            let conn = store.conn.lock();
            let mode: String = conn
                .query_row("PRAGMA journal_mode", [], |row| row.get(0))
                .unwrap();
            assert_eq!(mode, "wal", "the fixture must exercise the WAL/NORMAL path");
            let sync: i64 = conn
                .query_row("PRAGMA synchronous", [], |row| row.get(0))
                .unwrap();
            assert_eq!(sync, 1);
            conn.execute_batch(
                "CREATE TEMP TABLE mint_sync_observations(value INTEGER NOT NULL);
                 CREATE TEMP TRIGGER observe_identity_mint BEFORE INSERT ON main.supervisor_meta
                 WHEN NEW.host_identity IS NOT NULL
                 BEGIN
                     INSERT INTO mint_sync_observations SELECT synchronous FROM pragma_synchronous;
                 END;",
            )
            .unwrap();
        }
        assert_eq!(store.read_host_identity().await.unwrap(), None);
        let minted = store.ensure_host_identity().await.unwrap();
        assert_eq!(store.ensure_host_identity().await.unwrap(), minted);
        let conn = store.conn.lock();
        let observed: Vec<i64> = conn
            .prepare("SELECT value FROM mint_sync_observations")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        assert_eq!(
            observed,
            vec![2],
            "exactly one production mint must run at FULL"
        );
        let sync: i64 = conn
            .query_row("PRAGMA synchronous", [], |row| row.get(0))
            .unwrap();
        assert_eq!(sync, 1, "ordinary writes must return to NORMAL");
    }

    /// A failed mint must not publish a candidate or leave the connection at
    /// FULL. The refusal trigger checks the setting inside the production
    /// statement before it deliberately fails, pinning both error behavior
    /// and the durability boundary without pretending to simulate power loss.
    #[farhelm_testtrace::test]
    async fn host_identity_failed_mint_restores_normal_without_publishing() {
        let (_dir, store) = fresh_store().await;
        assert_eq!(store.read_host_identity().await.unwrap(), None);
        {
            let conn = store.conn.lock();
            let sync: i64 = conn
                .query_row("PRAGMA synchronous", [], |row| row.get(0))
                .unwrap();
            assert_eq!(sync, 1, "the fixture must start at NORMAL");
            conn.execute_batch(
                "CREATE TEMP TRIGGER refuse_identity_mint BEFORE INSERT ON main.supervisor_meta
                 WHEN NEW.host_identity IS NOT NULL
                 BEGIN
                     SELECT CASE WHEN (SELECT synchronous FROM pragma_synchronous) != 2
                         THEN RAISE(ABORT, 'identity mint did not select FULL') END;
                     SELECT RAISE(ABORT, 'scripted identity mint refusal');
                 END;",
            )
            .unwrap();
        }
        let error = store
            .ensure_host_identity()
            .await
            .expect_err("the mint must be refused");
        assert!(
            format!("{error:#}").contains("scripted identity mint refusal"),
            "{error:#}"
        );
        assert_eq!(store.read_host_identity().await.unwrap(), None);
        let conn = store.conn.lock();
        let sync: i64 = conn
            .query_row("PRAGMA synchronous", [], |row| row.get(0))
            .unwrap();
        assert_eq!(sync, 1, "a failed write must also restore NORMAL");
    }

    /// Failing to select FULL must stop minting before there is an identity
    /// for another database to depend on. The authorizer refuses that actual
    /// pragma, rather than faking a later SQL failure or relying on timing.
    #[farhelm_testtrace::test]
    async fn host_identity_refuses_mint_when_full_sync_is_unavailable() {
        use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
        let (_dir, store) = fresh_store().await;
        assert_eq!(store.read_host_identity().await.unwrap(), None);
        {
            let conn = store.conn.lock();
            let sync: i64 = conn
                .query_row("PRAGMA synchronous", [], |row| row.get(0))
                .unwrap();
            assert_eq!(sync, 1);
            conn.authorizer(Some(|ctx: AuthContext<'_>| match ctx.action {
                AuthAction::Pragma {
                    pragma_name: "synchronous",
                    pragma_value: Some(_),
                } => Authorization::Deny,
                _ => Authorization::Allow,
            }))
            .unwrap();
        }
        let error = store
            .ensure_host_identity()
            .await
            .expect_err("FULL selection must fail closed");
        assert!(
            format!("{error:#}").contains("selecting sqlite synchronous mode"),
            "{error:#}"
        );
        let conn = store.conn.lock();
        conn.authorizer(None::<fn(AuthContext<'_>) -> Authorization>)
            .unwrap();
        let stored: Option<String> = conn
            .query_row(
                "SELECT host_identity FROM supervisor_meta WHERE id = ?1",
                rusqlite::params![META_ROW_ID],
                |row| row.get(0),
            )
            .optional()
            .unwrap()
            .flatten();
        assert_eq!(stored, None);
        let sync: i64 = conn
            .query_row("PRAGMA synchronous", [], |row| row.get(0))
            .unwrap();
        assert_eq!(sync, 1);
    }

    /// R-VDHBP's core promise for this identity: minted once, and stable
    /// for the life of the install — pinned across a full close-and-reopen
    /// of the database file, `ensure_host_identity`'s durable-persistence
    /// path. (An EARLIER version of this test also repeated the call
    /// against the same still-open store before reopening; dropped as
    /// redundant — that repeat exercises the identical read-then-
    /// conditional-write query this reopened call already runs, just
    /// without the intervening file close, so it added no coverage this
    /// reopen check does not already provide. In-process concurrent
    /// minting is `concurrent_first_mint_converges_on_one_identity`'s job,
    /// below — a genuine second code path, unlike a second sequential
    /// call.)
    #[farhelm_testtrace::test]
    async fn host_identity_is_minted_once_and_stable_across_reopen() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db_path = dir.path().join("supervisor.db");

        let store = SessionStore::open(&db_path, true).await.expect("open");
        let first = store
            .ensure_host_identity()
            .await
            .expect("mint on first read");
        uuid::Uuid::parse_str(&first).expect("minted identity must be a real UUID");
        drop(store);

        let reopened = SessionStore::open(&db_path, true).await.expect("reopen");
        let after_reopen = reopened
            .ensure_host_identity()
            .await
            .expect("read the durable identity back");
        assert_eq!(
            first, after_reopen,
            "the identity must survive a full close and reopen of the database file — the \
             boot_id-migration precedent this column follows persists exactly the same way"
        );
    }

    /// The race the sequential tests above cannot reach: TWO independent
    /// `SessionStore`s (separate `rusqlite::Connection`s, so a genuine
    /// second real writer — not one connection called twice) opened
    /// against the SAME fresh database, both calling `ensure_host_identity`
    /// for the first time. An unconditional upsert (dropping the `WHERE
    /// host_identity IS NULL` guard `ensure_host_identity`'s own docs
    /// describe) would let each racer's INSERT blindly clobber whatever
    /// the other had just written, with no guarantee either racer's own
    /// return value still matches what ends up durably persisted.
    ///
    /// Deterministic despite racing: this does NOT depend on which
    /// `spawn_blocking` task actually reaches SQLite first (there is no
    /// barrier forcing that, and none is needed) — the invariant under
    /// test is that BOTH racers converge on ONE identity and the durable
    /// row agrees, and the conditional `WHERE` guard plus the trailing
    /// re-`SELECT` (`ensure_host_identity`'s own docs) make that hold
    /// under EVERY possible interleaving, not just one particular
    /// ordering. That is what makes this safe to run un-seeded rather than
    /// needing a timing-dependent construction — nothing here would ever
    /// become flaky from scheduling variance.
    #[farhelm_testtrace::test]
    async fn concurrent_first_mint_converges_on_one_identity() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db_path = dir.path().join("supervisor.db");
        let store_a = SessionStore::open(&db_path, true).await.expect("open a");
        let store_b = SessionStore::open(&db_path, true).await.expect("open b");

        let (id_a, id_b) = tokio::join!(
            store_a.ensure_host_identity(),
            store_b.ensure_host_identity()
        );
        let id_a = id_a.expect("racer a mints or reads back the winner");
        let id_b = id_b.expect("racer b mints or reads back the winner");
        assert_eq!(
            id_a, id_b,
            "two racing first-mint calls must converge on ONE identity, never two different ones"
        );
        uuid::Uuid::parse_str(&id_a).expect("the converged identity must be a real UUID");

        let persisted = store_a
            .read_host_identity()
            .await
            .expect("reading back the persisted identity")
            .expect("a row must exist once either racer's write has landed");
        assert_eq!(
            persisted, id_a,
            "the durable row must hold the SAME identity both racers converged on, \
             not a value only one of them ever returned"
        );
    }

    /// The other half of R-VDHBP's reinstall semantics: wiping the state
    /// directory must NOT be distinguishable from "reuse the old
    /// identity" — a fresh database mints its own, independent of what a
    /// prior install at the SAME path ever minted.
    ///
    /// The wipe reuses one path rather than comparing two independently
    /// `tempfile::tempdir()`-ed stores: two different paths would pass
    /// this assertion even if minting secretly derived identity from the
    /// state dir path (a bug this test exists to rule out), since
    /// different paths trivially mint different identities either way.
    /// Deleting and recreating the SAME directory is what actually
    /// exercises "wipe", forcing the durable row itself — not anything
    /// path-keyed — to be the only source of truth for whether minting
    /// already happened (`ensure_host_identity`'s own docs).
    #[farhelm_testtrace::test]
    async fn a_wiped_state_dir_mints_a_different_host_identity() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().to_path_buf();
        let db_path = path.join("supervisor.db");

        let store_a = SessionStore::open(&db_path, true).await.expect("open a");
        let id_a = store_a.ensure_host_identity().await.expect("mint a");
        drop(store_a);

        std::fs::remove_dir_all(&path).expect("wipe the state dir");
        std::fs::create_dir(&path).expect("recreate the state dir at the same path");

        let store_b = SessionStore::open(&db_path, true).await.expect("open b");
        let id_b = store_b.ensure_host_identity().await.expect("mint b");

        assert_ne!(
            id_a, id_b,
            "a real wipe-and-reinstall at the SAME path must mint a fresh identity, \
             never resurrect the one the wiped database held"
        );
    }

    /// The confidentiality repair this module performs on top of the
    /// state directory's own 0700 boundary: even a file that starts out
    /// world-writable ends up owner-only after `open`.
    ///
    /// Relying on the test runner's ambient umask here would let this
    /// pass vacuously on any runner whose umask already narrows new files
    /// to 0600 on its own, without ever exercising `open`'s own
    /// `set_permissions` repair. Planting the file at 0o666 BEFORE
    /// calling `open` (rather than mutating the process umask, which
    /// this project's tests must not do) is what forces the repair path
    /// to actually run for the assertion below to mean anything.
    #[farhelm_testtrace::test]
    async fn open_restricts_the_database_files_mode() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().expect("tempdir");
        let db_path = dir.path().join("supervisor.db");
        std::fs::write(&db_path, b"").expect("plant a fresh file");
        std::fs::set_permissions(&db_path, std::fs::Permissions::from_mode(0o666))
            .expect("widen the planted file's mode");

        let _store = SessionStore::open(&db_path, true).await.expect("open");
        let mode = std::fs::metadata(&db_path).unwrap().permissions().mode() & 0o777;
        assert_eq!(
            mode, 0o600,
            "database file must be repaired to owner-only, got {mode:o}"
        );
    }

    /// A deleted row must actually be gone on reload, and deleting an id
    /// that was never inserted (or was already deleted) must succeed
    /// rather than error — the idempotence `delete_session`'s docs promise.
    #[farhelm_testtrace::test]
    async fn delete_session_removes_the_row_and_tolerates_a_missing_one() {
        let (_dir, store) = fresh_store().await;
        insert_running(&store, "s1").await;

        store.delete_session("s1", None).await.expect("delete");
        assert!(
            store.load_all().await.expect("load").is_empty(),
            "deleted row must not survive a reload"
        );

        // Deleting again (an already-deleted row is, by now, exactly the
        // same "no matching row" case as an id that never existed at
        // all — one call suffices for both) must not error.
        store
            .delete_session("s1", None)
            .await
            .expect("deleting an already-deleted row must be idempotent");
    }

    /// Spec (R-X3CFR, R-7WX44): a
    /// session keeps its 10 most recent notifications, each numbered above the
    /// ones it already has; one launch records at most one of each kind,
    /// and that holds across a close and reopen of the database; a record for
    /// a launch the session has moved past, or for a session that does not
    /// exist, is refused; and deleting the session deletes them.
    ///
    /// Why: the cap and the once-per-launch key are the only things standing
    /// between one stuck session and a list full of copies, the sequence is
    /// what the helm's read and cleared marks count by (a reused number would
    /// resurrect a cleared notification), and the delete trigger is what
    /// keeps the store's several delete paths from each having to remember.
    #[farhelm_testtrace::test]
    async fn session_notifications_cap_once_per_launch_and_follow_the_session() {
        let (dir, store) = fresh_store().await;
        insert_running(&store, "s1").await;
        let generation = store
            .session("s1")
            .await
            .expect("read")
            .expect("row")
            .generation;

        assert!(
            store
                .record_session_notification("s1", generation, "hook_silent", "first", 100, false)
                .await
                .expect("record")
        );
        assert!(
            !store
                .record_session_notification("s1", generation, "hook_silent", "again", 101, false)
                .await
                .expect("record a duplicate"),
            "one launch records one notification of a kind"
        );
        assert!(
            !store
                .record_session_notification(
                    "s1",
                    generation + 1,
                    "hook_not_added",
                    "x",
                    102,
                    false
                )
                .await
                .expect("record for another launch"),
            "a launch the row does not carry records nothing"
        );
        assert!(
            !store
                .record_session_notification("missing", 0, "hook_silent", "x", 103, false)
                .await
                .expect("record for a missing session"),
            "a session that does not exist records nothing"
        );
        // `unless_captured` refuses a row that already holds an identity: the
        // silent-hook notification must be true when written.
        insert_running(&store, "captured").await;
        let captured_generation = store
            .session("captured")
            .await
            .expect("read")
            .expect("row")
            .generation;
        store
            .conn
            .call("seed a captured identity", |conn| {
                conn.execute(
                    "UPDATE sessions SET captured_conversation = ?1 WHERE id = 'captured'",
                    ["conversation-1"],
                )?;
                Ok(())
            })
            .await
            .expect("seed a captured identity");
        assert!(
            !store
                .record_session_notification(
                    "captured",
                    captured_generation,
                    "hook_silent",
                    "x",
                    105,
                    true
                )
                .await
                .expect("record against a captured row"),
            "a captured row refuses an unless-captured notification"
        );

        // Reopen: the once-per-launch key is durable.
        drop(store);
        let store = SessionStore::open(&dir.path().join("supervisor.db"), true)
            .await
            .expect("reopen");
        assert!(
            !store
                .record_session_notification("s1", generation, "hook_silent", "after", 104, false)
                .await
                .expect("record after reopen"),
            "a supervisor restart does not repeat a notification already recorded"
        );

        // Fill past the cap with distinct kinds, which the key allows.
        for n in 0..12 {
            store
                .record_session_notification(
                    "s1",
                    generation,
                    &format!("kind_{n}"),
                    &format!("n{n}"),
                    200 + n,
                    false,
                )
                .await
                .expect("record");
        }
        let listed = store.session_notifications("s1").await.expect("list");
        assert_eq!(listed.len(), farhelm_proto::SESSION_NOTIFICATION_CAP);
        let seqs: Vec<u64> = listed.iter().map(|n| n.seq).collect();
        assert_eq!(
            seqs,
            (4..=13).rev().collect::<Vec<u64>>(),
            "newest first, oldest dropped"
        );
        assert_eq!(listed[0].text, "n11");
        assert_eq!(listed[0].at, 211);

        // A Restart moves the session on: a warning still in flight from the
        // earlier launch neither adds a notification nor refreshes one of its
        // own that is still listed. Those are two statements, so both are tried.
        claimed(
            store
                .begin_relaunch("s1", uncaptured_basis(), false)
                .await
                .expect("begin relaunch"),
        );
        assert!(
            !store
                .record_session_notification("s1", generation, "late_kind", "late", 300, false)
                .await
                .expect("record a new kind for the earlier launch"),
            "an earlier launch adds no notification"
        );
        assert!(
            !store
                .record_notification_with_admission(
                    "s1",
                    generation,
                    "kind_11",
                    "late",
                    301,
                    NotificationAdmission::PodmanStopFailed(vec!["a".repeat(64)]),
                )
                .await
                .expect("refresh a listed kind for the earlier launch"),
            "an earlier launch refreshes no notification"
        );
        assert_eq!(
            store.session_notifications("s1").await.expect("list"),
            listed,
            "the earlier launch's warnings change nothing"
        );

        store.delete_session("s1", None).await.expect("delete");
        insert_running(&store, "s1").await;
        assert!(
            store
                .session_notifications("s1")
                .await
                .expect("list")
                .is_empty(),
            "deleting a session deletes its notifications"
        );
    }

    /// An upgrade cannot reliably recover the IDs a warning was about
    /// from its prose. Keep the original warning, without a copy target.
    #[farhelm_testtrace::test]
    async fn schema_46_keeps_older_notifications_text_only() {
        let (dir, store) = fresh_store().await;
        insert_running(&store, "s1").await;
        assert!(
            store
                .record_session_notification(
                    "s1",
                    0,
                    "conversation_dropped",
                    "Lost abc-123",
                    100,
                    false
                )
                .await
                .unwrap()
        );
        let before = store.session_notifications("s1").await.unwrap();
        assert_eq!(before[0].text, "Lost abc-123");
        drop(store);
        let path = dir.path().join("supervisor.db");
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(
                "ALTER TABLE session_notifications DROP COLUMN dropped_conversation_id;
                 ALTER TABLE session_notifications DROP COLUMN podman_container_ids;
                 PRAGMA user_version = 45;",
            )
            .unwrap();
            assert!(
                conn.prepare("SELECT dropped_conversation_id FROM session_notifications")
                    .is_err()
            );
            assert!(
                conn.prepare("SELECT podman_container_ids FROM session_notifications")
                    .is_err()
            );
        }
        let migrated = SessionStore::open(&path, true).await.unwrap();
        let rows = migrated.session_notifications("s1").await.unwrap();
        assert_eq!(rows, before);
        assert_eq!(rows[0].dropped_conversation_id, None);
        assert!(rows[0].podman_container_ids.is_empty());
    }

    /// A second cleanup must not leave Copy pointing at the first set
    /// of containers. The replacement and the conversation ID both
    /// survive a restart, with only the changed warning ringing again.
    #[farhelm_testtrace::test]
    async fn notification_ids_follow_the_warning_across_refresh_and_reopen() {
        let (dir, store) = fresh_store().await;
        insert_running(&store, "s1").await;
        assert!(
            store
                .record_notification_with_admission(
                    "s1",
                    0,
                    "conversation_dropped",
                    "Lost abc-123",
                    100,
                    NotificationAdmission::ConversationDropped("abc-123".into())
                )
                .await
                .unwrap()
        );
        let a = "a".repeat(64);
        let b = "b".repeat(64);
        for (ids, changed) in [
            (vec![a.clone()], true),
            (vec![a.clone()], false),
            (vec![b.clone(), a.clone()], true),
        ] {
            let text = format!("Failed to stop {}", ids.join(", "));
            assert_eq!(
                store
                    .record_notification_with_admission(
                        "s1",
                        0,
                        "podman_stop_failed",
                        &text,
                        101,
                        NotificationAdmission::PodmanStopFailed(ids.clone())
                    )
                    .await
                    .unwrap(),
                changed
            );
            let rows = store.session_notifications("s1").await.unwrap();
            assert_eq!(rows[0].text, text);
            assert_eq!(rows[0].podman_container_ids, ids);
        }
        drop(store);
        let reopened = SessionStore::open(&dir.path().join("supervisor.db"), true)
            .await
            .unwrap();
        let rows = reopened.session_notifications("s1").await.unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].seq, 3);
        assert_eq!(rows[0].text, format!("Failed to stop {b}, {a}"));
        assert_eq!(rows[0].podman_container_ids, [b, a]);
        assert_eq!(rows[0].dropped_conversation_id, None);
        assert_eq!(rows[1].seq, 1);
        assert_eq!(rows[1].dropped_conversation_id.as_deref(), Some("abc-123"));
        assert!(rows[1].podman_container_ids.is_empty());
    }

    /// Resolution must preserve old warnings across schema 27 -> 28 and a
    /// second open. Adding a nullable field must not fabricate resolutions,
    /// change ordering, or drop the launch/kind uniqueness constraint.
    #[farhelm_testtrace::test]
    async fn notification_resolution_migration_preserves_unresolved_history() {
        let (dir, store) = fresh_store().await;
        insert_running(&store, "s1").await;
        assert!(
            store
                .record_session_notification("s1", 0, "resume_withdrawn", "old warning", 100, false)
                .await
                .unwrap()
        );
        drop(store);
        let path = dir.path().join("supervisor.db");
        {
            let conn = Connection::open(&path).unwrap();
            restore_pre_v34_terminal_columns(&conn);
            conn.execute_batch("ALTER TABLE sessions DROP COLUMN terminal_kind; ALTER TABLE sessions DROP COLUMN codex_report_pin; ALTER TABLE sessions DROP COLUMN launch_boot_ended; ALTER TABLE sessions DROP COLUMN launch_hooked; ALTER TABLE session_notifications DROP COLUMN resolved_at; PRAGMA user_version = 27;").unwrap();
            assert!(
                conn.prepare("SELECT resolved_at FROM session_notifications")
                    .is_err(),
                "fixture must actually lack the new column"
            );
        }
        let migrated = SessionStore::open(&path, true).await.unwrap();
        let original = migrated.session_notifications("s1").await.unwrap();
        assert_eq!(original.len(), 1);
        assert_eq!(
            (
                original[0].seq,
                original[0].at,
                original[0].text.as_str(),
                original[0].resolved
            ),
            (1, 100, "old warning", false)
        );
        assert!(
            !migrated
                .record_session_notification("s1", 0, "resume_withdrawn", "duplicate", 101, false)
                .await
                .unwrap()
        );
        drop(migrated);
        let reopened = SessionStore::open(&path, true).await.unwrap();
        assert_eq!(
            reopened.session_notifications("s1").await.unwrap(),
            original
        );
        assert_eq!(
            reopened
                .conn
                .lock()
                .query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))
                .unwrap(),
            SCHEMA_VERSION
        );
    }

    /// A returned Resume offer resolves only the current launch's eligible
    /// warnings. A later withdrawal must beat a stale resolve, and recurring
    /// warnings reopen the same row above every prior read/cleared mark.
    #[farhelm_testtrace::test]
    async fn notification_resolution_guards_recurrence_without_trimming_history() {
        let (_dir, store) = fresh_store().await;
        insert_running(&store, "s1").await;
        assert!(
            store
                .record_session_notification("s1", 0, "resume_withdrawn", "older launch", 90, false)
                .await
                .unwrap()
        );
        store.conn.call("advance fixture launch", |conn| {
            conn.execute("UPDATE sessions SET generation = 1, captured_conversation = 'ready' WHERE id = 's1'", [])?;
            Ok(())
        }).await.unwrap();
        assert!(
            store
                .record_session_notification(
                    "s1",
                    1,
                    "resume_withdrawn",
                    "current warning",
                    100,
                    false
                )
                .await
                .unwrap()
        );
        for n in 0..8 {
            assert!(
                store
                    .record_session_notification(
                        "s1",
                        1,
                        &format!("other_{n}"),
                        "unchanged",
                        101 + n,
                        false
                    )
                    .await
                    .unwrap()
            );
        }
        let before = store.session_notifications("s1").await.unwrap();
        assert_eq!(before.len(), farhelm_proto::SESSION_NOTIFICATION_CAP);
        let kinds = ["hook_silent", "resume_withdrawn"];
        assert!(
            !store
                .resolve_session_notifications_if_current("s1", 1, "stale", &kinds)
                .await
                .unwrap()
        );
        assert!(
            !store
                .resolve_session_notifications_if_current("s1", 0, "ready", &kinds)
                .await
                .unwrap()
        );
        assert_eq!(store.session_notifications("s1").await.unwrap(), before);
        assert!(
            store
                .resolve_session_notifications_if_current("s1", 1, "ready", &kinds)
                .await
                .unwrap()
        );
        let resolved = store.session_notifications("s1").await.unwrap();
        assert_eq!(
            resolved
                .iter()
                .filter(|n| n.resolved)
                .map(|n| n.seq)
                .collect::<Vec<_>>(),
            vec![2]
        );
        assert!(
            !store
                .resolve_session_notifications_if_current("s1", 1, "ready", &kinds)
                .await
                .unwrap()
        );
        store
            .conn
            .call("withdraw fixture conversation", |conn| {
                conn.execute(
                    "UPDATE sessions SET captured_conversation = 'withdrawn' WHERE id = 's1'",
                    [],
                )?;
                Ok(())
            })
            .await
            .unwrap();
        assert!(
            store
                .record_session_notification("s1", 1, "resume_withdrawn", "came back", 200, false)
                .await
                .unwrap()
        );
        assert!(
            !store
                .resolve_session_notifications_if_current("s1", 1, "ready", &kinds)
                .await
                .unwrap(),
            "earlier Resume cannot resolve the newer withdrawal"
        );
        let reopened = store.session_notifications("s1").await.unwrap();
        assert_eq!(
            reopened.len(),
            before.len(),
            "reopening adds no row and trims nothing"
        );
        assert_eq!(
            (
                reopened[0].seq,
                reopened[0].at,
                reopened[0].text.as_str(),
                reopened[0].resolved
            ),
            (11, 200, "came back", false)
        );
        assert_eq!(
            &reopened[1..],
            before
                .iter()
                .filter(|n| n.seq != 2)
                .cloned()
                .collect::<Vec<_>>()
                .as_slice()
        );
        assert!(
            !store
                .record_session_notification("s1", 1, "resume_withdrawn", "duplicate", 201, false)
                .await
                .unwrap()
        );
        let count: i64 = store.conn.lock().query_row("SELECT COUNT(*) FROM session_notifications WHERE session_id = 's1' AND generation = 1 AND kind = 'resume_withdrawn'", [], |row| row.get(0)).unwrap();
        assert_eq!(count, 1, "recurrence keeps the unique launch/kind row");
    }

    /// `created_at` (PLAN_M6.md item 1: load-bearing as of this PR, no
    /// longer the write-only column `StoredSession`'s docs used to
    /// describe) is written VERBATIM from what the caller put on the row,
    /// never re-derived from SQLite's own clock. A fixed sentinel — not
    /// `now_unix()`, unlike every other fixture in this module — is what
    /// proves that: bracketing the insert with `before`/`after` reads of
    /// the wall clock (as an earlier version of this test did) can only
    /// ever show the store's OWN minting agrees with itself, since both
    /// the fixture and the column would be reading the same clock at
    /// roughly the same instant either way. Pinning a value nowhere near
    /// "now" and asserting it comes back unchanged is the only way to
    /// rule out the store silently substituting its own `now_unix()` for
    /// whatever the caller passed. Two read paths are checked against the
    /// sentinel: the raw SQLite column, and a fresh `load_all()` of the
    /// same row — the latter catches a future `read_session_columns`
    /// index drift (see [`SESSION_COLUMNS`]'s own docs on why that would
    /// otherwise fail silently) that the raw-column check alone could not.
    #[farhelm_testtrace::test]
    async fn insert_session_persists_created_at_verbatim() {
        let (_dir, store) = fresh_store().await;

        // Deliberately far from "now": a value this test's own clock
        // could never produce by accident is what makes a passing
        // assertion mean the store passed the caller's value through
        // unchanged, not merely that two clock reads landed close together.
        const SENTINEL_CREATED_AT: i64 = 1_000_000_000;
        store
            .insert_session(
                StoredSession {
                    persistent_hook_setup: Default::default(),
                    setup_persistent_hooks_on_create: false,
                    conversation_source: None,
                    capture_ownership_version: 0,
                    omp_reporter_asset: None,
                    omp_launch_program: None,
                    launch_hooked: false,
                    tracking_skip: None,
                    handoff_marker_expected: false,
                    launch_boot_ended: false,
                    failed_before_host: false,
                    id: "s1".to_string(),
                    title: "s1".to_string(),
                    created_at: SENTINEL_CREATED_AT,
                    last_activity_at: SENTINEL_CREATED_AT,
                    last_work_started_at: 0,
                    creation_seq: 0,
                    cwd: "/tmp/work".to_string(),
                    launch: farhelm_proto::SessionLaunch::Legacy {
                        invocation: "agent".to_string(),
                        agent_kind: farhelm_proto::AgentKind::Generic,
                        resume_template: None,
                    },
                    terminal_address: "%0".to_string(),
                    terminal_kind: TerminalKind::Host,
                    outcome: LastOutcome::Running,
                    canonical_cwd: None,
                    captured_conversation: None,
                    agent_instance: None,
                    generation: 0,
                    launch_scoped: false,
                },
                None,
            )
            .await
            .expect("insert");

        let conn = store.conn.clone();
        let created_at: i64 = tokio::task::spawn_blocking(move || {
            conn.lock().query_row(
                "SELECT created_at FROM sessions WHERE id = ?1",
                ["s1"],
                |r| r.get(0),
            )
        })
        .await
        .unwrap()
        .unwrap();
        assert_eq!(
            created_at, SENTINEL_CREATED_AT,
            "the raw column must carry the caller's value verbatim, not a re-minted one"
        );

        let rows = store.load_all().await.expect("load");
        assert_eq!(
            rows[0].created_at, SENTINEL_CREATED_AT,
            "StoredSession::created_at must agree with the raw column it was read from"
        );
    }

    // -----------------------------------------------------------------
    // PLAN_M3.md item 6: create reservations.
    // -----------------------------------------------------------------

    /// A legacy launch (a session from before launch kinds) with exactly
    /// these stored fields: what these store tests used before launch kinds
    /// gave rows one launch value, and still the shape whose load-time
    /// checks they exercise.
    fn legacy_launch(
        invocation: &str,
        agent_kind: farhelm_proto::AgentKind,
        resume_template: Option<Vec<String>>,
    ) -> farhelm_proto::SessionLaunch {
        farhelm_proto::SessionLaunch::Legacy {
            invocation: invocation.to_string(),
            agent_kind,
            resume_template,
        }
    }

    /// A launching row in the shape `create_session` commits one, with a
    /// legacy launch so the load-time checks these tests exercise apply.
    fn launching_row(id: &str) -> StoredSession {
        StoredSession {
            persistent_hook_setup: Default::default(),
            setup_persistent_hooks_on_create: false,
            conversation_source: None,
            capture_ownership_version: 0,
            omp_reporter_asset: None,
            omp_launch_program: None,
            launch_hooked: false,
            tracking_skip: None,
            handoff_marker_expected: false,
            launch_boot_ended: false,
            failed_before_host: false,
            canonical_cwd: None,
            id: id.to_string(),
            title: id.to_string(),
            created_at: now_unix(),
            last_activity_at: now_unix(),
            last_work_started_at: 0,
            creation_seq: 0,
            cwd: "/tmp/work".to_string(),
            launch: legacy_launch("agent", farhelm_proto::AgentKind::Generic, None),
            terminal_address: String::new(),
            terminal_kind: TerminalKind::Host,
            outcome: LastOutcome::Launching,
            captured_conversation: None,
            agent_instance: None,
            generation: 0,
            launch_scoped: false,
        }
    }

    /// Recognized legacy kinds round-trip through the supervisor's strict
    /// column vocabulary, while a hand-edited unknown spelling fails decode.
    ///
    /// The store is the first trust boundary an older binary's rows reach.
    /// Silently coercing a kind here would misdirect conversation reports and
    /// resume offers even though the durable row still claims another vendor.
    #[farhelm_testtrace::test]
    async fn new_agent_kinds_round_trip_and_unknown_spellings_fail_decode() {
        // The protocol knows both kinds. Only terminal Claude could
        // have written a row in the old column format.
        assert_eq!(
            agent_kind_from_column("claude").unwrap(),
            farhelm_proto::AgentKind::Claude
        );
        assert!(
            agent_kind_from_column(agent_kind_column(farhelm_proto::AgentKind::ClaudeDirect))
                .is_err()
        );
        assert_eq!(agent_kind_column(farhelm_proto::AgentKind::Muse), "muse");
        assert_eq!(
            agent_kind_from_column("muse").unwrap(),
            farhelm_proto::AgentKind::Muse
        );
        let (_dir, store) = fresh_store().await;
        let mut row = launching_row("s-omp");
        // An OMP row must carry the placeholder-bearing template a real
        // create resolves; the decoder refuses an integrated kind whose
        // stored template could never be filled.
        row.launch = legacy_launch(
            "agent",
            farhelm_proto::AgentKind::Omp,
            Some(vec![
                "omp".to_string(),
                "--resume".to_string(),
                crate::agent_kind::CONVERSATION_PLACEHOLDER.to_string(),
            ]),
        );
        let claimed = store.insert_session(row, None).await.expect("insert");
        assert!(matches!(claimed, Claimed::Ours { .. }));
        let loaded = store
            .session("s-omp")
            .await
            .expect("read")
            .expect("present");
        assert_eq!(loaded.agent_kind(), farhelm_proto::AgentKind::Omp);

        let mut grok = launching_row("s-grok");
        grok.launch = legacy_launch(
            "agent",
            farhelm_proto::AgentKind::Grok,
            Some(vec![
                "grok".to_string(),
                "--no-leader".to_string(),
                "--resume".to_string(),
                crate::agent_kind::CONVERSATION_PLACEHOLDER.to_string(),
            ]),
        );
        let claimed = store
            .insert_session(grok, None)
            .await
            .expect("insert Grok row");
        assert!(matches!(claimed, Claimed::Ours { .. }));
        let loaded = store
            .session("s-grok")
            .await
            .expect("read Grok row")
            .expect("Grok row present");
        assert_eq!(loaded.agent_kind(), farhelm_proto::AgentKind::Grok);
        assert_eq!(
            loaded.resume_template(),
            Some(vec![
                "grok".to_string(),
                "--no-leader".to_string(),
                "--resume".to_string(),
                crate::agent_kind::CONVERSATION_PLACEHOLDER.to_string(),
            ])
        );

        {
            let conn = store.conn.lock();
            conn.execute(
                "UPDATE sessions SET session_launch = \
                 '{\"kind\":\"legacy\",\"invocation\":\"agent\",\"agent_kind\":\"ompish\",\"resume_template\":null}' \
                 WHERE id = 's-omp'",
                [],
            )
            .expect("hand-edit the stored kind");
        }
        let error = store
            .session("s-omp")
            .await
            .expect_err("an unknown kind must fail the decode");
        let rendered = format!("{error:#}");
        assert!(
            rendered.contains("unreadable launch") && rendered.contains("ompish"),
            "{rendered}"
        );
    }

    /// Writable open adopts session lifetime without discarding recovery evidence.
    ///
    /// Legacy successful tombstones disappear, live claims become bounded, and
    /// refusals keep their original request and answer until the one-day cutoff.
    /// An observer without migration authority must leave all of these rows
    /// alone. The schema must remain identical so this one-way data cleanup
    /// does not prevent an older supervisor from opening the database.
    #[farhelm_testtrace::test]
    async fn opening_the_store_adopts_session_lifetime_without_changing_the_schema() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("supervisor.db");
        let store = SessionStore::open(&path, true).await.unwrap();
        let keys = [
            "live-pending",
            "live-created",
            "live-failed",
            "gone-raw",
            "gone-digest",
            "old-refusal",
            "recent-refusal",
            "identity-refusal",
            "pending-orphan",
            "bounded-pending-orphan",
        ];
        for key in keys {
            insert_reserved(&store, key, key, "{\"invocation\":\"request text\"}").await;
        }
        let refused = "{\"kind\":\"github_checkout_refused_v1\",\"client_identity\":\"who\"}";
        let now = now_unix();
        let schema_before = {
            let conn = store.conn.lock();
            conn.execute(
                "UPDATE create_reservations SET state = 'created' \
                 WHERE intent_key IN ('live-created', 'gone-raw', 'gone-digest')",
                [],
            )
            .unwrap();
            conn.execute(
                "UPDATE create_reservations SET state = 'failed', error_kind = 'invalid_request', \
                 error_detail = 'original refusal detail' \
                 WHERE intent_key IN ('live-failed', 'old-refusal', 'recent-refusal', 'identity-refusal')",
                [],
            ).unwrap();
            conn.execute(
                "UPDATE create_reservations SET fingerprint = ?1 WHERE intent_key = 'identity-refusal'",
                [refused],
            ).unwrap();
            conn.execute(
                "UPDATE create_reservations SET fingerprint = ?1 WHERE intent_key = 'gone-digest'",
                [format!("sha256:{}", "0".repeat(64))],
            )
            .unwrap();
            conn.execute(
                "UPDATE create_reservations SET created_at = ?1 WHERE intent_key IN ('live-failed', 'old-refusal')",
                [now - 2 * 24 * 60 * 60],
            ).unwrap();
            conn.execute(
                "UPDATE create_reservations SET dedup_scope = 'session_lifetime' \
                 WHERE intent_key = 'bounded-pending-orphan'",
                [],
            )
            .unwrap();
            conn.execute("DELETE FROM sessions WHERE id NOT LIKE 'live-%'", [])
                .unwrap();
            assert_eq!(
                conn.query_row("SELECT COUNT(*) FROM create_reservations", [], |row| row
                    .get::<_, i64>(0))
                    .unwrap(),
                10
            );
            assert_eq!(
                conn.query_row("SELECT COUNT(*) FROM sessions", [], |row| row
                    .get::<_, i64>(0))
                    .unwrap(),
                3
            );
            let version = conn
                .query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))
                .unwrap();
            // The report compares retention's application schema across
            // opens. The fixture has yet to run owning-open ANALYZE.
            let schema = conn
                .prepare(
                    "SELECT type, name, sql FROM sqlite_schema \
                     WHERE name NOT GLOB 'sqlite_stat[0-9]*' ORDER BY type, name",
                )
                .unwrap()
                .query_map([], |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, Option<String>>(2)?,
                    ))
                })
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap();
            (version, schema)
        };
        let mut original = Vec::new();
        for key in keys {
            original.push(reservation_of(&store, key).await);
        }
        drop(store);

        let observer = SessionStore::open(&path, false).await.unwrap();
        for reservation in &original {
            assert_eq!(
                reservation_of(&observer, &reservation.intent_key).await,
                *reservation
            );
        }
        drop(observer);

        let store = SessionStore::open(&path, true).await.unwrap();
        for key in ["gone-raw", "gone-digest", "old-refusal"] {
            assert_eq!(store.reservation(key).await.unwrap(), None, "{key}");
        }
        for mut expected in original.into_iter().filter(|row| {
            !matches!(
                row.intent_key.as_str(),
                "gone-raw" | "gone-digest" | "old-refusal"
            )
        }) {
            if expected.intent_key != "pending-orphan" {
                expected.dedup_scope = DedupScope::SessionLifetime;
            }
            assert_eq!(reservation_of(&store, &expected.intent_key).await, expected);
        }
        assert_eq!(
            store.pending_reservations().await.unwrap().len(),
            3,
            "both orphaned pending claims remain recovery work"
        );
        let conn = store.conn.lock();
        let schema_after = (
            conn.query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))
                .unwrap(),
            conn.prepare(
                "SELECT type, name, sql FROM sqlite_schema \
                 WHERE name NOT GLOB 'sqlite_stat[0-9]*' ORDER BY type, name",
            )
            .unwrap()
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                ))
            })
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap(),
        );
        assert_eq!(
            schema_before, schema_after,
            "retention is a data cleanup, not a schema migration"
        );
    }

    /// Seed a legacy permanent claim for codec and recovery tests.
    ///
    /// New production claims use session lifetime. Keeping the old spelling
    /// here exercises databases written before that policy changed; tests of
    /// the new policy choose their scope explicitly below.
    async fn insert_reserved(store: &SessionStore, id: &str, key: &str, fingerprint: &str) {
        insert_reserved_with_scope(store, id, key, fingerprint, DedupScope::Permanent).await;
    }

    /// [`insert_reserved`] with an explicit scope for PLAN_M7.md item 2's
    /// storage tests. Production callers derive this value from their
    /// connection rather than accepting it from the wire.
    async fn insert_reserved_with_scope(
        store: &SessionStore,
        id: &str,
        key: &str,
        fingerprint: &str,
        dedup_scope: DedupScope,
    ) {
        let claimed = store
            .insert_session(
                launching_row(id),
                Some(IntentClaim {
                    intent_key: key.to_string(),
                    fingerprint: fingerprint.to_string(),
                    dedup_scope,
                }),
            )
            .await
            .expect("insert with claim");
        assert!(
            matches!(claimed, Claimed::Ours { .. }),
            "the key {key} must have been free"
        );
    }

    /// One settlement for a reservation seeded by [`insert_reserved`].
    fn settlement(key: &str, id: &str, outcome: ReservationOutcome) -> Settlement {
        Settlement {
            intent_key: key.to_string(),
            session_id: id.to_string(),
            outcome,
        }
    }

    /// Read one reservation, insisting it exists.
    async fn reservation_of(store: &SessionStore, key: &str) -> Reservation {
        store
            .reservation(key)
            .await
            .expect("read")
            .unwrap_or_else(|| panic!("reservation {key} must exist"))
    }

    /// Every reservation shape survives the on-disk round trip, error kind
    /// included.
    ///
    /// The kind is the part worth pinning: a replay must reproduce the
    /// FIRST attempt's answer exactly, and a kind that decayed to
    /// `Internal` in storage would silently turn a 400 into a 500 for a
    /// byte-identical request. The list covers the whole enum, including
    /// kinds that today's create path never returns. Give each kind its
    /// own key so adding one cannot outrun a separate list of keys.
    ///
    /// Spellings and their inverse mappings compile whether or not they
    /// collide with each other or with an existing word, so a typo there is
    /// invisible until a replayed reservation comes back as the wrong kind,
    /// or cannot be read at all.
    ///
    /// Settling a legacy claim as failed also adopts the current bounded
    /// scope; successful and pending legacy claims keep their stored spelling
    /// until writable-open cleanup or Delete applies the lifetime policy.
    #[farhelm_testtrace::test]
    async fn every_reservation_outcome_shape_round_trips() {
        let (_dir, store) = fresh_store().await;
        let mut expected = vec![
            ("pending-key".to_owned(), ReservationOutcome::Pending),
            ("created-key".to_owned(), ReservationOutcome::Created),
        ];
        expected.extend(
            [
                farhelm_proto::ErrorKind::NotFound,
                farhelm_proto::ErrorKind::InvalidRequest,
                farhelm_proto::ErrorKind::Internal,
                farhelm_proto::ErrorKind::Conflict,
                farhelm_proto::ErrorKind::Unauthorized,
                farhelm_proto::ErrorKind::Unavailable,
                farhelm_proto::ErrorKind::Timeout,
                farhelm_proto::ErrorKind::CheckoutConflict,
                farhelm_proto::ErrorKind::TakenOver,
                farhelm_proto::ErrorKind::Sealed,
                farhelm_proto::ErrorKind::DeleteNeedsUnconditional,
                farhelm_proto::ErrorKind::DeleteNeedsForce,
                farhelm_proto::ErrorKind::RestartNeedsStopConsent,
            ]
            .into_iter()
            .enumerate()
            .map(|(index, kind)| {
                (
                    format!("failed-{index}"),
                    ReservationOutcome::Failed {
                        kind,
                        message: format!("it failed with {kind:?}"),
                    },
                )
            }),
        );

        for (index, (key, outcome)) in expected.iter().enumerate() {
            let id = format!("s{index}");
            insert_reserved(&store, &id, key, "fp").await;
            if *outcome != ReservationOutcome::Pending {
                store
                    .settle_reservations(vec![settlement(key, &id, outcome.clone())])
                    .await
                    .expect("settle");
            }
        }

        for (index, (key, outcome)) in expected.iter().enumerate() {
            let read = reservation_of(&store, key).await;
            assert_eq!(read.outcome, *outcome, "outcome of {key}");
            assert_eq!(read.session_id, format!("s{index}"));
            assert_eq!(read.fingerprint, "fp");
            assert_eq!(
                read.dedup_scope,
                if matches!(outcome, ReservationOutcome::Failed { .. }) {
                    DedupScope::SessionLifetime
                } else {
                    DedupScope::Permanent
                }
            );
        }
        assert_eq!(
            store.reservation("never-claimed").await.expect("read"),
            None,
            "a key this state directory has never seen has no reservation"
        );
    }

    /// Both deduplication windows survive SQLite unchanged.
    #[farhelm_testtrace::test]
    async fn reservation_dedup_scopes_round_trip() {
        let (_dir, store) = fresh_store().await;
        insert_reserved_with_scope(&store, "s1", "permanent", "fp", DedupScope::Permanent).await;
        insert_reserved_with_scope(&store, "s2", "session", "fp", DedupScope::SessionLifetime)
            .await;

        assert_eq!(
            reservation_of(&store, "permanent").await.dedup_scope,
            DedupScope::Permanent
        );
        assert_eq!(
            reservation_of(&store, "session").await.dedup_scope,
            DedupScope::SessionLifetime
        );
    }

    /// A key already claimed loses the race as a VALUE, not an error, and
    /// takes nothing with it.
    ///
    /// Both halves matter. The session row must roll back — one left
    /// behind by a refused claim is an orphan nothing will ever reconcile,
    /// while the caller was told the create failed. And the answer must
    /// carry the WINNER's reservation, because that is the only honest
    /// reply available to the loser: it is exactly what a replay of that
    /// key returns.
    #[farhelm_testtrace::test]
    async fn a_lost_claim_race_rolls_back_and_reports_the_winner() {
        let (_dir, store) = fresh_store().await;
        insert_reserved(&store, "first", "shared-key", "fp").await;

        let claimed = store
            .insert_session(
                launching_row("second"),
                Some(IntentClaim {
                    intent_key: "shared-key".to_string(),
                    fingerprint: "fp".to_string(),
                    dedup_scope: DedupScope::Permanent,
                }),
            )
            .await
            .expect("a lost claim is an answer, not a failure");
        let Claimed::TakenBy(winner) = claimed else {
            panic!("a key already claimed must report its winner: {claimed:?}");
        };
        assert_eq!(winner.session_id, "first");
        assert_eq!(winner.outcome, ReservationOutcome::Pending);

        let ids: Vec<String> = store
            .load_all()
            .await
            .expect("load")
            .into_iter()
            .map(|row| row.id)
            .collect();
        assert_eq!(
            ids,
            vec!["first".to_string()],
            "the refused insert must leave no session row behind"
        );
        assert_eq!(
            reservation_of(&store, "shared-key").await.session_id,
            "first",
            "and must not re-point the existing intent at a new session"
        );
    }

    /// The known session ids are every row's and every reservation's,
    /// whichever way a session is known, and a session deleted with its
    /// reservations is not among them.
    ///
    /// Why: the startup reclaim of orphaned terminal hosts ends a host only
    /// when its tag names a session outside this set, so a session missing
    /// from it loses its running agent. A create's reservation outlives a
    /// rollback that removed its row (`delete_session` with no settlement),
    /// and a retry of that create finds its host by the tag. Spec: with a
    /// row with no reservation (`plain`), a row with its reservation
    /// (`reserved`), a reservation whose row was rolled back (`rolled-back`)
    /// and a session deleted with its reservations (`deleted`), the set is
    /// exactly `plain`, `reserved` and `rolled-back`.
    #[farhelm_testtrace::test]
    async fn known_session_ids_are_every_rows_and_every_reservations() {
        let (_dir, store) = fresh_store().await;
        insert_running(&store, "plain").await;
        insert_reserved(&store, "reserved", "key-reserved", "fp").await;
        insert_reserved(&store, "rolled-back", "key-rolled-back", "fp").await;
        store
            .delete_session("rolled-back", None)
            .await
            .expect("roll the row back, keeping its reservation");
        insert_reserved(&store, "deleted", "key-deleted", "fp").await;
        store
            .delete_session_settling_reservations("deleted")
            .await
            .expect("delete the session with its reservations");

        let known = store.known_session_ids().await.expect("read the ids");
        let expected: HashSet<String> = ["plain", "reserved", "rolled-back"]
            .into_iter()
            .map(String::from)
            .collect();
        assert_eq!(known, expected);
    }

    /// Settlement is monotonic AND identity-conditioned; both guards are
    /// about a settlement arriving later than the world it was computed
    /// against.
    ///
    /// Monotonicity is what makes repeated and stale settlements harmless —
    /// a retry re-settling what a previous attempt already recorded, or a
    /// settlement computed before a concurrent delete removed the same
    /// row. (It is NOT protecting against a reload racing a live create:
    /// reload only runs before this process serves anything.) The identity
    /// condition covers the other direction: a settlement computed for one
    /// attempt must not land on a reservation now pointing at another.
    #[farhelm_testtrace::test]
    async fn settling_a_reservation_is_monotonic_and_identity_conditioned() {
        let (_dir, store) = fresh_store().await;
        insert_reserved(&store, "s1", "key", "fp").await;

        // Wrong session id: refused, silently, leaving the row pending.
        store
            .settle_reservations(vec![settlement(
                "key",
                "some-other-session",
                ReservationOutcome::Created,
            )])
            .await
            .expect("a mismatched settlement is a no-op, not an error");
        assert_eq!(
            reservation_of(&store, "key").await.outcome,
            ReservationOutcome::Pending,
            "a settlement naming a different session must not land"
        );

        store
            .settle_reservations(vec![settlement("key", "s1", ReservationOutcome::Created)])
            .await
            .expect("first settlement");
        store
            .settle_reservations(vec![settlement(
                "key",
                "s1",
                ReservationOutcome::Failed {
                    kind: farhelm_proto::ErrorKind::Internal,
                    message: "a later, losing answer".to_string(),
                },
            )])
            .await
            .expect("second settlement must be accepted as a no-op, not an error");
        assert_eq!(
            reservation_of(&store, "key").await.outcome,
            ReservationOutcome::Created
        );

        // A key with no row at all is likewise a no-op: nothing can make a
        // reservation appear retroactively.
        store
            .settle_reservations(vec![settlement(
                "no-such-key",
                "s1",
                ReservationOutcome::Created,
            )])
            .await
            .expect("settling an unknown key is a no-op");
    }

    /// A settlement batch is all-or-nothing.
    ///
    /// Reload settles a whole startup's worth of reconciliation in one
    /// call, and a partially-applied batch would leave some intents
    /// recorded and others not, with nothing to say which — the next
    /// startup would have to redo an unknown subset. Forced here with a
    /// trigger that refuses one specific row, which is the only way to make
    /// a mid-batch failure happen on demand.
    #[farhelm_testtrace::test]
    async fn a_failed_settlement_rolls_the_whole_batch_back() {
        let (dir, store) = fresh_store().await;
        insert_reserved(&store, "s1", "first-key", "fp").await;
        insert_reserved(&store, "s2", "poisoned-key", "fp").await;
        {
            let conn = Connection::open(dir.path().join("supervisor.db")).expect("open raw");
            conn.execute_batch(
                "CREATE TRIGGER refuse_poisoned BEFORE UPDATE ON create_reservations \
                 WHEN NEW.intent_key = 'poisoned-key' \
                 BEGIN SELECT RAISE(ABORT, 'refused by test trigger'); END;",
            )
            .expect("plant the trigger");
        }

        store
            .settle_reservations(vec![
                settlement("first-key", "s1", ReservationOutcome::Created),
                settlement("poisoned-key", "s2", ReservationOutcome::Created),
            ])
            .await
            .expect_err("the poisoned row must fail the batch");

        assert_eq!(
            reservation_of(&store, "first-key").await.outcome,
            ReservationOutcome::Pending,
            "a settlement that committed while a later one failed would leave this reload's \
             reconciliation half-recorded"
        );
    }

    /// `pending_reservations` is the reload worklist, so it must return
    /// exactly the rows reload can still act on — and none of the settled
    /// ones, which have no recovery work left. The scope remains part of the
    /// work item, including when reading older databases during recovery.
    #[farhelm_testtrace::test]
    async fn pending_reservations_lists_only_the_unsettled_ones() {
        let (_dir, store) = fresh_store().await;
        insert_reserved_with_scope(
            &store,
            "s1",
            "still-pending",
            "fp",
            DedupScope::SessionLifetime,
        )
        .await;
        insert_reserved(&store, "s2", "already-created", "fp").await;
        store
            .settle_reservations(vec![settlement(
                "already-created",
                "s2",
                ReservationOutcome::Created,
            )])
            .await
            .expect("settle");

        let pending = store.pending_reservations().await.expect("list");
        assert_eq!(pending.len(), 1, "got {pending:?}");
        assert_eq!(pending[0].intent_key, "still-pending");
        assert_eq!(pending[0].session_id, "s1");
        assert_eq!(pending[0].dedup_scope, DedupScope::SessionLifetime);
        assert_eq!(pending[0].outcome, ReservationOutcome::Pending);
    }

    /// Delete frees every key with its session, including unsettled claims.
    ///
    /// Both legacy permanent rows and session-lifetime rows obey the same
    /// boundary. A stale settlement after Delete must not recreate the key:
    /// the next create is allowed to claim it with a different identity.
    #[farhelm_testtrace::test]
    async fn deleting_a_session_prunes_its_reservations_in_every_scope() {
        let (_dir, store) = fresh_store().await;
        insert_reserved(&store, "s1", "pending-key", "fp").await;
        insert_reserved(&store, "s2", "settled-key", "fp").await;
        insert_reserved_with_scope(
            &store,
            "s3",
            "bounded-pending",
            "fp",
            DedupScope::SessionLifetime,
        )
        .await;
        insert_reserved_with_scope(
            &store,
            "s4",
            "bounded-settled",
            "fp",
            DedupScope::SessionLifetime,
        )
        .await;
        store
            .settle_reservations(vec![settlement(
                "settled-key",
                "s2",
                ReservationOutcome::Created,
            )])
            .await
            .expect("settle");
        store
            .settle_reservations(vec![settlement(
                "bounded-settled",
                "s4",
                ReservationOutcome::Created,
            )])
            .await
            .unwrap();

        for id in ["s1", "s2", "s3", "s4"] {
            store
                .delete_session_settling_reservations(id)
                .await
                .expect("delete");
        }

        assert!(
            store.load_all().await.expect("load").is_empty(),
            "all session rows are gone"
        );
        store
            .settle_reservations(vec![settlement(
                "pending-key",
                "s1",
                ReservationOutcome::Created,
            )])
            .await
            .unwrap();
        for key in [
            "pending-key",
            "settled-key",
            "bounded-pending",
            "bounded-settled",
        ] {
            assert_eq!(
                store.reservation(key).await.unwrap(),
                None,
                "{key}: Delete frees the key even if its claim was pending"
            );
        }
        insert_reserved_with_scope(
            &store,
            "fresh",
            "pending-key",
            "new request",
            DedupScope::SessionLifetime,
        )
        .await;
        assert_eq!(
            reservation_of(&store, "pending-key").await.session_id,
            "fresh"
        );
    }

    /// Deleting one session revokes its credential and frees only its own key.
    /// Another live session's key remains available for replay.
    #[farhelm_testtrace::test]
    async fn deleting_a_spawned_child_prunes_its_bounded_key_and_credential() {
        let (_dir, store) = fresh_store().await;
        insert_reserved_with_scope(
            &store,
            "spawn-child",
            "spawn-key",
            "fp",
            DedupScope::SessionLifetime,
        )
        .await;
        insert_reserved(&store, "interactive", "interactive-key", "fp").await;
        let token = store
            .session_token("spawn-child")
            .await
            .unwrap()
            .expect("every inserted session receives a credential");
        assert!(
            store
                .authenticates_session("spawn-child", &token)
                .await
                .unwrap()
        );

        store
            .delete_session_settling_reservations("spawn-child")
            .await
            .expect("delete child");
        assert_eq!(store.reservation("spawn-key").await.unwrap(), None);
        assert_eq!(store.session_token("spawn-child").await.unwrap(), None);
        assert!(
            !store
                .authenticates_session("spawn-child", &token)
                .await
                .unwrap(),
            "a deleted session can no longer authenticate"
        );
        assert!(
            store
                .reservation("interactive-key")
                .await
                .unwrap()
                .is_some(),
            "another live session's key is untouched"
        );
    }

    /// The delete's two writes are one transaction: a failure leaves the
    /// session AND its reservation exactly as they were.
    ///
    /// A key pruned while its session survives would allow a duplicate create
    /// (R-GYT7W). This runs the transaction that Farhelm's own Delete runs,
    /// not the test-only `delete_session_settling_reservations`. Forced with
    /// a trigger that refuses the row removal, the only way to fail the
    /// second half on demand; the error must be that refusal, which shows
    /// that the delete got that far. The key is released before it.
    #[farhelm_testtrace::test]
    async fn a_failed_delete_leaves_both_the_session_and_its_reservation() {
        let (dir, store) = fresh_store().await;
        insert_reserved(&store, "s1", "key", "fp").await;
        {
            let conn = Connection::open(dir.path().join("supervisor.db")).expect("open raw");
            conn.execute_batch(
                "CREATE TRIGGER refuse_delete BEFORE DELETE ON sessions \
                 BEGIN SELECT RAISE(ABORT, 'refused by test trigger'); END;",
            )
            .expect("plant the trigger");
        }

        let error = store
            .delete_session_archiving_memberships("s1", &[], &[])
            .await
            .err()
            .expect("the refused row removal must fail the delete");
        let chain = format!("{error:#}");
        assert!(
            chain.contains("refused by test trigger"),
            "premise: the row removal is what failed, got: {chain}"
        );

        assert_eq!(
            store.load_all().await.expect("load").len(),
            1,
            "the session survives its failed delete"
        );
        assert_eq!(
            reservation_of(&store, "key").await.outcome,
            ReservationOutcome::Pending,
            "and its intent key must survive with the session to prevent a duplicate create"
        );
    }

    /// A refused create retry rolls back without the session's lifecycle
    /// lock, so a Restart can take the row over first; the rollback must then
    /// leave the restarted session and its pending reservation alone, while
    /// an untouched generation-zero attempt is still removed and its refusal
    /// recorded. Losing the row would leave the restarted agent unlisted.
    #[farhelm_testtrace::test]
    async fn a_refused_retry_rollback_spares_a_restarted_session() {
        let (_dir, store) = fresh_store().await;
        insert_reserved(&store, "untouched", "k1", "fp").await;
        insert_reserved(&store, "restarted", "k2", "fp").await;
        // Restart's own transaction: generation 1, reservation left pending.
        let restart = store.begin_relaunch("restarted", uncaptured_basis(), false);
        claimed(restart.await.unwrap());
        let restarted = store.session("restarted").await.unwrap().unwrap();
        assert_eq!(restarted.generation, 1);

        for (id, key, removes) in [("restarted", "k2", false), ("untouched", "k1", true)] {
            let failed = ReservationOutcome::Failed {
                kind: farhelm_proto::ErrorKind::InvalidRequest,
                message: "the retry no longer validates".to_string(),
            };
            let after = removes.then(|| failed.clone());
            let removed = store
                .delete_untouched_retry(settlement(key, id, failed))
                .await
                .unwrap();
            assert_eq!(removed, removes, "{id}");
            assert_eq!(store.session(id).await.unwrap().is_none(), removes, "{id}");
            let outcome = reservation_of(&store, key).await.outcome;
            assert_eq!(
                outcome,
                after.unwrap_or(ReservationOutcome::Pending),
                "{id}"
            );
        }
    }

    /// A refused repeat of a create must not take away a session that has run
    /// (R-DS43B). The key can still be pending then: the launch worked, but its
    /// confirmation was never recorded, and the user went on using the session.
    /// Removing the row would drop it from the list with its title and settings.
    ///
    /// Specified: at generation zero with a pending key, a row that is running,
    /// stopping or exited, has a terminal address, or has a conversation report
    /// survives the rollback, and its key stays pending. A row that is launching,
    /// interrupted or failed and has neither is removed, and its refusal is
    /// recorded.
    #[farhelm_testtrace::test]
    async fn a_refused_retry_rollback_spares_a_session_that_shows_a_launch() {
        let (_dir, store) = fresh_store().await;
        for (id, change, removes) in [
            ("running", "outcome_state = 'running'", false),
            ("stopping", "outcome_state = 'stop_requested'", false),
            ("exited", "outcome_state = 'exited', exit_code = 0", false),
            ("addressed", "terminal_address = 'abcd2345'", false),
            (
                "interrupted-with-address",
                "outcome_state = 'interrupted', terminal_address = 'abcd2345'",
                false,
            ),
            ("reported", "conversation_source = 'hook'", false),
            ("launching", "outcome_state = 'launching'", true),
            ("interrupted", "outcome_state = 'interrupted'", true),
            (
                "failed",
                "outcome_state = 'error', error_detail = 'refused'",
                true,
            ),
        ] {
            insert_reserved(&store, id, id, "fp").await;
            let changed = store
                .conn
                .lock()
                .execute(&format!("UPDATE sessions SET {change} WHERE id = ?1"), [id])
                .unwrap();
            assert_eq!(changed, 1, "the fixture premise: {id} exists");
            let before = store.session(id).await.unwrap().unwrap();
            assert_eq!(before.generation, 0, "the fixture premise: {id}");

            let failed = ReservationOutcome::Failed {
                kind: farhelm_proto::ErrorKind::Conflict,
                message: "the retry no longer agrees".to_string(),
            };
            let removed = store
                .delete_untouched_retry(settlement(id, id, failed.clone()))
                .await
                .unwrap();

            assert_eq!(removed, removes, "{id}");
            let after = store.session(id).await.unwrap();
            assert_eq!(after, (!removes).then_some(before), "{id}");
            let expected = if removes {
                failed
            } else {
                ReservationOutcome::Pending
            };
            assert_eq!(reservation_of(&store, id).await.outcome, expected, "{id}");
        }
    }

    /// The create path's ROLLBACK delete settles what the caller tells it
    /// to, in the same transaction — and settles nothing when told nothing.
    ///
    /// The `None` case is the one with teeth: a rollback for a launch that
    /// may still be reconcilable must leave its reservation pending, since
    /// recording `Created` there would claim a session that never existed
    /// and recording `Failed` would close an intent whose agent might be
    /// running. A proven failure retains its original answer under the same
    /// one-day rule in both scopes; rollback is not the user's Delete.
    #[farhelm_testtrace::test]
    async fn the_rollback_delete_settles_only_what_it_is_given() {
        let (_dir, store) = fresh_store().await;
        insert_reserved(&store, "s1", "unsettled", "fp").await;
        insert_reserved(&store, "s2", "settled", "fp").await;
        insert_reserved_with_scope(&store, "s3", "bounded", "fp", DedupScope::SessionLifetime)
            .await;

        store
            .delete_session("s1", None)
            .await
            .expect("rollback delete");
        store
            .delete_session(
                "s2",
                Some(settlement(
                    "settled",
                    "s2",
                    ReservationOutcome::Failed {
                        kind: farhelm_proto::ErrorKind::InvalidRequest,
                        message: "the spec never landed".to_string(),
                    },
                )),
            )
            .await
            .expect("rollback delete with settlement");
        store
            .delete_session(
                "s3",
                Some(settlement(
                    "bounded",
                    "s3",
                    ReservationOutcome::Failed {
                        kind: farhelm_proto::ErrorKind::Internal,
                        message: "launch failed".to_string(),
                    },
                )),
            )
            .await
            .expect("rollback bounded launch");

        assert_eq!(
            reservation_of(&store, "unsettled").await.outcome,
            ReservationOutcome::Pending
        );
        assert_eq!(
            reservation_of(&store, "settled").await.outcome,
            ReservationOutcome::Failed {
                kind: farhelm_proto::ErrorKind::InvalidRequest,
                message: "the spec never landed".to_string(),
            }
        );
        assert_eq!(
            reservation_of(&store, "bounded").await.outcome,
            ReservationOutcome::Failed {
                kind: farhelm_proto::ErrorKind::Internal,
                message: "launch failed".to_string(),
            },
            "a failed rollback retains a refusal even for a bounded claim"
        );
        assert!(store.load_all().await.expect("load").is_empty());
    }

    /// Allocate a real checkout with one durable origin member. Store tests
    /// use the same plan/allocate path as production so ancestor attachment
    /// operates on captured identity and a real canonical directory.
    async fn allocated_membership_fixture(store: &SessionStore, root: &Path) -> String {
        let root = root.canonicalize().expect("canonical fixture root");
        let claimed = store
            .insert_session_with_plan(
                launching_row("origin"),
                Some(IntentClaim {
                    intent_key: "origin-key".into(),
                    fingerprint: "origin-fingerprint".into(),
                    dedup_scope: DedupScope::Permanent,
                }),
                Some(crate::working_copies::PlannedWorkingCopy {
                    id: "checkout".into(),
                    canonical_root: root.to_str().expect("UTF-8 fixture root").into(),
                    repo_owner: "example".into(),
                    repo_name: "repo".into(),
                    original_basename: "repo-1".into(),
                    origin_session_id: "origin".into(),
                    root_identity: None,
                    preparation_snapshot: None,
                }),
            )
            .await
            .expect("insert origin and plan");
        assert!(matches!(claimed, Claimed::Ours { .. }));
        let allocated = store
            .allocate_working_copy("checkout", None, None)
            .await
            .expect("allocate checkout");
        assert!(allocated.canonical_path.is_dir());
        assert_eq!(
            store.working_copy_member_count("checkout").await.unwrap(),
            1
        );
        allocated.canonical_path.to_str().unwrap().to_owned()
    }

    /// A legacy alias can resolve inside a checkout for the first time on
    /// Replace. Undo must put back exactly the earlier references, even
    /// when the session already held the checkout by its listed path.
    #[farhelm_testtrace::test]
    async fn replacement_undo_removes_only_new_checkout_memberships() {
        for already_attached in [false, true] {
            let (dir, store) = fresh_store().await;
            let checkout = allocated_membership_fixture(&store, dir.path()).await;
            let folder = Path::new(&checkout).join("subdir");
            std::fs::create_dir(&folder).unwrap();
            let id = "legacy";
            let mut row = launching_row(id);
            row.cwd = if already_attached {
                folder.to_str().unwrap().into()
            } else {
                let alias = dir.path().join("alias");
                std::os::unix::fs::symlink(&folder, &alias).unwrap();
                alias.to_str().unwrap().into()
            };
            let resolved = Path::new(&row.cwd).canonicalize().unwrap();
            assert_eq!(resolved, folder);
            store.insert_session(row, None).await.unwrap();
            if already_attached {
                crate::working_copies::add_member(&store.conn.lock(), id, "checkout").unwrap();
            }
            let memberships = || {
                raw_rows(
                    &store,
                    "SELECT working_copy_id FROM working_copy_members WHERE session_id = ?1",
                    id,
                )
            };
            let before = memberships();
            assert_eq!(before.len(), usize::from(already_attached));
            assert_eq!(
                store.session(id).await.unwrap().unwrap().canonical_cwd,
                None
            );
            let new = Replacement {
                canonical_cwd: resolved.to_str().unwrap().into(),
                ..replacement()
            };
            let claim = claimed(store.begin_replacement(id, new, false, None).await.unwrap());
            let opened = store.session(id).await.unwrap().unwrap();
            assert_eq!(opened.canonical_cwd.as_deref(), resolved.to_str());
            let members = store.member_working_copies_all(id).await.unwrap();
            assert_eq!(members.len(), 1);
            assert_eq!(members[0].id, "checkout");
            assert_eq!(
                store.working_copy_member_count("checkout").await.unwrap(),
                2
            );
            assert_eq!(
                store
                    .abort_relaunch_generation(id, claim.generation, &claim.prior)
                    .await
                    .unwrap(),
                Some(2)
            );
            assert_eq!(
                store.session(id).await.unwrap().unwrap().canonical_cwd,
                None
            );
            assert_eq!(memberships(), before);
        }
    }

    /// A failed claim or undo must leave the membership and real path on
    /// the same side of the transaction. Fail after attaching and again
    /// after detaching, so both assertions exercise rollback.
    #[farhelm_testtrace::test]
    async fn replacement_commits_checkout_membership_with_the_real_path() {
        let (dir, store) = fresh_store().await;
        let checkout = allocated_membership_fixture(&store, dir.path()).await;
        let id = "legacy";
        let row = StoredSession {
            cwd: checkout.clone(),
            ..launching_row(id)
        };
        store.insert_session(row, None).await.unwrap();
        let new = || Replacement {
            canonical_cwd: checkout.clone(),
            ..replacement()
        };
        let before = replacement_row(&store, id);
        assert_eq!(before["canonical_cwd"], rusqlite::types::Value::Null);
        assert_eq!(
            store.working_copy_member_count("checkout").await.unwrap(),
            1
        );
        store
            .conn
            .lock()
            .execute_batch(
                "CREATE TRIGGER reject_claim BEFORE INSERT ON session_notifications
                 WHEN EXISTS (SELECT 1 FROM working_copy_members WHERE session_id = NEW.session_id)
                 BEGIN SELECT RAISE(ABORT, 'failed after attachment'); END;",
            )
            .unwrap();
        let error = store
            .begin_replacement(id, new(), false, None)
            .await
            .unwrap_err();
        assert!(format!("{error:#}").contains("failed after attachment"));
        assert_eq!(replacement_row(&store, id), before);
        assert_eq!(
            store.working_copy_member_count("checkout").await.unwrap(),
            1
        );
        store
            .conn
            .lock()
            .execute_batch("DROP TRIGGER reject_claim")
            .unwrap();
        let claim = claimed(
            store
                .begin_replacement(id, new(), false, None)
                .await
                .unwrap(),
        );
        let opened = replacement_row(&store, id);
        assert_eq!(
            opened["canonical_cwd"],
            rusqlite::types::Value::Text(checkout)
        );
        assert_eq!(
            store.working_copy_member_count("checkout").await.unwrap(),
            2
        );
        store
            .conn
            .lock()
            .execute_batch(
                "CREATE TRIGGER reject_undo BEFORE DELETE ON session_notifications
                 WHEN NOT EXISTS (SELECT 1 FROM working_copy_members WHERE session_id = OLD.session_id)
                 BEGIN SELECT RAISE(ABORT, 'failed after detachment'); END;",
            )
            .unwrap();
        let error = store
            .abort_relaunch_generation(id, claim.generation, &claim.prior)
            .await
            .unwrap_err();
        assert!(format!("{error:#}").contains("failed after detachment"));
        assert_eq!(replacement_row(&store, id), opened);
        assert_eq!(
            store.working_copy_member_count("checkout").await.unwrap(),
            2
        );
    }

    /// Delete may leave the checkout registry alive for a borrower after its
    /// origin session is gone. This orders the old observer's two reads around
    /// the real Delete commit, without depending on a scheduler race.
    #[farhelm_testtrace::test]
    async fn preparation_observation_tolerates_a_deleted_origin() {
        let (dir, store) = fresh_store().await;
        let cwd = allocated_membership_fixture(&store, dir.path()).await;
        let mut borrower = launching_row("borrower");
        borrower.cwd = cwd.clone();
        borrower.canonical_cwd = Some(cwd);
        store.insert_session(borrower, None).await.unwrap();
        {
            let conn = store.conn.lock();
            conn.execute(
                "UPDATE sessions SET terminal_address = '%7' WHERE id = 'origin'",
                [],
            )
            .unwrap();
        }
        let observed = store.session("origin").await.unwrap().unwrap();
        assert!(
            !observed.terminal_address.is_empty(),
            "premise: an accepted terminal"
        );
        assert_eq!(
            store.working_copy_member_count("checkout").await.unwrap(),
            2
        );
        assert_eq!(
            store
                .origin_working_copy("origin")
                .await
                .unwrap()
                .unwrap()
                .id,
            "checkout"
        );

        store
            .delete_session_archiving_memberships("origin", &[], &[])
            .await
            .unwrap();
        assert!(store.session("origin").await.unwrap().is_none());
        let registry = store.working_copy_rows().await.unwrap();
        assert_eq!(registry.len(), 1, "the borrower keeps the registry alive");
        assert_eq!(registry[0].origin_session_id, "origin");
        assert_eq!(
            store.working_copy_member_count("checkout").await.unwrap(),
            1
        );

        // The strict mutation reader still rejects this shape. The old
        // observer called it after its earlier row read and failed here too.
        let error = store.origin_working_copy("origin").await.unwrap_err();
        assert!(error.to_string().contains("provenance does not match"));
        assert!(
            store
                .preparation_origin("origin", observed.generation)
                .await
                .unwrap()
                .is_none()
        );
    }

    /// Only the current accepted origin carries preparation duty. Damage on
    /// that row must still fail observation, while borrowers, a pending create
    /// and a stale generation must not acquire another launch's duty.
    #[farhelm_testtrace::test]
    async fn preparation_observation_keeps_acceptance_and_provenance_checks() {
        let (dir, store) = fresh_store().await;
        let cwd = allocated_membership_fixture(&store, dir.path()).await;
        let row = store.session("origin").await.unwrap().unwrap();
        assert!(
            row.terminal_address.is_empty(),
            "fixture starts before terminal acceptance"
        );
        assert!(
            store
                .preparation_origin("origin", row.generation)
                .await
                .unwrap()
                .is_none()
        );
        {
            let conn = store.conn.lock();
            conn.execute(
                "UPDATE sessions SET terminal_address = '%7' WHERE id = 'origin'",
                [],
            )
            .unwrap();
        }
        assert_eq!(
            store
                .preparation_origin("origin", row.generation)
                .await
                .unwrap()
                .unwrap()
                .id,
            "checkout"
        );

        let mut borrower = launching_row("borrower");
        borrower.cwd = cwd.clone();
        borrower.canonical_cwd = Some(cwd);
        borrower.terminal_address = "%8".into();
        store.insert_session(borrower, None).await.unwrap();
        let borrower = store.session("borrower").await.unwrap().unwrap();
        assert!(
            !borrower.terminal_address.is_empty(),
            "borrower has an accepted terminal"
        );
        assert_eq!(
            store.working_copy_member_count("checkout").await.unwrap(),
            2
        );
        assert!(
            store
                .preparation_origin("borrower", borrower.generation)
                .await
                .unwrap()
                .is_none()
        );

        // This is actual corruption, unlike the retained registry after
        // Delete. Neither the observer nor mutation callers may ignore it.
        {
            let conn = store.conn.lock();
            conn.execute(
                "UPDATE sessions SET fresh_checkout_id = 'wrong' WHERE id = 'origin'",
                [],
            )
            .unwrap();
        }
        assert!(
            store
                .preparation_origin("origin", row.generation + 1)
                .await
                .unwrap()
                .is_none()
        );
        let error = store
            .preparation_origin("origin", row.generation)
            .await
            .unwrap_err();
        assert!(error.to_string().contains("provenance does not match"));
        assert!(store.origin_working_copy("origin").await.is_err());
    }

    /// A rejected membership insert must roll back the session and its intent
    /// too. Otherwise a retry can find a launch whose cwd is unprotected from
    /// last-reference Delete, even though create reported failure.
    #[farhelm_testtrace::test]
    async fn membership_failure_rolls_back_session_and_reservation() {
        let (dir, store) = fresh_store().await;
        let cwd = allocated_membership_fixture(&store, dir.path()).await;
        {
            let conn = store.conn.lock();
            conn.execute_batch(
                "CREATE TRIGGER refuse_borrower BEFORE INSERT ON working_copy_members
                 WHEN NEW.session_id = 'borrower'
                 BEGIN SELECT RAISE(ABORT, 'injected membership refusal'); END;",
            )
            .expect("install membership fault");
        }
        let mut row = launching_row("borrower");
        row.cwd = cwd.clone();
        row.canonical_cwd = Some(cwd);
        let error = store
            .insert_session(
                row,
                Some(IntentClaim {
                    intent_key: "borrower-key".into(),
                    fingerprint: "borrower-fingerprint".into(),
                    dedup_scope: DedupScope::Permanent,
                }),
            )
            .await
            .expect_err("membership fault must reject the entire insert");
        assert!(format!("{error:#}").contains("injected membership refusal"));
        assert!(store.session("borrower").await.unwrap().is_none());
        assert!(store.reservation("borrower-key").await.unwrap().is_none());
        assert_eq!(
            store.working_copy_member_count("checkout").await.unwrap(),
            1
        );
        assert!(store.session("origin").await.unwrap().is_some());
    }

    /// Ordinary failed-launch cleanup removes a borrower's reference with its
    /// row, but preserves the last member and its pending intent. The latter
    /// is the only durable link to an allocation still needing cleanup.
    #[farhelm_testtrace::test]
    async fn rollback_removes_borrowers_but_retains_the_last_reference() {
        let (dir, store) = fresh_store().await;
        let cwd = allocated_membership_fixture(&store, dir.path()).await;
        let mut row = launching_row("borrower");
        row.cwd = cwd.clone();
        row.canonical_cwd = Some(cwd.clone());
        let claimed = store.insert_session(row, None).await.unwrap();
        assert!(matches!(claimed, Claimed::Ours { .. }));
        assert_eq!(
            store.working_copy_member_count("checkout").await.unwrap(),
            2
        );

        store.delete_session("borrower", None).await.unwrap();
        assert!(store.session("borrower").await.unwrap().is_none());
        assert_eq!(
            store.working_copy_member_count("checkout").await.unwrap(),
            1
        );
        assert_eq!(
            reservation_of(&store, "origin-key").await.outcome,
            ReservationOutcome::Pending
        );
        let error = store
            .delete_session(
                "origin",
                Some(settlement(
                    "origin-key",
                    "origin",
                    ReservationOutcome::Failed {
                        kind: farhelm_proto::ErrorKind::Internal,
                        message: "failed launch".into(),
                    },
                )),
            )
            .await
            .expect_err("retain last reference");
        assert!(error.to_string().contains("last reference"));
        assert!(store.session("origin").await.unwrap().is_some());
        assert_eq!(
            reservation_of(&store, "origin-key").await.outcome,
            ReservationOutcome::Pending
        );
        assert_eq!(
            store.working_copy_member_count("checkout").await.unwrap(),
            1
        );
        assert!(Path::new(&cwd).is_dir());
    }

    /// Refusals expire exactly one day after their original claim in either scope.
    ///
    /// Age alone must never discard a live session's failed answer, a pending
    /// recovery claim, or a successful claim. SQL backdating and an explicit
    /// clock pin the inclusive cutoff without depending on scheduling or sleep.
    #[farhelm_testtrace::test]
    async fn refusal_retention_uses_the_claim_age_and_requires_session_absence() {
        let (_dir, store) = fresh_store().await;
        let now = 2_000_000;
        let cutoff = now - 24 * 60 * 60;
        for (prefix, scope) in [
            ("legacy", DedupScope::Permanent),
            ("bounded", DedupScope::SessionLifetime),
        ] {
            for suffix in ["before", "at", "after", "live", "pending", "created"] {
                let key = format!("{prefix}-{suffix}");
                insert_reserved_with_scope(&store, &key, &key, "full request text", scope).await;
            }
            force_outcome(
                &store,
                &format!("{prefix}-live"),
                &LastOutcome::Error {
                    detail: "retained failed launch".into(),
                },
            );
        }
        {
            let conn = store.conn.lock();
            conn.execute(
                "UPDATE create_reservations SET created_at = ?1",
                [cutoff - 1],
            )
            .unwrap();
            conn.execute("UPDATE create_reservations SET state = 'failed', error_kind = 'invalid_request', error_detail = 'original refusal' WHERE intent_key NOT LIKE '%-pending' AND intent_key NOT LIKE '%-created'", []).unwrap();
            conn.execute("UPDATE create_reservations SET state = 'created' WHERE intent_key LIKE '%-created'", []).unwrap();
            conn.execute(
                "UPDATE create_reservations SET created_at = ?1 WHERE intent_key LIKE '%-at'",
                [cutoff],
            )
            .unwrap();
            conn.execute(
                "UPDATE create_reservations SET created_at = ?1 WHERE intent_key LIKE '%-after'",
                [cutoff + 1],
            )
            .unwrap();
            conn.execute("DELETE FROM sessions WHERE id NOT LIKE '%-live'", [])
                .unwrap();
            assert_eq!(
                conn.query_row("SELECT COUNT(*) FROM sessions", [], |row| row
                    .get::<_, i64>(0))
                    .unwrap(),
                2
            );
            assert_eq!(conn.query_row("SELECT COUNT(*) FROM create_reservations WHERE state = 'failed' AND created_at = ?1", [cutoff], |row| row.get::<_, i64>(0)).unwrap(), 2);
        }

        store.prune_expired_create_refusals(now).await.unwrap();
        for prefix in ["legacy", "bounded"] {
            assert!(matches!(
                store
                    .session(&format!("{prefix}-live"))
                    .await
                    .unwrap()
                    .unwrap()
                    .outcome,
                LastOutcome::Error { .. }
            ));
            for suffix in ["before", "at"] {
                let key = format!("{prefix}-{suffix}");
                assert_eq!(
                    store.reservation(&key).await.unwrap(),
                    None,
                    "{key}: one day is the inclusive expiry boundary"
                );
            }
            let recent_key = format!("{prefix}-after");
            let recent = reservation_of(&store, &recent_key).await;
            assert_eq!(recent.fingerprint, "full request text");
            assert_eq!(
                recent.outcome,
                ReservationOutcome::Failed {
                    kind: farhelm_proto::ErrorKind::InvalidRequest,
                    message: "original refusal".into(),
                }
            );
            for suffix in ["live", "pending", "created"] {
                assert!(
                    store
                        .reservation(&format!("{prefix}-{suffix}"))
                        .await
                        .unwrap()
                        .is_some(),
                    "{prefix}-{suffix}: expiry only applies to failures without a session"
                );
            }
        }
        store.prune_expired_create_refusals(now + 1).await.unwrap();
        for prefix in ["legacy", "bounded"] {
            assert_eq!(
                store.reservation(&format!("{prefix}-after")).await.unwrap(),
                None
            );
            assert!(
                store
                    .reservation(&format!("{prefix}-live"))
                    .await
                    .unwrap()
                    .is_some(),
                "a retained Error session's retry answer has no age limit"
            );
        }
    }

    /// Recovery turns an old pending orphan into a bounded refusal without renewing it.
    ///
    /// Protocol refusal proof compares the claim's scope with the row's scope,
    /// so a legacy claim must adopt the current policy when recovery proves it
    /// failed. Its original timestamp still bounds retention and its request
    /// and diagnostic remain available for replay within that window.
    #[farhelm_testtrace::test]
    async fn settling_a_legacy_orphan_as_failed_adopts_the_refusal_window() {
        let (_dir, store) = fresh_store().await;
        insert_reserved(&store, "orphan", "key", "original full request").await;
        let now = 2_000_000;
        let claimed_at = now - 24 * 60 * 60 + 1;
        {
            let conn = store.conn.lock();
            conn.execute("DELETE FROM sessions WHERE id = 'orphan'", [])
                .unwrap();
            conn.execute(
                "UPDATE create_reservations SET created_at = ?1 WHERE intent_key = 'key'",
                [claimed_at],
            )
            .unwrap();
        }
        let pending = reservation_of(&store, "key").await;
        assert_eq!(pending.outcome, ReservationOutcome::Pending);
        assert_eq!(pending.dedup_scope, DedupScope::Permanent);
        assert!(store.session("orphan").await.unwrap().is_none());
        let outcome = ReservationOutcome::Failed {
            kind: farhelm_proto::ErrorKind::Internal,
            message: "recovery proved no launch".into(),
        };
        store
            .settle_reservations(vec![settlement("key", "orphan", outcome.clone())])
            .await
            .unwrap();
        let refusal = reservation_of(&store, "key").await;
        assert_eq!(refusal.dedup_scope, DedupScope::SessionLifetime);
        assert_eq!(refusal.fingerprint, pending.fingerprint);
        assert_eq!(refusal.outcome, outcome);
        {
            let conn = store.conn.lock();
            assert_eq!(
                conn.query_row(
                    "SELECT created_at FROM create_reservations WHERE intent_key = 'key'",
                    [],
                    |row| row.get::<_, i64>(0)
                )
                .unwrap(),
                claimed_at
            );
        }
        store.prune_expired_create_refusals(now).await.unwrap();
        assert_eq!(reservation_of(&store, "key").await, refusal);
        store.prune_expired_create_refusals(now + 1).await.unwrap();
        assert_eq!(store.reservation("key").await.unwrap(), None);
    }

    /// A refused intent is recorded with no session row at all — the shape
    /// a create rejected by validation leaves behind. Every scope retains
    /// its full request and original error, and replay's orphan cleanup must
    /// leave that refusal intact even though it has no session to protect it.
    #[farhelm_testtrace::test]
    async fn a_refused_intent_records_without_a_session_row() {
        let (_dir, store) = fresh_store().await;
        store
            .record_failed_intent(
                IntentClaim {
                    intent_key: "key".to_string(),
                    fingerprint: "fp".to_string(),
                    dedup_scope: DedupScope::SessionLifetime,
                },
                "s1",
                farhelm_proto::ErrorKind::InvalidRequest,
                "working directory does not exist: /nope",
            )
            .await
            .expect("record");

        assert!(
            store.load_all().await.expect("load").is_empty(),
            "a validation refusal never had a session"
        );
        let expected = reservation_of(&store, "key").await;
        assert_eq!(expected.fingerprint, "fp");
        assert_eq!(expected.dedup_scope, DedupScope::SessionLifetime);
        assert_eq!(
            expected.outcome,
            ReservationOutcome::Failed {
                kind: farhelm_proto::ErrorKind::InvalidRequest,
                message: "working directory does not exist: /nope".to_string(),
            }
        );
        for _ in 0..2 {
            assert!(
                !store
                    .prune_orphaned_bounded_reservation("key", "s1")
                    .await
                    .unwrap(),
                "replaying a refusal must not erase its next replay"
            );
            assert_eq!(reservation_of(&store, "key").await, expected);
        }

        store
            .record_failed_intent(
                IntentClaim {
                    intent_key: "permanent-failure".to_string(),
                    fingerprint: "fp".to_string(),
                    dedup_scope: DedupScope::Permanent,
                },
                "never-created",
                farhelm_proto::ErrorKind::InvalidRequest,
                "working directory does not exist: /nope",
            )
            .await
            .expect("record permanent failure");
        assert!(matches!(
            reservation_of(&store, "permanent-failure").await.outcome,
            ReservationOutcome::Failed { .. }
        ));

        // A key someone else claimed in the meantime is left alone: a
        // refusal must never overwrite a live claim.
        insert_reserved(&store, "s2", "live", "fp").await;
        store
            .record_failed_intent(
                IntentClaim {
                    intent_key: "live".to_string(),
                    fingerprint: "fp".to_string(),
                    dedup_scope: DedupScope::Permanent,
                },
                "s3",
                farhelm_proto::ErrorKind::Internal,
                "this must not land",
            )
            .await
            .expect("record");
        let live = reservation_of(&store, "live").await;
        assert_eq!(live.outcome, ReservationOutcome::Pending);
        assert_eq!(live.session_id, "s2");
    }

    /// The relaunch takeover is a real conditional transition: it acquires
    /// only while BOTH the reservation is still pending and its row is
    /// still un-launched. A removed reservation fails rather than granting
    /// authority to relaunch a deleted identity.
    ///
    /// This is what keeps a racing delete from being resurrected. The
    /// caller decides to relaunch from evidence gathered a moment earlier;
    /// if a delete removed the reservation in between, relaunching would
    /// recreate a session the user deliberately threw away, and if the
    /// launch landed late, relaunching would start a second agent beside
    /// the first.
    #[farhelm_testtrace::test]
    async fn the_relaunch_takeover_re_checks_both_of_its_conditions() {
        let (_dir, store) = fresh_store().await;

        // Acquired: pending reservation, launching row. `created_at` is not
        // pinned here — `restart_pending_launch_preserves_created_at_across_
        // a_retry` below is where that value earns its own scrutiny; this
        // test only needs to know a takeover happened at all.
        insert_reserved(&store, "s1", "acquire", "fp").await;
        let original_token = store
            .session_token("s1")
            .await
            .unwrap()
            .expect("insert minted a token");
        let RetryClaim::Acquired { session_token, .. } = store
            .restart_pending_launch(launching_row("s1"), "acquire")
            .await
            .expect("takeover")
        else {
            panic!("the pending launch should be acquired");
        };
        assert_eq!(session_token.as_bytes(), original_token.as_bytes());
        assert_eq!(
            store.session("s1").await.expect("read").unwrap().outcome,
            LastOutcome::Launching,
            "the takeover leaves a fresh launching row under the same id"
        );

        // Delete removed the claim first: a stale takeover has no launch authority.
        insert_reserved(&store, "s2", "deleted", "fp").await;
        store
            .delete_session_settling_reservations("s2")
            .await
            .expect("the racing delete");
        store
            .restart_pending_launch(launching_row("s2"), "deleted")
            .await
            .expect_err("a removed reservation must refuse the takeover");
        assert_eq!(store.reservation("deleted").await.unwrap(), None);
        assert!(
            store.session("s2").await.expect("read").is_none(),
            "and must not have resurrected the deleted session"
        );

        // Launched: the reserved row moved past launching in the meantime.
        insert_reserved(&store, "s3", "late", "fp").await;
        store
            .transition(
                "s3",
                0,
                Transition::ConfirmRunning {
                    address: "%1".to_string(),
                },
            )
            .await
            .expect("the late-landing launch");
        assert_eq!(
            store
                .restart_pending_launch(launching_row("s3"), "late")
                .await
                .expect("takeover"),
            RetryClaim::Launched
        );
        assert_eq!(
            store
                .session("s3")
                .await
                .expect("read")
                .unwrap()
                .terminal_address,
            "%1",
            "the late launch's own record must survive the refused takeover"
        );

        // Acquired even from `interrupted`, when no terminal address was
        // ever recorded: the reboot conversion blankets never-launched rows
        // too, so that status is not evidence of anything and the takeover
        // must not read it as a launch. An interrupted row that DOES carry
        // a terminal address is the opposite case and refuses.
        insert_reserved(&store, "s4", "rebooted", "fp").await;
        force_outcome(&store, "s4", &LastOutcome::Interrupted);
        assert!(matches!(
            store
                .restart_pending_launch(launching_row("s4"), "rebooted")
                .await
                .expect("takeover"),
            RetryClaim::Acquired { .. }
        ));
        insert_reserved(&store, "s5", "rebooted-live", "fp").await;
        {
            let conn = store.conn.lock();
            conn.execute(
                "UPDATE sessions SET terminal_address = '%7' WHERE id = 's5'",
                [],
            )
            .expect("record a terminal address");
        }
        force_outcome(&store, "s5", &LastOutcome::Interrupted);
        assert_eq!(
            store
                .restart_pending_launch(launching_row("s5"), "rebooted-live")
                .await
                .expect("takeover"),
            RetryClaim::Launched,
            "an interrupted row WITH a terminal address was seen in a terminal and must not be \
             relaunched over"
        );
    }

    /// A hook report is launch evidence in its own right, and the takeover
    /// must refuse on it exactly as it refuses on a recorded terminal
    /// address.
    ///
    /// The reason it is not covered by the address check: only the launched
    /// agent's own process can cause `conversation_source` to be written,
    /// but it can do so BEFORE anything records where that process lives —
    /// Claude's hook fires at startup, well ahead of the launch confirmation.
    /// A takeover that read only the address would therefore see a
    /// never-launched row, delete it, and start a second agent beside one
    /// that is demonstrably already running and already talking to us.
    ///
    /// That this recheck lives INSIDE the takeover transaction, rather than
    /// only in the caller's `reserved_launch_evidence` probe, is what covers
    /// the report landing in the gap between that probe and this call — the
    /// window where the caller's evidence is already stale and its decision
    /// to relaunch is already made.
    #[farhelm_testtrace::test]
    async fn the_relaunch_takeover_refuses_when_a_report_has_landed() {
        let (_dir, store) = fresh_store().await;
        insert_reserved(&store, "s1", "reported", "fp").await;
        assert!(
            store
                .record_reported_conversation("s1", 0, "conv-reported")
                .await
                .expect("report"),
            "the seeded generation-0 row must accept the report this test is about"
        );

        assert_eq!(
            store
                .restart_pending_launch(launching_row("s1"), "reported")
                .await
                .expect("takeover"),
            RetryClaim::Launched
        );
        let row = store.session("s1").await.expect("read").expect("present");
        assert_eq!(
            row.captured_conversation.as_deref(),
            Some("conv-reported"),
            "the refused takeover must leave the reported identity untouched"
        );
        assert_eq!(row.conversation_source.as_deref(), Some("hook"));
    }

    /// The takeover's evidence that a crashed create started nothing holds
    /// only for the kind of terminal that create used, so a retry in the
    /// other kind must replay rather than rewrite the row. Otherwise an
    /// agent the crashed attempt did start, in a terminal the retry's
    /// probes never looked at, would be left under a row describing a
    /// different terminal, where no cleanup reclaims it.
    ///
    /// Specified: with an otherwise takeover-eligible launching row (empty
    /// address, no report, generation 0), a retry whose kind differs from the
    /// stored one gets [`RetryClaim::Launched`] and leaves the stored row
    /// and its kind as they were, in both directions; a retry of the same
    /// kind is still acquired.
    #[farhelm_testtrace::test]
    async fn the_relaunch_takeover_refuses_a_retry_in_another_terminal_kind() {
        let (_dir, store) = fresh_store().await;
        let stored_kind = |id: &str| -> String {
            store
                .conn
                .lock()
                .query_row(
                    "SELECT terminal_kind FROM sessions WHERE id = ?1",
                    [id],
                    |r| r.get(0),
                )
                .unwrap()
        };

        insert_reserved(&store, "host-crash", "host-crash", "fp").await;
        assert_eq!(stored_kind("host-crash"), "host", "the fixture premise");
        let mut agent_retry = launching_row("host-crash");
        agent_retry.terminal_kind = TerminalKind::AgentHost;
        assert_eq!(
            store
                .restart_pending_launch(agent_retry, "host-crash")
                .await
                .unwrap(),
            RetryClaim::Launched
        );
        assert_eq!(stored_kind("host-crash"), "host");
        assert_eq!(
            store.session("host-crash").await.unwrap().unwrap().outcome,
            LastOutcome::Launching,
            "the refused takeover leaves the crashed attempt's row alone"
        );

        insert_reserved(&store, "agent-crash", "agent-crash", "fp").await;
        store
            .conn
            .lock()
            .execute(
                "UPDATE sessions SET terminal_kind = 'agent_host' WHERE id = 'agent-crash'",
                [],
            )
            .unwrap();
        assert_eq!(
            store
                .restart_pending_launch(launching_row("agent-crash"), "agent-crash")
                .await
                .unwrap(),
            RetryClaim::Launched
        );
        assert_eq!(stored_kind("agent-crash"), "agent_host");

        let mut same_kind = launching_row("agent-crash");
        same_kind.terminal_kind = TerminalKind::AgentHost;
        assert!(matches!(
            store
                .restart_pending_launch(same_kind, "agent-crash")
                .await
                .unwrap(),
            RetryClaim::Acquired { .. }
        ));
        assert_eq!(stored_kind("agent-crash"), "agent_host");
    }

    /// PLAN_M6.md's pagination promises a total order over STABLE columns
    /// (`PROTOCOL_VERSION`'s version-8 history), and `created_at` is the
    /// primary one — a retry that re-minted it would silently move a
    /// session within that order. This matters even though the crashed
    /// attempt's own reply never shipped: `service::Supervisor::
    /// reload_sessions` loads and lists every stored row unconditionally,
    /// `Launching` included, so a supervisor restart between the crash and
    /// the retry can already have served the ORIGINAL timestamp through a
    /// real `ListSessions` reply before this takeover ever runs (see
    /// `StoredSession::created_at`'s docs for the full argument). The
    /// retry's own `row` here is built with a DELIBERATELY different
    /// `created_at` from the original, so a test that silently re-minted —
    /// rather than preserved — would fail loudly instead of by
    /// coincidentally matching.
    ///
    /// `last_activity_at` is asserted alongside it because the two are
    /// preserved by ONE rule rather than by coincidence, and separating
    /// them into two tests would invite separating the rule. On this path
    /// the two columns genuinely hold the same value — a row eligible for
    /// takeover provably never reached a terminal, so nothing has sampled it and
    /// the activity column still holds its creation seed — but the fixture
    /// gives them different numbers anyway, so that a takeover which
    /// re-derived one from the other, or crossed the two columns, fails
    /// here instead of passing by arithmetic accident.
    #[farhelm_testtrace::test]
    async fn restart_pending_launch_preserves_created_at_across_a_retry() {
        let (_dir, store) = fresh_store().await;

        const ORIGINAL_CREATED_AT: i64 = 1_000_000_000;
        const ORIGINAL_ACTIVITY_AT: i64 = 1_000_000_111;
        const RETRY_CREATED_AT: i64 = 2_000_000_000;
        const RETRY_ACTIVITY_AT: i64 = 2_000_000_222;

        store
            .insert_session(
                StoredSession {
                    conversation_source: None,
                    capture_ownership_version: 0,
                    omp_reporter_asset: None,
                    omp_launch_program: None,
                    launch_hooked: false,
                    tracking_skip: None,
                    handoff_marker_expected: false,
                    launch_boot_ended: false,
                    failed_before_host: false,
                    created_at: ORIGINAL_CREATED_AT,
                    last_activity_at: ORIGINAL_ACTIVITY_AT,
                    last_work_started_at: 0,
                    creation_seq: 0,
                    ..launching_row("s1")
                },
                Some(IntentClaim {
                    intent_key: "retry".to_string(),
                    fingerprint: "fp".to_string(),
                    dedup_scope: DedupScope::Permanent,
                }),
            )
            .await
            .expect("insert with claim");

        let claim = store
            .restart_pending_launch(
                StoredSession {
                    conversation_source: None,
                    capture_ownership_version: 0,
                    omp_reporter_asset: None,
                    omp_launch_program: None,
                    launch_hooked: false,
                    tracking_skip: None,
                    handoff_marker_expected: false,
                    launch_boot_ended: false,
                    failed_before_host: false,
                    created_at: RETRY_CREATED_AT,
                    last_activity_at: RETRY_ACTIVITY_AT,
                    last_work_started_at: 0,
                    creation_seq: 0,
                    ..launching_row("s1")
                },
                "retry",
            )
            .await
            .expect("takeover");
        let RetryClaim::Acquired { created_at, .. } = claim else {
            panic!("expected the takeover to acquire: {claim:?}");
        };
        assert_eq!(
            created_at, ORIGINAL_CREATED_AT,
            "the reply must carry the crashed attempt's ORIGINAL timestamp, not the retry's own"
        );

        let row = store
            .session("s1")
            .await
            .expect("read")
            .expect("the takeover leaves a row under the same id");
        assert_eq!(
            row.created_at, ORIGINAL_CREATED_AT,
            "the durable row after the takeover must still carry the original timestamp"
        );
        assert_eq!(
            row.last_activity_at, ORIGINAL_ACTIVITY_AT,
            "and the activity stamp beside it, which a retry must not re-mint either"
        );
    }

    /// A create retry that finds its pending session already restarted must
    /// not take it over: once a Restart opened a generation past zero, the
    /// retry settles and replays the existing session (`RetryClaim::Launched`)
    /// and writes nothing, as the refused-retry rollback fence (#2570) does.
    /// Why: a takeover would delete and reinsert a row a restart now owns.
    #[farhelm_testtrace::test]
    async fn a_restarted_pending_session_is_not_taken_over_by_a_retry() {
        let (_dir, store) = fresh_store().await;
        insert_reserved(&store, "s1", "retry", "fp").await;
        store
            .begin_relaunch("s1", uncaptured_basis(), false)
            .await
            .expect("a restart opens a new generation");
        let restarted = store.session("s1").await.expect("read").expect("present");
        assert_ne!(
            restarted.generation, 0,
            "premise: the session was restarted"
        );
        assert!(
            restarted.outcome == LastOutcome::Launching
                && restarted.terminal_address.is_empty()
                && restarted.conversation_source.is_none(),
            "premise: nothing but the generation tells this row from an untouched attempt"
        );
        let claim = store
            .restart_pending_launch(launching_row("s1"), "retry")
            .await
            .expect("takeover");
        assert!(matches!(claim, RetryClaim::Launched), "got {claim:?}");
        let after = store.session("s1").await.expect("read").expect("present");
        assert_eq!(
            after.generation, restarted.generation,
            "the restarted row is untouched"
        );
    }

    /// `record_activity` round-trips through the row and refuses to move
    /// the value BACKWARDS.
    ///
    /// The monotonic half is the reason this predicate lives in SQL rather
    /// than in the ticker that calls it. Two situations reach the store
    /// with a stale timestamp and neither is a bug the caller can see: a
    /// host clock stepped back by NTP or a resume, and a second supervisor
    /// (or a reloaded entry) still holding an older in-memory value. Either
    /// one walking a visibly-busy session down a most-recently-active sort
    /// is a user-visible wrong answer, so "never backwards" has to hold
    /// against whatever the caller passes.
    #[farhelm_testtrace::test]
    async fn record_activity_persists_and_never_moves_backwards() {
        let (_dir, store) = fresh_store().await;

        const CREATED: i64 = 1_000_000_000;
        store
            .insert_session(
                StoredSession {
                    conversation_source: None,
                    capture_ownership_version: 0,
                    omp_reporter_asset: None,
                    omp_launch_program: None,
                    launch_hooked: false,
                    tracking_skip: None,
                    handoff_marker_expected: false,
                    launch_boot_ended: false,
                    failed_before_host: false,
                    created_at: CREATED,
                    last_activity_at: CREATED,
                    last_work_started_at: 0,
                    ..launching_row("s1")
                },
                None,
            )
            .await
            .expect("insert");
        assert_eq!(
            store.session("s1").await.unwrap().unwrap().last_activity_at,
            CREATED,
            "the inserted seed must survive a round trip through the row"
        );

        store
            .record_activity("s1", CREATED + 60)
            .await
            .expect("advance");
        assert_eq!(
            store.session("s1").await.unwrap().unwrap().last_activity_at,
            CREATED + 60
        );

        for stale in [CREATED, CREATED + 59, 0, -1] {
            store.record_activity("s1", stale).await.expect("no-op");
            assert_eq!(
                store.session("s1").await.unwrap().unwrap().last_activity_at,
                CREATED + 60,
                "a stamp of {stale} is not newer than what the row already holds"
            );
        }

        // A row that does not exist is not an error: the session may have
        // been deleted between the observation and this write, which is
        // ordinary and costs nothing.
        store
            .record_activity("gone", CREATED + 600)
            .await
            .expect("a vanished session is not a failure");
    }

    /// A reservation row this build cannot honestly decode is refused, not
    /// guessed at — same stance as `load_all`'s, and for a sharper reason:
    /// a guessed outcome here either replays a success that never happened
    /// or launches a duplicate.
    ///
    /// The matrix covers every way a `failed` row can be incomplete and an
    /// unknown deduplication scope. Each has a tempting default (`Internal`,
    /// an empty message, or `Permanent`), and every one would fabricate a
    /// policy the row did not state.
    #[farhelm_testtrace::test]
    async fn a_corrupt_reservation_row_is_refused_rather_than_repaired() {
        let cases = [
            (
                "UPDATE create_reservations SET state = 'half-done'",
                "half-done",
            ),
            (
                "UPDATE create_reservations SET state = 'failed', error_kind = NULL, \
                 error_detail = 'x'",
                "no error kind",
            ),
            (
                "UPDATE create_reservations SET state = 'failed', error_kind = 'teapot', \
                 error_detail = 'x'",
                "teapot",
            ),
            (
                "UPDATE create_reservations SET state = 'failed', error_kind = 'internal', \
                 error_detail = NULL",
                "no error text",
            ),
            (
                "UPDATE create_reservations SET dedup_scope = 'ephemeral'",
                "ephemeral",
            ),
        ];
        for (corruption, expected) in cases {
            let (dir, store) = fresh_store().await;
            insert_reserved(&store, "s1", "key", "fp").await;
            {
                let conn = Connection::open(dir.path().join("supervisor.db")).expect("open raw");
                conn.execute(corruption, []).expect("plant corruption");
            }

            let error = store
                .reservation("key")
                .await
                .expect_err("a row outside the vocabulary must not be guessed at");
            let rendered = format!("{error:#}");
            assert!(
                rendered.contains(expected) && rendered.contains("key"),
                "the refusal must name the problem and the row: {rendered}"
            );
        }
    }

    /// The integration snapshot has to make the round trip through SQLite
    /// intact, and the interesting half is the template: it is an argv
    /// VECTOR stored in one column precisely so a path with spaces (or a
    /// quote, or a JSON metacharacter) comes back as ONE element. A
    /// delimiter-joined encoding would pass a naive test and silently
    /// fragment exactly the invocation PLAN_M3.md item 7 calls out.
    #[farhelm_testtrace::test]
    async fn an_integration_snapshot_survives_the_round_trip_element_by_element() {
        let (_dir, store) = fresh_store().await;
        let template = vec![
            "/opt/my agents/claude".to_string(),
            "--resume".to_string(),
            "{conversation}".to_string(),
            r#"weird "quoted", value"#.to_string(),
        ];
        store
            .insert_session(
                StoredSession {
                    persistent_hook_setup: Default::default(),
                    setup_persistent_hooks_on_create: false,
                    conversation_source: None,
                    capture_ownership_version: 0,
                    omp_reporter_asset: None,
                    omp_launch_program: None,
                    launch_hooked: false,
                    tracking_skip: None,
                    handoff_marker_expected: false,
                    launch_boot_ended: false,
                    failed_before_host: false,
                    id: "s1".to_string(),
                    title: "t".to_string(),
                    created_at: now_unix(),
                    last_activity_at: now_unix(),
                    last_work_started_at: 0,
                    creation_seq: 0,
                    cwd: "/tmp/work".to_string(),
                    launch: farhelm_proto::SessionLaunch::Legacy {
                        invocation: "agent".to_string(),
                        agent_kind: farhelm_proto::AgentKind::Claude,
                        resume_template: Some(template.clone()),
                    },
                    terminal_address: String::new(),
                    terminal_kind: TerminalKind::Host,
                    outcome: LastOutcome::Launching,
                    canonical_cwd: Some("/tmp/work".to_string()),
                    captured_conversation: None,
                    agent_instance: None,
                    generation: 0,
                    launch_scoped: false,
                },
                None,
            )
            .await
            .expect("insert");
        let row = store.session("s1").await.expect("read").expect("present");
        assert_eq!(row.agent_kind(), farhelm_proto::AgentKind::Claude);
        assert_eq!(row.resume_template().as_deref(), Some(template.as_slice()));
        // And through the bulk loader, which uses the same decoder but a
        // different statement — the one a supervisor restart runs.
        let loaded = store.load_all().await.expect("load");
        assert_eq!(
            loaded[0].resume_template().as_deref(),
            Some(template.as_slice())
        );
    }

    // -----------------------------------------------------------------
    // Reports may replace an identity, including one stored before reporting
    // became the only identity source.
    // -----------------------------------------------------------------

    /// A new report replaces a historical identity without hook provenance.
    /// Older stored ids remain valid Resume targets until the agent supplies
    /// its current conversation, including after `/clear` or `/new`.
    #[farhelm_testtrace::test]
    async fn a_report_overwrites_a_historical_identity() {
        let (_dir, store) = fresh_store().await;
        insert_running(&store, "s1").await;
        store
            .conn
            .call("seed historical identity", |conn| {
                conn.execute(
                    "UPDATE sessions SET captured_conversation = ?1 WHERE id = 's1'",
                    ["conv-scanned"],
                )?;
                Ok(())
            })
            .await
            .expect("seed historical identity without report provenance");

        assert!(
            store
                .record_reported_conversation("s1", 0, "conv-reported")
                .await
                .expect("report"),
            "a report must change a row that currently holds a scan claim"
        );
        let row = store.session("s1").await.expect("read").expect("present");
        assert_eq!(row.captured_conversation.as_deref(), Some("conv-reported"));
        assert_eq!(row.conversation_source.as_deref(), Some("hook"));
    }

    /// A second report replaces the first. What makes that necessary is
    /// the DIFFERING case this test exercises: the agent started a new
    /// conversation inside the same process (`/clear`, `/new`), and the id
    /// being replaced is exactly the one that must never be resumed again.
    /// A second report is not by itself evidence of that — the hook also
    /// fires on `startup`, `resume` and `compact`, all of which re-announce
    /// the same id and land here as harmless idempotent rewrites. This
    /// method deliberately does not try to tell the two apart, which is
    /// what makes it a genuine overwrite rather than "write-once, but for
    /// hooks".
    #[farhelm_testtrace::test]
    async fn a_report_overwrites_a_prior_report() {
        let (_dir, store) = fresh_store().await;
        insert_running(&store, "s1").await;
        store
            .record_reported_conversation("s1", 0, "conv-1")
            .await
            .expect("first report");

        assert!(
            store
                .record_reported_conversation("s1", 0, "conv-2")
                .await
                .expect("second report"),
        );
        let row = store.session("s1").await.expect("read").expect("present");
        assert_eq!(row.captured_conversation.as_deref(), Some("conv-2"));
        assert_eq!(row.conversation_source.as_deref(), Some("hook"));
    }

    /// An initial report must compare against absence, not treat it as an
    /// unconditional write. Otherwise evidence verified before the first capture
    /// can overwrite the identity that became authoritative in the meantime.
    #[farhelm_testtrace::test]
    async fn an_initial_report_cannot_overwrite_a_capture_that_landed_first() {
        let (_dir, store) = fresh_store().await;
        insert_running(&store, "s1").await;
        assert!(
            store
                .replace_reported_conversation_if_current("s1", 0, None, "first-locator")
                .await
                .expect("commit the initial report")
        );
        assert!(
            !store
                .replace_reported_conversation_if_current("s1", 0, None, "stale-locator")
                .await
                .expect("refuse an obsolete absence snapshot")
        );
        let row = store.session("s1").await.expect("read").expect("present");
        assert_eq!(row.captured_conversation.as_deref(), Some("first-locator"));
        assert_eq!(row.conversation_source.as_deref(), Some("hook"));
    }

    /// Pi's restart verifier may withdraw only the locator it actually read.
    /// A replacement report that lands first must survive the stale compare,
    /// even when both reports belong to the same launch generation.
    #[farhelm_testtrace::test]
    async fn stale_report_replacement_preserves_a_newer_locator() {
        let (_dir, store) = fresh_store().await;
        insert_running(&store, "s1").await;
        store
            .record_reported_conversation("s1", 0, "old-locator")
            .await
            .expect("old report");
        assert!(
            store
                .replace_reported_conversation_if_current(
                    "s1",
                    0,
                    Some("old-locator"),
                    "fileless-locator",
                )
                .await
                .expect("replace exact locator")
        );

        store
            .record_reported_conversation("s1", 0, "new-locator")
            .await
            .expect("new report");
        assert!(
            !store
                .replace_reported_conversation_if_current(
                    "s1",
                    0,
                    Some("old-locator"),
                    "fileless-locator",
                )
                .await
                .expect("compare stale locator"),
            "the stale compare must lose to the newer report"
        );
        assert_eq!(
            store
                .session("s1")
                .await
                .expect("read")
                .unwrap()
                .captured_conversation
                .as_deref(),
            Some("new-locator")
        );
    }

    /// Fenced by `generation` like every other capture write: a report
    /// belonging to a launch this supervisor has already relaunched past
    /// (a stale hook process the kill sweep somehow missed, or one racing
    /// a restart) must not land on the row's CURRENT generation. This
    /// tries the two writers that prove no process ownership; the two
    /// admission writers have tests of their own. The first has no other
    /// precondition; the second also compares the conversation it expects,
    /// which matches here, so the generation is what refuses either (R-BT97N).
    #[farhelm_testtrace::test]
    async fn a_report_with_a_stale_generation_changes_nothing() {
        let (_dir, store) = fresh_store().await;
        insert_running(&store, "s1").await;
        claimed(
            store
                .begin_relaunch("s1", uncaptured_basis(), false)
                .await
                .expect("begin relaunch"),
        );

        assert!(
            !store
                .record_reported_conversation("s1", 0, "conv-stale")
                .await
                .expect("stale report"),
            "generation 0 no longer exists once the relaunch opened generation 1"
        );
        assert!(
            !store
                .replace_reported_conversation_if_current("s1", 0, None, "conv-stale")
                .await
                .expect("stale replacement"),
            "a matching conversation must not carry an earlier launch's report"
        );
        let row = store.session("s1").await.expect("read").expect("present");
        assert_eq!(row.captured_conversation, None);
        assert_eq!(row.conversation_source, None);
        assert!(
            store
                .replace_reported_conversation_if_current("s1", 1, None, "conv-stale")
                .await
                .expect("current replacement"),
            "the same replacement from the current launch commits"
        );
    }

    /// The title is the one metadata column a caller may overwrite, and
    /// the write reports whether there was a row to overwrite.
    ///
    /// Both halves are contract. Unconditional overwriting is what makes
    /// concurrent renames last-write-wins (PLAN_M5.md item 3) instead of
    /// silently write-once like the capture columns beside it — an easy
    /// thing to "fix" by pattern-matching the neighbouring predicates. And
    /// the `false` answer is the only way the handler can tell a rename
    /// that raced a delete from one that worked, which no integration test
    /// can reach: the in-memory entry is removed by the same delete, so
    /// the request never gets this far. Without it a caller could be told
    /// its rename succeeded against a session that no longer exists.
    #[farhelm_testtrace::test]
    async fn a_title_write_overwrites_and_reports_a_missing_row() {
        let (_dir, store) = fresh_store().await;
        insert_running(&store, "s1").await;

        assert!(
            store
                .set_session_title("s1", "first")
                .await
                .expect("rename"),
            "renaming a session that exists must report the row it updated"
        );
        assert!(
            store
                .set_session_title("s1", "second")
                .await
                .expect("rename again"),
            "a second rename must not be refused the way the write-once columns are"
        );
        assert_eq!(
            store.session("s1").await.expect("read").unwrap().title,
            "second",
            "the later write wins"
        );

        store.delete_session("s1", None).await.expect("delete");
        assert!(
            !store
                .set_session_title("s1", "too late")
                .await
                .expect("a vanished row is not a failure"),
            "renaming a deleted session must report that nothing was updated"
        );
    }

    /// A database written before item 7 has no snapshot at all, and the
    /// migration must NOT invent one: re-deriving a kind from the stored
    /// invocation is exactly the later re-guessing item 7 forbids. `generic` with
    /// no template is the honest reading — restart can only offer it a
    /// fresh launch.
    #[farhelm_testtrace::test]
    async fn migrating_a_pre_snapshot_database_claims_no_integration() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("supervisor.db");
        {
            let conn = Connection::open(&path).expect("create raw");
            conn.execute_batch(V1_SCHEMA).expect("v1 schema");
            conn.execute(
                "INSERT INTO sessions (id, title, cwd, invocation, tmux_name, pane, created_at) \
                 VALUES ('old', 't', '/tmp', 'claude --resume-me', 'fh-old', '%0', 0)",
                [],
            )
            .expect("seed a pre-M3 row");
            conn.pragma_update(None, "user_version", 1).expect("stamp");
        }
        let store = SessionStore::open(&path, true).await.expect("migrate");
        let row = store.session("old").await.expect("read").expect("present");
        assert_eq!(
            row.agent_kind(),
            farhelm_proto::AgentKind::Generic,
            "a session that predates the snapshot must not acquire an integration"
        );
        assert_eq!(row.resume_template(), None);
        assert_eq!(row.captured_conversation, None);
    }

    /// The database is a trust boundary: a row is whatever the last writer
    /// left plus whatever a crash, a downgrade, or a hand-edit did to it.
    /// Every shape that would produce a session this build cannot honor is
    /// refused at LOAD rather than discovered later — most sharply the
    /// integrated-kind-without-placeholder row, which describes a session
    /// that could capture an identity and then be unable to resume with
    /// it: R-75ND8's exact-conversation promise silently false, discovered
    /// only at the restart that needed it.
    ///
    /// A matrix rather than one case, because these are independent
    /// decoders and a fix to one says nothing about the others.
    ///
    /// The two `{cwd}` cases (invocation, template) cover the same hazard
    /// the legacy invocation check exists for: a hand-edited row with the
    /// placeholder in the program slot. The last case holds a NEW launch to
    /// the rules it was created under, since load is where a hand-edited
    /// row would otherwise slip past them.
    #[farhelm_testtrace::test]
    async fn a_semantically_impossible_session_row_is_refused_at_load() {
        // Each case plants a whole stored launch: the launch column is the
        // one place a session's command, kind and resume command live.
        let legacy = |invocation: &str, kind: &str, template: serde_json::Value| {
            serde_json::json!({
                "kind": "legacy",
                "invocation": invocation,
                "agent_kind": kind,
                "resume_template": template,
            })
            .to_string()
        };
        let cases = [
            (
                legacy(
                    "claude",
                    "claude",
                    serde_json::json!(["claude", "--continue"]),
                ),
                "{conversation}",
            ),
            (
                legacy("claude", "claude", serde_json::Value::Null),
                "{conversation}",
            ),
            ("not json at all".to_string(), "unreadable launch"),
            (
                legacy("agent", "generic", serde_json::json!({"not": "an array"})),
                "unreadable launch",
            ),
            (
                legacy("agent", "generic", serde_json::json!([1, 2, 3])),
                "unreadable launch",
            ),
            (
                legacy("{cwd} claude", "generic", serde_json::Value::Null),
                "{cwd}",
            ),
            (
                legacy(
                    "claude",
                    "claude",
                    serde_json::json!(["{cwd}", "claude", "--resume", "{conversation}"]),
                ),
                "{cwd}",
            ),
            // A new launch is held to the rules it was created under: a
            // declared agent without its `{farhelm_args}` slot would spawn
            // without Farhelm's hooks.
            (
                serde_json::json!({
                    "kind": "command",
                    "command": "claude",
                    "yolo": false,
                    "agent": "claude",
                    "resume": null,
                })
                .to_string(),
                "{farhelm_args}",
            ),
        ];
        for (corruption, expected) in cases {
            let (dir, store) = fresh_store().await;
            insert_running(&store, "s1").await;
            {
                let conn = Connection::open(dir.path().join("supervisor.db")).expect("open raw");
                conn.execute(
                    "UPDATE sessions SET session_launch = ?1",
                    rusqlite::params![corruption],
                )
                .expect("plant corruption");
            }
            let rendered = format!(
                "{:#}",
                store
                    .session("s1")
                    .await
                    .expect_err("an unusable row must not be handed out")
            );
            assert!(
                rendered.contains(expected) && rendered.contains("s1"),
                "the refusal must name the problem and the row: {rendered}"
            );
            // The bulk loader shares the decoder, but through a different
            // statement — the one a supervisor restart runs, where a
            // silently-dropped refusal would be worst.
            assert!(store.load_all().await.is_err());
        }
    }

    /// A legacy session's invocation that no longer parses as a command
    /// line must still LOAD, rather than being turned into a refusal by the
    /// `{cwd}` program check.
    ///
    /// That check only fires when `shell_words::split` succeeds AND the
    /// first element is the placeholder — a string that fails to parse at
    /// all (an unterminated quote, here) is left alone at decode time on
    /// purpose: restart never splits the stored invocation, and a create
    /// that copies it refuses it then. A row this build has always
    /// tolerated at load must keep loading; regressing that would turn an
    /// unrelated hand-edit into a session nobody can even list.
    #[farhelm_testtrace::test]
    async fn an_unparsable_stored_invocation_still_loads() {
        let (dir, store) = fresh_store().await;
        insert_running(&store, "s1").await;
        {
            let conn = Connection::open(dir.path().join("supervisor.db")).expect("open raw");
            conn.execute(
                "UPDATE sessions SET session_launch = ?1 WHERE id = 's1'",
                rusqlite::params![
                    serde_json::to_string(&legacy_launch(
                        "claude \"unterminated",
                        farhelm_proto::AgentKind::Generic,
                        None
                    ))
                    .unwrap()
                ],
            )
            .expect("plant an unparsable invocation");
        }
        let row = store
            .session("s1")
            .await
            .expect("an unparsable invocation must still load")
            .expect("the row is present");
        assert_eq!(row.invocation(), "claude \"unterminated");
        // The bulk loader shares the decoder; both readers must agree that
        // this row is tolerated, the same way the corruption matrix above
        // asserts both readers agree on what is REFUSED.
        assert!(store.load_all().await.is_ok());
    }

    /// New shell-placement refusals belong at save and spawn, rather than at
    /// database load. An older accepted quoted marker must leave all sessions
    /// listable while still refusing this command's next execution.
    #[farhelm_testtrace::test]
    async fn an_old_quoted_command_placeholder_remains_readable() {
        let (dir, store) = fresh_store().await;
        insert_running(&store, "s1").await;
        let command = farhelm_proto::session_launch::CommandLaunch {
            custom_agent: None,
            command: "agent '{cwd}'".into(),
            yolo: false,
            agent: None,
            resume: None,
        };
        assert!(
            command.validate_stored().is_ok(),
            "the fixture has the old shape"
        );
        assert!(command.validate().unwrap_err().contains("unquoted"));
        let launch = farhelm_proto::SessionLaunch::Command(command);
        let conn = Connection::open(dir.path().join("supervisor.db")).unwrap();
        conn.execute(
            "UPDATE sessions SET session_launch = ?1 WHERE id = 's1'",
            rusqlite::params![serde_json::to_string(&launch).unwrap()],
        )
        .unwrap();
        drop(conn);
        assert_eq!(store.session("s1").await.unwrap().unwrap().launch, launch);
        let rows = store.load_all().await.unwrap();
        assert!(
            rows.iter()
                .any(|row| row.id == "s1" && row.launch == launch)
        );
    }

    /// Why: one row that fails load-time validation fails the whole session load, and every new
    /// built-in agent type reserves a word that may already be some user's custom agent ID
    /// (`antigravity-acp` was the first). The reservation is a catalog-write rule; a stored
    /// launch carries the custom type and the ID in separate fields and must keep loading.
    ///
    /// Specified: rows whose stored launch is a custom agent's agent launch, or a command launch
    /// declaring that custom agent, with the ID `antigravity-acp`, load through `session` and
    /// `load_all` unchanged.
    #[farhelm_testtrace::test]
    async fn a_custom_agent_row_whose_id_became_a_built_in_word_still_loads() {
        let (dir, store) = fresh_store().await;
        insert_running(&store, "agent-form").await;
        insert_running(&store, "command-form").await;
        let reserved = "antigravity-acp";
        assert!(
            farhelm_proto::custom_agents::validate_id(reserved).is_err(),
            "premise: the ID is reserved for catalog writes"
        );
        let agent_form = farhelm_proto::SessionLaunch::Agent {
            selection: farhelm_proto::LaunchSelection {
                guarded_reviewer: None,
                custom_agent: Some(reserved.into()),
                permission_flags: None,
                harness: farhelm_proto::LaunchHarness::Custom,
                model: None,
                effort: None,
                permissions: Some(farhelm_proto::LaunchPermission::Yolo),
                wrapper_prefix: None,
                container: None,
                workspace_trust: None,
            },
            start: vec!["acme-code".into(), "{farhelm_args}".into()],
            resume: None,
            custom_reporting: Some(false),
        };
        let command_form =
            farhelm_proto::SessionLaunch::Command(farhelm_proto::session_launch::CommandLaunch {
                custom_agent: Some(reserved.into()),
                command: "acme-code {farhelm_args}".into(),
                yolo: true,
                agent: Some(farhelm_proto::LaunchHarness::Custom),
                resume: None,
            });
        let conn = Connection::open(dir.path().join("supervisor.db")).unwrap();
        for (id, launch) in [("agent-form", &agent_form), ("command-form", &command_form)] {
            conn.execute(
                "UPDATE sessions SET session_launch = ?1 WHERE id = ?2",
                rusqlite::params![serde_json::to_string(launch).unwrap(), id],
            )
            .unwrap();
        }
        drop(conn);
        assert_eq!(
            store.session("agent-form").await.unwrap().unwrap().launch,
            agent_form
        );
        let rows = store.load_all().await.expect("every row loads");
        for (id, launch) in [("agent-form", &agent_form), ("command-form", &command_form)] {
            assert!(
                rows.iter().any(|row| row.id == id && row.launch == *launch),
                "{id}"
            );
        }
    }

    /// A `{cwd}` element in an ARGUMENT slot — never `argv[0]` — is exactly
    /// what this feature exists to allow, so a row carrying one in both its
    /// invocation and its resume template must load cleanly through both
    /// readers, not merely fail to be refused. An overbroad refusal that
    /// matched the placeholder ANYWHERE in the vector, rather than only at
    /// slot 0, would pass every negative test above while still breaking
    /// every legitimate wrapper invocation — this is the test that would catch
    /// that mistake.
    #[farhelm_testtrace::test]
    async fn a_wrapper_shaped_session_row_loads_through_both_readers() {
        let (_dir, store) = fresh_store().await;
        let template = vec![
            "w".to_string(),
            "run".to_string(),
            crate::agent_kind::CWD_PLACEHOLDER.to_string(),
            "claude".to_string(),
            "--resume".to_string(),
            crate::agent_kind::CONVERSATION_PLACEHOLDER.to_string(),
        ];
        store
            .insert_session(
                StoredSession {
                    persistent_hook_setup: Default::default(),
                    setup_persistent_hooks_on_create: false,
                    conversation_source: None,
                    capture_ownership_version: 0,
                    omp_reporter_asset: None,
                    omp_launch_program: None,
                    launch_hooked: false,
                    tracking_skip: None,
                    handoff_marker_expected: false,
                    launch_boot_ended: false,
                    failed_before_host: false,
                    id: "s1".to_string(),
                    title: "s1".to_string(),
                    created_at: now_unix(),
                    last_activity_at: now_unix(),
                    last_work_started_at: 0,
                    creation_seq: 0,
                    cwd: "/tmp/work".to_string(),
                    launch: farhelm_proto::SessionLaunch::Legacy {
                        invocation: format!("w run {} claude", crate::agent_kind::CWD_PLACEHOLDER)
                            .to_string(),
                        agent_kind: farhelm_proto::AgentKind::Claude,
                        resume_template: Some(template.clone()),
                    },
                    terminal_address: "%0".to_string(),
                    terminal_kind: TerminalKind::Host,
                    outcome: LastOutcome::Running,
                    canonical_cwd: None,
                    captured_conversation: None,
                    agent_instance: None,
                    generation: 0,
                    launch_scoped: false,
                },
                None,
            )
            .await
            .expect("a wrapper-shaped row is a legal insert");

        let read = store
            .session("s1")
            .await
            .expect("read")
            .expect("row is present");
        assert_eq!(
            read.invocation(),
            format!("w run {} claude", crate::agent_kind::CWD_PLACEHOLDER)
        );
        assert_eq!(read.resume_template().as_deref(), Some(template.as_slice()));

        let loaded = store
            .load_all()
            .await
            .expect("the bulk loader must accept the same row")
            .into_iter()
            .find(|row| row.id == "s1")
            .expect("s1 is in the bulk load");
        assert_eq!(
            loaded.resume_template().as_deref(),
            Some(template.as_slice())
        );
    }

    /// An agent-kind column outside this build's vocabulary is refused
    /// rather than downgraded to `generic`, for the same no-guessing
    /// reason every other decoder here refuses: quietly dropping the
    /// integration would ALSO orphan whatever conversation identity sits
    /// in the very next column, turning a resumable session into an
    /// unresumable one with no error anywhere.
    #[farhelm_testtrace::test]
    async fn a_corrupt_agent_kind_is_refused_rather_than_defaulted() {
        let (dir, store) = fresh_store().await;
        insert_running(&store, "s1").await;
        {
            let conn = Connection::open(dir.path().join("supervisor.db")).expect("open raw");
            conn.execute(
                "UPDATE sessions SET session_launch = \
                 '{\"kind\":\"legacy\",\"invocation\":\"agent\",\"agent_kind\":\"gemini\",\"resume_template\":null}'",
                [],
            )
            .expect("plant corruption");
        }
        let rendered = format!(
            "{:#}",
            store
                .session("s1")
                .await
                .expect_err("an unrecognized kind must not be guessed at")
        );
        assert!(
            rendered.contains("gemini") && rendered.contains("s1"),
            "the refusal must name the problem and the row: {rendered}"
        );
    }

    /// A basis that matches a session with nothing captured — what
    /// `begin_relaunch`'s offer condition is checked against when a test
    /// exercises the generation mechanics rather than the conversation.
    fn uncaptured_basis() -> OfferBasis {
        OfferBasis {
            captured_conversation: None,
            capture_ownership_version: 0,
        }
    }

    fn claimed(decision: RelaunchDecision) -> RelaunchClaim {
        match decision {
            RelaunchDecision::Claimed(claim) => claim,
            other => panic!("expected a claimed generation, got {other:?}"),
        }
    }
    /// Restore the tmux-shaped terminal columns every schema before 34 had,
    /// undoing schema 34: `sessions.pane` (the column `terminal_address` was
    /// renamed from), and `tmux_name` on `sessions` and
    /// `create_reservations`, filled with `fh-<id>` as every build before 34
    /// wrote them.
    ///
    /// `sessions.parent`, which schema 45 dropped, comes back too, empty.
    /// Every schema from 10 to 44 had it, and the schema-34 rebuild copies it
    /// by name.
    ///
    /// A fixture built by downgrading a current database must hold them, or
    /// the schema-34 rung reads columns that are not there. `ALTER TABLE`
    /// cannot add the `UNIQUE` the real `sessions.tmux_name` had; nothing
    /// these fixtures check reads it, and the schema-34 rebuild drops it.
    fn restore_pre_v34_terminal_columns(conn: &Connection) {
        conn.execute_batch(
            "ALTER TABLE sessions RENAME COLUMN terminal_address TO pane;
             ALTER TABLE sessions ADD COLUMN parent TEXT;
             ALTER TABLE sessions ADD COLUMN tmux_name TEXT NOT NULL DEFAULT '';
             UPDATE sessions SET tmux_name = 'fh-' || id;
             ALTER TABLE create_reservations ADD COLUMN tmux_name TEXT NOT NULL DEFAULT '';
             UPDATE create_reservations SET tmux_name = 'fh-' || session_id;",
        )
        .expect("restore the pre-34 terminal columns");
    }

    /// Restore the two session columns every schema from v8 through v24 had
    /// and schema 25 drops (`source_profile_id`, `source_profile_name`).
    ///
    /// A fixture built by downgrading a current database to an older version
    /// must hold them, or the schema-25 rung's `DROP COLUMN` fails on a shape
    /// no real older database ever had.
    fn restore_pre_v25_session_profile_columns(conn: &Connection) {
        conn.execute_batch(
            "ALTER TABLE sessions ADD COLUMN source_profile_id TEXT;
             ALTER TABLE sessions ADD COLUMN source_profile_name TEXT;",
        )
        .expect("restore the historical profile snapshot columns");
    }

    /// Restore the four launch columns every schema before 26 had
    /// (`invocation`, `agent_kind`, `resume_template`, `launch`) from each
    /// row's `session_launch`, and drop that column, undoing schema 26.
    ///
    /// A fixture built by downgrading a current database must hold the old
    /// shape, or the schema-26 rung reads columns that are not there. Each
    /// launch maps back to what the previous release stored: an agent
    /// launch's commands without `{farhelm_args}` beside its selection, a
    /// command launch's command, a legacy launch's fields as they were.
    fn restore_pre_v26_launch_columns(conn: &Connection) {
        // These fixtures rewind a current database, unlike raw historical
        // schemas. Remove later additive columns so notification resolution,
        // hook policy, boot finality, the Codex pin and the terminal kind all
        // exercise real upgrades, and put back the tmux-shaped columns that
        // schema 34 replaced and the parent that schema 45 dropped.
        restore_pre_v34_terminal_columns(conn);
        conn.execute_batch("ALTER TABLE sessions DROP COLUMN terminal_kind; ALTER TABLE sessions DROP COLUMN codex_report_pin; ALTER TABLE sessions DROP COLUMN launch_boot_ended; ALTER TABLE sessions DROP COLUMN launch_hooked; ALTER TABLE session_notifications DROP COLUMN resolved_at;")
            .expect("restore pre-resolution notifications");
        let rows: Vec<(String, String)> = conn
            .prepare("SELECT id, session_launch FROM sessions")
            .unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        conn.execute_batch(
            "ALTER TABLE sessions ADD COLUMN invocation TEXT NOT NULL DEFAULT '';
             ALTER TABLE sessions ADD COLUMN agent_kind TEXT NOT NULL DEFAULT 'generic';
             ALTER TABLE sessions ADD COLUMN resume_template TEXT;
             ALTER TABLE sessions ADD COLUMN launch TEXT;",
        )
        .expect("restore the historical launch columns");
        let without_args = |argv: &[String]| -> Vec<String> {
            argv.iter()
                .filter(|element| *element != crate::agent_kind::FARHELM_ARGS_PLACEHOLDER)
                .cloned()
                .collect()
        };
        for (id, json) in rows {
            let launch: farhelm_proto::SessionLaunch = serde_json::from_str(&json).unwrap();
            let (invocation, template, selection) = match &launch {
                farhelm_proto::SessionLaunch::Agent {
                    selection,
                    start,
                    resume,
                    ..
                } => (
                    shell_words::join(without_args(start)),
                    resume.as_deref().map(without_args),
                    Some(serde_json::to_string(selection).unwrap()),
                ),
                farhelm_proto::SessionLaunch::Command(command) => {
                    (command.command.clone(), launch.resume_argv().unwrap(), None)
                }
                farhelm_proto::SessionLaunch::Legacy {
                    invocation,
                    resume_template,
                    ..
                } => (invocation.clone(), resume_template.clone(), None),
            };
            conn.execute(
                "UPDATE sessions SET invocation = ?2, agent_kind = ?3, resume_template = ?4, \
                 launch = ?5 WHERE id = ?1",
                rusqlite::params![
                    id,
                    invocation,
                    agent_kind_column(launch.agent_kind()),
                    template.map(|template| serde_json::to_string(&template).unwrap()),
                    selection,
                ],
            )
            .unwrap();
        }
        conn.execute_batch("ALTER TABLE sessions DROP COLUMN session_launch;")
            .expect("drop the launch column schema 26 added");
    }

    /// Spec: schema 25 drops a session's profile snapshot columns
    /// (`source_profile_id`, `source_profile_name`) and keeps everything else
    /// about the row, including one whose snapshot was set.
    ///
    /// Why: profiles were removed with no conversion (R-TJR3D), so the
    /// snapshot has nothing left to describe, but a session created from a profile is a live session the
    /// user still owns: the step must not lose it, its command, or its
    /// captured conversation along with the columns.
    #[farhelm_testtrace::test]
    async fn schema_25_drops_profile_snapshots_and_keeps_the_session() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db_path = dir.path().join("supervisor.db");
        let store = SessionStore::open(&db_path, true)
            .await
            .expect("create current db");
        insert_running(&store, "s1").await;
        let command = store
            .session("s1")
            .await
            .unwrap()
            .expect("the fixture session exists")
            .invocation();
        assert!(!command.is_empty(), "the fixture session has a command");
        drop(store);
        {
            let conn = Connection::open(&db_path).expect("open fixture");
            restore_pre_v26_launch_columns(&conn);
            restore_pre_v25_session_profile_columns(&conn);
            conn.execute_batch(
                "UPDATE sessions SET source_profile_id = 'p-1',
                                     source_profile_name = 'Reviewer',
                                     captured_conversation = 'conv-1'
                 WHERE id = 's1';
                 PRAGMA user_version = 24;",
            )
            .expect("plant a v24 row created from a profile");
        }

        let store = SessionStore::open(&db_path, true)
            .await
            .expect("migrate v24");
        let row = store
            .session("s1")
            .await
            .unwrap()
            .expect("the session survives");
        assert_eq!(row.captured_conversation.as_deref(), Some("conv-1"));
        assert_eq!(row.invocation(), command, "the session keeps its command");
        drop(store);
        let columns = columns_of(&db_path);
        assert!(
            !columns
                .iter()
                .any(|column| column.0 == "sessions" && column.1.starts_with("source_profile")),
            "schema 25 drops both snapshot columns: {columns:?}"
        );
    }

    /// Spec: a deleted fresh-checkout reservation's tombstone keeps its
    /// client identity's digest for both fresh-checkout encodings, the
    /// launch-kinds `github_checkout_v4` and the earlier `github_checkout_v3`,
    /// and for nothing else.
    ///
    /// Why: fresh-checkout reconciliation is asked with the identity alone,
    /// so without the digest a retry after Delete gets the generic
    /// no-snapshot refusal instead of "since been deleted", and a key reused
    /// by another request is no longer told so. Renaming the encoding once
    /// already dropped the digest for every new reservation; a pre-upgrade
    /// v3 row deleted after the upgrade must keep it too.
    #[farhelm_testtrace::test]
    fn tombstones_keep_the_identity_of_either_fresh_checkout_encoding() {
        for kind in ["github_checkout_v3", "github_checkout_v4"] {
            let fingerprint = serde_json::json!({
                "kind": kind,
                "checkout": {"client_identity": "request-a"},
            })
            .to_string();
            assert_eq!(
                tombstone_identity_digest(&tombstone_fingerprint(&fingerprint)),
                Some(identity_digest("request-a").as_str()),
                "{kind}"
            );
        }
        let ordinary = serde_json::json!(["session_launch_v1", null, "/w"]).to_string();
        assert_eq!(
            tombstone_identity_digest(&tombstone_fingerprint(&ordinary)),
            None
        );
    }

    /// `(id, invocation, agent_kind column, resume_template JSON, launch
    /// selection JSON)`, the planted shape of [`PreLaunchKindsRow`].
    type PlantedV25Row<'a> = (&'a str, &'a str, &'a str, Option<&'a str>, Option<String>);

    /// Plant the given rows' pre-schema-26 launch columns in a fresh
    /// database downgraded to schema 25, for the schema-26 rung's tests.
    ///
    /// Each entry is `(id, invocation, agent_kind column, resume_template
    /// JSON, launch selection JSON)`, written verbatim so a test can plant
    /// shapes the current write path can no longer produce.
    async fn plant_v25_launch_rows(db_path: &std::path::Path, rows: &[PlantedV25Row<'_>]) {
        let store = SessionStore::open(db_path, true)
            .await
            .expect("create current db");
        for (id, ..) in rows {
            insert_running(&store, id).await;
        }
        drop(store);
        let conn = Connection::open(db_path).expect("open fixture");
        restore_pre_v26_launch_columns(&conn);
        for (id, invocation, kind, template, selection) in rows {
            conn.execute(
                "UPDATE sessions SET invocation = ?2, agent_kind = ?3, resume_template = ?4, \
                 launch = ?5 WHERE id = ?1",
                rusqlite::params![id, invocation, kind, template, selection],
            )
            .expect("plant a v25 launch");
        }
        conn.execute_batch("PRAGMA user_version = 25;")
            .expect("mark the file schema 25");
    }

    /// Spec: schema 26 turns a row created from structured choices into an
    /// agent launch, with `{farhelm_args}` appended to its stored start and
    /// resume commands, and keeps every other row's command, kind and
    /// resume template as a legacy launch. The later permission migration
    /// classifies the omitted structured permission as YOLO.
    ///
    /// Why: this is the upgrade promise for sessions that are running when
    /// the release lands (R-H7DBX, R-XAK2B). A
    /// structured session must keep behaving exactly as before, which needs
    /// the placeholder where the old build injected its options; a typed
    /// command was never classified, so converting it to anything but
    /// legacy would invent a YOLO answer nobody gave. The helm's session
    /// cache applies the same rule, so the two must agree.
    #[farhelm_testtrace::test]
    async fn schema_26_converts_structured_rows_and_keeps_the_rest_legacy() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db_path = dir.path().join("supervisor.db");
        let selection = farhelm_proto::LaunchSelection {
            guarded_reviewer: None,
            custom_agent: None,
            permission_flags: None,
            harness: farhelm_proto::LaunchHarness::Codex,
            model: Some("gpt-x".to_string()),
            effort: None,
            permissions: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        };
        plant_v25_launch_rows(
            &db_path,
            &[
                (
                    "structured",
                    "codex -m gpt-x",
                    "codex",
                    Some(r#"["codex","-m","gpt-x","resume","{conversation}"]"#),
                    Some(serde_json::to_string(&selection).unwrap()),
                ),
                (
                    "typed",
                    "claude --model opus",
                    "claude",
                    Some(r#"["claude","--model","opus","--resume","{conversation}"]"#),
                    None,
                ),
            ],
        )
        .await;

        let store = SessionStore::open(&db_path, true)
            .await
            .expect("migrate v25");
        let structured = store.session("structured").await.unwrap().unwrap();
        let strings = |items: &[&str]| items.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(
            structured.launch,
            farhelm_proto::SessionLaunch::Agent {
                custom_reporting: None,
                selection: farhelm_proto::LaunchSelection {
                    permissions: Some(farhelm_proto::LaunchPermission::Yolo),
                    ..selection
                },
                start: strings(&["codex", "-m", "gpt-x", "{farhelm_args}"]),
                resume: Some(strings(&[
                    "codex",
                    "-m",
                    "gpt-x",
                    "resume",
                    "{conversation}",
                    "{farhelm_args}"
                ])),
            }
        );
        let typed = store.session("typed").await.unwrap().unwrap();
        assert_eq!(
            typed.launch,
            farhelm_proto::SessionLaunch::Legacy {
                invocation: "claude --model opus".to_string(),
                agent_kind: farhelm_proto::AgentKind::Claude,
                resume_template: Some(strings(&[
                    "claude",
                    "--model",
                    "opus",
                    "--resume",
                    "{conversation}"
                ])),
            }
        );
        drop(store);
        let columns = columns_of(&db_path);
        for retired in ["invocation", "agent_kind", "resume_template", "launch"] {
            assert!(
                !columns
                    .iter()
                    .any(|column| column.0 == "sessions" && column.1 == retired),
                "schema 26 drops `{retired}`: {columns:?}"
            );
        }
    }

    /// Spec: a structured row in a real schema-23 database (the frozen
    /// fixture, not one downgraded from today's schema) migrates all the way
    /// to an agent launch with `{farhelm_args}` appended to its stored start
    /// and resume commands.
    ///
    /// Why: the downgrade helper rebuilds the old columns from today's
    /// shapes, so it cannot catch a conversion that depends on how an older
    /// release actually stored a structured row; the frozen DDL is that
    /// release's own shape.
    #[farhelm_testtrace::test]
    async fn a_frozen_v23_structured_row_becomes_an_agent_launch() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("supervisor.db");
        let selection = farhelm_proto::LaunchSelection {
            guarded_reviewer: None,
            custom_agent: None,
            permission_flags: None,
            harness: farhelm_proto::LaunchHarness::Claude,
            model: None,
            effort: None,
            permissions: Some(farhelm_proto::LaunchPermission::Yolo),
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        };
        {
            let conn = Connection::open(&path).expect("create v23 fixture");
            conn.execute_batch(include_str!("../tests/fixtures/supervisor-v23.sql"))
                .expect("frozen v23 DDL");
            conn.execute(
                "INSERT INTO sessions
                 (id,title,cwd,invocation,tmux_name,pane,created_at,outcome_state,
                  agent_kind,resume_template,canonical_cwd,generation,launch_scoped,
                  session_token,creation_seq,last_activity_at,launch)
                 VALUES ('s1','s1','/work','claude --dangerously-skip-permissions','fh-s1','',
                         123,'exited','claude',
                         '[\"claude\",\"--dangerously-skip-permissions\",\"--resume\",\"{conversation}\"]',
                         '/work',1,1,'token-s1',1,125,?1)",
                rusqlite::params![serde_json::to_string(&selection).unwrap()],
            )
            .expect("seed a structured v23 row");
        }
        let store = SessionStore::open(&path, true).await.expect("migrate v23");
        let row = store.session("s1").await.unwrap().expect("row survives");
        let words = |items: &[&str]| items.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(
            row.launch,
            farhelm_proto::SessionLaunch::Agent {
                custom_reporting: None,
                selection,
                start: words(&["claude", "--dangerously-skip-permissions", "{farhelm_args}"]),
                resume: Some(words(&[
                    "claude",
                    "--dangerously-skip-permissions",
                    "--resume",
                    "{conversation}",
                    "{farhelm_args}"
                ])),
            }
        );
    }

    /// Spec: a row whose old launch columns do not decode fails the schema-26
    /// upgrade, naming the row, and leaves the file at schema 25.
    ///
    /// Why: the upgrade must not guess a launch for a row it cannot read,
    /// since a guessed legacy launch could resume or relaunch the wrong
    /// thing; the load path already refused such a row, so failing here
    /// strands nothing that used to open. The migration is one transaction,
    /// so the refusal must leave the old columns whole for a fixed build.
    #[farhelm_testtrace::test]
    async fn schema_26_refuses_a_row_it_cannot_decode_and_changes_nothing() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db_path = dir.path().join("supervisor.db");
        plant_v25_launch_rows(&db_path, &[("s1", "gemini", "gemini", None, None)]).await;

        let rendered = format!(
            "{:#}",
            SessionStore::open(&db_path, true)
                .await
                .expect_err("an unknown kind must fail the upgrade")
        );
        assert!(
            rendered.contains("s1") && rendered.contains("gemini"),
            "the refusal names the row and the problem: {rendered}"
        );
        let conn = Connection::open(&db_path).expect("reopen raw");
        let version: i64 = conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(version, 25, "the failed upgrade rolls back");
        let invocation: String = conn
            .query_row(
                "SELECT invocation FROM sessions WHERE id = 's1'",
                [],
                |row| row.get(0),
            )
            .expect("the old columns are still there");
        assert_eq!(invocation, "gemini");
    }

    /// Restore the profiles table that every schema from v8 through v14 had.
    ///
    /// These downgrade fixtures start from a current database, where the
    /// table is deliberately absent. Recreating the historical table is what
    /// makes their claimed old `user_version` truthful and exercises v15's
    /// unconditional drop rather than weakening that migration for malformed
    /// fixtures.
    fn restore_pre_v15_profiles_table(conn: &Connection) {
        conn.execute_batch(
            "CREATE TABLE profiles (
                 id              TEXT PRIMARY KEY,
                 name            TEXT NOT NULL,
                 invocation      TEXT NOT NULL,
                 agent_kind      TEXT NOT NULL,
                 resume_template TEXT
             ) STRICT;",
        )
        .expect("restore the historical profiles table");
    }
    /// Version 16 adds only the structured-origin snapshot. A real v15 row
    /// has no such fact to preserve, so migration must retain its launch
    /// bundle and leave the snapshot absent instead of trying to parse a raw
    /// command into newly invented composer choices; schema 26 then keeps
    /// such a row legacy, its command untouched.
    #[farhelm_testtrace::test]
    async fn schema_15_rows_gain_an_empty_structured_launch_snapshot() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db_path = dir.path().join("supervisor.db");
        {
            let conn = Connection::open(&db_path).expect("create v15 db");
            conn.execute_batch(V6_SCHEMA).expect("v6 schema");
            conn.execute_batch(
                "ALTER TABLE supervisor_meta ADD COLUMN host_identity TEXT;
                 ALTER TABLE sessions ADD COLUMN source_profile_id TEXT;
                 ALTER TABLE sessions ADD COLUMN source_profile_name TEXT;
                 CREATE TABLE profiles (
                     id TEXT PRIMARY KEY,
                     name TEXT NOT NULL,
                     invocation TEXT NOT NULL,
                     agent_kind TEXT NOT NULL,
                     resume_template TEXT
                 ) STRICT;
                 ALTER TABLE create_reservations
                     ADD COLUMN dedup_scope TEXT NOT NULL DEFAULT 'permanent';
                 ALTER TABLE sessions ADD COLUMN parent TEXT;
                 ALTER TABLE sessions ADD COLUMN session_token TEXT;
                 ALTER TABLE sessions ADD COLUMN creation_seq INTEGER;
                 ALTER TABLE supervisor_meta
                     ADD COLUMN last_creation_seq INTEGER NOT NULL DEFAULT 0;
                 ALTER TABLE sessions ADD COLUMN archived INTEGER NOT NULL DEFAULT 0;
                 ALTER TABLE sessions
                     ADD COLUMN last_activity_at INTEGER NOT NULL DEFAULT 0;
                 ALTER TABLE sessions ADD COLUMN conversation_source TEXT;
                 DROP TABLE profiles;",
            )
            .expect("bring fixture to the v15 table shape");
            conn.execute(
                "INSERT INTO sessions (
                     id, title, cwd, invocation, tmux_name, pane, created_at,
                     outcome_state, agent_kind, session_token, creation_seq,
                     last_activity_at
                 ) VALUES (
                     'old', 'old', '/work', 'agent --legacy', 'fh-old', '%0',
                     1700000000, 'running', 'generic', 'token', 1, 1700000000
                 )",
                [],
            )
            .expect("insert a v15 raw session");
            conn.pragma_update(None, "user_version", 15)
                .expect("stamp v15");
        }

        let store = SessionStore::open(&db_path, true)
            .await
            .expect("migrate v15");
        let row = store
            .session("old")
            .await
            .expect("read")
            .expect("row survives");
        assert_eq!(
            row.launch,
            legacy_launch("agent --legacy", farhelm_proto::AgentKind::Generic, None)
        );
        drop(store);

        let reopened = SessionStore::open(&db_path, true)
            .await
            .expect("reopen v16");
        assert_eq!(
            reopened
                .session("old")
                .await
                .expect("read")
                .expect("row")
                .launch,
            legacy_launch("agent --legacy", farhelm_proto::AgentKind::Generic, None),
            "reopening must retain the honest absence rather than filling it later"
        );
    }

    /// Version 17 seeds the authoritative work-start key without letting
    /// SQLite promote an overflowing multiplication to REAL.
    ///
    /// The four rows distinguish the source choice from the arithmetic:
    /// positive activity wins, nonpositive activity falls back to creation,
    /// and each integer boundary saturates while remaining an INTEGER.
    #[farhelm_testtrace::test]
    async fn schema_16_rows_seed_bounded_integer_work_start_keys() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db_path = dir.path().join("supervisor.db");
        let store = SessionStore::open(&db_path, true)
            .await
            .expect("fresh store");
        for (id, created_at, last_activity_at) in [
            ("activity", 8, 7),
            ("creation", 8, 0),
            ("high", 1, i64::MAX),
            ("low", i64::MIN, 0),
        ] {
            let mut row = launching_row(id);
            row.created_at = created_at;
            row.last_activity_at = last_activity_at;
            store
                .insert_session(row, None)
                .await
                .expect("insert migration fixture");
        }
        drop(store);
        {
            let conn = Connection::open(&db_path).expect("open raw v17 fixture");
            restore_pre_v26_launch_columns(&conn);
            restore_pre_v25_session_profile_columns(&conn);
            conn.execute_batch(
                "ALTER TABLE sessions DROP COLUMN last_work_started_at;
                 ALTER TABLE sessions DROP COLUMN fresh_checkout_id;
                 ALTER TABLE sessions DROP COLUMN capture_ownership_version;
                 ALTER TABLE sessions DROP COLUMN omp_reporter_asset;
                 ALTER TABLE sessions DROP COLUMN omp_launch_program;
                 ALTER TABLE working_copies DROP COLUMN root_birth_ns;
                 ALTER TABLE working_copies DROP COLUMN path_birth_ns;
                 DROP TABLE working_copies;
                 DROP TABLE working_copy_members;
                 ALTER TABLE sessions ADD COLUMN archived INTEGER NOT NULL DEFAULT 0;
                 ALTER TABLE sessions ADD COLUMN captured_record TEXT;
                 ALTER TABLE sessions ADD COLUMN capture_ambiguous INTEGER NOT NULL DEFAULT 0;
                 ALTER TABLE sessions ADD COLUMN first_input_at INTEGER;
                 PRAGMA user_version = 16;",
            )
            .expect("remove the v17, v18, v19, and v20 additions from the fixture");
        }

        let migrated = SessionStore::open(&db_path, true)
            .await
            .expect("migrate v16");
        for (id, expected) in [
            ("activity", 7_000),
            ("creation", 8_000),
            ("high", i64::MAX),
            ("low", i64::MIN),
        ] {
            assert_eq!(
                migrated
                    .session(id)
                    .await
                    .expect("read migrated row")
                    .expect("row survives")
                    .last_work_started_at,
                expected,
                "migration seed for {id}"
            );
        }
        let conn = Connection::open(&db_path).expect("inspect storage classes");
        let non_integers: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sessions WHERE typeof(last_work_started_at) != 'integer'",
                [],
                |row| row.get(0),
            )
            .expect("inspect migrated keys");
        assert_eq!(
            non_integers, 0,
            "every saturated key stays an SQLite INTEGER"
        );
    }

    /// The v12-to-v13 migration gives every preexisting row a
    /// `last_activity_at` equal to its own `created_at`.
    ///
    /// The backfill is the whole point of the step. A column left at its
    /// `DEFAULT 0` would not be misread — 0 is the wire's "unknown, fall
    /// back to `created_at`" — but it would leave this build emitting that
    /// compatibility sentinel about rows it owns and knows the answer for,
    /// so every consumer would go on applying a rule that exists for
    /// senders older than the field. Seeding from creation says the same
    /// thing a brand-new session's row says — "nothing has been observed
    /// here yet" — which is the truthful historical value for a row
    /// written by a build that never looked.
    ///
    /// SEVERAL rows with distinct creation times, because the bug the
    /// backfill can most easily grow is a per-table constant rather than a
    /// per-row copy — an `UPDATE` seeded from a scalar subquery, or from
    /// "now", would satisfy a single-row fixture perfectly while collapsing
    /// every real user's list into one indistinguishable timestamp. And
    /// reopened afterwards, because a migration that is replayed rather
    /// than recorded would recompute the same values and hide that
    /// `user_version` never moved.
    #[farhelm_testtrace::test]
    async fn schema_12_rows_backfill_last_activity_from_created_at() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db_path = dir.path().join("supervisor.db");
        let store = SessionStore::open(&db_path, true)
            .await
            .expect("create current db");
        // Distinct, and distinct by more than a second, so no two rows can
        // pass by coincidence of a shared clock read.
        let creations: Vec<(String, i64)> = (0..4)
            .map(|index| (format!("s{index}"), 1_700_000_000 + index * 3_600))
            .collect();
        for (id, created_at) in &creations {
            store
                .insert_session(
                    StoredSession {
                        conversation_source: None,
                        capture_ownership_version: 0,
                        omp_reporter_asset: None,
                        omp_launch_program: None,
                        launch_hooked: false,
                        tracking_skip: None,
                        handoff_marker_expected: false,
                        launch_boot_ended: false,
                        failed_before_host: false,
                        created_at: *created_at,
                        last_activity_at: *created_at,
                        last_work_started_at: 0,
                        ..launching_row(id)
                    },
                    None,
                )
                .await
                .expect("insert a pre-migration row");
        }
        drop(store);

        let conn = Connection::open(&db_path).expect("open fixture");
        restore_pre_v15_profiles_table(&conn);
        // Reverse every later schema change, including removed columns.
        // Version 12 still had archived, while activity, provenance, launch
        // metadata and work-start ordering all arrived later.
        restore_pre_v26_launch_columns(&conn);
        restore_pre_v25_session_profile_columns(&conn);
        conn.execute_batch(
            "ALTER TABLE sessions DROP COLUMN last_activity_at;
             ALTER TABLE sessions DROP COLUMN conversation_source;
             ALTER TABLE sessions DROP COLUMN launch;
             ALTER TABLE sessions DROP COLUMN last_work_started_at;
             ALTER TABLE sessions DROP COLUMN fresh_checkout_id;
             ALTER TABLE sessions DROP COLUMN capture_ownership_version;
             ALTER TABLE sessions DROP COLUMN omp_reporter_asset;
             ALTER TABLE sessions DROP COLUMN omp_launch_program;
             ALTER TABLE working_copies DROP COLUMN root_birth_ns;
             ALTER TABLE working_copies DROP COLUMN path_birth_ns;
             DROP TABLE working_copies;
             DROP TABLE working_copy_members;
             ALTER TABLE sessions ADD COLUMN archived INTEGER NOT NULL DEFAULT 0;
             ALTER TABLE sessions ADD COLUMN captured_record TEXT;
             ALTER TABLE sessions ADD COLUMN capture_ambiguous INTEGER NOT NULL DEFAULT 0;
             ALTER TABLE sessions ADD COLUMN first_input_at INTEGER;
             PRAGMA user_version = 12;",
        )
        .expect("downgrade the fixture to the pre-activity schema");
        drop(conn);

        let migrated = SessionStore::open(&db_path, true)
            .await
            .expect("migrate v12");
        for (id, created_at) in &creations {
            let row = migrated.session(id).await.unwrap().unwrap();
            assert_eq!(
                row.last_activity_at, *created_at,
                "{id} must inherit ITS OWN creation time, not the column default and not \
                 another row's"
            );
            assert_ne!(row.last_activity_at, 0);
        }
        drop(migrated);

        // Reopened: the backfill has to be a committed one-time step, not
        // something the ladder redoes on every open.
        let reopened = SessionStore::open(&db_path, true)
            .await
            .expect("reopen the migrated db");
        for (id, created_at) in &creations {
            assert_eq!(
                reopened
                    .session(id)
                    .await
                    .unwrap()
                    .unwrap()
                    .last_activity_at,
                *created_at,
                "{id}'s backfilled value must be durable"
            );
        }
    }

    /// The v13-to-v14 migration adds `conversation_source` with no
    /// backfill, unlike v12-to-v13's `last_activity_at` — and the absence
    /// of a backfill step is itself the thing worth pinning. Every
    /// preexisting row's `conversation_source` is already correctly `NULL`
    /// under the schema's OWN meaning ("whatever `captured_conversation`
    /// holds came from the scan, or nothing is claimed"): a row written by
    /// a build that predates reports has, by construction, never been
    /// reported to, so the column's bare `ADD COLUMN` default already says
    /// the true thing with no `UPDATE` required.
    ///
    /// Scope, so nobody reads more into it: this test looks only at ROW
    /// VALUES on the migrated side, and never at a fresh database. That the
    /// migrated column and the freshly-created one agree on name, type and
    /// declaration is `migrated_and_fresh_schemas_agree`'s job — it
    /// compares the two schemas directly, and it is where a divergence
    /// would be caught.
    #[farhelm_testtrace::test]
    async fn schema_13_rows_get_a_null_conversation_source() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db_path = dir.path().join("supervisor.db");
        let store = SessionStore::open(&db_path, true)
            .await
            .expect("create current db");
        insert_running(&store, "s1").await;
        // A row that HAS a captured conversation, not only a bare one: the
        // migration must not, say, mistake a populated `captured_
        // conversation` for evidence that a report must have produced it.
        store
            .conn
            .call("seed historical identity", |conn| {
                conn.execute(
                    "UPDATE sessions SET captured_conversation = ?1 WHERE id = 's1'",
                    ["conv-a"],
                )?;
                Ok(())
            })
            .await
            .expect("seed historical identity without report provenance");
        drop(store);

        let conn = Connection::open(&db_path).expect("open fixture");
        restore_pre_v15_profiles_table(&conn);
        // Remove every column added after v13 before replaying the ladder.
        // Leaving a work-start or checkout-origin column behind would make its own
        // migration fail on a duplicate instead of exercising provenance.
        // Restore archived as well so its later removal sees the old shape.
        restore_pre_v26_launch_columns(&conn);
        restore_pre_v25_session_profile_columns(&conn);
        conn.execute_batch(
            "ALTER TABLE sessions DROP COLUMN conversation_source;
             ALTER TABLE sessions DROP COLUMN launch;
             ALTER TABLE sessions DROP COLUMN last_work_started_at;
             ALTER TABLE sessions DROP COLUMN fresh_checkout_id;
             ALTER TABLE sessions DROP COLUMN capture_ownership_version;
             ALTER TABLE sessions DROP COLUMN omp_reporter_asset;
             ALTER TABLE sessions DROP COLUMN omp_launch_program;
             ALTER TABLE working_copies DROP COLUMN root_birth_ns;
             ALTER TABLE working_copies DROP COLUMN path_birth_ns;
             DROP TABLE working_copies;
             DROP TABLE working_copy_members;
             ALTER TABLE sessions ADD COLUMN archived INTEGER NOT NULL DEFAULT 0;
             ALTER TABLE sessions ADD COLUMN captured_record TEXT;
             ALTER TABLE sessions ADD COLUMN capture_ambiguous INTEGER NOT NULL DEFAULT 0;
             ALTER TABLE sessions ADD COLUMN first_input_at INTEGER;
             PRAGMA user_version = 13;",
        )
        .expect("downgrade the fixture to the pre-report schema");
        drop(conn);

        let migrated = SessionStore::open(&db_path, true)
            .await
            .expect("migrate v13");
        let row = migrated.session("s1").await.unwrap().unwrap();
        assert_eq!(row.conversation_source, None);
        assert_eq!(
            row.captured_conversation.as_deref(),
            Some("conv-a"),
            "the migration must preserve a pre-existing scan claim untouched"
        );

        // Reopened, like the v12-to-v13 test: a migration step must be a
        // committed one-time change, not something replayed on every open.
        let reopened = SessionStore::open(&db_path, true)
            .await
            .expect("reopen the migrated db");
        assert_eq!(
            reopened
                .session("s1")
                .await
                .unwrap()
                .unwrap()
                .conversation_source,
            None
        );
    }

    /// PLAN_M3.md items 4 and 9: a restart's new generation reopens a
    /// terminal outcome — the one write in this module allowed to — and
    /// takes the previous run's whole description with it, while handing
    /// that description back so a failed relaunch can put it right back.
    ///
    /// The stop annotation is the clause that matters most: R-CZ0W6 makes
    /// it durable session metadata, and item 4 says a SUCCESSFUL restart is
    /// what clears it. Clearing it here and RETURNING it is what makes
    /// "only a successful one" enforceable rather than merely intended (see
    /// `abort_relaunch`'s own test below).
    ///
    /// The terminal address is emptied for a reason a later reload depends
    /// on: a crash between this commit and the launch's confirmation must
    /// leave the exact shape reload already reconciles (a `launching` row
    /// with no address), not one claiming a terminal the new run may never
    /// get.
    #[farhelm_testtrace::test]
    async fn a_relaunch_generation_reopens_a_stopped_session_and_clears_its_annotation() {
        let (_dir, store) = fresh_store().await;
        insert_running(&store, "s1").await;
        store
            .transition("s1", 0, Transition::StopRequested)
            .await
            .expect("stop intent");
        store
            .transition(
                "s1",
                0,
                Transition::StopCompleted {
                    stopped_before_start: false,
                    exit_code: Some(0),
                },
            )
            .await
            .expect("stop outcome");
        let stopped = store.session("s1").await.expect("read").expect("present");
        let annotated = LastOutcome::Exited {
            exit_code: Some(0),
            annotation: Some(farhelm_proto::STOP_ANNOTATION.to_string()),
        };
        assert_eq!(stopped.outcome, annotated);

        let claim = claimed(
            store
                .begin_relaunch("s1", uncaptured_basis(), false)
                .await
                .expect("begin relaunch"),
        );
        assert_eq!(claim.generation, 1, "generations count launches from zero");
        assert_eq!(
            claim.prior.outcome, annotated,
            "the prior run is handed back verbatim, which is what makes it restorable"
        );
        assert_eq!(claim.prior.terminal_address, stopped.terminal_address);

        let relaunching = store.session("s1").await.expect("read").expect("present");
        assert_eq!(relaunching.outcome, LastOutcome::Launching);
        assert_eq!(relaunching.terminal_address, "");
        assert_eq!(relaunching.generation, 1);
        // Everything describing the SESSION rather than the run is
        // untouched — a relaunched session is still the same session.
        assert_eq!(relaunching.invocation(), stopped.invocation());
        assert_eq!(relaunching.agent_kind(), stopped.agent_kind());
    }

    /// Exhaustion of launch numbers must leave the running session intact.
    /// Even a file the backup never saw can reserve the last number.
    #[farhelm_testtrace::test]
    async fn a_relaunch_generation_cannot_wrap_or_move_the_row_on_overflow() {
        let (_dir, store) = fresh_store().await;
        insert_running(&store, "s1").await;
        let before = store.session("s1").await.unwrap().unwrap();
        assert!(
            store
                .begin_relaunch_named(
                    "s1",
                    uncaptured_basis(),
                    false,
                    false,
                    None,
                    None,
                    Some(i64::MAX)
                )
                .await
                .unwrap_err()
                .to_string()
                .contains("no higher launch number")
        );
        let after = store.session("s1").await.unwrap().unwrap();
        assert_eq!(before.generation, after.generation);
        assert_eq!(before.outcome, after.outcome);
        assert_eq!(before.terminal_address, after.terminal_address);
    }

    /// A named restart without a replacement report cannot leave plain Restart aimed at the
    /// previous conversation. Withdrawal belongs to the generation transaction,
    /// while a proven pre-spawn abort must recover the exact old capture.
    #[farhelm_testtrace::test]
    async fn named_relaunch_clears_capture_and_definitive_abort_restores_it() {
        let (_dir, store) = fresh_store().await;
        let mut row = launching_row("named");
        row.captured_conversation = Some("old-conversation".into());
        row.conversation_source = Some("hook".into());
        row.capture_ownership_version = 1;
        store.insert_session(row, None).await.unwrap();
        let before = store.session("named").await.unwrap().unwrap();
        assert_eq!(
            before.captured_conversation.as_deref(),
            Some("old-conversation")
        );
        let claim = claimed(
            store
                .begin_relaunch_named(
                    "named",
                    OfferBasis {
                        captured_conversation: before.captured_conversation.clone(),
                        capture_ownership_version: before.capture_ownership_version,
                    },
                    false,
                    true,
                    None,
                    None,
                    None,
                )
                .await
                .unwrap(),
        );
        let cleared = store.session("named").await.unwrap().unwrap();
        assert_eq!(cleared.generation, claim.generation);
        assert_eq!(cleared.captured_conversation, None);
        assert_eq!(cleared.conversation_source, None);
        assert_eq!(cleared.capture_ownership_version, 0);
        assert!(
            store
                .abort_relaunch("named", claim.generation, &claim.prior)
                .await
                .unwrap()
        );
        let restored = store.session("named").await.unwrap().unwrap();
        assert_eq!(restored.captured_conversation, before.captured_conversation);
        assert_eq!(restored.conversation_source, before.conversation_source);
        assert_eq!(
            restored.capture_ownership_version,
            before.capture_ownership_version
        );
        assert_eq!(
            restored.generation, claim.generation,
            "abort never rolls back the generation fence"
        );
    }

    /// Item 4's other half, and the contract this PR itself documented: a
    /// relaunch that fails before touching anything external puts the
    /// previous run's outcome back, annotation included. Without the
    /// restore, opening the generation up front — which the crash-ordering
    /// rule requires — would silently destroy the very metadata R-CZ0W6
    /// calls durable.
    #[farhelm_testtrace::test]
    async fn aborting_a_relaunch_restores_the_outcome_it_replaced() {
        let (_dir, store) = fresh_store().await;
        insert_running(&store, "s1").await;
        store
            .transition("s1", 0, Transition::StopRequested)
            .await
            .expect("stop intent");
        store
            .transition(
                "s1",
                0,
                Transition::StopCompleted {
                    stopped_before_start: false,
                    exit_code: Some(3),
                },
            )
            .await
            .expect("stop outcome");

        let claim = claimed(
            store
                .begin_relaunch("s1", uncaptured_basis(), false)
                .await
                .expect("begin relaunch"),
        );
        assert!(
            store
                .abort_relaunch("s1", claim.generation, &claim.prior)
                .await
                .expect("abort"),
        );
        let restored = store.session("s1").await.expect("read").expect("present");
        assert_eq!(restored.outcome, claim.prior.outcome);
        assert_eq!(restored.terminal_address, claim.prior.terminal_address);
        assert_eq!(
            restored.generation, claim.generation,
            "the generation is monotonic and never rolled back: a reused number is exactly \
             what would let stale evidence land on a future launch"
        );
    }

    /// An abort must never step on a LATER restart that has already claimed
    /// the session: by then the newer generation's outcome is the truth,
    /// and this one's prior run is ancient history.
    #[farhelm_testtrace::test]
    async fn aborting_a_superseded_relaunch_changes_nothing() {
        let (_dir, store) = fresh_store().await;
        insert_running(&store, "s1").await;
        let first = claimed(
            store
                .begin_relaunch("s1", uncaptured_basis(), false)
                .await
                .expect("first"),
        );
        let second = claimed(
            store
                .begin_relaunch("s1", uncaptured_basis(), false)
                .await
                .expect("second"),
        );
        assert_eq!(second.generation, first.generation + 1);

        assert!(
            !store
                .abort_relaunch("s1", first.generation, &first.prior)
                .await
                .expect("abort"),
            "the older restart no longer owns this session"
        );
        let row = store.session("s1").await.expect("read").expect("present");
        assert_eq!(row.outcome, LastOutcome::Launching);
        assert_eq!(row.generation, second.generation);
    }

    /// PLAN_M3.md item 10's `launch_scoped` column, on the side no other
    /// test in this module reaches: every other fixture here inserts with
    /// `launch_scoped: false` (systemd-scope availability is host-
    /// dependent, and this module's tests must pass with no user manager
    /// present), so the `true` side of the column has never round-tripped
    /// through an insert-and-read-back at the store level. Pins that a row
    /// created scoped actually reports scoped, both from the immediate
    /// `session` lookup and from `load_all`'s independent read path.
    /// Neither read checks whether any unit currently exists — the column
    /// records which mechanism the launch SELECTED, and preserving that
    /// recorded selection is what lets a later stop, delete, or restart
    /// reap through the scope the launch actually ran under.
    #[farhelm_testtrace::test]
    async fn launch_scoped_true_round_trips_through_insert_and_reload() {
        let (_dir, store) = fresh_store().await;
        insert_running_with_scope(&store, "s1", true).await;

        let read_back = store.session("s1").await.expect("read").expect("present");
        assert!(
            read_back.launch_scoped,
            "a session inserted with launch_scoped = true must report true immediately"
        );

        let rows = store.load_all().await.expect("load");
        assert!(
            rows.iter()
                .find(|r| r.id == "s1")
                .expect("present")
                .launch_scoped,
            "and must still report true through load_all's independent read path"
        );
    }

    /// The re-decide half of PLAN_M3.md item 10, in both directions: a
    /// relaunch's `scope_available` argument is the new launch's own choice,
    /// not a carry-over of the previous launch's own selection, because a
    /// session started without a scope gets one at its Restart (see
    /// `begin_relaunch`'s docs).
    ///
    /// The scoped-to-unscoped case pins only that the store records the
    /// answer it is given. On Linux a Restart without a usable user manager
    /// is refused before it gets here.
    #[farhelm_testtrace::test]
    async fn a_relaunch_re_decides_launch_scoped_from_the_current_probe() {
        let (_dir, store) = fresh_store().await;

        // One case per direction the caller's answer can differ from the
        // prior launch's.
        for (id, prior_scoped, probe_scoped) in
            [("was-scoped", true, false), ("was-unscoped", false, true)]
        {
            insert_running_with_scope(&store, id, prior_scoped).await;
            let claim = claimed(
                store
                    .begin_relaunch(id, uncaptured_basis(), probe_scoped)
                    .await
                    .expect("begin relaunch"),
            );
            assert_eq!(
                claim.prior.scoped, prior_scoped,
                "{id}: the prior run's own record must keep its original selection"
            );
            assert_eq!(
                claim.scoped, probe_scoped,
                "{id}: the new generation must take the current probe's answer, not inherit \
                 the prior claim"
            );
            let relaunched = store.session(id).await.expect("read").expect("present");
            assert_eq!(
                relaunched.launch_scoped, probe_scoped,
                "{id}: the stored row must reflect the re-decided selection"
            );
        }
    }

    /// `abort_relaunch` restores everything item 4 promises the prior run
    /// gets back — [`PriorRun::scoped`]'s own docs call the scope
    /// selection out by name, alongside the terminal address and the outcome, as
    /// something a failed restart must not leave describing an abandoned
    /// generation's claim. Every OTHER abort test in this module begins
    /// and ends at `launch_scoped = false`, so the restore had never been
    /// asserted for a `true` prior value, nor in either direction of a
    /// flip.
    #[farhelm_testtrace::test]
    async fn aborting_a_relaunch_restores_the_prior_scope_selection() {
        let (_dir, store) = fresh_store().await;

        // Both flip directions: an aborted relaunch must hand back exactly
        // the selection the prior run recorded, whichever way the attempt
        // had re-decided it.
        for (id, prior_scoped, attempted_scoped) in
            [("was-scoped", true, false), ("was-unscoped", false, true)]
        {
            insert_running_with_scope(&store, id, prior_scoped).await;
            let claim = claimed(
                store
                    .begin_relaunch(id, uncaptured_basis(), attempted_scoped)
                    .await
                    .expect("begin relaunch"),
            );
            assert_eq!(
                claim.scoped, attempted_scoped,
                "{id}: sanity — the relaunch must have flipped the selection before the abort"
            );
            assert!(
                store
                    .abort_relaunch(id, claim.generation, &claim.prior)
                    .await
                    .expect("abort"),
            );
            let restored = store.session(id).await.expect("read").expect("present");
            assert_eq!(
                restored.launch_scoped, prior_scoped,
                "{id}: abort must restore the pre-relaunch scope selection"
            );
        }
    }

    /// The generation fence, from the side that matters most: an observer
    /// holding a pre-restart view of a session must not be able to record
    /// the OLD run's exit against the new one. That is not hypothetical —
    /// it is precisely what a `ListSessions` pass does when it clones an
    /// entry, reads its terminal, and comes back after a restart replaced
    /// the terminal it was asking about.
    #[farhelm_testtrace::test]
    async fn a_stale_generations_observation_is_dropped() {
        let (_dir, store) = fresh_store().await;
        insert_running(&store, "s1").await;
        let claim = claimed(
            store
                .begin_relaunch("s1", uncaptured_basis(), false)
                .await
                .expect("begin relaunch"),
        );
        store
            .transition(
                "s1",
                claim.generation,
                Transition::ConfirmRunning {
                    address: "%7".to_string(),
                },
            )
            .await
            .expect("confirm the new launch");

        let committed = store
            .transition(
                "s1",
                0,
                Transition::ObservedExit {
                    stopped_before_start: false,
                    exit_code: Some(9),
                },
            )
            .await
            .expect("stale observation")
            .expect("the row exists");
        assert_eq!(
            committed,
            LastOutcome::Running,
            "the stale observation is dropped, and the caller is told what is actually true"
        );
        let row = store.session("s1").await.expect("read").expect("present");
        assert_eq!(row.outcome, LastOutcome::Running);
        assert_eq!(row.terminal_address, "%7");
    }

    /// A relaunch keeps the stored identity and its source, because every
    /// restart's replacement process re-enters exactly that conversation.
    ///
    /// Why: a restart that cleared the identity would leave the resumed
    /// process unattributed until it reported again, and Restart would read
    /// as unavailable for a session that is running the very conversation
    /// it captured.
    #[farhelm_testtrace::test]
    async fn a_relaunch_keeps_the_captured_identity_and_its_source() {
        let (_dir, store) = fresh_store().await;
        insert_running(&store, "s1").await;
        store
            .record_reported_conversation("s1", 0, "conv-1")
            .await
            .expect("capture");

        claimed(
            store
                .begin_relaunch(
                    "s1",
                    OfferBasis {
                        captured_conversation: Some("conv-1".to_string()),
                        capture_ownership_version: 0,
                    },
                    false,
                )
                .await
                .expect("begin relaunch"),
        );
        let row = store.session("s1").await.expect("read").expect("present");
        assert_eq!(row.captured_conversation.as_deref(), Some("conv-1"));
        assert_eq!(
            row.conversation_source.as_deref(),
            Some("hook"),
            "a relaunch must not disturb the source of the identity it is resuming"
        );
    }

    /// The offer condition, which is what makes "validate the offer, then
    /// relaunch" atomic rather than merely sequential: a capture that
    /// commits between the two turns the claim into a refusal instead of
    /// relaunching against an identity the caller never validated.
    #[farhelm_testtrace::test]
    async fn a_capture_landing_mid_restart_refuses_the_generation() {
        let (_dir, store) = fresh_store().await;
        insert_running(&store, "s1").await;
        // What the restart handler validated against.
        let basis = uncaptured_basis();
        // ...and what capture committed in between.
        store
            .record_reported_conversation("s1", 0, "conv-1")
            .await
            .expect("capture");

        assert_eq!(
            store
                .begin_relaunch("s1", basis, false)
                .await
                .expect("begin relaunch"),
            RelaunchDecision::OfferChanged
        );
        let row = store.session("s1").await.expect("read").expect("present");
        assert_eq!(
            row.generation, 0,
            "a refused claim writes nothing at all, generation included"
        );
        assert_eq!(row.outcome, LastOutcome::Running);
    }

    /// A prompt in the same Grok conversation doesn't cost the user their Restart. Specified: a claim made against an
    /// earlier selection time opens the launch and keeps the newer stored value. One made against another UUID or path,
    /// a target that has lost its readiness, or another ownership version refuses and writes nothing.
    ///
    /// Why: Restart stops Grok before it makes this claim. A prompt that lands in between moves the time, and a refusal
    /// would leave the session stopped although the conversation is the one the user was offered (R-8G7M0).
    #[farhelm_testtrace::test]
    async fn a_prompt_in_the_same_grok_conversation_keeps_the_restart() {
        let locator = |id: &str, file: &str, seconds: i64, resumable: bool| {
            format!(
                r#"grok:{{"version":1,"session_id":"{id}","session_file":"/tmp/{file}/updates.jsonl","selected_at":{{"seconds":{seconds},"fraction":""}},"resumable":{resumable}}}"#
            )
        };
        let (_dir, store) = fresh_store().await;
        insert_running(&store, "s1").await;
        let stored = locator("g-1", "g-1", 20, true);
        store
            .record_reported_conversation("s1", 0, &stored)
            .await
            .expect("the prompt's report");
        let row = store.session("s1").await.unwrap().unwrap();
        let version = row.capture_ownership_version;
        let claim = |was: String, capture_ownership_version| {
            store.begin_relaunch(
                "s1",
                OfferBasis {
                    captured_conversation: Some(was),
                    capture_ownership_version,
                },
                false,
            )
        };
        for (was, version) in [
            (locator("g-2", "g-1", 10, true), version),
            (locator("g-1", "g-2", 10, true), version),
            (locator("g-1", "g-1", 10, false), version),
            (locator("g-1", "g-1", 10, true), version + 1),
        ] {
            assert_eq!(
                claim(was.clone(), version).await.unwrap(),
                RelaunchDecision::OfferChanged,
                "{was}"
            );
        }
        assert_eq!(store.session("s1").await.unwrap().unwrap().generation, 0);

        claimed(
            claim(locator("g-1", "g-1", 10, true), version)
                .await
                .unwrap(),
        );
        let row = store.session("s1").await.unwrap().unwrap();
        assert_eq!(row.generation, 1);
        assert_eq!(row.captured_conversation, Some(stored));
    }

    /// An `Error` row — a launch that never execed — reopens too, and its
    /// detail goes with the generation that replaced it. Without this, a
    /// session whose first launch was a typo would keep reporting that
    /// typo's errno forever, even after a restart fixed it (M3 acceptance
    /// 4: "after a successful restart the error is gone").
    #[farhelm_testtrace::test]
    async fn a_relaunch_generation_clears_a_previous_launch_error() {
        let (_dir, store) = fresh_store().await;
        insert_running(&store, "s1").await;
        force_outcome(
            &store,
            "s1",
            &LastOutcome::Error {
                detail: "exec_failed argv0=/nope errno=2".to_string(),
            },
        );

        claimed(
            store
                .begin_relaunch("s1", uncaptured_basis(), false)
                .await
                .expect("begin relaunch"),
        );
        let row = store.session("s1").await.expect("read").expect("present");
        assert_eq!(row.outcome, LastOutcome::Launching);
    }

    /// A restart racing a delete must not resurrect the session: with no
    /// row left, the generation cannot be opened at all, and the caller is
    /// expected to abandon the relaunch rather than recreate what the user
    /// threw away.
    #[farhelm_testtrace::test]
    async fn a_relaunch_generation_refuses_a_deleted_session() {
        let (_dir, store) = fresh_store().await;
        assert_eq!(
            store
                .begin_relaunch("gone", uncaptured_basis(), false)
                .await
                .expect("begin relaunch"),
            RelaunchDecision::Gone
        );
        assert!(store.session("gone").await.expect("read").is_none());
    }

    /// The full migration ladder preserves a version-7 session while
    /// removing the obsolete profile catalog at version 15.
    ///
    /// `migrated_and_fresh_schemas_agree` compares an EMPTY migrated
    /// database against a fresh one, which cannot distinguish "preserves
    /// the rows it never mentions" from "tolerates a table with no rows".
    /// This is the shape a real upgrading host has: sessions already
    /// running, created by a build that had no catalog at all.
    ///
    /// This matters because the ladder still passes through the historical
    /// version-8 catalog shape before version 15 drops it, and the
    /// version-8 source columns before version 25 drops them. The session's
    /// other metadata must survive every transition; its running outcome
    /// becomes interrupted at schema 42, as every live tmux row's does.
    #[farhelm_testtrace::test]
    async fn the_full_migration_preserves_v7_sessions_and_drops_the_catalog() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("supervisor.db");
        plant_v7_database(&path, "s1");

        let store = SessionStore::open(&path, true).await.expect("migrate");
        let rows = store.load_all().await.expect("load");
        assert_eq!(rows.len(), 1, "the migration must preserve every session");
        assert_eq!(rows[0].id, "s1");
        assert_eq!(rows[0].title, "title-s1");
        assert_eq!(rows[0].invocation(), "claude");
        assert_eq!(rows[0].agent_kind(), farhelm_proto::AgentKind::Claude);
        assert_eq!(rows[0].outcome, LastOutcome::Interrupted);
        let conn = Connection::open(&path).expect("inspect migrated schema");
        let profile_tables: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_schema WHERE type = 'table' AND name = 'profiles'",
                [],
                |row| row.get(0),
            )
            .expect("inspect table list");
        assert_eq!(profile_tables, 0, "version 15 must drop the catalog");
    }

    /// A version-7-to-8 migration that fails PARTWAY must leave the
    /// database exactly as it was: no new columns, no seeded profiles, and
    /// the version still 7.
    ///
    /// The step does three things — two `ALTER TABLE`s, a `CREATE TABLE`,
    /// and an `INSERT` — and the ALTERs run FIRST, so a failure at the
    /// create is the case that actually exercises the rollback rather than
    /// a failure that had nothing to undo. A half-applied ladder step is
    /// the worst outcome available here: the version would say 7 while the
    /// columns said 8, and the next open would try the ALTERs again and
    /// fail forever on the duplicate column.
    ///
    /// Provoked the way the version-2 test provokes its own equivalent: a
    /// table already occupying the name the migration is about to create.
    /// That is not a contrived situation — it is precisely what a database
    /// touched by a NEWER build and then opened by an older one looks like.
    #[farhelm_testtrace::test]
    async fn a_failed_v7_to_v8_migration_rolls_back_columns_seed_and_version_together() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("supervisor.db");
        plant_v7_database(&path, "s1");
        {
            let conn = Connection::open(&path).expect("open raw");
            conn.execute_batch("CREATE TABLE profiles (nonsense TEXT);")
                .expect("occupy the name the migration wants");
        }

        SessionStore::open(&path, true)
            .await
            .expect_err("the migration cannot create a table that already exists");

        let conn = Connection::open(&path).expect("open raw");
        let version: i64 = conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .expect("read version");
        assert_eq!(version, 7, "a failed step must not claim its version");
        let columns: Vec<String> = conn
            .prepare("SELECT name FROM pragma_table_info('sessions')")
            .expect("prepare")
            .query_map([], |r| r.get(0))
            .expect("query")
            .collect::<Result<_, _>>()
            .expect("collect");
        assert!(
            !columns
                .iter()
                .any(|name| name.starts_with("source_profile")),
            "the ALTERs ran before the failing statement and must have been rolled back with \
             it: {columns:?}"
        );
        let seeded: i64 = conn
            .query_row("SELECT COUNT(*) FROM profiles", [], |r| r.get(0))
            .expect("count the decoy table's rows");
        assert_eq!(
            seeded, 0,
            "nothing may have been seeded into the table that blocked the migration"
        );
    }

    /// A rename that lands between a crashed create and its retry SURVIVES
    /// the retry's takeover.
    ///
    /// The takeover is a delete-and-reinsert, and the row it reinserts is
    /// built from the caller's snapshot — which was resolved before the
    /// crash and therefore carries the OLD title. Every other column on
    /// that row describes a launch that provably never happened, so
    /// overwriting them is right; `title` is the exception, because it is
    /// the one field a user can change after creation, and a rename the
    /// supervisor accepted and acknowledged being silently reverted by an
    /// unrelated retry is a lost write the user has no way to explain.
    ///
    /// The rename is applied through the ordinary writer rather than by
    /// hand, so this exercises the real interleaving of the two paths.
    /// The returned retention snapshot must also carry the assigned ordering
    /// key: publishing the insert's zero placeholder would reorder a retry
    /// only until the next supervisor reload.
    #[farhelm_testtrace::test]
    async fn a_relaunch_takeover_preserves_a_rename_that_landed_between_the_attempts() {
        let (_dir, store) = fresh_store().await;
        let stranded = |title: &str| StoredSession {
            persistent_hook_setup: Default::default(),
            setup_persistent_hooks_on_create: false,
            conversation_source: None,
            capture_ownership_version: 0,
            omp_reporter_asset: None,
            omp_launch_program: None,
            launch_hooked: false,
            tracking_skip: None,
            handoff_marker_expected: false,
            launch_boot_ended: false,
            failed_before_host: false,
            id: "s1".to_string(),
            title: title.to_string(),
            created_at: 1_700_000_000,
            last_activity_at: 1_700_000_000,
            last_work_started_at: 0,
            creation_seq: 0,
            cwd: "/tmp/work".to_string(),
            launch: farhelm_proto::SessionLaunch::Legacy {
                invocation: "agent".to_string(),
                agent_kind: farhelm_proto::AgentKind::Generic,
                resume_template: None,
            },
            terminal_address: String::new(),
            terminal_kind: TerminalKind::Host,
            outcome: LastOutcome::Launching,
            canonical_cwd: None,
            captured_conversation: None,
            agent_instance: None,
            generation: 0,
            launch_scoped: false,
        };
        store
            .insert_session(
                stranded("as created"),
                Some(IntentClaim {
                    intent_key: "key".to_string(),
                    fingerprint: "fp".to_string(),
                    dedup_scope: DedupScope::Permanent,
                }),
            )
            .await
            .expect("seed the crashed attempt");

        // The user renames it while the create is still unresolved — the
        // session is listed (a launching row lists like any other), so this
        // is an ordinary thing to do rather than a contrived race.
        store
            .set_session_title("s1", "as renamed")
            .await
            .expect("rename");

        let claim = store
            .restart_pending_launch(stranded("as created"), "key")
            .await
            .expect("takeover");
        let RetryClaim::Acquired {
            title, snapshot, ..
        } = &claim
        else {
            panic!("premise: the retry takes the reservation over, got {claim:?}");
        };
        assert_eq!(
            title, "as renamed",
            "the preserved title has to come BACK to the caller, not merely stay in SQLite: the \
             caller builds its reply and the replacement in-memory entry from the snapshot it \
             resolved before the rename, so a title kept only in the row would leave every list \
             this process serves showing the old label until the next reload"
        );
        let row = store.session("s1").await.expect("read").expect("present");
        assert!(
            row.creation_seq > 0,
            "the insert allocated a real ordering key"
        );
        assert_eq!(
            snapshot.creation_seq, row.creation_seq,
            "a retained retry must publish the assigned ordering key, not the insert placeholder"
        );
        assert_eq!(
            row.title, "as renamed",
            "the retry must not revert a rename it knew nothing about"
        );
        assert_eq!(
            row.created_at, 1_700_000_000,
            "and the crashed attempt's timestamp is still preserved alongside it"
        );
    }
}
