# A session's status follows its agent

The dot, the age, the sounds, the phone alerts and the warnings of a session follow what its agent actually did, not a
redraw, a restart of Farhelm or an old state. Eleven fixes, in eleven small PRs.

## Goal

- After a machine's supervisor restarts, Uninstall refuses while a directly integrated agent's process has not been
  checked, even when the session was recorded as exited. Once the process is found gone, or is read and has exited,
  Uninstall goes ahead as today. The refusal says that the check is not finished, and the session keeps showing as
  exited, with "stopped by user" where it had it, as long as the app had already shown that.
- A Claude question whose footer breaks across two rows in a narrow terminal shows as waiting.
- A directly integrated agent's age and unseen dot move when it works, finishes or asks something, not when it answers a
  changed model or reports usage at rest, and not because Farhelm read old output again. Work that finished while
  Farhelm was down still shows as unseen.
- Resizing a window does not make an idle session look busy or freshly active.
- Sending Codex or Muse a command such as `/model` does not bring up the warning that the agent's conversation was not
  reported. Where Farhelm cannot tell a command from a prompt, the warning says only what is true either way. An agent
  that has already exited brings up none.
- When deleting a session's container failed, hovering its dot says so and points to Hosts, instead of saying that it is
  busy.
- A session marked unread while open stays unread across a restart of the app or a reconnect, until the user leaves it
  and returns or new output arrives.
- A notification's time says when it was sent, not "last activity".
- When a timed mute ends late (the computer slept, say), output from after the end shows as unseen.
- A phone alert that was switched off, or whose question was answered, while another alert was being sent is not sent.
- Starting the app does not chime for a status that changed on a remote machine while the app was closed.

## Outcomes

- `trailing-refused-host-exited-after-supervisor-restart.md` (`fix code`), PR 6. Decision: among the 13 rare cases to
  fix. Either save the refusal across a restart, or mark a session whose agent process has not been read yet so that
  Uninstall waits or refuses. About 90 lines with tests.
- `narrow-claude-question-reads-idle.md` (`fix code`), PR 2. Join the last rows before looking for the phrase, and add a
  test with a split line. About 25 lines.
- `direct-agent-activity-dated-by-any-line.md` (`fix spec+code`; R-R1Z4Y, R-5T2HF), PR 4. Count a line as activity only
  during a turn or when a question is asked. In the full shape, also keep the saved time for replayed output and decide
  how work finished during the downtime still becomes unread. About 90 lines. The rule states the behavior.
- `viewer-resize-counts-as-agent-activity.md` (`fix code`), PR 3. Remember the terminal's size with the compared text,
  and treat the first sample or two after a size change as a new starting point. About 65 lines.
- `slash-command-triggers-silent-hook-warning.md` (`fix spec+code`; R-C7QWK, R-JWRWJ), PR 5. Start the clock when the
  agent is first seen working after an Enter, and skip launches that have exited. Cheaper alternatives are named:
  ignoring lines that start with a slash, or softer wording. About 70 lines. The rule states the behavior.
- `trailing-seen-dot-hardcodes-busy-on-delete-failure.md` (`fix code`), PR 1. Use the deletion's own reason when there
  is one, else the busy reason, with a test for a failed deletion. About 25 lines.
- `manual-unread-erased-by-app-restart.md` (`fix spec+code`; R-91S3P, R-S6QD9), PR 9. Remember a manual unread mark
  across restarts and reconnects until the user leaves the session and returns or new output arrives. Make the rules
  agree, and change the two tests that pin the reset. About 80 lines.
- `notification-time-called-last-activity.md` (`fix code`), PR 11. Give notifications their own wording, such as "Sent
  {time}", or show the bare time. About 15 lines.
- `late-mute-expiry-marks-later-output-seen.md` (`fix spec+code`; R-5PHKR), PR 7. For a mute that ends by its timer,
  limit the recorded activity time to the deadline, and say so in the rule. About 25 lines.
- `batched-ntfy-alerts-ignore-late-changes.md` (`fix code`), PR 8. Take one due alert per turn of the loop, so that
  settings and withdrawals apply before each send. About 55 lines.
- `startup-chime-for-old-remote-status.md` (`fix code`), PR 10. Either record each session's first live status silently,
  or treat a stale status as unknown, which also silences every later reconnect. About 60 lines.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

### The maintainer's

- All eleven are fixed in code (2026-12-24): one is among the 13 rare cases to fix, six are among the ordinary bugs to
  fix, three are messages that must become true, and the unread mark surviving a restart was chosen by name.
- Each message fix is the smallest correction that makes it true.
- 2026-12-24, `finished-while-away`: when a directly integrated agent finishes work or asks a question while its
  supervisor is down, does the session turn unread or keep the older time? Choice: "Finished work turns unread". Its age
  counts from when Farhelm read it. A question keeps the older saved time.

### The planner's

- Uninstall: mark the unread process instead of saving the refusal. Saving it needs a database step and would miss a
  process that hangs without ever having been refused. The mark is the provisional Unknown the supervisor already sends,
  so no message or protocol version changes, and the sidebar keeps showing the exit it had.
- The mark holds whenever an open connection to the agent's process cannot say that it ended, not only before the first
  reading. Otherwise a connection lost after the agent was seen running would let Uninstall go ahead over it.
- A process that hangs forever keeps Uninstall refused until it ends or answers. The outcome accepts "waits or refuses",
  and Delete already refuses the same session. While that lasts, a sandbox holding the session is not suspended for
  being idle either (R-AM9XZ counts an unknown status as busy).
- A recorded Interrupted is left alone. It is only recorded when the computer restarted, which ended the process.
- Claude's footers: all footer phrases are looked for in the joined rows, not only the question's. Otherwise a narrow
  model picker, which shares "esc to cancel", would begin to read as waiting.
- Resize: two baseline samples, the upper end of "the first sample or two". The size is read after the text, so one
  sample can miss a redraw that is still arriving.
- Silent-hook warning: the outcome's first shape, the clock, rather than softer words alone. A true but needless
  notification after every `/model` would still teach the user to ignore it. The clock is used only where it is needed
  and can be read: agents that report with their first prompt and whose working screen is recognized (Codex and Muse).
  Agents that report at startup, Claude among them, are overdue after any Enter, so their timing and words stay true.
  Change counting calls any redraw work, a command's menu included, so Antigravity's terminal keeps the Enter and gets
  the softer words.
- The unread mark needs nothing new in the database. Mark unread already deletes the seen record, and a session that was
  open before has one unless it was marked unread. So the app only has to stop adding a mark to the session it brings
  back. A mark set before the update is kept too. The cost: when the very first automatic mark of a session failed, that
  session also stays unread until the user returns to it, the safe direction.
- Alerts: one alert per turn of the sender's loop, rather than re-checking inside the batch.
- Startup sounds: the first shape. The second would silence every reconnect. It is tracked per host, because the app
  shows a host as connected before that host's first list has arrived, so a per-row check would still ring.
- On 2026-12-24 the maintainer approved the new wording of these rules as quoted under "Spec compliance": R-H041Z,
  R-T1YQK, R-4WQD3, R-N0Z5E, R-BDDCN, R-ZYMSN, R-91S3P, R-S6QD9, R-G6GBH, R-KD04V.

## Implementation outline

### PR 1: the dot after a failed deletion (`session_list/seen.rs`)

`dot` in `crates/gui/farhelm-gui/src/session_list/seen.rs` gives `Blocker::Busy.reason()` for every held row. Use
`super::environment::deleting_reason(session.key, cx)` when it answers, else the busy reason (R-4S0RT). Test in
`session_list/environment_tests.rs`, beside the existing deletion tests: a failed deletion gives the deletion's
sentence, a plain hold gives the busy one.

### PR 2: Claude's split footers (`agent_kind/screen_reader.rs`)

In `ClaudeReader::read` and its `trust_prompt`, join the last `CLAUDE_FOOTER_LINES` rows into one string with single
spaces, lowercased, and look for every footer phrase there: the transcript view's, the model picker's, "esc to cancel"
and the trust question's. Codex's per-row check stays, since its title signals too. No other reader changes.

Tests: a 45-column question footer broken over two rows reads Waiting; a broken model-picker footer still reads as it
does unbroken; a draft in the input box that contains such words changes nothing. Uncertain: whether Claude wraps or
clips its footer at those widths. The fixture is hand-made and named as such (R-554ZY).

### PR 3: a resize is not work (`service/ticker.rs`)

`sample_terminals` reads the text, then the size. Add `ActivitySample::note_size(size)`, called before `observe_screen`,
which keeps the last size and, when it changed, a count of two baseline samples. In `observe_screen`, text that differs
during a baseline sample replaces the comparison without counting as a change and without touching the quiet streak.
Readings from recognized content are unaffected (R-R1Z4Y). A continued drag keeps renewing the two samples.

Tests: an idle generic session whose text is rewrapped for two samples after a size change stays idle, with no dated
activity and no work start; a third differing sample counts; a recognized working screen still dates during the
baseline; after a supervisor restart a rewrap does not end the unknown state (R-GPJJR).

### PR 4: a direct agent's activity (`direct_agent/runtime.rs`, `driver.rs`, `acp.rs`)

`Core::on_stdout_line` dates activity with every line. Give `DirectAgentDriver` a cheap method beside `phase()` that
returns the open turn's number, if any, and how many questions and permission requests wait. Compare it, and whether the
driver is starting, before and after `on_line`:

- A live line dates activity when the agent was starting or had a turn open with nothing waiting, before or after it,
  when the open turn's number changed on it (a turn can end while a question waits, R-HCKBW), or when the number of
  waiting questions grew.
- A replayed line (the condition `output_effects` already uses) dates it only when the open turn's number changed on
  that line, which means that the turn ended or a queued prompt was sent. Everything else keeps the checkpoint's time.

The docs of `last_activity_at` in `crates/farhelm-proto/src/lib.rs` and of the ticker's direct-agent branch say what
counts, by citing R-R1Z4Y. The checkpoint's format does not change. No timestamps are added to the agent host's records:
getting both the age and the unread mark right would need a new field between Farhelm's parts and about twice the work.

Tests in `direct_agent/runtime/tests.rs`: an idle reply to a settings change and an idle usage update keep the time; a
line during a turn moves it; a turn that ends while a question waits moves it; a question moves it once and later lines
while it waits do not; a replayed end of turn dates now; a replayed question and replayed text in an open turn keep the
saved time. `a_prompt_dispatched_by_history_starts_now` keeps passing unchanged.

### PR 5: the silent-hook warning (`service/ticker.rs`, `service/capture.rs`, `service/notifications.rs`)

For a kind that reports with its first prompt (`RestartReadiness::FirstPrompt` or `FirstPromptWithHooks`) and whose
reader answers `has_screen_rules()`, the sampler stores `work_after_input: Option<Instant>` in `ActivitySample` at the
first sample that recognizes work once `run.first_input` is set. It resets with the sample, and so never outlives a
relaunch or a supervisor restart. `report_liveness_tripwire` counts from it for those kinds and from `first_input` for
the others, and skips any launch whose outcome `is_terminal()`. What qualifies as an Enter does not change (R-F0RZ4,
R-SQ4MM, R-WH73Z), nor who is warned (R-4WRGJ).

