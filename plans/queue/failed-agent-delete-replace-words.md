# Stop claiming a failed Antigravity (Farhelm) agent "has ended" in Delete and Replace prompts

NOTE: This is a plan for an unattended run, not a spec. The module spec tree (`AGENTS.md`, "Farhelm agent instructions")
stays authoritative over anything this file says, except where this file carries a spec edit as an explicit step.

You are the executing agent. This file is your goal, and you have no other context from its planning.

## Checkout and resume protocol

This goal runs inside a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace
containing your working directory. Confirm first that one of that checkout's remotes points at `scode/farhelm` (SSH and
HTTPS URLs both match, with or without `.git`). If none does, stop before the resume protocol, write nothing (no log
either), and say that the goal must be started from a checkout of `scode/farhelm`. Every project path in this file is
relative to the root of the checkout the executing session runs in.

Follow `plans/.agents/executing.md`, "Executing one plan". Once you hold the plan's claim, run
`cargo xtask records path plan/failed-agent-delete-replace-words`; `log.md` in that directory is this plan's working log
(`plans/.agents/outside-files.md`, "Files outside the repository"). Invoke the `agent-resumeable` skill with that
`log.md` path. If `log.md` already exists, read all of it and resume where the previous session left off, cross-checking
against VCS state and any open `plan/failed-agent-delete-replace-words/*` PRs rather than starting over. If it does not
exist, this is a fresh start.

## Execution mode, PR discipline, and watchdog

