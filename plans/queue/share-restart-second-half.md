# Share the second half of Restart

## Goal

Farhelm has two implementations of Restart: one for an agent running in a terminal and one for an agent shown as a chat.
From the moment the new launch is recorded in the database, both go through the same steps: detach the viewer, start the
new agent, confirm it, publish it, end the old host and reply, or work out what a failed start left and undo it. This
plan makes that one sequence used by both. It is milestone 2 of `efforts/replace-agent-in-place.md`. Read the whole
brief first, including "Findings: how the two Restarts compare", which is the description of what must not change.

Nothing users see changes. No message, outcome, stored format or timing that somebody could notice is meant to differ.

This is the test of the whole effort. The maintainer wants one implementation that Restart and Replace share. The
earlier effort, `efforts/failed-restart-cleanup.md`, concluded that sharing this much would hide a real difference in
how a failed start is cleaned up. If that turns out to be true here, saying so is a good result. See "When to stop".

Accepted when:

- One function runs the steps from opening the launch to the reply, for both kinds of agent. What differs is supplied by
  each kind, and the shared code never asks which kind it has.
- The old copies of those steps are gone. Nothing is left that only tests call.
- Every difference the findings section calls required or unresolved is still there, and the existing tests pass with
  only the changes "Tests" allows.
- The report answers the brief's question for this milestone: does the shared second half stay readable with both kinds
  of agent in it?

## Decisions already made

Settled with the maintainer:

- One milestone is planned at a time, and the effort is reassessed after each. Don't start on milestone 3, and don't
  prepare code for it or for Replace.
- Each PR is reviewed by a fresh Opus agent at high effort and, in addition, by a fresh GPT 6.3 Astra agent at high
  effort.
- No release note for this plan. The effort gets one when it is finished.

Planner's choices, which a reviewer may challenge:

- **Go ahead with the merge.** Milestone 1 found no difference that has to be fixed first, as long as today's outcomes
  are kept. Its report hasn't been reviewed by the maintainer yet.
- **How an old host is ended isn't merged or changed.** The shared code calls each kind's own step at the same point as
  today. A chat's step reconnects to the old host even when it already knows the process, which R-5S878 allows only in
  narrower cases. That disagreement between code and rule waits for the maintainer. Don't fix it, don't edit the rule,
  and don't extend the chat's way to terminals.
- **Two PRs**, split as described under "PRs".
- **Bugs found on the way are recorded, not fixed.** Some are already known, see "Known bugs in this code".

## Implementation outline

### The code today

All in `crates/farhelm-supervisor/src/service/`:

- Terminal: `restart_session_named` in `core.rs` starts a supervisor-owned task that runs `relaunch`, which opens the
  launch, holds the session's row and tabs while the entry is off the map, and handles a failure.
  `relaunch_into_terminal` and `relaunch_into_host` (`core/host_restart.rs`) start, confirm and publish
  (`publish_relaunched`), and end the old host (`end_replaced`). `unwind_failed_host_relaunch` judges a failed start.
- Chat: the part of `restart_direct_session` in `core/direct_agents.rs` from its call to `begin_relaunch_named` onward,
  with `fence_failed_direct_start`, `restore_after_failed_direct_restart`, `reopen_previous_runtime` and
  `publish_ambiguous_direct_restart`.
- Already shared: `begin_relaunch_named` and `abort_relaunch` in `store.rs`, `detach_for_restart`,
  `relaunched_entry_with`, `sweep_failed_start`, `restart_reply`, and `RelaunchFailure` in `core.rs` for the reply only.

Build on these. In particular, extend or reshape `RelaunchFailure` and `RelaunchDisposition` instead of adding a second
set of outcome types beside them.

### The shared sequence

1. Open the launch with `begin_relaunch_named`. Each caller supplies what it records. Once the launch is recorded, and
   if the caller says that it kept a host newer than the session's entry, call `keep_later_host` on the previous run
   before anything else. Each kind has its own condition for that. Without the call, an undo after a restored backup
   brings back an address that hides the newer host (R-H47Y8).
