# Fix Agent Folder-Trust Scope Disclosure in Settings and Spec

Rewrite TRUST_LAUNCHES in Settings to accurately state folder-trust launch and host scope, pin those disclosure
requirements in CONTRACT/launch-agent-options.md, and map settings.md in website/CONTRACT.md.

## Goal

Execute the recorded triage outcome `## trailing-agent-trust-scope-disclosure-inaccurate.md` (`fix spec+code`) in
`TRIAGE_OUTCOMES.md` following `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": build one
reviewable commit, bookmark `plan/agent-trust-scope-disclosure/01-agent-trust-disclosure`, and draft PR on
`scode/farhelm`.

`TRUST_LAUNCHES` in `crates/gui/farhelm-gui/src/settings/agent_trust.rs` currently misstates `Restart with` /
`Replace with` as keeping original trust, misstates persistent Add-host sandboxes as trusting automatically, omits the
Command-launch exclusion, and softened the warning about auto-approved agents choosing arbitrary folders. Rewrite
`TRUST_LAUNCHES` in concise plain language covering all four disclosure points, add a new rule pinning those disclosure
points in `CONTRACT/launch-agent-options.md` (with `HISTORY.md` entry), map `launch-agent-options` on `settings.md` in
`website/CONTRACT.md`, add a unit test, and run the step-11 user-facing text review.

### Acceptance criteria

- Rewrite `TRUST_LAUNCHES` in `crates/gui/farhelm-gui/src/settings/agent_trust.rs` in concise plain language covering:
  (1) agent launches composed by Farhelm (not Command launches) on local, SSH, and persistent Add-host sandboxes; (2)
  New, Clone, Restart with, Replace with, Replace as guarded instead, and agent-requested launches, warning that
  auto-approved agents can choose any folder; (3) a session's own sandbox or container trusts its folder automatically
  (distinct from persistent Add-host sandboxes); and (4) plain Restart and reused-command Replace keep their saved trust
  choice (distinct from Restart with / Replace with).
- Add the new rule (mint a fresh `R-XXXXX` ID at execution time) under `**Workspace trust**` immediately after `R-JRBR8`
  in `CONTRACT/launch-agent-options.md`, plus a dated `R-SMCM7` entry in `spec-lore/HISTORY.md`.
- Add `"launch-agent-options"` to `website/src/content/docs/docs/using/settings.md`'s `parts` list in
  `website/CONTRACT.md` (do NOT edit `website/src/content/docs/docs/using/settings.md` itself).
- Add a unit test in `crates/gui/farhelm-gui/src/settings/tests.rs` asserting that every `TrustAgent`
  (`TrustAgent::ALL`) exposes all four required disclosure points, and wire it into the new rule's `enforced_by`.
- Run the step-11 user-facing text review per `.agents/user-facing-text-review.md` (`gemini-4-neon`, `high`).
- Remove `review_feedback_queue/trailing-agent-trust-scope-disclosure-inaccurate.md` and its entry in
  `review_feedback_queue/INDEX.md` in the same PR.
- Move the `## trailing-agent-trust-scope-disclosure-inaccurate.md` entry from `TRIAGE_OUTCOMES.md` to the end of
  `TRIAGE_OUTCOMES_ARCHIVE.md` with its final `Execution:` field recording the commit/bookmark and PR URL in the same PR
  (`review_feedback_queue/AGENTS.md`, "Lifecycle").
- Leave a changelog fragment under `releasing/changelog.d/` when required by `AGENTS.md`, "Changelog fragments"
  (describing what the PR built, and noting any departure from `## Release note` in its context paragraphs per
  `plans/.agents/executing.md`, "Executing one plan", step 8).
