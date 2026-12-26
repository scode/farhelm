# Keep Delete, Replace and sandbox outcomes in Notifications, show real Checkout Trash errors, and copy IDs from the bell

NOTE: This is the goal for an unattended run, addressed to the session that executes it. It is not a design document or
a spec. The module spec tree stays authoritative, and this plan changes a rule only through the spec edits it lists
under `## Spec compliance`. A later `## Decisions` entry wins over anything in the body it contradicts.

## Goal

Several Farhelm operations end in a way the user never hears about, or hears about only in a window that forgets it. A
checkout left behind by Delete is named in an inline banner that a dismissal or a reset loses. A sandbox launch that an
agent asked for can fail with nobody waiting for the answer. A slow Delete goes quiet. A whole sandbox or container that
could not be deleted goes back to looking ordinary, with the reason only in the log. Checkout Trash says "background
removal is unavailable" when it knows the real error. The bell names IDs that have to be typed out by hand.

Fix all six, as a linear stack of six draft PRs, reusing the notice surfaces Farhelm already has. When the stack is
done:

- Every cleanup notice of a Delete or Replace (a checkout left behind, an unconfirmed container stop) is saved once in
  the Notifications bell, whether the reply was timely, late or went to an agent. The inline banner still shows, and
  dismissing it marks the saved entry read without deleting it.
- An agent's approved sandbox or container launch that fails with nobody left to answer, and whose environment was
  cleaned up, posts one notice naming the recipe, the place, the reason and that the environment was removed.
- A session Delete in a sandbox or container that is still running at 20 seconds keeps saying so on its row, in its menu
  and in the header, after a bulk Delete too, until one of the agreed endings.
- A whole-sandbox or whole-container Delete that fails after its 20-second reply puts the reason in the bell, unless
  Hosts already shows it with Retry.
- Checkout Trash, and the trash notice in the bell, show the real reason when a discarded checkout could not be moved
  aside, and the newer reason after a failed Retry.
- The dropped-Claude-conversation notification offers **Copy conversation ID**, and the leftover-Podman-container
  warning offers **Copy container ID** or **Copy container IDs**, both usable from the keyboard without the bell
  closing.
- Every rule listed under `### Must change` reads as planned, in the PR whose code makes the old text false.

"Acceptance criteria" below has the detailed list.

## The checkout

The project is the GitHub repository `scode/farhelm`. The goal runs in the checkout the executing session runs in: the
nearest Git worktree or jj workspace containing the session's working directory (a `.git` file counts as well as a
`.git` directory). That is the innermost one; never try an enclosing checkout after the nearest one fails.

Your first action is to confirm that one of that checkout's remotes points at `scode/farhelm`, comparing host, owner and
name, so that an SSH and an HTTPS URL both match, with or without `.git`. If none does, stop before the resume protocol,
write nothing (the working log included), and say that the goal has to be started from a checkout of the project.

Every project path in this file is relative to that checkout's root. Read the checkout's state when you start. The facts
below about code, schema numbers and rule texts were checked at planning, on main at `b24bb245b`, and main will have
moved.

## Working log and resume protocol

The working log is `log.md` in the plan's record, `plan/delete-trash-and-bell-notices`. Find its directory with
`cargo xtask records path plan/delete-trash-and-bell-notices`, run from the checkout root after the plan is claimed
(`plans/.agents/outside-files.md`, "Files outside the repository"). Never keep a log beside the checkout. The record's
`notes/` directory holds anything a later holder needs that is not log text. Push records when
`plans/.agents/outside-files.md`, "When records are pushed", says to.

Right after the checkout check, invoke the `agent-resumeable` skill with the absolute path that command gives for
`log.md`:

- If the log exists, an earlier session started this work. Read all of it and resume where it left off, after checking
  it against reality: the state of version control, the open `plan/delete-trash-and-bell-notices/*` PRs, and the plan
  file's `## Decisions`. GitHub is authoritative for what was pushed. Do not start over. `plans/.agents/executing.md`,
  "Executing one plan", step 7, has the resume check.
- If it does not exist, this is a fresh start.

Log each major design decision when you make it, with the label DECISION, what else was considered and why it lost.
Decisions that could reasonably have gone another way matter most: the maintainer will ask for them later, and an
unlogged one is effectively hidden.

## Execution mode

This is a **no-workhorse** run, chosen by the maintainer.

- Do not send any unit of your own decomposition to a weaker model or a lower effort than your own.
- Do not invoke, load or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If galaxy-brain is already
  active when the run starts, this file is the maintainer's express instruction to stop it.
- Sub-agents at your own model and effort are fine, and worth considering when they are likely to finish the work sooner
  without costing quality. That is your judgment call. Concurrent agents that might conflict can run in separate
  worktrees or jj workspaces, placed as `AGENTS.md`, "Agent scratch space", says, with you merging the results back. You
  own the stack and every PR.
- Launch sub-agents natively where you can, with model and effort set explicitly where the mechanism allows, and through
  the `scode-harness-shellout` skill otherwise.

These sub-agents are required by `plans/AGENTS.md`, "Sub-agents this file requires", so they are exempt from the rules
above against delegating work and are never routed through galaxy-brain:

- the resume check (`plans/.agents/executing.md`, "Executing one plan", step 7);
- the cold read of a Blocked question (step 10);
- the cold read of the report (step 11);
- the spec-compliance review, one reviewer per shard when the routing splits the rules (steps 8 and 11);
- the user-facing text review at the end of the plan (step 11), which is hard-coded to `gemini-4-neon` at `high` effort
  via Antigravity. This stack changes in-app wording, so it applies.

The first four run on your own model. The review gate and the scope reassessment below are also not units of your
decomposition: the review gate runs on the model it names, and the scope reassessment runs at your own model and effort.

## Resource watchdog

This is mandatory. An unattended run fans out delegates and worktrees, a Rust worktree costs on the order of 1.5 GB of
build output, and a full disk or an OOM kill ends a run with no signal beyond a dead delegate. Start the watchdog right
after the resume protocol and before the first delegation or slow build. Do not write one of your own.

**What it is.** The Deno script `scripts/watchdog` bundled with the `scode-build-goal` skill. Resolve its path at run
time from wherever your harness has that skill installed, with symlinks resolved (`realpath`). Its module docs describe
each subcommand's output.

**What it watches.**

- The status file is `farhelm-plan-delete-trash-and-bell-notices-watchdog.json` in the parent directory of the executing
  checkout, derived as the skill's "Placing the files" section says. It never goes in the record's directory.
- Pass each of these to `sample` as its own `--path`: the root of the executing checkout, the home directory, the system
  temp directory, the directory holding the status file, your own scratch directory, and any worktree or build directory
  the run later creates on another filesystem (restart the sampler with it added).
- The interval is 60 seconds, with the script's default alert levels: a filesystem under 5 GiB free (or under a quarter
  of its size when it is smaller than 20 GiB), or under 10% free while also under 20 GiB; and memory, any cgroup limit
  included, under 10% available while also under 4 GiB. It reports a shortage once, again each time another quarter is
  lost, and once on recovery.

