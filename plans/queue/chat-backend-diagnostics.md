# Direct-agent error details and startup output

## Project identity and checkout check

This plan targets GitHub repository `scode/farhelm`. Before doing anything else — and before touching any working log —
verify that the nearest Git worktree or jj workspace containing the current working directory (a `.git` file counts as
well as a `.git` directory; do not walk up to an enclosing checkout if the nearest one fails) has a remote pointing at
`scode/farhelm` (SSH or HTTPS, with or without `.git`). If it does not, stop immediately, write nothing (including the
working log), and report that the goal must be run from a checkout of `scode/farhelm`.

Every repository path in this goal is relative to the root of the checkout the executing session runs in.

## Goal

Surface actionable diagnostics for directly integrated agents (Antigravity (Farhelm), Codex (Farhelm), and any direct
agent sharing the supervisor runtime) across four gaps from `efforts/user-experience-tweaks.md`:

1. **Log ACP JSON-RPC error codes and include readable error details (`agent-error-details-dropped.md`).** At the single
   JSON-RPC error parse site in `crates/farhelm-supervisor/src/direct_agent/acp.rs`, log the numeric `error.code`
   through `tracing::debug!` (never logging `error.message` or `error.data`, per `R-FW5K0`, `R-YNDD0`, `R-BN9KY`,
   `R-R73TB`) and append readable `error.data` to the returned error text within the existing clamping bounds used by
   all `on_response` failure and warning paths (`initialize`, `session/new`, `/clear`, `session/load`, `session/resume`,
   `session/prompt`, `session/set_mode`, `session/set_config_option`, and live permission switches). To honor `R-K9N6P`
   strictly (relying only on JSON-RPC's documented `code`, `message`, and `data` without guessing undocumented member
   names), format `error.data` only when it is a non-empty string (shown as it is) or an object whose non-empty
   top-level string members are shown as `name: value` in the order received, giving no member name a special meaning
   (skipping values already contained in `error.message`, and leaving other shapes such as numbers, arrays, or nested
   objects out of the notice). Keep Codex's deliberate redaction of protocol error messages and data (`R-GB1W8`) and its
   gateway check (`R-04E0J`) in `crates/farhelm-supervisor/src/direct_agent/codex/rpc.rs` untouched.
