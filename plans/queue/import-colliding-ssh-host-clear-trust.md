# Clear Grants, Credentials, and Tunnels on Colliding Imported SSH Hosts

Clear all five *_without_asking grants, credentials_json, and tunnels_json whenever an imported SSH host matches
local_identity, exclude them from inspection/import counts, and update R-YQD2C, R-1Z8ZE, R-D49ES, and R-CC2S1.

## Goal

Execute the recorded triage outcome `## trailing-import-colliding-ssh-host-keeps-grants-and-creds.md` (`fix spec+code`)
in `TRIAGE_OUTCOMES.md` following `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": build
one reviewable commit, bookmark `plan/import-colliding-ssh-host-clear-trust/01-colliding-ssh-host-trust`, and draft PR
on `scode/farhelm`.

`apply_contents` (`crates/farhelm-helm/src/store/config_bundle.rs`) strips `host_identity` when an imported SSH host
matches `local_identity`, yet retains its five `*_without_asking` permission grants, `credentials_json`, and
`tunnels_json` on the now-unpinned row. Share one colliding-host predicate between `LoadedConfigBundle::counts` and
`apply_contents`, clear all three trust fields on colliding rows, ensure inspection and import counts reflect only what
will actually be installed, and update `R-YQD2C`, `R-1Z8ZE`, `R-D49ES`, and `R-CC2S1`.

### Acceptance criteria

- Share a single colliding-host predicate (e.g., `BundleSshHost::collides_with(local_identity)`) between
  `LoadedConfigBundle::counts(local_identity)` and `apply_contents` in `crates/farhelm-helm/src/store/config_bundle.rs`,
  and read `local_identity` from `helm.db` alongside `destination_blockers` in `inspect_config_bundle` so it passes
  `local_identity.as_deref()` into `loaded.counts(...)`.
- When an imported SSH host collides with `local_identity`, clear its `host_identity`, all five `*_without_asking`
  permission grants, `credentials_json` (to `NULL`, `R-KYHFQ`), and `tunnels_json` (to `NULL`, `R-GRY51`), and exclude
  its cleared tunnels from `ConfigBundleCounts` on both inspection and import.
- Update the stale inline comment at `config_bundle.rs:2813-2815` and `ConfigBundleCounts` doc comment.
- Update `R-YQD2C` (`crates/farhelm-helm/src/store/CONTRACT.md`), `R-1Z8ZE`
  (`crates/farhelm-proto/src/gui_api/CONTRACT.md`), `R-D49ES` (`CONTRACT/destructive-consent.md`), and `R-CC2S1`
  (`CONTRACT/durability-and-upgrades.md`, per `R-4DGJ9`), plus dated `R-SMCM7` entries in `spec-lore/HISTORY.md`,
  `store/HISTORY.md`, and `farhelm-proto/HISTORY.md`.
- Add unit tests in `config_bundle.rs` (and `config_routes_tests.rs`) covering colliding SSH hosts carrying grants,
  credentials, and outbound tunnels — including a bundle whose only tunnels belong to a colliding host.
- Remove `review_feedback_queue/trailing-import-colliding-ssh-host-keeps-grants-and-creds.md` and its entry in
  `review_feedback_queue/INDEX.md` in the same PR.
- Move the `## trailing-import-colliding-ssh-host-keeps-grants-and-creds.md` entry from `TRIAGE_OUTCOMES.md` to the end
  of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final `Execution:` field recording the commit/bookmark and PR URL in the same
  PR (`review_feedback_queue/AGENTS.md`, "Lifecycle").
- Leave a changelog fragment under `releasing/changelog.d/` when required by `AGENTS.md`, "Changelog fragments"
  (describing what the PR built, and noting any departure from `## Release note` in its context paragraphs per
  `plans/.agents/executing.md`, "Executing one plan", step 8).
