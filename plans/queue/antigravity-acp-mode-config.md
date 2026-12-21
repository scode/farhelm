# Read and set Antigravity (ACP) permission modes through `configOptions`

Migrate Guarded setup and observed-YOLO mode tracking for Antigravity (ACP) in the supervisor's direct-agent ACP driver
and Antigravity adapter (`crates/farhelm-supervisor/src/direct_agent/acp.rs` and `antigravity.rs`) from the deprecated
ACP `modes` / `session/set_mode` / `current_mode_update` interface to ACP's documented `configOptions` (`id: "mode"`)
interface and Google's documented mode IDs. Keep mid-turn steering and `_meta.antigravity.systemPrompt.append` intact
per the 2026-12-21 review decisions in `efforts/direct-agent-experience.md`.

## Checkout check

This goal runs inside the checkout the executing session runs in, identified as the nearest Git worktree or jj workspace
containing the working directory (a `.git` file counts as well as a `.git` directory; never fall back to an enclosing
checkout). Its project identity is the GitHub repository `scode/farhelm` (any remote pointing at `scode/farhelm` on
GitHub matches, SSH or HTTPS, with or without `.git`). Confirm that the nearest checkout belongs to `scode/farhelm` as
your first action. If it does not, stop before the resume protocol, write nothing (including the log), and report the
mismatch. Every repository path below is relative to that checkout's root.

## Resume protocol

Right after the checkout check, resolve the plan's working log directory with
`cargo xtask records path plan/antigravity-acp-mode-config` (`plans/.agents/outside-files.md`, "Files outside the
repository"), and invoke the `agent-resumeable` skill with `log.md` inside that directory. Never create a log file
beside the checkout. If `log.md` already exists, read it in full and resume where the previous session left off —
cross-checking against VCS state and open `plan/antigravity-acp-mode-config/*` PRs on GitHub (GitHub is authoritative
for pushed commits) — rather than starting over. If it does not exist, this is a fresh start.

## Execution mode and delegation

No-workhorse mode (explicitly settled for this run). Do not send any unit of your own decomposition to a weaker model or
a lower effort than your own, and never invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any
point (if `scode-galaxy-brain` is already active, stop it). Same-model, same-effort sub-agents are allowed at your
judgment when they help finish sooner without costing quality; concurrent writers that might conflict may run in
separate worktrees or jj workspaces inside your scratch directory (`AGENTS.md`, "Agent scratch space"), with results
merged back by you while you own the `jjstack` stack and every PR.

The mandatory sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads of a
Blocked question or report, spec-compliance review per `.agents/spec-compliance-review.md`, and user-facing text review
per `.agents/user-facing-text-review.md` if any user-visible in-app wording changes) are exempt from any delegation
restriction and run per those rules. Launch any required model unavailable as a native sub-agent through
`$scode-harness-shellout`.

## Resource watchdog

Right after the resume protocol and before any delegation or heavy build, start the `scode-build-goal` skill's resource
watchdog (`scripts/watchdog` next to `scode-build-goal`'s `SKILL.md`, resolved with `realpath` at run time) to watch
memory and disk for the rest of the run:

- **Status file:** `farhelm-plan-antigravity-acp-mode-config-watchdog.json` in the parent directory of the executing
  checkout (derived per `scode-build-goal`, "Placing the files"), never inside the `plan/antigravity-acp-mode-config`
  record directory.
- **Watched paths (`--path`):** the executing checkout root, `$HOME`, `/tmp`, the parent directory holding the status
  file, your scratch directory under `/tmp/farhelm-tmp/<id>/`, and any extra worktree or build directory created on
  another filesystem (restart the sampler with it added).
- **Interval and defaults:** 60 seconds; default script thresholds (filesystem under 5 GiB free or under a quarter of
  size for < 20 GiB, or under 10% free while under 20 GiB; memory including cgroup limit under 10% available while under
  4 GiB).
- **Verification before real monitors:** On fresh throwaway status files in your scratch directory with `--interval 5`,
  verify delivery the same way as real runs (`--synthetic-alert` delivers `ALERT`; killing sampler via status-file `pid`
  reports exit; `--stall-after 2` watched by an observer armed first delivers `STALE`), then stop the throwaway runs.
- **Harness delivery:**
  - _Claude Code:_ Run `watchdog observe --status <file>` under one Monitor and
    `watchdog sample --status <file> --path <dir>...` under a second Monitor (30-minute timeout); keep the two in step
    whenever re-arming, observer first, then `watchdog check --status <file>`.
  - _Codex:_ Arm `watchdog observe --status <file> --exit-on-event` first and `watchdog sample ...` second via
    `skillette-codex-wake-on-exit`, then run `watchdog check --status <file>`. On callback, acknowledge, re-arm observer
    (and after `STALE`, stop the hung sampler via `wake-on-exit stop`, inspect its `stdout.log`, and arm a new sampler),
    then run `check`.
  - _Fallback:_ If neither delivery mechanism is available or verification fails, record why in `log.md`, run the
    sampler as a plain background process, and run `watchdog check --status <file>` before every new workload launch and
    at natural boundaries. Without `deno`, pause launches as a dead monitor.
- **Acting on alerts and lifecycle:** On `ALERT`, `WORSE`, or a failing `check`, pause launches, clean up owned
  worktrees/caches, wait for or stop the offending workload, and resume only once `check` passes (block if nothing owned
  can free enough). On `STALE`, `ERROR`, or monitor exit, restore monitoring before launching more work. Record monitor
  handles, watched paths, and delivery mechanism in `log.md`; stop owned monitors on close
  (`plans/.agents/executing.md`, step 12).

## Goal and acceptance criteria

Migrate Antigravity (ACP) mode reading and switching from the deprecated ACP `modes` interface (`result.modes`,
`session/set_mode`, `current_mode_update`) to ACP's documented `configOptions` interface (`id: "mode"`,
`session/set_config_option`, `config_option_update`) and Google's documented mode IDs (`default`, `auto`,
`accept-edits`, `plan`).