**Delivery in Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool, then
`watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
Every line either prints is a notification, and a quiet sample prints nothing. The observer reports `STALE` once the
status file is two intervals old, which catches a sampler that hangs without exiting. Keep the two in step: when either
is re-armed or restarted, stop the other, arm both again, observer first, and run `check`. An expiry notice is routine.
A monitor that exits is a monitoring failure.

**Delivery in Codex.** Arm `watchdog observe --status <file> --exit-on-event` and then the sampler, with the same
arguments as above, as two separate runs through the `skillette-codex-wake-on-exit` mechanism (load the `skillette`
skill and follow that entry), then run `check` and keep working. The observer goes first because it relays only events
recorded after it started. The sampler never exits on purpose, so its run wakes you only if it dies. The observer exits
with status 10 and prints the event on the first event recorded after it started, or on a heartbeat going stale. On that
callback, acknowledge it and arm a fresh observer. After a `STALE`, also stop the hung sampler with `wake-on-exit stop`,
act on any alert in that run's `stdout.log`, and arm a new sampler. Then run `check` and act. Stop your own runs only
through their handles. The wake-up arrives when the current turn ends, and only an interactive session with a connected
client gets it; a `codex exec` session uses the fallback.

**Fallback.** When the harness has neither mechanism, or the mechanism fails verification, say so in the log, run the
sampler as a plain background process, and rely on `check` before launches and at boundaries. Do not poll the status
file on a timer, do not lengthen the interval to save turns, and do not count a process-exit notification as delivering
alerts from a sampler that is still running. Without `deno` there is no watchdog at all, which is a dead monitor:
launches pause until it is installed.

**Verification.** In each session, before starting the real monitors, prove the mechanism on new throwaway status files
in your scratch directory with `--interval 5`, run the same way as the real ones: a sampler run with `--synthetic-alert`
delivers an `ALERT`; a sampler killed through the `pid` in its status file is reported as an exit; and a sampler run
with `--stall-after 2`, watched by its own observer armed first, produces `STALE` within two intervals of the sample it
missed. Stop the throwaway runs afterwards.

**Acting on it.**

- A shortage (an `ALERT` or `WORSE` line, or `check` reporting a resource short) is an instruction to act, not to note.
  Stop launching delegates, remove gated worktrees and build caches the run owns, wait for or kill the delegate most
  likely responsible, and resume launches only once `check` passes. If nothing the run owns can free enough, record the
  shortage in the log as a blocker and keep launches paused. A disk alert that cannot be cleared is handled as the
  paragraphs after step 12 of `plans/.agents/executing.md`, "Executing one plan", say.
- A monitoring failure (a `STALE` or `ERROR` line, a monitor exit, or `check` failing on heartbeat age or an unreadable
  source) pauses new launches until monitoring is restored and `check` passes. Restart a dead or hung sampler, after
  stopping a hung one, so that two never write the same status file. A sampler that dies again before writing a sample,
  or a source that stays unreadable after a restart, is logged as a blocker and not retried before the next natural
  boundary, with launches paused.
- A `RECOVERED` or `FRESH` line needs nothing beyond a `check`.
- Run `watchdog check --status <file>` before every new workload launch and at natural boundaries: a delegate returning,
  a PR finished, a handoff.

**Lifecycle.** Record the monitor handles, the status and watched paths, and the delivery mechanism in the log, and
carry the watchdog's state in every handoff note. If the status file's heartbeat is still fresh when a session starts,
an earlier session's monitors are still running: stop them through the handles the log records where that works, and
otherwise kill the `pid` the status file names, before starting your own. Ignore callbacks from runs this session did
not arm. A resumed session runs `check` before its first launch, because the sampler does not repeat an alert it already
delivered. Stop the monitors you own when the plan closes.

## Requirement sources

Keep these four apart. A reviewer should be able to challenge the planner's choices against the first three, and you can
replace a planner choice where the first three allow it.

### 1. The TODO entries, verbatim

The `pf-` labels are this file's shorthand and exist nowhere else. Never write one in code, a spec, a history file, a
changelog fragment or a PR. Name a TODO entry by its title there.

**`pf-035`**

> **Persist every left-behind checkout notice from Delete and Replace in the Notifications bell.** Save every "checkout
> was not archived" notice from Delete and Replace in the Notifications bell — whether the reply was timely, late, or
> requested by an agent — with the host, leftover folder path, and reason, while keeping the inline session-list banner
> for immediate visibility and avoiding duplicate entries for the same outcome. Dismissing the inline banner must never
> delete the saved bell copy (mark the matching bell entry read instead so it stays in history without re-alerting).
> Addresses `review_feedback_queue/delete-notice-band-drops-left-behind-paths.md`. From plan
> `deletes-finish-or-say-why`.

**`pf-036`**

> **Post a Notifications bell notice when an approved background sandbox or container launch fails with no waiting
> requester.** Whenever an approved agent-requested sandbox or container launch fails in the background, no requester is
> still waiting for the answer (because the asking session was deleted or replaced, its request connection dropped, or
> the 30-minute wait expired), and cleanup cleanly removed the environment so no failed host entry remains in Hosts,
> post a notice in the Notifications bell naming the recipe, launch destination, failure reason, and that the
> environment was removed. Keep failed-cleanup environments listed in Hosts as today. From plan
> `deletes-finish-or-say-why`.

**`pf-037`**

> **Record and display the real move error in Checkout Trash when background removal setup fails.** When Delete moves a
> discarded checkout into Checkout Trash inside a kept sandbox or container and the immediate move aside for background
> removal fails, record and display the actual failure reason in Checkout Trash and in any trash notice generated for
> the Notifications bell instead of the generic "background removal is unavailable" text, updating that reason if a
> later Retry fails. From plan `deletes-finish-or-say-why`.

**`pf-038`**

> **Show the 20-second "Delete is still running" notice on slow sandbox and container session Deletes.** Stop discarding
> the 20-second "still running; Notifications will say why" reply for slow sandbox and container session Deletes
> (including bulk deletion) so the session row and header keep showing a neutral in-progress notice until the session
> leaves the list, its host reads as being deleted, or another action starts, rather than snapping back to looking
> normal and usable. Addresses `review_feedback_queue/slow-environment-session-delete-goes-quiet.md`. From plan
> `deletes-finish-or-say-why`.

**`pf-039`**

> **Report late failures of deleting a whole sandbox or whole container in Notifications or Hosts.** When deleting a
> whole sandbox or container (from a session Delete or from Hosts) fails after the 20-second reply bound before the
> environment is sealed, surface the failure in the Notifications bell or on the host row in Hosts instead of returning
> the host to looking ordinary with the reason only in logs, and update the specs that currently accept that log-only
> gap. Addresses `review_feedback_queue/late-whole-environment-delete-failure-only-logged.md`. From plan
> `deletes-finish-or-say-why`.

**`pf-055`**

> **Add a Copy conversation ID button to the dropped-Claude-conversation bell notification.** Carry the dropped
> conversation ID explicitly on the session notification and render a keyboard-accessible **Copy conversation ID**
> button in the bell list so you do not have to transcribe a 36-character ID before opening Restart with… closes the
> bell. Consider giving the bell's leftover-Podman warning the same copy control for its container IDs
> (`review_feedback_queue/podman-warning-ids-cannot-be-copied.md`). From plan `restart-finds-the-conversation`.

### 2. Maintainer decisions

These are settled. Do not silently reverse one.

- **Mode and gate:** no-workhorse, with one fresh-context Opus reviewer at high effort on every PR.
- **Spec edits:** the maintainer authorized every spec update that follows from this plan, so each edit on the
  `### Must change` list is covered.
- **Release note:** no highlight is needed. Changelog fragments are a separate matter and still apply.
- **Late whole-environment failures go to Notifications**, not to the host row. Other late Delete results already go
  there, the notice survives a helm restart, and Retry in Hosts stays limited to environments already known to be
  sealed.
- **The leftover-container warning gets a Copy button too.** It copies only the containers the warning names, at most
  four.
- **All cleanup notices are saved,** an unconfirmed container stop included, not only checkouts left behind.
- **Two entries for one failed discard are accepted.** When a discarded checkout in a kept environment cannot be moved
  aside, one entry says how the Delete ended and the other is the trash entry with Retry.
- **The launch-failure gap is accepted.** Nothing is posted when the agent's own command was killed while its host
  stayed connected, when its wait ran out just before the helm's, when the connection dropped with the answer already on
  its way, or when Farhelm quit or the launch crashed. The reason, if any, is then only in host progress and the log.
- **A slow Delete that later fails keeps its line.** The row says "still running" until another action starts, while
  Notifications gives the reason. `pf-038` asks for exactly these endings, and ordinary Deletes already behave this way.
- **A conversation ID gets a Copy button only if it has just letters, digits, `-` and `_`,** so that a remote host
  cannot put shell commands on the clipboard. Real Claude IDs all qualify.
- **Copying shows a brief "Copied" confirmation,** and the bell stays open.
- **Ordinary SSH hosts stay log-only** for late removal failures. The TODO covers sandboxes and containers.
- **No GUI mockup was needed.** Every change reuses an existing surface: the inline Delete band, the Notifications
  panel, the neutral operation line, and a compact Copy button in a session-bell entry.

### 3. Binding repository constraints

- `AGENTS.md`: "The live install is off-limits", "Sharing the machine with other agents", "Agent scratch space", "Claude
  Code shell commands", "Conventional Commits", "Changelog fragments", "Code rules" and "Tests and validation".
- `plans/AGENTS.md` and `plans/.agents/executing.md` for how the run is set up, pushed, blocked, delivered and closed.
- `.agents/spec-compliance-review.md`, `.agents/test-authoring.md`, `.agents/validation.md`, `.agents/test-evidence.md`
  and `.agents/user-facing-text-review.md`.
- `review_feedback_queue/AGENTS.md` for removing a fixed queue item.
- `website/AGENTS.md`, "Regular changes do not edit docs pages".
- The rules under `### Must honor`.

### 4. Planner's implementation choices

The PR split and order, and the designs in "Implementation outline". They were chosen as the smallest design that meets
the first three sources, and are yours to improve on within them. A substantial departure goes through "Scope
reassessment" first.

## Implementation outline

Medium: six small PRs, roughly 650 to 950 lines without tests and specs. That number is an estimate to judge a surprise
against, not a target.

Main pieces of new persistent state: one new kind of app-wide notice (one `helm.db` schema step), one new content
variant for host-scoped notices, and two nullable columns in `supervisor.db` (one schema step). There is no protocol
bump and no new subsystem.

Existing mechanisms to build on, rather than beside:

| Need                                   | Reuse                                                                              |
| -------------------------------------- | ---------------------------------------------------------------------------------- |
| Saving a Delete or Replace notice      | `HelmStore::record_late_delete` and `bounded_late_text` in the helm's `notices.rs` |
| Marking a notice read from the GUI     | the send path of `rail_notices.rs::send_mark`                                      |
| Knowing that nobody waits for a launch | the failed `send` on the launch's `oneshot` channel                                |
| Recording a trash failure              | `Remover::failed` in `service/trash_remover.rs`                                    |
| Knowing that a session or host is gone | `session::listing_proves_gone` and `HostLookup` in the GUI                         |
| Copying                                | `copy_button_then` in the GUI's `components`                                       |
| Rebuilding the notices table           | `rebuild_notices` in the helm's `notices.rs`                                       |

### `pf-035`: save every cleanup notice from Delete and Replace

Today `sessions.rs::delete_session` and `replace_session` save the notice only when the 20-second reply bound expired.
An agent's Delete (`agent_requests.rs`) and `sessions/sandbox.rs::observe_expired_delete` already save it.
`record_late_delete` inserts with `ON CONFLICT(host_id, kind, condition_key) DO NOTHING`. `MarkAction::Read` sets `read`
and `resolved` on `late_delete` rows without deleting them. `delete_notice.rs::dismiss` clears only the inline band.

- Add one best-effort helper, `persist_cleanup_notice(state, key, detail) -> Option<i64>`, in place of the four repeated
  save-and-warn wrappers. It returns the row's ID both on insert and on conflict, so the timely, late and agent paths
  share one row.
- Call it inside the helm-owned Delete and Replace tasks, before the reply. A failed save is logged and never fails the
  operation.
- Timely failures and timely plain Stops still add nothing.
- Delete `LateReport::cleanup`, which then has no caller, and make `LateReport::problem` required. `tabs_left` stays.
  (The queued plan `late-action-bell-notifications` builds on this shape.)
- HTTP replies carry an optional `SessionDeleteOutcome::notice_id` and `SessionReplaceReply::delete_notice_id`.
  `AgentReply::Deleted` shares the first type and always omits the ID.
- Inline Dismiss sends the existing keyless read mark for the notices it held, through a `pub(crate)` helper in
  `rail_notices.rs`. It never edits the pushed collection. A failed mark leaves the entry unread, which is harmless.
- The inline band stays separate from the Notifications panel.
- The helm receives a Delete's cleanup notice as one combined text and cannot drop part of it. That is why the
  two-entries case above is accepted, and the R-BBMQG detail says so.

### `pf-036`: report an agent's launch that failed with nobody waiting

Today `launch_environment_for_agent` waits on a `oneshot` receiver until the result, `ENVIRONMENT_LAUNCH_WAIT` (30
minutes), or `launch_wait_ended` (the asking session is deleted or replaced).

NOTE: A dropped connection does not end that wait today, although a comment in `agent_requests.rs` says the client
aborts the task. `AgentVerb::is_mutating` is true for `Create`, `Clone` and `CreateEnvironment`, `client.rs` aborts only
non-mutating answers, and `a_started_mutation_finishes_after_its_connection_is_retired` pins that. Correct the comment.

- Add a third ending to the wait. Before waiting, capture the asking client whose `connection_id()` equals
  `origin.connection`; if it is already gone, the wait has ended. Otherwise also await `client.closed()`. Keep the
  result first in the biased `select!`.
- Only the wait ends. The launch stays on its own task (R-Y967T, R-S6GA7, R-J2N01).
- `launch.result.send(result)` then returns `Err` exactly when the helm has stopped waiting. It does not prove that
  nobody heard the answer, which is the accepted gap above.
