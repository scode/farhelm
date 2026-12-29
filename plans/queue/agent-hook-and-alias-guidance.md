# Clarify conversation-tracking setup prompts, Replace answers, and shell alias notices

Explain that **Restart** needs conversation tracking right in the Grok Build and Antigravity setup prompt and Settings
(without claiming declining always prevents resuming), use **conversation tracking** consistently across the prompt,
session hint, and Settings, make the setup prompt's answers follow the launcher's verb (**Set up and replace** and
**Replace without** in **Replace with**, carrying the deletion and background-job warning via `cleanup_help`), and note
in the post-clone command help and launcher command/wrapper paragraph tooltips that login-shell aliases and unexported
shell functions are not available.

**Executor effort estimate:** `Small` — localized GUI copy, verb-driven Replace answer labels with existing
`cleanup_help`, paragraph tooltips for two launcher fields, targeted GUI test updates, golden refreshes, routine spec
alignments, and one `website/docs-notes.d/` pointer note across eight GUI files with no protocol, schema, or supervisor
changes.

## Checkout

This goal runs inside a checkout of `scode/farhelm`. The checkout is the nearest Git worktree or jj workspace containing
the executing session's working directory (a `.git` file counts as well as a `.git` directory or `.jj` directory). That
is the innermost checkout; never fall back to an enclosing checkout if the nearest one fails.

Before doing anything else, verify that at least one remote of that nearest checkout points to `scode/farhelm`,
comparing host, owner, and repository name (SSH and HTTPS URLs match, with or without `.git`). If not, stop before the
resume protocol, write nothing (the working log included), and report that this goal must start from a checkout of
`scode/farhelm`.

Every repository path in this file is relative to the root of the checkout the executing session runs in.

## Resume protocol

Right after confirming the checkout, resolve this plan's working log by running
`cargo xtask records path plan/agent-hook-and-alias-guidance` from the checkout root (`plans/.agents/outside-files.md`,
"Files outside the repository"): `log.md` in the directory that command prints is the working log (never beside the
checkout), and `notes/` beside it holds artifacts for later claimers.

Invoke the `agent-resumeable` skill anchored at that resolved `log.md` path. If `log.md` already exists or open
`plan/agent-hook-and-alias-guidance/*` PRs exist on GitHub, read the entire log, the open PRs, and any `## Decisions`
entries on this plan file, cross-check against GitHub and VCS state (GitHub is authoritative for what was pushed), and
resume from where the earlier run left off per `plans/.agents/executing.md`, "Executing one plan", step 7. If neither
`log.md` nor open plan PRs exist, this is a fresh start. Push records before every GitHub-mutating step per
`plans/.agents/outside-files.md`, "When records are pushed", and `plans/.agents/executing.md`, "Executing one plan",
step 9.

## Execution mode

This plan runs in explicit **no-workhorse mode**:

- Do not send any unit of your own decomposition to a weaker model or a lower effort than your own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when this run starts, this explicit no-workhorse choice is the maintainer's instruction to stop it
  immediately before continuing.
- Sub-agents at your own model and effort are allowed and worth considering when independent work can finish sooner
  without costing quality, at your judgment. Concurrent writers that might conflict may run in separate Git worktrees or
  jj workspaces whose results you merge back; you still own the `jjstack` stack and every PR. Launch native sub-agents
  with explicit model and effort where supported, and use `$scode-harness-shellout` when a required model is not
  available natively.
- Exempt reviews and required sub-agents: the per-PR review gate keeps the exact model, effort, and charter demanded
  under `## Review gate`; scope reassessment runs at your own model and effort; and every sub-agent listed in
  `plans/AGENTS.md`, "Sub-agents this file requires" (the resume check, cold reads of a Blocked question or report, the
  whole-stack spec-compliance review at step 11, and the step 11 holistic user-facing text review) is exempt from any
  delegation ban and never routed through galaxy-brain.

## Resource watchdog

Start the `scode-build-goal` resource watchdog immediately after the resume protocol and before any delegation, and keep
it running for the rest of the run. Never write a custom watchdog.