2. **Show a crashed ready chat agent's last error output (`crashed-chat-agent-hides-error-output.md`).**
   - Clear `stderr_tail` when the run becomes `Ready` (in `Core::note_phase` in
     `crates/farhelm-supervisor/src/direct_agent/runtime.rs`) so startup output stays hidden once ready (`R-20EX4`) and
     can never be shown as a crash reason or in a ready run's closed-stdout Error.
   - In `Core::on_exited`, check the phase and `self.error.is_none()` before `end_driver` (as `ended_before_opening`
     already does). When a `Ready` agent with no existing `self.error` exits with a nonzero exit code or a signal that
     no user Stop, Restart, or Delete caused, and `!self.stderr_tail.is_empty()`, call `Core::excerpt(...)` directly
     with a short label (e.g. `"Last output before the agent ended"`) and emit one `NoticeKind::Error` notice
     immediately before `DirectAgentOutput::Exited`.
   - Reuse `SharedState.stopping` (from dependency `idle-chat-stop-reject-message.md`) for Stop so a refused or failed
     Stop clears it via `StopInputGuard` and a committed Stop suppresses the crash notice. Add `user_ended: bool` to
     `SharedState` and `KnownRun` to suppress the crash notice for Delete (marked just before `finish_teardown_steps`
     sweeps in `crates/farhelm-supervisor/src/service/teardown.rs` and preserved across `reopen_closed_direct_runtime`
     on a failed Delete), for Restart (marked by calling `mark_user_ended()` on the closed previous handle just before
     `sweep_before_direct_restart` in `crates/farhelm-supervisor/src/service/core/direct_agents.rs` so every later
     `known_run()` — including `reopen_previous_runtime`, `restore_after_failed_direct_restart`, and
     `publish_ambiguous_direct_restart` on the previous host — carries it while pre-sweep refusals and replacement-host
     `KnownRun`s stay unflagged), and on supervisor-restart adoption (seeded from the post-reload row's `LastOutcome`:
     `StopRequested`, or `Exited` with an `annotation`, which only a user's stop sets).
   - Keep routine stderr hidden while the agent works, keep `DirectAgentOutput::Exited` as the run's final event
     (`R-ZE9PQ`), keep `SessionStatus::Exited` unchanged (`R-N0Z5E`), and emit no notice on exit code 0, when
     `self.error.is_some()`, or when `stderr_tail` is empty.
3. **Remove the 40-line startup-output cap and quiet Git ref spam (`startup-output-stops-at-forty-lines.md`).**
   - In `crates/farhelm-supervisor/src/launch.rs` (and caller `crates/farhelm-supervisor/src/spare_build.rs`), thread an
     explicit `quiet: bool` parameter through `clone_from_repo_cache` and `init_and_fetch` (`true` when
     `spec.protocol_stdio`, `false` for terminal launches and background spare builds per `R-20EX4` and `R-W6W7S`) and
     pass `--quiet` to the bare repository cache `git fetch` when `quiet` is true so updated branch and tag lists do not
     clutter startup notices or push setup output out of the transcript ring (Git errors still print).
   - In `crates/farhelm-supervisor/src/spare_take.rs`, also pass `--quiet` to the spare
     `git fetch --force --prune --prune-tags` and `git merge --ff-only --no-verify-signatures` when
     `spec.protocol_stdio` is true (keeping `"Farhelm: updating a checkout prepared earlier from GitHub."` printed, Git
     errors visible, and terminal launches unchanged) so the default fast-launch path (`R-EPYQH`) does not spam startup
     output with ref lists or diffstats.
   - In `crates/farhelm-supervisor/src/direct_agent/runtime.rs`, remove `STARTUP_STDERR_NOTICES`,
     `Core::show_capped_startup_output`, `Core::pin_if_starting`, and all calls to them. In `Core::on_stderr_line`, let
     every nonblank stderr line while starting emit a `NoticeKind::CheckoutPrep` notice (clamped to `MAX_STDERR_LINE`)
     straight into the transcript ring. Keep `stderr_notices: u32` in `checkpoint.rs` (`RuntimeV1Out` / `RuntimeV1In` /
     `Restored`, writing `0` from `Core::checkpoint_body`) untouched as a frozen format 1–14 field (`R-AE47K`,
     `R-FTVTY`) so there is no checkpoint format bump.
   - In `crates/farhelm-supervisor/src/direct_agent/transcript.rs`, remove startup-notice trim pinning
     (`Transcript.pins`, `Transcript::pin_startup_notices`, `Transcript::unpin`, and all pin-index maintenance in
     `push_observing_trim`, `forget_previous_body`, and `trim`) so `Transcript::trim` always drops the oldest event
     first past `TRANSCRIPT_BYTES` (2 MiB) or `TRANSCRIPT_EVENTS` (8,192) and sets `omitted = true`. Keep snapshot-side
     `Transcript::pinned_notices()` (`PINNED_NOTICE_BYTES`, `PINNED_NOTICE_EVENTS`) in `snapshot(...)` intact for
     current-run startup notices still in the transcript (`R-6A50T`, `R-ZE9PQ`).
4. **Drop `TERM`/`COLORTERM` on direct-agent launches and clean ANSI color/cursor codes and carriage-return progress
   overwrites from non-approval direct-agent output (`colour-codes-litter-output.md`).**
   - **Drop `TERM` and `COLORTERM` on direct-agent launches:**
     - In `crates/farhelm-supervisor/src/service/core/host_launch.rs`, add an agent-host environment builder
       (`agent_host_child_env`, sharing the core layering with `host_child_env` via `child_env_on`) that keeps
       `TERM_PROGRAM=farhelm`, `TERM_PROGRAM_VERSION`, `SHELL`, `PWD`, `PATH`, Mac `LANG`, and `NOT_INHERITED`
       scrubbing, while omitting and removing `TERM` and `COLORTERM` (removing any inherited values from the supervisor
       environment or `launch_env`). Keep `host_child_env` unchanged for terminal hosts, tab hosts, `probe_shell`, and
       `agent_screen` (`R-D454N`).
     - In `crates/farhelm-supervisor/src/service/core/direct_agents.rs` (`spawn_direct_agent`), build the agent host
       child's environment with `agent_host_child_env` instead of `host_child_env`.
     - In `crates/farhelm-supervisor/src/launch.rs` (`launch_child_command` / `preparation_child_command`), stop setting
       `COLORTERM=truecolor` when `spec.protocol_stdio` is true (keeping `COLORTERM=truecolor` for terminal launches).
   - **Normalize ANSI color/cursor CSI sequences and bare `\r` progress overwrites in non-approval output:**
     - Add a small, strictly scoped normalizer under `crates/farhelm-supervisor/src/direct_agent/` (e.g.
       `crates/farhelm-supervisor/src/direct_agent/ansi.rs`, declared in
       `crates/farhelm-supervisor/src/direct_agent.rs`) that removes well-formed CSI sequences that set color or text
       style (final byte `m`), move, save, restore, show or hide the cursor (final bytes `A` to `H`, `f`, `d`, `` ` ``,
       `a`, `e`, `s`, `u`, and `?25h` / `?25l`), or erase from the cursor (`J`, `K`), each only with the parameters that
       form defines, normalizes `\r\n` to `\n`, and collapses bare `\r` progress overwrites within a line (keeping what
       follows the last `\r`, or the last non-empty segment if the line ends in `\r`). Every other CSI sequence, OSC,
       DCS, APC, malformed `ESC`, other C0/C1 controls, and all Unicode invisible/direction-changing characters are left
       as sent.
     - Apply it in three places:
       - `crates/farhelm-supervisor/src/direct_agent/runtime.rs`: at the top of `on_stderr_line` before the blank-line
         check (so escape-only lines count as blank and are neither emitted nor kept), and at the top of
         `on_cut_stderr_line` before its blank check and before cutting and appending `… [cut]` (so a cut progress line
         does not collapse to `… [cut]` alone).
       - `crates/farhelm-supervisor/src/direct_agent/acp.rs`: **only** on `ToolBody::Text` parts of `execute` tool calls
         (tracked via `fields.kind == Some("execute")` or an in-memory `#[serde(skip)] is_execute: bool` on `CallRef`,
         defaulting safely to `false` on checkpoint restore so `CallRef`'s frozen format under `R-FTVTY` / `R-AE47K` is
         unchanged) and **only** from non-permission-request `tool_call` or `tool_call_update` messages whose status is
         `in_progress`, `completed`, or `failed`. When a repeated `tool_call` omits `content`, clean the redrawn copy
         only if the kept body came from a message whose text this driver cleaned. Track that in memory on `CallRef`
         (`#[serde(skip)]`, default `false`), set it when such a message supplies content, and clear it when a
         permission request or any other message supplies content. Otherwise redraw the kept body raw. Never clean
         drawers populated from `on_request` (permission requests), `pending` tool calls, non-`execute` tools (reads,
         edits, searches, fetches), `ToolBody::Diff` parts, or kept actions (`Supplied::of` / `CallRef.action`).
       - `crates/farhelm-supervisor/src/direct_agent/codex/projection/tools.rs`: keep `Item.output` completely raw
         (`R-FTVTY`, `R-AE47K`) and normalize only when building the displayed body inside `command_body` (on
         `aggregatedOutput` and on the raw output slice before prepending `[earlier output omitted]`, never touching
         `self.command`, `tail()`, or file diffs/patches; document in the helper's docs that a front-cut in
         `append_output` can leave the trailing bytes of a split CSI code visible). If a Claude direct-agent driver has
         landed on `main@origin` by execution time, apply the same helper to its non-approval command output as well
         (and name that agent's command output in `R-TVR0D`'s detail beside the Codex command's).
   - **Security boundary:** Permission requests (`Supplied::of`), drawers populated from permission requests (including
     when a later message redraws such a drawer without new content), `pending` tool calls, non-`execute` ACP tool text,
     proposed diffs/patches, user prompts, command lines (`self.command`), titles, agent forms, every other CSI
     sequence, OSC/DCS/APC/malformed `ESC`, other controls, and all Unicode invisible/direction-changing characters stay
     strictly raw so the desktop app's `HostText` escaper (`R-07RYQ`, `R-TVR0D`, `R-2G0T3`, `R-N40W8`) continues to
     spell them out verbatim.

### Acceptance criteria

- All four findings above are implemented per **Decisions already made**, with focused unit, launch, and service-level
  tests covering normal, boundary, transcript-ring eviction, Restart/Delete/adoption, direct-agent env, and
  security-preservation cases.
- Every spec edit listed in `## Spec compliance` (`### Must change`) lands in the same PR whose code changes the
  behavior, together with dated entries in `spec-lore/HISTORY.md`,
  `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`, `spec-lore/crates/farhelm-proto/HISTORY.md`,
  `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`,
  `spec-lore/crates/farhelm-supervisor/src/checkouts/HISTORY.md`, and
  `spec-lore/crates/farhelm-supervisor/src/service/core/host_launch/HISTORY.md`.
- Each finding file under `efforts/user-experience-tweaks/` and its entry in `efforts/user-experience-tweaks/INDEX.md`
  are removed in the PR that resolves it:
  - `efforts/user-experience-tweaks/agent-error-details-dropped.md` (PR 1)
  - `efforts/user-experience-tweaks/crashed-chat-agent-hides-error-output.md` (PR 2)
  - `efforts/user-experience-tweaks/startup-output-stops-at-forty-lines.md` (PR 2)
  - `efforts/user-experience-tweaks/colour-codes-litter-output.md` (PR 3)
- The plan's `TODO.md` entry is removed in the last code PR of the stack (PR 3).
- Do **not** edit `efforts/user-experience-tweaks.md` (leave `Status:`, direction, existing decisions,
  `## Review of chat-backend-diagnostics`, and any new TODOs to plan review; reassess the effort in the delivery report
  per `plans/.agents/planning.md`).
- Do **not** edit user-facing docs pages under `website/src/content/docs/` or `scripts/docs-shots/`; add a brief factual
  note in `website/docs-notes.d/` in PR 3 noting that direct-agent stderr (startup notices, crash notices, and error
  excerpts) and non-approval command output have ANSI color/cursor/erase CSI sequences and `\r` progress overwrites
  normalized on the host before escaping (while approval surfaces and other control sequences stay raw).

## Decisions already made

- **Startup output past 40 lines (`startup-output-past-40-lines` = `use-transcript-ring`, settled with the maintainer;
  do not reverse):** Remove the separate 40-line `STARTUP_STDERR_NOTICES` cap, `Core::show_capped_startup_output`, and
  transcript trim-pinning (`Transcript.pins`, `Transcript::pin_startup_notices`, `Transcript::unpin`,
  `Core::pin_if_starting`). Let startup stderr notices flow straight into the existing 2 MiB / 8,192-event transcript
  ring (oldest-first trim setting `omitted = true` when full), plus pass `--quiet` to the direct-agent cache and spare
  fetches and, following from it, to the spare fast-forward merge so Git branch/tag ref lists and diffstats do not spam
  startup output. Keep the frozen checkpoint field `stderr_notices: u32` in `RuntimeV1Out` / `RuntimeV1In` (writing `0`)
  for format 1–14 compatibility (`R-AE47K`, `R-FTVTY`), and keep snapshot-side `Transcript::pinned_notices()`
  (`R-6A50T`, `R-ZE9PQ`) intact for notices still in the transcript. Confirmed spec updates: `R-8SQ2T`, `R-PS4ZX`,
  `R-20EX4`, `R-6A50T` (with aligned updates to `R-A6JEC`, `R-ZE9PQ`, `R-9AFFA`, `R-P0G71`, `R-YWKBP`, `R-E3XBD`, and
  `R-N5ZT0`).
- **ANSI color/cursor codes, `\r` overwrites, and `TERM`/`COLORTERM` (`ansi-cr-strip-security-rule` =
  `strip-and-no-colorterm`, settled with the maintainer; do not reverse):** Stop setting (and remove inherited) `TERM`
  and `COLORTERM` on direct-agent launches (both in the agent host's child environment from
  `service/core/host_launch.rs` / `service/core/direct_agents.rs` and in `launch_child_command` in `launch.rs` when
  `spec.protocol_stdio` is true, leaving `TERM_PROGRAM=farhelm`, `TERM_PROGRAM_VERSION`, and all terminal/tab launches
  untouched), AND strip well-formed CSI sequences that set color or text style (final byte `m`), move, save, restore,
  show or hide the cursor (final bytes `A` to `H`, `f`, `d`, `` ` ``, `a`, `e`, `s`, `u`, and `?25h` / `?25l`), or erase
  from the cursor (`J`, `K`), each only with the parameters that form defines, plus normalize `\r\n` -> `\n` and
  collapse bare `\r` progress overwrites in startup/crash stderr notices and excerpts (`runtime.rs`) and non-approval
  command output (`acp.rs` `execute` running/finished `ToolBody::Text` parts; `codex/projection/tools.rs`
  `command_body`). Keep permission prompts (`Supplied::of`), drawers populated from permission requests (also when a
  later message redraws such a drawer without new content), `pending` tool calls, non-`execute` ACP tools,
  diffs/patches, command lines, titles, forms, prompts, every other CSI sequence, other escape/control sequences
  (OSC/DCS/APC/malformed `ESC`), and all invisible/bidi Unicode characters strictly raw. Confirmed spec updates:
  `R-07RYQ`, `R-TVR0D`, `R-8SQ2T`, `R-C1KZ2` (with aligned update to `R-N26NZ`).
- **Triage scope:** Keep these four direct-agent diagnostic findings together as one focused supervisor-side plan; leave
  out-of-scope polish (such as elapsed-time UI changes or sign-in error taxonomy) to separate items.
- **Execution mode:** Explicit no-workhorse mode (stops `scode-galaxy-brain` if active).
- **Per-PR review gate:** Option 1 — a single fresh-context reviewer with the general charter on `opus` at `high`
  effort.
- **Release note:** `No release note needed.`
- **Queue ordering:** Depends on `idle-chat-stop-reject-message.md` so PR 2 directly reuses `SharedState.stopping` and
  `StopInputGuard` without duplicating Stop tracking in `direct_agent/runtime.rs`.
- **Product Council principles:** Keep changes minimal, preserve security boundaries verbatim on approval surfaces, and
  avoid speculative abstractions or protocol/checkpoint bumps that the work does not require.

## Implementation outline and requirement sources

### Requirement sources

- **User request and triage findings:** `efforts/user-experience-tweaks.md`, the four finding files listed under
  Acceptance criteria, and the settled maintainer decisions in **Decisions already made**.
- **Binding repository constraints:**
  - `INTERNALS.md` — `R-48XTJ` (no per-harness branches in shared code), `R-K9N6P` (documented protocol interfaces only;
    rely on JSON-RPC `code`, `message`, `data` without guessing undocumented member names), `R-F64VS` and `R-SMCM7` and
    `R-4DGJ9` (maintainer-confirmed decisions honored, reconciled, and recorded in spec history), `R-R73TB` (never map
    an ACP error code to a Farhelm error kind), `R-YNDD0` (`tracing` logging), `R-RJVZX` (safe log hygiene).
  - `CONTRACT/global.md` — `R-0GZCQ` (concrete, actionable errors), `R-BN9KY` (untrusted agent output; never discard
    ordinary operational error evidence; log only the numeric code).
  - `CONTRACT/security.md` — `R-07RYQ` (host-supplied text escaped so invisible/bidi characters are visible;
    direct-agent stderr and command output color/cursor/erase CSI and `\r` normalization confirmed with maintainer;
    approval surfaces and other control sequences stay strictly raw).
  - `CONTRACT/direct-agents.md` — `R-TVR0D` (escaping of agent text in controls and transcript, with confirmed host-side
    color/cursor/erase CSI and `\r` normalization on stderr and non-approval command output), `R-0HQSX` (transcript
    after exit, including a ready crash with no prior Error showing its last error output), `R-N40W8` (permission ask
    bar shows exact untruncated uncleaned action), `R-0STE1`, `R-VVYHG`.
  - `CONTRACT/checkouts.md` — `R-20EX4` (direct-agent checkout preparation runs non-interactively with quiet cache
    fetch, output shown as notices in the bounded transcript while starting and on failure, and hidden once ready),
    `R-P0G71` (spare take runs non-interactively with quiet fetch and fast-forward for direct agents while keeping the
    update notice and terminal output intact), `R-HQ05T`, `R-VVXAA`, `R-EFW47`.
  - `CONTRACT/session-creation.md` — `R-158VX` (ready exit still reads as Ended with exit code, not Error).
  - `CONTRACT/terminal-core.md` — `R-D454N` (terminal and tab host programs still always get `TERM=xterm-256color`,
    `COLORTERM=truecolor`, `TERM_PROGRAM=farhelm`, and `TERM_PROGRAM_VERSION`).
  - `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` — `R-8SQ2T` (stderr handling: clearing `stderr_tail` on
    `Ready`, crash stderr notice before `Exited` on unrequested abnormal ready exit with no prior Error, startup stderr
    flowing straight into the transcript ring without a 40-line cap, and color/cursor/erase CSI + `\r` normalization),
    `R-N0Z5E` (ready crash stays `Exited`), `R-ZE9PQ` (`Exited` stays last event; snapshot prefix reserves startup
    notices still in the transcript), `R-AE47K` (checkpoint format compatibility 1–14; frozen golden blobs; keep frozen
    `stderr_notices: u32` field), `R-2G0T3` (permission requests and kept actions stay exact and raw), `R-A6JEC` (failed
    open/resume/setting names what failed; load replay keeps startup notices while the transcript has room), `R-GB1W8`
    (Codex diagnostics never quote raw messages, error data, or settings), `R-FW5K0` (never log form contents/answers or
    free-text error data), `R-PS4ZX` (bounded 2 MiB / 8,192-event transcript ring always trims oldest-first with
    `omitted = true`, no trim pinning).
  - `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` — `R-FTVTY` (frozen runtime/driver checkpoint fields),
    `R-KMFRF` (adoption), `R-05KGH` (viewer consistency), `R-BYFGV` (Stop sweeps pinned child tree and sets
    `SharedState.stopping` via `StopInputGuard`), `R-BQ832` (failed Restart reopens previous run via `KnownRun`).
  - `crates/farhelm-supervisor/src/checkouts/INTERNALS.md` — `R-YWKBP` (bare cache fetch command; `--quiet` for direct
    agents only), `R-W6W7S` (background spare build fetch unchanged), `R-N5ZT0` (spare fast-forward merge; `--quiet` for
    direct agents only).
  - `crates/farhelm-supervisor/src/checkouts/CONTRACT.md` — `R-E3XBD` (spare take fetch command; `--quiet` for direct
    agents only), `R-NNCYK`, `R-RY0K3`.
  - `crates/farhelm-supervisor/src/launch/INTERNALS.md` — `R-N26NZ` (GitHub token injection after `host_child_env`, or
    `agent_host_child_env` for an agent host).
  - `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` — `R-JGQCF` (Stop guards and `SharedState.stopping`),
    `R-GPRZM` (failed Delete reopens closed direct runtime).
  - `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md` — `R-C1KZ2` (terminal and tab hosts get all
    four terminal variables; directly integrated agent hosts keep `TERM_PROGRAM=farhelm` and `TERM_PROGRAM_VERSION` and
    omit/remove `TERM` and `COLORTERM`).
  - `CONTRACT/harness-codex.md` — `R-04E0J` (Codex gateway check unchanged).
  - `crates/farhelm-proto/` — `R-MG4R6`, `R-6A50T`, `R-BGGMT`, `R-77XBE`, `R-5B6V2`, `R-7KWMV`, `R-1RGP7`, `R-BHMV9`,
    `R-GHG95`.
  - `crates/farhelm-helm/src/sessions/CONTRACT.md` — `R-G31KT`.
  - `crates/gui/farhelm-gui/` — `R-67S0N`, `R-7KPFS`, `R-BHA03`, `R-F20D9`, `R-9AFFA`.
  - `crates/terminal-host/` — `R-66XZH`, `R-57NB0`.
- **Implementation choices (aligned with settled maintainer decisions):**
  - Keep all four runtime behavior fixes inside `crates/farhelm-supervisor` with zero wire protocol bump
    (`PROTOCOL_VERSION`) and zero checkpoint format bump (`FORMAT_V14` unchanged; keep `stderr_notices: u32` as a frozen
    checkpoint field writing `0`). PR 2 also updates two stale doc comments in
    `crates/gui/farhelm-gui/src/direct_agent/transcript.rs` alongside its `R-9AFFA` alignment, with no GUI behavior
    change.
  - Build the formatted ACP error string once at the parse site (`acp.rs`) and log only `error.code` via
    `tracing::debug!`, avoiding an unused `RpcError` struct and ten call-site edits.
  - Reuse `SharedState.stopping` from `idle-chat-stop-reject-message.md` for Stop, and carry `user_ended: bool` on
    `SharedState` and `KnownRun` for Delete (`teardown.rs`), Restart (`service/core/direct_agents.rs`, calling
    `mark_user_ended()` on the closed previous handle just before `sweep_before_direct_restart` so every later
    `known_run()` carries it across `reopen_previous_runtime`, `restore_after_failed_direct_restart`, and
    `publish_ambiguous_direct_restart` on the previous host), and adoption seeding from post-reload `LastOutcome`
    (`StopRequested`, or `Exited` with an `annotation`, which only a user's stop sets) — zero extra parameters on
    `DirectAgentHandle::start`.
  - Call `Core::excerpt` directly (guarded by `!self.stderr_tail.is_empty()`), clear `stderr_tail` on reaching `Ready`,
    and do not add special unterminated `stderr.partial` handling in `on_exited`.
  - Remove `STARTUP_STDERR_NOTICES`, `Core::show_capped_startup_output`, `Core::pin_if_starting`, and `Transcript.pins`
    (`pin_startup_notices`, `unpin`) so startup stderr flows straight into the 2 MiB / 8,192-event transcript ring
    (oldest-first trim with `omitted = true`); keep snapshot-side `Transcript::pinned_notices()` (`R-6A50T`, `R-ZE9PQ`)
    so snapshots of starting/failed sessions still reserve a bounded prefix of notices remaining in the transcript.
  - Omit and remove `TERM` and `COLORTERM` on direct-agent launches via `agent_host_child_env` (in `host_launch.rs`,
    called from `service/core/direct_agents.rs`) and by gating `launch_child_command`'s `COLORTERM=truecolor` on
    `!spec.protocol_stdio` in `launch.rs`, keeping `TERM_PROGRAM=farhelm`, `TERM_PROGRAM_VERSION`, and all terminal/tab
    host environments intact.
  - Keep Codex `Item.output` raw and normalize at display time inside `command_body`; track ACP `execute` kind and
    whether the kept body came from a cleaned message in memory with `#[serde(skip)]` flags on `CallRef` (safe default
    `false` across checkpoints).
  - Put the narrow color/cursor/erase CSI + CR normalizer in one small helper module
    (`crates/farhelm-supervisor/src/direct_agent/ansi.rs`, declared in `crates/farhelm-supervisor/src/direct_agent.rs`)
    shared by `runtime.rs`, `acp.rs`, and `codex/projection/tools.rs`.

### Planned PR stack (3 focused PRs)

1. **`01-acp-error-details`**:
   - At the JSON-RPC error parse site in `crates/farhelm-supervisor/src/direct_agent/acp.rs`, log numeric `error.code`
     with `tracing::debug!` (never logging `error.message` or `error.data`) and append readable `error.data` (a
     non-empty string shown as-is, or an object's non-empty top-level string members formatted as `name: value` in order
     received, giving no member name a special meaning, skipping values already contained in `error.message`, and
     ignoring other JSON shapes) so every `on_response` failure/warning path receives the enriched text within its
     existing clamping bounds.
   - Add driver unit tests in `crates/farhelm-supervisor/src/direct_agent/acp/tests.rs` covering `data` as a string, as
     an object with unfamiliar member names, duplicate-phrase suppression, non-string/nested/numeric `data` ignored, and
     bounds clamping.
   - Remove `efforts/user-experience-tweaks/agent-error-details-dropped.md` and its `INDEX.md` entry; add a
     `releasing/changelog.d/` fragment.
2. **`02-direct-stderr-crash-and-startup`**:
   - In `crates/farhelm-supervisor/src/direct_agent/transcript.rs`:
     - Remove `Transcript.pins`, `Transcript::pin_startup_notices`, `Transcript::unpin`, and all pin-index maintenance
       in `push_observing_trim`, `forget_previous_body`, and `trim`, so `Transcript::trim` always drops the oldest event
       from the front (`self.events.pop_front()`) past `TRANSCRIPT_EVENTS` (8,192) or `TRANSCRIPT_BYTES` (2 MiB, keeping
       at least 1 event) and sets `self.omitted = true`.
     - Keep `Transcript::pinned_notices()`, `PINNED_NOTICE_BYTES`, `PINNED_NOTICE_EVENTS`, and `snapshot(...)`'s prefix
       reservation intact for current-run startup notices still in the transcript (`R-6A50T`, `R-ZE9PQ`), and update the
       doc comments referencing `STARTUP_STDERR_NOTICES` and `pin_startup_notices`.
     - Update `transcript.rs` unit tests: remove `pinned_startup_notices_outlive_the_trim_until_unpinned`, clean up
       `pins` assertions in `interleaved_output_tails_do_not_evict_their_own_calls` and
       `a_replacement_rewrites_only_its_item`, and add a test proving startup `CheckoutPrep` notices trim oldest-first
       past `TRANSCRIPT_EVENTS` / `TRANSCRIPT_BYTES` with `omitted = true`.
   - In `crates/farhelm-supervisor/src/direct_agent/runtime.rs`:
     - Remove `STARTUP_STDERR_NOTICES`, `Core::show_capped_startup_output`, `Core::pin_if_starting`, and their calls in
       `Core::fresh`, `Core::restore`, `Rehydrate::Begin`, and `Core::note_phase`.
     - In `Core::on_stderr_line`, while `starting` is true, emit `NoticeKind::CheckoutPrep` unconditionally (clamped to
       `MAX_STDERR_LINE`) straight into the transcript ring. Keep `RuntimeV1Out.stderr_notices` /
       `RuntimeV1In.stderr_notices` in `checkpoint.rs` untouched as a frozen format 1–14 field (writing `0` from
       `Core::checkpoint_body`).
     - Clear `self.stderr_tail` in `Core::note_phase` when the phase becomes `Ready` (not on `Ready` -> `SessionLost`,
       so a closed-stdout Error still quotes post-ready stderr).
     - Pass `state.stopping || state.user_ended` into `Core::on_exited`. Add `pub(crate) user_ended: bool` to `KnownRun`
       and `user_ended: bool` to `SharedState` (copied in `known_run()` and applied in `DirectAgentHandle::start`), plus
       `DirectAgentHandle::mark_user_ended(&self)`.
     - In `Core::on_exited`, capture `was_ready` and `self.error.is_none()` before `end_driver`; when
       `was_ready && had_no_error && (exit.signal.is_some() || exit.code.is_some_and(|c| c != 0)) && !user_ended && !self.stderr_tail.is_empty()`,
       emit `NoticeKind::Error` with `self.excerpt("Last output before the agent ended")` immediately before
       `DirectAgentOutput::Exited`.
   - In `crates/farhelm-supervisor/src/service/teardown.rs`, call `direct.mark_user_ended()` just before
     `finish_teardown_steps` sweeps (`reap_process_tree`), so a failed Delete reopening via
     `reopen_closed_direct_runtime` carries `user_ended = true` in `KnownRun`.
   - In `crates/farhelm-supervisor/src/service/core/direct_agents.rs`, call `mark_user_ended()` on the closed previous
     handle just before `sweep_before_direct_restart`, so every later `known_run()` carries it. That covers
     `reopen_previous_runtime`, `restore_after_failed_direct_restart`, and `publish_ambiguous_direct_restart` when it
     reads the previous host. Refusals before the sweep stay unflagged, and a `KnownRun` for a replacement host stays
     unflagged. Also seed `KnownRun.user_ended` on adoption from the post-reload row's `LastOutcome` (`StopRequested`,
     or `Exited` with an `annotation`, which only a user's stop sets).
   - In `crates/farhelm-supervisor/src/launch.rs` (and caller `crates/farhelm-supervisor/src/spare_build.rs`), thread
     `quiet: bool` through `clone_from_repo_cache` and `init_and_fetch` (`true` for `spec.protocol_stdio`, `false` for
     terminal launches and for background spare builds in `spare_build.rs`) so the bare cache fetch passes `--quiet`
     only for direct agents.
   - In `crates/farhelm-supervisor/src/spare_take.rs`, pass `--quiet` to the spare
     `git fetch --force --prune --prune-tags` and `git merge --ff-only --no-verify-signatures` when
     `spec.protocol_stdio` is true, keeping `"Farhelm: updating a checkout prepared earlier from GitHub."` and terminal
     output unchanged.
   - In `crates/gui/farhelm-gui/src/direct_agent/transcript.rs` (comment-only; no GUI behavior change):
     - Update the module doc comment under `"The phase, runs and startup output"` so it no longer claims a
       `session/load` replay cannot push startup notices out of the supervisor's transcript, reflecting that snapshots
       keep a bounded prefix of startup notices still in the supervisor's 2 MiB / 8,192-event ring (`R-PS4ZX`,
       `R-ZE9PQ`) while an attached viewer's own trim keeps up to `KEPT_STARTUP_ITEMS` / `KEPT_STARTUP_BYTES` of the
       notices it saw.
     - Update the `KEPT_STARTUP_ITEMS` doc comment to:
       `"the supervisor's own bound on the notices a snapshot puts ahead of a longer transcript (PINNED_NOTICE_EVENTS, R-ZE9PQ). A viewer attached through a long session/load replay can keep notices the supervisor's transcript has since dropped (R-PS4ZX)."`
   - Apply PR 2's spec edits from `## Spec compliance` (`### Must change`):
     - `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-8SQ2T` without PR 3's normalization clause,
       `R-PS4ZX`, `R-A6JEC`, `R-ZE9PQ`) and `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`.
     - `crates/farhelm-proto/src/direct_agent/CONTRACT.md` (`R-6A50T`) and `spec-lore/crates/farhelm-proto/HISTORY.md`.
     - `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (`R-9AFFA`) and
       `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`.
     - `CONTRACT/direct-agents.md` (`R-0HQSX`), `CONTRACT/checkouts.md` (`R-20EX4` and `R-P0G71`), and
       `spec-lore/HISTORY.md`.
     - `crates/farhelm-supervisor/src/checkouts/INTERNALS.md` (`R-YWKBP` and `R-N5ZT0`),
       `crates/farhelm-supervisor/src/checkouts/CONTRACT.md` (`R-E3XBD`), and
       `spec-lore/crates/farhelm-supervisor/src/checkouts/HISTORY.md`.
   - Add/update runtime, transcript, launch, and service-level tests: ready crash with post-ready stderr; ready run
     whose stdout closes without an exit still quotes post-ready stderr; clean exit 0; silent ready crash does not quote
     cleared startup lines; already-failed ready run (closed stdout then nonzero exit) gets only one error notice; Stop;
     failed Stop followed by real crash; failed Restart reopening previous run; failed Restart whose undo cannot be
     saved (`publish_ambiguous_direct_restart` on previous host) showing no crash notice; failed Delete reopening
     runtime; Stop found after supervisor restart; > 40 startup stderr lines all shown live in transcript (replacing
     `a_failed_start_past_the_notice_cap_shows_its_last_lines`); startup output exceeding `TRANSCRIPT_EVENTS` /
     `TRANSCRIPT_BYTES` trimming oldest-first with `earlier_omitted = true`; updating
     `a_stderr_line_past_the_line_bound_is_kept_as_its_marked_beginning` to drop the `stderr_notices` count assertion;
     adjusting `a_long_replay_keeps_the_runs_startup_notices_in_a_failed_snapshot` to ~1.4 MiB (inside the 2 MiB ring,
     past the 1 MiB snapshot) plus testing > 2 MiB replay oldest-first trim asserting the failed snapshot has no startup
     notice and sets `earlier_omitted = true`; `protocol_stdio` quiet cache fetch (and missing-repo fetch error still
     visible); background spare build fetch argv unchanged; `protocol_stdio` quiet spare fetch and fast-forward merge.
   - Remove `efforts/user-experience-tweaks/crashed-chat-agent-hides-error-output.md`,
     `efforts/user-experience-tweaks/startup-output-stops-at-forty-lines.md`, and their `INDEX.md` entries; add a
     `releasing/changelog.d/` fragment.
3. **`03-direct-ansi-cr-cleanup`**:
   - **Drop `TERM`/`COLORTERM` on direct-agent launches:**
     - In `crates/farhelm-supervisor/src/service/core/host_launch.rs`, add `agent_host_child_env` (sharing
       `child_env_on` with a `terminal: bool` parameter) that omits and removes `TERM` and `COLORTERM` from supervisor
       and launch environments while keeping `TERM_PROGRAM=farhelm`, `TERM_PROGRAM_VERSION`, `SHELL`, `PWD`, `PATH`, Mac
       `LANG`, and `NOT_INHERITED` scrubbing. Keep `host_child_env` unchanged for terminal hosts, tab hosts,
       `probe_shell`, and `agent_screen`.
     - In `crates/farhelm-supervisor/src/service/core/direct_agents.rs` (`spawn_direct_agent`), switch from
       `host_child_env` to `agent_host_child_env`.
     - In `crates/farhelm-supervisor/src/launch.rs` (`launch_child_command` / `preparation_child_command`), only set
       `COLORTERM=truecolor` when `!spec.protocol_stdio` so direct-agent clones, hooks, and agents do not receive
       `COLORTERM=truecolor`.
   - **Normalize ANSI color/cursor CSI sequences and bare `\r` progress overwrites in non-approval output:**
     - Add `crates/farhelm-supervisor/src/direct_agent/ansi.rs` (declared in
       `crates/farhelm-supervisor/src/direct_agent.rs`) handling well-formed CSI sequences that set color or text style
       (final byte `m`), move, save, restore, show or hide the cursor (final bytes `A` to `H`, `f`, `d`, `` ` ``, `a`,
       `e`, `s`, `u`, and `?25h` / `?25l`), or erase from the cursor (`J`, `K`), each only with the parameters that form
       defines, normalizing `\r\n` -> `\n`, and collapsing bare `\r` overwrites (keeping the final segment or last
       non-empty segment before trailing `\r`), while preserving every other CSI sequence, OSC, DCS, APC, malformed
       `ESC`, non-CSI C0/C1 controls, and all Unicode invisible/bidi characters intact.
     - Apply in `crates/farhelm-supervisor/src/direct_agent/runtime.rs`: at the top of `on_stderr_line` before the blank
       check (so escape-only lines count as blank), and at the top of `on_cut_stderr_line` before its blank check and
       before cutting/appending `… [cut]`.
     - Apply in `crates/farhelm-supervisor/src/direct_agent/acp.rs`: track `#[serde(skip)] is_execute: bool` on
       `CallRef` (default `false` across checkpoints), and clean only `ToolBody::Text` parts of `execute` calls from
       non-permission-request `tool_call` / `tool_call_update` messages with status `in_progress`, `completed`, or
       `failed`. When a repeated `tool_call` omits `content`, clean the redrawn copy only if the kept body came from a
       message whose text this driver cleaned. Track that in memory on `CallRef` (`#[serde(skip)]`, default `false`),
       set it when such a message supplies content, and clear it when a permission request or any other message supplies
       content. Otherwise redraw the kept body raw. Leave `on_request` drawers, `pending` calls, non-`execute` tools,
       `ToolBody::Diff` parts, and `Supplied::of` / `CallRef.action` strictly raw (cite `R-07RYQ` and `R-2G0T3` in
       comments).
     - Apply in `crates/farhelm-supervisor/src/direct_agent/codex/projection/tools.rs`: keep `Item.output` raw and
       normalize only the displayed output inside `command_body` (both `aggregatedOutput` and streamed output before
       `[earlier output omitted]`, never `self.command`, `tail()`, or diffs/patches; document the front-cut split-CSI
       trade-off in the helper's docs). If a Claude direct-agent driver has landed on `main@origin`, apply the helper to
       its non-approval command output as well; if the helper is applied to a Claude direct-agent driver, also name that
       agent's command output in `R-TVR0D`'s detail, beside the Codex command's.
   - Apply PR 3's spec edits from `## Spec compliance` (`### Must change`):
     - `CONTRACT/security.md` (`R-07RYQ`), `CONTRACT/direct-agents.md` (`R-TVR0D`),
       `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-8SQ2T` normalization clause),
       `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md` (`R-C1KZ2`), and
       `crates/farhelm-supervisor/src/launch/INTERNALS.md` (`R-N26NZ`, no history entry needed), plus dated entries in
       `spec-lore/HISTORY.md`, `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`, and
       `spec-lore/crates/farhelm-supervisor/src/service/core/host_launch/HISTORY.md`, and a short pointer note in
       `website/docs-notes.d/`.
   - Add unit tests covering: `agent_host_child_env` omitting and stripping inherited/launch-env `TERM` and `COLORTERM`
     while keeping `TERM_PROGRAM=farhelm`, `TERM_PROGRAM_VERSION`, `SHELL`, `PWD`, `PATH`, and Mac `LANG` (and
     `host_child_env` keeping all four for terminals/tabs); `launch_child_command` / `agent_command` omitting
     `COLORTERM` when `protocol_stdio` is true and keeping it when false; CSI color/cursor/erase stripping, `\r`
     progress collapsing, `\r\n` normalization, escape-only stderr lines counted as blank, cut `\r` stderr line
     preserving text before `… [cut]`, Codex deltas `10%\r` then `20%` and split CSI across deltas (including across
     checkpoint/restore), non-color/non-cursor CSI (`ESC[?1049h`, `ESC[6n`), OSC/malformed-ESC/bidi preservation, ACP
     permission request with ESC and `\r` remaining verbatim in both the ask bar and the drawer, a request-filled
     `execute` drawer staying verbatim after an `in_progress` repeat without `content`, an `execute` update with
     `content` and no `status` staying raw, an adopted `execute` call after checkpoint restore staying raw until `kind`
     is repeated, `pending` and non-`execute` ACP calls staying raw, and repeated `execute` `tool_call` without
     `content` (from an already-cleaned body) keeping the drawer clean while keeping the kept action raw for a later
     permission request.
   - Remove `efforts/user-experience-tweaks/colour-codes-litter-output.md`, its `INDEX.md` entry, and this plan's
     `TODO.md` entry; add a `releasing/changelog.d/` fragment.