- `SessionLaunch` gains `notify_if_unwaited: bool`, true only for `EnvironmentConsent::AgentAllowed`. `recipe` and
  `place_name` are already in scope in `start_session_environment`; pass them to `finish_session_launch`.
- When the launch failed, cleanup returned `Ok(())`, the flag is set and `send` failed, save one app-wide notice, best
  effort: kind `agent_environment_launch_failed`, `condition_key = run_id`, content
  `AgentEnvironmentLaunchFailed { recipe, provider, place_name, reason }`. It has to be app-wide, because clean cleanup
  removes the `hosts` row first and `notices.host_id` cascades.
- `reason` is the bare error, bounded by `bounded_late_text`. It must not contain the "Not launched." lead that the
  run's message already has (R-0NTQR).
- A failed cleanup keeps the host in Hosts and posts nothing. So does a panicked launch.
- `helm.db` moves to the next free schema at the stack's base (118 at planning; other queued plans take numbers too)
  through `rebuild_notices`. Keep `agent_blocked` admitted, freeze the constant that the schema 104 step uses, and keep
  the `sqlite_sequence` high-water mark.
- `MarkAction::Read` resolves the new kind.
- The wording for "Tensorlake" and "on `<host>`" lives in exhaustive `ProviderKind` matches in `environment_ui.rs`.
  Recipe, place and reason go through `HostText` and `HostSentence`.

### `pf-038`: keep the "still running" line

Today the helm's 504 already carries the right words, and `environment_delete.rs::settle` forgets the operation on every
504, in both the single-session and the whole-environment lane. `Operations::skipped` keeps any `Tone::Notice` line and
appends the reason for the skip.

- `operations.notice` takes the `work`. `host_notices()` also yields the work and the session key.
- Leave `operations.skipped` as it is. Limiting it to Stop and suspend looks tidy, but it would let a bulk Stop, which
  starts nothing on the row, erase the notice. Widen the doc comments on `skipped`, `notice` and `Failure::bulk_skip` to
  cover both notices.
- In `settle`, a session-lane 504 (single or bulk) keeps `refusal.words` as a neutral notice, unless the session is
  already proven gone or its host already reads as deleting or absent. The whole-environment lane still drops its
  operation.
- `notice_settled` clears the line on `session::listing_proves_gone`, `HostStateView::Deleting`, or
  `HostLookup::Absent`, which needs a successful registry read. Another action or a window reset also ends it. Stop and
  suspend notices keep their own endings.

### `pf-039`: report a late failure to delete a whole sandbox or container

Today both user routes, `delete_session` with `delete_sandbox` and `hosts.rs::remove_host`, only log a late failure. A
sealed host also keeps the reason with Retry in Hosts. `remove_registered_host_locked` reads `is_sealed(host)` under the
provisioning lock.

- One shared bounded-removal helper serves both routes, so the conditions and the save live in one place.
- Save when the bound expired, `row.kind.removal_deletes_machine()` holds, and the host was not already sealed. "Not
  already sealed" is the reading `remove_registered_host_locked` makes under the lock, returned to the helper. A second
  check could disagree, and then report twice or not at all.
- The content is `LateEnvironmentDeleteFailed { provider, detail }`, with `detail` from
  `bounded_late_text(&format!("{error:#}"))`. For an unconfirmed Tensorlake deletion that text already points to Hosts,
  so the GUI needs no special case. Do not stretch `LateProblem` to cover this: it is about a session, and this notice
  has none.
- Store it host-scoped, kind `late_delete`, with `condition_key = ''` and `INSERT OR REPLACE`, so that a newer failure
  is a new unread row. A prefixed key would not be safe, since session IDs may contain colons. Refuse an empty session
  ID. No second schema step is needed.
- Still log-only: ordinary SSH hosts (R-TRBNN), agent host removal, `forget_host`, lingering, and leftovers without a
  host row.
- The 504 text says that Notifications will say why only for machine-deleting hosts. `remove_host`'s generic text also
  serves SSH hosts and stays for them.
- The entry names no session, so the GUI must not draw an empty "Session:" line.

### `pf-037`: show the real move error in Checkout Trash

Today `service/teardown.rs` moves a discarded checkout aside, and a failure goes only into the Delete's notices.
`Remover::annotate` then invents "background removal is unavailable". A later failed Retry already updates the reason,
and `record_trash` updates the bell entry in place.

- Clone `ids` before `spawn_blocking`. For each failure, and for every ID when the whole call fails, call
  `trash_remover.failed(&id, &error)` and `warn!` (R-KVBZ1), before `drop(retirement)` (R-M2PHD).
- `failed` words permission errors as "permission denied while removing files; …", which is wrong for a move. Change it
  to "permission denied while moving or removing files; …".
- An ended worker still reports through `annotate`. Check that its comment describes only that remaining case.
- No new state or wire field.

### `pf-055`: copy IDs from the session bell

Today `SessionNotification` is `{ seq, at, text, resolved }`, with IDs only inside `text`. `SHOWN = 4` is local to
`Reaped::podman_notice`. `podman_failures` holds display strings, and `service/sweep/podman.rs` writes `name (id)`
whenever a container's name differs from its ID, so those strings are not usable as IDs.

- **Wire:** optional defaulted `dropped_conversation_id: Option<String>` and `podman_container_ids: Vec<String>` on
  `SessionNotification`, with no protocol bump. Kind, generation and labels stay off the wire.
- **Podman IDs:** keep each unconfirmed container's label and bare ID together in `service/sweep/podman.rs` and
  `service/sweep.rs`. `podman_notice` renders the labels as today, and a sibling accessor returns the bare IDs of the
  same first four, in the same order. The limit of four moves to `farhelm-proto`, beside the ID validator, and the
  supervisor and GUI share it.
- **Validation before any button appears.** A conversation ID passes `validate_named_conversation(id).is_ok()` and every
  byte is an ASCII letter, digit, `-` or `_`. The existing validator alone accepts `$(id)`, `;reboot` and backticks, and
  the fixed label hides what is copied. Container IDs are one to four entries, each exactly 64 ASCII hex digits.
  Otherwise there is no button, and the text still names the ID.
- **Storage:** the next free `supervisor.db` schema at the stack's base (45 to 46 at planning,
  `SUPERVISOR_SCHEMA_VERSION`) adds nullable `dropped_conversation_id` and `podman_container_ids` (a JSON list), with no
  backfill. `record_notification_within` writes them in both its `INSERT` and its `UPDATE`, in the same statement as the
  text (R-BPV4V, R-K25S1, R-ST22X, R-DKVDX). If 46 is taken at the base, use the next number everywhere this file says
  46, in the rule texts too.
- **Control:** `copy_button_then`, compact, keeping focus on press, with `.beside_menu()` help. The labels are **Copy
  conversation ID**, **Copy container ID** and **Copy container IDs** (space-separated). Element IDs use the
  notification's `seq`, not its index. One `last_copied` value holds the "Copied" feedback, which assistive technology
  can also read. The list stays open and scrolls as before.

## PR stack

One linear stack, in this order. Each PR is one commit, one bookmark and one draft PR. "Specs" lists the rules whose
edits that PR carries; their texts are under `### Must change`.

### PR 1: `plan/delete-trash-and-bell-notices/01-persist-checkout-delete-notices` (`pf-035`)

- **Code:** `crates/farhelm-proto/src/lib.rs`; the helm's `notices.rs`, `sessions.rs`, `sessions/sandbox.rs` and
  `agent_requests.rs`; the GUI's `rail_notices.rs` and
  `session_list/{delete,environment_delete,replace,delete_notice}.rs`.
- **Comments that become false:** in the GUI, the `delete_notice.rs` module docs ("the only place that says so"), and
  the comments in `delete_notice_tests.rs` and near the top of `rail_notices.rs` that say the same; in the helm, those
  on `record_late_delete`, `LateReport`, `retain_late_report`, `still_running_text` and `agent_delete`.
- **Specs:** R-74JV4, R-CP3RF, R-BBMQG, R-FN8KY, R-FYHV7 (its part), R-068V0, R-T383X (its clause), R-CJASV, R-APG16;
  `spec-lore/HISTORY.md`; the helm notices module's history.
- **Manifests:** `crates/farhelm-helm/src/notices` in the helm `environment` module's `depends`; pin R-FN8KY in the GUI
  `layers` module.
- **Tests:** a timely Delete and a timely Replace each save one entry and return its ID; a failed save still succeeds,
  without an ID; an agent's reply never has the ID; Dismiss marks the entry read without deleting it; timely failures
  still add nothing.
- **Queue:** remove `review_feedback_queue/delete-notice-band-drops-left-behind-paths.md`.

### PR 2: `plan/delete-trash-and-bell-notices/02-bg-agent-launch-failure-notice` (`pf-036`)

- **Code:** `crates/farhelm-proto/src/notices.rs`; the helm's `notices.rs`, `store.rs`,
  `provisioning/tensorlake_add.rs`, `agent_requests.rs` and `environment/mod.rs`; the GUI's `environment_ui.rs` and
  `rail_notices.rs`.
- **Specs:** R-GX2TV, R-4WPC7, R-T383X (its clause), and the new rules NEW-LAUNCH, NEW-ENTRY and NEW-STORE; the helm
  notices module's history (the schema step). Widen the `scope` line of `CONTRACT/notifications-notices.md` to include
  failed agent launches.
- **Manifests:** helm `tensorlake`: `notices` in `depends`, and pin NEW-LAUNCH and NEW-ENTRY. Helm `agent_requests`: pin
  NEW-ENTRY. Helm `notices`: pin NEW-LAUNCH. GUI `layers`: `settings` in `depends`, and pin NEW-LAUNCH.
- **Tests:** retire the asking connection during the wait, fail the launch cleanly, and expect exactly one notice; the
  same after `launch_wait_ended`; none while an agent still waits; none for a launcher launch, a failed cleanup or a
  panic; "Not launched." is not repeated in the entry; the migration keeps rows, IDs and `agent_blocked`.

### PR 3: `plan/delete-trash-and-bell-notices/03-slow-env-delete-notice` (`pf-038`)

- **Code:** the GUI's `operations.rs` and `session_list/{environment_delete,environment,outcome,bulk}.rs`.
- **Comments that become false:** the module docs of `environment_delete.rs` ("so its record is dropped") and `bulk.rs`
  ("settles that row quietly"), and the one on `notice_settled`.
- **Specs:** R-1CJK0, R-V1F7P, R-19PR4 (first edit), R-FYHV7 (its part), R-P529B; `spec-lore/HISTORY.md`.
- **Manifests:** pin R-1CJK0, R-V1F7P and R-19PR4 in the GUI `store` module.
- **Tests:** a skipped bulk Stop and a withheld bulk Suspend keep the notice, with the reason beside it; the notice
  survives a filtered or failed listing and a failed registry read; it clears on each planned ending; row, menu and
  header show the same line.