- **Script and status file:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath`
  at run time. Put the status file at `farhelm-plan-agent-hook-and-alias-guidance-watchdog.json` in the parent directory
  of the executing checkout, derived per `scode-build-goal`, "Placing the files" (walk up from `$PWD` to the outermost
  `.git`/`.jj` checkout without resolving symlinks and ignoring a home-directory dotfiles checkout, then take its parent
  directory) — never inside the `plan/agent-hook-and-alias-guidance` record directory (`plans/.agents/outside-files.md`,
  "Files outside the repository").
- **Watched paths and thresholds:** Pass `--path` to `sample` for the executing checkout root, the user's home
  directory, the system temporary directory, the directory holding the watchdog status file, your session's scratch
  directory (`AGENTS.md`, "Agent scratch space"), and any worktree or build directory created on another filesystem
  (restart the sampler with it added; a removed path is measured at its nearest existing parent). Use the 60-second
  interval and default alert levels (a filesystem under 5 GiB free or under a quarter of its size for filesystems
  smaller than 20 GiB, or under 10% free while also under 20 GiB; memory, including any cgroup limit, under 10%
  available while also under 4 GiB).
- **Verification:** In each session, before starting the real monitors, prove the delivery mechanism on new throwaway
  status files in your scratch directory with `--interval 5`: a sampler run with `--synthetic-alert` delivers `ALERT`, a
  sampler killed through the `pid` in its status file reports an exit, and a sampler run with `--stall-after 2`, watched
  by its own observer armed first, delivers `STALE` within two sample intervals. Stop the throwaway runs afterwards.
- **Claude Code:** Run `watchdog observe --status <file>` under one Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
  Keep the two in step: whenever either is re-armed or restarted, stop the other, arm observer first then sampler, and
  run `watchdog check --status <file>`. An expiry notice is routine; a monitor exit is a monitoring failure.
- **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first and then
  `watchdog sample --status <file> --path <dir>...` as two separate `skillette-codex-wake-on-exit` runs (load
  `skillette` and follow that entry), then run `watchdog check --status <file>`. On exit 10, acknowledge and arm a fresh
  observer; after `STALE`, also stop the hung sampler with `wake-on-exit stop`, act on any alert in its `stdout.log`,
  and arm a new sampler; then run `watchdog check --status <file>` and act. Stop this session's own runs only through
  their handles. (`codex exec` uses the fallback below.)
- **Acting on alerts and failures:** Treat `ALERT`, `WORSE`, or a failing `check` as an instruction to stop launching
  new delegates, remove gated worktrees and build caches this run owns, wait for or kill the delegate most likely
  responsible, and resume launches only once `check` passes again. If nothing the run owns can free enough, log the
  shortage as a blocker and keep launches paused (unclaiming per `plans/.agents/executing.md` if disk cannot be
  cleared). On `STALE`, `ERROR`, a monitor exit, or a failed heartbeat or unreadable source check: pause launches until
  monitoring is restored and `check` passes, killing any hung sampler first so two never write the same status file. A
  sampler that dies again before writing a sample, or a source that stays unreadable after a restart, is logged as a
  blocker and kept paused. `RECOVERED` or `FRESH` needs only `check`. Run `watchdog check --status <file>` before every
  new workload launch and at natural boundaries.
- **Fallback and lifecycle:** If the harness has neither delivery mechanism or verification fails, log that in `log.md`,
  run `watchdog sample` as a plain background process, and rely on `watchdog check` before launches and at boundaries
  (never poll on a timer or lengthen the sampling interval). Without `deno`, there is no watchdog and launches pause
  until `deno` is available. Record monitor handles, status and watched paths, and delivery mechanism in `log.md` and
  handoff notes. If the status file's heartbeat is still fresh when a session starts, stop the earlier session's
  monitors (via recorded handles or the status file's `pid`) before starting yours, and run `check` before the first
  launch on resume. Stop owned monitors when the plan closes (`plans/.agents/executing.md`, "Executing one plan", step
  12).

## Goal and acceptance criteria

### Goal

Resolve three verified UX findings from `efforts/user-experience-tweaks/`:

1. **`restart-setup-question-hides-benefit.md`:** Explain what **Restart** needs up front in both the launcher setup
   prompt and Settings (without claiming that declining or turning setup off always prevents resuming, since hooks
   already on disk can still report per `R-7ST9B`/`R-HR0F4` and **Restart with** can open a named conversation per
   `R-0B625`/`R-C7SQB`), and use one consistent feature name (**conversation tracking**) across all four surfaces
   (`HookAgent::consent`, the launcher prompt, the session hint band, and Settings):
   - **Shared consent explanation (`crates/gui/farhelm-gui/src/hook_setup.rs`, `HookAgent::consent`):** Open with what
     **Restart** needs without conversation tracking, then state the lasting configuration change on every host and the
     off-Farhelm no-op behavior:
     `"Without conversation tracking, Restart isn't available because Farhelm doesn't know which {agent} conversation to resume. Setting it up installs Farhelm's hooks in {agent}'s configuration on every host where you start it, and they stay installed afterward. Outside Farhelm, {agent} still invokes them, and they quietly do nothing."`
     Because both the launcher question (`crates/gui/farhelm-gui/src/launcher/view/hook_question.rs`) and Settings
     (`crates/gui/farhelm-gui/src/settings/hook_settings.rs`) display `agent.consent()` visibly (and Settings indexes it
     for Search and puts it in `accessible_description`), both surfaces automatically show the benefit and the lasting
     change from one source of truth (`R-0WHNW`, `R-VH2PB`, `R-2743Q`, `R-S249S`).
   - **Launcher question & saved notice (`crates/gui/farhelm-gui/src/launcher/view/hook_question.rs`,
     `crates/gui/farhelm-gui/src/launcher/view.rs`):**
     - Update the question title from `"Set up Restart for {}?"` to `"Set up conversation tracking for {}?"`.
     - Update the primary answer's hover help to say `"automatic conversation tracking"` instead of
       `"automatic Restart setup"`.
     - Update the `hook_saved` lines in `crates/gui/farhelm-gui/src/launcher/view.rs` (`hook_setup_saved`) from
       `"Restart setup saved..."` to `"Conversation tracking setup saved..."` (keeping `{action}` from `self.verb(cx)`).
   - **Settings opt-in switch (`crates/gui/farhelm-gui/src/settings/hook_settings.rs`):**
     - Update `LABEL` to `"Set up conversation tracking hooks on all hosts at launch"` (keeping
       `"conversation tracking"` as the common feature name, `"hooks"` so users arriving from `restart_blocker_parts`'s
       `"Turn on hook setup in Settings → Agents → {name}"` still recognize the switch without editing `farhelm-proto`,
       and `"on all hosts at launch"` so users still see when setup applies).
     - Update `TOOLTIP` to
       `"Automatically install Farhelm's conversation-tracking hooks in this agent's configuration when starting a session"`
       so both `"conversation tracking"` and `"hooks"` stay searchable (`R-JTDBW`).
     - Update the failure lead (line 49) from `"Could not load or save hook setup: "` to
       `"Could not load or save conversation tracking setup: "`.
   - **Settings reminder switch (`crates/gui/farhelm-gui/src/settings/choices.rs`):**
     - Update `Choice::ShowHookSetupHint(_)` label from `"Offer hook setup reminders"` to
       `"Offer conversation tracking reminders"`, tooltip/help to
       `"Offer conversation tracking setup when choosing this agent and in sessions where setup was skipped"`, and
       failure text to `"Could not save whether to show conversation tracking reminders. Try again."`.
   - **Session hint band (`crates/gui/farhelm-gui/src/session_pane/hook_band.rs`):**
     - Keep the existing band body (which already says `"Conversation tracking isn't turned on for this session..."` and
       that setup takes effect the next time this agent starts) and `×` help (`R-DWXAQ`, `R-SF10P`). Align the Settings
       button tooltip from `"Open Settings to set up tracking for the next time this agent starts"` to
       `"Open Settings to set up conversation tracking for the next time this agent starts"`.
   - **Unreleased changelog alignment (`releasing/changelog.d/`):** State the rename clearly in PR 1's changelog
     fragment so the next docs refresh picks up stale label/answer quotes in `agents/grok.md`, `agents/antigravity.md`,
     and `using/settings.md`. If `releasing/changelog.d/restart-setup-save.md` is still unreleased on `main`, also
     update its `"Restart setup question"` wording to `"conversation tracking setup question"`.

2. **`replace-with-setup-answers-say-launch.md`:** Make the conversation-tracking setup question's action labels and
   hover help match what the launcher is about to do (`crates/gui/farhelm-gui/src/launcher/view/hook_question.rs`):
   - **Reuse `Launcher::verb(cx)` for the answer labels:** Pass `verb = launcher.verb(cx)` and `&launcher.draft.mode`
     into `ask(...)` so the primary label is `format!("Set up and {}", verb.to_ascii_lowercase())` and the one-off label
     is `format!("{verb} without")` (`Answer::new` already takes `impl Into<SharedString>`):
     - In `Mode::New | Mode::Clone { .. }`, `verb` is `"Launch"` -> `"Set up and launch"` and `"Launch without"`.
     - In `Mode::ReplaceWith { .. }`, `verb` is `"Replace"` -> `"Set up and replace"` and `"Replace without"`.
   - **Reuse `crate::session_list::stop::cleanup_help(...)` for `ReplaceWith` hover help (`R-A4QZ1`, `R-VVCRW`):**
     - **`Mode::ReplaceWith { .. }`:** Both answers perform Replace (start new session + delete old session), so build
       both helps with `crate::session_list::stop::cleanup_help(...)` — matching the launcher's Replace button — so they
       name the deletion and include the background-job warning paragraph without clipping:
       - Primary (`"Set up and replace"`):
         `cleanup_help("Turn on automatic conversation tracking for this agent on all hosts, start this session, then delete the old one and its state")`
       - One-off (`"Replace without"`):
         `cleanup_help("Start this session, then delete the old one and its state. Ask about setup again next time.")`
     - **`Mode::New | Mode::Clone { .. } | Mode::RestartWith(_)`:** Use ordinary launch tooltips:
       - Primary:
         `HoverHelp::tooltip("Turn on automatic conversation tracking for this agent on all hosts, then launch.")`
       - One-off: `HoverHelp::tooltip("Launch now and ask again next time")` Add a concise comment noting that
         `Mode::RestartWith` holds `Field::AgentType` fixed (`R-2YBBH`) so the setup offer does not open there, and cite
         `R-A4QZ1` on the `ReplaceWith` branch rather than restating the rule. Do not invent bespoke `RestartWith`
         tooltips or tests for an unreachable arm.
   - Keep `"Don't ask again"`, `"Cancel"` (initial focus), the pinned source warning (`R-6DWQA`), and all guard /
     fresh-frame / save-holding behavior (`R-2PHC8`, `R-5BEXS`, `R-P8CTX`) unchanged.

3. **`shell-aliases-ignored-without-saying.md`:** Complete the GUI copy and docs-refresh lead for shell aliases and
   unexported shell functions (the supervisor missing-program exec-failure message is already handled by prerequisite
   plan `supervisor-launch-errors.md`):
   - **Settings post-clone command note (`crates/gui/farhelm-gui/src/settings/checkout_field.rs`, `COMMAND_NOTE`):** Add
     one plain sentence stating that the command runs in a non-interactive shell, so login-shell aliases and unexported
     shell functions aren't available — put tools on `PATH`, or load functions in the command (for example, by sourcing
     `nvm.sh`). Never say `"load them"` (non-interactive Bash does not expand aliases even after sourcing their
     definition file). Because `crates/gui/farhelm-gui/src/settings/search.rs` indexes `COMMAND_NOTE`, Settings Search
     finds the post-clone field for `"alias"` automatically.
   - **Launcher Agent command help (`crates/gui/farhelm-gui/src/launcher/view.rs`, `launcher-command`):** Use
     `HoverHelp::paragraphs` (`R-VVCRW`, `R-AVV1M`) so the closing remedy can never be cut by the eight-line short-help
     clamp:
     - Paragraph 1 (`"launcher-command-help-run"`):
       `"The command line Farhelm runs in non-interactive Bash, exactly as written."`
     - Paragraph 2 (`"launcher-command-help-aliases"`):
       `"Login-shell aliases and unexported shell functions aren't available — put programs on PATH or load functions in the command."`
   - **Launcher Wrapper prefix help (`crates/gui/farhelm-gui/src/launcher/view/more_options.rs`, `launcher-wrapper`):**
     Use `HoverHelp::paragraphs` (`R-VVCRW`, `R-AVV1M`) so the closing remedy stays whole past eight lines:
     - Paragraph 1 (`"launcher-wrapper-help-run"`):
       `"Command or prefix run in non-interactive Bash before the agent command. Leave blank for none. Quotes and shell expansions work normally, and no placeholders are expanded."`
     - Paragraph 2 (`"launcher-wrapper-help-aliases"`):
       `"Login-shell aliases and unexported shell functions aren't available — put programs on PATH or load functions in the prefix."`
   - **Docs refresh pointer note (`website/docs-notes.d/shell-aliases-and-functions.md`):** Add a short factual note
     (facts and pointers only, never draft copy, per `website/docs-notes.d/README.md`) flagging for the next docs
     refresh that `custom-commands.md`'s statement that bare commands work the same way as in a terminal does not hold
     for login-shell aliases or unexported shell functions (`R-C35HY`, `R-6G6MQ`), and that `settings.md`'s post-clone
     command description should note the non-interactive shell limit and `PATH` / loading-functions remedy (`R-YW714`,
     `crates/farhelm-supervisor/src/launch.rs::post_clone_command`).
   - Do **not** add a new exit-127 hint card or change status classification (`R-158VX`, `R-0WZW2` keep Bash 127 exits
     as ordinary `Exited` sessions without a launch sentinel).

### Acceptance criteria

1. All three findings above are implemented and verified by targeted GUI tests:
   - Existing assertions updated where wording intentionally changed
     (`crates/gui/farhelm-gui/src/launcher/view_tests.rs`, `crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs`,
     `crates/gui/farhelm-gui/src/launcher/folder_default_tests.rs`, `crates/gui/farhelm-gui/src/settings/tests.rs`,
     `crates/gui/farhelm-gui/src/session_pane/hook_band.rs`).
   - Targeted test additions/extensions confirm:
     - Both the launcher prompt (`hook-setup-consent`) and Settings' Grok/Antigravity pages explain that without
       conversation tracking, **Restart** isn't available because Farhelm doesn't know which conversation to resume
       (without claiming declining always prevents resuming), alongside the lasting configuration change (`R-0WHNW`,
       `R-7ST9B`, `R-0B625`), and Settings' hook-setup failure line uses `"conversation tracking setup"`.
     - Extending an existing `ReplaceWith` hook-setup test in
       `crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs` confirms the answers read `"Set up and replace"` and
       `"Replace without"` and both answers' hover help names the deletion and includes the background-job warning
       sentence (`R-A4QZ1`, `R-XCQ5R`), while `New`/`Clone` keep `"Set up and launch"` and `"Launch without"`.
     - In `crates/gui/farhelm-gui/src/settings/search/tests.rs`, existing `"grok conversation hooks"` and
       `"antigravity conversation hooks"` rows stay green, one row confirms `"conversation tracking"` matches the switch
       (PR 1), and one row confirms `"alias"` matches the post-clone command (PR 2) (`R-JTDBW`).
     - No constant-mirroring unit tests for `launcher-command` or `launcher-wrapper` tooltips (using
       `HoverHelp::paragraphs` guarantees no eight-line clipping under `R-VVCRW` by construction).
2. All required spec edits in `## Spec compliance` -> `### Must change` land in the PR whose code changes that behavior
   (updating `enforced_by` on `R-0WHNW`, `R-XCQ5R`, and `R-A4QZ1` where the PR adds test coverage), and
   `python3 -B scripts/spec-for check` passes with 0 errors.
