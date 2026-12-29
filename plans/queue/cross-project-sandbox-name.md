# Reduce Tensorlake sandbox name collisions with a longer random suffix

Execute triage outcome `cross-project-pending-host-name.md` per `review_feedback_queue/.agents/execute-outcomes.md`:
lengthen the random hex suffix in generated Tensorlake sandbox names (shared by standalone host sandboxes and
session-owned environments) from 4 to 12 lowercase hex characters while trimming the readable slug cap to stay within
Tensorlake's 63-byte name limit, keep same-project API key rotation working on name-based recovery, record the naming
guarantee in `crates/farhelm-helm/src/tensorlake/INTERNALS.md` (`R-GHBEP`) and
`spec-lore/crates/farhelm-helm/src/tensorlake/HISTORY.md`, and add regression tests.

## Checkout

This goal runs in the checkout the executing session starts in, which must be a checkout of `scode/farhelm`. The
checkout is the nearest Git worktree or jj workspace containing the session's working directory (a `.git` file counts as
well as a `.git` directory); never fall back to an enclosing checkout if the nearest one fails.

Your first action is to verify that at least one remote of that nearest checkout points to `scode/farhelm`, comparing
host, owner, and repository name (SSH and HTTPS URLs match, with or without `.git`). If not, stop before the resume
protocol, write nothing (including the working log), and report that this goal must start from a checkout of
`scode/farhelm`.

Every project path in this file is relative to the executing checkout's root.

## Resume protocol