- **Renames:** `a_504_settles_its_row_quietly_and_stops_its_environments_queue`, cited by R-V1F7P, stops being true, so
  rename it. If `a_504_at_the_bound_is_not_a_failure_but_a_refusal_shows` (cited by R-1CJK0, R-19PR4 and R-P529B) is
  renamed too, update every `enforced_by`.
- **Queue:** remove `review_feedback_queue/slow-environment-session-delete-goes-quiet.md`.

### PR 4: `plan/delete-trash-and-bell-notices/04-late-whole-env-delete-failure` (`pf-039`)

- **Code:** `crates/farhelm-proto/src/notices.rs`; the helm's `notices.rs`, `sessions.rs`, `sessions/sandbox.rs`,
  `hosts.rs` and `environment/mod.rs`; the GUI's `rail_notices.rs`, `environment_ui.rs` and `hosts/remove.rs`.
- **Comments that become false:** those on `whole_environment_delete_carries_on`, `log_late_failure` and `remove_host`,
  and the module docs of the GUI's `session_list/environment_delete.rs` ("a whole-lane failure after the bound reaches
  only the helm's log"). Cite the rule instead of restating it.
- **Specs:** R-AJ1SR, R-19PR4 (second edit), R-HH78C, R-0Z07M, R-3575J, R-A7P8K, R-MGMZY, R-PKYN7, R-BBMQG and R-T383X
  (their clauses), and the new rule NEW-SANDBOX; `spec-lore/HISTORY.md`; the helm environment module's history.
- **Manifests:** helm `notices`: pin R-AJ1SR, R-19PR4, R-0Z07M and NEW-SANDBOX. Helm `manager`: pin R-CP3RF and R-BBMQG.
  GUI `layers`: pin R-CP3RF.
- **Tests:** one entry from each route; none for a host sealed before the Delete began, an SSH host, or a timely
  failure; a second failure gives a new unread row; the entry has no session line. Update
  `a_whole_environment_delete_answers_at_the_bound_and_carries_on`. If it is renamed, update R-AJ1SR, R-9DAVH and
  R-6EA17.
- **Queue:** remove `review_feedback_queue/late-whole-environment-delete-failure-only-logged.md`.
- **Optional:** one factual line in `website/docs-notes.d/late-delete-replace-and-container-stop-notices.md`.

NOTE: PR 4 stores a new content variant without a schema step of its own. That is safe only because it ships in the same
release as PR 2's step. Say so in the PR description and the report: if a release were ever cut between the two, PR 4
would need its own step.

### PR 5: `plan/delete-trash-and-bell-notices/05-trash-real-move-error` (`pf-037`)

- **Code:** the supervisor's `service/teardown.rs` and `service/trash_remover.rs`.
- **Specs:** R-KVBZ1, R-M2PHD.
- **Manifests:** `crates/farhelm-supervisor/src/service/core` in the `depends` of
  `crates/farhelm-supervisor/src/checkouts/trash`, which also clears an active `spec-for check` warning.
- **Tests:** after a failed move, the first listing shows the real error and never "unavailable", also while the
  `retiring` marker is held; a failed Retry replaces the reason; the bell entry keeps its ID, time and read state.

### PR 6: `plan/delete-trash-and-bell-notices/06-bell-copy-id-button` (`pf-055`)

- **Code:** `crates/farhelm-proto/src/lib.rs` and `conversation.rs`; the supervisor's `store.rs`,
  `service/notifications.rs`, `service/sweep.rs` and `service/sweep/podman.rs`; the GUI's `notices_bell.rs`; the GUI
  goldens if a rendered scene changes.
