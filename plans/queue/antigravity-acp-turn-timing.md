# Show reply ages and elapsed work in Antigravity (ACP)

## Goal

Give direct-agent sessions (starting with Antigravity (ACP), through the shared protocol-neutral direct-agent stream and
GUI surface) truthful, visually distinct timing across **reply ages**, **elapsed turn time**, **elapsed tool time**, and
**approval wait time**, preserving known timestamps across reattachment and supervisor restarts while omitting
unavailable times and never dating replayed history by load or reconnect time. Ordered
**`(after antigravity-acp-turn-transcript.md)`** so timing decorates the updated turn header, exploration groups, folded
commands, and approval bar.

1. **Four visually distinct timing dimensions (`CONTRACT/direct-agents.md` new rule, `R-F20D9`, `R-SAQ39`, `R-ECEWD`):**
   - **Reply age (recency, per completed reply block — maintainer-confirmed Option A):** Show the relative age of each
     completed visible reply block from its last observed text (`now`, `<1m`, `Nm`, `Nh`, `Nd`, reusing the shared pure
     relative-age bucket helper extracted from `crates/gui/farhelm-gui/src/session_list/age.rs` without copying
     `"Last activity"`), with the exact viewer-local timestamp on hover via `local_time::stamp` and
     `components::with_hover_help` (`R-SAQ39`, `R-J6PT4`, `R-Y3VKS`). Later work (such as a tool call or a background
     command holding the turn open under `R-7SXR6`) never makes an earlier reply block younger. If a reply block's final
     chunk is undated (e.g., from `session/load` or uncheckpointed adoption tail), omit its age and hover timestamp.
   - **Elapsed turn time:** Live ticking (`m:ss` / `h:mm:ss`) while a turn runs (from `TurnStarted.started_at_ms`),
     **frozen on completion** (`finished_at_ms - started_at_ms`) on the turn completion row/header when both endpoints
     are known and `finished_at_ms >= started_at_ms`. Turn time includes approval waits and counts parallel tool work
     once. Omit when either endpoint is missing, `started_at_ms == 0`, `finished < started`, or the turn's continuity
     was lost (an `OutputGap` or a dropped oversized possible answer via `on_gap`, even if the gap notice has trimmed
     out of the bounded transcript). Normal transcript trimming alone never invalidates a known active turn.
   - **Elapsed tool time:** Live ticking (`m:ss` / `h:mm:ss`) while a tool runs (from `ToolCallStarted.started_at_ms`),
     **frozen on completion** (`finished_at_ms - started_at_ms`). Do **not** add an exploration-group stopwatch across
     grouped reads/searches (which would charge idle pauses between reads to exploration); individual tool durations
     remain visible inside an expanded group, while the turn span counts parallel work once. A tool call first reported
     already finished in one `start_tool` call has **unknown** elapsed time (`None`), never `0:00`. Repeated starts for
     an active call never restart its start time; late duplicate finishes never overwrite a frozen duration. Tool
     durations apply to rows present in the bounded transcript (omitted if a tool's start was trimmed away before
     reattach).
   - **Approval wait time:** Live ticking (`waiting m:ss` / `h:mm:ss`) in `ask_bar` while a permission request awaits
     the user (from `PermissionRequest.requested_at_ms`), **frozen on resolution** (`waited m:ss` / `h:mm:ss`, using the
     same colon format as live timers) on the one-line answered/withdrawn record in the transcript
     (`resolved_at_ms - requested_at_ms`, omitted if missing or inverted; a gap withdrawal is local withdrawal, never a
     user's answer).
2. **Clean wire representation & protocol version bump (`R-Y8JWQ`, `R-62WE3`, `R-BHMV9`, `R-MG4R6`, `R-6A50T`):**
   - In `crates/farhelm-proto/src/direct_agent.rs`:
     - Change `DirectAgentOutput::TurnFinished.finished_at_ms` from `u64` to `Option<u64>`
       (`#[serde(default, skip_serializing_if = "Option::is_none")]`) so unavailable/replayed turn finishes are
       represented directly as `None` without magic sentinels or auxiliary validity flags.
     - Add optional live-only Unix-ms observation timestamps
       (`#[serde(default, skip_serializing_if = "Option::is_none")]`):
       - `AssistantTextDelta.observed_at_ms: Option<u64>` (preserved across `Transcript::push`, `fit_event` splitting,
         and adjacent text coalescing — last chunk's observation wins, including clearing to `None` if an undated chunk
         appends to the same block)
       - `ToolCallStarted.started_at_ms: Option<u64>`
       - `ToolCallFinished.finished_at_ms: Option<u64>`
       - `PermissionRequest.requested_at_ms: Option<u64>` (carried in both `PermissionRequested` and
         `DirectAgentSnapshot::pending_permissions`)
       - `PermissionResolved.resolved_at_ms: Option<u64>`
     - Keep `TurnStarted.started_at_ms: u64` and `ActiveTurn.started_at_ms: u64` required and unchanging (`R-650Q4`,
       `R-6A50T`, `R-W4Y0S`), and project the driver's existing `Turn.uncertain` onto `ActiveTurn` in snapshots AND
       signal lost continuity live to attached viewers (even when no literal gap row fits or on a dropped oversized
       possible answer via `on_gap`, keeping a warning-only notification distinct). Preserve `started_at_ms` for
       identity while omitting elapsed time for an uncertain turn through its end (completion, cancellation, or
       supersession — a finish for an uncertain turn emits `finished_at_ms: None` so replay never revives a duration).
       No new frozen driver field is required.
     - **Bump `PROTOCOL_VERSION`** in `crates/farhelm-proto/src/lib.rs` by 1 from `main`'s value (107 -> 108 as of
       planning; adjust past any intervening bump per `.agents/careful-rebase.md` if needed), update pinned version
       tests and `crates/farhelm-proto/src/direct_agent/tests.rs` JSON-shape round-trip tests (present and absent
       timestamps, `R-BXCXR`), record the bump in `spec-lore/crates/farhelm-proto/HISTORY.md`, and if the pre-existing
       `R-CGZ9J` citation warning at `crates/farhelm-proto/src/direct_agent.rs:198` is still present, replace the entire
       `(the session's status while it waits: R-CGZ9J)` aside with
       `(see R-N40W8 for how the viewer presents the request)`.
     - Preserve `R-2G0T3` and `R-7KWMV` encoded byte budgets: sum the encoded sizes of the individual snapshot
       `PermissionRequest` objects across the pending list (including the candidate) on admission and use the same sum
       on restore and re-checkpoint — excluding the enclosing JSON array's brackets and commas (which count only against
       the enclosing `R-7KWMV` message bound, preserving `R-AE47K` adoption of valid format-4 pairs summing to exactly
       256 KiB). Omit optional timestamps across the pending list as needed before refusing an otherwise admissible
       exact permission request for size so consent is never truncated or dropped.
