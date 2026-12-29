# Actionable launcher model, command, and folder validation

This goal file instructs an unattended executing session running in a checkout of `scode/farhelm`. It resolves four
launcher validation findings from the `user-experience-tweaks` effort as a three-PR linear stack:

1. `efforts/user-experience-tweaks/model-id-space-refused-at-launch.md`
2. `efforts/user-experience-tweaks/opencode-provider-refused-without-remedy.md`
3. `efforts/user-experience-tweaks/restart-with-hides-command-mistake.md`
4. `efforts/user-experience-tweaks/relative-folder-refused-in-internal-words.md`

Every project file path in this goal file is relative to the root of the checkout the executing session runs in.

## Dependencies

This plan runs **after `launcher-recents-and-waits.md`** has landed on `main` (`(after launcher-recents-and-waits.md)`),
because both plans edit overlapping session-launcher files.

## Checkout verification

Your first action is to verify that the nearest Git worktree or jj workspace containing your working directory (a `.git`
file counts as well as a `.git` directory or `.jj` directory; never fall back to an enclosing checkout) is a checkout of
`scode/farhelm`. A checkout matches when any of its remotes points at `scode/farhelm`, compared by host, owner, and
repository name (SSH and HTTPS URLs match, with or without `.git`).

If the nearest checkout does not match `scode/farhelm`, stop immediately before the resume protocol, write nothing
(including the working log), and tell the caller to start from a checkout of `scode/farhelm`.

## Resume protocol and run files

Right after checkout verification, resolve the plan's working log record by running
`cargo xtask records path plan/launcher-validation-errors` from the checkout root (`plans/.agents/outside-files.md`,
"Files outside the repository"). Its `log.md` is the working log for this run, and its `notes/` directory holds anything
a later holder needs. Never create a working log beside the checkout.

Invoke the `agent-resumeable` skill with that resolved `log.md` path:

- If `log.md` already exists, read it in full and cross-check it against reality (VCS state, open
  `plan/launcher-validation-errors/*` PRs on GitHub, and any `## Decisions` section appended to this goal file, per
  `plans/.agents/executing.md`, "Executing one plan", step 7) rather than starting over.
- If `log.md` does not exist, treat this as a fresh start.

The resource watchdog's status file is not part of the record: place it at
`farhelm-plan-launcher-validation-errors-watchdog.json` in the parent directory of the executing checkout (derived per
`scode-build-goal`, "Placing the files"), never inside the `plan/launcher-validation-errors` record directory.

## Execution mode

Run this goal in explicit **no-workhorse** mode:

- Do not send any unit of your own decomposition to a weaker model or a lower effort than your own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. Because no-workhorse was
  explicitly chosen, if `scode-galaxy-brain` is already active when the run starts, this goal file is the user's express
  instruction to stop it before continuing.
- Same-model, same-effort sub-agents are allowed at your judgment when they are likely to finish the work sooner without
  costing quality (running concurrent writers in separate worktrees or jj workspaces and merging results back when they
  could otherwise conflict). You still own the `jjstack` stack and every PR. Launch sub-agents natively when available,
  or through `$scode-harness-shellout` when a demanded model is unavailable natively.
- The per-PR review gate keeps its demanded model and effort (`opus` at `high` effort), and scope reassessment runs at
  your own model and effort.
- The required planning-system sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires", are exempt from
  any delegation ban and are never routed through galaxy-brain: the resume check, the cold reads of Blocked questions
  and delivery reports, the step 11 whole-stack spec-compliance review (`.agents/spec-compliance-review.md`), and the
  step 11 holistic user-facing text review (`.agents/user-facing-text-review.md`, hard-coded to `gemini-4-neon` at
  `high` effort via Antigravity).

## Resource watchdog

Right after the resume protocol and before launching any sub-agent or heavy workload, start the `scode-build-goal`
resource watchdog so memory and disk stay monitored for the rest of the run:

- **Script and status file.** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath`
  at run time. Put the status file at `farhelm-plan-launcher-validation-errors-watchdog.json` in the parent directory of
  the executing checkout, never inside the `plan/launcher-validation-errors` record directory.
- **Watched paths and thresholds.** Pass `--path` for the executing checkout root, the user's home directory, `/tmp`,
  the directory holding the status file, your own scratch directory, and any worktree or build directory you later
  create on another filesystem (restarting the sampler with it added; a removed path is measured at its nearest existing
  parent). Sample every 60 seconds using the script's default alert levels (a filesystem under 5 GiB free, or under a
  quarter of its size below 20 GiB, or under 10% free while under 20 GiB; memory, including any cgroup limit, under 10%
  available while under 4 GiB).
- **Verification.** In each session, before starting the real monitors, prove the delivery mechanism on throwaway status
  files in your scratch directory using `--interval 5`: a sampler with `--synthetic-alert` delivers `ALERT`; killing a
  sampler via the `pid` in its status file reports an exit; a sampler with `--stall-after 2`, watched by its own
  observer armed first, delivers `STALE` within two sample intervals of the missed sample. Stop all throwaway runs
  afterwards.
- **Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool first, then
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum 30-minute timeout. Keep
  both in step: whenever either is re-armed or restarted, stop the other, arm observer first then sampler, and run
  `watchdog check --status <file>`. An expiry notice is routine; a monitor exit is a monitoring failure.
- **Codex.** Arm `watchdog observe --status <file> --exit-on-event` first and `watchdog sample ...` second as two
  separate runs via `skillette-codex-wake-on-exit` (load `skillette` and follow that entry), then run `check`. On exit
  10, acknowledge the event and arm a fresh observer; on `STALE`, also stop the hung sampler via `wake-on-exit stop`,
  act on any alert in its `stdout.log`, arm a fresh sampler, and run `check`. Stop owned runs only through their
  handles.
- **Acting on alerts and failures.** Treat `ALERT`, `WORSE`, or a failing `check` for resource shortage as an
  instruction to act, not to note: pause new launches, reclaim run-owned worktrees or build caches, wait for or stop the
  offending workload, and resume launches only once `check` passes (if nothing you own can free enough, log a blocker
  and keep launches paused). On `STALE`, `ERROR`, a monitor exit, or `check` failing on heartbeat age or unreadable
  sources, pause launches until monitoring is restored and `check` passes (stopping any hung sampler first so two never
  write the same status file). Log repeated monitor failures as blockers. Run `watchdog check --status <file>` before
  every new workload launch and at natural boundaries.
- **Fallback and lifecycle.** If the harness lacks both mechanisms or verification fails, record that in `log.md`, run
  the sampler as a plain background process, and rely on `check` before launches and at boundaries (never poll on a
  timer or lengthen the interval; missing `deno` is a dead monitor pausing launches). Log monitor handles, paths, and
  delivery mechanism in `log.md` and carry them in handoffs. On resume, if the status file's heartbeat is still fresh,
  stop the earlier session's monitors (via logged handles or the status file's `pid`) before starting yours, ignore
  callbacks from runs you did not arm, and run `check` before the first launch. Stop owned monitors when the run closes.

## Goal and acceptance criteria

Give the session launcher immediate, plain-spoken validation for model IDs (including pasted spaces and unsupported
OpenCode providers), command and resume-command mistakes in Restart with…, and empty, relative, or `~user` folder paths,
matching the helm's and supervisor's authoritative checks with the same actionable guidance.

### Acceptance criteria

1. **Trim pasted outer whitespace and refuse invalid model IDs and OpenCode external providers immediately (PR 1 —
   `model-id-space-refused-at-launch.md` and `opencode-provider-refused-without-remedy.md`):**
   - Pasting or typing a model ID or family word with leading or trailing whitespace in the launcher's Model field trims
     outer whitespace before filtering, family lookup, catalog matching, custom-ID creation, and hand-off to a custom
     agent chosen later (`typed_model_for_custom_agent`): `" gpt-6-luna "` picks the catalog model `"gpt-6-luna"`,
     `" luna "` resolves the family word, `" custom-id "` applies `"custom-id"`, and spaced text handed to a registered
     custom agent chosen later arrives trimmed (`R-BFTM7`, `R-PZTP9`). Text that is only whitespace (such as `"   "`)
     counts as nothing typed (`model_typed` does not mark it as pending typed text, leaving/Enter restores the chosen
     model, and choosing a custom agent later receives `None`).
   - Model IDs that are empty, contain internal whitespace (such as `"GPT 6 Luna"`), contain control characters, start
     with `-`, exceed 256 bytes, or are one of Farhelm's reserved launch placeholders
     (`farhelm_proto::session_launch::is_reserved_placeholder`, such as `{cwd}`, `{farhelm_args}`, `{conversation}`) are
     refused immediately when applied in the Model field (Enter, blur, click outside, template press) with a
     plain-spoken message under Model (never
     `"model id must be one literal non-option argument without whitespace or control characters"`), keeping the text in
     the field and blocking Launch until fixed, cleared, or escaped (`R-BFTM7`). When no agent is chosen yet,
     `NeedsHarness` continues to win first; choosing a built-in agent retries the kept text and surfaces the syntax
     refusal automatically.
   - Entering a non-`opencode/` provider model (such as `"anthropic/claude-x"`) or an empty suffix (`"opencode/"`) under
     OpenCode is refused immediately under Model with an actionable remedy naming the control that clears a chosen
     model, for example:
     `"Farhelm can only choose OpenCode's own models. To use the model from your OpenCode configuration, leave Model blank (Agent default)."`
     (`R-DZD9X`, `R-HZN54`, `R-0GZCQ`).
   - **Precedence (`R-T25SQ`, `R-0WA5C`):** With OpenCode chosen, the shared model/provider check runs **before** the
     catalog ownership lookup, in the launcher just as it already does in the helm. A provider-qualified ID that other
     agents currently offer (such as `"openai/gpt-6-luna"`) therefore receives the OpenCode provider refusal and remedy
     rather than `"Switch to an agent that offers it"`. Bare names and family words (such as `"fable"`) keep
     `OwnedElsewhere`. Switching from OpenCode to an agent that accepts `provider/model` IDs (such as Pi or Goose)
     retries and applies the kept text automatically (`R-BFTM7`); switching from no agent to OpenCode retries and shows
     the OpenCode refusal.
   - `LaunchDraft::agent_refusal` also runs the same shared built-in model validator on a pre-populated built-in model
     (for example from a saved template holding `anthropic/claude-x` for OpenCode, since `check_template_save_values`
     does not check OpenCode's provider), so invalid stored models are refused before Launch in the same plain words
     naming **Agent default**. Run it before `selection_fits_catalog`, for the same reason as in the Model field.
   - **No echoed untrusted text (`R-N9C6S`, `R-07RYQ`):** The shared validator's errors are fixed plain strings and
     never interpolate the model ID or provider string supplied by the user or a host, because the launcher renders them
     as its own words.
   - **Shared exhaustive validator (`R-48XTJ`):** `LaunchHarness::validate_builtin_model_id` in
     `crates/farhelm-proto/src/launch.rs` refuses **exactly** what `crates/farhelm-helm/src/launches.rs`'s
     `validate_model_id` and `opencode_model_argument` refuse today (empty ID, >256 bytes, leading `-`, control
     characters, whitespace, reserved launch placeholders, and OpenCode's provider restriction) and **nothing more** (so
     `recompose` on exact copies of stored launches keeps working, `R-P3M2C`, `R-89YGK`). Its `match self` has explicit
     arms for every `LaunchHarness` variant — including `Custom` and non-model harnesses (`Grok`, `GrokBuild`, `Bash`,
     `Zsh`), with no `_` wildcard — while callers keep custom agents on `custom_agents::validate_model_or_effort` and
     non-model harnesses gated by `offers_model()`. Keep `MAX_MODEL_ID_BYTES` and `validate_model_id_shape` private to
     `crates/farhelm-proto/src/launch.rs`.
   - In `crates/farhelm-helm/src/launches.rs`, `validate_selection` calls `validate_builtin_model_id` (removing the
     private `validate_model_id` and the `selection.harness == LaunchHarness::OpenCode` branch), `opencode_model_guard`
     calls `LaunchHarness::OpenCode.catalog_model_id(model)` directly and returns `[String; 5]` (no `Result`), and
     `opencode_model_argument` is deleted.
   - Update comments and manifests: list `LaunchHarness::validate_builtin_model_id` in
     `crates/farhelm-supervisor/src/agent_kind/mod.rs`'s harness map; update `LaunchHarness::catalog_model_id`'s doc
     comment in `crates/farhelm-proto/src/launch.rs` to name `validate_builtin_model_id` as the owner of the provider
     decision; update `launcher/model.rs`'s doc comments ("exactly as typed" / "kept byte for byte" -> trimmed); and add
     `R-DZD9X` to `implements_rules` in `crates/gui/farhelm-gui/src/launcher/launch/CONTRACT.md`.
   - Update `CONTRACT/launcher-composer.md` (`R-BFTM7`), `CONTRACT/harness-opencode.md` (`R-DZD9X`), and
     `CONTRACT/launch-agent-options.md` (`R-PZTP9`, `R-0WA5C`) using the exact replacement text in `### Must change`.
   - Delete `efforts/user-experience-tweaks/model-id-space-refused-at-launch.md` and
     `efforts/user-experience-tweaks/opencode-provider-refused-without-remedy.md`, remove both entries and update the
     Launcher count in `efforts/user-experience-tweaks/INDEX.md`, and narrow
     `review_feedback_queue/checkout-refusal-blames-folder-path.md` (plus its `review_feedback_queue/INDEX.md` entry if
     needed, checking `TRIAGE_OUTCOMES.md` per `review_feedback_queue/AGENTS.md`, "Lifecycle") to the remaining checkout
     wrapper problem for other launch-prep refusals.

2. **Surface the exact command or resume-command validation error in Restart with… (PR 2 —
   `restart-with-hides-command-mistake.md`):**
   - `LaunchDraft::restart_refusal` returns `Some(capitalized(&error))` from `CommandLaunch::validate()` instead of
     discarding the error for the fixed `"Correct the command before restarting"` string, matching New, Clone, and
     Replace with (`R-0GZCQ`, `R-19H3A`, `R-V600X`).
   - Hovering Restart and pressing Restart with an invalid edited command or resume command (such as a missing or quoted
     `{conversation}` or `{farhelm_args}`) names whether the mistake is in the start command or resume command and
     states the exact rule (note: not every validator error includes a colon after the field name — e.g.
     `"Resume command must contain {farhelm_args} as a whole argument"` — so assert the field name and rule rather than
     a literal colon).
   - `request_tests.rs` and `restart_with_tests.rs` cover both start-command and resume-command mistakes in Restart
     with….
   - Delete `efforts/user-experience-tweaks/restart-with-hides-command-mistake.md` and remove its entry (updating the
     Launcher count) in `efforts/user-experience-tweaks/INDEX.md` in PR 2.