Acceptance criteria:

1. On `session/new`, `session/resume`, and `session/load` (both launch openings and `/clear` openings), read Antigravity
   (ACP) modes exclusively from `configOptions` (`id: "mode"` via `AcpAdapter::mode_config_option_id()`), independent of
   the optional `category` field, and mirror them into `SessionMeta.modes` and `SessionMeta.current_mode`. Do not fall
   back to deprecated `result.modes`, `session/set_mode`, or `current_mode_update` on live openings.
2. Never fabricate `meta.current_mode` from `choices.first()` or `fill_unstated_current` when the mode config option
   omits `currentValue`, sets it to `null`, or carries an invalid wire ID; leave `meta.current_mode` as `None` so
   Guarded fails closed.
3. Enforce strict Guarded mode matching (`R-3CZP5`): match Antigravity's exact documented lowercase IDs `"auto"`
   (preferred) and `"default"` (fallback), require `meta.current_mode` to be explicitly listed in `meta.modes` (and not
   classified as unrestricted), and require Guarded startup and `/clear` `session/set_config_option` replies to return
   `configOptions` confirming an asking `currentValue` (failing closed on RPC error unless already in a listed asking
   mode, and always failing closed on bare `{}`, omitted `mode` option, omitted/invalid `currentValue`, or a non-asking
   resulting mode).
4. Keep the conservative bypass-keyword check (`yolo`, `bypass`, `skip`, `dangerous` in mode ID or name, ASCII
   case-insensitive) as an explicit maintainer-approved exception to `R-K9N6P` for observed-YOLO latching and Guarded
   conflict rejection (`R-3CZP5`, `R-X3YRS`). When a user-initiated (`startup: false`) `SetConfig` switch on the mode
   option targets an unrestricted mode and receives a bare `{}` reply or a `configOptions` reply omitting `currentValue`
   for the mode option, conservatively latch YOLO (and show that mode as current) so an unrestricted switch is not
   missed.
5. Ignore deprecated `current_mode_update` notifications quietly (as a no-op, like `usage_update`, without emitting an
   unhandled-update notice), and guard `config_option_update` during `Phase::Opening` (`session/load` replay) so
   historical replayed updates never latch YOLO or guard a launch before the opening reply settles the real starting
   mode (`R-3CZP5`).
6. Keep `farhelm-proto`, the desktop GUI, and checkpoint format 4 unchanged (`R-AE47K`, `R-FTVTY`): reuse
   `StartupStep::SetConfig` and `Call::SetConfig` for mode switches, keep pre-upgrade format 1–4 checkpoint goldens and
   in-flight `StartupStep::SetMode` / `Call::SetMode` adoption working cleanly, and prevent mode `Call::SetConfig` from
   ever setting `config_fallback` or mutating `persisted_overrides` (`R-A6JEC`).
7. Route `DirectAgentInput::SetMode` through `session/set_config_option` for the mode config option, handle mode
   `DirectAgentInput::SetConfigOption` through the same mode-transition and YOLO-latch path, and treat retired
   non-startup mode `Call::SetConfig` requests identically to `Call::SetMode` on lost output (`R-2G0T3`).
8. Update `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-3CZP5`, `R-A6JEC`, `R-ZE9PQ`),
   `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md` (recording maintainer confirmation under
   `R-SMCM7`), module docstrings in `antigravity.rs`, unit/runtime tests, and remove the covered `TODO.md` entry.
9. Per `efforts/direct-agent-experience.md`, report what was learned and recommend how much to take on next (or
   stopping) in the delivery report, leaving `efforts/direct-agent-experience.md` untouched and filing no new TODOs
   (plan review owns brief updates and new TODOs).

## Decisions already made

Settled with the maintainer during planning (do not silently reverse):

- **Config options only (no live deprecated `modes` fallback):** Maintainer chose `Require configOptions only`: _"Unless
  there's a concrete, specific reason to believe we need the fallback, let's not add a bunch of fallback just because of
  speculative whatever. Let's not care about older versions of anti-gravity, blah blah blah. If there's a concrete
  reason to do otherwise, kick it back to me. Otherwise, config options only."_ Verified: no concrete reason requires a
  live fallback for new/resumed/loaded/cleared openings. Keep only the minimal frozen-checkpoint deserialization and
  in-flight completion for `StartupStep::SetMode` / `Call::SetMode` already saved in pre-upgrade format 1–4 checkpoints
  (`R-AE47K`), and consume deprecated `current_mode_update` quietly as a no-op so dual-emitting agents never spam
  unhandled-update notices.