### Validation

Choose and report checks per `.agents/test-evidence.md` and `.agents/validation.md` (`## Finishing work` and applicable
Rust/spec/changelog check entries). Run narrow `farhelm-supervisor` unit tests covering `direct_agent`, `launch`,
`spare_take`, `service::core::host_launch`, `service::core::tests::direct_agents`, and `service::teardown` through
`python3 scripts/record-test-run.py` (on the configured boat or test worker when settings provide one),
`python3 -B scripts/spec-for check`, `python3 -B scripts/todo-picker.py check`,
`python3 releasing/check-changelog.py format`, `python -B scripts/check-test-sleeps.py` (with the isolated interpreter
prepared in `docs/test-sleep-check.md`), `cargo fmt --all -- --check`,
`cargo clippy -p farhelm-supervisor --all-targets -- -D warnings`, and `dprint check` on touched Markdown/JSON files.

## Scope reassessment

Before implementing any substantial departure from the outline above (for example, introducing a wire protocol bump, a
checkpoint format bump, a new parser outside the narrow CSI/CR helper, or altering terminal/tab `TERM`/`COLORTERM`
behavior), run a fresh-context review at your own model and effort with this exact charter:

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

## Resume protocol

Right after the checkout check, resolve the plan's record directory with
`cargo xtask records path plan/chat-backend-diagnostics` (never put the working log beside the checkout) and invoke the
`agent-resumeable` skill on `log.md` in that directory. If `log.md` already exists, read it in full and cross-check it
against GitHub (`plan/chat-backend-diagnostics/*` PRs) and VCS state per `plans/.agents/executing.md`, step 7, rather
than starting over. If it does not exist, this is a fresh start.

