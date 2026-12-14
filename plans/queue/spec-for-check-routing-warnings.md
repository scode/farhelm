# Warn in `spec-for check` on unrouted paths named in rules and undeclared module dependencies

- Repository: `scode/farhelm` (the checkout the executing session runs in; every repository path below is
  repo-relative).
- Plan slug: `spec-for-check-routing-warnings`
- Dependencies: none.

## The goal

Add two automatic advisory warnings (exit status `0`, surfaced under `--warnings` and filtered per path under
`--warnings <paths>` and `--warnings --diff <base>..<head>`) to `scripts/spec-for check`, pinned by self-tests in
`scripts/test-spec-for.py` and documented in `scripts/spec-for`'s module docstring ("The checks") and
`.agents/validation.md`.

Source `TODO.md` entry (verbatim):

> **Warn in `spec-for check` on unrouted paths named in rules and undeclared module dependencies.** Add two automatic
> warnings to `scripts/spec-for check` so routing gaps surface without manual review: warn when a rule names a
> repository path whose own routing does not reach that rule, and warn when a module's code uses another module it does
> not declare as a dependency. Follow-up from the `spec-manifest-routing` plan review (2026-12-13).

### Acceptance criteria

1. **Check 16 — Unrouted repository paths named in rules:**
   - Scans backticked path tokens inside every rule's `summary`, `title`, and `prose` (reusing the code-block-stripped
     fields `parse_spec()` already populates on `Rule` and Check 9's path-resolution tables).
   - Skips paths pointing to spec files themselves (`CONTRACT*`, `INTERNALS*`, `SHARED/*`, nested legacy specs),
     `spec-lore/`, `lore/`, directories, non-existent paths (already Check 9 errors), and ambiguous bare basenames (such
     as `lib.rs`, `mod.rs`, `Cargo.toml`).
   - Checks every remaining unambiguous tracked non-spec, non-lore file across all spec kinds (`CONTRACT.md`,
     `INTERNALS.md`, product parts, `SHARED/` contracts) using `resolve()` directly — no separate parallel routing
     implementation — verifying that routing that file reaches `(spec.path, rule.id)` at `FULL`, `SUMMARY`, or `INDEX`
     tier (honoring `pinned_rules` when `INDEX` pins specific rules).
   - Keeps `scripts/spec-for check` fast by caching compiled trigger path regexes (e.g., precompiling `path_regexes` on
     `Trigger` or caching `glob_regex`) and memoizing `Mapping.rule_part_map()` (and optionally skipping text rendering
     when only reachability is needed), without changing `resolve()`'s results or `scripts/spec-for --diff` concern
     trigger behavior.
   - Emits an advisory warning naming **both** `spec.path` (with `rule.id`) and the referenced repository path so
     `names_path` matches edits to either file under `--warnings` and `--warnings --diff`.

