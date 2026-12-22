# Keep Adopted Process Identity Across Failed Re-Adoption Placeholders

Add HostTerminal::is_startup_placeholder() (placeholder && adopted.is_none()) for teardown/settlement sites, update
R-6EKEX and R-NNGTQ, and add checkouts/trash to service/sweep/CONTRACT.md.

## Goal

Execute the recorded triage outcome `## trailing-readoption-placeholder-drops-adopted-process.md` (`fix code`) in
`TRIAGE_OUTCOMES.md` following `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": build one
reviewable commit, bookmark `plan/readoption-placeholder-adopted-process/01-readoption-adopted-process`, and draft PR on
`scode/farhelm`.

`HostTerminal::unavailable_again` and `gone` set `placeholder: true` while keeping `adopted_process`, causing
`session_hosts.rs` and `host_restart.rs` to treat them as never-adopted startup placeholders and probe or signal
whatever replacement process now serves the socket path — violating `R-FYA95` and `R-DMQQK`. Add
`HostTerminal::is_startup_placeholder()` (`placeholder && adopted.is_none()`, keeping `is_placeholder()` unchanged for
live-task callers), use it across all 5 settlement/ending sites (plus `sweep_roots` at `session_hosts.rs:845`), update
`R-6EKEX`, `R-NNGTQ` and `R-9BG71`, and fix the missing `checkouts/trash` dependency in `service/sweep/CONTRACT.md`.

The change also widens what a guarded Delete may do. Today `R-6EKEX` and `R-NNGTQ` make a no-tabs Delete or Replace
(what the desktop app sends for a session showing no shell tabs) refuse once a reconnect to a hung main terminal has
failed. With this plan it goes ahead and ends the process Farhelm originally connected to. The maintainer approved that,
with the exact rule wording below (2026-12-22, second planning page).

### Acceptance criteria

- Add `HostTerminal::is_startup_placeholder(&self) -> bool { self.inner.placeholder && self.inner.adopted.is_none() }`
  in `crates/farhelm-supervisor/src/hosts/terminal.rs` (do NOT change `is_placeholder()`, which live-task callers rely
  on).
- Call `is_startup_placeholder()` at the settlement/ending sites (`session_hosts.rs:398, 405, 845, 1110` and
  `host_restart.rs:704, 903`) so handles carrying `adopted_process` stay on the adopted-process shutdown/signal path
  without probing or signalling a replacement process at the socket path.
- Update the stale comment on `can_defer_main_probe` (`crates/farhelm-supervisor/src/service/teardown.rs:137-139`), and
  the other comments this makes false (2026-12-22, second planning page): in `service/session_hosts.rs`, the module docs
  under "Which hosts" and the "something that does not answer usefully" bullet, the `placeholder_tabs` field, and the
  comments at the changed sites in `session_hosts`, `sweep_roots` and `end`; in `service/core.rs`, "For a main
  placeholder, check what serves its socket now" on `still_alive_for_delete` and the comment above its main-terminal
  probe. Also (2026-12-22, rule review), in `hosts/terminal.rs`: "For a main placeholder, that Delete checks what serves
  its socket now" on `HostTerminal`, which now holds only for a startup placeholder, and the doc of the `placeholder`
  field ("Made by [`HostTerminal::unavailable`]: no runtime ever ran"), which is already wrong for `unavailable_again`
  and `gone`.
- Change `R-6EKEX` (`crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md`) and `R-NNGTQ`
  (`crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md`), plus their `HISTORY.md` entries, so neither rule
  requires probing a socket when a handle kept `adopted_process` after a failed re-adoption retry. The `R-NNGTQ` entry
  names the accepted gap its closing paragraph now states (2026-12-22, rule review).
- Change `R-MARCS`, `R-JTD92` and `R-EEMBV` (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`) as
  `### Must change` says, and record the three in `spec-lore/crates/farhelm-supervisor/src/service/sweep/HISTORY.md`
  (2026-12-22, rule review). Left as they are, they would still order the refusal this plan removes.
