# Goal: session activity, restart state, away-death times and agent-process wording

NOTE: This is a plan in Farhelm's plan queue, executed unattended by a plan executor under `plans/AGENTS.md`. It is not
a spec. The module spec tree stays authoritative, and this plan changes a rule only through the edits listed in its
`## Spec compliance` section.

Farhelm's session list shows how long ago each session was active, marks unread work with a dot, and can play a sound
when a turn finishes. This goal fixes five cases where that information is wrong or misleading:

1. A command typed right after opening or resizing an idle terminal session can go unnoticed.
2. Restart makes an old conversation look freshly active and unread, and plays the turn-finished sound.
3. An Antigravity (Farhelm) agent that died while its machine's Farhelm service was away looks active "just now".
4. A prompt that starts a turn leaves an Antigravity (Farhelm) session's old age in place for up to a minute, and a
   quick answer can miss its unread dot.
5. Messages about an Antigravity (Farhelm) agent's process call it "agent host", which sends people to check their
   machine's connection.

Build it as a linear stack of 4 draft PRs.

**Dependency:** this plan runs after `keep-typed-messages.md` has landed. That plan reworks the same Antigravity
(Farhelm) runtime code (lost-input warnings, how a run ends, how input is taken or refused) and its checkpoint format.
Build on what it left on `main`, not on the code this plan was written against.

## Acceptance criteria

- Keyboard input or a completed paste ends the post-resize window at once, including input sent before the first sample
  or before a sample has seen the new size. Mouse, focus, empty and unfinished-paste events do not end it. A resize-only
  redraw is still ignored for two samples. The smoke test's typing loop is gone.
- Restarting a session, terminal or Antigravity (Farhelm), keeps its age and read state through startup and conversation
  reload and plays no turn-finished sound for that startup. User input, a turn, a question or work recognized on screen
  counts at once. The limits accepted under "Restart keeps age and read state, and stays silent" are the only gaps.
- An Antigravity (Farhelm) turn cut short by an exit or a protocol break while the supervisor was away keeps the last
  recorded activity time. Exit status and explanation still show. A turn that ended while away with the run going on
  still counts when it is read.
- A prompt that starts or splits an Antigravity (Farhelm) turn dates the session at once. A queued prompt does not.
- Work that ends inside a minute of the last published time is published when the session goes idle, waits or ends, so
  its unread dot appears. Ongoing work is still published at most about once a minute per session.
- No user-visible message about an Antigravity (Farhelm) agent process calls it a "host". Each message still says what
  did not happen, when to retry, and what recovery is available.
- All five TODO entries and all three queue items below are gone, and every listed spec edit is in the PR whose change
  makes it necessary.

## Where this runs

This goal runs inside a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace
containing the session's working directory (a `.git` file counts as well as a `.git` directory). Never try an enclosing
checkout after the nearest one fails.

First action: confirm that one of that checkout's remotes points at `scode/farhelm`, comparing host, owner and name (SSH
and HTTPS URLs match, with or without `.git`). If none does, stop before the resume protocol, write nothing (no log
either), and report that the goal has to be started from a checkout of `scode/farhelm`.

Every project path here is relative to that checkout's root. This file calls it "the checkout the executing session runs
in". Line numbers are from planning time and will have moved, so find code by symbol.

## Resume protocol

Right after the checkout check, find the working log: the record `plan/session-activity-and-status-follow-ups`, whose
directory `cargo xtask records path plan/session-activity-and-status-follow-ups` prints. Its `log.md` is the log and its
`notes/` holds what earlier holders left. Follow `plans/.agents/outside-files.md`, "Files outside the repository" and
"When records are pushed". No log goes beside the checkout.

Invoke the `agent-resumeable` skill with the absolute path of that `log.md`, resolved at run time:

- If the log exists, an earlier session started this goal. Read all of it and resume where it stopped, checking it
  against reality (jj state, the open `plan/session-activity-and-status-follow-ups/*` PRs, this plan's `## Decisions`).
  Do not start over. `plans/.agents/executing.md`, "Executing one plan", step 7, says what the "where this stands" entry
  covers and who checks it.
- If it does not exist, this is a fresh start. Create it by following the skill.

## Execution mode: no-workhorse

The maintainer chose no-workhorse mode for this goal. The executing session does the work at its own model and effort.

- Never send a unit of your own decomposition of the work to a weaker model or a lower effort than your own.
- Never invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active, this is
  the maintainer's instruction to stop it.
- Sub-agents at your own model and effort are fine, and worth considering when they are likely to finish sooner without
  costing quality. Concurrent agents that might conflict can work in separate worktrees or jj workspaces, placed as
  `AGENTS.md`, "Agent scratch space", requires, and you merge their results. You own the stack and every PR.
- Give each sub-agent a bounded unit inside the outline. A new mechanism the outline does not have is outside its task:
  it leaves that part undone and reports the dependency, with incomplete work and checks stated honestly.
- Launch a sub-agent natively, setting model and effort where the mechanism allows. When the needed model is not
  available natively, use the `scode-harness-shellout` skill.

These sub-agents are required and exempt from the restrictions above (`plans/AGENTS.md`, "Sub-agents this file
requires"). None goes through galaxy-brain:

- the resume check;
- the cold reads of a Blocked question and of the delivery report;
- the spec-compliance review, per qualifying PR and on the whole stack, one reviewer per shard;
- the final user-facing text review, on the model that `.agents/user-facing-text-review.md` fixes.

The review gate keeps the model and effort demanded under "Review gate". The scope reassessment review runs at your own
model and effort.

## Resource watchdog

Mandatory. Start it right after the resume protocol and before the first delegation. It is the Deno script
`scripts/watchdog` bundled with the `scode-build-goal` skill. Resolve its real path at run time from that skill's
directory, with symlinks resolved. Its module docs describe each subcommand. Do not write a watchdog of your own.

**Status file.** `farhelm-plan-session-activity-and-status-follow-ups-watchdog.json` in the parent directory of the
executing checkout, found as `plans/.agents/outside-files.md` describes. Never put it in the record's directory.

**What it watches.** Pass each path to `sample` as an absolute `--path`: the root of the checkout the executing session
runs in, the home directory, the system temporary directory, the directory holding the status file, your own scratch
directory, and any worktree or build directory you later create on another filesystem (restart the sampler with it
added). The interval is 60 seconds. Keep the default alert levels: a filesystem under 5 GiB free (or under a quarter of
its size, when smaller than 20 GiB), or under 10% free while also under 20 GiB; memory, cgroup limit included, under 10%
available while also under 4 GiB. It reports a shortage once, again each time it loses another quarter, and once on
recovery.

**Verification, in every session before the real monitors start.** Use new throwaway status files in your scratch
directory and `--interval 5`, run the same way as the real ones. Prove three things: a sampler with `--synthetic-alert`
delivers an `ALERT`; a sampler killed through the `pid` in its status file is reported as an exit; and a sampler with
`--stall-after 2`, watched by its own observer armed first, produces `STALE` within two intervals of the sample it
missed. In Codex these callbacks arrive at turn ends. Stop the throwaway runs afterwards.

**Delivery in Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool and
`watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
Every line either prints is a notification, and a quiet sample prints nothing. The observer reports `STALE` once the
status file is two intervals old. Whenever either is re-armed or restarted, stop the other and arm both again, observer
first, then run `check`. An expiry notice is routine. A monitor exit is a monitoring failure.

**Delivery in Codex.** Load the `skillette` skill and follow its `skillette-codex-wake-on-exit` entry. Arm the observer
first (`watchdog observe --status <file> --exit-on-event`), then the sampler with the same arguments as in Claude Code,
as two separate runs. Then run `check` and keep working. The observer relays only events recorded after it started, and
exits with status 10, printing the event, on the first one or when a heartbeat goes stale. On that callback, acknowledge
it and arm a fresh observer. After a `STALE`, also stop the hung sampler with `wake-on-exit stop`, act on any alert in
that run's `stdout.log`, and arm a new sampler. Then run `check` and act. The sampler never exits on purpose, so its own
wake-up means it died. Stop your runs only through their handles. A `codex exec` session gets no wake-ups and uses the
fallback.

**Fallback.** When the harness has neither mechanism, or the mechanism fails verification, say so in the log, run the
sampler as a plain background process, and rely on `check` before launches and at boundaries. Do not poll the status
file on a timer, do not lengthen the interval, and do not count a process-exit notification as delivering alerts from a
sampler that still runs. Without `deno` there is no watchdog at all: launches pause until it is available.

**Acting on it.**

- A shortage (`ALERT`, `WORSE`, or `check` reporting a resource short) is an instruction to act. Stop launching
  delegates, remove finished worktrees and build caches this run owns, wait for or stop the run's own delegate most
  likely responsible, and resume launches only once `check` passes. When nothing the run owns frees enough, log the
  shortage as a blocker and keep launches paused. A disk alert that cannot be cleared ends the claim as
  `plans/.agents/executing.md`, "Executing one plan", describes after step 12. Never touch another agent's processes or
  directories.
- A monitoring failure (`STALE`, `ERROR`, a monitor exit, or `check` failing on heartbeat age or an unreadable source)
  pauses new launches until monitoring works and `check` passes. Restart a dead or hung sampler, after stopping a hung
  one (its Monitor, its wake-on-exit run, or the `pid` in the status file) so that two never write one status file. A
  sampler that dies again before writing a sample, or a source still unreadable after a restart, is logged as a blocker
  and not retried before the next natural boundary.
- `RECOVERED` and `FRESH` need only a `check`.
- Run `watchdog check --status <file>` before every new workload launch, batched with other observations, and at natural
  boundaries (a delegate returning, a PR finished, a handoff).

**Lifecycle.** Log the monitor handles, the status and watched paths and the delivery mechanism, and carry the running
state in every handoff note. If the status file's heartbeat is still fresh when a session starts, an earlier session's
monitors still run: stop them through the logged handles where that works, otherwise kill the `pid` the status file
names, before starting your own. Ignore callbacks from runs this session did not arm. A resumed session runs `check`
before its first launch, because the sampler does not repeat a delivered alert. Stop the monitors when the plan closes
(`plans/.agents/executing.md`, "Executing one plan", step 12).

## Requirement sources

The first two groups are what the maintainer asked for and decided. The third binds every change in this repository. The
fourth is the planner's, and may change within "Scope reassessment" and "Decisions, blocks and unattended work".

### Requested: the covered `TODO.md` entries, verbatim

All five are in the `## Plan follow-ups` bucket. The `pf-` names are only this file's labels.

#### `pf-107`

- **End post-resize activity suppression immediately on user keyboard or paste input.** Record terminal resizes when
  `terminal.resize()` runs (on attach and resize) and clear the post-resize activity ignore window immediately whenever
  real keyboard or paste input is sent to the session (ignoring clicks, mouse movements, and focus events), so a command
  typed right after opening or resizing an idle shell or screen-watched agent counts right away even if input arrives
  before the next screen check. Keep the passive two-check settle window unchanged for resize-only redraws, and drop the
  workaround typing loop from `scripts/gui-e2e-smoke.py`. From plan `status-follows-the-agent`.

#### `pf-108`

- **Preserve age and read state and suppress turn-finished sounds when restarting ended sessions.** Fix both Antigravity
  (Farhelm) and terminal sessions together so restarting an ended session and reloading its old conversation preserves
  its previous activity age and read state and does not play a spurious turn-finished chime, while a prompt supplied at
  launch, typed right away, or genuine new work and questions still count immediately
  (`review_feedback_queue/restart-startup-marks-session-unread.md`). From plan `status-follows-the-agent`.

#### `pf-109`

- **Keep the last recorded work timestamp when an Antigravity (Farhelm) agent dies while its host service is away.**
  When an Antigravity (Farhelm) agent dies mid-turn while its host's Farhelm service is away, stop dating its activity
  to "just now" when the service returns; keep the timestamp of its last recorded work while continuing to show the exit
  status and any explanation (unlike finished-while-away work, ended rows never show an unread dot). From plan
  `status-follows-the-agent`.

#### `pf-110`

- **Replace "agent host" wording in Antigravity (Farhelm) refusals and warnings.** Across **Stop**, **Restart**,
  **Replace**, **Delete**, bulk **Restart**, and neighboring user-visible Antigravity messages
  (`review_feedback_queue/agent-host-wording-blames-machine.md`), replace "agent host" with wording about the session's
  agent process or Farhelm not being able to tell whether the agent is running, so users are not sent to check their
  machine connection. Keep clear statements of what did not happen, when to retry, and any specific recovery advice.
  From plan `status-follows-the-agent`.

#### `pf-111`

- **Update an Antigravity (Farhelm) session's activity time when a newly sent prompt starts a turn.** Date an
  immediately dispatched Antigravity (Farhelm) turn as soon as the prompt starts the turn (not when merely queued behind
  an active turn) so a newly running session does not sit at the top of the list showing an old age for up to a minute.
  Coordinate with `review_feedback_queue/quick-answer-never-marked-unread.md` (fixing it first or in the same change) so
  answers finishing within a minute of that turn-start timestamp do not miss their unread dot. From plan
  `status-follows-the-agent`.

The entries bring in three review-feedback queue items. Each is fully fixed here:

1. `review_feedback_queue/restart-startup-marks-session-unread.md`: PR 2 (`pf-108`).
2. `review_feedback_queue/quick-answer-never-marked-unread.md`: PR 3 (with `pf-111`).
3. `review_feedback_queue/agent-host-wording-blames-machine.md`: PR 4 (`pf-110`).

`review_feedback_queue/terminal-host-start-error-unreadable.md` covers the start error shared by terminal and
Antigravity (Farhelm) sessions, which says "the terminal host did not start" for both. PR 4 changes only the "agent
host" text around that error. The shared error keeps its words, and the item stays open.

### Maintainer decisions

The maintainer accepted every default the planner proposed, as proposed. Do not silently reverse one.

- A restarting session keeps showing Running; a small extra field carries the "still settling" state.
- The silence covers every Restart, not only Restart of ended sessions.
- The helm keeps the flag across a provisional unknown status in all three of its merge paths, and clears it when it
  records a Stop.
- The sound rules reuse their existing "other" status.
- `R-G369D` is retired, because its accepted gap disappears.
- The first activity after a Restart shows at once instead of waiting for the once-a-minute update.
- Refusals keep a path or process ID only where the user has to act on it; the rest go to logs.
- The shared "the terminal host did not start" error keeps its words; its own review-feedback item stays open.
- Rare leftovers right after a Restart, and a one-time unread dot after the update, are accepted ("Accepted limits" in
  section 2 of the implementation outline).
- The stop report used for maintenance keeps its current wording.
- This plan runs after `keep-typed-messages.md`, and fixes and removes all three queue items.
- An agent that Farhelm reads only by screen changes (Grok, Pi, Goose, OMP, custom agents, shells) and that resumes work
  by itself right after a Restart gets no new age, unread dot or sound for that work until the session first goes idle
  or the user types, because it cannot be told from startup.

Also settled:

- No-workhorse mode, and Opus at high effort as the review gate.
- The spec edits that follow from this plan are authorized. That covers everything under "Must change". It does not
  cover an unlisted rule change that needs the maintainer.
- No release note. Changelog fragments are still written.
- No GUI mockup: nothing here adds or redesigns a visible layout or component.

### Binding repository constraints

- the rules under `## Spec compliance`, "Must honor";
- `AGENTS.md`: "Unattended runs", "The live install is off-limits", "Sharing the machine with other agents", "Agent
  scratch space", "Conventional Commits", "Changelog fragments", "Frozen material", "Code rules", "TODO.md and
  FLAKES.md", "Tests and validation", and "Claude Code shell commands" when that is the harness;
- `plans/AGENTS.md`, and `plans/.agents/executing.md`, "Executing one plan";
- `review_feedback_queue/AGENTS.md`, "Lifecycle";
- `website/AGENTS.md`, "Regular changes do not edit docs pages".

### Planner's implementation choices

These serve the requirements above and are not requirements themselves: the PR order; `PendingResize`; the additive
`restart_settling` field's shape and masking; letting recognized work end a restart's settling; one helper for keeping
the flag across a provisional Unknown; grouping `pf-109`, `pf-111` and the quick-answer fix; the publishes while Idle or
Waiting and after settling, and the "run did not end" check, in PR 3.

## Implementation outline

The work extends the activity sampling, status and session-cache code that exists. It adds no subsystem, no database
column, no protocol bump, no journal or checkpoint format change and no migration. It reuses:

- the supervisor's decoding of `GridInput` in `HostAttach::send_input`, rather than parsing input frames again;
- `ActivitySample` and its resize baseline, for the resize fix and a terminal's restart state;
- the `restart` flag in the stored `LaunchPlan`, for a direct agent's restart state;
- the additive-boolean pattern of `screen_yolo` and `workspace_trust_prompt` on `SessionInfo`;
- `Status::Other` in the sound rules, whose behavior already fits;
- the existing held activity, its flush and its hints, for quick answers;
- one helper in place of three separate "keep the status over a provisional Unknown" paths in the helm.

Size, roughly: 500 to 750 lines outside tests and spec text. That is a guess and not a target. PR 2 (a session field
that crosses supervisor, helm and app) and PR 3 (timing rules) carry the risk.

What the code did at planning time. Check it again after `keep-typed-messages.md`:

- `pf-107`: `handle_attach` (`service/handlers.rs:2164`) and `handle_resize` (`:2367`) call `terminal.resize(...)`
  without telling `ActivitySample`. `HostAttach::send_input` (`service/grid_stream.rs:1120`) returns only whether a line
  was submitted, and nothing clears `ActivitySample::resize_baselines` on input. `test_46_...` in
  `scripts/gui-e2e-smoke.py` (`:1180-1199`) still has the typing loop.
- `pf-108`: `relaunched_entry_with` (`service/core.rs:3808`) starts a run whose startup redraws count as work.
  `Doing::works` (`direct_agent/runtime.rs:2637`) counts `starting` unconditionally, so the handshake and `session/load`
  replay date activity. `sounds/rules.rs` rings on every Running to Idle edge.
- `pf-109`: `Core::end_driver` (`direct_agent/runtime.rs:1609-1613`) dates a turn cut short in the journal to the time
  it is read. `line_dates_activity` (`:2656`) does the same for a replayed protocol break.
- `pf-110`: "agent host" remains in user-visible text in the files listed under PR 4.
- `pf-111`: `Core::on_input` (`:1718-1720`) dates nothing. `activity_to_hold` (`service/ticker.rs:1907`) drops activity
  inside the one-minute quantum, so going idle has nothing to publish.

Paths below that start with `service/`, `direct_agent/` or `hosts/` are under `crates/farhelm-supervisor/src/`.

### 1. Input ends the post-resize window (`pf-107`)

- **Classify input where it is already decoded.** `HostAttach::send_input` and `collect_paste` already match the
  `GridInput` variants and drop empty bytes and unfinished pastes. Replace the returned `bool` with
  `InputEffect { submits_line, user_input }`. `user_input` is true only for `Key` or `Text` that queued non-empty bytes
  and for a completed non-empty `Paste`. It is false for `Mouse`, `Focus`, empty bytes and unfinished paste chunks.
  `submits_line` keeps today's meaning exactly.
- **Do not share the helm's `attention.rs::counts_as_attention`.** It counts mouse input on purpose, which `pf-107`
  excludes, and it parses frames the supervisor has already decoded.
- **One field for a pending resize.** `HostTerminal::resize` only sends on a watch channel, and `HostTerminal::size`
  reads what the emulator has applied, so `size()` can lag. `ActivitySample` gets
  `pending_resize: Option<PendingResize>` with `enum PendingResize { Armed(Size), Cleared(Size) }`:
  - `note_resize(target)`, after a successful `terminal.resize(target)` for `TerminalId::Agent` in `handle_attach` and
    `handle_resize`: if `self.size == Some(target)`, drop any pending value, so a stale target from an A, B, A sequence
    cannot linger. Otherwise set `Armed(target)`, and when `self.size` is known also set
    `resize_baselines = RESIZE_BASELINE_SAMPLES`. The pending value is recorded **even when `self.size` is `None`**: a
    reloaded idle session can be attached, resized and typed into before its first sample.
  - `note_user_input()`: set `resize_baselines = 0` and turn `Armed(s)` into `Cleared(s)`. PRs 2 and 3 extend it.
  - `note_size(observed)`: a change from a known size arms the window unless the pending value is exactly
    `Cleared(observed)`. The pending value goes once its target is observed. An observed size other than the target arms
    the window as today and leaves the pending value for its own target. A first reading is not a change.
  - The existing detection in `note_size` stays for resizes that do not come through the handlers.
- **Call `note_user_input` only after a successful send,** and only for `TerminalId::Agent`. Shell tabs have no
  `ActivitySample`.
- `entry.run.activity` is a leaf `std::sync::Mutex`: brief field updates only, no `.await`, I/O or screen read
  (`R-Q4M6Z`, `R-4MQ7F`).

### 2. Restart keeps age and read state, and stays silent (`pf-108`)

- **One additive session field.** `SessionInfo` gains
  `#[serde(default, skip_serializing_if = "std::ops::Not::not")] pub restart_settling: bool`, following `screen_yolo`
  and `workspace_trust_prompt`. Status stays Running during startup (`R-GPJJR`, `R-N0Z5E`), which Restart confirmation,
  sandbox idle suspension, dictation and the "Starting…" cue depend on. Ignoring the field only brings back today's
  chime, so there is no protocol bump.
- **Terminal sessions.** `ActivitySample` gains the flag, false by default. Only the actual terminal Restart
  (`service/core.rs`, around `:14940`) sets it, on the published entry, beside the existing `hooked` store. No new
  constructor. `relaunched_entry_with` must **not** set it: direct-agent restarts use that function too, their cell is
  never screen-sampled, and the flag would never clear. Failed-restart recovery (around `:14692`) does not set it.
  - While set, change-counting Working samples do not date activity.
  - It clears on `note_user_input()`, a Waiting reading, a Working reading recognized from screen content, or the first
    Idle reading. Waiting and recognized Working date activity as usual.
  - Rename shares it with the run's sample. A supervisor reload starts it false.
- **Antigravity (Farhelm) sessions.** `LaunchPlan` already stores `restart` in the checkpoint, so the format does not
  change. A restarted run does not count `starting` as work in `Core::doing`, so handshake and `session/load` lines date
  nothing. A turn or a question dates activity at once. A prompt sent during startup waits in the queue (`R-ACCKR`) and
  dates nothing until its turn opens. `CoreStatus` derives the flag: a restarted run, still starting, with no open turn
  and no waiting question. `listed_status` includes it so clearing it hints.
- **No launch-prompt condition.** Restart never carries a launch prompt (`R-P62NG`, `R-WEHG3`; the direct Restart passes
  `initial_prompt: None` beside `restart: true`), so "a prompt supplied at launch" always belongs to a create, which
  never sets the flag. Neither the code nor the rules need the extra condition.
- **Never beside another status.** `DirectStatus::restart_settling()` also requires `session_status() == Running`.
  `entry_info_with_direct` applies `info.restart_settling &= info.status == SessionStatus::Running` after the final
  status, beside the trust-prompt masks. A run that exits or fails during startup therefore never carries it, and the
  Restart reply (`Unknown`) sends false. The helm edits its recorded row itself when it records a Stop
  (`do_stop_session` in `crates/farhelm-helm/src/sessions.rs`, since Stop's reply has no `SessionInfo`), so it clears
  the flag where it turns a live status into Exited (`R-86HKJ`).
- **Hints.** `sample_terminals` includes a change of the flag in both the hint condition and `hints`, so activity dated
  by the same sample is published at once. `service/connection.rs` hints only when input cleared the flag while
  `live_status(entry)` is Running. Activity dated after the flag cleared is PR 3's ("After a restart settles" in section
  3).
- **One retention helper in the helm.** Three places keep a cached status over a provisional Unknown:
  `session_cache.rs::merge_cached_session` (replies), `store.rs::replace_host_sessions` (stored host lists) and
  `store.rs::CachedRow::retain_status` through `manager.rs::retain_unknown_list_status` (in-memory host lists). All
  three go through one helper in `session_cache.rs`, for example
  `retain_provisional_status(previous: &SessionInfo, incoming: &mut SessionInfo)`, which keeps the status and the flag
  together. A definite status or an authoritative Unknown replaces both. `CachedRow::retain_status` takes the previous
  `SessionInfo` instead of only its status.
- **Reuse `Status::Other` in the sound rules.** Only edges into Waiting and from Running to Idle ring, so a settling
  session behaves exactly like `Other`. `sounds/owner.rs` maps Running with the flag to `Status::Other`, **after** the
  `row.effectively_waiting()` check, so a blocked session still reads as waiting (`R-12H9H`). `sounds/rules.rs` changes
  only the doc comment of `Other`.
- **Live and ended sessions alike.** The flag applies to every Restart. Telling ended ones apart would need the prior
  status carried into both launch paths, and a restarted idle session has the same false chime.
- **Accepted limits.** The first four are recorded as accepted gaps in `R-5SAXR` (sound) and `R-4WQD3` (age). The last
  one happens once, so it goes into the changelog fragment and not into a rule.
  - A supervisor restart while a terminal is settling resets the flag. The first Unknown keeps the cached value, but a
    later Running listing before the first idle reading would clear it and could ring once, and the rest of that startup
    dates activity.
  - If the app never receives a listing with the flag set, its Running to Idle edge can still ring. That takes a session
    restarted while it was running that settled between two refreshes, or a host on an older Farhelm.
  - A terminal agent that stays still for three samples during its startup reads idle and has settled. What it draws
    after that counts as work, and its next idle can ring.
  - Work that an agent read only by change counting (Grok, Pi, Goose, OMP, custom agents, shells) starts by itself
    before its first idle reading cannot be told from startup. It gets no activity time, unread dot or sound.
  - After the update, an idle Antigravity (Farhelm) session whose last answer ended within a minute of its recorded
    activity can turn unread once, also when the user watched that answer: the older supervisor kept the later time in
    its checkpoint but never published it. Suppressing that would also hide answers the user never saw.

### 3. Away deaths, turn starts and quick answers (`pf-109`, `pf-111`)

- **Away exit:** remove the `from_journal && turn.is_some()` timestamp bump from `Core::end_driver`.
- **Away protocol break:** in `line_dates_activity` / `date_activity`, a replayed turn change dates activity only when
  the run did not end. This is needed separately: `date_activity` runs after `apply` has already ended the driver and
  cleared the turn. A normal turn end or a queued prompt going out during replay still counts when read.
- **Turn start:** in `Core::on_input`, compare the open turn before and after `driver.on_input` and `apply`. If a turn
  is open and differs, set `last_activity_ms` to the later of its value and now. A queued prompt leaves the turn
  unchanged and dates nothing. A mid-turn prompt that splits the turn dates it.
- **Quick answers:** move the quantum from holding to flushing. No new field.
  1. `activity_to_hold` holds any `at > published.max(held)` and loses its `quantum` parameter.
  2. `flush_held_activity` checks `advanced_activity_stamp(published, held, quantum)` per session and leaves a smaller
     advance held instead of clearing it.
  3. `publish_held_activity` publishes any `held > published` on a hinting sample or session end, whatever the quantum.
  4. `direct_agents_pass` also publishes when the runtime reads Idle or Waiting. A turn that starts and ends between two
     ticks, or a further question while the agent already reads Waiting (the first still open, or answered since the
     last tick), never shows a status change, and its held time would otherwise stay unpublished. Lines written while a
     question waits date nothing, so this adds no repeated writes.
- **After a restart settles.** A session that goes from startup straight into work reads Running before and after, so
  neither pass sees a status change and the row would keep its age from before the Restart for up to a minute or two:
  - _Terminal:_ when `note_user_input()` clears the settling flag, it also sets a one-shot `publish_next_activity: bool`
    on `ActivitySample`. The first sample that then dates activity publishes it at once and clears the mark. Comparing
    the flag between samples is not enough, because the first sample after the input can come before any output. The
    other ways of clearing the flag need no mark: the same sample publishes, or the next work is a work start.
  - _Direct agent:_ the pass keeps the flag value it last saw beside `direct_state` (`direct_settling: bool`) and
    publishes when the flag has cleared since. The turn that clears it is dated in the same status snapshot.
- Ongoing work is still published at most once a minute per session in one shared flush (`R-N51NF`).
- **Existing tests:** those that rely on nothing being held inside the minute, or on a value never advancing there, get
  new expectations. In `direct_agent/checkpoint/tests.rs`, adjust `date_activity_by_work` only. Never regenerate frozen
  `.blob` files (`R-AE47K`).

### 4. Agent-process wording (`pf-110`)

- **Vocabulary:** say "agent process", or that Farhelm cannot tell whether the agent is running. "Host" means only the
  machine (`R-S2AWK`).
- **Keep in every message:** what did not happen, when to retry, and the specific recovery advice (`R-0GZCQ`).
- **What the user has to act on stays in the message;** everything else moves to `tracing` logs (`R-YNDD0`). Keep:
  - the path of a socket folder that is unsafe or cannot be checked, with what is wrong with it or the error (`R-BQ832`,
    `R-1P2ZG`);
  - the path of an agent launch record that cannot be read or decoded (`R-1P2ZG`, `R-0GZCQ`);
  - the process ID when a process could not be read or ended (`R-1P2ZG`), for example `starter_unconfirmed` and the
    unpinned child;
  - the error that a socket path is too long, which must name that limit (`R-6HYTC`). It arrives inside the start
    error's `{error:#}` chain, so do not drop the chain.

  Where retrying, updating Farhelm or Delete is the way out, say that. All other socket paths, launch-record paths and
  process IDs go to the logs.
- **Keep the distinction in `restart_direct_session`:** "an earlier agent process" when an old runtime exists, "an agent
  process" when none does, because the latter may be the current launch's own (`R-RZ3CE`, `R-BQ832`).
- **Shared nouns in `hosts/`:** `SocketDir::Agents.what()` (`hosts/dir.rs:53`) and `Flavor::what()`
  (`hosts/spawn.rs:157`, `:501`) put "agent host" into errors that are formatted into these refusals. Change the text
  that reaches users. `what()` also labels the lines of the stop report (`hosts/stop.rs:242`, `:440`), which is
  maintenance output with its own tests and is relayed by the helm's provisioning code. Leave that report's wording
  unchanged, for example by giving the errors a separate noun.
- **Leave alone:** provisioning text, terminal-host wording (the shared `SpawnError` text included), "Update Farhelm on
  this host" in `stopped_direct_refusal` (host means the machine there), logs, comments, and the specs other than
  `R-BQ832`.

## PR stack

A linear stack of 4 draft PRs. Each PR carries the spec edits that its own change makes necessary, so every commit's
specs are true. The edits are under `## Spec compliance`, "Must change".

**Changelog fragments.** PRs 1 and 3 amend behavior whose fragments, `resize-is-not-work.md` and
`direct-agent-activity.md`, are still in `releasing/changelog.d/`. If they are still there at execution, edit them
instead of adding new ones. The first one's curation note about unnoticed short work and the second one's description of
agents ending while the service was down both need checking against the new behavior. If one has been released, add a
new fragment. PRs 2 and 4 add their own (`kind: fixed`). PR 3's fragment also gets this curation context: "After
updating, an Antigravity (Farhelm) session whose last answer was quick can turn unread once, even if you had already
read it."

### PR 1: `plan/session-activity-and-status-follow-ups/01-resize-input-clears-suppression`

`fix(supervisor): clear post-resize activity suppression on input` (`pf-107`)

- `service/grid_stream.rs`: `InputEffect`.
- `service/ticker.rs`: `PendingResize`, `note_resize`, `note_user_input`, and the `note_size` change.
- `service/handlers.rs`: call `note_resize` after a successful resize in both handlers.
- `service/connection.rs`: call `note_user_input` after a successful send with `user_input`.
- `scripts/gui-e2e-smoke.py`: in `test_46_...`, type one line once, wait for its echo, then for the order to change. The
  comment above the loop and the docstring's "lines typed" become false with the loop, so they go in the same edit.
- Manifests: add `R-H041Z` and `R-T1YQK` to `implements_rules` in `grid/CONTRACT.md` and `service/CONTRACT.md` under
  `crates/farhelm-supervisor/src/`.
- Tests (`service/ticker.rs`, `service/grid_stream/tests.rs`):
  - input after a resize and before the next sample counts, also while `size()` still reports the old size;
  - **attach before the first sample:** reloaded sample, `note_resize`, input, a sample at the old size, then a sample
    at the new size with output, which counts;
  - an A, B, A resize leaves no stale pending target, and an unrelated size still arms the window;
  - a completed paste clears the window, while mouse, focus, empty bytes and an unfinished paste do not;
  - a resize-only redraw is still ignored for two samples, and a resize after input arms the window again.
- Specs: `R-H041Z`, `R-T1YQK`, `R-R1Z4Y` (resize clause).

### PR 2: `plan/session-activity-and-status-follow-ups/02-preserve-activity-and-silence-restart-chime`

`fix: preserve activity age and silence the restart chime` (`pf-108`)

- `crates/farhelm-proto/src/lib.rs`: the field and every struct literal.
- `service/ticker.rs`, `service/core.rs`, `service/status.rs`, `service/connection.rs`: terminal settling, the Running
  mask, and hints.
- `direct_agent/runtime.rs`, `service/core/direct_agents.rs`: startup dating, the derived flag, `listed_status`.
- `crates/farhelm-helm/src/session_cache.rs`, `store.rs`, `manager.rs`: the shared retention helper.
- `crates/farhelm-helm/src/sessions.rs`: where Stop turns a recorded live status into Exited, clear `restart_settling`
  too.
- `crates/gui/farhelm-gui/src/sounds/owner.rs`; doc comment in `sounds/rules.rs`.
- Manifests: add `R-4WQD3` and `R-5SAXR` to `implements_rules` in the supervisor's `grid/CONTRACT.md` and
  `service/CONTRACT.md`, and `R-5SAXR` in `service/core/CONTRACT.md` (which becomes `["R-FNKWQ","R-5SAXR"]`) and
  `crates/farhelm-proto/CONTRACT.md`.
- Tests:
  - wire: omitted when false, round trip when true, absent decodes as false;
  - terminal: startup redraws keep the saved time; input, a question and recognized work count at once; the first idle
    reading clears the flag; failed-restart recovery and reload never set it;
  - direct agent: handshake and replay keep the time; a create's launch prompt, a queued prompt going out and a question
    count; a prompt queued during a restart's startup leaves the flag set until its turn opens; no direct-agent restart
    leaves a stuck flag;
  - the flag is false for every status other than Running, for both kinds of session;
  - clearing it while Running hints, and a sample that clears it by recognized work also publishes the activity;
  - helm: all three paths keep it over a provisional Unknown and drop it for a definite status or an authoritative
    Unknown; Stop of a settling session records Exited with the flag false (in
    `sessions_tests.rs::a_stop_records_only_what_its_reply_proves`);
  - `sounds/owner/tests.rs`: settling to Idle is silent, settling to Running to Idle rings, settling to Waiting rings,
    and blocked plus settling reads as Waiting.
- Specs: `R-4WQD3`, `R-5SAXR`, `R-R1Z4Y` (restart clauses), `R-PR742`, `R-DGZFS`, and two new rules.
- Remove `review_feedback_queue/restart-startup-marks-session-unread.md` and its index entry.

### PR 3: `plan/session-activity-and-status-follow-ups/03-keep-away-death-timestamp-and-date-turn-start`

`fix(supervisor): keep away-death time and date dispatched turns` (`pf-109`, `pf-111`)

- `service/ticker.rs`: hold, flush and publish as in section 3, including the two after-settling publishes.
- `direct_agent/runtime.rs`: `on_input`, `end_driver`, `line_dates_activity` / `date_activity`.
- `direct_agent/checkpoint/tests.rs`: expectations only, if a fixture's time shifts.
- `crates/farhelm-proto/src/lib.rs`, the comment on `SessionInfo::last_activity_at`: replace the direct-agent and
  quantum sentences, and keep the rest:

  > For a directly integrated agent they are turn starts and lines of its protocol, whose time is not known exactly when
  > the supervisor was away while the agent wrote them (the accepted gaps there). While a session keeps working, newer
  > values are also published only about once a minute (R-RRR6Z), so consumers must read it as "activity around this
  > time", never as a precise instant.

- Comments that become false with this PR change in the same edit: on `Core::end_driver`, `line_dates_activity`,
  `direct_agents_pass`, `hold_activity`, `activity_to_hold`, `publish_activity` (and its warning),
  `flush_held_activity`, `ACTIVITY_STAMP_QUANTUM`, and the docstring near `direct_agent/runtime/tests.rs:3699`.
- Tests:
  - work inside the minute is held and published on going idle, for terminal and direct sessions;
  - a question asked inside the minute publishes its own time;
  - a direct turn that starts and ends between two ticks is published;
  - a direct agent's further question publishes its own time, both when it arrives inside the minute while the first
    still waits and when the first was answered between two ticks;
  - a prompt queued during a restarted direct agent's startup publishes its turn's start on the next pass, although the
    session stays Running;
  - input typed during a restarted terminal's startup publishes the first working sample after it, also when an
    unchanged sample comes in between;
  - ongoing work is still flushed once per quantum, and a smaller held advance survives the flush;
  - an away exit and an away protocol break keep the saved time, while a turn that ended while away (finished, cancelled
    or failed) with the run going on still counts when read;
  - a prompt that starts or splits a turn dates it, and one queued behind a turn, question or startup does not.
- Keep the names of tests that rules cite in `enforced_by` (for example `only_what_the_agent_does_dates_its_activity`,
  cited by `R-5T2HF` and `R-4WQD3`), or update the citation in the same PR. Add the further-question test to `R-88N50`'s
  `enforced_by`.
- Specs: `R-4WQD3` (away-death clause), `R-R1Z4Y` (turn start, away death, publishing), `R-RRR6Z`, `R-G369D` retired,
  `R-2Y4WV`, `R-3YG7J`, `R-N51NF`, `R-DNNJY`.
- Remove `review_feedback_queue/quick-answer-never-marked-unread.md` and its index entry.

### PR 4: `plan/session-activity-and-status-follow-ups/04-replace-agent-host-wording`

`fix(supervisor): stop calling the agent process a host` (`pf-110`)

- Audit every user-visible message of these sessions again after `keep-typed-messages.md`. Known places:
  - `direct_agent/runtime.rs`: lost-input and lost-connection warnings, `refused_input`, `DirectAgentHandle::input`,
    `unserved_link`, and every reason carried by `Ended::Unusable`, `Ended::Lost` or `Ended::Refused`, since refusals
    and attach errors quote it in parentheses. Several say "the host" rather than "agent host", so a search for the old
    phrase misses them: `tag_refusal`, `NO_CHECKPOINT`, the unpinned-child reason (which keeps its process ID), and the
    checkpoint reasons.
  - `service/core/direct_agents.rs`: `LaunchedHost::description` for a direct agent (`:1577`); `stopped_direct_refusal`,
    including "Farhelm leaves that host running"; `retrying_host_refusal_for`; `restart_direct_session`; and the error
    contexts that reach users through `{error:#}` (`:141-515`, `:1833-2242`, `:2505-2654`, `:2833-2883`, `:3057`,
    `:3200-3392`, `:3851-3871`, `:3979`, `:4185`, `:4294`).
  - `service/handlers.rs:1001`, `service/teardown.rs:489`, `service/core.rs:15905` and `:15914`.
  - `service/session_hosts.rs:562`, `:658`, `:667`, `:681`, `:992`, `:1117`, `:1388`.
  - `hosts/dir.rs` and `hosts/spawn.rs`, through their shared nouns.
- Update tests that pin old wording, including `service/core/tests/direct_agents.rs` (`:1446`, `:2776`),
  `service/core/tests/failed_creates.rs:1224`, `direct_agent/runtime/tests.rs`, `service/direct_stream.rs` and the
  `hosts/dir.rs` test. The stop report's tests must pass unchanged. In the existing wording tests, also assert that a
  damaged launch record's refusal still names the file and that each `tag_refusal` reason no longer says "the host".
- Specs: `R-BQ832`.
- Remove `review_feedback_queue/agent-host-wording-blames-machine.md` and its index entry, and `pf-107` to `pf-111` from
  `TODO.md`.

## PR discipline

- Use the `jjstack` skill for one linear stack, one commit, bookmark and PR per reviewable change. Bookmarks are
  `plan/session-activity-and-status-follow-ups/<nn>-<short-name>`, as named above.
- The stack's base is `main@origin` as `plans/.agents/executing.md`, "Executing one plan", step 6, sets it up, or this
  plan's own open PRs on a resume. It is never another plan's PRs. Once that base is set, stay on it: do not rebase onto
  `main@origin` between PRs, because `main` moved, or before delivery. The landing monitor does that rebase. If `main`
  moves in a way that matters, put it in the report.
- PRs are created and stay as drafts. Never mark one ready and never merge one.
- Restructure instead of correcting on top. Code added in one PR and deleted by a later one means the stack should have
  been shaped differently. This covers all of the plan's own open PRs, including those an earlier run built.
- Before every push of a plan bookmark, do what step 9 of "Executing one plan" says: check the claim, then push the
  records, then the bookmark.
- Never edit `plans/`. The plan's state moves only through the queue script.
- Never edit `website/src/content/docs/` or `scripts/docs-shots/`. This plan does not change the custom-agent contract,
  so the exception for `custom-agent-contract.md` does not apply. A gotcha that a docs writer would miss from the diff
  and `CONTRACT/` may get a short factual note in `website/docs-notes.d/`.
- Commit messages, PR titles and changelog fragments follow `AGENTS.md`, "Conventional Commits" and "Changelog
  fragments", as they stand when you run. The titles given above are proposals within those rules.
- Choose, run and report checks per `AGENTS.md`, "Tests and validation", and the files it names. Test changes also
  follow `.agents/test-authoring.md`.
- Fold small, obvious fixes into the owning PR (`plans/AGENTS.md`, "Trivial fixes go in the work, not the report").

### TODO and review-queue cleanup

- The last code PR (PR 4) removes all five covered entries from `TODO.md`: `pf-107`, `pf-108`, `pf-109`, `pf-110` and
  `pf-111`, each with its `Plan:` assignment. No remainder is kept.
- The PR that fixes a queue item removes its file and its `review_feedback_queue/INDEX.md` line in the same commit: PR 2
  `restart-startup-marks-session-unread.md`, PR 3 `quick-answer-never-marked-unread.md`, PR 4
  `agent-host-wording-blames-machine.md`. If a PR turns out to fix an item only in part, narrow the file to what
  remains.
- If one of them has been triaged by then, move its `TRIAGE_OUTCOMES.md` entry to the archive in that same change, as
  `review_feedback_queue/AGENTS.md`, "Lifecycle", says. A recorded decision that contradicts this plan is a block.
- `review_feedback_queue/terminal-host-start-error-unreadable.md` stays open and unchanged.

## Review gate

Before finishing any PR, have its changes reviewed by **one fresh-context agent on `opus` at `high` effort**. The
maintainer demands that model and effort, so it is not yours to route or replace. Launch it as a native sub-agent, or
through the `scode-harness-shellout` skill when your harness cannot reach the model natively. It is one reviewer, not a
swarm, and it starts with none of your conversation. If it could not be launched or did not finish, the gate has not
passed.

The prompt carries this charter in full:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

It also names, because the reviewer has no other context: the root of the checkout the executing session runs in (filled
in at run time), the commit range or bookmark to review, the findings file in your scratch directory, and this goal file
as the source of the acceptance criteria. When tests or fixtures changed, include the full text of
`.agents/test-authoring.md` verbatim.

Address what it finds before moving on. Finish this gate before starting a PR's spec-compliance review, so that code
fixes do not invalidate that review (`plans/.agents/executing.md`, "Executing one plan", step 8).

## Scope reassessment

Before implementing a substantial departure from the outline, get a fresh-context review of it at your own model and
effort. A new parser, installation registry, recovery protocol or compatibility layer can signal such a departure. So
can a new mechanism that does the job of an existing one, or a generalization the outline did not plan. These are
examples, not a blacklist. Repeated corrective reviews of the same component also call for reassessing whether it is
needed, before another repair round. Reuse a review or checkpoint that can answer the question rather than scheduling
periodic ones, and do not review every helper.

Supply the requirement sources above, the maintainer's decisions, the outline, the current diff and the proposed
departure: what changed, why it is necessary, and which simpler alternative was ruled out. Name a private findings file
in your scratch directory. Give it this charter in full:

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

A close reuse-versus-duplication call that planning did not foresee is yours to decide after the reassessment when every
option stays within the agreed scope. Log it as DECISION. A reviewer cannot authorize weaker behavior or more scope.

## Decisions, blocks and unattended work

Nobody watches this run. Never ask the maintainer anything in conversation: no question, no harness question or approval
prompt, no offer to do more, no list of optional next steps, and no turn that ends waiting for a confirmation. This
holds even when a loaded skill or the harness suggests asking. Every fork goes one of two ways:

- **You decide and log it.** Routine implementation choices within the agreed scope are yours. Take the option that best
  fits this plan, its `## Decisions` and the specs, and carry on. Log consequential choices in the working log as they
  happen, labelled DECISION, with the alternatives, above all when another choice was reasonable. Remove machinery the
  planner invented when the requested behavior and the repository's constraints hold without it.
- **It is a block.** A material scope expansion, a weakened guarantee, dropped required behavior, or a rule change that
  needs the maintainer and is not listed here is not yours to decide. A log entry or a review finding is not
  authorization. Record the concrete tradeoff, finish the independent authorized work, push what is consistent, and
  block as `plans/.agents/executing.md`, "Executing one plan", step 10, describes.

Things the maintainer should know, optional ideas and possible follow-ups go into the delivery report as statements.
They are never a reason to stop.

A `## Decisions` entry on this plan is part of the goal and wins over anything here that it contradicts. When one
reduces the scope, drop the excluded code, tests and obligations too.

## Done criterion

The goal is achieved when all four PRs exist as open drafts in one linear stack that meets the acceptance criteria,
every PR has passed its review gate, and the latest `## Decisions` entry, if any, is satisfied. Merging is not part of
it.

Delivering the report is the executor's closing step: `plans/.agents/executing.md`, "Executing one plan", steps 11 and
12, with the whole-stack spec-compliance review and then one user-facing text review over the stack. PR 4 changes in-app
wording, so that text review runs.

## Spec compliance

Every spec edit under "Must change" is a step of the PR named beside it.

- **Reviews.** The spec-compliance review runs per `plans/.agents/executing.md`, "Executing one plan", step 8 (all four
  PRs edit spec files) and step 11 (the whole stack). `.agents/spec-compliance-review.md`, "Repeating a review", decides
  what happens after its findings are fixed.
- **Unlisted rule changes.** One that needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the
  maintainer") is a block. Any other goes in as an explicit co-change.
- **Local corrections.** Verified local text and spec corrections do not restart ordinary code review, scope
  reassessment or unaffected runtime checks.
- **Checks.** Every PR that edits a spec runs `python3 -B scripts/spec-for check` before it is created or updated.

### Must honor

**Root and shared**

- `INTERNALS.md`: `R-48XTJ` (no per-harness branch in shared code), `R-Y8JWQ` (choose the clean wire shape), `R-F64VS`,
  `R-SMCM7`, `R-4DGJ9` (confirmed rules change only as far as the TODOs ask, with every citing contract reconciled),
  `R-7NVTN` (no new sweep, lock or ownership marker), `R-YNDD0` (details removed from messages go to `tracing`). The
  concern triggers are answered above.
- `CONTRACT/global.md`: `R-S2AWK` (host means machine), `R-0GZCQ` (concrete, actionable errors), `R-6HYTC` (a path that
  is too long names that limit), `R-BN9KY`.
- `SHARED/running-sessions.md`: `R-A2BX8`, `R-SNEXS`, `R-ZD671`, `R-6W088`. `crates/SHARED/agent-relay.md`: `R-6DFVM`.
- `crates/terminal-host/SPEC.md` and `CONTRACT.md` (`R-EPFWC` to `R-AY60M`), `crates/agent-host/CONTRACT.md`: untouched.

**Product parts (`CONTRACT/`)**

- `session-status-row.md`: `R-2FVZK`, `R-8V78A`, `R-S6QD9`, `R-ZYMSN`, `R-G6GBH`, `R-PB3GC`, `R-91S3P`, `R-NDD3T`,
  `R-RSKP3`, `R-ZKTPS`, `R-A2A3P`, `R-A6A1B`, `R-ECEWD`, `R-QCJP5`, `R-ZXCRA`, `R-3N5WK` (status words, seen comparison,
  blocked mark and mute unchanged).
- `session-list.md`: `R-PFCSP`, `R-8TS0Q`, `R-EW78F`, `R-9G8S1`, `R-NV3RZ`, `R-JD8ES`, `R-13BRV`, `R-M7S37`, `R-CH7N8`,
  `R-E517W` (sort order independent of age and read state; filters read the status; bulk actions behave like single
  ones).
- `sessions-restart.md`: `R-ZHVGQ`, `R-2AHS7`, `R-75ND8`, `R-3XDE5`, `R-BPTZ2`, `R-TK73X`, `R-KZ016`, `R-8Y3CF`,
  `R-N3XXK` (confirmation reads the raw Running status; conversation resume unchanged).
- `session-creation.md`: `R-P62NG`. `agent-cli-launch.md`: `R-EA1D2` (Restart never repeats the initial prompt).
- `sessions-lifecycle.md`: `R-5EYGS`, `R-RZT7J`, `R-B6ZV0`, `R-Y0HXW`, `R-XF9CS`, `R-RXD4A`, `R-V600X`, `R-6S5D7`,
  `R-19H3A`, `R-2PHC8`, `R-2YBBH`, `R-5ET5A`.
- `sessions-delete.md`: `R-K3WPG`, `R-PAD9D`, `R-W1MDY`, `R-1N89H`, `R-5ZTSZ`, `R-NGMQG`, `R-BBMQG`.
- `destructive-consent.md`: `R-MSEN9`, `R-9BG71`, `R-SBZ3E`, `R-CR7XB`.
- `notifications-alerts.md`: `R-J5VZS`, `R-KTGQA`, `R-2KP80`, `R-H5SGN`, `R-Q0QA2`, `R-5M4P1`, `R-XZV0T`, `R-EQPCR`,
  `R-5TEBF`, `R-E7RV8`, `R-3CS6X` (only the restart's turn-finished sound changes). `notifications-notices.md`:
  `R-C7QWK`.
- `agent-integration.md`: `R-9PXZ6`, `R-4MQ7F` (typing is never delayed), `R-4ANQM`, `R-GK71Z`.
- `harness-shells.md`: `R-SGY7M` (shells never read Waiting). `attachments.md`: `R-FSQB0`. `session-view.md`: `R-0BN45`
  (the attached client owns input and size).
- `harness-antigravity.md`: `R-JE2Q9`, `R-CGZ9J`, `R-7SXR6`.
- `direct-agents.md`: `R-0STE1`, `R-P2FZ3`, `R-3WY57`, `R-ATSYP`, `R-0HQSX`, `R-RRTQ6`.
- `terminal-core.md`: `R-6GBV1` (host processes are an implementation detail), `R-X38E6`, `R-XSEK7`, `R-CQ5K5`,
  `R-FA3JX`, `R-25MYT`. `host-operation-waits.md`: `R-N7GHQ`, `R-R9RPJ`, `R-1QVQG`, `R-NX4XQ`.
- `durability-and-upgrades.md`: `R-5519D`, `R-4EKRW`, `R-T1RQ1`, `R-0776A`, `R-HECB1`, `R-JS9B1`, `R-FZ8NX`, `R-7J8AC`,
  `R-W79B6`.
- `environments-sandbox-sessions.md`: `R-AM9XZ`, `R-0AT2H`. `voice-dictation.md`: `R-D30DP`. `security.md`: `R-07RYQ`,
  `R-2CQ24`.

**Protocol**

- `crates/farhelm-proto/CONTRACT.md`: `R-GHG95`, `R-BHMV9`, `R-62WE3` (additive, no bump), `R-5MTN3` (no hand-written
  mirror), `R-5T2HF`, `R-0QZ1T`, `R-8F034`, `R-399SH`, `R-M429Y`. Its `INTERNALS.md`: `R-MA1F7`.
- `crates/farhelm-proto/src/direct_agent/CONTRACT.md`: `R-MG4R6`, `R-6A50T`.

**Supervisor (`crates/farhelm-supervisor/src/`)**

- `service/status/CONTRACT.md`: `R-Q4M6Z` (no sampling on attach, resize or input), `R-XBHY2`, `R-GPJJR`, `R-BDDCN`,
  `R-CF6Z6`, `R-E37RX`, `R-MENA7`, `R-89R2Z`, `R-YV3H2`, `R-AY3K9`, `R-8XQ6X`, `R-K16QN`, `R-QRGDS` (publish the time
  observed, not the time flushed), `R-88N50` (idle, waiting and ended rows are not delayed), `R-XK4BD`, `R-CB51Q`,
  `R-VJZ1J`, `R-A8HRH`, `R-30RW7` (the existing flags keep their rules). Its `INTERNALS.md`: `R-523YG`, `R-RBBZQ`.
- `store/CONTRACT.md`: `R-BP4V9` (the flag gets no column).
- `service/CONTRACT.md`: `R-MQYER` (every listed change hints), `R-R609P`, `R-ZD6E6`, `R-B18YY`.
- `service/core/CONTRACT.md`: `R-C0AHZ`, `R-CMP9H`, `R-PHAQ3`, `R-NMG3V`, `R-JB9SF`, `R-RG0ME` (a failed Restart puts
  the old run back unchanged), `R-76E2N` (typing is never gated on status). Its `INTERNALS.md`: `R-WEHG3`.
- `service/core/host_launch/CONTRACT.md`: `R-VYRDE`, `R-RZ3CE`, `R-HHQBD`. `service/core/host_handover/CONTRACT.md`:
  `R-6EKEX`. `service/capture/CONTRACT.md`: `R-JWRWJ`.
- `service/sweep/CONTRACT.md`: `R-JGQCF`, `R-2ABHP`, `R-QNMRT`, `R-M9NRD`, `R-DMQQK`, `R-JTD92`, `R-EEMBV`, `R-FYA95`,
  `R-1P2ZG` (messages keep what the user has to deal with). `hosts/CONTRACT.md`: `R-9K9QQ`, `R-9Q4QD`, `R-0AP6W`.
- `direct_agent/CONTRACT.md`: `R-N0Z5E`, `R-AE47K` (frozen fixtures), `R-HADPJ`, `R-PS4ZX`, `R-650Q4`, `R-ZE9PQ`,
  `R-HCKBW`, `R-D4659`, `R-S4ME6`, `R-ACCKR`, `R-A6JEC`, `R-BWGME`, `R-8SQ2T`. Its `INTERNALS.md`: `R-QNCX4`, `R-05KGH`,
  `R-1PMHJ`, `R-BYFGV`, `R-K32D7`, `R-KMFRF`, `R-FTVTY`.
- `grid/CONTRACT.md`: `R-FV73M`, `R-25WX5`, `R-CR6XP`, `R-E4A3Z`, `R-YP71A`. Its `INTERNALS.md`: `R-GMX29`.
- `hosts/terminal/CONTRACT.md`: `R-Z2KD2`, `R-PXT0D`, `R-VE2JB`, `R-JDZK3`, `R-NNGTQ`, `R-ZF624`, `R-KQHJK`, `R-8570K`.

**Helm (`crates/farhelm-helm/src/`)**

- `session_list/CONTRACT.md`: `R-8XAHJ`, `R-WYVYZ`, `R-FRZG9`, `R-N84P5`, `R-F0H4X`. Its `INTERNALS.md`: `R-W8FW7`,
  `R-F7V95`, `R-TA3J8`, `R-2WM17`, `R-E3168`, `R-5PHKR`, `R-500CV`, `R-XPFWZ`.
- `sessions/CONTRACT.md`: `R-86HKJ` (Stop records only what its reply proves, which includes clearing the flag),
  `R-4DZA6`, `R-B2QVC`.
- `manager/INTERNALS.md`: `R-G5W07` (idle suspension reads the raw status), `R-7TRZ7`, `R-PA1T9`, `R-9HWHF`.
  `store/INTERNALS.md`: `R-3F6RH`.

**App, workspace and scripts**

- `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`: `R-12H9H` (waiting is checked before the restart flag),
  `R-5939G`, `R-08Z5Q`.
- `crates/gui/farhelm-gui/src/layers/CONTRACT.md`: `R-85PA5`, `R-AN2DN`. `direct_agent/CONTRACT.md` beside it:
  `R-67S0N`, `R-F20D9`, `R-A70GF`, `R-48NJ4`.
- `crates/INTERNALS.md`: `R-8F135`, `R-TPVZ8`, `R-WKWRY`. `crates/gui/INTERNALS.md`: `R-1CA9Z`, `R-4K6V3`, `R-8MRC4`,
  `R-G645K`. `crates/gui/farhelm-gui/INTERNALS.md`: `R-CFZV1`.
- `scripts/INTERNALS.md`: `R-MCPW6`.

Comments added by this work cite rule IDs for contracts owned by other modules instead of restating them.

### Must change

Every entry is marked **routine**: it follows directly from the TODO entries and accepted defaults, and none changes a
security-critical rule or a cross-cutting principle, so none was put to the maintainer as a question of its own. The
maintainer authorized all of them together with the plan. `R-H041Z`, `R-T1YQK` and `R-4WQD3` have maintainer-confirmed
history from 2026-12-24, and `pf-107`, `pf-108` and `pf-109` ask for exactly these refinements of them.

If `keep-typed-messages.md` changed a current text quoted here, keep its change and apply this plan's meaning to it.

IDs marked `<new>` are minted when the file is edited. Add the new tests to each rule's `enforced_by`.

#### `R-H041Z`, `CONTRACT/agent-integration.md` (PR 1; routine)

- Current summary: "The generic reader reports running on changing text (a resize's redraw aside, R-R1Z4Y) and idle
  after consecutive unchanged samples, and never reports waiting."
- Current detail:

  > Every raw-TUI agent without a dedicated reader uses it, counting changes alone. Text that differs in the first two
  > samples after the terminal's size changed is taken for the redraw and starts no work (R-R1Z4Y). A directly
  > integrated agent has no screen to read: it reports its activity over its protocol (part `direct-agents`).

- New summary:

  > - R-H041Z: The generic reader reports running on changing text (a passive resize redraw aside, until keyboard or
  >   paste input arrives, R-R1Z4Y) and idle after consecutive unchanged samples, and never reports waiting.

- New detail:

  > Every raw-TUI agent without a dedicated reader uses it, counting changes alone. Text that differs in the first two
  > samples after the terminal's size changed is taken for the redraw and starts no work unless real keyboard or paste
  > input arrives first (mouse and focus events do not end that window, R-R1Z4Y). A directly integrated agent has no
  > screen to read: it reports its activity over its protocol (part `direct-agents`).

#### `R-T1YQK`, `CONTRACT/harness-shells.md` (PR 1; routine)

- Current summary: "Bash and Zsh sessions get best-effort activity from the generic reader: Running when
  bottom-of-screen samples change (a resize's redraw aside, R-R1Z4Y), Idle after unchanged samples, prompt or not (known
  gaps in detail)."
- Current detail:

  > The generic reader (R-H041Z) samples a bounded amount of text from the bottom of the visible screen. It reports
  > Running when samples change, except where the change is taken for a resize's redraw (R-R1Z4Y), and Idle after
  > consecutive unchanged samples, whether or not a prompt is visible.
  >
  > Known gaps: redraws outside the sampled bottom area can go unnoticed, and the time to Idle can grow as more live
  > sessions share the same host's sampling budget.

- New summary:

  > - R-T1YQK: Bash and Zsh sessions get best-effort activity from the generic reader: Running when bottom-of-screen
  >   samples change (a passive resize redraw aside, until keyboard or paste input arrives, R-R1Z4Y), Idle after
  >   unchanged samples, prompt or not (known gaps in detail).

- New first paragraph of the detail; "Known gaps:" stays:

  > The generic reader (R-H041Z) samples a bounded amount of text from the bottom of the visible screen. It reports
  > Running when samples change, except where the change is taken for a passive resize redraw before real keyboard or
  > paste input arrives (mouse and focus events do not end that window, R-R1Z4Y), and Idle after consecutive unchanged
  > samples, whether or not a prompt is visible.

#### `R-R1Z4Y`, `crates/farhelm-supervisor/src/service/status/CONTRACT.md` (PRs 1, 2 and 3; routine)

- Current summary: "A sample dates activity when it reads working (from change counting only on an actual change that is
  not a resize's redraw) or when waiting begins; a question that stays on screen and an idle reading never do; a
  directly integrated agent's protocol lines follow the same idea (detail)."
- Current detail:

  > Beyond R-4WQD3 (last active is the last time the agent was seen working or the moment it started waiting): a working
  > reading from recognized content dates activity on every such sample; a working reading from change counting dates it
  > only when the screen actually changed, since change counting's working also covers the quiet samples before it
  > decays. The first two samples after the terminal's size changed are a new starting point for change counting: what
  > differs in them is taken for the redraw, so it neither dates activity nor starts a working reading, and work that
  > starts within them is noticed about two samples later, or not at all when its output also ends within them. The
  > sample where waiting begins dates it. A question that stays on screen does not refresh it, and idle never does.
  >
  > A line from a directly integrated agent dates its activity while the agent starts or has a turn open and is not
  > waiting for the user, when it ends the turn, and when it asks something. A line while a question stays unanswered,
  > or while the agent is at rest (the reply to a changed model, a usage update), does not. The ticker holds and
  > publishes this time by the same quantum rule as a sampled screen's.
  >
  > A line that was already in the agent host's journal when the supervisor connected (after a supervisor restart, a
  > lost connection, or output it had left waiting, `crates/farhelm-supervisor/src/direct_agent`, R-PS4ZX) carries no
  > time of its own and keeps the saved time, unless a turn ended or a queued prompt went out as Farhelm read it: that
  > is dated when it is read, so finished work shows as unseen. Accepted gaps: the age of finished work then counts from
  > when Farhelm read it, not from when the agent finished, also when Farhelm had read the end once before but not yet
  > saved it; a question asked in that time shows an age from before it was asked, and a session already marked seen can
  > stay so; and a turn still open after those lines keeps the saved time until the agent's next line, or for good if
  > its process ends, seen live, before one.

- Final text after PR 3. Each PR adds its own clauses to summary and detail: PR 1 the end of the resize window by input,
  PR 2 the two restart exclusions, PR 3 turn starts, turns cut short, and the publishing reference.

  > - R-R1Z4Y: A sample dates activity when it reads working (from change counting only on an actual change, outside a
  >   resize's redraw and a Restart's startup) or when waiting begins; a question that stays on screen and an idle
  >   reading never do; a directly integrated agent follows the same idea with turn starts, live work, questions and
  >   turn ends, and dates neither a restarted run's startup nor a turn that its run's end cut short while its
  >   supervisor was away (detail).

  > Beyond R-4WQD3 (last active is the last time the agent was seen working or the moment it started waiting): a working
  > reading from recognized content dates activity on every such sample; a working reading from change counting dates it
  > only when the screen actually changed, since change counting's working also covers the quiet samples before it
  > decays. The first two samples after the terminal's size changed (recorded on attach and resize, and noticed when
  > sampling sees another size) are a new starting point for change counting: what differs in them is taken for the
  > redraw, so it neither dates activity nor starts a working reading, and work that starts within them without user
  > input is noticed about two samples later, or not at all when its output also ends within them. Real keyboard input
  > or a completed paste sent to the agent terminal ends that window at once, even before a sample has seen the new
  > size; mouse and focus events do not. After a Restart, change counting's working samples date nothing until such
  > input, a waiting reading, a working reading from recognized content, or the first idle reading. The sample where
  > waiting begins dates activity. A question that stays on screen does not refresh it, and idle never does.
  >
  > A directly integrated agent dates its activity when a sent prompt starts or splits a turn at once (not while it is
  > queued behind startup, a turn or a question), and on a live line while it has a turn open and is not waiting for the
  > user, when it ends the turn, and when it asks something. Lines while it starts count too, except in a restarted run,
  > whose startup and conversation reload date nothing. A line while a question stays unanswered, or while the agent is
  > at rest (the reply to a changed model, a usage update), does not. The ticker holds and publishes this time as it
  > does a sampled screen's (R-RRR6Z).
  >
  > A line that was already in the agent host's journal when the supervisor connected (after a supervisor restart, a
  > lost connection, or output it had left waiting, `crates/farhelm-supervisor/src/direct_agent`, R-PS4ZX) carries no
  > time of its own and keeps the saved time, unless a turn ended while its run went on or a queued prompt went out as
  > Farhelm read it: that is dated when it is read, so finished work shows as unseen. A turn cut short by an exit or a
  > broken protocol keeps the saved time. Accepted gaps: the age of finished work then counts from when Farhelm read it,
  > not from when the agent finished, also when Farhelm had read the end once before but not yet saved it; a question
  > asked in that time shows an age from before it was asked, and a session already marked seen can stay so; and a turn
  > still open after those lines keeps the saved time until the agent's next line or a prompt that splits it, or for
  > good if its process ends or its protocol breaks first.