`hook_silent_text` drops "so it should have by now" for the agent that is still timed from the Enter: "Antigravity
normally reports its conversation to Farhelm after your first prompt. If you have sent one, the report is missing. Until
it arrives, Restart cannot resume this conversation." The feedback sentence after it stays.

Tests: `hooked_launches_warn_once_after_input`, `a_preparation_enter_stays_quiet_until_a_later_agent_enter` and the
`silent_hook_session` seeds gain recognized work where their agent is Codex or Muse. New ones: an Enter with no
recognized work gives no warning there; Claude still warns from the Enter; an exited launch gives none; Antigravity
warns from the Enter with the new text (`silent_hook_advice_follows_each_eligible_agents_restart_timing` changes with
it). The user-facing text review applies.

### PR 6: Uninstall waits for an unread agent (`service/status.rs`)

In `session_status`, where the evidence is unattributed and the recorded outcome speaks: when the session has a runtime
that is not closed and the record is `Exited`, return provisional `Unknown` (`unknown_authoritative` stays false)
together with the record's annotation. An exit the core witnessed never reaches this branch, so a session does not
change after Stop or a lost connection. Once the host is gone or read, today's precedence applies. A recorded or
reported failure still ranks above it, and the permanent refusal stays as it is (R-CF6Z6, R-1PMHJ).

The annotation travels along because the helm keeps only the status for a provisional Unknown and takes the rest of the
row from the reply; without it "stopped by user" would vanish (R-ZKTPS, R-FPF2W). The app reads an annotation only on an
exit. The docs of `session_status` and of `SessionInfo::annotation` in `crates/farhelm-proto/src/lib.rs` say so.

In the helm only the refusal's words change. `require_no_running_sessions` already refuses for a session that is not
known to have ended (R-SJSYW, R-K8PV2), and the session list keeps its cached exit (R-PR742). But "Stop those sessions"
is no advice for a row that shows as exited (R-0GZCQ). When any counted session's status is provisionally unknown, the
refusal adds: "Farhelm has not finished checking whether every agent there has ended, even if a session shows as exited.
Wait a moment, then choose uninstall again. If this keeps happening, restart that machine first." The user-facing text
review applies. A Restart from the marked bar checks `bulk_startable` against the same status (`service/core.rs`) and
would now answer that "the session changed while it waited". Ask for the retrying host's own refusal
(`retrying_host_refusal`) before that check, as the bulk Replace check does, so the user still learns what is wrong
(R-0GZCQ).

Not built: a saved refusal, a new wire field. A host without an identity shows no status until then, the gap R-A2A3P
accepts.

Tests: in `service/status.rs`, `a_host_refused_for_good_lists_as_an_authoritative_unknown` ends with a loop over other
links; keep that name on the refused part, which three rules cite, and move the rest to a new test: connecting, and a
lost connection whose core saw no exit, read provisional Unknown with the annotation over a recorded exit; closed keeps
Exited; a witnessed exit keeps Exited; Interrupted keeps Interrupted. In `service/core/tests/direct_agents.rs`, modelled
on `a_failed_delete_keeps_a_refused_host_s_session_unknown`: a reload in front of a socket that never answers lists the
exited session as provisional Unknown, and as Exited once the socket is gone. In the helm: the kept exit keeps its
annotation, and Uninstall refuses, names the session and gives the new sentence. A marked Restart in front of a silent
host names the host.

### PR 7: a mute that ended late (`store/session_mutes.rs`)

In `unmute_session`, a timed end writes the smaller of the observed activity and the deadline in seconds. The seen stamp
only moves forward in the database, so a later mark that exists already is kept. Unmute by hand and the held sort order
do not change (R-XPFWZ). The docs of `SeenRecord`, `unmute_session` and `expire` say that a timed end stores no later
stamp than the deadline, citing R-5PHKR. Test beside `a_timed_expiry_dates_its_mark_by_the_deadline_not_the_scan`: with
cached activity after the deadline, the record holds the deadline and the session reads unseen; a mark later than the
deadline is kept.

### PR 8: one alert at a time (`crates/farhelm-helm/src/ntfy.rs`)

`Attention::take_due` returns the earliest due alert instead of all of them, and the sender's loop reads the settings
and delivers that one. `sleep_until_due` returns at once while more are due, so withdrawals and settings that arrive
during a slow send apply before the next (R-Q0EM9, R-JGNN8, R-30P76). The rate window is untouched (R-69TPN).

Tests with a stand-in server that stalls on the first request: switching alerts off meanwhile leaves one request; a
second session whose wait ends meanwhile is not sent. The existing `take_due` tests take alerts one by one.

### PR 9: Mark unread survives a restart (`session_list.rs`, `session_list/selection.rs`)

Today a new UI session (an app start or a reset) forgets what its automatic mark last acted on, so the open session is
marked again. In the app, `Current` in `session_list.rs` remembers the session that is brought back as open: the one
still selected after a reset, or, when nothing has been open yet in this UI session, the automatic pick if it is the
latest visit (the first entry of the visit history, or the last selection while the history is empty). The pick may come
later than the first settle, when the first list has no rows. An older visit picked because the latest one is not listed
does not count, since it was not open, and neither does a session picked only because it is the newest. For the
remembered session, `selection::seen_due` sends nothing on its first evaluation when the row has no seen record. It
still records the activity it saw, so later output is marked as today. The memory is dropped once the user leaves the
session. A record that is only older than the activity is marked as today, also after a break.

Nothing changes in the helm, its database or the seen route. The docs of `Current::stamped` and `seen_due` say why.

Tests: `a_reset_rebuilds_the_list_keeps_a_listed_selection_and_shows_a_dismissable_notice` and
`a_new_snapshot_without_a_break_starts_the_seen_memory_over` pin the reset; both change to cover a session with no
record (stays unread) and one with an older record (marked again), and the first one's citation of R-KD04V is reworded.
New: a fresh app start; output that arrives afterwards marks; leaving and returning marks; a newest-created pick marks,
and so does an older visit picked because the latest one is not listed. The docs cite R-91S3P for when an unread mark
ends.

### PR 10: no chime for old news (`sounds/owner.rs`, `sounds/rules.rs`)

`Heard` in `crates/gui/farhelm-gui/src/sounds/owner.rs` gains the set of hosts already seen connected with a successful
list (`RefreshView::Ok`) in this UI session. An observation carries the sessions of listed hosts outside that set, and
`SoundRules::events` records their statuses without sounding them. The set never shrinks, so a later reconnect sounds as
today. A reset starts it over, like the rest of the sounds' memory. A session whose host is not in the hosts collection
is judged as today. Phone alerts already have such a baseline (R-XZV0T). The manifest of
`crates/gui/farhelm-gui/src/layers`, which owns the sounds, gains its missing dependencies on the session list module
and `crates/farhelm-proto`.

Tests in `sounds/owner/tests.rs`: a remote session goes from running (old) through connected-without-a-list to waiting
with the first list and is silent; its next change rings; after a disconnect and reconnect a change rings; after a reset
while the host is away, its next first list is silent. Known and accepted: the helm reads sessions just before hosts, so
a first list that lands between the two reads can still chime once, and so can one during which a session is created
there. Reading hosts first would make the common case chime.

### PR 11: when a notification was sent (`notices_bell.rs`)

`entry` in `crates/gui/farhelm-gui/src/notices_bell.rs` borrows the session list's age wording. Build
`Sent <local time stamp>` with `local_time::stamp` for the accessible name and the hover help; the visible age stays
(R-ACM8Z). Test: `entries_are_newest_first_with_new_ones_set_apart_and_resolved_greyed` expects the new words. The
user-facing text review applies.

## PR stack

| #  | Bookmark                     | Findings                                                | Size | Rule files edited                                                                                                                                           |
| -- | ---------------------------- | ------------------------------------------------------- | ---- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1  | `01-failed-deletion-dot`     | `trailing-seen-dot-hardcodes-busy-on-delete-failure`    | ~25  | none                                                                                                                                                        |
| 2  | `02-split-footers`           | `narrow-claude-question-reads-idle`                     | ~25  | `crates/farhelm-supervisor/src/agent_kind/INTERNALS.md`                                                                                                     |
| 3  | `03-resize-baseline`         | `viewer-resize-counts-as-agent-activity`                | ~65  | `crates/farhelm-supervisor/src/service/status/CONTRACT.md`, `CONTRACT/agent-integration.md`, `CONTRACT/harness-shells.md`, `CONTRACT/session-status-row.md` |
| 4  | `04-direct-activity`         | `direct-agent-activity-dated-by-any-line`               | ~90  | `crates/farhelm-supervisor/src/service/status/CONTRACT.md`, `crates/farhelm-proto/CONTRACT.md`, `CONTRACT/session-status-row.md`                            |
| 5  | `05-silent-hook-clock`       | `slash-command-triggers-silent-hook-warning`            | ~70  | `CONTRACT/notifications-notices.md`, `crates/farhelm-supervisor/src/service/capture/CONTRACT.md`                                                            |
| 6  | `06-uninstall-unread-agent`  | `trailing-refused-host-exited-after-supervisor-restart` | ~90  | `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, `crates/farhelm-supervisor/src/service/status/CONTRACT.md`                                        |
| 7  | `07-late-mute`               | `late-mute-expiry-marks-later-output-seen`              | ~25  | `crates/farhelm-helm/src/session_list/INTERNALS.md`, `crates/farhelm-helm/src/session_list/CONTRACT.md`, `CONTRACT/session-status-row.md`                   |
| 8  | `08-one-alert-at-a-time`     | `batched-ntfy-alerts-ignore-late-changes`               | ~55  | `crates/farhelm-helm/src/notices/INTERNALS.md`                                                                                                              |
| 9  | `09-unread-survives-restart` | `manual-unread-erased-by-app-restart`                   | ~80  | `CONTRACT/session-status-row.md`, `CONTRACT/helm-connection.md`                                                                                             |
| 10 | `10-quiet-first-list`        | `startup-chime-for-old-remote-status`                   | ~60  | `CONTRACT/notifications-alerts.md`, `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (manifest only)                                                         |
| 11 | `11-notification-sent-time`  | `notification-time-called-last-activity`                | ~15  | none                                                                                                                                                        |

## Dependencies

None. These queued plans share text or code with this one, and either order works:

- `restored-backup-keeps-newer-work` edits R-PR742, R-8F034, R-DGZFS, R-1PMHJ and `entry_info` in `service/status.rs`,
  and adds a second cause of an authoritative unknown. This plan relies only on the provisional case.
- `direct-approvals-show-the-action` changes the signature of the driver's `on_line` and `Core::on_stdout_line`. PR 4
  adds its comparison around whichever call is on main.
- `direct-history-survives-restart` and `failed-restart-keeps-conversation` work in `direct_agent/runtime.rs`, and
  `restart-finds-the-conversation` in `service/capture.rs`. Neither the activity time nor the warning's trigger is
  theirs.
- `direct-agent-codex` is held. If it lands first, its driver implements PR 4's method too.