- **Comments that become false:** the one on `SessionNotification` ("sequence number, time, text and resolved flag
  travel").
- **Specs:** R-NEB0H, R-1E79V, R-DDMCR, R-X3CFR, and the new rule NEW-SCHEMA; the supervisor status and store modules'
  histories.
- **Manifests:** `crates/farhelm-supervisor/src/service/status` in the GUI `layers` module's `wire_depends`.
- **Tests:** no button for `$(id)`, `;reboot`, a backtick string, a short container ID or a list over the limit; a
  container whose name differs from its ID; one warning with more than four containers; a refreshed warning changes text
  and IDs together; rows from before the schema step show text only; copying by keyboard keeps the list open and focus
  on the button, and raises the clipboard count.
- **Queue:** remove `review_feedback_queue/podman-warning-ids-cannot-be-copied.md`.
- **TODO.md:** this is the last code PR, so it removes all six covered entries. See "TODO and review-queue cleanup".

## PR discipline

- Use the `jjstack` skill. Bookmarks are `plan/delete-trash-and-bell-notices/<nn>-<short-name>`, as named above.
- Every PR stays a draft. Never mark one ready and never merge one.
- The stack's base is `main@origin` as set up in step 6 of `plans/.agents/executing.md`, "Executing one plan", or this
  plan's own open PRs on a resume. Never build on another plan's PRs. After step 6, stay on that base: do not rebase
  onto `main@origin` between PRs, because main moved, or before delivery. The landing monitor does the one careful
  rebase. If main moves in a way that matters to the stack, note it for the report.
- Err on the side of bite-sized PRs without churn. Code added in one PR and removed in a later one means the stack
  should have been shaped differently. A PR that needs correcting is restructured rather than corrected on top,
  including one an earlier run built.
- Before every push of a plan bookmark, do what step 9 says: check the claim, then push the records, then the bookmark.
- Never edit anything under `plans/`. The plan's state moves only through the queue script.
- Never edit `website/src/content/docs/` or `scripts/docs-shots/`. The one exception, `custom-agent-contract.md`, does
  not apply, because this plan does not change the custom-agent contract. A non-obvious gotcha for a docs writer can go
  in `website/docs-notes.d/`, as facts and pointers only.
- Commit messages and PR titles follow `AGENTS.md`, "Conventional Commits". Fragments follow `AGENTS.md`, "Changelog
  fragments". What to run, and how to record it, follows `AGENTS.md`, "Tests and validation", and the files it names.
- Small, obvious fixes noticed along the way go into the owning PR (`plans/AGENTS.md`, "Trivial fixes go in the work,
  not the report").

## TODO and review-queue cleanup

The last code PR, PR 6, removes every `TODO.md` entry this plan covers. If the stack is reshaped, whichever code PR ends
up last does it. All six are in the "Plan follow-ups" bucket at planning:

1. "Persist every left-behind checkout notice from Delete and Replace in the Notifications bell."
2. "Post a Notifications bell notice when an approved background sandbox or container launch fails with no waiting
   requester."
3. "Record and display the real move error in Checkout Trash when background removal setup fails."
4. "Show the 20-second "Delete is still running" notice on slow sandbox and container session Deletes."
5. "Report late failures of deleting a whole sandbox or whole container in Notifications or Hosts."
6. "Add a Copy conversation ID button to the dropped-Claude-conversation bell notification."

No remainder is retained, and this plan adds no TODO entries.

Each owning PR removes the `review_feedback_queue/` item it fixes together with that item's line in the queue's
`INDEX.md`, as `review_feedback_queue/AGENTS.md` describes. There are four: one each in PRs 1, 3, 4 and 6, named in the
stack above. If a PR turns out to fix only part of an item, narrow the item to what remains instead, and say so in the
report.

## Review gate

Before finishing any PR, have its changes reviewed by a single fresh-context agent on **`opus` at `high` effort**. This
is an explicit demand for that model and effort. Launch it natively when your harness can run that model at that effort,
and through the `scode-harness-shellout` skill otherwise. Do not substitute another model. "Fresh context" means that
the reviewer starts with none of this session's conversation, which is what makes the review independent of the author.

Address what it finds before moving on. On a PR that also needs the spec-compliance review, finish this gate and resolve
its findings first (`plans/.agents/executing.md`, "Executing one plan", step 8).

The reviewer has no other context, so its prompt carries all of this:

- the charter below, in full;
- the root of the checkout you run in, filled in at run time;
- the commit range or bookmark to review;
- the goal and acceptance criteria that apply to the PR, or this plan file to read them from;
- the full text of `.agents/test-authoring.md`, verbatim, for a PR that changes tests or fixtures (all six do);
- the file its findings go to, in your scratch directory.

The charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

## Scope reassessment

Before implementing a substantial departure from the outline, get a fresh-context review of it with the charter below,
at your own model and effort. Give the reviewer the TODO entries, the maintainer's decisions, the outline, the current
diff, and the proposed departure: what changed, why it is necessary, and which simpler alternative you ruled out.

A new parser, installation registry, recovery protocol or compatibility layer can signal such a departure. So can a new
mechanism that does the job of an existing one, or a generalization the outline did not plan. These are examples, not a
blacklist. Repeated corrective reviews of the same component also call for reassessing whether it is needed at all,
before another repair round. Reuse an existing review or checkpoint that can answer the question, rather than scheduling
periodic reviews or reviewing every helper.

A close call between reusing and duplicating something that planning did not foresee is a routine fork as long as every
option stays in the agreed scope: decide it after the reassessment and log it as a DECISION. Anything beyond that
follows "Unattended fallback".

Give sub-agents bounded units within the outline. Unapproved new mechanisms are outside their task. When one turns out
to need such a mechanism, it leaves that part unimplemented and reports the dependency, with checks and incomplete work
stated honestly, instead of building it to finish the unit.

The charter:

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

Name a findings file in your scratch directory in the prompt.

## Unattended fallback

Nobody is watching this conversation, so never ask the maintainer anything in it. That covers more than direct
questions: no question tool, no approval or plan-mode prompt, no optional offer or list of next steps at the end of a
turn, and no turn that ends waiting for a confirmation. This holds whatever a loaded skill or your harness's defaults
suggest.

Every fork goes one of two ways:

- **You decide it.** Routine implementation forks within the agreed scope are yours. Take the option that best fits this
  plan, its `## Decisions` and the specs, log a consequential one as a DECISION with the alternatives, and carry on.
  Removing planner-invented machinery is fine when the requested behavior and the repository's constraints still hold.
- **It is a block.** A material scope expansion, a weakened guarantee, an omitted required behavior, or a rule change
  that needs the maintainer and is not covered here is only theirs to decide. Neither a review finding nor a logged
  decision authorizes it. Record the concrete tradeoff, finish and push the independent work that does not depend on it,
  then block per `plans/.agents/executing.md`, "Executing one plan", step 10. Do not claim completion.

Things the maintainer should know, optional extras and possible follow-ups are statements in the report. They are never
a reason to stop, ask or block.

When a `## Decisions` entry reduces the scope, drop the excluded code and its checks rather than carrying them as
leftover obligations.

## Acceptance criteria

**Delete and Replace notices**

- A cleanup notice from a timely Delete, a late one, a Replace and an agent's Delete each ends up as exactly one entry
  in Notifications, naming the host and the notice's own text (the leftover path and, where known, the reason).
- The inline banner still appears as today. Dismissing it leaves the saved entry in the history, read and resolved.
- A failed save or a failed mark changes nothing about the Delete's or Replace's own result.
- A timely failure and a timely plain Stop add nothing to Notifications. An agent never sees a notice ID.

**Agent launches**

- After a clean cleanup, a failed launch that an agent asked for posts one notice when the asking session was deleted or
  replaced, its host's connection ended, or the 30 minutes ran out. Otherwise it posts none.
- The notice names the recipe, the place, the bare reason and the removal, and can be cleared once read. An environment
  whose cleanup failed stays in Hosts as today, with no notice.
- Ending the wait never cancels the launch.

**Slow Deletes**

- After the 20-second answer, the row, menu and header show the same neutral line, for a single and a bulk Delete, until
  the session leaves the list, its host is being deleted or gone, another action starts on it, or the window resets.
- A filtered or failed listing, a failed registry read, or a bulk action that skips the row does not remove it.

**Whole-environment Deletes**

- A late failure from either route posts one notice with the reason, naming the host and whether it is a sandbox or a
  container, and no session. A second failure is a new unread entry.
- A host sealed before the Delete began still shows the reason with Retry in Hosts, and posts nothing. An ordinary SSH
  host and a timely failure post nothing.

**Checkout Trash**

- The first listing after a failed move aside shows the real error, and so does the bell. A failed Retry replaces the
  reason in place, without ringing again.

**Copy buttons**

- The two notifications show their Copy buttons only for IDs that pass the checks in the outline. The clipboard gets the
  bare ID, or the IDs separated by spaces.
- They work from the keyboard. The list stays open, focus stays on the button, and "Copied" is shown and announced.
- Notifications saved before the schema step show text only.

**Storage and rules**

- Both schema steps keep existing rows, and `PROTOCOL_VERSION` does not change.
- Each rule edit lands in the PR whose code makes the old text false, and `python3 -B scripts/spec-for check` passes on
  every PR.
- The six TODO entries and the four review-queue items are gone.

## Done criterion

The goal is achieved when every PR in the stack exists and has passed its review gate, and the latest `## Decisions`
entry, if there is one, is satisfied. The PRs are open drafts. Merging them is not part of the goal.

Delivering the report is your closing step as the executor, after the goal is achieved (`plans/.agents/executing.md`,
"Executing one plan", steps 11 and 12). Besides what those steps ask for, tell the maintainer in the report:

- the accepted gap in launch-failure notices;
- that one failed discard can give two entries;
- that a slow Delete that later fails keeps its "still running" line until another action;
- that PR 4 relies on shipping in the same release as PR 2.

## Spec compliance

The lists below join the results of the spec-compliance reviews of the drafted plan. The `### Must change` edits are
explicit steps of the PRs they are listed under.

- **Reviews during execution** run per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11.
  `.agents/spec-compliance-review.md`, "Repeating a review", decides whether a fix needs another pass. This file sets no
  policy of its own for that.
- **A rule change not listed here is a block if it needs the maintainer** (`.agents/spec-compliance-review.md`, "Rules
  that need the maintainer"). Any other unlisted edit is made in the same work and reviewed as an explicit co-change.
- **Verified local text and spec corrections** do not restart ordinary code review, scope reassessment or unaffected
  runtime checks.

### Must honor

**Trust and wording**

- R-BN9KY, R-4MRGE, R-07RYQ, R-GJ2XP, R-7KPFS, R-N9C6S, R-GJKXH: peer text is escaped, labels are the app's own, and an
  ID is copyable only after the checks in the outline.
- R-48XTJ, R-0GR9Q, R-H9ZJQ, R-C2J4H: provider wording and decisions stay in the exhaustive places.
- R-0NTQR: the stored launch reason leaves out the "Not launched." lead.
- R-0GZCQ, R-S4PS3: a failure is never shown as success, and a silent best-effort action has its reason in its rule.

**Helm-owned work and replies**

- R-S6GA7, R-CWTPV, R-97TAW, R-MBRDM, R-JC44E, R-86HKJ, R-TD4PH, R-448M9: notices are saved in the helm-owned task
  before the reply, and a failed save fails nothing.
- R-Y967T, R-J2N01, R-HFCDH, R-XMMNT, R-VG710, R-66SF7, R-MBTTZ: ending a wait never cancels a started launch, and a
  killed command cancels nothing.
- R-J2P84, R-003Z9, R-4K56R, R-VC2HW, R-4DZPF, R-2K7GT, R-XSZ2K: approval cards, the agent's wait and its answers stay
  as they are.
- R-JEEEJ, R-WBB7X, R-6EA17, R-E0MQN, R-GMSJ7, R-1QVQG, R-09A25, R-AHFM9, R-CZJE4: 20-second replies and their markers
  stay, and nothing new waits on a host.

**Wire and storage**

- R-Y8JWQ, R-5MTN3, R-GHG95, R-BHMV9, R-62WE3, R-5ED51, R-1QASV, R-T9M0P, R-VZZNA, R-YFS7C, R-0776A, R-HECB1, R-JS9B1:
  one definition per wire type, optional defaulted fields only, no protocol bump, no shims, no notice ID on agent
  replies.
- R-WK3VG, R-ZVRRD, R-YDKKK, R-TV26A, R-XQSR9, R-YQD2C, R-R87KW, R-TKV17, R-SQ5AE, R-3F6RH, R-CC2S1: the helm schema
  step is atomic, notices stay on this installation, and a notice is not a seal.
- R-BPV4V, R-ST22X, R-0DVA3, R-2BAZZ, R-K25S1, R-DKVDX, R-W79B6: the supervisor schema step is one atomic, one-way,
  lossless step.
- R-RVEBF, R-XWYAY, R-0NRH2, R-SH76K: text and IDs change in one statement with a new sequence number, under one shared
  limit.

**Notifications panel**

- R-JHPB3, R-KFETC, R-N9SX3, R-DEVQF, R-GFYXA, R-WBM3M, R-87XKZ, R-RX7BH, R-M8NNM, R-GT0J0: one table, IDs never reused,
  marks act on exact IDs, reading never deletes, `agent_blocked` stays admitted.
- R-3FF5Q, R-Q2CWP, R-6XCCZ, R-898GY, R-H800G, R-51HMW: every change wakes the feed, and the GUI never edits pushed
  notices.
- R-K4XZ4, R-91YA1, R-Q48J6, R-BBQ36, R-GSDNM, R-FVDZW, R-7GGBZ, R-3CS6X: read, resolve, clear and host-removal behavior
  stays; no new alert is sent.
- R-J9MZ8, R-3K871, R-N4R0V, R-M97AP, R-85PA5, R-48FS7: the panel keeps its marks, action ownership and look.

**Delete, environments and hosts**

- R-0H21T, R-3SVK0, R-GDF5Z, R-1N89H, R-5ZTSZ, R-05VEM, R-PAD9D, R-0KDNY: Delete's teardown, consent and partial-failure
  behavior stay, and agent Deletes keep saving their notice.
- R-9JJ4R, R-HMJBJ, R-TDZ5G, R-5T0NE, R-C8CWB, R-QS05Z, R-9D4GG, R-6JWHW, R-V46F9, R-9W3V3, R-9DAVH: Retry stays
  seal-only, and deletion is still proven the same way.
- R-7K6YC, R-S8H3A, R-TXBF3, R-DS5H8, R-7EY82, R-S1AE1, R-EDWSR, R-0QNVS, R-RQ73C: failed cleanups and panicked launches
  keep today's display.
- R-E8182, R-TYBE0, R-9WKD8: a failed removal releases its hold.
- R-V61JM, R-ZSN74, R-8ZHNE, R-RHMWC: forgetting a sandbox still needs its own question.
- R-TRBNN: an ordinary SSH host's late removal failure stays log-only.
- R-4S0RT, R-K8ZS0, R-1AZV3, R-NBDPZ, R-JPHQX, R-9Z36J, R-EQYJ5, R-F6ZZ7, R-YKQTS, R-6T8VQ: Hosts, sidebar attention and
  whole-environment Delete rows are unchanged.

**Trash**

- R-3GKXF, R-HZTGF, R-VBMDN, R-M3446, R-TQ0QR, R-20W3N, R-C5M3Z, R-VPEZJ, R-FZP2J, R-SJXTQ, R-R0SV2, R-S3E58, R-BDF96,
  R-T8NVH, R-B0B63, R-W86AT: no new retry or admission hold; `removing` stays false for a failed entry; a changed reason
  neither rings again nor resolves anything.

**Slow-Delete line and lists**

- R-KJ5VF: row, menu and header show the same line.
- R-QNYE5, R-CCZG5, R-VFSWX, R-KND66: Stop and suspend notices keep their own endings. The two kinds clear separately,
  and a neutral notice survives a skipped bulk action.
- R-X4PSX, R-87FAP, R-KS7NC, R-7VQSH, R-7S8S4: a skipped row gets its reason without losing a notice about work still
  running.
- R-4NHYT, R-B403W, R-J76YW, R-XC6EG, R-8X47Y, R-KEJ14, R-6HJWY: branch on status and lane, add no retry, end with a
  reset, send Dismiss as a keyless send.
- R-VBSGD: a missing host counts only after a successful registry read.
- R-6B2BH, R-Q4DVY, R-Y9ZAR, R-V608W, R-JT80P, R-GV0F6, R-3N7MJ, R-08Z5Q: marks and automatic selection do not change.

**Session bell and components**

- R-KB6F9, R-1JGRX, R-3FK26: clipboard writes go through `components` and are silent on failure.
- R-R6TZG, R-AMCX3, R-1AA63, R-S0XCJ, R-DK175, R-KR9GC, R-2805S, R-W4PPP, R-A06TZ, R-HHRNV, R-GF2M4, R-6Z885, R-HW2AY:
  keyboard use, focus and accessibility of the list stay intact.
- R-4J7VJ, R-04M12, R-SWD0C, R-NJES0, R-BHA03, R-CEG08, R-J71VR, R-8GH0R: the button has help, a label, a role and the
  neutral tier.
- R-SAMRN, R-VZ0AB: Copy buttons are keyed by `seq`.
- R-RQX27, R-4K6V3, R-8MRC4, R-G645K, R-C3KTG, R-07KG1, R-8F135, R-WKWRY: GUI code rules, including the feedback timer.
- R-92FCZ, R-0NJM3, R-2S0ZX, R-MT19N, R-CX011, R-ACM8Z, R-WBQ3F, R-JPCEW, R-2Q321, R-RZNNN, R-C0QKK, R-KH73H, R-KPMHA:
  links, the ten-entry limit, order, resolution and history stay.
- R-WJ1HG, R-A2RY0: Podman failures warn without failing the operation.

**History**

- R-F64VS, R-SMCM7, R-4DGJ9, R-STXSN: record each overridden or extended confirmed rule (R-74JV4, R-CP3RF, R-V1F7P,
  R-19PR4, R-HH78C, R-0Z07M) and reconcile related rules in the same PR.

### Must change

**How to read this list.** "Current" is the text at the planning baseline. "Planned" is the new text. Detail that an
entry does not mention stays as it is.

**Approval.** Every entry is marked _routine_: it follows directly from the TODO entries and the settled decisions, and
none was put to the maintainer as a question of its own. The maintainer authorized all of them as a batch. Where an
entry deliberately overrides or extends an earlier confirmed decision, it says so, and the history entry records it.

**New rules.** NEW-LAUNCH, NEW-ENTRY, NEW-STORE, NEW-SANDBOX and NEW-SCHEMA stand for five new rule IDs. Mint them with
`scripts/spec-for new-id` when you write them, and replace the placeholders everywhere, in the texts below that cite
them too.

**`enforced_by`.** Keep the existing entries and add the new tests, unless an entry says otherwise.

#### PR 1

**R-74JV4** (`CONTRACT/sessions-delete.md`), _routine_, extends a confirmed rule.

- Current summary: "A Delete that leaves a checkout unarchived is never silent: it shows a not-archived notice naming
  the path and, where known, why, wherever Delete's result is shown, and a later Delete's result never replaces it."
- Planned summary: "A Delete or Replace that leaves a checkout unarchived is never silent: a not-archived notice naming
  the path and, where known, why, shows wherever the result is shown and is also saved in the rail's notices bell (best
  effort), and a later Delete's result never replaces it."
- Append to the detail: "The notice is saved in the rail's notices bell once per deleted session, however the reply went
  (R-CP3RF, R-3SVK0), and stays until the user clears it or its host is removed (R-GSDNM). Dismissing it in the app's
  window marks the saved one read, which resolves it (R-FN8KY) and never deletes it. A save or mark that fails is only
  logged, and never fails the Delete or Replace; a lost mark only leaves the entry unread."

**R-CP3RF** (same file), _routine_, extends a confirmed rule. New title: "Delete and Replace outcomes reach the bell".

- Current summary: "If Delete or Replace already answered with a timeout, its checkout notice, or the reason it failed
  or could not be confirmed, appears in the rail's notices bell once the operation ends (a whole-environment Delete
  follows `crates/farhelm-helm/src/environment/CONTRACT.md`, R-3575J)."
- Planned summary: "Every cleanup notice of a Delete or Replace, such as a checkout left behind, is saved in the rail's
  notices bell even when the reply was timely; if the reply had already timed out, so is the reason the operation failed
  or could not be confirmed (a whole-environment Delete follows `crates/farhelm-helm/src/environment/CONTRACT.md`,
  R-3575J)."
- Current detail: "A late Delete notice is the notice of a Delete or Replace that ended after the client stopped
  waiting, a failed or unconfirmed one included."
- Planned detail: "A cleanup notice is saved once per deleted session, whether the client was still waiting, had stopped
  waiting or was an agent (R-3SVK0). A failure or unconfirmed outcome is saved only when the client had stopped waiting;
  a timely one is in the reply alone."

**R-BBMQG** (same file), _routine_. PR 4 adds a clause. New title: "What a Delete or Replace notice in the bell shows".

- Current summary: "A late or agent-requested Delete notice in the bell names the host and shows the cleanup details
  (checkout left behind with path and reason, unconfirmed container stop), or, for a late one, names the session and
  says that the Delete or Replace failed or could not be confirmed, and why."
- Planned summary: "A Delete or Replace notice in the bell names the host and shows the cleanup details (checkout left
  behind with path and reason, unconfirmed container stop), or, for one that ended after its reply deadline, names the
  session and says that the Delete or Replace failed or could not be confirmed, and why."