3. Each PR deletes the `efforts/user-experience-tweaks/<finding>.md` files it resolves, removes their bullets from
   `efforts/user-experience-tweaks/INDEX.md`, and updates the `Agent setup and restart` section count in `INDEX.md`:
   - PR 1: `efforts/user-experience-tweaks/restart-setup-question-hides-benefit.md` and
     `efforts/user-experience-tweaks/replace-with-setup-answers-say-launch.md`
   - PR 2: `efforts/user-experience-tweaks/shell-aliases-ignored-without-saying.md`
4. The last code PR removes this plan's entry from `TODO.md` (keeping `python3 -B scripts/todo-picker.py check` clean).
5. **Effort brief boundary:** This is an ordinary code plan. Leave `efforts/user-experience-tweaks.md` to plan review —
   do **not** edit its `Status:`, direction, existing decisions, `## Review of ...`, or add new TODOs. Reassess the
   effort in the delivery report per `plans/.agents/executing.md`, "Executing one plan", step 11.
6. **Docs boundary:** Do **not** edit user-facing docs pages under `website/src/content/docs/` or screenshot specs under
   `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit docs pages"). Only add the factual pointer
   note in `website/docs-notes.d/shell-aliases-and-functions.md`.
7. **GUI goldens:** Inspect rendered golden changes (expected for `launcher-hook-setup`, Settings Grok/Antigravity, and
   Settings Checkouts scenes) and update `crates/gui/farhelm-gui/tests/goldens.txt` via
   `scripts/check-gui-goldens.py --update` and `scripts/gui-goldens.py publish` in the owning PR (`plans/AGENTS.md`,
   "Trivial fixes go in the work, not the report").

## Decisions already made

Settled during triage and planning:

- **Scope:** Keep the three open findings (`restart-setup-question-hides-benefit`,
  `replace-with-setup-answers-say-launch`, `shell-aliases-ignored-without-saying`). Note that
  `trailing-hook-band-copy-misstates-opt-in-and-suppression` was already resolved on `main` by PR #7015 (`hook_band.rs`
  and `hook_settings.rs`) and is excluded from this plan.
- **No `farhelm-proto` edit:** Keep `"hooks"` in Settings' switch label
  (`"Set up conversation tracking hooks on all hosts at launch"`) so users arriving from
  `PersistentHookSetup::restart_blocker_parts` still find the switch without touching `farhelm-proto`.
- **No exit-127 status-hint card:** Do not add a new UI banner or alter `R-158VX`/`R-0WZW2` exit classification for
  commands that exit 127. The supervisor missing-program exec-failure message is already handled by prerequisite plan
  `supervisor-launch-errors.md`; this plan completes the GUI copy and docs-refresh pointer note.
- **No template-editor churn:** Leave `crates/gui/farhelm-gui/src/templates/editor.rs` untouched so this plan does not
  overlap template-dialog plans in the queue.
- **Execution mode:** Explicit `no-workhorse` mode.
- **Per-PR review gate:** Option 4 — a single fresh-context agent with the general charter on `gpt-6.3-astra` at
  `medium` reasoning effort (no skill), launched natively if available or through `$scode-harness-shellout`.

## Implementation outline and requirement sources

### Requirement sources

- **User request & triage findings:** The three kept findings under `efforts/user-experience-tweaks/` listed in
  `## Goal and acceptance criteria`, plus the settled decisions above.
