# Goal: refuse unusable chat requests, and show tilde code and overtaken turns truthfully

NOTE: This is the instruction set for an unattended run, not a spec. The module spec tree stays authoritative over
anything here, except where `## Spec compliance` lists an approved rule change. A `## Decisions` entry, if this file has
one, wins over any part of the body it contradicts.

You are the executing agent. Build the four fixes below as a linear stack of four draft PRs, each reviewed before you
finish it. All product choices are settled, so nothing here waits for an answer before you start.

## The goal

Fix four problems in Farhelm's chat view, the one used for agents Farhelm talks to directly rather than through a
terminal:

1. **Invalid permission choices.** A permission request with a nameless choice, or with a missing, empty or repeated
   answer ID, is cancelled with a warning that says why. Two choices sharing an answer ID could otherwise make Reject
   send Allow's answer. A saved request with the same problem is cancelled after an update, and the rest of the
   conversation stays open.
2. **Damaged requests.** A damaged permission request or question form is recognized by its type even when its ID comes
   after its body. The user always gets the unreadable-message warning, and one press of **Interrupt** ends the turn.
   The same applies when more text follows a complete update on one line, except in a line over 4 MiB, where Farhelm
   keeps only the first 512 bytes and usually cannot see that text.
3. **Tilde code fences.** `~~~` blocks render and copy like backtick blocks.
4. **Overtaken turns.** A turn that a newer prompt overtook keeps its plain work summary, such as `3 reads · 1 command`,
   with no `Worked for ...`. Tools still running from it stay active and update in place, reconnects included.
   Conversations saved before the update recorded such turns as normal ends and still show their time.

### Acceptance criteria

- A live permission request with a missing, null, empty or whitespace-only choice label, or with a missing, null, empty
  or duplicate agent answer ID, is cancelled with a warning naming the reason. It is never offered.
- The same request saved by an older build leaves the conversation open. It is never shown, never makes the session read
  Waiting, and is cancelled with a warning once the new supervisor has caught up. In the normal case that happens before
  any viewer attaches. No input acts on a request the user cannot see. Prompts that only this request held back then go,
  in order, and anything else that holds them still does.
- A damaged permission request or form with its ID after its body gets the uncapped warning and is recovered from as
  lost output, mid-turn, between turns, during startup and past 4 MiB. Ordinary damaged updates behave as before.
- A tilde block renders and copies verbatim, and closes only on a run of tildes at least as long as its opener.
  `~~~cargo test~~~` on one line stays literal text.
- An overtaken turn is reported as `superseded` with no finish time, and shows as item 4 describes, live and after a
  reconnect. An agent cannot report `superseded` itself.
- The checkpoint format and both database schemas are unchanged, and the golden checkpoint blobs still pass untouched.
- Every rule edit under `## Spec compliance` is in the PR whose code makes the old text false.

## Where the requirements come from

Four kinds of requirement drive this plan. Keep them apart when you weigh a change: the first two are the maintainer's,
the third binds everything in the repository, and the fourth is the planner's and can be simplified when the first three
still hold.

### The maintainer's request: the covered TODO.md entries, verbatim

Item 1 (planning label `pf-070`):

> **Cancel chat permission requests with blank choice labels or missing, empty, or duplicate answer IDs.** Cancel any
> permission request in the chat interface whose answer choices include a missing, empty, or whitespace-only label, or a
> missing, empty, or duplicate agent answer identifier, explaining why. Apply the same check when restoring saved
> permission requests after an update (cancelling the unusable request while leaving the rest of the conversation open).
> From plan `direct-approvals-show-the-action`.

Item 2 (planning label `pf-071`):

> **Recognize damaged chat permission and form requests even when their ID follows the body.** Recognize damaged
> permission requests and form questions by their request type even when their identifying number appears after the
> damaged body, giving them the uncapped unreadable-message warning and letting one press of **Interrupt** end the
> affected turn in Farhelm without waiting for the agent, while leaving ordinary damaged updates unchanged. Consider
> also treating trailing non-whitespace bytes after a complete ordinary update on the same line as a damaged message.
> From plan `direct-approvals-show-the-action`.

Item 3 (planning label `pf-090`):

> **Recognize tilde code fences (`~~~`) in chat replies.** Render and copy code blocks fenced with three or more tildes
> verbatim like backtick fences, requiring the matching fence character (and at least as many characters) to close and
> keeping the single-line rule so a line like `~~~cargo test~~~` stays visible as literal text
> (`review_feedback_queue/one-line-code-fence-hides-reply-text.md`). Do not add 4-space indented code blocks or run a
> wider Markdown audit. From plan `direct-transcript-reads-right`.

Item 4 (planning label `pf-091`):

> **Report overtaken turns truthfully in the chat view instead of showing `Worked for ...`.** Have the supervisor
> preserve and report when a newer prompt overtook an open turn instead of emitting a normal finish. An overtaken turn
> keeps a neutral work summary (such as `3 reads · 1 command`) with no `Worked for ...` completion time, keeps tools
> still running from that earlier turn shown as active rather than labeled `unfinished`, and updates those tool rows in
> place as results arrive, including across reconnects. From plan `direct-transcript-reads-right`.

### The maintainer's decisions at planning

Do not reverse any of these silently.

- **Mode:** no-workhorse, chosen explicitly.
- **Review gate:** `opus` at `high` effort for every PR.
- **Spec updates:** the maintainer authorized all spec updates that follow from this plan. That covers every edit listed
  under `### Must change`. An unlisted rule change that needs the maintainer still blocks.
- **Release note:** none needed. The changelog fragments below are a separate matter and are still due.
- **Defaults the planner proposed and the maintainer accepted as proposed:**
  1. More text after a complete update on one line counts as a damaged message. The TODO entry asked to consider it, and
     the existing recovery handles it. Without it, a request glued to the end of an update can be missed with no
     reliable way to end the turn. The accepted cost is that such a line during a reload or a clear can fail that reload
     or clear, as any lost output does. Text after an update over 4 MiB is an accepted gap.
  2. `Turn complete` stays hidden when a prompt directly follows an empty turn, as the maintainer decided on 2026-12-24.
     Showing it would put false `Turn complete` rows into conversations saved before this change, where overtaken turns
     look like normal ends. The other half of that decision, that the stream does not mark overtaken turns, is what item
     4 replaces.
  3. Conversations saved before the update keep showing `Worked for ...` on turns that were overtaken. The saved data
     cannot tell them apart from finished ones.
  4. The protocol version always goes up by one, with no check of whether the current one has shipped.
  5. While an unusable saved request is still being cancelled after an update, new input is briefly refused with the
     existing "the agent is not reading its input" message. This can only happen when the agent had stopped reading its
     input.
  6. Settlement of saved requests gets two methods of its own on the driver trait, called inside the existing start
     gate, instead of widening the driver's `begin`. "Start the protocol" and "settle a saved request" stay separately
     named, and the input check needs one of the methods anyway.

### Binding repository constraints

- `AGENTS.md`, all of it. The parts that bite here are "Code rules" (no per-agent branches in shared code), "Frozen
  material", "Changelog fragments", "Tests and validation" and "The live install is off-limits".
- The rules under `### Must honor`. `R-HADPJ`, `R-5B6V2` and `R-6TMK4` shape the design most: a readable checkpoint is
  not refused over one saved request, wire validation stays strict, and an undecodable message is a protocol fault.
- `plans/AGENTS.md`, "Editing rules", and `plans/.agents/executing.md`, "Executing one plan".

### Planner-proposed implementation choices

Everything under `## Implementation outline` and the test lists under `## The PR stack`, apart from what the sections
above settle. Each choice carries its reason. If you find something smaller that still meets the first three sources,
take it, log it as a DECISION, and check it against `## Scope reassessment`.