- **Strict Guarded matching and reply confirmation (`R-3CZP5`):** Maintainer approved strict Guarded checks — exact
  documented lowercase IDs `"auto"` (preferred) then `"default"` (fallback), current mode must be explicitly listed in
  `meta.modes`, never fabricate `current_mode` when `currentValue` is missing/null/invalid, and Guarded startup/`/clear`
  `session/set_config_option` requires an explicit asking `currentValue` in the returned `configOptions` (failing closed
  on bare `{}` or omitted `currentValue`).
- **Observed YOLO latch bypass-keyword exception (`R-3CZP5`, `R-X3YRS`, `R-K9N6P`):** Maintainer approved keeping the
  conservative bypass-keyword heuristic (`yolo`, `bypass`, `skip`, `dangerous` in mode ID or name) on `configOptions`
  mode choices as an explicit exception to `R-K9N6P` (best-effort and display-only for the observed-YOLO latch per
  `R-SGT28` and `R-9K96Q`, and failing closed for Guarded conflict rejection), including conservatively latching YOLO if
  a user-initiated (`startup: false`) switch to such a mode receives a bare `{}` reply or omits `currentValue`.
- **Deprecated `current_mode_update`:** Maintainer approved ignoring deprecated `current_mode_update` (consistent with
  `configOptions` only).
- **2026-12-21 effort review decisions (carried from `efforts/direct-agent-experience.md`):** Keep mid-turn steering
  (`takes_prompt_mid_turn`, `R-7SXR6`), keep `_meta.antigravity.systemPrompt.append` (`R-C30Z4`), and do not spend work
  on the four deferred non-active defensive items (reopen `sessionId` mismatch, `initialize` `protocolVersion`
  assertion, live-vs-capture conversation ID format gap, and missing-`currentValue` fallback for model/effort).
- **Review gate:** Single fresh-context agent with the general review charter on **Opus 5.5 at high effort**.
- **Execution mode:** No-workhorse mode.
- **Queue ordering:** Independent of `antigravity-acp-turn-transcript` and `antigravity-acp-turn-timing` (no
  `(after ...)` dependency).

## Implementation outline and requirement sources

### Requirement sources (kept distinct)

- **User request (verbatim TODO):**
  > **Read and set Antigravity (ACP) permission modes through the non-deprecated `configOptions` `mode` option.**
  > Migrate Guarded setup and YOLO-latch mode observation/switching in
  > `crates/farhelm-supervisor/src/direct_agent/acp.rs` and `antigravity.rs` from relying solely on the deprecated
  > `modes` / `session/set_mode` / `current_mode_update` interface to ACP's documented `configOptions` (`id: "mode"`)
  > mechanism and Google's documented mode IDs (keeping mid-turn steering and `_meta.antigravity.systemPrompt.append`
  > intact per the 2026-12-21 review decisions). From plan `antigravity-acp-interface-audit`. Effort:
  > `efforts/direct-agent-experience.md`.
- **Binding repository constraints:**
  - `INTERNALS.md`: `R-K9N6P` (documented interfaces only, with the explicit maintainer-approved exception above for
    bypass-keyword YOLO latching), `R-48XTJ` (exhaustive per-harness dispatch).
  - `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`: `R-CR9TC` (three layers: runtime protocol-neutral, ACP
    driver vendor-neutral, adapter holds vendor rules), `R-FTVTY` (frozen runtime/driver checkpoint fields).
  - `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`: `R-AE47K`, `R-HADPJ`, `R-PS4ZX`, `R-650Q4`, `R-2G0T3`,
    `R-A6JEC`, `R-3CZP5`, `R-BWGME`, `R-ZE9PQ`.
  - `CONTRACT/harness-antigravity.md`: `R-X38P6`, `R-C30Z4`, `R-7SXR6`.
  - `CONTRACT/session-status-row.md`: `R-X3YRS`, `R-P951M`, `R-SGT28`, `R-9K96Q`.
  - `CONTRACT/launch-agent-options.md`: `R-QJB3P`.
  - `crates/farhelm-proto/src/direct_agent/CONTRACT.md`: `R-MG4R6`, `R-6A50T`.
  - `efforts/direct-agent-experience.md` ("Constraints for every plan"): cite documented provider contracts (ACP v1
    `session-config-options`, Google's ACP/permissions docs) and keep capability/mode decisions in the harness
    integration (`R-48XTJ`); note transfer to Codex app-server and Claude Agent SDK.
- **Planner-proposed implementation choices:**
  - Mirror `configOptions` `"mode"` choices and explicit `currentValue` into `SessionMeta.modes` and
    `SessionMeta.current_mode` so `farhelm-proto` and the desktop GUI (`view.rs::current_mode`) need zero changes and
    `transcript.rs::shed_other_modes` keeps protecting `current_mode`.
  - Reuse checkpoint format 4's existing `StartupStep::SetConfig` and `Call::SetConfig` variants instead of minting
    checkpoint format 5, distinguishing mode switches via a private helper `self.is_mode_config_option(option_id)`
    backed by `AcpAdapter::mode_config_option_id(&self) -> Option<&'static str>`.
  - Generalize `reported_mode` into one shared mode-transition helper rather than maintaining two parallel Guarded/YOLO
    state machines, and extract one small shared grouped-option JSON walker (`for_each_select_option`) used by both
    `collect_choices` and `mode_from_config_options` while keeping their outer parsers separate (different
    `currentValue` contracts).

### Concrete changes (single PR: `plan/antigravity-acp-mode-config/01-config-options-mode`)

1. **`crates/farhelm-supervisor/src/direct_agent/antigravity.rs`:**
   - Add `fn mode_config_option_id(&self) -> Option<&'static str>` to `AcpAdapter` (`AntigravityAcp` returns
     `Some("mode")`).
   - Change `AntigravityAcp::guarded_mode` and `is_guarded_mode` from `eq_ignore_ascii_case` to exact equality (`==`)
     against `["auto", "default"]`. Keep `is_unrestricted_mode` checking `yolo`, `bypass`, `skip`, `dangerous` (ASCII
     case-insensitive) against `id` and `name`.
   - Update module docstrings to cite ACP v1 `session-config-options`, Google's documented modes (`default`, `auto`,
     `accept-edits`, `plan`), `R-3CZP5`, `R-K9N6P`, and `R-X38P6`, without restating cross-cutting contracts.
   - Update unit tests in `antigravity.rs` (including verifying `"Default"` / `"Auto"` are no longer accepted by
     `is_guarded_mode`).
