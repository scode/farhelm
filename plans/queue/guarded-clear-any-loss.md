# Goal: a guarded /clear fails on lost output even before its next setup step was sent

You are the executing agent. This file is self-contained: you have none of the planning conversation. It is run under
`plans/.agents/executing.md`, "Executing one plan", whose steps govern claiming, pushing, blocking, delivering and
closing. Where this file cites an instruction file, follow that file as it stands when you run.

## The checkout

The goal runs inside a checkout of the project, which is the GitHub repository `scode/farhelm`. The checkout is the
nearest Git worktree or jj workspace containing your working directory (the innermost one; a `.git` file counts). Your
first action is to confirm that one of its remotes points at that repository. If none does, stop before the resume
protocol, write nothing (the log included), and say that the goal has to be started from a checkout of the project. Do
not try an enclosing checkout instead. Every project path below is relative to that checkout's root.

Read the state of `main`, bookmarks and PRs when you start. Line numbers are left out on purpose; find the named
functions.

## The goal

In a Guarded chat-view session (Antigravity (Farhelm)), `/clear` opens a new conversation, switches it to guarded mode,
sets the model and effort, and then sends the prompts that waited. If agent output is lost after the new conversation
opened, the session is meant to fail, because the lost part could have said that the agent left guarded mode. One case
still goes on: the output is lost in the moment before Farhelm has handed the next setup step to the agent. Then a
prompt can run on a mode report from before the loss. Close that case.

"Lost output" means what it means in the rules today (R-2G0T3): a gap in the output, or a line over 4 MiB that does not
show that it is a notification.

### Acceptance criteria

- In a Guarded `/clear` whose new conversation has opened, output lost before the setup is finished fails the session,
  whether or not the setup step it waits for had reached the agent. Waiting prompts are dropped, each with a warning,
  and none is sent. The error is the one the other cases show today.
- When the clear's request for a new conversation has not reached the agent, a loss still ends nothing, Guarded or not.
- A `/clear` in a session that is not Guarded still waits for a setup step that had not reached the agent.
- An agent that is known to have closed its input during the setup is handled as before: the session does not fail,
  since no prompt can reach it.
- A late answer to a setup step that was still on its way when the session failed changes nothing.

## Decisions already made

The request, verbatim from `TODO.md`, "Plan follow-ups":

> **Fail a guarded `/clear` on lost output even before the model/effort request is sent.** After a guarded direct-agent
> `/clear` opens a new conversation and confirms guarded mode, losing agent output in the split second before Farhelm
> hands the follow-up model or effort request to the agent still lets `/clear` continue and deliver waiting prompts,
> because `R-BWGME` exempts an unsent setup request. An unsolicited notice in the lost output that the agent left
> guarded mode would then be missed. Fail the session unconditionally on any lost output after the new conversation
> opens in a guarded `/clear` (dropping waiting prompts with a warning, matching the rest of `/clear`) and update
> `R-BWGME` and `R-3CZP5`. From plan `guarded-clear-gap-fail-closed`.

The maintainer selected this entry for planning without further instructions.

`review_feedback_queue/trailing-guarded-clear-trusts-mode-before-gap.md` describes the same gap. It suggests either
marking the mode unknown or failing the run; the request settles on failing. This plan removes it.

Settled with the maintainer:

- In a Guarded `/clear` whose new conversation has opened, output lost before the next setup step reached the agent also
  stops the session: the user sees the error, the waiting prompts are dropped with a warning, and the user restarts it.
- The new texts of R-BWGME and R-3CZP5 under `### Must change`, word for word.
- As those texts say, this covers the mode switch itself too. If that step was still unsent, its answer would confirm
  the mode after the loss, so going on would be safe, but one rule for the whole setup is simpler.
- The review gate below, and that no release note is needed.

Binding repository constraints:

- R-3CZP5: no prompt reaches a Guarded conversation whose asking mode is not established.
- R-AE47K: released checkpoint formats are frozen.

Planner's proposals, which you may change with a logged DECISION if the acceptance criteria still hold:

- Reuse `clear_cut_short` and its error text. There is no new in-app wording, so the user-facing text review does not
  apply unless you change that.