Where another plan has changed a rule text quoted below, keep its words and add only this plan's change.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/status-follows-the-agent`: after claiming the plan, find its directory with
`cargo xtask records path plan/status-follows-the-agent`, then invoke the `agent-resumeable` skill with that file's
absolute path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the
version-control state first. If it does not exist, this is a fresh start.

### Who does the work

No part of the executing session's own work goes to a weaker model or a lower effort than its own. Never invoke, load or
follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already active, this plan is the instruction to
stop it. Sub-agents at the session's own model and effort are fine, and worth considering when independent
investigations or fixes can run in parallel. Agents that could get in each other's way work in separate worktrees or jj
workspaces, and the executing session merges their results and owns the stack and every PR.

These are exempt from that rule because they exist to be independent of the author: the review gate below, the scope
reassessment, and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", names (the resume check, the cold
reads, the spec-compliance review and the user-facing text review). A reviewer whose model the harness cannot start
itself is launched through the `scode-harness-shellout` skill.

### Pull requests

Build one linear stack of draft PRs with the `jjstack` skill, based on `main@origin`, or on this plan's own open PRs
when it resumes, never on another plan's PRs. Bookmarks are `plan/status-follows-the-agent/<nn>-<short-name>`. Never
mark a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking
a correction on top.

Each fix is executed as `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", describes. Its
PR carries the agreed change with its tests and any rule text, moves the outcome's entry from `TRIAGE_OUTCOMES.md` to
the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final Execution field, and removes the finding's file and its line in
`review_feedback_queue/INDEX.md`.

NOTE: This plan has the maintainer's exception (2026-12-24) to that file's one PR per outcome. Up to about five small
fixes, each about 40 lines or fewer with its tests, share one PR when they change the same code, and the PR's
description lists the findings it settles. A larger fix keeps its own PR, and so does every fix that changes a rule
about security or approvals. A fix and its rule text are never split across PRs. The PR stack above already applies
this; regroup only when the code turns out to call for it, within the same limits, and log why.

Commit messages, PR text, changelog fragments, tests and validation follow root `AGENTS.md`, `.agents/validation.md`,
`.agents/test-evidence.md` and `.agents/test-authoring.md` as they stand when the plan runs. This plan never edits
`plans/`, and it leaves docs pages to `website/AGENTS.md`, "Regular changes do not edit docs pages".

### Review gate

Before a PR counts as finished, a fresh general-purpose agent on `opus` at `high` effort reviews it with a fresh
context. That model and effort are a demand, not a suggestion. Its prompt names the repository root, the commit range,
the file its findings go to, and this charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, behavior that differs from
> the plan's acceptance criteria), for design (whether the change fits the codebase and the goal, and whether a simpler
> shape would do), and for idiomatic code in the languages involved. Apply `.agents/test-authoring.md` to any test it
> adds or changes. Report findings to the named file, most severe first, each with the file, the quoted code, what is
> wrong and the smallest fix. Edit nothing and touch no version-control state.

Settle what it finds before moving on. The spec-compliance review comes after that, when `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11, calls for it.

### Changing the plan while it runs

Log every consequential choice as it is made, with the label DECISION and the alternatives considered.

Before building something the outline does not describe (a new subsystem, new saved state, a second copy of a mechanism
the repository has, or a generalization nobody planned), have a fresh-context sub-agent at the session's own model and
effort review the departure. Give it the outcomes, the decisions, the outline, the current diff, what changed, why it is
needed and which simpler alternative was ruled out, with this charter:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Repeated corrective reviews of one component call for the same reassessment before another repair round.

Line counts are estimates from triage, not limits, except where an outcome's entry states a size gate. Going over a gate
is a block, counted for that outcome alone when fixes share a PR. Drop machinery the outline proposed when the agreed
behavior holds without it.

### When nobody can answer

Nobody watches this run. Never ask the maintainer anything in conversation, not even an optional question or an offer of
more work. A fork within the agreed scope is decided and logged. A wider scope, a weaker guarantee, an agreed behavior
left out, a size gate an outcome's entry sets and the fix exceeds, a finding whose premise no longer holds, or a rule
change that needs the maintainer and is not listed below is a block (`plans/.agents/executing.md`, "Executing one plan",
step 10): finish and push the work that does not depend on the answer first. A review finding or a log entry never
authorizes such a change. Things worth knowing and possible follow-ups go into the report, as statements.

A finding that another change has already fixed is not a block: confirm it on `main`, then settle its outcome with the
bookkeeping alone and say so in the PR.

### Resource watchdog