## Execution mode

Explicit **no-workhorse mode**. Do not send any unit of your own decomposition to a weaker model or lower effort than
your own, and do **not** invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point (if
`scode-galaxy-brain` is already active when this run starts, stop it). Same-model, same-effort sub-agents are allowed
when they help finish sooner without costing quality; concurrent writers may use separate jj workspaces if needed while
you remain the sole owner of the `jjstack` stack and PRs.

This delegation restriction does **not** apply to the sub-agents required by `plans/AGENTS.md`, "Sub-agents this file
requires" (resume check, cold reads of Blocked questions and reports, whole-stack spec-compliance review, and holistic
user-facing text review) or to the per-PR review gate below.

## PR discipline

- Build a linear stack of draft PRs using the `jjstack` skill with bookmarks
  `plan/chat-backend-diagnostics/<nn>-<short-name>` (`01-acp-error-details`, `02-direct-stderr-crash-and-startup`,
  `03-direct-ansi-cr-cleanup`).
- Base the stack on `main@origin` (or on this plan's own open PRs when resuming, per `plans/.agents/executing.md`, step
  6). Never rebase onto `main@origin` mid-stack or before delivery.
- Keep all PRs as drafts; never mark ready and never merge. Restructure an earlier PR in the stack rather than stacking
  a corrective commit on top.