- Change `R-9BG71` (`CONTRACT/destructive-consent.md`) in the three places under `### Must change`, and record it in
  `spec-lore/HISTORY.md` (2026-12-22, second planning page). The entry names the maintainer's word-for-word confirmation
  of 2026-12-13 that unreadable recorded hosts still refuse, and the maintainer's answer of 2026-12-22 that makes this
  exception to it: Delete and Replace of a hung session end the process Farhelm originally connected to and leave
  whatever else answers there alone, also when Farhelm's record of starting the terminal is missing. It also names the
  accepted gap: if what answers there now is a shell tab, its shell keeps running after the session is gone (2026-12-22,
  rule review).
- Add `"crates/farhelm-supervisor/src/checkouts/trash"` to `depends` in
  `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` (manifest honesty fix caught in spec review).
- Add a regression test in `crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs` proving Delete ends the
  adopted process and leaves a replacement process at the socket untouched after a failed re-adoption. Use a real host
  (`tests::host_supervisor`, `R-A91E5`) for the adopted process; a stand-in can serve as the replacement. If a real host
  is impractical there, put the case beside `delete_ends_the_adopted_host_and_never_one_that_replaced_it` in
  `crates/farhelm/tests/e2e/host_terminals.rs`. Add the test to `enforced_by` of `R-FYA95` and `R-MARCS` (2026-12-22,
  rule review).
- Add a test in `crates/farhelm/tests/e2e/host_terminals.rs` that a no-tabs Delete ends a hung session after a failed
  reconnect (2026-12-22, second planning page): suspend a session's real host, wait until a reconnect has failed (the
  session's terminal reads as a placeholder that kept its adopted process), and delete with the guard
  `DeleteGuard::for_session` picks for the listed row. The session goes and its host process has ended. It must fail at
  the PR's base. Add it to `enforced_by` of `R-9BG71` and `R-NNGTQ`. A stand-in host doesn't work here, since its
  process is the test runner and can't be ended. Suspending a host may not drop its connection, so the test has to
  provoke the failed reconnect, with the re-adoption task running (2026-12-22, rule review).
- Log a `DECISION` about a shell tab marked gone because its socket file is missing (`probe_readopted_tab` in
  `host_tabs.rs`, the `None` arm) (2026-12-22, rule review). Today Delete settles that tab's record, which looks for a
  live process, and a guarded Delete can refuse. With this change the tab counts as neither open nor unreadable, so a
  no-tabs Delete ends its adopted process.
- Remove `review_feedback_queue/trailing-readoption-placeholder-drops-adopted-process.md` and its entry in
  `review_feedback_queue/INDEX.md` in the same PR.
- Also remove `review_feedback_queue/trailing-readoption-retry-locks-out-notabs-delete.md` and its entry in
  `review_feedback_queue/INDEX.md` in the same PR, since this fixes it (2026-12-22, second planning page). It has no
  `TRIAGE_OUTCOMES.md` entry.
- Narrow `review_feedback_queue/trailing-manifests-omit-grok-and-delete-consent.md` and
  `review_feedback_queue/trailing-hosts-terminal-split-omits-depends-and-implements.md`, and their `INDEX.md` entries,
  by dropping the `destructive-consent` part for the manifests this PR changes (2026-12-22, rule review). Everything
  else in them stays, `sessions-delete` included. Neither has a `TRIAGE_OUTCOMES.md` entry.
- Move the `## trailing-readoption-placeholder-drops-adopted-process.md` entry from `TRIAGE_OUTCOMES.md` to the end of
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
  `plans/.agents/executing.md`, "Executing one plan", step 10. The lines added by what is marked (2026-12-22, second
  planning page) or (2026-12-22, rule review) don't count towards the gate: that day the maintainer asked for plans to
  be gated by unexpected complexity, not by a line count.