Out of scope: one message Farhelm cannot read, or one update over 4 MiB, keeps today's behavior, here and in the setup
of a new or restarted Guarded session. A mode change lost in a ready session and the redesign in
`efforts/direct-agent-slash-and-clear.md` are out of scope too.

## Implementation outline

One changed condition in `crates/farhelm-supervisor/src/direct_agent/acp.rs`, in one PR titled as a `fix`:

1. Add a small helper for "the clear's new conversation has opened", meaning that no `Call::NewConversation` is pending.
   Three places run that search today: `clear`, `clear_cut_short` and `clear_undelivered`. Use it in all three. Leave
   the phase and Guarded out of it, since those callers need neither. (`state_in_format_one` runs the same search on a
   saved state, not on the driver. Leave it.)
2. In `on_gap`'s `Phase::Clearing` arm, call `clear_cut_short` when the plan is guarded and the new conversation has
   opened, whatever `clear_request_unsent` says. Otherwise keep today's condition.
3. Nothing recalls a setup step that is still queued for the agent, and nothing needs to. `fail` clears the pending
   requests, so `on_response` ignores the answer by its ID.
4. Correct the docs of `clear_cut_short` and `clear_request_unsent`, `on_gap`'s comment on the clearing arm, the trait
   docs in `driver.rs`, and any comment in `runtime.rs` that says an unsent clear step always keeps the clear waiting.
   Cite R-BWGME for the guarantee.
5. Edit the rules as under `### Must change`, and add the history entry.
6. Bookkeeping: remove the `TODO.md` entry quoted above; remove
   `review_feedback_queue/trailing-guarded-clear-trusts-mode-before-gap.md` and its `INDEX.md` entry
   (`review_feedback_queue/AGENTS.md`, "Lifecycle"). This amends a fix that is not released yet, so edit its changelog
   fragment and add no new one (`AGENTS.md`, "Changelog fragments"): in
   `releasing/changelog.d/acp-guarded-clear-lost-output.md`, "loses some of the agent's output while `/clear` is setting
   up the new conversation" becomes "loses some of the agent's output at any point while `/clear` is setting up the new
   conversation". The rest of it stays true. If it has been released by then, leave it alone and add a fragment of kind
   `fixed` instead.

### Tests

- Extend `a_guarded_clear_cut_short_by_lost_output_fails_whatever_mode_was_reported` in `acp/tests.rs`. It already loops
  over the mode step and the model step, and checks the error, the dropped prompt, that nothing was sent and that a late
  answer changes nothing. Run its gap cases with an unsent `OutboundKind::ClearSetup` as well. Make sure those fail
  without step 2. The effort step takes the same path as the model's and needs no case of its own.
- Split `an_adopted_clear_setup_unwritten_through_a_gap_keeps_waiting` in `runtime/tests.rs`. It runs a Guarded clear
  and expects it to go on, which this plan makes false. The Guarded clear now fails, and a clear that is not Guarded
  keeps the waiting behavior under test.
- Run the first half of `a_clears_setup_is_told_apart_from_other_protocol_messages` in `runtime/tests.rs` with a clear
  that is not Guarded, which should stop waiting and give the model-or-effort warning, and correct its docstring. It
  shows that only the clear's own kind of message counts as unsent. A Guarded clear would now fail whatever is unsent,
  and the half would pass without showing that.
- `a_gap_before_the_clear_reaches_the_agent_keeps_the_clear` must pass unchanged.

### Scope reassessment

A persisted "mode unknown" state, recalling a message already queued for the agent, or a change to launch setup would be
a substantial departure. Before implementing one, run a fresh-context review at your own model and effort. Give it the
request, the decisions, this outline, the current diff and the proposed departure (what changed, why it is necessary,
which simpler alternative was ruled out), a private findings file, and this charter:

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

Repeated corrective reviews of the same component also call for this before another round of repairs. A close
reuse-versus-duplication call within the agreed scope is yours to make after the review; log it as a DECISION.
Sub-agents you give work to stay inside this outline: an unapproved mechanism is left unimplemented and reported back.

## Resume protocol

After the checkout check, and once you hold the plan's claim, invoke the `agent-resumeable` skill with the plan's
working log: `log.md` in the directory that `cargo xtask records path plan/guarded-clear-any-loss` prints
(`plans/.agents/outside-files.md`, "Files outside the repository"). If the log exists, read all of it, compare it with
the open PRs and the repository, and continue from where the work stands. If it does not, this is a fresh start. Nothing
is logged beside the checkout.

