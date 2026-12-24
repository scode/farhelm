# Goal: distrust old tool details in every live conversation, not only a ready one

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

In a chat-view session (Antigravity (Farhelm)), a permission request often leaves out the command or diff it is about.
Farhelm then fills it in from what the agent said about that tool call earlier. If one of those earlier messages was
lost, the user could be shown an outdated command and asked to allow it. So Farhelm keeps a lost-tool-state guard: once
it is on, a request about a call the agent did not start afterwards is cancelled with a warning. The agent's answer to
the turn, or a `/clear` that opens a new conversation, turns it off.

Three smaller losses turn the guard on only in a ready session: a message Farhelm cannot use (a line it cannot read, or
a tool message that does not say which call it is about), a notification over 4 MiB, and a running call forgotten
because more than 256 ran at once. While `/clear` runs, or while a session starts or resumes, the same losses do
nothing. Make them count in every live conversation. Also give the warning for the first two its new words.

### Acceptance criteria

- Each of the three losses turns the guard on in any phase where the run has, or is opening, a live conversation: while
  it opens a new one or resumes one, while it applies the mode, model and effort, when it is ready, and while a `/clear`
  runs.
- None of them does while a `session/load` replays an old conversation. A long replay, or one with a huge or unreadable
  message, still leaves the first turn's requests alone.
