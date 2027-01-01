# Split the first half of Restart

## Goal

Before Restart records a new launch, it does two different jobs. It works out whether and how the session's conversation
can be resumed, which only Restart asks. And it deals with what earlier launches left running, stops the old agent and
collects its history, which Replace will need too. Today the two are mixed in one long function for an agent in a
terminal and another for an agent shown as a chat. This plan separates them in each. It is milestone 3 of
`efforts/replace-agent-in-place.md`. Read the whole brief first, including "After milestone 2" and "Findings: how the
two Restarts compare", whose part "What happens before a new launch is recorded" describes what must not change.

Nothing users see changes. No message, outcome, order of refusals, stored format or timing that somebody could notice is
meant to differ.

Accepted when:

- In each kind of Restart, the steps that settle leftovers and stop the old agent are functions of their own. They take
  the old agent and what the user agreed to stop, and nothing about the new launch or the conversation it will open. The
  one exception is described under "The chat".
- What only Restart asks is outside those functions.
- The terminal's steps and the chat's stay separate. Nothing is merged because it looks alike.
- Nothing is added that only tests, or only a future Replace, would call. Restart uses every piece.
- The existing tests pass with only the changes "Tests" allows.
- The report says how clean the separation came out.

## Decisions already made

Settled with the maintainer:

- **The two first halves aren't merged.** They share code only where it fits without special cases.
- One milestone is planned at a time, and the effort is reassessed after each. Don't start on milestone 4, and don't
  prepare code for it or for Replace beyond this split.
- Each PR is reviewed by a fresh Opus agent at high effort and, in addition, by a fresh GPT 6.3 Astra agent at high
  effort.
- No release note for this plan. The effort gets one when it is finished.

Planner's choices, which a reviewer may challenge:

- **The shared second half isn't touched.** `core/relaunch.rs` and its `Restart` trait stay as they are. Splitting that
  trait belongs to milestone 5.
- **Code stays in the file it is in today,** apart from a helper that reads better beside the ones it calls. See "PRs"
  for what a move needs.
- **Bugs found on the way are recorded, not fixed.** Some are already known, see "Known bugs in this code".

## Implementation outline

### The code today

All in `crates/farhelm-supervisor/src/service/`:

- Shared opening: `restart_session_named` in `core.rs`, up to where it calls `restart_direct_session` for a chat.
- Terminal: the rest of `restart_session_named`, up to where it spawns the task that runs `relaunch`.
- Chat: `restart_direct_session` in `core/direct_agents.rs`, up to where it builds the `Opening` for `relaunch::run`.

Several steps are functions already: `settle_outstanding_launches`, `restart_seed` and `retire_gone_launch_records` in
`core/host_restart.rs`, `stop_live_agent` in `sweep.rs`, and `settle_earlier_agent_hosts`, `read_newest_settled_host`,
`reconnect_working_chat`, `sweep_before_direct_restart`, `end_earlier_agent_hosts`, `restart_may_close` and
`restart_carry` in `core/direct_agents.rs`. Build on them. What's missing is the layer above, which is written out
inline in between Restart's questions.

The functions below are described by what they do. Names, signatures and whether a step is a method or a small struct
are the executor's choice. Prefer plain functions that return what the caller needs next. A type is worth it where it
stops a caller from skipping a step, such as stopping without having settled.

### The shared opening

Two parts can become functions. Everything between them stays in sequence.

- **Admission:** the directory admission lock and then the session's lifecycle claim, the sealed environment, an
  unresolved archive or checkout plan, an original checkout that isn't ready, releasing the directory admission, and
  whether this supervisor may record. The checkout check also refuses a missing folder and one that is no longer the
  checkout Farhelm made. It hands the lifecycle claim back to the caller. Replace needs most of this. Whether it needs
  the check of the original checkout is open: today's Replace starts a new session, which that check doesn't apply to.
  Say so in the report.
- **Can this session's conversation be resumed?** From the refusal for a run known to continue no conversation through
  the one for an unavailable offer. That includes the refusal to change the agent type, and the one for a report still
  being retried. It changes nothing and returns a refusal or nothing. Their order decides which message the user gets.