## The checkout

This goal runs inside a checkout of the GitHub repository `scode/farhelm`: the checkout the executing session runs in.
It is the nearest Git worktree or jj workspace containing the session's working directory (a `.git` file counts as well
as a `.git` directory). An enclosing checkout is never tried after the nearest one fails.

Your first action is to confirm that. The checkout is the right project when any of its remotes points at
`scode/farhelm` on GitHub, over SSH or HTTPS, with or without `.git`. If none does, stop before the resume protocol,
write nothing (the log included), and report that the goal has to be started from a checkout of the project.

Every project path in this file is relative to that checkout's root. Read the state of `main`, the bookmarks and the PRs
when you start. Nothing here records them as facts to rely on.

## Resume protocol and working log

The working log is the plan's record, `plan/chat-malformed-requests-and-transcript`. After claiming the plan, run
`cargo xtask records path plan/chat-malformed-requests-and-transcript` from the checkout root. The log is `log.md` in
the directory it prints, and `notes/` beside it holds what earlier holders left. `plans/.agents/outside-files.md`,
"Files outside the repository" and "When records are pushed", governs both. Never create a log beside the checkout.

Right after the checkout check and the claim, invoke the `agent-resumeable` skill with the absolute path of that
`log.md`, resolved at run time. If the log holds entries from before your own claim, read all of it and resume where the
work left off, checking it against GitHub, the VCS state and the open `plan/chat-malformed-requests-and-transcript/*`
PRs rather than starting over. If it does not exist, or holds only your own claim's opening entry, this is a fresh
start. The resume check in `plans/.agents/executing.md`, "Executing one plan", step 7, applies whenever there is a log
or an open PR from an earlier run.

Log major design decisions as they happen, labelled DECISION, above all the ones that could reasonably have gone the
other way, with the alternatives you considered.

## Execution mode: no-workhorse

- No unit of your own work goes to a weaker model or a lower effort than your own.
- Never invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. The maintainer chose this mode explicitly,
  so if galaxy-brain is already active, this is the instruction to stop it.
- Sub-agents at your own model and effort are fine, and worth considering when they would finish the work sooner without
  costing quality. That is your call. Concurrent agents that might conflict can work in separate worktrees or jj
  workspaces, placed per `AGENTS.md`, "Agent scratch space", and you merge the results back. You own the stack and every
  PR.
- Give a delegate a bounded unit within the outline. An unplanned mechanism is outside its task: it leaves that part
  unbuilt and says so in its report, with checks and incomplete work stated honestly.
- A sub-agent whose model your harness cannot launch natively is launched through `scode-harness-shellout`.

The sub-agents that `plans/AGENTS.md`, "Sub-agents this file requires", lists are exempt from every limit on delegation
here, and none is routed through galaxy-brain:

- the resume check;
- the cold read of a Blocked question, and of the report;
- the spec-compliance review, one per shard when the routing splits;
- the final user-facing text review, which runs on the one model `.agents/user-facing-text-review.md` names.

The review gate runs at the model and effort demanded below. Scope reassessment runs at your own model and effort. Both
exist to be independent of the author, so neither may be done as a self-review.

## Resource watchdog

This is mandatory. A full disk or an out-of-memory kill ends an unattended run with no signal. Right after the resume
protocol, and before the first delegation or slow build, start the watchdog that ships with the `scode-build-goal`
skill. Never write one of your own.

- **The script.** `scripts/watchdog` beside that skill's `SKILL.md`. Locate the installed skill at run time and resolve
  symlinks, so every session uses the same file. Its module docs describe what each subcommand prints. It needs `deno`.
- **The status file.** `farhelm-plan-chat-malformed-requests-and-transcript-watchdog.json` in the parent directory of
  the executing checkout, derived as the skill's "Placing the files" section derives it. Never put it in the record's
  directory. Below, `<status>` is its absolute path.
- **What it watches.** Pass each of these as a `--path`: the checkout root, the home directory, the system temporary
  directory, the directory holding the status file, your own scratch directory, and any worktree or build directory you
  later create on another filesystem (restart the sampler with it added). Sample every 60 seconds with the script's
  default alert levels: a filesystem under 5 GiB free (or under a quarter of its size, for one smaller than 20 GiB), or
  under 10% free while also under 20 GiB; and memory, cgroup limit included, under 10% available while also under 4 GiB.
  It reports a shortage once, again each time another quarter is lost, and once on recovery.
