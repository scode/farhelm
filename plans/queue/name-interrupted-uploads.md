# Name every interrupted upload in grouped banners

## Settled goal

- **Name every interrupted upload in grouped banners.** Remove the three-name cutoff. Lead with count and outcome
  separately for files already sending and files never started. Keep arrival uncertain for the former and preserve the
  scroll limit. From plan `background-file-uploads`.

## Implementation and acceptance

Start in `crates/gui/farhelm-gui/src/notices.rs`, `crates/gui/farhelm-gui/src/terminal/attachments.rs`,
`crates/gui/farhelm-gui/src/terminal/attachments/tests.rs`.

1. In the interrupted-upload banner remove `NAMED_FILES` and the remainder summary. Keep the existing separate groups.
   Lead each with its count and outcome, including singular. Say that files already sending may or may not have arrived
   and that files never started were not sent. Follow with every file in order, including repeated names, and keep the
   captured nonempty session title.
2. Keep names as separate host values in `HostSentence`. Check long batches against wrapping, accessible text and the
   existing half-height scroll limit. Keep the last name and Dismiss reachable without stealing focus. Preserve the
   inline path, interruption routing, reset and dismissal identities.
3. Test mixed batches with more than three files in each group, repeated names, long and untrusted names, absent or late
   nonempty titles and singletons. Update existing wording assertions in session pane and terminal set tests, and
   inspect affected GUI goldens. Check actual rendered text through the last item and independent dismissal across a
   reset. No new delivery tracking or per-file banners.

## Run and resume

First verify that the checkout the executing session runs in is Farhelm. Use the nearest Git worktree or jj workspace (a
Git file counts), with root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. On mismatch stop without writing,
including the log. Never try an enclosing checkout. Use paths relative to that root.

Follow `plans/AGENTS.md` and the executor reading list, including `plans/.agents/executing.md`, “Executing one plan”.
After claim read the fresh goal and Decisions. Resolve `plan/name-interrupted-uploads` with
`cargo xtask records path plan/name-interrupted-uploads` and invoke `agent-resumeable` with the resolved path to its
`log.md`. Start fresh only if absent. Otherwise read it all and reconcile notes, actual work, open PRs and Decisions
before resuming. Follow steps 5–7 including the independent check of where this stands. Keep handoff material in the
record's `notes/` and follow `plans/.agents/outside-files.md`, “When records are pushed”.

No-workhorse mode is explicit. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Never delegate your own work to a weaker model or lower effort. Consider same-model, same-effort
parallel work if it helps, in separate workspaces for writers. Own integration and all PRs. Exempt the required resume
check, cold reads of blocks and reports, spec and user-facing text reviews under `plans/AGENTS.md`, “Sub-agents this
file requires”, and the gates below. Launch natively or use `scode-harness-shellout` when unavailable natively. Keep the
specified models and efforts.

### Resource watchdog

Immediately after log setup, before any delegation, follow `scode-build-goal`, “What the goal file must contain”,
Resource watchdog in full. Resolve that skill's `scripts/watchdog` with realpath. Use
`farhelm-plan-name-interrupted-uploads-watchdog.json` in the parent directory of the executing checkout, outside the
record. Reconcile and stop the previous owned monitors by recorded handles or verified sampler pid before starting your
own. Log handles, paths, delivery method and running state for handoff.

Verify each session on disposable status files at five seconds with synthetic alert, killed sampler exit and stall after
two samples (STALE within two intervals of the miss). Stop the probes. Arm observe before sample, then check. Use paired
30-minute Claude Code Monitors, rearming together on expiry. In interactive Codex use separate
skillette-codex-wake-on-exit runs with observe `--exit-on-event`, acknowledge and rearm on events. Ignore unrelated
callbacks. For exec, unavailable callbacks or failed verification log the fallback and use a background sampler with
boundary checks. Without Deno pause launches.

Sample every 60 seconds with a `--path` each for checkout, home, system temporary directory, status directory and
session scratch, restarting to add worktrees or builds on other filesystems. Use default disk and memory thresholds
including cgroups. Run `check --status <file>` before every workload launch and at returns, PR boundaries and handoffs.
On ALERT, WORSE, stale, exit, read failure or failed check pause launches. Reclaim only owned disposable output or stop
responsible owned work. Inspect missed alerts, stop hung samplers before restarting and restore monitoring. Log
persistent failure as a blocker and retry only at a natural boundary. Resume only on passing check. Stop owned monitors
at step 12.

## Scope and delivery

The outline proposes the smallest change. The TODO and later Decisions settle behavior. Before substantial departure or
another round of repeated repairs get a fresh review at your model and effort. Supply request, decisions, outline, diff,
proposed change, why needed and simpler alternative ruled out. Bound delegates to the outline and have them report
unexpected dependencies and unfinished checks before building anything extra. Use this charter.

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

