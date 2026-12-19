# Port high-water-mark shutdown tests to the terminal host

## Goal

Port the two `OUTGOING_HIGH_WATER` shutdown-boundary regression tests from `crates/agent-host/src/host.rs` to
`crates/terminal-host/src/host.rs`, confirm via targeted `cargo mutants` that both previously misclassified mutants are
now killed, update `crates/terminal-host/TESTING.md`, and clean up the stale cross-reference notes in
`crates/agent-host/TESTING.md` and `crates/agent-host/src/host.rs`.

Inline verification during planning confirmed that `crates/terminal-host/src/host.rs` has the exact same shutdown-hang
sensitivity as `crates/agent-host/src/host.rs` (`client.unsent < OUTGOING_HIGH_WATER` in `Host::refill_outgoing` at line
635 and `client.unsent > OUTGOING_HIGH_WATER` in `Host::act_on_buffered` at line 1002). Production code is already
correct (`<` and `>`); this plan changes tests and testing documentation only, with zero runtime or wire-protocol
changes.

Verbatim TODO entry addressed (remove from `TODO.md` in the PR):

> - **Check and port the agent host's high-water-mark shutdown tests to the terminal host.** During the
>   `agent-host-wire-compat-testing` mutation baseline (#5688, #5698, #5699), two mutants that
>   `crates/terminal-host/TESTING.md` dismisses as performance-only (`replace > with >= in Host::act_on_buffered` and
>   `replace < with <= in Host::refill_outgoing`) turned out to guard against a real shutdown hang in the agent host:
>   when a connected client stops reading while the outgoing queue sits at exactly `OUTGOING_HIGH_WATER`, a held
>   `Shutdown` waits forever instead of closing stdin and ending at the flush bound. Verify whether the same holds for
>   `crates/terminal-host/`, port `a_frame_at_the_high_water_mark_is_acted_on` and
>   `the_stream_queue_is_not_refilled_at_the_high_water_mark` from `crates/agent-host/src/host.rs` if so, and update the
>   two survivor entries in `crates/terminal-host/TESTING.md`. (From `agent-host-wire-compat-testing` review,
>   2026-12-18.)

### Acceptance criteria

- `crates/terminal-host/src/host.rs` contains step-driven unit tests
  `the_stream_queue_is_not_refilled_at_the_high_water_mark` and `a_frame_at_the_high_water_mark_is_acted_on` pinning the
  exact `OUTGOING_HIGH_WATER` boundary (`crates/terminal-host/SPEC.md`, "Input", "Resource bounds", "Ending"), with zero
  changes to production code or wire/golden fixtures.
- Targeted single-threaded `cargo mutants` (`Host::refill_outgoing` and `Host::act_on_buffered` in
  `crates/terminal-host/src/host.rs`) proves both mutants (`replace < with <=` and `replace > with >=`) are caught.
- `crates/terminal-host/TESTING.md` removes both entries from `### Performance only` and records them as killed under
  `### Killed since the reviews of the first round`.
- Stale "nobody has checked terminal-host" notes in `crates/agent-host/TESTING.md` and two `#[cfg(test)]` docstrings in
  `crates/agent-host/src/host.rs` are updated (prose/docstrings only; zero executable changes in `crates/agent-host/`).
- The PR description carries the written justification required by `crates/terminal-host/SPEC.md` ("Change policy") and
  `R-D5JYH` (`crates/agent-host/CONTRACT.md`), stating that both crates receive test/doc-only edits with no wire or
  runtime behavior change.
- The `pfu-1` TODO entry is removed from `TODO.md`.

## Decisions already made

Settled with the maintainer on 2026-12-19:

1. **Inline verification accepted & full scope confirmed:** Port both tests to `crates/terminal-host/src/host.rs`,
   verify with targeted `cargo mutants`, update `crates/terminal-host/TESTING.md`, and clean up the stale
   cross-reference notes in `crates/agent-host/TESTING.md` and `crates/agent-host/src/host.rs`.
2. **Per-PR review gate:** Fresh-context **Opus 5.5 at high effort** with the general review charter below.
3. **Release note:** `No release note needed.`

## Implementation outline and requirement sources

Requirements come from three distinct sources: (a) the maintainer's verbatim TODO entry and 2026-12-19 settled decisions
above, (b) binding repository constraints in `crates/terminal-host/SPEC.md`,
`crates/terminal-host/{CONTRACT,INTERNALS}.md`, `crates/agent-host/{CONTRACT,INTERNALS}.md`, and `crates/INTERNALS.md`,
and (c) planner-proposed implementation choices below.

Keep the two ported tests local to `crates/terminal-host/src/host.rs` (sharing across `agent-host` and `terminal-host`
would over-abstract two separate journals and protocols) and reuse `src/host.rs`'s existing `stepped` test helper
(`R-JDG82`).

### Single PR (`plan/terminal-host-high-water-tests/01-port-high-water-tests`)

Touched paths: `crates/terminal-host/src/host.rs` (`#[cfg(test)]` only), `crates/terminal-host/TESTING.md`,
`crates/agent-host/TESTING.md`, `crates/agent-host/src/host.rs` (two `#[cfg(test)]` docstrings only), and `TODO.md`.

- **Ported tests (`crates/terminal-host/src/host.rs`):**
  - Add `at_the_high_water_mark()` building a journal whose initial `refill_outgoing()` queues exactly
    `OUTGOING_HIGH_WATER` bytes (using 3 full `MAX_OUTPUT_CHUNK` blocks plus a 4th `Output` block whose exact byte
    length is computed dynamically from `OUTGOING_HIGH_WATER`, `MAX_OUTPUT_CHUNK`, and `encode_host` — avoiding a
    hardcoded magic payload size — terminated by `push_resize`, followed by additional unread output in the journal).
  - Add `the_stream_queue_is_not_refilled_at_the_high_water_mark` and `a_frame_at_the_high_water_mark_is_acted_on`
    adapted to `terminal-host`'s `Output`/`Resize` frames and `Shutdown`/PTY-close path. Keep docstrings citing
    `crates/terminal-host/SPEC.md` ("Input", "Resource bounds", "Ending") with no Farhelm concepts (`R-65S99`).
- **Mutation verification & docs (`crates/terminal-host/TESTING.md`, `crates/agent-host/TESTING.md`,
  `crates/agent-host/src/host.rs`):**
  - Run targeted
    `cargo mutants -p terminal-host --file crates/terminal-host/src/host.rs --re 'Host::(refill_outgoing|act_on_buffered)'`
    with `RUST_TEST_THREADS=1` (following `TESTING.md`'s systemd-scope containment guidance on the shared machine) and
    confirm both mutants are killed (`R-ZKG1R`).
  - Move both entries out of `### Performance only` into `### Killed since the reviews of the first round` in
    `crates/terminal-host/TESTING.md`.
  - Update the stale note in `crates/agent-host/TESTING.md` (lines 79–83) and the two test docstrings in
    `crates/agent-host/src/host.rs` (lines 4364–4367, 4389–4391) without modifying any executable Rust code in
    `crates/agent-host/`.
- **PR description & TODO:**
  - Include the explicit written justification required by `crates/terminal-host/SPEC.md` ("Change policy") and
    `R-D5JYH` (`crates/agent-host/CONTRACT.md`) in the PR description.
  - Remove the `pfu-1` entry from `TODO.md`. Never edit `website/src/content/docs/` or `scripts/docs-shots/`.

## Scope reassessment

Before implementing a substantial departure from the outline, run a fresh-context review at the executing agent's own
model and effort using the following charter verbatim, supplying the original request, settled decisions, outline,
current diff, and proposed departure (what changed, why it is necessary, and which simpler alternative was ruled out):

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

Repeated corrective reviews of the same component also require reassessing its necessity before another repair round.
Give any same-model sub-agents bounded units within the outline; unapproved new mechanisms are outside their task.

## The checkout

This goal runs inside the checkout the executing session runs in, identified by the GitHub repository `scode/farhelm`
(never by local path). The checkout is the nearest Git worktree or jj workspace containing the session's working
directory. Confirm first that the nearest checkout has a remote pointing to `scode/farhelm`; if not, stop before the
resume protocol, write nothing, and report the mismatch. Every project path in this goal is relative to that checkout's
root.

## Resume protocol

Right after confirming the checkout and claiming the plan per `plans/.agents/executing.md`, "Executing one plan", step
5, resolve the plan's record directory via `cargo xtask records path plan/terminal-host-high-water-tests`
(`plans/.agents/outside-files.md`, "Files outside the repository") and invoke the `agent-resumeable` skill with that
record's `log.md`. If `log.md` already exists or open `plan/terminal-host-high-water-tests/*` PRs exist on GitHub, read
the entire log, open PRs, and any `## Decisions` section and complete step 7's resume check before working; otherwise
start fresh.

## Execution mode

This goal runs in explicit **no-workhorse mode**. No unit of the executing agent's own decomposition may go to a weaker
model or a lower effort than the executing session's own. Invoking, loading, or following `scode-galaxy-brain` or
`scode-model-routing` is forbidden at any point (if `scode-galaxy-brain` is already active, stop it immediately).
Same-model, same-effort sub-agents are allowed at the executing agent's judgment when likely to finish sooner without
costing quality; concurrent writers may use separate worktrees or jj workspaces merged back by the executing agent,
which owns the `jjstack` stack and every PR. Launch any model unavailable natively via `scode-harness-shellout`.

The required sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads of
Blocked questions and reports, spec-compliance review, and the holistic step-11 user-facing text review when
user-visible in-app wording changes), are explicitly exempt from any delegation restriction and are never routed through
galaxy-brain.

## PR discipline

Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan":

- Build on the step-6 base (`main@origin`, or the plan's own open PRs when resuming — never another plan's PRs), and do
  not rebase onto `main@origin` mid-stack or before delivery (`plans/.agents/executing.md`, steps 6, 8, and 11).
- Use bookmark `plan/terminal-host-high-water-tests/01-port-high-water-tests`. Keep the PR as a draft; never mark it
  ready and never merge.
- Restructure the PR cleanly instead of stacking fixup commits on top. Never edit `plans/`.
- Follow `AGENTS.md`, "Conventional Commits" (use `test:` type — no changelog fragment needed since test/doc-only with
  no user-facing effect), "Changelog fragments", and "Tests and validation" (plus `.agents/test-authoring.md`,
  `.agents/test-evidence.md`, and `.agents/validation.md`).

## Review gate

Before finishing the PR, run a fresh-context review at **Opus 5.5 at high effort** (explicit model and effort demand,
launched natively if available or via `scode-harness-shellout`; do not hardcode a launch command here) with this
complete general review charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the named output file, most
> severe first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS
> state.

Supply the full charter, the checkout root (resolved at run time), the commit range or bookmark, the output findings
file path in the executor's scratch directory, and the full verbatim text of `.agents/test-authoring.md`. Address
findings before running the PR's spec-compliance review (for a genuine one-PR plan, one spec review commissioned for
both step 8 and step 11 scopes satisfies both steps per `plans/.agents/executing.md`, step 8).

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scripts/watchdog` Deno script bundled next to the
`scode-build-goal` skill's `SKILL.md` (resolve its path with `realpath` at run time; do not write a custom watchdog).
Place its status file at `farhelm-plan-terminal-host-high-water-tests-watchdog.json` in the parent directory of the
executing checkout (never inside the `plan/terminal-host-high-water-tests` record directory, per
`plans/.agents/outside-files.md`).

- **Watched paths (`--path`):** the executing checkout root, `$HOME`, `/tmp`, the parent directory holding the status
  file, the executing session's scratch directory, and any worktree or build directory created on another filesystem.
  Interval: 60 seconds; use the script's default alert thresholds.
- **Verification and harness mode:** Follow `scode-build-goal`'s "Resource watchdog" verification, Claude Code / Codex /
  Fallback wiring, alert handling, and lifecycle rules (`watchdog check` before every workload launch and at natural
  boundaries; stop owned monitors at close).

## Decision logging

Log any non-trivial design or test-structure decisions in the `plan/terminal-host-high-water-tests` working log with a
scannable `DECISION` label and the alternatives considered.

## Unattended fallback

The executor runs unattended and never asks the maintainer anything in conversation — no questions, no harness question
prompts, no offers of extra work, and no turns waiting for confirmation (`plans/AGENTS.md`, "Unattended means no
questions"). Resolve routine implementation forks within the agreed scope and log consequential choices as `DECISION`.
If a material scope expansion, weakened guarantee, omitted requirement, or unlisted maintainer-gated rule change arises
without an agreed fallback, push consistent work and block per `plans/.agents/executing.md`, "Executing one plan", step
10. Record things the maintainer should know and possible follow-ups in the final report.

## Done criterion

The goal is achieved when the draft PR exists on GitHub, has passed its Opus 5.5 high review gate, targeted
`cargo mutants` and Rust unit/clippy validation, and spec-compliance review, and satisfies the acceptance criteria and
any `## Decisions` entries. Delivering the report is the executor's closing step (step 11–12), not part of the goal.

