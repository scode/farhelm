# Move ACP prompt queueing into a single supervisor queue

## Checkout and resume protocol

This goal runs inside the checkout the executing session runs in, verified as a checkout of `scode/farhelm` on GitHub
(nearest Git worktree or jj workspace containing the working directory; a `.git` file counts; compare remotes by host,
owner, and repo ignoring a trailing `.git`; root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`). Never try an
enclosing checkout. If the nearest checkout is not `scode/farhelm`, stop before creating or writing anything (including
the working log) and report that the goal must be started from a Farhelm checkout. Every repository file path below is
relative to the checkout root.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md` steps 1–12. Right after winning the claim, resolve the plan's
working log path as `log.md` in the directory printed by `cargo xtask records path plan/acp-supervisor-prompt-queue`
(`plans/.agents/outside-files.md`), and invoke the `agent-resumeable` skill with that absolute path. If `log.md` already
exists or open `plan/acp-supervisor-prompt-queue/*` PRs exist, read the entire log, `notes/`, open PRs, and any
`## Decisions` entries, reconcile against GitHub and VCS state, and run the step 7 resume check before continuing;
otherwise start fresh. Any `## Decisions` entry in this file wins over anything in the body it contradicts.

## Prerequisites on main

This plan depends on `acp-viewer-step-order.md`, `queued-prompt-delivery.md`, and `clear-and-restart.md` having landed
on `main` first (`plans/queue/INDEX.md` carries
`(after acp-viewer-step-order.md, queued-prompt-delivery.md, clear-and-restart.md)`). Inspect what those three plans
landed on `main` (especially `DirectSender` batching, `clear-and-restart.md`'s checkpoint-before-publish barrier, and
`queued-prompt-delivery.md`'s Escape presented-action guard, held-Escape repeat filter, and
`DirectAgentSnapshot::run_id`) before writing code.

## Execution mode and sub-agents

This goal runs in explicit **no-workhorse mode**. Do not send any unit of your own decomposition to a weaker model or
lower effort than your own. Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point;
if galaxy-brain is already active, stop it immediately.

Same-model sub-agents at your own model and effort are allowed at your judgment when they finish work sooner without
costing quality (using separate worktrees or jj workspaces if concurrent writers would collide, with you owning the
`jjstack` stack and every PR). The mandatory sub-agents required by `plans/AGENTS.md`, "Sub-agents this file requires"
(resume check, cold reads of Blocked questions and reports, and spec-compliance reviews) are exempt from any
no-delegation constraint and run as fresh-context, read-only native sub-agents on your own model.

## Resource watchdog

Right after the resume protocol and before any delegation or heavy build, start the `scode-build-goal` skill's Deno
watchdog (`scripts/watchdog` resolved via `realpath` from the `scode-build-goal` skill directory). Put its status file
at `farhelm-plan-acp-supervisor-prompt-queue-watchdog.json` in the parent directory of the executing checkout (derived
per `scode-build-goal`, "Placing the files"), never inside the `plan/acp-supervisor-prompt-queue` record directory.
Watch the executing checkout root, `$HOME`, `/tmp`, the parent directory holding the status file, your scratch
directory, and any other filesystem used for worktrees or build outputs, at a 60-second interval with default alert
thresholds. Verify the delivery mechanism on throwaway status files in scratch space (`--interval 5`,
`--synthetic-alert`, killed `pid`, `--stall-after 2`) before arming the real observer and sampler (Claude Code Monitor,
Codex `skillette-codex-wake-on-exit`, or plain background fallback per `scode-build-goal`). Run `watchdog check` before
new workload launches and at natural boundaries, act immediately on `ALERT`/`WORSE`/`STALE`/`ERROR`, record handles in
the working log, and stop your owned monitors when closing.

## Goal and acceptance criteria

Collapse directly integrated (ACP) prompt queueing into one authoritative queue on the supervisor (`AcpState::queued`,
persisted in the agent host's `FORMAT_V2` checkpoint), removing the desktop GUI's local prompt queue, local send-gating
limbo, session-switch local queue stash, and two-sided `/clear` discard machinery while keeping the helm a stateless
pass-through byte relay.

Acceptance criteria:

- **Single authoritative queue in the supervisor:** The desktop GUI holds no local prompt queue, no `R-89Q4W` local send
  gate, no session-switch local queue stash, and no local-vs-agent queue split. The helm remains a stateless
  pass-through relay (`R-4DZA6`, `R-W3HK1`) that peeks only `"t"` in `crates/farhelm-helm/src/attention.rs` (`R-QFDQ8`).
  Queued prompts survive switching sessions, closing or updating the desktop app (helm restart), disconnects, and
  supervisor restarts.
- **Direct send on Enter:** Pressing Enter in a connected, open, live ACP session
  (`self.closed().is_none() && self.is_live() && !self.inert`) sends `DirectAgentInput::SendPrompt` immediately to the
  supervisor (whether the agent is starting, working, waiting on a permission, cancelling, or clearing). Pressing Enter
  while disconnected refuses visibly (`NOT_CONNECTED_TEXT`) and keeps the draft and attachment chips intact.
- **Supervisor dispatch and queue bounds:** The supervisor either dispatches the prompt immediately (when ready and idle
  with no pending permission request, or mid-turn open per `mid_turn_prompts` with no pending permission or cancel —
  adding `self.state.permissions.is_empty()` to `AcpDriver::takes_prompt_now()`) or appends it to `AcpState::queued`
  (bounded at 16 prompts / 128 KiB, refusing visibly when full or when the session cannot accept input). Remaining
  queued prompts are dropped with a visible warning notice and live queue update on agent exit, failed start, failed
  Guarded `/clear`, `Phase::Lost`, and broken stdin.
- **Monotonic runtime IDs without checkpoint format bump:** `farhelm_proto::direct_agent::QueuedPrompt` carries a
  supervisor-assigned `id: u64`. Checkpoint `FORMAT_V2` and frozen `acp::QueuedPrompt` (`deny_unknown_fields`) stay
  byte-identical and untouched (`R-AE47K`, `R-FTVTY`); ephemeral IDs live beside `AcpState::queued` on `AcpDriver` and
  are allocated from a supervisor-process-wide `AtomicU64` starting at `1` so in-process host re-adoption never reuses
  an old ID that a stale `RetractQueued` from a dying attachment could match. `queued_prompts_missing_from` compares
  prompt content and ignores `id`.
- **Live-only queue synchronization:** `DirectAgentOutput` carries live-only queue-sync event(s) (refused inside
  `DirectAgentSnapshot::transcript`, never entered into `Core::transcript` or checkpoints, like `PhaseChanged`) so
  viewers stay in sync on enqueue, dispatch, retraction, `/clear`, and drop without detaching viewers on discard. When a
  queued prompt is dequeued and sent to the agent, the live queue-sync event precedes `UserPrompt` so `UserPrompt` and
  `TurnStarted` stay strictly adjacent (`R-6A50T`).
- **Escape retraction to editor:** Pressing `Esc` in an empty editor (no text and no attachment chips) when queued
  prompts are displayed (preserving `queued-prompt-delivery.md`'s presented-action guard and held-`Esc` repeat filter)
  sends `DirectAgentInput::RetractQueued { id }` for the newest presented queued prompt:
  - `RetractQueued` bypasses `R-PS4ZX` stdin unwritten-input backpressure.
  - If `id` is still in `AcpState::queued`, the supervisor removes it, awaits durable host checkpoint acceptance
    (`CheckpointAccepted`) before emitting the retraction event, and then confirms retraction to viewers. The viewer
    pops that entry from its local queue mirror and restores its text and attachment chips into the editor (reusing
    `DirectAgentView::restore`, escaping leading `/word` per `R-67S0N`, keeping the slash menu closed per `R-51AQN`,
    writing to `PromptDrafts` per `R-F8PMQ`, and respecting the 32-attachment cap `R-PRYFD`/`R-1S9PD`). If the user
    already started typing or attaching during the round trip (or restored chips would exceed the 32-slot budget),
    surface a visible non-destructive warning rather than overwriting active typing or overflowing slots (`R-RBT5F`).
  - If `id` has already left `AcpState::queued` (stale `Esc`), the supervisor treats it as a no-op — never cancelling a
    running turn and never emitting an error warning.
  - When no queued prompt is displayed, `Esc` sends `CancelTurn` as before. `Ctrl+C` continues to leave the queue alone
    and cancel the running turn.
- **Retraction counts as session attention:** `RetractQueued` (`"retract_queued"`) counts as user session attention in
  `crates/farhelm-helm/src/attention.rs`, clearing the session's blocked mark and withdrawing held ntfy alerts
  (`R-8XZ82`, `R-KAMR0`, `R-X79PX`, `R-QFDQ8`).
- **Atomic single-sided `/clear`:** While starting or disconnected, `/clear` refuses without discarding the queue. On a
  ready agent, `/clear` discards `AcpState::queued` atomically on the host, awaits `CheckpointAccepted` before emitting
  the live queue-cleared state and single discard notice (prompts + attachment references) so checkpoint recovery cannot
  resurrect discarded prompts, and does not detach viewers merely for a discard (retaining viewer detach only when the
  agent names a new conversation and replaces the transcript).
- **Lightweight non-gating in-flight send tracking (`R-A70GF`):** Removing the local queue and `R-89Q4W` send gate keeps
  minimal non-gating in-flight `SendPrompt` / `RetractQueued` tracking in `farhelm-gui` so a mid-flight disconnect,
  full-queue refusal, or pre-echo cancel (`R-DBDAA`) never silently loses text the user just submitted (retaining
  `before_clear` / `uncertain_before_clear` for prompts still in flight on the wire when `/clear` is dispatched).
  `farhelm-helm-client` stamps both `SendPrompt` and `RetractQueued` to the live attachment (`R-GTBE3`).
- **Initial launch prompts and Restart:** `LaunchPlan::initial_prompt` stays on the supervisor (`R-JE2Q9`, `R-Y27QW`).
  `Restart` continues to start a fresh run with an empty queue (`R-K32D7`).
- **Protocol bump, specs, docs, tests, changelog, and TODO:** Bump `PROTOCOL_VERSION` (+1) with no cross-version shims
  (`R-5V0X2`). Update every affected product rule, module contract, internals file, docs page, E2E and unit test suite,
  changelog fragment, and remove the `TODO.md` entry.

## Decisions already made

- **Queue location (maintainer, Round 2):** Single queue in the **Supervisor** (zero prompt queue in the desktop GUI;
  helm stays a stateless pass-through byte relay).
- **Escape in an empty editor (maintainer, Round 2):** Retract the newest queued prompt back into the editor draft
  (ignoring a stale press if already dispatched, never cancelling a running turn).
- **Session attention (maintainer, Round 3):** Retracting a queued prompt with `Esc` **counts as session attention**
  (clears blocked mark and withdraws held ntfy alerts; `R-8XZ82` and `R-KAMR0` approved).
- **Approved product rules (maintainer, Round 3):** `R-ATSYP` and `R-QHC43` (`CONTRACT/direct-agents.md`), `R-8XZ82`
  (`CONTRACT/notifications-alerts.md`), and `R-KAMR0` (`CONTRACT/session-status-row.md`) — exact approved wording is
  recorded in `## Spec compliance` below.
- **Queue ordering (maintainer, Round 2):**
  `(after acp-viewer-step-order.md, queued-prompt-delivery.md, clear-and-restart.md)`.
- **Review gate:** Single fresh-context Opus 5.5 agent at high effort with the general review charter.
- **Release note:** `No release note needed.`

## Implementation outline and requirement sources

### Requirement sources

- **User request and maintainer answers:** Single supervisor prompt queue with Escape retraction to editor, single-sided
  durable `/clear` discard, retraction counting as session attention (`TODO.md`, "Reconsider where ACP prompts queue";
  Rounds 2–3 answers).
- **Binding repository constraints:** `R-ATSYP`, `R-QHC43`, `R-0HQSX`, `R-0STE1`, `R-RRTQ6`, `R-N40W8`, `R-TVR0D`,
  `R-7SXR6`, `R-JE2Q9`, `R-Y27QW`, `R-8XZ82`, `R-KAMR0`, `R-PRYFD`, `R-PGWZB`, `R-RBT5F`, `R-REG31`, `R-Y35VV`,
  `R-0GZCQ`, `R-Y06B7`, `R-D81RN`, `R-VVQ91`, `R-B9WN9`, `R-S6GA7`, `R-48XTJ`, `R-N7GHQ`, `R-HECB1`, `R-JS9B1`,
  `R-5V0X2`, `R-AE47K`, `R-FTVTY`, `R-A2BX8`, `R-6TQQR`, `R-PS4ZX`, `R-2G0T3`, `R-N0Z5E`, `R-A6JEC`, `R-3CZP5`,
  `R-CR9TC`, `R-KMFRF`, `R-QNCX4`, `R-BQ832`, `R-K32D7`, `R-AF6SM`, `R-KMQPJ`, `R-GHG95`, `R-BHMV9`, `R-62WE3`,
  `R-1RGP7`, `R-5T2HF`, `R-119V8`, `R-W3HK1`, `R-77XBE`, `R-7KWMV`, `R-MQ6EB`, `R-BXCXR`, `R-4DZA6`, `R-9Z1BY`,
  `R-G31KT`, `R-GTBE3`, `R-FCWQN`, `R-NVPBC`, `R-3K9DF`, `R-7KPFS`, `R-BHA03`, `R-N9C6S`, `R-Q76YA`, `R-9AFFA`,
  `R-40VYY`, `R-7Q1B1`, `R-K1HWE`, `R-CZFGC`, `R-48NJ4`, `R-G645K`, `R-4K6V3`, `R-8MRC4`, `R-WKWRY`.
- **Planner-proposed implementation choices:**
  - **Whole-list live queue sync (avoid wire duplication):** Prefer
    `DirectAgentOutput::QueueUpdated { prompts: Vec<QueuedPrompt>, retracted: Option<u64> }` (or
    `QueueUpdated { prompts: Vec<QueuedPrompt> }` + `PromptRetracted { id: u64 }`), matching `PlanUpdated` /
    `SessionMetaUpdated`. Do **not** duplicate the `QueuedPrompt` payload inside the retraction event (the viewer
    already holds `{ id, text, attachments }` in `transcript.queued`), and do **not** duplicate `/clear` discard counts
    on the queue event (emit the single existing supervisor `Notice` reworded for one queue alongside the queue clear).
    Reject all live queue-sync variants inside `DirectAgentSnapshot::transcript` in `DirectAgentOutput::validate`.
  - **Durable checkpointing before reporting (`R-650Q4`/`R-BWGME`):** First inspect `clear-and-restart.md` PR 01's
    checkpoint-before-publish barrier. If it generalizes cleanly to `on_input` queue removals, reuse that single barrier
    for both `/clear` discard and `RetractQueued`. Otherwise, dispatch `RetractQueued` and `NewConversation` queue
    removals onto `serve()` (never awaiting host checkpoint I/O under `sup.attachments.lock()` per `R-N7GHQ`) so
    `publish_checkpoint` receives `CheckpointAccepted` before `sync_viewers` exposes the retraction or discard notice.
    If the host link drops before `CheckpointAccepted`, do not emit the retraction or report the discard as committed;
    keep `queued_prompts_missing_from` (ignoring `id`) for unconfirmed in-flight enqueues interrupted before checkpoint
    acceptance.
  - **`DirectAgentSnapshot::run_id` hygiene:** Keep `run_id` from `queued-prompt-delivery.md` if lightweight non-gating
    in-flight `SendPrompt` settlement (`R-A70GF`) uses it to avoid falsely matching a restarted run's prompt on
    reconnect; otherwise remove dead `run_id` in PR 1 while `PROTOCOL_VERSION` is already bumped.
  - **Clean PR 1 / PR 2 compile seam:** Wire `farhelm-gui`'s `Transcript` to apply the new live queue events in PR 1 so
    no throwaway stubs are written and thrown away in PR 2; keep `DirectAgentView`'s local-queue removal and `Esc`
    retraction in PR 2.

### Stack outline (3 PRs)

**PR 01 (`plan/acp-supervisor-prompt-queue/01-proto-and-supervisor-queue`) — Protocol, supervisor live queue, durable
retraction/clear, helm attention, and `Transcript` wiring**

1. **Protocol (`crates/farhelm-proto`):**
   - Bump `PROTOCOL_VERSION` (+1) with no cross-version shims (`R-5V0X2`).
   - Add `id: u64` to `farhelm_proto::direct_agent::QueuedPrompt`.
   - Add `DirectAgentInput::RetractQueued { id: u64 }` (`t = "retract_queued"`).
   - Add live-only queue-sync `DirectAgentOutput` variant(s) (`QueueUpdated` / `PromptRetracted { id: u64 }` without
     duplicating prompt text or discard counts), validated as live-only (refused inside
     `DirectAgentSnapshot::transcript`) and within `R-7KWMV` bounds.
   - Update `crates/farhelm-proto/src/direct_agent.rs` round-trip and pinned JSON shape tests (`R-BXCXR`), and update
     `crates/farhelm-proto/src/direct_agent/CONTRACT.md` (`R-6A50T`, `R-MG4R6`).
2. **Helm attention (`crates/farhelm-helm/src/attention.rs` & `crates/farhelm-helm-client`):**
   - Classify `DirectInputTag::RetractQueued` (`"retract_queued"`) as session attention (peeking only `"t"`), update
     `every_direct_agent_input_variant_has_a_known_tag` and attention unit tests, and update
     `crates/farhelm-helm/src/session_list/CONTRACT.md` (`R-X79PX`), `crates/farhelm-helm/src/session_list/INTERNALS.md`
     (`R-QFDQ8`), `CONTRACT/notifications-alerts.md` (`R-8XZ82`), and `CONTRACT/session-status-row.md` (`R-KAMR0`).
   - Stamp `DirectAgentInput::RetractQueued` to the live attachment in `farhelm-helm-client` (`R-GTBE3`).
3. **Supervisor (`crates/farhelm-supervisor/src/direct_agent/`):**
   - Keep `FORMAT_V2` and frozen `acp::QueuedPrompt` untouched (`R-AE47K`, `R-FTVTY`). Store parallel
     `queued_ids: VecDeque<u64>` on `AcpDriver` allocated from a process-wide `AtomicU64` starting at `1`; assign fresh
     IDs on enqueue and restore, and ignore `id` in `queued_prompts_missing_from`.
   - Add `self.state.permissions.is_empty()` to `AcpDriver::takes_prompt_now()`.
   - Handle `RetractQueued { id }` (bypassing `R-PS4ZX` stdin unwritten-input backpressure): remove matching entry if
     present, await `CheckpointAccepted` before exposing retraction to viewers, and silently no-op (never cancelling a
     turn or warning) when `id` is already gone.
   - On `/clear` (`NewConversation`), await `CheckpointAccepted` before exposing the live queue clear and single discard
     notice (rewording `DiscardCounts::notice()` for a single queue), stop detaching viewers merely for a discard
     (keeping detach only for transcript-replacing fresh conversations), and remove only the obsolete
     `unrecorded_discard` field and its discard-resurrection warning once the durable barrier covers both `/clear` and
     `RetractQueued`. Keep `repeat_recovery_warnings` (added by `clear-and-restart` PR #5464) so per-message and
     per-prompt lost-delivery warnings from connection recovery (`R-650Q4`) still carry into a clear's fresh
     conversation (`R-BWGME`).
   - Ensure `AcpDriver::drop_queued` emits the live queue clear + warning notice on agent exit, failed start, failed
     Guarded `/clear`, `Phase::Lost`, and broken stdin.
   - Ensure dequeue emits its live queue-sync event _before_ `UserPrompt` + `TurnStarted` so they stay strictly adjacent
     (`R-6A50T`).
   - Update `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (add the non-dormant supervisor queue rule; update
     `R-650Q4`, `R-BWGME`, `R-ZE9PQ`, `R-HCKBW`, `R-S4ME6`, `R-D4659`) and
     `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` (`R-05KGH`, `R-4TAK1`).
   - Add supervisor unit tests covering monotonic IDs across re-adoption, `RetractQueued` hit/miss/stale/backpressure,
     durable checkpointing before reporting discard and retraction, `UserPrompt`→`TurnStarted` adjacency,
     permission-gate queueing with no active turn, and drop-on-close paths.
4. **GUI `Transcript` wiring (`crates/gui/farhelm-gui/src/direct_agent/transcript.rs`):**
   - Apply the new live queue-sync event(s) directly onto `Transcript::queued`, replacing `settle_held` text matching
     and `settling` heuristics, and refuse live queue events before snapshot or inside `snapshot.transcript`.

**PR 02 (`plan/acp-supervisor-prompt-queue/02-gui-single-queue`) — Remove GUI local queue, wire Escape retraction, and
update product/GUI specs**

1. In `crates/gui/farhelm-gui/src/direct_agent/`:
   - Delete `DirectAgentView::queued`, the `R-89Q4W` local send gate, session-switch local queue stash, `self.discard`,
     and the local-vs-agent queue split. Render `self.transcript.queued()` directly and feed it to `history_entries()`.
   - Gate `send_prompt` with the existing `self.closed().is_none() && self.is_live() && !self.inert` check (refusing
     visibly with `NOT_CONNECTED_TEXT` and preserving draft + chips when disconnected) and send
     `DirectAgentInput::SendPrompt` immediately.
   - Keep lightweight non-gating in-flight tracking (`in_flight` sends + pending retraction) so disconnects, full-queue
     refusals, `/clear`-during-in-flight (`before_clear` / `uncertain_before_clear`), and pre-echo `Esc`/`Ctrl+C`
     (`R-DBDAA`) honor `R-A70GF` without ever blocking subsequent sends. Keep `turn_pending` for `R-F20D9` and
     `R-DBDAA`.
   - On `Esc` in an empty editor (no text and no chips, preserving `queued-prompt-delivery.md`'s presented-action guard
     and held-`Esc` repeat filter), send `RetractQueued { id }` for the newest displayed queued prompt (handling repeat
     `Esc` while retraction is in flight), or send `CancelTurn` when none is displayed.
   - On retraction confirmation, pop `id` from the local queue mirror and generalize `DirectAgentView::restore` to
     restore text + attachment chips into the editor (escaping leading `/word` per `R-67S0N`, keeping the slash menu
     closed per `R-51AQN`, writing `PromptDrafts` per `R-F8PMQ`, enforcing the 32-slot budget `R-PRYFD`/`R-1S9PD`, and
     warning non-destructively instead of clobbering active typing or overflowing chips if the user edited during the
     round trip per `R-RBT5F`).
   - Render all queue text and notices through `HostText`/`HostSentence` (`R-07RYQ`, `R-3K9DF`).
2. Update product and GUI specs in this PR:
   - `CONTRACT/direct-agents.md`: update `R-ATSYP` and `R-QHC43` with the maintainer-approved wording below, and update
     `R-0HQSX`'s detail pointer. Record the maintainer approval in `spec-lore/HISTORY.md`.
   - `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`: update `R-A70GF`, `R-P8XKC`, `R-F20D9`, `R-67S0N`.
   - `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`: retire `R-89Q4W` (recording retirement in
     `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`) and update `R-DBDAA`, `R-51AQN`, `R-1S9PD`,
     `R-F8PMQ`.
3. Update and add GUI unit tests covering direct send while busy/starting/waiting-permission, disconnected Enter
   refusal, Escape retraction restoring text + chips (including `/word` escaping, closed slash menu, 32-attachment cap,
   non-empty editor protection, and stale `Esc` not cancelling), single-count `/clear`, and `R-A70GF` in-flight
   disconnect/refusal recovery.

**PR 03 (`plan/acp-supervisor-prompt-queue/03-e2e-docs-and-todo`) — End-to-end tests, documentation, changelog, and TODO
removal**

1. Add E2E tests under `crates/farhelm/tests/e2e/` proving:
   - Queued ACP prompts survive switching sessions / detaching and reattaching viewers, helm restart, and supervisor
     restart (restoring from `FORMAT_V2` checkpoint with fresh monotonic IDs).
   - `RetractQueued` retracts the newest queued prompt, clears session attention/blocked state, survives a host link
     check without resurrection after `CheckpointAccepted`, and a stale `RetractQueued` after dispatch does not cancel
     the running turn.
   - `/clear` atomically discards waiting prompts with a single count, persists before reporting, and does not resurrect
     discarded prompts across restart or detach viewers unless a new conversation starts.
2. Update documentation pages:
   - `website/src/content/docs/docs/using/work-in-a-session.mdx`
   - `website/src/content/docs/docs/using/keyboard-shortcuts.mdx`
   - `website/src/content/docs/docs/using/session-list.mdx` (retraction counting as session attention)
   - `website/src/content/docs/docs/how-it-works/what-survives-what.md` (queued ACP prompts now survive app/helm
     restarts, disconnects, and supervisor restarts)
3. Add a changelog fragment under `releasing/changelog.d/` (`AGENTS.md`, "Changelog fragments") and remove the `TODO.md`
   entry ("Reconsider where ACP prompts queue.").
4. Retire the three triaged review-feedback items superseded by moving ACP prompt queueing into one supervisor queue
   (per maintainer confirmation on 2026-12-13): delete
   `review_feedback_queue/trailing-direct-agent-reconnect-flushes-queued-prompt-out-of-order.md`,
   `review_feedback_queue/trailing-clear-warning-count.md`, and
   `review_feedback_queue/trailing-clear-discarded-wait.md`, remove their lines from `review_feedback_queue/INDEX.md`,
   and graduate their matching entries from `TRIAGE_OUTCOMES.md` to the end of `TRIAGE_OUTCOMES_ARCHIVE.md` recording
   this PR's change ID, bookmark, and URL (noting they were superseded by the single supervisor prompt queue).

## Scope reassessment

Before implementing a substantial departure from the outline — or after repeated corrective reviews of the same
component — run a fresh-context sub-agent at your own model and effort with the original request, decisions, outline,
current diff, and proposed departure, using this charter verbatim:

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

## Stack, PR discipline, and validation

- Base the stack on `main@origin` (or the plan's own open PRs on resume, never another plan's PRs) using the `jjstack`
  skill. Bookmark format: `plan/acp-supervisor-prompt-queue/<nn>-<short-name>`.
- Keep PRs as drafts; never mark ready and never merge. Restructure commits instead of stacking fixups on top. Never
  edit files under `plans/`.
- Follow `AGENTS.md` ("Conventional Commits", "Changelog fragments", "Tests and validation"), `.agents/validation.md`,
  `.agents/test-evidence.md`, and `.agents/test-authoring.md`. Run `python3 -B scripts/spec-for check` on every PR that
  edits specs, `python -B scripts/check-test-sleeps.py` on Rust test changes,
  `python3 releasing/check-changelog.py format` on the changelog fragment, and the website build
  (`cd website && bun install --frozen-lockfile && bun run build`) on PR 03's docs changes.

## Review gate

Before finishing each PR, launch a single fresh-context **Opus 5.5** agent at **high** effort (natively or via
`scode-harness-shellout`, honoring Opus 5.5 high as an explicit demand). Supply the checkout root, the commit range or
bookmark, the acceptance criteria, and a findings file path in your scratch directory, with this charter: review the
PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against acceptance
criteria), design (whether the change fits the codebase and goal, and whether a simpler shape would), and idiomatic code
for the languages involved; report findings to the named file, most severe first, with file, quoted code, what is wrong,
and the smallest fix; edit nothing and touch no VCS state. Address every valid finding before moving on.

## Decision logging and unattended fallback

Log every major design choice in the working log with a scannable `DECISION` label and the alternatives considered.

Never ask the maintainer anything in conversation — no harness question tools, no approval prompts, no optional
follow-up questions, and no turn ending waiting for confirmation (`plans/AGENTS.md`, "Unattended means no questions").
Resolve routine implementation forks within the agreed scope and log them as `DECISION`. Any decision only the
maintainer can make (including a material scope expansion, weakened guarantee, or an unlisted rule change that needs the
maintainer) is a block per `plans/.agents/executing.md` step 10. Things the maintainer should know and possible
follow-ups go into the closing report.

## Done criterion

The goal is achieved when every PR in the stack exists as a draft PR on GitHub, has passed its Opus 5.5 high review gate
and required spec-compliance reviews, covers all acceptance criteria and `TODO.md` removal, and satisfies the latest
`## Decisions` entry (if any). Delivering the report is the executor's closing step (`plans/.agents/executing.md`, step
11), not part of this goal.

## Spec compliance

Reviewed at planning across 2 shards plus `--part direct-agents` and `--part durability-and-upgrades` (`farhelm-proto`,
`farhelm-supervisor/src/direct_agent`, `farhelm-helm/src/attention.rs`, `farhelm-helm-client`,
`farhelm-gui/src/direct_agent`, `CONTRACT/direct-agents.md`, `CONTRACT/notifications-alerts.md`,
`CONTRACT/session-status-row.md`).

### Must honor

- `R-AE47K` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`), `R-FTVTY`
  (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`), `R-A2BX8`, `R-6TQQR`, `R-SNEXS`
  (`SHARED/running-sessions.md`): Keep `FORMAT_V1` and `FORMAT_V2` checkpoints readable, golden fixtures untouched, and
  frozen `acp::QueuedPrompt` strict (`deny_unknown_fields`).
- `R-PS4ZX`, `R-2G0T3`, `R-N0Z5E`, `R-KS6WW`, `R-8SQ2T`, `R-HADPJ`, `R-A6JEC`, `R-GB1W8`, `R-3CZP5`
  (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`) and `R-CR9TC`, `R-KMFRF`, `R-QNCX4`, `R-BQ832`, `R-K32D7`
  (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`): Stay within checkpoint and unwritten-input bounds, keep
  pending permissions, output-gap recovery, status precedence, Guarded enforcement, YOLO latch, conversation capture,
  three-layer separation, and Restart clearing the queue intact.
- `R-PXT0D` (`crates/farhelm-supervisor/src/hosts/CONTRACT.md`), `R-5AZYG`
  (`crates/farhelm-supervisor/src/service/core/CONTRACT.md`): Never resend prompts on a guess; keep dormant
  `PromptSession` refused while Waiting.
- `R-7SXR6`, `R-JE2Q9` (`CONTRACT/harness-antigravity.md`), `R-Y27QW`, `R-P62NG` (`CONTRACT/session-creation.md`): Keep
  mid-turn prompts immediate when open with no pending permission/cancel, and keep initial launch prompts on the
  supervisor (sent once, never repeated on `/clear` or Restart).
- `R-0STE1`, `R-RRTQ6`, `R-N40W8`, `R-P2FZ3`, `R-Z6HX9`, `R-TVR0D`, `R-Q52B9`, `R-X7A0R`, `R-GB343`, `R-VVYHG`
  (`CONTRACT/direct-agents.md`): Keep ready cue, host-side durability, ask-bar precedence, host-text escaping, text
  size, experimental marks, shell tabs, and bounded transcript.
- `R-PRYFD`, `R-PGWZB` (`CONTRACT/attachments.md`), `R-RBT5F`, `R-REG31`, `R-Y35VV` (`CONTRACT/keyboard-focus.md`):
  Never exceed 32 attachment slots when restoring a retracted prompt; never overwrite text started during async
  retraction; keep `R-REG31` post-close Escape guard and editor key ownership.
- `R-HECB1`, `R-JS9B1`, `R-5V0X2`, `R-RGH57`, `R-X1JQC`, `R-5519D`, `R-4EKRW`, `R-T1RQ1`, `R-5CS5T`, `R-0776A`,
  `R-7H7DZ`, `R-FZ8NX`, `R-7J8AC`, `R-W79B6`, `R-Q1FGJ`, `R-JPMV3`, `R-52R0D` (`CONTRACT/durability-and-upgrades.md`):
  Bump `PROTOCOL_VERSION` with no cross-version shims; preserve restart durability and surface any state loss.
- `R-0GZCQ`, `R-B9WN9`, `R-Y06B7`, `R-D81RN`, `R-GQR9N`, `R-VVQ91`, `R-BN9KY` (`CONTRACT/global.md`), `R-S6GA7`,
  `R-48XTJ`, `R-F64VS`, `R-4DGJ9`, `R-STXSN`, `R-CWTPV`, `R-PKF9T`, `R-7NVTN` (`INTERNALS.md`): Supervisor owns session
  and queue state; helm stays stateless; protocol-neutral with no per-harness branching; actionable errors on refusals.
- `R-AF6SM`, `R-KMQPJ`, `R-GHG95`, `R-BHMV9`, `R-62WE3`, `R-1RGP7`, `R-5T2HF` (`crates/farhelm-proto/CONTRACT.md`),
  `R-119V8`, `R-W3HK1`, `R-77XBE`, `R-7KWMV`, `R-MQ6EB` (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`), `R-BXCXR`
  (`crates/farhelm-proto/src/direct_agent/INTERNALS.md`): Non-dropping event stream, `new_conversation` fieldless,
  `t`-tagged JSON, hardened decode and size/path bounds, `last_activity_at` driven by agent output, exhaustive
  round-trip and `DirectInputTag` tests.
- `R-4DZA6`, `R-9Z1BY`, `R-G31KT` (`crates/farhelm-helm/src/sessions/CONTRACT.md`), `R-Q43TG`, `R-46MDH`
  (`CONTRACT/notifications-alerts.md`), `R-1CJ8X` (`crates/farhelm-helm/src/session_list/INTERNALS.md`): Helm relays
  frames whole and unchanged, reading only `t` on inputs.
- `R-GTBE3`, `R-FCWQN`, `R-NVPBC` (`crates/farhelm-helm-client/CONTRACT.md`): Separate direct-agent stream from UI
  channel and stamp `SendPrompt` and `RetractQueued` to the live attachment.
- `R-07RYQ` (`CONTRACT/security.md`), `R-3K9DF`, `R-7KPFS`, `R-BHA03`, `R-N9C6S`
  (`crates/gui/farhelm-gui/src/components/CONTRACT.md`), `R-CZFGC`, `R-48NJ4`, `R-MVNCQ`, `R-XJGTX`, `R-99F5K`
  (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`), `R-Q76YA`, `R-9AFFA`, `R-40VYY`, `R-7Q1B1`, `R-K1HWE`
  (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`): `HostText`/`HostSentence` rendering, escaped leading
  `/word`, live queue events excluded from transcript row/item counts, protocol-fault checks on catch-up, focus and ask
  bar intact.
- `R-N7GHQ`, `R-R9RPJ`, `R-T7TZV` (`CONTRACT/host-operation-waits.md`), `R-FNSZQ`, `R-7ZG3F`, `R-00SKY`, `R-G7KCV`,
  `R-2EFTN`, `R-D5JYH` (`crates/agent-host/CONTRACT.md`), `R-G645K`, `R-4K6V3`, `R-8MRC4` (`crates/gui/INTERNALS.md`),
  `R-WKWRY` (`crates/INTERNALS.md`).

### Must change

#### Maintainer-approved product rule changes (approved in Round 3)

1. **`R-ATSYP`** (`CONTRACT/direct-agents.md`, PR 02):
   - **Current summary:** "Prompts typed while the agent is starting or working queue locally and are sent in order once
     it is ready or the turn ends, except that an agent that takes a prompt mid-turn (its harness part says which) gets
     each one typed while it works at once, in order, ending its open turn there (exception in detail); `Esc` in an
     empty editor drops the last queued prompt or cancels the running turn. The built-in `/clear` discards waiting
     prompts as described in R-QHC43."
   - **Approved new summary (update detail to match — single host queue bounded at 16 prompts / 128 KiB, Restart
     clearing it, retraction restoring text and attachment chips within the 32-attachment limit without overwriting a
     draft started meanwhile or opening the slash menu):** "Prompts typed in a connected session go straight to the
     host's single prompt queue and are sent in order once the agent is ready or the turn ends (surviving session
     switches, app restarts, disconnects, and supervisor restarts), except that an agent that takes a prompt mid-turn
     (its harness part says which) gets each one typed while ready and working at once, in order, ending its open turn
     there (exception in detail); `Esc` in an empty editor retracts the newest queued prompt back into the editor
     (ignoring a stale press if it already started) or cancels the running turn when nothing is queued. The built-in
     `/clear` discards waiting prompts atomically on the host as described in R-QHC43."
2. **`R-QHC43`** (`CONTRACT/direct-agents.md`, PR 02):
   - **Current summary (`/clear` sentences):** "Farhelm's `/clear` discards waiting prompts without confirmation, which
     its menu row warns about, in the app when sent and on the host when processed, each side reporting how many prompts
     and attachment references it discarded, even if a fresh conversation is refused or fails. It starts a fresh
     conversation only when idle and ready (limits and recovery in detail)."
   - **Approved new summary (update detail to match — single atomic host discard persisted to checkpoint before
     reporting, removing two-sided counts and app-side queue discard, noting prompts still in flight on the wire when
     `/clear` is dispatched stay uncertain on reconnect):** "Farhelm's `/clear` discards all waiting prompts atomically
     on the host without confirmation, which its menu row warns about, reporting one count of discarded prompts and
     attachment references once persisted, even if a fresh conversation is refused or fails (and refuses without
     discarding while starting or disconnected). It starts a fresh conversation only when idle and ready (limits and
     recovery in detail)."
3. **`R-8XZ82`** (`CONTRACT/notifications-alerts.md`, PR 01):
   - **Current detail:** "For a directly integrated agent, sending a prompt, answering a permission question, cancelling
     the turn or clearing the conversation counts as typing into its terminal, and a key, click or scroll inside its
     waiting direct-agent surface counts the same way; changing its mode or a setting such as its model does not."
   - **Approved new detail:** "For a directly integrated agent, sending a prompt, retracting a queued prompt, answering
     a permission question, cancelling the turn or clearing the conversation counts as typing into its terminal, and a
     key, click or scroll inside its waiting direct-agent surface counts the same way; changing its mode or a setting
     such as its model does not."
4. **`R-KAMR0`** (`CONTRACT/session-status-row.md`, PR 01):
   - **Current summary / detail:** "...(a directly integrated agent's prompt, answer, cancel or conversation clear
     included)..."
   - **Approved new summary / detail:** "...(a directly integrated agent's prompt, retraction, answer, cancel or
     conversation clear included)..." and add "retracting a queued prompt" to the detail list of direct-agent inputs
     that count as attention.

#### Module contract and detail pointer updates (`fix in this work`)

- **`R-0HQSX`** (`CONTRACT/direct-agents.md`, detail pointer only, PR 02): Point waiting-prompt drops on close to the
  supervisor (`crates/farhelm-supervisor/src/direct_agent`) alongside `R-A70GF` for prompts still in flight from the
  app.
- **`R-6A50T`** (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`, PR 01): Add monotonic `id: u64` on `QueuedPrompt`,
  make live queue-sync event(s) live-only (refused inside `snapshot.transcript`), remove discard-driven reattach, and
  require dequeue event(s) before `UserPrompt` so `UserPrompt` → `TurnStarted` stay adjacent.
- **`R-MG4R6`** (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`, PR 01): Add live queue-sync event(s) to the stream
  vocabulary and `retract_queued` to viewer inputs.
- **`R-X79PX`** (`crates/farhelm-helm/src/session_list/CONTRACT.md`, PR 01) and **`R-QFDQ8`**
  (`crates/farhelm-helm/src/session_list/INTERNALS.md`, PR 01): Include `retract_queued` / retracting a queued prompt
  among direct-agent inputs that count as session attention (peeking only `"t"`).
- **New non-dormant supervisor queue rule** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 01): Specify
  the 16-prompt / 128 KiB FIFO queue, process-monotonic `id`s never reused across in-process re-adoption, live-only
  queue-sync events, queueing while waiting on a permission request, and drop-with-warning on agent exit, failed start,
  failed Guarded `/clear`, `Phase::Lost`, and broken stdin.
- **`R-650Q4`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 01): Require `CheckpointAccepted` before
  reporting `/clear` discard or emitting retraction; keep live-replacement warnings for unconfirmed in-flight enqueues
  and outbound messages interrupted before checkpoint acceptance (and carrying them into a clear's fresh transcript per
  `R-BWGME`).
- **`R-BWGME`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 01): Require durable checkpoint before
  reporting `/clear` discard, emit live queue clear + one count without detaching viewers on discard, keep viewer detach
  only for transcript-replacing fresh conversations, and preserve repeating each input lost during recovery (`R-650Q4`)
  as a separate warning in the fresh snapshot.
- **`R-ZE9PQ`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 01): Remove discard-driven viewer detach;
  state live queue-sync events are live-only with `DirectAgentSnapshot::queued_prompts` authoritative on attach.
- **`R-HCKBW`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 01): Add `RetractQueued { id }` handling
  (bypassing `R-PS4ZX` stdin backpressure; awaiting checkpoint before reporting; silent no-op when `id` is gone).
- **`R-S4ME6`** & **`R-D4659`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 01): Include viewer
  `RetractQueued` in `R-S4ME6` and point dormant `R-D4659` to the new non-dormant supervisor queue rule.
- **`R-05KGH`** & **`R-4TAK1`** (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, PR 01): Remove
  discard-driven channel replacement from `R-05KGH` and reconcile `R-4TAK1` with `R-650Q4` (reported discards and
  retractions are already in an accepted checkpoint).
- **`R-A70GF`**, **`R-P8XKC`**, **`R-F20D9`**, **`R-67S0N`** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, PR
  02): Remove local queue, `R-89Q4W` gate, local-vs-agent split, and two-sided `/clear` counts; keep non-gating
  in-flight `SendPrompt`/`RetractQueued` settlement (with `before_clear` / `uncertain_before_clear`), immediate send on
  connected Enter (visible refusal when disconnected), single live queue rendering, and escaped leading `/word` on
  retracted prompts returned to the editor.
- **`R-89Q4W`** (retired in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` and recorded in
  `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`, PR 02), plus **`R-DBDAA`**, **`R-51AQN`**,
  **`R-1S9PD`**, **`R-F8PMQ`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, PR 02): Update `Esc` retraction
  (with presented-action guard, repeat filter, and non-clobbering restore), `/clear` host-only discard, 32-attachment
  slot budget on restore, and `PromptDrafts` write on restore.

### Planning checklist of concerns

- **R-3BX7G (supervisor wire):** Yes — adds `QueuedPrompt.id: u64`, `DirectAgentInput::RetractQueued`, and live-only
  queue-sync `DirectAgentOutput` event(s), bumping `PROTOCOL_VERSION` (+1). Opened `crates/farhelm-proto/CONTRACT.md`,
  `crates/farhelm-proto/src/direct_agent/{CONTRACT,INTERNALS}.md`, `crates/farhelm-helm/src/sessions/CONTRACT.md`.
- **R-6D400 (terminal and agent host wire):** No — `agent-host` wire frames and `FORMAT_V2` checkpoint layout stay
  unchanged (`acp::QueuedPrompt` untouched, ephemeral IDs beside `AcpState::queued`). Opened
  `crates/terminal-host/CONTRACT.md`, `crates/terminal-host/SPEC.md`, and `direct_agent/checkpoint.rs`.
- **R-RDJKN (release site and web):** No.
- **R-ZM4W8 (persisted state):** No — no database schema, preference default, or checkpoint format change (persisting
  the existing `FORMAT_V2` checkpoint before reporting `/clear` discard / retraction strengthens durability within
  `FORMAT_V2`).
- **R-QMPWJ (running sessions):** No — `FORMAT_V1` and `FORMAT_V2` checkpoints from older builds restore cleanly with
  fresh monotonic IDs assigned on load.
- **R-C5698 (installer and updater layout):** No.
- **Path-independent concerns:** Wire/format changes (yes, `PROTOCOL_VERSION` bump and pinned JSON shape); restart
  survival (yes — queued ACP prompts now survive app/helm restarts, window resets, disconnects, and supervisor restarts;
  opened `CONTRACT/durability-and-upgrades.md` and `what-survives-what.md`); installer/updater/release site (no); agent
  CLI/terminal output (no); outbound/credentials/trust/destructive (no); per-harness/per-provider branching outside map
  (no).

Execution MUST run the spec-compliance review (`plans/.agents/executing.md`, steps 8 and 11) on every PR that edits a
spec file (PR 01 and PR 02) and on the full stack before delivery. Any rule change not listed above, if it needs the
maintainer, is a block.

## Release note

No release note needed.