3. **Validate empty, relative, and `~user` folders locally in the launcher and rewrite supervisor refusals in plain
   words (PR 3 — `relative-folder-refused-in-internal-words.md`):**
   - Extract `FolderPathIssue::{Empty, NamedHome, Relative}` and `check_folder_path(folder: &str)` in
     `crates/farhelm-proto/src/launcher.rs`, reused by `check_template_save_values` with identical behavior (`R-V8RAK`,
     `R-2AMC4`, `R-A2R2Q`).
   - Have one method (`LaunchDraft::folder_path_issue`) be the single place deciding when the local syntax check applies
     (plain-folder mode, not managed checkout, not new environment, and not waiting for the host's folder default per
     `R-XH3G1`), and have `draft_refusal`, `Launcher::check_key`, `Launcher::folder_problem_line`, and `view.rs`'s
     Folder border highlight all ask it.
   - Use one wording helper mapping `FolderPathIssue` to plain words shared by the field warning line (prefixed with
     `"⚠ "`) and Launch refusal (no duplicated sentences with drifting punctuation):
     - `Empty`: `"Choose a folder"`
     - `Relative`: `"Start the folder with / or ~/, for example ~/projects/app"` (fixed example rather than echoing raw
       typed text)
     - `NamedHome`: `"~user isn't supported. Use ~, or start the folder with / or ~/"`
   - Render the local folder warning line with an accessible role and name (`R-R6TZG`, for example via
     `choices::status_line` or a `HostSentence` with only app words rather than a bare text child).
   - Local syntax warnings appear immediately without contacting a host (including when the host is disconnected, and
     while typing in Folder — since pressing Enter without highlighting a dropdown row attempts to launch with that
     text), highlight the Folder address border (`palette.warn`), suppress the automatic `POST /api/browse-directory`
     check (`check_key` returns `None`), and clear as soon as the path starts with `/`, is `~`, or starts with `~/`.
   - For syntactically valid paths (`~`, `~/...`, `/...`), the automatic 150 ms host folder check remains advisory,
     connected-host-only, and warns only on missing/non-directory replies (`R-6S59J`, `R-WEB5Y`, `R-E2B4V`, `R-X1DWV`).
   - In `crates/farhelm-supervisor/src/service/core.rs`:
     - Extract one `relative_cwd_error(cwd: &str) -> RequestError` helper shared by `ensure_cwd_usable` and
       `ensure_browse_cwd_usable`, replacing
       `"working directory is not absolute: ... (a relative path would resolve against the supervisor process, not the client)"`
       with plain folder guidance that keeps `ErrorKind::InvalidRequest`, the offending path (reading cleanly when `cwd`
       is empty, e.g. from Browse with an empty Folder or `--cwd ""`), `"absolute"`, and `"~/"` clues (and contains none
       of the three phrases `FolderProblem::recognize` matches: `"working directory does not exist: "`,
       `"working directory is not a directory: "`, `"working directory is not usable: "`, per `R-9K7JW`).
     - In `expand_tilde_path`, keep `{subject}` and stay **neutral about what the path names** (because it also serves
       `"custom agent command"` at `core.rs:10841`, session file downloads via `expand_tilde_cwd` in `downloads.rs:79`,
       and checkout roots at `core.rs:11196`): simply delete the internal-jargon parenthetical
       `"(expanded against the supervisor's own home)"` from the `~user` error (leaving the rest of the sentence intact
       so it stays valid for every subject and keeps `~other`, `not`, and `~/path` for existing tests). Never put
       folder-only advice in `expand_tilde_path`.
     - Update the comments in `core.rs` (around lines 4518 and 4574) that quote the replaced `"not absolute"` wording,
       refresh test docstrings quoting replaced text in `launcher/folder_check_tests.rs` (around lines 57–58, 196, and
       208) and `crates/farhelm/tests/e2e/session_lifecycle.rs` (around line 1400), and update
       `launcher/view/folder_check.rs`'s module docs to distinguish the immediate local path check (which refuses
       Launch, citing `R-NEW`) from the advisory host check (`R-6S59J`, `R-WEB5Y`, `R-X1DWV`).
   - Update `CONTRACT/launcher-flow.md` (add `R-NEW` with a minted rule ID; update `R-WEB5Y`, `R-E2B4V`, `R-X1DWV`;
     leave `R-6S59J` untouched), update `CONTRACT/session-creation.md` (`R-6F1W6` disambiguation + `R-NEW`
     cross-reference), and add `R-NEW`'s minted ID, `R-JH3ZF`, and `R-A9P49` to `implements_rules` in
     `crates/farhelm-proto/src/launch/CONTRACT.md`.
   - Delete `efforts/user-experience-tweaks/relative-folder-refused-in-internal-words.md`, remove its entry and update
     the Launcher count in `efforts/user-experience-tweaks/INDEX.md`, narrow
     `efforts/user-experience-tweaks/agent-create-relative-folder-refused-late.md` (and its `INDEX.md` line) to the
     remaining post-approval timing issue without quoting the replaced supervisor wording, narrow
     `review_feedback_queue/slash-text-becomes-unusable-folder.md`,
     `review_feedback_queue/folder-with-stray-space-reported-missing.md`, and
     `review_feedback_queue/pasted-github-address-offered-as-folder.md` (plus their `review_feedback_queue/INDEX.md`
     lines if descriptions change, checking `TRIAGE_OUTCOMES.md` per `review_feedback_queue/AGENTS.md`, "Lifecycle"),
     and **remove this plan's `TODO.md` entry in PR 3** (the last code PR).

## Decisions already made

- **Scope:** Keep all four findings focused and unambiguous; drop out-of-scope polish (do not redesign `command_fields`
  with live inline per-keystroke command warnings across all modes, and do not tighten `check_template_save_values`
  beyond its existing `R-V8RAK` / `R-2AMC4` contract).
- **Execution mode:** Explicit `no-workhorse` mode (no `scode-galaxy-brain`, no `scode-model-routing`).
- **Per-PR review gate:** Option 1 — a single fresh-context agent on **`opus` at `high` effort** with the general review
  charter below, before finishing each PR.
- **Effort brief:** This is an ordinary code plan. Leave `efforts/user-experience-tweaks.md` untouched (do NOT edit
  `Status:`, direction, existing decisions, `## Review of ...`, or add new TODOs). Reassess the effort in the delivery
  report, explaining what you learned and recommending how much to take on next (or stopping).
