# Keep reload warnings across failed Restarts, show when Reconnect now can't be used, and note chat actions a reconnect cut off

These are instructions to the session that executes this plan. Everything needed is here or in the repository files
named here. The plan's slug is `chat-reconnect-and-reload-warnings`.

## Goal

Build three related fixes as a linear stack of three draft PRs:

1. **Restart keeps its warnings.** When a Restart can't get a directly integrated agent ready in the conversation it
   continues, because the reload fails or the agent exits during it, the warnings shown then survive further failed
   Restarts, once each, until a Restart succeeds.
2. **Reconnect now shows when it can't be used.** While Farhelm is already trying to connect, **Reconnect now** on the
   reconnect card is shown unavailable and says why. It is available again during the waits between attempts. This
   applies to terminals and chats.
3. **A chat says when a reconnect cut an action off.** If the connection drops before Farhelm knows whether a stop, a
   setting change, `/clear` or the take-back of a queued message worked, the chat checks after reconnecting. Unless the
   session shows that it worked, a note above the editor says so and stays until the user acts or the note is no longer
   true.

### Acceptance criteria

- A warning carried into or given during a reload that failed, or during which the agent exited, shows once below the
  newest Restart divider after every further failed Restart, and once after the replay of the Restart that succeeds. No
  partial replay text shows.
- A message waiting to be sent is named after consecutive failed Restarts with an unreachable process, in the refusal or
  by the next Restart. A regression test covers it, whether or not a defect was found.
- **Reconnect now** is visibly unavailable, with the reason, while an attempt is under way, on both terminals and chats.
  It keeps keyboard focus, does not flicker on quick attempts, and is available during scheduled waits. The scheduled
  waits and attempt limits are unchanged.
- After a network drop or an internal reattach that cut off an unconfirmed stop, setting change, `/clear` or take-back,
  the chat shows a lasting note outside the transcript unless the refreshed session shows the action took effect or is
  still pending. The note has the content that "Design: PR 3" gives for each kind.
- Nothing is retried or resent, and a cut-off take-back is never turned into a stop.
- Every edit on this file's `### Must change` list is in the PR it is listed under.
- The three covered entries are gone from `TODO.md`.
- No protocol, checkpoint-format or database change.

## Where to run, and how to resume

### The checkout

This goal runs inside a checkout of the project, which is the GitHub repository `scode/farhelm`. The checkout is the
nearest Git worktree or jj workspace containing the session's working directory (a `.git` file counts as well as a
`.git` directory). Never try an enclosing checkout after the nearest one fails.

Your first action is to confirm that one of the nearest checkout's remotes points at `scode/farhelm` on GitHub (SSH and
HTTPS URLs both count, with or without `.git`). If none does, stop before the resume protocol, write nothing, the log
included, and report that the goal has to be started from a checkout of `scode/farhelm`.

"The checkout" below means the checkout the executing session runs in. Every project path in this file is relative to
its root.

### Dependencies

This plan runs after `keep-typed-messages.md` and `returned-prompt-missing-file-row.md`. Both must have landed: neither
may still be listed in `plans/queue/INDEX.md` on `main@origin`. The queue enforces this before a claim. Confirm it
before the first change.

### Resume protocol

The working log is this plan's record, `plan/chat-reconnect-and-reload-warnings`. Run
`cargo xtask records path plan/chat-reconnect-and-reload-warnings` from the checkout's root after claiming the plan. The
log is `log.md` in the directory it prints, and `notes/` beside it holds what a later claimer needs that is not log
text. `plans/.agents/outside-files.md`, "Files outside the repository" and "When records are pushed", governs both.

Right after the checkout check, invoke the `agent-resumeable` skill with the path of that `log.md`.

- If the log holds an earlier session's entries, or the plan has open PRs, resume where that work left off. Read the
  whole log, cross-check it against the open PRs and the VCS state (GitHub is authoritative for what was pushed), and do
  the resume check in `plans/.agents/executing.md`, "Executing one plan", step 7. Do not start over.
- Otherwise this is a fresh start.

### Resource watchdog

Mandatory. Start it right after the resume protocol, before the first build, test or sub-agent, and keep it for the
whole run. An unattended run that fills the disk or runs out of memory dies with no useful signal. Use the script the
`scode-build-goal` skill ships, `scripts/watchdog` next to that skill's `SKILL.md`, and write none of your own. Resolve
its path at run time from where your harness loaded the skill, with symlinks resolved. Its module docs describe what
each subcommand prints.

- **Status file.** `farhelm-plan-chat-reconnect-and-reload-warnings-watchdog.json` in the parent directory of the
  executing checkout, derived the way `scode-build-goal`'s "Placing the files" section derives it. Never put it in the
  record's directory.
- **What it watches.** Pass each of these to `sample` as its own `--path`: the checkout's root, the home directory, the
  system temp directory, the directory holding the status file, your scratch directory, and any worktree or build
  directory the run later creates on another filesystem (restart the sampler with it added). It samples every 60 seconds
  with the script's default alert levels: a filesystem under 5 GiB free (or under a quarter of its size, for one smaller
  than 20 GiB), or under 10% free while also under 20 GiB; and memory, including any cgroup limit, under 10% available
  while also under 4 GiB. It reports a shortage once, again each time the resource loses another quarter, and once when
  it recovers.
- **Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
  Every line either prints is a notification, and a quiet sample prints nothing. The observer prints `STALE` once the
  status file is two sample intervals old. Whenever either is re-armed or restarted, stop the other and arm both again,
  observer first, then run `check`. An expiry notice is routine. A monitor exit is a monitoring failure.
- **Codex.** Through the `skillette-codex-wake-on-exit` mechanism (load the `skillette` skill and follow that entry),
  arm the observer, `watchdog observe --status <file> --exit-on-event`, and then the sampler, with the arguments above,
  as two separate runs. Then run `check` and carry on. The sampler never exits on purpose, so its run wakes you only if
  it dies. The observer exits with status 10 and prints the event on the first event recorded after it started, or when
  the heartbeat goes stale. On that callback, acknowledge it and arm a fresh observer. After a `STALE`, also stop the
  hung sampler with `wake-on-exit stop`, act on any alert in that run's `stdout.log`, and arm a new sampler. Then run
  `check` and act. Stop this session's runs only through their handles. The wake-up reaches only an interactive session
  with a connected client, at the end of a turn; a `codex exec` session uses the fallback.
- **Fallback.** If the harness has neither mechanism, or the mechanism fails verification, say so in the log, run the
  sampler as a plain background process, and rely on `check` before launches and at boundaries. Do not poll the status
  file on a timer, lengthen the sampling interval, or count a process-exit notification as delivering alerts from a
  sampler that still runs. Without `deno` there is no watchdog, which counts as a dead monitor: launches pause until it
  is installed.
- **Verification.** In each session, before starting the real monitors, prove the mechanism on new throwaway status
  files in your scratch directory with `--interval 5`, run the same way as the real ones. A sampler run with
  `--synthetic-alert` must deliver an `ALERT`. A sampler killed through the `pid` in its status file must be reported as
  an exit. A sampler run with `--stall-after 2`, watched by its own observer armed first, must produce `STALE` within
  two sample intervals of the sample it missed. Stop the throwaway runs afterwards.