#### `R-4WQD3`, `CONTRACT/session-status-row.md` (PRs 2 and 3; routine)

- Current summary: "Last active is the last time the agent was seen working or the moment it started waiting; an idle
  agent's own redraws do not count (accepted gaps for a directly integrated agent after its supervisor was away, in
  detail)."
- Current detail:

  > A question left unanswered for three hours shows three hours. What an agent redraws on its own while idle (a hint, a
  > summary, a usage counter) does not count.
  >
  > Accepted gaps: Farhelm does not know when a directly integrated agent finished work or asked something while its
  > supervisor was not reading it (a supervisor restart, a lost connection to its host). Finished work counts from when
  > Farhelm read it, so the session becomes unseen. A question keeps the time saved before, so its age can be too old,
  > and a session already marked seen can stay so. Work still going on when the supervisor returns keeps the time saved
  > before too, until the agent next writes something, or for good if its process ends first.

- New summary (PR 2):

  > - R-4WQD3: Last active is the last time the agent was seen working or the moment it started waiting; an idle agent's
  >   own redraws and a restarted session's startup do not count (accepted gaps in detail: right after a Restart, and
  >   for a directly integrated agent after its supervisor was away).

- New detail. The first two paragraphs land in PR 2. In the third, the turn cut short and the prompt that splits a turn
  land in PR 3:

  > A question left unanswered for three hours shows three hours. What an agent redraws on its own while idle (a hint, a
  > summary, a usage counter) does not count, nor does the startup or conversation reload of a restarted session. A
  > session in a terminal counts again from the user's input, a question, work Farhelm recognizes on its screen, or its
  > first idle reading, and a directly integrated agent from its first turn or question.
  >
  > Accepted gaps after a Restart: work that an agent starts by itself does not count before the first idle reading when
  > Farhelm reads its screen only by counting changes, since it cannot be told from startup (R-R1Z4Y). Such a session
  > can stay read, with its old age. And when the supervisor restarts while a restarted terminal session is starting up,
  > the rest of that startup counts.
  >
  > Accepted gaps after time away: Farhelm does not know when a directly integrated agent finished work or asked
  > something while its supervisor was not reading it (a supervisor restart, a lost connection to its host). Work that
  > finished in that time counts from when Farhelm read it, so the session becomes unseen. A question keeps the time
  > saved before, so its age can be too old, and a session already marked seen can stay so. A turn cut short in that
  > time, by the agent exiting or breaking its protocol, keeps the time saved before. So does work still going on when
  > the supervisor returns, until the agent next writes something or a prompt splits its turn, or for good if its
  > process ends first.