2. Each kind's preparation between recording and starting. A terminal swaps its entry for the held row and posts the
   notification about a dropped Claude conversation. When the old conversation is withdrawn, it also makes a copy of the
   entry with an empty capture, and every later step has to use that copy, or a late observer of the old run puts the
   conversation back. A chat does nothing.
3. Detach the viewer.
4. Each kind's start.
5. On failure, each kind's cleanup, which returns what it established. The shared code decides from that whether to
   undo, and calls each kind's way of putting the session back in the list.
6. On success, confirm the launch in the database. If the session turns out to be deleted, publish nothing and undo
   nothing. Release the guard against host scans, then call each kind's own teardown and return its error. The two
   differ, and R-9A5TQ accepts that. A terminal sweeps, ends both hosts, and then goes through the same recovery as
   after a failed start. That looks the session up again and retires its held row and tabs without putting it back,
   unless the lookup fails, which proves nothing. Returning straight from the teardown would leave a deleted session in
   the list. A chat closes its new runtime and ends only the new host.
7. Otherwise publish through each kind's step, with the outcome the confirmation returned. That may be an exit somebody
   else recorded first instead of running. If the confirmation couldn't be saved, it is launching.
8. Release the guard, then call each kind's step for ending the old host. A terminal's step also removes the profiles of
   earlier launches afterwards (R-1C96D). Then, unless the confirmation failed to save, reply. Each kind supplies what
   its reply starts from: a terminal what it published, with the tabs it read before the start, a chat the entry it
   published, read only after the old host has been dealt with.

How a kind supplies its steps (a private trait with two implementations, a struct of the prepared parts, or something
simpler) is the executor's choice. Prefer the one with the fewest parameters passed straight through. Don't build a
general abstraction over how hosts start, live and die: each kind keeps its own start, cleanup and end.

Everything before step 1 stays where it is, including the scope selection, the second check of a Codex goal, the
terminal's history seed and the task the terminal spawns. Milestone 3 deals with those.

### What the shared code has to keep apart

A caller mustn't be able to mix two of these up. Most of them already have a type, such as `RelaunchDecision` and what
the store returns for the confirmation and the undo. Use those as they are. Only the failed start needs work, and one
small shared decision is enough for it:

- **Nothing was recorded.** A database error, a conversation that changed, and a session that is gone. A chat reconnects
  to its old host after the first two and not after the third. A terminal has nothing to put back.
- **The start failed.** Either it is established that nothing of it is left, or something may be. Only "nothing is left"
  may undo (R-C0AHZ). Each kind's cleanup says which, and hands over its own evidence in the second case, such as a
  chat's pinned child and the socket of a host that may remain. "No sweep was run" alone says nothing about whether an
  undo is safe. When a terminal can't read its token or write its launch spec, nothing was started, and it can undo
  without a sweep. A terminal's cleanup can also end before the sweep, because its host or starter couldn't be confirmed
  ended, such as when an answer came too late, and no child was known. Then it can't undo. That case has to stay visible
  as one of its own. With a known child it sweeps, and still can't undo. A chat always sweeps, even after a failed spec
  write, and can finish the sweep and still have to keep the new launch, because its host may remain.
- **A cleanup that is owed.** Whether the launch's scope still has to be cleaned up at the next supervisor start. Both
  kinds record this only when the launch has a scope and a lookup has shown that the session is gone. A failed lookup
  proves nothing, and a session that still exists never gets one (R-9A5TQ, R-SQ6T4, R-7NVTN). After a failed start, a
  chat looks right after its failed sweep, before it puts the session back in the list, and owes the cleanup only
  because of that sweep. A terminal looks once, in the recovery that also decides whether to put the session back, and
  also owes the cleanup when its host or starter couldn't be confirmed ended. If saving it fails, a terminal says so in
  its error and a chat only logs it. When the session turns out to be deleted at confirmation, a terminal owes it after
  a failed sweep, and a chat neither sweeps nor owes anything.
- **The undo** restored the previous launch, restored nothing because the row was gone or had moved on, or failed to
  save. A chat puts an unsaved undo in its error, and a terminal logs it.
- **The confirmation** was saved, could not be saved, or found the session deleted. Steps 6 to 8 say what follows each.
  When it couldn't be saved, the new agent is published all the same and the old host is ended.
- **After publication** a failure never undoes anything and never republishes the old run.