## Execution mode

No-workhorse mode, the default for plans. Send no unit of your own decomposition to a weaker model or a lower effort
than your own. Do not invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already
active when you start, stop it for this goal. Sub-agents at your own model and effort are allowed when they would finish
the work sooner at the same quality. If concurrent agents could conflict, give them separate jj workspaces and merge the
results yourself. You own the stack and the PRs.

The review gate and the scope reassessment are not units of your decomposition. The review gate runs at the model and
effort named below, and the scope reassessment at your own. The sub-agents that `plans/AGENTS.md`, "Sub-agents this file
requires", lists (the resume check, the cold reads, the spec-compliance review, and the user-facing text review at the
model that file fixes) are exempt from this section too. Launch a sub-agent natively when the harness has the model, and
through `scode-harness-shellout` otherwise.

## PR discipline

Use the `jjstack` skill. Bookmarks are `plan/guarded-clear-any-loss/<nn>-<short-name>`. Keep a linear stack of small
PRs, with each spec edit in the PR whose code makes the old text false and the bookkeeping in the last code PR.

The base is `main@origin`, or this plan's own open PRs on a resume; never another plan's PRs. Set it up as
`plans/.agents/executing.md`, "Executing one plan", step 6 says, and stay on it: no rebase onto a newer `main` during
the run or before delivery. PRs stay drafts. Never mark one ready and never merge. When a PR needs correcting, including
one from an earlier run of this plan, restructure it instead of adding a correction on top. Never edit `plans/`.

Commit and PR text follow `AGENTS.md`, "Conventional Commits". Do not edit pages under `website/src/content/docs/` or
anything under `scripts/docs-shots/`. This change needs no `website/docs-notes.d/` note.

## Review gate

Before the PR is finished, have its changes reviewed by one fresh-context agent on **opus at high effort**. That is an
explicit demand for the model and effort. Its prompt names the repository root, the commit range or bookmark, a findings
file in your scratch directory, and carries this charter in full, since the reviewer has no other context:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS state.

Include this file's acceptance criteria in the prompt. For test changes, also give it the full text of
`.agents/test-authoring.md`. Address what it finds before moving on. The spec-compliance review comes after this gate,
not before it.

## Validation

Choose checks per `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, and `.agents/validation.md`,
"Finishing work" plus the entries that apply. This is a supervisor-only Rust change with spec, Markdown and test edits,
so expect the `farhelm-supervisor` direct-agent tests run through `python3 scripts/record-test-run.py`, clippy and
formatting, the test-sleep check, `python3 -B scripts/spec-for check`, `python3 releasing/check-changelog.py format`,
and `python3 -B scripts/todo-picker.py check`. Do not run the whole battery, and do not spend real agent turns. The
live-install fence in `AGENTS.md` applies throughout. After changing code, make the documentation pass over every
touched function, test and module.

## Resource watchdog

Right after the resume protocol and before the first delegation, start the `scode-build-goal` skill's own watchdog, the
Deno script `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. Do not write another one.

- **Status file:** `farhelm-plan-guarded-clear-any-loss-watchdog.json` in the parent directory of the executing
  checkout, derived as that skill's "Placing the files" describes. It never goes in the record's directory.
- **Watched paths,** each passed as `--path`: the checkout root, the home directory, `/tmp`, the status file's
  directory, your scratch directory, and any worktree or build directory you later create on another filesystem (restart
  the sampler to add one). The interval is 60 seconds, with the script's default alert levels.
- **Claude Code:** run `watchdog observe --status <file>` under one Monitor and
  `watchdog sample --status <file> --path <dir>...` under a second, both at the maximum timeout. When either expires or
  restarts, stop the other, arm both again with the observer first, then run `check`. An expiry is routine; a monitor
  exit is a monitoring failure.
- **Codex:** arm `watchdog observe --status <file> --exit-on-event` and then the sampler as two runs of the
  `skillette-codex-wake-on-exit` mechanism, then run `check` and carry on. After each callback, acknowledge it and arm a
  fresh observer. After a `STALE`, also stop the hung sampler through its handle, act on any alert in its output, and
  arm a new one. A `codex exec` session uses the fallback.