Right after confirming the checkout, resolve this plan's working log by running
`cargo xtask records path plan/cross-project-sandbox-name` (`plans/.agents/outside-files.md`, "Files outside the
repository"): `log.md` in the directory that command prints is the working log, and `notes/` beside it holds artifacts
for later claimers. Invoke the `agent-resumeable` skill anchored at that resolved `log.md` path.

If `log.md` already exists or open `plan/cross-project-sandbox-name/*` PRs exist on GitHub, read the entire log, the
open PRs, and any `## Decisions` section on this plan file, cross-check against GitHub and VCS state (GitHub is
authoritative for what was pushed), and resume from where the earlier run left off per `plans/.agents/executing.md`,
"Executing one plan", step 7. If neither `log.md` nor open plan PRs exist, this is a fresh start. Push records before
every GitHub-mutating step per `plans/.agents/outside-files.md`, "When records are pushed", and
`plans/.agents/executing.md`, "Executing one plan", step 9.

## Execution mode

This plan runs in explicit **no-workhorse mode** (settled by the maintainer on 2026-12-29):

- Do not delegate any unit of your own decomposition to a weaker model or lower effort than your own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when this run starts, this explicit `no-workhorse` choice is the maintainer's instruction to stop it
  immediately before continuing.
- Sub-agents at your own model and effort are allowed and worth considering when independent work can finish sooner
  without costing quality, at your judgment. Concurrent writers that might conflict may use separate Git worktrees or jj
  workspaces whose results you merge back; you still own the `jjstack` stack and every PR. Launch native sub-agents with
  explicit model and effort where supported, and use `scode-harness-shellout` when a required model is not available
  natively.
- Exempt reviews and required sub-agents: the per-PR review gate keeps the exact model, effort, and charter demanded in
  the Review gate section; scope reassessment runs at your own model and effort; and every sub-agent required by
  `plans/AGENTS.md`, "Sub-agents this file requires" (the resume check, cold reads of a Blocked question or report, the
  whole-stack spec-compliance review at step 11, and — if any user-visible in-app wording changes — the holistic
  user-facing text review) is exempt from any delegation ban and never routed through galaxy-brain.

## Resource watchdog

Start the `scode-build-goal` watchdog immediately after the resume protocol and before any delegation, and keep it
running for the rest of the run. Never write a custom watchdog.

- **Script and status file:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath`
  at run time. Put the status file at `farhelm-plan-cross-project-sandbox-name-watchdog.json` in the parent directory of
  the executing checkout, derived per `scode-build-goal`, "Placing the files" (walk up from `$PWD` to the outermost
  `.git`/`.jj` checkout without resolving symlinks and ignoring a home-directory dotfiles checkout, then take its parent
  directory) — never inside the `plan/cross-project-sandbox-name` record directory (`plans/.agents/outside-files.md`,
  "Files outside the repository").
- **Watched paths and thresholds:** Pass `--path` to `sample` for the executing checkout root, the user's home
  directory, the system temporary directory, the directory holding the watchdog status file, your session's scratch
  directory (`AGENTS.md`, "Agent scratch space"), and any worktree or build directory created on another filesystem
  (restart the sampler with it added). Use the 60-second interval and default alert levels (filesystem under 5 GiB free
  or under a quarter of its size for filesystems smaller than 20 GiB, or under 10% free while also under 20 GiB; memory,
  including any cgroup limit, under 10% available while also under 4 GiB).
- **Claude Code:** Run `watchdog observe --status <file>` under one Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
  Keep the two in step: whenever either is re-armed or restarted, stop the other and arm both again, observer first,
  then run `check`. An expiry notice is routine; a monitor exit is a monitoring failure.
- **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first, then `watchdog sample` as two separate
  `skillette-codex-wake-on-exit` runs (`skillette` skill), then run `check`. On exit 10, acknowledge and arm a fresh
  observer; after `STALE`, also stop the hung sampler with `wake-on-exit stop`, act on any alert in its `stdout.log`,
  and arm a new sampler; then run `check` and act. (`codex exec` uses the fallback below.)
- **Verification:** Once per session before starting the real monitors, prove the mechanism on throwaway status files in
  your scratch directory with `--interval 5`: `--synthetic-alert` delivers `ALERT`, killing a sampler via its
  status-file `pid` reports an exit, and `--stall-after 2` with an observer armed first produces `STALE` within two
  sample intervals. Stop the throwaway runs afterwards.
- **Acting on it:** On `ALERT`, `WORSE`, or a failing `check`: stop launching new delegates, remove gated worktrees and
  build caches this run owns, wait for or kill the delegate most likely responsible, and resume launches only once
  `check` passes. If nothing the run owns can free enough, log the shortage as a blocker (and unclaim per
  `plans/.agents/executing.md` if disk cannot be cleared). On `STALE`, `ERROR`, monitor exit, or a failed heartbeat or
  source check: pause launches until monitoring is restored and `check` passes (kill any hung sampler before starting a
  replacement; if it dies again before writing a sample or a source stays unreadable, log a blocker and keep launches
  paused). `RECOVERED` or `FRESH` needs only `check`. Run `watchdog check --status <file>` before every new workload
  launch and at natural boundaries.
- **Fallback and lifecycle:** If the harness has neither delivery mechanism or verification fails, log that in `log.md`,
  run `watchdog sample` as a plain background process, and rely on `watchdog check` before launches and at boundaries
  (never poll on a timer or lengthen the sampling interval). Without `deno`, there is no watchdog and launches pause
  until available. Record monitor handles, status and watched paths, and delivery mechanism in `log.md` and handoff
  notes. If the status file's heartbeat is still fresh when a session starts, stop the earlier session's monitors (via
  recorded handles or the status file's `pid`) before starting yours, and run `check` before the first launch on resume.
  Stop owned monitors when the plan closes (`plans/.agents/executing.md`, step 12).

## Goal, requirement sources, and acceptance criteria

### Source 1: Maintainer request and settled decisions

From `TRIAGE_OUTCOMES.md`, section `cross-project-pending-host-name.md`:

- **Outcome:** `fix spec+code`
- **Decision:** Maintainer chose "Lengthen the random suffix (4 → 12 hex chars)" (`fix spec+code`) on 2026-12-28,
  keeping same-project key rotation working. Update the Tensorlake naming spec rule(s) if they specify suffix/slug
  length.
- **Completion criteria (verbatim):** Widen the random suffix in `sandbox_name` (`tensorlake_add.rs`, shared by host and
  session sandboxes) from 4 to 12 hex characters while trimming the readable slug cap to stay within Tensorlake's
  63-byte name limit, keep same-project key rotation working on name-based recovery, update any spec rule citing the
  suffix/slug length, and update/add tests.

Planning-page decisions settled on 2026-12-29:

- Execution mode is explicit `no-workhorse`.
- Per-PR review gate is a single fresh-context agent with the general charter on `opus` at `high` effort.
- Release note is `No release note needed.` (recorded in `## Release note` below).

### Source 2: Binding repository constraints

- Triage outcome execution and single-PR bookkeeping rules (never split `fix spec+code` across PRs):
  `review_feedback_queue/.agents/execute-outcomes.md`.
- Plan execution, no mid-run rebase, push fencing, and step 11 whole-stack reviews: `plans/.agents/executing.md` and
  `plans/AGENTS.md`.
- Tensorlake, container, security, and storage rules: `CONTRACT/tensorlake-hosts.md` (`R-B9R0S`, `R-2TZG2`, `R-2GEDF`,
  `R-ZSN74`, `R-SQ526`), `CONTRACT/environments-sandbox-sessions.md` (`R-708AY`), `CONTRACT/environments-containers.md`
  (`R-A0W0N`, `R-DBW0W`), `CONTRACT/security.md` (`R-8HR8Y`), `CONTRACT/destructive-consent.md` (`R-MSEN9`),
  `CONTRACT/hosts-ui.md` (`R-3YMM2`), `crates/farhelm-helm/src/tensorlake/INTERNALS.md` (`R-GHBEP`, `R-6ZDNE`,
  `R-06KMW`, `R-689P5`, `R-QPNYR`), `crates/farhelm-helm/src/environment/INTERNALS.md` (`R-6CG5G`), and
  `crates/farhelm-helm/src/store/CONTRACT.md` (`R-92SCR`, `R-VDPNA`).
- Structural spec validation: `python3 -B scripts/spec-for check` (`AGENTS.md`, "Tests and validation").
- Regular code and spec PRs never edit `plans/` (`plans/AGENTS.md`, "Editing rules") and never edit user-facing docs
  under `website/src/content/docs/` or `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit docs
  pages").
- Test rules and validation: `AGENTS.md`, "Tests and validation", `.agents/test-authoring.md`, `.agents/validation.md`,
  and `.agents/test-evidence.md`.

### Acceptance criteria

1. `sandbox_name` in `crates/farhelm-helm/src/provisioning/tensorlake_add.rs` produces a 12-lowercase-hex-character
   random suffix (`&uuid::Uuid::new_v4().simple().to_string()[..12]`, 48 pure random bits before the UUIDv4 version
   nibble at index 12) for both `farhelm-host-` and `farhelm-sess-` prefixes.
2. The readable slug cap in `sandbox_name` is trimmed from 40 to 32 ASCII bytes (`13`-byte prefix + `4`-byte helm tag +
   `1` hyphen + up to `32`-byte slug + `1` hyphen + `12`-byte hex suffix = at most `63` ASCII bytes, trimming trailing
   hyphens after truncation and falling back to `"host"` when empty).
3. Generated names still satisfy Tensorlake's sandbox name grammar (lowercase ASCII letters, digits, hyphens, no
   trailing hyphen, at most 63 bytes, never matching `farhelm-sbx-`) and Podman's session container name validation
   (`crates/farhelm-helm/src/store/podman.rs::validate_name`). Existing pre-upgrade 4-hex-suffix host rows and sandboxes
   remain valid and recognized.
4. Name-based recovery of an outstanding create (`crates/farhelm-helm/src/tensorlake/hosts.rs` / `reach.rs`) continues
   working across same-project API key rotation (no key-equality rejection added on `Ok(info)`).
5. `crates/farhelm-helm/src/tensorlake/INTERNALS.md` (`R-GHBEP`) is updated with the exact summary and detail wording
   listed under `## Spec compliance` below, and `spec-lore/crates/farhelm-helm/src/tensorlake/HISTORY.md` records a
   dated `## Decisions` entry for the 2026-12-28 triage decision citing `R-GHBEP`.
6. Unit tests cover:
   - `names_fit_tensorlake_grammar` in `crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs` verifying both
     `HOST_PREFIX` and `SESSION_PREFIX`, the trailing `-<12 lowercase hex>` suffix, `len() <= 63` on 300-char inputs and
     hyphen-boundary truncation (e.g., `"a".repeat(31) + "-b"`), Podman-valid characters on `farhelm-sess-` output, and
     distinct suffixes across repeated calls.
   - A targeted regression test in `crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs` covering `delete_sandbox`
     (`hosts::delete_binding` / `reach::settle`) recovering and deleting an existing sandbox from an outstanding create
     (`sandbox_id: None`, `pending_create_at: Some(...)`) by name under a rotated same-project API key (`SECOND`),
     reusing the existing `Two`, `record`, and `save_key` helpers without duplicating existing `Suspend` coverage.
7. Single-PR bookkeeping per `review_feedback_queue/.agents/execute-outcomes.md`: delete
   `review_feedback_queue/cross-project-pending-host-name.md`, remove its entry from `review_feedback_queue/INDEX.md`,
   move the `cross-project-pending-host-name.md` entry with its final `Execution:` field (change ID, bookmark, and PR
   URL) from `TRIAGE_OUTCOMES.md` to the end of `TRIAGE_OUTCOMES_ARCHIVE.md`, and add a `kind: fixed` changelog fragment
   under `releasing/changelog.d/`.

## Implementation outline (planner-proposed choices)

### Existing mechanisms reused

- `crates/farhelm-helm/src/provisioning/tensorlake_add.rs::sandbox_name` already serves both standalone Tensorlake host
  adds (`HOST_PREFIX = "farhelm-host-"`) and session-owned environments (`"farhelm-sess-"` for both Tensorlake session
  sandboxes and Podman session containers).
- `crates/farhelm-helm/src/tensorlake/orphans.rs` (`creator`, `reserved`, `known_sandboxes`), `hosts.rs`, `reach.rs`,
  and `crates/farhelm-helm/src/store/podman.rs::validate_name` do not assume a 4-hex suffix and are reused unchanged.
- Deterministic recipe machine names (`tensorlake/build.rs::{builder_name, preparer_name}`) stay separate: they must be
  deterministic per recipe for crash recovery, which is a different contract.
- Leave `crates/gui/farhelm-gui/src/hosts/identity.rs` untouched in this helm-only PR; slicing the last 4 characters of
  a 12-hex suffix still yields 4 random lowercase hex characters (`R-3YMM2`).

### Planned edits

- **`crates/farhelm-helm/src/provisioning/tensorlake_add.rs`:** Change `.min(40)` to `.min(32)` and `[..4]` to `[..12]`
  in `sandbox_name`. Update its doc comment to document the 63-byte length budget (13-byte prefix + 4-byte helm tag + 2
  hyphens + up to 32-byte slug + 12-hex random suffix) and local rationale, citing `R-GHBEP` and `R-2GEDF` without
  restating cross-cutting rules.
- **`crates/farhelm-helm/src/tensorlake/INTERNALS.md`:** Update `R-GHBEP`'s summary and detail to the exact consolidated
  wording in `## Spec compliance` ("Must change") below.
- **`spec-lore/crates/farhelm-helm/src/tensorlake/HISTORY.md`:** Append a dated `## Decisions` entry recording the
  2026-12-28 triage decision (`cross-project-pending-host-name.md`) to widen the random suffix from 4 to 12 hex
  characters (and trim the slug cap from 40 to 32 bytes) to prevent cross-project collisions under name-based recovery
  while preserving same-project API key rotation, citing `R-GHBEP`.
- **`crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs`:** Extend `names_fit_tensorlake_grammar` as specified
  in Acceptance criterion 6. Confirm no existing test asserts a 4-char suffix on live `sandbox_name(...)` output
  (hardcoded 4-hex fixture names remain valid).
- **`crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs`:** Add the targeted `delete_sandbox` same-project key
  rotation test (`sandbox_id: None`, `pending_create_at: Some(...)`, existing sandbox under rotated key `SECOND`),
  reusing `Two`, `record`, and `save_key`.

### PR slicing and validation

- **Single PR:** `plan/cross-project-sandbox-name/01-longer-sandbox-suffix`
  (`fix: lengthen random suffix in Tensorlake sandbox names`), per `review_feedback_queue/.agents/execute-outcomes.md`
  (do not split `fix spec+code`).
- **Validation** (following `AGENTS.md`, "Tests and validation", `.agents/validation.md`, `.agents/test-evidence.md`,
  and `.agents/test-authoring.md`):
  - `python3 scripts/record-test-run.py ... -- cargo nextest run -p farhelm-helm --lib -E 'test(tensorlake_add::tests::names_fit_tensorlake_grammar) | test(tensorlake::hosts_key_tests::) | test(tensorlake::orphans::) | test(store::podman::)'`
  - `cargo clippy -p farhelm-helm --all-targets -- -D warnings`
  - `python -B scripts/check-test-sleeps.py` (with the isolated interpreter per `docs/test-sleep-check.md`)
  - `python3 -B scripts/spec-for check`
  - `python3 releasing/check-changelog.py format`
  - `dprint check` on touched Markdown files; `cargo fmt --check`
  - No user-visible in-app wording changes are planned, so Step 11 user-facing text review does not apply unless
    execution changes user-visible wording.

## Scope reassessment

Before implementing a substantial departure from the outline above — or if the same component needs repeated corrective
reviews — run a fresh-context review at your own model and effort with this charter verbatim:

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
changed, why it is necessary, and which simpler alternative was ruled out). A new parser, registry, recovery protocol,
or compatibility layer, or a new mechanism overlapping an existing one, signals such a departure. A close
reuse-versus-duplication call that stays within agreed scope is a routine fork: decide it after reassessment and log it
as `DECISION`. Apply the Unattended fallback boundary for anything outside agreed scope. Keep any same-model sub-agents
to bounded units within the outline; unapproved new mechanisms are outside their task and are reported back honestly
rather than invented to satisfy completion.