- **Claude Code.** Run `watchdog observe --status <status>` under the Monitor tool, then
  `watchdog sample --status <status> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes),
  then `watchdog check --status <status>`. Every printed line is a notification, and a quiet sample prints nothing. The
  observer reports `STALE` once the status file is two intervals old. Whenever either Monitor is re-armed or restarted,
  stop the other, arm both again, observer first, and run `check`. A Monitor's expiry notice is routine; a Monitor exit
  is a monitoring failure.
- **Codex.** Through the `skillette-codex-wake-on-exit` mechanism (load the `skillette` skill and follow that entry),
  arm `watchdog observe --status <status> --exit-on-event` first, then the sampler as a second run, then run `check` and
  carry on. The observer goes first because it relays only events recorded after it started. It exits with status 10 on
  the first event or on a heartbeat going stale. On that callback, acknowledge it, arm a fresh observer, run `check` and
  act. After a `STALE`, also stop the hung sampler with `wake-on-exit stop`, act on any alert in that run's
  `stdout.log`, and arm a new one. The sampler never exits on purpose, so its callback means it died. Stop only your own
  runs, through their handles. A `codex exec` session does not get these callbacks and uses the fallback.
- **Fallback.** When the harness has neither mechanism, or the mechanism fails verification, say so in the log, run the
  sampler as a plain background process, and rely on `check` before launches and at boundaries. Do not poll the status
  file on a timer, do not lengthen the interval to save turns, and do not count a process-exit notice as delivering
  alerts from a sampler that is still running. Without `deno` there is no watchdog at all: launches pause until it is
  installed.
- **Verification.** In each session, before the real monitors, prove the mechanism on throwaway status files in your
  scratch directory with `--interval 5`, run the same way as the real ones. A sampler with `--synthetic-alert` delivers
  an `ALERT`. A sampler killed through the `pid` in its status file is reported as an exit. A sampler with
  `--stall-after 2`, watched by its own observer armed first, produces `STALE` within two intervals of the sample it
  missed. Stop the throwaway runs afterwards.
- **Acting on a shortage** (an `ALERT` or `WORSE` line, or `check` reporting one). Stop launching new work, remove
  finished worktrees and build caches this run owns, wait for or stop the delegate most likely responsible, and resume
  launches only once `check` passes. Never touch another agent's files or processes (`AGENTS.md`, "Sharing the machine
  with other agents"). If nothing you own frees enough, log it as a blocker and keep launches paused. A shortage that
  cannot be cleared is a reason to give the claim back, as the paragraphs after step 12 of `plans/.agents/executing.md`,
  "Executing one plan", describe.
- **Acting on a monitoring failure** (a `STALE` or `ERROR` line, a Monitor exit, or `check` failing on heartbeat age or
  an unreadable source). Pause new launches, restart the dead or hung sampler after stopping the old one so that two
  never write one status file, and resume once `check` passes. If it dies again before writing a sample, or a source
  stays unreadable, log a blocker and leave the retry to the next natural boundary. A `RECOVERED` or `FRESH` line needs
  only a `check`.
- **When to check.** Before every new workload launch, and at natural boundaries: a delegate returning, a PR finished, a
  handoff.
- **Lifecycle.** Log the monitor handles, the delivery mechanism, the status path and the watched paths, and carry the
  running state in every handoff note. If the status file's heartbeat is still fresh when a session starts, stop the
  earlier session's monitors through the logged handles, or else through the `pid` the status file names, before
  starting your own. Ignore callbacks from runs this session did not arm. A resumed session runs `check` before its
  first launch, because an alert already delivered is not repeated. Stop your monitors when the plan closes.

## Implementation outline

Medium in size: four small PRs, one per item, with about 180 to 300 lines of code outside tests, specs and fragments.
That figure is an estimate, not a target. The risk sits in two places: cancelling a saved permission request at the
right moment while a new supervisor adopts a running session (item 1), and a new wire value with a protocol bump (item
4).

The plan extends what exists rather than building beside it. It reuses `cancel_permission`, `withdraw_permission`,
`send_queued`, the `Core::begin` / `began` start gate, `Envelope`, the existing damaged-message recovery, `Fence`, and
the running-tool handling that already carries tool rows across turns. It adds no persistent state, no subsystem and no
checkpoint format.

### 1. Invalid permission choices, live and restored

Files: `acp.rs`, `driver.rs` and `runtime.rs` in `crates/farhelm-supervisor/src/direct_agent/`.

**The check.** Add one helper in `acp.rs` (`invalid_permission_options`, say) used for both incoming
`AcpPermissionOption`s and saved `WaitOption`s. It returns the reason when any option has:

- a blank label (`label.trim().is_empty()`, which covers missing, null, empty and whitespace-only);
- a missing or empty agent answer ID;
- an agent answer ID that another option in the same request already uses.

Leave these alone:

- `fits_agent_id`, which also governs an option's `kind` and the JSON-RPC ID, where an empty string is allowed.
- `PermissionRequest::validate` in `farhelm-proto`. Tightening it would make `AcpDriver::restore` refuse the whole
  checkpoint, which the request forbids and `R-HADPJ` treats as an unreadable session.
- `elicitation::read_options`. Forms fall back from a blank title to the value, so their rule is different.

**Live requests.** `on_request` runs the check beside the existing option checks and passes its reason to the existing
`cancel_permission`. Suggested wording: "the agent asked for permission with a choice that has no name; the request was
cancelled", with "a choice that has no answer ID" and "two choices that share an answer ID" for the other cases.

**Saved requests.** Decode them so the conversation stays open, hide them, and cancel them once adoption has caught up:

- `AcpDriver::restore` still accepts them, and `Core::restore` still sends nothing.
- `AcpDriver::on_restored` skips the refusal-only warning for them. It still drops the details of formats before 9.
- `AcpDriver::view().pending_permissions` and `AcpDriver::open_work().waiting` leave them out.
- `DirectAgentDriver` gains `has_unsettled_restored(&self) -> bool` and
  `settle_restored(&mut self, now_ms: u64, out: &mut Effects)`. The second removes each unusable request through the
  existing `withdraw_permission(wait, true, out)`, adds a warning naming the request and the reason, then calls
  `send_queued`. Its existing `takes_prompt_now` check releases held prompts only when nothing else holds them: another
  permission request, a form, or a cancel already sent on the turn keeps them waiting (`R-S4ME6`).

**One gate, no second mechanism.** Drive settlement through the existing `Core::begin` / `began` gate rather than a
parallel `Core::settle_restored`, a second flag in `serve` or a second caught-up check. `Core::begin` already has the
admission, ended-run and retry behavior this needs:

- `Core::begin` returns `true` with nothing done when the run has ended, or when the protocol has started and nothing is
  unsettled. It returns `false` while `self.deferred || !self.step_room()`. Otherwise it starts the protocol if needed
  and settles, within one admitted step. `STEP_BOUND` already budgets that total: one own message, a cancel, 8
  permission answers and 16 held prompts.
- An ended run sends no cancel. The existing `on_end` path resolves its requests for viewers.

**Where the gate runs:**

1. In `serve`, before the core is published (`core.take_fresh()` … `state.core = Some(core)`), when
   `!core.deferred && core.caught_up_with(&info)`. Seed `began` from the result. In the normal case no viewer, status
   reader or input ever sees an unsettled core. This is mandatory, not one of two alternatives.
2. In the existing live-loop `if !began && caught_up(shared, &info)` branch, which retries after a deferred adoption.

**Input while something is unsettled.** `Core::on_input` refuses non-retraction input with the existing
`NOT_READING_INPUT` text when `self.driver.has_unsettled_restored()`, beside its `deferred` and `step_room()` test and
after its `ended()` test. A retraction is still taken, since it sends nothing.

The check is needed because a deferred adoption publishes its core before it settles, and `resume_deferred_output`
clears `deferred` and releases the lock before the loop comes round. A core that caught up but has no room for a step is
also published unsettled. Without the check, `/clear`, a prompt or a stop arriving in that gap would act on a request
nobody can see. The window closes on the loop's first round after the core has caught up with room for the step.

Do not settle inside `Core::on_input` instead. It has no adoption `Info`, so it cannot tell whether the core has caught
up, and a cancel sent then could answer a request that the unread output already withdrew (`R-KMFRF`, `R-K32D7`).

**`RespondPermission`.** Add a two-line refusal ("that permission request is no longer waiting") for an unusable saved
request. It is a driver-local guard on an approval, not a second cancellation path.

**No format change.** `WaitOption` already stores the label and the agent's answer ID, so checkpoint format 9 and the
golden blobs stay as they are.

### 2. Damaged requests regardless of ID order

File: `crates/farhelm-supervisor/src/direct_agent/acp.rs`.

- Extend `Envelope` in place. Both damaged lines (`on_line`) and lines dropped past 4 MiB (`on_dropped`, through
  `is_notification_head`) already use it.
- Read the value of `"method"` with a small non-allocating visitor that compares strings against
  `session/request_permission` and `elicitation/create` and skips anything that is not a string. Do not deserialize it
  into `serde_json::Value`: a damaged line could carry a huge value there. Record the match as `request_method`.
- `is_notification` becomes: payload reached, `method` seen, no `id` seen, not `request_method`, and no trailing data.
- **Trailing data.** Only when the envelope would otherwise be a notification, run one
  `serde_json::Deserializer::from_slice(line)` with `IgnoredAny`, and treat `Ok` followed by a failing `end()` as
  trailing data. This tells a complete object with more text after it from a truncated one, and it covers a dropped line
  only as far as its kept first bytes (`DROPPED_HEAD`, 512) reach. The request-type check has no such limit in practice,
  since the method sits ahead of the payload. `IgnoredAny` accepts a lone surrogate, the usual damage inside a diff, so
  such an update reaches its end cleanly and stays an ordinary damaged update. The tests must pin that.
- A line now recognized takes the existing damaged-message path: the uncapped warning on `on_line`, `on_gap`, the
  uncertain turn, and Interrupt ending the turn in Farhelm. The unfinished last line at stdout's close stays excluded.

Consequence to keep in view: a complete update with trailing data during a `session/load` replay fails that start, and
one during a Guarded clear's setup fails the clear, as any lost output does (`R-A6JEC`, `R-3CZP5`). Ordinary damaged
updates there still only warn.

### 3. Tilde code fences

File: `crates/gui/farhelm-gui/src/direct_agent/transcript.rs`. `table.rs` already asks `ReplyBlocks::read` about fences.

- `Fence` gains the marker character. A run is all backticks or all tildes, never mixed.
- A fence opens on 3 or more markers with no further marker of that kind in the rest of the line, so `~~~cargo test~~~`
  stays literal text.
- It closes only on the same character, at least as many of them, with nothing but whitespace after.
- No 4-space indented code blocks and no wider Markdown audit.

### 4. Overtaken turns

**Protocol.** Add `StopReason::Superseded` (`"superseded"`) in `crates/farhelm-proto/src/direct_agent.rs`, and update
the `finished_at_ms` doc comment, citing `R-MG4R6`.

**Protocol version: always bump.** Raise `PROTOCOL_VERSION` to one more than the stack's base has, rename the pinned
test, and record the reason in the commit and in the proto history. Do not first check whether the current number has
shipped. A bump is required if it has (`R-62WE3`) and harmless if it has not (`R-Y8JWQ`), and checking leaves a gap in
which a release candidate can ship the number. If `main` takes the same number while you work, leave it: the landing
monitor moves past it at the landing rebase (`.agents/careful-rebase.md`).

**Supervisor (`acp.rs`).**

- `send_prompt` ends the open turn with `StopReason::Superseded`.
- `end_turn` leaves `finished_at_ms` absent for an uncertain turn or a superseded one.
- Running calls already survive (`cancel_running_calls` is skipped for `TurnEnd::Superseded`).
- Leave `stop_reason(...)` as it is. It maps the agent's own words, and an agent must not be able to report
  `superseded`.

**GUI (`transcript.rs` and `transcript/work.rs` under `crates/gui/farhelm-gui/src/direct_agent/`).** No new state:

- `TurnFinished` with `Superseded` records no elapsed time, even if one is supplied.
- It draws no footer row, and `stop_words` / `stop_tone` handle it exhaustively.
- `Transcript::work` already settles headings and counts `unfinished` only for `EndTurn`, so the neutral heading and the
  active tools follow. `operation`, `update_tool` and `rebuild` already carry running rows across turns and reconnects.
- `Transcript::ends_empty` does not change, only its comment. `Turn complete` stays hidden when a prompt directly
  follows an empty turn.

### Comments the work makes false

Correct each in the PR named. Find them by their text: the line numbers are from planning time and only a hint. A
comment cites the rule rather than restating it.

PR 1:

- `crates/farhelm-proto/src/direct_agent.rs` (near line 529), on `pending_permissions`: "Every permission request still
  waiting for an answer, oldest first, except a restored one that cannot be offered (R-2G0T3)."
- `acp.rs`, `on_restored`: "Each gets a warning saying why" becomes "Each gets a warning saying why, except one with
  unusable choices, which is hidden and cancelled later (R-2G0T3)".
- `acp.rs`, `on_request`: add the three new cases to the list of options that get a request cancelled.

PR 2:

- `acp.rs`, `Envelope::is_notification`: its doc comment says a request with its `id` last reads as a notification. Two
  request types no longer do, and neither does a line with trailing data.

PR 3, in `transcript.rs`: the `ReplyBlocks` comment ("never another backtick"), `Fence::run` ("How many backticks opened
it"), the inline comment on opening a fence, and the doc comment of `only_fence_lines_are_left_out_of_a_reply` all
describe backticks only. Word them for either marker.

PR 4:

- `crates/farhelm-proto/src/direct_agent.rs` (near line 408): "A turn ended. The agent waits for the next prompt, unless
  a newer prompt ended this turn (`StopReason::Superseded`, R-S4ME6)." Near line 750: "Why a turn ended."
- `crates/farhelm-proto/src/lib.rs` (near line 301) names the pinned test. Rename it with the test, and add the new
  version's sentence to that test's doc comment.
- `acp.rs`: near line 75, "the open turn ending as superseded"; near line 3431, "it ends as superseded in this same
  step"; near line 3484, "never as superseded".
- `acp.rs`, on `finished_at_ms` in `end_turn`: "This includes a local cancel. A superseded turn never has a finish time
  (R-MG4R6)."
- `crates/gui/farhelm-gui/src/direct_agent/transcript/work.rs` (near line 368), on `ends_empty`: replace "An agent that
  takes prompts during a turn may still be working on what the turn was about, and nothing in the stream says whether it
  is (R-P2FZ3)." with "In a conversation saved before overtaken turns had an ending of their own, such a turn may be one
  the prompt overtook (R-P2FZ3)." Near line 852: "Older hosts ended the first turn as finished".
- `crates/farhelm/tests/e2e/direct_agents.rs` (near line 1092, and the assertion message near line 1179): "ends as
  superseded".
- `docs/harness-drift-tests.md` (near line 45): "Farhelm ends the first turn as overtaken before that reply arrives".

## Scope reassessment

Before you implement a substantial departure from the outline, get a fresh-context review of it, at your own model and
effort. A new parser, registry, recovery protocol or compatibility layer can signal such a departure, and so can a new
mechanism that does the job of an existing one, or a generalization the outline did not plan. These are examples, not a
blacklist. Repeated corrective reviews of the same component also call for reassessing whether it is needed before
another repair round.

Give the reviewer the requirement sources above, the outline, the current diff and the proposed departure: what changed,
why it is necessary, and which simpler alternative you ruled out. Name a private findings file for it, and give it this
charter in full:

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

Reuse a review or delegation checkpoint that can already answer the question. Do not schedule periodic swarms or review
every helper. A close reuse-versus-duplication call that planning did not foresee is yours when every option stays
within the agreed scope: decide it after the reassessment and log it as a DECISION. A reviewer cannot authorize weaker
behavior or a wider scope. That falls under `## Unattended fallback`.