- Never edit `plans/`.
- Follow `AGENTS.md`, "Conventional Commits" and "Changelog fragments", for every PR.

## Review gate

Before finishing each PR in the stack, run a single fresh-context code review on **`opus` at `high` effort** (launched
natively if available, otherwise via `$scode-harness-shellout`). Supply the checkout root, the PR's commit range or
bookmark, the acceptance criteria from this file, the full text of `.agents/test-authoring.md` verbatim (whenever the PR
changes tests), a private findings file path in your scratch directory, and this full charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Resolve every real finding in the PR before moving on. Do **not** run a per-PR spec-compliance review at step 8: the
whole-stack spec-compliance review runs once at step 11 (`plans/.agents/executing.md`, "Executing one plan", step 11).
Because this stack changes user-visible error and startup notice wording, also run the single holistic user-facing text
review (`gemini-4-neon` at `high` effort via Antigravity per `.agents/user-facing-text-review.md`) once at step 11
before writing the delivery report.

## Resource watchdog

Right after the resume protocol and before the first delegation or workload launch, start the `scode-build-goal`
resource watchdog to monitor memory and disk for the rest of the run:

- **Script and status file:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath`
  at run time. Place the status file at `farhelm-plan-chat-backend-diagnostics-watchdog.json` in the parent directory of
  the executing checkout (derived per `scode-build-goal`, "Placing the files", never inside the
  `plan/chat-backend-diagnostics` record directory).
- **Watched paths (`--path` to `sample`):** the root of the executing checkout, the user's home directory, `/tmp`, the
  directory holding the status file, the executing session's own scratch directory, and any worktree or build directory
  later created on another filesystem (restart the sampler with it added; a missing path is measured at its nearest
  existing parent).
- **Interval and defaults:** 60 seconds; default alert levels (a filesystem under 5 GiB free — or under a quarter of its
  size for one smaller than 20 GiB — or under 10% free while also under 20 GiB; memory, including any cgroup limit,
  under 10% available while also under 4 GiB).
- **Claude Code:** Run `watchdog observe --status <file>` under the Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the 30-minute maximum timeout. Keep
  the two in step: whenever either is re-armed or restarted, stop the other and arm both again, observer first, then run
  `check`. An expiry notice is routine; a monitor exit is a monitoring failure.
- **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first, then `watchdog sample` with the same
  arguments, as two separate runs through `skillette-codex-wake-on-exit`, then run `check`. On an observer callback
  (exit 10), acknowledge and arm a fresh observer; after `STALE`, also stop the hung sampler via `wake-on-exit stop`,
  act on any alert in its `stdout.log`, arm a new sampler, and run `check`. A non-interactive `codex exec` session uses
  the fallback below.
- **Verification:** Before starting the real monitors in each session, prove the mechanism on fresh throwaway status
  files in your scratch directory with `--interval 5`: `--synthetic-alert` delivers `ALERT`, killing the sampler's `pid`
  from its status file reports an exit, and `--stall-after 2` with an observer armed first delivers `STALE` within two
  intervals of the missed sample. Stop the throwaway runs afterwards.
- **Acting on it:** An `ALERT` or `WORSE` line, or `check` reporting a shortage, stops new launches until space or
  memory is freed and `check` passes again (log a blocker if nothing you own can free enough). A `STALE`, `ERROR`,
  monitor exit, or failed `check` pauses new launches until monitoring is restored and `check` passes. Run
  `watchdog check --status <file>` before every new workload launch and at natural boundaries.
- **Fallback and lifecycle:** If the harness lacks both mechanisms or verification fails, note that in the log, run the
  sampler as a plain background process, and rely on `check` before launches and at boundaries (never poll on a timer).
  Without `deno`, launches pause until it is installed. Record handles, status/watched paths, and mechanism in the log
  and handoff notes; reconcile or stop any earlier session's fresh sampler before starting yours, and stop owned
  monitors when closing the plan.

## Decision logging and unattended fallback

Log consequential design choices in the plan's working log as `DECISION` with the alternatives considered.

Follow `plans/AGENTS.md`, "Unattended means no questions", and `plans/.agents/executing.md`, step 10 (Blocking): never
ask the maintainer anything in conversation (no question tool, no optional next steps, no confirmation prompts). Settle
routine implementation forks within the agreed scope and log them as `DECISION`. If you hit a genuine product fork or an
unlisted spec change that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer", push
what is consistent and block via `queue block` (step 10). Record notable observations and possible follow-ups in the
delivery report.

## Dependencies

- `idle-chat-stop-reject-message.md` — adds `SharedState.stopping` and `StopInputGuard` on `DirectAgentHandle` so Stop
  atomically tracks user-initiated stops (clearing on refusal/failure before reap and committing on reap); PR 2 reuses
  `state.stopping` directly to suppress crash stderr notices on user Stop.

## Done criterion

Every PR in the stack exists as a draft PR on GitHub and has passed its `opus` `high` review gate, every finding file
resolved by this plan and its `efforts/user-experience-tweaks/INDEX.md` entry are removed, this plan's `TODO.md` entry
is removed in the last code PR, all spec edits in `## Spec compliance` are in place and verified, and all **Decisions
already made** entries are satisfied. (Delivering the report and running step 11 reviews are the executor's closing
steps, not part of this criterion.)

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Must honor

- `INTERNALS.md`:
  - `R-K9N6P`: Rely only on ACP's and JSON-RPC's documented `code`, `message`, and `data`; give no undocumented member
    of `data` a special meaning.
  - `R-F64VS`, `R-SMCM7`, `R-4DGJ9`: Record maintainer-confirmed decisions and what they supersede in spec history
    (`R-07RYQ`, `R-TVR0D`, `R-C1KZ2`, `R-8SQ2T`, `R-PS4ZX`, `R-20EX4`, `R-6A50T`).
  - `R-48XTJ`: No per-harness `kind == X` or wildcard branches in shared code.
  - `R-R73TB`: Log the ACP error code as the agent's own numeric code; never map it to a Farhelm error kind.
  - `R-YNDD0`, `R-RJVZX`: Log through `tracing`, logging only the numeric code (never `error.message` or `error.data`).
- `CONTRACT/global.md`:
  - `R-0GZCQ`: Failed operations surface concrete, actionable errors.
  - `R-BN9KY`: Agent output is untrusted, and ordinary operational error evidence is not discarded; log only the numeric
    error code.
- `CONTRACT/security.md`:
  - `R-07RYQ`: Permission requests, drawers filled from permission requests (including when redrawn without new
    content), `pending` tool calls, non-`execute` ACP tool text, diffs/patches, forms, prompts, command lines, titles,
    every other CSI sequence, OSC/DCS/APC/malformed `ESC`, other controls, and all Unicode invisible/direction-changing
    characters stay raw from the supervisor so the GUI spells them out verbatim.
- `CONTRACT/direct-agents.md`:
  - `R-TVR0D`: Every piece of host or agent text in the surface continues through `HostText` escaping in the GUI,
    regardless of what the host normalized.
  - `R-N40W8`: The permission ask bar shows the exact, untruncated, uncleaned action.
  - `R-0STE1`, `R-VVYHG`: A ready agent's crash reads as Ended (not Error); the transcript stays bounded and in memory.
- `CONTRACT/session-creation.md`:
  - `R-158VX`: A ready agent's crash reads as Ended with its exit code, not Error.
- `CONTRACT/session-status-row.md`:
  - `R-ZKTPS`, `R-20VZQ`, `R-RSKP3`: Recorded exit, exit code, and stop annotation stay unchanged.
- `CONTRACT/terminal-core.md`:
  - `R-D454N`: Terminal hosts and shell tabs still always receive `TERM_PROGRAM=farhelm`, `TERM_PROGRAM_VERSION`,
    `TERM=xterm-256color`, and `COLORTERM=truecolor`, and never `TMUX` or `TMUX_PANE`.
- `CONTRACT/checkouts.md`:
  - `R-HQ05T`, `R-VVXAA`: A failed cache or spare fetch still fails visibly with Git's own error.
  - `R-EFW47`: Keep automatic-cleanup overrides (`gc.auto=0`, `maintenance.auto=false`) on cache and spare fetches.
- `CONTRACT/harness-codex.md`:
  - `R-04E0J`: Codex gateway check stays unchanged.
