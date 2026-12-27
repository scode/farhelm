# Let Tab reach all approval controls on a default Mac

## Settled goal

- **Let Tab reach all approval controls on a default Mac.** Once focus enters the card, let Tab and Shift+Tab reach its
  buttons and waiting request headers regardless of Keyboard navigation. Preserve the raised warning's focus order. From
  plan `approval-card-focus-and-shortcut`.

## Implementation and acceptance

Start in `crates/gui/farhelm-gui/src/focus.rs`, `crates/gui/farhelm-gui/src/approvals/region.rs`,
`crates/gui/farhelm-gui/src/approvals/region_tests.rs`.

1. Extend the coordinator's existing `walk` eligibility check. Remember whether the walk started inside the approval
   region with no raised warning. Under restricted reach, include enabled button stops only while both start and
   candidate belong to that region. Preserve header order, scroll stops, reveal and the existing trap over a dialog or
   menu. Without a trap keep normal page exit. Avoid changing entry from the page or admitting unrelated page buttons on
   exit.
2. Check waiting header registration in the region and reuse its focus handles. Keep warning precedence, request arming,
   Copy ID landing, focus handoff, Escape and ordinary dismissal unchanged. No new key binding, answer policy or
   decision about closing layers opened from cards.
3. Inject restricted reach in the existing GUI harness. Walk both ways through Copy ID, enabled actions and multiple
   waiting headers on the page and over a dialog. Check that disabled controls stay outside the Tab order while busy
   answers remain focusable and ignore activation during the pause. Check header activation, page exit, modal isolation
   and raised warning order. Keep full navigation, Option-Tab and Linux working. Update reach comments (including the
   exception in `crates/farhelm-desktop/src/tab_reach.rs`), rules below and enforcement citations together.

## Run and resume

First verify that the checkout the executing session runs in is Farhelm. Use the nearest Git worktree or jj workspace (a
Git file counts), with root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. On mismatch stop without writing,
including the log. Never try an enclosing checkout. Use paths relative to that root.

Follow `plans/AGENTS.md` and the executor reading list, including `plans/.agents/executing.md`, “Executing one plan”.
After claim read the fresh goal and Decisions. Resolve `plan/tab-through-approval-requests` with
`cargo xtask records path plan/tab-through-approval-requests` and invoke `agent-resumeable` with the resolved path to
its `log.md`. Start fresh only if absent. Otherwise read it all and reconcile notes, actual work, open PRs and Decisions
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
`farhelm-plan-tab-through-approval-requests-watchdog.json` in the parent directory of the executing checkout, outside
the record. Reconcile and stop the previous owned monitors by recorded handles or verified sampler pid before starting
your own. Log handles, paths, delivery method and running state for handoff.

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
plan's own open PRs. No mid-run or pre-delivery rebase. Use `plan/tab-through-approval-requests/<nn>-<short-name>`.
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

- R-54J4H and R-613A0 preserve shortcut landing and header handoff.
- R-EN4P4, R-4PRNS, R-FSJA7 and R-1Q5TH preserve traps and warning priority.
- R-P1QYF and R-DK175 keep existing exit behavior.
- R-6DGH0 and R-4VRJV keep the pause before answers.
- R-4XB1H, R-7MSZ7 and R-8GH0R preserve reveal, registered stops and drawn focus.
- R-1AA63, R-GF2M4, R-8H1WV, R-WSGMQ — preserve arrival, entry, selection and Copy ID handoff.
- R-XBPQ5, R-KR9GC — keep modal isolation and raised warning priority.
- R-REG31, R-RPNXY, R-Y35VV, R-TJPYT, R-9K1CK — preserve safe return and input guards.
- R-R6TZG — preserve the pause and unavailable state.
- R-YNKQ8 — preserves destructive question traversal.
- R-J71VR, R-W4PPP, R-A06TZ, R-2ZY9Q, R-PQ114 — preserve coordinator ownership, reveal, scroll stops and drawn focus.
- R-RQX27, R-9CBSD, R-T7BJX, R-HSMRA — govern injected in-process checks.
- R-Z5KZB, R-YNWCW, R-0FVHQ — preserve traps and raised warning precedence.
- R-BTVHC — preserve safe return.
- R-GTEKC — retain coordinator ownership, drawn focus and reveal.
- R-KNSJK — retain keyboard scrolling and named stops.
- R-ZGZWJ, R-AVDHZ — retain usability, ordering and scrollable headers.
- R-KWAT6 — retain answer set, pause and unavailable state.

### Must change

The TODO settles keyboard reach. In the traversal PR make these edits.

- R-HHRNV in `CONTRACT/keyboard-focus.md`. In the summary after “Tab and Shift+Tab reach a destructive question's
  enabled answer buttons even with Keyboard navigation off.” and in detail after “including Cancel.” insert “Once focus
  is inside the approval region, Tab and Shift+Tab also reach its enabled buttons and waiting request headers with
  Keyboard navigation off, except while a raised tunnel warning is open (R-EN4P4).”
- R-MC09V in `crates/gui/farhelm-gui/src/focus/INTERNALS.md`. Keep the summary exception “except per R-HHRNV”. Replace
  “Off by default, it limits both to text fields, pop-ups and enabled answers to destructive questions (R-HHRNV).” with
  “Off by default, it limits both to text fields, pop-ups and enabled answers to destructive questions. A walk starting
  inside the approval region also reaches its buttons and waiting headers under R-HHRNV.”

### Concern checks

All six root triggers are negative. This GUI change leaves helm and supervisor messages (R-3BX7G), host handshakes and
replay (R-6D400), site and feedback traffic (R-RDJKN), formats, defaults and restart durability (R-ZM4W8), running
sessions and resumed conversations across upgrades (R-QMPWJ), and installation, updates, bundle and publication
(R-C5698) unchanged. No compatibility fixture, agent CLI or terminal contract changes. No new connection, credential,
trust decision, destructive action or per-provider or per-harness branch. Navigation changes no approval grant,
activation or destructive consent.

Run `scripts/spec-for` on actual paths and affected parts before editing and follow the routed rules. Check the
resulting spec tree. At `plans/.agents/executing.md`, “Executing one plan”, step 11, run the fresh whole-stack spec
review once from the step 6 base to tip, including all shards, then the required wording review if applicable. Apply
`.agents/spec-compliance-review.md`, “Repeating a review”, to all corrections. Verified local text and spec corrections
do not restart code review, scope reassessment or unaffected runtime checks. Block at step 10 for an unlisted rule
change requiring the maintainer unless Decisions cover it.

## Release note

No release note now; ask during the release.
