# Enforce Config Bundle Aggregate Size Cap, String Bounds, and Template Invariants

Enforce the confirmed 32 MiB aggregate decoded cap (on both import and export per R-YDKKK), 4 KiB host / 16 KiB
(256-word) wrapper bounds, and shared non-grandfathered template invariants, updating R-XQSR9 and R-GTD84.

## Goal

Execute the recorded triage outcome `## trailing-config-bundle-unbounded-snapshot-brick.md` (`fix spec+code`) in
`TRIAGE_OUTCOMES.md` following `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": build one
reviewable commit, bookmark `plan/config-bundle-snapshot-cap-invariants/01-bundle-snapshot-cap`, and draft PR on
`scode/farhelm`.

**Dependency:** This plan runs after `config-bundle-unpack-oom-cap.md` lands on `main` (also declared in
`plans/queue/INDEX.md`).

An imported bundle under 128 MiB SQLite can currently decode collections exceeding the 64 MiB UI channel frame cap and
permanently brick the desktop UI across restarts (`R-5CAC5`), and `decode_templates` skips non-grandfathered template
invariants. Per Q9 and the maintainer's planning-page confirmation: factor
`farhelm_proto::launcher::check_stored_template_fields` out of `check_template_shape`, enforce the confirmed 32 MiB
aggregate decoded pushed-collection cap (on both import AND export per `R-YDKKK`), enforce 4 KiB host
`destination`/`remote_farhelm`/`remote_state_dir` and 16 KiB / 256-word `wrapper_prefix` bounds (aligned with live saves
so a helm never saves what it refuses to export/import), and update `R-XQSR9` and `R-GTD84`.

### Acceptance criteria

- Factor non-grandfathered template checks out of `check_template_shape` (`crates/farhelm-proto/src/launcher.rs`) into
  `pub fn check_stored_template_fields(fields: &TemplateFields) -> Result<(), String>` (keeping save-only the
  grandfathered checks required by `R-WQSFF`, `R-SN1KA`, `R-7K330`, `R-GAE06`, and `R-MDN9D`'s save-only
  `command_agent_refusal` and `validate_command_placeholders` checks), have `check_template_shape` call it, and call it
  from `decode_templates` (`crates/farhelm-helm/src/store/config_bundle.rs`) alongside the
  `manifest.local_host_templates` placement-exclusivity check (refusing any template named in
  `manifest.local_host_templates` that already sets `host` or a launch target).
- Enforce the confirmed **32 MiB** aggregate decoded pushed-collection size cap on BOTH bundle import AND bundle export
  (`build_bundle` / `check_export_fits`, returning `ExportTooLarge` -> HTTP 422 per `R-YDKKK` and `R-TV26A`), computing
  it directly from the decoded pushed structures.
- Enforce the confirmed per-field string caps: **4 KiB** (4,096 bytes) on SSH host `destination`, `remote_farhelm`, and
  `remote_state_dir`; **16 KiB** total UTF-8 bytes and **256 words** on `wrapper_prefix` (preference-level,
  template-level, and `custom_agents.remembered_wrapper_prefix`), aligning live saves (`check_wrapper_prefix` for
  helm/editor/template/preference/custom-agent/bundle writes and `store.rs` host validators) so a live helm cannot save
  a value it refuses to export/import (`R-YDKKK`), while keeping supervisor stored-launch replay
  (`crates/farhelm-supervisor/src/service/core.rs` `prepare_launch` / `wrapped_agent_shell_line`) on a shape-only helper
  (e.g., `check_wrapper_prefix_shape`: non-empty, no NUL, no Farhelm placeholders) so existing stored sessions keep
  restarting (`R-75ND8`) and same-protocol older helms keep interoperating (`R-BHMV9`, `R-JS9B1`).
- Update `R-XQSR9` (`crates/farhelm-helm/src/store/CONTRACT.md`, appending `"R-8TTK1"` to its `implements_rules` so
  single-module edits to `config_bundle.rs` route `R-8TTK1`), `R-GTD84` (`CONTRACT/security.md`), `R-NQHRB`
  (`crates/farhelm-proto/src/launch/CONTRACT.md`, adding `implements_rules = ["R-GTD84"]` so single-module edits to
  `launch.rs`/`launcher.rs` route `R-GTD84`), and `R-2EJVX` (`CONTRACT/launch-agent-options.md`) with the exact wording
  recorded under `## Spec compliance`, and record `R-SMCM7` entries in `spec-lore/HISTORY.md` and
  `spec-lore/crates/farhelm-helm/src/store/HISTORY.md`.