Right after the resume protocol and before the first delegation, start the watchdog of the `scode-build-goal` skill, as
that skill's "Resource watchdog" section describes, including its verification, its fallback and what to do on an alert.
The script is `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. The status file is
`farhelm-plan-status-follows-the-agent-watchdog.json` in the parent directory of the executing checkout, never in the
record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch directory,
and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run its `check`
before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-SJSYW, R-K8PV2: Uninstall reads the live list, and a session of unknown status counts as not ended (PR 6).
- R-PR742, R-CZ0W6: a provisional Unknown keeps the status the list last had, so an exit the app already showed still
  shows after a restart (PR 6).
- R-CF6Z6, R-1PMHJ, R-GPJJR: failure reports, the permanent refusal and the state before adoption keep their meaning (PR
  6).
- R-ZKTPS, R-FPF2W: a stopped session keeps its stop wording and mark across a supervisor restart (PR 6).
- R-0GZCQ: the refusals of Uninstall and of a marked Restart give advice that works (PR 6).
- R-8F034: an Unknown is authoritative only for the causes that rule names; the one PR 6 adds is provisional (PR 6).
- R-MQYER, R-RATX7, R-AM9XZ: a listed change earns a hint; Interrupted stays; unknown counts as busy for idle suspension
  (PR 6).
- R-A2A3P: a row with no cached status shows none until new evidence arrives (PR 6).
- R-GK71Z: a screen reading never creates lifecycle state (PRs 2, 3, 5).
- R-X67KB, R-HSP22, R-5TEBF: a definite gap in reading Claude is fixed; detection stays best effort (PR 2).
- R-8V78A, R-8TS0Q: one last-active time decides age and unseen; a redraw does not count, and only a real start of work
  moves a session up (PRs 3, 4).
- R-89R2Z, R-MENA7, R-QRGDS: a baseline dates nothing, and a published time is the observation's (PRs 3, 4).
- R-4TAK1: an orderly stop takes no final checkpoint, so replay after it is normal (PR 4).
- R-BHMV9: no message, field or format changes between helm and supervisor, so the protocol version stays (PRs 4, 6).
- R-F0RZ4, R-SQ4MM, R-WH73Z, R-4WRGJ, R-KNZ9K: which Enter qualifies and who is warned do not change (PR 5).
- R-4S0RT, R-ACM8Z: a failed deletion points to Hosts (PR 1); notifications keep their age and full time (PR 11).
- R-QCJP5, R-XPFWZ, R-WYVYZ, R-DNNJY: a mute's end marks seen through what was current when it ended, and wakes others
  only on a change (PR 7).
- R-JGNN8, R-30P76, R-69TPN, R-8XZ82, R-645Y8, R-B9485, R-898F6, R-PZ5XH: withdrawal, grace, rate window, content, and
  settings and quiet hours at each send (PR 8).
- R-M429Y, R-399SH, R-CH7N8, R-T6SEX: which marked sessions may restart or be replaced does not change (PR 6).
- R-STXSN: a gap in a product promise is stated in the product part (PRs 3, 4, 7).
- R-M47XV, R-TQH4R, R-6B2BH, R-PFA82: a failed automatic mark is only logged; the open session survives a reset; the
  memory added here ends with its UI session (PR 9).
- R-6A50T, R-MG4R6, R-0QZ1T: replay never dates the chat's history; only a real start of work moves the sort key (PRs 3,
  4).
- R-HCKBW, R-2FVZK: a finished turn withdraws its questions; a restored state is what the host held (PR 4).
- R-48XTJ: shared code asks a kind's reader and report timing, never for a named agent (PRs 2, 5).
- R-KT45S, R-F64VS, R-4DGJ9: a host's report only makes Uninstall refuse (PR 6); a changed maintainer decision is
  reconciled across its rules (PR 9).
- R-ZXCRA, R-KTGQA, R-XZV0T: blocked sounds like waiting, the open session stays quiet, alerts have their own baseline
  (PR 10).

### Must change

Rule files hold a summary line and a detail section per rule; both are quoted. Each PR also adds its new tests to the
rule's `enforced_by`, and the owning module's history under `spec-lore/` gets a dated entry for each rule whose meaning
changes, R-KD04V included.

#### R-554ZY, `crates/farhelm-supervisor/src/agent_kind/INTERNALS.md`, PR 2

Follows from the outcome. The split footer has no capture, so it joins the list of hand-made screens. The summary is
unchanged.

Current:

> Summary: The dedicated readers' rules are held to real screens captured from the vendors' current releases, except
> layouts no capture shows yet, held to hand-made or assembled screens until captured (accepted gap; cases in detail).
>
> For the capture procedure, see R-A47QM.
>
> Some layouts have no capture of their own. Until a capture covers each one, its tests use a hand-made screen: a
> `*-derived-*` fixture (`docs/agent-screen-fixtures.md`), or a screen written or assembled in a unit test. Four such
> layouts were seen in live drift runs, and their screens are reconstructed from those runs. Claude Code 2.1.341 showed
> a new model-picker footer (R-B2YZD) and a finished turn with the old background wait still above the reply and
> turn-end line (R-SGKRV). Codex 0.175.0 showed a trust footer with `^c quit`, and Antigravity 1.5.27 showed model and
> effort on their own row below the trust menu (both R-PQ813). Muse 1.5.1's `Calling tools` line was captured only above
> a shell approval (R-H5FRR); its Working test places that captured line above the captured idle composer. Claude's
> `running Stop hook · ` timer prefix (R-SGKRV) and Muse question controls broken across rows (R-H5FRR) are tested only
> on hand-written or edited screens.

Proposed:

> Summary: The dedicated readers' rules are held to real screens captured from the vendors' current releases, except
> layouts no capture shows yet, held to hand-made or assembled screens until captured (accepted gap; cases in detail).
>
> For the capture procedure, see R-A47QM.
>
> Some layouts have no capture of their own. Until a capture covers each one, its tests use a hand-made screen: a
> `*-derived-*` fixture (`docs/agent-screen-fixtures.md`), or a screen written or assembled in a unit test. Four such
> layouts were seen in live drift runs, and their screens are reconstructed from those runs. Claude Code 2.1.341 showed
> a new model-picker footer (R-B2YZD) and a finished turn with the old background wait still above the reply and
> turn-end line (R-SGKRV). Codex 0.175.0 showed a trust footer with `^c quit`, and Antigravity 1.5.27 showed model and
> effort on their own row below the trust menu (both R-PQ813). Muse 1.5.1's `Calling tools` line was captured only above
> a shell approval (R-H5FRR); its Working test places that captured line above the captured idle composer. Claude's
> `running Stop hook · ` timer prefix (R-SGKRV), Claude's dialog footers broken across rows and Muse question controls
> broken across rows (R-H5FRR) are tested only on hand-written or edited screens.

#### R-R1Z4Y, `crates/farhelm-supervisor/src/service/status/CONTRACT.md`, PRs 3 and 4

PR 3 carries the resize words in the summary and the first paragraph, PR 4 the rest. Both follow from the outcomes; the
last paragraph is the maintainer's answer to `finished-while-away` (2026-12-24).

Current:

> Summary: A sample dates activity when it reads working (from change counting only on an actual change) or when waiting
> begins; a question that stays on screen and an idle reading never do.
>
> Beyond R-4WQD3 (last active is the last time the agent was seen working or the moment it started waiting): a working
> reading from recognized content dates activity on every such sample; a working reading from change counting dates it
> only when the screen actually changed, since change counting's working also covers the quiet samples before it decays.
> The sample where waiting begins dates it. A question that stays on screen does not refresh it, and idle never does.
>
> A directly integrated agent's activity is the runtime's own time of the last thing the agent did, which the ticker
> holds and publishes by the same quantum rule as a sampled screen's.

Proposed:

> Summary: A sample dates activity when it reads working (from change counting only on an actual change that is not a
> resize's redraw) or when waiting begins; a question that stays on screen and an idle reading never do; a directly
> integrated agent's protocol lines follow the same idea (detail).
>
> Beyond R-4WQD3 (last active is the last time the agent was seen working or the moment it started waiting): a working
> reading from recognized content dates activity on every such sample; a working reading from change counting dates it
> only when the screen actually changed, since change counting's working also covers the quiet samples before it decays.
> The first two samples after the terminal's size changed are a new starting point for change counting: what differs in
> them is taken for the redraw, so it neither dates activity nor starts a working reading, and work that starts within
> them is noticed about two samples later. The sample where waiting begins dates it. A question that stays on screen
> does not refresh it, and idle never does.
>
> A line from a directly integrated agent dates its activity while the agent starts or has a turn open and is not
> waiting for the user, when it ends the turn, and when it asks something. A line while a question stays unanswered, or
> while the agent is at rest (the reply to a changed model, a usage update), does not. The ticker holds and publishes
> this time by the same quantum rule as a sampled screen's.
>
> A line that was already in the agent host's journal when the supervisor connected (after a supervisor restart, a lost
> connection, or output it had left waiting, `crates/farhelm-supervisor/src/direct_agent`, R-PS4ZX) carries no time of
> its own and keeps the saved time, unless a turn ended or a queued prompt went out as Farhelm read it: that is dated
> when it is read, so finished work shows as unseen. Accepted gaps: the age of finished work then counts from when
> Farhelm read it, not from when the agent finished, also when Farhelm had read the end once before but not yet saved
> it; and a question asked in that time shows an age from before it was asked, and a session already marked seen can
> stay so.

#### R-H041Z, `CONTRACT/agent-integration.md`, PR 3

Follows from the outcome. The rule's scope to raw-TUI agents, which the maintainer confirmed, stays.

Current:

> Summary: The generic reader reports running on changing text and idle after consecutive unchanged samples, and never
> reports waiting.
>
> Every raw-TUI agent without a dedicated reader uses it, counting changes alone. A directly integrated agent has no
> screen to read: it reports its activity over its protocol (part `direct-agents`).

Proposed:

> Summary: The generic reader reports running on changing text (a resize's redraw aside, R-R1Z4Y) and idle after
> consecutive unchanged samples, and never reports waiting.
>
> Every raw-TUI agent without a dedicated reader uses it, counting changes alone. Text that differs in the first two
> samples after the terminal's size changed is taken for the redraw and starts no work (R-R1Z4Y). A directly integrated
> agent has no screen to read: it reports its activity over its protocol (part `direct-agents`).

#### R-XBHY2, `crates/farhelm-supervisor/src/service/status/CONTRACT.md`, PR 3

Follows from the outcome.

Current:

> Summary: The generic reader counts a session's own samples, never elapsed time: three consecutive unchanged samples
> read idle, anything else live reads running, and it never reads waiting.
>
> Beyond R-H041Z (the generic reader: running on change, idle after consecutive unchanged samples, never waiting): the
> count is three consecutive unchanged samples of the session's own, not elapsed time. Anything else live reads running,
> and it never reads waiting, since a blocked agent and a finished one are equally quiet.
>
> Why: the sampler works through live terminals on a budgeted round robin, so a session's real sampling period grows
> with the fleet; any wall-clock window would eventually report a continuously working agent as idle because the host
> was busy.

Proposed:

> Summary: The generic reader counts a session's own samples, never elapsed time: three consecutive unchanged samples
> read idle, anything else live reads running (a resize's redraw leaves the count alone), and it never reads waiting.
>
> Beyond R-H041Z (the generic reader: running on change, idle after consecutive unchanged samples, never waiting): the
> count is three consecutive unchanged samples of the session's own, not elapsed time. A sample whose text differs only
> as a resize's redraw (R-R1Z4Y) neither adds to the count nor resets it, so an idle session stays idle. Anything else
> live reads running, and it never reads waiting, since a blocked agent and a finished one are equally quiet.
>
> Why: the sampler works through live terminals on a budgeted round robin, so a session's real sampling period grows
> with the fleet; any wall-clock window would eventually report a continuously working agent as idle because the host
> was busy.

#### R-2FVZK, `CONTRACT/session-status-row.md`, PR 3

Follows from the outcome. The summary is unchanged.

Current:

> Summary: After a supervisor restart a live terminal keeps its cached status until real evidence; the first new screen
> alone does not make it running. A directly integrated agent's status comes back from its agent host's checkpoint and
> journal.
>
> The live terminal keeps its last cached status while the supervisor gathers new screen evidence; the first new screen
> alone does not turn an idle or waiting session into running. A witnessed exit, launch error, changed screen,
> recognized wait, or enough unchanged samples replaces the old answer as soon as it is observed.
>
> A directly integrated agent has no screen to sample. Its status is what its protocol said, so after a supervisor
> restart the new supervisor restores it from the agent host's last checkpoint and replays the agent's output from the
> host's journal: a turn in progress, or a pending permission request or form, is running or waiting again as soon as
> the session is reattached.

Proposed:

> Summary: After a supervisor restart a live terminal keeps its cached status until real evidence; the first new screen
> alone does not make it running. A directly integrated agent's status comes back from its agent host's checkpoint and
> journal.
>
> The live terminal keeps its last cached status while the supervisor gathers new screen evidence; the first new screen
> alone does not turn an idle or waiting session into running. A witnessed exit, launch error, changed screen (a
> resize's redraw aside, `crates/farhelm-supervisor/src/service/status`, R-R1Z4Y), recognized wait, or enough unchanged
> samples replaces the old answer as soon as it is observed.
>
> A directly integrated agent has no screen to sample. Its status is what its protocol said, so after a supervisor
> restart the new supervisor restores it from the agent host's last checkpoint and replays the agent's output from the
> host's journal: a turn in progress, or a pending permission request or form, is running or waiting again as soon as
> the session is reattached.

#### R-T1YQK, `CONTRACT/harness-shells.md`, PR 3

Follows from the outcome. The finding names plain shells among the affected sessions.

Current:

> Summary: Bash and Zsh sessions get best-effort activity from the generic reader: Running when bottom-of-screen samples
> change, Idle after unchanged samples, prompt or not (known gaps in detail).
>
> The generic reader (R-H041Z) samples a bounded amount of text from the bottom of the visible screen. It reports
> Running when samples change and Idle after consecutive unchanged samples, whether or not a prompt is visible.
>
> Known gaps: redraws outside the sampled bottom area can go unnoticed, and the time to Idle can grow as more live
> sessions share the same host's sampling budget.

Proposed:

> Summary: Bash and Zsh sessions get best-effort activity from the generic reader: Running when bottom-of-screen samples
> change (a resize's redraw aside, R-R1Z4Y), Idle after unchanged samples, prompt or not (known gaps in detail).
>
> The generic reader (R-H041Z) samples a bounded amount of text from the bottom of the visible screen. It reports
> Running when samples change, except where the change is taken for a resize's redraw (R-R1Z4Y), and Idle after
> consecutive unchanged samples, whether or not a prompt is visible.
>
> Known gaps: redraws outside the sampled bottom area can go unnoticed, and the time to Idle can grow as more live
> sessions share the same host's sampling budget.

#### R-4WQD3, `CONTRACT/session-status-row.md`, PR 4

Decided by the maintainer's answer to `finished-while-away` (2026-12-24), which accepts these gaps in the product
promise.

Current:

> Summary: Last active is the last time the agent was seen working or the moment it started waiting; an idle agent's own
> redraws do not count.
>
> A question left unanswered for three hours shows three hours. What an agent redraws on its own while idle (a hint, a
> summary, a usage counter) does not count.

Proposed:

> Summary: Last active is the last time the agent was seen working or the moment it started waiting; an idle agent's own
> redraws do not count (accepted gaps for a directly integrated agent after its supervisor was away, in detail).
>
> A question left unanswered for three hours shows three hours. What an agent redraws on its own while idle (a hint, a
> summary, a usage counter) does not count.
>
> Accepted gaps: Farhelm does not know when a directly integrated agent finished work or asked something while its
> supervisor was not reading it (a supervisor restart, a lost connection to its host). Finished work counts from when
> Farhelm read it, so the session becomes unseen. A question keeps the time saved before, so its age can be too old, and
> a session already marked seen can stay so.

#### R-GPJJR, `crates/farhelm-supervisor/src/service/status/CONTRACT.md`, PR 3

Follows from the outcome. The summary is unchanged.

Current:

> Summary: A new launch reads running before its first comparison; a reloaded live terminal reports provisional
> `unknown` until fresh evidence (exceptions in detail).
>
> A new launch reads running before its first comparison. A reloaded live terminal instead reports provisional `unknown`
> until a changed screen, a reading from recognized content, or three quiet comparisons give fresh status evidence, so a
> recognized idle prompt ends the gap on its first sample.
>
> Exceptions: a recognized waiting prompt is reported at once, and dead-terminal and recorded-error outcomes bypass the
> provisional state. What the helm shows for a provisional `unknown` is R-PR742.
>
> A directly integrated agent has no comparisons: after a reload its status is `unknown` until its runtime has adopted
> the host, then the restored state's (R-2FVZK).

Proposed:

> Summary: A new launch reads running before its first comparison; a reloaded live terminal reports provisional
> `unknown` until fresh evidence (exceptions in detail).
>
> A new launch reads running before its first comparison. A reloaded live terminal instead reports provisional `unknown`
> until a changed screen (a resize's redraw aside, R-R1Z4Y), a reading from recognized content, or three quiet
> comparisons give fresh status evidence, so a recognized idle prompt ends the gap on its first sample.
>
> Exceptions: a recognized waiting prompt is reported at once, and dead-terminal and recorded-error outcomes bypass the
> provisional state. What the helm shows for a provisional `unknown` is R-PR742.
>
> A directly integrated agent has no comparisons: after a reload its status is `unknown` until its runtime has adopted
> the host, then the restored state's (R-2FVZK).

#### R-5T2HF, `crates/farhelm-proto/CONTRACT.md`, PR 4

Follows from the outcome.

Current:

> Summary: SessionInfo.last_activity_at is unix seconds of the last observed agent terminal change, or protocol event
> for a directly integrated agent; absent decodes to 0, meaning unknown, never 1970, and a receiver then falls back to
> `created_at` for the displayed age.
>
> `last_activity_at` sits beside `created_at` in `SessionInfo`: the last time the supervisor observed that session's
> agent terminal change, or, for a directly integrated agent, the last protocol event from it. Absent means the sender
> predates the field; it decodes to 0, which means unknown and never an instant in 1970. A receiver reads unknown as
> "fall back to `created_at`": the protocol crate's effective activity is the creation time then, and the session list
> shows that as the age (R-7X9TB).

Proposed:

> Summary: SessionInfo.last_activity_at is unix seconds of the last time the supervisor saw the agent working or
> starting to wait for the user (R-R1Z4Y); absent decodes to 0, meaning unknown, never 1970, and a receiver then falls
> back to `created_at` for the displayed age.
>
> `last_activity_at` sits beside `created_at` in `SessionInfo`: the last time the supervisor saw that session's agent
> working or starting to wait for the user, on its terminal or, for a directly integrated agent, in its protocol. Which
> samples and lines count, and the accepted gap after the supervisor was away, are in
> `crates/farhelm-supervisor/src/service/status`, R-R1Z4Y. Absent means the sender predates the field; it decodes to 0,
> which means unknown and never an instant in 1970. A receiver reads unknown as "fall back to `created_at`": the
> protocol crate's effective activity is the creation time then, and the session list shows that as the age (R-7X9TB).

#### R-C7QWK, `CONTRACT/notifications-notices.md`, PR 5

Follows from the outcome. The late clock is the price of the shape the Completion criteria name.

Current:

> Summary: A silent-hook notification fires a minute after the user's first qualifying Enter if the conversation hook
> has not reported, for agents that report by their first prompt (qualifying Enter and accepted gap in detail).
>
> The notification covers a launch whose conversation hook should have reported which conversation the agent is in and
> has not, a minute after the first Enter the user sent it once the agent started. The terminal still accepts input
> during checkout preparation; those lines, newlines inside a bracketed paste or from Shift+Enter, and Enter while the
> latest screen reading shows a recognized dialog leave the timer idle. With no screen reading yet, the ordinary Enter
> rule applies. This notification is for agents that report by their first prompt: Pi and OMP report only after their
> first reply, which can take as long as the first turn, and do not get it.
>
> Accepted gap: an outdated dialog reading can defer the clock to the next Enter.

Proposed:

> Summary: A silent-hook notification fires a minute after the user's first qualifying Enter, or after the agent is then
> first seen working where it reports only with a prompt and Farhelm can see that, if the conversation hook has not
> reported and the agent has not exited, for agents that report by their first prompt (qualifying Enter and accepted
> gaps in detail).
>
> The notification covers a launch whose conversation hook should have reported which conversation the agent is in and
> has not, a minute after the first Enter the user sent it once the agent started. For an agent that reports only with
> its first prompt, that Enter may have sent a command the agent answers by itself, such as `/model`, so the minute
> starts when the agent is first seen working after it. Where Farhelm does not recognize that agent's working screen,
> the minute still starts at the Enter, and the notification can follow such a command (its wording: R-TPNTJ). A launch
> whose agent has exited gets none. The terminal still accepts input during checkout preparation; those lines, newlines
> inside a bracketed paste or from Shift+Enter, and Enter while the latest screen reading shows a recognized dialog
> leave the timer idle. With no screen reading yet, the ordinary Enter rule applies. This notification is for agents
> that report by their first prompt: Pi and OMP report only after their first reply, which can take as long as the first
> turn, and do not get it.
>
> Accepted gaps: an outdated dialog reading can defer the clock to the next Enter, and for an agent timed from its work,
> a turn too short to be sampled, or on a screen Farhelm does not recognize as working, leaves it idle until a later
> turn is seen.

#### R-TPNTJ, `CONTRACT/notifications-notices.md`, PR 5

Follows from the outcome. Softer wording is one of the shapes the Completion criteria name.

Current:

> Summary: The silent-hook warning names the agent and its normal report timing and says Restart cannot resume until the
> report arrives (more in detail). For Grok Build 2.x, the warning and Restart's explanation both distinguish the
> conversation ID from the saved records, and only a missing ID report triggers the warning.
>
> The warning names the agent and when it normally reports its conversation, using the same timing as Restart's
> explanation, and says Restart cannot resume until that report arrives. For Grok Build 2.x both explanations
> distinguish the ID from the saved records (R-S249S). Only a missing ID report triggers this warning. For agents whose
> hooks are passed as launch arguments, it asks users of custom commands to check that they pass on `{farhelm_args}`.
> Grok and Antigravity's warning invites feedback from the help (?) menu, as it does for ordinary launches of the other
> agents.

Proposed:

> Summary: The silent-hook warning names the agent and its normal report timing and says Restart cannot resume until the
> report arrives (more in detail). It calls a report due with the first prompt overdue only when Farhelm saw the agent
> work. For Grok Build 2.x, the warning and Restart's explanation both distinguish the conversation ID from the saved
> records, and only a missing ID report triggers the warning.
>
> The warning names the agent and when it normally reports its conversation, using the same timing as Restart's
> explanation, and says Restart cannot resume until that report arrives. Where the agent reports only with its first
> prompt and the clock started at the Enter alone (R-C7QWK), the user may have sent only a command, so the warning does
> not say that the report should have arrived. For Grok Build 2.x both explanations distinguish the ID from the saved
> records (R-S249S). Only a missing ID report triggers this warning. For agents whose hooks are passed as launch
> arguments, it asks users of custom commands to check that they pass on `{farhelm_args}`. Grok and Antigravity's
> warning invites feedback from the help (?) menu, as it does for ordinary launches of the other agents.

#### R-AX2Y8, `CONTRACT/notifications-notices.md`, PR 5

Follows from the outcome. The Enter no longer starts the clock by itself.

Current:

> Summary: After a supervisor restart, a hooked launch restarts its silent-hook clock at the next qualifying Enter;
> launches stored before this behavior stay unchecked.
>
> A launch that received the hook starts its clock at the next qualifying Enter after the supervisor restarts or the
> launch is relaunched, rather than recovering the time of an earlier Enter. Launches stored before this behavior was
> introduced stay unchecked: they never get the silent-hook warning.

Proposed:

> Summary: After a supervisor restart, a hooked launch's silent-hook clock starts over and waits for the next qualifying
> Enter (R-C7QWK); launches stored before this behavior stay unchecked.
>
> A launch that received the hook starts its clock over once the supervisor restarts or the launch is relaunched, from
> the next qualifying Enter as R-C7QWK describes, rather than recovering the time of an earlier Enter. Launches stored
> before this behavior was introduced stay unchecked: they never get the silent-hook warning.

#### R-JWRWJ, `crates/farhelm-supervisor/src/service/capture/CONTRACT.md`, PR 5

Follows from the outcome.

Current:

> Summary: An injected hook or verified persistent setup (R-1A9YK) arms the diagnostic. The supervisor logs once 65 s
> after the first qualifying Enter following handoff if it has neither a captured identity nor a startup error. A
> session notification also requires a resume command, a report due by the first prompt and no reporter mismatch notice
> for that launch (detail).
>
> Beyond R-C7QWK (a minute after the first Enter the user sent once the agent started): the exact delay is 65 seconds,
> counted from the first input frame queued for the agent's terminal after handoff that holds an Enter
> (`capture::submits_a_line`): a carriage return not preceded by ESC (Farhelm's own Shift+Enter sends `ESC CR` to insert
> a newline), in a frame the grid input path queued for the agent's terminal host. Exceptions: R-SQ4MM, and an Enter
> that answers a recognized dialog (R-F0RZ4).
>
> If the launch still has no identity and no known startup error, the capture pass logs the diagnostic once, even with
> Resume off (R-KR6HV). Only a launch with a resume command (R-QCJFR) whose agent should have reported by the first
> prompt gets a session notification. An earlier reporter mismatch notice for that launch suppresses it (R-4WRGJ).

Proposed:

> Summary: An injected hook or verified persistent setup (R-1A9YK) arms the diagnostic. The supervisor logs once, 65 s
> after the first qualifying Enter following handoff (after the first recognized work following it, for an agent that
> reports only with its first prompt and whose reader has a working screen), if the launch has neither a captured
> identity nor ended. A session notification also requires a resume command, a report due by the first prompt and no
> reporter mismatch notice for that launch (detail).
>
> Beyond R-C7QWK (a minute after the first Enter the user sent once the agent started, or after the work that follows
> it): the exact delay is 65 seconds. For an agent that reports only with its first prompt and whose reader has a
> working screen, it counts from the first sample after that Enter whose reading recognizes work; a reading from change
> counting never starts it, since a menu's redraw looks the same. For the others it counts from the Enter itself. The
> Enter is the first input frame queued for the agent's terminal after handoff that holds an Enter
> (`capture::submits_a_line`): a carriage return not preceded by ESC (Farhelm's own Shift+Enter sends `ESC CR` to insert
> a newline), in a frame the grid input path queued for the agent's terminal host. Exceptions: R-SQ4MM, and an Enter
> that answers a recognized dialog (R-F0RZ4).
>
> If the launch still has no identity and has not ended, in an error or otherwise, the capture pass logs the diagnostic
> once, even with Resume off (R-KR6HV). Only a launch with a resume command (R-QCJFR) whose agent should have reported
> by the first prompt gets a session notification. An earlier reporter mismatch notice for that launch suppresses it
> (R-4WRGJ).

#### R-N0Z5E, `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 6

