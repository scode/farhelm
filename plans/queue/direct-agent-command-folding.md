# Fold completed commands in direct agent sessions

In a directly integrated agent session, a command the agent finished folds to one line even when the agent never said
what the exit status was, and the line says so.

## The request

The TODO.md entry (bucket "Plan follow-ups"), verbatim:

> **Fold completed commands in direct agent sessions even when the exit status is unknown.** Show one line with the
> command and an explicit unknown exit status when the harness confirms completion but supplies no exit code. Keep
> failures, nonzero exits, refusals, cancellations and unfinished calls open. Manual folds win. Never infer success from
> output. From plan `direct-agent-turn-layout`.

Read the linked brief, `efforts/direct-agent-experience.md`, in full. "Command folding" holds the maintainer's decision
of 2026-12-22, and "How to judge the result" and "Constraints for every plan" apply. In short, a question answered in
two sentences was buried under several screens of command output, because Antigravity reports a finished tool without an
exit code and Farhelm kept every such command open.

## Acceptance criteria

1. A command stays open while it runs. When the harness reports that it completed, it folds to one line with the
   command, the number of output lines when there are any, `exit unknown`, and the duration when known. The same holds
   when the transcript is replayed or reattached, including from a checkpoint an older build wrote.
2. `exit unknown` is quiet secondary text. Nothing on the row suggests success.
3. Failed and cancelled commands, and commands still running or left without a finish after a gap, a lost session or a
   Restart, start open as they do today. So does a command whose permission request the user rejected, whatever outcome
   the agent then reports for it. No other kind of tool call changes its default.
4. Neither the command's text nor its output affects the default or the wording, even output that says it exited with 0.
5. A drawer the user opened or closed keeps their choice, through completion and reattachment. Opening a folded command
   shows the retained output as today.
6. A command folding above a reader who scrolled up leaves their rows where they were and isn't counted as new output.
7. At the default text size in a 720×560 window, `exit unknown` and the duration stay readable beside a long command. If
   the stat doesn't fit its existing share of the row, the line count is cut first.

## Decisions already made

From the maintainer's brief: everything under "Command folding". Manual choices win, only a documented zero exit may
ever show success, and Farhelm never reads status out of a title or output (R-K9N6P).

Planner's choices, open to a logged change if one proves wrong:

- Each command keeps its own line. Commands aren't grouped the way reads and searches are.
- The words follow the line count (`40 lines · exit unknown`), the order `failed` and `running` already use. The mock
  has them the other way round, but a folded row cuts its stat from the start, so this order keeps the status.
- A rejected request is a refusal even if the agent then reports the call completed. ACP doesn't say which status a
  rejected call ends with, and the stream already says which call a request was for and which kind of option was chosen.
- The wire doesn't change. No supported harness reports a command's exit status today, so there is nothing to carry. An
  unused exit-code field would be speculative.

## Implementation outline

One PR. Everything needed already exists in `crates/gui/farhelm-gui/src/direct_agent/`:

- `transcript.rs` decides the default (`default_open`, `default_open_for`). Its `confirmed_success` argument is always
  false, which is why commands never fold. Merge the two functions, since the argument was the only reason for the
  second, and fold an `Execute` only when it completed and wasn't rejected. Reads and searches also fold when cancelled;
  commands don't.
- For the rejected case, note it on the call when the answer arrives (`PermissionRequest.tool_call`, the chosen option's
  kind). Key the refusal by the call's stream ID, as folds are (R-5B6V2). It must hold when the answer comes before the
  call's first start, and when the agent reports the start again and a new drawer appears. A rejection that arrives
  after the call already folded opens it as a fold change, not as new output (R-Q76YA). Keep the record bounded
  (R-9AFFA): drop it once the transcript retains neither a drawer for the call nor the answer's line. A refused call may
  never get a drawer. Without the request in the retained transcript, the reported outcome decides.
- `tool_stat` builds the row's stat. Add the unknown exit status for a completed command there.
- Manual folds, replay and the reader's scroll position already go through the shared fold path (`tool_folds`,
  `update_tool_at`, `fold_rows`; R-W4Y0S, R-Q76YA). Reuse it and add no second path.