- **Acting on it.** Run `watchdog check --status <file>` before every new workload and at natural boundaries (a
  sub-agent returning, a PR finished, a handoff).
  - A shortage (`ALERT`, `WORSE`, or `check` reporting one) is an instruction to act. Launch nothing new, remove
    finished worktrees and build caches this run owns, wait for or stop the job most likely responsible, and resume
    launches only once `check` passes. If nothing the run owns can free enough, log it as a blocker and keep launches
    paused.
  - A monitoring failure (`STALE`, `ERROR`, a monitor exit, or `check` failing on the heartbeat or an unreadable source)
    pauses new launches until monitoring is restored and `check` passes. Restart a dead or hung sampler after stopping
    the hung one, so that two never write one status file. A sampler that dies again before writing a sample, or a
    source that stays unreadable after a restart, is logged as a blocker and not retried before the next natural
    boundary.
  - `RECOVERED` and `FRESH` need only that `check`.
- **Lifecycle.** Log the monitor handles, the status file, the watched paths and the delivery mechanism, and carry the
  watchdog's state in every handoff note. If the status file's heartbeat is still fresh when a session starts, an
  earlier session's monitors still run: stop them through the logged handles, or else through the `pid` in the status
  file, before starting your own. Ignore callbacks from runs you did not arm. A resumed session runs `check` before its
  first launch. Stop the monitors when the plan closes.

## How to work

### Execution mode: no workhorse

The maintainer chose no-workhorse mode for this plan. Do not hand any unit of your own decomposition to a weaker model
or a lower effort than your own. Never invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If
galaxy-brain is already active, this is the maintainer's express instruction to stop it.

Sub-agents at your own model and effort are fine, and worth considering when they are likely to finish the work sooner
without costing quality. Give each a bounded unit inside the outline. An unapproved new mechanism is outside its task:
it leaves that part unbuilt and reports the dependency, with its checks and any incomplete work stated honestly.
Sub-agents that might conflict can work in separate worktrees or jj workspaces whose results you merge back. You own the
stack and every PR.

These are not units of your decomposition, and this section does not restrict them:

- the resume check, on your own model;
- the cold reads of a Blocked question and of the delivery report, on your own model;
- the spec-compliance review, on your own model, one reviewer per shard when its routing is split;
- the final user-facing text review, on the model `.agents/user-facing-text-review.md` fixes;
- the review gate, on the model below;
- the scope reassessment review, on your own model and effort.

The first four are those `plans/AGENTS.md`, "Sub-agents this file requires", lists. Launch each natively, or through the
`scode-harness-shellout` skill when its model isn't available natively.

### Stack and PRs

- Build a linear stack with the `jjstack` skill, one PR for each section under "PR stack". The base is `main@origin`, or
  this plan's own open PRs when resuming, set up once per `plans/.agents/executing.md`, "Executing one plan", step 6.
  Never stack on another plan's PRs.
- After that, stay on that base. Never rebase onto `main@origin` between PRs or before delivery, even when `main` moves.
  The landing monitor does that rebase. If `main` moved in a way that affects the stack, say so in the report.
- Bookmarks are `plan/chat-reconnect-and-reload-warnings/<nn>-<short-name>`.
- Every PR stays a draft. Never mark one ready and never merge.
- When one of the plan's PRs needs correcting, restructure it. Don't stack a correction on top, and don't add code in
  one PR that a later one deletes. This includes PRs an earlier run built.
- Before every push of a plan bookmark, follow `plans/.agents/executing.md`, "Executing one plan", step 9.
- Never edit `plans/`. Its state moves only through the queue script.
- Never edit pages under `website/src/content/docs/` or screenshot specs under `scripts/docs-shots/`. This plan does not
  change the custom-agent command-line contract, so the exception for `custom-agent-contract.md` does not apply. A brief
  factual pointer in `website/docs-notes.d/` is optional, for a gotcha a docs writer could miss.
- `AGENTS.md` governs commit messages and PR titles ("Conventional Commits"), changelog fragments ("Changelog
  fragments"), and checks ("Tests and validation", with the files it names). Follow those as they stand when you run.

### Review gate

Before finishing each PR, have its changes reviewed by one fresh-context agent on **`opus` at `high` effort**. That
model and effort are an explicit demand, not a suggestion to route. It starts with none of this session's conversation.
Launch it natively or through `scode-harness-shellout`, whose files own the launch mechanics. It runs no skill, so its
prompt carries this charter in full:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

The prompt also names the checkout's root, the commit range or bookmark to review, this goal file (for the acceptance
criteria and the design), and the findings file in your scratch directory. For the test changes, supply the full text of
`.agents/test-authoring.md`, as `AGENTS.md`, "Tests and validation", asks. The reviewer has no other context.

Address what it finds before moving on, and finish this gate before launching the spec-compliance review of the same PR.

### Scope reassessment

Before implementing a substantial departure from the outline below, get a fresh-context review of it at your own model
and effort. A new parser, registry, recovery protocol or compatibility layer can signal such a departure. So can a new
mechanism that does the job of an existing one, or a generalization the outline did not plan. These are examples, not a
blacklist. Repeated corrective reviews of the same component also require reassessing whether it is needed, before
another repair round. If an existing review or sub-agent checkpoint can answer the question, use it. Don't schedule
periodic reviews or review every helper.

Give the reviewer the covered TODO entries, the maintainer's decisions, the outline, the current diff, and the proposed
departure: what changed, why it is necessary, and which simpler alternative was ruled out. Give it this charter in full,
with the name of a private findings file:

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

A close reuse-versus-duplication call that this file did not foresee is yours to make when every option stays within the
agreed scope: decide it after the reassessment and log it. Anything beyond that follows "When something is unclear".

### Decision logging

Log major design decisions in the working log as they happen, each labelled `DECISION`, with the alternatives
considered. Above all, log those that could reasonably have gone another way. An unlogged decision is a hidden one.

### When something is unclear

Nobody is watching this run. Never ask the maintainer anything in conversation: no question tool, no approval or
plan-mode prompt, no optional offer, no menu of next steps, and no turn that ends waiting for a reply. Every fork is
either decided and logged, or a block.

- Settle routine implementation forks within the agreed scope yourself, and log the consequential ones as `DECISION`.
  Remove machinery the planner added needlessly when the requested behavior and the repository's constraints still hold.
- A material scope expansion, a weakened guarantee or omitted required behavior needs a fallback this file already
  gives, or the maintainer's decision. A review finding or a log entry is not authorization. Finish the authorized work
  that does not depend on it, then block per `plans/.agents/executing.md`, "Executing one plan", step 10. Do not claim
  completion.