## PR discipline

- Build one linear stack with the `jjstack` skill. Its base is `main@origin` as step 6 of `plans/.agents/executing.md`,
  "Executing one plan", sets it up, or this plan's own open PRs on a resume. Never build on another plan's PRs.
- After step 6, stay on that base. Do not rebase onto `main@origin` between PRs or before delivery, whatever `main` does
  meanwhile. The landing monitor does that rebase. Note anything on `main` that affects the stack in the report.
- Bookmarks are `plan/chat-malformed-requests-and-transcript/<nn>-<short-name>`.
- PRs stay drafts. Never mark one ready, and never merge.
- A PR that needs correcting is restructured, not corrected on top. That includes this plan's open PRs from an earlier
  run. Code added in one PR and deleted in a later one means the stack should have been shaped differently.
- Before every push of a plan bookmark, follow step 9: run `queue status`, confirm the plan's line still carries your
  claim id, and push the records first.
- Never edit `plans/`. The plan's state moves only through the queue script.
- Never edit `website/src/content/docs/` or `scripts/docs-shots/`. The one docs page a code plan may touch,
  `custom-agent-contract.md`, is not affected by this work.
- Commit messages and PR titles follow `AGENTS.md`, "Conventional Commits". Fragments follow `AGENTS.md`, "Changelog
  fragments". Validation follows `AGENTS.md`, "Tests and validation", and the files it names. Follow those as they stand
  when you run.
- Slow builds and tests run where the maintainer's settings say (`plans/.agents/outside-files.md`, "The maintainer's
  settings").

## Review gate

Every PR gets one independent review before you finish it. This is an explicit demand for `opus` at `high` effort: a
single agent with a fresh context, which means it starts with none of this session's conversation. Launch it natively
when your harness can reach that model and effort, or else through `scode-harness-shellout`, whose own files own the
launch mechanics. Do not substitute another model or a lower effort, and do not turn the review into a swarm.

The reviewer has no other context, so its prompt carries:

- the root of the checkout you run in;
- the commit range or bookmark to review;
- the PR's part of this goal: its requirement sources, outline section and acceptance criteria;
- the file the findings go to, in your scratch directory;
- for a PR that changes tests or fixtures, the full text of `.agents/test-authoring.md`, as `AGENTS.md`, "Tests and
  validation", requires;
- this charter, in full:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address what it finds before moving on. Finish this gate, with its findings resolved, before launching the PR's
spec-compliance review, so that a code fix does not invalidate a finished spec review.

## The PR stack