What's in between stays inline, in order: the report drain, the sample of pending reads taken before the stored
conversation is read (only the second part uses it), the checks of the active and the approved launch, saving a chat's
conversation and settings, the durable snapshot, and whether a bulk action may include this session. The bulk check
isn't about resuming.

Two refusals in there are Restart's own: the one for a Claude chat without an approved launch
(`require_restart_source`), and the one for a launch that can't be restarted, such as an old Grok
(`restart_compatibility_refusal`). They can't move into the second part, because they come before a chat's conversation
and settings are saved. Don't count them in the report as something Replace could use. Replace with is the way out of an
old Grok session.

### The terminal

1. **Look at the old agent.** Whether it is alive, and the processes to start the sweep from: the live one, a child that
   outlived its host, or one that a failed create kept. Nothing is changed. A failed probe is an error and never counts
   as not running. Then the first check of the user's consent.
2. The checks on the new launch that follow today (the Grok version and the scope manager) stay with the caller, between
   1 and 3.
3. **Settle and stop.** `settle_outstanding_launches`, the second check of consent, then `stop_live_agent` or the sweep
   for leftovers with its Podman notice, then `retire_gone_launch_records`. It returns what recording the new launch
   needs: the highest launch number seen and whether a later host was kept. The second consent check uses the liveness
   from step 1, not a new probe, and reads the working status afresh. A stop whose outcome couldn't be recorded is still
   a stop, and only warns.
4. **What only Restart decides after the stop.** Draining Claude's last report, taking over a rewritten form of the same
   conversation, and choosing between resuming and the prepared fresh command. One function that returns the command and
   its `LaunchPhase`, and updates the snapshot it was given. Every terminal Restart calls it, including a named one.
   Only the drain depends on there being a fresh command. The session is read from the store again in every case, and a
   failed read is an error that ends the Restart. It comes after the `restart_stopped` test hook and before the history
   is read.
5. **Collect the history** with `restart_seed`, as today.

Preparing the command, the folder checks, the check of a report-only resume target, the named reporter and the decision
to clear the capture stay with the caller. They are about the new launch.

### The chat

What comes before these steps stays with the caller, in order: the refusal to switch between chat and terminal, the
credentials, whether the launch is supported, Claude's original folder and the refusal of a name, and the choice of
conversation.

1. **Look at the old agent.** `direct_restart_may_stop` and the first check of consent. It uses the status the caller
   already sampled for choosing the conversation, and doesn't take another.
2. The caller's checks that follow today, through `restart_carry` and the comparison with the conversation last seen
   before a host went. They compare the live run before anything is settled, and have to stay there.
3. **Settle, then recover.** Two steps. First `settle_earlier_agent_hosts` with the wording of its refusals. Then
   `read_newest_settled_host` and the refusal when the recovered chat is working, which drops the other settled hosts
   and reconnects that one. Together they give the settled hosts and the run that was recovered, if any. The second also
   refuses when the transcript can't be read, which a Replace may not want, so say so in the report. Comparing the
   recovered run's conversation is Restart's question and comes after, in the caller. So does the mismatch put off in
   step 2, which applies only if there is still no conversation.
4. The caller prepares Claude's adapter and claims the Codex thread. Both are about the new launch.
5. **Close.** Under the attachments lock: `close_if` with the check of work and liveness, and taking the viewer in the
   same hold. Then tell the viewer. This step has the one exception: for Claude, the caller also has to say, inside that
   same hold, that the conversation is still confirmed and, where the reading names one, is still the one it chose. An
   unconfirmed reading refuses even with consent to stop. Let the caller pass that in as an extra condition on the
   reading. The step doesn't know what the condition is about, and a refusal reads as it does today. Without an extra
   condition, the step would do for a caller that doesn't care which conversation it ends.
6. Reading what the closed run carries stays between closing and looking for the running child. Choosing between that
   and the earlier decision (`carry_at_close`) is Restart's.