- Expect no change in `view.rs`. The stat's width cap, its cut from the start and the separate time column already do
  what criterion 7 asks. Check it at the 320 px pane floor too. If the words don't fit under the cap there, let the
  status exceed it rather than cutting it.
- Make every edit under "Must change" below in this PR, and update the comments on `default_open` and
  `default_open_for`, and `update_tool`, which state the old rule. Then run `python3 -B scripts/spec-for check`.
- Add a scene to `crates/gui/farhelm-gui/src/goldens/direct_agent.rs`: a prompt, several long completed commands with no
  exit status, a reported failure, and the reply, in normal and compact widths. Only the failure starts expanded.

Out of scope: an exit-status field on the wire, grouping commands, folding edits or other tool kinds, and the width at
which an open row's title wraps.

### Other harnesses

Antigravity reaches this through ACP, whose [tool call status](https://agentclientprotocol.com/protocol/v1/tool-calls)
has `completed` and `failed` and no exit code. [Codex app-server](https://developers.openai.com/codex/app-server/)
documents a status, exit code and duration on command items. The
[Claude Agent SDK](https://code.claude.com/docs/en/agent-sdk/typescript) reports whether a tool result was an error.
Neither is integrated here, and nothing in this plan waits on them. When one is, its integration decides whether it has
a documented exit status (R-48XTJ), and the shared transcript reads that. Recheck these pages before citing them in the
PR and say in the report whether they still read this way.

## Checks

- Unit tests in `transcript.rs` for criteria 1 to 5, including a rejected command that later reports completion. Cover a
  rejection before the call's start, one followed by a repeated start, and one after completion, each live and from a
  snapshot. Replace `tool_completion_alone_never_confirms_command_success`, whose premise this plan reverses, keeping
  its title-and-output case: such a command folds and still says `exit unknown`.
- Several view tests use a completed command as an open drawer (`collapsing_a_body_keeps_the_following_reply_in_place`,
  `a_command_copies_only_the_visible_body`, `a_ready_frame_expansion_preserves_the_reader_and_count`). Open the drawer
  first there and keep what they assert about scrolling and copying.
- A narrow-row test with the real text system (R-VE9DD).
- Check that `exit unknown` reaches assistive technology on the row both folded and open (R-R6TZG). The folded stat is
  painted in a canvas and the open one is unlabelled text, so the row's accessible name may need it, as `running` and
  `failed` then would too.
- One view test for criterion 6 with a command, covering both the reader's place and the count, beside the existing
  tests of a call folding as it finishes.
- Capture the affected scenes before changing anything. Compare before and after beside the Command stage of the
  [animated example](https://snippets.scode.org/s/turn-spinners/), with its compact output on and off, at the normal
  size and at 720×560. Review every changed golden and publish them as `scripts/check-gui-goldens.py` and
  `scripts/gui-goldens.py` describe.
- In the running desktop app (`scripts/gui-agent.py`) with a simulated agent, watch a long command run, finish and fold,
  both following the newest rows and scrolled up.

The PR removes the TODO.md entry. Leave the brief alone: `Status:`, direction, decisions, any `## Review of` section and
new TODOs belong to plan review. Amend the unreleased fragment that describes these folded rows
(`releasing/changelog.d/direct-transcript.md`) if it hasn't shipped in a stable release by then, else add one. The user
docs say only commands with confirmed success fold; leave a pointer in `website/docs-notes.d/` rather than editing the
page.

## Checkout and resume

Run inside a checkout of `scode/farhelm`. Take the nearest Git worktree or jj workspace containing the working directory
and check that one of its remotes points at that GitHub repository (SSH and HTTPS URLs both count). Never fall back to
an enclosing checkout. If the check fails, write nothing, stop, and say the goal must start from a checkout of the
project. Every project path here is relative to that checkout's root.

Then invoke `agent-resumeable` on this plan's working log: the record `plan/direct-agent-command-folding`, whose
`log.md` is in the directory `cargo xtask records path plan/direct-agent-command-folding` prints once the plan is
claimed (`plans/.agents/outside-files.md`, "Files outside the repository"). If the log exists, read it, check it against
jj and GitHub, and resume. If it doesn't, this is a fresh start. Follow `plans/.agents/executing.md`, "Executing one
plan", throughout. This plan never edits `plans/`; only the queue script moves its state.

## Execution mode

This plan uses no-workhorse mode, chosen for this queue. Don't send any unit of your own decomposition to a weaker model
or a lower effort than your own, and don't invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If
galaxy-brain is already active, this is the instruction to stop it. Sub-agents at your own model and effort are fine
where they finish the work sooner without costing quality. Agents that might conflict can use separate worktrees or jj
workspaces, and you merge the results. Launch a model your harness can't reach natively through
`scode-harness-shellout`.

The checks in `plans/AGENTS.md`, "Sub-agents this file requires", are exempt from the delegation limits above: the
resume check, the cold reads, the spec-compliance reviews and the user-facing text review. So are the review gate, which
runs on the model named below, and the scope reassessment, which runs at your own model and effort.

## Pull requests

Build a linear stack with the `jjstack` skill, based on `main@origin`, or on this plan's own open PRs when resuming.
Never base it on another plan's PRs. Set it up per `plans/.agents/executing.md`, "Executing one plan". Bookmarks are
`plan/direct-agent-command-folding/<nn>-<short-name>`. PRs stay drafts. Never mark one ready and never merge.
Restructure a PR that needs correcting, including one an earlier run built, rather than adding a correction on top.
Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" and "Tests and validation", and the instruction file
for every path you touch.

### Review gate

Before finishing a PR, have it reviewed by one fresh-context agent running the Claude `opus` model (Opus 5.6) at `high`
effort. This is an explicit demand for that model and effort. Give it the checkout's root, the commit range, this goal,
the file for its findings, the full text of `.agents/test-authoring.md` when the PR touches tests, and this charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. For a PR that changes what the pane draws, open
> the before and after captures beside the reference frames and report visible differences in hierarchy, spacing,
> clipping and contrast. Report findings to the named file, most severe first, with the file, the quoted code, what is
> wrong, and the smallest fix. Edit nothing and touch no VCS state.

Resolve what it finds before moving on.

### Scope reassessment

Before a substantial departure from the outline above, get a fresh-context review of it with this charter. Supply the
request, the decisions, the outline, the current diff and the proposed departure: what changed, why it's necessary, and
which simpler alternative was ruled out. Repeated corrective reviews of one component also call for this before another
repair round. Don't schedule it periodically or run it for every helper.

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

A close reuse-versus-duplication call within the agreed scope is yours to decide after that review. Log it as DECISION.
Give delegates bounded units within the outline. A new mechanism one of them turns out to need is reported back to you
and left unbuilt, with the checks and the incomplete work stated honestly.

## Resource watchdog

This is mandatory. Right after the resume protocol and before the first delegation, start the watchdog script that ships
with the `scode-build-goal` skill, `scripts/watchdog` beside its `SKILL.md`, with symlinks resolved. Its module docs
describe each subcommand. The status file is `farhelm-plan-direct-agent-command-folding-watchdog.json` in the parent
directory of the executing checkout, derived as `scode-build-goal`'s "Placing the files" says, and never in the record's
directory. Resolve all of these to absolute paths before starting.

- Watch the checkout's root, the home directory, `/tmp`, the status file's directory, your scratch directory, and any
  worktree or build directory you later make on another filesystem (restart the sampler with it added). Use a 60-second
  interval and the default alert levels.
- In Claude Code, run `watchdog observe --status <file>` under the Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout. When either is
  re-armed or restarted, stop the other and arm both again, observer first, then run `check`. An expiry notice is
  routine. A monitor exit is a monitoring failure.
- In Codex, use `skillette-codex-wake-on-exit` for two runs: `observe` with `--exit-on-event` first, then `sample`, then
  run `check`. On each observer callback, acknowledge it and arm a fresh observer. After `STALE`, also stop the hung
  sampler with `wake-on-exit stop`, act on any alert in its `stdout.log`, and arm a new one. Then run `check`.
- On `ALERT`, `WORSE` or a failing `check`: stop launching delegates, remove gated worktrees and build caches this run
  owns, and wait for or kill the delegate most likely responsible. Resume launches only once `check` passes. If nothing
  you own frees enough, log a blocker and keep launches paused. A `STALE` or `ERROR` line, a monitor exit, or a `check`
  that fails on heartbeat age or an unreadable source also pauses launches until monitoring is restored. A sampler that
  dies again before its first sample is a logged blocker, retried only at the next natural boundary.
- Run `watchdog check --status <file>` before every workload launch and at natural boundaries.
- In each session, prove the mechanism first on throwaway status files in your scratch directory with `--interval 5`: a
  sampler with `--synthetic-alert` delivers `ALERT`, a sampler killed through the `pid` in its status file is reported
  as an exit, and one with `--stall-after 2`, watched by an observer armed first, produces `STALE`. Then stop them.
- If neither mechanism works, say so in the log, run the sampler as a plain background process and rely on `check`.
  Don't poll on a timer. Without `deno`, launches pause until it's installed.
- Record the handles, paths and mechanism in the log and carry them through every handoff. On resume, stop an earlier
  session's monitors (through their handles, else the `pid` in a fresh status file) before starting your own. Stop the
  monitors when the plan closes.

## Decisions and blocking

Log major design choices in the working log with a DECISION label as they happen, especially ones that could reasonably
have gone another way.

Resolve routine forks within the agreed scope yourself. Drop planner-proposed machinery that turns out to be unneeded
when the requested behavior and the repository's rules still hold. A material scope expansion, a weakened guarantee or
an omitted behavior needs a fallback agreed here or the maintainer's decision. Without either, record the tradeoff, keep
going on independent work, and block per `plans/.agents/executing.md`, "Executing one plan", step 10. Neither a review
finding nor a log entry is authorization.

Never ask the maintainer anything in conversation, not even an optional question or an offer of more work. Every fork is
decided and logged, or it is a block. Things worth knowing and possible follow-ups go in the report as statements.

## Done

The goal is done when every PR in the stack exists and has passed its review gate, the acceptance criteria hold, and the
latest `## Decisions` entry, if any, is satisfied. Delivering the report and closing are the executor's own steps
(`plans/.agents/executing.md`, "Executing one plan", steps 11 and 12).

In the report, show the before and after captures beside the reference frames, say where to see the images and what
deliberately differs. Reassess the effort: what this work taught, and how much to take on next or whether to stop. The
brief asks that the maintainer sees the combined result of the redesign before direct Codex is planned, so recommend
that viewing rather than starting on Codex.

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

The planning review ran on this plan. The executor runs the execution-time review at `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11 (one review can cover both for a one-PR plan), and follows
`.agents/spec-compliance-review.md`, "Repeating a review". A rule change not listed here that needs the maintainer is a
block. Verified local text and spec corrections don't restart ordinary code review, scope reassessment or unaffected
runtime checks.

### Must honor

- R-K9N6P: no status read from titles or output; only documented interfaces.
- R-48XTJ: no harness-specific branch in the shared transcript.
- R-P2FZ3: a folded row is one line at every width, and manual folds stay put.
- R-W4Y0S, R-5B6V2: fold choices are keyed by the call and survive updates, rebuilds and reused IDs.
- R-Q76YA: folding on finish moves no reader and counts as no new output, live or replayed. A late rejection that opens
  a row does neither too.
- R-9AFFA: trimming and the row cache keep working when a command folds, and the refusal record stays bounded.
- R-VVYHG: the transcript stays bounded.
- R-TK73X: calls unfinished at a Restart show cancelled, so commands among them stay open.
- R-NZ6AQ, R-Z6HX9, R-NFHM0: a cut folded row, a cut stat included, copies its whole line and offers no links until
  opened.
- R-3WY57: known durations stay, unknown ones are omitted.
- R-MG4R6, R-6A50T: after a gap a missing finish isn't completion, and replay follows the snapshot's events.
- R-AE47K: checkpoints from older builds are read as they are, with no format change.
- R-0HQSX: folded commands can still be opened and read after the agent exits.
- R-N40W8: an answered or refused request's exact action in the ask bar is unaffected.
- R-TVR0D, R-67S0N: the command stays escaped host text; `exit unknown` is the app's own.
- R-R6TZG: `exit unknown` reaches assistive technology. Check the row both folded and open.
- R-Q52B9, R-WNZFC: stats stay one point smaller, at the existing text sizes.
- R-VE9DD: tests of what a narrow row cuts use the real text system.

### Must change

These follow directly from the maintainer's 2026-12-22 decision in the brief.

- **R-F20D9**, `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`. Follows directly from the brief.
  - Summary, current: "completed or cancelled read/search/fetch/think calls and completed commands with documented exit
    zero." New:

    > completed or cancelled read/search/fetch/think calls and completed commands, except refused ones and documented
    > nonzero exits. A completed command without a documented exit status says `exit unknown` and never suggests
    > success.

  - Detail, current: "A cancelled command stays open. A completed command folds only with positive evidence of exit zero
    under the harness's documented contract (R-K9N6P). Tool completion alone leaves the outcome unknown, including on
    replay from an older checkpoint. Neither the title nor the output proves success. All other calls stay open." New:

    > A command stays open while it runs and when it failed, was cancelled or refused, or has a documented nonzero exit.
    > It counts as refused once the user answers its permission request with a reject option, whatever the harness
    > reports afterwards and whether the call's start came before or after the answer (R-5B6V2). On replay, if the
    > retained transcript no longer holds the request, the reported outcome decides. Any other command folds once the
    > harness reports that it completed, including on replay from an older checkpoint. A finish missing after a gap is
    > not completion. Without a documented exit status the row says `exit unknown`. Only a documented zero exit with
    > successful completion may show success. Neither the title nor the output is evidence of status (R-K9N6P). All
    > other calls stay open.
    >
    > When a folded command's count and status don't fit their share of the row, cut the line count first.
    > `exit unknown` and the duration stay readable down to a 720×560 window at the default text size.

  - `enforced_by`: replace `tool_completion_alone_never_confirms_command_success` with its new name. Add the tests for a
    refused command and for the narrow row.
- **R-9AFFA** detail, `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`. Current: "so nothing of the request
  outlives its resolution but its one record line among the bounded items." New: "so nothing of the request outlives its
  resolution but its one record line among the bounded items and, after a rejection, the fact that its call was refused
  (R-F20D9), which goes once neither the call nor that line is retained."
- **R-Q76YA**, `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`. Text unchanged. Add criterion 6's command test to
  `enforced_by`.
- **`spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`**. No current entry. Add, and keep the 2026-12-21
  entry it supersedes:

  > - 2026-12-22 (R-F20D9): the maintainer chose to fold completed commands even when the exit status is unknown, and to
  >   say `exit unknown` on the row. This supersedes the 2026-12-21 decision to fold only on documented evidence of exit
  >   zero. Antigravity (ACP) supplies no exit code, so every completed command had stayed open and buried the replies.
  >   Failures, documented nonzero exits, refusals, cancellations and unfinished commands still start open.

### Concern answers

- Supervisor, terminal and agent host wire (R-3BX7G, R-6D400): no. The app reads events it already gets.
- Persisted state (R-ZM4W8): no. The default is computed when drawing and never stored, and a stored `Completed` keeps
  its meaning. Older checkpoints replay the same events, and their completed commands now fold (R-AE47K).
- Restarts and running sessions (R-QMPWJ): no.
- Installer, updater, release site (R-C5698, R-RDJKN): no.
- The agent-facing CLI, or what an agent sees: no.
- New connections, credentials, trust or destructive actions: no. The approval bar keeps showing the exact command.
- Per-harness branches: no.

## Release note

No release note needed.