Follows from the outcome, which names this shape (mark a session whose agent process hasn't been read yet so that
Uninstall waits or refuses). It tightens a guard and weakens nothing.

Current:

> Summary: Status comes from the runtime (Waiting, Running, Idle, Exited, Error on setup/protocol/guard failure even
> after exit; Unknown until adopted and while connecting or reconnecting unless an exit or failure is already recorded,
> or while closed without permanent refusal unless a durable exit or failure is recorded, and authoritative Unknown once
> refused for good unless Error applies (a gone host reads Exited); Stop while starting, `agent_ended`, and R-BDDCN
> precedence in detail).
>
> A running agent reads Waiting while a permission request, with or without a turn open, or a form (R-FW5K0) waits for
> the user. Otherwise it reads Running while it starts or has a turn open, and Idle at rest.
>
> The runtime's status takes the precedence terminals' does, with R-BDDCN's two direct-agent exceptions, so an ordinary
> exit keeps the stop annotation and exit code the session's record holds. A runtime still connecting or reconnecting
> has no fresh status to report, so without a previous reading or a settled outcome the session shows provisional
> Unknown. Only a runtime connected to its host can say what the agent is doing: one that is connecting, catching up,
> reconnecting or closed (without a permanent refusal) reads provisional Unknown even while it keeps the core it served
> before, so the session list changes when the connection does, while a recorded failure, a durable exit, or (while not
> closed) an exit that core witnessed still shows. A closed runtime's own core exit is unattributed per R-1PMHJ, so only
> a durable exit still shows.
>
> Once a runtime refuses its host for good, including after it is later closed, it reads authoritative Unknown even over
> a previous cached reading, a witnessed exit, or a durably recorded non-Error outcome (Exited or Interrupted; R-BDDCN,
> R-PR742). Only Error still shows: from the durable record, a runtime failure report not yielded to a user Stop, or a
> cached launch error, with `agent_ended` false per R-CF6Z6. A runtime reopened on that host after a failed Delete keeps
> the refusal until it adopts the host or finds it gone.
>
> Error is the product's Error for a directly integrated agent (R-NDD3T, R-158VX): the run could not open its protocol
> session (a failed start, including a startup message lost to a stdin the agent closed while staying alive, R-650Q4) or
> lost it (stdout closing with no exit, R-8SQ2T, or a request ID used for two waiting requests, R-FW5K0). Its failure
> report ranks above the agent's exit (R-BDDCN), so the session keeps showing Error, with the message naming the cause,
> after the process ends. A user's Stop while the session was still starting, before any failure, is not a failure, even
> when stopping the agent breaks its stdin before it is reaped within R-650Q4's five seconds: the session is Exited with
> the stop's annotation (R-158VX, R-BDDCN). A run that had already failed keeps its Error after a Stop.
>
> The Error's `agent_ended` says whether the runtime knows the agent's process has ended: set when nothing serves the
> host any more (`Link::Gone`) or an open runtime witnessed the exit on a host it has not refused for good, and clear
> while the agent runs, while the runtime cannot tell (a host it has not read yet or cannot reach, unless it found the
> host gone), once the runtime is closed (`Link::Closed`), and once the runtime refused the host for good, even after an
> exit it witnessed, since a closed or refused runtime cannot speak for the host (R-1PMHJ). It is what lets the app and
> the helm treat a stopped failed agent as ended while the session keeps showing its Error.
>
> A failed start stays failed: an answer the agent gives late to a request the start was waiting on changes nothing, and
> nothing more is sent to the agent.
>
> A conversation clear (R-BWGME) is no startup: the session stays Idle while it runs, with no Running in between, and
> the agent's stderr meanwhile is not shown as checkout notices (R-8SQ2T). A clear whose new conversation cannot be
> guarded fails the run (R-3CZP5): the session is Error, as for a failed start, but its session had opened, so the agent
> ending or a Stop afterwards does not read it as one that never opened. An agent that ends while a clear runs is an
> ordinary exit.