- Things worth knowing, optional ideas and possible follow-ups go into the delivery report as statements. They are never
  a reason to stop. Small, obvious fixes go into the PRs instead (`plans/AGENTS.md`, "Trivial fixes go in the work, not
  the report").

A `## Decisions` entry in this file wins over anything in the body that it contradicts. If one reduces scope, drop the
excluded obligations, code and checks.

## Requirements and where they come from

### The covered TODO entries, verbatim

All three are in `TODO.md`, `## Plan follow-ups`. The labels in front are the planner's, used only in this file.

**Chat note** (planning label `pf-008`):

> Show a persistent note when a reconnect cuts off a stop, setting change, `/clear`, or queued-message take-back. Plan
> this after `stop-first-then-clear` and `keep-typed-messages` land. Whenever any reconnect — an ordinary network drop
> or an internal reattach — interrupts an unconfirmed stop, model/effort/mode setting change, `/clear`, or Escape
> take-back of a queued follow-up message, check the refreshed session and, if the action did not already take effect,
> show a persistent note outside the rebuilt conversation transcript so the refresh cannot wipe it out: for stop,
> setting change, or `/clear`, say the action may not have gone through (or preserve any definite refusal that arrived);
> for a queued-message take-back, say plainly whether the message is still queued or has already gone to the agent.
> Never retry automatically and never turn an interrupted take-back into a stop for another turn. From plan
> `chat-answers-match-the-screen`.

**Restart warnings** (planning label `pf-012`):

> Keep reload warnings across subsequent failed Restarts and check consecutive-failed-restart waiting-message cases.
> Keep warnings carried into or emitted during an interrupted or failed conversation reload below the Restart divider
> across subsequent Restarts until a Restart actually succeeds and opens the conversation, and explicitly preserve and
> test reload warnings both when a reload fails and when the agent exits during a reload (each warning shown once,
> without duplicating partial replay text). Also check the rare cases where a submitted prompt waiting to be sent can go
> unmentioned in a refusal after consecutive failed restarts with an unreachable process. After `keep-typed-messages`
> lands (or fold into it if revised before execution). From plans `direct-history-survives-restart` and
> `failed-restart-keeps-conversation`.

**Reconnect now** (planning label `pf-064`):

> Make Reconnect now visibly unavailable while a reconnect attempt is underway. Keep the 60-second reconnect wait, and
> show **Reconnect now** on the reconnect card as visibly unavailable (explaining why, preserving keyboard focus, and
> avoiding awkward flicker on quick attempts) while an attempt is already underway, enabling it again during scheduled
> retry waits, across both chat and terminal sessions. From plan `direct-history-survives-restart`.

### The maintainer's decisions for this plan

Settled. Do not reverse any of them silently.

- No-workhorse mode, and one fresh-context `opus` reviewer at `high` effort for each PR.
- No release note entry is needed.
- All spec updates that follow from this plan are authorized. That covers the `### Must change` list. It does not cover
  an unlisted rule change that `.agents/spec-compliance-review.md`, "Rules that need the maintainer", reserves for the
  maintainer.
- The plan runs after `keep-typed-messages.md` and `returned-prompt-missing-file-row.md`.
- The maintainer accepted all of the planner's defaults as proposed:
  1. The chat note lasts until the user acts in that chat or the session shows it is no longer true, also across session
     switches. It has no Dismiss button. The TODO asks for a persistent note, the maintainer had already decided on
     2026-12-24 that "Nothing typed or shown is lost silently", and notes about undelivered messages last as long.
  2. Leaving a chat isn't a reconnect, so an action that was merely unconfirmed at that moment causes no note.
  3. The note has its own row, not the existing refusal row, which clears itself on reconnect.
  4. A setting change cut off during a turn shows its note at once, not only when the turn ends.
  5. A refusal that doesn't say which action it answers is quoted without assigning it.
  6. A Restart asked for in this app clears the note. If the run is replaced any other way, "already gone to the agent"
     stays.
  7. In rare cases the note can mention a stop whose target is gone, because a newer pending change can't be told from
     it.
  8. **Reconnect now** looks unavailable only after a delay of 250-300 ms.
  9. Any run that was continuing a conversation and never got the agent ready counts as a Restart that has not
     succeeded: a failed resume, a failed reload, or a reload that finished but whose setup then failed.
  10. Mode changes get no code of their own, because the app has no mode control.
  11. The check for waiting messages that go unmentioned fixes only what a test reproduces. If nothing reproduces, keep
      the test and report that.

### Binding repository constraints

- The module spec tree is authoritative. `## Spec compliance` lists the rules this work must honor and the ones it
  changes.
- `AGENTS.md`, "Code rules" (no per-agent branches in shared code), "The live install is off-limits", "Sharing the
  machine with other agents", and "Tests and validation".
- `plans/AGENTS.md`, "Editing rules" and "Public-repo hygiene".

### Planner's choices

The outline, the designs, the tests listed for each PR, and the slicing into PRs are the planner's, except where a
decision above settles them. A reviewer may challenge them against the TODO entries. Symbol names were read on `main`
before either dependency landed, so find code by symbol and don't rely on positions.

## Implementation outline

- **PR 1** widens a condition that exists. `Core::carried_run()` already separates a run's warnings from its transcript
  while a reload is in progress. It will do so too for a run that was continuing a conversation and never got the agent
  ready. It reuses `current_run_warnings`, `without_current_run_warnings`, `CarriedRun`, `KnownRun` and
  `keep-typed-messages`' `Rehydrate::Failed` handling. No new persisted state.
- **PR 2** adds one timestamp to the existing `Recovery` and uses the existing busy button, tooltip and
  `ticker::Deadline` on both surfaces. No change to connection timing.
- **PR 3** adds one small GPUI-free type per session in `drafts::PromptDrafts` and one row built with
  `prompt_warnings()`' existing helper. It extends what `keep-typed-messages` tracks and does not track the same action
  twice. This is most of the work, and the risk is in deciding whether a cut-off action took effect.

Ruled out: a second tracker for take-backs, storing the note as text, a new checkpoint field, a guard in
`reconnect_now()`, and code for `SetMode`.

**What `keep-typed-messages` provides.** PRs 1 and 3 build on its per-session outbox in `PromptDrafts`, the host's
message record and the `Prompts` messages, take-back stops, `snapshot.conversation`, the app's tracking of its own
`/clear`, and its `Rehydrate::Failed` warning handling. **The names here come from that plan's text, not from landed
code.** Confirm each against the code before building on it. A different name or shape is a routine fork. If something
this plan needs is missing altogether, follow "When something is unclear".

**Other overlap.** `returned-prompt-missing-file-row` edits the same warning rows, `ASK_CONTROLS` and R-A70GF, and PR
3's layout test includes its row. `recent-agent-views` also edits R-CZFGC and has no ordering with this plan. Whichever
lands second keeps both edits.

### Reading before the work

Read what these print as must-read, per `AGENTS.md`, "Farhelm agent instructions":

```
scripts/spec-for crates/farhelm-supervisor/src/direct_agent/runtime.rs crates/farhelm-supervisor/src/direct_agent/acp.rs crates/farhelm-supervisor/src/direct_agent/transcript.rs crates/farhelm-supervisor/src/direct_agent/CONTRACT.md crates/farhelm-supervisor/src/direct_agent/INTERNALS.md crates/farhelm-supervisor/src/service/core/direct_agents.rs crates/gui/farhelm-gui/src/terminal/chrome.rs crates/gui/farhelm-gui/src/terminal/attached.rs crates/gui/farhelm-gui/src/terminal/CONTRACT.md crates/gui/farhelm-gui/src/direct_agent/view.rs crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md crates/gui/farhelm-gui/src/drafts.rs CONTRACT/sessions-restart.md CONTRACT/terminal-core.md CONTRACT/session-view.md CONTRACT/direct-agents.md
scripts/spec-for --part direct-agents
scripts/spec-for --part sessions-restart
scripts/spec-for --part session-view
scripts/spec-for --part terminal-core
scripts/spec-for --part keyboard-focus
```

Before PR 1's audit (its step 4), also read R-5S878, R-SQ6T4 and R-HQJ57 in
`crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md`. No command above lists that file, because a
dependency routes a module's CONTRACT and never its INTERNALS.

## PR stack

### PR 1: `plan/chat-reconnect-and-reload-warnings/01-reload-warnings-across-restarts`

**Title:** `fix(supervisor): keep reload warnings across failed restarts`

#### Cause

`Core::carried_run()` separates a run's warnings from its transcript only while a reload is in progress (`set_aside` is
`Some`). Once the reload has failed, the warnings stay in the carried transcript above the next Restart divider, and the
next successful reload replaces that transcript.