## Decisions already made

### Maintainer request and recorded decisions

- Triage outcome `trailing-readoption-placeholder-drops-adopted-process.md` (`fix code`, clearly-settled rule, ~100-line
  size gate).
- **Planning-page batch decisions (2026-12-22):** Schedule as its own single-outcome plan in `[pending]` state; run in
  no-workhorse mode; require a single fresh-context **opus high** per-PR review gate with the general charter below.

- **Hung sessions (2026-12-22, second planning page):** the maintainer chose that Delete and Replace of a session with
  no shell tabs, whose terminal stopped answering, go ahead: they end the process Farhelm originally connected to and
  leave whatever else answers there alone, without checking what it is. That also holds when Farhelm's record of
  starting the terminal is missing. The rejected option was to refuse when a different or unknown process answers there.
  Delete still refuses when the session shows as ended, when a shell tab can't be read, and when a restarted supervisor
  never connected to the terminal's process.

### Binding repository constraints

- `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` (`R-FYA95`, `R-DMQQK`, `R-FECXS`, `R-QNMRT`): never shut
  down or signal a replacement process renamed over a socket; keep adopted handles on verified adopted-process
  signalling.
- `crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md` (`R-5S878`): superseded hosts keeping
  `adopted_process` are still ended by verified signal.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation", and "Code rules".
- Follow `plans/AGENTS.md`, `plans/.agents/executing.md`, and `plans/.agents/outside-files.md`.

### Planner-proposed implementation choices

- Per planning review, add a 3-line `HostTerminal::is_startup_placeholder()` method rather than repeating
  `is_placeholder() && adopted_process().is_none()` at 6 call sites or changing `is_placeholder()`'s live-task contract.

## Implementation outline

Add `HostTerminal::is_startup_placeholder()` in `hosts/terminal.rs`, switch the 6 settlement/ending/sweep sites in
`service/session_hosts.rs` and `service/core/host_restart.rs` to use it, update the stale comments in
`hosts/terminal.rs`, `service/teardown.rs`, `service/session_hosts.rs` and `service/core.rs`, change `R-6EKEX`,
`R-NNGTQ`, `R-9BG71`, `R-MARCS`, `R-JTD92`, `R-EEMBV` and the manifests, and add the two tests.

### Planned paths

- `crates/farhelm-supervisor/src/hosts/terminal.rs`
- `crates/farhelm-supervisor/src/service/session_hosts.rs`
- `crates/farhelm-supervisor/src/service/core/host_restart.rs`
- `crates/farhelm-supervisor/src/service/teardown.rs`
- `crates/farhelm-supervisor/src/service/core.rs` (comments only)
- `crates/farhelm/tests/e2e/host_terminals.rs`
- `CONTRACT/destructive-consent.md`
- `spec-lore/HISTORY.md`
- `crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs`
- `crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md`
- `crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md`
- `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`
- `spec-lore/crates/farhelm-supervisor/src/service/core/host_handover/HISTORY.md`
- `spec-lore/crates/farhelm-supervisor/src/hosts/HISTORY.md`
- `spec-lore/crates/farhelm-supervisor/src/service/sweep/HISTORY.md`
- the queue files and `INDEX.md` named under `### Acceptance criteria`

### Planned PR

1. **`plan/readoption-placeholder-adopted-process/01-readoption-adopted-process`** — implements
   `## trailing-readoption-placeholder-drops-adopted-process.md` (`fix code`), including any listed
   spec/manifest/history updates, regression tests, queue removal, `TRIAGE_OUTCOMES.md` graduation to
   `TRIAGE_OUTCOMES_ARCHIVE.md`, and changelog fragment (if required).

### Validation