- **Docs pages:** Do NOT edit user-facing docs pages under `website/src/content/docs/` (the `custom-agent-contract.md`
  exception does not apply here) or `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit docs
  pages"). Only add a brief factual pointer note in `website/docs-notes.d/` if a subtle non-obvious gotcha would
  otherwise be missed during a future docs refresh.

## Implementation outline and requirement sources

### Requirement sources

- **User requirements and settled decisions:** The four verbatim effort findings in `efforts/user-experience-tweaks/`
  (`model-id-space-refused-at-launch.md`, `opencode-provider-refused-without-remedy.md`,
  `restart-with-hides-command-mistake.md`, `relative-folder-refused-in-internal-words.md`), the Product Council
  principles (focused, unambiguous, plain-spoken validation), no-workhorse execution, and the `opus` `high` per-PR
  review gate.
- **Binding repository constraints:**
  - `INTERNALS.md` `R-48XTJ` and `AGENTS.md`, "Code rules": per-harness validation belongs in an exhaustive method on
    `LaunchHarness` in `crates/farhelm-proto/src/launch.rs` (listed in
    `crates/farhelm-supervisor/src/agent_kind/mod.rs`), never `kind == X`, `matches!`, or a `_` arm over harnesses in
    shared code.
  - `CONTRACT/global.md` `R-0GZCQ`, `R-EF0DR`, `R-KJ5VF`: every failed operation surfaces a concrete, actionable error
    matching the subject it is about, and the same command mistake reads the same across launcher modes.
  - `CONTRACT/security.md` `R-07RYQ`, `CONTRACT/keyboard-focus.md` `R-R6TZG`, and
    `crates/gui/farhelm-gui/src/components/CONTRACT.md` `R-N9C6S`, `R-BHA03`, `R-ZXHK1`: host-supplied text outside a
    terminal is escaped via `HostSentence`; shared validator errors rendered as plain app strings never interpolate
    user- or host-supplied model or provider text; warning text reaches assistive technology; warning highlights use
    theme tokens.
  - `CONTRACT/launcher-composer.md` `R-BFTM7`, `R-QXVGM`, `R-ZVB57`; `CONTRACT/launch-agent-options.md` `R-KRCHY`,
    `R-N4N6K`, `R-58YZZ`, `R-98DHP`, `R-0WA5C`, `R-XB084`, `R-PZTP9`; `CONTRACT/harness-opencode.md` `R-HZN54`,
    `R-DZD9X`, `R-0G9ZE`.
  - `crates/farhelm-helm/src/launches/INTERNALS.md` `R-T25SQ`, `R-YC8TH`, `R-Y5W0R` and `launches/CONTRACT.md`
    `R-NZB2S`, `R-DHX8N`, `R-MDN9D`, `R-QWZHF`; `crates/farhelm-supervisor/src/agent_kind/CONTRACT.md` `R-B4ZCE`.
  - `CONTRACT/launcher-flow.md` `R-JH3ZF`, `R-A9P49`, `R-4S0VS`, `R-6S59J`, `R-WEB5Y`, `R-E2B4V`, `R-X1DWV`, `R-46T81`;
    `crates/gui/farhelm-gui/src/launcher/INTERNALS.md` `R-XH3G1`, `R-392EN`, `R-4KRJE`; `CONTRACT/session-creation.md`
    `R-6F1W6`, `R-Q8HQG`, `R-14MQV`; `CONTRACT/sessions-lifecycle.md` `R-RXD4A`, `R-19H3A`, `R-V600X`, `R-QV5GD`;
    `CONTRACT/sessions-restart.md` `R-2S4A6`.
  - `CONTRACT/templates.md` `R-V8RAK`, `R-2AMC4`, `R-94924` and `crates/farhelm-proto/src/launch/CONTRACT.md` `R-A2R2Q`,
    `R-5EZHH`, `R-JGKYE`: keep existing template save and stored-template semantics intact when extracting
    `check_folder_path`.
  - `review_feedback_queue/AGENTS.md`, "Lifecycle": narrow review-queue items that this stack partly addresses in the
    same PR.
  - `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, `.agents/validation.md`,
    `.agents/test-authoring.md` (supply `.agents/test-authoring.md` verbatim to the reviewer when changing tests; run
    `python -B scripts/check-test-sleeps.py` when changing Rust tests), and `website/AGENTS.md`.