- **Binding repository constraints:**
  - `AGENTS.md`, "Code rules" (`R-48XTJ`: exhaustive per-harness dispatch only; `HookAgent` owns the two opt-in
    harnesses), "Conventional Commits", "Changelog fragments", and "Tests and validation".
  - `INTERNALS.md` (`R-STXSN`, `R-48XTJ`, `R-F64VS`), `CONTRACT/global.md` (`R-0GZCQ`, `R-KJ5VF`, `R-3EAYV`, `R-T9XA9`),
    `CONTRACT/agent-integration.md` (`R-KPPX6`, `R-VH2PB`, `R-XCQ5R`, `R-P8CTX`, `R-MDAXG`, `R-5BEXS`, `R-3D40R`,
    `R-0WHNW`, `R-SF10P`, `R-DWXAQ`, `R-RNA6K`), `CONTRACT/sessions-restart.md` (`R-7ST9B`, `R-S249S`, `R-C7SQB`),
    `CONTRACT/sessions-lifecycle.md` (`R-2PHC8`, `R-0B625`, `R-2YBBH`), `CONTRACT/harness-grok.md` (`R-HR0F4`),
    `CONTRACT/destructive-consent.md` (`R-A4QZ1`, `R-MSEN9`, `R-9BG71`, `R-T55JR`), `CONTRACT/session-creation.md`
    (`R-C35HY`, `R-9811D`, `R-06JRG`, `R-T38X6`, `R-158VX`, `R-0WZW2`, `R-Q8HQG`), `CONTRACT/launch-agent-options.md`
    (`R-A2100`), `CONTRACT/checkouts.md` (`R-YW714`, `R-GG4C8`, `R-QRFJF`, `R-JVGRK`, `R-20EX4`),
    `CONTRACT/settings-and-preferences.md` (`R-JTDBW`, `R-2743Q`, `R-GP73S`), `CONTRACT/launcher-composer.md`
    (`R-169ME`, `R-E3V4R`), `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` (`R-6DWQA`),
    `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (`R-AVV1M`, `R-VVCRW`), and
    `crates/gui/farhelm-gui/src/launcher/launch/INTERNALS.md` (`R-ZZS4P`, `R-ZS29Q`, `R-0Y1C2`, `R-MN60Z`, `R-NGHY8`,
    `R-V6FWR`).
  - `plans/AGENTS.md` and `plans/.agents/executing.md` (draft stack discipline, no mid-run rebase, push fencing, step 11
    whole-stack spec-compliance and user-facing text reviews).
  - `.agents/test-authoring.md`, `.agents/test-evidence.md`, `.agents/validation.md`.
- **Implementation choices (with rationale):**
  - **Single shared consent text:** Keep `HookAgent::consent` in `crates/gui/farhelm-gui/src/hook_setup.rs` as the one
    string shared by `launcher/view/hook_question.rs` and `settings/hook_settings.rs` (and Settings Search). Updating it
    once guarantees the launcher prompt and Settings never drift apart.
  - **Reuse `Launcher::verb` and `cleanup_help`:** Pass `launcher.verb(cx)` and `&launcher.draft.mode` into
    `hook_question::ask`. Composing `"Set up and {verb, lowercase}"` and `"{verb} without"` reuses the launcher's
    existing verb table (`view.rs`), and using `crate::session_list::stop::cleanup_help(...)` on `Mode::ReplaceWith`
    reuses the exact Replace background-job warning (`R-A4QZ1`, `R-VVCRW`) with no bespoke `RestartWith` dead strings.
  - **Paragraph help for multi-sentence launcher remedies:** Using `HoverHelp::paragraphs` on `launcher-command` and
    `launcher-wrapper` guarantees under `R-VVCRW` that the closing alias/function remedy can never be clipped by the
    eight-line short-help cut (`R-AVV1M`).
  - **Reuse existing `COMMAND_NOTE` indexing:** Adding the non-interactive shell sentence directly to `COMMAND_NOTE` in
    `crates/gui/farhelm-gui/src/settings/checkout_field.rs` updates both the Settings UI and Settings Search
    (`settings/search.rs`) without duplicating strings.

### PR slicing (2 bite-sized draft PRs in one linear stack)

1. **`plan/agent-hook-and-alias-guidance/01-conversation-tracking-copy`** —
   `fix: clarify conversation tracking setup prompts and Replace answers`
   - Covers `restart-setup-question-hides-benefit.md` and `replace-with-setup-answers-say-launch.md`.
   - Edits:
     - `crates/gui/farhelm-gui/src/hook_setup.rs` (`HookAgent::consent`)
     - `crates/gui/farhelm-gui/src/launcher/view/hook_question.rs` (title, verb-driven labels via `Launcher::verb`,
       `cleanup_help` for `Mode::ReplaceWith`, comments citing `R-A4QZ1` and `R-2YBBH`)
     - `crates/gui/farhelm-gui/src/launcher/view.rs` (`hook_saved` lines)
     - `crates/gui/farhelm-gui/src/settings/hook_settings.rs` (`LABEL`, `TOOLTIP`, and failure lead
       `"Could not load or save conversation tracking setup: "`)
     - `crates/gui/farhelm-gui/src/settings/choices.rs` (`Choice::ShowHookSetupHint(_)`)
     - `crates/gui/farhelm-gui/src/session_pane/hook_band.rs` (Settings button tooltip)
     - `CONTRACT/agent-integration.md` (`R-0WHNW`, `R-XCQ5R`, `R-MDAXG`, `R-5BEXS` per `### Must change` entries 1–4)
     - `CONTRACT/session-creation.md` (`R-Q8HQG` per `### Must change` entry 5)
     - `CONTRACT/destructive-consent.md` (add the extended ReplaceWith test to `R-A4QZ1`'s `enforced_by` if helpful)
     - `crates/gui/farhelm-gui/src/launcher/launch/INTERNALS.md` (`R-ZS29Q`, `R-0Y1C2`, `R-MN60Z` per `### Must change`
       entry 6)
     - Affected GUI tests (`launcher/view_tests.rs`, `launcher/replace_with_tests.rs`,
       `launcher/folder_default_tests.rs`, `settings/tests.rs`, `settings/search/tests.rs`, `session_pane/hook_band.rs`)
     - `crates/gui/farhelm-gui/tests/goldens.txt` (via `scripts/check-gui-goldens.py --update` and
       `scripts/gui-goldens.py publish` for affected rendered scenes)
     - Changelog fragment under `releasing/changelog.d/` (naming the rename for docs refresh; also align
       `releasing/changelog.d/restart-setup-save.md` if still unreleased on `main`)
     - Removes `efforts/user-experience-tweaks/restart-setup-question-hides-benefit.md`,
       `efforts/user-experience-tweaks/replace-with-setup-answers-say-launch.md`, and their entries (updating the
       section count) in `efforts/user-experience-tweaks/INDEX.md`.
2. **`plan/agent-hook-and-alias-guidance/02-shell-alias-and-function-notices`** —
   `fix: note that shell aliases and functions are not used in commands`
   - Covers `shell-aliases-ignored-without-saying.md`.
   - Edits:
     - `crates/gui/farhelm-gui/src/settings/checkout_field.rs` (`COMMAND_NOTE`)
     - `crates/gui/farhelm-gui/src/launcher/view.rs` (`launcher-command` `HoverHelp::paragraphs`)
     - `crates/gui/farhelm-gui/src/launcher/view/more_options.rs` (`launcher-wrapper` `HoverHelp::paragraphs`)
     - `website/docs-notes.d/shell-aliases-and-functions.md`
     - `CONTRACT/checkouts.md` (`R-YW714` summary and detail per `### Must change` entry 7)
     - Targeted GUI test update (`settings/search/tests.rs` `"alias"` row, plus any existing `COMMAND_NOTE` assertion in
       `settings/tests.rs`)
     - `crates/gui/farhelm-gui/tests/goldens.txt` (if the Settings Checkouts scene changes)
     - Changelog fragment under `releasing/changelog.d/`
     - Removes `efforts/user-experience-tweaks/shell-aliases-ignored-without-saying.md` and its entry (updating the
       section count) in `efforts/user-experience-tweaks/INDEX.md`, and removes this plan's `TODO.md` entry.

### Validation

Follow `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, `.agents/validation.md` (`## Finishing work` and
applicable entries), and `.agents/test-authoring.md` (using boats or the SSH test worker when the slot's settings assign
them per `plans/.agents/executing.md`, "Executing one plan", step 8):

