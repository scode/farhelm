# Preserve Lone Trailing Carriage Return in layout_lines

Fix layout_lines to strip only \r\n or \n while preserving lone EOF \r for escaping, remove transcript.rs's prompt_lines
workaround, and move the obsolete v0.47 note out of R-BGGMT.

## Goal

Execute the recorded triage outcome `## trailing-layout-lines-strips-trailing-cr.md` (`fix code`) in
`TRIAGE_OUTCOMES.md` following `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": build one
reviewable commit, bookmark `plan/layout-lines-keep-lone-cr/01-layout-lines-lone-cr`, and draft PR on `scode/farhelm`.

`layout_lines` (`crates/farhelm-proto/src/direct_agent.rs`) strips a lone trailing `\r` at EOF, hiding trailing `\r` in
tool titles, ask-bar commands, replies, notices, and diff display. Fix `layout_lines` to strip only `\r\n` or `\n` per
`exact_lines` slice, delete the now-unused `raw_lines` helper so `diff_as_drawn` continues calling `layout_lines`
directly (note: this intentionally departs from `TRIAGE_OUTCOMES.md`'s stale `v0.47` compatibility sentence because
`v0.47.0` shipped on protocol 107 while `main` is on protocol 112 and `#5654` predates protocol 108, so under `R-JS9B1`
and `R-5V0X2` no protocol-112 desktop compares diffs by layout and adding a `v0.47` shim would violate `R-5V0X2` and
`R-Y8JWQ`), remove `prompt_lines`'s bare-CR workaround in `crates/gui/farhelm-gui/src/direct_agent/transcript.rs`
(otherwise trailing `\r` would be doubled to `\r\r`!), and move the obsolete `v0.47` history clause out of `R-BGGMT`
into `spec-lore/crates/farhelm-proto/HISTORY.md`.

### Acceptance criteria

- Fix `layout_lines` in `crates/farhelm-proto/src/direct_agent.rs` (using `exact_lines`, stripping `"\r\n"` then `"\n"`,
  then `expand_tabs`) so a lone trailing `\r` stays for escaping, delete now-unused `raw_lines`, let `diff_as_drawn`
  keep calling `layout_lines` directly (no `v0.47` shim, per `R-5V0X2` / `R-JS9B1` / `R-Y8JWQ`), and update the stale
  `v0.47` same-protocol comments at `crates/farhelm-proto/src/direct_agent.rs:1141, 1208` and
  `crates/farhelm-proto/src/direct_agent/tests.rs:1054`.
- Remove the bare-CR `prompt_lines` workaround in `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2064-2076`
  (calling `layout_lines` directly at lines 1561, 1583, 2080, and updating
  `recording_boundary_keeps_a_bare_carriage_return` at line 2739 so trailing `\r` is never doubled to `\r\r`).