Four PRs, in this order. Every spec edit goes in the PR whose code makes the old text false, with the exact text under
`## Spec compliance`. Because all four edit spec files, each gets the spec-compliance review of step 8 before the push
that first carries the edit.

Each PR amends work that no stable release had shipped at planning time, so it edits that work's fragment under
`releasing/changelog.d/` instead of adding a second entry:

| PR | Fragment                                                                              |
| -- | ------------------------------------------------------------------------------------- |
| 1  | `acp-permission-choices-shown-whole.md`                                               |
| 2  | `acp-damaged-message-recovers.md`                                                     |
| 3  | `reply-code-fences.md`; its "Blocks fenced with tildes are still not recognized" goes |
| 4  | `turn-complete.md`                                                                    |

If a stable release has taken a fragment by the time you build its PR, add a new `kind: fixed` fragment instead. The
settled release-note answer does not replace the fragments.

### PR 1: `plan/chat-malformed-requests-and-transcript/01-invalid-permission-choices`

`fix(supervisor): cancel chat permission requests with invalid choices`

- Code: outline section 1, and PR 1's comments.
- Specs: `R-2G0T3` (choices), `R-AE47K`, `R-PS4ZX`, `R-6A50T`, and the supervisor direct-agent and proto `HISTORY.md`
  files.
- Tests:
  - live cancellation for missing, null, empty and whitespace-only labels, and for missing, null, empty and duplicate
    answer IDs, each with its reason;
  - a saved unusable request, in format 9 and in an older format, keeps the conversation open and settles before the
    first viewer snapshot, so `/clear` and a prompt work at once;
  - a deferred adoption hides the request, refuses input while it is unsettled even after `deferred` clears, and settles
    once caught up, with held prompts released in order. The attach snapshot omits the request while the replayed
    transcript still holds its `PermissionRequested` event;
  - a core that caught up but has no room for a step hides the request, refuses input, and settles once room appears;
  - with a prompt held, an unusable saved request beside a usable one, and beside a waiting form: the prompt stays held
    until the other is answered;
  - a request the journal tail already withdrew is not cancelled twice;
  - an ended run queues no cancel, and `read_host_run` sends nothing;
  - `no_step_sends_more_than_the_declared_bound` covers 8 unusable requests with 16 held prompts.

### PR 2: `plan/chat-malformed-requests-and-transcript/02-damaged-request-id-order`

`fix(supervisor): recognize damaged chat requests regardless of id order`

- Code: outline section 2, and PR 2's comment.
- Specs: `R-2G0T3` (damaged messages), `R-GB1W8`, and the supervisor direct-agent `HISTORY.md`.
- Tests:
  - damaged permission and form requests with `id` after `params`: mid-turn with one Interrupt ending it, between turns
    past the stray-line cap, during startup and `session/load`, and dropped past 4 MiB;
  - a complete update followed by a second message or by other text counts as damaged;
  - an update over 4 MiB with text after it still only warns;
  - trailing JSON whitespace, a truncated update and an update with a lone surrogate stay ordinary, and
    `{"env":"dev"} starting` stays noise.

### PR 3: `plan/chat-malformed-requests-and-transcript/03-tilde-code-fences`

`fix(gui): recognize tilde code fences in chat replies`

- Code: outline section 3, and PR 3's comments.
- Review queue: this PR fixes `review_feedback_queue/one-line-code-fence-hides-reply-text.md` in full. Delete that file
  and its line in `review_feedback_queue/INDEX.md`, after reading `review_feedback_queue/AGENTS.md`. At planning time it
  had no `TRIAGE_OUTCOMES.md` entry.
- Specs: new test names in `enforced_by` only, for `R-Z6HX9`, `R-PW8TS` (the pipe table inside a tilde fence) and
  `R-Z072P` (the leading blank line inside one). No rule's meaning changes.
- Tests: verbatim render and copy, matching character and length, each fence kind inside the other, quoted tilde fences,
  literal `~~~cargo test~~~`, a leading blank line inside a tilde fence, and a pipe table inside one staying code.

### PR 4: `plan/chat-malformed-requests-and-transcript/04-overtaken-turns-truthful`

`fix: report overtaken chat turns truthfully`

- Code: outline section 4, and PR 4's comments.
- Specs: `R-MG4R6`, `R-7SXR6`, `R-S4ME6`, `R-P2FZ3`, `R-3WY57`, `R-F20D9`, the manifest of
  `crates/farhelm-proto/src/direct_agent/CONTRACT.md`, and history in `spec-lore/HISTORY.md`,
  `spec-lore/crates/farhelm-proto/HISTORY.md` and the supervisor and GUI direct-agent `HISTORY.md` files.
- **TODO.md: this is the last code PR, so it removes all four covered entries**, the ones quoted under
  `## Where the requirements come from`, with their plan assignments. Nothing is retained. Add no new entries.
- Tests:
  - every `StopReason` wire tag, through an exhaustive match so a later one cannot be added without a pinned tag, and
    `superseded` round-tripping with no `finished_at_ms`;
  - the supervisor emits `Superseded` with no finish time, updating the existing expectations in `acp/tests.rs` and
    `a_prompt_during_a_turn_goes_at_once_and_the_turns_commands_carry_over` in the end-to-end suite;
  - neutral counts, no `Worked for ...` or `Turn ...`, and tools that stay active even after the next turn ends
    normally;
  - in-place updates, live and after a reconnect, for a tool that completes and one that fails;
  - a thinking-only overtaken turn shows `Thinking details`, and an empty one shows no `Turn complete`;
  - a supplied finish time on `Superseded` is ignored, and an older saved turn recorded as `EndTurn` with a finish time
    and followed directly by a prompt still shows its time;
  - the count of new lines does not move when a superseded end and the next prompt's turn arrive, beyond the prompt
    itself (`R-Q76YA`).

### Checks this work is known to need

Choose validation per `AGENTS.md`, "Tests and validation", and `.agents/validation.md`. These apply by the nature of the
diff: `python3 -B scripts/spec-for check` on each PR, `python3 releasing/check-changelog.py format` for the fragments,
`python -B scripts/check-test-sleeps.py` with the interpreter `docs/test-sleep-check.md` prepares when Rust tests
change, and `python3 -B scripts/todo-picker.py check` once the TODO entries are gone. The warning wording is new
user-visible text, so step 11's user-facing text review applies.

Optional: a pointer note in `website/docs-notes.d/` may record that the Antigravity docs page still says a mid-turn
prompt ends the open turn "as finished". Do not edit the page.

## Unattended fallback

Nobody watches this conversation. Never ask the maintainer anything in it: no direct question, no harness question tool,
no approval or plan-mode prompt, no "should I also ...?" at the end of a turn, no menu of next steps, no turn that ends
waiting for a confirmation. That includes optional questions and offers of more work. Every fork goes one of two ways:

- **It is yours to decide.** Routine implementation forks within the agreed scope, and removing planner-invented
  machinery that turns out to be unnecessary while the requested behavior and the repository's constraints still hold.
  Take the option that best fits this plan, its Decisions and the specs, log a consequential one as a DECISION, and
  carry on.
- **It is a block.** A material scope expansion, a weakened guarantee, omitted required behavior, or a rule change that
  needs the maintainer and that `## Spec compliance` and the Decisions do not cover. A review finding or a log entry
  never authorizes one of these. Finish the independent authorized work first, then block per
  `plans/.agents/executing.md`, "Executing one plan", step 10. The block is the only way a question reaches the
  maintainer.

Things the maintainer should know, optional extras and possible follow-ups go into the report as statements, each
leftover with its reason. A small, obvious, unambiguous detail gets fixed in the owning PR instead (`plans/AGENTS.md`,
"Trivial fixes go in the work, not the report"). If a Decision reduces the scope, take the excluded code, tests and
gates out of the stack too.