- Add unit tests in `config_bundle.rs` (including extending `an_export_the_import_would_refuse_is_refused`) and
  `farhelm-proto` covering the 32 MiB import + export cap, 4 KiB / 16 KiB string bounds, non-grandfathered template
  invariants, `local_host_templates` exclusivity, and grandfathered stored templates remaining loadable (`R-GAE06`,
  `R-WQSFF`, `R-SN1KA`, `R-7K330`, and `R-MDN9D` save-only legacy command-agent / quoted-placeholder templates).
- Remove `review_feedback_queue/trailing-config-bundle-unbounded-snapshot-brick.md` and its entry in
  `review_feedback_queue/INDEX.md` in the same PR.
- Move the `## trailing-config-bundle-unbounded-snapshot-brick.md` entry from `TRIAGE_OUTCOMES.md` to the end of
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

- Triage outcome `trailing-config-bundle-unbounded-snapshot-brick.md` (Q9, `fix spec+code`).
- Planning-page decision (2026-12-22): Maintainer confirmed **32 MiB** aggregate decoded pushed-collection cap, **4
  KiB** host destination/path bounds, **16 KiB / 256-word** `wrapper_prefix` bounds, **export symmetry (`R-YDKKK`)**,
  and the proposed `R-GTD84` text.
- **Planning-page batch decisions (2026-12-22):** Schedule as its own single-outcome plan in `[pending]` state; run in
  no-workhorse mode; require a single fresh-context **opus high** per-PR review gate with the general charter below.

### Binding repository constraints

- `crates/farhelm-helm/src/store/CONTRACT.md` (`R-YDKKK`, `R-XQSR9`), `crates/farhelm-helm/CONTRACT.md` (`R-TV26A`),
  `CONTRACT/security.md` (`R-GTD84`), `CONTRACT/durability-and-upgrades.md` (`R-5CAC5`).
- `CONTRACT/templates.md` (`R-GAE06`, `R-5YPHQ`, `R-82KPV`) & `CONTRACT/harness-custom.md` (`R-8TTK1`): keep
  grandfathered stored shapes loadable.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation", and "Code rules".
- Follow `plans/AGENTS.md`, `plans/.agents/executing.md`, and `plans/.agents/outside-files.md`.

### Planner-proposed implementation choices

- Per planning review, factor `check_stored_template_fields` in `farhelm-proto/src/launcher.rs` instead of writing a
  parallel validator inside `config_bundle.rs`.
- Ordered `(after config-bundle-unpack-oom-cap.md)` so `config_bundle.rs`, `R-XQSR9`, and `R-GTD84` edits serialize
  cleanly.

## Implementation outline

Factor `check_stored_template_fields` in `farhelm-proto/src/launcher.rs`, enforce 4 KiB / 16 KiB (256-word) bounds and
32 MiB aggregate decoded cap across import and export in `config_bundle.rs` (aligned with live validators in
`farhelm-proto/src/launch.rs` and `farhelm-helm`), update `R-XQSR9`, `R-GTD84`, and `HISTORY.md`, and add unit tests.

### Planned paths

- `crates/farhelm-proto/src/launcher.rs`
- `crates/farhelm-proto/src/launch.rs`
- `crates/farhelm-proto/src/launch/CONTRACT.md`
- `crates/farhelm-supervisor/src/service/core.rs`
- `crates/farhelm-helm/src/store.rs`
- `crates/farhelm-helm/src/store/config_bundle.rs`
- `crates/farhelm-helm/src/store/CONTRACT.md`
- `CONTRACT/security.md`
- `CONTRACT/launch-agent-options.md`
- `spec-lore/HISTORY.md`
- `spec-lore/crates/farhelm-helm/src/store/HISTORY.md`

### Planned PR

1. **`plan/config-bundle-snapshot-cap-invariants/01-bundle-snapshot-cap`** — implements
   `## trailing-config-bundle-unbounded-snapshot-brick.md` (`fix spec+code`), including any listed spec/manifest/history
   updates, regression tests, queue removal, `TRIAGE_OUTCOMES.md` graduation to `TRIAGE_OUTCOMES_ARCHIVE.md`, and
   changelog fragment (if required).

### Validation