- Run targeted runtime suites via `python3 scripts/record-test-run.py`:
  - PR 1: `farhelm-gui` tests covering `session_pane::hook_band`, `settings::tests` (hook setup and hint switches),
    `settings::search::tests`, `launcher::view_tests`, `launcher::replace_with_tests`, `launcher::folder_default_tests`,
    `launcher::escalation_tests`, and `templates::dispatch_tests`, plus `scripts/check-gui-goldens.py` (updating and
    publishing goldens for intended rendered changes).
  - PR 2: `farhelm-gui` tests covering `settings::tests` (checkout post-clone), `settings::search::tests`, and
    `launcher::view_tests`, plus `scripts/check-gui-goldens.py` (updating and publishing goldens if Settings Checkouts
    changed).
- Structural checks: `cargo clippy -p farhelm-gui --all-targets -- -D warnings`, `cargo fmt --check`,
  `python -B scripts/check-test-sleeps.py` (using the isolated interpreter per `docs/test-sleep-check.md`),
  `python3 -B scripts/spec-for check`, `python3 -B scripts/todo-picker.py check`,
  `python3 releasing/check-changelog.py format`, and `dprint check` on touched Markdown files.

## Scope reassessment

Before implementing any substantial departure from the outline above — or if the same component needs repeated
corrective reviews — run a fresh-context review at your own model and effort with this charter verbatim:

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

Supply the original findings, settled decisions, this outline, the current diff, and the proposed departure (what
changed, why it is necessary, and which simpler alternative was ruled out). A new parser, registry, recovery protocol,
compatibility layer, or a new mechanism overlapping an existing one signals such a departure. A close
reuse-versus-duplication call that stays within agreed scope is a routine fork: decide it after reassessment and log it
as `DECISION`. Apply `## Unattended fallback` for anything outside agreed scope. Keep any same-model sub-agents to
bounded units within the outline; unapproved new mechanisms are outside their task and must be reported back honestly
rather than invented to satisfy completion.

## PR discipline

- Build a linear stack of draft PRs using the `jjstack` skill on the base set up in `plans/.agents/executing.md`,
  "Executing one plan", step 6 (`main@origin`, or this plan's own open `plan/agent-hook-and-alias-guidance/*` PRs when
  resuming — never another plan's PRs). Stay on that step-6 base without rebasing onto `main@origin` mid-run or before
  delivery.
- Name bookmarks `plan/agent-hook-and-alias-guidance/<nn>-<short-name>` (`01-conversation-tracking-copy`,
  `02-shell-alias-and-function-notices`).
- Keep every PR as a draft; never mark one ready and never merge.
- Before every push of a plan bookmark, follow `plans/.agents/executing.md`, "Executing one plan", step 9 (confirm your
  claim id via `queue status`, push `plan/agent-hook-and-alias-guidance` and `executor` records first, push the
  bookmark, then log pushed commits).
- Restructure a PR in place rather than stacking a fixup PR on top (including across resumed runs).
- Follow `AGENTS.md`, "Conventional Commits" and "Changelog fragments".
- Never edit `plans/`, `website/src/content/docs/`, or `scripts/docs-shots/`.

## Review gate

Before finishing each PR in the stack, run an independent review using **Option 4 — a single fresh-context agent with
the general charter below on `gpt-6.3-astra` at `medium` reasoning effort (no skill)** (explicit demand — do not
substitute another model or effort). Launch natively when `gpt-6.3-astra` at `medium` reasoning effort is available as a
native sub-agent, or through `$scode-harness-shellout` otherwise.

Supply the reviewer with:

- The full charter below,
- The executing checkout's root (resolved at run time),
- The commit range or bookmark for the PR under review,
- The full text of `.agents/test-authoring.md` verbatim (`AGENTS.md`, "Tests and validation") whenever tests or test
  fixtures changed, and
- A private findings file path in your scratch directory.

**Review charter:** Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong
behavior against the goal's acceptance criteria), design (whether the shape of the change fits the codebase and the
goal, and whether a simpler shape would), and idiomatic code for the languages involved. Check test changes against the
supplied `.agents/test-authoring.md` rules. Report findings to the named file, most severe first, with the file, the
quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS state.