- `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`:
  - `R-N0Z5E`: A ready agent that exits abnormally stays `SessionStatus::Exited` (with its exit code/signal), never
    reclassified as `SessionStatus::Error`; Stop during startup still yields to recorded Stop.
  - `R-ZE9PQ`: `DirectAgentOutput::Exited` stays the run's final transcript event (the crash stderr notice is emitted
    immediately before `Exited`; the snapshot-prefix wording is updated in Must change).
  - `R-AE47K`: Existing checkpoint formats 1–14 and their frozen golden fixtures remain readable with no format bump
    (`RuntimeV1Out.stderr_notices` / `RuntimeV1In.stderr_notices` stays frozen in place, written as `0`).
  - `R-2G0T3`: Permission requests and kept actions (`Supplied::of`, `CallRef.action`) stay exact, untruncated, and raw.
  - `R-A6JEC`: Failed opening, resume, and setting replies continue to name what failed, with the agent's detail
    appended (the load-replay startup-notice clause is updated in Must change).
  - `R-GB1W8`: Codex diagnostics never quote raw messages, error data, or settings (`codex/rpc.rs` untouched).
  - `R-FW5K0`: Logs never repeat form contents, answers, or free-text error data.
- `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`:
  - `R-FTVTY`: Runtime and driver checkpoint fields stay frozen with no new saved fields (Codex keeps `Item.output` raw
    and cleans at display time; ACP tracks `#[serde(skip)] is_execute` and whether the kept body came from a cleaned
    message in memory only; `stderr_notices: u32` remains in the frozen runtime struct).
  - `R-KMFRF`, `R-05KGH`: Adoption order, checks, refusal text, and viewer consistency stay unchanged.
  - `R-BYFGV`: Stop's guards, sweep, input reservation (`SharedState.stopping`), and kept host stay unchanged.
  - `R-BQ832`: A failed Restart reopens the previous run via `KnownRun`, carrying `user_ended` when past the sweep.
- `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`:
  - `R-JGQCF`: Stop guards and `StopInputGuard` release-on-refusal/failure stay intact.
  - `R-GPRZM`: A failed Delete reopens the runtime on its host via `reopen_closed_direct_runtime` with `user_ended`
    carried in `KnownRun`.
- `crates/farhelm-supervisor/src/checkouts/CONTRACT.md`:
  - `R-NNCYK`, `R-RY0K3`: Checkout preparation output still reports through stderr notices, and fetch errors still fail
    the clone stage visibly.
- `crates/farhelm-supervisor/src/checkouts/INTERNALS.md`:
  - `R-W6W7S`: The background spare build's cache fetch keeps its current arguments (not quieted).
- `crates/farhelm-supervisor/src/launch/CONTRACT.md`:
  - `R-HRGEV`: Checkout preparation still reports through stderr notices.
- `crates/farhelm-proto/`:
  - `R-MG4R6`: Use existing notice kinds (`NoticeKind::Error`, `NoticeKind::CheckoutPrep`) as ordinary transcript
    events.
  - `R-1RGP7`: A direct-agent stream never drops the agent's events to relieve backpressure; bursts detach a viewer
    whose backlog fills rather than dropping events.
  - `R-BGGMT`, `R-77XBE`: Diffs and patches stay byte-exact (never cleaned).
  - `R-5B6V2`: A repeated `tool_call` keeps its call ID.
  - `R-7KWMV`: Existing size bounds stay in force.
  - `R-BHMV9`, `R-GHG95`: No wire message change and no protocol bump.
- `crates/farhelm-helm/src/sessions/CONTRACT.md`:
  - `R-G31KT`: A paused direct-agent viewer that lags more than the runtime's backlog behind is detached to reattach for
    a fresh snapshot.
- `crates/gui/farhelm-gui/`:
  - `R-67S0N`, `R-7KPFS`, `R-BHA03`: The desktop app escapes everything it receives, whatever the host removed.
  - `R-F20D9`: Startup notices hide once ready or lost; the crash error notice stays in the error tone.
- `crates/terminal-host/`:
  - `R-66XZH`, `R-57NB0`: Terminal host wire and snapshots stay untouched.

### Must change

#### 1. `R-8SQ2T` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`) — _PR 2 (**confirmed with the maintainer** for removing the 40-line cap; **follows directly from settled behavior** for the ready crash notice); PR 3 (**confirmed with the maintainer** for ANSI color/cursor CSI and `\r` normalization)_

- **Current summary:**
  > Stdout closing with no exit within five seconds is an Error quoting stderr, unless the run already failed; stderr
  > closing is not; while starting, up to 40 nonblank stderr lines show as checkout-preparation notices, and failing or
  > ending before opening past that cap appends the bounded trailing stderr lines, after an omission notice when lines
  > remain unshown.
- **Planned new summary (PR 2, plus final sentence in PR 3):**
  > Stdout closing with no exit within five seconds is an Error quoting stderr, unless the run already failed; stderr
  > closing is not. When a ready agent with no Error exits with a nonzero code or a signal, and not because the user
  > chose Stop, Restart or Delete, an error notice just before `Exited` quotes the last stderr lines it wrote since it
  > became ready, if any. While starting, nonblank stderr lines show as checkout-preparation notices in the bounded
  > transcript (R-PS4ZX). _(PR 3 appends:)_ Stderr is shown without ANSI color and cursor codes or text overwritten
  > after a carriage return (R-07RYQ).
- **Planned detail changes:**
  - In PR 2, insert before `"While the protocol is starting"`:
    > The excerpt of an agent that became ready holds only what it wrote since then, because startup output is hidden
    > from that point (R-20EX4). A ready agent that crashes keeps the status Exited (R-N0Z5E), and the notice gives the
    > reason beside it. The notice has the excerpt's bounds. A run that already has an Error gets no second notice. An
    > exit the user caused gets none either, including when a failed Restart or Delete reopens the session or a
    > restarted supervisor finds the exit. Accepted gaps: stderr that arrives after the exit is not added, a ready run
    > adopted from an earlier build's checkpoint can still quote startup lines, and a run adopted while starting from an
    > earlier build that had stopped showing its output at 40 lines never shows the lines hidden before then, though its
    > Error still quotes the last ones.
  - In PR 2, replace
    `"While the protocol is starting, the first 40 nonblank stderr lines also show as checkout-preparation notices..."`
    through the end of the paragraph (including the old checkpoint-undercount accepted gap) with:
    > While the protocol is starting, nonblank stderr lines also show as checkout-preparation notices, so a login
    > shell's or managed checkout's output is visible as it happens (R-20EX4). They share the transcript's own 2 MiB and
    > 8192-event ring (R-PS4ZX), dropping the oldest events first and marking the drop when full rather than stopping at
    > a separate startup line cap.
  - In PR 3, add at the end:
    > Codes and overwritten text are removed before a line is shown, cut or kept, so a line with nothing else counts as
    > blank.
- **`enforced_by`:** Replace `a_failed_start_past_the_notice_cap_shows_its_last_lines` with PR 2's tests for > 40
  startup stderr lines, transcript-ring eviction past 2 MiB / 8,192 events, ready crash notice, ready closed-stdout
  Error still quoting post-ready stderr, exit 0, no second notice after an Error, no startup lines quoted after ready,
  Stop, failed Stop followed by crash, failed Restart (including unsaved undo), failed Delete, and Stop found after
  supervisor restart; add PR 3's normalization tests.
- **History (`spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`):** Add dated entries in PR 2 (recording
  maintainer confirmation to remove the 40-line startup cap and use the transcript ring, plus the crash notice, clearing
  startup lines on ready, and user-ended suppression across Stop/Restart/Delete/adoption) and PR 3 (recording maintainer
  confirmation for ANSI color/cursor CSI and `\r` normalization).

#### 2. `R-PS4ZX` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`) — _PR 2 (**confirmed with the maintainer**)_

- **Current summary (first sentence):**
  > Checkpoints stay under the 16 MiB slot (shedding oldest transcript past 2 MiB / 8192 events, retaining a bounded
  > current-run startup-notice prefix while starting or failed, and fitting tool events before keeping; meta and plan
  > updates are cut live and not kept, and optional context gives way first at size limits).
- **Planned new summary (first sentence):**
  > Checkpoints stay under the 16 MiB slot (shedding oldest transcript past 2 MiB / 8192 events and fitting tool events
  > before keeping; meta and plan updates are cut live and not kept, and optional context gives way first at size
  > limits).
- **Planned detail change:** Replace
  `"While the run is starting or failed, trimming the transcript past its 2 MiB / 8192-event bound retains a bounded prefix of the current run's checkout-preparation notices and drops the oldest other events instead, marking the drop."`
  with:
  > Trimming the transcript past its 2 MiB / 8192-event bound always drops the oldest events first and marks the drop,
  > including startup checkout-preparation notices while the run is starting or failed (R-8SQ2T). Snapshots of a
  > starting or failed run still reserve a bounded prefix of any current-run startup notices remaining in the transcript
  > ahead of the newest suffix (R-ZE9PQ, R-6A50T).
- **`enforced_by`:** Replace `pinned_startup_notices_outlive_the_trim_until_unpinned` (and remove
  `a_long_replay_keeps_the_runs_startup_notices_in_a_failed_snapshot` from `R-PS4ZX`, keeping it on `R-20EX4` and
  `R-6A50T` at ~1.4 MiB) with PR 2's tests proving startup notices and long replays past 2 MiB / 8,192 events trim
  oldest-first and set `omitted = true`.
- **History (`spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`):** Record maintainer confirmation to
  remove transcript trim-pinning (`pins`) so startup stderr flows straight into the 2 MiB / 8,192-event ring (naming
  `R-PS4ZX`, `R-A6JEC`, `R-ZE9PQ`, and that this narrows the 2026-12-12 triage decision
  `trailing-replay-startup-notices.md`).

#### 3. `R-A6JEC` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`) — _PR 2 (**follows directly from settled `R-PS4ZX` change**)_

- **Current detail clause (summary unchanged):**
  > A load's replay takes the carried transcript's place only after the current run's checkout-preparation notices,
  > which stay (R-20EX4).
- **Planned detail clause:** Replace `"which stay (R-20EX4)"` with:
  > which stay while the transcript has room for them (R-20EX4, R-PS4ZX)
- **History (`spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`):** Named in the planned `R-PS4ZX` entry.

#### 4. `R-ZE9PQ` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`) — _PR 2 (**follows directly from settled `R-PS4ZX` change**)_

- **Current detail clause (summary unchanged):**
  > While the phase is starting or failed, the snapshot reserves a bounded prefix within that bound for the current
  > run's checkout-preparation notices ahead of the newest-suffix transcript.
- **Planned detail clause:** Add `"still in the transcript"` after `"notices"`:
  > While the phase is starting or failed, the snapshot reserves a bounded prefix within that bound for the current
  > run's checkout-preparation notices still in the transcript ahead of the newest-suffix transcript.
- **History (`spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`):** Named in the planned `R-PS4ZX` entry.

#### 5. `R-6A50T` (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`) — _PR 2 (**confirmed with the maintainer** through `use-transcript-ring`)_