7. **Stop.** Find the child the runtime pinned, which may have outlived its host, or, with no runtime, the one a failed
   create kept. The two have different refusals. Then `sweep_before_direct_restart` and `end_earlier_agent_hosts`. Each
   failure reopens the previous runtime, if there was one, and keeps its own wording. It returns whether an agent was or
   may have been running. That has to be worked out before the settled hosts are drained, and it counts a run that step
   1 found running. The step borrows the settled hosts. The caller still needs what's left of them for the new launch's
   number and for ending the old host afterwards.
8. The caller selects the scope. If step 4 claimed a Codex thread and step 7 says an agent may have been running, it
   also repeats `verify_resume`. Without the claim that check must not run: it only knows Codex conversations, and would
   refuse any other agent after the stop. A failure in either reopens the previous runtime.

The thread claim is held by the caller from step 4 until the new runtime is published.

### What the split must not change

- **The order of every check and side effect.** When two things are wrong at once, the order decides which message
  appears, and what has already happened by then.
- **What a refusal leaves behind.** No new launch is recorded in any of these cases. The brief's findings have the
  details.
  - Until a chat's close, or a terminal's stop, that is the current agent, its viewer and its tabs, apart from what
    settling did (starters fenced, a recovered working chat reconnected) and what was saved before it.
  - From a chat's close on, its viewer has been detached, and a refusal reopens the old runtime if there was one.
  - If the old agent couldn't be checked or confirmed stopped, it may still be running, or be partly stopped. A
    terminal's request to stop may be on record by then.
  - Only after a confirmed stop is the old agent gone.
- **Settling comes before reading a terminal's history and before comparing a recovered chat's conversation,** because a
  leftover host can supply both. The comparison with a chat's live run comes before settling, so that a refusal there
  fences nothing. The checks that need the old agent stopped stay after the stop.
- **Locks and claims:** directory admission before the lifecycle claim and released before any process work, and the
  lifecycle claim held until the reply. A terminal's claim moves into the spawned task, and a chat's stays with the
  caller. No host connection or settled root is dropped earlier than today. The connections kept by the settle are used
  to end those hosts.
- **Who finishes the work if the client disconnects.** Don't add a task or a cancellation point inside the sequence.
- **Terminal tabs** are never settled or swept.

### Known bugs in this code

These are recorded in `review_feedback_queue/` and concern code this plan moves. Read them first, keep the behavior they
describe, and don't report them as new:

- `trailing-restart-newer-scope-work.md`: the terminal's sweep leaves out the scopes of later launches that are gone;
- `trailing-refused-restart-loses-creation-pin.md`: reopening after a refusal forgets a child that a failed create kept;
- `trailing-acp-clear-racing-restart-leave.md`, `restart-other-conversation-keeps-old-transcript.md` and
  `trailing-earlier-host-displace-newer-unsaved.md`: which conversation and transcript a chat carries;
- `trailing-restart-contract-promises-untouched-agent.md`: wording of a rule against the second check of a goal;
- `trailing-clear-named-resume-block-restart.md`: the claim on a Codex thread;
- `named-restart-reopens-previous-conversation.md` and `trailing-failed-named-restart-let-plain.md`: a named
  conversation;
- `trailing-restart-failed-sweep-omits-total.md`, `restart-erases-waiting-question-unrecorded.md`,
  `recloned-checkout-refuses-restart.md`, `withdrawn-conversation-called-never-captured.md`,
  `failed-restart-hides-stopped-agent.md` and `moved-folder-blocks-restart.md`: what the user is told or can do;
- `trailing-bq832-acp-summary-conflicts-pre.md`: wording of a rule about a chat's conversation.

A move that would fix one of these as a side effect is a change in what users see. Keep the old behavior, and say in the
report how easy the fix has become.

### Tests

The existing tests are the evidence, and they were extended in milestone 1 for this purpose. They should pass without
changes where they only use the product. Tests that call a helper directly may follow it when its name, place, signature
or return type changes. The setup, the failure they inject and the facts they assert stay the same. Show each such
assertion before and after in the PR. Anything more means the behavior may have changed, and has to be explained before
it is accepted. Don't keep an old function alive just so that a test needn't change.