- Current opening of the detail: "Beyond R-3SVK0 (when an agent-requested Delete's notice is saved) and R-CP3RF (a late
  one): such a notice names the host."
- Planned opening: "Beyond R-CP3RF (which notices are saved): such a notice names the host."
- Append to the detail: "When a kept sandbox's or container's discarded checkout could not be moved aside, this notice
  says how the Delete ended, and a trash cleanup notice can name the same folder (`CONTRACT/checkouts-trash.md`,
  R-20W3N). Both stay: only the second offers Retry now and resolves when the folder is gone."

**R-FN8KY** (same file), _routine_.

- Current summary: "Reading a late or agent-requested Delete notice marks it resolved so it can be cleared."
- Planned summary: "Reading a Delete or Replace notice in the bell, or dismissing its copy in the app's window, marks it
  resolved so it can be cleared."
- Current detail: "Reading such a Delete notice marks it resolved, so that it can be cleared from the history."
- Planned detail: "Reading such a notice, or dismissing the window's copy of it (best effort, R-74JV4), marks it
  resolved, so that it can be cleared from the history."

**R-FYHV7, PR 1 part** (`CONTRACT/sessions-lifecycle.md`), _routine_.

- Current parenthesis in the summary: "(past the reply deadline, the failure or cleanup notice of a Replace or of one
  session's Delete, and a plain Stop's notice of tabs it could not close, show in the notices bell instead)"
- Planned parenthesis: "(past the reply deadline, the failure notice of a Replace or of one session's Delete, and a
  plain Stop's notice of tabs it could not close, show in the notices bell instead; a cleanup notice of a Delete or
  Replace, such as a checkout left behind, is always saved there too)"
- Current detail says nothing about a timely reply. Insert after "(R-PHXYW).": "The cleanup notice of a Delete or
  Replace is in the bell after a timely reply too (R-74JV4, R-CP3RF)."

**R-068V0** (`crates/farhelm-helm/src/notices/CONTRACT.md`), _routine_. New title: "Delete, Replace and Stop notices".

- Current summary: "Once the helm's reply deadline for a Delete or Replace has passed, a late cleanup notice, or the
  reason the operation failed or could not be confirmed, is saved under the host and session and wakes the notices feed
  (a whole-environment Delete follows R-3575J). So is the notice of a late plain Stop from the app about tabs it could
  not close. A timely client reply adds nothing to the notice history (an agent Delete's notice is still saved even when
  its reply is timely: R-3SVK0)."
- Planned summary: "Every cleanup notice a Delete or Replace ends with is saved under the host and session and wakes the
  notices feed, whether its reply was timely or late and whoever asked. Once the helm's reply deadline has passed, so is
  the reason the operation failed or could not be confirmed (a whole-environment Delete follows R-3575J), and the notice
  of a late plain Stop from the app about tabs it could not close. A timely failure adds nothing to the notice history."
- Current first sentence of the detail: "Beyond R-CP3RF (a timed-out Delete's or Replace's checkout notice, or the
  reason it failed or could not be confirmed, reaches the bell once the operation ends): if the helm's reply deadline
  expires, it saves any late cleanup notice, or the reason a late Delete or Replace failed or could not be confirmed,
  under the host and the session's ID and wakes the notices feed after committing it."
- Planned replacement: "Beyond R-74JV4 and R-CP3RF: the helm saves the cleanup notice of every Delete and Replace under
  the host and the session's ID, and wakes the notices feed after committing it. A second observation of the same
  outcome keeps the first notice and its read state. A timely reply to the app also carries the saved notice's ID, so
  that dismissing the inline notice can mark it read. Saving is best effort (R-TD4PH). If the reply deadline expires,
  the helm also saves the reason a late Delete or Replace failed or could not be confirmed."
- Current last sentence of that paragraph: "A timely client reply, a failure included, carries its own text and adds
  nothing to this history; an agent Delete saves its Delete notice there even when its reply is timely (R-3SVK0)."
- Planned replacement: "A timely failure carries its own text in the reply and adds nothing to this history."
- `a_timely_delete_or_replace_failure_adds_nothing_to_the_feed` stays in `enforced_by`.

**R-T383X** (same file), _routine_, across PRs 1, 2 and 4.

- Current summary: "Marking a late Delete's notice read also resolves it, as it does for a late Delete or Replace that
  failed or could not be confirmed, and for a late plain Stop's notice."
- Planned summary once all three have landed: "Marking a notice about a finished event read also resolves it: a Delete's
  or Replace's cleanup notice, a late Delete or Replace that failed or could not be confirmed, a late whole-environment
  Delete that failed, a late plain Stop's notice, and an agent's environment launch that failed with nobody waiting."
- PR 1 lands the cleanup notice, PR 2 adds the launch clause and PR 4 adds the whole-environment clause, so that the
  rule is true at every PR.
- Current detail: "A late Delete or Replace notice has no later condition to resolve it". Planned, in PR 1: "None of
  these has a later condition to resolve it".

**R-CJASV** (`crates/farhelm-helm/src/sessions/CONTRACT.md`), _routine_. New title: "Additive facts on the Delete
reply".

- Current summary: "The session Delete reply includes `archived: true` only when its last-reference teardown moved a
  checkout; other replies keep their JSON shapes."
- Planned summary: "The session Delete reply includes `archived: true` only when its last-reference teardown moved a
  checkout, and `notice_id` only beside a cleanup notice that was saved in the notices bell; other replies keep their
  JSON shapes."
- Current detail: "Bare successes and notice-only replies keep their existing JSON shapes."
- Planned detail: "Bare successes keep their existing JSON shape. A cleanup notice that could not be saved is sent
  without `notice_id` (R-TD4PH). An agent's Delete reply never carries the ID, although it uses the same type. The app
  uses the ID to mark the saved notice read when the user dismisses the inline one (R-74JV4)."

**R-APG16** (same file), _routine_.

- Current summary: "A Replace's reply carries its source Delete's notice, shown wherever that Delete's result is."
- Planned summary: "A Replace's reply carries its source Delete's notice, shown wherever that Delete's result is, and
  `delete_notice_id` when that notice was saved in the notices bell."
- Append to the detail: "It is saved, and its ID omitted when saving fails, as for a Delete (R-CJASV)."

#### PR 2

One owner per promise: NEW-LAUNCH says when the notice is posted and what the gap is, NEW-ENTRY says what it shows and
how it clears, and NEW-STORE covers storage.