- **No-workhorse mode (explicit maintainer requirement):** Do not send any unit of your own decomposition to a weaker
  model or lower effort than your own. Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at
  any point; if galaxy-brain is already active, stop it (this file is the maintainer's instruction to do so). Sub-agents
  at your own model and effort are allowed whenever they finish work sooner without costing quality (concurrent writers
  use separate worktrees or jj workspaces whose results you merge back). Launch any model you cannot reach natively via
  `scode-harness-shellout`. You own the stack and every PR.
- **Exempt reviews:** The review gate below, scope reassessment (at your own model and effort), and the sub-agents
  listed in `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads, spec-compliance review,
  user-facing text review) are exempt from any delegation ban.
- **PR discipline:** Build a linear stack of draft PRs using the `jjstack` skill on `main@origin` (or on this plan's own
  open PRs when resuming), never on another plan's PRs. Use the bookmark
  `plan/failed-agent-delete-replace-words/<nn>-<short-name>`. Restructure any PR that needs fixing instead of stacking a
  correction on top. Never mark a PR ready and never merge. Follow `AGENTS.md`, "Conventional Commits", "Changelog
  fragments", and "Tests and validation" (plus `.agents/test-evidence.md` and `.agents/validation.md`). Never edit
  anything under `plans/`, `website/src/content/docs/` (except `custom-agent-contract.md`), or `scripts/docs-shots/`.
- **Decision logging:** Log every non-trivial design choice as `DECISION` in the working log with the alternatives
  considered.
- **Resource watchdog:** Right after the resume protocol and before any delegation or large build, arm the watchdog
  script `scripts/watchdog` next to the `scode-build-goal` skill's `SKILL.md` (with symlinks resolved via `realpath`),
  following `scode-build-goal`, "Resource watchdog". Status file:
  `farhelm-plan-failed-agent-delete-replace-words-watchdog.json` in the parent directory of the executing checkout
  (never inside the record directory). Watched paths: the executing checkout root, `$HOME`, `/tmp`, the status file's
  parent directory, your scratch directory, and any worktree/build directory on another filesystem. Interval: 60
  seconds, default alert levels.

### Scope reassessment

Before implementing a substantial departure from the outline below (a new subsystem, persistent state, compatibility
layer, or duplicate of an existing mechanism), or after repeated corrective reviews of the same component, run a
fresh-context sub-agent at your own model and effort with this charter in full, supplying this file, the current diff,
what changed and why, and the simpler alternative ruled out:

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

### Review gate

Before finishing any PR, run one fresh-context reviewer on **Opus at high effort** (explicit demand; launch natively or
via `scode-harness-shellout`). Supply the checkout root, commit range, output findings path in your scratch directory,
this file's goal/decisions/outline, the full text of `.agents/test-authoring.md` whenever tests or fixtures changed, and
this charter in full:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Resolve all findings before moving on, then run the spec-compliance review per `plans/.agents/executing.md`, "Executing
one plan", steps 8 and 11.

### Unattended fallback

Nobody is watching this run. Never ask the maintainer anything in conversation: no question tool, no approval prompt, no
offer of more work, and no turn that ends waiting for a reply (`plans/AGENTS.md`, "Unattended means no questions").
Resolve routine implementation forks within the agreed scope yourself and log them as `DECISION`. If a decision only the
maintainer can make is needed (a material scope change, weakened guarantee, omitted behavior, or an unlisted rule change
that meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer"), push what is consistent and block per
`plans/.agents/executing.md`, "Executing one plan", step 10. Put things worth knowing and possible follow-ups in the
delivery report as statements.

## Goal

Stop claiming that a failed Antigravity (Farhelm) agent `"has ended"` in Delete, bulk Delete, Replace, bulk Replace, and
Replace with… confirmation prompts, so kept sessions with unconfirmed cleanup do not contradict the adjacent error
message.

Original `TODO.md` entry (verbatim):

> **Stop claiming a failed Antigravity (Farhelm) agent "has ended" in Delete and Replace prompts.** Update the failed
> Antigravity (Farhelm) confirmation wording in `session_list/delete.rs` and `session_list/replace.rs` (for example,
> "The agent failed; deleting discards the session:" and "The agent failed, but replacing still discards any
> conversation the session could resume") so kept sessions with unconfirmed cleanup do not contradict the adjacent error
> message. From plan `failed-create-keeps-session`.

### Acceptance criteria

- `crates/gui/farhelm-gui/src/session_list/delete.rs` (`consequence`) returns
  `format!("the {program} failed; deleting discards the session:")` (capitalized to
  `"The agent failed; deleting discards the session:"`) for `SessionStatus::Error` when `may_run_after_error(row)` and
  `shows_agent_ended(row)` hold.
- `crates/gui/farhelm-gui/src/session_list/replace.rs` (`replaced_program`) returns
  `"the agent failed, but replacing still discards any conversation the session could resume"` for
  `SessionStatus::Error` when `may_run_after_error(row)` and `shows_agent_ended(row)` hold.
- Consent guards (`only_if_nothing_alive` / `only_if_agent_ended`), bulk rewording on live-Error to ended-Error
  transitions (`R-G7ACS`), and non-failed/terminal prompts remain unchanged.
- `R-5939G` in `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` is updated to match.
- All unit tests asserting the wording (`delete.rs`, `bulk_tests.rs`, `bulk_start_tests.rs`) pass and assert that the
  prompts do not say `"has ended"` (including `replace::launcher_warning` for tabbed failed direct-agent sessions).
- The covered `TODO.md` entry is removed in this PR.

## Decisions already made

### By the maintainer (2026-12-26)

- **Review gate:** Single fresh-context reviewer on Opus at high effort.
- **Release note:** `No release note needed.` (no highlight; leave a `kind: fixed` changelog fragment per `AGENTS.md`).

### Repository constraints

- `R-T55JR`, `R-9BG71`, `R-G7ACS`, `R-MSEN9` (`CONTRACT/destructive-consent.md`), `R-PAD9D`
  (`CONTRACT/sessions-delete.md`): Keep every destructive consent guard and bulk-reword trigger identical.
- `R-1DHJ0`, `R-NDD3T`: Do not claim an agent `"has ended"` when cleanup was not confirmed.

## Implementation outline

One PR on `main@origin`:

1. **`plan/failed-agent-delete-replace-words/01-failed-agent-prompt-wording`** —
   `fix(gui): stop saying failed direct agent has ended in delete/replace`
   - `crates/gui/farhelm-gui/src/session_list/delete.rs`: update `consequence()` and its docstrings, plus
     `an_ended_direct_agents_error_row_takes_the_ended_agent_consents` (also asserting `!contains("has ended")` and
     covering `replace::launcher_warning` for a tabbed failed direct-agent row).
   - `crates/gui/farhelm-gui/src/session_list/replace.rs`: update `replaced_program()` and its docstring.
   - `crates/gui/farhelm-gui/src/session_list/bulk_tests.rs`: update
     `an_ended_failed_agent_requires_a_fresh_bulk_answer` assertion and docstring.
   - `crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs`: update
     `a_listed_failed_run_that_ends_stays_in_the_question` assertion.
   - `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`: update `R-5939G` detail sentence per `## Spec compliance`
     (summary, `HISTORY.md`, and `enforced_by` stay unchanged).
   - Remove the covered entry from `TODO.md` and add a `releasing/changelog.d/` fragment (`kind: fixed`).

## Done criterion

The PR exists and passes:

- `python3 scripts/record-test-run.py -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/session_list::/)'`
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings`, `cargo fmt --all --check`,
  `python3 -B scripts/spec-for check`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/check-gui-lints.py`, `python -B scripts/check-test-sleeps.py`
- Opus high review gate, step-8/step-11 spec-compliance review, and step-11 user-facing text review (since user-visible
  confirmation wording changes), plus any latest `## Decisions` entry.

## Spec compliance

Planning routing commands:

- `python3 -B scripts/spec-for crates/gui/farhelm-gui/src/session_list/delete.rs crates/gui/farhelm-gui/src/session_list/replace.rs`
- `python3 -B scripts/spec-for --part sessions-delete`
- `python3 -B scripts/spec-for --part destructive-consent`

Execution runs the spec-compliance review per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, and
`.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed under `### Must change` below, if
it meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block. Verified local text and spec
corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

### Must honor

- `R-MSEN9`, `R-9BG71`, `R-T55JR`, `R-MVW5B`, `R-G7ACS` (`CONTRACT/destructive-consent.md`), `R-PAD9D`
  (`CONTRACT/sessions-delete.md`): Keep consent guards (`only_if_nothing_alive` / `only_if_agent_ended`) and bulk
  rewording on live-to-ended transitions intact.
- `R-1DHJ0`, `R-NDD3T` (`CONTRACT/session-status-row.md`): Never falsely claim an agent `"has ended"`.
- `R-399SH` (`crates/farhelm-proto/CONTRACT.md`), `R-CF6Z6`
  (`crates/farhelm-supervisor/src/service/status/CONTRACT.md`).

### Must change

- **`R-5939G`** (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, detail only; **follows directly from the
  verbatim TODO entry**, no maintainer spec gate):
  - **Current (detail):** _"Delete and Replace word it as an agent that failed and ended (not one that may still run or
    never started)"_
  - **Planned (detail):** _"Delete and Replace word it as an agent that failed (without claiming it may still run, has
    ended, or never started)"_

### Planning checklist of concerns

- `R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`: All No.
- Path-independent concerns: Destructive action / consent: Checked — opened `CONTRACT/destructive-consent.md`
  (`R-T55JR`, `R-9BG71`, `R-G7ACS`) and `CONTRACT/sessions-delete.md`; guards stay identical and wording becomes more
  truthful. All other path-independent concerns: No.

## Release note

No release note needed.