Tests call some of this code directly, in `core.rs`, `core/host_restart.rs` and, under `core/tests/`,
`direct_agents.rs`, `claude_restart.rs`, `file_resume.rs` and `report_retry.rs`. Among it are `restart_direct_session`,
`restart_carry`, `carry_at_close`, `direct_restart_may_stop` and `restart_may_close`. Keep tests in their present files,
because rules name them there. If one has to move, update the rule's `enforced_by` in the same PR.

Existing tests already reach most of these steps through whole Restarts. Four branches that move have no Restart test:

- A terminal's stop whose outcome can't be saved, which only warns. Add one test of a whole Restart for it. The fault
  that `failed_outcome_write_keeps_the_stop_committed` injects should do. If it doesn't work for a terminal without new
  test machinery, leave the test out and say so.
- The second look at a Codex goal after a real stop, and Claude's conversation changing just before the close. The
  findings say why a fixture for a real stop isn't worth building. If Claude's condition becomes a function that can be
  called directly, test it with a changed conversation and an unconfirmed one. The test has to call the product's
  condition, not a copy.
- A chat whose child can't be read after the close.

Keep the branches that stay untested easy to see in the diff, and point reviewers at them in the PR description. No
other new test is required. Don't add one that only asserts that a step was called, and follow
`.agents/test-authoring.md`.

### PRs

Two, in this order. Each leaves both kinds of Restart working.

1. **The shared opening and the terminal.**
2. **The chat.** Removes the TODO entry "Separate Restart's own questions from stopping the old agent".

One PR is fine if it turns out small enough to review as a whole. More than two means the plan was wrong somewhere, so
run the scope reassessment first. Use `refactor:` as the type. Neither needs a changelog fragment.

Put the explanation where somebody will look for it: what each step promises, what it leaves behind when it refuses, and
why it sits where it does in the sequence, in its docstring, citing rules by ID instead of repeating them. Much of it is
in inline comments today. Move those with their code, and don't leave a second copy. Correct the module docs of
`core/host_restart.rs` and the docstring of `restart_direct_session` where they describe the old layout. The main
description of the terminal's sequence sits on `restart_session` in `core.rs`, which only tests use. Move it to
`restart_session_named`, correct it, and fix the links to it.

`core.rs`, `core/direct_agents.rs` and `core/host_restart.rs` belong to three different modules, and `sweep.rs` to a
fourth, each with its own list of rules. If code moves from one to another, run `scripts/spec-for` on both files, and
add the product rules it takes along to the new owner's `implements_rules` if they are missing there. Don't add a file
unless one is clearly better. It would need a claim of its own. If the "restarting host agents" entry in
`.agents/validation.md` no longer describes the code, correct it.

### When to stop

A step is worth separating if its signature is short. The steps that settle and stop also have to work without knowing
what runs next. Today's wording about Restart in their refusals, `CleanupAction::Restart` and the consent error don't
count against them. Leave those as they are, don't turn them into parameters now, and list them in the report as
something Replace would still need. If a step needs most of the caller's state handed in and out, leave it inline, and
say in the report what held it back. If that happens to the stop itself in either kind, try a simpler cut first and run
the scope reassessment. If it still doesn't work, deliver what stands by itself and is an improvement without the rest,
and recommend in the report how Replace should stop an agent instead. "Accepted when" then applies only to what was
kept. The last PR still removes the TODO entry, since what to do next is decided in plan review. This isn't a block.

## Requirement sources

- **The maintainer's request**, for the effort: "can we have a single implementation that just does this, that we try to
  get right, that is reused by all three of restart, replace, and replace with?" and "I want to schedule one plan at a
  time and re-visit after each". For this plan, the TODO entry named above and the decision not to merge the two first
  halves.
- **The repository:** the rules under "Spec compliance", and `AGENTS.md`, "Code rules" (no branches on a particular
  harness in shared code).
- **The planner's choices** are everything else in the outline. Challenge them if they get in the way.

## Running this plan

### The checkout