2. **`crates/farhelm-supervisor/src/direct_agent/acp.rs`:**
   - **Shared select-option walker & strict mode parser:** Extract
     `for_each_select_option(options: Option<&Value>, f: &mut impl FnMut(&str, &str, Option<&str>))` (flattening flat
     and grouped ACP select options within `MAX_KEPT_LIST` and `wire_id` bounds) and reuse it in `collect_choices` and a
     new `mode_from_config_options(options: &[Value], mode_option_id: &str) -> Option<(Vec<ModeInfo>, Option<String>)>`.
     Scan raw `options` without letting >64 preceding config options hide `"mode"`. Deduplicate mode IDs (`R-ZE9PQ`),
     clamp labels/descriptions, and read `currentValue` strictly (non-null valid wire string only — never fabricate
     `choices.first()`!). Keep `config_options()`'s existing behavior for non-mode options unchanged per the 2026-12-21
     review decision; ensure `"mode"` in `meta.config_options` does not fabricate a misleading current value (or skip
     populating a fabricated `current` when `currentValue` is missing).
   - **Shared opening resolution (`opened` and `new_conversation_opened`):** Extract one helper
     `apply_opening_config(result, is_clear)` used by both `opened` and `new_conversation_opened`:
     - Always clear `meta.current_mode = None` and never read deprecated `result.modes`.
     - On launch opening (`is_clear == false`), always clear `meta.modes` first, then populate `meta.modes` and
       `meta.current_mode` strictly from `result.config_options` if present (leaving them empty/`None` when
       `result.config_options` is absent or omits `"mode"`).
     - On `/clear` (`is_clear == true`), if `result.config_options` is `Some(options)`, replace `meta.modes` and
       `meta.current_mode` from `options` (clearing `meta.modes` if `"mode"` is absent); if `result.config_options` is
       `None`, retain the prior conversation's `meta.modes` with `meta.current_mode = None` (matching existing
       `opening_modes(None)`), so Guarded sends `StartupStep::SetConfig { option_id: "mode", value: mode }` and requires
       the reply's `configOptions` to confirm an asking mode.
   - **Strict `current_mode_is_guarded` and `guarded_step`:**
     - `current_mode_is_guarded()` requires `current` to appear in `self.state.meta.modes` with exact ID match
       (`mode.id == current`), `self.adapter.is_guarded_mode(current)`, and `!self.adapter.is_unrestricted_mode(mode)`.
     - `guarded_step()` emits `StartupStep::SetConfig { option_id, value: mode }` when
       `self.adapter.mode_config_option_id()` is `Some(option_id)` (no new `StartupStep::SetMode` emitted for
       `configOptions`-mode adapters).
     - `next_startup_step()` treats both `StartupStep::SetMode { .. }` (for adopted pre-upgrade checkpoints) and
       mode-option `StartupStep::SetConfig { option_id, .. }` as Guarded's own switch.
   - **Unified mode-transition helper (generalizing `reported_mode`):**
     - Classify `switching` as `Call::SetMode { startup: true, .. }` OR mode-option
       `Call::SetConfig { startup: true, .. }`, and `setting` as non-mode `Call::SetConfig { startup: true, .. }`
       (passing `in_startup_setting: bool` when called from a non-mode startup `SetConfig` response after popping that
       request).
     - Evaluate `was_guarded` before replacing `meta.modes`/`meta.current_mode`, update `meta.modes` when supplied, then
       apply the reported `Option<&str>` mode (clearing `meta.current_mode = None` on `None` or invalid wire ID) and run
       `guard_not_applied` / `mode_changed` YOLO latch.
     - During `Phase::Opening` (`session/load` replay), do NOT latch YOLO or run Guarded failure checks on
       `config_option_update` (`R-3CZP5`).
   - **`Call::SetConfig` response handling (`on_response`):**
     - Compute `let is_mode = self.is_mode_config_option(&option_id);`.
     - Exclude `is_mode` from `model_or_effort` / `explicit_override` / `persisted_overrides` (even if an agent tags
       `"mode"` with a `model` or `thought_level` category) and guard `self.state.config_fallback = true` with
       `!is_mode` (`R-A6JEC`).
     - Never call `fill_unstated_current` when `is_mode` is true.
     - Update `setting_not_taken`'s missing-`currentValue` message when `fill_unstated_current` was skipped for
       `is_mode` (e.g., `"it did not report a current value"` instead of falsely claiming
       `"it no longer offers that choice"`).
     - When `result.config_options` is `Some(options)`: apply `reported_config_options`, then if
       `mode_from_config_options(&options, mode_id)` is `Some((modes, current))`, call the unified mode-transition
       helper with `Some(modes)` and `current.as_deref()`; if `mode_option_id` is `Some` and the returned
       `configOptions` dropped the mode option, clear `meta.modes`/`meta.current_mode` and run the Guarded check if in
       setup.
     - For `is_mode && startup`: on `Err`, warn and call `guard_not_applied` (failing closed unless the agent is already
       in a listed asking mode); on `Ok` with `result.config_options == None` (bare `{}`), clear
       `self.state.meta.current_mode = None`, warn, and call `guard_not_applied` so it always fails closed; on `Ok` with
       `Some(options)`, if `!self.current_mode_is_guarded()`, warn if not already warned and call `guard_not_applied`
       (`R-3CZP5`).
     - For `is_mode && !startup`: on `Ok` with bare `{}` OR with `configOptions` that omits `currentValue` for the mode
       option (while not superseded), conservatively call `mode_changed(value)` if `self.mode_is_unrestricted(&value)`
       so a user-initiated switch to an unrestricted mode still latches YOLO and shows as current (and emit a warning on
       omitted `currentValue`); on bare `{}` for a non-unrestricted mode, do not mutate `option.current` in
       `meta.config_options` while leaving `meta.current_mode` unchanged.
   - **`on_update`:**
     - `"current_mode_update"` -> consume quietly as a no-op (like `"usage_update"`), so dual-emitting agents do not
       spam unhandled notices.
     - `"config_option_update"` -> if `Phase::Opening`, ignore mode/YOLO latching; otherwise update
       `meta.config_options` via `reported_config_options` and apply the mode option (or clear mode if dropped) through
       the unified mode-transition helper, emitting `SessionMetaUpdated`.
   - **`DirectAgentInput::SetMode`:** Validate `mode_id` against `self.state.meta.modes`, and send
     `self.send_set_config(option_id, mode_id, false, out)` using `self.adapter.mode_config_option_id()`.
   - **`retire_setting_changes`:** Treat retired non-startup `Call::SetConfig { option_id, value, startup: false, .. }`
     where `self.is_mode_config_option(&option_id)` identically to `Call::SetMode` (replaying switches in send order and
     latching YOLO if unrestricted, `R-2G0T3`, `R-3CZP5`).
   - **Pre-upgrade checkpoint compatibility (`R-AE47K`):** Keep `StartupStep::SetMode` and `Call::SetMode`
     deserialization, validation, and completion arms intact so adopted format 1–4 checkpoints (including
     `clear-configuring` and `mid-turn` goldens) finish cleanly without format 5.
