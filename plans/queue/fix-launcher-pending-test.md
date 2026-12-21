# Plan: Fix failing desktop launcher test on main

## Goal

Fix the deterministic failure of `launcher::pending_tests::the_window_keeps_working_while_a_create_is_out` on `main`.

In `crates/gui/farhelm-gui/src/launcher/pending_tests.rs`, `fleet()` builds its session rows via
`session_list::menu_tests::snapshot(&rows, true)` (whose default `session(...)` rows run on host ID `2`, `buildbox`),
while pushing only `fixture_hosts(&[0])` (host ID `1`, `host1`). Since `#5797` (`R-M9ES0`), plain Stop requires the
session's host to exist in the host registry so Farhelm never silently plain-Stops a session on an unresolved host that
might be a billed sandbox. Because host `2` is missing from `Collection::Hosts`, clicking `session-menu-stop` for
session `b` stays disabled and sends no `POST /api/sessions/b/stop`.

### Acceptance criteria

- `fleet()` in `crates/gui/farhelm-gui/src/launcher/pending_tests.rs` registers the session rows' ordinary connected SSH
  host (`buildbox`, host ID `2`) alongside connected local host `1` by reusing
  `session_list::menu_tests::plain_snapshot(&rows, true)` instead of manually splicing host fixtures.
- Production Stop availability and unresolved-host withholding (`R-M9ES0`, `R-5Y41Z`) remain completely unchanged.
- `launcher::pending_tests::the_window_keeps_working_while_a_create_is_out` and all sibling tests in
  `crates/gui/farhelm-gui/src/launcher/pending_tests.rs` pass under
  `cargo nextest run -p farhelm-gui launcher::pending_tests` recorded via `scripts/record-test-run.py`.
- The covered `TODO.md` entry in `## Immediate` is removed in the same PR.

## Decisions already made

- **Execution mode:** No-workhorse mode (settled by planning policy; executor works at its own model, with same-model
  sub-agents allowed).
- **Review gate:** Single fresh-context **Opus 5.5** agent at **high** effort with the general review charter below
  (settled on the planning questions page).
- **Release note:** `No release note needed.` (test-only fixture fix; settled on the planning questions page).

## Implementation outline and requirement sources

### Requirement sources

1. **User request (verbatim `TODO.md`, `## Immediate`):**
   > Fix `launcher::pending_tests::the_window_keeps_working_while_a_create_is_out` failing on `main`. This desktop test
   > (`crates/gui/farhelm-gui/src/launcher/pending_tests.rs`) has failed deterministically since `#5797` made Stop
   > require the session's host to exist in the host registry. The test's sessions run on a host its fixture never
   > registers, so Stop stays disabled; register the session's host in the test setup and verify the test passes again.
   > From plan `disposable-visibility-and-vocab`.