- Run targeted tests in `farhelm-proto` and `farhelm-helm` (`config_bundle`, `config_routes`) via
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
`cargo xtask records path plan/config-bundle-snapshot-cap-invariants` (`plans/.agents/outside-files.md`, "Files outside
the repository") and invoke the `agent-resumeable` skill on `log.md` in that directory. If `log.md` already exists or
open `plan/config-bundle-snapshot-cap-invariants/*` PRs exist on GitHub, read the entire log and open PRs and run step 7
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
`farhelm-plan-config-bundle-snapshot-cap-invariants-watchdog.json` in the parent directory of the executing checkout
(derived per `scode-build-goal`, "Placing the files" — never inside the `plan/config-bundle-snapshot-cap-invariants`
record directory). Watch the executing checkout root, the home directory, `/tmp`, the parent directory holding the
status file, the executing session's scratch directory, and any worktree or build directory created on another
filesystem, at a 60-second interval with default alert thresholds. Verify delivery on throwaway scratch files first; use
Claude Code's Monitor pair, Codex's `skillette-codex-wake-on-exit` pair, or the documented fallback when neither is
available; run `watchdog check` before launches and at boundaries; act on `ALERT`/`WORSE`/`STALE`/`ERROR` as
`scode-build-goal` requires; and stop owned monitors when closing the plan.

### PR discipline

Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan" (steps 6, 8, 9, and 11). Base the PR
on `main@origin` (or on the plan's own open PR when resuming; never another plan's PRs; do not rebase onto `main@origin`
mid-run or before delivery). Use bookmark `plan/config-bundle-snapshot-cap-invariants/01-bundle-snapshot-cap`. Keep the
PR a draft — never mark it ready and never merge. Restructure/amend the PR in place rather than stacking fixup commits
on top. Before every push of a bookmark, confirm `queue status` still shows your claim id and push
`plan/config-bundle-snapshot-cap-invariants` and `executor` records first (`plans/.agents/outside-files.md`, "When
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

Record consequential implementation choices in `plan/config-bundle-snapshot-cap-invariants`'s `log.md` with a scannable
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

The goal is achieved when draft PR `plan/config-bundle-snapshot-cap-invariants/01-bundle-snapshot-cap` exists on GitHub,
satisfies all acceptance criteria and the latest `## Decisions` entry (if any), passes its **opus high** review gate,
passes its combined step-8/step-11 spec-compliance review (and step-11 user-facing text review if user-visible text
changed), and passes targeted validation. Delivering the report is the executor's closing step
(`plans/.agents/executing.md`, step 11), not part of the goal.

## Spec compliance

**Planned routing command:**

```sh
python3 -B scripts/spec-for crates/farhelm-proto/src/launcher.rs crates/farhelm-proto/src/launch.rs crates/farhelm-proto/src/launch/CONTRACT.md crates/farhelm-supervisor/src/service/core.rs crates/farhelm-helm/src/store.rs crates/farhelm-helm/src/store/config_bundle.rs crates/farhelm-helm/src/store/CONTRACT.md CONTRACT/security.md CONTRACT/launch-agent-options.md
```

### Must honor

- `R-YDKKK` (`store/CONTRACT.md`) & `R-TV26A` (`farhelm-helm/CONTRACT.md`): Export refuses any configuration over the
  import caps (HTTP 422).
- `R-5CAC5` (`CONTRACT/durability-and-upgrades.md`): No imported bundle can exceed the 64 MiB UI channel cap.
- `R-GAE06`, `R-5YPHQ`, `R-WQSFF`, `R-SN1KA`, `R-7K330`, `R-8TTK1`, `R-MDN9D` (`launches/CONTRACT.md`), `R-TS670`,
  `R-G1759`: Grandfathered stored template and custom-agent shapes stay loadable.
- `R-75ND8` (`CONTRACT/sessions-restart.md`), `R-BHMV9` (`farhelm-proto/CONTRACT.md`), `R-JS9B1`
  (`CONTRACT/durability-and-upgrades.md`): Supervisor replay of stored launches checks wrapper shape only so existing
  stored sessions keep restarting and same-protocol older helms keep interoperating.
- `R-569FE`, `R-BN9KY`, `R-0GZCQ` (`CONTRACT/global.md`): Refusals stay fixed sentences omitting bundle values and
  SQLite diagnostics (`R-TD045`).

### Must change

**`R-GTD84`** (`CONTRACT/security.md`, detail para 4; summary unchanged) — _confirmed with the maintainer on the
planning questions page (2026-12-22)_:

- **Current detail (para 4):**
  `Inspection and import treat bundles as untrusted. Cap the body at 64 MiB, manifest at 256 KiB and unpacked database at 128 MiB. Accept only those two regular files under bare names, no links. Open and if needed migrate the database in a private 0700 temporary directory with SQLite defensive mode on and schema trust off. Always remove the directory after loading, even on failure. Refuse with fixed sentences omitting stored values and decoder or SQLite diagnostics (R-TD045). Strictly decode ordinary SSH host tunnel lists and apply check_tunnels (R-MV2BV). Reject the whole bundle for any invalid list or non-NULL tunnel data (even an empty list) on another host kind. Validate everything before changing live state.`
  _(Note: `config-bundle-unpack-oom-cap.md` does not edit `R-GTD84`; preserve existing para 4 text and append the
  approved addition below.)_
- **Proposed addition to detail (para 4):**
  `Cap total decoded pushed-collection size at 32 MiB, SSH host destination and remote path strings at 4 KiB each, and wrapper prefixes at 16 KiB total UTF-8 bytes and 256 words. Enforce non-grandfathered launch-template invariants while keeping grandfathered stored shapes loadable.`
- Plus dated `spec-lore/HISTORY.md` `R-SMCM7` entry.

**`R-XQSR9`** (`crates/farhelm-helm/src/store/CONTRACT.md`, summary + detail) — _follows directly from maintainer Q9 +
planning confirmation (plus `spec-lore/crates/farhelm-helm/src/store/HISTORY.md` `R-SMCM7` entry)_:

- **Current summary:**
  `Loading a bundle unpacks it under caps, migrates and decodes it only in a private temporary copy, refuses schema 0 or newer, and refuses with fixed text that names no bundle value but the manifest's validated version (detail).`
- **Proposed summary:**
  `Loading a bundle unpacks and decodes it under caps (including a 32 MiB aggregate decoded collection cap), migrates and decodes it only in a private temporary copy, refuses schema 0 or newer, and refuses with fixed text that names no bundle value but the manifest's validated version (detail).`
- **Current detail:**
  `A bundle is input from another machine. Loading (shared by inspection and import) accepts at most 64 MiB of bundle, 256 KiB of manifest and 128 MiB of database, and exactly the two members as regular files by exact name. The database is opened from a private temporary directory, without create, in defensive mode with untrusted schema functions off; it must pass a quick check and hold no trigger or view. Its schema version must match the manifest; 0 or newer is refused before any confirmation, an older one is migrated on the temporary copy only, and the result must equal a freshly created schema.`
  /
  `Records are checked with the live write paths' validators, templates and custom agents as stored rows load (R-WQSFF, R-SN1KA, R-7K330), except that a template's session name kind is held to R-E1FN4. Refused: an environment host, anything but one row for the exporting machine, two hosts under one name, an override for a host the bundle lacks, and a manifest claiming no credentials over a database holding any secret or reference to one. With a confirmed digest, any other bundle is refused before unpacking (R-MSEN9, R-D49ES). Refusals are fixed sentences that name no bundle value but the manifest's farhelm_version (validated as printable ASCII of at most 64 bytes) and no decoder or SQLite diagnostic (R-TD045); a state folder that is not valid UTF-8 is refused by name (R-039HR).`
- **Proposed detail:**
  `A bundle is input from another machine. Loading (shared by inspection and import) accepts at most 64 MiB of bundle, 256 KiB of manifest, 128 MiB of database, and a bounded decompressed tar stream (member caps plus framing overhead) with exactly the two members as regular files by exact name and no PAX or GNU extended headers. The database is opened from a private temporary directory, without create, in defensive mode with untrusted schema functions off; it must pass a quick check and hold no trigger or view. Its schema version must match the manifest; 0 or newer is refused before any confirmation, an older one is migrated on the temporary copy only, and the result must equal a freshly created schema.`
  /
  `Decoded pushed collections are capped at 32 MiB in aggregate so an imported configuration cannot exceed the UI channel snapshot frame cap (R-5CAC5). Records are checked with the live write paths' validators — including 4 KiB caps on SSH host destination, remote_farhelm, and remote_state_dir, and 16 KiB / 256-word caps on wrapper_prefix — and templates and custom agents as stored rows load: templates pass the non-grandfathered field invariants (TEMPLATE_FIELDS_CAP, placement exclusivity including manifest.local_host_templates, prompt/permission/wrapper/model/effort/container checks, custom-agent ID shape, and R-E1FN4 session name kind normalization) while grandfathered save-only checks (R-WQSFF, R-SN1KA, R-7K330, R-GAE06, and R-MDN9D's legacy command-agent and placeholder checks) stay loadable. Refused: an environment host, anything but one row for the exporting machine, two hosts under one name, an override for a host the bundle lacks, a manifest.local_host_templates entry that is missing or already carries a host or launch target, and a manifest claiming no credentials over a database holding any secret or reference to one. With a confirmed digest, any other bundle is refused before unpacking (R-MSEN9, R-D49ES). Refusals are fixed sentences that name no bundle value but the manifest's farhelm_version (validated as printable ASCII of at most 64 bytes) and no decoder or SQLite diagnostic (R-TD045); a state folder that is not valid UTF-8 is refused by name (R-039HR).`

**`R-NQHRB`** (`crates/farhelm-proto/src/launch/CONTRACT.md`, summary + detail) — _follows directly from maintainer
planning confirmation of the 16 KiB / 256-word wrapper cap_:

- **Current summary:**
  `` `LaunchSelection.wrapper_prefix` stores optional raw shell words before both composed commands; it is omitted when absent, and the protocol bump refuses older peers rather than translating. ``
- **Proposed summary:**
  `` `LaunchSelection.wrapper_prefix` stores optional raw shell words before both composed commands (capped at 16 KiB total UTF-8 bytes and 256 words on live launches, templates, remembered prefixes, and configuration bundles; supervisor launch preparation checks shape only); it is omitted when absent, and the protocol bump refuses older peers rather than translating. ``
- **Current detail:**
  `The raw words keep their quotes and escapes. They precede all compiler-supplied words, including Goose's leading env words.`
- **Proposed detail addition:**
  ``Live launches, template saves and application, remembered prefixes, and configuration bundles enforce a 16 KiB total UTF-8 byte cap and 256-word cap via `check_wrapper_prefix`; supervisor launch preparation (`prepare_launch`, `wrapped_agent_shell_line`) checks shape only (non-empty, no NUL, no Farhelm placeholders) so existing stored sessions keep restarting (R-75ND8) and same-protocol older helms keep interoperating (R-BHMV9, R-JS9B1).``

**Manifest fixes:**

- `crates/farhelm-proto/src/launch/CONTRACT.md`: Add `implements_rules = ["R-GTD84"]` so single-module edits to
  `launch.rs` / `launcher.rs` route `R-GTD84`.
- `crates/farhelm-helm/src/store/CONTRACT.md`: Append `"R-8TTK1"` to `implements_rules` so single-module edits to
  `config_bundle.rs` route `R-8TTK1`.

**`R-2EJVX`** (`CONTRACT/launch-agent-options.md`) — _follows directly from maintainer planning confirmation of the 16
KiB / 256-word wrapper cap_:

- **Current text:**
  `The wrapper editor refuses empty prefixes, NUL and Farhelm placeholder words; placeholders are never substituted in a wrapper.`
- **Proposed text:**
  `The wrapper editor refuses empty prefixes, NUL, Farhelm placeholder words, and prefixes exceeding 16 KiB total UTF-8 bytes or 256 words; placeholders are never substituted in a wrapper.`

### Concern answers

- Root triggers: `R-3BX7G` **Yes** (edits `launch.rs` `check_wrapper_prefix`; keep supervisor replay shape-only for
  `R-BHMV9`/`R-JS9B1`; opened `farhelm-proto/CONTRACT.md`, `farhelm-proto/src/launch/CONTRACT.md`); `R-ZM4W8` **Yes**
  (adds validation caps on bundle decode/export and live host/wrapper bounds; opened `store/CONTRACT.md`,
  `CONTRACT/security.md`, `CONTRACT/durability-and-upgrades.md`); `R-QMPWJ` **Yes** (keep supervisor Restart replay
  shape-only for `R-75ND8`; opened `CONTRACT/sessions-restart.md`); `R-6D400`, `R-RDJKN`, `R-C5698` **No**.
- Path-independent checklist: wire/persisted/live-save validation caps **Yes** (32 MiB decoded cap, 4 KiB host / 16 KiB
  256-word wrapper caps); trust/destructive action **Yes** (hardens untrusted configuration bundle validation; opened
  `CONTRACT/security.md`, `store/CONTRACT.md`, `CONTRACT/templates.md`, `CONTRACT/launch-agent-options.md`); all others
  **No**.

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