2. **Check 17 — Undeclared module dependencies in code:**
   - Piggybacks on `run_checks`'s existing single disk-reading loop (no extra pass over disk) over tracked Rust source
     files (`.rs`), excluding `vendor/`, `is_test_path()` files, `#[cfg(test)]` blocks/items, and Farhelm's
     test-helper/fixture paths (`goldens/`, `test_support.rs`, `crates/farhelm-fixtures/`, `crates/farhelm-teststate/`).
   - Parses workspace `Cargo.toml` files via stdlib `tomllib` **only** to resolve `<workspace_crate>` identifiers to
     their crate directories (do not emit crate-granular `Cargo.toml` `[dependencies]`/`[build-dependencies]` warnings,
     which falsely flag submodule-granular imports).
   - Strips Rust comments (`//`, nested `/* ... */`) and string/byte/raw-string literals before scanning `use`
     statements and qualified paths (`crate::...`, `super::...`, `<workspace_crate>::...`), resolving each to its
     backing file and `owners_of`.
   - Warns when a source file's owning module uses a target module that is neither itself, an ancestor (already routed
     by step 2 of `resolve()`), nor declared in `depends` or `wire_depends`.
   - For multi-owner (`shared_with`) files such as `crates/farhelm/src/main.rs`, warns only when _none_ of the file's
     co-owners declares the dependency.
   - Emits per `(src_file, owner, target_module)` naming the source file, owning module, and undeclared target module
     (matching Check 14's pattern so `--warnings --diff` matches touched files via `names_path`), and notes when Check 3
     (`visibility_error`) would also require an `exports` entry on an enclosing module.

3. **Docs, tests, and non-goals:**
   - Updates `scripts/spec-for`'s module docstring ("The checks") and `.agents/validation.md`'s `spec-for check` warning
     summary in the same work.
   - Leaves `.agents/spec-compliance-review.md` unchanged (its "Manifest honesty" section already covers
     `spec-for check` warnings generically).
   - Does **not** bulk-edit existing module manifests across the repository to silence pre-existing advisory warnings.
   - Passes `python3 -B scripts/test-spec-for.py`, `python3 -B scripts/spec-for check`, and
     `python3 scripts/check-agents-md.py`.
   - The final PR removes the `TODO.md` entry.

## Decisions already made

### Requirement sources

- **User request & maintainer planning answers (2026-12-13 planning page):**
  - Execution mode: explicit **No-workhorse mode**.
  - Per-PR review gate: single fresh-context **Opus 5.5** agent at **high** effort with the general review charter.
  - Check 16 breadth: warn on **all** unrouted non-spec, non-lore file paths across all spec files (~72 advisory
    warnings on current `main`, matching Check 14's broad advisory style).
  - Check 17 test-helper exclusions & review doc: exclude `is_test_path()`, `#[cfg(test)]`, **and** Farhelm's
    test-helper/fixture paths (`goldens/`, `test_support.rs`, `farhelm-fixtures`, `farhelm-teststate`), because
    `scripts/spec-for` is Farhelm-specific tooling and encoding repo assumptions is explicitly acceptable ("For the
    moment, this is considered Farhelm-specific tooling. We don't worry about encoding repo assumptions."); leave
    `.agents/spec-compliance-review.md` Tier 0/1a gates unchanged.
  - Release note: `No release note needed.` (internal developer tooling only).
- **Binding repository constraints:**
  - `scripts/spec-for` stays Python 3 stdlib-only (no third-party AST dependencies, no shelling out to
    `cargo metadata`).
  - `scripts/spec-for` module docstring ("The checks") is the tool's description of record and stays in sync with
    `scripts/test-spec-for.py`.
  - Root `INTERNALS.md` concern triggers (`R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`) rely on
    `scripts/spec-for --diff` firing unchanged.
  - `AGENTS.md`, "Tests and validation", requires updating `.agents/validation.md` (and `.agents/run-all-tests.md` if
    applicable) when a check script changes, and running `python3 scripts/check-agents-md.py` when editing instruction
    files.
- **Planner-proposed implementation choices (reviewed by fresh-context scope review):**
  - Call `resolve()` directly for Check 16 after caching compiled trigger path regexes and memoizing
    `Mapping.rule_part_map()`, rather than writing a duplicate reachability engine.
  - Parse `Cargo.toml` only for `crate_ident -> crate_dir` resolution in Check 17 (no crate-granular `Cargo.toml`
    warnings).
  - Split the work into two bite-sized PRs (one per check) for clean reviewability.

## Implementation outline and requirement sources

### Existing mechanisms reused

- `Rule.summary`, `Rule.title`, `Rule.prose` (already code-block-stripped by `parse_spec()` and used by Check 13).
- Check 9's `looks_like_path` and path-resolution lookup tables (`roots_by_base`, `basename_paths`).
- `resolve()` itself (with cached trigger path regexes and memoized `Mapping.rule_part_map()`).
- `run_checks`'s single disk-reading loop (`scripts/spec-for:4640-4675`), `owners_of`, `ancestors`, `is_test_path`,
  `visibility_error`, and `names_path`.
- `scripts/test-spec-for.py`'s synthetic mini-repo test harness.

### Planned PR stack

1. **PR 01 (`plan/spec-for-check-routing-warnings/01-unrouted-rule-path-warning`):**
   - Cache trigger path regexes and memoize `Mapping.rule_part_map()` (preserving exact `resolve()` and `--diff`
     behavior).
   - Share Check 9's path-resolution tables and implement Check 16 in `run_checks` over `Rule.summary`, `Rule.title`,
     and `Rule.prose`.
   - Document Check 16 in `scripts/spec-for`'s module docstring ("The checks") and add synthetic-repo tests in
     `scripts/test-spec-for.py` covering routed vs unrouted paths, `[[bookkeeping]]` hiding a named path (the
     `goldens.txt` regression), `implements_rules` pinned vs unpinned rules, spec/lore/code-block/ambiguous-basename
     exclusions, and `--warnings <spec>` / `--warnings <target>` filtering.
2. **PR 02 (`plan/spec-for-check-routing-warnings/02-undeclared-dep-warning`):**
   - Implement stdlib `tomllib` workspace crate-ident mapping, Rust comment/string + `#[cfg(test)]` stripping, and
     `use`/qualified-path (`crate::`, `super::`, `<crate>::`) resolution integrated into `run_checks`'s existing file
     pass.
   - Apply exclusions (`vendor/`, `is_test_path()`, `#[cfg(test)]`, `goldens/`, `test_support.rs`, `farhelm-fixtures`,
     `farhelm-teststate`), ancestor exemption, `depends`/`wire_depends` check, `shared_with` co-owner check, and
     `visibility_error` export hints.
   - Document Check 17 in `scripts/spec-for`'s module docstring ("The checks"), update `.agents/validation.md`'s
     `spec-for check` warning list, add comprehensive synthetic-repo tests in `scripts/test-spec-for.py`, and remove the
     `TODO.md` entry.

## Scope reassessment

Before implementing any substantial departure from the outline above — such as adding a separate parallel routing engine
beside `resolve()`, introducing non-stdlib dependencies, or broadening Check 17 beyond Rust — run a fresh-context review
at the executing session's own model and effort with this charter verbatim:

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

Supply the original request, decisions, outline, current diff, and proposed departure (what changed, why it is
necessary, and which simpler alternative was ruled out). A close reuse-versus-duplication call within agreed scope is
decided after reassessment and logged as `DECISION`. Repeated corrective reviews of the same component also require
reassessing its necessity before another repair round. Any same-model sub-agents receive bounded units within the
outline and report unapproved dependencies instead of building them.

## The checkout

This goal runs inside the nearest Git worktree or jj workspace containing the session's working directory (a `.git` file
counts as well as a `.git` directory; never fall back to an enclosing checkout). Before doing anything else, confirm
that one of its remotes points at `scode/farhelm` (comparing host, owner, and name; SSH and HTTPS with or without `.git`
match). If not, stop before the resume protocol, write nothing (no log), and report the mismatch. Every repository path
in this file is relative to that checkout's root.

## Resume protocol

Right after confirming the checkout, resolve the plan's working log via
`cargo xtask records path plan/spec-for-check-routing-warnings` per `plans/.agents/outside-files.md`, "Files outside the
repository", and invoke the `agent-resumeable` skill with that record's `log.md`. If the log already exists (or open
`plan/spec-for-check-routing-warnings/*` PRs exist), read it in full, cross-check against GitHub and VCS state (GitHub
is authoritative for what was pushed), and perform the resume check per `plans/.agents/executing.md`, "Executing one
plan", step 7 rather than starting over. Keep handoff notes in the record's `notes/` directory beside `log.md`.

## Execution mode

Explicit **No-workhorse mode**. Do not send any unit of the executing agent's own decomposition to a weaker model or a
lower effort than its own (the review gate below keeps the exact model and effort it demands, and scope reassessment
runs at the executing session's own model and effort). Do not invoke, load, or follow `scode-galaxy-brain` or
`scode-model-routing` at any point; if `scode-galaxy-brain` is already active when the run starts, this goal file is the
user's express instruction to stop it.

Sub-agents at the executing session's own model and effort are fine at the executing agent's judgment (using separate
worktrees or jj workspaces if concurrent writers could conflict, with the executing agent owning `jjstack` and every
PR). Launch models not available natively through `scode-harness-shellout`. The sub-agents listed in `plans/AGENTS.md`,
"Sub-agents this file requires" (resume check, cold reads of Blocked questions and reports, and spec-compliance reviews)
are mandatory and exempt from any no-delegation restriction.

## PR discipline

- Build a linear stack of draft PRs using the `jjstack` skill on the step-6 base (`main@origin`, or the plan's own open
  PRs when resuming per `plans/.agents/executing.md`, "Executing one plan", step 6). Stay on the step-6 base for the
  entire run; do not rebase onto `main@origin` mid-stack or before delivery (`plans/.agents/executing.md`, steps 6, 8,
  and 11).
- Use bookmarks named `plan/spec-for-check-routing-warnings/<nn>-<short-name>`.
- Keep every PR a draft; never mark a PR ready and never merge.
- Restructure an earlier PR in the stack rather than stacking a corrective fix PR on top (including open PRs from an
  earlier run).
- Never edit `plans/`.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" (no user-facing changelog fragment needed for
  internal `chore`/`feat` tooling unless a required commit type warrants `kind: none` explaining why), and "Tests and
  validation" (plus `.agents/test-evidence.md` and `.agents/validation.md`).
- Confirm claim ownership via `queue status` and push records before every bookmark push (`plans/.agents/executing.md`,
  step 9).
- The final code PR removes the `TODO.md` entry.

## Review gate

Before finishing any PR (and before launching step 8's spec-compliance review on qualifying PRs), delegate an
independent fresh-context review of that PR's changes as an **explicit demand** for a single fresh-context **Opus 5.5**
agent at **high** effort (launched natively if available, otherwise via `scode-harness-shellout`; do not hardcode a
launch command). Give the reviewer no prior conversation context, supplying the repo root, the commit range or bookmark,
the private findings file path in the executor's scratch directory, and this charter verbatim:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address every valid finding before moving on.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` skill's Deno watchdog script
(resolved at run time via `realpath` on `scripts/watchdog` next to the `scode-build-goal` `SKILL.md`; Deno is required)
with its status file at `farhelm-plan-spec-for-check-routing-warnings-watchdog.json` in the parent directory of the
executing checkout (never inside the `plan/spec-for-check-routing-warnings` record directory, per
`plans/.agents/outside-files.md`). Watch the executing checkout root, `$HOME`, `/tmp`, the parent directory holding the
status file, the executor's scratch directory, and any worktree or build directory on another filesystem, at a 60-second
interval with the script's default alert thresholds. Verify the delivery mechanism on throwaway status files in the
scratch directory first (`--interval 5` with `--synthetic-alert`, killed `pid`, and `--stall-after 2`), then arm the
real observer and sampler (using Claude Code Monitor, Codex `skillette-codex-wake-on-exit`, or the plain background
fallback with `watchdog check` before launches and at natural boundaries), act on any `ALERT`/`WORSE`/`STALE`/`ERROR`,
record handles/paths in `log.md`, and stop owned monitors at close.

## Decision logging

Log major design and edge-case decisions in the working log as they happen with a scannable `DECISION` label, stating
the alternatives considered and why the chosen path won.

## Unattended fallback

This plan runs unattended. Never ask the maintainer anything in conversation — no direct questions, no harness question
tool prompts, no optional offers, and no turns waiting for confirmation (`plans/AGENTS.md`, "Unattended means no
questions"). Resolve routine implementation forks within agreed scope and log consequential choices as `DECISION`. If a
fork requires a maintainer decision (a material scope expansion, weakened guarantee, omitted required behavior, or an
unlisted rule change meeting `.agents/spec-compliance-review.md`, "Rules that need the maintainer"), push consistent
work and block via `queue block` (`plans/.agents/executing.md`, "Executing one plan", step 10). Things the maintainer
should know and optional follow-ups go into the closing report as statements.

## Done criterion

The goal is achieved when every PR in the linear stack exists as a draft PR on GitHub, has passed its Opus 5.5 high
review gate, has satisfied its spec-compliance review and validation checks, removes the `TODO.md` entry in its final
PR, and satisfies the latest `## Decisions` entry (if any). Delivering the report and closing are the executor's closing
steps (`plans/.agents/executing.md`, steps 11 and 12), not part of the goal.

## Spec compliance

Reviewed at planning against `scripts/spec-for scripts/spec-for scripts/test-spec-for.py` (single shard, 17.0 KB;
outcome: `clean`). During execution, follow `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, and
`.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed below that meets
`.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block (`plans/.agents/executing.md`, step
10). Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected
runtime checks.

### Must honor

- `R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698` (`INTERNALS.md`): preserve `scripts/spec-for --diff`
  concern-trigger firing across Check 16's caching refactor of `resolve()`.
- `R-JZ3D1` (`INTERNALS.md`): development tooling single-user assumptions apply.
- `R-6HKFY` (`INTERNALS.md`): single tooling run per checkout assumptions apply.
- `R-WT484`, `R-8YPZK` (`INTERNALS.md`): no GPL-family dependencies or copied source (stdlib Python only).

### Must change

None. (No spec files change; `scripts/spec-for`'s own module docstring and `.agents/validation.md` are updated as
tooling docs/inventory.)

### Planning checklist of concerns

- `R-3BX7G` (supervisor wire): No.
- `R-6D400` (terminal and agent host wire): No.
- `R-RDJKN` (release site and web): No.
- `R-ZM4W8` (persisted state): No.
- `R-QMPWJ` (running sessions): No.
- `R-C5698` (installer and updater layout): No.
- Path-independent concerns (older/newer wire or persisted format, restart/update survival, installer/updater/Mac
  bundle/release site, agent CLI surface or terminal output, outbound connection/credential/trust/destructive action,
  per-harness or per-provider branch outside named maps): All No (developer-only repo tooling).

## Release note

No release note needed.