- **Current summary parenthesis:**
  > (a bounded prefix of this run's checkout notices pinned before the newest suffix while starting or failed)
- **Planned summary parenthesis:**
  > (while starting or failed, a bounded prefix of this run's checkout notices still in the supervisor's transcript is
  > pinned before the newest suffix)
- **Current detail clause (between dashes):**
  > pinning a bounded prefix of the current run's checkout-preparation notices ahead of the newest suffix while the
  > phase is starting or failed
- **Planned detail clause (between dashes):**
  > pinning a bounded prefix of the current run's checkout-preparation notices still in the supervisor's transcript (its
  > trim can drop them, R-PS4ZX) ahead of the newest suffix while the phase is starting or failed
- **`enforced_by`:** Keep `a_starting_or_failed_snapshot_puts_the_runs_startup_notices_ahead` and
  `a_long_replay_keeps_the_runs_startup_notices_in_a_failed_snapshot` (adjusted to ~1.4 MiB), and add PR 2's test
  asserting that a replay past 2 MiB produces a failed snapshot with no startup notice and `earlier_omitted = true`.
- **History (`spec-lore/crates/farhelm-proto/HISTORY.md`):** Add a dated entry:
  > (R-6A50T): the pinned prefix now covers only notices still in the supervisor's transcript. The maintainer chose to
  > remove the trim pins and let startup output use the ordinary 2 MiB / 8,192-event ring (R-PS4ZX), so a replay longer
  > than the ring can drop them. This narrows the 2026-12-14 entry and that part of the 2026-12-12 triage decision
  > `trailing-replay-startup-notices.md`. A replay longer than the snapshot but inside the ring still keeps them.
  > Source: plan `chat-backend-diagnostics`.

#### 6. `R-9AFFA` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) — _PR 2 (**follows directly from settled `use-transcript-ring` change**)_

- **Current summary clause:**
  > keeping the newest, the item that only refusals of this viewer's input follow, and shown startup notices
- **Planned summary clause:** Replace `"and shown startup notices"` with:
  > and, while startup output shows, a bounded number of the run's first startup notices
- **Planned detail change:** Replace
  `"the supervisor's own bound on those it keeps ahead of a longer transcript (64 notices, 128 KiB)"` with:
  > the bound a supervisor's snapshot keeps ahead of the newest events (64 notices, 128 KiB, R-ZE9PQ)
- **History (`spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`):** Dated entry noting that removing the
  supervisor's 40-line startup cap and trim pins (`R-8SQ2T`, `R-PS4ZX`, plan `chat-backend-diagnostics`) means the GUI
  trim's existing 64-notice / 128 KiB cap is now visible when startup output grows past it, so `R-9AFFA`'s summary and
  detail align with the supervisor's snapshot bound (`R-ZE9PQ`).

#### 7. `R-0HQSX` (`CONTRACT/direct-agents.md`) — _PR 2 (**follows directly from settled behavior**, covered by `crashed-chat-agent-hides-error-output.md`)_

- **Current summary:**
  > After the agent exits, is stopped, or fails to open or keep its protocol session, its transcript stays viewable in
  > the session and a calm status line replaces the prompt editor. Keep unsent draft text copyable in memory on that
  > session, retain the draft on Restart and warn before Replace strands text covered by R-WP6AH.
- **Planned new summary:** Insert after the first sentence:
  > When a ready agent that has no Error yet ends with a nonzero exit code or a signal, and no Stop, Restart or Delete
  > caused it, the transcript shows the last error output it wrote since becoming ready, if any, just before the exit.
- **Planned detail change:** Add at the end of the first paragraph:
  > How much error output is kept, which exits count as asked for, and what a run that already has an Error shows are
  > the supervisor's (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, R-8SQ2T).
- **`enforced_by`:** Add PR 2's tests for a ready crash, clean exit 0, Stop, failed Restart (including unsaved undo),
  and failed Delete.
- **History (`spec-lore/HISTORY.md`):** Dated entry noting that a ready agent's crash now shows its last post-ready
  error output beside the exit (`crashed-chat-agent-hides-error-output.md`, plan `chat-backend-diagnostics`).

#### 8. `R-20EX4` (`CONTRACT/checkouts.md`) — _PR 2 (**confirmed with the maintainer** for removing the separate startup cap; **follows directly from settled behavior** for quiet cache fetch)_

- **Current summary:**
  > Cache refresh, clone, configured post-clone command and agent run in that order in the session terminal (for a
  > directly integrated agent, non-interactively with bounded output shown as notices while starting and on failure —
  > plus trailing lines, after an omission notice when lines are left out, when capped output fails — and hidden once
  > the agent is ready); a failed stage stops later stages and keeps partial content.
- **Planned new summary:**
  > Cache refresh, clone, configured post-clone command and agent run in that order in the session terminal (for a
  > directly integrated agent, non-interactively with a quiet cache fetch and output shown as notices in the bounded
  > transcript while starting and on failure, and hidden once the agent is ready); a failed stage stops later stages and
  > keeps partial content.
- **Planned detail change:** Replace
  `"their output reaches the session's surface as bounded notices before the agent takes over the pipes. The notices show while the agent starts and stay when a stage or the agent's own setup fails, since they then say what went wrong; if startup output exceeds the live notice bound and startup fails or ends before opening, the trailing output lines are appended, after an omission notice when lines are left out, so the failure reason still appears."`
  with:
  > their output reaches the session's surface as notices in the bounded transcript before the agent takes over the
  > pipes (R-8SQ2T, R-PS4ZX). The notices show while the agent starts and stay when a stage or the agent's own setup
  > fails, since they then say what went wrong. If output fills the transcript, its oldest entries go first and the drop
  > is marked. Where a snapshot or the desktop app's own bound cuts a longer transcript, a bounded number of the run's
  > first notices still in it stay ahead of the newest events. The cache refresh passes `--quiet` here so branch and tag
  > lists do not clutter startup notices; Git's errors still show. Drop the now-redundant
  > `(a bounded prefix is kept ahead of long replays)` parenthetical at the end of the paragraph.
- **`enforced_by`:** Replace `a_failed_start_past_the_notice_cap_shows_its_last_lines` with PR 2's tests for the quiet
  cache fetch and startup output flowing into the transcript ring; keep
  `a_long_replay_keeps_the_runs_startup_notices_in_a_failed_snapshot` (adjusted to ~1.4 MiB inside the 2 MiB ring).
- **History (`spec-lore/HISTORY.md`):** Dated entry recording maintainer confirmation to replace the 40-line cap and
  failed-start trailing-lines fallback with the 2 MiB / 8,192-event transcript ring plus `--quiet` cache fetch
  (`startup-output-stops-at-forty-lines.md`, plan `chat-backend-diagnostics`), noting:
  > This replaces the 2026-12-13 approval of the bounded notices and the trailing lines. It also narrows that approval's
  > third part (and that part of the 2026-12-12 triage decision `trailing-replay-startup-notices.md`): a bounded prefix
  > is still kept ahead of a long replay in snapshots, but only from notices the 2 MiB / 8,192-event ring still holds,
  > since the maintainer also approved removing the pinning that kept them there.

#### 9. `R-P0G71` (`CONTRACT/checkouts.md`) — _PR 2 (**follows directly from settled behavior**, covered by `startup-output-stops-at-forty-lines.md`)_

- **Current summary:**
  > Taking a spare keeps the allocated directory's identity, fetches visibly in the terminal, moves the contents in and
  > fast-forwards; the terminal says an earlier checkout is being updated (for a directly integrated agent, the fetch
  > runs non-interactively and these show as notices while starting and on failure, and hide once the agent is ready).
- **Planned new summary:**
  > Taking a spare keeps the allocated directory's identity, fetches visibly in the terminal, moves the contents in and
  > fast-forwards; the terminal says an earlier checkout is being updated (for a directly integrated agent, the fetch
  > and fast-forward run non-interactively and quietly so ref lists and diffstats do not clutter startup notices, while
  > the update line and any Git errors still show as notices while starting and on failure and hide once the agent is
  > ready).
- **Planned detail change:** Replace the second sentence with:
  > A directly integrated agent's session takes a spare the same way, non-interactively and with its output as notices,
  > shown while the agent starts and on failure and hidden once it is ready (R-20EX4). There the fetch and the
  > fast-forward also pass `--quiet`, so ref lists and diffstats don't fill the notices. The line saying an earlier
  > checkout is being updated and Git's errors still show.
- **`enforced_by`:** Add PR 2's `protocol_stdio` quiet spare-take test.
- **History (`spec-lore/HISTORY.md`):** Include in the same dated `R-20EX4` entry.

#### 10. `R-YWKBP` (`crates/farhelm-supervisor/src/checkouts/INTERNALS.md`) — _PR 2 (**follows directly from settled behavior**)_

- **Current detail:** Lists the exact cache fetch command without `--quiet`.
- **Planned detail addition (after the command block; summary stays unchanged):**
  > For a directly integrated agent the fetch also passes `--quiet`, so the names of branches and tags don't clutter
  > startup notices (R-8SQ2T, R-20EX4). Git's errors still print. A background spare build's fetch does not change
  > (R-W6W7S).
- **`enforced_by`:** Add PR 2's `protocol_stdio` cache fetch argv test and background spare fetch argv test.
- **History (`spec-lore/crates/farhelm-supervisor/src/checkouts/HISTORY.md`):** Dated entry for `R-YWKBP`, `R-E3XBD`,
  and `R-N5ZT0`.

#### 11. `R-E3XBD` (`crates/farhelm-supervisor/src/checkouts/CONTRACT.md`) — _PR 2 (**follows directly from settled behavior**)_

- **Current detail:** Quotes the exact spare fetch command without `--quiet`.
- **Planned detail addition (after the fetch command; summary stays unchanged):**
  > For a directly integrated agent (`protocol_stdio`), both the spare fetch and the fast-forward merge also pass
  > `--quiet` so ref lists and diffstats do not clutter startup notices (R-8SQ2T, R-P0G71); Git still prints errors, and
  > the `Farhelm: updating a checkout prepared earlier from GitHub.` line stays.
- **`enforced_by`:** Add PR 2's `protocol_stdio` spare-take argv test.
- **History (`spec-lore/crates/farhelm-supervisor/src/checkouts/HISTORY.md`):** Same dated entry as `R-YWKBP` and
  `R-N5ZT0`.

#### 12. `R-N5ZT0` (`crates/farhelm-supervisor/src/checkouts/INTERNALS.md`) — _PR 2 (**follows directly from settled behavior**)_

- **Current detail (first paragraph; summary stays unchanged):**
  > Beyond R-N2WX2: the shim runs
  > `git -c gc.auto=0 -c maintenance.auto=false merge --ff-only --no-verify-signatures <full tracking ref>` in the final
  > allocated folder. Interrupted or failed preparations stay non-restartable under the existing preparation state rule.
- **Planned detail addition (after that paragraph):**
  > For a directly integrated agent the merge also passes `--quiet`, so its diffstat does not clutter startup notices
  > (R-P0G71). Git's errors still print.
- **`enforced_by`:** Add PR 2's `protocol_stdio` spare-take argv test.
- **History (`spec-lore/crates/farhelm-supervisor/src/checkouts/HISTORY.md`):** Same dated entry as `R-YWKBP` and
  `R-E3XBD`.

#### 13. `R-07RYQ` (`CONTRACT/security.md`) and `R-TVR0D` (`CONTRACT/direct-agents.md`) — _PR 3 (**confirmed with the maintainer**)_

- **Current `R-07RYQ` summary:**
  > Host-supplied text the GUI shows outside a terminal is escaped so invisible and direction-changing characters are
  > visible (the emoji selector inside a real emoji excepted), accessible names included; raw terminal output is exempt,
  > a directly integrated agent's transcript is not.
- **Planned `R-07RYQ` summary:**
  > Host-supplied text the GUI shows outside a terminal is escaped so invisible and direction-changing characters are
  > visible (the emoji selector inside a real emoji excepted), accessible names included; raw terminal output is exempt;
  > a directly integrated agent's transcript is not, though its host first removes terminal color and cursor codes and
  > overwritten progress text from the agent's stderr and from command output (R-TVR0D).
- **Planned `R-07RYQ` detail addition (after the raw PTY paragraph):**
  > Before a directly integrated agent's stderr and command output reach the app, its host removes what R-TVR0D lists.
  > The app never relies on that: it escapes whatever arrives, so output the host left as sent, or that came from an
  > older host, still shows the codes.
- **Current `R-TVR0D` summary:**
  > Every piece of host or agent text in the surface, controls and transcript alike, is escaped (R-07RYQ).
- **Planned `R-TVR0D` summary:**
  > Every piece of host or agent text in the surface, controls and transcript alike, is escaped (R-07RYQ). The host
  > first removes terminal color and cursor codes, and progress text a carriage return overwrote, from the agent's
  > stderr and from command output, never from permission requests, their drawers, pending calls or diffs.
- **Planned `R-TVR0D` detail addition (new paragraph):**
  > Before a directly integrated agent's stderr (startup notices, crash notices and error excerpts), a Codex command's
  > output, or the text parts of an ACP `execute` call reach the app, the host removes complete CSI sequences that set
  > color or text style, move, save, restore, show or hide the cursor, or erase text at it, turns `\r\n` into `\n`, and
  > keeps only what follows the last carriage return in a line (or the last non-empty piece when the line ends in one).
  > For ACP this applies only to text from a `tool_call` or `tool_call_update` that itself says the call is running or
  > finished. Text overwritten before a carriage return is removed without a mark (accepted). Where the host cannot
  > tell, the text stays as sent and the app shows the codes (accepted): an ACP message that gives no status, or a call
  > taken over after a supervisor restart until the agent names its kind again. Permission requests and the drawers they
  > fill, also when a later message redraws such a drawer without new content, calls still pending, non-`execute` ACP
  > tools, command lines, titles, diffs, patches, forms and prompts are left as sent, and so is every other control
  > sequence, incomplete sequence and invisible or direction-changing character. _(If the helper is applied to a Claude
  > direct-agent driver, also name that agent's command output in `R-TVR0D`'s detail, beside the Codex command's.)_
- **`enforced_by`:** Keep existing GUI escaping tests; add PR 3's supervisor color/cursor/erase CSI and `\r`
  normalization and security-preservation tests (including `ESC[?1049h`, `ESC[6n`, request-filled drawer redrawn without
  content, statusless `execute` update, and adopted `execute` call).
- **History (`spec-lore/HISTORY.md`):** Record the maintainer's confirmation of `R-07RYQ` and `R-TVR0D` (noting its
  relation to the 2026-12-08 and 2026-12-10 confirmations, `R-SMCM7`).

#### 14. `R-C1KZ2` (`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`) — _PR 3 (**confirmed with the maintainer**)_

- **Current summary:**
  > Beyond R-D454N, the host child's environment is the supervisor's, then the launch environment, then the four
  > terminal variables over both, the same for agent and tab hosts. On a Mac, `LANG=en_US.UTF-8` is added when none of
  > `LC_ALL`, `LC_CTYPE` and `LANG` is set.
- **Planned new summary:**
  > Beyond R-D454N, the host child's environment is the supervisor's, then the launch environment, then the four
  > terminal variables over both for terminal and tab hosts; a directly integrated agent's agent host sets
  > `TERM_PROGRAM` and `TERM_PROGRAM_VERSION` and leaves `TERM` and `COLORTERM` unset. On a Mac, `LANG=en_US.UTF-8` is
  > added when none of `LC_ALL`, `LC_CTYPE` and `LANG` is set.
- **Planned detail change:** Update the first paragraph to clarify that terminal hosts and tab hosts (`host_child_env`)
  receive all four terminal variables (`TERM=xterm-256color`, `COLORTERM=truecolor`, `TERM_PROGRAM=farhelm`,
  `TERM_PROGRAM_VERSION`), while a directly integrated agent's agent host (`agent_host_child_env`, which runs over pipes
  with no terminal emulator) keeps `TERM_PROGRAM=farhelm` and `TERM_PROGRAM_VERSION` and omits and removes `TERM` and
  `COLORTERM` (and the launch shim omits `COLORTERM` for `protocol_stdio` launches), so programs and login shells do not
  emit terminal color sequences for a non-terminal surface.