- Never edit `plans/`, user-facing docs under `website/src/content/docs/` (except `custom-agent-contract.md` when
  applicable, which is not touched here), or `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit
  docs pages").

## Decisions already made

### Maintainer request and recorded decisions

- Triage outcome `trailing-agent-trust-scope-disclosure-inaccurate.md` (Q14, `fix spec+code`): rewrite `TRUST_LAUNCHES`
  in accurate plain language and pin the four disclosure points in `CONTRACT/launch-agent-options.md`.
- **Planning-page batch decisions (2026-12-22):** Schedule as its own single-outcome plan in `[pending]` state; run in
  no-workhorse mode; require a single fresh-context **opus high** per-PR review gate with the general charter below.

### Binding repository constraints

- `CONTRACT/launch-agent-options.md` (`R-ZTZX0`, `R-WCNA4`, `R-DAWVX`, `R-JRBR8`, `R-6CA7Y`, `R-7X2TV`),
  `CONTRACT/harness-{claude,codex,antigravity,pi}.md`: keep runtime trust policy and per-agent mechanism/risk/caution
  copy unchanged.
- `website/AGENTS.md`: never edit `website/src/content/docs/` in regular code/spec plans (only update
  `website/CONTRACT.md` `[[docs]]` mappings; optional factual note in `website/docs-notes.d/` if helpful).
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation", and "Code rules".
- Follow `plans/AGENTS.md`, `plans/.agents/executing.md`, and `plans/.agents/outside-files.md`.

### Planner-proposed implementation choices

- Keep changes confined to `TRUST_LAUNCHES` in `agent_trust.rs`'s exhaustive `TrustAgent` enum; optionally check whether
  Claude's `switch_description()` should also include `TRUST_LAUNCHES` for uniform screen-reader coverage
  (non-blocking).

## Implementation outline

Rewrite `TRUST_LAUNCHES` in `crates/gui/farhelm-gui/src/settings/agent_trust.rs`, add the new folder-trust disclosure
rule to `CONTRACT/launch-agent-options.md` (minting an unused `R-XXXXX` ID) and `spec-lore/HISTORY.md`, add
`"launch-agent-options"` to `settings.md`'s `parts` in `website/CONTRACT.md`, and add a unit test in
`crates/gui/farhelm-gui/src/settings/tests.rs`.

### Planned paths

- `crates/gui/farhelm-gui/src/settings/agent_trust.rs`
- `crates/gui/farhelm-gui/src/settings/tests.rs`
- `CONTRACT/launch-agent-options.md`
- `website/CONTRACT.md`
- `spec-lore/HISTORY.md`

### Planned PR

1. **`plan/agent-trust-scope-disclosure/01-agent-trust-disclosure`** — implements
   `## trailing-agent-trust-scope-disclosure-inaccurate.md` (`fix spec+code`), including any listed
   spec/manifest/history updates, regression tests, queue removal, `TRIAGE_OUTCOMES.md` graduation to
   `TRIAGE_OUTCOMES_ARCHIVE.md`, and changelog fragment (if required).

### Validation

- Run targeted Settings tests in `crates/gui/farhelm-gui` via `python3 scripts/record-test-run.py`.
- Run `python -B scripts/check-test-sleeps.py` and `python3 -B scripts/spec-for check`.
- **User-facing text review:** Because this PR adds or changes user-visible in-app wording, run the single holistic
  user-facing text review at step 11 per `.agents/user-facing-text-review.md` (hard-coded to `gemini-4-neon` at `high`
  effort via Antigravity; never substitute another model).

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, adding a new parser, persistence layer,
recovery protocol, compatibility layer, duplicated mechanism, or unplanned generalization), run a fresh-context review
at the executing session's own model and effort with this exact charter:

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

Supply the original triage outcome, settled decisions, this outline, the current diff, and the proposed departure (what
changed, why it is necessary, and what simpler alternative was ruled out). Resolve routine forks within agreed scope
after reassessment and log them as `DECISION`; block under Unattended fallback if the departure expands scope, weakens a
guarantee, or omits required behavior. Also reassess necessity before launching a repeated corrective review of the same
component. If delegating a bounded unit to a same-model sub-agent and it discovers an unplanned mechanism, it must stop
that part and report back honestly rather than inventing unapproved machinery.

## Execution protocol

### Checkout check

This goal runs inside a checkout of `scode/farhelm` (the checkout the executing session runs in). Confirm first that the
nearest Git worktree or jj workspace containing the working directory has a remote pointing at `scode/farhelm`
(comparing host, owner, and name; never fall back to an enclosing checkout). If it does not, stop immediately before the
resume protocol, write nothing (not even a log), and report the mismatch. Every repository file path in this goal is
relative to that checkout's root.

### Resume protocol

