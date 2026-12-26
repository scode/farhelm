# Agent commands, setup and checkouts

## Goal

The maintainer selected the following improvements from the User experience tweaks effort, one plan per area. Keep only
“extremely straightforward, minor changes” like wording or a handful of lines. The maintainer asked to exclude
nontrivial fixes, chose Opus at high effort for PR review and declined a release highlight.

Each filename below identifies one report under `efforts/user-experience-tweaks/`. Read it for the example, the existing
implementation and the checks. The sentence beside it defines the whole assignment even if the report suggests more.
Verify each example against the current checkout before changing it.

- `agent-help-prints-developer-notes.md` — Remove developer notes from command help and explain `--cwd`.
- `agent-command-outside-session-unexplained.md` — Explain when the command requires a Farhelm session.
- `agent-manual-never-spells-spawn-command.md` — Spell out `farhelm spawn` in the manual.
- `template-host-refusal-omits-host-option.md` — Mention `--host` when a template’s host is gone.
- `deleted-session-refusal-says-host-entry.md` — Explain that the session or its host may have been removed.
- `agent-checkout-refusal-mentions-preview.md` — Tell the agent to rerun the checkout command.
- `agent-template-name-taken-refusal-unclear.md` — Say that the template name is taken.
- `create-size-refusal-omits-first-message.md` — Name the first message as part of the encoded size without quoting its
  contents.
- `trailing-hook-band-copy-misstates-opt-in-and-suppression.md` — Explain when tracking takes effect and how long
  dismissal lasts.
- `old-grok-restart-lacks-next-step.md` — Give the next step for an old Grok session.
- `grok-restart-reason-too-technical.md` — Shorten the explanation of when Grok can restart.
- `global-post-clone-clear-says-this-host.md` — Match the checkout settings names and explain an unset folder.
- `checkout-errors-use-unknown-names.md` — Use the checkout controls’ labels in errors.

## Implementation and acceptance

Use the existing command help and built-in manual prose. Keep developer notes as ordinary comments. Explain the target
host path and the spawn inheritance requirement. Distinguish missing session context from incomplete configuration. Use
the existing create host refusal and shared session lookup errors without exposing IDs. Keep spawn separate. Add
conditional creation advice to the shared template refusal. Put checkout retry advice on the agent's existing checkout
conflict path and preserve the new-key requirement for keyed attempts. Name the encoded size without changing the count.
Keep Grok's verification condition and the app's distinct remedy. For tracking, correct only the remaining new-session
and temporary dismissal text in the hint and switch. Keep checkout subcommands and host overrides intact.

Keep the existing behavior. Change only text or how an existing control presents information already available to it.
Preserve diagnostic details, escaping, accessibility, machine-readable output, validation, consent and error semantics.
No new state, data flow, shared framework or website edits. If a report is stale or needs more than this, leave that
change out and explain why in the report. Carry on with the others.

Check each affected surface against the example, including adjacent cases that share its text. Update assertions that
pin old wording, keeping their behavioral checks. Use focused tests and inspect any affected GUI goldens per
`AGENTS.md`, "Tests and validation". Follow its "Changelog fragments" and "Conventional Commits" sections. Never
exercise the live install.

Keep the evidence for review. In the delivery report account for each filename, what changed or why it didn't, any
related reports it also addresses and whether another small pass is worthwhile. Leave the brief, status, direction,
decisions, effort index and report files to plan review, including the review section and any new TODOs. Remove only
this plan's TODO from `TODO.md` in the last PR. Run `python3 -B scripts/todo-picker.py check`.

## Running the goal

Follow `plans/.agents/executing.md`, "Executing one plan". First verify the nearest Git worktree or jj workspace
containing the working directory (including a Git file) has a remote for `scode/farhelm` on GitHub. If wrong, stop
before writing anything and report that the goal needs that checkout. Never try an enclosing checkout. Resolve all
project paths from this root.

After claiming, use `cargo xtask records path plan/agent-command-guidance` per `plans/.agents/outside-files.md`, "Files
outside the repository". Immediately invoke `agent-resumeable` with the absolute path of its `log.md`. Start fresh only
if absent. Otherwise read it all, reconcile against GitHub, local state, open PRs and Decisions, and resume per steps
5–7. Start the watchdog immediately after the resume protocol before delegating.

Default no-workhorse. Never load, invoke or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is
active, block before dependent work. Consider same-model, same-effort helpers when faster without loss of quality, in
separate workspaces for concurrent writers. Never route implementation to weaker models or lower effort. Keep delegates
within the outline and have them report dependencies, checks and incomplete work before attempting any expansion. You
own integration and PRs. Use native subagents or `scode-harness-shellout` for unavailable models. The PR reviewer below
and required resume check, blocked question and report cold reads, spec and user-facing text reviews in
`plans/AGENTS.md`, "Sub-agents this file requires", keep their prescribed roles and models.