## Done criterion

The goal is achieved when all four PRs exist as one linear stack of open drafts, each has passed its review gate, the
stack together meets the acceptance criteria, and the latest `## Decisions` entry, if there is one, is satisfied.
Merging is not part of it.

Then finish and close per `plans/.agents/executing.md`, "Executing one plan", steps 11 and 12. Delivering the report is
your closing step, not part of the goal.

## Spec compliance

The spec-compliance review ran at planning on the drafted plan. At execution it runs as `plans/.agents/executing.md`,
"Executing one plan", steps 8 (each PR that edits a spec file) and 11 (the whole stack before delivery), say. Whether a
fix needs another pass is decided by `.agents/spec-compliance-review.md`, "Repeating a review", and by nothing in this
file.

A rule change that this section does not list is a block if it needs the maintainer
(`.agents/spec-compliance-review.md`, "Rules that need the maintainer"). Any other unlisted rule change is an explicit
co-change, made in the same PR and reviewed on its merits. Verified local text and spec corrections do not restart
ordinary code review, scope reassessment or unaffected runtime checks.

### Approval basis

The maintainer authorized all spec updates that follow from this plan and accepted its defaults as proposed. That covers
every edit under `### Must change`. Each is marked:

- **Maintainer-confirmed**: the change needed the maintainer's explicit decision and has it, from that authorization.
  `R-2G0T3` governs permission approvals. `R-7SXR6` and `R-P2FZ3` replace part of what the maintainer confirmed on
  2026-12-10 and 2026-12-24, which item 4's request explicitly overrides.
- **Routine**: the edit follows directly from the settled behavior.

The `R-2G0T3` change only tightens the rule. More requests are cancelled, more damaged lines count as lost, and nothing
becomes approvable that was not before.

### Must change

Each PR also adds its new tests to `enforced_by` of the rules they check: `R-2G0T3`, `R-PS4ZX`, `R-AE47K` and `R-6A50T`
in PR 1; `R-2G0T3` and `R-GB1W8` in PR 2; `R-Z6HX9`, `R-PW8TS` and `R-Z072P` in PR 3; `R-MG4R6`, `R-S4ME6`, `R-7SXR6`,
`R-P2FZ3`, `R-3WY57` and `R-F20D9` in PR 4. The history text is under "History entries" below. No rule ID is added or
removed, so nothing is retired.

**`R-2G0T3`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`; PRs 1 and 2; maintainer-confirmed)

- Summary, PR 1. Current: "cancel oversize, unshowable, or lost-tool-state/gap-invalidated requests". New: "cancel
  oversize or unshowable requests, ones with a blank choice label or a missing, empty or duplicate agent answer ID (a
  saved one is hidden, then cancelled once adoption has caught up), and lost-tool-state/gap-invalidated requests".
- Summary, PR 2. Current: "counts as a gap unless it starts as a notification". New: "counts as a gap unless it counts
  as a notification (never a `session/request_permission` or `elicitation/create`, wherever its `id` is, nor a complete
  JSON object that the bytes Farhelm kept show followed by non-whitespace bytes on the same line)".
- Detail, overlong lines, PR 2. Current: "Unless its first bytes show a notification (a JSON-RPC message with a method
  and no ID ahead of its payload), it is handled as a gap". New: "Unless it counts as a notification, it is handled as a
  gap". Then add: "A line counts as a notification when its first bytes show a JSON-RPC message with a method and no ID
  ahead of its payload, unless the method is `session/request_permission` or `elicitation/create`, whose ID may follow
  the payload, or the bytes Farhelm kept of the line show a complete JSON object followed by non-whitespace bytes, which
  may be another message. Only the first bytes of a line dropped past 4 MiB are kept, so text after a longer update is
  not seen there, and the line still counts as a notification."
- Detail, damaged lines, PR 2. Current: "as a gap, unless its first bytes show a notification." New: "as a gap, unless
  it counts as a notification."
- Detail, cancelled requests, PR 1. Current: "an option whose wording is over 1 KiB,". New: the same, followed by "an
  option with a missing, empty or whitespace-only label, or with a missing, empty or duplicate agent answer ID,".
- Detail, restored requests, PR 1. Current: no text on this case. New, at the end of that paragraph: "A restored request
  from any format whose options fail the choice check is not offered even for refusal. The rest of the conversation
  stays open. Viewers are not shown the request, and it does not make the session read Waiting (R-N0Z5E). Once the
  adoption has caught up and there is room for the step (R-PS4ZX), it is answered cancelled with a warning, unless the
  agent has ended, and prompts that only it held back then go (R-S4ME6)."

**`R-PS4ZX`** (same file; PR 1; routine)

- Summary. Current: "refusing new input (except a retraction, which sends nothing, R-HCKBW) and pausing journal reads
  until drained (bounds and gaps in detail)". New: "refusing new input (except a retraction, which sends nothing,
  R-HCKBW) and pausing journal reads until drained; such input is refused too until restored permission requests with
  unusable choices are settled (R-2G0T3) (bounds and gaps in detail)".
- Detail paragraph 2. In the list of steps that can make messages, current: "the protocol's start". New: the same,
  followed by "settling restored permission requests with unusable choices". In the list of steps that release held
  prompts, current: "a permission answer". New: the same, followed by "cancelling such requests".
- Detail paragraph 3. Current: "Viewer input other than a retraction is refused while the output waits, so it cannot
  keep the record from draining." New: the same, followed by "It is refused too until restored permission requests with
  unusable choices are settled (R-2G0T3), so no input acts on a request viewers are not shown."

**`R-6A50T`** (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`; PR 1; routine)

- Detail paragraph 1. Current: "withholding approval if an older checkpoint cannot establish it (title alone, answered
  only as a refusal: R-2G0T3), every question still waiting". New: "withholding approval if an older checkpoint cannot
  establish it (title alone, answered only as a refusal: R-2G0T3) and leaving out a restored request whose choices are
  unusable until it is cancelled (R-2G0T3), every question still waiting".
- Summary unchanged. It says "pending requests with exact actions", not "every". The rest of the rule must be honored.

**`R-AE47K`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`; PR 1; routine)

- Detail, formats 3–8. Current: "which can then only be refused, with a warning (R-2G0T3)." New: "which can then only be
  refused, with a warning (R-2G0T3), except that a saved request from any format whose options fail R-2G0T3's choice
  check is hidden and cancelled instead, leaving the rest of the conversation open."
- Detail, formats 1–2. Current: "is offered and answered only as a refusal, with a warning saying why (R-2G0T3)". New:
  "is offered and answered only as a refusal, with a warning saying why (unless its options fail the choice check,
  R-2G0T3)".
- Summary unchanged.

**`R-GB1W8`** (same file; PR 2; routine)

- Detail paragraph 2. Current: "unless it starts as a notification". New: "unless it counts as a notification
  (R-2G0T3)".

**`R-S4ME6`** (same file; PR 4; routine)

- Summary. Current: "a prompt during a turn ends the open turn in the same step". New: "a prompt during a turn ends the
  open turn as superseded (with no `finished_at_ms`) in the same step".
- Detail paragraph 1. Current: "The open turn ends as finished (`end_turn`)". New: "The open turn ends as superseded
  (`superseded`, with no `finished_at_ms`)".
- Detail paragraph 2. Current: "not as finished under a newer prompt". New: "not as superseded under a newer prompt".

**`R-7SXR6`** (`CONTRACT/harness-antigravity.md`; PR 4; history in `spec-lore/HISTORY.md`; maintainer-confirmed)

- Summary. Current: "the prompt ends the open turn as finished". New: "the prompt ends the open turn as overtaken (not
  normally finished)".
- Detail unchanged.

**`R-MG4R6`** (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`; PR 4; history in
`spec-lore/crates/farhelm-proto/HISTORY.md`, since there is no direct-agent file there; routine)