**R-GX2TV** (`crates/farhelm-helm/src/agent_requests/CONTRACT.md`), _routine_, edited in place.

- Current summary: "The helm waits for an approved environment launch's task until `ENVIRONMENT_LAUNCH_WAIT` (thirty
  minutes) after Allow, or until a user's Delete or a Replace of the asking session needs its fence (R-XMMNT), then
  answers `Timeout` saying the launch carries on; no end of this wait, nor of the relay's, cancels the helm-owned task."
- Planned summary: "The helm waits for an approved environment launch's task until `ENVIRONMENT_LAUNCH_WAIT` (thirty
  minutes) after Allow, until a user's Delete or a Replace of the asking session needs its fence (R-XMMNT), or until the
  asking connection ends. The first two answer `Timeout` saying the launch carries on. No end of this wait, nor of the
  relay's, cancels the helm-owned task."
- Append to the detail: "When the asking connection ends, nobody is left to answer. The wait ends there too, so that a
  later failure of the launch counts as one nobody heard and reaches the notices bell (NEW-LAUNCH)."

**R-4WPC7** (`crates/farhelm-helm/src/environment/CONTRACT.md`), _routine_, detail only.

- Current first sentence: "A failed launch's cleanup removes its host, but the run is the only place the reason is
  published, so host progress keeps listing it under the removed host's id."
- Planned replacement: "A failed launch's cleanup removes its host, so host progress keeps listing the run, which holds
  the reason, under the removed host's id. An agent's launch also answers the agent, or reaches the notices bell if
  nobody was waiting any more (NEW-LAUNCH)."

**NEW-LAUNCH** (`CONTRACT/agent-cli-environments.md`, beside R-J2P84), _routine_. Title: "A launch that fails with
nobody waiting".

- Current: no current rule.
- Planned summary: "If an agent's approved new-environment launch fails when the helm no longer has anyone to answer,
  and cleanup removed the environment, a notice in the rail's notices bell reports it (which endings count, and the gap,
  in detail)."
- Planned detail: "The helm has nobody to answer once the user deletes or replaces the asking session, the asking host's
  connection to the helm ends, or thirty minutes pass (R-J2P84). What the notice shows is NEW-ENTRY. An environment
  whose cleanup failed stays in Hosts with the reason and posts nothing in the bell. Neither does a launch started from
  the launcher."
- Planned second paragraph: "Accepted gap: the helm cannot see that the command itself was killed (R-HFCDH), that its
  wait ran out before the helm's, or that the connection ended with the answer already on its way. A failure then
  appears only in host progress and the log. A helm that quits, or a launch task that crashes, during the launch posts
  nothing either."

**NEW-ENTRY** (`CONTRACT/notifications-notices.md`), _routine_. Title: "The failed agent launch notice".

- Current: no current rule.
- Planned summary: "The notice about an agent's sandbox or container launch that failed with nobody waiting names the
  recipe, where it was being launched, why it failed and that the environment was removed; it belongs to no host, and
  reading it resolves it."
- Planned detail: "NEW-LAUNCH says when it is posted. The environment's host is gone by then, so removing a host never
  removes this notice. Once read, it can be cleared from the history. Saving it is best effort."

**NEW-STORE** (`crates/farhelm-helm/src/notices/CONTRACT.md`), _routine_. Title: "Storing the failed agent launch
notice".

- Current: no current rule.
- Planned summary: "A failed agent environment launch with nobody waiting (NEW-LAUNCH) saves one app-wide notice per
  launch, best effort, and wakes the notices feed."
- Planned detail: "It is app-wide because the host row that would own it is already gone. It keeps the container host's
  name as it was at launch."

**R-T383X:** add the clause "and an agent's environment launch that failed with nobody waiting" (see PR 1).

#### PR 3

**R-1CJK0** (`CONTRACT/environments-sandbox-sessions.md`), _routine_.

- Current summary: "A session Delete still running at 20 s answers that it may still delete the session (and sandbox);
  the list later shows the outcome, and the notices bell the reason if it failed or could not be confirmed."
- Planned summary: "A session Delete still running at 20 s answers that it may still delete the session (and sandbox).
  The desktop keeps that answer on the session as a neutral notice until the session leaves the list, its sandbox is
  being deleted or is gone, another action starts on the session, or the window resets. The list later shows the
  outcome, and the notices bell the reason if it failed or could not be confirmed."
- Current detail: "The list then shows how it ended, without the count of other sessions the sandbox holds. A Delete
  that decided nothing leaves the session listed to delete again, with the reason in the notices bell (R-CP3RF)."
- Planned detail, first paragraph: "The notice shows in the row, menu and header, after a bulk Delete too. A bulk action
  that skips the session starts nothing on it and keeps the notice."
- Planned detail, second paragraph: "The list then shows how the Delete ended, without the count of other sessions the
  sandbox holds. A Delete that decided nothing leaves the session listed to delete again, with the reason in the notices
  bell (R-CP3RF). The notice stays on the session then too, until one of the endings above."

**R-V1F7P** (same file), _routine_. Deliberately overrides the decision of 2026-12-13 that the row settles quietly, as
`pf-038` asks.

- Current summary: "Partway through a bulk Delete, a refusal leaves that row with its reason, while a 20-second bound
  reply settles that row quietly and holds back later rows for that environment with a carries-on notice; neither ever
  becomes a whole-sandbox Delete without the warned confirmation."
- Planned summary: "Partway through a bulk Delete, a refusal leaves that row with its reason, while a 20-second bound
  reply leaves that row with the neutral notice of R-1CJK0 and holds back later rows for that environment with a
  carries-on notice; neither ever becomes a whole-sandbox Delete without the warned confirmation."
- Current detail: "that row settles quietly as carrying on and any remaining marked rows". Planned: "that row keeps the
  neutral notice of R-1CJK0, and any remaining marked rows".
- `enforced_by` follows the renamed test.

**R-19PR4, first edit** (`CONTRACT/environments-containers.md`), _routine_, extends a rule confirmed on 2026-09-07.

- Current: the rule says nothing about a kept notice. Its detail opens "These Deletes and Retry answer within 20
  seconds, as the sandbox sessions' do (R-9DAVH)."
- Planned, inserted after that sentence: "The answer to a session's slow Delete stays on that session as a neutral
  notice, as for a sandbox (R-1CJK0)."

**R-FYHV7, PR 3 part** (`CONTRACT/sessions-lifecycle.md`), _routine_, detail only.

- Current: "The Delete of a session in an environment leaves no such message on the row
  (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, R-P529B)."
- Planned: "The Delete of one session in an environment keeps it too, and drops it also once the environment is being
  deleted or is gone (R-1CJK0). A whole-environment Delete leaves no such message
  (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, R-P529B)."