## PR discipline

- Build one draft PR using the `jjstack` skill on the base set up in `plans/.agents/executing.md`, "Executing one plan",
  step 6 (`main@origin`, or this plan's own open PR when resuming — never another plan's PRs). Stay on that step-6 base
  without rebasing onto `main@origin` mid-run or before delivery.
- Use bookmark `plan/cross-project-sandbox-name/01-longer-sandbox-suffix`. Keep PRs as drafts; never mark ready, enable
  auto-merge, or merge.
- Before every push of a plan bookmark, follow `plans/.agents/executing.md`, "Executing one plan", step 9 (confirm your
  claim id via `queue status`, push `plan/cross-project-sandbox-name` and `executor` records first, push the bookmark,
  then log pushed commits).
- If the PR needs correction, restructure it in place rather than stacking a fixup PR on top (including across resumed
  runs).
- Follow `AGENTS.md`, "Conventional Commits" and "Changelog fragments", and
  `review_feedback_queue/.agents/execute-outcomes.md` (record change ID and bookmark in the archived outcome before
  creating the PR, then add the PR URL to the same change and update the PR).
- Never edit `plans/`, and never edit user-facing docs under `website/src/content/docs/` or `scripts/docs-shots/`
  (`website/AGENTS.md`, "Regular changes do not edit docs pages").