3. **Truthful live-only timestamps & minimal checkpoint `FORMAT_V5 = 5` (`R-AE47K`, `R-HADPJ`, `R-FTVTY`, `R-BEYC2`):**
   - In `crates/farhelm-supervisor/src/direct_agent/runtime.rs`, `driver.rs`, `acp.rs`, and
     `crates/farhelm-supervisor/src/service/core/direct_agents.rs`:
     - Separate wall-clock `now_ms: u64` (needed for `last_activity_ms`, 5 s grace timers under `R-8SQ2T`/`R-650Q4`, and
       live locally dispatched prompts) from `event_time: Option<u64>` passed to driver output/lifecycle handlers.
     - Pass `event_time = None` throughout **`session/load` replay** (`self.loading()`), throughout **uncheckpointed
       agent-host journal tail catch-up** (using `Core::caught_up_with(&info)`, including after `resume_deferred_output`
       if `core.deferred` paused catch-up before `info.end`, because `HostMessage::Output` carries no timestamps under
       `R-BEYC2`), and on **synthetic `Restart` cancellations** (`tidy_carried`). A queued prompt actually dispatched
       live during catch-up still receives its real `TurnStarted.started_at_ms`.
     - Omit both `started_at_ms` and `finished_at_ms` **only** for a call **first** reported already complete. For a
       repeated start of a running call (`R-5B6V2`), keep its original retained start (even if unknown) and record its
       first actual live completion (including one delivered by that repeated start). Never restart a trimmed or undated
       call at the repeat, or let a duplicate completion change a settled result. A start after the call ended is a new
       call under `R-5B6V2`.
   - **Minimal checkpoint `FORMAT_V5 = 5` in `crates/farhelm-supervisor/src/direct_agent/checkpoint.rs`:**
     - Persist **only** `PermissionWait.requested_at_ms: Option<u64>` in `AcpState` (do **not** add
       `CallRef.started_at_ms`; pending requests survive transcript trimming independently via `AcpState.permissions`,
       whereas tool rows live in the bounded transcript).
     - Keep `FORMAT_V1..=FORMAT_V4` readable and adopted forever (`PermissionWait.requested_at_ms` restores as `None`).
     - In `restore_events(format, values)`, whenever `format < FORMAT_V5`, clear `TurnFinished.finished_at_ms = None` on
       restored embedded events in **both** ordinary `transcript` and `set_aside` transcript restoration
       (`checkpoint.rs:513-515`) so synthetic reconnect timestamps written by pre-v5 supervisors can never leak into v5
       displays (including when a failed `session/load` restores the set-aside transcript). Hand-edit expected views in
       `v{2,3,4}/clear-opening.view.json` (and `v{1,2,3,4}/mid-turn.view.json` if projecting `uncertain: bool` onto
       `ActiveTurn` changes `CoreStatus`'s debug print) where the new read semantics require it while keeping all
       `v1..=v4` `.blob` files byte-identical.
     - Check raw JSON presence in `state_fits_format`: refuse `requested_at_ms` on any `permissions` entry (even when
       `null`) under formats 1–4, refuse `open_tools` under format 5 as under formats 3–4, update `is_newer_format`
       (`*format > FORMAT_V5`) and `decode()`.
     - Add permanent `tests/fixtures/direct-agent-checkpoint/v5/` golden blobs adopted against a real host (never
       regenerate v1–v4 blobs), and claim every new `v5` fixture file with an explicit `[[owns]]` entry in
       `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`.
     - Note the existing orderly-stop limit (`R-4TAK1`): the supervisor takes no final checkpoint on orderly stop, so
       uncheckpointed observations may disappear on rebuild, never redated.
4. **GUI clock discipline, shared formatters, approval identity, copy, and accessibility (`R-S3PJN`, `R-K1HWE`,
   `R-N40W8`, `R-9AFFA`, `R-NZ6AQ`, `R-Z6HX9`, `R-R6TZG`, `R-SAQ39`, `R-ECEWD`):**
   - **Shared formatters (no unclaimed file in `mixed` `crates/gui/farhelm-gui/src/`):**
     - Reuse `crates/gui/farhelm-gui/src/session_list/age.rs` (`age::seconds` + expose a pure relative-bucket helper
       preserving exact edges `now`, `<1m`, `Nm`, `Nh`, `Nd`, future -> `now`, broken viewer clock `<= epoch` -> omit,
       without copying `"Last activity"`).
     - Consolidate `hosts/progress.rs::clock(Duration)` and `direct_agent/view.rs::elapsed` into one shared `m:ss` /
       `h:mm:ss` helper under `crates/gui/farhelm-gui/src/components/` (owned by `components`, which both `hosts` and
       `direct_agent` already depend on). Guard `started_at_ms == 0`, broken viewer clock (`<= epoch`), and negative
       frozen spans (`finished < started` -> omit; live skew clamps to `0:00`).
     - Format hover exact times via `local_time::stamp` (converting ms to whole Unix seconds, reading viewer zone once
       per draw, `R-Y3VKS`/`R-Z07QC`/`R-J6PT4`) and `components::with_hover_help` (`R-7WYCK`, `R-2PSBB`).
   - **Single switching clock handle (`R-S3PJN`, `R-43P5B`, `R-6JJR1`):** Hold **one** `ticker::Clock` handle at a time
     on `DirectAgentView`: `ticker::every_second(cx)` while any live duration is shown (refreshing both 1 s counters and
     any visible reply ages), else `ticker::clock(cx)` (30 s) while at least one timestamped reply is rendered, else
     `None` (and always `None` when retired). Never hold two concurrent clock handles on one view.
   - **Approval guard & pick preservation (`R-N40W8`, `R-K1HWE` — landed in PR 1):** Compare `PermissionRequest` in
     `RenderedAsk` by content excluding `requested_at_ms` (`same_ask_content`) everywhere the GUI releases, validates,
     redraws, or carries over `pick`, starting in **PR 1** (as soon as `requested_at_ms` is added to
     `PermissionRequest`), so live wait ticks never restart the 400 ms `ASK_GUARD` and a reconnect changing
     `requested_at_ms` from `Some(T)` to `None` restarts the guard (new connection) while preserving the user's
     highlighted `pick` (never resetting Reject back to Allow).
   - **Zero cache churn, honest copy, and accessible timing (`R-9AFFA`, `R-NZ6AQ`, `R-Z6HX9`, `R-R6TZG`):** Render live
     reply ages and live ticking durations outside `RowCache` without bumping `Transcript::generation`, so ticks never
     clear selection or shift row identity. Keep timing metadata on the stable row so `copy_selection` copies the
     displayed visible row text and stats including visible timing (excluding gutter and hover-only text). Keep ticking
     values out of per-second live announcements while exposing **each timing kind and its current displayed value** on
     demand to assistive technology — including live approval waits and elapsed turn/tool durations, relative reply
     ages, frozen durations, and exact local reply times (`R-R6TZG`).

**Explicitly out of scope:**

- Exploration-group stopwatches (explicitly dropped so pauses between reads aren't charged to exploration).
- Persisting `CallRef.started_at_ms` or adding an active-tools list to `DirectAgentSnapshot` (explicitly dropped).
- Changing `agent-host` or `terminal-host` wire protocols (`R-BEYC2`, `R-D5JYH`).
- Voice layout, pinned subagent rows, or editing `website/src/content/docs/`.

**Acceptance criteria:**

- All four timing dimensions render cleanly and distinctly across live work, completed turns, reattachments, supervisor
  restarts, `session/load` replays, uncheckpointed adoption tails, and missing/skewed clocks.
- All spec edits listed in `## Spec compliance` (`### Must change`) land in the PR whose code makes the edit true, with
  `python3 -B scripts/spec-for check` clean.
- Automated tests cover: proto JSON shape (present/absent) + `PROTOCOL_VERSION` bump; PR 1 GUI `RenderedAsk` `pick`
  preservation across `Some(T) -> None` reconnect (with Reject highlighted and Allow first, plus option-reorder negative
  control); paired snapshots with identical trimmed suffixes omitting the original `TurnStarted` row (continuous vs.
  lost continuity after trimmed gap) and a dropped oversized possible answer vs. warning-only notification;
  adoption-tail `None` timestamps (including deferred re-reads, frame boundaries straddling the frontier per `R-00SKY`,
  and a live queued prompt dispatched during catch-up); v5 real-host adoption + v1..=v4 adoption clearing pre-v5
  `TurnFinished.finished_at_ms` in both ordinary and set-aside transcripts (including failed load restoring set-aside
  transcript) and rejecting raw `requested_at_ms` under formats 1–4; multi-block replies separated by tools (`R-7SXR6`),
  coalesced text ending undated, first-report-complete tool omitting `0:00`, repeated start of a running call keeping
  its start and recording its first live completion (`R-5B6V2`), synthetic `Restart` cancellation omitting duration,
  aggregate pending-request byte-budget precedence across multiple requests (`R-2G0T3`, including adopting and
  re-checkpointing a format-4 pair whose individual request objects sum to exactly 256 KiB); GUI `advance_clock` +
  `local_time::pin` tests for single switching clock (seconds, age-only, empty, and retired in an inactive window),
  selection stability + copy consistency across ticks, and on-demand assistive-tech reading of **live waiting/elapsed
  values** as well as frozen durations and exact local reply times without per-second live announcements.
- GUI goldens updated via `scripts/check-gui-goldens.py --update` and `scripts/gui-goldens.py publish` if rendered
  golden scenes intentionally change.
- Final PR removes the covered entry from `TODO.md` and adds changelog fragment(s) under `releasing/changelog.d/`.
- Delivery report states what the plan learned and recommends how much of `efforts/direct-agent-experience.md` to take
  on next (or stopping).

## Decisions already made

- **Verbatim TODO entry:**
  > **Show reply ages and elapsed work in Antigravity (ACP).** Distinguish time since a reply from time spent on the
  > turn, a tool and an outstanding approval. Keep the times meaningful across reattachment and missing history. Effort:
  > `efforts/direct-agent-experience.md`.
- **Queue ordering (settled):** `(after antigravity-acp-turn-transcript.md)`.
- **Reply-age boundary & new product rule (maintainer decision — Option A):** Age each completed visible reply block
  from its last observed text, with that instant in the viewer's local time on hover; later work never makes an earlier
  reply younger. Record as a new maintainer-confirmed rule in `CONTRACT/direct-agents.md` (`R-SMCM7`).
- **Wire representation for `TurnFinished.finished_at_ms` (maintainer decision):** Make
  `TurnFinished.finished_at_ms: Option<u64>` and bump `PROTOCOL_VERSION` cleanly (`R-Y8JWQ`, `R-62WE3`, `R-BHMV9`),
  while clearing pre-v5 checkpointed `TurnFinished.finished_at_ms` to `None` in `checkpoint.rs::restore_events` so
  legacy synthetic finishes cannot leak into display.
- **Frozen duration format (maintainer decision):** Use `m:ss` / `h:mm:ss` for both live and frozen durations (one
  shared formatter).
- **Trimmed running tool scope (maintainer decision):** Preserve tool durations for rows in the bounded transcript and
  omit if a tool's start was trimmed away before reattach (minimal checkpoint format 5 with only
  `PermissionWait.requested_at_ms`).
- **Review gate (maintainer decision):** Single fresh-context reviewer on Opus 5.5 at high effort.
- **Execution mode (settled default):** No-workhorse mode.
- **Release note (maintainer decision):** `No release note needed.`

## Implementation outline and requirement sources

**Requirement sources:**

- **Maintainer request & settled decisions:** Verbatim TODO entry; `efforts/direct-agent-experience.md`; all maintainer
  decisions from the planning questions page recorded above.
- **Binding repository constraints:** `INTERNALS.md` (`R-K9N6P`, `R-Y8JWQ`, `R-48XTJ`, `R-SMCM7`, `R-KT45S`),
  `CONTRACT/direct-agents.md` (new timing rule + `R-P2FZ3`, `R-N40W8`, `R-Z6HX9`, `R-TVR0D`, `R-RRTQ6`, `R-VVYHG`,
  `R-0HQSX`), `CONTRACT/harness-antigravity.md` (`R-7SXR6`), `CONTRACT/durability-and-upgrades.md` (`R-5519D`,
  `R-4EKRW`, `R-T1RQ1`, `R-HECB1`, `R-JS9B1`, `R-5V0X2`, `R-FZ8NX`, `R-W79B6`), `CONTRACT/session-status-row.md`
  (`R-ECEWD`, `R-7X9TB`), `CONTRACT/keyboard-focus.md` (`R-R6TZG`), `SHARED/running-sessions.md` (`R-A2BX8`, `R-SNEXS`),
  `crates/agent-host/CONTRACT.md` (`R-BEYC2`, `R-D5JYH`), `crates/farhelm-proto/CONTRACT.md` (`R-GHG95`, `R-BHMV9`,
  `R-62WE3`, `R-5MTN3`), `crates/farhelm-proto/src/direct_agent/{CONTRACT,INTERNALS}.md` (`R-MG4R6`, `R-6A50T`,
  `R-5B6V2`, `R-W3HK1`, `R-7KWMV`, `R-BXCXR`), `crates/farhelm-supervisor/src/direct_agent/{CONTRACT,INTERNALS}.md`
  (`R-AE47K`, `R-HADPJ`, `R-FTVTY`, `R-2G0T3`, `R-4TAK1`, `R-650Q4`),
  `crates/gui/farhelm-gui/src/components/CONTRACT.md` (`R-S3PJN`, `R-43P5B`, `R-6JJR1`, `R-SAQ39`, `R-J6PT4`,
  `R-Y3VKS`), `crates/gui/farhelm-gui/src/direct_agent/{CONTRACT,INTERNALS}.md` (`R-F20D9`, `R-K1HWE`, `R-9AFFA`,
  `R-NZ6AQ`).
- **Planner-proposed choices:** Clear pre-v5 `TurnFinished.finished_at_ms` inside `checkpoint.rs::restore_events` using
  the header format number; drop the exploration-group stopwatch; place the consolidated `m:ss`/`h:mm:ss` duration
  helper inside `crates/gui/farhelm-gui/src/components/` rather than creating an unclaimed file in `mixed`
  `crates/gui/farhelm-gui/src/`.

**Documented contracts & cross-harness adaptability (`R-K9N6P`, `R-48XTJ`):**

- **ACP v1:** Before PR 1, check the landed `## Interface audit findings` in `efforts/direct-agent-experience.md` and
  the cited ACP v1 contracts (`https://agentclientprotocol.com/protocol/v1/prompt-turn`, `tool-calls`, `session-setup`)
  for the targeted Antigravity CLI version and ACP mode, including negotiated load support, prompt and update
  boundaries, tool identity and completion, and permission requests. Use only supported observations; leave any
  unresolved dependency out or wait for its resolution; do not extend unverified assumptions about mid-turn prompts,
  Guarded, or bypass detection. Time the existing Farhelm events from live supervisor observations only (omitting
  timestamps on `session/load`, uncheckpointed adoption tail, and synthetic closes) and never rely on a vendor timestamp
  or parse free text.
- **Codex `app-server` (`https://developers.openai.com/codex/app-server/`):** Would require independent contract
  verification for any native item/turn timestamp units and replay boundaries before emitting native timestamps; threads
  outliving a delegation call keep parent turn timing separate from child lifetime.
- **Claude Agent SDK (`https://code.claude.com/docs/en/agent-sdk/typescript`):** Would require independent contract
  verification for message/task boundaries; tasks reporting progress without a new assistant message advance live turn
  and tool durations without stamping a reply age until reply text arrives. Neither Codex nor Claude integration code
  changes here.

**Existing mechanisms reused:**

- `crates/farhelm-supervisor/src/direct_agent/checkpoint.rs` format-ladder and raw-JSON `state_fits_format` machinery;
  `Core::caught_up_with` adoption boundary; `crates/gui/farhelm-gui/src/session_list/age.rs` (`age::seconds` and bucket
  thresholds); `crates/gui/farhelm-gui/src/hosts/progress.rs::clock` + `direct_agent/view.rs::elapsed` (consolidated
  under `components/`); `crates/gui/farhelm-gui/src/local_time.rs` (`stamp`, `pin`);
  `crates/gui/farhelm-gui/src/ticker.rs` (`clock`, `every_second`, `wall_now`); `components::with_hover_help`.

**Planned PR stack (3 PRs):**

- **PR 1 (`plan/antigravity-acp-turn-timing/01-wire-and-checkpoint-v5`):**
  `feat(direct-agent): record live-only turn, reply, tool and approval timestamps` — update
  `crates/farhelm-proto/src/direct_agent.rs` (`TurnFinished.finished_at_ms: Option<u64>`, optional live-only timestamps
  on `AssistantTextDelta`, `ToolCallStarted`, `ToolCallFinished`, `PermissionRequest`, `PermissionResolved`, and
  `ActiveTurn` lost-continuity flag + live continuity-loss signaling; replace the entire aside at `direct_agent.rs:198`
  with `(see R-N40W8 for how the viewer presents the request)` if still present), bump `PROTOCOL_VERSION` in
  `crates/farhelm-proto/src/lib.rs` (and add the missing pre-existing `"R-J2P84"` pin to
  `crates/farhelm-proto/CONTRACT.md`'s `implements_rules` if not yet pinned), separate `now_ms` vs
  `event_time: Option<u64>` across `runtime.rs`, `driver.rs`, `acp.rs`, `transcript.rs`, and
  `service/core/direct_agents.rs` (`tidy_carried`), enforce aggregate `R-2G0T3` byte-budget precedence (summing
  individual encoded snapshot request objects on admission, restore, and re-checkpoint without array punctuation,
  omitting optional request times across the pending list before cancelling an otherwise admissible exact request), add
  minimal checkpoint `FORMAT_V5 = 5` (`PermissionWait.requested_at_ms` only, clearing pre-v5
  `TurnFinished.finished_at_ms` in both ordinary and `set_aside` transcript restoration, hand-editing
  `v{2,3,4}/clear-opening.view.json` and `v{1,2,3,4}/mid-turn.view.json` expected views while keeping `.blob` files
  byte-identical, adding permanent `v5/` goldens adopted against a real host and explicit `[[owns]]` entries in
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`), update GUI/test constructors AND introduce
  `same_ask_content` (excluding only `requested_at_ms`) everywhere the GUI releases, validates, redraws, or carries over
  `RenderedAsk::pick` (with a `Some(T) -> None` reconnect test preserving a highlighted second choice under `R-K1HWE`),
  and update specs (`R-MG4R6`, `R-6A50T`, `R-AE47K`, `R-ZE9PQ`, `R-2G0T3`, plus proto and supervisor `HISTORY.md`).
- **PR 2 (`plan/antigravity-acp-turn-timing/02-shared-formatters-and-model`):**
  `feat(gui): track direct-agent reply, turn, tool and approval times` — consolidate `m:ss`/`h:mm:ss` duration helper
  into `components/` (updating `hosts/progress.rs` and `direct_agent/view.rs`), expose pure relative-age bucket helper
  from `session_list/age.rs`, retain timestamps, active-turn uncertainty, and frozen durations in
  `direct_agent/transcript.rs` (handling multi-block replies, coalescing, skew, gaps/trimmed-gap uncertainty, repeated
  starts carrying first live finish, and missing endpoints), with thorough unit tests.
- **PR 3 (`plan/antigravity-acp-turn-timing/03-timing-display`):**
  `feat(gui): show reply ages and elapsed work in direct-agent sessions` — render reply ages (with `local_time::stamp`
  hover via `components::with_hover_help`), live and frozen turn/tool/approval durations at draw time outside `RowCache`
  (preserving `Transcript::generation` and selection while keeping `copy_selection` consistent), single switching
  `ticker::Clock` handle (`R-S3PJN`, `R-6JJR1`), on-demand assistive-tech exposure of each timing kind and its current
  displayed value including live waits and elapsed work without per-second announcements (`R-R6TZG`), spec updates (new
  `CONTRACT/direct-agents.md` timing rule + `spec-lore/HISTORY.md` `R-SMCM7` entry, `R-F20D9`, `R-SAQ39`, `R-6JJR1`,
  `R-9AFFA`, `R-NZ6AQ`), GUI tests (`advance_clock` + `local_time::pin`, including guard stability across live ticks),
  GUI goldens if scenes change, changelog fragment(s), and removal of the covered entry from `TODO.md`.

## Scope reassessment

Before implementing any substantial departure from the outline (for example, adding a new active-tools snapshot
projection, adding a second clock handle, or inventing a custom time/zone formatter), run a fresh-context review at the
executing session's own model and effort with this exact charter:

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

Supply the original request, settled decisions, outline, current diff, and proposed departure.

## Checkout and resume protocol

1. Confirm that the nearest Git worktree or jj workspace containing the working directory is a checkout of
   `scode/farhelm` (matching any remote's host, owner, and name). If not, stop immediately without writing anything.
   Every repository file path in this plan is relative to the checkout the executing session runs in.
2. Follow `plans/.agents/executing.md` and `plans/.agents/outside-files.md`: resolve the plan's record with
   `cargo xtask records path plan/antigravity-acp-turn-timing` and invoke `agent-resumeable` on `log.md` in that record
   directory. If `log.md` or open `plan/antigravity-acp-turn-timing/*` PRs exist, complete the mandatory resume check
   (`plans/.agents/executing.md`, step 7) before proceeding.

## Execution mode and delegation

No-workhorse mode (explicitly settled for this run). Do not send any unit of your own decomposition to a weaker model or
a lower effort than your own, and never invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` (stop
`scode-galaxy-brain` if already active). Same-model, same-effort sub-agents are allowed at your judgment (using separate
worktrees/jj workspaces when concurrent edits could conflict; you own `jjstack` and every PR). The mandatory checks in
`plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads, spec-compliance review, and final holistic
user-facing text review) are exempt and run per those rules. Use `$scode-harness-shellout` for any model unavailable
natively.

## PR discipline and stack rules

- Stay on the step-6 base (`main@origin`, or this plan's own open PRs on resume); never rebase onto `main@origin`
  mid-stack or before delivery (`plans/.agents/executing.md`, steps 6, 8, and 11).
- Use `jjstack` with bookmarks `plan/antigravity-acp-turn-timing/<nn>-<short-name>`. Draft PRs only; never mark ready,
  never merge. Restructure earlier PRs instead of stacking fixups on top.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", and "Tests and validation" (plus
  `.agents/test-evidence.md`, `.agents/validation.md`, `.agents/test-authoring.md`, and
  `python -B scripts/check-test-sleeps.py` for changed Rust tests).
- Never edit `plans/` or `website/src/content/docs/` (optional factual gotcha note in `website/docs-notes.d/` only if
  needed). Remove the covered entry from `TODO.md` in the final PR and never pre-file new effort TODOs.

## Review gate

Before finishing each PR, run a fresh-context review as an explicit demand on **Opus 5.5 at high effort** (natively if
available, otherwise via `$scode-harness-shellout`; do not substitute another model or effort). Provide the checkout
root, commit range/bookmark, and a findings file path in your scratch directory, with this complete charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address findings before running step 8's spec-compliance review (`plans/.agents/executing.md`, step 8).

## Resource watchdog

Right after the resume protocol and before any delegation, start `scode-build-goal`'s `scripts/watchdog` (resolved via
`realpath` at run time) with status file `farhelm-plan-antigravity-acp-turn-timing-watchdog.json` in the parent
directory of the executing checkout (never inside the `plan/antigravity-acp-turn-timing` record directory). Watch the
executing checkout root, `$HOME`, `/tmp`, the status file's parent directory, and your scratch directory (plus any
worktree filesystem) at 60-second intervals with default alert levels, verifying delivery on throwaway scratch files
first, using Claude Code Monitor / Codex `skillette-codex-wake-on-exit` (or the documented plain-background fallback),
running `watchdog check` before launches and at natural boundaries, acting on alerts/failures, and stopping owned
monitors at close.

## Decision logging and unattended fallback

Log consequential choices in `log.md` with a `DECISION` label and alternatives considered.

This run is unattended: never ask the maintainer anything in conversation, not even an optional question or offer
(`plans/AGENTS.md`, "Unattended means no questions"). Decide routine forks within scope and log them as `DECISION`. Any
material scope change, weakened guarantee, or unlisted rule change requiring the maintainer is a block via
`plans/.agents/executing.md`, step 10. Things to know and possible follow-ups go into the delivery report.

## Done criterion

Every PR in the stack exists as a draft PR on `scode/farhelm`, has passed its Opus 5.5 high review gate, required
validation checks, whole-stack spec-compliance review, and final holistic user-facing text review
(`.agents/user-facing-text-review.md`), and satisfies the latest `## Decisions` entry (if any). Delivering the report —
including what the plan learned and a recommendation on how much of `efforts/direct-agent-experience.md` to take on next
(or stopping) — is the executor's closing step (`plans/.agents/executing.md`, step 11).

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

### Must honor

- `INTERNALS.md`: `R-K9N6P` (documented interfaces only; live supervisor observation only; no invented timestamps),
  `R-Y8JWQ` (make the clean wire design first, then bump `PROTOCOL_VERSION`), `R-48XTJ` (protocol-neutral shared code),
  `R-SMCM7`, `R-KT45S`, `R-QDBET`, `R-5HAG9`, `R-7NVTN`.
- `CONTRACT/global.md`: `R-Y06B7`, `R-D81RN`, `R-GQR9N`, `R-BN9KY`, `R-569FE`, `R-B9WN9`.
- `CONTRACT/direct-agents.md`: `R-P2FZ3`, `R-0STE1`, `R-N40W8` (400 ms guard and exact request untouched by wait ticks),
  `R-Z6HX9`, `R-TVR0D`, `R-Q52B9`, `R-RRTQ6`, `R-VVYHG`, `R-0HQSX`.
- `CONTRACT/harness-antigravity.md`: `R-7SXR6`, `R-CGZ9J`, `R-C30Z4`, `R-JE2Q9`.
- `CONTRACT/durability-and-upgrades.md`: `R-5519D`, `R-4EKRW`, `R-T1RQ1`, `R-5CS5T`, `R-X1JQC`, `R-0776A`, `R-7H7DZ`,
  `R-HECB1`, `R-JS9B1`, `R-5V0X2`, `R-FZ8NX`, `R-7J8AC`, `R-W79B6`, `R-Q1FGJ`, `R-JPMV3`.
- `CONTRACT/desktop-chrome-and-ui.md`: `R-7WYCK`, `R-4J7VJ`, `R-2PSBB`, `R-RKT1Z`, `R-3WZ1J`, `R-KBCWJ`, `R-XJFST`.
- `CONTRACT/session-view.md`: `R-RSRBF`, `R-WHJ9X`, `R-58N4A`, `R-48MNQ`, `R-F7DP1`, `R-HD5JQ`.
- `CONTRACT/session-status-row.md`: `R-ECEWD`, `R-7X9TB` (keep `session_list::age` buckets, future-reads-`now`, and
  broken-clock omission exact when extracting the pure helper).
- `CONTRACT/keyboard-focus.md`: `R-R6TZG` (expose each timing kind and its current displayed value — including live
  waits and elapsed work, relative reply ages, frozen durations, and exact local reply times — to assistive tech on
  demand without per-second live announcements).
- `SHARED/running-sessions.md`: `R-A2BX8`, `R-ZD671`, `R-SNEXS`, `R-V6CP2`, `R-6TQQR`.
- `crates/agent-host/CONTRACT.md` & `crates/terminal-host/{CONTRACT,SPEC}.md`: `R-02TNB`, `R-00SKY`, `R-7ZG3F`,
  `R-BEYC2`, `R-D5JYH`, `R-66XZH`, `R-906SP`, `R-57NB0` (host protocols untouched).
- `crates/farhelm-proto/CONTRACT.md` & `crates/farhelm-proto/src/direct_agent/{CONTRACT,INTERNALS}.md`: `R-5MTN3`,
  `R-AF6SM`, `R-KMQPJ`, `R-GHG95`, `R-BHMV9`, `R-62WE3`, `R-1RGP7`, `R-5T2HF`, `R-0QZ1T`, `R-5B6V2`, `R-W3HK1`,
  `R-77XBE`, `R-7KWMV`, `R-MQ6EB`, `R-BGGMT`, `R-BXCXR`, plus `CONTRACT/agent-cli-environments.md` `R-J2P84`.
- `crates/farhelm-supervisor/src/direct_agent/{CONTRACT,INTERNALS}.md`: `R-HADPJ`, `R-FTVTY`, `R-PS4ZX`, `R-650Q4`,
  `R-A6JEC`, `R-BWGME`, `R-N0Z5E`, `R-HCKBW`, `R-S4ME6`, `R-4TAK1`, `R-CR9TC`.
- `crates/gui/farhelm-gui/src/components/CONTRACT.md`: `R-S3PJN` (one clock handle per view), `R-43P5B`, `R-SCPF4`,
  `R-7SK9F`, `R-Z07QC`, `R-RQR6E`, `R-Z8AEY`, `R-FAKFJ`, `R-Y3VKS`, `R-J6PT4`, `R-ZXHK1`.
- `crates/gui/farhelm-gui/src/direct_agent/{CONTRACT,INTERNALS}.md`: `R-CZFGC`, `R-48NJ4`, `R-67S0N`, `R-XJGTX`,
  `R-K1HWE` (compare `RenderedAsk` via `same_ask_content` excluding `requested_at_ms` starting in PR 1), `R-W4Y0S`,
  `R-Q76YA`, `R-NFHM0`.

### Must change

1. **New timing rule in `CONTRACT/direct-agents.md`** (mint a new rule ID with `scripts/spec-for new-id` in PR 3) —
   _confirmed with the maintainer (Option A: per completed visible reply block; `m:ss`/`h:mm:ss` live and frozen;
   bounded tool scope)_:
   - Current text: No current rule.
   - Planned new text (summary + detail, preserving the maintainer-confirmed Option A text and keeping decision-changing
     conditions visible in the summary):
     `Show the age of each completed visible reply block from its last observed text, with that instant in the viewer's local time on hover; later work never makes an earlier reply younger. Show elapsed turn, tool, and pending approval time separately, freezing each known span when it ends (turn time includes waits and counts overlapping work once), preserving known times on reattachment, omitting unknown times, and never dating old output by replay, recovery, or display time. Use the session age buckets and m:ss or h:mm:ss for both running and frozen spans. Show individual tool times inside expanded groups, with no group timer. Expose current values and exact reply times on demand to assistive technology without announcing each tick. Omit spans with lost continuity, unavailable starts, inverted completion times or tools first seen complete. Trimming a row alone never invalidates a retained start. For clock skew and unusable clocks follow the timing detail.`
     Detail covers undated final reply chunks clearing block age/hover, continuous active turns and pending approvals
     keeping their known starts even if their original rows have trimmed away, `R-ECEWD` thresholds for replies only,
     future reads `now` / live skew clamps to `0:00`, unusable-clock omission, `started_at_ms == 0` unknown, individual
     tool times inside expanded groups (no exploration-group stopwatch), gap withdrawal distinct from a user's answer,
     `R-SAQ39` local-time hover, and `R-R6TZG` on-demand assistive-tech exposure (reading current displayed values
     including live waits and elapsed work without per-second announcements). Record the maintainer confirmation in
     `spec-lore/HISTORY.md` under `R-SMCM7`.
2. **`R-MG4R6`** & **`R-6A50T`** (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`, PR 1) — _follows directly from PR
   1's wire change and maintainer decisions_:
   - Current text: `R-MG4R6` lists direct-agent stream vocabulary without event timestamps or live turn-continuity-loss
     signaling; `R-6A50T` covers catch-up snapshots and `TurnStarted.started_at_ms` without active-turn uncertainty,
     permission-wait timestamps, replay/tail omission, or excluding a live-only continuity-loss variant from
     `snapshot.transcript`.
   - Planned new text (keeping both summaries concise within `crates/farhelm-proto/src/direct_agent/CONTRACT.md`'s
     2,560-byte `## Summary` budget): Update `R-MG4R6` summary and detail so optional reply, tool, permission, and
     turn-finish times are live observation Unix ms only (absent/`None` means unknown; never dated by load replay,
     adoption tail, synthetic close, or viewer receipt; last text observation wins on a reply block even when undated;
     tools first seen complete have no measured span; repeated starts of a running call keep their retained start and
     can supply its first live finish per `R-5B6V2`; duplicates never revise a settled span; finishes across lost turn
     continuity supply no elapsed endpoint; request timing is display metadata outside approval identity); and include
     the live turn-continuity-loss signal in the protocol-neutral stream vocabulary (covering any new live-only
     `DirectAgentOutput` variant under `R-BXCXR`). Update `R-6A50T` summary and detail so the snapshot carries
     active-turn start AND uncertainty (reporting lost continuity even if the gap notice fell outside retained history,
     and reporting it live to attached viewers — refusing any live-only continuity-loss variant inside
     `DirectAgentSnapshot.transcript` in both `R-6A50T` and `DirectAgentOutput::validate` alongside `PhaseChanged` and
     `QueueUpdated`), `pending_permissions[].requested_at_ms` survives checkpoints and reattachments **when space
     permits** (absent from pre-v5 checkpoints or uncheckpointed tail; omitted before displacing any admissible exact
     permission request at the `R-2G0T3` individual-object sum limit), and neither `session/load` nor uncheckpointed
     adoption tail stamps load/reconnect time onto old events (retaining known v5 checkpoint times while clearing pre-v5
     `TurnFinished.finished_at_ms: None`; a prompt actually dispatched live during catch-up starts a new live turn).
     Record the `PROTOCOL_VERSION` bump in `spec-lore/crates/farhelm-proto/HISTORY.md`.
3. **`R-AE47K`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 1) — _follows directly from minimal
   checkpoint format 5 (confirmed with maintainer: `PermissionWait.requested_at_ms` only)_:
   - Current detail: `Format 4 is what this build writes...`
   - Planned new text: Prepend Format 5 paragraph stating Format 5 is what this build writes, extending Format 4 with
     optional `requested_at_ms` on `AcpState`'s `permissions` entries (`PermissionWait`), refusing raw `requested_at_ms`
     presence (even when `null`) under formats 1–4 and refusing `open_tools` under formats 3–5 (`R-HADPJ`), restoring
     formats 1–4 with `requested_at_ms = None` and clearing pre-v5 embedded `TurnFinished.finished_at_ms` to `None` on
     restore in both ordinary and `set_aside` transcripts (`R-FTVTY`). Update Format 4 to "Format 4 is still read and
     adopted.", add `[[owns]]` entries for every new `v5/` golden fixture (hand-editing
     `v{2,3,4}/clear-opening.view.json` and `v{1,2,3,4}/mid-turn.view.json` expected views while keeping `.blob` files
     byte-identical), and record Format 5 in `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`.
4. **`R-ZE9PQ`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 1) — _follows directly from gap-omission
   continuity across trimmed transcripts_:
   - Current text: Covers snapshot + `ReplayComplete` + live events without propagating lost turn continuity across a
     trimmed gap or dropped oversized possible answer.
   - Planned new text: Add to summary and detail that viewers learn when lost output makes the open turn uncertain, live
     and on attach even if the transcript no longer shows the loss (including a dropped oversized possible answer via
     `on_gap`, distinct from warning-only notifications; if signaled via a live-only `DirectAgentOutput` variant, list
     it alongside `PhaseChanged` and `QueueUpdated` as live-only), keeping the turn's original start for identity and
     omitting elapsed time for that turn through its end.
5. **`R-2G0T3`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 1) — _follows directly from preserving
   exact approval content over optional display timing_:
   - Current text: Caps pending permissions at 256 KiB as encoded and cancels any request past the limit.
   - Planned new text: Append to summary `Omit optional times before refusing an otherwise admissible request for size.`
     and insert in detail before the over-budget cancellation that on admission, restore, and re-checkpoint the 256 KiB
     limit applies to the sum of the encoded sizes of the individual snapshot `PermissionRequest` objects across the
     pending list (excluding enclosing array delimiters/commas, which count only against the enclosing `R-7KWMV` message
     bound), omitting optional timing across the list as needed when exact requests fit without optional times (timing
     never changes action, options, or answer target).
6. **`R-F20D9`** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, PR 3) — _follows directly from PR 3 and the new
   product timing rule_:
   - Current text: Describes turn header, tool drawers, and answered ask one-liners without reply ages or elapsed
     durations.
   - Planned new text: Reconcile on top of `antigravity-acp-turn-transcript.md`'s landed wording to add per-block reply
     ages with `local_time::stamp` hover, live/frozen `m:ss`/`h:mm:ss` turn/tool/approval durations (omitted when
     unavailable/inverted/trimmed/gap/first-report-complete; no exploration-group stopwatch), single switching 1s/30s
     clock, and on-demand assistive-tech timing exposure.
7. **`R-SAQ39`** (`crates/gui/farhelm-gui/src/components/CONTRACT.md`, PR 3) — _follows directly from adding local-time
   hover on replies_:
   - Current detail: Lists existing surfaces using `local_time.rs`.
   - Planned new text: Add `a directly integrated agent's reply timestamp hover` to `The surfaces:` inventory in detail.
8. **`R-6JJR1`** (`crates/gui/farhelm-gui/src/components/CONTRACT.md`, PR 3) — _follows directly from the single
   switching clock handle (`R-S3PJN`, `R-43P5B`)_:
   - Current summary: `Age text is refreshed by one shared 30-second clock, in every window, under any motion setting.`
   - Planned new text: Update summary and detail to state that age text uses the shared 30-second clock unless the same
     view also shows a live seconds count, in which case the shared one-second clock refreshes both (switching back to
     the 30-second clock when the last count goes, in inactive windows and under any motion setting).
9. **`R-9AFFA`** & **`R-NZ6AQ`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, PR 3) — _follows directly from
   render-time timing without `RowCache` churn_:
   - Current text: `R-9AFFA` says every visible change bumps `Transcript::generation`; `R-NZ6AQ` copies `shown_text` +
     `row.stat` without distinguishing render-time timing.
   - Planned new text: Clarify in `R-9AFFA` that render-time clock ticks redraw visible ages/durations without bumping
     `Transcript::generation`, changing row identity, or clearing selection; clarify in `R-NZ6AQ` that timing metadata
     stays on the stable row and `copy_selection` copies the displayed visible row text and stats including visible
     timing (excluding gutter and hover-only text).

### Concern answers

- `R-3BX7G` (supervisor wire): Yes — changes `TurnFinished.finished_at_ms` to `Option<u64>`, adds optional live-only
  timestamps on `DirectAgentOutput` and `PermissionRequest`, projects active-turn uncertainty, and bumps
  `PROTOCOL_VERSION` cleanly (`R-Y8JWQ`, `R-62WE3`, `R-BHMV9`). Opened `crates/farhelm-proto/CONTRACT.md`,
  `crates/farhelm-proto/src/direct_agent/{CONTRACT,INTERNALS}.md`, `crates/farhelm-proto/src/{grid,launch}/CONTRACT.md`,
  `crates/SHARED/{agent-relay,agent-credentials}.md`, `CONTRACT/durability-and-upgrades.md`,
  `crates/farhelm-helm/src/sessions/CONTRACT.md`, `crates/gui/farhelm-gui/src/direct_agent/{CONTRACT,INTERNALS}.md`.
- `R-6D400` (terminal/agent host wire, adoption/replay, stored checkpoints): Yes — adds checkpoint `FORMAT_V5 = 5` with
  permanent `v5/` goldens while keeping `v1..=v4` readable forever (`R-AE47K`, `R-HADPJ`) and leaving `agent-host` /
  `terminal-host` wire protocols untouched (`R-BEYC2`, `R-D5JYH`). Opened `crates/terminal-host/{CONTRACT,SPEC}.md`,
  `crates/agent-host/CONTRACT.md`, `crates/farhelm-supervisor/src/hosts/CONTRACT.md`,
  `crates/farhelm-terminal-emulator/CONTRACT.md`, `SHARED/running-sessions.md`, `CONTRACT/durability-and-upgrades.md`,
  `crates/farhelm-supervisor/src/direct_agent/{CONTRACT,INTERNALS}.md`.
- `R-RDJKN` (release site / web / feedback): No.
- `R-ZM4W8` (persisted state / restart survival): Yes — checkpoint `FORMAT_V5 = 5` persists
  `PermissionWait.requested_at_ms`, clears pre-v5 `TurnFinished.finished_at_ms` on restore, and changes no SQLite
  schemas or preferences. Opened `crates/farhelm-helm/src/store/CONTRACT.md`,
  `crates/farhelm-supervisor/src/store/CONTRACT.md`, `CONTRACT/settings-and-preferences.md`,
  `CONTRACT/durability-and-upgrades.md`, and `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`.
- `R-QMPWJ` (running sessions from older farhelm / resumed conversations): Yes — running hosts hand back `v1..=v4`
  checkpoints adopted cleanly with `None` timestamps and cleared legacy finish timestamps; newer `v5` checkpoints are
  left alone by older supervisors (`R-HADPJ`). Opened `SHARED/running-sessions.md`, `crates/agent-host/CONTRACT.md`,
  `crates/terminal-host/CONTRACT.md`, `CONTRACT/durability-and-upgrades.md`, and
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`.
- `R-C5698` (installer / updater / release layout): No.
- Path-independent concerns:
  - Older/newer component compatibility: Yes — `PROTOCOL_VERSION` bump (`R-Y8JWQ`, `R-62WE3`, `R-BHMV9`, `R-HECB1`,
    `R-5V0X2`); checkpoint `FORMAT_V5` beside permanent `v1..=v4` goldens (`R-AE47K`).
  - Restart survival: Yes — pending approval waits and retained transcript timestamps survive supervisor/app restarts
    (noting `R-4TAK1` orderly-stop limit: uncheckpointed observations may disappear on rebuild, never redated).
  - Installer/updater layout, Mac bundle, release site: No.
  - CLI surface agents are taught / what an agent sees in its terminal: No.
  - Outbound connection, credential flow, trust decision, or destructive action: No (approval display only; `R-N40W8`
    and `R-K1HWE` guard and `pick` identity are explicitly preserved).
  - Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": No (`R-48XTJ`).

During execution, follow `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11 (including the final
holistic user-facing text review per `.agents/user-facing-text-review.md` at step 11) and
`.agents/spec-compliance-review.md`, "Repeating a review". Any unlisted rule change that meets
`.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a block. Verified local text and spec
corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