#### `R-5SAXR`, `CONTRACT/notifications-alerts.md` (PR 2; routine)

- Current summary: "Farhelm can play distinct sounds for waiting, new approval requests, turn finished and SSH sign-in;
  all default on except turn finished."
- Current detail:

  > The sounds play when a session starts waiting, when a new agent approval request arrives, when an agent goes from
  > running to idle (turn finished), and as an SSH sign-in chime. Settings has the sound controls under
  > **Notifications**. SSH sign-in, waiting and approval default on; Turn finished defaults off.

- New summary:

  > - R-5SAXR: Farhelm can play distinct sounds for waiting, new approval requests, turn finished (not a restarted
  >   session's startup settling to idle; gaps in detail) and SSH sign-in; all default on except turn finished.

- New detail:

  > The sounds play when a session starts waiting, when a new agent approval request arrives, when an agent goes from
  > running to idle (turn finished), and as an SSH sign-in chime. A restarted session is starting up, not working on a
  > turn, until user input, new work or a question; going idle from that startup plays nothing. Settings has the sound
  > controls under **Notifications**. SSH sign-in, waiting and approval default on; Turn finished defaults off.
  >
  > Accepted gaps: a restart can still play the sound once when the app never saw it as startup (a session restarted
  > while it was running went idle between two refreshes, or its host runs a Farhelm that does not report it), when the
  > host's Farhelm service restarted while a terminal was still starting up, or when a terminal agent paused long enough
  > during its startup to read idle and then drew more. New work that shows only as a changing screen (R-H041Z) can't be
  > told from startup, so a restarted session's first stretch of it can end without the sound.

#### `<new>`, `crates/farhelm-proto/CONTRACT.md`, "Session fields", beside `R-8F034` (PR 2; routine)

- Current: no rule.
- New. `<status>` stands for the ID of the supervisor rule below:

  > - <new>: `SessionInfo.restart_settling` is an additive bool, omitted when false (R-GHG95) and set only beside
  >   `SessionStatus::Running`, while a restarted session is still starting up (what ends that: <status>); receivers use
  >   it only to silence that restart's turn-finished sound (R-5SAXR).

  > ### <new>: A restart that is still settling
  >
  > An absent field reads as false, so older supervisors, older helms and rows cached before the field existed keep
  > working, and no protocol bump is needed (R-62WE3). Ignoring it only brings back the sound (R-BHMV9): it never
  > changes the displayed status, effective waiting (R-12H9H) or a lifecycle guard. When the helm keeps a cached status
  > over a provisional `Unknown`, it keeps this flag with it (R-PR742). When its Stop turns a recorded live status into
  > Exited (R-86HKJ), it clears the flag. Otherwise it takes the incoming value.

#### `<new>`, `crates/farhelm-supervisor/src/service/status/CONTRACT.md`, beside `R-CB51Q` and `R-A8HRH` (PR 2; routine)

- Current: no rule.
- New:

  > - <new>: `restart_settling` is true only while a run started by Restart reads `Running` and is still settling: a
  >   terminal's until its first user input, recognized work, question or idle, a direct agent's until it has started,
  >   begun a turn or asked something; Rename keeps it, a supervisor restart resets it for a terminal and restores it
  >   for a direct agent, and clearing it while `Running` hints connected helms (R-MQYER).

  > ### <new>: When a restart is still settling
  >
  > A terminal session's flag starts true when a Restart publishes its new run, not when a failed Restart puts the old
  > one back. It ends at the first real keyboard input or completed paste (R-R1Z4Y), waiting reading, working reading
  > from recognized content, or idle reading. It belongs to the run, so Rename keeps it and a reloaded supervisor starts
  > without it.
  >
  > A directly integrated agent's flag follows from its saved launch plan and its state: a restarted run that is still
  > starting, with no open turn and no waiting question. A prompt sent meanwhile waits in its queue (R-ACCKR) and does
  > not end it; the turn that prompt opens does. The flag therefore survives a supervisor restart.
  >
  > A listing carries the flag only beside the final status `Running`. A run that exits, fails or becomes unknown during
  > startup never carries it, nor does Restart's own `Unknown` reply. Clearing it while the session still reads
  > `Running` changes a listed value, so input, sampling and the direct agent's status watch each owe a hint (R-MQYER).
  >
  > What the user can notice where the flag is missing, reset or cannot tell startup from work is accepted: R-5SAXR for
  > the sound and R-4WQD3 for the age.

#### `R-PR742`, `crates/farhelm-helm/src/session_list/CONTRACT.md` (PR 2; routine)

- Current summary: "For a provisional `unknown` reply the helm keeps the prior status it has for that row and replaces
  the rest of the row (an authoritative `unknown`, from a permanently refused host or a later launch's host that cannot
  be read (R-6EKEX), replaces any prior status); after a disconnect an identity-less host has none to keep."
- Current detail:

  > Beyond R-GPJJR (a reloaded live terminal reports provisional `unknown` until fresh status evidence): the helm
  > retains the prior status from its per-host cache for a provisional `unknown` reply, if it has one, and replaces the
  > rest of the row as usual. Its identity-less in-memory list follows the same rule within a connection. Disconnect
  > clears those rows by the identity-less host rule (R-61YQM), so there is no previous status to retain after that
  > supervisor restarts.
  >
  > An `unknown` marked authoritative (`crates/farhelm-proto`, R-8F034) is the supervisor's answer for an agent whose
  > host it refused for good (`crates/farhelm-supervisor/src/direct_agent`, R-N0Z5E), or whose later launch has a host
  > it cannot read (R-6EKEX). No later refresh betters it until the supervisor looks at that host again, as its next
  > start does. It replaces a cached `exited` like any definite status would, so the row's Delete asks before ending an
  > agent that may still run. (Uninstall reads the live listing, never this cache: R-K8PV2.)

- New summary:

  > - R-PR742: For a provisional `unknown` reply the helm keeps the prior status and `restart_settling` flag it has for
  >   that row and replaces the rest of the row (an authoritative `unknown`, from a permanently refused host or a later
  >   launch's host that cannot be read (R-6EKEX), replaces both); after a disconnect an identity-less host has none to
  >   keep.

- New first sentence of the detail:

  > Beyond R-GPJJR (a reloaded live terminal reports provisional `unknown` until fresh status evidence): the helm
  > retains the prior status and `restart_settling` flag from its per-host cache for a provisional `unknown` reply, if
  > it has one, and replaces the rest of the row as usual.

- In the second paragraph, replace "It replaces a cached `exited` like any definite status would, so the row's Delete
  asks before ending an agent that may still run." with:

  > It replaces a cached `exited` like any definite status would, and the flag with it, so the row's Delete asks before
  > ending an agent that may still run.

#### `R-DGZFS`, `crates/farhelm-helm/src/session_list/INTERNALS.md` (PR 2; routine)

- Current summary: "A mutation reply's provisional `unknown` status never overwrites a definite one in the cache,
  including the failed run's identity on a direct Error; an authoritative `unknown` replaces the prior status
  (R-PR742)."
- Current detail:

  > This applies when recording a mutation reply. Create replies and a terminal's Restart reply always carry a
  > provisional `unknown`: it means "not yet known" (the terminal exists but the agent's exec inside it has not been
  > observed), not "not running". List and rename replies, and a direct agent's Restart reply, compute a fresh status,
  > which can be a provisional `unknown` too, as while a direct agent's new runtime is still connecting (R-N0Z5E). No
  > provisional `unknown` overwrites a definite status or a direct Error's failed run; only an authoritative `unknown`
  > does (its causes: R-PR742). Keeping a direct Error also keeps the failed run that produced it. Substituting the
  > identity of a Restart's new run could authorize stopping that run from the previous one's Error.

- New summary:

  > - R-DGZFS: A mutation reply's provisional `unknown` status never overwrites a definite status or its
  >   `restart_settling` flag in the cache, including the failed run's identity on a direct Error; an authoritative
  >   `unknown` replaces both (R-PR742).

- New detail sentence:

  > No provisional `unknown` overwrites a definite status, its `restart_settling` flag or a direct Error's failed run;
  > only an authoritative `unknown` does (its causes: R-PR742).

#### `R-RRR6Z`, `crates/farhelm-supervisor/src/service/status/CONTRACT.md` (PR 3; routine)

- Current summary: "`last_activity_at` advances only when the dated sample is at least a minute newer than the stored
  value."
- Current detail:

  > The quantum is `ACTIVITY_STAMP_QUANTUM`. Its reason is blast radius rather than resolution (R-N51NF).
  >
  > Why: without it a single busy session would cause a durable write every two seconds and re-render every connected
  > client on every drain.

- New text:

  > - R-RRR6Z: The one-minute quantum limits only the periodic flush of ongoing work; a hinting sample (a status change,
  >   a work start, a permission or trust change, the end of a Restart's settling), the first activity after input ended
  >   that settling, a session's end, and a directly integrated agent that is idle or waiting publish any newer held
  >   activity at once.

  > ### R-RRR6Z: The one-minute quantum
  >
  > The quantum is `ACTIVITY_STAMP_QUANTUM`. Its reason is blast radius rather than resolution (R-N51NF). Every newer
  > dated observation is held, also inside the minute, and stays held until it is published (R-3YG7J). Going idle,
  > asking a question and starting work already hint, so publishing then costs no extra refresh. An idle or waiting
  > direct agent publishes too, because a turn that starts and ends between two ticks, or a further question while it
  > already reads waiting, shows no status change. The first activity after a Restart's settling publishes as well: the
  > session reads running before and after, and the row would otherwise keep its age from before the Restart until the
  > flush.
  >
  > Why: without the quantum a single busy session would cause a durable write every two seconds and re-render every
  > connected client on every drain. Applied to finished work as well, it would hide answers that end inside the minute
  > from the unseen mark.

#### `R-G369D`, `crates/farhelm-supervisor/src/service/status/CONTRACT.md` (PR 3; routine): remove and retire

- Current: "A question asked within a minute of the last working stamp keeps that older stamp (accepted)."
- Current detail:

  > The same quantum applies to the moment waiting begins, so a question asked within a minute of the last working stamp
  > keeps that older stamp.
  >
  > Why: no user distinguishes two sessions whose last output was twenty seconds apart.

- Delete the summary line and the detail section, and record `retired: R-G369D` in the module's history. The accepted
  gap no longer exists, which for a direct agent depends on the publish while Waiting (section 3, quick answers, step
  4). No other live spec or code cites the ID. `spec-lore/ledger/` is frozen and stays as it is.

#### `R-2Y4WV`, `crates/farhelm-supervisor/src/service/status/CONTRACT.md` (PR 3; routine)

- Current detail sentence: "A lost write costs age precision after restart until another dated sample crosses the
  quantum, and nothing else."
- New: "A lost write costs age precision after restart until another activity publish succeeds, and nothing else."

#### `R-3YG7J`, `crates/farhelm-supervisor/src/service/status/INTERNALS.md` (PR 3; routine)

- Current summary: "Publish activity advances immediately only with a hinting sample or session end; flush others once
  per quantum with one hint."
- Current detail:

  > An advance is published at once only when the same sample already hints for its session (a status transition, a work
  > start, a permission change), which costs no extra refresh. That includes the sample that sees a working session go
  > idle, which publishes the advance the session held, and the ticker noticing that a session ended (an exit or a
  > Stop), which no later sample would see. Every other advance, the steady drift of a session that keeps working, is
  > held and published together with all other held advances in one flush per quantum, with one hint. Its costs are
  > R-88N50 and R-XK4BD.
  >
  > For a directly integrated agent the ticker's direct agents pass is the sample: a pass whose reading of the runtime's
  > status changes (into work, a question or idle) publishes what the session holds, and whether the session ended is
  > read from its runtime, since it has no terminal. That publish does not coalesce with the status change's own hint,
  > which the runtime's status watch sends earlier, so a direct status change that holds activity can cost one more
  > refresh.
  >
  > Why: a per-session quantum alone does not keep the wake rare at scale: with hundreds of working sessions, crossings
  > spread across the sampler's rotation and changed nearly every refresh, about one a second at 500 sessions
  > (`lore/2026-11-26-desktop-idle-cpu.md`).

- New summary:

  > - R-3YG7J: Hold every newer activity observation; publish it at once in the cases R-RRR6Z names, and otherwise once
  >   it is a quantum newer, in one flush for all sessions with one hint.

- New detail. Keep the existing rationale and the lore link where they still apply:

  > Every observation newer than both the published and the held time is held in `held_activity_at`, also within
  > `ACTIVITY_STAMP_QUANTUM`. It is published at once when the same sample already hints for its session (a status
  > change, a work start, a permission, trust or restart-settling change), which costs no extra refresh and includes the
  > sample that sees a working session go idle. It is also published when the ticker notices that a session ended (an
  > exit or a Stop), which no later sample would see. Input that ends a restarted terminal's settling hints between
  > samples, often before any output, so the first sample that dates activity after it publishes as well. Everything
  > else, the steady drift of a session that keeps working, waits for the flush. Once per quantum the flush publishes,
  > with one hint, the held times that are at least a quantum newer than the published ones, and leaves smaller advances
  > held for a later change or flush. Its costs for sessions still working are R-88N50 and R-XK4BD.
  >
  > For a directly integrated agent the ticker's direct agents pass is the sample: a pass whose reading of the runtime's
  > status changes (into work, a question or idle), that finds its restart-settling flag cleared since the previous
  > pass, or that reads it idle or waiting, publishes what the session holds. The last case covers a turn that started
  > and ended between two passes, and a further question while it already read waiting. Whether the session ended is
  > read from its runtime, since it has no terminal. The runtime's status watch sends the change's own hint earlier, so
  > each of these can cost one refresh more.

#### `R-N51NF`, `crates/farhelm-supervisor/src/service/status/INTERNALS.md` (PR 3; routine)

- Current summary: "The activity quantum bounds durable writes and fleet-wide UI wakes per session."
- Current detail:

  > Two costs scale differently. A durable `UPDATE` per session per crossing would, without the quantum (R-RRR6Z), be a
  > write per busy session every two seconds. A fleet-wide UI wake is coalesced: the helm detects a changed session by
  > comparing whole serialized `SessionInfo`s, but bumps the invalidation feed at most once per host refresh that found
  > anything different, however many sessions moved. So the wake is bounded per refresh while the writes are bounded per
  > session, and without a quantum a single busy agent would re-render every connected client on every drain.

- New summary:

  > - R-N51NF: The activity quantum bounds the durable writes and fleet-wide UI wakes that a session's ongoing work
  >   causes; the immediate publishes that R-RRR6Z names are outside that bound.

- In the detail, replace the last sentence ("So the wake is bounded per refresh [...] on every drain."):

  > So the wake is bounded per refresh, and the quantum bounds the writes of a session that keeps working. Without it a
  > single busy agent would re-render every connected client on every drain. An immediate publish (R-RRR6Z) is outside
  > that bound: it goes with a change that mostly causes the refresh anyway, and adds one write.

#### `R-DNNJY`, `crates/farhelm-helm/src/session_list/INTERNALS.md` (PR 3; routine)

- Current summary: "Work landing within a minute after a mark-read may not register as unseen, because the supervisor
  quantizes `last_activity_at` to one-minute advances (accepted gap)."
- Current detail:

  > Accepted gap: the supervisor advances `last_activity_at` only when what it observes is at least a minute newer than
  > what it holds, so work landing within that minute after a mark-read does not yet register as unseen. Accepted as
  > cosmetic; not worth a second, finer-grained stamp.

- New text:

  > - R-DNNJY: Finished work whose last dated observation falls in the same whole second as a mark-read (or, for a
  >   sampled terminal, that finishes after the mark without another working sample before reading idle) stays seen
  >   (accepted gap).

  > ### R-DNNJY: Same-second and unsampled finishes
  >
  > Accepted gap: a session that goes idle or changes status publishes its held activity at once, but `last_activity_at`
  > and `seen_marked_at` are whole Unix seconds, and terminal screens are sampled periodically while idle never dates
  > activity (R-R1Z4Y). Work whose last dated observation shares the mark-read's second, or a sampled terminal's turn
  > that finishes after a mark-read before another working sample is taken, therefore stays seen. Accepted as cosmetic;
  > not worth sub-second stamps or dating idle readings.

#### `R-BQ832`, `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` (PR 4; routine)

- Current detail sentence: "Its refusals call the host in the way "an agent host" rather than "an earlier" one, since it
  may be the current launch's."
- New: "Its refusals call the process in the way "an agent process" rather than "an earlier" one, since it may be the
  current launch's."

#### Histories and manifests

Dated entries name the rule IDs, the reason, and the TODO, queue item and plan as source. Existing entries stay as they
are.

- `spec-lore/HISTORY.md`: PR 1 (`R-H041Z`, `R-T1YQK`), PR 2 (`R-4WQD3`, `R-5SAXR`), PR 3 (`R-4WQD3`).
- `spec-lore/crates/farhelm-supervisor/src/service/status/HISTORY.md`: PR 1, PR 2 and PR 3 (`R-N51NF` among them), with
  `retired: R-G369D`.
- `spec-lore/crates/farhelm-proto/HISTORY.md`, "Protocol changelog": PR 2.
- `spec-lore/crates/farhelm-helm/src/session_list/HISTORY.md`: PR 2 (`R-PR742`, `R-DGZFS`), PR 3 (`R-DNNJY`).
- `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`: PR 4 (`R-BQ832`).
- `implements_rules` additions: as listed in PRs 1 and 2.

### Planning checklist of concerns

Reassess each answer against the actual diff.

Root `INTERNALS.md` triggers:

- **`R-3BX7G` (supervisor wire): yes.** One additive, defaulted field on tolerantly decoded `SessionInfo`. Opened
  `crates/farhelm-proto/CONTRACT.md`, `crates/farhelm-supervisor/src/service/status/CONTRACT.md`,
  `crates/farhelm-helm/src/session_list/CONTRACT.md` and `INTERNALS.md`.
- **`R-6D400` (terminal and agent host wire): yes, compatible.** PR 3 changes how replay at adoption dates activity, and
  PR 2 reads the launch plan that running agents' checkpoints already hold. No frame, tag, journal or checkpoint format
  changes, and neither host program changes. Opened `crates/terminal-host/SPEC.md`, `crates/agent-host/CONTRACT.md` and
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-AE47K`).
- **`R-RDJKN` (release site and web): no.**
- **`R-ZM4W8` (persisted state): yes, no migration.** Cached session JSON omits the field when false and reads absent as
  false (`R-W8FW7`). `last_activity_at` keeps its monotonic write.
- **`R-QMPWJ` (running sessions across builds): yes, compatible.** Running agents already carry the launch plan and
  activity time. A plan stored before `restart` existed reads as a first launch, which only means today's behavior. The
  one-time unread dot after the update is under "Accepted limits".
- **`R-C5698` (installer and updater layout): no.**

Path-independent concerns:

- **Older and newer components, formats, fixtures: yes,** as above. Existing JSON fixtures do not change because false
  is omitted.
- **What survives a restart: yes.** A direct agent's settling is restored from its checkpoint, a terminal's is not, and
  the helm keeps the flag across the provisional Unknown that follows. The remaining gap is listed under "Accepted
  limits".
- **Installer, bundle, release site: no. CLI surface or agent terminal: no.**
- **Outbound connection, credential, trust decision or destructive action: no.** PR 4 changes words only. Every guard,
  folder check and tag check stays.
- **Per-harness or per-provider branch in shared code: no.**

## Release note

No release note needed.