- **Planner-proposed implementation choices:**
  - Slice the 4 findings into 3 PRs (combining the two model-validation findings in PR 1 because they share one
    `LaunchHarness::validate_builtin_model_id` seam, keeping Restart with command validation in PR 2, and local +
    supervisor folder-path validation in PR 3).
  - Trim typed model text in one private accessor in `launcher/view/model_field.rs` (covering all seven semantic reads,
    including `typed_model_for_custom_agent`, while leaving raw literal comparisons untouched and leaving
    `farhelm-proto`'s `is_catalog_family_word` / `matches_family_word` untrimmed), and also trim `draft` at entry to
    `model_enter_target` so GPUI-free tests exercise the same contract.
  - Use a fixed example (`~/projects/app`) in the launcher's relative-folder message rather than echoing raw typed text,
    so inputs like `.` or `../foo` still get a sensible example and no raw text is interpolated.
  - Keep `check_folder_path` exact (`folder.is_empty()` -> `Empty`, `"~"` / `"~/"` / `"/"` -> `Ok`, other `"~..."` ->
    `NamedHome`, else `Relative`) so `check_template_save_values` preserves identical behavior while the launcher reuses
    it directly.

### Existing mechanisms reused and generalized

- **`LaunchHarness` exhaustive methods (`crates/farhelm-proto/src/launch.rs`, alongside `catalog_model_id`):** Add
  private `MAX_MODEL_ID_BYTES`, private `validate_model_id_shape`, and exhaustive
  `LaunchHarness::validate_builtin_model_id`, replacing `validate_model_id`, `opencode_model_argument`, and the
  non-exhaustive `selection.harness == LaunchHarness::OpenCode` check in `crates/farhelm-helm/src/launches.rs`.
  `opencode_model_guard` reuses `LaunchHarness::OpenCode.catalog_model_id(model)` directly and returns `[String; 5]`.
- **`ModelEnterTarget` and `Unapplied::Refused` (`crates/gui/farhelm-gui/src/launcher/model.rs`,
  `view/model_field.rs`):** Add `ModelEnterTarget::InvalidModel(String)` so invalid model syntax and OpenCode provider
  refusals flow through the existing `Unapplied::Refused` path (`launcher-model-error` in yellow warning ink, text kept
  in field, retried on agent switch, blocking Launch via `model_pending()`). In `model_enter_target`, check
  `current.validate_builtin_model_id(draft)` before catalog ownership so OpenCode's provider refusal beats
  `OwnedElsewhere` for provider-qualified IDs like `openai/gpt-6-luna`.
- **`CommandLaunch::validate` and `capitalized` (`crates/gui/farhelm-gui/src/launcher/request.rs`):** Reuse the exact
  same `Some(capitalized(&error))` path in `restart_refusal` that `draft_refusal` already uses for New, Clone, and
  Replace with.
- **`check_folder_path` (`crates/farhelm-proto/src/launcher.rs`):** Extract
  `FolderPathIssue::{Empty, NamedHome, Relative}` and `check_folder_path(folder: &str)` from
  `check_template_save_values` and reuse it through one `LaunchDraft::folder_path_issue` predicate and one wording
  helper across `draft_refusal`, `Launcher::check_key`, `Launcher::folder_problem_line`, and `view.rs`'s Folder border
  highlight.
- **Supervisor relative-cwd refusal helper (`crates/farhelm-supervisor/src/service/core.rs`):** Extract one
  `relative_cwd_error(cwd: &str) -> RequestError` helper shared by `ensure_cwd_usable` and `ensure_browse_cwd_usable`,
  eliminating the duplicated error string, and remove only the internal parenthetical from `expand_tilde_path`.

### PR slicing

1. **PR 1 (`plan/launcher-validation-errors/01-model-validation`):**
   `fix: trim launcher model IDs and validate model syntax and OpenCode provider early`
   - `crates/farhelm-proto/src/launch.rs`: add private `MAX_MODEL_ID_BYTES`, private `validate_model_id_shape`, and
     exhaustive `LaunchHarness::validate_builtin_model_id` (fixed-text errors, exact parity with existing helm checks
     including empty ID and every `RESERVED_PLACEHOLDERS` entry, explicit arms for `Custom` and non-model harnesses);
     update `catalog_model_id`'s doc comment to name `validate_builtin_model_id`; add table unit test covering every
     invalid shape, every reserved placeholder, `opencode/`, and foreign providers under OpenCode vs Pi/Goose.
   - `crates/farhelm-supervisor/src/agent_kind/mod.rs`: list `LaunchHarness::validate_builtin_model_id` in the harness
     map doc comment.
   - `crates/farhelm-helm/src/launches.rs`: call `validate_builtin_model_id` in `validate_selection`, delete
     `validate_model_id` and `opencode_model_argument`, have `opencode_model_guard` call
     `LaunchHarness::OpenCode.catalog_model_id(model)` and return `[String; 5]`, and update unit tests.
   - `crates/gui/farhelm-gui/src/launcher/model.rs`, `view/model_field.rs`, `request.rs`, `model_tests.rs`,
     `typed_model_tests.rs`, `request_tests.rs`: add one private trimmed-text accessor in `model_field.rs` for all seven
     semantic reads (including `typed_model_for_custom_agent`), treat whitespace-only text as nothing typed in
     `model_typed`, trim in `model_enter_target` and run `validate_builtin_model_id` before catalog ownership when a
     harness is chosen, keep `NeedsHarness` first when no harness is chosen, add
     `ModelEnterTarget::InvalidModel(String)`, run `validate_builtin_model_id` before `selection_fits_catalog` in
     `agent_refusal` for pre-populated built-in models (templates), update `model.rs` doc comments, and add/update tests
     (outer spaces on catalog/family/custom/custom-agent hand-off, whitespace-only input, `openai/gpt-6-luna` on
     OpenCode with another agent owning it both typed and pre-populated in a draft with catalog loaded,
     template-supplied `anthropic/...` cleared via Agent default, reserved placeholder, switching between OpenCode and
     Pi/Goose).
   - `CONTRACT/launcher-composer.md` (`R-BFTM7`), `CONTRACT/harness-opencode.md` (`R-DZD9X`),
     `CONTRACT/launch-agent-options.md` (`R-PZTP9`, `R-0WA5C`), and
     `crates/gui/farhelm-gui/src/launcher/launch/CONTRACT.md` (add `R-DZD9X` to `implements_rules`).
   - Delete `efforts/user-experience-tweaks/model-id-space-refused-at-launch.md` and
     `efforts/user-experience-tweaks/opencode-provider-refused-without-remedy.md`; remove both lines and update the
     Launcher count in `efforts/user-experience-tweaks/INDEX.md`; narrow
     `review_feedback_queue/checkout-refusal-blames-folder-path.md` (and `review_feedback_queue/INDEX.md` if needed);
     add changelog fragment in `releasing/changelog.d/`.
2. **PR 2 (`plan/launcher-validation-errors/02-restart-command-error`):**
   `fix: show exact command validation errors in Restart with`
   - `crates/gui/farhelm-gui/src/launcher/request.rs` (`restart_refusal` returns `Some(capitalized(&error))`).
   - `crates/gui/farhelm-gui/src/launcher/request_tests.rs`, `restart_with_tests.rs` (cover both start-command and
     resume-command validation errors in Restart with…).
   - Delete `efforts/user-experience-tweaks/restart-with-hides-command-mistake.md`; remove its line and update the
     Launcher count in `efforts/user-experience-tweaks/INDEX.md`; add changelog fragment in `releasing/changelog.d/`.
3. **PR 3 (`plan/launcher-validation-errors/03-folder-path-validation`):**
   `fix: validate relative, empty, and ~user folders locally with plain wording`
   - `crates/farhelm-proto/src/launcher.rs`: extract `FolderPathIssue` and `check_folder_path`, reused by
     `check_template_save_values`, with unit tests.
   - `crates/gui/farhelm-gui/src/launcher/request.rs`, `view/folder_check.rs`, `view.rs`, `request_tests.rs`,
     `folder_check_tests.rs`: add single `LaunchDraft::folder_path_issue` predicate and single wording helper, wire
     `draft_refusal`, `check_key`, `folder_problem_line` (accessible role and name per `R-R6TZG`), and Folder border
     highlight, update `folder_check.rs` module docs and stale `folder_check_tests.rs` docstrings quoting old `R-WEB5Y`
     / `R-6F1W6` text, and test empty, relative, and `~user` paths including on a disconnected host with no
     `browse-directory` request sent.
   - `crates/farhelm-supervisor/src/service/core.rs`: extract `relative_cwd_error` shared by `ensure_cwd_usable` and
     `ensure_browse_cwd_usable` (reading cleanly when `cwd` is empty), remove only the
     `"(expanded against the supervisor's own home)"` parenthetical from `expand_tilde_path`, update the stale
     `"not absolute"` comments at lines ~4518 and ~4574, and update unit tests.
   - `crates/farhelm/tests/e2e/session_lifecycle.rs`: verify updated plain wording in relative/`~user` e2e tests and
     refresh the doc comment quoting `"not absolute"` around line 1400.
   - `CONTRACT/launcher-flow.md` (add `R-NEW` with a minted ID; update `R-WEB5Y`, `R-E2B4V`, `R-X1DWV`),
     `CONTRACT/session-creation.md` (`R-6F1W6`), and `crates/farhelm-proto/src/launch/CONTRACT.md` (add `R-NEW`'s minted
     ID, `R-JH3ZF`, and `R-A9P49` to `implements_rules`).
   - Delete `efforts/user-experience-tweaks/relative-folder-refused-in-internal-words.md`; remove its line and update
     the Launcher count in `efforts/user-experience-tweaks/INDEX.md`; narrow
     `efforts/user-experience-tweaks/agent-create-relative-folder-refused-late.md` (and its `INDEX.md` line); narrow
     `review_feedback_queue/slash-text-becomes-unusable-folder.md`,
     `review_feedback_queue/folder-with-stray-space-reported-missing.md`, and
     `review_feedback_queue/pasted-github-address-offered-as-folder.md` (and `review_feedback_queue/INDEX.md` if
     needed); remove this plan's `TODO.md` entry; add changelog fragment in `releasing/changelog.d/`.

### Validation approach

Follow `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, and the applicable entries in
`.agents/validation.md` (read `## Finishing work` and only the applicable check entries). Run targeted tests per PR via
`python3 scripts/record-test-run.py` (using boats or the SSH test worker when slot settings grant them per
`plans/.agents/executing.md`, step 8):

- PR 1: targeted unit tests in `farhelm-proto` (`launch`), `farhelm-helm` (`launches`), and `farhelm-gui`
  (`launcher::model_tests`, `launcher::typed_model_tests`, `launcher::request_tests`, `launcher::view_tests`), plus
  `cargo clippy` on touched crates, `python -B scripts/check-test-sleeps.py`, `python3 -B scripts/spec-for check`,
  `python3 releasing/check-changelog.py format`, and `dprint check` on edited Markdown.
- PR 2: targeted `farhelm-gui` tests (`launcher::request_tests`, `launcher::restart_with_tests`), plus `cargo clippy`,
  `python -B scripts/check-test-sleeps.py`, `python3 -B scripts/spec-for check`,
  `python3 releasing/check-changelog.py format`, and `dprint check` on edited Markdown.
- PR 3: targeted tests in `farhelm-proto` (`launcher`), `farhelm-gui` (`launcher::request_tests`,
  `launcher::folder_check_tests`, `templates::fields_tests`), `farhelm-supervisor` (`tilde_expansion_covers_every_form`
  and `browse` tests), and `farhelm` e2e (`create_with_relative_cwd_is_rejected`,
  `create_with_tilde_user_cwd_is_rejected`), plus `cargo clippy`, `python -B scripts/check-test-sleeps.py`,
  `python3 -B scripts/spec-for check`, `python3 -B scripts/todo-picker.py check`,
  `python3 releasing/check-changelog.py format`, and `dprint check` on edited Markdown.

## Scope reassessment

Before implementing a substantial departure from the outline above, run a fresh-context review at your own model and
effort with the full planning charter below. Supply the original request, settled decisions, this outline, the current
diff, and the proposed departure (what changed, why it is necessary, and which simpler alternative was ruled out). A new
parser, installation registry, recovery protocol, or compatibility layer can signal such a departure, and so can a new
mechanism that does the job of an existing one or a generalization the outline did not plan. A close
reuse-versus-duplication call that planning did not foresee is a routine fork when every option stays within the agreed
scope: decide it after the reassessment and log it as `DECISION`. Repeated corrective reviews of the same component also
require reassessing its necessity before another repair round. Give any same-model sub-agents bounded units within the
outline; unapproved new mechanisms are outside their task.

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

## PR discipline

- Build one linear stack of draft PRs using the `jjstack` skill on top of `main@origin` (or on top of this plan's own
  open `plan/launcher-validation-errors/*` PRs on resume, set up per `plans/.agents/executing.md`, step 6). Never stack
  on another plan's PRs and never rebase onto `main@origin` mid-stack.
- Name bookmarks `plan/launcher-validation-errors/01-model-validation`,
  `plan/launcher-validation-errors/02-restart-command-error`, and
  `plan/launcher-validation-errors/03-folder-path-validation`.
- Keep every PR as a draft; never mark a PR ready and never merge.
- Within a run, restructure a PR that needs fixing rather than stacking a correction commit on top (including open PRs
  built by an earlier run).
- Never edit anything under `plans/`.
- Follow `AGENTS.md`, "Conventional Commits" for commit messages and PR titles, and `AGENTS.md`, "Changelog fragments"
  for `releasing/changelog.d/` fragments (one per PR; note any departure from `## Release note` in the fragment's
  context paragraphs per `plans/.agents/executing.md`, step 8).

## Review gate

- **Per-PR code review (explicit demand):** Before finishing each PR, run a single fresh-context reviewer on **`opus` at
  `high` effort** (natively if available, else through `$scode-harness-shellout`). Supply the repo root (filled in at
  run time), the commit range or bookmark to review, the private findings file path in your scratch directory, the
  verbatim text of `.agents/test-authoring.md` whenever the PR changes tests or fixtures, and this full charter:
  > Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against
  > the goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether
  > a simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most
  > severe first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS
  > state. Address every concrete finding before moving on to the next PR.
- **No per-PR spec-compliance review:** Do NOT run spec-compliance review on individual PRs
  (`plans/.agents/executing.md`, step 8).
- **Whole-stack step 11 reviews:** Once all three PRs pass their per-PR code review gate and the done criterion holds,
  run:
  1. One whole-stack spec-compliance review over `<stack-base>..<tip>` per `plans/.agents/executing.md`, step 11 and
     `.agents/spec-compliance-review.md`.
  2. One holistic user-facing text review over `<stack-base>..<tip>` per `.agents/user-facing-text-review.md`
     (hard-coded to **`gemini-4-neon` at `high` effort via Antigravity**), because this stack adds and modifies
     user-visible launcher and error wording. Fold accepted wording improvements back into their owning PRs and update
     affected tests.

## Decision logging and unattended fallback

- Log every non-trivial implementation choice in `log.md` with a scannable `DECISION` label and the alternatives
  considered.
- Follow `plans/AGENTS.md`, "Unattended means no questions" and `plans/.agents/executing.md`, step 10 (Blocking): never
  ask the maintainer anything in conversation, not even an optional question or offer of more work. Settle routine
  implementation forks within agreed scope and log them as `DECISION`; block via `queue block` only on a decision that
  requires the maintainer (such as an unlisted rule change meeting `.agents/spec-compliance-review.md`, "Rules that need
  the maintainer", a material scope expansion, or an ambiguous conflict). Things worth knowing and potential follow-ups
  belong in the delivery report.

## Done criterion

The goal is complete when all three draft PRs exist in a linear stack on GitHub, every PR has passed its `opus` `high`
per-PR review gate, all four finding files are deleted from `efforts/user-experience-tweaks/` and removed from
`efforts/user-experience-tweaks/INDEX.md`, the partly resolved effort and review-queue files are narrowed in their
owning PRs, this plan's `TODO.md` entry is removed in PR 3, all validation checks pass, the whole-stack step 11
spec-compliance review and user-facing text review are resolved, and any `## Decisions` entry on this plan is satisfied.
Delivering the report is the executor's closing step (`plans/.agents/executing.md`, step 11).

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Must honor

- `CONTRACT/global.md` `R-0GZCQ`, `R-EF0DR`, `R-KJ5VF`: Every failed operation and unsupported configuration surfaces a
  concrete, actionable error that fits the subject it is about (including non-folder callers of `expand_tilde_path` and
  a pre-populated OpenCode template model), and the same command mistake reads the same across launcher modes.
- `INTERNALS.md` `R-48XTJ`: Exhaustive per-harness dispatch in `crates/farhelm-proto/src/launch.rs` (listed in
  `crates/farhelm-supervisor/src/agent_kind/mod.rs`), with explicit arms for custom agents and non-model harnesses; no
  `kind == X`, `matches!`, or `_` arm over harnesses in shared code.
- `CONTRACT/security.md` `R-07RYQ`, `CONTRACT/keyboard-focus.md` `R-R6TZG`, `R-RBT5F`, and
  `crates/gui/farhelm-gui/src/components/CONTRACT.md` `R-N9C6S`, `R-BHA03`, `R-ZXHK1`: Host-supplied text the GUI shows
  outside a terminal is escaped (accessible names included) and joins the app's words only through a `HostSentence`;
  shared validator errors rendered as plain app strings never interpolate model IDs or providers; warning text reaches
  assistive technology; arriving model lists never overwrite text the user is editing; warning highlights use theme
  tokens.
- `crates/gui/farhelm-gui/src/components/CONTRACT.md` `R-3K9DF`: A loaded value nobody edited keeps its bytes (only
  typed or pasted model text is trimmed; pre-populated values are validated as stored).
- `CONTRACT/launcher-composer.md` `R-QXVGM`, `R-ZVB57`, `R-WHFSN`, `R-9XP79`: Input refusals and request errors use
  yellow warning colors; loading and hints use ordinary text; permission danger stays red; incomplete attempts show why
  beside Launch and as Launch's hover help; vanished rows keep `StaleRow` semantics and are not retried automatically;
  folder dropdown Enter keeps its behavior.
- `CONTRACT/launch-agent-options.md` `R-KRCHY`, `R-N4N6K`, `R-58YZZ`, `R-98DHP`, `R-XB084`, `R-8RFZD`: Helm remains
  authoritative for model validation; typing a model never switches a chosen agent; older IDs remain usable as custom
  models on an explicit agent; switching agents clears choices the new agent cannot use.
- `CONTRACT/harness-claude.md` `R-01MKA`, `CONTRACT/harness-muse.md` `R-J6HT3`, `CONTRACT/harness-antigravity.md`
  `R-EJJFQ`, `CONTRACT/harness-goose.md` `R-4DPD7`, `CONTRACT/harness-custom.md` `R-MNKMN`, `CONTRACT/templates.md`
  `R-HBESS`: Literal custom model IDs reach built-in agents unchanged; Goose, Pi, and OMP keep accepting
  provider-qualified IDs; custom agents stay on their own model grammar (`validate_model_or_effort`).
- `CONTRACT/harness-opencode.md` `R-HZN54`, `R-5Y3MN`, `R-0G9ZE` and `crates/farhelm-helm/src/launches/INTERNALS.md`
  `R-YC8TH`, `R-Y5W0R`, `R-T25SQ`: Omitting OpenCode's model uses OpenCode's own configured model; suggested models are
  unchanged; bare names qualify to `opencode/<model>`; the OpenCode model guard and its setting are unchanged; the
  launcher and helm apply the same model rules in the same order.
- `crates/farhelm-helm/src/launches/CONTRACT.md` `R-NZB2S`, `R-DHX8N`,
  `crates/farhelm-supervisor/src/agent_kind/CONTRACT.md` `R-B4ZCE`, `CONTRACT/agent-cli-launch.md` `R-64YSH`, `R-P3M2C`,
  `R-D3VJ6`, `CONTRACT/agent-cli-core.md` `R-89YGK`, `crates/SHARED/agent-relay.md` `R-KC3RE`, `R-6DFVM`, and
  `SHARED/running-sessions.md` `R-A2BX8`, `R-V6CP2`, `R-6W088`: Validation depends only on the selection, no model ID
  may be a reserved launch placeholder (`is_reserved_placeholder`), the shared validator refuses nothing the helm
  accepts today (preserving exact copies of stored launches and everything running or resumable sessions hold),
  whole-template checks still run before approval, and agent creates share validation and escaped/capped wording.
- `CONTRACT/launcher-flow.md` `R-JH3ZF`, `R-A9P49`, `R-4S0VS`, `R-YE8RH`, `R-6S59J`, `R-ZW3TV`, `R-46T81` and
  `CONTRACT/tensorlake-hosts.md` `R-6J06Y`: Working directory must be absolute or `~` / `~/<path>`, expanded once; the
  no-HOME refusal keeps naming HOME; relative paths and `~<user>` remain refused on the supervisor; remembered missing
  folders still prefill and refuse at create; the 150 ms host folder check itself is unchanged; folder dropdown
  filtering and Browse keep their behavior; a pending folder default still does not block resuming a suspended host.
- `crates/farhelm-supervisor/src/service/core/CONTRACT.md` `R-RASGT`, `R-D2NYC`, `R-VE4WN`, `R-RG0ME`, `R-1F0W7` and
  `crates/farhelm-helm/src/sessions/CONTRACT.md` `R-EF62Q`, `R-9K7JW`, `R-Y7NHS`, `R-A280D`, `R-06PFW`: Folder refusals
  name the folder and add no session on refused create; `~/` programs are still checked before anything is allocated or
  stopped; keyed retries still compare folders after `~` expansion; the supervisor and helm still validate Restart with;
  the client reads no target filesystem and host reads stay bounded; the three host-refusal phrases
  `FolderProblem::recognize` matches stay exact and absent from the new relative-folder message.
- `CONTRACT/sessions-lifecycle.md` `R-RXD4A`, `R-19H3A`, `R-V600X`, `R-QV5GD`, `CONTRACT/sessions-restart.md` `R-2S4A6`,
  and `CONTRACT/session-creation.md` `R-Q8HQG`, `R-14MQV`, `R-4Y697`, `R-2XND9`, `R-EZ7S8`: Restart with keeps the
  session's folder, launch kind, and agent type, stays inactive until a setting changes or a conversation is entered,
  applies ordinary launcher validation before stopping anything, keeps the held folder's advisory check, reports refused
  drafts with `"Not launched."` or `"Restart error."`, keeps plain warning lines, and enforces command placeholder
  rules.
- `CONTRACT/templates.md` `R-V8RAK`, `R-2AMC4`, `R-94924`, `R-BKGDB`, `CONTRACT/templates-quick-launch.md` `R-12PKE`,
  `crates/gui/farhelm-gui/src/templates/CONTRACT.md` `R-E3M68`, `crates/gui/farhelm-gui/src/templates/INTERNALS.md`
  `R-72V1B`, `crates/farhelm-proto/src/launch/CONTRACT.md` `R-A2R2Q`, `R-5EZHH`, `R-JGKYE`, `R-HX6HR`, `R-TZYXB`,
  `R-Q543M`, `R-Q9RWS`, `R-NQHRB`, `R-DG88S`, `crates/farhelm-helm/src/launches/CONTRACT.md` `R-MDN9D`, `R-QWZHF`, and
  `crates/farhelm-helm/src/store/CONTRACT.md` `R-XQSR9`: Extracting `check_folder_path` preserves identical template
  save, application, storage, and import behavior; refused quick launches reveal New with the draft's refusal; an exact
  family word (after trimming) still waits for the catalog; stored launches still recompose; conversation wording stays
  per harness.
- `crates/farhelm-proto/CONTRACT.md` `R-GHG95`, `R-BHMV9`, `R-62WE3` and `CONTRACT/durability-and-upgrades.md`
  `R-JS9B1`: No wire shape changes and no protocol bump.
- `crates/gui/farhelm-gui/src/launcher/model/INTERNALS.md` `R-CE2QH`, `R-95K17`, `R-0S9JG`: Highlighted row wins over
  typed text and highlight follows its row.
- `crates/gui/farhelm-gui/src/launcher/INTERNALS.md` `R-392EN`, `R-XH3G1`, `R-6F4V1`, `R-4KRJE`: Automatic host folder
  checks remain serial and latest wins; Launch waits for an undecided folder default (seeded once) and the local check
  does not run ahead of it; no folder row starts highlighted so Enter with nothing highlighted submits the typed path.

### Must change

All edits below are routine feature-level updates in product parts and module manifests following directly from the
settled findings (none meet `.agents/spec-compliance-review.md`, "Rules that need the maintainer"):

1. **`CONTRACT/launcher-composer.md` `R-BFTM7` (PR 1)**
   - **Current summary:**
     `A custom model id is typed into the model field and applied with Enter, on leaving the field, on a click outside it or by picking a template; it needs a chosen harness, and text not yet applied blocks the launch.`
   - **Proposed summary:**
     `A custom model id is typed into the model field and applied, without any whitespace around it, with Enter, on leaving the field, on a click outside it or by picking a template; it needs a chosen harness that can take it, and text not yet applied, refused text included, blocks the launch.`
   - **Proposed detail addition (new paragraph after the first):**
     `Whitespace around the typed text counts for nothing, whether the text filters the list, names a family or a catalog model, becomes a custom ID or passes to a custom agent chosen later. Text that is only whitespace counts as nothing typed. An ID is refused under the field, in plain words, when it holds whitespace or a control character, starts with '-', is longer than 256 bytes, is one of Farhelm's launch placeholders, or names a provider the chosen agent type cannot take (R-DZD9X). A model the draft already holds, from a template for example, gets the same check before Launch.`
     (Add the new tests to `enforced_by`.)
2. **`CONTRACT/harness-opencode.md` `R-DZD9X` (PR 1)**
   - **Current summary:**
     `OpenCode's custom model accepts a bare Zen name (passed as 'opencode/<model>') or 'opencode/<model>'; any other provider prefix is refused.`
   - **Proposed summary:**
     `OpenCode's custom model accepts a bare Zen name (passed as 'opencode/<model>') or 'opencode/<model>'; any other provider prefix, or 'opencode/' with no name, is refused for a launch. The launcher's model field and the helm's launch validation say to leave Model blank to use the model from the user's OpenCode configuration (R-HZN54; templates and command-line flags in detail).`
   - **Proposed detail addition:**
     `The launcher refuses it under Model as soon as the text is applied (R-BFTM7), and the helm refuses it in every launch it composes. Saving a template does not check the provider (R-V8RAK). When a template or a command-line flag names a model that only other agents currently offer, the catalog check answers first and says only that OpenCode does not offer it (R-94924, R-V8RAK). In the launcher, blank means **Agent default**. Emptying the field alone keeps a model already chosen, so the refusal names that choice.`
3. **`CONTRACT/launch-agent-options.md` `R-PZTP9` (PR 1)**
   - **Current summary:**
     `Typing a family's versionless name exactly (ASCII case-insensitive) in the model field highlights its latest model for the harness; Enter picks the full ID (owner rules in detail).`
   - **Proposed summary:**
     `Typing a family's versionless name exactly (ignoring ASCII case and any whitespace around it) in the model field highlights its latest model for the harness; Enter picks the full ID (owner rules in detail).`
   - **Proposed detail update (second sentence):**
     `Typing that name exactly in the launcher's model field, ignoring ASCII case and any whitespace around it, highlights the family's latest model for the chosen harness, and Enter stores its full model ID, not the family word.`
4. **`CONTRACT/launch-agent-options.md` `R-0WA5C` (PR 1)**
   - **Current summary:**
     `A family word or current model ID offered only by other agents gets a fixed refusal, naming the agent only when a single agent offers it (wording in detail).`
   - **Proposed summary:**
     `A family word or current model ID offered only by other agents gets a fixed refusal, naming the agent only when a single agent offers it, except that the launcher's model field refuses another provider's ID under OpenCode as R-DZD9X says (wording in detail).`
   - **Proposed detail addition:**
     `In the launcher's model field, OpenCode refuses any provider prefix but its own before this check (R-DZD9X), so an ID such as 'openai/gpt-6-luna' gets that refusal and its advice to leave Model blank, even while other agents offer the model. Saving or applying a template, and an agent's create, keep the ownership refusal (R-V8RAK, R-94924).`
5. **New rule `R-NEW` (executor mints ID) in `CONTRACT/launcher-flow.md` under "The folder check", before `R-6S59J`
   (PR 3)**
   - **Current text:** No current rule.
   - **Proposed summary:**
     `In plain-folder mode the launcher itself refuses an empty folder, a relative path and a '~<user>' path: it marks the field at once, says under it what to write instead, and refuses Launch, without asking a host or needing a connection.`
   - **Proposed detail:**
     `### R-NEW: Folders the launcher refuses itself. These are the spellings R-JH3ZF and R-A9P49 refuse on every host. The check waits while New's folder default is undecided (R-XH3G1) and does not apply to a managed checkout or a new environment. The supervisor still refuses the same paths for Browse, the command line and agents.`
     (Cite the new `folder_check_tests.rs` and `request_tests.rs` cases, including a disconnected host with no
     `browse-directory` request, in `enforced_by`.)
6. **`CONTRACT/launcher-flow.md` `R-WEB5Y` (PR 3)**
   - **Current summary:**
     `The folder warning is advisory and never disables Launch; the supervisor still validates the folder at launch.`
   - **Proposed summary:**
     `The host folder check's warning is advisory and never disables Launch (a folder the launcher itself refuses does, R-NEW); the supervisor still validates the folder at launch.`
7. **`CONTRACT/launcher-flow.md` `R-E2B4V` (PR 3)**
   - **Current summary:** `The folder check does not run for managed-checkout paths or on a disconnected host.`
   - **Proposed summary:**
     `The host folder check does not run for managed-checkout paths, on a disconnected host, or for a folder the launcher itself refuses (R-NEW).`
   - **Proposed detail update:**
     `Managed-checkout mode, or a disconnected host, withdraws the host check: no check runs and none of its warnings shows. R-NEW's warning still shows on a disconnected host.`
8. **`CONTRACT/launcher-flow.md` `R-X1DWV` (PR 3)**
   - **Current detail (first sentence):** `Only a missing folder or a non-directory produces a warning.`
   - **Proposed detail (first sentence):**
     `Of the host's answers, only a missing folder or a non-directory produces a warning.` (Summary unchanged.)
9. **`CONTRACT/session-creation.md` `R-6F1W6` (PR 3)**
   - **Current summary:**
     `A folder refusal also marks the folder field and says so under it, naming the host, for as long as the form names that host, connection and folder.`
   - **Proposed summary:**
     `A host's folder refusal also marks the folder field and says so under it, naming the host, for as long as the form names that host, connection and folder.`
   - **Proposed detail addition:** `A folder the launcher refuses itself is marked without a host (R-NEW).`
10. **Module manifests (manifest honesty):**
    - PR 1: add `R-DZD9X` to `implements_rules` in `crates/gui/farhelm-gui/src/launcher/launch/CONTRACT.md`.
    - PR 3: add `R-NEW`'s minted ID, `R-JH3ZF`, and `R-A9P49` to `implements_rules` in
      `crates/farhelm-proto/src/launch/CONTRACT.md`.

### Concern checklist

- **Root `INTERNALS.md` concern triggers:**
  - `R-3BX7G` (supervisor wire): **No.** No wire message, frame, hello, stream, or `SessionLaunch` JSON shape changes;
    only human-readable error strings change while keeping `ErrorKind::InvalidRequest`.
  - `R-6D400` (terminal and agent host wire): **No.** Neither `crates/terminal-host` nor `crates/agent-host` is touched.
  - `R-RDJKN` (release site and web): **No.** No web or release-site requests or endpoints change.
  - `R-ZM4W8` (persisted state): **No.** No schema, file format, stored data meaning, or default changes. Stored
    sessions and grandfathered templates remain readable unchanged.
  - `R-QMPWJ` (running sessions / older starts): **No.** Running sessions, plain Restart, and `validate_stored` are
    untouched. Clone, Replace with, and Restart with already recompile through the helm (`R-QTED7`), and the shared
    validator refuses exactly what `validate_model_id` and `opencode_model_argument` refuse today and nothing more.
  - `R-C5698` (installer and updater layout): **No.** No installer, updater, bundle, or release layout changes.
- **Path-independent concerns (`.agents/spec-compliance-review.md`, "Path-independent concerns"):**
  - Older/newer component wire, persisted row/file format, or field meaning/default: **No.**
  - What survives a restart or what a running session needs after an update: **No.**
  - Installer/updater layout, Mac bundle, or release site: **No.**
  - CLI surface agents are taught or terminal view: **Yes (wording only; opened `CONTRACT/agent-cli-launch.md`).**
    `farhelm agent create --cwd <relative>` inherits the clearer supervisor message, and
    `--agent opencode --model <provider>/<model>` inherits the clearer helm message unless another agent currently
    offers that ID (in which case the shared template and flag fold still refuses it first as not offered by OpenCode).
    Both keep the same `InvalidRequest` / HTTP 400 refusal; no commands, flags, exit semantics, or JSON shapes change
    (`R-JF35D` does not apply).
  - Outbound connection, credential flow, trust decision, or destructive action: **No.** Existing placeholder guard
    (`is_reserved_placeholder`) is preserved.
  - Per-harness or per-provider branch outside mapped places (`AGENTS.md`, "Code rules"): **No.** This plan removes the
    existing pre-plan `selection.harness == LaunchHarness::OpenCode` branch in `crates/farhelm-helm/src/launches.rs` by
    moving it into exhaustive `LaunchHarness::validate_builtin_model_id` in `crates/farhelm-proto/src/launch.rs` (listed
    in `crates/farhelm-supervisor/src/agent_kind/mod.rs`, per `R-48XTJ`).
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):** **No new overlap.** All new
  checks (model trimming/validation, Restart with command validation, local folder-path syntax validation) are
  synchronous and local, eliminating wasted host/helm round trips without introducing any asynchronous overlap. Existing
  modal/blocking behavior for Launch, Restart with, and Browse is unchanged.

### Execution-time review

Run the whole-stack spec-compliance review once before delivery per `plans/.agents/executing.md`, "Executing one plan",
step 11 (never per-PR), and handle any repeat pass under `.agents/spec-compliance-review.md`, "Repeating a review". Any
rule change not listed in `### Must change` above that qualifies under `.agents/spec-compliance-review.md`, "Rules that
need the maintainer", is a block (`plans/.agents/executing.md`, step 10). Verified local text and spec corrections do
not restart ordinary code review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