3. **Tests (`crates/farhelm-supervisor/src/direct_agent/acp/tests.rs`, `antigravity.rs`, `runtime/tests.rs`,
   `checkpoint/tests.rs`, `crates/farhelm-fixtures/src/fake_acp.rs`, `crates/farhelm/tests/e2e/direct_agents.rs`):**
   - Update fake ACP test fixtures in `acp/tests.rs`, `runtime/tests.rs`, `checkpoint/tests.rs` (`mid_turn_core`,
     `clearing_core`), `crates/farhelm-fixtures/src/fake_acp.rs` (and `crates/farhelm-fixtures/tests/fake_acp.rs`), and
     `crates/farhelm/tests/e2e/direct_agents.rs` to advertise `"mode"` in `configOptions`, handle `configId == "mode"`
     in `session/set_config_option`, and emit `config_option_update` on mode switches.
   - Add dedicated tests covering:
     - Guarded setup and `/clear` via `configOptions` `id: "mode"` (independent of `category`), including >64 preceding
       options.
     - Failure on missing `mode` config option, missing/null/invalid `currentValue`, unlisted current mode, case-variant
       `"Auto"`/`"Default"`, bare `{}` reply on Guarded startup/clear (including when opened in `"default"`, verifying
       it fails closed rather than staying in `"default"`, contrasted with RPC `Err` succeeding in `"default"` while
       failing closed from `"plan"`), agent returning non-asking mode on `session/set_config_option`, and
       `config_option_update` dropping `"mode"` or leaving asking mode mid-setup.
     - Healthy Guarded launch when `config_option_update` arrives while Guarded's own
       `Call::SetConfig { option_id: "mode", startup: true }` is in flight (verifying `switching` vs `setting` split).
     - `config_option_update` during `Phase::Opening` (`session/load` replay) neither latching YOLO nor guarding a
       launch.
     - Restart/`/clear` with `persisted_overrides`: refused or stayed-in-`"default"` Guarded `SetConfig` for `"mode"`
       does not set `config_fallback` or overwrite `persisted_overrides` (`R-A6JEC`), even if an agent tags `"mode"`
       with `category: "model"`.
     - User-initiated `SetMode` and `SetConfigOption` on `"mode"` (including YOLO latch on `config_option_update`, on
       `SetConfig` reply, on bare `{}` / omitted `currentValue` for unrestricted mode, and on lost-output retirement in
       `retire_setting_changes`).
     - Deprecated `current_mode_update` consumed quietly with no unhandled notice and no mode mutation.
     - Keep every checked-in format 1–4 golden `.blob` and `.view.json` untouched (never regenerate
       `v4/clear-configuring.blob`, per `R-AE47K`); in
       `checkpoint/tests.rs::format_four_blobs_match_the_golden_fixtures`, keep `check_adopted` running on untouched
       `v4/clear-configuring.blob` (pinning its pre-migration `Call::SetMode` / `session/set_mode`) while asserting the
       newly written `clearing_core(true)` body uses format 4's
       `Call::SetConfig { option_id: "mode", value: "auto", startup: true }` and `session/set_config_option` (following
       the existing `name == "switched"` pattern in that test), plus add a test adopting a pre-migration format-4
       checkpoint with pending `Call::SetMode` / `StartupStep::SetMode` and completing it cleanly.