The plan runs inside a checkout of the GitHub repository `scode/farhelm`. The checkout is the nearest Git worktree or jj
workspace containing the session's working directory (a `.git` file counts as well as a `.git` directory). Never try an
enclosing one after the nearest fails. First confirm that one of its remotes points at that repository. If none does,
stop before the resume protocol, write nothing, and say that the plan must be started from a checkout of the project.
Every project path in this file is relative to the checkout's root.

### Resume protocol

The working log is the record `plan/split-restart-first-half`. After claiming the plan, run
`cargo xtask records path plan/split-restart-first-half` from the checkout root and use `log.md` in the directory it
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
Bookmarks are `plan/split-restart-first-half/<nn>-<short-name>`. Correct a PR by restructuring it, not by stacking a
correction on top, including PRs that an earlier run built. PRs stay drafts. Never mark one ready and never merge.
Follow `AGENTS.md` for commit messages and validation. Never edit `plans/`, the docs pages under
`website/src/content/docs/` or `scripts/docs-shots/`.

Leave `efforts/replace-agent-in-place.md` to plan review entirely: its `Status:`, direction, decisions, findings, open
questions, any `## Review of split-restart-first-half` section, and new TODOs for the effort.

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
> difference, including one that looks like an improvement. Check that the steps that stop the old agent take nothing
> about what runs next, apart from the condition the plan allows at a chat's close, and that no question only Restart
> asks is left inside them. Wording that names Restart is meant to stay. Say whether the split is easier to follow than
> the code it replaces. Check every changed test for a weaker assertion. Apply the whole of `.agents/test-authoring.md`,
> supplied here verbatim, to the tests. Report findings to the named file, most severe first, with the file, the quoted
> code, what is wrong, and the smallest fix. Edit nothing and touch no version-control state.

Address what they find before moving on.

### Scope reassessment

Before a substantial departure from the outline (an abstraction over hosts, one stop step for both kinds of agent, a
change to the shared second half or to Stop or Delete, a third PR), run a fresh-context review at your own model and
effort. Give it the request, the decisions, the outline, the current diff, and the proposed departure: what changed, why
it's necessary, and which simpler alternative was ruled out. Do the same when the same piece keeps failing review,
before another round of repairs. Its charter:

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

- the status file is `farhelm-plan-split-restart-first-half-watchdog.json` in the parent directory of the executing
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
steps 11 and 12. In the report, reassess the effort: say how clean the separation is, list the steps that a Replace
could call as they are and what each of the others would still need, name any behavior that did change, say how this
affects the size and risk of the later milestones, and recommend how much to plan next, or stopping. Whether Restart has
held up in real use since milestone 2 is for the maintainer to answer in plan review. Say so, and don't guess.

## Effort

`efforts/replace-agent-in-place.md`

## Spec compliance

Reviewed at planning on main at `ea87ce1ac`, in two shards. No rule has to change and nothing needs the maintainer. The
review corrected what a refused Restart leaves behind, when a Codex goal is checked again, Claude's condition at the
close, where a chat's child is found, which opening checks are Restart's own, and the list below. Each correction
follows the code and rules that were reviewed, so they were verified locally.

The execution-time review runs once on the whole stack (`plans/.agents/executing.md`, "Executing one plan", step 11),
and `.agents/spec-compliance-review.md`, "Repeating a review", decides whether any of it is repeated. A rule change that
isn't listed here and needs the maintainer is a block.

### Must honor

The words beside an ID only say what it is about. Read the rule, since most have exceptions.

