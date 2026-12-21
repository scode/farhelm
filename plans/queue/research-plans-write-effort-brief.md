# Make research and investigation plans record findings in the effort brief by default

Update `plans/.agents/planning.md`, `plans/.agents/executing.md`, and `efforts/AGENTS.md` so research and investigation
plans linked to an effort write their documented findings directly into the linked effort brief (`efforts/<slug>.md`) in
their PR by default, while ordinary code plans keep leaving the brief to plan review.

## Checkout check

This goal runs inside the checkout the executing session runs in, identified as the nearest Git worktree or jj workspace
containing the working directory (a `.git` file counts as well as a `.git` directory; never fall back to an enclosing
checkout). Its project identity is the GitHub repository `scode/farhelm` (any remote pointing at `scode/farhelm` on
GitHub matches, SSH or HTTPS, with or without `.git`). Confirm that the nearest checkout belongs to `scode/farhelm` as
your first action. If it does not, stop before the resume protocol, write nothing (including the log), and report the
mismatch. Every repository path below is relative to that checkout's root.

## Resume protocol

Right after the checkout check, resolve the plan's working log directory with
`cargo xtask records path plan/research-plans-write-effort-brief` (`plans/.agents/outside-files.md`, "Files outside the
repository"), and invoke the `agent-resumeable` skill with `log.md` inside that directory. Never create a log file
beside the checkout. If `log.md` already exists, read it in full and resume where the previous session left off —
cross-checking against VCS state and open `plan/research-plans-write-effort-brief/*` PRs on GitHub (GitHub is
authoritative for pushed commits) — rather than starting over. If it does not exist, this is a fresh start.

## Execution mode and delegation

No-workhorse mode (explicitly settled for this run). Do not send any unit of your own decomposition to a weaker model or
a lower effort than your own, and never invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any
point (if `scode-galaxy-brain` is already active, stop it). Same-model, same-effort sub-agents are allowed at your
judgment when they help finish sooner without costing quality; you own the `jjstack` stack and every PR.

The mandatory sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads of a
Blocked question or report, and spec-compliance review per `.agents/spec-compliance-review.md`) are exempt from any
delegation restriction and run per those rules. Launch any required model unavailable as a native sub-agent through
`$scode-harness-shellout`.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` skill's resource watchdog
(`scripts/watchdog` next to `scode-build-goal`'s `SKILL.md`, resolved with `realpath` at run time) to watch memory and
disk for the rest of the run:

- **Status file:** `farhelm-plan-research-plans-write-effort-brief-watchdog.json` in the parent directory of the
  executing checkout (derived per `scode-build-goal`, "Placing the files"), never inside the
  `plan/research-plans-write-effort-brief` record directory.
- **Watched paths (`--path`):** the executing checkout root, `$HOME`, `/tmp`, the parent directory holding the status
  file, your scratch directory under `/tmp/farhelm-tmp/<id>/`, and any extra worktree created on another filesystem.
- **Interval and defaults:** 60 seconds; default script thresholds (filesystem under 5 GiB free or under a quarter of
  size for < 20 GiB, or under 10% free while under 20 GiB; memory including cgroup limit under 10% available while under
  4 GiB).
- **Verification before real monitors:** On fresh throwaway status files in your scratch directory with `--interval 5`,
  verify delivery the same way as real runs (`--synthetic-alert` delivers `ALERT`; killing sampler via status-file `pid`
  reports exit; `--stall-after 2` watched by an observer armed first delivers `STALE`), then stop the throwaway runs.
- **Harness delivery:**
  - _Claude Code:_ Run `watchdog observe --status <file>` under one Monitor and
    `watchdog sample --status <file> --path <dir>...` under a second Monitor (30-minute timeout); keep the two in step
    whenever re-arming, observer first, then `watchdog check --status <file>`.
  - _Codex:_ Arm `watchdog observe --status <file> --exit-on-event` first and `watchdog sample ...` second via
    `skillette-codex-wake-on-exit`, then run `watchdog check --status <file>`. On callback, acknowledge, re-arm observer
    (and after `STALE`, stop the hung sampler via `wake-on-exit stop`, inspect its `stdout.log`, and arm a new sampler),
    then run `check`.
  - _Fallback:_ If neither delivery mechanism is available or verification fails, record why in `log.md`, run the
    sampler as a plain background process, and run `watchdog check --status <file>` before every new workload launch and
    at natural boundaries. Without `deno`, pause launches as a dead monitor.
- **Acting on alerts and lifecycle:** On `ALERT`, `WORSE`, or a failing `check`, pause launches, clean up owned
  scratch/caches, and resume only once `check` passes. On `STALE`, `ERROR`, or monitor exit, restore monitoring before
  launching more work. Record monitor handles, watched paths, and delivery mechanism in `log.md`; stop owned monitors on
  close (`plans/.agents/executing.md`, step 12).

## Goal and acceptance criteria

Make research and investigation plans linked to an effort record their documented findings directly in the linked effort
brief in their PR by default, while ordinary code plans keep leaving the brief untouched until plan review.

Acceptance criteria:

1. `plans/.agents/planning.md` distinguishes research and investigation plans linked to an effort from ordinary code
   plans: by default (unless the maintainer opts out for a specific investigation), the goal file instructs the executor
   to write its documented findings and open questions in a dedicated section of the linked `efforts/<slug>.md` in its
   PR and validate with `python3 -B scripts/todo-picker.py check`, while leaving `Status:`, existing direction and
   decisions, `## Review of <plan-slug>`, and any new TODOs strictly to plan review, and still including the
   reassessment and next-step recommendation in the delivery report. Ordinary code plans keep leaving the brief and any
   new TODOs to review.