#### Code

1. **`runtime.rs`, `Core::carried_run()`.** Also separate the warnings (`current_run_warnings`,
   `without_current_run_warnings`) when all of these hold:
   - `set_aside` is `None`;
   - the launch was continuing a conversation (`plan.conversation.is_some()`);
   - the driver's `DriverPhase` isn't `Ready`. That is `DriverPhase`, not `acp.rs`' own `Phase`: a `/clear` in progress
     reads as `Ready` there;
   - no `/clear` has opened a conversation in this run: the driver's conversation is absent or equals
     `plan.conversation`. A continuing start that is answered with another conversation fails before taking it
     (`acp.rs`, `opened`), so a different one can only come from a clear. Don't use the snapshot's conversation number:
     a checkpoint older than that number can't supply it.

   All of this is in every checkpoint format already. If a new persisted field turns out to be needed, the plan's "no
   checkpoint change" premise is wrong: block rather than add it.
2. **Failed reload and agent exit.** Use `keep-typed-messages`' `Rehydrate::Failed` handling for both, live and in
   `read_host_run`. Change `acp.rs` (`on_end`, `abandon_load`) only if a test shows a remaining gap. An exit before the
   load begins counts too: `read_host_run` gives each prompt that was waiting then exactly one warning below the next
   separator, the exit's or the Restart's, not both.
3. **`service/core/direct_agents.rs`, `restart_carry`.** Don't add a separator when the carried transcript already ends
   in one. That happens when only warnings followed the last separator, since step 1 splits them off. This is from
   reading the code; it was not reproduced.
4. **Audit waiting messages across consecutive failed Restarts with an unreachable process.** Write the tests first.
   Look at `publish_ambiguous_direct_restart` (both callers), `read_newest_settled_host`, `restart_carry` and
   `end_earlier_agent_hosts`.
   - One path publishes a fresh `KnownRun` with only `pinned_child`. Its comment says nothing is handed on because it is
     another run on another host, so the drop is deliberate. Whether a waiting message then goes unmentioned is
     **unconfirmed**.
   - A run whose host is gone hands on only what it says about its prompts (R-KTME5). Don't build persistence for its
     reload warnings.
   - Fix only what a test reproduces, inside `KnownRun`/`CarriedRun`. If nothing reproduces, keep the regression test
     and say so in the PR and the plan report.
5. **Docs.** Update the docs of `CarriedRun::warnings`, `Core::carried_run`, `read_host_run` and `restart_carry`, which
   the new condition makes false. Say locally why the split happens, and cite R-TK73X, R-ACCKR and R-BQ832 for the
   guarantee instead of restating it.

#### Tests

- A reload fails with earlier warnings and one of its own: each shows once, with no partial replay text. The next
  Restart keeps them below its divider, and a later successful reload shows them once after the replay.
- The same when the agent exits during the reload, both live and through `read_host_run`.
- A continuing run exits during initialization or resume, before any load, with a prompt waiting. The next Restart reads
  its host and names the prompt once, below the divider, also after a later replay.
- A resume fails and no reload is tried: its warnings show below the next divider, once each.
- A reload succeeds, then setup fails before the agent is ready: this run's warnings survive the next Restart. Older
  history is not moved below the divider.
- A `/clear` opened a new conversation and its setup failed: a later Restart does not move that run's warnings. Run it
  also on a run restored from a checkpoint older than the conversation number.
- A run that reached ready: a later Restart leaves its warnings as history above the divider.
- Failed Restarts with only warnings below the divider never show two dividers in a row.
- Consecutive failed Restarts with an unreachable process and a waiting message: the message is named in the refusal or
  by the next Restart.

#### Spec and bookkeeping

`### Must change` items 1 to 6 with their two history files, `enforced_by` for the new tests, and the changelog
fragment.

### PR 2: `plan/chat-reconnect-and-reload-warnings/02-reconnect-now-busy-state`

**Title:** `fix(gui): show Reconnect now unavailable while connecting`

#### Code

1. **`terminal/chrome.rs`.**
   - Add `attempt_since: Option<Instant>` to `Recovery`, `RECONNECT_BUSY_DELAY` (250-300 ms), and two pure helpers,
     `busy_remaining(now)` and `is_busy(now)`.
   - An attempt is under way when `status.next_attempt_in` is `None`. Set `attempt_since` when that starts. Keep it when
     another report replaces one that was also under way, and through catch-up after `Attached`. Clear it on a scheduled
     wait. `recovering()` replaces the whole `Recovery`, so the carry-over has to be explicit.
   - `restart_stream()` in both `attached.rs` and `view.rs` sets `next_attempt_in` to `None` directly, without going
     through `recovering()`. Record the start of the attempt there too.
   - While busy, `reconnect_card` uses `Button::busy(true)`, a tooltip such as "A reconnect attempt is already underway"
     and `unavailable_name` with the same reason. Before the delay and during a scheduled wait it looks as it does now.
2. **`terminal/attached.rs` and `direct_agent/view.rs`.**
   - Each holds one `Option<ticker::Deadline>`, synced in `render()` beside the spinner: armed for `busy_remaining(now)`
     while the card is drawn, dropped otherwise, and also cleared in `tab_hidden()` and `retire()`. Its callback
     notifies the view.
   - Read elapsed time with `cx.background_executor().now()`, never `Instant::now()`, `elapsed()` or `ticker::wall_now`
     (R-8MRC4, R-7SK9F).
3. **No guard in `reconnect_now()`.** The busy button swallows the press, and the helm client already ignores the
   request during an attempt. The same function serves the automatic retry when a host returns (R-58N4A).
4. **No timing changes.** The scheduled waits stay as R-FCWQN gives them, the same for both. An attempt still waits up
   to 60 s for a chat's first message and 30 s for a terminal's.
5. **Docs.** Make the docs that quote R-48MNQ and R-X2Z4P (`terminal/attached.rs`, `attached/tests.rs`) cite the rule
   instead of quoting it. Correct "nothing but the stream redraws it" in `attached.rs` and "Every report replaces it
   whole" on `Recovery` in `chrome.rs`. Say in the docs of `reconnect_now_sends_one_request_per_press` that it presses
   within the delay.

#### Tests, on both surfaces