Address every finding before moving on to the next PR. Do **not** run a per-PR spec-compliance review or per-PR
user-facing text review at step 8 (`plans/.agents/executing.md`, "Executing one plan", step 8). Instead, at step 11
after all PRs are ready, run:

1. One whole-stack spec-compliance review over `<stack-base>..<stack-tip>` (`.agents/spec-compliance-review.md`, sharded
   if `scripts/spec-for --diff` splits shards), and
2. One holistic user-facing text review over `<stack-base>..<stack-tip>` on `gemini-4-neon` at `high` effort via
   Antigravity (`.agents/user-facing-text-review.md`), because this stack modifies user-visible in-app wording.

## Decision logging

Record consequential design and implementation decisions in `log.md` as they happen with a scannable `DECISION` label
and the alternatives considered.

## Unattended fallback

Resolve routine implementation forks within the agreed scope and log consequential choices as `DECISION` with the
alternatives considered. Drop unnecessary planner-invented details when requested behavior and repository constraints
still hold. Fold small, obvious, unambiguous cleanups into the owning PR (`plans/AGENTS.md`, "Trivial fixes go in the
work, not the report").

This run is unattended (`plans/AGENTS.md`, "Unattended means no questions"): never ask the maintainer anything in
conversation — no direct questions, no harness question tool, no approval prompt, and no optional offers. Every fork is
either decided within scope and logged as `DECISION`, or blocked per `plans/.agents/executing.md`, "Executing one plan",
step 10 (push consistent work, write a self-contained Blocked question per `plans/.agents/maintainer-writing.md`,
"Writing for the maintainer", cold-read it with a sub-agent, push records, run `queue block`, and close without
notifying). Any material scope expansion, weakened guarantee, omitted required behavior, or unlisted rule change that
qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block. Things the maintainer
should know and genuine follow-ups go into the delivery report as statements.

## Dependencies

Depends on `supervisor-launch-errors.md` (`(after supervisor-launch-errors.md)` in `plans/queue/INDEX.md`): this is a
finding-closure ordering dependency rather than a Rust code dependency. `supervisor-launch-errors.md` adds the
shell-alias/function notice to missing-program launch errors in `crates/farhelm-supervisor/src/launch.rs` and points
uncaptured sessions to **Restart with…**, so landing it first keeps **Restart** vs **Restart with…** wording consistent
on `main` and ensures PR 2 deletes `shell-aliases-ignored-without-saying.md` only once the supervisor half has landed.

## Done criterion

The goal is achieved when both draft PRs exist on GitHub in a linear stack, each has passed its validation checks and
`gpt-6.3-astra` `medium` review gate, all three kept finding files and their `efforts/user-experience-tweaks/INDEX.md`
entries are removed, this plan's `TODO.md` entry is removed in the last code PR, and the latest `## Decisions` entry (if
any) is satisfied. Running the step 11 whole-stack spec-compliance review and user-facing text review, writing and
cold-reading the delivery report (including effort reassessment), delivering, and closing are the executor's closing
steps per `plans/.agents/executing.md`, "Executing one plan", steps 11–12.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Routing commands

```sh
python3 -B scripts/spec-for \
  crates/gui/farhelm-gui/src/hook_setup.rs \
  crates/gui/farhelm-gui/src/launcher/view/hook_question.rs \
  crates/gui/farhelm-gui/src/launcher/view.rs \
  crates/gui/farhelm-gui/src/launcher/view/more_options.rs \
  crates/gui/farhelm-gui/src/settings/hook_settings.rs \
  crates/gui/farhelm-gui/src/settings/choices.rs \
  crates/gui/farhelm-gui/src/settings/checkout_field.rs \
  crates/gui/farhelm-gui/src/session_pane/hook_band.rs \
  crates/gui/farhelm-gui/tests/goldens.txt
```

Affected product parts (each routed separately via `python3 -B scripts/spec-for --part <part>`):
`--part agent-integration`, `--part checkouts`, `--part session-creation`, `--part launcher-composer`,
`--part settings-and-preferences`, `--part sessions-lifecycle`, `--part destructive-consent`, `--part sessions-restart`.

### Must honor

- `INTERNALS.md` `R-STXSN`, `R-48XTJ`, `R-F64VS`: Product parts govern observable behavior; per-harness opt-in hook
  wording stays exhaustively dispatched through `HookAgent` in `crates/gui/farhelm-gui/src/hook_setup.rs` (no
  per-harness branches in shared code); wording honors the 2026-12-28 decision that hooks already on disk can still
  report with setup off.
- `CONTRACT/global.md` `R-0GZCQ`, `R-KJ5VF`, `R-3EAYV`, `R-T9XA9`: Failed saves surface concrete errors; shared wording
  stays consistent across launcher, Settings, and session pane (and Replace answers match the Replace button);
  supported-shell rules stay intact; published release notes are not reworded.
- `CONTRACT/agent-integration.md` `R-KPPX6`, `R-VH2PB`, `R-P8CTX`, `R-3D40R`, `R-SF10P`, `R-DWXAQ`, `R-RNA6K`: Opt-in
  setup stays off by default and installs hooks at launch on all hosts; turning it off leaves hooks installed and names
  the removal path; launch presses during the setup read wait and follow `R-P8CTX`; **Don't ask again** saves the shared
  dismissal and leaves the draft open; the session hint stays nonmodal, focus-free, hidden locally until
  reopen/reconnect with `×`, and ended by an accepted conversation.
- `CONTRACT/sessions-restart.md` `R-7ST9B`, `R-S249S`, `R-C7SQB`, `CONTRACT/sessions-lifecycle.md` `R-2PHC8`, `R-0B625`,
  `R-2YBBH`, `CONTRACT/harness-grok.md` `R-HR0F4`: No text claims that declining or turning setup off always prevents
  resuming (hooks already on disk can still report, and **Restart with** can open a named conversation); **Replace
  with** keeps its failed-run pinning and Delete preconditions unchanged; **Restart with** holds the agent type so the
  setup offer does not open there.
- `CONTRACT/destructive-consent.md` `R-A4QZ1`, `R-MSEN9`, `R-9BG71`, `R-T55JR`: Both **Replace with** setup answers
  build their help with `crate::session_list::stop::cleanup_help(...)` so their help says the action can stop background
  jobs even after the agent or shell exits; consent guards and source warnings stay unchanged.