2. `plans/.agents/executing.md` (step 11, `## Effort` check) matches `plans/.agents/planning.md`: confirm the completed
   TODO(s) are gone; for ordinary code plans, leave the brief alone; for research or investigation plans (unless the
   goal directs leaving the brief to review), confirm the documented findings and open questions are recorded in a
   dedicated section of the linked brief without changing `Status:`, existing direction/decisions, adding
   `## Review of <plan-slug>`, or creating new TODOs, and confirm `python3 -B scripts/todo-picker.py check` passes
   (`efforts/AGENTS.md`, "Reassessment"); in both cases include the reassessment in the report and never take later
   steps on the strength of the brief or create TODOs for them.
3. `efforts/AGENTS.md` adds a concise one-sentence cross-reference pointing to `plans/.agents/planning.md` noting that
   research and investigation plans record their findings directly in the brief in their PR by default while `Status:`,
   direction changes, `## Review of <plan-slug>`, and new TODOs remain with plan review.
4. `plans/.agents/reviewing.md`, `plans/.agents/executing.md` ("Picking"), `plans/AGENTS.md`,
   `plans/.agents/landing.md`, and `scripts/plans-landing/landing.py` stay untouched (do not add `efforts/` to the
   shared bookkeeping list and do not rewrite the general `plans/` fence).
5. `TODO.md` removes the completed `## Immediate` entry in the same PR.
6. Documentation-only validation passes: `dprint check` on all changed files, `python3 scripts/check-agents-md.py`, and
   `python3 -B scripts/todo-picker.py check` (no Rust, JS, or other runtime tests).

## Decisions already made

Settled with the maintainer during planning (do not silently reverse):

- **Maintainer-approved one-off carve-out for `plans/.agents/`:** Keep the general `plans/` edit fence
  (`plans/AGENTS.md`, "Editing rules"; `plans/.agents/landing.md`, step 3) unchanged. This plan's PR is explicitly
  authorized by the maintainer to edit `plans/.agents/planning.md` and `plans/.agents/executing.md` (while queue-owned
  paths `plans/queue/`, `plans/reports/`, and `plans/REPORTS.md` remain strictly off-limits). During landing
  (`plans/.agents/landing.md`, step 3), `landing.py bases` reporting `plans/ touched` for `plans/.agents/planning.md`
  and `plans/.agents/executing.md` is expected and authorized; do not block on those two files.
- **Brief edit boundary:** Research and investigation plans write their documented findings and open questions in a
  dedicated section of `efforts/<slug>.md` only — never modifying `Status:`, existing direction/decisions,
  `## Review of <plan-slug>` (which `scripts/plans-landing/landing.py`'s `require_review_record` checks as the
  batch-approval guard), or adding TODOs. The delivery report still carries the reassessment and next-step
  recommendation.
- **`efforts/AGENTS.md` cross-reference:** Add a one-sentence cross-reference in `efforts/AGENTS.md` pointing to
  `plans/.agents/planning.md` so an executor reading `efforts/AGENTS.md` before editing a brief sees immediately that
  research plans record findings in their PR by default.
- **Review gate:** Single fresh-context agent with the general review charter on **Opus 5.5 at high effort**.
- **Execution mode:** No-workhorse mode.

## Implementation outline and requirement sources

