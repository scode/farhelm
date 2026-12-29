# Plain direct-agent supervisor errors, permission-cancel notices, and setting refusals

**Estimated executor effort:** `Medium` — spans three focused PRs across `crates/farhelm-supervisor`
(`direct_agent/runtime.rs`, `direct_agent/acp.rs`, `service/status.rs`) and `crates/gui/farhelm-gui`
(`direct_agent/view.rs`, `direct_agent/action_notes.rs`), with routine module-contract updates and wording/behavior unit
tests, and no wire protocol or checkpoint format changes.

Rewrite direct-agent startup-failure errors, lost-connection status lines, ACP protocol notices, supervisor-cancelled
permission warnings, and refused-setting warnings into plain, actionable wording, and keep refused or unconfirmed
model/effort changes visible beside the editor instead of hiding them below the viewport.

## Project identity and checkout check

This plan targets GitHub repository `scode/farhelm` and runs in the checkout the executing session runs in — the nearest
Git worktree or jj workspace containing the current working directory (a `.git` file counts as well as a `.git` or `.jj`
directory; never fall back to an enclosing checkout if the nearest one fails).

Before doing anything else — and before touching any working log — verify that at least one remote of that nearest
checkout points at `scode/farhelm` (comparing host, owner, and repository name; SSH and HTTPS URLs match, with or
without `.git`). If it does not, stop immediately, write nothing (including the working log), and report that this goal
must run from a checkout of `scode/farhelm`.

Every repository path in this file is relative to the root of the checkout the executing session runs in.

## Dependencies

Wait for these plans to land on `main` before starting this plan
(`(after chat-backend-diagnostics.md, prompt-and-form-ergonomics.md)`):

- `chat-backend-diagnostics.md` — edits `crates/farhelm-supervisor/src/direct_agent/acp.rs`,
  `crates/farhelm-supervisor/src/direct_agent/runtime.rs`, and `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`
  (`R-8SQ2T`, clearing startup stderr on `Ready` while keeping post-ready stderr, and removing the 40-line
  startup-notice cap).
- `prompt-and-form-ergonomics.md` (which itself waits on `chat-transcript-ergonomics.md`) — edits
  `crates/gui/farhelm-gui/src/direct_agent/view.rs`, `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (`R-F20D9`,
  `R-P8XKC`), and `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (`R-51AQN`).

## Resume protocol

Right after confirming the checkout, resolve this plan's working log directory by running
`cargo xtask records path plan/chat-supervisor-notices-copy` from the checkout root (`plans/.agents/outside-files.md`,
"Files outside the repository"): `log.md` in the directory that command prints is the working log (never beside the
checkout), and `notes/` beside it holds artifacts for later claimers.

Invoke the `agent-resumeable` skill anchored at that resolved `log.md` path:

- If `log.md` already exists or open `plan/chat-supervisor-notices-copy/*` PRs exist on GitHub, read the entire log, the
  open PRs, and any `## Decisions` section on this plan file, cross-check against GitHub and VCS state (GitHub is
  authoritative for what was pushed), and resume from where the earlier run left off per `plans/.agents/executing.md`,
  "Executing one plan", step 7.
- If neither `log.md` nor open plan PRs exist, treat this as a fresh start.

Push records before every GitHub-mutating step per `plans/.agents/outside-files.md`, "When records are pushed", and
`plans/.agents/executing.md`, "Executing one plan", step 9.

## Execution mode

This plan runs in explicit **no-workhorse mode**:

- Do not send any unit of your own decomposition to a weaker model or a lower effort than your own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. Because `no-workhorse` was
  explicitly chosen, if `scode-galaxy-brain` is already active when this run starts, stop it immediately before doing
  dependent work.
- Sub-agents at your own model and effort are allowed when independent work can finish sooner without costing quality,
  at your judgment. Concurrent writers that might conflict may run in separate Git worktrees or jj workspaces whose
  results you merge back; you still own the `jjstack` stack and every PR. Launch native sub-agents with explicit model
  and effort where supported, and use `$scode-harness-shellout` when a required model is not available natively.
- Exempt reviews and required sub-agents: the per-PR review gate keeps the exact model, effort, and charter demanded
  under `## Review gate`; scope reassessment runs at your own model and effort; and every sub-agent listed in
  `plans/AGENTS.md`, "Sub-agents this file requires" (the resume check, cold reads of Blocked questions and delivery
  reports, the whole-stack spec-compliance review at step 11, and the step 11 holistic user-facing text review) is
  exempt from any delegation ban and never routed through galaxy-brain.

## Resource watchdog

Start the `scode-build-goal` resource watchdog right after the resume protocol and before any delegation or heavy
build/test workload, and keep it running for the rest of the run. Never write a custom watchdog.