- Trim the obsolete `v0.47` clause from `R-BGGMT` detail (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`, clearing
  the `spec-for check` history-word warning) and move the `v0.47` / `#5654` historical note to
  `spec-lore/crates/farhelm-proto/HISTORY.md`.
- Add unit tests in `crates/farhelm-proto/src/direct_agent/tests.rs` asserting `layout_lines("a\r") == ["a\r"]`,
  `layout_lines("a\r\n") == ["a"]`, `layout_lines("a\n\r") == ["a", "\r"]`, and
  `diff_as_drawn(Some("KEY=val"), "KEY=val\r")` keeping both sides unchanged, plus a transcript/escaping check in
  `crates/gui/farhelm-gui/src/direct_agent/transcript.rs`.
- Remove `review_feedback_queue/trailing-layout-lines-strips-trailing-cr.md` and its entry in
  `review_feedback_queue/INDEX.md` in the same PR.
- Move the `## trailing-layout-lines-strips-trailing-cr.md` entry from `TRIAGE_OUTCOMES.md` to the end of
  `TRIAGE_OUTCOMES_ARCHIVE.md` with its final `Execution:` field recording the commit/bookmark and PR URL in the same PR
  (`review_feedback_queue/AGENTS.md`, "Lifecycle").
- Leave a changelog fragment under `releasing/changelog.d/` when required by `AGENTS.md`, "Changelog fragments"
  (describing what the PR built, and noting any departure from `## Release note` in its context paragraphs per
  `plans/.agents/executing.md`, "Executing one plan", step 8).
- Never edit `plans/`, user-facing docs under `website/src/content/docs/` (except `custom-agent-contract.md` when
  applicable, which is not touched here), or `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit
  docs pages").

- **Size gate (`TRIAGE_OUTCOMES.md`):** If the diff (code, tests, and docs, excluding `TRIAGE_OUTCOMES.md`,
  `TRIAGE_OUTCOMES_ARCHIVE.md`, queue removal, and changelog fragment) exceeds about 100 lines, block per
  `plans/.agents/executing.md`, "Executing one plan", step 10.

## Decisions already made

### Maintainer request and recorded decisions

- Triage outcome `trailing-layout-lines-strips-trailing-cr.md` (`fix code`, clearly-settled rule, ~100-line size gate).
- **Planning-page batch decisions (2026-12-22):** Schedule as its own single-outcome plan in `[pending]` state; run in
  no-workhorse mode; require a single fresh-context **opus high** per-PR review gate with the general charter below.

### Binding repository constraints

- `CONTRACT/security.md` (`R-07RYQ`), `CONTRACT/direct-agents.md` (`R-TVR0D`, `R-Z6HX9`, `R-MQKCY`),
  `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (`R-67S0N`),
  `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (`R-NFHM0`),
  `crates/gui/farhelm-gui/src/components/CONTRACT.md` (`R-BHA03`): lone `\r` stays visible for escaping without ever
  fabricating duplicate `\r\r`.
- `CONTRACT/durability-and-upgrades.md` (`R-5V0X2`, `R-JS9B1`), `INTERNALS.md` (`R-Y8JWQ`), and
  `crates/farhelm-proto/CONTRACT.md` (`R-BHMV9`, `R-62WE3`, `R-GHG95`): never add shims for older protocol versions
  (`v0.47.0` is protocol 107 vs `main` protocol 112); no protocol bump is needed because every protocol-112 desktop
  compares diffs byte-exact (`diff_lines`).
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation", and "Code rules".
- Follow `plans/AGENTS.md`, `plans/.agents/executing.md`, and `plans/.agents/outside-files.md`.

### Planner-proposed implementation choices

- Reuse existing `exact_lines` in `crates/farhelm-proto/src/direct_agent.rs` for `layout_lines`, delete now-unused
  `raw_lines`, and let `diff_as_drawn` continue calling `layout_lines` directly.

## Implementation outline

Update `layout_lines` and delete `raw_lines` in `crates/farhelm-proto/src/direct_agent.rs`, remove `prompt_lines` in
`crates/gui/farhelm-gui/src/direct_agent/transcript.rs`, move the obsolete `v0.47` clause from `R-BGGMT` into
`spec-lore/crates/farhelm-proto/HISTORY.md`, and add proto + transcript unit tests.

### Planned paths

- `crates/farhelm-proto/src/direct_agent.rs`
- `crates/farhelm-proto/src/direct_agent/tests.rs`
- `crates/farhelm-proto/src/direct_agent/CONTRACT.md`
- `spec-lore/crates/farhelm-proto/HISTORY.md`
- `crates/gui/farhelm-gui/src/direct_agent/transcript.rs`

### Planned PR

1. **`plan/layout-lines-keep-lone-cr/01-layout-lines-lone-cr`** — implements
   `## trailing-layout-lines-strips-trailing-cr.md` (`fix code`), including any listed spec/manifest/history updates,
   regression tests, queue removal, `TRIAGE_OUTCOMES.md` graduation to `TRIAGE_OUTCOMES_ARCHIVE.md`, and changelog
   fragment (if required).

### Validation

- Run targeted tests in `farhelm-proto` (`direct_agent::tests`) and `farhelm-gui` (`direct_agent::transcript`) via
  `python3 scripts/record-test-run.py`.
- Run `python -B scripts/check-test-sleeps.py` and `python3 -B scripts/spec-for check`.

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
`cargo xtask records path plan/layout-lines-keep-lone-cr` (`plans/.agents/outside-files.md`, "Files outside the
repository") and invoke the `agent-resumeable` skill on `log.md` in that directory. If `log.md` already exists or open
`plan/layout-lines-keep-lone-cr/*` PRs exist on GitHub, read the entire log and open PRs and run step 7 of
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
`farhelm-plan-layout-lines-keep-lone-cr-watchdog.json` in the parent directory of the executing checkout (derived per
`scode-build-goal`, "Placing the files" — never inside the `plan/layout-lines-keep-lone-cr` record directory). Watch the
executing checkout root, the home directory, `/tmp`, the parent directory holding the status file, the executing
session's scratch directory, and any worktree or build directory created on another filesystem, at a 60-second interval
with default alert thresholds. Verify delivery on throwaway scratch files first; use Claude Code's Monitor pair, Codex's
`skillette-codex-wake-on-exit` pair, or the documented fallback when neither is available; run `watchdog check` before
launches and at boundaries; act on `ALERT`/`WORSE`/`STALE`/`ERROR` as `scode-build-goal` requires; and stop owned
monitors when closing the plan.

### PR discipline

Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan" (steps 6, 8, 9, and 11). Base the PR
on `main@origin` (or on the plan's own open PR when resuming; never another plan's PRs; do not rebase onto `main@origin`
mid-run or before delivery). Use bookmark `plan/layout-lines-keep-lone-cr/01-layout-lines-lone-cr`. Keep the PR a draft
— never mark it ready and never merge. Restructure/amend the PR in place rather than stacking fixup commits on top.
Before every push of a bookmark, confirm `queue status` still shows your claim id and push
`plan/layout-lines-keep-lone-cr` and `executor` records first (`plans/.agents/outside-files.md`, "When records are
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

Record consequential implementation choices in `plan/layout-lines-keep-lone-cr`'s `log.md` with a scannable `DECISION`
label and the alternatives considered.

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

The goal is achieved when draft PR `plan/layout-lines-keep-lone-cr/01-layout-lines-lone-cr` exists on GitHub, satisfies
all acceptance criteria and the latest `## Decisions` entry (if any), passes its **opus high** review gate, passes its
combined step-8/step-11 spec-compliance review (and step-11 user-facing text review if user-visible text changed), and
passes targeted validation. Delivering the report is the executor's closing step (`plans/.agents/executing.md`, step
11), not part of the goal.

## Spec compliance

**Planned routing command:**

```sh
python3 -B scripts/spec-for crates/farhelm-proto/src/direct_agent.rs crates/farhelm-proto/src/direct_agent/CONTRACT.md crates/gui/farhelm-gui/src/direct_agent/transcript.rs
```

### Must honor

- `R-07RYQ` (`CONTRACT/security.md`), `R-TVR0D`, `R-Z6HX9`, `R-N40W8`, `R-MQKCY` (`CONTRACT/direct-agents.md`),
  `R-67S0N`, `R-F20D9` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`), `R-NFHM0`, `R-NZ6AQ`
  (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`), `R-BHA03`
  (`crates/gui/farhelm-gui/src/components/CONTRACT.md`), `R-77XBE`, `R-BGGMT`
  (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`), `R-2G0T3`
  (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`): Lone `\r` is preserved and escaped once (never doubled in
  prompt rows), and reduced permission-request diffs drop only byte-identical surrounding lines so ask-bar and
  whole-diff drawings match.
- `R-5V0X2`, `R-JS9B1` (`CONTRACT/durability-and-upgrades.md`), `R-Y8JWQ` (`INTERNALS.md`), `R-AF6SM`, `R-BHMV9`,
  `R-62WE3`, `R-GHG95` (`crates/farhelm-proto/CONTRACT.md`): Never add a protocol-107 (`v0.47`) compatibility shim; no
  protocol bump is needed because every protocol-112 desktop compares diffs byte-exact (`diff_lines`).

### Must change

**`R-BGGMT`** (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`, detail only) — _stale-history cleanup clearing the
`spec-for check` history-word warning (no change in guarantee)_:

- **Current detail:**
  ``and as laid out (`layout_lines`), drawing such a change as none, as desktops before that comparison did (v0.47 among them), which a supervisor at the same protocol version can still serve.``
- **Proposed detail:** ``and as laid out (`layout_lines`), drawing such a change as none.``
- **History (`spec-lore/crates/farhelm-proto/HISTORY.md`):** Record under `R-BGGMT` that layout-based diff comparison
  was kept in `#5654` while `v0.47.0` still shared protocol 107 with `main`; after protocol bumps moved past 107, the
  historical `v0.47` note moved here and `diff_as_drawn` continues using current `layout_lines` without a separate
  `v0.47` lone-CR shim (`R-5V0X2`, `R-JS9B1`).

### Concern answers

- Root triggers: `R-3BX7G` **Yes** (touches `farhelm-proto/src/direct_agent.rs`; opened `farhelm-proto/CONTRACT.md`,
  `farhelm-proto/src/direct_agent/CONTRACT.md`, `gui/direct_agent/{CONTRACT,INTERNALS}.md`, `helm/sessions/CONTRACT.md`,
  `CONTRACT/durability-and-upgrades.md`; no protocol bump needed because every protocol-112 desktop compares diffs
  byte-exact via `diff_lines`, `R-5V0X2`/`R-JS9B1`/`R-BHMV9`); `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`
  **No**.
- Path-independent checklist: wire/component compatibility **Yes** (verified no protocol-112 desktop relies on `v0.47`
  layout comparison; `diff_as_drawn` continues using `layout_lines` directly); all others **No**.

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