- `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` `R-6DWQA`: The hook-setup question keeps its source warning live and
  in view until answered.
- `CONTRACT/session-creation.md` `R-C35HY`, `R-9811D`, `R-06JRG`, `R-T38X6`, `R-158VX`, `R-0WZW2`,
  `CONTRACT/launch-agent-options.md` `R-A2100`: Command, resume, and wrapper text continue to run under non-login,
  non-interactive `bash -c` without inheriting login-shell aliases or unexported functions; missing commands exiting 127
  remain ordinary `Exited` sessions with no launch sentinel.
- `CONTRACT/checkouts.md` `R-GG4C8`, `R-QRFJF`, `R-JVGRK`, `R-20EX4`: Post-clone command saving, whitespace/newline
  preservation, all-whitespace clear, disabled-as-empty display, layout, and execution stay unchanged.
- `CONTRACT/settings-and-preferences.md` `R-JTDBW`, `R-2743Q`, `R-GP73S`: Settings Search still finds the setup switch
  for `"grok conversation hooks"`, `"antigravity conversation hooks"`, and `"conversation tracking"`, and finds the
  post-clone command for `"alias"`; consent and removal explanations stay outside the immediate-save switch click target
  so they remain selectable and copyable; failed saves revert and show adjacent errors.
- `CONTRACT/launcher-composer.md` `R-169ME`, `R-E3V4R`, `crates/gui/farhelm-gui/src/layers/CONTRACT.md` `R-AVV1M`,
  `R-VVCRW`: Pinned warnings and focus/Tab order stay unchanged; help whose closing sentences matter (`cleanup_help` on
  Replace answers, plus `launcher-command` and `launcher-wrapper` alias/function remedies) uses `HoverHelp::paragraphs`
  so closing remedies are never clipped at eight lines.
- `crates/gui/farhelm-gui/src/launcher/launch/INTERNALS.md` `R-ZZS4P`, `R-NGHY8`, `R-V6FWR`: Setup-answer destination
  checks, loading-preview refusal, and Undo-banner pause behavior stay unchanged.
- `crates/farhelm-helm/src/launches/CONTRACT.md` `R-1MZQ5`, `R-TA02J`, `crates/farhelm-helm/src/sessions/CONTRACT.md`
  `R-33B77`, `R-WBB7X`, `crates/farhelm-proto/src/launch/CONTRACT.md` `R-NQHRB`: Setup switches, post-clone storage,
  consent dispatch, Replace failure reporting, and wrapper prefix raw spelling/limits stay unchanged.

### Must change

Every rule edit below is a routine feature-level or module-internal wording alignment that follows directly from the
settled UX findings; none meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer" (no security
boundary or destructive guard is weakened, no fundamental cross-cutting principle changes, and there is no product
ambiguity). Each edit lands in the PR whose code changes that behavior:

1. **`R-0WHNW`** (`CONTRACT/agent-integration.md`, PR 1) — _follows directly from settled behavior
   (`restart-setup-question-hides-benefit.md`)._
   - **Current summary:** `The launcher explains the lasting change setup makes to the agent's configuration.`
   - **Proposed summary:**
     `The launcher's setup offer and the Settings switch first explain that Restart needs conversation tracking, without saying that declining or turning setup off always prevents resuming, then describe the lasting change setup makes to the agent's configuration. The offer, the session hint and these Settings controls call the feature conversation tracking.`
   - **Current detail:** empty body under `### R-0WHNW: The offer explains the lasting change`.
   - **Proposed detail:**
     `The offer and Settings share one explanation. It opens with what Restart needs: without conversation tracking, Restart isn't available because Farhelm doesn't know which conversation to resume (R-S249S). It then describes the lasting change on each host and what the hooks do outside Farhelm (R-VH2PB). It does not say that declining or turning setup off always prevents resuming: hooks already on disk can still report (R-7ST9B, R-HR0F4), and Restart with can open a named conversation (R-0B625, R-C7SQB).`

2. **`R-XCQ5R`** (`CONTRACT/agent-integration.md`, PR 1) — _follows directly from settled behavior
   (`replace-with-setup-answers-say-launch.md`)._
   - **Current summary opening:**
     `Explicitly selecting Grok or Antigravity (TUI) offers Set up and launch, Launch without, Don't ask again, once settings confirm setup off and the offer on.`
   - **Proposed summary opening:**
     `Explicitly selecting Grok or Antigravity (TUI) offers Set up and launch, Launch without, Don't ask again, once settings confirm setup off and the offer on. In Replace with, the first two read Set up and replace and Replace without, and their help says that the old session is deleted and gives the background-job warning (R-A4QZ1).`
   - **Detail:** unchanged (no detail addition needed).

3. **`R-MDAXG`** (`CONTRACT/agent-integration.md`, PR 1) — _follows directly from settled behavior
   (`replace-with-setup-answers-say-launch.md`)._
   - **Current summary:**
     `Set up and launch saves the setting before launching; Launch without writes no setting and keeps the offer for the next launcher.`
   - **Proposed summary:**
     `Set up and launch (Set up and replace in Replace with) saves the setting before launching; Launch without (Replace without) writes no setting and keeps the offer for the next launcher.`

4. **`R-5BEXS`** (`CONTRACT/agent-integration.md`, PR 1) — _follows directly from settled behavior
   (`restart-setup-question-hides-benefit.md` and `replace-with-setup-answers-say-launch.md`)._
   - **Current summary phrase:** `keep Set up and launch and Don't ask again unavailable`
   - **Proposed summary phrase:** `keep the answer that turns setup on and Don't ask again unavailable`
   - **Current detail phrases:**
     - `After "Launch without" the launcher then shows the reason`
     - `"Launch without" does nothing and the question stays`
     - `it says that Restart setup was saved`
   - **Proposed detail phrases:**
     - `After "Launch without" ("Replace without" in Replace with) the launcher then shows the reason`
     - `that answer does nothing and the question stays`
     - `it says that conversation tracking setup was saved`

5. **`R-Q8HQG`** (`CONTRACT/session-creation.md`, PR 1) — _follows directly from settled behavior
   (`replace-with-setup-answers-say-launch.md`)._
   - **Current detail phrase:**
     `and a launch answer to the setup offer ("Set up and launch" or "Launch without") that cannot launch, with two exceptions (R-5BEXS): after a saved setting the line saying so can stand in its place, and "Launch without" given before the launcher has shown that a template was dropped does nothing.`
   - **Proposed detail phrase:**
     `and a launch answer to the setup offer ("Set up and launch" / "Set up and replace" or "Launch without" / "Replace without") that cannot launch, with two exceptions (R-5BEXS): after a saved setting the line saying so can stand in its place, and the one-off answer ("Launch without" / "Replace without") given before the launcher has shown that a template was dropped does nothing.`