These differences are listed in the findings section. Keep them even where they look arbitrary: merging two outcomes is
a product decision, and the maintainer hasn't made it. One thing in there isn't meant as a contract: what a terminal
shows when an undo changes no row although the session still exists. Keep it if that is free, don't design for it, and
don't add a test that asserts it.

Keep what happens under which lock, and in what order. The details that are easiest to lose:

- a terminal's entry leaves the map in the same lock scope in which its held row goes in, and comes back in the one in
  which the held row goes away;
- publication checks for an orderly supervisor stop under the lock on the session map;
- a chat closes its old runtime before this sequence and its entry stays listed throughout;
- a Codex chat's claim on its thread is held until the new runtime is published;
- a failed chat start ends a host that may remain with its child pinned, fences the starter once that end is confirmed,
  removes the unused launch files only when no host can remain to use them, and sweeps last, also when a host may remain
  (R-BQ832);
- the guard against host scans is held until after publication, or until the new host is given up because the session
  was deleted. It is released before any host is ended, since that can need the lock exclusively, and a task that still
  holds it shared would wait for itself (R-JNRMR).

### Known bugs in this code

These are recorded in `review_feedback_queue/` and concern code this plan moves. Read them first, keep the behavior they
describe, and don't report them as new:

- `trailing-restart-undo-retry.md`, `trailing-failed-restart-model-rollback.md` and
  `trailing-restart-loses-podman-warning.md`: failed chat Restarts;
- `failed-restart-hides-stopped-agent.md`: wording after a failed start, and "stopped by user";
- `trailing-restart-refresh-rollback.md`: the held row;
- `trailing-claude-restart-evicts-notification.md`: the notification about a dropped conversation;
- `trailing-failed-named-restart-let-plain.md`: the entry after a failed Restart with a named conversation;
- `trailing-replacement-read-failure-skips-cleanup.md` and `trailing-failed-removal-replacement-record-blocks.md`:
  cleanup after a failed terminal start.

A move that would fix one of these as a side effect is a change in what users see. Keep the old behavior, and say in the
report how easy the fix has become.

### Tests

The existing tests are the main evidence. They were extended in milestone 1 for this purpose. They should pass without
changes where they only use the product. Tests that call a helper or look at an outcome type may follow it when its
name, place, signature or type changes. The setup, the failure they inject and the facts they assert stay the same. Show
each such assertion before and after in the PR. Anything more means the behavior may have changed, and has to be
explained before it is accepted. Don't keep an old function or type alive just so that a test needn't change.

Tests call some of these helpers directly, in `core.rs`, `core/host_restart.rs`, `core/direct_agents.rs` and
`core/tests/direct_agents.rs`. Among them are `relaunch`, `unwind_failed_host_relaunch`,
`tear_down_relaunch_deleted_meanwhile`, `fence_failed_direct_start`, `leave_failed_direct_restart_scope`,
`restore_after_failed_direct_restart`, `publish_ambiguous_direct_restart`, `republished_terminal`, `relaunched_entry`,
`relaunched_entry_with` and `restart_reply`. The same rule covers the tests that came with
`efforts/failed-restart-cleanup.md`. In addition, none of those is removed, merged or weakened:
`failed_terminal_restart_checks_again_after_the_starter_ends`,
`failed_direct_restart_checks_again_after_the_starter_ends`,
`a_failed_replacement_keeps_scope_cleanup_when_its_row_is_deleted` and
`a_kept_sessions_failed_direct_restart_records_no_pending_cleanup`. The last one calls the helper alone, so it won't
notice shared code that goes around the helper. Keep tests in their present files, because rules name them there. If one
has to move, update the rule's `enforced_by` in the same PR.

New tests:

- The shared decision about a failed start, if it becomes a function that weighs evidence: the combinations that can
  occur and the outcome each leads to. If each kind's cleanup already hands over the verdict, there is nothing to test
  here. Existing tests that go through a whole Restart stay.
- A chat whose session is found deleted when its new launch is confirmed, if that can be staged with the hooks that
  exist: the reply is the conflict, the new host ends, and the supervisor can still start another host afterwards. No
  test covers this today, and it is where a guard held too long would hang.
