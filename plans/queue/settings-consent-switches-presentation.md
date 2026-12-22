# Guard Settings Consent Switches Against Unpresented Toggles

Add ActionFrame presentation guards across Tensorlake, Choices, Checkouts, and Terminal Settings switches via
Configured::consent_switch and a settings-local helper.

## Goal

Execute the recorded triage outcome `## trailing-settings-consent-switches-unpresented.md` (`fix code`) in
`TRIAGE_OUTCOMES.md` following `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": build one
reviewable commit, bookmark `plan/settings-consent-switches-presentation/01-settings-consent-switches`, and draft PR on
`scode/farhelm`.

Four Settings switch paths (`settings/tensorlake.rs`, `settings/choices.rs` wired by `settings.rs`,
`settings/checkouts.rs`, and `settings/terminal.rs`) wire `Checkbox::on_toggle` directly without an `ActionFrame` /
`prompt::when_shown` presentation snapshot, letting Space before presentation invert an in-flight or concurrently
updated switch. Reuse `Configured::consent_switch` directly in `checkouts.rs`, extract one settings-local helper
(`configured::presented_switch`) for `tensorlake.rs`, `choices.rs` (guarding all 18 `Choice` switches uniformly inside
`choices::group` per the maintainer's planning choice), and `terminal.rs`, and pin `R-G9KB0` in
`settings/tensorlake/CONTRACT.md`.

### Acceptance criteria

- In `crates/gui/farhelm-gui/src/settings/checkouts.rs`, reuse `spare.consent_switch(...)` directly.
- In `crates/gui/farhelm-gui/src/settings/configured.rs`, extract a settings-local free function (e.g.
  `presented_switch`) encapsulating the keyed `ActionFrame` + `frame.capture(!checked, available, window)` pattern, have
  `Configured::consent_switch` delegate to it (keeping `.value_unknown(!available)` at `Configured::consent_switch`),
  and use it in `settings/tensorlake.rs` (keeping `.disabled(stored.is_none())`), `settings/choices.rs` (uniformly
  guarding all 18 `Choice` switches in `choices::group`), and `settings/terminal.rs`.
- Do NOT move `ActionFrame` into `components::Checkbox`.
- Add `"R-G9KB0"` to `implements_rules` in `crates/gui/farhelm-gui/src/settings/tensorlake/CONTRACT.md` so single-module
  routing catches its presentation-guard obligation.
- Add deterministic GPUI regression tests across all four Settings switch paths verifying Space before presentation does
  not invert an in-flight or concurrently updated switch state.
- Remove `review_feedback_queue/trailing-settings-consent-switches-unpresented.md` and its entry in
  `review_feedback_queue/INDEX.md` in the same PR.
- Move the `## trailing-settings-consent-switches-unpresented.md` entry from `TRIAGE_OUTCOMES.md` to the end of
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

- Triage outcome `trailing-settings-consent-switches-unpresented.md` (Q1, `fix code`).
- Planning-page decision (2026-12-22): Maintainer chose to guard all 18 `Choice` switches uniformly inside
  `choices::group` rather than maintaining a separate 4-switch allowlist.
- **Planning-page batch decisions (2026-12-22):** Schedule as its own single-outcome plan in `[pending]` state; run in
  no-workhorse mode; require a single fresh-context **opus high** per-PR review gate with the general charter below.

### Binding repository constraints

- `CONTRACT/helm-connection.md` (`R-G9KB0`) and `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` (`R-DT3YT`, `R-TS3VJ`):
  toggles act only on presented snapshots.
- `CONTRACT/tensorlake-hosts.md` (`R-TCJM8`), `CONTRACT/open-url-and-tunnels.md` (`R-Z0J91`, `R-6D9A7`),
  `CONTRACT/hosts-provisioning.md` (`R-Y3802`, `R-CST9V`), `CONTRACT/checkouts.md` (`R-QRFJF`, `R-A4C2C`),
  `CONTRACT/settings-and-preferences.md` (`R-QSAZ4`, `R-NR1D5`): preserve stored-only/disabled states, asymmetric tunnel
  warning, immediate saves, refusal reversion, and close-waiting.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation", and "Code rules".