- Detail paragraph 1. Current: "turns with a stop reason,". New: "turns with a stop reason (including `superseded` when
  a newer prompt overtakes an open turn),".
- Detail paragraph 5. Current: "`TurnUncertain` names the open turn whose continuity was lost. From then on the turn has
  no measurable duration. Even a live completion, cancellation or supersession leaves `TurnFinished.finished_at_ms`
  absent for that turn." New: "The supervisor ends an overtaken turn (`superseded`) itself, without waiting for the
  agent's answer, and always leaves `TurnFinished.finished_at_ms` absent, even live. `TurnUncertain` names an open turn
  whose continuity was lost; from then on the turn has no measurable duration, and even a live completion or
  cancellation leaves `TurnFinished.finished_at_ms` absent for that turn." The rest of the paragraph is unchanged.
- Summary unchanged.

**Manifest of `crates/farhelm-proto/src/direct_agent/CONTRACT.md`** (PR 4; routine)

- Current: `implements_rules = ["R-MC1DX"]`. New: `implements_rules = ["R-MC1DX", "R-7SXR6"]`. The `superseded` value is
  the only way that rule's new promise reaches a viewer, so a later change to this module has to be routed to it.

**`R-P2FZ3`** (`CONTRACT/direct-agents.md`; PR 4; history in `spec-lore/HISTORY.md`; maintainer-confirmed)

- Summary. Current last sentence: "Other endings and a lost connection say what happened." New: "An overtaken turn
  leaves no completion row, keeps neutral counts (or `Thinking details`) with no duration, keeps tools still running
  from it active rather than `unfinished`, and updates them in place as results arrive, across reconnects too.
  Cancelled, refused, limited or failed turns and a lost connection say what happened." The `Turn complete` clause stays
  word for word.
- Detail. Current: "It leaves none either when the next thing in the conversation, apart from a refusal of something the
  user sent, is another prompt. An agent that takes prompts during a turn may still be working on the first one then,
  and nothing says whether it is. So the row of a turn that really came to nothing goes as well once a prompt follows
  it. A cancelled, refused, limited or failed turn and a lost connection each say so in their own words." New: "It
  leaves none either when the next thing in the conversation, apart from a refusal of something the user sent, is
  another prompt, so older transcripts recorded before overtaken turns had their own end never show a false
  `Turn complete` there (an empty normal turn followed by a prompt loses its row as well). An overtaken turn (R-7SXR6)
  leaves no completion row at all, keeps neutral work counts (or `Thinking details`) with no completion duration, keeps
  tools still running from that earlier turn shown as active rather than labeled `unfinished`, and updates those tool
  rows in place as results arrive, including across reconnects. One saved before overtaken turns had an end of their own
  was recorded as a normal end and still reads as one, with its time. A cancelled, refused, limited or failed turn and a
  lost connection each say so in their own words."

**`R-3WY57`** (`CONTRACT/direct-agents.md`; PR 4; history in `spec-lore/HISTORY.md`; routine)

- Summary. Current: "Omit spans with lost continuity, unavailable starts, inverted completion times or tools first seen
  complete." New: "Omit the turn span of an overtaken turn, and spans with lost continuity, unavailable starts, inverted
  completion times or tools first seen complete."
- Detail. Current: "... and never how long the agent thought or its tools ran." New: the same, followed by "An overtaken
  turn (R-7SXR6) carries no frozen completion duration; tools still running from that turn keep their own live and
  frozen times."

**`R-F20D9`** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`; PR 4; history in the GUI direct-agent
`HISTORY.md`; routine)

- Summary. Current: "with narrow-width degradation (total -> ellipsize -> `N failed`)". New: the same, followed by "; an
  overtaken (`Superseded`) turn leaves no completion row, keeps counts (or `Thinking details`) with no duration, keeps
  still-running carried calls active rather than adding `N unfinished`, and updates them in place live and across
  reconnects". Keep "unless a prompt comes right after it".
- Detail paragraph 4. Current: "the counts stay as they are and any explicit stop row says how it ended." New: "the
  counts stay as they are; an overtaken (`Superseded`) turn draws no stop row, adds no `N unfinished`, keeps
  still-running carried calls active, and updates their rows in place live and across reconnects, while any other
  abnormal stop row says how the turn ended." The next sentence is unchanged.
- Detail paragraph 20. Current: "Nor does one that a prompt follows directly, since the agent may still be working on
  what the turn was about (R-P2FZ3)." New: "Nor does one that a prompt follows directly, so pre-upgrade saved
  transcripts where overtaken turns were recorded as normal ends stay quiet too (R-P2FZ3). An overtaken (`Superseded`)
  turn leaves no completion row."

**`R-Z6HX9`** and **`R-PW8TS`** (`CONTRACT/direct-agents.md`) and **`R-Z072P`**
(`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) (PR 3; routine)

- Rule text unchanged. New: the tilde-fence test names in `enforced_by`.

#### History entries

Date each with the PR's execution date. An entry for a maintainer-confirmed change also says that the maintainer
authorized it when this plan was planned (`R-SMCM7`).

- `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`:
  - PR 1 (R-2G0T3, R-AE47K, R-PS4ZX): a permission request with a blank choice label, or with a missing, empty or
    duplicate agent answer ID, is cancelled with a warning. A saved one is hidden and cancelled once the adoption has
    caught up, and new input is refused until then. Until now such a request was offered, and two choices sharing an
    answer ID could send the wrong one. Source: TODO "Cancel chat permission requests with blank choice labels or
    missing, empty, or duplicate answer IDs", plan `chat-malformed-requests-and-transcript`.
  - PR 2 (R-2G0T3, R-GB1W8): a damaged or overlong permission request or form counts as lost output wherever its ID is,
    and so does a complete update with visible text after it on the same line. This narrows the 2026-12-25 treatment of
    a damaged notification during a `session/load` replay: one with such text now fails the start. Source: TODO
    "Recognize damaged chat permission and form requests even when their ID follows the body", same plan.
  - PR 4 (R-S4ME6): a prompt during a turn ends the open turn as `superseded` with no finish time, where it ended as
    `end_turn`. Source: TODO "Report overtaken turns truthfully in the chat view", same plan.
- `spec-lore/crates/farhelm-proto/HISTORY.md`:
  - PR 1 (R-6A50T): a restored permission request with unusable choices is left out of the snapshot until it is
    cancelled. It is normally cancelled before any viewer attaches; an adoption whose output waits for room is served
    earlier. Source: same plan.
  - PR 4, under "Protocol changelog" (R-MG4R6, R-GHG95): the new version adds the `superseded` stop reason, which an
    older viewer cannot decode. Source: same plan.
- `spec-lore/HISTORY.md`, PR 4 (R-7SXR6, R-P2FZ3, R-3WY57): a turn that a newer prompt overtook is reported as overtaken
  instead of finished. Its work keeps plain counts and no completion time, and tools still running from it stay active.
  This supersedes "as finished" in the wording approved on 2026-12-10, and the part of the 2026-12-24 decision on
  `Turn complete` that left the stream unchanged. The rest of that decision stands: the row still goes whenever a prompt
  comes right after the turn, which also keeps conversations saved before this change from showing it falsely. Source:
  TODO "Report overtaken turns truthfully in the chat view", same plan.
- `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`, PR 4 (R-F20D9): an overtaken turn (`superseded`) draws
  no row, and its work group keeps its counts with no time and no `N unfinished`. The 2026-12-24 decision that
  `Turn complete` goes once a prompt follows still holds, and so does its effect on the count of new lines (R-Q76YA).
  Source: same plan.