Immediately after the checkout check, resolve the plan's working log directory with
`cargo xtask records path plan/agent-trust-scope-disclosure` (`plans/.agents/outside-files.md`, "Files outside the
repository") and invoke the `agent-resumeable` skill on `log.md` in that directory. If `log.md` already exists or open
`plan/agent-trust-scope-disclosure/*` PRs exist on GitHub, read the entire log and open PRs and run step 7 of
`plans/.agents/executing.md`, "Executing one plan" (including its mandatory resume-check sub-agent) before changing
anything; otherwise start fresh.

### Execution mode

Run in **no-workhorse mode**:

- Never send any unit of the executing agent's own decomposition to a weaker model or lower effort than the executing
  session's own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when the run starts, this goal file is the maintainer's explicit instruction to stop it.
- Same-model sub-agents at the executing session's own model and effort are allowed at the executor's judgment (using
  separate worktrees or jj workspaces if concurrent writers would otherwise conflict); the executing session owns the
  `jjstack` stack and PR.
- The sub-agents required by `plans/AGENTS.md`, "Sub-agents this file requires" — the resume check, the spec-compliance
  review (at the executing session's model), cold reads of Blocked questions and reports, and (when user-visible in-app
  text changes) the step-11 holistic user-facing text review (`gemini-4-neon` at `high` effort via Antigravity) — are
  mandatory and exempt from any delegation restriction, and are never routed through galaxy-brain.

### Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` skill's Deno resource watchdog
(`scripts/watchdog` next to the `scode-build-goal` skill, resolved with `realpath` at run time). Put its status file at
`farhelm-plan-agent-trust-scope-disclosure-watchdog.json` in the parent directory of the executing checkout (derived per
`scode-build-goal`, "Placing the files" — never inside the `plan/agent-trust-scope-disclosure` record directory). Watch
the executing checkout root, the home directory, `/tmp`, the parent directory holding the status file, the executing
session's scratch directory, and any worktree or build directory created on another filesystem, at a 60-second interval
with default alert thresholds. Verify delivery on throwaway scratch files first; use Claude Code's Monitor pair, Codex's
`skillette-codex-wake-on-exit` pair, or the documented fallback when neither is available; run `watchdog check` before
launches and at boundaries; act on `ALERT`/`WORSE`/`STALE`/`ERROR` as `scode-build-goal` requires; and stop owned
monitors when closing the plan.

### PR discipline

Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan" (steps 6, 8, 9, and 11). Base the PR
on `main@origin` (or on the plan's own open PR when resuming; never another plan's PRs; do not rebase onto `main@origin`
mid-run or before delivery). Use bookmark `plan/agent-trust-scope-disclosure/01-agent-trust-disclosure`. Keep the PR a
draft — never mark it ready and never merge. Restructure/amend the PR in place rather than stacking fixup commits on
top. Before every push of a bookmark, confirm `queue status` still shows your claim id and push
`plan/agent-trust-scope-disclosure` and `executor` records first (`plans/.agents/outside-files.md`, "When records are
pushed").

### Review gate

Before finishing the PR (and before launching the step-8/step-11 spec-compliance review so code-review fixes do not
invalidate it), delegate a fresh-context review of the PR to a single agent on **opus high** (launched natively when
available or via `$scode-harness-shellout`, never hardcoding a shell command here) using this exact charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file in the executor's
> scratch directory, most severe first, with the file, the quoted code, what is wrong, and the smallest fix; edit
> nothing and touch no VCS state.

Supply the full charter, the executing checkout root, the commit range or bookmark, and the scratch file path for
findings (plus the full text of `.agents/test-authoring.md` verbatim whenever the PR changes tests or fixtures, per
`AGENTS.md`, "Tests and validation"); address every valid finding before proceeding.

### Decision logging

Record consequential implementation choices in `plan/agent-trust-scope-disclosure`'s `log.md` with a scannable
`DECISION` label and the alternatives considered.

### Unattended fallback

This plan runs unattended (`plans/AGENTS.md`, "Unattended means no questions"): never ask the maintainer anything in
conversation — no question tool, no approval prompt, no optional follow-up offer, and no turn waiting for a reply.
Resolve routine implementation forks within agreed scope and log them as `DECISION`. If a decision only the maintainer
can make arises — a material scope expansion, weakened guarantee, omitted required behavior, exceeded size gate, or
unapproved maintainer-gated rule change (`.agents/spec-compliance-review.md`, "Rules that need the maintainer") — push
consistent work, write the Blocked question per `plans/.agents/maintainer-writing.md`, have a fresh-context sub-agent
cold-read it, push records, run `queue block`, and close (`plans/.agents/executing.md`, step 10). Put things the
maintainer should know and non-blocking follow-ups into the delivery report as statements.

### Done criterion

The goal is achieved when draft PR `plan/agent-trust-scope-disclosure/01-agent-trust-disclosure` exists on GitHub,
satisfies all acceptance criteria and the latest `## Decisions` entry (if any), passes its **opus high** review gate,
passes its combined step-8/step-11 spec-compliance review (and step-11 user-facing text review if user-visible text
changed), and passes targeted validation. Delivering the report is the executor's closing step
(`plans/.agents/executing.md`, step 11), not part of the goal.

## Spec compliance

**Planned routing command:**

```sh
python3 -B scripts/spec-for crates/gui/farhelm-gui/src/settings/agent_trust.rs CONTRACT/launch-agent-options.md website/CONTRACT.md
```

### Must honor

- `R-ZTZX0`, `R-WCNA4`, `R-DAWVX`, `R-JRBR8`, `R-6CA7Y`, `R-7X2TV` (`CONTRACT/launch-agent-options.md`), `R-83Q6H`,
  `R-CF5ZA`, `R-RBSN0` (`CONTRACT/harness-claude.md`), `R-83YSA`, `R-C8CGS` (`CONTRACT/harness-codex.md`), `R-RWNV7`,
  `R-NGR72` (`CONTRACT/harness-antigravity.md`), `R-0KRD4` (`CONTRACT/harness-pi.md`): Disclosure matches runtime
  workspace-trust rules accurately.
- `R-48XTJ` (`INTERNALS.md`): Per-agent trust wording remains exhaustive inside `TrustAgent`.
- `R-R6TZG` (`CONTRACT/keyboard-focus.md`): Visible help lines remain exposed to assistive technology via `card::help`.

### Must change

**New rule (mint fresh ID at execution)** (`CONTRACT/launch-agent-options.md`, under `**Workspace trust**` after
`R-JRBR8`) — _follows directly from maintainer Q14 decision_:

- **Current text:** No current rule.
- **Proposed summary:**
  `- <new-ID>: Each agent's Settings folder-trust help states that the switch applies to agent launches (not Command launches) on local, SSH and persistent Add-host sandboxes—covering New, Clone, Restart with, Replace with, Replace as guarded instead and agent-requested launches, with a warning that auto-approved agents can choose any folder—while a session's own sandbox or container trusts its folder automatically and plain Restart or reused-command Replace keeps its saved trust choice.`
- **Proposed detail:** `### <new-ID>: Settings folder-trust scope disclosure` with the four bullet points covering agent
  vs Command launches, launch types + auto-approved folder warning, session's own sandbox/container vs persistent
  Add-host sandbox, and plain Restart / reused-command Replace vs Restart with / Replace with (plus `enforced_by` test
  reference and `spec-lore/HISTORY.md` `R-SMCM7` entry).

**Manifest mapping (`website/CONTRACT.md`)** — _metadata routing fix_:

- Add `"launch-agent-options"` to `parts` on `website/src/content/docs/docs/using/settings.md`.

### Concern answers

- Root triggers (`R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`): all **No**.
- Path-independent checklist: trust/destructive action **Yes** (clarifies workspace-trust scope disclosures without
  changing runtime trust policy; opened `CONTRACT/launch-agent-options.md`, `CONTRACT/agent-cli-approvals.md`,
  `CONTRACT/harness-*.md`); all others **No**.

### Execution-time review

Run the spec-compliance review per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11 (because this is a
one-PR plan, a single fresh-context spec-compliance review commissioned for both step 8 and step 11 scopes — exact base,
final candidate, full plan reconciliation, current `## Decisions`, and complete coverage — satisfies both steps) and
follow `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed under `### Must change`
above that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a block (step 10).
Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime
checks.

## Release note

No release note needed.