- **Script and status file:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath`
  at run time. Place the status file at `farhelm-plan-chat-supervisor-notices-copy-watchdog.json` in the parent
  directory of the executing checkout (derived per `scode-build-goal`, "Placing the files": walk up from `$PWD` to the
  outermost `.git`/`.jj` checkout without resolving symlinks and ignoring a home-directory dotfiles checkout, then take
  its parent directory) — never inside the `plan/chat-supervisor-notices-copy` record directory
  (`plans/.agents/outside-files.md`, "Files outside the repository").
- **Watched paths (`--path` to `sample`):** the executing checkout root, the user's home directory, the system temporary
  directory, the directory holding the status file, your session's scratch directory (`AGENTS.md`, "Agent scratch
  space"), and any worktree or build directory created on another filesystem (restart the sampler with it added; a
  missing path is measured at its nearest existing parent).
- **Interval and defaults:** 60-second interval and default alert levels (a filesystem under 5 GiB free — or under a
  quarter of its size for filesystems smaller than 20 GiB — or under 10% free while also under 20 GiB; memory, including
  any cgroup limit, under 10% available while also under 4 GiB).
- **Verification:** In each session, before starting the real monitors, prove the delivery mechanism on fresh throwaway
  status files in your scratch directory with `--interval 5`: `--synthetic-alert` delivers `ALERT`, killing a sampler
  through the `pid` in its status file reports an exit, and `--stall-after 2` watched by an observer armed first
  delivers `STALE` within two sample intervals. Stop the throwaway runs afterwards.
- **Claude Code:** Run `watchdog observe --status <file>` under one Monitor tool first, then
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the 30-minute maximum timeout. Keep
  both in step whenever either is re-armed or restarted (observer first), then run `watchdog check --status <file>`. An
  expiry notice is routine; a monitor exit is a monitoring failure.
- **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first and
  `watchdog sample --status <file> --path <dir>...` second as two separate runs through `skillette-codex-wake-on-exit`,
  then run `watchdog check --status <file>`. On exit 10, acknowledge and arm a fresh observer; after `STALE`, also stop
  the hung sampler via `wake-on-exit stop`, act on any alert in its `stdout.log`, arm a fresh sampler, and run `check`.
  Stop owned runs only through their handles. A non-interactive `codex exec` session uses the fallback below.
- **Acting on alerts and failures:** Treat `ALERT`, `WORSE`, or a failing `check` for resource shortage as an
  instruction to pause new launches, prune owned build caches/worktrees, wait for or stop the responsible workload, and
  resume only once `check` passes (log a blocker if nothing you own can free enough). On `STALE`, `ERROR`, a monitor
  exit, or a failed heartbeat/source check: pause new launches, stop any hung sampler (via its handle or the `pid` in
  the status file) so two never write the same status file, restart, and resume only once `check` passes; if a restarted
  sampler dies again before writing a sample or stays unreadable, log a blocker and keep launches paused. Run
  `watchdog check --status <file>` before every new workload launch and at natural boundaries.
- **Fallback and lifecycle:** If the harness lacks both mechanisms or verification fails, log that in `log.md`, run
  `watchdog sample` as a plain background process, and rely on `watchdog check` before launches and at boundaries (never
  poll on a timer or lengthen the interval; missing `deno` is a dead monitor pausing launches). Record monitor handles,
  status/watched paths, and delivery mechanism in `log.md` and handoff notes. On resume, if the status file's heartbeat
  is still fresh, stop the earlier session's monitors (via recorded handles or the status file's `pid`) before starting
  yours, ignore callbacks from runs you did not arm, and run `check` before the first launch. Stop owned monitors when
  the plan closes.

## Goal and acceptance criteria

### Goal

Resolve six verified UX findings from `efforts/user-experience-tweaks/` across directly integrated agent sessions:

1. **Plain startup-failure and closed-stream error wording (`start-failure-uses-protocol-terms.md`):**
   - In `crates/farhelm-supervisor/src/direct_agent/runtime.rs`, replace the three protocol-jargon error strings:
     - `ENDED_BEFORE_OPENING`: `"The agent quit while starting"` (replacing
       `"the agent ended before its session opened"`).
     - `INPUT_CLOSED_BEFORE_OPENING`: `"The agent stopped taking input while starting"` (replacing
       `"the agent stopped reading its input before its session opened"` — accurate for a live process whose stdin
       broke, without claiming an open-stream hang).
     - Extract `pub(crate) const CLOSED_OUTPUT_RUNNING` for `settle_closed_output`:
       `"The agent stopped communicating while still running"` (replacing
       `"the agent closed its output while still running"`).
   - Keep a private `LEGACY_ENDED_BEFORE_OPENING = "the agent ended before its session opened"` constant solely so
     `Core::status().ended_before_opening` recognizes both `ENDED_BEFORE_OPENING` and checkpoints saved by older builds
     (`R-AE47K`, `R-BDDCN`, `R-N0Z5E`, `R-158VX`); it needs no next-step rewrite.
   - Extract the stderr-joining logic of `Core::excerpt` into a private
     `Core::stderr_excerpt(&self, separator: &str) -> Option<String>` helper that counts `separator.len()` toward
     `EXCERPT_BYTES` (`R-J2H06`), and add
     `Core::runtime_error_detail(&self, reason: &str, excerpt: ErrorExcerpt) -> String` (where `ErrorExcerpt` is `None`,
     `StatusLine`, or `TranscriptBlock`):
     - For `ENDED_BEFORE_OPENING`, `INPUT_CLOSED_BEFORE_OPENING`, and `CLOSED_OUTPUT_RUNNING`, format one always-true
       next-step sentence **before** any stderr excerpt so untrusted agent stderr can never run into or disguise the
       remedy, and without branching on `self.plan.conversation` (which only records what the launch asked to continue,
       not the session's `RestartOffer` under `R-46TP5`, `R-F9K19`, `R-3XDE5`, `R-S249S`):
       - Base sentence: `"<reason>. Use Restart if it's available, or Replace to start over."`
       - `ErrorExcerpt::StatusLine`: when `self.stderr_excerpt(" | ")` returns `Some(excerpt)`, append
         `" Last error output: {excerpt}"` on the same line (no framing newlines, so `HostText::from_host` in the
         session list never turns line breaks into `<U+000A>`, per `R-J2H06` and `R-8SQ2T`).
       - `ErrorExcerpt::TranscriptBlock`: when `self.stderr_excerpt("\n")` returns `Some(excerpt)`, append
         `"\n{excerpt}"` on a new line (transcript `layout_lines` splits notices at line breaks).
       - `ErrorExcerpt::None`: no excerpt.
     - For any other `self.error` (such as `break_protocol`, driver `Failed` messages, or
       `LEGACY_ENDED_BEFORE_OPENING`), delegate to `self.excerpt(reason)` unchanged.
   - Use `runtime_error_detail(reason, ErrorExcerpt::StatusLine)` in `Core::status()` (preserving `R-8SQ2T`, `R-J2H06`,
     and `R-N0Z5E`).
   - For the transcript `NoticeKind::Error` notices:
     - In `settle_closed_output`, check `let was_ready = matches!(self.driver.phase(), DriverPhase::Ready);` **before**
       calling `self.end_driver(...)`, and emit
       `self.runtime_error_detail(CLOSED_OUTPUT_RUNNING, if was_ready { ErrorExcerpt::TranscriptBlock } else { ErrorExcerpt::None })`.
       A ready run's `stderr_tail` holds only post-ready stderr (cleared on `Ready` by `chat-backend-diagnostics.md`),
       closing the transcript-excerpt gap noted in `closed-chat-line-lacks-next-step.md`, while a startup closed-output
       avoids duplicating startup `CheckoutPrep` notices already shown in the transcript.
     - In `settle_lost_input` (which runs only during startup, where startup stderr already appears as `CheckoutPrep`
       notices), emit `self.runtime_error_detail(INPUT_CLOSED_BEFORE_OPENING, ErrorExcerpt::None)`.
   - Keep `self.error` storing only the bare constant so `ended_before_opening` matching and checkpoint size stay
     unchanged.
   - Because both `acp.rs` and `codex.rs` reference `super::runtime::ENDED_BEFORE_OPENING`, both direct-agent drivers
     pick up the plain constant automatically without per-harness branches (`R-48XTJ`).
   - In `crates/farhelm-supervisor/src/service/status.rs` (around line 322), update the comment quoting
     `"ended before its session opened"` to refer to `ENDED_BEFORE_OPENING`
     (`One report yields to the record: ENDED_BEFORE_OPENING is also what a user's Stop during startup looks like`),
     keeping its `R-158VX` and `R-BDDCN` citations intact.