2. **Binding repository constraints:**
   - `AGENTS.md`, "Tests and validation", and `.agents/test-authoring.md` (supply `.agents/test-authoring.md` verbatim
     to the independent PR reviewer; run `python -B scripts/check-test-sleeps.py` with its isolated interpreter per
     `docs/test-sleep-check.md`).
   - `R-M9ES0` (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`) and `R-5Y41Z`
     (`CONTRACT/environments-sandbox-sessions.md`): keep production unresolved-host plain-Stop withholding intact.
   - `R-W9HNJ` (`crates/farhelm-helm/src/ui_channel/CONTRACT.md`): `Collection::Hosts` carries matching `meta` keys and
     `entries`.
   - `R-WKWRY` (`crates/INTERNALS.md`): `cargo clippy --all-targets -- -D warnings` stays green.
3. **Planner-proposed implementation choices:**
   - Reuse `session_list::menu_tests::plain_snapshot(&rows, true)` in `fleet()` (which already pairs `snapshot` with
     `plain_hosts()` containing connected local host `1` and connected SSH host `2` `buildbox` with matching
     `meta(&["1", "2"])`), instead of writing custom `CollectionState` splicing around `fixture_hosts(&[0])`.
   - Update both `fleet()`'s docstring (citing `R-M9ES0`) and the module-level doc comment in
     `crates/gui/farhelm-gui/src/launcher/pending_tests.rs` (which currently says "plus host1, the one connected host,
     for the launch") so the file's fixture documentation stays accurate.

### Stack shape (1 PR)

1. **`plan/fix-launcher-pending-test/01-fix-launcher-pending-test`** (`test:` PR, no changelog fragment needed per
   `AGENTS.md`, "Changelog fragments"):
   - Update `fleet()`, its docstring, and the module doc comment in
     `crates/gui/farhelm-gui/src/launcher/pending_tests.rs` to use `plain_snapshot(&rows, true)`.
   - Remove the covered entry from `TODO.md` (`## Immediate`).
   - Validate with `python3 scripts/record-test-run.py` running
     `cargo nextest run -p farhelm-gui launcher::pending_tests`, `cargo clippy --all-targets -- -D warnings`,
     `python -B scripts/check-test-sleeps.py` (with its isolated interpreter per `docs/test-sleep-check.md`), and
     `dprint check`.

## Scope reassessment

Before implementing any substantial departure from the outline above (for example, changing production code or
introducing a new fixture subsystem), run a fresh-context review at the executing session's own model and effort using
this exact charter, supplying the original request, decisions, outline, current diff, and proposed departure:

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
Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime
checks.

## Checkout and resume protocol

- **The checkout:** This goal runs inside the checkout the executing session runs in, identified by the GitHub
  repository `scode/farhelm` (confirmed by checking that any remote of the nearest Git worktree or jj workspace
  containing the working directory points to `scode/farhelm`, compared by host, owner, and name). Confirm that first; if
  the nearest checkout does not match `scode/farhelm`, stop before the resume protocol, write nothing, and report the
  mismatch. All repository paths in this goal file are relative to that checkout root.
- **Resume protocol:** After claiming the plan per `plans/.agents/executing.md`, resolve the plan's record directory
  with `cargo xtask records path plan/fix-launcher-pending-test` and invoke the `agent-resumeable` skill with that
  directory's `log.md`. If `log.md` already exists, read it in full and resume where the previous session left off,
  cross-checking against GitHub and VCS state rather than starting over; if it does not exist, start fresh.

## Execution mode

- **No-workhorse mode (explicitly chosen):** Do not send any unit of the executing agent's own decomposition to a weaker
  model or lower effort than its own. Never invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` (if
  galaxy-brain is active when this run starts, stop it).
- Same-model sub-agents at the executing agent's own model and effort are permitted at the executing agent's judgment
  (using separate worktrees or jj workspaces if concurrent writers would conflict; the executing session owns the
  `jjstack` stack and every PR).
- **Exempt required sub-agents (`plans/AGENTS.md`, "Sub-agents this file requires"):** The resume check, cold reads of
  Blocked questions and reports, spec-compliance review (at the executing session's own model), the per-PR review gate
  below, and (when user-visible in-app wording changes, which does not apply here) the final holistic user-facing text
  review are mandatory and exempt from any delegation restriction.

## PR discipline and validation

- Follow `jjstack` and `plans/.agents/executing.md` ("Executing one plan"): base on `main@origin` (or the plan's own
  open PRs on resume, never another plan's PRs), stay on the step-6 base without rebasing onto `main@origin` mid-run or
  before delivery, name bookmarks `plan/fix-launcher-pending-test/<nn>-<short-name>`, keep PRs as drafts (never mark
  ready, never merge), and restructure rather than stacking fixups on top.
- Follow `AGENTS.md` ("Conventional Commits", "Changelog fragments", "Tests and validation", "TODO.md and FLAKES.md"),
  `.agents/test-evidence.md`, `.agents/validation.md`, and `.agents/test-authoring.md`.
- Never edit `plans/` or user-facing docs under `website/src/content/docs/` during execution.

## Review gate

Before finishing any PR in the stack, delegate an independent review to a **single fresh-context Opus 5.5 agent at high
effort** (explicit demand for model and effort; launch natively or via `scode-harness-shellout`, never pasting a raw
shell command here). Supply the checkout root, commit range/bookmark, output findings file in the executor's scratch
directory, `.agents/test-authoring.md` verbatim (since this PR edits tests), and this complete charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address all valid findings before pushing or delivering.

## Resource watchdog

Right after the resume protocol and before any delegation or heavy build, start the `scode-build-goal` resource watchdog
(`scripts/watchdog` next to `scode-build-goal`'s `SKILL.md`, resolved with `realpath`):

- **Status file:** `farhelm-plan-fix-launcher-pending-test-watchdog.json` in the parent directory of the executing
  checkout (never inside the `plan/fix-launcher-pending-test` record directory).
- **Watched paths (`--path`):** checkout root, `$HOME`, `/tmp`, the parent directory holding the status file, the
  executing session's scratch directory, and any extra worktree/build filesystem created later.
- **Settings:** 60-second interval and default alert levels (filesystem under 5 GiB free or under 25% for <20 GiB or
  under 10% while <20 GiB; memory under 10% available while <4 GiB).
- **Verification, harness wiring, acting on alerts, and lifecycle:** Follow `scode-build-goal`'s "Resource watchdog"
  section (verify on throwaway status files with `--interval 5` first; run observer + sampler via the harness's monitor
  mechanism or plain background fallback if unavailable; check before launches and at natural boundaries; act on
  `ALERT`/`WORSE`/`STALE`/`ERROR` immediately; stop owned monitors at close).

## Decision logging and unattended fallback

- Log consequential design or implementation decisions in `plan/fix-launcher-pending-test`'s `log.md` with a scannable
  `DECISION` label and the alternatives considered.
- **Unattended means no questions (`plans/AGENTS.md`):** Never ask the maintainer anything in conversation — no harness
  question tool, no approval prompt, no optional closing questions or offers of follow-up work. Resolve routine
  implementation forks within the agreed scope and log them as `DECISION`. If remaining work hits a decision only the
  maintainer can make (a material scope change, a weakened guarantee, or an unlisted rule change that needs the
  maintainer), push consistent work and block per `plans/.agents/executing.md`, step 10. Put things the maintainer
  should know and possible follow-ups in the delivery report.

## Done criterion

The goal is achieved when the single draft PR exists on GitHub, has passed its Opus 5.5 high review gate and required
validation checks, satisfies the step-11 spec-compliance review (for a one-PR plan, one spec review commissioned for
both step-8 and step-11 scopes satisfies both when applicable), and satisfies the latest `## Decisions` entry (if any).
Delivering the report is the executor's closing step (`plans/.agents/executing.md`, step 11), not part of the goal.

## Spec compliance

### Must honor

- **`R-M9ES0`** (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`) and **`R-5Y41Z`**
  (`CONTRACT/environments-sandbox-sessions.md`): Keep production plain-Stop unresolved-host and session-owned-sandbox
  withholding unchanged; fix only the test fixture so `buildbox` (host `2`) is registered as an ordinary connected SSH
  host.
- **`R-S5F31`** (`CONTRACT/launcher-flow.md`), **`R-CQBAQ`** (`CONTRACT/keyboard-focus.md`), and **`R-PZA4M`**
  (`CONTRACT/launcher-flow.md`): Keep `the_window_keeps_working_while_a_create_is_out` verifying that a pending hidden
  launch leaves the window interactive, dispatches `POST /api/sessions/b/stop`, and preserves `c`'s open menu, focus,
  and selection.
- **`R-80E9X`** and **`R-KYPFG`** (`CONTRACT/launcher-flow.md`): Preserve all sibling tests in `pending_tests.rs`.
- **`R-W9HNJ`** (`crates/farhelm-helm/src/ui_channel/CONTRACT.md`): Build one well-formed `Collection::Hosts` snapshot
  in `fleet()` whose `meta` order and `entries` both match hosts `"1"` and `"2"`.
- **`R-RQX27`**, **`R-T7BJX`**, **`R-HSMRA`**, **`R-N05K3`** (`crates/gui/farhelm-gui/INTERNALS.md`), **`R-T2TN6`**
  (`crates/gui/INTERNALS.md`), and **`R-WKWRY`** (`crates/INTERNALS.md`): Keep the fix test-only over `FakeHelm` under
  GPUI's deterministic scheduler with `cargo clippy --all-targets -- -D warnings` green.

### Must change

None.

### Concern checklist answers

- Root `INTERNALS.md` triggers (`R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`): **No** for all six
  (test-fixture-only edit in `pending_tests.rs` plus `TODO.md` removal).
- Path-independent concerns (wire/schema/fixtures, restart durability, installer/updater, agent CLI/terminal,
  outbound/credential/trust/destructive, per-harness/provider branches): **No** for all six.

### Execution-time compliance review

Run the execution-time spec-compliance review per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11,
and follow `.agents/spec-compliance-review.md`, "Repeating a review". Any unlisted rule change discovered during
execution that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block (step
10). Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected
runtime checks.

## Release note

No release note needed.