- Never edit `plans/`, user-facing docs under `website/src/content/docs/` (except `custom-agent-contract.md` when
  applicable, which is not touched here), or `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit
  docs pages").

## Decisions already made

### Maintainer request and recorded decisions

- Triage outcome `trailing-import-colliding-ssh-host-keeps-grants-and-creds.md` (Q8, `fix spec+code`).
- **Planning-page batch decisions (2026-12-22):** Schedule as its own single-outcome plan in `[pending]` state; run in
  no-workhorse mode; require a single fresh-context **opus high** per-PR review gate with the general charter below.

### Binding repository constraints

- `INTERNALS.md` (`R-4DGJ9`, `R-SMCM7`, `R-RVEBF`): reconcile `R-CC2S1` alongside `R-YQD2C`, `R-1Z8ZE`, and `R-D49ES`;
  keep import mutations in one FULL-sync transaction (`R-7D4YH`).
- `crates/farhelm-helm/src/store/CONTRACT.md` (`R-KYHFQ`, `R-GRY51`): cleared JSON columns must be SQL `NULL` to satisfy
  column CHECK constraints.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation", and "Code rules".
- Follow `plans/AGENTS.md`, `plans/.agents/executing.md`, and `plans/.agents/outside-files.md`.

### Planner-proposed implementation choices

- Per planning review, share one `BundleSshHost::collides_with(local_identity)` predicate between `counts` and
  `apply_contents` so inspection counts, import counts, and cleared fields can never drift.

## Implementation outline

Add `BundleSshHost::collides_with(local_identity)` in `crates/farhelm-helm/src/store/config_bundle.rs`, pass
`local_identity` into `counts`, clear all five grants + `credentials_json` + `tunnels_json` in `apply_contents`, update
`R-YQD2C`, `R-1Z8ZE`, `R-D49ES`, `R-CC2S1`, and `HISTORY.md`, and add tests.

### Planned paths

- `crates/farhelm-helm/src/store/config_bundle.rs`
- `crates/farhelm-helm/src/config_routes_tests.rs`
- `crates/farhelm-proto/src/gui_api/config_bundle.rs`
- `crates/farhelm-helm/src/store/CONTRACT.md`
- `crates/farhelm-proto/src/gui_api/CONTRACT.md`
- `CONTRACT/destructive-consent.md`
- `CONTRACT/durability-and-upgrades.md`
- `spec-lore/HISTORY.md`
- `spec-lore/crates/farhelm-helm/src/store/HISTORY.md`
- `spec-lore/crates/farhelm-proto/HISTORY.md`

### Planned PR

1. **`plan/import-colliding-ssh-host-clear-trust/01-colliding-ssh-host-trust`** — implements
   `## trailing-import-colliding-ssh-host-keeps-grants-and-creds.md` (`fix spec+code`), including any listed
   spec/manifest/history updates, regression tests, queue removal, `TRIAGE_OUTCOMES.md` graduation to
   `TRIAGE_OUTCOMES_ARCHIVE.md`, and changelog fragment (if required).

### Validation