- Admission: R-3J0VK (a sealed environment), R-RASGT (the folder can be entered), R-D2NYC (the program can be found
  before anything stops), R-SMPC8, R-AB6EZ (what older sessions stored), R-K32D7 (a chat's conversation and settings are
  saved first), R-GF2WF (the product rule for the seal), R-TNJT3, R-FRD6K (an original checkout), R-19H3A (an edited
  launch is checked before anything stops), R-QK3AE, R-B9YFG, R-CRBR1 (an agent's Restart runs only what was approved).
- Whether and what Restart resumes: R-8J5JV, R-VE4WN, R-RG0ME, R-F9K19, R-3XDE5, R-JB9SF, R-2S4A6, R-8NVQA, R-0B625,
  R-S249S, R-W5NN8, R-A6JEC, R-V4QDG, R-93YG7, R-BPTZ2, R-K9YVJ (the offer and a named conversation), R-816JY, R-H13YT,
  R-GPBTV, R-XH7Z4, R-ARERC (a missing or unread record), R-C34JG, R-1DHJ0, R-0GZCQ (the reason given), R-D5TWK,
  R-KA324, R-PQBQ7 (a Codex goal), R-RQBTB, R-MJ1HM, R-FYFY9 (Grok).
- Claude's fresh start: R-KFY26, R-0ZB62, R-3NW63, R-31KTP, R-K0Y45, R-D91AD, R-MY1TD, R-8G7M0, R-XV9Y4, R-WEHG3,
  R-JVJKA.
- Keeping or clearing the saved conversation: R-CMP9H, R-WX9A9, R-Y1EFX, R-MMHAC, R-7ST9B, R-BHV21.
- Consent: R-ZHVGQ, R-2AHS7, R-BB0YW, R-SBZ3E, R-CR7XB, R-9BG71, R-MSEN9, R-N0Z5E (background work counts as working).
- Settling leftovers: R-RZ3CE, R-R68CG, R-9QPBX, R-BQ832, R-5P8S9, R-XKDVE, R-H47Y8, R-6EKEX, R-6BT3F, R-SQ6T4, R-M9NRD,
  R-HADPJ, R-9K9QQ, R-K6QFQ, R-1PMHJ, R-HSF8C.
- Stopping: R-6EZDQ, R-KSHJ6, R-RS0C3, R-46B1R, R-KQHJK, R-TMNM3, R-SB991, R-A2RY0, R-FYA95, R-BYFGV, R-JGQCF, R-1P2ZG,
  R-0HSCX, R-WJ1HG, R-RZNNN, R-ZKTPS, R-XJFA6, R-650Q4, R-VWAAM, R-1E79V, R-CBH9A (tabs keep running).
- Viewers and history: R-J75PP, R-TK73X, R-8Y3CF, R-KZ016, R-KTME5, R-817Q5, R-E956A, R-PDDWJ, R-ACCKR, R-05KGH,
  R-V496Y, R-NKQG2.
- Credentials: R-ZVWEX, R-SQYV8 (a chat's are read before the stop, a terminal's at the start).
- How the work is done: R-S6GA7, R-CWTPV (the supervisor finishes an accepted Restart), R-4TAK1 (an orderly stop
  meanwhile), R-JNRMR (the guard against host scans), R-48XTJ (no branches on a harness), R-7NVTN (no new startup sweep
  or lock), R-F64VS (a change that conflicts with what the maintainer confirmed is raised, not settled), R-QMPWJ
  (sessions from an older Farhelm), R-TPVZ8, R-JYCGP, R-20YJ5 (tests).

### Must change

No rule's meaning. If code moves between modules, the new owner's `implements_rules` and any `enforced_by` line that
names a moved test follow it, as described under "PRs".

### Concerns

- Older or newer components (R-3BX7G): no. No message changes.
- Running hosts and their formats (R-6D400): no change to either, but the moved code connects to them, reads them and
  ends them, so the tests with real hosts are part of the evidence.
- What survives a restart (R-ZM4W8): no format changes. The order in which a stop, its outcome and the new launch are
  saved has to stay, because recovery relies on it.
- Sessions from an older Farhelm (R-QMPWJ): yes. Their first Restart after an update goes through this code, with
  whatever their records lack. What is accepted from them doesn't change.
- The release site (R-RDJKN) and installing or updating (R-C5698): no.
- Commands or output that agents see, outbound connections, credentials, trust: no change.
- Destructive actions: this code ends processes. What may be ended, when, and with whose consent is covered above.
- Branches on a particular agent or provider: none may be added. The check for Claude's adapter in the chat's sequence
  exists today and stays in the caller.
- Short UI operations: not applicable, since there is no UI.

## Release note

No release note needed.