- Follow `plans/AGENTS.md`, `plans/.agents/executing.md`, and `plans/.agents/outside-files.md`.

### Planner-proposed implementation choices

- Keep `presented_switch` local to `settings/configured.rs` so ordinary local form checkboxes (`custom_agents.rs`,
  `transfer.rs`, `ntfy.rs`) keep their simple synchronous `Checkbox` behavior.
- Keep `.value_unknown(!available)` on `Configured::consent_switch` and `.disabled(stored.is_none())` on `tensorlake.rs`
  at their call sites so those distinct visual/accessibility states are not blurred.

## Implementation outline

Factor `configured::presented_switch` out of `Configured::consent_switch` (`settings/configured.rs`), update
`settings/configured.rs`'s module doc to cite `R-G9KB0`, `R-DT3YT`, `R-TS3VJ`, call `spare.consent_switch` in
`settings/checkouts.rs`, and wire `presented_switch` into `settings/tensorlake.rs`, `settings/choices.rs` (all 18
`Choice` switches in `choices::group`), and `settings/terminal.rs`. Add `"R-G9KB0"` to `settings/tensorlake/CONTRACT.md`
`implements_rules` and add GPUI tests.

### Planned paths

- `crates/gui/farhelm-gui/src/settings/configured.rs`
- `crates/gui/farhelm-gui/src/settings/checkouts.rs`
- `crates/gui/farhelm-gui/src/settings/tensorlake.rs`
- `crates/gui/farhelm-gui/src/settings/choices.rs`
- `crates/gui/farhelm-gui/src/settings/terminal.rs`
- `crates/gui/farhelm-gui/src/settings.rs`
- `crates/gui/farhelm-gui/src/settings/tensorlake/CONTRACT.md`
- `crates/gui/farhelm-gui/src/settings/tests.rs`

### Planned PR

1. **`plan/settings-consent-switches-presentation/01-settings-consent-switches`** — implements
   `## trailing-settings-consent-switches-unpresented.md` (`fix code`), including any listed spec/manifest/history
   updates, regression tests, queue removal, `TRIAGE_OUTCOMES.md` graduation to `TRIAGE_OUTCOMES_ARCHIVE.md`, and
   changelog fragment (if required).

### Validation