- A chat whose Restart was cut off after the new host started and before its address was saved, with the old host still
  answering, recovers on the new host at the next supervisor start. The findings section names this gap. Stage the state
  directly with the fixtures in `core/tests/direct_agents.rs`, the way
  `a_reload_finds_a_direct_agent_restarted_after_the_backup` does: two hosts with their launch records, and a row at the
  newer launch with no address. Don't extend the terminal's crash hooks (`HostRestartStage`) to chats for it, and don't
  expect the reload to end the old host (R-SC37A). If it takes new machinery after all, leave it out and say so.

Otherwise add a test only for a case that the move itself makes possible. Follow `.agents/test-authoring.md`.

### PRs

Two, in this order. Each leaves both kinds of Restart working and deletes what it replaces.

1. **Recording the launch and dealing with a failed start.** The shared function opens the launch, runs steps 2 to 4,
   and handles every way the start can fail. What follows a successful start is still each kind's own code, called from
   the shared function. For a terminal, that code can still find the session deleted, and that failure has to go through
   the shared recovery. A failure after publication must not.
2. **Confirming, publishing, ending the old host and replying.** Removes the two old copies and the TODO entry "Use one
   implementation for the second half of Restart".

If the first PR can't be made readable alone, one PR is fine. More than two means the plan was wrong somewhere, so run
the scope reassessment first. Use `refactor:` as the type. Neither needs a changelog fragment.

A good place for the shared code is a new file, `crates/farhelm-supervisor/src/service/core/relaunch.rs`. That directory
is divided among several modules, so a new file there needs a claim. Add an `[[owns]]` entry to
`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`, next to the one for `host_restart.rs` and with the
same tag, and name the file where that CONTRACT lists its code. Add R-1QVQG, R-ZKTPS and R-NEB0H to its
`implements_rules` too. The shared code decides what the session list can read during a Restart, which outcome comes
back after an undo, and that the notification comes before the start, and only `service/core` is routed to those rules
today. That module holds most of the rules about this sequence, and a claim by `service/core` would hide its INTERNALS
from later changes to the file. If the file gets tests of its own for a failed start, add one to the `enforced_by` of
R-C0AHZ and of R-BQ832, which also brings in the chat's rules. Check with `scripts/spec-for` on the new file what is
listed. Document the sequence, the outcomes and why they are separate in the file's module docs, since the next
milestones build on it, and cite the rules there by ID instead of repeating them. If the code that the "restarting host
agents" entry in `.agents/validation.md` describes moves, correct the entry. Extend its selection if new tests would be
missed.

### When to stop

Stop merging if the shared code has to ask which kind of agent it has, if its steps need so many special parameters that
each kind could be read more easily alone, or if a reader can no longer tell from it why an undo is safe. Try a simpler
split first, and run the scope reassessment. If it still doesn't work, deliver what stands by itself and is an
improvement without the rest (possibly only PR 1, or only the shared decision), take out the rest, and recommend in the
report that the effort stop or change course. "Accepted when" then applies only to what was kept. The last PR still
removes the TODO entry, since what to do next is decided in plan review. If nothing was worth keeping, deliver one PR
that only removes the entry. This isn't a block.

## Requirement sources

- **The maintainer's request**, for the effort: "can we have a single implementation that just does this, that we try to
  get right, that is reused by all three of restart, replace, and replace with?" and "I want to schedule one plan at a
  time and re-visit after each". For this plan, the TODO entry named above.
- **The repository:** the rules under "Spec compliance", `AGENTS.md`, "Code rules" (no branches on a particular harness
  in shared code), and the tests and limits in `efforts/failed-restart-cleanup.md`.
- **The planner's choices** are everything else in the outline. Challenge them if they get in the way.

## Running this plan

### The checkout

The plan runs inside a checkout of the GitHub repository `scode/farhelm`. The checkout is the nearest Git worktree or jj
workspace containing the session's working directory (a `.git` file counts as well as a `.git` directory). Never try an
enclosing one after the nearest fails. First confirm that one of its remotes points at that repository. If none does,
stop before the resume protocol, write nothing, and say that the plan must be started from a checkout of the project.
Every project path in this file is relative to the checkout's root.

### Resume protocol