4. **Specs, history, TODO, and changelog fragment:**
   - Update `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-3CZP5`, `R-A6JEC`, `R-ZE9PQ`) and add a dated
     entry in `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md` recording the maintainer confirmation
     (`R-SMCM7`).
   - Remove the covered `TODO.md` entry in this PR.
   - Add a `releasing/changelog.d/` fragment (`kind: none` or `kind: changed` as appropriate per `AGENTS.md`, "Changelog
     fragments", noting any departure from `## Release note` if applicable).

### Transfer to Codex app-server and Claude Agent SDK

Per `efforts/direct-agent-experience.md`: all Antigravity-specific `configOptions` IDs (`"mode"`, `"auto"`, `"default"`)
and keyword classification live behind `AcpAdapter` in `antigravity.rs`, while `acp.rs` remains vendor-neutral and
`runtime.rs` / `farhelm-proto` / GUI remain protocol-neutral (`R-48XTJ`, `R-CR9TC`). Codex app-server (approval policy /
sandbox mode) and Claude Agent SDK (`permissionMode`) will plug into their own drivers and project onto the same
protocol-neutral `SessionMeta.modes` / `current_mode` and `DriverView.yolo_latched` seam without touching ACP
`configOptions`.

## Scope reassessment

Before implementing any substantial departure from the outline (such as bumping checkpoint format to 5, changing
`farhelm-proto` wire types, changing the GUI, or reintroducing a live deprecated `modes` fallback), run a fresh-context
review at your own model and effort with this exact charter:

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

Supply the verbatim request, settled decisions, outline, current diff, and proposed departure (what changed, why it is
necessary, and what simpler alternative was ruled out). Apply the same decision boundary as Unattended fallback below.

## Stack, PR discipline, and validation

- Base the stack on `main@origin` (or this plan's own open `plan/antigravity-acp-mode-config/*` PRs when resuming; never
  another plan's PRs), following `plans/.agents/executing.md`, "Executing one plan". Do not rebase mid-stack or before
  delivery; the landing monitor owns the serialized rebase.
- Use `jjstack` with bookmark `plan/antigravity-acp-mode-config/01-config-options-mode`. Keep every PR as a draft; never
  mark ready or merge. Restructure the PR in place rather than stacking fixups on top.
- Follow `AGENTS.md` ("Conventional Commits", "Changelog fragments", "Tests and validation"),
  `.agents/test-authoring.md` (supplying its text verbatim to the independent reviewer), `.agents/test-evidence.md`, and
  the applicable entries of `.agents/validation.md` (including `python -B scripts/check-test-sleeps.py`,
  `python3 -B scripts/spec-for check`, `python3 -B scripts/todo-picker.py check`,
  `python3 releasing/check-changelog.py format`, `cargo clippy --all-targets -- -D warnings`, and recorded
  `cargo nextest` runs via `python3 scripts/record-test-run.py` covering `farhelm-supervisor` direct-agent unit/runtime
  tests and `farhelm` direct-agent e2e tests).
- Never edit `plans/` or user-facing docs under `website/src/content/docs/` (`plans/AGENTS.md`, "Editing rules";
  `website/AGENTS.md`, "Regular changes do not edit docs pages"). Leave `efforts/direct-agent-experience.md` untouched
  and file no new TODOs.

## Review gate

Before finishing each PR (and before running step 8's spec-compliance review on a qualifying PR), delegate an
independent review to a single fresh-context agent on **Opus 5.5 at high effort** (natively if available, otherwise via
`$scode-harness-shellout`; never substitute another model or effort). Provide the checkout root, commit range or
bookmark, `.agents/test-authoring.md` verbatim (since tests change), the findings output path in your scratch directory,
and this full charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address all valid findings before moving on.

## Decision logging and unattended fallback

Log consequential routine implementation forks in `log.md` as `DECISION` with the alternatives considered.

This plan runs unattended (`plans/AGENTS.md`, "Unattended means no questions"). Never ask the maintainer anything in
conversation — not a direct question, not a harness question prompt, and not an optional follow-up offer. Resolve
routine implementation forks within the agreed scope and log them as `DECISION`. Any decision only the maintainer can
make — a material scope change, a weakened guarantee, an unlisted rule change that needs the maintainer
(`.agents/spec-compliance-review.md`, "Rules that need the maintainer"), or a concrete discovery that `agy acp`
genuinely fails without a deprecated `modes` fallback — is a block per `plans/.agents/executing.md`, step 10. Things the
maintainer should know, effort reassessment/next-step recommendations, and genuine follow-ups go into the delivery
report.

## Done criterion

The goal is achieved when the `plan/antigravity-acp-mode-config/01-config-options-mode` draft PR exists, satisfies all
acceptance criteria and the latest `## Decisions` entry (if any), and has passed its validation, Opus 5.5 high review
gate, and spec-compliance reviews. Delivering the report is the executor's closing step (`plans/.agents/executing.md`,
step 11), not part of the goal.

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

Run the execution-time spec-compliance review per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11,
and follow `.agents/spec-compliance-review.md`, "Repeating a review", for any follow-up fixes (for a single-PR plan, one
review commissioned for both step 8 and step 11 scopes on the final candidate satisfies both). Any rule change not
listed under `### Must change` below that meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer",
is a block (step 10). Verified local text and spec corrections do not restart ordinary code review, scope reassessment,
or unaffected runtime checks.

### Must honor

- `R-K9N6P` (`INTERNALS.md`): Use documented ACP v1 `session-config-options` and Google ACP/permissions contracts,
  respecting the explicit maintainer-approved exception below for best-effort bypass-keyword YOLO latching.
- `R-48XTJ` (`INTERNALS.md`) & `R-CR9TC` (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`): Keep `"mode"`,
  `"auto"`, `"default"`, and Antigravity mode semantics behind `AcpAdapter` in `antigravity.rs`; keep `acp.rs`
  vendor-neutral and `runtime.rs` protocol-neutral.
- `R-AE47K` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`) & `R-FTVTY`
  (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`): Keep checkpoint formats 1–4 readable and goldens
  unchanged; preserve adoption and completion of pre-upgrade checkpoints holding `StartupStep::SetMode` or
  `Call::SetMode`.
- `R-HADPJ` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`): Preserve strict checkpoint bounds, ID
  validation, and `consistency_refusal` checks.
- `R-PS4ZX` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`): Keep extracted `meta.modes` bounded to
  `MAX_KEPT_LIST`, `wire_id`, and `clamp_label`, and preserve `STEP_BOUND` and live `fit_meta` trimming.
- `R-650Q4` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`): Keep clear-setup mode `Call::SetConfig` tagged
  `OutboundKind::ClearSetup`.
- `R-2G0T3` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`): On lost output in a ready session, retire
  pending non-startup mode `Call::SetConfig` (and legacy `Call::SetMode`) requests in send order and count retired
  switches to unrestricted modes as made.
- `R-BWGME` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`): Reapply Guarded on `/clear`, clear old
  `current_mode` before reading the new opening, keep the run's YOLO latch across `/clear`, and preserve
  gap/broken-stdin clear recovery.