### Requirement sources (kept distinct)

- **User request (verbatim TODO):**
  > **Make research and investigation plans record findings in the effort brief by default.** Update
  > `plans/.agents/planning.md` and `plans/.agents/executing.md` so plans whose purpose is research or investigation
  > write their documented findings directly into the linked effort brief in their PR by default, rather than leaving
  > the brief untouched until plan review. Ordinary code plans keep leaving the brief to review.
- **Binding repository constraints:**
  - `AGENTS.md` ("Reading these instructions"): cite headings as `` `path`, "Heading" ``; keep repeated rules consistent
    across detail files.
  - `AGENTS.md` ("Tests and validation"): instruction-file changes run `python3 scripts/check-agents-md.py`;
    documentation-only changes run only checks inspecting the changed files (no Rust/JS/runtime tests).
  - `efforts/AGENTS.md` ("Capture", "Reassessment"): only the maintainer starts, changes direction, pauses, resumes, or
    finishes an effort; run `python3 -B scripts/todo-picker.py check` on changes to links or briefs (guarding single
    `Status:` and `# <title>`).
  - `plans/.agents/reviewing.md` ("Reviewing an effort"): `## Review of <plan-slug>` is reserved for plan approval
    before `queue approve`.
  - `scode-voice` skill for prose written to repository files.
- **Planner-proposed implementation choices:**
  - Leave `plans/.agents/reviewing.md` and `plans/.agents/executing.md` ("Picking") untouched so `efforts/` never enters
    the shared bookkeeping list (which `plans/.agents/landing.md` step 2 uses for bookkeeping-only rebase skips).
  - Use a dedicated findings section wording without introducing a rigid heading schema or new validator beyond
    `todo-picker.py check`.

### Concrete changes (single PR: `plan/research-plans-write-effort-brief/01-effort-brief-research-default`)

1. **`plans/.agents/planning.md` ("Planning: "plan to implement <TODO items>""):**
   - Update the linked-TODO paragraph (around line 97) so that for research or investigation plans linked to an effort,
     the goal file by default directs the executor to record its documented findings and open questions in a dedicated
     section of the linked `efforts/<slug>.md` in its PR and validate with `python3 -B scripts/todo-picker.py check`,
     while leaving `Status:`, existing direction/decisions, `## Review of <plan-slug>`, and any new TODOs to review, and
     still reporting what it learned and recommending how much to take on next (or stopping) in the delivery report.
     Keep the existing rule for ordinary code plans (leave the brief and any new TODOs to review).
2. **`plans/.agents/executing.md` ("Executing one plan", step 11):**
   - Update the `## Effort` check (around line 217) to confirm the completed TODO(s) are gone; leave the brief alone for
     ordinary code plans; for research or investigation plans (unless the goal directs leaving the brief to review),
     confirm the documented findings are recorded in a dedicated section of the linked brief without changing `Status:`,
     existing direction/decisions, adding `## Review of <plan-slug>`, or creating new TODOs, and confirm
     `python3 -B scripts/todo-picker.py check` passes; in both cases include the reassessment in the report and never
     take later steps on the strength of the brief or create TODOs for them.
3. **`efforts/AGENTS.md` ("Capture" or "Reassessment"):**
   - Add one concise pointer sentence citing `plans/.agents/planning.md`, "Planning: "plan to implement <TODO items>"",
     noting that research and investigation plans record their documented findings in a dedicated section of the brief
     in their PR by default while `Status:`, direction changes, `## Review of <plan-slug>`, and new TODOs remain with
     plan review.
4. **`TODO.md`:**
   - Remove the completed `## Immediate` entry in this PR. No changelog fragment is needed (`docs:` / `chore:`, no
     user-facing effect per `AGENTS.md`, "Changelog fragments").

## Scope reassessment

Before implementing any substantial departure from the outline (such as modifying `plans/AGENTS.md`,
`plans/.agents/landing.md`, `plans/.agents/reviewing.md`, `scripts/plans-landing/landing.py`, or
`scripts/todo-picker.py`), run a fresh-context review at your own model and effort with this exact charter:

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

Supply the verbatim request, settled decisions, outline, current diff, and proposed departure. Apply the same decision
boundary as Unattended fallback below.

## Stack, PR discipline, and validation