## Spec compliance

Reviewed clean at planning (unsharded sole/lead review). Follow `plans/.agents/executing.md`, "Executing one plan",
steps 8 and 11, and `.agents/spec-compliance-review.md`, "Repeating a review" during execution. An unlisted rule change
that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a block (step 10).
Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime
checks.

### Must honor

- `crates/terminal-host/SPEC.md` ("Input", "Resource bounds", "Ending", "Change policy"): keep production code, wire
  framing, bounds, and golden fixtures unchanged; pin the exact `OUTGOING_HIGH_WATER` (`<` refill / `>` hold) boundary
  in tests; include the required written justification in the PR description.
- `R-66XZH`, `R-906SP` (`crates/terminal-host/CONTRACT.md`): make no wire, protocol, or runtime change that could affect
  any client/host combination.
- `R-65S99`, `R-3P6FJ` (`crates/terminal-host/INTERNALS.md`, `crates/INTERNALS.md`): keep `crates/terminal-host/` free
  of other Farhelm crate dependencies and Farhelm concepts, with `libc` as its only runtime dependency.
- `R-ZKG1R` (`crates/terminal-host/INTERNALS.md`): maintain `crates/terminal-host/`'s testing bar (single test thread
  under libtest, targeted `cargo mutants` confirming both mutants are killed, and accurate survivor/killed records in
  `crates/terminal-host/TESTING.md`).