- `R-X38P6`, `R-C30Z4`, `R-7SXR6` (`CONTRACT/harness-antigravity.md`): Keep Guarded as default protocol mode, YOLO via
  `--dangerously-skip-permissions`, `_meta.antigravity.systemPrompt.append`, and mid-turn steering intact.
- `R-QJB3P` (`CONTRACT/launch-agent-options.md`): Guarded fails closed before sending prompts when an asking mode is not
  confirmed.
- `R-X3YRS`, `R-P951M`, `R-SGT28`, `R-9K96Q` (`CONTRACT/session-status-row.md`), `R-XK5ZE`
  (`crates/gui/farhelm-gui/src/harness/CONTRACT.md`), `R-FFRWB`, `R-30RW7`
  (`crates/farhelm-supervisor/src/service/status/CONTRACT.md`): Keep observed YOLO run-scoped, display-only, latching on
  switches, and cleared on supervisor restart unless the checkpoint records a definite unrestricted current mode.
- `R-MG4R6`, `R-6A50T` (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`), `R-QHC43`, `R-ATSYP`
  (`CONTRACT/direct-agents.md`): Keep `SessionMeta.modes`/`current_mode` protocol-neutral so the GUI status line
  (`view.rs::current_mode`) and slash commands keep working unchanged.

### Must change

Each spec edit below is an explicit step in PR 1 (together with a
`spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md` entry recording maintainer confirmation under
`R-SMCM7`):

- **`R-3CZP5` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`) — confirmed with the maintainer:**
  - _Current text:_ Describes Guarded as `auto` else `default` (code matches ASCII case-insensitively and accepts
    unlisted current mode IDs), reads/switches modes through deprecated `modes` / `session/set_mode` /
    `current_mode_update`, states an unreadable checkpoint `meta` recovers modes only on `session/new`/`load`/`resume`,
    and applies the bypass-keyword check without recording the `R-K9N6P` exception.
  - _Planned new text:_ Antigravity (ACP) reads and sets permission modes exclusively through ACP's `configOptions`
    (`id: "mode"`, independent of optional `category`), `session/set_config_option`, and `config_option_update`,
    ignoring deprecated `modes` and `current_mode_update` on live openings (while preserving adoption and completion of
    pre-upgrade checkpoints that hold in-flight `SetMode` steps under `R-AE47K`). `config_option_update` and
    `session/set_config_option` replies also replenish the mode list after an unreadable checkpoint `meta` (while
    `config_option_update` during `session/load` replay before the opening reply neither guards a launch nor latches
    YOLO). Guarded matches exact documented lowercase IDs (`"auto"`, else `"default"`), requires `current_mode` to be
    explicitly listed in the offered modes (never fabricating `current_mode` when `currentValue` is missing, null, or
    invalid), and requires a Guarded `session/set_config_option` reply to confirm an asking `currentValue` in its
    returned `configOptions` (failing closed on bare `{}` or omitted `currentValue`, and failing closed on RPC error
    unless already in a listed asking mode). As an explicit maintainer-approved exception to `R-K9N6P` (best-effort and
    display-only for the observed-YOLO latch per `R-SGT28` and `R-9K96Q`, and failing closed for Guarded conflict
    rejection), any listed mode whose ID or name matches `yolo`, `bypass`, `skip`, or `dangerous` (ASCII
    case-insensitive) is classified as unrestricted (excluded from Guarded and latching YOLO on switches, including
    conservatively on a user-initiated `startup: false` switch to such a mode whose reply is bare `{}` or omits
    `currentValue`).