Use `jjstack` for a linear stack of small draft PRs from `main@origin` or this plan's own open stack per step 6. Stay on
that base through delivery. Use `plan/agent-command-guidance/<nn>-<short-name>`. Group related edits, folding
corrections into their owning PR even on resume. Follow step 9 before each push. Never mark ready, merge or edit
`plans/` directly.

Before finishing each PR, send its actual checkout root, range or bookmark, acceptance criteria, a private findings path
and this charter to **one fresh Opus reviewer at high effort** without your conversation. Supply the full test authoring
checklist for test changes. Resolve findings before continuing.

> Review correctness, bugs, edge cases, invariants and behavior against the goal. Check design fit, simpler alternatives
> and language idioms. Write findings to the named file in severity order with file, quoted code, problem and smallest
> fix. Edit nothing else and touch no VCS state.

## Scope and decisions

Before a substantial departure or another round of repeated repairs, use a fresh reviewer at your own model and effort.
Reuse a suitable checkpoint. Give it the request, decisions, outline, diff, proposed change, reason, rejected simpler
alternative, private findings path and this charter.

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

Decide routine forks within scope, including close reuse calls after reassessment. Log significant choices and
alternatives as DECISION as they arise. Drop needless machinery. Never ask questions or make offers in conversation.
Record things to know and possible follow-ups in the report. A scope expansion, weaker guarantee or omission outside the
agreed fallback needs a decision. Continue independent work, then block per step 10. A review or log entry cannot grant
approval. Apply scope reductions to code and checks alike.

The goal is met when every listed case is addressed within scope or accounted for under the fallback, all required draft
PRs exist and passed review, and the latest Decisions are satisfied. Finish through steps 11–12, including the
whole-stack user-facing text review when applicable. Report delivery and closing follow the goal.

## Resource watchdog

Resolve the installed `scode-build-goal` skill's `scripts/watchdog` with realpath. Use Deno and that script only. Put
`farhelm-plan-agent-command-guidance-watchdog.json` in the executing checkout's parent, outside the record. Use it as
`--status` throughout. Run `sample` every 60 seconds with a separate `--path` for checkout, home, system temp, status
directory and scratch. Restart to add any new worktree or build directory on another filesystem. Keep default thresholds
(disk under 5 GiB or a quarter for volumes below 20 GiB, or under both 10% and 20 GiB, memory including cgroups under
both 10% and 4 GiB). Alerts repeat on another quarter lost and on recovery.

In Claude Code run `observe` then `sample` under separate 30-minute Monitors. Act on printed lines. On expiry rearm both
together observer first and check. Treat exit as failure. In interactive Codex load skillette and use
`skillette-codex-wake-on-exit` for separate runs, `observe --exit-on-event` first, then sample. Acknowledge owned
callbacks at turn ends, rearm the observer on event exit 10 and check. On STALE stop the hung sampler by handle, read
its stdout for alerts and restart. Ignore foreign callbacks.

Each session first prove delivery on fresh scratch statuses at `--interval 5` by the same mechanism. Check ALERT with
`--synthetic-alert`, exit on killing the test sampler by recorded pid, and STALE within two intervals of a missed sample
with observer first and `--stall-after 2`. Stop test runs. If unavailable or verification fails, including
noninteractive Codex, log it and use a plain background sampler with checks, no timer polling. Missing Deno stops
launches.

Run `check` after startup, events, recovery, at boundaries and before every launch. Pause launches on shortage, failure
or stale data until healthy. Free owned gated worktrees and caches or wait for or stop the responsible owned delegate.
Stop a failed sampler before restarting. Log unresolved shortage, repeated failure before first sample or persistent
unreadable source as a blocker and retry only at a natural boundary. Log handles, run directories, delivery method,
paths and running state for handoff. Reconcile any fresh prior sampler for this plan before starting yours, stopping it
via logged handles or its verified pid. Stop owned monitors at close via TaskStop or wake-on-exit stop as appropriate.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

The maintainer waived planning-stage spec review. No rule changes are planned or approved. Honor the existing contracts
and run normal spec routing and reading at execution. Check shared text against every caller. No changes to protocols,
persisted data, restart behavior, install layout, network requests, authority or harness and provider dispatch.
Human-facing text may change, including CLI prose where listed. Preserve commands, parsed fields and compatibility
markers.

Run the whole-stack review at step 11 and follow `.agents/spec-compliance-review.md`, "Repeating a review". Normal
landing review applies. An unlisted rule change needing the maintainer blocks per step 10. Verified local wording and
spec corrections do not restart ordinary review, scope reassessment or unaffected runtime checks.

## Release note

No release note needed.