- Base the stack on `main@origin` (or this plan's own open `plan/research-plans-write-effort-brief/*` PR when resuming;
  never another plan's PRs), following `plans/.agents/executing.md`, "Executing one plan". Do not rebase mid-stack or
  before delivery; the landing monitor owns the serialized rebase.
- Use `jjstack` with bookmark `plan/research-plans-write-effort-brief/01-effort-brief-research-default`. Keep the PR as
  a draft; never mark ready or merge. Restructure the PR in place rather than stacking fixups on top.
- Follow `AGENTS.md` ("Conventional Commits", "Tests and validation"), `.agents/test-evidence.md`, and
  `.agents/validation.md` ("Finishing work"). Validate with `dprint check` on changed files,
  `python3 scripts/check-agents-md.py`, and `python3 -B scripts/todo-picker.py check` (do not run Rust, JS, or other
  runtime tests).
- Never edit queue-owned files under `plans/` (`plans/queue/`, `plans/reports/`, `plans/REPORTS.md`) or user-facing docs
  under `website/src/content/docs/`. Under the maintainer-approved one-off carve-out recorded in
  `## Decisions already made`, editing `plans/.agents/planning.md` and `plans/.agents/executing.md` is authorized in
  PR 1.

## Review gate

Before finishing the PR, delegate an independent review to a single fresh-context agent on **Opus 5.5 at high effort**
(natively if available, otherwise via `$scode-harness-shellout`; never substitute another model or effort). Provide the
checkout root, commit range or bookmark, the findings output path in your scratch directory, and this full charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address all valid findings before moving on.

## Decision logging and unattended fallback

Log consequential routine choices in `log.md` as `DECISION` with the alternatives considered.

This plan runs unattended (`plans/AGENTS.md`, "Unattended means no questions"). Never ask the maintainer anything in
conversation — not a direct question, not a harness question prompt, and not an optional follow-up offer. Resolve
routine wording forks within the agreed scope and log them as `DECISION`. Any decision only the maintainer can make — a
material scope change or an unlisted rule change that needs the maintainer (`.agents/spec-compliance-review.md`, "Rules
that need the maintainer") — is a block per `plans/.agents/executing.md`, step 10. Things the maintainer should know and
genuine follow-ups go into the delivery report.

## Done criterion

The goal is achieved when the `plan/research-plans-write-effort-brief/01-effort-brief-research-default` draft PR exists,
satisfies all acceptance criteria and the latest `## Decisions` entry (if any), and has passed its documentation-only
validation, Opus 5.5 high review gate, and step-11 spec-compliance review. Delivering the report is the executor's
closing step (`plans/.agents/executing.md`, step 11), not part of the goal.

## Spec compliance

Run the execution-time spec-compliance review per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11,
and follow `.agents/spec-compliance-review.md`, "Repeating a review", for any follow-up fixes (for a single-PR plan
editing no spec file, step 11 covers the whole PR). Any rule change not listed under `### Must change` below that meets
`.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block (step 10). Verified local text and
instruction corrections do not restart ordinary review, scope reassessment, or unaffected checks.

### Must honor

- All rules in `INTERNALS.md` and `CONTRACT/global.md` remain untouched (internal agent-workflow instructions only).
- `AGENTS.md`, "Reading these instructions" and "Tests and validation": keep heading citations valid
  (`python3 scripts/check-agents-md.py`), keep repeated rules consistent across detail files, and run only documentation
  checks (`dprint check`, `check-agents-md.py`, `todo-picker.py check`).
- `efforts/AGENTS.md` and `plans/.agents/reviewing.md` invariants: preserve single `Status:` line and `# <title>` in
  effort briefs (verified by `todo-picker.py check`), reserve `## Review of <plan-slug>` for plan approval
  (`scripts/plans-landing/landing.py:require_review_record`), and keep `Status:`, direction changes, and new TODOs with
  plan review.
- `plans/AGENTS.md`, "Editing rules" (queue-owned files): never touch `plans/queue/`, `plans/reports/`, or
  `plans/REPORTS.md` (with the maintainer-approved one-off carve-out in `## Decisions already made` authorizing
  `plans/.agents/planning.md` and `plans/.agents/executing.md`).

### Must change

- Module spec tree: None.
- Process-instruction exception (confirmed with the maintainer): one-off carve-out recorded in
  `## Decisions already made` authorizing PR 1 to edit `plans/.agents/planning.md` and `plans/.agents/executing.md`
  without modifying the global `plans/` fence.

### Planning checklist of concerns

- `R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`: All **No** (internal agent instruction Markdown
  only; no product code, wire protocol, database schema, CLI surface, or installer changes).
- Path-independent concerns: All **No**.

## Release note

No release note needed.