- `R-JDG82` (`crates/terminal-host/INTERNALS.md`): keep the new unit tests step-driven on an already-spawned pty/child
  without running the two-stage fork start in-process.
- `R-D5JYH` (`crates/agent-host/CONTRACT.md`): make no wire, protocol, runtime, or golden-fixture change in
  `crates/agent-host/`; cover the `crates/agent-host/` prose/docstring edits in the PR description's written
  justification alongside `crates/terminal-host/`.
- `R-TTX9Q`, `R-M6VSZ` (`crates/agent-host/INTERNALS.md`, `crates/INTERNALS.md`): keep `crates/agent-host/` free of
  other Farhelm crate dependencies (aside from test-only `terminal-host`) and Farhelm concepts.
- `R-1JM4B`, `R-TWWZA` (`crates/agent-host/INTERNALS.md`): restrict `crates/agent-host/` edits to `TESTING.md` prose and
  two `#[cfg(test)]` docstrings (no executable code changes) so its recorded mutation baseline stays valid.
- `R-WKWRY` (`crates/INTERNALS.md`): keep `cargo clippy --all-targets -- -D warnings` green.

### Must change

None.

### Planning concern answers

- Root `INTERNALS.md` concern triggers: `R-6D400` checked (opened `crates/terminal-host/SPEC.md` and
  `crates/terminal-host/CONTRACT.md` — **No** wire, frame, protocol, or runtime change; tests and `TESTING.md` only);
  `R-3BX7G`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698` = **No**.
- Path-independent checks: All **No**.

## Release note

No release note needed.