- Run targeted GPUI Settings tests (verifying both the 4 new pre-presentation tests and that no existing `Choice`-switch
  test breaks under uniform guarding) via `python3 scripts/record-test-run.py`.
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
`cargo xtask records path plan/settings-consent-switches-presentation` (`plans/.agents/outside-files.md`, "Files outside
the repository") and invoke the `agent-resumeable` skill on `log.md` in that directory. If `log.md` already exists or
open `plan/settings-consent-switches-presentation/*` PRs exist on GitHub, read the entire log and open PRs and run step
7 of `plans/.agents/executing.md`, "Executing one plan" (including its mandatory resume-check sub-agent) before changing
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
`farhelm-plan-settings-consent-switches-presentation-watchdog.json` in the parent directory of the executing checkout
(derived per `scode-build-goal`, "Placing the files" — never inside the `plan/settings-consent-switches-presentation`
record directory). Watch the executing checkout root, the home directory, `/tmp`, the parent directory holding the
status file, the executing session's scratch directory, and any worktree or build directory created on another
filesystem, at a 60-second interval with default alert thresholds. Verify delivery on throwaway scratch files first; use
Claude Code's Monitor pair, Codex's `skillette-codex-wake-on-exit` pair, or the documented fallback when neither is
available; run `watchdog check` before launches and at boundaries; act on `ALERT`/`WORSE`/`STALE`/`ERROR` as
`scode-build-goal` requires; and stop owned monitors when closing the plan.

### PR discipline

Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan" (steps 6, 8, 9, and 11). Base the PR
on `main@origin` (or on the plan's own open PR when resuming; never another plan's PRs; do not rebase onto `main@origin`
mid-run or before delivery). Use bookmark `plan/settings-consent-switches-presentation/01-settings-consent-switches`.
Keep the PR a draft — never mark it ready and never merge. Restructure/amend the PR in place rather than stacking fixup
commits on top. Before every push of a bookmark, confirm `queue status` still shows your claim id and push
`plan/settings-consent-switches-presentation` and `executor` records first (`plans/.agents/outside-files.md`, "When
records are pushed").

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

Record consequential implementation choices in `plan/settings-consent-switches-presentation`'s `log.md` with a scannable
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

The goal is achieved when draft PR `plan/settings-consent-switches-presentation/01-settings-consent-switches` exists on
GitHub, satisfies all acceptance criteria and the latest `## Decisions` entry (if any), passes its **opus high** review
gate, passes its combined step-8/step-11 spec-compliance review (and step-11 user-facing text review if user-visible
text changed), and passes targeted validation. Delivering the report is the executor's closing step
(`plans/.agents/executing.md`, step 11), not part of the goal.

## Spec compliance

**Planned routing command:**

```sh
python3 -B scripts/spec-for crates/gui/farhelm-gui/src/settings/configured.rs crates/gui/farhelm-gui/src/settings/tensorlake.rs crates/gui/farhelm-gui/src/settings/choices.rs crates/gui/farhelm-gui/src/settings/checkouts.rs crates/gui/farhelm-gui/src/settings/terminal.rs crates/gui/farhelm-gui/src/settings.rs crates/gui/farhelm-gui/src/settings/tensorlake/CONTRACT.md
```

### Must honor

- `R-G9KB0` (`CONTRACT/helm-connection.md`) & `R-DT3YT`, `R-TS3VJ` (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`):
  Switches act only on presented snapshots via `ActionFrame` / `prompt::when_shown`.
- `R-TCJM8` (`CONTRACT/tensorlake-hosts.md`), `R-Z0J91`, `R-6D9A7` (`CONTRACT/open-url-and-tunnels.md`), `R-Y3802`,
  `R-CST9V` (`CONTRACT/hosts-provisioning.md`), `R-QRFJF`, `R-A4C2C` (`CONTRACT/checkouts.md`): Existing switch
  semantics, disabled states, and asymmetric tunnel consent stay intact.
- `R-QSAZ4`, `R-A39SS`, `R-ZAXXN`, `R-GP73S`, `R-2743Q`, `R-NR1D5` (`CONTRACT/settings-and-preferences.md`) & `R-4EZSC`,
  `R-5QYXT`, `R-1VRAE` (`settings/INTERNALS.md`): Live updates, refusal reversion, and close-waiting stay intact.
- `R-R6TZG` (`CONTRACT/keyboard-focus.md`) & `R-NJES0`, `R-XWXS5` (`components/CONTRACT.md`): Switch labels, hover help,
  and accessibility roles stay intact.

### Must change

**Manifest fix (`crates/gui/farhelm-gui/src/settings/tensorlake/CONTRACT.md`)** — _metadata routing fix (no rule text
changed)_:

- Add `"R-G9KB0"` to `implements_rules` (`["R-AM9XZ", "R-NV79D", "R-G9KB0"]`) so routing `settings/tensorlake.rs` alone
  brings `R-G9KB0` into view.

### Concern answers

- Root triggers (`R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`): all **No**.
- Path-independent checklist: trust/destructive action **Yes** (guards existing destructive/billing/tunnel consent
  switches; opened `CONTRACT/helm-connection.md`, `CONTRACT/destructive-consent.md`, `CONTRACT/tensorlake-hosts.md`,
  `CONTRACT/open-url-and-tunnels.md`, `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`; fixed missing `R-G9KB0` manifest
  pin on `settings/tensorlake`); all others **No**.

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