The working log is the record `plan/share-restart-second-half`. After claiming the plan, run
`cargo xtask records path plan/share-restart-second-half` from the checkout root and use `log.md` in the directory it
prints (`plans/.agents/outside-files.md`, "Files outside the repository"). Right after the checkout check, invoke the
`agent-resumeable` skill with that file's absolute path. If the log exists, read it and resume where the previous holder
stopped, checking its claims against the repository and the plan's open PRs, which win. If it doesn't exist, this is a
fresh start. `plans/.agents/executing.md`, "Executing one plan", governs claiming, pushing, blocking, delivering and
closing.

### Execution mode

No-workhorse. Never send a unit of your own decomposition to a weaker model or a lower effort than your own. Never
invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active, this file is
the maintainer's instruction to stop it. Sub-agents at your own model and effort are fine where they finish the work
sooner at the same quality. Agents that could conflict may use separate worktrees or jj workspaces whose results you
merge back. You own every PR.

Exempt from the rule against delegating: the sub-agents that `plans/AGENTS.md`, "Sub-agents this file requires", lists
(the resume check, the cold reads, the whole-stack spec-compliance review and the user-facing text review), the per-PR
review gate and the scope reassessment review. A model with no native sub-agent type is launched through
`scode-harness-shellout`.

### PR discipline

Use the `jjstack` skill, on `main@origin` or on this plan's own open PRs when it resumes, never on another plan's.
Bookmarks are `plan/share-restart-second-half/<nn>-<short-name>`. Correct a PR by restructuring it, not by stacking a
correction on top, including PRs that an earlier run built. PRs stay drafts. Never mark one ready and never merge.
Follow `AGENTS.md` for commit messages and validation. Never edit `plans/`, the docs pages under
`website/src/content/docs/` or `scripts/docs-shots/`.

Leave `efforts/replace-agent-in-place.md` to plan review entirely: its `Status:`, direction, decisions, findings, open
questions, any `## Review of share-restart-second-half` section, and new TODOs for the effort.

Move code in a way a reviewer can follow. Where it helps, say in the PR description which old function each part of the
new one came from, and why something had to change on the way.

### Review gate

Before a PR is finished, have it reviewed by two fresh-context agents that don't see each other's findings: one Opus at
high effort and one `gpt-6.3-astra` at high effort. These models and efforts are demands, and every PR needs both. Retry
one that can't be reached. Never substitute another model or deliver without both. If one stays unreachable, treat it as
an operational failure or a block, as `plans/.agents/executing.md` says. Give each the checkout root, the commit range,
this file's path, a findings file of its own, the full text of `.agents/test-authoring.md` pasted into the prompt, and
this charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. The change is meant to keep behavior exactly as
> it is. Compare the old and the new path for each kind of agent, step by step and for every failure: what is written to
> the database, in which order, under which lock, what is ended, kept or reported, and the text of each error. Use
> "Findings: how the two Restarts compare" in `efforts/replace-agent-in-place.md` as the checklist, and report any
> difference, including one that looks like an improvement. Say whether the shared code is easier to follow than the two
> it replaces, and whether a reader can tell from it why an undo is safe. Check every changed test for a weaker
> assertion. Apply the whole of `.agents/test-authoring.md`, supplied here verbatim, to the tests. Report findings to
> the named file, most severe first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing
> and touch no version-control state.

Address what they find before moving on.

### Scope reassessment

Before a substantial departure from the outline (an abstraction over hosts, a change to the database functions, merging
code from before the launch is recorded, a third PR), run a fresh-context review at your own model and effort. Give it
the request, the decisions, the outline, the current diff, and the proposed departure: what changed, why it's necessary,
and which simpler alternative was ruled out. Do the same when the same piece keeps failing review, before another round
of repairs. Its charter:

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

A reviewer can't authorize a change to product behavior.

### Resource watchdog

Right after the resume protocol and before the first delegation, start the `scode-build-goal` skill's `scripts/watchdog`
and keep it running until the plan closes. Follow that skill's "Resource watchdog" section in full for your harness:
observer first and then the sampler, the proof on throwaway status files, `check` before every launch of a build or
agent, what to do on an alert or a stale monitor, the fallback, and stopping it at the end. Resolve these yourself,
since this file holds no absolute paths:

- the status file is `farhelm-plan-share-restart-second-half-watchdog.json` in the parent directory of the executing
  checkout;
- the watched paths are the checkout root, the home directory, the system's temporary directory, the status file's
  directory, your scratch directory, and any worktree or build directory on another filesystem;
- the interval is 60 seconds, with the script's default alert levels.

On a shortage, launch nothing new, remove build leftovers and worktrees this run owns, and wait for `check` to pass.

### Decisions and questions while running

Log every decision that could reasonably have gone another way in the working log, labeled DECISION, with the
alternatives.

Nobody is watching. Never ask the maintainer anything in conversation, not even an optional question or an offer. Decide
routine forks within this scope and log them. Something only the maintainer can decide is a block
(`plans/.agents/executing.md`, "Executing one plan", step 10). A need to change what the product does is one. Stopping
early as described under "When to stop" isn't, and neither is finding a bug. Things worth knowing and possible
follow-ups go in the report.

### Validation

Choose checks per `AGENTS.md`, "Tests and validation", and `.agents/validation.md`. At least, for each PR: Clippy with
warnings as errors on the crates it touches, and the existing tests of Restart, relaunch, host handover, chat agents and
the store's relaunch functions, in the supervisor and in `crates/farhelm/tests/e2e/`. Run the supervisor's whole test
suite and the end-to-end suite once on the finished stack, because this code runs on every Restart and some of its
helpers also serve Create and Delete. Run them through `python3 scripts/record-test-run.py` and inspect the output for
`SKIPPED`. Also run `python -B scripts/check-test-sleeps.py` when tests change, `python3 -B scripts/spec-for check`,
`python3 -B scripts/todo-picker.py check`, and `dprint check` on the changed files.

### Done

The plan is done when every PR exists as an open draft and has passed its review gate, the TODO entry is gone, and the
latest `## Decisions` entry, if any, is satisfied. Then close per `plans/.agents/executing.md`, "Executing one plan",
steps 11 and 12. In the report, reassess the effort: answer the question for this milestone and say what the shared code
looks like to somebody who has to change it, name any behavior that did change, say how this affects the size and risk
of milestone 3, and recommend how much to plan next, or stopping.

## Effort

`efforts/replace-agent-in-place.md`

## Spec compliance

Reviewed at planning on main at `403c20764`, twice. The first review found a false statement about when a chat records
an owed cleanup, no path for a session deleted before the new launch is confirmed, and the wrong module for the new
file. Those were corrected, and fresh reviewers read the whole plan again. They found no broken rule and nothing that
needs the maintainer, only rules missing from the lists below and from the new file's module. Those were added and
checked locally.

The execution-time review runs once on the whole stack (`plans/.agents/executing.md`, "Executing one plan", step 11),
and `.agents/spec-compliance-review.md`, "Repeating a review", decides whether any of it is repeated. A rule change that
isn't listed here and needs the maintainer is a block.

### Must honor

The words beside an ID only say what it is about. Read the rule, since most have exceptions.

- Recording the launch: R-5P8S9 and R-2VF7V (its number), R-8G7M0 (a conversation that changed), R-D2PVJ, R-CMP9H,
  R-ZRWZT, R-7YANS, R-N0C8H, R-P3SAJ, R-Q9024 (what is kept, cleared and saved for an undo), R-CB872 (hook setup
  recorded for the new launch), R-K9YVJ, R-7ST9B, R-MMHAC, R-Y1EFX, R-BHV21, R-XV9Y4, R-7BV4B, R-QV0F7 (when the old
  conversation is kept or cleared), R-NEB0H (the notification comes before the start), R-WEHG3 (which command runs).