- **`enforced_by`:** Keep existing `host_child_env` tests; add PR 3's `agent_host_child_env` and `protocol_stdio`
  `launch_child_command` tests.
- **History (`spec-lore/crates/farhelm-supervisor/src/service/core/host_launch/HISTORY.md`):** Record maintainer
  confirmation to omit and clear `TERM` and `COLORTERM` for directly integrated agent launches
  (`colour-codes-litter-output.md`, plan `chat-backend-diagnostics`).

#### 15. `R-N26NZ` (`crates/farhelm-supervisor/src/launch/INTERNALS.md`) — _PR 3 (**follows directly from settled `R-C1KZ2` change**)_

- **Current summary clause:**
  > Host agent, agent-host and tab spawns inject the GitHub token and its Git settings (R-AJ5AV) into the child spec's
  > env after `host_child_env`
- **Planned summary clause:** Replace `"after `host_child_env`"` with:
  > after `host_child_env` (`agent_host_child_env` for an agent host)
- **Current detail sentence:**
  > A directly integrated agent's agent-host spawn does the same in `AgentChildSpec.env`.
- **Planned detail sentence:**
  > A directly integrated agent's agent-host spawn does the same after `agent_host_child_env`, in `AgentChildSpec.env`.
- **History:** No history entry needed (no obligation changes).

### Concern checklist

- **Root `INTERNALS.md` concern triggers:**
  - `R-3BX7G` (supervisor wire): **No** — no changes to helm–supervisor messages, framing, hello, direct-agent stream
    types, or stored launch shapes.
  - `R-6D400` (terminal and agent host wire and adoption): **Yes** — adoption now seeds `KnownRun.user_ended` from the
    post-reload row's durable `LastOutcome`; `agent-host` and `terminal-host` frames, tags, adoption/replay protocol,
    and checkpoint schema do not change (`crates/agent-host/CONTRACT.md`, `crates/terminal-host/SPEC.md`, `R-KMFRF`,
    `R-AE47K`).
  - `R-RDJKN` (release site and web): **No** — touches no update, release-site, notice, or feedback endpoints.
  - `R-ZM4W8` (persisted state): **No** — no SQLite schema change, no checkpoint format version change
    (`stderr_notices: u32` remains in the frozen runtime struct writing `0`; Codex keeps `Item.output` raw and cleans at
    display time; ACP's `is_execute` and cleaned-body tracking flags are `#[serde(skip)]`), no changed stored defaults.
  - `R-QMPWJ` (running sessions): **Yes** — opened `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-AE47K`,
    `R-8SQ2T`, `R-PS4ZX`, `R-A6JEC`, `R-N0Z5E`, `R-ZE9PQ`), `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`
    (`R-FTVTY`, `R-KMFRF`, `R-05KGH`, `R-BQ832`), `crates/agent-host/CONTRACT.md`, `SHARED/running-sessions.md`, and
    `CONTRACT/durability-and-upgrades.md`. Existing running agent hosts holding format 1–14 checkpoints adopt cleanly
    with zero schema change; `stderr_notices` in older checkpoints is decoded and ignored; an adopted ready run from an
    older checkpoint can still hold startup lines in `stderr_tail`, and a run adopted while starting from an earlier
    build that stopped showing output at 40 lines never shows lines hidden before adoption (both accepted gaps in
    `R-8SQ2T`); an adopted `CallRef` defaults `is_execute` and its cleaned-body flag to `false` (safe direction: no
    stripping without a fresh `kind: "execute"`, accepted gap in `R-TVR0D`).
  - `R-C5698` (installer and updater layout): **No**.
- **Path-independent concerns (`.agents/spec-compliance-review.md`):**
  - Older/newer wire, persisted format, default, or snapshot fixture compatibility: **Yes** — checked `R-AE47K` and
    `R-FTVTY`; frozen golden checkpoint blobs remain unchanged and readable; GUI still escapes raw codes from older
    hosts.
  - Survives restart / running session after update: **Yes** — checked `R-QMPWJ` and `R-6D400` above; Stop survives
    supervisor restart via `KnownRun.user_ended` seeded from durable `LastOutcome`.
  - Installer/updater layout, Mac bundle, release site: **No**.
  - Agent CLI surface or terminal output: **No** — `farhelm agent` CLI and raw PTY terminals/tabs are untouched
    (`--quiet` for cache and spare fetches/merge and dropping `TERM`/`COLORTERM` apply strictly to direct-agent
    launches, never to terminal hosts or shell tabs).
  - Outbound connection, credential flow, trust decision, or destructive action: **Yes (display security boundary)** —
    `R-07RYQ` / `R-TVR0D` display normalization is confirmed with the maintainer; permission requests, their drawers
    (including when redrawn without new content), pending calls, non-`execute` ACP tools, diffs, forms, other CSI and
    control sequences, credentials, and destructive guards stay strictly raw and untouched.
  - Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": **No** — ACP error parsing and `execute`
    drawer cleaning stay in `acp.rs`, Codex command output normalization stays in `codex/projection/tools.rs`, and
    stderr/crash/ring logic stays harness-agnostic in `runtime.rs` and `transcript.rs`.
- **Short UI operations (`.agents/spec-compliance-review.md`):** Not applicable — no UI user actions, dialogs, or
  interactive controls are added or changed.

### Execution-time spec review

Run the whole-stack spec-compliance review once before delivery per `plans/.agents/executing.md`, "Executing one plan",
step 11 (never per-PR), and follow `.agents/spec-compliance-review.md`, "Repeating a review", for any follow-up edits.
Any unlisted rule change discovered during execution that qualifies under `.agents/spec-compliance-review.md`, "Rules
that need the maintainer", is a block (step 10). Verified local text and spec corrections do not restart ordinary code
review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
