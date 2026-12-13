# Harden the agent records tool (Git floor, askpass, redaction, symlinks)

- Repository: `scode/farhelm` (the checkout the executing session runs in; every repository path below is
  repo-relative).
- Plan slug: `records-tool-fixes`
- Dependencies: none.

## The goal

Execute the 6 triaged review-feedback outcome(s) listed below from `TRIAGE_OUTCOMES.md` in accordance with
`review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": **one reviewable commit, bookmark, and
draft PR per outcome** in a single linear stack.

Each PR carries:

- the agreed code, test, documentation, and/or specification changes for its outcome (never split `fix spec+code` across
  PRs);
- removal of its `review_feedback_queue/<file>` file and its line in `review_feedback_queue/INDEX.md`;
- graduation of its entry from `TRIAGE_OUTCOMES.md` to the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final
  `Execution:` field recording the jj change ID, bookmark, and backfilled draft PR URL;
- any required changelog fragment per `AGENTS.md`, "Changelog fragments";
- any spec rule edit from `## Spec compliance` that belongs to the behavior that PR changes.

Planned stack (one draft PR per outcome):

1. PR 01 (`plan/records-tool-fixes/01-records-tool-git-version`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-records-tool-git-version-floor.md` (`review_feedback_queue/trailing-records-tool-git-version-floor.md`)
2. PR 02 (`plan/records-tool-fixes/02-records-tool-honors-ssh`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-records-tool-honors-ssh-askpass.md`
   (`review_feedback_queue/trailing-records-tool-honors-ssh-askpass.md`)
3. PR 03 (`plan/records-tool-fixes/03-records-backup-false-rewritten`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-records-backup-false-rewritten-history-alarm.md`
   (`review_feedback_queue/trailing-records-backup-false-rewritten-history-alarm.md`)
4. PR 04 (`plan/records-tool-fixes/04-records-config-parse-error`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-records-config-parse-error-bypasses-redaction.md`
   (`review_feedback_queue/trailing-records-config-parse-error-bypasses-redaction.md`)
5. PR 05 (`plan/records-tool-fixes/05-records-path-follows-symlinked`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-records-path-follows-symlinked-record-dir.md`
   (`review_feedback_queue/trailing-records-path-follows-symlinked-record-dir.md`)
6. PR 06 (`plan/records-tool-fixes/06-records-pattern-name-test`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-records-pattern-name-test-blind-to-sibling.md`
   (`review_feedback_queue/trailing-records-pattern-name-test-blind-to-sibling.md`)

### Acceptance criteria and execution complexity gate

Each PR must satisfy the verbatim **Completion criteria** recorded in its `TRIAGE_OUTCOMES.md` entry (quoted below under
`## Decisions already made`), the maintainer's 2026-12-13 planning answers below, and all applicable spec rules in
`## Spec compliance`.

**Execution complexity gate:** On every code-changing outcome, if implementing the fix reveals significant complexity
that this plan did not anticipate, stop before building complex unapproved machinery, push consistent earlier PRs, and
use `queue block` (`plans/.agents/executing.md`, "Executing one plan", step 10) to explain the cause so the maintainer
can decide whether to simplify, drop, or accept the complexity. This is a judgment gate on actual complexity, not a
line-count threshold.

## Decisions already made

### Global planning decisions (maintainer submission, 2026-12-13)

- **Execution mode:** Explicit No-workhorse mode (no `scode-galaxy-brain` or `scode-model-routing`).
- **Per-PR review gate:** Single fresh-context Opus 5.5 agent at high effort with the general review charter (no swarm).
- **Complexity gate:** Actual-complexity gate only (block via `queue block` on unexpected significant complexity; no
  line-count gate).

### Settled triage outcomes (verbatim from `TRIAGE_OUTCOMES.md`)

The entries below preserve the maintainer's triage decisions and completion criteria verbatim so the executor and
independent reviewers can check every implementation choice against the original record.

#### PR 01: `trailing-records-tool-git-version-floor.md`

- Outcome: `fix code`.
- Assessment: Verified on main (04a8d5a68) via code inspection and installed Git release notes; 2 of 2 merged sub-items
  confirmed in source/Git docs, host Git versions unverified. (1) xtask/src/records/backup.rs:97-128 runs
  `git fetch --porcelain --no-tags --no-write-fetch-head ...`; /usr/share/doc/git/RelNotes/2.41.0.txt:113-114 confirms
  `git fetch --porcelain` was added in Git 2.41. On older Git (e.g. Apple CLT Git 2.39, Debian 12 Git 2.39), git rejects
  `--porcelain` with a usage error and backup.rs:114-124 misclassifies it as Cause::Fetch ("could not fetch from the
  records repo"). (2) xtask/src/records/git.rs:45-70 (`child_env`) passes `http.extraHeader` and isolation settings via
  `GIT_CONFIG_COUNT`/`GIT_CONFIG_KEY_<i>`/`GIT_CONFIG_VALUE_<i>` (Git 2.31, RelNotes/2.31.0.txt:127-130) and
  `GIT_CONFIG_GLOBAL=/dev/null` (Git 2.32, RelNotes/2.32.0.txt:90-93). Git 2.28-2.30 silently ignores these env vars
  (`git init --initial-branch=main` in clone.rs:887 fails loudly below 2.28). No `git --version` check exists in
  xtask/src/records/ and .agents/agent-records.md states no minimum Git version. Unverified: whether any host actually
  running records or backup has Git < 2.41 or < 2.32. Checked specs: xtask/CONTRACT.md and xtask/INTERNALS.md have no
  rules yet.
- Decision: Accepted Q6 per-item recommendation (`fix code`: A small upfront version check and one-line note in the
  agent-records guide is cheap and avoids confusing failure alerts if backups ever run on a Mac with Apple's older
  bundled Git, while leaving you the option to discard if all your hosts already run modern Git.) on the 2026-12-12
  triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Add a startup Git version check in xtask/src/records/ (or replace `git fetch --porcelain` in
  xtask/src/records/backup.rs if supporting Git < 2.41 is desired, with a >= 2.32 floor for env-based config isolation)
  that fails cleanly with a clear minimum-version message; document the minimum Git version in .agents/agent-records.md;
  add unit tests for version parsing and refusal. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the
  feedback file and its index entry.
- Execution: pending.

#### PR 02: `trailing-records-tool-honors-ssh-askpass.md`

- Outcome: `fix code`.
- Assessment: Verified on main (04a8d5a68) via source inspection and installed gitcredentials(7) / git(1); 2 of 2 merged
  sub-items confirmed for code and Git prompt order, host env and Cloudflare 401-vs-403 unverified. Per
  gitcredentials(7) "REQUESTING CREDENTIALS", without a helper Git tries GIT_ASKPASS, then core.askPass, then
  SSH_ASKPASS, then the terminal; git(1) confirms GIT_TERMINAL_PROMPT=0 only disables terminal prompting. (1)
  xtask/src/records/git.rs:45-93 (`child_env`, `Git::at`) strips `GIT_*` and sets `GIT_TERMINAL_PROMPT=0` and
  `credential.helper=`, leaving `SSH_ASKPASS` intact and setting neither `GIT_ASKPASS` nor `core.askPass` (despite
  git.rs:21 "nothing may ever wait for a password"); SlotClone::open holds `.git/records.lock` (clone.rs:137-150) for
  the full run. Unverified for (1): whether Cloudflare Artifacts returns HTTP 401 (triggering credential prompt) vs 403
  on a rejected Bearer token, and whether executor hosts set SSH_ASKPASS + display. (2)
  scripts/test-records-git-credential.py:96-121 strips `GIT_*` and sets `GIT_CONFIG_NOSYSTEM=1`,
  `GIT_CONFIG_GLOBAL=/dev/null`, `GIT_TERMINAL_PROMPT=0`, leaving `SSH_ASKPASS` intact while calling
  `git credential fill` for `github.com` expecting non-zero exit (no Cloudflare premise needed; only requires running
  the test in a desktop session with SSH_ASKPASS set). Checked specs: xtask/CONTRACT.md, xtask/INTERNALS.md,
  scripts/CONTRACT.md have no rules yet; scripts/INTERNALS.md has no records-tool rules.
- Decision: Accepted Q6 per-item recommendation (`fix code`: The fix is only a few lines across two files and directly
  delivers the non-interactive guarantee both files already promise, preventing surprise hangs on Linux desktops.) on
  the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Prevent Git from invoking SSH_ASKPASS in both xtask/src/records/git.rs (remove SSH_ASKPASS and
  set GIT_ASKPASS="" or core.askPass="", and assert this in isolation_settings_are_always_present) and
  scripts/test-records-git-credential.py (remove SSH_ASKPASS and disable GIT_ASKPASS in
  test_attended_clone_command_configures_a_working_helper). If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the
  feedback file and its index entry.
- Execution: pending.

#### PR 03: `trailing-records-backup-false-rewritten-history-alarm.md`

- Outcome: `fix code`.
- Assessment: Verified on main (04a8d5a68) via source inspection and installed git-fetch(1) OUTPUT section.
  xtask/src/records/backup.rs:97-128 runs
  `git fetch --porcelain --no-tags --no-write-fetch-head <remote> refs/heads/*:refs/heads/*` and sets
  `rewritten = stdout.lines().any(|line| line.starts_with('!'))` (line 114), mapping any `!` line to Cause::Rewritten
  ("agent-records backup refused a rewritten history in the records repo; the backup kept the old history"). Installed
  git-fetch(1) OUTPUT explicitly defines `!` as "for a ref that was rejected or failed to update", covering local
  ref-update failures (e.g., lock contention, stale ref `.lock` file, ENOSPC, permissions) as well as non-fast-forward
  rejections. Note: git-fetch(1) OUTPUT shows `--porcelain` lines have the format
  `<flag> <old-object-id> <new-object-id> <local-reference>` (no reason/summary column on stdout), so verifying a real
  rewrite should check `git merge-base --is-ancestor <old> <new>` (or inspect stderr) rather than a non-existent
  porcelain summary field. Unverified: live reproduction of `cannot lock ref` emitting a `!` line in `--porcelain` mode
  was not executed (read-only). Checked specs: xtask/CONTRACT.md and xtask/INTERNALS.md have no rules yet.
- Decision: Accepted Q6 per-item recommendation (`fix code`: The whole point of a separate rewritten-history
  notification is to flag a possible destructive force-push, and confirming non-fast-forward via an ancestry check is a
  small, clean fix that avoids false alarms.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: In xtask/src/records/backup.rs, classify a failed fetch as Cause::Rewritten only when a `!` line
  represents an actual non-fast-forward update (e.g., verify with `git merge-base --is-ancestor <old> <new>` for
  non-zero old OIDs, or inspect stderr for non-fast-forward rejection), classifying local ref-update failures (stale
  lock, permission error, etc.) under Cause::Fetch (or a local-update cause). Add a test simulating a local ref lock
  failure alongside the existing rewritten-history test. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the
  feedback file and its index entry.
- Execution: pending.

#### PR 04: `trailing-records-config-parse-error-bypasses-redaction.md`

- Outcome: `fix code`.
- Assessment: Verified on main (04a8d5a68) via source inspection of xtask/src/records/ and cached
  toml-1.2.3+spec-1.1.0/src/de/error.rs. xtask/src/records/mod.rs:61-63 promises "Failure messages never quote the
  configured remote ... or the Cloudflare account id" (rationale in error.rs:33-35: messages end up in logs/reports that
  may be published). Two unredacted routes confirmed: (1) xtask/src/records/config.rs:115-116 maps
  ``toml::from_str(text)`` errors via ``e.to_string()``. In xtask/Cargo.lock:268 (``toml`` 1.2.3+spec-1.1.0),
  ``Display for toml::de::Error`` (src/de/error.rs:116-140) prints the offending raw source line
  (``{line_num} | {content}``). Because RawConfig and RawArtifacts use ``#[serde(deny_unknown_fields)]``, a typo,
  duplicate key, or syntax error on the ``remote`` or ``account_id`` line quotes the raw URL or account ID.
  ``toml::de::Error`` exposes ``message()`` (line 64) and ``span()`` (line 69) so line/column can be reported without
  echoing the line. (2) xtask/src/records/config.rs:168-181 echoes ``{value}`` directly in
  ``[artifacts] {key} \``{value}\` must be
  ...``, printing a mistyped ``account_id``. All three commands (mod.rs:159, mod.rs:188, backup.rs:66) return ``config::load(...)``errors before any``redact_remote`
  / account-id replacement (and unparsed values would not be known to the redactor anyway). Checked specs:
  xtask/CONTRACT.md and xtask/INTERNALS.md have no rules yet; CONTRACT/global.md R-BN9KY covers Farhelm's product trust
  boundary rather than xtask.
- Decision: Accepted Q6 per-item recommendation (`fix code`: The config parser already exposes the error message and
  position separately from the raw source line, so fixing both leaks takes about twenty lines and keeps the tool's
  redaction guarantee consistent.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: In xtask/src/records/config.rs, format TOML parse errors using `e.message()` and line/column
  derived from `e.span()` without echoing the raw config source line, and omit the rejected value when reporting invalid
  `[artifacts]` fields (name the key only). Add unit tests verifying that a malformed config line containing a fake
  remote URL or account ID does not echo either string in the failure message. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 05: `trailing-records-path-follows-symlinked-record-dir.md`

- Outcome: `fix code`.
- Assessment: Verified on main (04a8d5a68) via source inspection. xtask/src/records/mod.rs:174-177 (`path_with`) builds
  `clone.root().join(&directory)`, runs `fs::create_dir_all(&absolute)`, and prints it without checking whether the
  record directory or any parent component (`farhelm/`, `farhelm/plans/`, etc.) is a symlink; `create_dir_all` succeeds
  through a symlink to a directory. xtask/src/records/git.rs:32-40 (`FIXED_CONFIG`) does not set `core.symlinks=false`,
  so a Git mode `120000` tree entry in the remote repo is checked out as a real symlink during `sync`. Two routes into
  the remote exist: (a) via the tool itself — `snapshot_tree` (clone.rs:474-484) uses
  `ls-files -z --others --exclude-standard -- <directories>` + `update-index --add --remove`, and `matches`
  (clone.rs:672-684) handles symlinks as `120000` entries; (b) via plain git by any write-token holder. On another host,
  `path` returns the symlinked path inside the clone, so the next holder writes `log.md`/`notes/` into the symlink
  target outside the clone, and `push` snapshots only the symlink itself (reporting `nothing to push` or pushing the
  unchanged link) so the log never reaches the remote. Unverified: route (a) was confirmed by code inspection and
  standard Git behavior, not executed live. Checked specs: xtask/CONTRACT.md and xtask/INTERNALS.md have no rules yet;
  INTERNALS.md R-JZ3D1 covers hostile local accounts rather than cross-host repo contents.
- Decision: Accepted Q6 per-item recommendation (`fix code`: Agent records are strictly plain text logs and notes, so
  refusing symlinked record folders (and disabling symlink checkout in slot clones) is a small, clean safeguard against
  both stray writes outside the clone and silent log loss on push.) on the 2026-12-12 triage page (submission 1). The
  maintainer requires an actual-complexity gate.
- Completion criteria: In xtask/src/records/mod.rs and xtask/src/records/clone.rs (and/or git.rs), reject symlinks along
  a record directory's path components from the clone root (checking with `symlink_metadata`) before `path`
  creates/prints it and before `push` snapshots it, and consider setting `core.symlinks=false` in `FIXED_CONFIG` for
  slot clones since agent records never need symlinks. Add integration tests verifying a remote or local symlinked
  record directory is refused. If execution reveals significant complexity the plan didn’t anticipate, use `queue block`
  on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index
  entry.
- Execution: pending.

#### PR 06: `trailing-records-pattern-name-test-blind-to-sibling.md`

- Outcome: `fix code`.
- Assessment: Verified on main (04a8d5a68) via source inspection of xtask/tests/records.rs:1695-1750
  (`pattern_like_file_names_are_literal`, shifted from reviewed line 1410) and xtask/src/records/clone.rs:641-845. The
  test creates odd-named notes (`[a]*.md`, `?.md`, `:x.md`) and siblings (`ab.md`, `b.md`, `x.md` with `"keep\n"`),
  pushes v1, modifies only the odd-named notes locally on exec-1 and remotely on exec-2, then runs `path plan/b` to
  trigger `set_aside`. Because the siblings carry no local edits, if `GIT_LITERAL_PATHSPECS=1` were removed from
  xtask/src/records/git.rs:61, `set_aside`'s `git rm --cached`, `ls-tree`, and `git checkout old` (clone.rs:806-843)
  would glob-match `ab.md` and `b.md` and overwrite them with their own `"keep\n"` content from `old`, leaving them
  unchanged and `clone_status` empty — every assertion in the test would still pass. Furthermore, `:x.md` is passed as
  `farhelm/plans/a/notes/:x.md` so `:` is never leading (Git only interprets leading `:` as pathspec magic), and
  `only_own_changes` (clone.rs:716) has no sibling commits in the range to expose glob matching. The behavior itself
  remains guarded by the unit test `isolation_settings_are_always_present` in xtask/src/records/git.rs:295-298 asserting
  `GIT_LITERAL_PATHSPECS=1`. Checked specs: xtask/CONTRACT.md and xtask/INTERNALS.md have no rules yet.
- Decision: Accepted Q6 per-item recommendation (`fix code`: Strengthening the test takes only a handful of lines and
  turns a currently ineffective end-to-end check into one that actually catches regressions in how Git handles wildcard
  filenames.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In xtask/tests/records.rs (`pattern_like_file_names_are_literal`), give each sibling file
  (`ab.md`, `b.md`, etc.) an unpushed local edit on exec-1 before triggering set-aside and assert the local edit
  survives intact (with exactly the expected set-aside stderr lines), optionally add a remote sibling commit to exercise
  `only_own_changes`, and remove or clarify the inaccurate leading-colon `:x.md` claim since record paths always start
  with `farhelm/`. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that
  plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## Implementation outline and requirement sources

Keep the three requirement sources below distinct during execution and review:

1. **Maintainer requests and settled decisions:** The verbatim `TRIAGE_OUTCOMES.md` entries and 2026-12-13 planning
   decisions in `## Decisions already made`, plus the approved rule texts in `## Spec compliance`. Only the maintainer
   (or a `## Decisions` entry added later) may relax or reverse these.
2. **Binding repository constraints:** `AGENTS.md` (especially "The live install is off-limits", "Sharing the machine
   with other agents", "Code rules", "Conventional Commits", "Changelog fragments", and "Tests and validation"),
   `plans/AGENTS.md`, `plans/.agents/executing.md`, `plans/.agents/outside-files.md`,
   `review_feedback_queue/.agents/execute-outcomes.md`, `.agents/spec-compliance-review.md`, `.agents/validation.md`,
   `.agents/test-evidence.md`, `.agents/test-authoring.md` (whenever changing tests or fixtures), and every applicable
   module spec in `## Spec compliance`.
3. **Planner-proposed implementation outline (below):** Repository-grounded guidance from the fresh-context planning
   scope review, identifying existing mechanisms to reuse, traps to avoid, and stack ordering. The executor may replace
   or simplify planner-proposed mechanics when a smaller coherent design still satisfies all maintainer decisions and
   binding constraints (logging consequential choices as `DECISION`).

### Planner-proposed outline and reuse guidance

The 6-PR drafted plan `records-tool-fixes` is clean and lean: every PR maps 1:1 to a settled `fix code` outcome in
`outcomes.md` (per `execute-outcomes.md`) with no unnecessary subsystems or cross-repo duplication. Key intra-`xtask`
reuse points and guardrails are recorded in the findings report: respect `xtask`'s isolated Cargo workspace (do not
share code with `crates/`), promote `SlotClone::is_ancestor` (`clone.rs`) onto `Git::is_ancestor` (`git.rs`) for PR 03
rather than duplicating `merge-base --is-ancestor` in `backup.rs`, share one `SlotClone::check_record_dir` component
walk between `mod.rs::path_with` and `clone.rs::push` plus `core.symlinks=false` in `FIXED_CONFIG` for PR 05, keep
`Cause::Fetch` in PR 03 instead of adding a 5th notification cause, and run PR 01's Git version check once per command
(before `mint_read_token` in `backup`). No unresolved user decisions remain.

Cross-cutting: xtask/Cargo.toml is an isolated Cargo workspace with minimal deps; do not share Rust code with crates/
(e.g. crates/farhelm-supervisor/src/launch.rs::disable_git_prompts) or add crates like semver/regex.

- PR 01 (trailing-records-tool-git-version-floor.md): Extend xtask/src/records/git.rs with a small `parse_git_version` +
  `Git::check_version` invoked once per command (not per `Git::at` call): in `mod.rs::path_with` and `mod.rs::push_with`
  after permission checks, and in `backup.rs::run_with` under `Cause::Setup` BEFORE `mint_read_token`. Keep
  `git fetch --porcelain` in `backup.rs` (matches PR 01/PR 03 triage decisions); enforce either a single `>= 2.41` floor
  or split `>= 2.32` (`path`/`push`) / `>= 2.41` (`backup`). Document the floor in `.agents/agent-records.md` and add
  parsing/refusal unit tests in `git.rs`.
- PR 02 (trailing-records-tool-honors-ssh-askpass.md): Extend `xtask/src/records/git.rs` (`child_env` adds
  `("GIT_ASKPASS", "")`, `Git::at` calls `command.env_remove("SSH_ASKPASS")`, and unit tests assert both) and
  `scripts/test-records-git-credential.py` (`test_attended_clone_command_configures_a_working_helper` drops
  `SSH_ASKPASS` and sets `GIT_ASKPASS=""`).
- PR 03 (trailing-records-backup-false-rewritten-history-alarm.md): Promote `SlotClone::is_ancestor`
  (`xtask/src/records/clone.rs:564-578`, wrapping `git merge-base --is-ancestor`) onto
  `Git::is_ancestor(&self, dir: &Path, ...)` in `xtask/src/records/git.rs` and reuse it in both `clone.rs` and
  `xtask/src/records/backup.rs`. In `backup.rs`, parse `--porcelain` `! <old> <new> <ref>` lines, skip all-zero OIDs,
  and classify `Cause::Rewritten` only on `Ok(false)` (treating `Ok(true)` and `Err(_)` as existing `Cause::Fetch`, with
  no 5th `Cause` variant). Extend `BackupWorld` tests in `xtask/tests/records.rs` with a stale `refs/heads/main.lock`
  case.
- PR 04 (trailing-records-config-parse-error-bypasses-redaction.md): In `xtask/src/records/config.rs` (the repo's only
  non-test `toml::from_str`), add a small `format_toml_error(text, err)` helper using `toml::de::Error::message()` and
  1-based line/column from `err.span()` without echoing source lines, omit rejected values in `artifacts()` errors
  (`config.rs:167-196`), and add unit tests in `config.rs`.
- PR 05 (trailing-records-path-follows-symlinked-record-dir.md): Add `("core.symlinks", "false")` to `FIXED_CONFIG` in
  `xtask/src/records/git.rs` (asserted in `isolation_settings_are_always_present`), add one shared
  `SlotClone::check_record_dir(&self, relative: &str)` in `xtask/src/records/clone.rs` walking only components below
  `self.root` with `fs::symlink_metadata` (refusing symlinks and non-directories), call it from `mod.rs::path_with`
  (before `create_dir_all`) and inside `clone.rs::push`'s retry loop (after `self.sync`, before `snapshot_tree`), and
  add integration tests in `xtask/tests/records.rs`. Do not add a recursive scanner inside `snapshot_tree`.
- PR 06 (trailing-records-pattern-name-test-blind-to-sibling.md): Strengthen `pattern_like_file_names_are_literal` in
  `xtask/tests/records.rs:1691-1750` using existing `World` helpers (give siblings unpushed local edits before
  set-aside, assert they survive with exact set-aside stderr lines and expected `clone_status`; optionally exercise
  `only_own_changes`), and remove/clarify the inaccurate "leading `:`" comment there and in
  `xtask/src/records/git.rs:294`.

## Scope reassessment

Before implementing any substantial departure from the planner-proposed outline — for example a new parser, registry,
recovery protocol, compatibility layer, a new mechanism duplicating an existing one, or an unplanned generalization —
run a fresh-context review at your own model and effort with this exact charter:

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

Supply the maintainer's request and settled decisions, this outline, the current diff, and the proposed departure (what
changed, why it is necessary, and which simpler alternative was ruled out). A close reuse-versus-duplication call that
planning did not foresee is a routine fork when every option stays within agreed scope: decide it after reassessment and
log it as `DECISION`. Repeated corrective reviews of the same component also require reassessing its necessity before
another repair round. Reuse an existing review checkpoint where it can answer this question rather than adding extra
swarms. Give any same-model sub-agents bounded units within the outline; unapproved new mechanisms are outside their
task, and if discovered mid-unit they must leave that part unimplemented and report the dependency honestly.

## Checkout check

Your first action is to confirm that the nearest Git worktree or jj workspace containing your working directory (a
`.git` file counts as well as a `.git` directory; never walk past it to an enclosing checkout) has a remote pointing to
`scode/farhelm` on GitHub (SSH or HTTPS, with or without `.git`). If it does not, stop before the resume protocol, write
nothing (not even a log), and report the wrong checkout. Every project file path in this goal file is relative to the
root of the checkout you are running in.

## Resume protocol

Right after the checkout check (and after claiming the plan and reading the freshly fetched plan file from `main@origin`
with any `## Decisions`), obtain this plan's record directory with `cargo xtask records path plan/records-tool-fixes`
(`plans/.agents/outside-files.md`, "Files outside the repository"). Its `log.md` is this plan's working log — never
create a log file beside the checkout. Invoke the `agent-resumeable` skill on that `log.md` path. If `log.md` already
exists or open `plan/records-tool-fixes/*` PRs exist on GitHub, read the entire log, all open
`plan/records-tool-fixes/*` PRs, and any `## Decisions` section on `main@origin`, cross-check against GitHub (GitHub is
authoritative for what was pushed), and complete the resume check per `plans/.agents/executing.md`, "Executing one
plan", step 7 before doing new work. If neither exists, this is a fresh start.

## Execution mode

**No-workhorse mode** (explicit maintainer choice on 2026-12-13). Do not send any unit of your own decomposition to a
weaker model or lower effort than your own. Invoking, loading, or following `scode-galaxy-brain` or
`scode-model-routing` is forbidden at any point; if `scode-galaxy-brain` is already active when this run starts, this
explicit choice is the maintainer's instruction to stop it.

Same-model, same-effort sub-agents are allowed whenever they are likely to finish the work sooner without costing
quality, at your judgment (running concurrent writers in separate worktrees or jj workspaces and merging results back if
needed; you still own the `jjstack` stack and every PR). The required sub-agents listed in `plans/AGENTS.md`,
"Sub-agents this file requires" — the resume check, the cold reads of Blocked questions and reports, and the mandatory
spec-compliance reviews — are exempt from any delegation restriction and run as fresh-context, read-only native
sub-agents at your own model. The per-PR review gate below runs at its demanded model and effort, and scope reassessment
runs at your own model and effort. When a demanded model is not available natively, launch it via
`scode-harness-shellout`.

## PR discipline

- Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan". Build a single linear stack based
  on `main@origin` (or on this plan's own open `plan/records-tool-fixes/*` PRs when resuming, after a careful rebase
  onto `main@origin` per `.agents/careful-rebase.md`); never base on another plan's PRs.
- Name bookmarks `plan/records-tool-fixes/<nn>-<short-name>` (for example `plan/records-tool-fixes/01-...`).
- Every PR stays a **draft**. Never mark a PR ready, enable auto-merge, or merge.
- Restructure an earlier PR in this plan's stack rather than stacking a correction commit on top (including open PRs
  created by an earlier run of this plan). Do not create cross-PR churn within the stack.
- Never edit anything under `plans/` in any code or bookkeeping PR of this stack.
- Before every push of a `plan/records-tool-fixes/*` bookmark, run `scripts/plans-queue.py --repo scode/farhelm status`
  and confirm this plan's line still carries your claim ID, then push records
  (`cargo xtask records push plan/records-tool-fixes executor -m 'push <bookmark>'`), then push the bookmark, and log
  the pushed commit ID in `plan/records-tool-fixes`'s `log.md` (`plans/.agents/executing.md`, step 9).
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", and "Tests and validation" (plus
  `.agents/validation.md`, `.agents/test-evidence.md`, and `.agents/test-authoring.md` when touching tests or fixtures).
  Note that `## Release note` below is for release curation, not a substitute for per-PR changelog fragments
  (`plans/.agents/executing.md`, step 8).
- Record each PR's jj change ID and bookmark in its graduated `TRIAGE_OUTCOMES_ARCHIVE.md` entry before creating the PR,
  then backfill the draft PR URL into the same commit and re-push via `jjstack amend`.

## Review gate

Before finishing any PR in the stack, run an independent review as an explicit demand: a **single fresh-context Opus 5.5
agent at high effort** (no skill, no swarm) with this complete general charter: review the PR's changes for general
correctness (bugs, unhandled cases, broken invariants, wrong behavior against the goal's acceptance criteria), design
(whether the shape of the change fits the codebase and the goal, and whether a simpler shape would), and idiomatic code
for the languages involved; report findings to a named file in the executor's scratch directory, most severe first, with
the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Launch the reviewer natively if Opus 5.5 at high effort is available as a native sub-agent, otherwise through
`scode-harness-shellout` (never hardcode a CLI command here; follow that skill's harness files). Give the reviewer the
full charter above, the repo root resolved at run time, the commit range or bookmark to review, the relevant acceptance
criteria (and `.agents/test-authoring.md` verbatim when the PR changes tests or fixtures), and a private findings file
path in your scratch directory. Address what it finds before moving on.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` resource watchdog
(`scripts/watchdog` inside the `scode-build-goal` skill directory, resolved via `realpath` at run time; requires `deno`)
per `scode-build-goal`, "Resource watchdog" and `plans/.agents/outside-files.md`, "Files outside the repository".

- **Status file:** `farhelm-plan-records-tool-fixes-watchdog.json` in the parent directory of the executing checkout
  (derived per `scode-build-goal`, "Placing the files"), never inside the `plan/records-tool-fixes` record directory.
- **Watched paths (`--path`):** the executing checkout root, your home directory, the system temp directory (`/tmp`),
  the directory holding the status file, your session scratch directory, and any worktree or build directory later
  created on another filesystem (restart the sampler with it added). Sampling interval: 60 seconds; default alert
  thresholds.
- **Verification and operation:** Verify the mechanism first on throwaway status files in your scratch directory
  (`--interval 5`, `--synthetic-alert`, killed pid, `--stall-after 2`), then stop the throwaway runs. Arm observer
  first, then sampler (Claude Code Monitor tools at 30-minute timeout, Codex `skillette-codex-wake-on-exit`, or plain
  background fallback if neither mechanism is available or verification fails). Run `watchdog check --status <file>`
  before every new workload launch and at natural boundaries. On `ALERT`, `WORSE`, `STALE`, or `ERROR`, pause new
  launches immediately and reclaim owned worktrees/caches or restart a dead/hung sampler before resuming. Record monitor
  handles, watched paths, and delivery mode in `log.md`, reconcile any fresh earlier sampler on resume, and stop owned
  monitors when done.

## Decision logging

Log major design and implementation decisions in `plan/records-tool-fixes`'s `log.md` as they happen with a scannable
`DECISION` label and the alternatives considered, especially choices that could reasonably have gone another way.

## Unattended fallback

This plan runs unattended. Never ask the maintainer anything in conversation: no direct questions, no harness question
tool prompts, no offers of extra work, and no turns left waiting for confirmation (`plans/AGENTS.md`, "Unattended means
no questions").

- **Routine implementation forks** within the agreed scope, settled decisions, and module specs are yours to decide:
  pick the simplest option that fits, log it as `DECISION`, and keep going. Remove unnecessary planner-invented
  machinery when the requested behavior and repository constraints still hold.
- **Decisions only the maintainer can make** — a material scope expansion, a weakened guarantee, an omitted required
  behavior, an unlisted product-rule or approval-gated rule change, a rebase conflict needing a design choice, or an
  unexpectedly complex fix that trips the execution complexity gate — must **block** per `plans/.agents/executing.md`,
  "Executing one plan", step 10: push consistent work, write a clear maintainer-facing question (cold-read by a
  sub-agent for completeness and public-repo hygiene), push records, run `queue block`, and close. Never log a required
  authorization as a `DECISION`.
- **Notes and possible follow-ups** are never questions or blocks: record them as statements in the closing report
  (`plans/.agents/executing.md`, step 11).

## Done criterion

This goal is done when the linear stack of open draft `plan/records-tool-fixes/*` PRs (open, not ready, not merged)
covers every outcome listed in `## The goal`, every PR has passed its Opus 5.5 high review gate and required
spec-compliance reviews, all `review_feedback_queue/` removals and `TRIAGE_OUTCOMES.md` -> `TRIAGE_OUTCOMES_ARCHIVE.md`
graduations are in place, and the latest `## Decisions` entry on `main@origin` (if any) is satisfied. Delivering the
closing report (`plans/.agents/executing.md`, step 11) is the executor's closing step after the goal is done.

## Spec compliance

### Planning routing commands

```bash
python3 -B scripts/spec-for CONTRACT/global.md scripts/CONTRACT.md scripts/INTERNALS.md scripts/test-records-git-credential.py xtask/CONTRACT.md xtask/Cargo.lock xtask/INTERNALS.md xtask/src/records/backup.rs xtask/src/records/clone.rs xtask/src/records/config.rs xtask/src/records/git.rs xtask/src/records/mod.rs xtask/tests/records.rs
```

### Must honor

- R-JZ3D1 (INTERNALS.md): Keep PR 04/PR 05 scoped to accidental log redaction and cross-host symlink protection in xtask
  without adding hostile-local-account defense machinery.
- R-6HKFY (INTERNALS.md): Do not add per-checkout overlapping-run machinery beyond existing slot locking and accurate
  backup fetch-error classification.
- R-7NVTN (INTERNALS.md): Maintainer tooling is exempt, and this plan must not introduce any user-facing startup sweep
  or inter-process locking.
- R-WT484 (INTERNALS.md): Do not add GPL-family or modified MPL-2.0 dependencies or copied copyleft source in xtask/
  (its own workspace outside root deny.toml) or scripts/.

### Must change

None. No spec rule edits are planned for this plan.

### Concern checklist answers

- **R-3BX7G (supervisor wire):** no — changes only internal maintainer tooling (xtask/,
  scripts/test-records-git-credential.py) and .agents/agent-records.md; touches no farhelm-proto, helm, or supervisor
  wire message, framing, hello, stream, or stored launch.
- **R-6D400 (terminal and agent host wire):** no — touches neither crates/terminal-host, crates/agent-host, nor any
  terminal/agent host protocol, tag, negotiation, adoption, replay, snapshot, or checkpoint.
- **R-RDJKN (release site and web):** no — touches nothing fetched from get.farhelm.io or farhelm.io and nothing in the
  feedback endpoint.
- **R-ZM4W8 (persisted state):** no — touches no helm or supervisor database schema, product state-directory layout, or
  product defaults; xtask changes affect only maintainer slot clones under ~/.fh-records/ and backup error
  classification.
- **R-QMPWJ (running sessions):** no — touches no running Farhelm session, conversation resume path, terminal/agent
  host, or installed farhelm path.
- **R-C5698 (installer and updater layout):** no — touches nothing in the installer, updater, Mac app bundle, uninstall,
  or release publication pipeline.
- **Older/newer component wire/persisted format or snapshot fixtures:** no — no product wire message, protocol version,
  persisted row/file format, default, or snapshot fixture changes; PR 05 refuses symlinked record directories and sets
  core.symlinks=false in internal slot clones without altering the plain-text agent-records layout or trailer
  compatibility.
- **Surviving helm/supervisor/desktop restart or running sessions after an update:** no — neither the helm, supervisor,
  desktop app, nor running sessions are touched.
- **Installer/updater layout, Mac bundle, or release site:** no — none of the installer, updater, Mac bundle, or release
  site is touched.
- **CLI surface agents are taught or what an agent sees in its terminal:** no — the shipped farhelm agent CLI and
  session terminals are untouched; cargo xtask records subcommands, flags, exit codes, and stdout formats also stay
  unchanged (PR 01 adds an upfront minimum-Git-version error and documents it in .agents/agent-records.md).
- **Outbound connection, credential flow, trust decision, or destructive action:** no — no new outbound connection,
  credential flow, or destructive action is added; PR 02 tightens existing non-interactive Git isolation
  (SSH_ASKPASS/GIT_ASKPASS), PR 04 closes two config-parse redaction leaks, and PR 05 tightens symlink rejection in
  internal maintainer slot clones.
- **Per-harness or per-provider branch outside AGENTS.md Code rules:** no — touches no agent harness or
  disposable-environment provider code.

### Execution-time spec-compliance review

Run the mandatory fresh-context spec-compliance review (`.agents/spec-compliance-review.md`, sharded when
`scripts/spec-for` warns) on every PR that edits any spec file (CONTRACT, INTERNALS, product part, `SHARED/` contract,
or manifest) before the push that first carries that edit, and on the whole stack from its base on `main@origin` to its
tip before delivery (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11). If execution uncovers a rule
change not listed under `### Must change` above that needs the maintainer (a root product part rule or an approval-gated
rule), do not edit the rule or work around it — **block** via `queue block` with the rule ID, current text, and proposed
text (`plans/.agents/executing.md`, step 10).

## Release note

No release note needed.
