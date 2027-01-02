+++
summary = "What a session reads as: the ticker's sampled screens (sample-counted, provisional unknown after reload), a directly integrated agent's runtime status in their place, screen_yolo latch, last_activity_at and last_work_started_at dating, the never-started excerpt, session notifications."
depends = ["crates/farhelm-proto","crates/farhelm-proto/src/launch","crates/farhelm-supervisor/src/agent_kind","crates/farhelm-supervisor/src/direct_agent","crates/farhelm-supervisor/src/hosts","crates/farhelm-supervisor/src/hosts/terminal","crates/farhelm-supervisor/src/launch","crates/farhelm-supervisor/src/service/capture","crates/farhelm-supervisor/src/service/core","crates/farhelm-supervisor/src/service/sweep","crates/farhelm-supervisor/src/store","crates/terminal-host"]
implements = ["session-status-row","session-creation","notifications-notices","host-operation-waits","sessions-restart","agent-integration","session-list","durability-and-upgrades","launch-agent-options","harness-claude","harness-omp","harness-grok","terminal-tabs","destructive-consent","harness-shells","hosts-provisioning","direct-agents"]
implements_rules = ["R-K3WPG","R-WJ1HG","R-AM9XZ","R-5SAXR","R-5TEBF","R-1DHJ0","R-C34JG","R-ATR1C","R-YXP5M"]

[[owns]]
path = "crates/farhelm-supervisor/src/service/notifications.rs"
tag = "move"
reason = "session notifications (the status kinds they report); to service/status/"

[[owns]]
path = "crates/farhelm-supervisor/src/service/status.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/farhelm-supervisor/src/service/ticker.rs"
tag = "move"
reason = "the supervisor heartbeat: sampling, capture passes, dead-tab reap; to service/status/"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "39 consumer rules (status readings, YOLO and trust flags, unsaved conversation, activity and work-start stamps, the excerpt, notifications on the wire); splitting needs a module redesign"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "39 rule summaries come to 7.6 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"
+++

# Session status

What the helm, the GUI and the rest of the supervisor may rely on about how a session reads: its sampled status, the
YOLO and workspace-trust evidence on the screen, the last-activity and work-start stamps, the excerpt a never-started
launch quotes, and what the listing carries of session notifications. The supervisor's ticker
(`crates/farhelm-supervisor/src/service/ticker.rs`) takes the samples; `crates/farhelm-supervisor/src/service/status.rs`
maps them onto replies.

## Summary

**Status readings**

- R-E37RX: A live agent terminal's status comes from periodic samples of its screen text, read by one screen reader per
  agent type (Grok Build and old Grok share a kind but not a reader); a directly integrated agent's comes from its
  runtime instead.
- R-Q4M6Z: Status sampling never sits on the attach or input path.
- R-BDDCN: The ticker stores one reading per successful capture and replies only map it; a reading chooses only among
  the live statuses of a terminal its host reports alive, below the recorded-error and dead-terminal rules (direct-agent
  exceptions in detail).
- R-CF6Z6: A directly integrated agent's listed Error sets `agent_ended` only on authoritative evidence that its agent
  ended or that no host of its launch is left (an agent that outlived the host then counts as ended, R-M5PQW), the same
  way whichever of the runtime's report, the durable record or a cached launch error the Error comes from; any other
  doubt, and every grid session's Error, leaves it false and omitted.