- **Acting on it:** on `ALERT`, `WORSE`, or a `check` that reports a shortage, stop launching work, remove worktrees and
  build caches this run owns, wait for or stop the job most likely responsible, and resume once `check` passes. If
  nothing you own frees enough, log it as a blocker and keep launches paused. On `STALE`, `ERROR`, a monitor exit or a
  failing `check`, pause launches, stop a hung sampler before starting another so that two never write the same file,
  and resume once `check` passes. A sampler that dies again before writing a sample, or a source still unreadable after
  a restart, is logged as a blocker and retried at the next natural boundary. `RECOVERED` and `FRESH` need only a
  `check`. Run `watchdog check --status <file>` before every new workload and at natural boundaries.
- **Verification,** once per session before the real monitors, on throwaway status files in your scratch directory with
  `--interval 5`: a sampler with `--synthetic-alert` delivers an `ALERT`; a sampler killed through the `pid` in its
  status file is reported as an exit; a sampler with `--stall-after 2`, watched by an observer armed first, gives
  `STALE` within two intervals of the missed sample. Stop the throwaway runs.
- **Fallback:** if neither mechanism exists or verification fails, log that, run the sampler as a plain background
  process, and rely on `check`. Do not poll the status file on a timer. Without `deno`, launches pause until it is
  installed.
- **Lifecycle:** log the monitor handles, status path, watched paths and mechanism, and include them in handoff notes.
  If the status file's heartbeat is still fresh at the start of a session, stop the earlier session's monitors through
  their logged handles, or else the `pid` in the file, before starting yours. Ignore callbacks from runs this session
  did not start. A resumed session runs `check` before its first launch. Stop your monitors when the plan closes.

## Decisions and the unattended fallback

Log major design decisions in the working log as you make them, labelled DECISION, with the alternatives, above all ones
that could reasonably have gone the other way.

Nobody is watching this run. Never ask the maintainer anything in conversation: no question tool, no optional question,
no offer of more work, no closing "should I also". Every fork is either yours to decide and log, or a block. Decide
routine implementation forks inside the agreed scope, and drop planner-invented machinery that the acceptance criteria
turn out not to need. Block, per `plans/.agents/executing.md`, "Executing one plan" (Blocking), when the remaining work
needs a material widening of scope, a weakened guarantee, a dropped acceptance criterion, or a rule change that needs
the maintainer and is not listed below. Finish independent authorized work first. A review finding or a log entry is not
authorization. Things worth knowing and possible follow-ups go into the report as statements.

## Done criterion

Every PR of the plan exists as an open draft and has passed its review gate, and the latest `## Decisions` entry in this
file, if there is one, is satisfied. Writing and delivering the report is your closing step under
`plans/.agents/executing.md`, not part of the goal. Merging is not yours.

## Spec compliance