Proposed:

> Summary: Status comes from the runtime (Waiting, Running, Idle, Exited, Error on setup/protocol/guard failure even
> after exit; provisional Unknown while an open runtime cannot tell whether the agent runs, a recorded exit included,
> unless a failure or an interruption is recorded or its core witnessed the exit; Unknown while closed without permanent
> refusal unless a durable exit, interruption or failure is recorded; and authoritative Unknown once refused for good
> unless Error applies (a gone host reads Exited); Stop while starting, `agent_ended`, and R-BDDCN precedence in
> detail).
>
> A running agent reads Waiting while a permission request, with or without a turn open, or a form (R-FW5K0) waits for
> the user. Otherwise it reads Running while it starts or has a turn open, and Idle at rest.
>
> The runtime's status takes the precedence terminals' does, with R-BDDCN's three direct-agent exceptions, so an
> ordinary exit keeps the stop annotation and exit code the session's record holds. Only a runtime connected to its host
> can say what the agent is doing: one that is connecting, catching up, reconnecting or closed (without a permanent
> refusal) reads provisional Unknown even while it keeps the core it served before, so the session list changes when the
> connection does. A recorded failure or Interrupted still shows, as does, while the runtime is not closed, an exit that
> core witnessed. A closed runtime's own core exit is unattributed per R-1PMHJ, so only a durable exit still shows.
>
> A durable exit alone does not show while a runtime that is not closed cannot say that the agent ended, as after a
> supervisor restart: nobody has read that process, and an earlier refusal of it is not remembered. The session reads
> provisional Unknown and still carries the recorded stop annotation, so the session list keeps the status it last had,
> normally that exit as it was worded (R-PR742, R-ZKTPS); a list that had not yet seen the exit goes on showing the
> older status until the process is read or found gone. What reads the live listing counts the session as not ended:
> Uninstall refuses (R-K8PV2) and idle suspension waits (R-AM9XZ). A recorded Interrupted still shows, since it is
> recorded for a restart of the computer, which ended the process.
>
> Once a runtime refuses its host for good, including after it is later closed, it reads authoritative Unknown even over
> a previous cached reading, a witnessed exit, or a durably recorded non-Error outcome (Exited or Interrupted; R-BDDCN,
> R-PR742). Only Error still shows: from the durable record, a runtime failure report not yielded to a user Stop, or a
> cached launch error, with `agent_ended` false per R-CF6Z6. A runtime reopened on that host after a failed Delete keeps
> the refusal until it adopts the host or finds it gone.
>
> Error is the product's Error for a directly integrated agent (R-NDD3T, R-158VX): the run could not open its protocol
> session (a failed start, including a startup message lost to a stdin the agent closed while staying alive, R-650Q4) or
> lost it (stdout closing with no exit, R-8SQ2T, or a request ID used for two waiting requests, R-FW5K0). Its failure
> report ranks above the agent's exit (R-BDDCN), so the session keeps showing Error, with the message naming the cause,
> after the process ends. A user's Stop while the session was still starting, before any failure, is not a failure, even
> when stopping the agent breaks its stdin before it is reaped within R-650Q4's five seconds: the session is Exited with
> the stop's annotation (R-158VX, R-BDDCN). A run that had already failed keeps its Error after a Stop.
>
> The Error's `agent_ended` says whether the runtime knows the agent's process has ended: set when nothing serves the
> host any more (`Link::Gone`) or an open runtime witnessed the exit on a host it has not refused for good, and clear
> while the agent runs, while the runtime cannot tell (a host it has not read yet or cannot reach, unless it found the
> host gone), once the runtime is closed (`Link::Closed`), and once the runtime refused the host for good, even after an
> exit it witnessed, since a closed or refused runtime cannot speak for the host (R-1PMHJ). It is what lets the app and
> the helm treat a stopped failed agent as ended while the session keeps showing its Error.
>
> A failed start stays failed: an answer the agent gives late to a request the start was waiting on changes nothing, and
> nothing more is sent to the agent.
>
> A conversation clear (R-BWGME) is no startup: the session stays Idle while it runs, with no Running in between, and
> the agent's stderr meanwhile is not shown as checkout notices (R-8SQ2T). A clear whose new conversation cannot be
> guarded fails the run (R-3CZP5): the session is Error, as for a failed start, but its session had opened, so the agent
> ending or a Stop afterwards does not read it as one that never opened. An agent that ends while a clear runs is an
> ordinary exit.

#### R-BDDCN, `crates/farhelm-supervisor/src/service/status/CONTRACT.md`, PR 6

Follows from the outcome (see R-N0Z5E). The summary already points to the exceptions in the detail and is unchanged.

Current:

> Summary: The ticker stores one reading per successful capture and replies only map it; a reading chooses only among
> the live statuses of a terminal its host reports alive, below the recorded-error and dead-terminal rules (direct-agent
> exceptions in detail).
>
> Beyond R-GK71Z (a reader never creates lifecycle state): the supervisor's own ticker takes the samples and stores one
> reading per successful capture; replies only map the stored reading. Classification sits below the recorded-error and
> dead-terminal rules, so a reading only chooses among the live statuses of a terminal its terminal host reports alive.
> A directly integrated agent's runtime status goes through the same precedence, with two exceptions: (1) the runtime's
> own failure report (the agent's protocol closed or was given up on, or its session never opened) ranks just below a
> recorded launch error and above a witnessed exit, which it explains; and (2) once the runtime refuses its host for
> good (including after it is later closed), authoritative Unknown outranks every non-Error outcome (live status,
> witnessed or durably recorded Exited, and Interrupted, with no annotation) and sits below Error (a durable launch
> error, a runtime failure report not yielded to a user Stop, or a cached launch error, R-N0Z5E, R-CF6Z6, R-PR742). A
> session never opened is also how a user's Stop during startup ends the agent, which the runtime cannot see, so that
> one report yields to a recorded Stop and the session is Exited with the stop's annotation (R-158VX); a report the run
> gave before the Stop ranks as usual. A run that fails on a conversation clear, its new conversation unguarded
> (`crates/farhelm-supervisor/src/direct_agent`, R-BWGME), had opened its session: its report is never the never-opened
> one, so it ranks as usual too. A clear is no startup, so the runtime reads idle while it runs, never running.

Proposed:

> Summary: The ticker stores one reading per successful capture and replies only map it; a reading chooses only among
> the live statuses of a terminal its host reports alive, below the recorded-error and dead-terminal rules (direct-agent
> exceptions in detail).
>
> Beyond R-GK71Z (a reader never creates lifecycle state): the supervisor's own ticker takes the samples and stores one
> reading per successful capture; replies only map the stored reading. Classification sits below the recorded-error and
> dead-terminal rules, so a reading only chooses among the live statuses of a terminal its terminal host reports alive.
> A directly integrated agent's runtime status goes through the same precedence, with three exceptions: (1) the
> runtime's own failure report (the agent's protocol closed or was given up on, or its session never opened) ranks just
> below a recorded launch error and above a witnessed exit, which it explains; (2) once the runtime refuses its host for
> good (including after it is later closed), authoritative Unknown outranks every non-Error outcome (live status,
> witnessed or durably recorded Exited, and Interrupted, with no annotation) and sits below Error (a durable launch
> error, a runtime failure report not yielded to a user Stop, or a cached launch error, R-N0Z5E, R-CF6Z6, R-PR742); and
> (3) while a runtime that is not closed cannot say that the agent ended (its host neither read nor found gone, or its
> connection lost before an exit was witnessed), a durably recorded Exited does not count: the session reads provisional
> Unknown and keeps the recorded stop annotation (R-N0Z5E). A session never opened is also how a user's Stop during
> startup ends the agent, which the runtime cannot see, so that one report yields to a recorded Stop and the session is
> Exited with the stop's annotation (R-158VX); a report the run gave before the Stop ranks as usual. A run that fails on
> a conversation clear, its new conversation unguarded (`crates/farhelm-supervisor/src/direct_agent`, R-BWGME), had
> opened its session: its report is never the never-opened one, so it ranks as usual too. A clear is no startup, so the
> runtime reads idle while it runs, never running.

#### R-5PHKR, `crates/farhelm-helm/src/session_list/INTERNALS.md`, PR 7

Follows from the outcome. R-QCJP5 stays as it is; this rule says what its "current activity" is for a timer.

Current:

> Summary: Ending a mute, by request or timer, advances both `seen_activity_at` and `seen_marked_at` (to the helm's
> clock when the mute ended, while the host is connected) and releases the mute in one transaction; a timer expiry with
> no remaining observation releases it without advancing seen (R-XPFWZ).
>
> Beyond R-QCJP5 (when a mute ends, including by expiry, the helm marks the session seen through its current activity):
> the seen advance, its mark time and the release share one transaction. The mark time is the helm's clock when the mute
> ended: the request's own second for Unmute, and the deadline's second for a timer, never the second the timer ran,
> which after a suspend or a helm restart can be hours later. So activity a supervisor held back from before the end
> does not turn the session unseen once published, while output after it that reaches the helm only after the expiry
> still does. A host that is not connected records no mark time (R-E3168).

Proposed:

> Summary: Ending a mute, by request or timer, advances both `seen_activity_at` (for a timer, no further than the
> deadline) and `seen_marked_at` (to the helm's clock when the mute ended, while the host is connected) and releases the
> mute in one transaction; a timer expiry with no remaining observation releases it without advancing seen (R-XPFWZ).
>
> Beyond R-QCJP5 (when a mute ends, including by expiry, the helm marks the session seen through its current activity):
> for a timer, that is the activity up to the deadline, so output after it stays unseen even when the helm knew of it
> before the timer ran, unless a mark already covers it; on a host whose clock runs ahead of the helm's, output from
> just before the end can stay unseen too (R-ZYMSN). The seen advance, its mark time and the release share one
> transaction. The mark time is the helm's clock when the mute ended: the request's own second for Unmute, and the
> deadline's second for a timer, never the second the timer ran, which after a suspend or a helm restart can be hours
> later. So activity a supervisor held back from before the end does not turn the session unseen once published, while
> output after it that reaches the helm only after the expiry still does. A host that is not connected records no mark
> time (R-E3168).

#### R-E3168, `crates/farhelm-helm/src/session_list/INTERNALS.md`, PR 7

Follows from the outcome. The stored stamp can now be a deadline.

Current:

> Summary: `session_seen` stores `seen_activity_at` (the host activity stamp) alongside `seen_marked_at` (the helm's
> nullable wall-clock time of the mark, advanced only while the host is connected and its last refresh succeeded),
> accepting R-ZYMSN's clock-skew and unreachable-host gaps.
>
> Beyond R-S6QD9 (the seen record is an activity stamp plus the helm time it was marked): `seen_activity_at` is the host
> activity stamp the mark was given, and comparing a later stamp against it from the same host involves no clock. The
> relative-age column reads an activity stamp for the same reason. `seen_marked_at` is the helm's Unix-seconds
> wall-clock time of the latest mark or unmute taken while the session's host was connected. It stays `NULL` while a row
> was last marked before schema 110 or only while its host was not connected, until the next connected mark. It only
> moves forward, and Mark unread deletes it with the row.
>
> A mark taken while the host is not connected (the route, the manual Unmute and the timer alike) writes the activity
> stamp but keeps the stored mark time: the helm has not fetched that host's newest activity, and a mark time taken then
> would make activity from before it read as seen when it arrives, although nobody saw it (the unreachable-host gap
> R-ZYMSN accepts). In these seen rules a host counts as connected only while its last session refresh succeeded: one
> whose first refresh after reconnecting has not finished, or whose refreshes are failing, still serves the old cached
> list.
>
> Why: a supervisor holds a working session's activity back and publishes it later with the time it was sampled
> (R-QRGDS), so a stamp alone cannot tell activity sampled before a mark from activity after it. The mark time can, at
> the price of comparing the host's clock with the helm's, which R-ZYMSN accepts.

Proposed:

> Summary: `session_seen` stores `seen_activity_at` (the host activity stamp, or a timed mute's deadline if that is
> earlier, R-5PHKR) alongside `seen_marked_at` (the helm's nullable wall-clock time of the mark, advanced only while the
> host is connected and its last refresh succeeded), accepting R-ZYMSN's clock-skew and unreachable-host gaps.
>
> Beyond R-S6QD9 (the seen record is an activity stamp plus the helm time it was marked): `seen_activity_at` is the host
> activity stamp the mark was given, and comparing a later stamp against it from the same host involves no clock. The
> exception is a mute that ended by its timer while the session's latest activity was dated after the deadline: it
> stores the deadline's second on the helm's clock (R-5PHKR), and comparing against that carries the clock skew R-ZYMSN
> accepts. The relative-age column reads an activity stamp for the same reason. `seen_marked_at` is the helm's
> Unix-seconds wall-clock time of the latest mark or unmute taken while the session's host was connected. It stays
> `NULL` while a row was last marked before schema 110 or only while its host was not connected, until the next
> connected mark. It only moves forward, and Mark unread deletes it with the row.
>
> A mark taken while the host is not connected (the route, the manual Unmute and the timer alike) writes the activity
> stamp but keeps the stored mark time: the helm has not fetched that host's newest activity, and a mark time taken then
> would make activity from before it read as seen when it arrives, although nobody saw it (the unreachable-host gap
> R-ZYMSN accepts). In these seen rules a host counts as connected only while its last session refresh succeeded: one
> whose first refresh after reconnecting has not finished, or whose refreshes are failing, still serves the old cached
> list.
>
> Why: a supervisor holds a working session's activity back and publishes it later with the time it was sampled
> (R-QRGDS), so a stamp alone cannot tell activity sampled before a mark from activity after it. The mark time can, at
> the price of comparing the host's clock with the helm's, which R-ZYMSN accepts.

#### R-ZYMSN, `CONTRACT/session-status-row.md`, PR 7

Follows from the outcome. The finding already assigns the skew to this rule; the summary is unchanged.

Current:

> Summary: A session is unseen when no seen record exists or its latest activity is newer than both its recorded
> activity stamp and the helm time it was marked seen; otherwise seen (clock-skew and unreachable-host gaps in detail).
>
> Comparing latest activity against the helm's mark time keeps held supervisor activity that predates a seen mark from
> turning the session unseen when published later. Accepted gap: on a remote host whose clock differs from the helm's,
> cross-machine clock skew can briefly keep post-mark activity reading as seen (host clock behind) or let pre-mark held
> activity still read as unseen (host clock ahead).
>
> Accepted gap: a mark taken while the session's host is not reachable (not connected, or connected but its latest
> session list not yet fetched), whether by opening it, Mark read, leaving it, or a mute ending, records no new mark
> time, because the helm has not seen that host's newest activity; activity from before such a mark, held-back activity
> included, can still turn the session unseen once the helm catches up.

Proposed:

> Summary: A session is unseen when no seen record exists or its latest activity is newer than both its recorded
> activity stamp and the helm time it was marked seen; otherwise seen (clock-skew and unreachable-host gaps in detail).
>
> Comparing latest activity against the helm's mark time keeps held supervisor activity that predates a seen mark from
> turning the session unseen when published later. Accepted gap: on a remote host whose clock differs from the helm's,
> cross-machine clock skew can briefly keep post-mark activity reading as seen (host clock behind) or let pre-mark
> activity still read as unseen (host clock ahead): held-back activity after any mark, and any activity shortly before
> the end of a mute that ended by its timer.
>
> Accepted gap: a mark taken while the session's host is not reachable (not connected, or connected but its latest
> session list not yet fetched), whether by opening it, Mark read, leaving it, or a mute ending, records no new mark
> time, because the helm has not seen that host's newest activity; activity from before such a mark, held-back activity
> included, can still turn the session unseen once the helm catches up.

#### R-Q0EM9, `crates/farhelm-helm/src/notices/INTERNALS.md`, PR 8

Follows from the outcome.

Current:

> Summary: At an alert's due time the sender re-reads settings (a switch turned off drops it), then applies the rate
> window and host name as for any send.

Proposed:

> Summary: The sender takes held alerts one at a time, the earliest due first. At an alert's turn (its due time, or once
> the send before it finishes) it re-reads settings (a switch turned off drops it), then applies the rate window and
> host name as for any send.
>
> An alert that falls due while another is being sent stays held until its turn, so a withdrawal or a settings change
> made meanwhile still applies to it.

#### R-8XAHJ, `crates/farhelm-helm/src/session_list/CONTRACT.md`, PR 7

Follows from the outcome. The served field holds what R-E3168 stores.

Current:

> Summary: Listing and detail rows carry optional `seen_marked_at` (helm Unix seconds, omitted when absent) beside
> `seen_activity_at`; `SessionRow::seen_activity_at` keeps the host activity stamp.
>
> Beyond R-S6QD9 (the seen record is an activity stamp plus the helm time it was marked): the mark time is served as its
> own field so `seen_activity_at` keeps meaning the host activity stamp the mark was given. Rows never marked, and rows
> whose marks all predate the field or were taken while their host was not connected (R-E3168), omit it.

Proposed:

> Summary: Listing and detail rows carry optional `seen_marked_at` (helm Unix seconds, omitted when absent) beside
> `seen_activity_at`; `SessionRow::seen_activity_at` keeps the host activity stamp (a timed mute's deadline if that is
> earlier).
>
> Beyond R-S6QD9 (the seen record is an activity stamp plus the helm time it was marked): the mark time is served as its
> own field so `seen_activity_at` keeps meaning the activity the mark covered (R-E3168 has the stored values). Rows
> never marked, and rows whose marks all predate the field or were taken while their host was not connected (R-E3168),
> omit it.

#### R-91S3P, `CONTRACT/session-status-row.md`, PR 9

Follows from the outcome: "The unread mark survives a restart", "until the user leaves the session and returns or new
output arrives".

Current:

> Summary: A manual Mark unread on the open session sticks until the user leaves and returns or new output arrives.
>
> The automatic rule does not immediately re-record it as seen.

Proposed:

> Summary: A manual Mark unread on the open session sticks, also across a reconnect or a restart of the app, until the
> user leaves and returns or new output arrives.
>
> The automatic rule does not immediately re-record it as seen. A window that reconnects, or an app that starts, with
> that session still open has not returned to it. Output from while the app was closed leaves it unread only if the
> app's first session list already shows it. Output the app learns of later, when the session's host connects for
> example, counts as new output.

#### R-S6QD9, `CONTRACT/session-status-row.md`, PR 9

Follows from the outcome, which names this rule. The record itself does not change; the rule now says what a missing one
means for the open session.

Current:

> Summary: Seen state is one helm-stored seen record per session (activity stamp plus the helm time it was marked; no
> new mark time while its host is unreachable, R-ZYMSN), shared by every client; no client keeps its own copy.
>
> The record holds the activity stamp current when the session was last marked seen together with the helm's wall-clock
> time of the latest mark taken while the session's host was reachable (connected, with its latest session list
> fetched), or nothing at all if no client has marked it (or after Mark unread). The helm keeps it and shares it with
> every client the same way as the list order and the last-selected session (the session-list part), so a window shows
> the same colour after a restart or reconnect as before it.

Proposed:

> Summary: Seen state is one helm-stored seen record per session (activity stamp plus the helm time it was marked; no
> new mark time while its host is unreachable, R-ZYMSN), shared by every client; no client keeps its own copy.
>
> The record holds the activity stamp current when the session was last marked seen together with the helm's wall-clock
> time of the latest mark taken while the session's host was reachable (connected, with its latest session list
> fetched), or nothing at all if no client has marked it (or after Mark unread). A session without a record that an app
> start or a reconnect brings back as the open one stays unread (R-91S3P). The helm keeps it and shares it with every
> client the same way as the list order and the last-selected session (the session-list part), so a window shows the
> same colour after a restart or reconnect as before it.

#### R-G6GBH, `CONTRACT/session-status-row.md`, PR 9

Follows from the outcome ("Make the rules agree on that").

Current:

> Summary: Opening a session records its activity as seen, activity advancing while it stays open re-records it, and
> leaving an open seen running session refreshes its seen mark, regardless of window focus.
>
> A session open in a window behind other apps is recorded as seen the same way as one in a focused window. Leaving an
> open session that was manually marked unread does not refresh it (R-91S3P).

Proposed:

> Summary: Opening a session records its activity as seen (one marked unread that a reconnect or an app start shows
> again aside, R-91S3P), activity advancing while it stays open re-records it, and leaving an open seen running session
> refreshes its seen mark, regardless of window focus.
>
> A session open in a window behind other apps is recorded as seen the same way as one in a focused window. Leaving an
> open session that was manually marked unread does not refresh it, and a reconnect or an app start that shows it again
> does not count as opening it (R-91S3P).

#### R-KD04V, `CONTRACT/helm-connection.md`, PR 9

Follows from the outcome ("Make the rules agree on that"). The summary is about unsaved input and is unchanged.

Current:

> Summary: Everything else starts over on a reset: open dialogs and menus, unsaved edits and half-typed launcher drafts
> are lost and never replayed, restored or merged back.
>
> The user redoes what was lost.

Proposed:

> Summary: Everything else starts over on a reset: open dialogs and menus, unsaved edits and half-typed launcher drafts
> are lost and never replayed, restored or merged back.
>
> The user redoes what was lost. What the helm stores is not lost, a manual unread mark on the open session included
> (R-91S3P).

#### R-J5VZS, `CONTRACT/notifications-alerts.md`, PR 10

Follows from the outcome, whose Completion criteria offer this shape (record each session's first live status silently).

Current:

> Summary: Initial session and approval state is silent; status sounds follow the sidebar's host selector and filters,
> and changing that view silently records statuses.
>
> The session and approval state already there at startup plays no sound (an SSH question can still chime at startup,
> R-H5SGN). Changing the sidebar's view records the statuses it reveals without sounding them.

Proposed:

> Summary: Initial session and approval state is silent, each host's first session list included (accepted gap in
> detail); status sounds follow the sidebar's host selector and filters, and changing that view silently records
> statuses.
>
> The session and approval state already there at startup plays no sound (an SSH question can still chime at startup,
> R-H5SGN). A reset of the window (R-PT9X1) counts as a startup. A host's first successful session list after that
> belongs to the same state, however long the host takes to connect: until then the app shows at most the last status it
> knew. This includes a host added or an environment created while the app runs, so a session already waiting in its
> first list plays no sound. A change that a later reconnect of the host brings still sounds. Changing the sidebar's
> view records the statuses it reveals without sounding them.
>
> Accepted gap: the app can learn that a host's first list succeeded just before it receives the statuses in it, when
> the list arrives while the helm is reading its collections or a session is created there meanwhile. Those statuses can
> then play one sound.

### Concerns

- R-3BX7G (supervisor wire): no format change. Existing fields say something more accurate: a listing can hold a
  provisional Unknown where it held an exit, and `last_activity_at` moves less often. An older helm handles both.
- R-6D400 (terminal and agent host wire): no. The terminal's size is already reported; no frame changes.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): yes, slightly. A stored seen stamp can now be a timed mute's deadline instead of a host's
  stamp (R-E3168). A missing record on the session an app start brings back now means "leave it unread" (R-S6QD9). The
  schema does not change, and older builds read the same rows.
- R-QMPWJ (running sessions): no format change. A running agent's checkpoint keeps its layout; its saved time is read as
  R-R1Z4Y says.
- R-C5698 (installer and updater layout): no.
- Does it change what an older or newer component sees? Yes, in meaning only, as under R-3BX7G and R-ZM4W8. No snapshot
  fixture pins these values.
- Does it change what survives a restart, or what a running session needs after an update? Yes. A manual unread mark
  survives a restart of the app, and a recorded exit does not count after a supervisor restart until the process is
  read. A running session needs nothing.
- Does it change the installer's or updater's layout, the Mac bundle or the release site? No.
- Does it change the CLI surface agents are taught, or what an agent sees in its terminal? No new surface. The CLI's
  session list can show the statuses and times above.
- Does it add an outbound connection, a credential flow, a trust decision or a destructive action? No. It tightens the
  guard in front of Uninstall, can delay the idle suspension of a sandbox whose agent cannot be read, and sends fewer
  phone alerts.
- Does it add a per-harness or per-provider branch? No. PR 5 asks the reader whether it has screen rules and words the
  warning by the kind's report timing; PR 2 stays inside Claude's reader.

### Approved sentences in full

The entries above give these as edits. Once the named PR is in, the sentence reads as here, which is what the maintainer
approved. Where another plan has changed the same sentence on `main` first, keep its change and make only this plan's.

- **R-H041Z**, PR 3: "The generic reader reports running on changing text (a resize's redraw aside, R-R1Z4Y) and idle
  after consecutive unchanged samples, and never reports waiting."
- **R-H041Z**, PR 3: "Text that differs in the first two samples after the terminal's size changed is taken for the
  redraw and starts no work (R-R1Z4Y)."
- **R-T1YQK**, PR 3: "Bash and Zsh sessions get best-effort activity from the generic reader: Running when
  bottom-of-screen samples change (a resize's redraw aside, R-R1Z4Y), Idle after unchanged samples, prompt or not (known
  gaps in detail)."
- **R-T1YQK**, PR 3: "It reports Running when samples change, except where the change is taken for a resize's redraw
  (R-R1Z4Y), and Idle after consecutive unchanged samples, whether or not a prompt is visible."
- **R-4WQD3**, PR 4: "Last active is the last time the agent was seen working or the moment it started waiting; an idle
  agent's own redraws do not count (accepted gaps for a directly integrated agent after its supervisor was away, in
  detail)."
- **R-4WQD3**, PR 4: "Accepted gaps: Farhelm does not know when a directly integrated agent finished work or asked
  something while its supervisor was not reading it (a supervisor restart, a lost connection to its host)."
- **R-4WQD3**, PR 4: "Finished work counts from when Farhelm read it, so the session becomes unseen."
- **R-4WQD3**, PR 4: "A question keeps the time saved before, so its age can be too old, and a session already marked
  seen can stay so."
- **R-N0Z5E**, PR 6: "Status comes from the runtime (Waiting, Running, Idle, Exited, Error on setup/protocol/guard
  failure even after exit; provisional Unknown while an open runtime cannot tell whether the agent runs, a recorded exit
  included, unless a failure or an interruption is recorded or its core witnessed the exit; Unknown while closed without
  permanent refusal unless a durable exit, interruption or failure is recorded; and authoritative Unknown once refused
  for good unless Error applies (a gone host reads Exited); Stop while starting, `agent_ended`, and R-BDDCN precedence
  in detail)."
- **R-N0Z5E**, PR 6: "The runtime's status takes the precedence terminals' does, with R-BDDCN's three direct-agent
  exceptions, so an ordinary exit keeps the stop annotation and exit code the session's record holds."
- **R-N0Z5E**, PR 6: "Only a runtime connected to its host can say what the agent is doing: one that is connecting,
  catching up, reconnecting or closed (without a permanent refusal) reads provisional Unknown even while it keeps the
  core it served before, so the session list changes when the connection does."
- **R-N0Z5E**, PR 6: "A recorded failure or Interrupted still shows, as does, while the runtime is not closed, an exit
  that core witnessed."
- **R-N0Z5E**, PR 6: "A durable exit alone does not show while a runtime that is not closed cannot say that the agent
  ended, as after a supervisor restart: nobody has read that process, and an earlier refusal of it is not remembered."
- **R-N0Z5E**, PR 6: "The session reads provisional Unknown and still carries the recorded stop annotation, so the
  session list keeps the status it last had, normally that exit as it was worded (R-PR742, R-ZKTPS); a list that had not
  yet seen the exit goes on showing the older status until the process is read or found gone."
- **R-N0Z5E**, PR 6: "What reads the live listing counts the session as not ended: Uninstall refuses (R-K8PV2) and idle
  suspension waits (R-AM9XZ)."
- **R-N0Z5E**, PR 6: "A recorded Interrupted still shows, since it is recorded for a restart of the computer, which
  ended the process."
- **R-BDDCN**, PR 6: "A directly integrated agent's runtime status goes through the same precedence, with three
  exceptions: (1) the runtime's own failure report (the agent's protocol closed or was given up on, or its session never
  opened) ranks just below a recorded launch error and above a witnessed exit, which it explains; (2) once the runtime
  refuses its host for good (including after it is later closed), authoritative Unknown outranks every non-Error outcome
  (live status, witnessed or durably recorded Exited, and Interrupted, with no annotation) and sits below Error (a
  durable launch error, a runtime failure report not yielded to a user Stop, or a cached launch error, R-N0Z5E, R-CF6Z6,
  R-PR742); and (3) while a runtime that is not closed cannot say that the agent ended (its host neither read nor found
  gone, or its connection lost before an exit was witnessed), a durably recorded Exited does not count: the session
  reads provisional Unknown and keeps the recorded stop annotation (R-N0Z5E)."
- **R-ZYMSN**, PR 7: "Accepted gap: on a remote host whose clock differs from the helm's, cross-machine clock skew can
  briefly keep post-mark activity reading as seen (host clock behind) or let pre-mark activity still read as unseen
  (host clock ahead): held-back activity after any mark, and any activity shortly before the end of a mute that ended by
  its timer."
- **R-91S3P**, PR 9: "A manual Mark unread on the open session sticks, also across a reconnect or a restart of the app,
  until the user leaves and returns or new output arrives."
- **R-91S3P**, PR 9: "A window that reconnects, or an app that starts, with that session still open has not returned to
  it."
- **R-91S3P**, PR 9: "Output from while the app was closed leaves it unread only if the app's first session list already
  shows it."
- **R-91S3P**, PR 9: "Output the app learns of later, when the session's host connects for example, counts as new
  output."
- **R-S6QD9**, PR 9: "A session without a record that an app start or a reconnect brings back as the open one stays
  unread (R-91S3P)."
- **R-G6GBH**, PR 9: "Opening a session records its activity as seen (one marked unread that a reconnect or an app start
  shows again aside, R-91S3P), activity advancing while it stays open re-records it, and leaving an open seen running
  session refreshes its seen mark, regardless of window focus."
- **R-G6GBH**, PR 9: "Leaving an open session that was manually marked unread does not refresh it, and a reconnect or an
  app start that shows it again does not count as opening it (R-91S3P)."
- **R-KD04V**, PR 9: "What the helm stores is not lost, a manual unread mark on the open session included (R-91S3P)."

## Release note

No release note needed.