- Run targeted tests in `farhelm-helm` (`config_bundle`, `config_routes_tests`) via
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
`cargo xtask records path plan/import-colliding-ssh-host-clear-trust` (`plans/.agents/outside-files.md`, "Files outside
the repository") and invoke the `agent-resumeable` skill on `log.md` in that directory. If `log.md` already exists or
open `plan/import-colliding-ssh-host-clear-trust/*` PRs exist on GitHub, read the entire log and open PRs and run step 7
of `plans/.agents/executing.md`, "Executing one plan" (including its mandatory resume-check sub-agent) before changing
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
`farhelm-plan-import-colliding-ssh-host-clear-trust-watchdog.json` in the parent directory of the executing checkout
(derived per `scode-build-goal`, "Placing the files" — never inside the `plan/import-colliding-ssh-host-clear-trust`
record directory). Watch the executing checkout root, the home directory, `/tmp`, the parent directory holding the
status file, the executing session's scratch directory, and any worktree or build directory created on another
filesystem, at a 60-second interval with default alert thresholds. Verify delivery on throwaway scratch files first; use
Claude Code's Monitor pair, Codex's `skillette-codex-wake-on-exit` pair, or the documented fallback when neither is
available; run `watchdog check` before launches and at boundaries; act on `ALERT`/`WORSE`/`STALE`/`ERROR` as
`scode-build-goal` requires; and stop owned monitors when closing the plan.

### PR discipline

Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan" (steps 6, 8, 9, and 11). Base the PR
on `main@origin` (or on the plan's own open PR when resuming; never another plan's PRs; do not rebase onto `main@origin`
mid-run or before delivery). Use bookmark `plan/import-colliding-ssh-host-clear-trust/01-colliding-ssh-host-trust`. Keep
the PR a draft — never mark it ready and never merge. Restructure/amend the PR in place rather than stacking fixup
commits on top. Before every push of a bookmark, confirm `queue status` still shows your claim id and push
`plan/import-colliding-ssh-host-clear-trust` and `executor` records first (`plans/.agents/outside-files.md`, "When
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

Record consequential implementation choices in `plan/import-colliding-ssh-host-clear-trust`'s `log.md` with a scannable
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

The goal is achieved when draft PR `plan/import-colliding-ssh-host-clear-trust/01-colliding-ssh-host-trust` exists on
GitHub, satisfies all acceptance criteria and the latest `## Decisions` entry (if any), passes its **opus high** review
gate, passes its combined step-8/step-11 spec-compliance review (and step-11 user-facing text review if user-visible
text changed), and passes targeted validation. Delivering the report is the executor's closing step
(`plans/.agents/executing.md`, step 11), not part of the goal.

## Spec compliance

**Planned routing command:**

```sh
python3 -B scripts/spec-for crates/farhelm-helm/src/store/config_bundle.rs crates/farhelm-helm/src/store/CONTRACT.md crates/farhelm-proto/src/gui_api/CONTRACT.md CONTRACT/destructive-consent.md CONTRACT/durability-and-upgrades.md
```

### Must honor

- `R-7D4YH`, `R-KYHFQ`, `R-GRY51` (`store/CONTRACT.md`) & `R-3F6RH` (`store/INTERNALS.md`): Single FULL-sync
  transaction; cleared `credentials_json`/`tunnels_json` are `NULL`.
- `R-DP4DG` (`CONTRACT/security.md`): No outbound tunnels installed on unpinned colliding hosts.
- `R-4DGJ9`, `R-SMCM7` (`INTERNALS.md`): Reconcile `R-CC2S1` alongside `R-D49ES`, `R-YQD2C`, and `R-1Z8ZE`.

### Must change

**`R-YQD2C`** (`crates/farhelm-helm/src/store/CONTRACT.md`, summary + detail) — _follows directly from Q8 (plus
`spec-lore/crates/farhelm-helm/src/store/HISTORY.md` `R-SMCM7` entry)_:

- **Current summary:**
  `An import replaces portable configuration, including validated ordinary SSH host outbound tunnels, in one transaction, keeping this installation's identity, own host and its grants, and per-install state except tunnel consent, which it resets; environment hosts, recipe artifacts or live work block it (detail).`
- **Proposed summary:**
  `An import replaces portable configuration, including validated ordinary SSH host outbound tunnels, in one transaction, keeping this installation's identity, own host and its grants, and per-install state except tunnel consent, which it resets; an imported SSH host matching this machine's identity arrives unpinned with its permission grants, credential choices and outbound tunnels cleared; environment hosts, recipe artifacts or live work block it (detail).`
- **Current detail (relevant sentences in paras 1–2):**
  `Imported SSH hosts get new entry UUIDs and keep their identities, except one equal to this machine's, which arrives without one.`
  ...
  `Imported ordinary SSH hosts take the bundle's validated tunnel lists (R-GTD84). A bundle without any clears the destination's ordinary SSH host tunnels. The counts for inspection and import come from those same lists (R-1Z8ZE).`
- **Proposed detail (replace those sentences in paras 1–2):**
  `Imported SSH hosts get new entry UUIDs and keep their identities, except one whose identity equals this machine's, which arrives without its identity and with all five permission grants, its saved credential choices (NULL, R-KYHFQ), and its outbound tunnels (NULL, R-GRY51) cleared.`
  ...
  `Imported ordinary SSH hosts that do not collide with this machine's identity take the bundle's validated tunnel lists (R-GTD84); a colliding row installs none. A bundle with no installable SSH host tunnels clears the destination's ordinary SSH host tunnels. The counts for inspection and import come from the lists that will actually be installed, excluding any cleared on a colliding row (R-1Z8ZE).`

**`R-1Z8ZE`** (`crates/farhelm-proto/src/gui_api/CONTRACT.md`, summary + detail para 3) — _follows directly from Q8_:

- **Summary:** Replace
  `Inspection and import count tunnels and affected hosts from the database (wire defaults in detail).` with
  `Inspection and import count only the tunnels and affected hosts that will be installed, excluding SSH hosts whose identity matches this machine's (wire defaults in detail).`
- **Detail para 3:** Replace
  `In ConfigBundleCounts, ssh_host_tunnels counts the mappings and ssh_hosts_with_tunnels counts ordinary SSH hosts with at least one mapping. Both default to zero on decode. Inspection and import derive them from the validated bundle database, so neither the manifest nor its layout version changes (R-X423Y).`
  with
  `In ConfigBundleCounts, ssh_host_tunnels counts the mappings and ssh_hosts_with_tunnels counts ordinary SSH hosts with at least one mapping that will be installed (excluding any imported SSH host whose identity matches this machine's, whose tunnels are cleared per R-YQD2C). Both default to zero on decode. Inspection and import derive them from the validated bundle database and this machine's current local identity, so neither the manifest nor its layout version changes (R-X423Y).`

**`R-D49ES`** (`CONTRACT/destructive-consent.md`, detail para 2; summary unchanged) — _follows directly from Q8 (plus
dated `spec-lore/HISTORY.md` `R-SMCM7` entry)_:

- **Current detail (para 2):**
  `If the bundle includes outbound tunnels for ordinary SSH hosts, the question gives the tunnel and host counts and explains that the imported hosts can reach those local services once connected. If it includes none, the question warns that importing clears any outbound tunnels configured on this Farhelm's ordinary SSH hosts.`
- **Proposed detail (para 2):**
  `If the import will install outbound tunnels on ordinary SSH hosts (excluding any host whose identity matches this machine and whose tunnels are cleared on import, R-YQD2C), the question gives those tunnel and host counts and explains that the imported hosts can reach those local services once connected. If it will install none, the question warns that importing clears any outbound tunnels configured on this Farhelm's ordinary SSH hosts.`

**`R-CC2S1`** (`CONTRACT/durability-and-upgrades.md`, detail paras 2 & 4) — _reconciliation under `R-4DGJ9` following
Q8_:

- **Detail para 2:** Replace
  `A confirmed import takes the file's validated mappings with the SSH hosts. Importing a file that carries none, including an older file without the setting, clears any ordinary SSH host outbound tunnels on this helm.`
  with
  `A confirmed import takes the file's validated mappings with non-colliding SSH hosts (an imported SSH host whose identity matches this machine's loses its outbound tunnels along with its identity, grants and saved credential choices, R-YQD2C). Importing a file that installs no SSH host outbound tunnels, including an older file without the setting or one whose only tunnels belonged to a colliding host, clears any ordinary SSH host outbound tunnels on this helm.`
- **Detail para 4:** After `and every other ordinary SSH host is replaced by the file's`, append
  `(an imported SSH host whose identity matches this machine's arrives without its identity, permission grants, saved credential choices or outbound tunnels, R-YQD2C).`

### Concern answers

- Root triggers: `R-ZM4W8` **Yes** (changes what imported colliding SSH rows retain in `helm.db`; opened
  `store/CONTRACT.md`, `CONTRACT/durability-and-upgrades.md`); `R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-QMPWJ`, `R-C5698`
  **No**.
- Path-independent checklist: wire/persisted semantics **Yes** (changes `ConfigBundleCounts` wire semantics in `R-1Z8ZE`
  and persisted colliding SSH host fields in `helm.db`; opened `gui_api/CONTRACT.md`, `store/CONTRACT.md`,
  `CONTRACT/durability-and-upgrades.md`); trust/destructive action **Yes** (prevents trust/credential/tunnel leakage
  onto unpinned SSH hosts; opened `CONTRACT/destructive-consent.md`, `CONTRACT/security.md`, `store/CONTRACT.md`,
  `CONTRACT/durability-and-upgrades.md`); all others **No**.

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