- R-XBHY2: The generic reader counts a session's own samples, never elapsed time: three consecutive unchanged samples
  read idle, anything else live reads running (a resize's redraw leaves the count alone), and it never reads waiting.
- R-GPJJR: A new launch reads running before its first comparison; a reloaded live terminal reports provisional
  `unknown` until fresh evidence (exceptions in detail).

**Screen evidence: YOLO and workspace trust**

- R-FFRWB: A definite YOLO footer or a direct agent's switch to unrestricted permissions latches `screen_yolo`,
  including a Guarded Codex (Farhelm) or Claude (Farhelm) run that fails over that switch. Only the root can establish
  direct access. Later readings cannot clear the warning. Hint on change. Hint on direct permission evidence changes
  even without a status change. Include the launch generation in terminal and direct session listings and mutation
  replies, even before the first screen sample or mode report.
- R-30RW7: Rename preserves the run latch. A new run resets it. A supervisor restart clears a terminal agent's latch
  until definite evidence. Retain direct run warnings across adoption, handling legacy records separately.
- R-CB51Q: `screen_yolo` is an additive wire bool omitted when false. Both helm caches order generations first. Within a
  launch, Rename and live permission replies can only add warnings. Keep direct evidence separate (R-86HKJ).
- R-VJZ1J: The Claude trust-prompt flag starts false on reload or replacement, follows the sampled screen, is shared by
  renames, hints on change, and is an additive wire bool omitted when false.
- R-A8HRH: `workspace_trust_prompt` is separate from the Claude-only flag: read through the harness seam independently
  of status, false by default in old cached snapshots, reset with the run, shared across renames.
- R-4WW32: Take both background work flags from the same live direct runtime reading as the status. A change to either
  alone owes a listing hint. Omit both for terminal sessions, disconnected or dead agents and ended statuses including
  Error.
- R-54KKX: `restart_settling` is true only for a restarted run reading Running. For a terminal it lasts until keyboard
  input or a completed non-empty paste reaches the input queue, or Farhelm first sees recognized work, a question or
  idle. For a direct agent it applies while starting with no open turn or pending question. Rename keeps it. Supervisor
  restart resets it for terminals and restores it for direct agents. Clearing it hints helms (R-MQYER).

**Unsaved conversation**

- R-09ZDC: `unsaved_conversation` is an additive wire string, omitted when absent. With nothing saved, it names the
  recordable conversation last seen before a direct agent's host went, even across pending or failed starts of the same
  agent (detail). It is for display only and never authorizes a resume. An unconfirmed Codex (Farhelm) or Claude
  (Farhelm) root hides both its ID and any earlier one. The app omits Claude (Farhelm) IDs from Restart help.

**Last activity**

- R-8XQ6X: The ticker dates the work it sees (or a directly integrated agent's runtime reports) into a persisted
  `last_activity_at` (session row and wire), which drives the displayed age and the helm's seen/unseen comparison.
- R-K16QN: `last_activity_at` starts at the session's creation time and is restored verbatim on supervisor restart.
- R-R1Z4Y: A sample dates activity when it reads working (from change counting only on an actual change, outside a
  resize's redraw and a Restart's startup) or when waiting begins. A question that stays on screen and an idle reading
  never do. A directly integrated agent dates turn starts, live work, questions and turn ends. Count manual compaction
  progress and completion, never just the context reading. Restart startup and a turn cut short by the run ending while
  the supervisor was away do not count (detail).
- R-MENA7: As with work starts, the first sample that establishes a run's baseline never dates activity.
- R-RRR6Z: The one-minute quantum limits only the periodic flush of ongoing work. A hinting sample (a status change, a
  work start, a permission or trust change, the end of a Restart's settling), the first activity after input ended that
  settling, a session's end, and a directly integrated agent that is idle, waiting or failed publish any newer held
  activity at once.
- R-QRGDS: A published activity value is always the time of the sample that observed it, never the time it was
  published.
- R-2Y4WV: Activity writes never move backwards, in SQL or in memory; a lost write costs only age precision after
  restart.
- R-88N50: A still-working session's shown age can lag by about two minutes plus sampler overrun; idle, waiting and
  ended rows and the unseen dot are not delayed (accepted).
- R-XK4BD: Activity held but not yet published when the supervisor stops is lost; the reloaded stamp can trail the last
  observed activity by about two minutes (accepted).

**Work-start ordering**

- R-YV3H2: `last_work_started_at` advances when a reading (or a directly integrated agent's runtime status) moves a
  session from idle or waiting to working, or from idle or working to waiting.
- R-89R2Z: Both sides of a work-start transition are readings of the same run; the first informative sample is only a
  baseline, and a "can't tell" sample keeps it.
- R-5TQY9: A new session's work-start key starts at its whole-second creation time in milliseconds and raises the
  allocator floor rather than reserving monotonically.
- R-E9Y4G: Observed work-start burst keys are epoch milliseconds allocated monotonically per supervisor, seeded from the
  greatest loaded key and raised by creation keys (R-5TQY9); each observed burst reserves `max(now_ms, previous + 1)`,
  saturating.
- R-P5TXB: Across supervisors work-start order rests only on wall clocks and the helm's tie-breakers; no distributed
  causality is claimed (accepted).
- R-AY3K9: Rename shares the sampler state and work-start key; an explicit restart keeps the accepted work-start history
  with fresh transition evidence; neither promotes the session on its own.
- R-0MHPH: The badge and the ordering use the same reading, but while a lifecycle operation holds the session the badge
  can show it before the ordering key is written (accepted).

**The never-started excerpt**

- R-J2H06: The excerpt follows Farhelm's diagnosis in the durable error detail with lines joined by `|`, and the
  separators count toward its 500-byte bound.
- R-NB4RF: The excerpt quotes only this launch's host's visible screen (a directly integrated agent's stderr), and only
  after the host's exit record has been processed.
- R-HD3P3: Only the background observer and an already-dead Stop request the excerpt, after proving the never-started
  shape; session lists and a live Stop never quote.
- R-32XBD: After a Restart, lines from earlier runs can appear in the excerpt if the terminal grew before the failure
  (known gap).

**Notifications**

- R-DDMCR: The listing carries a session's last 10 notifications as sequence, time, text, an additive `resolved` bool
  and additive optional IDs to copy (a dropped Claude conversation's, a replaced agent's conversation's, unconfirmed
  Podman containers'). Kind and launch generation never go on the wire.
- R-XWYAY: A Podman cleanup failure that reports different containers updates its launch's warning with a new sequence.
- R-8CRM9: Terminal Codex, Grok, Pi and OMP warn only on withdrawal for missing evidence. Codex (Farhelm) warns when
  Codex refuses to read the session's own saved thread on Restart, even when the user enters that ID in **Restart
  with**. The capture stays and the warning remains in the session's history.
- R-CSH0B: Each agent's pin-corrected kind records a process pin corrected by a recorded ancestor's report; each
  correction records the consequence for Restart before adoption and stays unresolved.
- R-QCJ51: The statement that inserts or reopens a silent-hook or hook-not-added warning suppresses it if the launch
  holds a captured conversation. A persistent hook setup failure still notifies (R-3S0KP).
- R-WBQ3F: Each capture pass resolves the silent-hook and resume-withdrawn kinds only when the restart offer is Resume,
  including for reports admitted before startup publishes the entry; a pass with nothing resolvable for the current
  launch skips the store, and an eligible one resolves in one transaction.

## Rules

### R-E37RX: Status comes from sampled screens

Beyond R-HSP22 (status is a best-effort reading of the agent's screen, one reader per agent type): the samples are taken
periodically from each live agent terminal's visible screen, as its emulator's screen text in Farhelm's screen-text
format (the format the captured agent screens under `crates/farhelm-supervisor/tests/fixtures/screens/` share), and read
by the session's screen reader in `crates/farhelm-supervisor/src/agent_kind/screen_reader.rs`. The agent kind picks the
reader, except that only a stored launch naming Grok Build gets Grok Build's (R-R817Q). A directly integrated agent has
no screen: its status is what its protocol said, as its runtime derives it (R-N0Z5E), and the ticker samples nothing for
it.

enforced_by:
test:crates/farhelm-supervisor/src/service/ticker.rs::a_prompt_on_a_real_terminal_classifies_waiting_through_the_sampler,
test:crates/farhelm-supervisor/src/service/ticker.rs::a_busy_terminal_classifies_running_and_a_quiet_one_decays_to_idle

### R-Q4M6Z: Sampling stays off the input path

Beyond R-4MQ7F (status never gates or delays the user's typing): sampling must never sit on the attach or input path, so
a saturated sampler cannot hold up a request.

Why: R-4MQ7F forbids status from gating or delaying the user's typing.

enforced_by: test:crates/farhelm-supervisor/src/service/ticker.rs::a_saturated_sampler_cannot_delay_a_request, review

### R-BDDCN: One stored reading, below the lifecycle rules

Beyond R-GK71Z (a reader never creates lifecycle state): the supervisor's own ticker takes the samples and stores one
reading per successful capture; replies only map the stored reading. Classification sits below the recorded-error and
dead-terminal rules, so a reading only chooses among the live statuses of a terminal its terminal host reports alive. A
directly integrated agent's runtime status goes through the same precedence, with three exceptions: (1) the runtime's
own failure report (the agent's protocol closed or was given up on, or its session never opened) ranks just below a
recorded launch error and above a witnessed exit, which it explains; (2) once the runtime refuses its host for good
(including after it is later closed), authoritative Unknown outranks every non-Error outcome (live status, witnessed or
durably recorded Exited, and Interrupted, with no annotation) and sits below Error (a durable launch error, a runtime
failure report not yielded to a user Stop, or a cached launch error, R-N0Z5E, R-CF6Z6, R-PR742); and (3) while a runtime
that is not closed cannot say that the agent ended (its host neither read nor found gone, or its connection lost before
an exit was witnessed), a durably recorded Exited does not count (one from before a restart of the computer does): the
session reads provisional Unknown and keeps the recorded stop annotation (R-N0Z5E). A later launch's Unknown is
authoritative in memory until the runtime restores its first state or finds the host gone. A second cold supervisor
restart before that first state makes Unknown provisional (accepted gap, R-N0Z5E). A session never opened is also how a
user's Stop during startup ends the agent, which the runtime cannot see, so that one report yields to a recorded Stop
and the session is Exited with the stop's annotation (R-158VX); a report the run gave before the Stop ranks as usual. A
run that fails on a conversation clear, its new conversation unguarded (`crates/farhelm-supervisor/src/direct_agent`,
R-3CZP5, on ACP only a clear that an earlier supervisor had already switched, R-AE47K), had opened its session. Its
report is never the never-opened one, so it ranks as usual too. A clear is no startup. The clear itself leaves the root
idle. Background work still counts (R-N0Z5E).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_later_direct_host_needs_only_one_probe_before_its_first_status,
test:crates/farhelm-supervisor/src/service/status.rs::classification_precedence_between_live_probing_and_the_recorded_outcome,
test:crates/farhelm-supervisor/src/service/status.rs::a_dead_terminal_is_never_reported_waiting_on_its_last_screen,
test:crates/farhelm-supervisor/src/service/status.rs::a_direct_agents_failure_report_ranks_below_a_launch_error_and_above_an_exit,
test:crates/farhelm-supervisor/src/service/status.rs::a_host_refused_for_good_lists_as_an_authoritative_unknown,
test:crates/farhelm-supervisor/src/service/status.rs::a_recorded_exit_waits_for_an_open_runtime_to_read_its_host

### R-CF6Z6: When a direct agent's Error says its agent ended

`SessionStatus::Error.agent_ended` is what lets the app's Stop, Delete and Replace, the helm's agent Delete and
Uninstall's session check treat a failed directly integrated agent as ended while the session keeps showing its Error
(`crates/farhelm-proto`, R-399SH). Saying so for an agent that still runs would let a Delete or Replace end it under
consent that never mentioned it, so the flag is set only on authoritative evidence:

- the runtime's liveness answer (`DirectStatus::agent_running` in `crates/farhelm-supervisor/src/direct_agent`, R-N0Z5E)
  says the agent ended: its host is gone, or an open runtime witnessed the exit on a host it has not refused for good;
- or, with no runtime and no terminal, there is proof that the launch has no host left. The stored row's
  `failed_before_host` (R-N0C8H) is one: a retained create refusal, or one that a definitively aborted relaunch
  restored. A host reboot recorded since the launch (`launch_boot_ended`) is another. For a direct agent's Error that
  has neither and no address, such as a refusal kept from before schema 44, a reload that owns the state directory looks
  up the row's own launch record (R-1PMHJ): no record, or a record whose host is gone, counts as that proof for as long
  as that supervisor runs. A host that answers, or a lookup that cannot be settled, does not. Accepted gap (R-XJFA6): an
  earlier release could remove a refused create's record without confirming that its first stage had ended, so after
  that rare failure a missing record does not rule out a host that started late. Nor does a record deleted by hand
  (R-75GZX).

Evidence about the host is enough. An agent that outlived its host counts as ended here, the agent of a failed create
whose cleanup could not be confirmed (R-A2RY0) included: consent given for an ended agent covers reaping it (R-M5PQW).

Everything else leaves it false: a running agent, a host still unread, a closed runtime (`Link::Closed`) or a host the
runtime refused for good, even after an exit it witnessed (R-1PMHJ, R-BQ832), and a direct session with no runtime for
any other reason, since a closed or missing runtime proves nothing about its process. The same rule applies whichever of
the three sources the Error comes from: the runtime's own failure report, the durable recorded Error, or a cached launch
error. A grid session's Error never sets it: `SessionStatus::has_ended` already counts every such Error as ended. A
change in the runtime's liveness answer alone hints connected helms (R-MQYER), since the durable Error's text does not
change with it.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::unlisted_launch_records_hide_a_hostless_chat_error_until_repair,
test:crates/farhelm-supervisor/src/service/status.rs::a_direct_errors_agent_ended_needs_authoritative_exit_evidence,
test:crates/farhelm-supervisor/src/service/core/direct_agents.rs::a_change_in_whether_the_agent_ended_alone_changes_the_listing,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_retained_direct_start_failure_lists_its_agent_ended_and_deletes_as_ended,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_recorded_direct_launch_error_remains_deletable_after_its_host_is_gone,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_reloaded_error_without_proof_of_no_host_is_not_listed_as_ended,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_reload_settles_an_older_failed_launch_by_its_launch_record,
test:crates/farhelm-supervisor/src/service/status.rs::a_direct_agent_without_a_runtime_is_absent_only_with_proof_of_no_host

### R-XBHY2: The generic reader counts samples

Beyond R-H041Z (the generic reader: running on change, idle after consecutive unchanged samples, never waiting): the
count is three consecutive unchanged samples of the session's own, not elapsed time. A sample whose text differs only as
a resize's redraw (R-R1Z4Y) neither adds to the count nor resets it, so an idle session stays idle. When an agent's own
reader does not recognize such a sample (R-9PXZ6), the previous reading stands, and unless that was running the count
starts at three, so the same screen seen again starts no work. Anything else live reads running, and it never reads
waiting, since a blocked agent and a finished one are equally quiet.

Why: the sampler works through live terminals on a budgeted round robin, so a session's real sampling period grows with
the fleet; any wall-clock window would eventually report a continuously working agent as idle because the host was busy.

enforced_by:
test:crates/farhelm-supervisor/src/service/status.rs::the_quiet_sample_threshold_decides_running_from_idle_at_both_edges,
test:crates/farhelm-supervisor/src/service/status.rs::a_session_that_changes_at_every_sample_stays_running_at_any_cadence,
test:crates/farhelm-supervisor/src/service/ticker.rs::a_busy_terminal_stays_running_when_the_rotation_samples_it_rarely,
test:crates/farhelm-supervisor/src/service/ticker.rs::a_resize_s_redraw_neither_dates_nor_starts_work_but_the_third_sample_does,
test:crates/farhelm-supervisor/src/service/ticker.rs::an_unrecognized_frame_during_a_resize_leaves_an_idle_agent_idle

### R-GPJJR: Before the first comparison

A new launch reads running before its first comparison. A reloaded live terminal instead reports provisional `unknown`
until a changed screen (a resize's redraw aside, R-R1Z4Y), a reading from recognized content, or three quiet comparisons
give fresh status evidence, so a recognized idle prompt ends the gap on its first sample.

Exceptions: a recognized waiting prompt is reported at once, and dead-terminal and recorded-error outcomes bypass the
provisional state. What the helm shows for a provisional `unknown` is R-PR742.

A directly integrated agent has no comparisons: after a reload its status is `unknown` until its runtime has adopted the
host, then the restored state's (R-2FVZK).

enforced_by:
test:crates/farhelm-supervisor/src/service/status.rs::a_session_that_has_not_been_watched_twice_is_running_rather_than_idle,
test:crates/farhelm-supervisor/src/service/status.rs::a_reloaded_live_terminal_waits_for_status_evidence,
test:crates/farhelm-supervisor/src/service/ticker.rs::cant_tell_screens_do_not_end_the_startup_gap_but_a_recognized_one_does,
test:crates/farhelm-supervisor/src/service/ticker.rs::a_resize_s_redraw_does_not_end_the_startup_gap

### R-FFRWB: The YOLO latch

Every terminal and direct session row carries the stored launch generation in `launch_order`. Create and its replay,
Restart, Rename and listings identify the launch whose settings they show, even before any screen sample or mode report.
A listing held during Restart keeps the generation of the row it holds. The helm can then order the replies even when
the command stays the same (R-86HKJ).

Publish the direct permission summary separately from the legacy latch. Its `listed_generation` agrees with the row.
Hint on any change, including a pending elevation, even if activity and the latch are unchanged.

Beyond R-P951M (YOLO screen evidence holds for the run): the launch-harness reader returns an optional bool. The first
definite YOLO reading of a run latches `ActivitySample::screen_yolo` to true, and connected helms are hinted only when
that value changes. Later non-YOLO readings, unrecognized modes and covered footers cannot clear it.

Why: restoring a safer shield would risk leaving it there if a later switch back to YOLO went unnoticed.

A direct agent's runtime supplies `screen_yolo` (R-3CZP5). For Codex (Farhelm) the evidence is unrestricted sandbox
settings in the opening reply or a settings update for the Guarded root. Failing the run must leave the warning visible.
For Claude (Farhelm), count a root report of bypass or a bypass mode receipt even when it fails Guarded. A child cannot
supply this evidence, even with the root's session ID.

One adapter serves one Query. After failure, keep counting top-level bypass reports from the bound session even if its
folder changes. Lost output can hide a change of session ID during Clear. For a different valid session ID in the same
Query, require the launch folder on init and whenever the report names a folder. This evidence can only add a warning.
It cannot reopen input or change the conversation used by Restart.

enforced_by:
test:crates/farhelm-supervisor/src/direct_agent/claude/mod.rs::failure_with_an_outstanding_write_survives_adoption,
test:crates/farhelm-supervisor/src/direct_agent/claude/mod.rs::only_root_reports_establish_bypass,
test:crates/farhelm-supervisor/src/direct_agent/claude/mod.rs::guarded_reset_waits_for_a_fresh_mode_receipt,
test:crates/farhelm-supervisor/src/direct_agent/claude/mod.rs::failed_clear_keeps_late_root_warnings,
test:crates/farhelm-supervisor/src/service/core.rs::terminal_rename_identifies_the_launch_that_saw_the_warning,
test:crates/farhelm-supervisor/src/service/core.rs::a_listing_during_a_restart_keeps_the_session_as_last_listed,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_direct_launch_names_its_generation_before_the_first_reading,
test:crates/farhelm-supervisor/src/service/ticker.rs::permission_evidence_reaches_replies_and_resets_with_the_run

### R-30RW7: The latch lives in the run's sample cell

A current-format checkpoint retains direct root warning history across adoption, including after a return to a
restricted mode. Never use a restored warning record to prove current restrictions. Apply the legacy rules below only to
the old latch.

Beyond R-P951M (a new run starts with no evidence): the latch is held in the run's activity sample cell. Rename shares
that cell, so it keeps the latch; a restart replaces it. After a supervisor restart the value is false until the next
definite sample. A directly integrated agent's latch is held in its runtime's protocol state, which its checkpoint
carries. For ACP, keep the saved latch only when the checkpoint records a listed, unrestricted current mode. For Codex
(Farhelm), keep the saved latch itself. The switch failed the run, so no later mode could supersede that observation
(R-3CZP5). Neither case sets a latch that was false. A Restart starts a new agent host with a false latch.

enforced_by:
test:crates/farhelm-supervisor/src/service/ticker.rs::permission_evidence_reaches_replies_and_resets_with_the_run,
test:crates/farhelm-supervisor/src/service/core.rs::a_renamed_entry_shares_the_runs_cells_with_the_entry_it_replaces,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_supervisor_restart_can_only_clear_the_yolo_latch

### R-CB51Q: `screen_yolo` on the wire

The shared `entry_info` builder publishes the latch as an additive bool omitted when false. Both helm caches apply
launch ordering first (R-86HKJ). A Rename or live permission reply can predate a warning already recorded for the same
launch. In either cache those replies can set the terminal latch but cannot clear it. For direct agents keep the
sample's screen flag and preserve earlier warnings in the permission summary. A flag alone can suggest possible bypass
but cannot prove a direct report. A fresh listing or a new run can replace the warning (R-30RW7, R-86HKJ).

enforced_by: test:crates/farhelm-proto/src/lib.rs::screen_yolo_is_additive_and_false_is_omitted, review

### R-VJZ1J: The Claude trust-prompt flag

The supervisor's Claude trust-prompt flag starts false on reload or replacement, then follows the sampled screen. It
lives in the run's sample cell, so renames share it. Its transitions publish a sessions-changed hint.
`SessionInfo.claude_trust_prompt` defaults false and is omitted from the wire when false. Listing and rename read the
same sample cell.

enforced_by:
test:crates/farhelm-supervisor/src/service/ticker.rs::trust_evidence_reaches_replies_and_resets_with_the_run,
test:crates/farhelm-supervisor/src/service/core.rs::a_renamed_entry_shares_the_runs_cells_with_the_entry_it_replaces,
test:crates/farhelm-proto/src/lib.rs::workspace_trust_hint_defaults_off_and_roundtrips_independently

### R-A8HRH: The workspace-trust flag

Beyond R-T9ZDC (older stored snapshots default the hint evidence to absent; the legacy Claude hint stays Claude-only):
`SessionInfo.workspace_trust_prompt` is a separate flag from the retained Claude-only one. The ticker reads workspace
trust through the harness integration seam, independently of its activity reading. The flag defaults false in older
cached snapshots, resets with the run, and shares the existing activity cell across renames. The GUI attributes the
shared flag to the session's structured launch, which decides whose hint to show.

enforced_by:
test:crates/farhelm-supervisor/src/service/ticker.rs::trust_evidence_reaches_replies_and_resets_with_the_run,
test:crates/farhelm-proto/src/lib.rs::workspace_trust_hint_defaults_off_and_roundtrips_independently, review

### R-09ZDC: An unsaved conversation for Restart with…

Set `SessionInfo.unsaved_conversation` only while Restart is `not_captured` with no saved conversation and the capture
would record the ID. An unconfirmed Codex (Farhelm) or Claude (Farhelm) root supersedes earlier observations without
supplying an ID of its own (R-W5NN8). Use the last conversation seen before the runtime's host went. Keep using it
across later starts of the same agent until a new run reports a conversation (R-BQ832). That includes a failed start
that left no runtime, and a pending or failed opening while the new runtime is connected or once its host is gone. A
runtime still connecting, reconnecting, closed or done retrying never sets the field
(`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, R-K32D7), nor does a cleared conversation no accepted
checkpoint holds (R-BWGME) or a run that can continue none (R-A6JEC). Changes to the field owe a listing hint (R-MQYER),
including when the host goes or a later save clears the field.

The supervisor does not store the field, so restarting it clears the field. Older senders and rows the helm cached
before the field existed read as absent. Helm cache merges take the incoming value. The supervisor decides whether to
refuse a Restart (R-BQ832), and the app shows the value as host text only for agents that accept a named conversation
(`CONTRACT/session-view.md`, R-1DHJ0).

enforced_by: test:crates/farhelm-proto/src/lib.rs::unsaved_conversation_is_optional_on_the_wire,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_failed_opening_hints_when_the_previous_conversation_becomes_visible,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::failed_named_restarts_keep_the_last_observed_conversation,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_gone_host_names_an_unsaved_conversation_only_when_recordable,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_lost_clear_hides_the_old_id_but_still_blocks_bulk_replace,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_lost_conversation_appears_only_once_the_host_is_gone,
review

### R-4WW32: Background work can change without a status change

Take `has_background_work` and `background_work_unknown` (R-SCEC9) from the runtime observation used for the row. Only a
connected runtime with a live agent can report them. A core retained across a disconnect describes the past. Omit both
on ended statuses, including Error, and on terminal sessions. A provisional Unknown can still leave the helm showing the
previous reading (R-PR742).

The direct status watch owes a `SessionsChanged` hint (R-MQYER) when either flag changes. A question can stay open
through a child's entire run, changing the consent required for Restart without a transition out of Waiting.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::background_changes_refresh_a_waiting_session,
review

### R-54KKX: When a restart is still settling

A terminal session's flag starts true when a Restart publishes its new run. A failed Restart putting back the old run
doesn't set it. It ends at the first real keyboard input or completed paste (R-R1Z4Y), waiting reading, working reading
from recognized content, or idle reading. It belongs to the run, so Rename keeps it and a reloaded supervisor starts
without it.

A directly integrated agent's flag follows from its saved launch plan and its state. It must be a restarted run that is
still starting, with no open turn and no waiting question. Once the user answers the last question, an agent still
starting without a turn is settling again. A prompt sent meanwhile waits in its queue (R-ACCKR) and does not end
startup. The turn that prompt opens does. The flag therefore survives a supervisor restart.

A listing carries the flag only beside the final status Running. A run that exits, fails or becomes unknown during
startup never carries it, nor does a terminal Restart's Unknown reply. Clearing it while the session still reads Running
changes a listed value, so input, sampling and the direct agent's status watch each owe a hint (R-MQYER). R-5SAXR and
R-4WQD3 cover the accepted gaps for sound and age when the flag is missing or reset, or when startup and work look
alike.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_report_waiting_across_a_reload_is_what_restart_resumes,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_terminal_less_host_row_restarts_in_a_new_host,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_grid_client_attaches_a_host_agent_and_types_into_it,
test:crates/farhelm-supervisor/src/service/ticker.rs::only_running_rows_can_report_restart_startup,
test:crates/farhelm-supervisor/src/service/ticker.rs::startup_redraws_do_not_date_a_restarted_terminal,
test:crates/farhelm-supervisor/src/service/ticker.rs::recognizing_work_ends_restart_startup_and_publishes,
test:crates/farhelm-supervisor/src/service/core/direct_agents.rs::ending_restart_startup_alone_changes_the_listing,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_restart_dates_the_queued_turn_but_not_the_load,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_startup_question_and_a_launch_prompt_both_count

### R-8XQ6X: `last_activity_at` is dated by the ticker

Beyond R-8V78A (last active drives the age and the unseen comparison): the same ticker that samples for status dates the
work it sees into a `last_activity_at` column on the session row and onto the wire. Persisting it does not contradict
the rule that liveness is never persisted.

Why: a status is a claim about now and rots the instant the process it describes moves on, while this is a claim about a
past instant that the passage of time cannot falsify.

enforced_by:
test:crates/farhelm/tests/e2e/session_lifecycle.rs::a_session_dates_its_activity_to_creation_and_output_moves_it,
test:crates/farhelm-supervisor/src/service/ticker.rs::a_sampling_pass_dates_a_changing_terminal_and_leaves_a_still_one_alone

### R-K16QN: Seeded at creation, restored verbatim

Why: a session that has never produced output then has an honest age.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::a_created_session_dates_its_activity_to_creation_everywhere,
test:crates/farhelm/tests/e2e/session_lifecycle.rs::a_session_dates_its_activity_to_creation_and_output_moves_it

### R-R1Z4Y: Which samples date activity

Beyond R-4WQD3 (last active is the last time the agent was seen working or the moment it started waiting): a working
reading from recognized content dates activity on every such sample; a working reading from change counting dates it
only when the screen actually changed, since change counting's working also covers the quiet samples before it decays.
The first two samples after the terminal's size changed (recorded on attach and resize, and noticed when sampling sees
another size) are a new starting point for change counting. What differs in them is taken for the redraw, so it neither
dates activity nor starts a working reading, and work that starts within them without user input is noticed about two
samples later, or not at all when its output also ends within them. Real keyboard input or a completed non-empty paste
sent to the agent terminal ends that window at once, even before a sample has seen the new size. Mouse and focus events
do not. After a Restart, change counting's working samples date nothing until such input, a waiting reading, a working
reading from recognized content, or the first idle reading (R-54KKX). The sample where waiting begins dates activity. A
question that stays on screen does not refresh it, and idle never does.

A directly integrated agent dates its activity when a sent prompt starts or splits a turn. A prompt queued behind
startup, a turn or a question counts only when it goes out. A live line counts while the agent has a turn open and isn't
waiting for the user, when it ends the turn and when it asks something. Live progress on a manual compaction and its
command result count as work. A refusal or a context reading alone does not. Lines while it starts count too, except in
a restarted run, whose startup and conversation reload date nothing. A line while a question stays unanswered, or while
the agent is at rest (the reply to a changed model, a usage update), does not. The ticker holds and publishes this time
as it does a sampled screen's (R-RRR6Z).

A line that was already in the agent host's journal when the supervisor connected (after a supervisor restart, a lost
connection, or output it had left waiting, `crates/farhelm-supervisor/src/direct_agent`, R-PS4ZX) carries no time of its
own. It keeps the saved time unless a turn or manual compaction ended while its run went on or a queued prompt went out
as Farhelm read it. That counts when read, so finished work shows as unseen. A turn cut short by an exit or a broken
protocol keeps the saved time.

The following gaps are accepted. The age of finished work counts from when Farhelm read it, even when Farhelm had read
the end once before but hadn't saved it yet. A question asked in that time shows an age from before it was asked, and a
session already marked seen can stay so. A turn still open after those lines keeps the saved time until the agent's next
line or a prompt that splits it, or for good if its process ends first.

enforced_by:
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests/claude.rs::claude_compact_dates_the_result_before_the_passive_summary,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests/claude.rs::a_compact_refusal_does_not_date_activity,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests/codex.rs::codex_compact_dates_the_item_and_the_replayed_result,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::replay_dates_an_unterminated_turn_result_but_not_a_protocol_break,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::dispatch_dates_a_turn_even_when_it_splits_another,
test:crates/farhelm-supervisor/src/service/ticker.rs::work_starts_and_activity_dates_follow_the_reading_transitions,
test:crates/farhelm-supervisor/src/service/ticker.rs::startup_redraws_do_not_date_a_restarted_terminal,
test:crates/farhelm-supervisor/src/service/ticker.rs::recognizing_work_ends_restart_startup_and_publishes,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_restart_dates_the_queued_turn_but_not_the_load,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_startup_question_and_a_launch_prompt_both_count,
test:crates/farhelm-supervisor/src/service/ticker.rs::codex_idle_redraws_neither_date_nor_start_work_but_a_running_title_does,
test:crates/farhelm-supervisor/src/service/ticker.rs::codex_composer_redraws_do_not_date_a_real_terminal_but_output_does,
test:crates/farhelm-supervisor/src/service/ticker.rs::input_ends_the_resize_window_even_before_the_size_changes,
test:crates/farhelm-supervisor/src/service/ticker.rs::input_before_the_first_sample_clears_the_attach_resize,
test:crates/farhelm-supervisor/src/service/ticker.rs::input_clears_only_the_pending_resize,
test:crates/farhelm-supervisor/src/service/ticker.rs::an_attach_resize_before_the_first_sample_protects_the_second,
test:crates/farhelm-supervisor/src/service/ticker.rs::input_clears_a_resize_back_to_the_last_sampled_size,
test:crates/farhelm-supervisor/src/service/ticker.rs::a_drag_back_between_samples_protects_only_actual_redraws,
test:crates/farhelm-supervisor/src/service/ticker.rs::readoption_leaves_old_resize_requests_and_input_behind,
test:crates/farhelm-supervisor/src/service/ticker.rs::readoption_counts_output_at_the_confirmed_resize_target,
test:crates/farhelm-supervisor/src/service/ticker.rs::reattaching_during_replay_keeps_only_the_remaining_redraw_sample,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::reattaching_after_readoption_counts_the_first_commands_output,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_return_resize_completes_at_its_own_journal_position,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_coalesced_resize_completes_without_a_record,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::only_the_agent_attachment_changes_the_resize_window,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::reports_and_empty_input_leave_the_resize_window_alone,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::keys_and_text_reach_the_program,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::a_bracketed_paste_is_wrapped_once,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::empty_paste_parts_add_nothing,
test:crates/farhelm-supervisor/src/service/ticker.rs::a_resize_s_redraw_neither_dates_nor_starts_work_but_the_third_sample_does,
test:crates/farhelm-supervisor/src/service/ticker.rs::a_recognized_working_screen_counts_during_a_resize,
test:crates/farhelm-supervisor/src/service/ticker.rs::an_unrecognized_frame_during_a_resize_leaves_an_idle_agent_idle,
test:crates/farhelm-supervisor/src/service/ticker.rs::a_resized_terminal_at_rest_stays_idle_and_undated,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::only_what_the_agent_does_dates_its_activity,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_exit_reported_at_adoption_has_no_observation_time,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_prompt_dispatched_by_history_starts_now,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::lost_history_dates_activity_only_when_it_releases_a_prompt

### R-MENA7: A baseline dates nothing

As with work starts (R-89R2Z).

enforced_by:
test:crates/farhelm-supervisor/src/service/ticker.rs::the_first_sample_is_not_evidence_and_any_change_resets_the_streak,
review

### R-RRR6Z: The one-minute quantum

The quantum is `ACTIVITY_STAMP_QUANTUM`. Without it a single busy session would cause a durable write every two seconds
and re-render every connected client on every drain (R-N51NF). Applying it to finished work as well would hide answers
that end inside the minute from the unseen mark.

Every newer dated observation is held, even inside the minute, until publication (R-3YG7J). Going idle, asking a
question and starting work already hint, so publishing then costs no extra refresh for a sampled terminal. An idle or
waiting direct agent publishes too, because a turn that starts and ends between two ticks, or a further question while
it already reads waiting, shows no status change. A direct runtime failure publishes even if the process keeps running,
since no later work or exit may follow. The first activity after a Restart's settling publishes as well. The session can
read running before and after, and the row would otherwise keep its age from before the Restart until the flush.

enforced_by: test:crates/farhelm-supervisor/src/service/ticker.rs::a_direct_error_publishes_held_activity_before_exit,
test:crates/farhelm-supervisor/src/service/ticker.rs::a_direct_exit_publishes_the_last_observation_in_the_same_pass,
test:crates/farhelm-supervisor/src/service/ticker.rs::a_prompt_on_a_real_terminal_classifies_waiting_through_the_sampler,
test:crates/farhelm-supervisor/src/service/ticker.rs::quick_turns_and_further_questions_publish_without_a_status_change,
test:crates/farhelm-supervisor/src/service/ticker.rs::a_queued_turn_after_restart_publishes_while_still_running,
test:crates/farhelm-supervisor/src/service/ticker.rs::input_during_restart_publishes_the_first_output_after_a_quiet_sample,
test:crates/farhelm-supervisor/src/service/ticker.rs::held_activity_is_published_by_the_flush_once_per_quantum,
test:crates/farhelm-supervisor/src/service/ticker.rs::the_periodic_flush_requires_a_full_quantum

### R-QRGDS: The observed time is published

An advance held for a later flush (R-3YG7J) publishes the time of the sample that observed the activity.

enforced_by:
test:crates/farhelm-supervisor/src/service/ticker.rs::held_activity_is_published_by_the_flush_once_per_quantum

### R-2Y4WV: Activity never moves backwards

Writes of `last_activity_at` are monotonic in SQL as well as in memory, so a backwards clock step cannot make displayed
activity younger or undo an unseen observation. A lost write costs age precision after restart until another activity
publish succeeds, and nothing else.

enforced_by: test:crates/farhelm-supervisor/src/store.rs::record_activity_persists_and_never_moves_backwards,
test:crates/farhelm-supervisor/src/service/ticker.rs::a_failed_activity_write_leaves_the_in_memory_advance_and_the_pass_standing

### R-88N50: A working session's age can lag

The lag is up to about two quanta, plus the sampler's rotation period beyond its per-tick budget, rather than one,
because steady drift is held for the fleet-wide flush (R-3YG7J). An idle, waiting or ended row's age, and the unseen dot
(which only idle rows show), are not delayed.

Accepted gap: the lag is a cost of holding steady drift for one fleet-wide flush, which keeps the UI wake rare at scale
(R-3YG7J).

enforced_by:
test:crates/farhelm-supervisor/src/service/ticker.rs::quick_turns_and_further_questions_publish_without_a_status_change,
test:crates/farhelm-supervisor/src/service/ticker.rs::a_session_going_idle_publishes_what_it_held_while_it_worked,
test:crates/farhelm-supervisor/src/service/ticker.rs::a_direct_agent_going_idle_publishes_what_it_held_while_it_worked,
test:crates/farhelm-supervisor/src/service/ticker.rs::a_direct_exit_publishes_the_last_observation_in_the_same_pass,
review

### R-XK4BD: Held activity is lost on stop

Held advances the supervisor never published before it stopped are lost: the reloaded stamp can trail the last observed
activity by up to about two quanta.

Accepted gap: this is the other cost of holding steady drift for one fleet-wide flush (R-3YG7J); a lost advance costs
age precision after restart and nothing else.

enforced_by: review

### R-YV3H2: What advances the work-start key

Beyond R-8TS0Q (the list promotes a session that starts working or starts waiting): the ticker advances
`last_work_started_at`, separately from last activity, when a sample's reading moves a session from idle or waiting to
working, or from idle or working to waiting. A directly integrated agent's runtime status moving the same way advances
it the same way.

enforced_by:
test:crates/farhelm-supervisor/src/service/ticker.rs::work_starts_and_activity_dates_follow_the_reading_transitions,
test:crates/farhelm-supervisor/src/service/ticker.rs::waiting_to_running_sample_persists_the_authoritative_work_start,
test:crates/farhelm-supervisor/src/service/ticker.rs::a_direct_agent_s_status_begins_work_bursts_like_a_reading

### R-89R2Z: Transitions within one run

Beyond R-EW78F (a restart does not make a long-standing question read as new): both sides of a transition must be
readings of the same run's samples. The first sample that says something about the agent establishes the baseline and
advances nothing. A "can't tell" sample keeps the baseline.

Why: this stops a question that has been on screen for hours from jumping to the top and reading "just now" after a
supervisor or session restart.

enforced_by:
test:crates/farhelm-supervisor/src/service/ticker.rs::work_starts_and_activity_dates_follow_the_reading_transitions,
test:crates/farhelm-supervisor/src/service/ticker.rs::stale_generation_work_observations_are_discarded_before_allocation,
review

### R-5TQY9: A new session's work-start key

A new session starts with `created_at * 1000` (saturating) and raises the supervisor's work-start allocator floor to at
least that value, rather than allocating a monotonic burst key.

enforced_by: review

### R-E9Y4G: Work-start keys are monotonic per supervisor

The key is milliseconds since the epoch, and observed work-start bursts allocate from supervisor-local monotonic state
rather than a bare clock read: startup seeds it to the greatest effective key across every loaded row (ended rows
included), new sessions raise the floor with their creation key (R-5TQY9), and each observed burst reserves
`max(now_ms, previous + 1)` with saturation.

Why: this orders same-millisecond bursts and survives a backward clock step on one supervisor.

enforced_by:
test:crates/farhelm-supervisor/src/service/ticker.rs::work_start_allocator_is_seeded_and_monotonic_across_clock_steps,
test:crates/farhelm-supervisor/src/service/ticker.rs::work_start_allocator_reloads_the_persisted_maximum

### R-P5TXB: No causality across supervisors

Separate supervisors have only their wall clocks and the helm's deterministic creation, id and host tie-breakers; this
does not claim distributed causality across skewed hosts.

enforced_by: review

### R-AY3K9: Rename and restart keep the work-start history

Rename shares the same sampler state and work-start key. An explicit restart keeps the session's accepted work-start
history, including a pending key from a failed write, and starts fresh transition evidence for the new run.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::a_renamed_entry_shares_the_runs_cells_with_the_entry_it_replaces,
test:crates/farhelm-supervisor/src/service/core.rs::a_relaunch_resets_the_activity_sample_rather_than_inheriting_the_dead_runs_screen,
review

### R-0MHPH: The badge can run ahead of the ordering key

While the session is held, the work start waits for a later visit (R-WDXRG).

enforced_by: review

### R-J2H06: The excerpt's form

The excerpt follows Farhelm's diagnosis in the existing durable error detail, with `|` between lines; the separators
count toward the 500-byte bound.

Why: the existing peer-text escaping in the badge and tooltip would otherwise turn framing newlines into visible
control-character escapes.

enforced_by:
test:crates/farhelm-supervisor/src/service/launch_artifacts.rs::launch_excerpt_reduction_bounds_sanitized_nonblank_lines

### R-NB4RF: The excerpt quotes this launch's host only

Each terminal host runs one child, so the excerpt quotes the visible screen of this launch's host, and only after the
host's exit record has been processed, which follows the child's drained output. A directly integrated agent's agent
host has no screen; its excerpt is the last lines of the agent's stderr (R-8SQ2T).

enforced_by:
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_retired_run_keeps_its_last_error_output,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_never_started_host_launch_quotes_the_emulators_screen,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_stop_before_the_exit_record_records_no_launch_failure,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::stop_classifies_a_never_started_direct_launch_quoting_its_stderr,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::the_observer_classifies_a_never_started_direct_launch_with_its_stderr_and_address

### R-HD3P3: Who asks for the excerpt

Only the background observer and an already-dead Stop classification request the quote, and only after proving the shape
of a never-started launch (an unconsumed spec and no sentinel evidence). The Stop waits briefly for the exit record
first and otherwise quotes nothing. Session lists never quote, and a live Stop never quotes. The excerpt leaves reboot
and shim-reached classifications unchanged.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_stop_classifies_a_host_launch_from_its_exit_record,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_stop_before_the_exit_record_records_no_launch_failure,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::stop_classifies_a_never_started_direct_launch_quoting_its_stderr,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::the_observer_classifies_a_never_started_direct_launch_with_its_stderr_and_address,
review

### R-32XBD: Earlier runs' lines in the excerpt

Restart seeds the new host with the terminal history it recovered from the same session, above a blank screen. If the
terminal grows before the failure, it can bring lines from earlier runs into view, where they can appear in the quote.

enforced_by: review

### R-DDMCR: Notifications on the wire

The listing carries the last 10 on `SessionInfo::notifications` as sequence number, time, text, a `resolved` bool (false
is omitted and is the decode default), and the IDs its text names for the client to offer to copy.
`dropped_conversation_id` names a dropped Claude conversation or the conversation of an agent replaced in place. It and
`podman_container_ids` are omitted when absent and decode by default to no ID and an empty list respectively. Kind and
generation stay private to the store and the supervisor's in-memory notification snapshot. The collection and these
extensions are additive with decode defaults. A peer predating notifications sees or sends none. One predating only the
IDs still sees or sends the text, with no protocol bump.

Why: an enum on `SessionInfo` that a newer supervisor extended would make the whole record fail to decode in an older
helm, which drops a session it cannot decode.

enforced_by: test:crates/farhelm-proto/src/lib.rs::notification_resolution_is_an_additive_wire_flag,
test:crates/farhelm-supervisor/src/service/notifications.rs::replacement_names_the_old_agents_conversation_without_promising_resume,
test:crates/farhelm-proto/src/lib.rs::notification_ids_are_optional_on_the_wire,
test:crates/farhelm-supervisor/src/store.rs::session_notifications_cap_once_per_launch_and_follow_the_session, review

### R-XWYAY: A new Podman report gets a new sequence

Beyond R-0NRH2 (a later cleanup failure reporting different containers updates the warning and makes it unread again):
the update carries a new sequence number.

Why: so the helm does not hide it behind read or cleared marks on the previous report.

enforced_by: test:crates/farhelm/tests/e2e/scoped_podman.rs::failed_podman_stop_warns_without_failing_stop_or_tab_close,
test:crates/farhelm-supervisor/src/store.rs::notification_ids_follow_the_warning_across_refresh_and_reopen

### R-8CRM9: The resume-withdrawn kind

For terminal Codex, Grok, Pi and OMP, Farhelm checks the saved record for changes only at Restart (R-4D6R9, R-EXQ3H).
Only the Restart that commits withdrawal for missing evidence may notify (R-816JY, R-GPBTV, R-ATR1C, R-A4311).
Mismatched evidence withdraws silently. A read error leaves the offer intact.

For Codex (Farhelm), an explicit error reply to `thread/read` during inspection or recheck of a Restart (R-KA324) can
mean the saved conversation is missing. Recheck that the session still captures the target and warn on that launch
(R-KNZ9K), even when Restart with names the same ID explicitly. Never infer deletion from error text or withdraw the
capture on that evidence. Do not warn for Create, a different target or a failed goal read alone. Record the refusal as
`thread_read_refused`. The offer stays Resume, so using `resume_withdrawn` would let the next capture pass mark the
warning resolved without checking the thread (R-WBQ3F).

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::codex_record_restoration_resolves_and_reopens_its_notification,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_refused_thread_read_stays_visible_while_restart_is_offered,
test:crates/farhelm-supervisor/src/service/core.rs::grok_prepublication_binding_reconciles_and_file_loss_withdraws_resume,
test:crates/farhelm-supervisor/src/service/core/tests/file_resume.rs::pi_and_omp_notify_only_when_withdrawing_a_missing_file,
test:crates/farhelm-supervisor/src/service/core/tests/file_resume.rs::pi_and_omp_withdraw_invalid_targets_silently,
test:crates/farhelm-supervisor/src/service/core/tests/file_resume.rs::pi_and_omp_keep_resume_on_read_errors, review

### R-CSH0B: The pin-corrected kinds

Beyond R-VFKDN (a corrected conversation choice is told to the user): a Claude, Codex, Grok, Muse, Antigravity or custom
agent's process pin corrected after a recorded ancestor replaces a child-first conversation (verified against the exact
record for Codex) is recorded as its own kind: `ClaudePinCorrected`, `CodexPinCorrected`, `GrokPinCorrected`,
`MusePinCorrected`, `AntigravityPinCorrected` or `CustomPinCorrected`. Each correction records the consequence for
Restart before adoption and stays unresolved, giving one notification per launch.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::claude_pin_corrects_ancestors_once_and_keeps_version_zero_resume,
test:crates/farhelm-supervisor/src/service/core.rs::codex_pin_ancestor_correction_is_verified_and_notified_once,
test:crates/farhelm-supervisor/src/store.rs::report_pin_correction_notification_is_atomic_and_survives_reopen, review

### R-QCJ51: A capture suppresses missing-report warnings but leaves persistent setup failures visible

The store checks the launch's row for a captured conversation in the statement that inserts or reopens the warning. A
launch carrying an earlier capture gets no silent-hook warning (R-X8YP0). The same check suppresses a hook-not-added
warning for a missing reporter extension or a command or stored launch that prevented injection, including Claude's
`--settings` (R-ESR6G).

A persistent hook setup failure uses the hook-not-added kind too, but it reports a configuration problem (R-3S0KP). An
earlier capture or a report from another hook cannot fix that problem.

Checking in the same statement closes the race with a report that commits after the capture pass checks its mirror.

enforced_by: test:crates/farhelm-supervisor/src/service/notifications.rs::hook_flag_conflict_requires_no_identity,
test:crates/farhelm-supervisor/src/service/core/tests/persistent_hooks.rs::persistent_hook_install_failure_preserves_the_launch,
test:crates/farhelm-supervisor/src/service/capture.rs::a_silent_hook_is_not_recorded_over_a_stored_identity_or_a_reporter_mismatch

### R-WBQ3F: Resolution follows the Resume offer

Beyond R-W6C2T (these warnings resolve when Restart can resume the launch's conversation again): each capture pass
resolves the silent-hook and resume-withdrawn kinds only when the generic restart offer is Resume, rather than merely
when a captured conversation exists, including for reports admitted before startup publishes the entry. A pass with no
unresolved resolving kind for the current launch skips the store; an eligible pass resolves with two indexed updates in
one transaction.

enforced_by:
test:crates/farhelm-supervisor/src/service/capture.rs::a_late_report_resolves_silent_hook_history_across_supervisor_restart,
test:crates/farhelm-supervisor/src/service/capture.rs::late_grok_reports_suppress_new_warnings_but_only_resume_resolves_them,
test:crates/farhelm-supervisor/src/service/capture.rs::notification_resolution_skips_transactions_without_eligible_history