Never ask in conversation, even to offer an option. Decide routine forks and log consequential choices and alternatives
as DECISION. Continue independent work. If scope, a weaker guarantee or missing approval needs the maintainer, follow
step 10 including cold read and queue block. Put caveats and possible follow-ups in the report.

Aim for one small PR. Use `jjstack` for a linear stack of draft PRs on step 6's `main@origin` base, resuming only this
plan's own open PRs. No mid-run or pre-delivery rebase. Use `plan/name-interrupted-uploads/<nn>-<short-name>`.
Restructure corrections into the owning PR including on resume. Before every bookmark push verify the claim with
`queue status` and push records per step 9. Never mark ready or merge. Follow `AGENTS.md`, “Conventional Commits”,
“Changelog fragments” and “Tests and validation”, including targeted recorded checks. Keep this release answer intact.
Remove the quoted TODO.md entry in the last code PR and remove any open `review_feedback_queue/` item explicitly fixed
in the PR fixing it under its own rules. Leave `plans/` to the queue script. Leave website docs pages and
`scripts/docs-shots/` alone.

Before finishing each PR require one fresh-context **Opus high** reviewer with no author conversation. Give the runtime
checkout root, range or bookmark, goal, a private findings file and the full test-authoring checklist verbatim for test
changes. Review correctness, bugs, missed cases, invariants and acceptance, design fit, simpler options and idiomatic
code. Report most severe first with file, quoted code, problem and smallest fix. Write only findings and touch no VCS
state. Resolve findings before proceeding. Done when every required draft PR exists, passes its gate and together they
meet the goal and latest Decisions. Report and delivery follow as closing steps.

## Spec compliance

### Must honor

- R-DYVZK reports each interrupted file once with send status, except Quit and kept recordings.
- R-6YTCT and R-P79B4 govern ownership and when interruptions surface.
- R-48FS7 and R-V5WP6 preserve notice ownership, host text and the first nonempty title.
- R-HNHN8 and R-53H0K preserve independent occurrences through reset until dismissal.
- R-PNXHJ caps the stack at half the window and preserves keyboard focus.
- R-0GZCQ, R-EDBS2 — Give a concrete report without losing a file.
- R-632BV, R-EH4TX — Never imply a sent file definitely failed.
- R-W5BYY, R-MC1DX — Quit is silent and recordings have their own recovery.
- R-2N7QS, R-EYM56, R-B403W — Report interrupted uploads by name across reset without reconciliation.
- R-M97AP — Use the existing notice center and alert style.
- R-07RYQ, R-7KPFS, R-BHA03, R-3K9DF, R-V21EK, R-N9C6S — Keep each value typed, escaped and isolated through the shared
  sentence.
- R-R6TZG, R-AMCX3 — Expose the complete text and announce it politely on appearance.
- R-W4PPP, R-HHRNV, R-4QMTF — Retain keyboard scrolling from the controls.
- R-F8C4B, R-T2TN6, R-T7BJX, R-VE9DD — Use existing GUI owners, render before querying and use real text metrics for
  wrapping.
- R-1ZM6T — keep reset cancellation unchanged.
- R-QGTVP — preserve the separate bounded terminal strip.

### Must change

In the banner PR update R-DYVZK in `CONTRACT/attachments.md` (summary and detail). This follows directly from the TODO.
Keep “Both reports say whether the upload was sent.” and append “Grouped notices lead with the count and outcome for
each group before naming every file. Files already sending may or may not have arrived. Files still queued were never
sent.”

### Concern checks

All six root triggers are negative. This GUI change leaves helm and supervisor messages (R-3BX7G), host handshakes and
replay (R-6D400), site and feedback traffic (R-RDJKN), formats, defaults and restart durability (R-ZM4W8), running
sessions and resumed conversations across upgrades (R-QMPWJ), and installation, updates, bundle and publication
(R-C5698) unchanged. No compatibility fixture, agent CLI or terminal contract changes. No new connection, credential,
trust decision, destructive action or per-provider or per-harness branch. Only the existing GUI report changes. Preserve
the transport and all local recording exceptions.

Run `scripts/spec-for` on actual paths and affected parts before editing and follow the routed rules. Check the
resulting spec tree. At `plans/.agents/executing.md`, “Executing one plan”, step 11, run the fresh whole-stack spec
review once from the step 6 base to tip, including all shards, then the required wording review if applicable. Apply
`.agents/spec-compliance-review.md`, “Repeating a review”, to all corrections. Verified local text and spec corrections
do not restart code review, scope reassessment or unaffected runtime checks. Block at step 10 for an unlisted rule
change requiring the maintainer unless Decisions cover it.

## Release note

No release note now; ask during the release.