### Must honor

- `CONTRACT/direct-agents.md`:
  - `R-N40W8`: requests show their exact action and choices, and unusable choices never reach the ask bar.
  - `R-YC4WY`: forms stay escaped, and withdraw when output is lost.
  - `R-ATSYP`: prompt queue order, mid-turn prompts and Interrupt keep their guarantees.
  - `R-RRTQ6`, `R-0HQSX`: an update or supervisor restart does not interrupt a live turn, and an ended agent keeps its
    transcript and is sent nothing.
  - `R-PW8TS`: pipe tables parse only outside code, tilde fences included, and streaming matches replay.
  - `R-TVR0D`, `R-0STE1`, `R-VVYHG`: escaped text, startup and lost-connection states, and gap notices stay as they are.
- `CONTRACT/harness-antigravity.md`: `R-CGZ9J`: Waiting shows only while a usable request or form waits.
- `CONTRACT/security.md`: `R-07RYQ`: host text outside terminals stays escaped.
- `CONTRACT/durability-and-upgrades.md`: `R-0776A`, `R-7H7DZ`, `R-HECB1`, `R-JS9B1`, `R-5V0X2`, `R-FZ8NX`, `R-7J8AC`,
  `R-W79B6`, `R-5CAC5`, `R-FT86W`: no cross-version shims, no lost session data and no raise of the upgrade floor.
- `CONTRACT/helm-connection.md`: `R-G9KB0`: no input acts on a request the user was not shown.
- `crates/farhelm-helm-client/CONTRACT.md`: `R-6TMK4`: an undecodable message is a protocol fault, so the new stop
  reason ships only with a protocol bump.
- `CONTRACT/global.md`: `R-BN9KY`, `R-0GZCQ`, `R-CZJE4`: untrusted agent input is handled defensively, failures are
  explained, and they stay in the affected session.
- Root `INTERNALS.md`:
  - `R-Y8JWQ`: a clean wire value and a routine bump.
  - `R-F64VS`, `R-4DGJ9`, `R-SMCM7`, `R-STXSN`: every contract citing a changed confirmed rule is reconciled in the same
    PR, and the history says which parts of the 2026-12-10 and 2026-12-24 decisions are superseded.
  - `R-3BX7G`, `R-6D400`, `R-ZM4W8`, `R-QMPWJ`: the four concern triggers answered "yes" below.
  - `R-K9N6P`, `R-48XTJ`, `R-7NVTN`: documented protocol methods only, no per-agent branches, no start-up sweep or lock.
- `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`:
  - `R-N0Z5E`: Running to Running across an overtaken turn, and no Waiting for a hidden request.
  - `R-HADPJ`: a readable checkpoint is not refused for a saved request's choices; hostile blobs still are.
  - `R-650Q4`: cancels and released prompts are checkpointed before they are sent, and none is sent twice.
  - `R-A6JEC`, `R-3CZP5`: ordinary damaged updates still only warn during a load; lost output still fails a start or a
    Guarded clear.
  - `R-FW5K0`: damaged lines are never quoted, and reused request IDs are still caught.
  - `R-BWGME`: `/clear` is never refused by naming a permission request nobody can see.
  - `R-ZE9PQ`, `R-HCKBW`, `R-D4659`, `R-ACCKR`: consistent snapshots, no answer to an unusable request, one Interrupt
    ending an uncertain turn, and held prompts released in order, only once nothing else holds them.
- `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`:
  - `R-05KGH`, `R-K32D7`, `R-KMFRF`: settle before publishing, except for a core published because its output deferred
    or because it has no room for the step, and never before catching up.
  - `R-CR9TC`, `R-QNCX4`, `R-FTVTY`, `R-1PMHJ`, `R-BQ832`, `R-4TAK1`: layers, checkpoint timing, frozen state, host
    ownership, a read-only Restart inspection and an orderly stop.
- `crates/farhelm-proto/CONTRACT.md`: `R-GHG95`, `R-BHMV9`, `R-62WE3`, `R-AF6SM`, `R-KMQPJ`, `R-1RGP7`: the protocol
  crate's own rules, the version bump and its changelog among them.
- `crates/farhelm-proto/src/direct_agent/`: `R-W3HK1`, `R-6A50T`, `R-5B6V2`, `R-77XBE` (contract) and `R-BXCXR`
  (internals): frame shape, snapshot rules (`R-6A50T` apart from its edit above), stable call IDs, strict decoding with
  `PermissionRequest::validate` unchanged, and wire coverage tests.
- `crates/gui/farhelm-gui/src/direct_agent/`:
  - `R-48NJ4`, `R-67S0N` (contract): stream framing, and all text through `HostSentence`.
  - `R-A70GF` (contract): a prompt refused while a restored request is unsettled comes back with a reason and is never
    resent.
  - `R-Q76YA` (internals): unchanged, because `Turn complete` still goes when a prompt follows.
  - `R-DBDAA`, `R-Z072P`, `R-W4Y0S`, `R-9AFFA`, `R-K1HWE`, `R-NZ6AQ`, `R-NFHM0` (internals): stop targets, blank-line
    handling, folds, snapshot rebuilds, the GUI's own duplicate-choice guard, copying and links.
- `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`: `R-12H9H`: a hidden request does not mark a session waiting.
- `crates/farhelm-helm/src/sessions/CONTRACT.md`: `R-4DZA6`; `crates/agent-host/CONTRACT.md`: `R-02TNB`, `R-2EFTN`,
  `R-00SKY`; `SHARED/running-sessions.md`: `R-A2BX8`, `R-SNEXS`: the helm relay and the agent host stay opaque, and
  older running sessions stay readable.

### Planning checklist of concerns

- **`R-3BX7G`, supervisor wire: yes.** PR 4 adds a `StopReason` value and bumps the protocol. Opened the `farhelm-proto`
  contracts and internals, the helm `sessions` contract and the GUI direct-agent contract.
- **`R-6D400`, terminal and agent host wire: yes, for adoption and stored checkpoint contents only.** PR 1 settles a
  saved request at adoption, PR 2 classifies replayed lines differently, and PR 4 stores a new turn ending in checkpoint
  transcripts. Frames, client tags and the checkpoint format are unchanged. Read `crates/terminal-host/SPEC.md`, the
  terminal host, agent host, supervisor `hosts` and terminal emulator contracts, `SHARED/running-sessions.md` and part
  `durability-and-upgrades`.
- **`R-RDJKN`, release site and web: no.**
- **`R-ZM4W8`, persisted state: yes.** PR 1 changes how a saved request is settled, and PR 4 writes a new value into the
  tolerant transcript. There is no format or schema change. Opened the supervisor and proto direct-agent contracts.
- **`R-QMPWJ`, running sessions: yes.** An older build can hand over a checkpoint with an unusable saved request, or
  with overtaken turns recorded as normal ends. Opened `SHARED/running-sessions.md`, the agent-host contract and the
  supervisor direct-agent contract.
- **`R-C5698`, installer and updater layout: no.**
- **Does an older or newer component see something different (wire, format, a field's meaning or default): yes,** as
  above. Golden checkpoints stay valid.
- **Does what survives a restart or an update change: yes,** as above.
- **Installer, Mac bundle, release site: no.**
- **The CLI agents are taught, or what an agent sees in its terminal: no.**
- **Outbound connection, credential flow, trust decision or destructive action: yes, for a trust decision, tightening
  only.** Opened `CONTRACT/global.md` and `R-2G0T3`. No outbound connection, credential flow or destructive action is
  added.
- **Per-agent or per-provider branch outside the mapped places: no.**

## Release note

No release note needed.