Reviewed at planning per `.agents/spec-compliance-review.md`. The execution-time review is the one
`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11 require; with one PR, a single review can cover both
as step 8 describes. `.agents/spec-compliance-review.md`, "Repeating a review", decides whether anything is reviewed
again. Verified local text and spec corrections do not restart the code review, scope reassessment or unaffected runtime
checks. A rule change not listed here that needs the maintainer is a block.

All rule IDs below are in `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` unless another file is named. If a
sentence quoted as current reads differently on your base because another plan landed, make the same change to the text
you find. That is not a block as long as the approved meaning is unchanged.

### Must honor

- R-3CZP5 otherwise: what establishes Guarded, and what a failed Guarded run refuses.
- R-BWGME otherwise: a clear's discard and publication, the prompts held for it, and that a clear whose `session/new` is
  unsent keeps waiting.
- R-ACCKR: each dropped prompt gets its warning.
- R-650Q4: write-ahead delivery, and that a clear ended by a broken stdin does not fail the run.
- R-A6JEC: a failed or cut-short setup never updates the saved model and effort.
- R-AE47K, R-ZM4W8 (`INTERNALS.md`): no checkpoint format changes.
- R-2G0T3, R-GB1W8: what counts as lost output, and what an unreadable line and an overlong notification do, stay as
  they are.
- R-N0Z5E, R-ZE9PQ: how a failed run is shown.
- R-48XTJ (`INTERNALS.md`): no per-harness branch.

### Must change

The `TODO.md` entry asks for this behavior and names both rules. They govern permissions, so the maintainer was shown
the four new texts below and confirmed them word for word. Use them as they stand. The `enforced_by` updates and the
history entry follow from that settled behavior.

**R-BWGME**, detail, current text:

> Output lost while a clear runs (R-2G0T3) ends it where it stood, unless the request the clear waits for had not yet
> been handed to the agent, whose answer the lost output cannot have held: before the agent named a conversation, the
> old one goes on, with a warning; after, a Guarded launch fails the run unconditionally (R-3CZP5) and sends no held
> prompt, while a non-Guarded launch goes on with a warning that its model or effort may not be the old ones. The answer
> the clear waits for, as the first whole line after lost output, is still read (R-2G0T3).

New text:

> Output lost while a clear runs (R-2G0T3) ends it where it stood: before the agent named a conversation, the old one
> goes on, with a warning; after, a Guarded launch fails the run unconditionally (R-3CZP5) and sends no held prompt,
> while a non-Guarded launch goes on with a warning that its model or effort may not be the old ones. If the request the
> clear waits for had not yet been handed to the agent, the lost output cannot have held its answer, and the clear keeps
> waiting for it. A Guarded launch whose new conversation has opened fails even then, since the lost output may have
> said that the agent left its asking mode. When the clear keeps waiting, the answer it waits for is still read as the
> first whole line after lost output (R-2G0T3).

**R-3CZP5**, summary, current text:

> a Guarded launch that cannot be guarded fails before the first turn or cleared conversation's first (detail).

New text:

> a Guarded launch that cannot be guarded, or a Guarded clear that loses output after its new conversation opened and
> before its setup finished, fails before the first turn or cleared conversation's first (detail).

**R-3CZP5**, detail, current text:

> If lost output cuts a Guarded clear short after the new conversation opened, the run fails unconditionally (R-BWGME),
> even if an asking mode was reported before the gap.

New text:

> If output is lost from a Guarded clear after the new conversation opened, the run fails unconditionally (R-BWGME),
> even if an asking mode was reported before the loss or the setup step it waited for had not reached the agent.

**R-3CZP5**, detail, current text:

> A Guarded clear whose setup after opening is cut short by lost output (whether during Guarded's switch or while
> carried model or effort are being set, even if an asking mode was reported before the gap) also fails the run with no
> held prompt sent, with an error stating that output was lost while Guarded setup was unconfirmed.

New text:

> A Guarded clear that loses output during its setup after opening (whether during Guarded's switch or while carried
> model or effort are being set, on the terms above) also fails the run with no held prompt sent, with an error stating
> that output was lost while Guarded setup was unconfirmed. A setup step already queued for the agent may still reach
> it, and its answer changes nothing.

Update `enforced_by` in R-BWGME and R-3CZP5 for new, split or renamed tests. R-BWGME's names the test that is split.

**History** (`spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`). Add a dated entry citing R-BWGME and
R-3CZP5: the 2026-12-22 decision still left a clear waiting when its setup step was unsent, on the reasoning that the
lost output could not hold that step's answer; it could hold a mode change, so a Guarded clear now fails there too.
Record that the maintainer confirmed the new text of both rules at planning. No rule is added or retired.

### Planning checklist of concerns

- R-3BX7G (supervisor wire): no.
- R-6D400 (terminal and agent host wire): no change to a stored format. Contract opened: R-AE47K.
- R-RDJKN, R-C5698 (release site, installer, updater): no.
- R-ZM4W8 (persisted state): no. A failed run is saved as today.
- R-QMPWJ (running sessions): no.
- What an older or newer component sees: no.
- What survives a restart: a clear that a supervisor adopts mid-setup follows the new rule. The runtime test above
  covers it.
- The CLI agents are taught, or what they see: no new content. A setup step already queued can still arrive.
- An outbound connection, credential flow, trust decision or destructive action: yes, a trust decision, and it only gets
  stricter. Waiting prompts are dropped in one more rare case, as in the other failures of a Guarded clear. Contracts
  opened: R-3CZP5, R-BWGME.
- Per-harness or per-provider branches: no.
- Manifests: no new file, dependency or product part is expected.

## Release note

No release note needed.