- None of them does before a conversation is being opened (a login shell's banner can hold a stray `{`), or in a failed
  run.
- If a `/clear` fails, the old conversation goes on with the guard on. If it opens a new conversation, a loss from
  before that is forgotten. A loss during the new conversation's setup stays.
- A loss while the session starts lasts until the agent answers a turn, as one in an idle session does today.
- When the guard cancels a request after a message Farhelm could not use, or after a notification over 4 MiB, the
  warning reads: "the agent asked for permission about a tool call whose details may have been in a message that Farhelm
  had to ignore; the request was cancelled". The guard's other two causes keep their words, and so does the warning for
  a running call whose details were not kept.
- Everything else about these losses stays: the notices, which loss is named in the warning, that a waiting request
  stays answerable, that the turn stays certain, and that a start or clear goes on.
- Checkpoints keep their format. The guard is already saved in every phase.

## Decisions already made

The request, verbatim from `TODO.md`, "Immediate":

> **Cancel permission requests with possibly outdated details during `/clear`, start and resume too.** In an Antigravity
> (Farhelm) session, Farhelm cancels a permission request when an earlier message that may have described the command or
> edit was damaged, over 4 MiB, or forgotten because more than 256 tools were running. None of the three starts that
> protection while `/clear` is running, or while a session is starting or being resumed, so a later request can still
> show an outdated command and offer Allow. Cover both in one small change, with one rule for every live conversation.
> Keep an old conversation that is replayed on resume exempt. Leave updates about tools Farhelm never saw start, and
> updates sent in the form of a request, as they are. The go-ahead assumes that the fix is as small as the product
> council judged it to be, so come back if it isn't. It doesn't wait for the redesign in
> `efforts/direct-agent-slash-and-clear.md`. From plan `lost-tool-details`.

The maintainer selected this entry for planning without further instructions.

Settled with the maintainer:

- The product council decided on 2026-12-23 to close this hole for all three losses, while `/clear` runs and while a
  session starts or resumes, with a replayed old conversation exempt. The maintainer reviewed the decision and agreed,
  on the assumption that the fix is simple
  (`product-council/decisions/2026-12-23-damaged-message-approval-leftovers.md`, "Maintainer review"). That is the
  approval for extending R-2G0T3 to every live conversation, under `### Must change`.
- The check that cancels later permission requests after a line Farhelm cannot read (#6035) stays, and is extended to
  the same phases as the other losses. The maintainer was offered its removal and said to keep it.
- The warning's words change from "a message that was too large or damaged" to "a message that Farhelm had to ignore",
  in the code and in R-2G0T3. The maintainer confirmed them word for word.
- The review gate below, and that no release note is needed.

Binding repository constraints:

- R-A6JEC: a load's replay is the earlier run's history and must not affect the new run.
- R-AE47K: released checkpoint formats are frozen.

Planner's proposals, which you may change with a logged DECISION if the acceptance criteria still hold:

- One predicate for "this conversation is live" replaces the two "the phase is Ready" checks.
- Opening through `session/new` counts as live, though the agent has not named the conversation yet. A message lost then
  can be about it, and failing closed costs one turn's requests at most.
- When a resume fails and Farhelm falls back to a load, a guard turned on during the failed resume stays on. Clearing it
  would be easy, but keeping it is safe and this is rare.

Out of scope: updates about a call Farhelm never saw start, updates sent as requests, `rawInput` and `_meta`, how a real
output gap is handled, the words and limits of every other notice, and failing a Guarded clear (plan
`guarded-clear-any-loss`).

## Implementation outline

The planner checked the size claim in the request: it holds. The product change is one small predicate, two changed
conditions and one changed warning in `crates/farhelm-supervisor/src/direct_agent/acp.rs`, with no new state. The rest
is docs, one rule and tests. If you find that it is not small, that is a block, because the maintainer asked for it to
come back in that case.

One PR, titled as a `fix`:

1. Add the predicate to `AcpDriver`, beside `loading()`: true in `Phase::Opening` unless `loading()`, and in
   `Configuring`, `Ready` and `Clearing`; false in `NotStarted`, `Initializing` and `Failed`. Match exhaustively.
2. Use it in `lose_kept_actions` and in `remember_call`'s eviction. `new_conversation_opened` already resets the guard,
   so a clear that succeeds needs nothing.
3. Correct the docs that state the old exemption: the module docs on lost output, `lose_kept_actions` (its NOTE about a
   running clear goes away), `remember_call`, and the docs of `on_line` and `on_dropped` in `driver.rs` if they repeat
   it. Cite R-2G0T3 instead of restating it.
4. In `ToolStateLoss::refusal`, end the `DroppedNotification` text with "in a message that Farhelm had to ignore". The
   saved cause keeps its name.
5. Edit R-2G0T3 as under `### Must change`, and add the history entry.
6. Bookkeeping: remove the `TODO.md` entry quoted above. This amends fixes that are not released yet, so edit their
   changelog fragments and add no new one (`AGENTS.md`, "Changelog fragments"). In
   `releasing/changelog.d/acp-overlong-tool-call.md`, replace the paragraph saying that such a message "doesn't lead to
   cancelled requests when it arrives while `/clear` is still running or while the session starts" with: "This also
   covers a message that arrives while `/clear` is running or while the session starts. Old messages replayed on resume
   don't count." In the same file, "when it couldn't read a message just before it" becomes "when it had to ignore a
   message just before it", and the second paragraph becomes: "Farhelm has to ignore a message that is too long (over 4
   MiB), such as an edit that sends the whole of a large file. The same goes for a message it can't read, and for one
   about a tool that doesn't say which tool." In `releasing/changelog.d/acp-too-many-tools.md`, remove the sentence "A
   tool Farhelm loses track of while `/clear` is still running is not covered." If one of them has been released by
   then, leave it alone and add a fragment of kind `fixed` instead.

### Tests

In `acp/tests.rs`, `an_unreadable_message_leaves_everything_else_alone` states the old exemption for a running clear and
for a start through `session/new`. Change those two parts: the loss is recorded; the clear still opens its conversation
and forgets it; after a start, a request about an unseen call is cancelled until the first turn is answered. Its
`session/load` part stays, as do `a_notification_dropped_during_a_load_guards_nothing` and
`a_replay_with_more_running_calls_than_are_kept_guards_nothing`, unchanged. Also cover:

- a clear that fails after each of the three losses: a request about a call from before is cancelled in the old
  conversation. Make sure this fails without step 2;
- a loss after the new conversation opened, during its setup, in a session that is not Guarded: the guard is still on
  once the clear finishes;
- a loss during a resume, and during setup after opening;
- a stray `{` line while the agent is still initializing: nothing is guarded.

For the warning's new words, change the text in `each_kind_of_loss_is_named_in_the_warning` and in the `IGNORED_MESSAGE`
constant, and the assertion in `a_request_about_an_overlong_tool_call_is_cancelled` (`runtime/tests.rs`). Correct the
docstrings that name the cause as a message that was too large, or too large or damaged: those two tests',
`after_a_dropped_notification_a_call_needs_its_whole_action_again`'s and
`an_unreadable_message_engages_the_lost_tool_guard`'s.

The three losses in the different phases fit one table, with the failed clear as its own case. Saving and restoring the
guard already has tests, and nothing about it depends on the phase.

### Scope reassessment

New persisted state, a new phase, or a change to when the guard ends would be a substantial departure. Before
implementing one, run a fresh-context review at your own model and effort. Give it the request, the decisions, this
outline, the current diff and the proposed departure (what changed, why it is necessary, which simpler alternative was
ruled out), a private findings file, and this charter:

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
working log: `log.md` in the directory that `cargo xtask records path plan/clear-start-lost-details` prints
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

Use the `jjstack` skill. Bookmarks are `plan/clear-start-lost-details/<nn>-<short-name>`. Keep a linear stack of small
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

The changed warning is in-app text, so run the user-facing text review once, at the end of the plan
(`.agents/user-facing-text-review.md`). The maintainer confirmed these words. If the review proposes others, keep them
and put its proposal in the report.

## Resource watchdog

Right after the resume protocol and before the first delegation, start the `scode-build-goal` skill's own watchdog, the
Deno script `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. Do not write another one.

- **Status file:** `farhelm-plan-clear-start-lost-details-watchdog.json` in the parent directory of the executing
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

- R-A6JEC: nothing in a load's replay reaches the new run's requests.
- R-AE47K, R-ZM4W8 (root `INTERNALS.md`): no checkpoint format changes. A guard saved while starting or clearing is a
  valid format 7 (or later) state.
- R-2G0T3 otherwise: how the guard ends, waiting requests, kept actions and the size limits.
- R-BWGME, R-3CZP5: which losses end a clear or fail a Guarded run does not change here.
- R-GB1W8: its notices, "ignored a line of the agent's output..." among them, do not change.
- R-ZE9PQ: a waiting request and the turn's certainty are kept.
- R-650Q4, R-S4ME6, R-5B6V2 (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`): delivery, superseded turns and tool
  call identity.
- R-48XTJ (root `INTERNALS.md`): no per-harness branch.

### Must change

**R-2G0T3.** It governs approvals, so it needs the maintainer. Extending it to every live conversation is approved
through the council decision, and the warning's words are confirmed word for word (see "Settled with the maintainer").
The `enforced_by` updates and the history entry follow from those two.

Summary, current text:

> and in a ready session, but not while a conversation clear runs, a live notification dropped past 4 MiB, a broken JSON
> line or a tool message without a readable call ID clears kept actions and engages the lost-tool-state guard alongside
> its warning; evicting a running call past 256 there also engages it, keeping the remaining tracked calls' actions
> intact

New text:

> and in a live conversation (one being opened, resumed or set up, a ready session, or a running conversation clear, but
> not a `session/load` replay), a notification dropped past 4 MiB, a broken JSON line or a tool message without a
> readable call ID clears kept actions and engages the lost-tool-state guard alongside its warning; evicting a running
> call past 256 there also engages it, keeping the remaining tracked calls' actions intact

Detail, first paragraph, current text:

> outside `session/load` replay in a ready session, however, it may have carried a `tool_call` or `tool_call_update`, so
> dropping it clears kept actions on running calls and engages the lost-tool-state guard alongside its warning. While
> the session starts or a conversation clear runs (R-BWGME), such a drop only warns. A request made after such a drop
> can then be about a call the dropped message started or changed, and be shown without what the message said.

New text:

> in a live conversation, however, it may have carried a `tool_call` or `tool_call_update`, so dropping it clears kept
> actions on running calls and engages the lost-tool-state guard alongside its warning. A conversation is live from the
> request that opens or resumes it until the run ends or fails, through its setup and a running conversation clear
> (R-BWGME), except while a `session/load` replays it, since those messages are about the earlier run's calls. A loss
> before the first turn therefore lasts until the agent answers a turn or a `/clear` opens a new conversation. One
> before a clear's new conversation opens is forgotten when it opens, and stays on when the old conversation goes on;
> one during the new conversation's setup lasts until the agent answers a turn there.

Detail, second paragraph, current text:

> In a live ready session (outside `session/load` replay, and not while a conversation clear runs, R-BWGME), evicting a
> running call engages the lost-tool-state guard too, silently:

New text:

> In a live conversation, evicting a running call engages the lost-tool-state guard too, silently:

and remove the paragraph's last sentence:

> A running call evicted while a clear runs is forgotten without the guard: if the clear fails and the old conversation
> goes on, a request about that call can be shown without what the call was reported to do.

Detail, the paragraph on kept actions, current text:

> In a ready session, outside a `session/load`, and not while a conversation clear runs (R-BWGME), two more messages
> have the effect of a notification dropped past 4 MiB,

New text:

> In a live conversation, two more messages have the effect of a notification dropped past 4 MiB,

Detail, the paragraph on requests whose action cannot be held whole, current text:

> (naming whether an output gap, a message that was too large or damaged, or an evicted running call caused the loss)

New text, confirmed word for word:

> (naming whether an output gap, a message that Farhelm had to ignore, or an evicted running call caused the loss)

Update `enforced_by` for new or renamed tests.

**History** (`spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`). Add a dated entry citing R-2G0T3: the
2026-12-23 entries limited these losses to a ready session, with the maintainer's confirmation; the maintainer has since
agreed to extend them to every live conversation except a load's replay. Cite
`product-council/decisions/2026-12-23-damaged-message-approval-leftovers.md` as the source. The entry also says that the
warning now names a message that Farhelm had to ignore, which is true of every message this cause covers, and that the
maintainer confirmed those words at planning. Leave the older entry that quotes the old words as it is. No rule is added
or retired.

### Planning checklist of concerns

- R-3BX7G (supervisor wire): no. No message changes.
- R-6D400 (terminal and agent host wire): no change to a stored format. Contract opened: R-AE47K.
- R-RDJKN, R-C5698 (release site, installer, updater): no.
- R-ZM4W8 (persisted state): no format change. The saved guard can now be present in `Opening` and `Configuring`, which
  never held it before; the restore checks do not tie it to a phase.
- R-QMPWJ (running sessions): no. An adopted session behaves the same from its next loss on.
- What an older or newer component sees: no.
- What survives a restart: the guard, as before, now in more phases.
- The CLI agents are taught, or what they see: an agent can have more requests answered cancelled. The changed warning
  is shown to the user only.
- An outbound connection, credential flow, trust decision or destructive action: yes, a trust decision. Requests are
  only ever cancelled where they were offered before. Contract opened: R-2G0T3.
- Per-harness or per-provider branches: no.
- Manifests: no new file, dependency or product part is expected.

## Release note

No release note needed.