**R-P529B** (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`), _routine_.

- Current clause of the summary: "on a 504 carry-on, drop the pending op and follow pushes (detail)"
- Planned clause: "on a 504 carry-on, a session Delete keeps the helm's words as a neutral notice (R-1CJK0), and a
  whole-environment Delete drops the pending op and follows pushes (detail)"
- Current detail: "After a 504 that says the Delete carries on, R-1CJK0 covers the missing count". Planned: "After a 504
  that says the Delete carries on, R-1CJK0 covers the notice a session Delete keeps and the missing count".

#### PR 4

**R-AJ1SR** (`CONTRACT/environments-sandbox-sessions.md`), _routine_. Closes a recorded accepted gap, as `pf-039` asks.

- Current summary: "A late whole-sandbox Delete shows the sandbox as being deleted; a later failure shows Retry only if
  the seal was known when it began (else log only; accepted gap)."
- Planned summary: "A late whole-sandbox Delete shows the sandbox as being deleted. If it then fails, a sandbox known to
  be sealed when the Delete began shows the reason with Retry; any other returns to its ordinary state, with the reason
  in the notices bell."
- Current gap paragraph: "Accepted gap: any other sandbox stays listed in its ordinary state, with the reason only in
  the helm's log, as for a host removal."
- Planned replacement: "Any other sandbox returns to its ordinary state, and the notices bell says that the deletion
  failed or could not be confirmed, and why."

**R-19PR4, second edit** (`CONTRACT/environments-containers.md`), _routine_, extends a rule confirmed on 2026-09-07.

- Current: "So a late answer loses the count of other sessions and the immediate offer of the whole-container Delete,
  and a late failure of the whole-container Delete reaches only the helm's log, unless the container was already known
  to be sealed when that Delete began, in which case it shows as being deleted with the reason and Retry."
- Planned: "So a late answer loses the count of other sessions and the immediate offer of the whole-container Delete. A
  late failure of the whole-container Delete is reported in the notices bell, unless the container was already known to
  be sealed when that Delete began, in which case it shows as being deleted with the reason and Retry."

**R-HH78C** (same file), _routine_, detail only.

- Current: "otherwise the reason reaches only the helm's log (R-19PR4, R-0Z07M)."
- Planned: "otherwise the container returns to its ordinary state and the notices bell gives the reason (R-19PR4,
  R-0Z07M)."

**R-0Z07M** (same file), _routine_, detail only.

- Current: "any other container stays listed in its ordinary state, with the reason in the helm's log."
- Planned: "any other container stays listed in its ordinary state, with the reason in the notices bell."

**R-3575J** (`crates/farhelm-helm/src/environment/CONTRACT.md`), _routine_.

- Current summary: "A late failure of the whole-environment Delete reaches only the helm's log, except on a host whose
  seal the helm already knew, where the seal record keeps it with Retry."
- Planned summary: "A whole-environment Delete, from a session or from Hosts, that fails after its reply deadline puts
  its reason in the notices bell, except on a host whose seal the helm already knew when that Delete began, where the
  seal record keeps it with Retry."
- Current first sentence of the detail: "This matches host removal's late failures."
- Planned replacement: "This covers every removal the user asks for of a host whose removal deletes its machine. The
  host goes back to its ordinary state and offers no Retry (R-9JJ4R), so the user deletes it again. A newer failure
  replaces the older notice as a new row, so that marking the old one read cannot hide the new one. Saving is best
  effort." The sentence about a host whose seal the helm already knew stays after it.

**R-A7P8K** (same file), _routine_.

- Current clause of the summary: "late outcomes show in the next list read, the container check or the hosts list (in
  detail)"
- Planned clause: "late outcomes show in the next list read, the container check, the hosts list or the notices bell (in
  detail)"
- Current third bullet: "Removing a host whose removal deletes its machine replies the same way: the host leaves the
  hosts list once its removal finishes, or stays listed with the reason only in the helm's log if it fails. A container
  whose seal the helm already knew keeps its failure in the seal record instead (R-3575J)."
- Planned third bullet: "Removing a host whose removal deletes its machine replies the same way: the host leaves the
  hosts list once its removal finishes, or stays listed if it fails. The reason is then in the notices bell, or in the
  seal record for a container whose seal the helm already knew (R-3575J)."
- The lingering and Forget bullets stay.

**R-MGMZY** (same file), _routine_.

- Current summary: "Past the bound, late environment Delete outcomes show through the pushed session list and the seal
  record, and a session Delete that failed or could not be confirmed also in the notices bell (list in detail)."
- Planned summary: "Past the bound, late environment Delete outcomes show through the pushed session list and the seal
  record. The notices bell also says why a session Delete failed or could not be confirmed, and why a whole-environment
  Delete failed on a host not known to be sealed (list in detail)."
- New last bullet: "A late whole-environment Delete failure shows as R-3575J says."

**R-PKYN7** (`crates/farhelm-helm/src/store/INTERNALS.md`), _routine_, summary only.

- Current: "The destruction failure reason is kept only in memory, and removing the host clears the seal in the same
  transaction."
- Planned: "The reason a sealed environment's destruction failed is kept only in memory, and removing the host clears
  the seal in the same transaction. A late failed whole-environment Delete of an unsealed host saves its reason as a
  notice instead (R-3575J)."

**R-BBMQG, PR 4 clause** (`CONTRACT/sessions-delete.md`), _routine_.

- Current: PR 1's summary, which says nothing about whole environments.
- Append to the summary: "A late failure to delete a whole sandbox or container names the host, says which of the two it
  is and why it failed, and names no session (R-3575J)."

**R-T383X:** add the clause "a late whole-environment Delete that failed" (see PR 1).

**NEW-SANDBOX** (`CONTRACT/tensorlake-hosts.md`, beside R-ZSN74), _routine_. Title: "A late Delete sandbox failure".

- Current: no current rule.
- Planned summary: "If **Delete sandbox** fails after its 20-second reply, the notices bell says why and the sandbox
  stays listed; one already known to be sealed shows the reason with Retry in Hosts instead."
- Planned detail: "When no saved key can confirm the deletion, the notice says so and points to Delete sandbox in Hosts.
  Only deleting again can offer to forget the entry (R-ZSN74, R-V61JM)."

#### PR 5

**R-KVBZ1** (`crates/farhelm-supervisor/src/checkouts/trash/CONTRACT.md`), _routine_, detail only.

- Current second sentence: "The remover keeps their short reason and UTC failure time in memory, including failures of
  startup's interrupted-rename recovery."
- Planned: "The remover keeps their short reason and UTC failure time in memory, including failures of startup's
  interrupted-rename recovery and of a Delete's own attempt to move a discarded checkout aside; a later failed Retry
  replaces them."

**R-M2PHD** (same file), _routine_.

- Current last clause of the summary: "a stable journal this run never queued reports unavailable."
- Planned: "a stable journal this run neither queued nor recorded a failure for reports unavailable."
- Current last sentence of the detail: "A stable journal that this run never queued reports unavailable instead of
  keeping the poll alive forever."
- Planned: "A stable journal that this run neither queued nor recorded a failure for reports unavailable instead of
  keeping the poll alive forever. So a failed move aside is recorded before the marker is released."

#### PR 6

**R-NEB0H** (`CONTRACT/notifications-notices.md`), _routine_.

- Current summary: "When Restart gives up a Claude conversation to run the start command (R-KFY26), a notification on
  the new launch names the dropped conversation's ID and says how to try to reopen it, or where that is not possible; it
  stays unresolved (accepted gap in detail)."
- Planned summary: "When Restart gives up a Claude conversation to run the start command (R-KFY26), a notification on
  the new launch names the dropped conversation's ID, offers to copy it, and says how to try to reopen it, or where that
  is not possible; it stays unresolved (accepted gap in detail)."
- Append to the detail's first paragraph: "**Copy conversation ID** copies the ID. It is offered only for an ID made up
  of letters, digits, `-` and `_`, since the label hides what is copied, and not on a notification saved before Farhelm
  stored the ID separately; the text still names it."

**R-1E79V** (same file), _routine_.

- Current summary: "When Podman cannot confirm that a container stopped during Stop, Restart or a tab close, the
  session's warning names the affected containers."
- Planned summary: "When Podman cannot confirm that a container stopped during Stop, Restart or a tab close, the
  session's warning names the affected containers (the first four, then how many more), and **Copy container ID** or
  **Copy container IDs** copies the IDs of the ones it names."
- Append to the detail: "The IDs are copied in full, separated by spaces. The button is offered only when every one is a
  64-digit hexadecimal ID."

**R-DDMCR** (`crates/farhelm-supervisor/src/service/status/CONTRACT.md`), _routine_.

- Current summary: "The listing carries a session's last 10 notifications as sequence, time, text and an additive
  `resolved` bool; kind and launch generation never go on the wire."
- Planned summary: "The listing carries a session's last 10 notifications as sequence, time, text, an additive
  `resolved` bool and additive optional IDs to copy (a dropped Claude conversation's, unconfirmed Podman containers');
  kind and launch generation never go on the wire."
- Detail: after "(false is omitted and is the decode default)" insert ", and the IDs its text names, for the client to
  offer to copy: `dropped_conversation_id` and `podman_container_ids`, each omitted when empty and empty by decode
  default". The current "The field is additive with a decode default" becomes "All of it is additive with a decode
  default".

**R-X3CFR** (`crates/farhelm-supervisor/src/service/status/INTERNALS.md`), _routine_.

- Current summary: "Store session notifications in `session_notifications` (per-session sequence, kind, generation,
  time, text, nullable `resolved_at`)."
- Planned summary: "Store session notifications in `session_notifications` (per-session sequence, kind, generation,
  time, text, nullable copyable IDs, nullable `resolved_at`)."
- Current detail: "its user-facing text and a nullable `resolved_at`". Planned: "its user-facing text, the IDs that text
  offers to copy (null when none, and on rows from before schema 46), and a nullable `resolved_at`".

**NEW-SCHEMA** (`crates/farhelm-supervisor/src/store/CONTRACT.md`), _routine_. Title: "Schema 46: copyable notification
IDs".

- Current: no current rule.
- Planned summary: "Schema 46 stores beside a session notification's text the IDs it offers to copy: a dropped Claude
  conversation's and unconfirmed Podman containers'. They are written in the same statement as the text, so they always
  match it. Existing rows get SQL `NULL`, with no backfill from their text."
- Planned detail: "Schema 46 adds the nullable TEXT columns `dropped_conversation_id` and `podman_container_ids` (a JSON
  list) to `session_notifications`. A warning updated for different containers (R-XWYAY) replaces text and IDs
  together."

#### History entries

Date each with the day it is written.

- **PR 1, `spec-lore/HISTORY.md`, "Deleting sessions"** (R-74JV4, R-CP3RF, R-BBMQG, R-FN8KY): "The maintainer asked for
  every cleanup notice of a Delete or Replace to be saved in the notices bell, timely replies included. Until then only
  a late one or an agent's Delete was saved, so dismissing the window's copy, or a reset, lost the leftover path.
  Dismissing that copy marks the saved one read. This extends the confirmations of 2026-09-28 and 2026-12-24. Source:
  the TODO entry on persisting left-behind checkout notices, plan `delete-trash-and-bell-notices`." The notices module's
  own history, `spec-lore/crates/farhelm-helm/src/notices/HISTORY.md`, gets the matching change to R-068V0.
- **PR 2, `spec-lore/crates/farhelm-helm/src/notices/HISTORY.md`:** the helm schema step.
- **PR 3, `spec-lore/HISTORY.md`** (R-V1F7P, R-19PR4, R-1CJK0): keeping the "still running" notice overrides the
  2026-12-13 decision that a bulk Delete's slow row settles quietly, and extends R-19PR4, confirmed 2026-09-07. Source:
  the TODO entry on slow sandbox and container session Deletes, and this plan.
- **PR 4, `spec-lore/HISTORY.md`** (R-AJ1SR, R-19PR4, R-HH78C, R-0Z07M): "A whole-sandbox or whole-container Delete that
  fails after its 20-second reply now puts the reason in the notices bell. Before, the reason was only in the helm's log
  unless the environment was already sealed, which R-AJ1SR called an accepted gap; the 2026-09-07 confirmation covered
  the container rules. Source: the TODO entry on late failures of deleting a whole sandbox or container, plan
  `delete-trash-and-bell-notices`." The same change goes in `spec-lore/crates/farhelm-helm/src/environment/HISTORY.md`.
- **PR 6:** the supervisor schema step, the TODO entry on copying the conversation ID, and this plan, in
  `spec-lore/crates/farhelm-supervisor/src/service/status/HISTORY.md` and
  `spec-lore/crates/farhelm-supervisor/src/store/HISTORY.md`.

### Concern answers

The trigger rules in the root INTERNALS, then the path-independent concerns.

- **R-3BX7G (supervisor wire, stored launches): yes.** `SessionNotification` gains optional defaulted fields, with no
  protocol bump. The notice IDs are on helm-to-GUI replies only. Contracts: R-DDMCR, R-CJASV, R-APG16.
- **R-6D400 (terminal and agent hosts, snapshots): no.** Neither host nor its protocol is touched.
- **R-RDJKN (release site, feedback endpoint): no.**
- **R-ZM4W8 (persisted state, schemas): yes.** Two one-way steps: `helm.db` from 117 to the next free number, and
  `supervisor.db` from 45 to 46. Contracts: the helm notices module, and the supervisor store and status modules.
- **R-QMPWJ (older state, resumed conversations): yes, narrowly.** Notifications from before the supervisor's schema
  step show text only.
- **R-C5698 (installer, updater, bundle): no.**
- **What an older or newer component sees: yes,** as under R-3BX7G and R-ZM4W8. Missing fields decode to empty.
- **What survives a restart: yes.** Outcomes that lived only in the window or the log now survive one. A running session
  needs nothing new after an update.
- **Installer or updater layout, Mac bundle, release site: no.**
- **Agent CLI surface, or what an agent sees in its terminal: no.** `notice_id` never reaches an agent. The agent's wait
  and its answers stay as they are; the wait also ends when nobody is connected to hear the answer.
- **Outbound connection, credential flow, trust decision or destructive action: yes, for trust.** The copied IDs come
  from a remote host and are checked before a button is offered (R-NEB0H, R-1E79V). There is no new outbound connection,
  credential flow or destructive action.
- **Per-harness or per-provider branches: yes,** only in the exhaustive places `AGENTS.md`, "Code rules", names
  (R-48XTJ, R-0GR9Q).

## Release note

No release note needed.