## Per-PR review gate

Before finishing the PR, run an independent review with **a single fresh-context agent with the general charter below on
`opus` at `high` effort** (explicit demand — do not substitute another model or effort). Launch natively when `opus` at
`high` effort is available as a native sub-agent, or via `scode-harness-shellout` otherwise.

Supply the reviewer with:

- The full charter below,
- The executing checkout's root (resolved at run time),
- The commit range or bookmark to review,
- The full text of `.agents/test-authoring.md` verbatim (`AGENTS.md`, "Tests and validation"), and
- A private findings file path in your scratch directory.

**Review charter:** Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong
behavior against the goal's acceptance criteria), design (whether the shape of the change fits the codebase and the
goal, and whether a simpler shape would), and idiomatic code for the languages involved. Check test changes against the
supplied `.agents/test-authoring.md` rules. Report findings to the named file, most severe first, with the file, the
quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS state.

Address every finding before marking the PR finished. Do not run a per-PR spec-compliance review at step 8
(`plans/.agents/executing.md`, "Executing one plan", step 8); the whole-stack spec-compliance review runs once at step
11.

## Decision logging

Record consequential design and implementation decisions in `log.md` as they happen with a scannable `DECISION` label
and the alternatives considered.

## Unattended fallback

Resolve routine implementation forks within the agreed scope and log consequential choices as `DECISION` with the
alternatives considered. Remove unnecessary planner-invented machinery if the agreed behavior and repository constraints
still hold. Fold small, obvious, unambiguous cleanups into the PR (`plans/AGENTS.md`, "Trivial fixes go in the work, not
the report").

This run is unattended (`plans/AGENTS.md`, "Unattended means no questions"): never ask the maintainer anything in
conversation — no direct questions, no harness question tool, no approval prompt, and no optional offers. Every fork is
either decided within scope and logged as `DECISION`, or blocked per `plans/.agents/executing.md`, "Executing one plan",
step 10 (push consistent work, write a self-contained Blocked question per `plans/.agents/maintainer-writing.md`,
cold-read it with a sub-agent, push records, run `queue block`, and close without notifying). A material scope
expansion, weakened guarantee, omitted required behavior, or unapproved rule change needing the maintainer is a block.
Things the maintainer should know and genuine follow-ups go into the delivery report.

## Done criterion

The goal is achieved when the draft PR exists on `plan/cross-project-sandbox-name/01-longer-sandbox-suffix`, passes its
validation checks (including `python3 -B scripts/spec-for check`) and `opus` `high` review gate, and satisfies the
latest `## Decisions` entry (if any). Running step 11 whole-stack reviews, writing and cold-reading the delivery report,
delivering, and closing are the executor's closing steps per `plans/.agents/executing.md`, "Executing one plan", steps
11–12.

## Spec compliance

### Must honor

- `R-B9R0S` (`CONTRACT/tensorlake-hosts.md`): Keep the `farhelm-host-` and `farhelm-sess-` reserved prefixes unchanged.
- `R-2TZG2` & `R-6ZDNE` (`CONTRACT/tensorlake-hosts.md`, `crates/farhelm-helm/src/tensorlake/INTERNALS.md`): Keep the
  4-character base-36 helm tag immediately after the prefix.
- `R-2GEDF`, `R-06KMW`, `R-689P5`, `R-QPNYR` (`CONTRACT/tensorlake-hosts.md`,
  `crates/farhelm-helm/src/tensorlake/INTERNALS.md`): Keep name-based recovery of an outstanding create working across
  same-project API key rotation, while settling 404 absence only after 15 minutes under the sending key.
- `R-ZSN74`, `R-SQ526`, `R-A9HEB` (`CONTRACT/tensorlake-hosts.md`, `crates/farhelm-helm/src/tensorlake/CONTRACT.md`):
  Keep key-fingerprint recording on name recovery, Forget consent for unconfirmed deletions, and keyless local removal
  when neither ID nor pending create exists.
- `R-37D2V`, `R-E9DEE`, `R-EE48X`, `R-HXMHF` (`crates/farhelm-helm/src/tensorlake/CONTRACT.md`,
  `CONTRACT/environments-recipes.md`): Keep freezing the generated sandbox name in the probe plan, refusing unrequested
  name collisions, and recognizing both old 4-hex and new 12-hex names in leftover discovery and ownership checks.
- `R-708AY` (`CONTRACT/environments-sandbox-sessions.md`): Continue recording the session-owned host row and
  `farhelm-sess-<helm tag>-…` name before any billed work.
- `R-A0W0N`, `R-DBW0W` (`CONTRACT/environments-containers.md`) & `R-6CG5G`
  (`crates/farhelm-helm/src/environment/INTERNALS.md`): Keep generated `farhelm-sess-` names valid for Podman
  (`store/podman.rs::validate_name`) and carrying the helm tag.
- `R-8HR8Y` (`CONTRACT/security.md`) & `R-MSEN9` (`CONTRACT/destructive-consent.md`): Keep the reserved namespace and
  destructive-consent boundaries intact.
- `R-3YMM2` (`CONTRACT/hosts-ui.md`): Keep generated `farhelm-sess-` names ending in random hex characters so the GUI's
  trailing 4-character row disambiguator (`· <4 hex>`) stays valid.
- `R-9D0C6`, `R-VDPNA`, `R-92SCR` (`crates/farhelm-helm/src/tensorlake/INTERNALS.md`,
  `crates/farhelm-helm/src/store/CONTRACT.md`): Keep existing stored host rows (with 4-hex suffixes) readable and
  operable without schema or decoder breakage.

### Must change

1. **`R-GHBEP` in `crates/farhelm-helm/src/tensorlake/INTERNALS.md`** _(follows directly from the maintainer's settled
   2026-12-28 triage decision in `TRIAGE_OUTCOMES.md`, `cross-project-pending-host-name.md`; module `INTERNALS.md` rule,
   does not require separate confirmation)_:
   - **Current summary:**
     ```markdown
     - R-GHBEP: Host rows reserve their sandbox names until removed.
     ```
   - **Planned new summary:**
     ```markdown
     - R-GHBEP: Host rows reserve their sandbox names until removed; newly generated names carry the prefix, helm tag, a slug
       capped to stay within 63 bytes, and 12 random hex characters (existing 4-hex names remain valid).
     ```
   - **Current detail:**
     ```markdown
     ### R-GHBEP: Rows reserve names

     The reserved name is the generated sandbox name.

     enforced_by: review
     ```
   - **Planned new detail:**
     ```markdown
     ### R-GHBEP: Rows reserve names

     The reserved name is the generated sandbox name: `<prefix><helm tag>-<slug>-<12 lowercase hex>` for newly generated host
     (`farhelm-host-`) and session (`farhelm-sess-`, shared with Podman session containers) names, with the readable slug
     capped at 32 bytes so the name always fits within Tensorlake's 63-byte limit. Existing host rows and sandboxes with
     4-hex suffixes remain valid and recognized by prefix (R-B9R0S).

     Why: 12 random hex characters (48 random bits) make a cross-project name collision with an earlier forgotten sandbox
     practically impossible while preserving name-based recovery across same-project API key rotation (R-2GEDF).

     enforced_by: test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::names_fit_tensorlake_grammar, review
     ```
2. **`spec-lore/crates/farhelm-helm/src/tensorlake/HISTORY.md`** _(companion decision record for the `R-GHBEP` edit)_:
   Add a dated `## Decisions` entry recording the 2026-12-28 triage decision (`cross-project-pending-host-name.md`)
   citing `R-GHBEP`.

### Planning checklist of concerns

- **Root `INTERNALS.md` triggers:** `R-3BX7G` (supervisor wire): No. `R-6D400` (terminal/agent host wire): No. `R-RDJKN`
  (release site/web): No. `R-ZM4W8` (persisted state): No — checked `crates/farhelm-helm/src/store/CONTRACT.md` and
  `CONTRACT/durability-and-upgrades.md`; no schema or decoder constraint changes, existing 4-hex rows stay valid on
  newer builds, and new 12-hex rows (<= 63 bytes) stay valid on older builds. `R-QMPWJ` (running sessions): No.
  `R-C5698` (installer/updater layout): No.
- **Path-independent concerns (`.agents/spec-compliance-review.md`):**
  1. Older/newer component compatibility (wire, protocol, persisted row/file, default, snapshot fixture): No.
  2. Restart survival / running sessions after update: No.
  3. Installer/updater/Mac bundle/release site: No.
  4. CLI surface agents are taught / terminal view: No.
  5. Outbound connection / credential flow / trust decision / destructive action: No new outbound connection, credential
     flow, or destructive action; existing name-based recovery (`R-2GEDF`, `R-06KMW`) stays intact with collision risk
     reduced from 16 bits to 48 bits.
  6. Per-harness or per-provider branch outside `AGENTS.md` maps: No.
- **Short UI operations:** N/A (no UI control or interactive operation touched).

### Execution-time review

Before delivery, run the whole-stack spec-compliance review once per `plans/.agents/executing.md`, "Executing one plan",
step 11, and follow `.agents/spec-compliance-review.md`, "Repeating a review" for any follow-up fixes. Any rule change
not listed under Must change above that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the
maintainer", is a block at step 10. Verified local text and spec corrections do not restart ordinary code review, scope
reassessment, or unaffected runtime checks.

## Release note

No release note needed.