- **`R-A6JEC` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`) — follows directly from settled behavior:**
  - _Current text:_ "one that lists the option without a current value but still offers the value asked for is taken as
    having made it."
  - _Planned new text:_ "for settings other than the permission mode option, one that lists the option without a current
    value but still offers the value asked for is taken as having made it (a Guarded mode switch requires an explicit
    asking mode in the reply, R-3CZP5, and never triggers a saved model/effort fallback or saves
    `persisted_overrides`)."
- **`R-ZE9PQ` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`) — follows directly from settled behavior:**
  - _Current text:_ "A mode the agent lists more than once is kept once, at the opening and when a run saved by an
    earlier build is restored, so the current mode is a single entry."
  - _Planned new text:_ "A mode the agent lists more than once is kept once whenever modes are reported (at the opening,
    in configuration updates and answers, and when a run saved by an earlier build is restored), so the current mode is
    a single entry."

### Planning checklist of concerns

- `R-3BX7G` (supervisor wire): **No** — `farhelm-proto` and the direct-agent wire schema are unchanged (opened
  `crates/farhelm-proto/src/direct_agent/CONTRACT.md`).
- `R-6D400` (terminal and agent host wire / checkpoints): **Yes** — changes how `acp.rs` drives startup/clear mode steps
  and adopts checkpoints (opened `crates/agent-host/CONTRACT.md`,
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`,
  `CONTRACT/durability-and-upgrades.md`). Format 4 stays unchanged; goldens v1–v4 stay valid.
- `R-RDJKN` (release site and web): **No**.
- `R-ZM4W8` (persisted state / defaults): **Yes** — touches `AcpState` checkpoint adoption, `after_supervisor_restart`
  YOLO latch, and `persisted_overrides`/`config_fallback` separation (opened
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, `CONTRACT/durability-and-upgrades.md`).
- `R-QMPWJ` (older Farhelm sessions / resumed conversations): **Yes** — running hosts adopted from pre-upgrade format
  1–4 checkpoints (opened `SHARED/running-sessions.md`, `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`,
  `crates/agent-host/CONTRACT.md`, `CONTRACT/durability-and-upgrades.md`).
- `R-C5698` (installer and updater layout): **No**.
- Path-independent concerns: older/newer component compatibility = **Yes** (format 1–4 checkpoint adoption); restart
  survival = **Yes** (`after_supervisor_restart` YOLO latch and mid-setup adoption); trust/permission decision = **Yes**
  (`R-3CZP5`, `R-QJB3P`, `R-X38P6`, `R-X3YRS`, `R-P951M`, `R-K9N6P`); installer/updater, CLI surface, and per-harness
  branch outside maps = **No**.

## Release note

No release note needed.