- Run targeted supervisor tests in `host_terminals`, and the `host_terminals::` end-to-end tests, via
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
`cargo xtask records path plan/readoption-placeholder-adopted-process` (`plans/.agents/outside-files.md`, "Files outside
the repository") and invoke the `agent-resumeable` skill on `log.md` in that directory. If `log.md` already exists or
open `plan/readoption-placeholder-adopted-process/*` PRs exist on GitHub, read the entire log and open PRs and run step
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
`farhelm-plan-readoption-placeholder-adopted-process-watchdog.json` in the parent directory of the executing checkout
(derived per `scode-build-goal`, "Placing the files" — never inside the `plan/readoption-placeholder-adopted-process`
record directory). Watch the executing checkout root, the home directory, `/tmp`, the parent directory holding the
status file, the executing session's scratch directory, and any worktree or build directory created on another
filesystem, at a 60-second interval with default alert thresholds. Verify delivery on throwaway scratch files first; use
Claude Code's Monitor pair, Codex's `skillette-codex-wake-on-exit` pair, or the documented fallback when neither is
available; run `watchdog check` before launches and at boundaries; act on `ALERT`/`WORSE`/`STALE`/`ERROR` as
`scode-build-goal` requires; and stop owned monitors when closing the plan.

### PR discipline

Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan" (steps 6, 8, 9, and 11). Base the PR
on `main@origin` (or on the plan's own open PR when resuming; never another plan's PRs; do not rebase onto `main@origin`
mid-run or before delivery). Use bookmark `plan/readoption-placeholder-adopted-process/01-readoption-adopted-process`.
Keep the PR a draft — never mark it ready and never merge. Restructure/amend the PR in place rather than stacking fixup
commits on top. Before every push of a bookmark, confirm `queue status` still shows your claim id and push
`plan/readoption-placeholder-adopted-process` and `executor` records first (`plans/.agents/outside-files.md`, "When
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

Record consequential implementation choices in `plan/readoption-placeholder-adopted-process`'s `log.md` with a scannable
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

The goal is achieved when draft PR `plan/readoption-placeholder-adopted-process/01-readoption-adopted-process` exists on
GitHub, satisfies all acceptance criteria and the latest `## Decisions` entry (if any), passes its **opus high** review
gate, passes its combined step-8/step-11 spec-compliance review (and step-11 user-facing text review if user-visible
text changed), and passes targeted validation. Delivering the report is the executor's closing step
(`plans/.agents/executing.md`, step 11), not part of the goal.

## Spec compliance

**Planned routing command:**

```sh
python3 -B scripts/spec-for crates/farhelm-supervisor/src/hosts/terminal.rs crates/farhelm-supervisor/src/service/session_hosts.rs crates/farhelm-supervisor/src/service/core/host_restart.rs crates/farhelm-supervisor/src/service/teardown.rs crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md crates/farhelm-supervisor/src/service/sweep/CONTRACT.md crates/farhelm-supervisor/src/service/core.rs CONTRACT/destructive-consent.md
```

### Must honor

- `R-FYA95`, `R-DMQQK`, `R-FECXS`, `R-QNMRT`, `R-JTD92`, `R-EEMBV`, `R-GPRZM`, `R-JGQCF` (`service/sweep/CONTRACT.md`),
  `R-E9QT5` (`sweep/INTERNALS.md`), `R-KQHJK`, `R-NJAEC`, `R-4ZJMK` (`hosts/terminal/CONTRACT.md`), `R-5S878`
  (`host_launch/INTERNALS.md`): Apart from the edits below, adopted processes are signalled via verified identity;
  startup placeholders with no adopted process settle via launch record/tag.

- `R-9BG71` (`CONTRACT/destructive-consent.md`) apart from its edits below, `R-MSEN9`, `R-F64VS`, `R-4DGJ9`: every other
  refusal of a guarded Delete stays (2026-12-22, second planning page).

### Must change

**`R-9BG71`** (`CONTRACT/destructive-consent.md`, detail) — _approved word for word by the maintainer (2026-12-22,
second planning page)_:

- **Current, end of the paragraph that starts "A Delete or Replace that showed no open terminal tabs":**
  `A warning that explicitly covers all tabs still covers them.`
- **New:** the same, followed by
  `When the request may stop the agent, the session's own main terminal not answering doesn't refuse it, as long as the supervisor still knows which process it connected to there. That process is ended, and any other now serving the terminal is left alone (R-NNGTQ, R-FYA95).`
- **Current, confirmed word for word on 2026-12-13:**
  `Foreign session tags, unreadable or corrupt launch records, refused socket directories, unreadable recorded hosts, and open terminal tabs still refuse before teardown.`
- **New:**
  `Foreign session tags, unreadable or corrupt launch records, refused socket directories, unreadable recorded hosts (except the session's own main terminal when the request may stop the agent, as above), and open terminal tabs still refuse before teardown.`

And in the summary, _follows from the approved detail_ (2026-12-22, rule review):

- **Current summary ending:** `(warnings and Restart exception in detail).`
- **New:** `(warnings, the unanswering main terminal and the Restart exception in detail).`

**`R-6EKEX`** (`crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md`, summary & detail para 2) —
_approved word for word by the maintainer (2026-12-22, second planning page)_:

- **Current summary:**
  `A host that may run but cannot be used is never treated as gone. Its unavailable handle records nothing durable, lists an unsettled session as unknown and makes verbs refuse. A no-tabs Delete checks a main placeholder's socket afresh (Delete rules in R-NNGTQ).`
- **Proposed summary:**
  `A host that may run but cannot be used is never treated as gone. Its unavailable handle records nothing durable, lists an unsettled session as unknown and makes verbs refuse. A no-tabs Delete checks a main startup placeholder's socket afresh (Delete rules in R-NNGTQ).`
- **Current detail para 2:**
  `R-NNGTQ allows an unconditional Delete to end the host. A Delete requiring only that no tabs be open can end an unreadable main terminal through its adopted runtime and pinned host identity. For a main placeholder after reload or a failed retry, that Delete must settle its socket (R-DMQQK). A live tab there or an unreadable host still refuses, even if the placeholder kept a process identity.`
- **Proposed detail para 2:**
  `R-NNGTQ allows an unconditional Delete to end the host. A Delete requiring only that no tabs be open can end an unreadable main terminal through its pinned host process identity from adoption (including a handle kept after a failed re-adoption retry). For a main startup placeholder with no adopted process identity, that Delete must settle its socket afresh (R-DMQQK); a live tab there or an unreadable host still refuses.`

**`R-NNGTQ`** (`crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md`, detail paras 3–4) — _approved word for word
by the maintainer (2026-12-22, second planning page)_:

- **Current detail paras 3–4:**
  `A Delete requiring only that no tabs be open has permission to stop the agent. It can end an unreadable main terminal if the supervisor still holds its runtime and the host process identity pinned at adoption. The supervisor must check the pinned child (R-KQHJK) and confirm the adopted host ended.`
  /
  `A main placeholder can be unavailable even when its host now answers. For that same Delete, settle the socket (R-DMQQK). It must be gone or answer with a tag naming the session. Count a tab-role host as an open tab (crates/farhelm-supervisor/src/service/sweep/CONTRACT.md, R-FECXS) and keep the checked connection through shutdown (R-QNMRT, R-FYA95). A pin retained after a failed retry alone cannot identify the current peer.`
- **Proposed detail paras 3–4:**
  `A Delete requiring only that no tabs be open has permission to stop the agent. It can end an unreadable main terminal if the supervisor holds the host process identity pinned at adoption (whether on its runtime or on a handle kept after a failed re-adoption retry). The supervisor must check the pinned child (R-KQHJK) and confirm the adopted host ended without probing or signalling whatever now serves the socket (R-FYA95).`
  /
  `A main startup placeholder (no adopted process identity) can be unavailable even when its host now answers. For that same Delete, settle its socket afresh (R-DMQQK). It must be gone or answer with a tag naming the session. Count a tab-role host as an open tab (crates/farhelm-supervisor/src/service/sweep/CONTRACT.md, R-FECXS) and keep the checked connection through shutdown (R-QNMRT, R-FYA95).`

And its closing paragraph, _follows from the second page's "go ahead" answer; wording approved by the maintainer on the
third page_ (2026-12-22, rule review):

- **Current:**
  `In both cases the supervisor must establish that no tabs are open. An unreadable tab or an unreadable recorded host still refuses (R-JTD92).`
- **New:**
  `In both cases the supervisor must establish that no tabs are open, except that it doesn't check what now serves the socket of a main terminal it adopted: if that is a shell tab, its shell keeps running after the session is gone (accepted gap). An unreadable tab, or an unreadable recorded host other than that adopted main terminal, still refuses (R-JTD92).`

**`R-MARCS`** (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`, summary & detail) — _follows from `R-FYA95`
and the approved `R-NNGTQ` text_ (2026-12-22, rule review):

- **Current summary:**
  `Delete settles every record whose socket no runtime holds, all at once, as a retried create does: first stage waited for then ended by the verified signal.`
- **New summary:** the same, followed by `A handle that kept its adopted process counts as a runtime here (detail).`
- **Detail, new last paragraph (before `enforced_by`):**
  `A handle that kept the process its runtime adopted after a failed reconnect counts as the runtime holding its socket, here and wherever this contract speaks of a host no runtime holds. Its record is not settled, whatever serves the socket now is neither read nor judged (R-EEMBV, R-JTD92), and only the adopted process is ended (R-FYA95). Whether a guarded Delete may go ahead over it is decided by R-NNGTQ for the main terminal and R-FECXS for a tab.`

**`R-JTD92`** and **`R-EEMBV`** (same file, summaries) — _follow from the approved behavior_ (2026-12-22, rule review).
Only the start of each changes:

- **Current `R-JTD92` start:** `Unusable recorded hosts refuse guarded Delete`
- **New:** `Unusable recorded hosts no runtime holds (R-MARCS) refuse guarded Delete`
- **Current `R-EEMBV` start:** `A recorded socket serving a host whose tag names anything else,`
- **New:** `A recorded socket no runtime holds (R-MARCS) serving a host whose tag names anything else,`

**Manifest fix (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`)**: Add
`"crates/farhelm-supervisor/src/checkouts/trash"` to `depends`.

**Manifests that now carry `R-9BG71` (2026-12-22, second planning page):** add `implements_rules = ["R-9BG71"]` to
`crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md` and
`crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md`, whose `R-NNGTQ` and `R-6EKEX` say when a guarded
Delete may go ahead.

### Concern answers

- Root triggers: `R-6D400`, `R-QMPWJ` **Yes** (affects adopted terminal host teardown without changing host wire
  protocol; opened `hosts/terminal/CONTRACT.md`, `service/sweep/CONTRACT.md`, `crates/terminal-host/SPEC.md`);
  `R-3BX7G`, `R-RDJKN`, `R-ZM4W8`, `R-C5698` **No**.
- Path-independent checklist: trust/destructive action **Yes** (protects unrelated processes renamed over a socket
  during Delete/Restart, and lets a no-tabs Delete or Replace end a hung session's own process, approved by the
  maintainer (2026-12-22, second planning page); opened `CONTRACT/destructive-consent.md`, `service/sweep/CONTRACT.md`,
  `CONTRACT/process-cleanup.md`, `CONTRACT/sessions-delete.md`); all others **No**.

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

## Decisions

### 2026-12-22: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-22 (claim ae41c6).
>
> ### The question
>
> The fix for this plan is finished, but it is larger than the plan allows without asking. The plan says to stop at
> about 100 lines, leaving out the parts you approved on 2026-12-22. What does count comes to about 300 added lines,
> most of them tests. Is it all right to land it at that size?
>
> The fix is in a draft PR ([#5983](https://github.com/scode/farhelm/pull/5983/changes)). The tests and reviews the plan
> requires are done, and every finding is fixed.
>
> ### What the fix is for
>
> Sometimes the process that holds a session's terminal hangs. Farhelm retries the connection after about a second. Once
> that retry had failed, Delete had two problems:
>
> - It forgot which process Farhelm had been connected to and went by whatever answered at the terminal's address by
>   then. If another process had taken that address over, Delete could refuse because of it. Or it could end that other
>   process and leave the original one running after the session was gone.
> - For a session with no open shell tabs, every Delete and Replace from the desktop app refused for as long as the
>   terminal hung.
>
> Triage recorded the first as a code fix without asking you, because the rules already say what should happen. Because
> you weren't asked, triage set the 100-line limit, in case the fix turned out to be more than a small one. You decided
> the second during planning: Delete and Replace go ahead and end the process Farhelm originally connected to. The plan
> exempts the lines for that part from the limit.
>
> ### What was built
>
> After a failed reconnect, Farhelm still knows the process it was connected to. Delete and Replace end that process and
> leave whatever else answers there alone. The plan also covers Restart, which used to leave such a process running and
> now ends it too. If the session shows open shell tabs, Delete still asks about them first, as before.
>
> About 300 of the added lines count towards the limit:
>
> - About 230 are tests. The one triage asked for is about 160 of them, because it needs a real terminal process and a
>   second one that takes over its address. The rest cover shell tabs.
> - 42 are code. That is the whole fix. Both parts share that code, so I counted all of it.
> - About 40 are comments and rule text that the plan didn't exempt.
>
> About 300 more don't count. They are the changes to the written product rules that you approved, the record of why
> those changed, corrections to comments the fix made wrong, and an end-to-end test for the second part. About 100 old
> lines are removed.
>
> About 80 of the lines that count, most of them tests, are for a case the plan got wrong. Farhelm can lose its
> connection to a shell tab and hide it while the shell still runs. The plan expected Delete to go ahead in that case,
> because the session shows no open tabs. The rules already say Delete refuses when Farhelm can't be sure that no tabs
> are open, so I kept that refusal. It is normally over in seconds: Farhelm checks for such tabs every two seconds and
> ends them on its own, whether or not the session's terminal hangs.
>
> ### Options
>
> 1. **Land it as it is (recommended).** The code is small, and most of the size is tests. This also accepts that Delete
>    still refuses, normally for a few seconds, over a shell tab Farhelm has hidden while its shell still runs.
> 2. **Shrink it.** Leaving out the shell tab tests and trimming comments would save perhaps 100 lines. That still
>    leaves about 200, since the one test triage required is about 160 lines by itself, and the refusal over a hidden
>    tab would no longer be tested.
> 3. **Drop it.** Both problems above stay, and Restart keeps leaving the hung process running.
>
> With option 1, nothing is left to build and the next step is to deliver.

The maintainer's answer:

The landing monitor answered this on the maintainer's behalf, under the standing instruction to answer blocks that are
not huge.

- **Size: deliver it as it is (option 1).** The fix itself is 42 lines of code. Most of the rest is tests, and the
  largest is the one triage asked for. A smaller version would still be over the limit and would test less.
- **Hidden shell tabs: Delete keeps refusing.** When Farhelm has lost its connection to a shell tab and hidden it while
  its shell may still run, a Delete that says there are no open tabs is still refused until Farhelm has made sure. That
  is what the rules already say, it is normally over in seconds, and going ahead could end a shell nobody was asked
  about. This replaces what the plan expected for that case.

Nothing is left to build for this answer: deliver the plan. If the maintainer changes their mind later, that is a
follow-up, not a reason to stop the plan.