6. **`R-ZS29Q`, `R-0Y1C2`, `R-MN60Z`** (`crates/gui/farhelm-gui/src/launcher/launch/INTERNALS.md`, PR 1) — _follows
   directly from settled behavior (`replace-with-setup-answers-say-launch.md`)._
   - **`R-ZS29Q` summary:**
     - Current: `Hook-setup "Launch without" makes no settings write.`
     - Proposed: `Hook-setup "Launch without" ("Replace without" in Replace with) makes no settings write.`
   - **`R-0Y1C2` summary:**
     - Current:
       `Set up and launch uses the prompt's inline fallible answer to wait for the setting save before starting.`
     - Proposed:
       `Set up and launch (Set up and replace in Replace with) uses the prompt's inline fallible answer to wait for the setting save before starting.`
   - **`R-MN60Z` detail:**
     - Current:
       `Beyond R-MDAXG (Set up and launch saves the setting before launching), the launcher and Settings use the same route`
     - Proposed:
       `Beyond R-MDAXG (the answer that turns setup on saves the setting before launching), the launcher and Settings use the same route`
       (Summary unchanged.)

7. **`R-YW714`** (`CONTRACT/checkouts.md`, PR 2) — _follows directly from settled behavior
   (`shell-aliases-ignored-without-saying.md`)._
   - **Current summary:** `The folder and post-clone command help explain where and when each applies (details).`
   - **Proposed summary:**
     `The folder and post-clone command help explain where and when each applies, and the command's help says that login-shell aliases and unexported shell functions aren't available and what to do instead (details).`
   - **Current detail second sentence:**
     `The command's help explains that it runs in each new checkout on its host, after cloning and before the agent starts, that changes affect future checkouts only, and that command-line host overrides keep their command.`
   - **Proposed detail second sentence:**
     `The command's help explains that it runs in each new checkout on its host, after cloning and before the agent starts, that changes affect future checkouts only, and that command-line host overrides keep their command. It also says that the command runs in a non-interactive shell, so login-shell aliases and unexported shell functions aren't available, and to put tools on PATH or load functions in the command.`

### Concern checklist

- **Root `INTERNALS.md` concern triggers:**
  - `R-3BX7G` (wire/protocol compatibility across helm and supervisor): **no** — GUI text and tooltips only; no wire
    messages, framing, hello, or stored launches change.
  - `R-6D400` (terminal/agent host protocol, adoption, checkpoints): **no** — no host process or replay changes.
  - `R-RDJKN` (fetch from `get.farhelm.io` / `farhelm.io` or feedback endpoint): **no** — no network or feedback
    changes.
  - `R-ZM4W8` (restart durability, schemas, file formats, stored data or defaults): **no** — no schema, preference key,
    default value, or stored format changes.
  - `R-QMPWJ` (older sessions or resumed conversations handing unaccepted data): **no** — no launch or resume parsing
    changes.
  - `R-C5698` (installer, updater, uninstall, Mac bundle, release site): **no** — no packaging or installer changes.
- **Path-independent concerns (`.agents/spec-compliance-review.md`, "Checks beyond the verdicts"):**
  - Older/newer component wire/schema/snapshot compatibility: **no** — GUI golden hashes (`goldens.txt`) are updated in
    the same PR where rendered text changes, and no wire/persisted format changes.
  - Restart survival or running-session update compatibility: **no** — copy only.
  - Installer/updater/Mac bundle/release site: **no** — untouched.
  - CLI surface agents are taught or terminal output: **no** — GUI copy and one `website/docs-notes.d/` note only.
  - Outbound connection, credential flow, trust decision, or destructive action: **yes (wording on existing Replace with
    and lasting-consent prompts)** — opened `CONTRACT/agent-integration.md` (`R-0WHNW`, `R-XCQ5R`, `R-MDAXG`,
    `R-5BEXS`), `CONTRACT/sessions-lifecycle.md` (`R-2PHC8`), `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`
    (`R-6DWQA`), and `CONTRACT/destructive-consent.md` (`R-A4QZ1`, `R-MSEN9`, `R-9BG71`, `R-T55JR`). Existing manifest
    edges already route these. No guard, precondition, or trust decision is weakened; the copy changes make existing
    deletion, background-job cleanup, and lasting-configuration effects clearer.
  - Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": **no** — all per-harness opt-in wording stays
    in `crates/gui/farhelm-gui/src/hook_setup.rs` (`HookAgent`).
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):**
  - No new UI actions or async flows are introduced. The existing conversation-tracking setup save (`hook_question.rs`
    `ask_inline_fallible` + `hook_save_holds_form`) and Settings switch / post-clone saves (`R-5BEXS`, `R-2743Q`,
    `R-NR1D5`) already prevent overlapping edits and closes until each round trip settles, and this plan leaves those
    modal/hold mechanics untouched.

### Execution-time spec review

Run the whole-stack spec-compliance review once at step 11 (`plans/.agents/executing.md`, "Executing one plan", step 11)
over `<stack-base>..<stack-tip>`, following `.agents/spec-compliance-review.md`, "Repeating a review", for any follow-up
repairs. Any rule change not listed in `### Must change` that qualifies under `.agents/spec-compliance-review.md`,
"Rules that need the maintainer", is a block per `## Unattended fallback`.

## Release note

No release note needed.

## Decisions

### 2026-12-29: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-29 (claim 45906b).
>
> Can the conversation tracking and shell help drafts proceed with only the existing Clippy failures?
>
> Both drafts passed their targeted tests, including all 436 selected tests together. The launcher now explains why
> Restart needs conversation tracking and warns that both Replace choices delete the old session and may stop background
> jobs. Settings and the launcher explain why shell aliases and unexported functions can fail. Screenshot, spec and
> wording reviews are complete.
>
> The plan requires every check to pass and explicitly rules out protocol edits. Strict Clippy stops on an unchanged
> protocol enum. Checking the GUI separately finds the same four errors on both drafts in unchanged code, two large
> enums and two unnecessary clones in tests. The GUI lint check passed with just those two lint categories allowed and
> dependencies excluded. Nothing in the drafts changes lint settings.
>
> I recommend accepting those existing diagnostics for this plan only, with no new Clippy errors allowed. The
> alternative is to wait for a separate cleanup and rerun strict Clippy before delivery. That preserves a completely
> clean check but delays the help and deletion warnings for unrelated changes. Drafts #7391 and #7395 are ready for that
> decision.

The maintainer's answer:

The landing monitor is answering on the maintainer's behalf. For this plan only, accept the existing Clippy diagnostics
after verifying them against the unmodified base. This is a validation question with no product choice for the council.
Both Replace warnings and the explanations of tracking and shell behavior stay in scope.

Keep the strict result in the report. Compare the GUI lint output for the base and each draft with the same targets and
options, excluding dependencies so the protocol warning cannot hide a GUI warning. Require no new diagnostics, including
in the two affected categories. Verify that the protocol warning also predates the drafts. Only the unchanged large enum
and redundant test clone warnings may remain. Fix anything introduced by the plan. Do not change unrelated code or
repository lint settings. Reuse evidence that already establishes these comparisons.

This lets the help and warnings reach users without waiting for unrelated cleanup. It leaves the strict command failing,
so include the original block, the comparison and this decision in the report for review.