- What others see meanwhile: R-J75PP, R-RS0C3, R-46B1R, R-CBH9A, R-Z1G1R, R-9QPBX (viewers and tabs), R-N7GHQ, R-1QVQG
  (the session list never waits), R-N0Z5E (a chat's closed connection).
- The start: R-VYRDE, R-8570K (always a new host), R-JNRMR (the guard against host scans), R-MQEMM, R-865TB, R-SQYV8,
  R-ZVWEX (credentials, each read when it is today), R-TNJT3, R-9MZ90, R-P62NG (nothing is prepared or sent twice),
  R-TK73X, R-KZ016, R-ACCKR (history and undelivered messages), R-PDDWJ (the previous size and the seed), R-A6JEC (a
  chat's saved model and effort come from the recorded launch, and whose inability to continue counts after a failed
  undo), R-6K6BY, R-8637G (instructions and hook consent are passed on).
- A failed start: R-C0AHZ (only a definite failure undoes), R-ZWW0Y, R-BQ832, R-KQHJK, R-SB991, R-TMNM3, R-XJFA6 (what
  has to be established first), R-XKDVE (the launch record is kept until then), R-1C96D (the failed launch's profile
  goes only after a confirmed sweep), R-V496Y (a runtime is stopped only where its host is given up), R-H47Y8 (a later
  host that was kept), R-RZQAY, R-K32D7, R-DCCV6, R-MK6MW (undoing and failing to), R-2Q321 (an undo takes back the
  notification), R-0GZCQ (the reason given), R-NKQG2 and R-SBF9G (accepted outcomes of an uncertain start), R-A2A3P,
  R-Y0HXW, R-ZKTPS, R-20VZQ (what the list then shows, and when Stop is refused), R-0HQSX (a chat's transcript stays
  viewable), R-C34JG, R-1DHJ0 (a later refusal still names the last conversation seen).
- A session deleted meanwhile: R-9A5TQ, R-3QJK3, R-SQ6T4, R-TTSY5 (a cleanup is left for the next start only for a
  session proven deleted).
- Confirming and publishing: R-HSF8C (the address and outcome), R-PHAQ3, R-4TAK1, R-YDY4Q, R-MMB7S (an orderly stop),
  R-54KKX, R-36NEP (a Restart that is still settling), R-AY3K9 (work history kept), R-QRGDS, R-MQYER (the hint that the
  list changed), R-V5YFE (putting the session back wakes tab recovery).
- The old host and the reply: R-5S878 and R-B1H60 (ended only after publication and before the reply, also when the
  confirmation couldn't be saved), R-NMG3V, R-KS6WW, R-PAD9D, R-86HKJ, R-1C96D (older profiles go once the old host was
  dealt with, also when the confirmation couldn't be saved).
- After a supervisor restart: R-HQJ57, R-6EKEX, R-PJ6RK, R-7T76F, R-H2XE3, R-SC37A, R-6BT3F (an agent newer than a
  restored backup is still found).
- How the work is done: R-S6GA7, R-CWTPV (the supervisor finishes an accepted Restart), R-8NVQA, R-2S4A6, R-48XTJ (no
  branches on a harness), R-7NVTN (no new startup sweep or lock), R-R68CG (a terminal and a chat settle different
  launches), R-F64VS (a change that conflicts with what the maintainer confirmed is raised, not settled), R-TPVZ8,
  R-JYCGP, R-20YJ5 (tests).

### Must change

No rule's meaning. If the shared code goes in a new file, its claim and its mention in
`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md` are added with it, along with R-1QVQG, R-ZKTPS and
R-NEB0H in its `implements_rules`, and the `enforced_by` lines of R-C0AHZ and R-BQ832 name its tests if it has any, as
described under "PRs".

### Concerns

- Older or newer components (R-3BX7G): no. No message changes.
- Running hosts and their formats (R-6D400): no change to either, but the moved code starts, reads and ends them, so the
  tests with real hosts are part of the evidence.
- What survives a restart (R-ZM4W8): no format changes. The order in which the launch, the address and an undo are saved
  has to stay, because recovery relies on it.
- Sessions from an older Farhelm (R-QMPWJ): yes. Their first Restart after an update goes through this code, with
  whatever their records lack. What is accepted from them doesn't change.
- The release site (R-RDJKN) and installing or updating (R-C5698): no.
- Commands or output that agents see, outbound connections, credentials, trust, destructive actions: no change.
  Restarting ends processes, and what may be ended and when is covered above.
- Branches on a particular agent or provider: none may be added. Terminal and chat are two ways of hosting an agent, and
  the differences between them go in each one's own steps.
- Short UI operations: not applicable, since there is no UI.

## Release note

No release note needed.