2. **Actionable lost-connection status line (`closed-chat-line-lacks-next-step.md`):**
   - In `crates/gui/farhelm-gui/src/direct_agent/view.rs`, leave `ENDED_TEXT` and `FAILED_TEXT` (and `FAILED_TEXT`'s doc
     comment) **unchanged** — `Closed::Failed` covers both failed starts (including `guard_not_applied`, where plain
     Restart cannot help) and failed `/clear` setups (`R-0STE1`), and as the finding itself notes, the error above is
     the place for the remedy.
   - Replace `LOST_TEXT` with two constants (updating the doc comment to cite `R-0HQSX` and `R-F20D9` without restating
     them) and add a `DirectAgentView::closed_line(&self, closed: Closed) -> &'static str` helper (or
     `Closed::line(self, exit: Exit)`) reading `self.exit` (`Exit::Restart` vs `Exit::Stop`, already maintained from
     `session_list::restart::offered` via `exit_offered`), used at the `ENDED_ID` status bar (both visible text and
     `aria_label`, `R-R6TZG`) and at any `Closed::line` refusal call site that still uses the closed line's words
     (`R-1S9PD` — if `chat-prompt-and-form-polish` has already landed and updated `R-1S9PD` so
     `AttachmentRefusal::Closed` uses its own wording, keep `R-1S9PD`'s wording intact):
     - When `self.exit == Exit::Restart`:
       `"Farhelm lost the agent and can't reconnect to it. Use Restart to continue. The transcript above is still available."`
     - When `self.exit != Exit::Restart`:
       `"Farhelm lost the agent and can't reconnect to it. Use Replace to start over. The transcript above is still available."`

3. **Plain ACP notices for non-text reply parts, unknown updates, and startup output
   (`protocol-jargon-notices-in-conversation.md`):**
   - In `crates/farhelm-supervisor/src/direct_agent/acp.rs`:
     - **Non-text reply and thought content (`on_update`):** When `agent_message_chunk` or `agent_thought_chunk` carries
       non-text content (`content_text` returns `None`), emit a plain-English `NoticeKind::Info` in place for **each**
       dropped content block (no once-per-run deduplication, so a second image in the same conversation never leaves a
       silent hole; still bounded by the transcript's 2 MiB / 8,192-event ring `R-PS4ZX`). Name the documented ACP
       content block `type` using one shared set of plain sentences for both replies and thoughts:
       - `"image"` -> `"The agent sent an image that Farhelm can't show."`
       - `"audio"` -> `"The agent sent audio that Farhelm can't show."`
       - `"resource"` / `"resource_link"` -> `"The agent sent a resource that Farhelm can't show."`
       - anything else -> `"The agent sent content that Farhelm can't show."`
     - **Non-text user message content sent back by the agent (`user_message_chunk` with `content_text` == `None`):**
       Give `"user_message_chunk content"` its own neutral once-per-run `NoticeKind::Info` notice
       (`"Part of an earlier message can't be shown here."`, during a replay or not) rather than calling a non-text user
       message chunk an unknown agent update. Update the comment beside `user_message_chunk` (`acp.rs`) to match, citing
       `R-6A50T` and `R-GB1W8` without restating them.
     - **Other unhandled ACP updates/notifications/messages (`unhandled`):** Keep `self.state.unhandled: Vec<String>`
       (frozen checkpoint field, `R-AE47K` / `R-FTVTY`) recording each seen kind up to `MAX_UNHANDLED_KINDS` so each
       distinct kind is logged at most once via `tracing::debug!` using a small ACP-local
       `unhandled_log_label(kind: &str) -> &str` helper. `unhandled_log_label` first maps the fixed internal kinds to
       constants (`"tool_call without a readable ID"` -> `"tool_call_without_id"`,
       `"tool_call_update without a readable ID"` -> `"tool_call_update_without_id"`, `"user_message_chunk content"` ->
       `"user_message_chunk_content"`), then strips an optional `"notification "` prefix, and only then checks for a
       short ASCII identifier (letters, digits, `_`, `-`, `/`), returning `"unknown"` when it fails — never logging
       parameters, payloads, or raw JSON (`R-YNDD0`, `R-GB1W8`; Codex's `codex/notices.rs::method_label` stays untouched
       because it rejects `_`, which ACP snake_case update names use). Emit plain user-facing `NoticeKind::Info` notices
       without repeating identical sentences:
       - `"tool_call without a readable ID"` / `"tool_call_update without a readable ID"`: emit
         `"The agent reported tool activity that Farhelm couldn't match to a tool call."` once per run (kept separate
         from the generic update notice because `R-GB1W8` and `R-2G0T3` rely on noticing it separately when
         `lose_kept_actions()` fires).
       - `"user_message_chunk content"`: emit `"Part of an earlier message can't be shown here."` once per run (above).
       - Every other unknown update, notification, or message (including `"user_message_chunk"` with text outside load,
         unknown `sessionUpdate`, unknown notifications, and bare `"message"`): emit
         `"The agent sent an update that this version of Farhelm doesn't show."` **at most once per run** (matching
         Codex's `codex.rs` behavior), determined from whether `self.state.unhandled` already contains any generic entry
         — excluding `"tool_call without a readable ID"`, `"tool_call_update without a readable ID"`,
         `"user_message_chunk content"`, and the legacy keys `"agent_message_chunk content"` and
         `"agent_thought_chunk content"` (which only older checkpoints hold) — so no new checkpoint field is needed and
         older checkpoints never suppress the first generic notice (`R-AE47K`, `R-FTVTY`).
     - **Non-protocol stdout lines (`noise`):**
       - When `self.state.phase == Phase::Initializing && !message_like` (a banner from the agent or a wrapper around
         it, printed before `initialize` is answered and not starting with `{` or `[`), emit `NoticeKind::CheckoutPrep`
         containing the clamped line itself (`clamp_text(&String::from_utf8_lossy(line), 240)`, with no `"Ignored"`
         prefix, matching startup stderr notices), bounded to `NOISE_NOTICES`.
       - When `(Call::Initialize, Ok(_))` succeeds (right before `self.open(plan, out)`), reset
         `self.state.noise_lines = 0` so pre-initialize banner lines (which hide once `Ready` per `R-20EX4`) never
         consume the `NOISE_NOTICES` (3) warning budget for later stray output (reusing the existing frozen
         `noise_lines: u32` field per `R-AE47K` and `R-FTVTY`).
       - For all other non-protocol stdout lines (after `initialize` or starting with `{`/`[`), keep
         `NoticeKind::Warning` (preserving `R-FW5K0` redaction when `self.state.forms_offered && message_like`) with
         plain wording: `"Ignored an unreadable line of output from the agent."` (when redacted) or
         `"Ignored unexpected output from the agent: <clamped>"` (when quoted), replacing
         `"ignored a line of the agent's output that is not a protocol message"`.

4. **Actionable supervisor-cancelled permission notices (`cancelled-permission-notice-names-nothing.md`):**
   - In `crates/farhelm-supervisor/src/direct_agent/acp.rs`:
     - Update
       `cancel_permission(id: Value, title: Option<&str>, refusal: &str, next_step: Option<&str>, out: &mut Effects)` to
       change the single notice template rather than rewriting every existing refusal fragment (every existing `refusal`
       string, including `invalid_permission_options` and `ToolStateLoss::refusal`, already completes
       `"the agent asked for permission {refusal}"`):
       - With a non-empty title (clamped via `clamp_label`, skipping `GENERIC_PERMISSION_TITLE` so we never print
         `for "The agent asks for permission"`):
         `"Farhelm refused a permission request for \"{title}\": the agent asked for permission {refusal}."` (+
         `" {step}"` when `next_step` is `Some(step)`).
       - Without a title: `"Farhelm refused a permission request: the agent asked for permission {refusal}."` (+
         `" {step}"` when `next_step` is `Some(step)`).
     - Pass the clamped non-empty title at every `cancel_permission` call site where one is available:
       `params.tool_call.title` (or `base.title` / `wait.title` where a running call or `PermissionWait` already holds
       the merged title). Do not fall back to `locations` paths, and never read `rawInput` or `_meta` (`R-K9N6P`,
       `R-2G0T3`).
     - Pass a concrete `next_step` for the actionable cancellation causes — without ever suggesting switching to YOLO /
       permission-free mode:
       - **Size / part limits** (`fit_permissions` / `MAX_PENDING_PERMISSION_BYTES` and
         `details.body.len() + lead.len() > DIRECT_AGENT_MAX_LIST`): `"Ask the agent for smaller changes."`
       - **Unshowable details** (`Supplied::of` returning `None`, or `call.unshowable`):
         `"Ask the agent to describe the change in plain text or in smaller steps."`
       - **Lost tool state (`ToolStateLoss::Gap`, `DroppedNotification`, `EvictedRunning`):**
         `"Farhelm will keep cancelling requests like this until the agent finishes a turn (stopping it may not be enough) or you use /clear. Let the agent finish, then ask it again."`
         (accurate to `R-2G0T3`: only the agent finishing a turn or `/clear` clears `tool_state_lost`; stopping a turn
         may not clear it).
       - **Too many waiting requests (`MAX_PENDING_PERMISSIONS`):**
         `"Answer or refuse a waiting permission request first."`
     - Keep every single cancellation condition, option check, and security invariant of `R-2G0T3` unchanged.

5. **Human setting and choice labels in refused/retired setting warnings (`refused-setting-warning-shows-raw-ids.md`):**
   - In `crates/farhelm-supervisor/src/direct_agent/acp.rs`:
     - Extend `AcpDriver::setting_label(&self, option_id: &str) -> String` so it returns `"permissions"` when
       `self.is_mode_config_option(option_id)` (in addition to `"model"`, `"effort"`, `option.name`, and
       `clamp_label(option_id)` fallback).
     - Add one unified choice/mode lookup helper
       `AcpDriver::setting_choice_label(&self, option_id: Option<&str>, value: &str) -> String`:
       - When `option_id` is `None` or `option_id.is_some_and(|id| self.is_mode_config_option(id))`, look up `value` in
         `self.state.meta.modes` by `mode.id` and use its non-empty `mode.name`.
       - Otherwise look up `value` in the matching `self.state.meta.config_options` entry's choices and use its
         non-empty `name`.
       - When another listed choice in that option (or mode list) shares the exact same display name, disambiguate it as
         `"{name} ({clamped_id})"` (`R-QHC43`). Fall back to `clamp_label(value)` when unlisted or empty.
     - Compute requested labels **before** `self.reported_config_options(...)` replaces `self.state.meta` in both
       response paths:
       - In `on_response` `(Call::SetConfig, Ok(result))` when `config_options` is `Some(mut options)`, compute
         `let requested_label = self.setting_choice_label(Some(&option_id), &value);` right alongside
         `let label = self.setting_label(&option_id);` before `self.reported_config_options(...)` (so
         `"it no longer offers that choice"` and `"it no longer offers that setting"` still name the requested choice by
         its human label). Then inside `setting_not_taken`, look up the agent's reported `current` value via
         `self.setting_choice_label(Some(option_id), &current)` against the newly updated `self.state.meta` (no separate
         `reported: &[Value]` lookup helper needed). If `requested_label == reported_label`, disambiguate both with
         their clamped IDs (`"{requested_label} ({clamped_value})"` and `"{reported_label} ({clamped_current})"`) so a
         warning never reads `"the agent did not set model to Pro; it reports Pro"`.
       - In the live permission branch of `on_response` (where `switch` is answered), compute
         `let requested_label = self.setting_choice_label(None, &switch.id);` before `self.reported_config_options(...)`
         as well, so a reply that withdraws the requested mode from the menu still names it by its human label.
     - Change `missing_mode_warning(requested_label: &str)` to accept the finished label directly (no longer calling
       `clamp_label` on a raw ID itself), passing the pre-computed label from the live permission branch,
       `(Call::SetConfig, Ok(None if is_mode))`, `setting_not_taken`, and `unconfirmed_mode_warning`.
     - In `unconfirmed_mode_warning`'s bypass branch (`self.current_mode_is_unrestricted()`), always show both display
       name and clamped ID when there is a separate non-empty display name:
       `"The name or ID of mode {name} ({id}) suggests it bypasses permissions, so Farhelm will not use it for Guarded."`
       (and when there is no separate display name,
       `"The name or ID of mode {id} suggests it bypasses permissions, so Farhelm will not use it for Guarded."`). That
       preserves `R-3CZP5` when the bypass evidence lives in the mode ID (for example `bypassPermissions` named
       `Full access`).
     - Use `setting_label` and `setting_choice_label` across every setting and mode warning site in `acp.rs`:
       - `on_response` `(Call::SetConfig, Err(message))`
       - `retire_setting_changes` (both `Call::SetConfig` and `user_mode_switch`, using `"permissions"` /
         `setting_choice_label(None, &switch.id)`)
       - `setting_not_taken`
       - `on_response` `(Call::SetMode, Err(message))`, `missing_mode_warning`, and `unconfirmed_mode_warning`.

6. **Keep refused or unconfirmed model/effort changes visible beside the editor
   (`refused-setting-reported-out-of-sight.md`):**
   - In `crates/gui/farhelm-gui/src/direct_agent/view.rs`:
     - In `DirectAgentView::run_slash`, extend the existing `self.blocking_question()` guard to:
       ```rust
       matches!(
           run,
           Run::SetConfig { .. }
               | Run::Refuse(
                   slash::Refusal::NoOption(_)
                       | slash::Refusal::EmptyChoices(_)
                       | slash::Refusal::NoChoice(..)
               )
       ) || run.requests_choices(&self.slash.draft.text)
       ```
       setting `self.refusal = Some(ViewRefusal::Static(question_dock::QUESTION_FIRST_TEXT))` and keeping the editor
       draft, attachments, and pick untouched (covering both listed and unlisted typed `/model` and `/effort` values as
       well as missing-option or empty-choice settings while a blocking form waits; the strip menu is already
       unavailable while a blocking question waits via `settings_available` in `view/settings_menu.rs`, and
       `question_dock.rs` already clears `QUESTION_FIRST_TEXT` once the blocking question settles). Update the doc
       comment right above that check to cite `R-P8XKC` and reflect that submitted values are now refused locally too.
     - Keep `ViewRefusal::Permission(HostText)` untouched and add `ViewRefusal::Input(HostText)`, drawn with the exact
       same escaped `HostSentence::new(REFUSAL_ID).host(reason)` rendering per `R-67S0N` and `R-TVR0D`.
   - In `crates/gui/farhelm-gui/src/direct_agent/action_notes.rs`:
     - Change `Actions::refused(&mut self, text: &str, taking_back: bool, answering: bool) -> bool` to check whether a
       live `Action::Setting` was among the live candidates **before** `self.items.remove(index)` drops a single
       candidate, returning `!answering && had_live_setting`.
     - Change `Actions::settle(&mut self, chat: Chat<'_>, between_turns: bool) -> bool` to return whether any live
       `Action::Setting` with `!already_displayed` dropped specifically because `wait_ended` was true (its own
       `PendingKind::Settings` wait ended without the session showing the requested value, excluding `*during_turn`-only
       drops and switch-backs whose value was already displayed). Internal callers (`acted`, `setting`, `snapshot`)
       ignore the return value.
   - In `crates/gui/farhelm-gui/src/direct_agent/view.rs`:
     - In `DirectAgentView::on_output` for a live `NoticeKind::InputRefused`: when
       `self.actions.borrow_mut().refused(text, taking_back, self.answering.is_some())` returns `true` and
       `self.closed().is_none()`, set `self.refusal = Some(ViewRefusal::Input(HostText::from_host(text)))` (showing the
       host's own escaped text without attributing it to any single action per `R-A70GF`, and without moving scroll
       position per `R-Q76YA`). Do **not** copy unrelated `NoticeKind::Warning` notices or arbitrary scrolled-up
       `InputRefused` notices into `self.refusal`.
     - In `DirectAgentView::on_output` at the single `if !snapshot` `actions.settle(...)` call: when `settle` returns
       `true` (a setting's own pending wait ended without the session showing the requested value), `!self.following`,
       `self.closed().is_none()`, and `self.refusal.is_none()`, set
       `self.refusal = Some(ViewRefusal::Static(SETTING_UNCONFIRMED_TEXT))`
       (`"The setting change may not have gone through. Check the bottom of the conversation for details."`, matching
       `R-A70GF`'s phrasing because Escape or lost output can end the wait without confirming whether the agent applied
       the change) without moving scroll position (`R-Q76YA`).
     - In `DirectAgentView::prompt_record`, right after `actions.snapshot(self.chat(), same_run, &parts.record)`: clear
       `self.refusal = None` whenever
       `matches!(self.refusal, Some(ViewRefusal::Input(_)) | Some(ViewRefusal::Static(SETTING_UNCONFIRMED_TEXT)))` —
       unconditionally, with no text comparison, so `ViewRefusal::Permission` stays untouched by construction, a stale
       copy never outlives its run (`!same_run`) or a dismissed action, and same-run reconnects hand off cleanly to
       `R-A70GF`'s note without duplicating it.

### Acceptance criteria

- All six findings above are implemented per the outline below, with focused supervisor and GUI unit tests covering
  normal, boundary, legacy-checkpoint, duplicate-label, bypass-ID, escaping, scrolled-up, Escape-ended wait, and
  reconnect cases.
- Every routine spec edit listed in `## Spec compliance` (`### Must change`) lands in the PR whose code changes that
  behavior (with new/updated tests wired into each edited rule's `enforced_by:`), together with dated entries in
  `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md` and
  `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`.
- Each finding file under `efforts/user-experience-tweaks/` and its entry (and updated section count) in
  `efforts/user-experience-tweaks/INDEX.md` are removed in the PR that resolves it:
  - PR 1: `start-failure-uses-protocol-terms.md`, `closed-chat-line-lacks-next-step.md`
  - PR 2: `protocol-jargon-notices-in-conversation.md`, `cancelled-permission-notice-names-nothing.md`
  - PR 3: `refused-setting-warning-shows-raw-ids.md`, `refused-setting-reported-out-of-sight.md`
- This plan's `TODO.md` entry is removed in PR 3 (the last code PR of the stack).
- Leave `efforts/user-experience-tweaks.md` untouched (do not edit `Status:`, direction, existing decisions,
  `## Review of ...`, or add new TODOs; reassess the effort in the delivery report per `plans/.agents/planning.md`,
  "Planning: "plan to implement <TODO items>"").
- Do not edit user-facing docs pages under `website/src/content/docs/` or `scripts/docs-shots/` (`website/AGENTS.md`,
  "Regular changes do not edit docs pages").

## Decisions already made

- **Scope:** Keep these six direct-agent wording and visibility findings together as one focused plan. Exclude
  `chat-sign-in-failure-lacks-remedy.md` from this plan (its missing-program `exec_failed` half is already covered by
  `supervisor-launch-errors.md`, its dropped `error.data` half is already covered by `chat-backend-diagnostics.md`, and
  detecting signed-out ACP agents vs. adding generic startup advice rests on an unverified assumption about `agy acp`
  and requires a maintainer decision under `R-K9N6P` and `R-R73TB`).
- **No wire or checkpoint bump:** Keep all changes inside existing `DirectAgentOutput` notice kinds and existing frozen
  checkpoint structures (`R-AE47K`, `R-FTVTY`, `R-BHMV9`, `R-GHG95`), with `LEGACY_ENDED_BEFORE_OPENING` preserving
  `ended_before_opening` for checkpoints written by older builds.
- **No YOLO suggestion on cancelled permissions:** Never tell users to disable approvals or switch to YOLO mode when a
  permission request is cancelled for size or lost tool state.
- **Execution mode:** Explicit `no-workhorse` mode.
- **Per-PR review gate:** Option 4 — single fresh-context agent with the general charter below on `gpt-6.3-astra` at
  `medium` reasoning effort (no skill), launched natively if available or through `$scode-harness-shellout`.
- **Release note:** `No release note needed.`

## Implementation outline and requirement sources

### Requirement sources

- **User request & triage findings:** `efforts/user-experience-tweaks.md` and the six kept finding files under
  `efforts/user-experience-tweaks/`.
- **Binding repository constraints:**
  - `INTERNALS.md`: `R-48XTJ` (no per-harness branches in shared code), `R-K9N6P` (documented ACP content types and
    display fields only; never read `rawInput` or `_meta`), `R-YNDD0` (safe `tracing` logging).
  - `CONTRACT/global.md`: `R-0GZCQ` (concrete, actionable errors), `R-BN9KY` (untrusted agent output).
  - `CONTRACT/security.md`: `R-07RYQ` (every host/agent string in notices and refusals passes through `HostText`
    escaping in the GUI).
  - `CONTRACT/direct-agents.md`: `R-0HQSX` (calm closed-session status line; draft copyable), `R-0STE1` (failed setup
    wording covers failed `/clear`, not only startup), `R-TVR0D` (escaping of all host/agent text), `R-QHC43` (refusing
    `/model` and `/effort` while a blocking form waits; disambiguating duplicate choice labels; keeping strip/menu
    accurate), `R-N40W8` (permission ask bar), `R-YC4WY` (blocking forms).
  - `CONTRACT/keyboard-focus.md`: `R-R6TZG` (closed line and refusal row stay accessible).
  - `CONTRACT/session-view.md` (`R-46TP5`, `R-1DHJ0`), `CONTRACT/sessions-restart.md` (`R-3XDE5`, `R-S249S`), and
    `crates/farhelm-supervisor/src/service/core/CONTRACT.md` (`R-F9K19`): only the session's `RestartOffer` decides
    whether Restart is available; no error or status text may contradict it.
  - `CONTRACT/checkouts.md`: `R-20EX4` (startup `CheckoutPrep` notices show while starting and on failure and hide once
    ready).
  - `CONTRACT/session-creation.md` (`R-158VX`) and `crates/farhelm-supervisor/src/service/status/CONTRACT.md`
    (`R-BDDCN`, `R-CF6Z6`, `R-J2H06`): `ended_before_opening` still yields to a recorded Stop during startup, including
    on older checkpoints; `agent_ended` semantics stay unchanged; durable error detail joins stderr lines with `|` so
    session-list escaping never prints `<U+000A>`.
  - `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`: `R-N0Z5E`, `R-8SQ2T`, `R-GB1W8`, `R-2G0T3`, `R-A6JEC`,
    `R-FW5K0`, `R-3CZP5`, `R-PS4ZX`, `R-AE47K`, `R-ZE9PQ`, `R-HCKBW`, `R-650Q4`.
  - `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`: `R-FTVTY` (frozen checkpoint structs).
  - `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`: `R-F20D9`, `R-P8XKC`, `R-A70GF`, `R-67S0N`.
  - `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`: `R-51AQN`, `R-Q76YA`, `R-1S9PD`.
- **Planner-proposed implementation choices:**
  - Leave `FAILED_TEXT` unchanged (matching the finding's note that the error above is the place for the remedy on
    failed starts/setups, and avoiding contradicting `guard_not_applied` or clashing with sibling attachment-refusal
    wording).
  - Reuse `DirectAgentView::exit` (`Exit::Restart` vs `Exit::Stop`, already synced from
    `session_list::restart::offered`) behind a single `closed_line` helper rather than repeating
    `self.exit == Exit::Restart` at every call site.
  - Keep `self.state.noise_lines` (resetting to `0` on `(Call::Initialize, Ok(_))`) and `self.state.unhandled`
    (detecting prior generic entries by excluding reserved keys plus legacy `"agent_message_chunk content"` and
    `"agent_thought_chunk content"`) so no frozen checkpoint field changes; use an ACP-local `unhandled_log_label`
    helper rather than relaxing `codex/notices.rs::method_label`'s underscore rejection.
  - Keep `cancel_permission`'s single sentence template with `Option<&str>` title and `Option<&str>` next step rather
    than rewriting every existing refusal fragment.
  - Unify choice and mode label lookup into `setting_choice_label`, computing requested labels before
    `reported_config_options` mutates `self.state.meta` in both `(Call::SetConfig, Ok)` and the live permission branch
    so `setting_not_taken` needs no separate `reported: &[Value]` search and `missing_mode_warning` receives the
    finished label directly.
  - Preserve scroll position (`R-Q76YA`) when surfacing setting refusals or unconfirmed waits by adding
    `ViewRefusal::Input(HostText)` (keeping `ViewRefusal::Permission` separate) and a calm
    `ViewRefusal::Static(SETTING_UNCONFIRMED_TEXT)` note rather than scrolling the transcript to the bottom or copying
    unrelated `NoticeKind::Warning` notices, and clear both setting refusals unconditionally on reconnect in
    `prompt_record`.

### Planned PR stack (3 focused PRs)

1. **`01-start-failure-and-closed-lines`**
   (`fix: rewrite direct-agent startup failure errors and lost-connection line`):
   - `crates/farhelm-supervisor/src/direct_agent/runtime.rs`: update `ENDED_BEFORE_OPENING`,
     `INPUT_CLOSED_BEFORE_OPENING`, add `CLOSED_OUTPUT_RUNNING` and private `LEGACY_ENDED_BEFORE_OPENING`, extract
     `stderr_excerpt(&self, separator: &str)` (counting `separator.len()` toward `EXCERPT_BYTES`), add
     `Core::runtime_error_detail(&self, reason: &str, excerpt: ErrorExcerpt)` (placing
     `"Use Restart if it's available, or Replace to start over."` before any stderr excerpt, without branching on
     `plan.conversation`), use `ErrorExcerpt::StatusLine` (`" Last error output: {excerpt}"` joined with `" | "`,
     `R-J2H06`) in `Core::status`, `ErrorExcerpt::TranscriptBlock` (`"\n{excerpt}"` joined with `"\n"`) in
     `settle_closed_output` only when `was_ready` before `end_driver` (otherwise `ErrorExcerpt::None`), and
     `ErrorExcerpt::None` in `settle_lost_input`.
   - `crates/farhelm-supervisor/src/service/status.rs`: update the comment at line 322 quoting
     `"ended before its session opened"` to refer to `ENDED_BEFORE_OPENING`.
   - `crates/gui/farhelm-gui/src/direct_agent/view.rs`: keep `ENDED_TEXT` and `FAILED_TEXT` unchanged; replace
     `LOST_TEXT` with Restart-offered and Replace-only variants (updating its doc comment), and route the `ENDED_ID`
     status bar (visible text and `aria_label`) and any `Closed::line` refusal call site still using the closed line's
     words (`R-1S9PD`) through `DirectAgentView::closed_line` (or `Closed::line(self, exit: Exit)`).
   - Update `R-F20D9` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, adding new tests to `enforced_by:`) and
     `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md` per `### Must change`.
   - Update/add unit tests in `runtime/tests.rs` (including: fresh run with captured conversation whose stdout closes,
     named `--conversation` create failing before capture, two-line stderr `Core::status()` detail joined with `" | "`
     with no control characters, post-ready closed-stdout transcript excerpt vs startup no-duplicate, and
     `LEGACY_ENDED_BEFORE_OPENING` Stop precedence), `service/status.rs`, and `direct_agent/tests.rs` (Restart-offered
     vs Replace-only lost line; `FAILED_TEXT` unchanged).
   - Remove `efforts/user-experience-tweaks/start-failure-uses-protocol-terms.md`,
     `efforts/user-experience-tweaks/closed-chat-line-lacks-next-step.md`, and their `INDEX.md` entries (updating
     section count); add a `releasing/changelog.d/` fragment.

2. **`02-acp-notices-and-permission-cancels`**
   (`fix: rewrite ACP unhandled notices and permission-cancellation warnings in plain words`):
   - `crates/farhelm-supervisor/src/direct_agent/acp.rs`:
     - Emit an in-place plain-English `NoticeKind::Info` for each non-text `agent_message_chunk` / `agent_thought_chunk`
       content part (`image`, `audio`, `resource`/`resource_link`, or general content).
     - Emit one neutral `NoticeKind::Info` per run (`"Part of an earlier message can't be shown here."`) for non-text
       `user_message_chunk` content (`"user_message_chunk content"`), updating the comment beside `user_message_chunk`.
     - Keep `self.state.unhandled` logging each distinct kind once via `tracing::debug!` using `unhandled_log_label`
       (mapping fixed internal kinds to constants, stripping an optional `"notification "` prefix, then validating a
       short ASCII identifier or falling back to `"unknown"`); emit one dedicated notice per run for tool messages
       without a readable ID (`"The agent reported tool activity that Farhelm couldn't match to a tool call."`) and one
       generic notice per run (`"The agent sent an update that this version of Farhelm doesn't show."`) for all other
       unhandled updates/notifications/messages (excluding the reserved keys and legacy `"agent_message_chunk content"`
       / `"agent_thought_chunk content"` when checking whether a generic notice was already emitted).
     - Emit raw clamped `NoticeKind::CheckoutPrep` in `noise` for non-message-like lines while `Phase::Initializing`,
       reset `self.state.noise_lines = 0` on `(Call::Initialize, Ok(_))`, and emit plain-English `NoticeKind::Warning`
       (keeping `R-FW5K0` redaction) for all other non-protocol stdout lines.
     - Update `cancel_permission(id, title, refusal, next_step, out)` to use the single
       `"Farhelm refused a permission request..."` template, passing the clamped non-empty title (skipping
       `GENERIC_PERMISSION_TITLE`, no `locations` fallback, never reading `rawInput` or `_meta`) and the cause-specific
       next steps (smaller changes, plain text / smaller steps, `R-2G0T3`-accurate lost-tool-state guidance, or
       answering waiting requests first — never suggesting YOLO mode).
   - Update `R-GB1W8` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, adding new tests to `enforced_by:`) and
     `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md` per `### Must change`.
   - Update/add unit tests in `crates/farhelm-supervisor/src/direct_agent/acp/tests.rs` (including: two consecutive
     image reply chunks both noticed in place, non-text `user_message_chunk` during and after a load producing one
     neutral notice in total, multiple distinct unknown updates and an unknown notification method such as `session/foo`
     producing one user notice while logging each sanitized kind rather than `"unknown"`, a legacy checkpoint containing
     `"agent_message_chunk content"` or `"agent_thought_chunk content"` still showing the generic notice on the first
     unknown update, 3 startup banner lines followed by a post-ready stray output warning — updating the stale "login
     shell's banner" doc comment on `noise_is_noticed_a_few_times_and_unknown_requests_are_refused` per `R-HRGEV` — and
     cancelled permission warnings with title, without title, size limit, and lost tool state).
   - Remove `efforts/user-experience-tweaks/protocol-jargon-notices-in-conversation.md`,
     `efforts/user-experience-tweaks/cancelled-permission-notice-names-nothing.md`, and their `INDEX.md` entries
     (updating section counts); add a `releasing/changelog.d/` fragment.

3. **`03-setting-refusal-labels-and-visibility`**
   (`fix: show human setting labels in warnings and surface setting refusals beside the editor`):
   - `crates/farhelm-supervisor/src/direct_agent/acp.rs`: extend `setting_label` (mapping mode option to
     `"permissions"`), add unified `setting_choice_label` (handling both config options and `meta.modes`, disambiguating
     duplicate listed names with `"<name> (<clamped_id>)"`), compute requested labels before `reported_config_options`
     in both `(Call::SetConfig, Ok)` and the live permission branch of `on_response`, pass the finished label to
     `missing_mode_warning`, disambiguate equal requested/reported labels in `setting_not_taken`, show both display name
     and clamped ID (`"{name} ({id})"`) in `unconfirmed_mode_warning`'s bypass branch (`R-3CZP5`), and apply across
     `(Call::SetConfig, Err)`, `retire_setting_changes`, `setting_not_taken`, `(Call::SetMode, Err)`,
     `missing_mode_warning`, and `unconfirmed_mode_warning`.
   - `crates/gui/farhelm-gui/src/direct_agent/action_notes.rs` and `view.rs`:
     - Extend `run_slash`'s `self.blocking_question()` guard to
       `matches!(run, Run::SetConfig { .. } | Run::Refuse(slash::Refusal::NoOption(_) | slash::Refusal::EmptyChoices(_) | slash::Refusal::NoChoice(..))) || run.requests_choices(&self.slash.draft.text)`
       (keeping draft, attachments, and pick untouched; updating the comment above it).
     - Keep `ViewRefusal::Permission(HostText)` untouched and add `ViewRefusal::Input(HostText)` (drawn with the same
       escaped `HostSentence`, updating the comments on `ViewRefusal` and `ClearRefusal` that previously stated host
       refusals live only in the transcript).
     - Return `!answering && had_live_setting` from `Actions::refused` (checked before removing a single candidate) and
       set `self.refusal = Some(ViewRefusal::Input(HostText::from_host(text)))` on live `InputRefused` when `true` and
       `self.closed().is_none()`.
     - Return `wait_ended && !already_displayed` from `Actions::settle` and, on live events (`!snapshot`), set
       `self.refusal = Some(ViewRefusal::Static(SETTING_UNCONFIRMED_TEXT))`
       (`"The setting change may not have gone through. Check the bottom of the conversation for details."`) when
       `true`, `!self.following`, `self.closed().is_none()`, and `self.refusal.is_none()`.
     - In `prompt_record` right after `actions.snapshot(...)`, clear `self.refusal = None` whenever
       `matches!(self.refusal, Some(ViewRefusal::Input(_)) | Some(ViewRefusal::Static(SETTING_UNCONFIRMED_TEXT)))`.
   - Update `R-P8XKC` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`) and `R-51AQN`
     (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) unconditionally (adding new tests to `enforced_by:`), plus
     `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`, per `### Must change`.
   - Add unit tests in `acp/tests.rs` (human labels on `SetConfig` refusal, `retire_setting_changes`,
     `setting_not_taken` including `"no longer offers that choice"` and `"no longer offers that setting"`, live
     permission switch reply withdrawing the mode still naming its human label in `missing_mode_warning`, duplicate
     choice-name disambiguation, and bypass mode warning showing both name and ID), `direct_agent/tests/slash_menu.rs`,
     `direct_agent/tests/questions.rs` (submitted `/model <listed value>`, `/model <unlisted value>`, `/effort <value>`,
     and typed `/model <value>` with `NoOption` / `EmptyChoices` under a blocking form send nothing, show
     `QUESTION_FIRST_TEXT`, and keep draft/attachments/pick), and `direct_agent/tests/action_notes.rs` (single refused
     setting shown at bottom and scrolled up, scrolled-up setting wait ending without value or ended by Escape showing
     `SETTING_UNCONFIRMED_TEXT` without moving scroll, unrelated warning not shown or overwriting refusal,
     `refusal_text_survives_the_rebuilt_transcript` asserting the refusal row is cleared after reconnect so only the
     action note shows it, and reconnect to a new run `!same_run` clearing `ViewRefusal::Input` and
     `ViewRefusal::Static(SETTING_UNCONFIRMED_TEXT)` while leaving `ViewRefusal::Permission` untouched).
   - Remove `efforts/user-experience-tweaks/refused-setting-warning-shows-raw-ids.md`,
     `efforts/user-experience-tweaks/refused-setting-reported-out-of-sight.md`, their `INDEX.md` entries (updating
     section count), and this plan's `TODO.md` entry; add a `releasing/changelog.d/` fragment.

### Validation

Choose and report checks per `.agents/test-evidence.md` and `.agents/validation.md` (`## Finishing work` and applicable
Rust/spec/changelog check entries). Run narrow `farhelm-supervisor` (`direct_agent` and `service::status`) and
`farhelm-gui` (`direct_agent`) tests through `python3 scripts/record-test-run.py` (using configured boats or test
workers when settings provide them), plus `python3 -B scripts/spec-for check`,
`python3 -B scripts/todo-picker.py check`, `python3 releasing/check-changelog.py format`,
`python -B scripts/check-test-sleeps.py` (with the isolated interpreter prepared in `docs/test-sleep-check.md`),
`cargo fmt --all -- --check`, `cargo clippy -p farhelm-supervisor -p farhelm-gui --all-targets -- -D warnings`, and
`dprint check` on touched Markdown files.

## Scope reassessment

Before implementing any substantial departure from the outline above (for example, introducing a wire protocol bump, a
checkpoint format bump, mapping ACP error codes to sign-in errors, or adding new refusal banners outside `ViewRefusal`),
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

Supply the original request, settled decisions, this outline, current diff, and proposed departure (what changed, why it
is necessary, and which simpler alternative was ruled out). A close reuse-versus-duplication call within the agreed
scope is a routine fork: decide after reassessment and log it as `DECISION`. Repeated corrective reviews of the same
component also require reassessing its necessity before another repair round.

## PR discipline

- Build a linear stack of draft PRs using the `jjstack` skill with bookmarks
  `plan/chat-supervisor-notices-copy/<nn>-<short-name>` (`01-start-failure-and-closed-lines`,
  `02-acp-notices-and-permission-cancels`, `03-setting-refusal-labels-and-visibility`).
- Base the stack on `main@origin` (or on this plan's own open PRs when resuming, per `plans/.agents/executing.md`,
  "Executing one plan", step 6). Never rebase onto `main@origin` mid-stack or before delivery.
- Keep all PRs as drafts; never mark ready and never merge. Restructure an earlier PR in the stack rather than stacking
  a corrective commit on top.
- Never edit `plans/`.
- Follow `AGENTS.md`, "Conventional Commits" and "Changelog fragments", for every PR.

## Review gate

Before finishing each PR in the stack, run a single fresh-context code review with the general charter below on
**`gpt-6.3-astra` at `medium` reasoning effort** (Option 4, no skill; launched natively if available, otherwise via
`$scode-harness-shellout`). Supply the checkout root, the PR's commit range or bookmark, the acceptance criteria from
this file, the full text of `.agents/test-authoring.md` verbatim (whenever the PR changes tests), a private findings
file path in your scratch directory, and this full charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Resolve every real finding in the PR before moving on. Do **not** run a per-PR spec-compliance review at step 8: the
whole-stack spec-compliance review runs once at step 11 (`plans/.agents/executing.md`, "Executing one plan", step 11).
Because this stack changes user-visible in-app wording, also run the single holistic user-facing text review
(`gemini-4-neon` at `high` effort via Antigravity per `.agents/user-facing-text-review.md`) once at step 11 before
writing the delivery report.

## Decision logging and unattended fallback

Log consequential design choices in the plan's working log as `DECISION` with the alternatives considered.

Follow `plans/AGENTS.md`, "Unattended means no questions", and `plans/.agents/executing.md`, "Executing one plan", step
10 (Blocking): never ask the maintainer anything in conversation (no question tool, no optional next steps, no
confirmation prompts). Settle routine implementation forks within the agreed scope and log them as `DECISION`. If you
hit a genuine product fork or an unlisted spec change that qualifies under `.agents/spec-compliance-review.md`, "Rules
that need the maintainer", push what is consistent and block via `queue block` (step 10). Record notable observations
and possible follow-ups in the delivery report.

## Done criterion

Every PR in the stack exists as a draft PR on GitHub and has passed its `gpt-6.3-astra` `medium` review gate, all six
resolved finding files and their `efforts/user-experience-tweaks/INDEX.md` entries (with updated counts) are removed,
this plan's `TODO.md` entry is removed in PR 3, all spec edits in `## Spec compliance` are in place and verified, and
all **Decisions already made** entries are satisfied. (Delivering the report and running step 11 reviews are the
executor's closing steps, not part of this criterion.)

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Routing commands

```
python3 -B scripts/spec-for crates/farhelm-supervisor/src/direct_agent/acp.rs crates/farhelm-supervisor/src/direct_agent/runtime.rs crates/farhelm-supervisor/src/service/status.rs crates/gui/farhelm-gui/src/direct_agent/view.rs crates/gui/farhelm-gui/src/direct_agent/action_notes.rs
python3 -B scripts/spec-for --part direct-agents
python3 -B scripts/spec-for --part session-status-row
```

### Must honor

- `INTERNALS.md`:
  - `R-48XTJ`: No per-harness `kind == X` or wildcard branches in shared code.
  - `R-K9N6P`: Use only documented ACP content block types and display fields; never read `rawInput` or `_meta` for
    cancelled-permission labels.
  - `R-YNDD0`: Log unhandled ACP update kinds through `tracing` only as sanitized short ASCII identifiers (`R-GB1W8`),
    never parameters, payloads, or raw JSON.
- `CONTRACT/global.md`:
  - `R-0GZCQ`: Every failure and cancelled permission request surfaces a concrete, actionable error.
  - `R-BN9KY`: Agent output is untrusted; never discard operational error evidence or weaken secret redaction.
- `CONTRACT/security.md`:
  - `R-07RYQ`: Every host/agent string in notices, action labels, and editor-side refusals passes through `HostText`
    escaping in the GUI.
- `CONTRACT/direct-agents.md`:
  - `R-0HQSX`: Closed direct-agent sessions keep the transcript viewable, replace the editor with a calm status line,
    and keep the unsent draft copyable.
  - `R-0STE1`: Failed-setup wording covers a failed `/clear`, not only startup.
  - `R-TVR0D`: Every piece of host or agent text in the surface renders escaped.
  - `R-QHC43`: `/model` and `/effort` are refused with the reason while a blocking form waits, duplicate choice labels
    are disambiguated, and strip/menu state stays accurate.
  - `R-N40W8`, `R-YC4WY`: Permission ask bar, blocking/optional forms, and their guards stay untouched.
- `CONTRACT/keyboard-focus.md`:
  - `R-R6TZG`: The closed status line and refusal row stay readable by assistive technology.
- `CONTRACT/session-view.md` (`R-46TP5`, `R-1DHJ0`), `CONTRACT/sessions-lifecycle.md` (`R-2RVX3`),
  `CONTRACT/sessions-restart.md` (`R-3XDE5`, `R-S249S`), and `crates/farhelm-supervisor/src/service/core/CONTRACT.md`
  (`R-F9K19`):
  - Only the session's `RestartOffer` decides whether Restart is available; no error or status line may contradict it.
    Replace stays available for the direct-agent sessions this wording reaches.
- `CONTRACT/durability-and-upgrades.md` (`R-14F9Q`):
  - Upgrades keep reading older checkpoints; downgrades to an older supervisor are unsupported.
- `CONTRACT/checkouts.md`:
  - `R-20EX4`: Startup `CheckoutPrep` notices show while starting and on failure and hide once ready or lost.
- `crates/farhelm-supervisor/src/launch/CONTRACT.md`:
  - `R-HRGEV`: Shell startup files and managed checkout preparation write to stderr and never reach the protocol's
    stdout; pre-initialize non-protocol stdout comes only from the agent or a wrapper around it.
- `CONTRACT/session-creation.md` (`R-158VX`) and `crates/farhelm-supervisor/src/service/status/CONTRACT.md` (`R-BDDCN`,
  `R-CF6Z6`, `R-J2H06`):
  - A recorded Stop during startup still wins over `ENDED_BEFORE_OPENING` (and `LEGACY_ENDED_BEFORE_OPENING` from older
    checkpoints); `agent_ended` semantics stay unchanged.
  - `R-J2H06`: The excerpt in a durable error detail joins lines with `|` (counting the separators toward the 500-byte
    bound), since the session list spells out line breaks as control-character escapes.
- `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`:
  - `R-N0Z5E`, `R-8SQ2T`: Status precedence and stderr excerpt handling stay intact.
  - `R-2G0T3`: Every ACP permission-cancellation condition, size/option bound, and lost-tool-state guard (and how it
    clears) stays intact.
  - `R-FW5K0`: Never quote form contents or message-like non-protocol lines when forms were offered.
  - `R-3CZP5`: Possible-bypass warnings keep their meaning when naming a mode by label (showing both display name and
    clamped ID when they differ so ID-based bypass evidence stays visible).
  - `R-AE47K`, `R-PS4ZX`: Frozen checkpoint formats 1–14 remain readable with no format bump; `self.state.unhandled`,
    `self.state.noise_lines`, and transcript ring bounds stay intact.
  - `R-A6JEC`, `R-ZE9PQ`, `R-HCKBW`, `R-650Q4`: Setting persistence and warnings, snapshot/replay ordering, and
    host-side refusal routing stay intact.
  - `R-GB1W8` (Codex part): Codex diagnostics never quote raw messages, error data, or settings.
- `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`:
  - `R-FTVTY`: No changes to serialized checkpoint structs.
- `crates/farhelm-proto/CONTRACT.md` and `crates/farhelm-proto/src/direct_agent/CONTRACT.md`:
  - `R-6A50T`, `R-MG4R6`, `R-BHMV9`, `R-GHG95`: Reuse existing notice kinds with no wire change and no protocol bump.
- `crates/gui/farhelm-gui/src/direct_agent/`:
  - `R-67S0N`, `R-A70GF`, `R-Q76YA`: Host text escaping, single reconnect action-note semantics without guessing what an
    unnamed refusal answered, and scroll position preservation stay intact.
  - `R-1S9PD`: A file offered to a closed surface is refused in the words this rule gives when PR 1 is built. Route
    `AttachmentRefusal::Closed` through the new closed-line helper only while this rule still asks for the closed line's
    words.

### Must change

All edits below are routine module-contract alignments following directly from settled behavior; none meets
`.agents/spec-compliance-review.md`, "Rules that need the maintainer" (no security-critical rule change, no fundamental
cross-cutting principle change, and no genuine product ambiguity). Wire each PR's new/updated tests into the edited
rules' `enforced_by:` lists.

#### 1. `R-F20D9` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`) — _PR 1 (follows directly from settled behavior)_

- **Summary:** unchanged (stays true).
- **Current detail (Closing):**
  > Closing (R-0HQSX): once the agent has ended, could not be set up to take prompts or lost its connection, a calm line
  > replaces the prompt editor and says which of the three happened, without blame and without promising a way back.
  > Keep the unsent draft text available to copy from this session, including on the recovery card.
- **Planned new detail (Closing):**
  > Closing (R-0HQSX): once the agent has ended, could not be set up to take prompts or lost its connection, a calm line
  > replaces the prompt editor and says which of the three happened, without blame. For a lost connection it also says
  > that Farhelm can't reconnect and names the way on: Restart where the session offers it, otherwise Replace. For an
  > ended agent or a failed setup it promises no way back, since what helps depends on why it stopped. Keep the unsent
  > draft text available to copy from this session, including on the recovery card.
- **History (`spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`):** Add a dated entry noting that for a lost
  connection the closed line now says Farhelm can't reconnect and names Restart where the session offers it (otherwise
  Replace), narrowing the 2026-12-11 duty to promise no way back to ended sessions and failed setups because the old
  lost-connection wording read like a temporary drop that heals by itself. Source: plan `chat-supervisor-notices-copy`.

#### 2. `R-GB1W8` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`) — _PR 2 (follows directly from settled behavior)_

- **Current summary clause (ACP):**
  > On ACP unhandled agent updates show once as a dim notice, unhandled agent requests are refused (except under a
  > waiting request's ID, R-FW5K0), and non-protocol output is noticed a few times then skipped, though a broken JSON
  > line can count as lost output, which is always noticed, or make later permission requests be cancelled (R-2G0T3;
  > detail).
- **Planned new summary clause (ACP):**
  > On ACP non-text reply and thought parts show a dim notice in place, tool messages without a readable call ID and
  > non-text user messages the agent sends back show once as a dim notice, other unhandled agent updates show one plain
  > dim notice per run (logging each distinct kind once as a safe ASCII identifier), unhandled agent requests are
  > refused (except under a waiting request's ID, R-FW5K0), and non-protocol output is noticed a few times then skipped
  > (before the agent answers `initialize`, a line that isn't message-like is startup output instead of a warning, and
  > that answer starts the count again), though a broken JSON line can count as lost output, which is always noticed, or
  > make later permission requests be cancelled (R-2G0T3; detail).
- **Current detail (ACP, "Output on the protocol stream..." paragraph):**
  > Output on the protocol stream that is not a protocol message is noticed a few times, quoted except where R-FW5K0
  > forbids it, and otherwise skipped, except that a damaged protocol message is handled as an overlong line is, as lost
  > output that is always noticed unless it counts as a notification (R-2G0T3), and that a damaged notification, another
  > line that starts as a JSON object but does not parse, or a tool message without a readable call ID, which is noticed
  > once per kind, can make later permission requests be cancelled (R-2G0T3). ...
- **Planned detail change (ACP):** In that sentence, change `which is noticed once per kind` to `which is noticed once`,
  and add this paragraph directly after that paragraph:
  > Before the agent answers `initialize`, a line that doesn't look like a message shows as a startup notice (R-20EX4),
  > since a banner from the agent or a wrapper around it is not a fault in the conversation. The count starts again when
  > the agent answers `initialize`, so those lines never use up the warnings after it. Each reply or thought part that
  > isn't text leaves a dim notice in its place, every time, so nothing is missing without a mark. The notice names an
  > image, audio or a resource, and otherwise just says content. A user message the agent sends back with non-text
  > content leaves one neutral dim notice per run, during a replay or not. Other unhandled updates show one plain dim
  > notice per run, logging each distinct kind once as a short sanitized ASCII identifier.
- **History (`spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`):** Add a dated entry recording the
  plain-language ACP notices, per-part non-text reply/thought notices, neutral notice for non-text user messages the
  agent sends back, single generic unknown-update notice per run with sanitized ASCII logging, and pre-initialize
  startup-output classification, with the count starting again once `initialize` is answered. Source: plan
  `chat-supervisor-notices-copy`.

#### 3. `R-P8XKC` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`) — _PR 3 (follows directly from settled behavior)_

- **Summary:** unchanged (stays true).
- **Current detail:**
  > Bare `/model` and `/effort` requests keep the draft and get the same explanation locally. Submitted setting values
  > still go to the host, which refuses them.
- **Planned new detail:**
  > `/model` and `/effort`, with or without a value, keep the draft and get the same explanation locally. The host still
  > refuses a setting change that reaches it while the form waits (R-QHC43).

#### 4. `R-51AQN` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) — _PR 3 (follows directly from settled behavior)_

- **Summary:** unchanged (stays true).
- **Current detail:**
  > While a blocking one waits refuse `/clear` and bare requests for choices locally. The host refuses submitted setting
  > values.
- **Planned new detail (replace that sentence and add the editor-side refusal paragraph directly after it):**
  > While a blocking one waits refuse `/clear`, `/model` and `/effort` locally, with or without a value. The host keeps
  > its own check (R-QHC43).
  >
  > While a `/model` or `/effort` change is unanswered, show a refusal of this viewer's input (`InputRefused`) beside
  > the editor as well as in the transcript, unless a permission answer is on its way. The host doesn't say what such a
  > refusal answered, so show its own escaped words (R-67S0N, R-TVR0D) without presenting it as the answer to the
  > change. While scrolled up, if a setting's own pending wait ends without the session showing the requested value and
  > no other refusal is showing, show a calm static note beside the editor. Say that the change may not have gone
  > through and point to the bottom of the conversation. On a reconnect, clear either setting refusal beside the editor
  > so a stale copy cannot outlive its run or duplicate R-A70GF's note. Leave the scroll position alone (R-Q76YA).
- **History (`spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`):** Add a dated entry covering both
  `R-P8XKC` and `R-51AQN` (local blocking-form refusal on submitted setting choices, editor-side surfacing of live
  setting-window `InputRefused`, scrolled-up static note when a setting's pending wait ends without the session showing
  the requested value, and clearing either setting refusal on reconnect). Source: plan `chat-supervisor-notices-copy`.

### Concern checklist

- **Root `INTERNALS.md` concern triggers:**
  - `R-3BX7G` (wire messages / protocol version / direct-agent stream): **No** — reuses existing
    `DirectAgentOutput::Notice` kinds (`Info`, `CheckoutPrep`, `Warning`, `Error`, `InputRefused`) and
    `SessionStatus::Error` detail strings with no wire schema or protocol version change.
  - `R-6D400` (terminal/agent host protocol, adoption, stored checkpoints): **Yes**
    (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, `R-AE47K`;
    `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, `R-FTVTY`) — `ENDED_BEFORE_OPENING` changes text, so
    `Core::status().ended_before_opening` keeps matching `LEGACY_ENDED_BEFORE_OPENING` for checkpoints created by older
    builds; `noise_lines` and `unhandled` keep their existing frozen types and bounds with no checkpoint struct changes.
  - `R-RDJKN` (`get.farhelm.io` / `farhelm.io` / feedback): **No**.
  - `R-ZM4W8` (restart survival / stored data meaning): **Yes**
    (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, `R-AE47K`, `R-N0Z5E`;
    `crates/farhelm-supervisor/src/service/status/CONTRACT.md`, `R-BDDCN`; `CONTRACT/durability-and-upgrades.md`,
    `R-14F9Q`) — handled by `LEGACY_ENDED_BEFORE_OPENING` matching in `Core::status()`; downgrades to an older
    supervisor are unsupported (`R-14F9Q`).
  - `R-QMPWJ` (older Farhelm sessions / resumed conversations): **Yes**
    (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, `R-AE47K`) — handled by recognizing
    `LEGACY_ENDED_BEFORE_OPENING` and excluding legacy `"agent_message_chunk content"` and
    `"agent_thought_chunk content"` entries when inferring whether a generic unknown-update notice was already emitted
    from existing `self.state.unhandled` entries.
  - `R-C5698` (installer / updater / release site): **No**.
- **Path-independent concerns (`.agents/spec-compliance-review.md`, "Checks beyond the verdicts"):**
  - Wire/protocol/persisted format or snapshot fixtures: **No** (no wire or schema change; checkpoint golden fixtures
    remain unchanged; `LEGACY_ENDED_BEFORE_OPENING` preserves Stop-vs-startup-error precedence for older checkpoints).
  - Restart survival / running session after update: **Yes** — covered by `R-AE47K`, `LEGACY_ENDED_BEFORE_OPENING`, and
    legacy `self.state.unhandled` key exclusion above.
  - Installer / updater / Mac bundle / release site: **No**.
  - CLI surface agents are taught / terminal output: **No**.
  - Outbound connections, credentials, trust decisions, destructive actions: **No** (permission cancellation rules under
    `R-2G0T3`, Guarded mode checks under `R-3CZP5`, and form redaction under `R-FW5K0` are preserved unchanged; all
    notice and refusal text stays escaped via `R-07RYQ` / `R-TVR0D`).
  - Per-harness or per-provider branches outside mapped places (`AGENTS.md`, "Code rules"): **No** (`R-48XTJ` honored
    throughout).
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):**
  - No new async UI action or overlap is introduced. Refusing `/model` and `/effort` locally while a blocking question
    form waits happens synchronously before any network round trip; submitting a setting change remains the existing
    async agent RPC tracked by `PendingKind::Settings` and `Action::Setting` (`R-QHC43`, `R-A70GF`), and showing its
    refusal or unconfirmed-wait note in `ViewRefusal` is a purely passive display update.

### Execution-time spec review

Run the whole-stack spec-compliance review once at step 11 (`plans/.agents/executing.md`, "Executing one plan", step
11), and follow `.agents/spec-compliance-review.md`, "Repeating a review", for any follow-up fixes. Any unlisted rule
change discovered during execution that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the
maintainer", is a block (step 10). Verified local wording and spec corrections do not restart ordinary code review,
scope reassessment, or unaffected runtime tests.

## Release note

No release note needed.