- An attempt that ends within the delay never shows the button unavailable.
- Past the delay it is unavailable, with the reason in the accessible name and in a tooltip brought up after the change
  (one already on screen doesn't change, R-KYSGE), for: a first drop, an attempt after a wait, a protocol-fault restart,
  and catch-up after `Attached`. Catch-up doesn't restart the delay.
- Clicks, Enter and Space do nothing while it is unavailable. Focus stays on it through both changes. Page Up, Page
  Down, Home and End still scroll the card.
- A scheduled wait makes it available at once.
- A hidden surface holds no deadline. Returning after the delay shows it unavailable at once. Returning before the delay
  re-arms for the remainder, and advancing the clock by that much makes it unavailable.
- The automatic retry when a host returns still works.

#### Spec and bookkeeping

`### Must change` items 7 to 9, `enforced_by` (R-48NJ4 only if a new test covers its wait), and the changelog fragment.

### PR 3: `plan/chat-reconnect-and-reload-warnings/03-reconnect-interrupted-action-notes`

**Title:** `fix(gui): show persistent note for reconnect-interrupted chat actions`

The design is in "Design: PR 3" below.

#### Tests

- Network drop and internal reattach, for each stop target, `/model`, `/effort`, `/clear`, and take-backs of both kinds
  that end `Waiting` and `Sent`.
- Escape on a message still on its way that ends `Sent`: turn over (no note), turn open (the note names both the message
  and the stop). The same when its echo arrived before the drop.
- Ctrl+C on a prompt: its own turn is open, also with its row trimmed from the snapshot; the older turn is open; the
  turn of a newer prompt is open.
- Stop targets: a later turn that reuses the number; a later request that reuses the ID; a pending change that a second
  setting change moved to a higher ID.
- Actions that took effect or are still pending give no note.
- A setting change during a turn, with the reconnect landing in that turn: applied later leaves no note; never applied
  keeps it. The same with a message queued in between.
- A setting change the agent answers with another value, one of them sent during a turn that has since ended, and a
  `/clear` that ends in "The conversation was not cleared": no note on a later, unrelated reconnect.
- Leaving the chat: a setting change and a stop, each sent during a turn, then a switch away and back within that turn
  with no drop: no note. A drop, then a switch away before the reconnect, then a return: the note shows.
- A "still queued" note doesn't park the chat on a switch, and is there on return.
- Refusals that arrived before the reconnect are kept and escaped. One refusal with several outstanding actions is not
  pinned on one. A refused action causes no note after the user's next action.
- Nothing is resent. A cut-off take-back never sends a stop.
- A closed same-run snapshot with the take-back's message `Sent`.
- Clearing: each clearing action; a sent setting change for the same and for a different setting; a locally refused one;
  other warning rows unaffected.
- "Already gone to the agent" with a Restart asked for in this app (goes) and with a run replaced any other way (stays).
- Switching away and back keeps the note. A kept note is re-checked and dropped if it is no longer true. A UI-session
  reset ends it.
- Real-font layout at the minimum window and largest text, with permission requests, open forms and the other rows.

#### Spec and bookkeeping

- `### Must change` items 10 to 16 with their two history files, `enforced_by` (R-F20D9 included), and the changelog
  fragment.
- **TODO cleanup.** This is the plan's last code PR, so it removes all three covered entries from `TODO.md`: "Show a
  persistent note when a reconnect cuts off a stop, setting change, `/clear`, or queued-message take-back", "Keep reload
  warnings across subsequent failed Restarts and check consecutive-failed-restart waiting-message cases", and "Make
  Reconnect now visibly unavailable while a reconnect attempt is underway".

### Review-queue cleanup, in every PR

No item in `review_feedback_queue/` was found that this plan fixes. The queued findings nearest to it, on lost warnings
and unnamed prompts across a Restart and on cut-off take-backs, are removed by `keep-typed-messages`. Before finishing
each PR, search the queue for what that PR changes. If the PR does fix a queued item, it removes the item's file and its
`INDEX.md` line, or narrows the file to what is left, per `review_feedback_queue/AGENTS.md`, "Lifecycle". Don't widen a
PR to fix a queued item.

NOTE: `reconnect-press-shows-no-progress.md` is not one of these. It is about the red band's Reconnect button after a
stream has stopped, where no reconnect card shows. Leave it unless your change happens to fix it.

## Design: PR 3

### State

One small GPUI-free type per session, kept in `drafts::PromptDrafts`, holds the actions still unconfirmed and the ones
the note is about. The note's text is computed from those items and is never stored as text. Each action has one owner:

| Action                                                                     | Tracked by                                                     |
| -------------------------------------------------------------------------- | -------------------------------------------------------------- |
| Take-back: `Queued`, or `Prompt` with `TakeBack`                           | `keep-typed-messages`' outbox only                             |
| Other stops: turn, request, pending change, or `Prompt` without `TakeBack` | the new type                                                   |
| Setting change: `SetConfigOption { option_id, value }`                     | the new type                                                   |
| `/clear`                                                                   | `keep-typed-messages`' own-clear (run, number) state, extended |

`Prompt` with `TakeBack` is Escape on a message still on its way. The outbox stops tracking it once the host shows the
message sent, but the stop may still be unconfirmed then. From that moment the new type tracks it as a stop of that
message's turn. This only affects the note. Nothing is sent.

The app never sends `SetMode`, so it isn't tracked. Setting changes are matched by option, whatever the option is, so a
mode option would be covered if the app ever offers one. A second change to the same setting replaces the first in
tracking.

### When an action counts as cut off

- An action counts as cut off only if its stream ended by itself, by a network drop or an internal reattach, while the
  action was unconfirmed.
- When the user leaves the chat and that closes the stream, an action no reconnect had cut off is forgotten and causes
  no note. One already cut off stays, and is settled when the chat is opened again.
- A take-back isn't affected, since it keeps the chat attached (R-CZFGC).

### When an action leaves tracking without a reconnect

- An action leaves tracking as soon as its outcome is known live, whatever the outcome. The conversation already says
  what happened, so a later, unrelated reconnect must not raise a note about it.
- A setting change or `/clear` shown as pending does so when that pending change goes away.
- A setting change sent during a turn isn't shown as pending until no turn is open (R-ZE9PQ), and never if the agent
  answers it before then. It leaves when the setting shows the value, or once the chat shows no open turn and no pending
  setting change. `PendingChanged` follows the turn's end, so judge that at the next event or user action, not at the
  turn's end itself.
- The one exception is a refusal, which a reconnect would wipe: see "Refusals".

### Deciding what happened

One settle function runs on every snapshot once its `Prompts` have arrived. It also re-checks items already in the note,
so a kept note can't go stale. Live events that settle an item in the note drop it at once.

A different run drops everything except "already gone to the agent". Within the same run:

| Action                                                          | Took effect or still in progress: no note                                        | Otherwise                                                                                                                   |
| --------------------------------------------------------------- | -------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------- |
| Stop of a turn, request or pending change                       | its target is gone                                                               | "may not have gone through"                                                                                                 |
| Stop of a prompt (Ctrl+C)                                       | neither condition on the right holds                                             | noted if the older turn it named is still open, or if the prompt's own turn is open                                         |
| Setting change                                                  | the setting shows the value; a pending Settings change keeps it unconfirmed      | "may not have gone through"                                                                                                 |
| `/clear`                                                        | the conversation number went up, or a clear is pending                           | "may not have gone through"                                                                                                 |
| Take-back of a queued message (`Queued`)                        | `TakenBack`; `Undelivered` and `Uncertain` keep `keep-typed-messages`' own notes | `Waiting`: still queued. `Sent`: already gone to the agent                                                                  |
| Escape on a message still on its way (`Prompt` with `TakeBack`) | the same, and also `Sent` with its own turn over                                 | `Waiting`: still queued. `Sent` with its own turn open: it has gone to the agent, and stopping it may not have gone through |

- **A prompt's own turn is open** when a turn is open and the prompt is the newest `Sent` entry in the host's record,
  which is in order of acceptance. `ActiveTurn` has no prompt ID, and the prompt's row may have been trimmed from the
  snapshot (R-6A50T), so don't look for the row. Confirm that order in the landed code.
- **A stop's target is matched** across the reconnect by what identifies it there, not by its number alone:
  - a turn by its number and start time (R-6A50T);
  - a permission request by `same_ask_content`, which compares the ID and everything but the time;
  - a pending change by its kind, under the same or a higher ID, since one is shown under the highest ID it stands for
    (R-ZE9PQ).

  A pending change that replaced the target under those terms can't be told from it. The note then says that a stop may
  not have gone through although its target is gone. That is rare, and the wording stays cautious.
- **A setting change sent during a turn** isn't in `snapshot.pending` until that turn ends. Show the note at once, since
  "may not have gone through" is accurate then. Drop the item when the setting shows the value. Move it back to
  unconfirmed when a pending Settings change appears.
- **A closed session** in the same run still gets the "already gone to the agent" note. It offers neither Up nor
  re-attaching. The other kinds are dropped.
- Nothing is ever resent, and a cut-off take-back never sends a stop.

### Refusals

`ClearRefused` and `InputRefused` live only in the transcript, which the reconnect rebuilds, so capture them first. A
refused action therefore stays until the user's next action, so that the note can quote the refusal after a reconnect.
After that action it can't cause a note.

- `ClearRefused` belongs to `/clear`.
- `InputRefused` doesn't say which action it answers. Quote it as its own sentence. Don't pin it on one action when
  several are outstanding.

### The row

- One row, `ACTION_NOTE_ROW_ID`, built with `prompt_warnings()`' existing helper, separate from every other row. All
  actions cut off together share it.
- Farhelm's own words come before any quoted host or prompt text, because the row is cut to two lines. The accessible
  name has the full text. Quoted text goes through `HostSentence::host`.
- No Dismiss button.
- Change `ASK_CONTROLS` or `question_dock.rs` only if the layout test overflows.

### When the note goes

- An item goes when the session shows it happened or its target ended. "Still queued" goes when the message leaves the
  queue.
- Sending a message, `/clear`, a stop or a take-back clears the whole note.
- A Restart the user asks for in this app clears the note as it stands. An action still unconfirmed when another run
  replaces its own, for whatever reason, is dropped, except a take-back whose message had already gone to the agent.
- A setting change that was sent clears only an item about the same setting.
- A command Farhelm refused locally clears nothing.
- When the session closes, only "already gone to the agent" stays.
- The note survives switching sessions and ends when the app's UI session resets. It never keeps the chat attached in
  the background (R-CZFGC), and neither does an outbox entry kept only for it.

## Done

The goal is achieved when every PR above exists as an open draft in one linear stack and has passed its review gate, and
the latest `## Decisions` entry in this file, if any, is satisfied. Merging is not part of the goal.

What follows is your closing work as executor, not part of the goal: `plans/.agents/executing.md`, "Executing one plan",
steps 11 and 12. They hold the whole-stack spec-compliance review, the one user-facing text review (PRs 2 and 3 change
in-app wording, so it runs), the delivery report and the close.

## Spec compliance

This section was drawn up with the planning review. At execution, the reviews in `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11, check the work against it. All three PRs edit spec files, so each gets the step 8
review. `.agents/spec-compliance-review.md`, "Repeating a review", alone decides whether a fix needs another review.
Verified local text and spec corrections do not restart ordinary code review, scope reassessment or unaffected runtime
checks.

A rule change that is not listed here and that `.agents/spec-compliance-review.md`, "Rules that need the maintainer",
reserves for the maintainer is a block. Any other rule edit the work turns out to need is made in the PR that needs it.

### Must change

Every change below is **routine**: it follows directly from the TODO entries and the accepted defaults, and touches no
security boundary, cross-cutting principle or approval gate. The maintainer authorized all spec updates that follow from
this plan. No individual wording was put to them for confirmation.

Each edit is a step of the PR it is listed under. Apply it to the text **as it stands after both dependencies land**,
and keep their edits. "Current" text was read before that. Backticks and line breaks in the files may differ from the
quotes. After applying the edits, run `python3 -B scripts/spec-for check --warnings` on the touched paths: several files
already have size allowances.

#### PR 1

1. **R-TK73X** (routine), `CONTRACT/sessions-restart.md`.
   - Summary, current:
     > a directly integrated agent's Restart keeps the old transcript above a separator (tool calls it left unfinished
     > shown cancelled), or replaces it with the agent's own replay of the conversation followed by the new run's own
     > warnings.

     New:
     > a directly integrated agent's Restart keeps the old transcript above a separator (tool calls it left unfinished
     > shown cancelled), or replaces it with the agent's own replay of the conversation. After either come the new run's
     > own warnings and those carried from earlier runs that were continuing the conversation and never got the agent
     > ready.
   - Detail, after the sentence about a Restart that interrupts a replay, add:
     > A Restart after a failed reload, or after the agent exited during one, does the same: it carries the transcript
     > the replay was replacing, not the partial replay. The warnings carried into or given by a run that was continuing
     > a conversation, by resume or by reload, and never got the agent ready in it stay below the newest separator
     > (alone when there is no transcript to separate), once each, across further failed Restarts, until a Restart gets
     > the agent ready in that conversation. That includes a run whose reload finished but whose setup then failed. A
     > run that a `/clear` moved to another conversation is not one of these: its warnings stay with its transcript. A
     > run whose host is gone hands on only what it says about its prompts
     > (`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`, R-KTME5).
   - Detail, current: `those carried from an interrupted replay`. New:
     `those carried from a run that never got the agent ready`.
   - Entry in `spec-lore/HISTORY.md`.
2. **R-A6JEC** (routine), `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`.
   - Current:
     > That Restart carries it on, followed by the interrupted run's warnings (`CONTRACT/sessions-restart.md`, R-TK73X).
   - New:
     > The next Restart carries it on, followed by the warnings carried into or given by that run, once each and without
     > the partial replay's text. Later Restarts keep the warnings of a run that was continuing a conversation and never
     > got the agent ready below the Restart separator until one does (`CONTRACT/sessions-restart.md`, R-TK73X), unless
     > the run's host is gone, when only its prompts are named
     > (`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`, R-KTME5).
3. **R-ACCKR** (routine), same file. No current text on this. After the sentence about giving warnings again after a
   `session/load` replay, add:
   > Warnings carried from a run that was continuing a conversation and never got the agent ready are among them, so
   > each still shows once after a later replay, however many Restarts failed in between (R-A6JEC).
4. **R-BQ832** (routine), `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`. No current text on this. After the
   sentence that ends `and the one read at the decision otherwise.`, add:
   > A run that was continuing a conversation and never became ready, and that no `/clear` moved to another
   > conversation, hands its own warnings on separately from its transcript, so they go below the next Restart
   > separator.

   If PR 1's audit changes what a run without a host carries or names, edit R-KTME5 and R-ACCKR too, not only this rule.
5. **Manifest** (routine), `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`. Current: `depends` does not name
   `crates/farhelm-supervisor/src/installation`. New: add `"crates/farhelm-supervisor/src/installation"` to `depends`.
   The module already relies on R-PZH2F there.
6. **History** (routine). One entry in `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md` for R-A6JEC,
   R-ACCKR and R-BQ832.

#### PR 2

7. **R-48MNQ** (routine), `CONTRACT/session-view.md`.
   - Summary, current: `and Reconnect now, not a red banner`. New:
     > and Reconnect now (shown unavailable while an attempt is under way, after a brief delay, and available during
     > scheduled waits), not a red banner
   - Detail, no current text on this. Add:
     > While an attempt is under way, `Reconnect now` is shown unavailable and says why, keeps keyboard focus and
     > ignores presses. A brief delay first keeps quick attempts from flickering. It is available again during scheduled
     > waits. This holds for terminals and directly integrated agents alike. R-FCWQN and R-48NJ4 give the scheduled
     > waits and how long an attempt may take.
8. **R-X2Z4P** (routine), `CONTRACT/terminal-core.md`.
   - Summary, current: `with a way to retry at once`. New:
     > with a way to retry at once during scheduled waits (shown unavailable while an attempt is under way)
   - Detail, no current text on this. Add:
     > `Reconnect now` is unavailable while an attempt is under way, as R-48MNQ describes.
9. **New rule** (routine; no current rule, and its ID is yours to mint the way the spec tree does), in
   `crates/gui/farhelm-gui/src/terminal/CONTRACT.md`, beside R-MGAHC and R-QN2WF.
   - Summary:
     > A reconnect card, a terminal's or a direct agent's, shows `Reconnect now` unavailable once an attempt has been
     > under way for a brief delay, counted from when that attempt began.
   - Detail:
     > Catching up after the attach is part of the attempt. Neither another report about the same attempt nor the start
     > of the catch-up starts the delay again. A hidden or retired surface keeps no timer for it, and one shown again
     > goes by the time since the attempt began. Only the button is held back: the automatic retry when a host returns
     > is not (R-58N4A).
   - Update the two `[[allowance]]` reasons for that file (summary and size).

#### PR 3

10. **R-ATSYP** (routine), `CONTRACT/direct-agents.md`. No current text on a stop or take-back that a reconnect cut off.
    - Summary, after ``(`Ctrl+C` and edge cases in detail).``, add:
      > A stop or take-back that a reconnect cut off, and that the refreshed session doesn't show took effect, leaves a
      > note until the user acts or it is no longer true, and is never retried (exceptions in R-A70GF).
    - Detail, after `or Stop where Restart isn't offered (R-3XDE5).`, add:
      > When a reconnect cuts off a stop or a take-back before its outcome is known, and the refreshed session doesn't
      > show that it took effect, a note outside the transcript says so: that the stop may not have gone through, or the
      > refusal that arrived, or, for a take-back, whether the message is still queued or has already gone to the agent.
      > If Escape was pressed on a message still on its way and that message's turn still runs, the note also says that
      > stopping it may not have gone through. The note stays until the user acts in the chat again or the session shows
      > that it is no longer true (R-A70GF). Nothing is retried, and a take-back that was cut off is never turned into a
      > stop.
11. **R-QHC43** (routine), same file. No current text on this.
    - Summary, after `and says what is in the way (detail).`, add:
      > A `/clear` or setting change that a reconnect cut off, and that the refreshed session shows neither done nor
      > pending, leaves a note until the user acts or it is no longer true, and is never retried (exceptions in
      > R-A70GF).
    - Detail, after `Farhelm never retries the command on a guess.`, add:
      > When a reconnect cuts off a `/clear` or a setting change before its outcome is known, and the refreshed session
      > shows it neither done nor pending, a note outside the transcript says that it may not have gone through, or
      > gives the refusal that arrived. A setting change sent during a turn isn't shown as pending until that turn ends,
      > so its note can appear while the change still waits. The note goes once the change shows as made or pending, or
      > when the user acts in the chat again (R-A70GF).

    Entries for R-ATSYP and R-QHC43 in `spec-lore/HISTORY.md`.
12. **R-A70GF** (routine), `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`.
    - Summary, current: `setting changes leave all other notes intact`. New:
      `setting changes leave all other notes about prompts intact`. Also add:
      > A stop, setting change, `/clear` or take-back that a reconnect cut off, and that the refreshed session doesn't
      > show took effect, leaves its own lasting note, without retrying (exceptions in detail).
    - Detail: replace the text that settles a cut-off take-back silently. Before `keep-typed-messages` that is
      `A prompt shown in either needs nothing.`; after it, the outbox row ending
      `the message is simply shown as what it is`. New text: the note about cut-off actions says what became of the
      message.
    - Detail, setting-change paragraph, current: `every note this rule describes` and `every note in place`. New:
      `every note about prompts` in both places.
    - Detail, no current text on this. Add:
      > A stop, a setting change, a `/clear` or a take-back is cut off when the stream ends by itself before its outcome
      > is known. Leaving the chat isn't a reconnect. A cut-off action is never sent again. Once the next snapshot and
      > its prompts' record are in, the app checks each against them. One that took effect, that is still pending or
      > whose target is gone leaves nothing. One note, apart from the notes about prompts, covers the others: a stop, a
      > setting change or a `/clear` may not have gone through, and a message being taken back is still queued or has
      > already gone to the agent. For Escape on a message that was still on its way, one that has gone to the agent is
      > noted only while its turn is open, with the stop that may not have gone through. A setting change sent during a
      > turn isn't reported as pending until that turn ends (R-ZE9PQ), so it is noted until then. A refusal that arrived
      > before the reconnect is quoted instead, until the user's next action, and tied to an action only if it names one
      > (R-MG4R6). Any other outcome that the conversation already showed leaves no note at a later reconnect.
      >
      > What the note says is checked again with every snapshot and live event, and each part goes once it is no longer
      > true. Sending a message, a `/clear`, a stop, a take-back or a Restart from this app clears the whole note. A
      > setting change that was sent clears only what the note says about that setting, and a command the app refused
      > itself clears nothing. If the run is replaced any other way, or the session closes, only a message that has
      > already gone to the agent is still noted. The note outlives a session switch and ends with the UI session
      > (R-F8PMQ).
    - Update the manifest's `[[allowance]]` reason that describes this summary.
13. **R-CZFGC** (routine), same file. Current, after `keep-typed-messages`:
    `a note about prompts the user has yet to deal with` (summary) and
    `or a note naming or counting a prompt the user has yet to deal with` (detail).
    - Summary, after `a note about prompts the user has yet to deal with`, add:
      > (not the note about actions a reconnect cut off, R-A70GF)
    - Detail, after the sentence that ends `the note is worked out from them again`, add:
      > The note about actions that a reconnect cut off (R-A70GF) doesn't park the set, even when it names a message,
      > and neither does anything kept only for that note. It is kept outside the surface (R-F8PMQ) and checked again
      > when the session is opened.
14. **R-DBDAA** (routine), `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`. Current, and kept:
    `What a frame showed counts for its own connection only, since turn numbers and queue ids can start again`. After
    the paragraph that ends `A closed, inert, retired or catching-up surface cannot send.`, add:
    > Across a reconnect, what a stop or a take-back named is used only to decide whether to leave a note (R-A70GF),
    > never to send anything. Since numbers can start again, a turn is then matched by its number and its start time, a
    > permission request by its whole content, and a pending change by its kind under the same or a higher ID (R-ZE9PQ).

    Point any remaining sentence that says or implies that a cut-off take-back or stop settles silently to R-A70GF.
15. **R-F8PMQ** (routine), same file. No current text on this. Add to the summary and to the detail:
    > The actions a reconnect cut off, and the note about them (R-A70GF), are kept in the same store, so a view made
    > again shows the note without parking the terminal set (R-CZFGC). They end with the UI session.
16. **History** (routine). One entry in `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md` for R-A70GF,
    R-CZFGC, R-DBDAA and R-F8PMQ, saying that this replaces silent settlement of cut-off take-backs.

**`enforced_by` only:** R-F20D9 (PR 3's layout test), and R-48NJ4 (PR 2, if a new test covers its wait). Every rule
above also gets its new tests.

### Must honor

The joined list of all of the planning review's shards. A rule under "Must change" also keeps the rest of its meaning.

- **Root and global.**
  - `INTERNALS.md`: R-48XTJ (no per-harness branches), R-Y8JWQ (no distorted wire shapes), R-S6GA7, R-K9N6P, R-CWTPV
    (the server owns accepted work), R-7NVTN (no new start-up sweep or lock), R-F64VS, R-SMCM7, R-4DGJ9 (maintainer
    decisions, contracts kept reconciled).
  - `CONTRACT/global.md`: R-0GZCQ (failures give concrete information), R-DCCV6, R-KJ5VF (same behavior on both
    surfaces), R-BN9KY (host text is untrusted), R-B9WN9 (raw terminals unaffected).
- **Restart and durability.**
  - `CONTRACT/sessions-restart.md`: R-KZ016, R-8Y3CF, R-BPTZ2, R-75ND8, R-3XDE5, R-2AHS7 (status is re-checked as the
    old run closes).
  - `CONTRACT/durability-and-upgrades.md`: R-5519D, R-4EKRW, R-8D35C, R-XJFA6, R-5CAC5, R-FZ8NX, R-W79B6.
  - `SHARED/running-sessions.md`: R-A2BX8, R-SNEXS.
- **Supervisor**, under `crates/farhelm-supervisor/src/`.
  - `direct_agent/CONTRACT.md`: R-AE47K, R-HADPJ, R-PS4ZX (checkpoint formats and bounds unchanged), R-650Q4, R-BWGME,
    R-8SQ2T, R-S4ME6, R-N0Z5E, R-2G0T3; **R-HCKBW** (a take-back never cancels a turn); **R-ZE9PQ** (a pending change is
    shown under the highest ID it stands for, and one sent during a turn only after it).
  - `direct_agent/INTERNALS.md`: R-FTVTY, R-05KGH, R-KMFRF, R-1PMHJ, R-4TAK1, R-CR9TC, R-QNCX4 (checkpoint order).
  - `hosts/terminal/CONTRACT.md`: **R-PXT0D** (input is never resent).
  - `service/core/CONTRACT.md`: R-C0AHZ.
  - `service/core/host_launch/CONTRACT.md`: **R-KTME5** (a run whose host is gone carries no transcript and no warnings
    of its own, only what it says about its prompts), R-NKQG2, R-RZ3CE, R-B1H60, R-SBF9G, R-J75PP.
  - `service/core/host_launch/INTERNALS.md` (not routed), for PR 1's audit: R-5S878, R-SQ6T4, R-HQJ57.
  - `installation/CONTRACT.md`: R-PZH2F, unchanged, newly declared as a dependency.
- **Protocol and hosts**, under `crates/`.
  - `farhelm-proto/CONTRACT.md`: R-GHG95, R-BHMV9, R-62WE3, R-1RGP7, R-PSX9S.
  - `farhelm-proto/src/direct_agent/CONTRACT.md`: R-MG4R6 (refusals are live only, and `InputRefused` names no input),
    R-6A50T (refusals stay out of snapshots; a turn is identified by number and start time), R-119V8, R-QEZRK, R-77XBE,
    R-7KWMV, R-Q6JN1.
  - `farhelm-proto/src/gui_api/CONTRACT.md`: R-2VD3M.
  - `agent-host/CONTRACT.md`: R-00SKY, R-7ZG3F, R-G7KCV, R-D5JYH.
- **Reconnecting.**
  - `crates/farhelm-helm-client/CONTRACT.md`: R-FCWQN, R-GRV1B, R-MSPRF, R-NVPBC, R-6TMK4 (retry steps and attempt
    limits), **R-GTBE3** (input for an attachment that has ended is dropped, never written on the next).
  - `CONTRACT/session-view.md`: R-08DR0, R-WHJ9X, R-ZW3YM, R-S4T8H, R-5Z5D9, R-RSRBF; **R-58N4A** (retry when a host
    returns).
  - `CONTRACT/terminal-core.md`: R-F6GJV, R-QX3VH, R-13JEK, R-BGYHC, R-QT6HH, R-4KZ61, R-PG5C8, R-X38E6, R-G77EW,
    R-E29QB.
  - `crates/gui/farhelm-gui/src/terminal/CONTRACT.md`: R-WZMRH, R-MGAHC, R-QN2WF, R-A84PB.
  - `CONTRACT/helm-connection.md`: R-KD04V, R-TQH4R, R-HTCR3, R-2N7QS, R-G9KB0, **R-97RYH** (no action the user started
    is lost silently).
- **Chat.**
  - `CONTRACT/direct-agents.md`: R-P2FZ3 (row placement), R-MQKCY, R-0STE1, R-N40W8, R-YC4WY, R-TVR0D, R-Q52B9, R-RRTQ6,
    R-VVYHG, R-0HQSX (no Up or re-attach on a closed session).
  - `CONTRACT/security.md`: R-07RYQ.
  - `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`: R-48NJ4, R-67S0N, R-P8XKC, R-F20D9 (fits the minimum window;
    `Stopping` still forgotten on reconnect).
  - `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`: R-51AQN, R-1S9PD (attachment refusals stay independent),
    R-K1HWE, R-7Q1B1, R-40VYY.
- **Keyboard, accessibility and looks.**
  - `CONTRACT/keyboard-focus.md`: **R-R6TZG** (unavailable state and reason exposed), R-AMCX3 (no announcement per
    attempt), R-1AA63, R-GF2M4, R-QTNR6, R-S0XCJ, R-Y35VV, R-RBT5F, R-W4PPP.
  - `CONTRACT/desktop-chrome-and-ui.md`: R-4J7VJ, R-01W00, R-SWD0C.
- **GUI building blocks.**
  - `crates/gui/INTERNALS.md`: R-4K6V3, **R-8MRC4** (no system clock reads), R-G645K.
  - `crates/gui/farhelm-gui/INTERNALS.md`: R-VE9DD (real fonts), R-SAMRN, R-N05K3, R-HSMRA, R-6A4K7, R-RQX27.
  - In `crates/gui/farhelm-gui/src/`:
    - `components/CONTRACT.md`: R-NJES0, R-2HHWP, R-S3PJN, **R-7SK9F**, R-4QMTF, R-8AQQD, R-7KPFS, R-BHA03, R-N9C6S,
      R-CEG08, R-ZXHK1, R-XWXS5, R-V21EK, R-95RYK, R-BN6N3, R-BB5SS, R-YHQG8, R-XNP4W.
    - `layers/CONTRACT.md`: R-KYSGE (a showing tooltip doesn't change), R-AXZPT, R-42WBP, R-F4JWS, R-MJM9P, R-48FS7,
      R-M97AP.
    - `focus/CONTRACT.md`: R-J71VR, R-GTEKC, R-8GH0R, R-C6Q1P, R-QA2VK, R-895Y0, R-MGT79.
    - `store/CONTRACT.md`: R-PFA82, R-XC6EG, R-J76YW, R-B403W, R-H800G, R-7P3DR, R-30C28, R-XBJDM.

### Concern answers

- **R-3BX7G (supervisor wire), R-6D400 (host wire), R-RDJKN (release site), R-C5698 (installer): no.**
- **R-ZM4W8 (persisted state): yes, narrowly.** Which warnings survive a Restart changes. No schema, format, path or
  default does. Opened R-AE47K, R-PS4ZX and R-FTVTY.
- **R-QMPWJ (running sessions): yes, narrowly.** Restart applies the new carry condition to runs an older build saved.
  The condition uses only fields every checkpoint format has, and all of them are read as before (R-AE47K, R-FTVTY).
- **What an older or newer component sees: no.** No message, format or snapshot fixture changes.
- **What survives a restart or update: yes.** Reload warnings survive further failed Restarts, also with a supervisor
  restart in between. The chat note ends with the app's UI session.
- **Outbound connections, credentials, trust, destructive actions, agent-facing command line, per-harness branches:
  no.**

## Release note

No release note needed.
