# Answer Antigravity questions in the Farhelm interface

## Dependencies

Runs `(after direct-agent-compact-work-groups.md, approval-cards-cover-ask-bar.md, direct-agent-pinned-turn-time.md)`
(`lost-tool-details.md` already landed on `main`):

- `direct-agent-compact-work-groups.md` establishes outer routine work groups that answered/withdrawn question rows must
  stay outside.
- `approval-cards-cover-ask-bar.md` establishes open-approval-card covering in `DirectAgentView::ask_uncovered` and
  reconciles `R-N40W8`/`R-K1HWE`/`R-Y35VV` that the question dock reuses and extends.
- `direct-agent-pinned-turn-time.md` establishes the pinned `Working (1m 5s)` and `Waiting … · turn …` clock format and
  narrow-width layout helpers that the question dock header reuses.

## Goal

Implement structured Antigravity form elicitation (`elicitation/create`, mode `form`, and `$/cancel_request` per ACP v1
and Google's ACP docs under `R-K9N6P`) across `farhelm-proto`, `farhelm-supervisor`, `farhelm-helm`,
`farhelm-helm-client`, and `farhelm-gui`, matching
`efforts/direct-agent-experience.md#answer-questions-in-the-farhelm-interface` and the pinned interactive reference at
`https://snippets.scode.org/s/farhelm-questions/` (`scode/snippets` commit `45eab88350d1939a3827098eb32cd0930c849f14`,
files `snippets/farhelm-questions/index.html` and `snippets/farhelm-questions/demo.js`, fetchable via `gh api` when
comparing real rendered desktop frames) with its three approved defaults (**Open if idle**, **One at a time**, **Show
the answers** — no settings for alternatives).

Because `farhelm-proto::direct_agent` and `crates/gui/farhelm-gui/src/direct_agent` stay protocol-neutral (`R-48XTJ`),
future Codex app-server and Claude Agent SDK direct-agent streams will reuse the same wire types, snapshot/refusal
lifecycle, and desktop question dock unchanged, supplying only their own supervisor adapter mapping
(`efforts/direct-agent-experience.md#constraints-for-every-plan`).

### Acceptance criteria

1. **Negotiation and plain-chat boundary**:
   - Advertise `clientCapabilities.elicitation.form: {}` in `AcpDriver::begin()` **only** on newly initialized ACP
     connections, and **only** in PR 4 once every layer can answer. Never advertise `url` mode. Never mutate or restart
     already-running connections.
   - Plain chat (including pending tools or numbered lists in prose) stays ordinary chat: never infer `Waiting`,
     buttons, or synthetic answers from prose, titles, output, thoughts, or raw inputs.
2. **Protocol-neutral wire types, shared validation, and checkpoint format 8**:
   - Bump `PROTOCOL_VERSION` (next number on `main`) and update all peers, `DirectInputTag`, and round-trip tests; leave
     `crates/agent-host` byte transport untouched.
   - Add bounded protocol-neutral question types in `farhelm-proto::direct_agent`:
     `DirectAgentSnapshot.pending_questions`,
     `DirectAgentOutput::{QuestionRequested, QuestionResolved, QuestionResponseRefused}`, and
     `DirectAgentInput::RespondQuestion { request_id, submission_id, action, content }`.
   - Make `QuestionRequested` and `QuestionResponseRefused` **live-only** (excluded from `supervisor::Transcript` and
     rejected inside `DirectAgentSnapshot.transcript`). Keep `QuestionResolved` as the single self-contained retained
     transcript event (submitted answers carry full original fields, options, skips, submitted values, `resolved_at_ms`,
     and optional supervisor-minted `tool_call: Option<String>`; declined/cancelled/withdrawn outcomes stay compact with
     no unsent values). Active pending forms live whole in `DirectAgentSnapshot.pending_questions` independent of
     transcript trimming, so retained history can never resurrect pending actions.
   - Host pure per-field/whole-form answer validation and encoded `RespondQuestion` wire-size checking in
     `farhelm-proto::direct_agent` so both supervisor and desktop enforce identical rules and capacities.
   - Keep raw ACP schemas, raw JSON-RPC IDs, and raw ACP `toolCallId` host-side (`R-5B6V2`): map ACP's optional
     `toolCallId` strictly to the supervisor-minted stream tool call `id` (`Option<String>`) only when it unambiguously
     matches a tracked call in the current run (`None` otherwise).
   - Prove exact JSON-escaped wire sizes against `64 KiB` input (holding encoded `RespondQuestion` strictly below
     `64 KiB`), `1 MiB` output (combined snapshot with maximal `256 KiB` permissions + `128 KiB` queued prompts +
     pending questions + envelope/meta/turn/run fitting inside `snapshot()`'s `limit / 2` mandatory budget — initial
     ceilings 8 forms, 32 fields/form, 64 choices/field, `<= 64 KiB` encoded pending forms, tightened to the proved
     fit), `128 KiB` single retained history event (bounding answers and full expanded `QuestionResolved` together),
     `16 MiB` checkpoint (`CHECKPOINT_BUDGET = 12 MiB`), and worst single-step cancellation fan-out (`STEP_BOUND` /
     `MAX_INTENTS` / `MAX_INTENT_BYTES`, `R-PS4ZX`, `R-7KWMV`).
   - Add `FORMAT_V8` checkpoint format + frozen golden blobs and views under
     `crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v8/` (claimed via `[[owns]]` in
     `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`), persisting negotiated form capability, local identity
     allocator, exact pending forms, and `OutboundKind::QuestionResponse`. Formats v1–v7 reject v8 fields/variants in
     raw JSON (`R-HADPJ`) and decode as no negotiated form support and no pending questions. Checkpoint before writing
     and replay only bytes the host never accepted (`R-650Q4`); never retry an answer as a new request; no automatic
     desktop resend.
3. **Supervisor ACP elicitation and safety**:
   - Inspect raw incoming `&[u8]` lines in `acp.rs::on_line` before lossy `serde_json::Value` decoding (using
     `serde_json::value::RawValue` / `MapAccess`) for `elicitation/create`: reject duplicate JSON keys, unsupported
     keywords/constraints, ambiguous values, unadvertised modes (`url` -> JSON-RPC `-32602`), malformed params
     (`-32602`), string `default` values containing `farhelm_proto::text::is_presentation_unsafe` characters (`R-07RYQ`,
     `R-TVR0D`, `R-3K9DF`), and recognized sensitive/credential requests (explicit keywords like `format: "password"` /
     `writeOnly` or clear credential field names -> `decline` with local notice, without promising prose NLP detection
     of all secrets).
   - Support ordered fields preserving native JSON types and exact keys: plain strings, booleans, integers, numbers,
     single enums (`enum`/`oneOf`), multi-select arrays (`items.enum`/`items.anyOf`), titled and untitled variants,
     requiredness, length/range/format (`date`, `date-time`, `email`, `uri`)/cardinality/membership constraints, and
     safe declared defaults (shown visible and editable, never auto-submitted). Distinguish omitted, empty, `false`, and
     `0`. Re-validate answers at the supervisor against the original immutable request.
   - Bind each opaque local `request_id` (`q{run_tag:016x}-{next_question}`) to
     `(run, live connection, session, conversation generation, turn, JSON-RPC ID type+value, immutable content)` with
     unique control-free field/option handles. Check unresolved duplicate live JSON-RPC IDs across **both**
     `permissions` and `questions` (reusing `fits_rpc_id`); fail the protocol safely (`Phase::Lost` / `Error`) on
     unresolved duplicate live IDs rather than answering the wrong caller.
   - Enforce the exact reply table in `efforts/direct-agent-experience.md#which-request-gets-a-reply`:
     - User Submit (`action: "accept"` + typed `content`), Decline (`action: "decline"`), and Cancel question
       (`action: "cancel"`) use `OutboundKind::QuestionResponse` (`is_users() == true`), sent at most once on the
       originating connection while verifying attachment ownership (`R-HCKBW`). Driver-generated refusals (`-32602`,
       out-of-scope/over-budget declines, turn-end/gap auto-cancels) reuse `OutboundKind::Protocol`
       (`is_users() == false`).
     - Scope `RespondQuestion` refusals to `(request_id, submission_id)` via `QuestionResponseRefused` by extending
       `service/direct_stream.rs::Refusal` in place (no duplicate refusal plumbing in `runtime.rs`).
     - Stop turn (`CancelTurn`): checkpoint one `session/cancel` followed by `cancel` for each outstanding form beside
       permission cancellations; silently cancel later arrivals on the stopping turn; never reverse a committed answer.
     - Setup, failed resume, historical `session/load` replay, clear in progress, wrong session, no open turn, or
       unsupported scope: reply `cancel` to an otherwise valid form with no controls (journal recovery of the same live
       connection is distinct from historical load).
     - Valid unsupported or over-budget identifiable form: reply `decline` with a local notice (never truncate into a
       different question).
     - Agent `$/cancel_request`: match only an outstanding incoming form on the same connection; withdraw controls,
       checkpoint, and reply `action: "cancel"` to the original request (never answer the notification; silently ignore
       unknown/already-resolved IDs; committed answer wins).
     - Turn end with outstanding forms: cancel still-open forms on a usable connection.
     - Gap, broken connection, or failed run: invalidate controls immediately; cancel only on an intact connection with
       unambiguous outstanding IDs, else fail the run visibly (`Phase::Lost` / `Error`, dropping held prompts with
       warnings); never send on a replacement connection.
     - Keep answer values and raw request contents out of logs and diagnostic summaries (`R-BN9KY`, `R-YNDD0`).
4. **Status, prompt queue, `/clear`, settings, and attention**:
   - Any live pending form reports `SessionStatus::Waiting` (`Core::status().waiting`) using existing Waiting sound
     preference and transition deduplication (no alert replay on minimize/redraw), preserving Error/Exited/Unknown
     precedence, dormant agent-delivery refusal (`R-6Z7RJ`), and normal Waiting auto-suspend/Restart policy (`R-AM9XZ`,
     `R-4ANQM`) absent confirmed concurrent work.
   - Hold queued prompts while any form is pending (`takes_prompt_now` / `mid_turn_open` / `send_queued` under
     `R-S4ME6`, `R-7SXR6`), keeping held prompts retractable and releasing them behind an answered form (keeping cancel
     gate until turn end).
   - Ready `/clear` (`R-QHC43`, `R-BWGME`) still discards held prompts and reports counts, leaves pending forms alone,
     and refuses only the conversation switch. Refuse `SetConfigOption` and `SetMode` while a form is pending so a
     settings change cannot strand a question.
   - Add `DirectInputTag::RespondQuestion` (`respond_question`) in `crates/farhelm-helm/src/attention.rs` counting as
     attention (clears blocked mark and resets idle auto-suspend, reading only `t`).
5. **Desktop question dock and interaction fidelity**:
   - Pin the question dock in the editor area (never a window modal). Replace `Working` with the steady question header
     (`◆ Question` / `◆ Questions` / `◆ Review answers` / `◆ Waiting for your answer`, no spinner) and known total turn
     time beside it (reusing Plan 2's `pinned_elapsed`, `pinned_budget_sample`, `running_duration`, `plan n/m`, and
     single `Cadence::Seconds` ticker), showing outstanding count when multiple blockers exist. Pending permissions
     always take priority over forms, then forms in arrival order; a minimized form never hides a pending permission.
     Keep transcript independently scrollable with anchor preservation when dock height changes; only the field body
     scrolls (with a named keyboard scroll stop); keep requester, navigation, and actions reachable at 720×560 and
     `TextSize::MAX`.
   - Render fields in received order with full verbatim titles/descriptions escaped via `HostText` (`R-TVR0D`,
     `R-67S0N`), separate from Farhelm controls, with a quiet secret-entry warning and no HTML or clickable links. Never
     infer `q1_other` pairing or badges from prose, suffixes, or order:
     - **Single / Two-field coffee frame**: 1 field, OR 1 choice field + 1 optional plain-text field, renders on one
       screen with one `Submit`; allow choice alone, text alone when choice is optional, or both (both visible,
       editable, individually clearable); when both have values, explicitly show `"Both answers will be sent"` before
       submission.
     - **Larger forms / Six-field batch**: one property per step with stable progress (`"<Title> · 2 of 6"`), named step
       tabs, Back/Next, `Skip` on optional fields, and `Review now` once all required fields are valid; Review shows
       skipped fields and exactly what will be sent, allows `Edit` and returning to review, and refuses accidental empty
       submission (offering Decline / Cancel question when nothing entered).
   - **Mid-draft preservation and idle auto-open**:
     - Evaluate idle once on first visible presentation (including immediately on switching to a previously hidden tab
       that already has a waiting form) using `last_editor_activity: Option<Instant>` from
       `cx.background_executor().now()` (no delayed auto-open timer): open automatically **only** when the window is
       active, the pane is visible and uncovered, focus already rests in the prompt editor (or session home — never
       stealing focus from the sidebar filter, header buttons, transcript scroll stop, or another
       session/shell/dialog/menu, `R-QTNR6`), and the editor is empty and idle for `>= 400 ms` (treating text,
       attachments, uploads, voice recording/transfer, IME composition, paste, active key capture, and prompt
       interactions as busy). Never auto-open later when a draft empties.
     - Otherwise show the minimized pinned strip with keyboard-reachable `Answer →` while keeping typing in the editor.
       Reuse the live `self.composer` (`TextInputState`), `self.chips`, `self.recordings`, `self.slash`, and
       `self.history` in place when hiding the editor (no draft copy struct) so text, cursor, selection, attachments,
       recordings, slash state, and history position stay intact across swap and restore on exit.
     - **Typing-race guard**: before deliberate interaction with the form, route unbound printable text, paste,
       composition, and even digits during the 400 ms guard back to the draft, minimize the form, and keep subsequent
       keys in the draft (never dropping a prefix or turning the remainder into shortcuts).
     - **Explicit `R-ATSYP` & `R-27FD6` behavior**: while any blocking form is pending (open or minimized), keep
       ordinary draft Enter local with an explanation (permission-only waits keep existing queue behavior;
       already-queued prompts stay held and retractable; `/clear` still dispatches; form answers never enter prompt
       history or consume held prompts); even a minimized form keeps a finishing voice upload as a draft (no auto-send);
       consumed voice keys stay consumed (`R-6VHWT`), and the voice shortcut does not start recording inside an open
       question dock.
   - **Keyboard, Minimize, Stop, IME, and 400 ms safety guard**:
     - Arrows move, Space selects/toggles, visible numbers (`1..9`) and clicks select without sending; digits type
       normally inside form text fields; Enter advances a valid step or submits a single screen; only explicit
       `Submit answers` sends a batch; validation errors show in place and enforce text capacity as the user edits.
     - `Escape` in an open form leaves text editing first, then minimizes (preserving form state, review, scroll, and
       highlight). While minimized, `Escape` in an empty editor retracts a pre-existing host-queued prompt if any and
       never cancels the turn; `Ctrl+C` in an empty editor clears draft text only, leaving stopping the turn to the
       explicit Stop turn action (separate from Decline and Cancel question).
     - Forward home focus (`R-40VYY`) to the open question dock while it replaces the editor; update
       `SessionPane::surface_is_composing` (`crates/gui/farhelm-gui/src/session_pane.rs`) so marked IME text in a
       focused form text input blocks tab chords (`R-DKAHM`, `R-M0DN7`) and voice shortcuts (`R-6VHWT`).
     - Apply the 400 ms uncovered active-window guard (`R-N40W8`, `R-K1HWE`, unifying all 6 cover/disarm hooks under
       `disarm_guards()` and reusing Plan 1's `ask_uncovered` including Farhelm approval cards) to irreversible actions
       (Submit, Decline, Cancel question), rearming on reconnect, review transition, covering approval card/layer,
       inactivity, hide, or changed request; ignore key repeats, click-through, IME commits, and stale presses; never
       reset on clock ticks; keep question and permission shortcuts disjoint.
   - **Sending, parking, reconnect, answered, and withdrawn**:
     - Lock controls while sending (`(request_id, submission_id)`) and park the terminal set (`R-CZFGC`) until
       `QuestionResolved`, `QuestionResponseRefused`, or a fresh snapshot settles it; unlock on matching
       `QuestionResponseRefused` with error shown; show uncertainty honestly on disconnect. Freeze inputs and clocks on
       disconnect, reconcile against each fresh snapshot (keeping local unsent edits in UI-session memory keyed by
       `(session_key, request_id)` only for an unchanged live identity, dropped on UI-session reset / app exit), and
       rearm visibility guard.
     - Answered row: one expandable row outside routine work groups (`FoldKey::Question(request_id)`, `SinceDraw`,
       `fold_rows`) with session age bucket + exact local hover time (`R-3WY57`), ellipsizing summary only, expanding to
       all original fields/options/skips/submitted values. Suppress a redundant empty completed tool row **only** when
       its supervisor-minted `call.id` matches `QuestionResolved.tool_call` (never suppressing chat by text matching;
       retaining errors, output, and replies).
     - Declined/cancelled/withdrawn/lost: remove controls immediately and leave a compact outcome without unsent values;
       old history never restores actions.
6. **Tests, visual comparison, specs, changelog, and TODO**:
   - Scripted ACP peer (`crates/farhelm-fixtures/src/fake_acp.rs` + unit, supervisor, desktop, and E2E tests in
     `crates/farhelm/tests/e2e/direct_agents.rs`) covering every positive/negative case, wire/snapshot/checkpoint
     bounds, unsafe string defaults, minted `toolCallId` mapping, duplicate live RPC ID failure,
     disconnect/race/adoption/gap cases, typing-race guard (`use 2` + Enter across auto-open), focus-not-stolen
     (`R-QTNR6`), hidden-tab first activation, voice transfer under strip, minimized Escape/`Ctrl+C`, focused-form IME
     tab-chord blocking, in-flight parking (`R-CZFGC`), busy `/clear`, and refusal unlocking.
   - Compare real rendered desktop panes against the pinned `scode/snippets@45eab88350d1939a3827098eb32cd0930c849f14`
     frames at 1020 px and 320 px / 720×560, `TextSize::MAX`, and reduced motion (including separate two-field coffee
     and six-property batch scenes), and update/publish `crates/gui/farhelm-gui/tests/goldens.txt`.
   - Apply every spec, manifest, and `spec-lore/` history update in `## Spec compliance` (`### Must change`) in the PR
     whose code changes that behavior. Add an `added` changelog fragment in PR 4 and remove the covered TODO entry in
     `TODO.md`.
7. **Effort handling**: Ordinary code plan linked to `efforts/direct-agent-experience.md`. Leave
   `efforts/direct-agent-experience.md` untouched for plan review — do not edit `Status:`, direction, existing
   decisions, `## Review of direct-agent-antigravity-questions`, or pre-file new effort TODOs. Reassess the effort in
   the delivery report (including visual comparison summary and recommendation for what to take on next or stopping).

### Out of scope

- ACP `url` elicitation mode, credential/secret entry, HTML rendering, clickable links inside forms, automatic fetches,
  or command grants.
- Voice input inside forms, child subagent attribution/history, new tool injection, prompt instructions, model
  summarization, terminal interface changes, or Codex/Claude adapter implementations.
- Editing `crates/agent-host` byte transport, `plans/`, `efforts/direct-agent-experience.md`, or
  `website/src/content/docs/`.

## Decisions already made

Settled by the maintainer in `efforts/direct-agent-experience.md#answer-questions-in-the-farhelm-interface` and on the
planning questions page (2026-12-23):

- **Reference defaults**: **Open if idle**, **One at a time**, **Show the answers** (no settings for alternatives);
  two-field coffee frame shows `"Both answers will be sent"` when both filled; six-field batch steps one property at a
  time with Skip and Review now.
- **Security, trust, submission-guard, and voice rules**: Approved the new structured-question rule in
  `CONTRACT/direct-agents.md`, plus the confirmed updates to `R-N40W8`, `R-K1HWE`, and `R-27FD6` (including rejecting
  agent-supplied string `default` values containing `is_presentation_unsafe` characters at the supervisor).
- **Idle auto-open focus boundary (`R-1AA63`, `R-GF2M4`, `R-QTNR6`)**: Require focus to already rest in the prompt
  editor (or session home) so arriving questions never steal focus from the sidebar filter, header buttons, or
  transcript; when switching to a previously hidden session that already has a waiting form and an empty editor, open
  immediately on first visible presentation (protected by the 400 ms submission guard and typing-race fallback).
- **Minimized-form empty-editor keys (`R-ATSYP`, `R-Y35VV`)**: While a blocking question form is minimized and the
  editor is empty, `Escape` retracts a pre-existing host-queued prompt if any and never cancels the turn; `Ctrl+C`
  clears draft text only, leaving stopping the turn to the explicit Stop turn action.
- **Per-PR review gate**: A single fresh-context reviewer on `opus` at `high` effort with the general review charter for
  each PR.
- **No-workhorse mode**: Execute at the session's own model and effort; no galaxy-brain delegation.

## Requirement sources and implementation outline

### Requirement sources

- **User request (verbatim TODO entry)**:
  > **Answer Antigravity questions in the Farhelm interface.** Implement the
  > [question plan](efforts/direct-agent-experience.md#answer-questions-in-the-farhelm-interface) using documented ACP
  > forms. Match the [approved mockup](https://snippets.scode.org/s/farhelm-questions/) with idle opening, one step at a
  > time, review and compact answers. Protect drafts, approvals and reconnects. Keep plain chat unchanged. Compare the
  > real pane to the frozen scenes and exercise the live probe shapes with fixtures. Effort:
  > `efforts/direct-agent-experience.md`.
- **Effort brief**: `efforts/direct-agent-experience.md#answer-questions-in-the-farhelm-interface` and
  `#constraints-for-every-plan`.
- **Maintainer decisions**: Recorded in "Decisions already made" and `## Spec compliance` below.
- **Binding repository constraints**: `AGENTS.md`, `plans/AGENTS.md`, `plans/.agents/executing.md`, `efforts/AGENTS.md`,
  `.agents/spec-compliance-review.md`, and all contracts listed under `## Spec compliance`.
- **Planner-proposed implementation choices** (refined by scope review):
  - Keep `QuestionRequested` live-only (like `QueueUpdated` / `PromptRefused`) and `QuestionResolved` as the single
    self-contained retained transcript event (carrying optional minted `tool_call: Option<String>`), eliminating
    duplicate transcript storage, `cut_question_record`, and `seen_questions` bookkeeping.
  - Put shared per-field/whole-form answer validation and wire-size checking in `farhelm-proto::direct_agent` so desktop
    and supervisor share one implementation.
  - Extend `service/direct_stream.rs::Refusal` in place (no refusal routing in `runtime.rs`) and advertise
    `elicitation.form: {}` directly in `acp.rs::begin()` (leaving `antigravity.rs` untouched).
  - Use `OutboundKind::QuestionResponse` only for user-initiated replies and reuse `OutboundKind::Protocol` for
    driver-generated refusals/auto-cancels.
  - Reuse live `Composer` (`TextInputState`), `chips`, `recordings`, `slash`, and `history` in place when hiding the
    editor (no draft snapshot copy); evaluate 400 ms idle with `last_editor_activity: Option<Instant>` (no timer); unify
    all 6 cover/disarm hooks under `disarm_guards()`; reuse `FoldKey::Question`, `SinceDraw`, `fold_rows`,
    `fits_rpc_id`, `run_tag`, `tool_wire_id`/`running_call`, `TextInput`, `Button`, `scroll_stop`, and `HostText`.
  - Close judgment calls left to executor judgment (log as `DECISION` if departing): prefer extending `activity_line`
    for the question header (or a separate dock header sharing Plan 2's narrow-width clock/plan helpers if `#252932`
    framing makes that cleaner); optionally extract a tiny `PresentationGuard` core shared by `RenderedAsk` and
    `QuestionDock`; optionally keep an explicit `conversation_gen: u64` in `AcpState` alongside monotonic
    `next_question` + `run_tag`.

### Planned stack (4 PRs)

1. **PR 1 (`plan/direct-agent-antigravity-questions/01-protocol-and-checkpoint`)** —
   `feat: add direct-agent question stream types and checkpoint format 8`
   - `crates/farhelm-proto/src/lib.rs`, `crates/farhelm-proto/src/direct_agent.rs`,
     `crates/farhelm-proto/src/direct_agent/tests.rs`: bump `PROTOCOL_VERSION`, add bounded protocol-neutral question
     types (`DirectAgentSnapshot.pending_questions`, live-only `QuestionRequested` and `QuestionResponseRefused`,
     self-contained retained `QuestionResolved` with optional minted `tool_call`, `DirectAgentInput::RespondQuestion`),
     shared answer validation and encoded response-size checking, and exact wire/snapshot/single-event size proofs.
   - `crates/farhelm-supervisor/src/direct_agent/{driver.rs, checkpoint.rs, checkpoint/tests.rs, transcript.rs, runtime.rs}`
     and `crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v8/`: add `FORMAT_V8`,
     `OutboundKind::QuestionResponse`, v1–v7 raw-JSON field/variant refusal (`R-HADPJ`) decoding to no form support/no
     pending questions, v8 golden blobs/views, `snapshot()` mandatory-state accounting, and `STEP_BOUND` updates.
   - `crates/farhelm-helm/src/attention.rs` & `crates/farhelm-helm-client` test fixtures (`src/fake/terminal.rs`,
     `src/terminal/tests/direct_agent.rs`): add `DirectInputTag::RespondQuestion` (counts as attention) and update the
     two `DirectAgentSnapshot` test fixtures.
   - Spec, manifest, and history updates in this PR: `crates/farhelm-proto/CONTRACT.md` (`R-1RGP7`, protocol version),
     `crates/farhelm-proto/src/direct_agent/CONTRACT.md` (`R-MG4R6`, `R-6A50T`, `R-5B6V2`, `R-77XBE`, `R-7KWMV`),
     `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`[[owns]]` for `v8/` fixtures, `R-AE47K`, `R-PS4ZX`,
     `R-ZE9PQ`), `CONTRACT/session-status-row.md` (`R-KAMR0`), `CONTRACT/notifications-alerts.md` (`R-8XZ82`),
     `crates/farhelm-helm/src/session_list/{CONTRACT.md, INTERNALS.md}` (`R-X79PX`, `R-QFDQ8`), and matching
     `spec-lore/` history entries.
2. **PR 2 (`plan/direct-agent-antigravity-questions/02-supervisor-acp-elicitation`)** —
   `feat: handle ACP form elicitation and request cancellation in supervisor`
   - `crates/farhelm-supervisor/src/direct_agent/acp/elicitation.rs` (new submodule) and `acp.rs`: inspect raw `&[u8]`
     in `on_line` via `RawValue` / `MapAccess` for `elicitation/create`, reject duplicate JSON keys, unsupported
     constraints, `is_presentation_unsafe` string defaults (`R-07RYQ`/`R-TVR0D`/`R-3K9DF`), unadvertised `url` mode
     (`-32602`), malformed params (`-32602`), and recognized sensitive requests (`decline`); map optional ACP
     `toolCallId` only to supervisor-minted stream `id` via `tool_wire_id`/`running_call` (`R-5B6V2`); maintain
     independent pending-question store with `run_tag`-based opaque `request_id` and duplicate live JSON-RPC ID
     fail-safe across both `permissions` and `questions` (`fits_rpc_id`); handle `$/cancel_request`; enforce the full
     reply table using `OutboundKind::QuestionResponse` for user replies and `OutboundKind::Protocol` for driver
     refusals/auto-cancels; checkpoint before write (`R-650Q4`); keep answer values and raw requests out of logs. Keep
     `elicitation.form` unadvertised in PR 2.
   - `crates/farhelm-supervisor/src/service/direct_stream.rs`: extend `Refusal` in place to carry
     `Question { request_id, submission_id }` and emit `QuestionResponseRefused` under `R-HCKBW`.
   - Comprehensive unit and scripted-ACP tests in `acp/tests.rs` and `runtime/tests.rs` (including raw `toolCallId`
     isolation and unsafe string default rejection).
   - Spec, manifest, and history updates in this PR: `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (add
     `"R-07RYQ"` to `implements_rules` so `implements_rules = ["R-CH7N8", "R-07RYQ"]`, plus `R-650Q4`, `R-GB1W8`,
     `R-HCKBW`, `R-A6JEC`, `R-3CZP5`, `R-ZE9PQ`, `R-N0Z5E`, and the new ACP form elicitation durability/validation rule)
     and `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`.
3. **PR 3 (`plan/direct-agent-antigravity-questions/03-status-queue-and-policy`)** —
   `feat: integrate direct-agent questions with Waiting status, prompt queue, and /clear`
   - `crates/farhelm-supervisor/src/direct_agent/{runtime.rs, acp.rs}` and `service/core/tests/direct_agents.rs`: report
     pending questions in `Core::status().waiting` (`SessionStatus::Waiting`), gate `takes_prompt_now` / `mid_turn_open`
     / `send_queued` on `questions.is_empty()`, keep `/clear` discarding held prompts while refusing conversation
     switch, refuse `SetConfigOption` and `SetMode` while a form is pending, and verify Waiting
     sound/ntfy/auto-suspend/Restart behavior (`R-AM9XZ`, `R-4ANQM`, `R-6Z7RJ`).
   - Spec and history updates in this PR: `CONTRACT/harness-antigravity.md` (`R-CGZ9J`, `R-7SXR6`),
     `CONTRACT/notifications-alerts.md` (`R-E7RV8`), `CONTRACT/direct-agents.md` (`R-QHC43`),
     `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-BWGME`, `R-S4ME6`, `R-ACCKR`, `R-N0Z5E`, `R-A6JEC`,
     `R-3CZP5`), and matching `spec-lore/` history entries.
4. **PR 4 (`plan/direct-agent-antigravity-questions/04-desktop-ui-and-activation`)** —
   `feat: add Antigravity question dock in Farhelm interface and enable form elicitation`
   - `crates/gui/farhelm-gui/src/direct_agent/question.rs` (new submodule), `transcript.rs`, `view.rs`,
     `crates/gui/farhelm-gui/src/session_pane.rs`, `crates/gui/farhelm-gui/src/direct_agent/tests.rs`,
     `crates/gui/farhelm-gui/src/terminal/set/tests.rs`, and `crates/gui/farhelm-gui/src/goldens/direct_agent.rs`:
     implement the pinned question dock, single/two-field/batch/review/minimized/answered/withdrawn states,
     `last_editor_activity` 400 ms idle auto-open (with editor-focus precondition and immediate open on switch to a
     hidden tab), typing-race guard, in-place `Composer` draft preservation, `R-ATSYP` local-Enter and minimized
     Escape/`Ctrl+C` rules, `R-27FD6` voice-draft extension and `R-6VHWT` key consumption, unified `disarm_guards()` 400
     ms safety guard reusing Plan 1's `ask_uncovered`, `R-CZFGC` in-flight terminal-set parking, `R-40VYY` home-focus
     forwarding, `SessionPane::surface_is_composing` focused-form IME check (`R-DKAHM`/`R-M0DN7`), `FoldKey::Question`
     expandable rows with `toolCallId`-only empty-tool suppression, and visual comparison + updated goldens against the
     pinned `scode/snippets@45eab88350d1939a3827098eb32cd0930c849f14` scenes.
   - `crates/farhelm-supervisor/src/direct_agent/acp.rs`: advertise `clientCapabilities.elicitation.form: {}` in
     `AcpDriver::begin()` on fresh connections (leaving `antigravity.rs` untouched).
   - `crates/farhelm-fixtures/src/fake_acp.rs` & `crates/farhelm/tests/e2e/direct_agents.rs`: scripted elicitation E2E
     tests (submit, decline, cancel, stop, reconnect, re-adoption).
   - Spec, history, changelog, and TODO updates in this PR: all remaining PR 4 edits in `## Spec compliance`
     (`### Must change`) across `CONTRACT/direct-agents.md`, `CONTRACT/security.md`, `CONTRACT/voice-dictation.md`,
     `CONTRACT/keyboard-focus.md`, `CONTRACT/terminal-tabs.md`,
     `crates/gui/farhelm-gui/src/direct_agent/{CONTRACT.md, INTERNALS.md}`,
     `crates/gui/farhelm-gui/src/{prompt, layers, focus}/CONTRACT.md`, and matching `spec-lore/` history entries; add an
     `added` changelog fragment; remove the covered TODO entry in `TODO.md`.

### Scope reassessment

Before implementing a substantial departure from the outline above (for example, changing `crates/agent-host` framing,
adding durable disk persistence for unsent form drafts, adding a second refusal channel in `runtime.rs`, duplicating
schema/answer validation in `question.rs`, or adding ACP `url` mode), or before a second corrective review round on the
same component, run a fresh-context review at the executing session's own model and effort with this charter:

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

Supply the request, decisions, outline, current diff, and proposed departure. A close reuse-versus-duplication call
within agreed scope is a routine fork: decide it after reassessment and log it as `DECISION`. Any same-model sub-agent
gets bounded units within the outline.

## Execution rules

### Checkout check

Run inside the nearest Git worktree or jj workspace containing the executing session's working directory (`.git` file or
directory; never fall back to an enclosing checkout). Before opening or writing any log or file, confirm a remote points
at GitHub repository `scode/farhelm`. If not, stop immediately without writing anything and tell the user to run from a
checkout of `scode/farhelm`. Every project file path in this goal is relative to the executing checkout's root.

### Resume protocol

Right after confirming the checkout, resolve the plan's working log path via
`cargo xtask records path plan/direct-agent-antigravity-questions` (`plans/.agents/outside-files.md`, "Files outside the
repository"; `log.md` in that directory is the working log — never create a log file beside the checkout) and invoke
`agent-resumeable` with that resolved `log.md` path. If `log.md` or open `plan/direct-agent-antigravity-questions/*` PRs
exist, perform the resume check in `plans/.agents/executing.md`, step 7; otherwise treat this as a fresh start.

### Execution mode (no-workhorse)

Run in no-workhorse mode:

- Never send any unit of your own decomposition to a weaker model or lower effort than your own.
- Never invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when this run starts, treat this goal as the maintainer's express instruction to stop it.
- The sub-agents required by `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads,
  spec-compliance review, and final holistic user-facing text review), plus the per-PR review gate and scope
  reassessment review, are explicitly exempt from any delegation ban and never routed through galaxy-brain.
- Same-model, same-effort sub-agents are allowed at your judgment (using separate worktrees or jj workspaces if
  concurrent writers might conflict; you own `jjstack` and every PR). Launch foreign models through
  `scode-harness-shellout`.

### Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` skill's `scripts/watchdog`
script (resolved via `realpath` at run time):

- **Status file**: `farhelm-plan-direct-agent-antigravity-questions-watchdog.json` in the parent directory of the
  executing checkout (derived per `scode-build-goal`, "Placing the files" — never inside the plan record directory).
- **Watched paths (`--path`)**: executing checkout root, `$HOME`, `/tmp`, parent directory holding the status file,
  executing session's scratch directory, and any worktree/build directory on another filesystem. Interval: 60 seconds,
  default alert levels.
- Follow `scode-build-goal`, "Resource watchdog" for harness wiring (Claude Code Monitor / Codex wake-on-exit /
  fallback), session verification (`--interval 5`, `--synthetic-alert`, pid kill, `--stall-after 2`), alert response,
  and lifecycle cleanup.

### Stack, PR discipline, and conventions

- Set up the base per `plans/.agents/executing.md`, step 6 (from `main@origin`, or rebasing existing
  `plan/direct-agent-antigravity-questions/*` PRs on resume; never base on another plan's PRs, and never rebase onto
  `main@origin` mid-stack or before delivery).
- Use `jjstack` with bookmarks `plan/direct-agent-antigravity-questions/01-protocol-and-checkpoint`,
  `02-supervisor-acp-elicitation`, `03-status-queue-and-policy`, and `04-desktop-ui-and-activation`. Keep PRs as drafts;
  never mark ready or merge. Restructure owning PRs in place rather than stacking fixups.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation", and "The live install is
  off-limits"; `.agents/test-evidence.md`, `.agents/test-authoring.md`, and `.agents/validation.md` (targeted checks per
  PR across `farhelm-proto`, `farhelm-supervisor`, `farhelm-helm`, `farhelm-helm-client`, `farhelm-gui`, golden
  check/publish, `direct_agents` E2E, `check-test-sleeps.py`, clippy/fmt, `spec-for check`, `check-changelog.py format`
  — never mechanically run the full battery); `plans/AGENTS.md`, "Editing rules" and "Trivial fixes go in the work, not
  the report"; and `website/AGENTS.md`, "Regular changes do not edit docs pages".

### Per-PR review gate

Before finishing each PR (and before launching its step-8 spec-compliance review, per `plans/.agents/executing.md`, step
8), run a fresh-context code review with this explicit demand:

- **Model & effort**: `opus` at `high` effort (single fresh-context agent, natively if available or via
  `scode-harness-shellout`; never substitute another model or run a swarm).
- **Prompt inputs**: executing checkout root, commit range/bookmark, private findings file in scratch directory,
  verbatim `.agents/test-authoring.md` (whenever tests/fixtures change), and the complete charter:
  > Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against
  > the goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether
  > a simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
  > first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.
- Address all findings before running that PR's spec-compliance review.

### Decision logging and unattended fallback

Log consequential implementation decisions in the plan log with a `DECISION` label and alternatives considered.

This run is unattended (`plans/AGENTS.md`, "Unattended means no questions"): never ask the maintainer anything in
conversation — no direct questions, no harness question-tool prompts, no optional next-step offers, and no turn waiting
for confirmation. Decide routine implementation forks within agreed scope and log them as `DECISION`. Fold small,
obvious, unambiguous fixes into the owning PR instead of leaving them as report leftovers. Block per
`plans/.agents/executing.md`, step 10, on any material scope expansion, weakened guarantee, omitted required behavior,
or unlisted maintainer-gated rule change. Put things to know, effort reassessment, and optional follow-ups in the
delivery report as statements.

### Done criterion

The goal is achieved when the linear stack of 4 draft PRs (open, not merged) implements all acceptance criteria, updates
and publishes affected goldens, removes the covered TODO entry, leaves `efforts/direct-agent-experience.md` untouched,
passes every PR's `opus` `high` review gate, passes targeted validation checks (including scripted ACP E2E and real
desktop visual comparisons), passes step-8 and whole-stack step-11 spec-compliance reviews plus the single final
holistic user-facing text review (`.agents/user-facing-text-review.md`), and satisfies the latest `## Decisions` entry
if any. Delivering the report is the executor's closing step, not part of the goal.

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

Execution-time spec-compliance reviews run per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, with
follow-up handling governed by `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed in
`### Must change` below that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a
block (step 10). Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or
unaffected runtime checks.

### Must honor

- **Root `INTERNALS.md` & `CONTRACT/global.md`**: `R-K9N6P` (documented ACP v1 form elicitation only; no `url` mode,
  `q1_other` heuristics, plain-chat inference, or child attribution), `R-48XTJ` (ACP logic only in supervisor adapter;
  protocol-neutral wire/UI), `R-Y8JWQ` (clean protocol bump), `R-S6GA7`, `R-CWTPV`, `R-PKF9T`, `R-KT45S` (server-owned
  work, host-scoped trust), `R-YNDD0` (no answer values or raw form requests in logs), `R-7NVTN` (no startup
  sweep/lock), `R-SMCM7`/`R-F64VS`/`R-4DGJ9` (update `spec-lore/` history in each PR with every confirmed/reconciled
  decision), `R-BN9KY`, `R-569FE`, `R-0GZCQ`, `R-CZJE4`, `R-S4PS3`, `R-X654M`, `R-B9WN9`, `R-RCF9H`, `R-KJ5VF`.
- **Workspace, proto & durability**: `R-C3KTG`, `R-07KG1`, `R-20YJ5`, `R-4K6V3`, `R-8MRC4`, `R-G645K`, `R-WKWRY`,
  `R-AF6SM`, `R-KMQPJ`, `R-GHG95`, `R-BHMV9`, `R-62WE3`, `R-W3HK1`, `R-Q6JN1`, `R-QEZRK`, `R-BGGMT`, `R-MQ6EB`,
  `R-BXCXR`, `R-RGH57`, `R-X1JQC`, `R-5519D`, `R-4EKRW`, `R-T1RQ1`, `R-HECB1`, `R-JS9B1`, `R-5V0X2`, `R-FZ8NX`,
  `R-7J8AC`, `R-W79B6`.
- **Supervisor, agent-host, helm & client**: `R-HADPJ`, `R-2G0T3`, `R-D4659`, `R-CR9TC`, `R-KMFRF`, `R-QNCX4`,
  `R-05KGH`, `R-FTVTY`, `R-1PMHJ`, `R-BQ832`, `R-BYFGV`, `R-K32D7`, `R-6Z7RJ`, `R-4ANQM`, `R-4MQ7F`, `R-ZHVGQ`,
  `R-2AHS7`, `R-75ND8`, `R-3XDE5`, `R-NDD3T`, `R-ZXCRA`, `R-ECBZT`, `R-4WQD3`, `R-BDDCN`, `R-YV3H2`, `R-89R2Z`,
  `R-APDH7`, `R-GTBE3`, `R-FCWQN`, `R-NVPBC`, `R-6TMK4`, `R-FNSZQ`, `R-6Z86Z`, `R-02TNB`, `R-7ZG3F`, `R-2EFTN`,
  `R-D5JYH`, `crates/terminal-host/SPEC.md`, `SHARED/running-sessions.md`, `R-4DZA6`, `R-9Z1BY`, `R-G31KT`, `R-1CJ8X`,
  `R-7MAKJ`, `R-F0H4X`, `R-0404Z`, `R-4EN7D`, `R-AM9XZ`, `R-0AT2H`, `R-N0VYH`, `R-655AB`, `R-0QQ0X`, `R-5SAXR`,
  `R-KTGQA`, `R-5M4P1`, `R-3CS6X`, `R-Q43TG`, `R-46MDH`, `R-645Y8`, `R-GY219`, `R-JGNN8`.
- **Security, focus, voice, attachments & GUI**: `R-07RYQ`, `R-TVR0D`, `R-3K9DF` (reject/decline agent-supplied string
  `default` values containing `is_presentation_unsafe` characters at the supervisor so unsafe raw text never enters a
  `TextInput`), `R-7KPFS`, `R-BHA03`, `R-V21EK`, `R-QTNR6` (idle auto-open never steals focus from sidebar filter,
  header buttons, or transcript), `R-R6TZG`, `R-S0XCJ`, `R-CAC7H`, `R-9K1CK`, `R-REG31`, `R-RPNXY`, `R-DK175`,
  `R-RBT5F`, `R-WNTDZ`, `R-W4PPP`, `R-A06TZ`, `R-HHRNV`, `R-J71VR`, `R-8GH0R`, `R-17VXP`, `R-7H6BW`, `R-9ZHBH`,
  `R-54985`, `R-ZTWH0`, `R-MGT79`, `R-3G09N`, `R-35JH4`, `R-YNWCW`, `R-8JN3P`, `R-EN4P4`, `R-B0G0D`, `R-GZTRS`,
  `R-0STE1`, `R-RRTQ6`, `R-VVYHG`, `R-0HQSX`, `R-Q52B9`, `R-X7A0R`, `R-GB343`, `R-MQKCY`, `R-EF4P7`, `R-2P4J5`,
  `R-MC1DX`, `R-PRYFD`, `R-FSQB0`, `R-6KW0W`, `R-4J7VJ`, `R-RSZ8T`, `R-SWD0C`, `R-8SP9C`, `R-G9KB0`, `R-YT23K`,
  `R-TQH4R`, `R-KD04V`, `R-MSEN9`, `R-9BG71`, `R-A70GF`, `R-48NJ4`, `R-1S9PD`, `R-04EA0`, `R-NFHM0`, `R-0Y33Y`,
  `R-11XY6`, `R-NJES0`, `R-KNSJK`, `R-2ZY9Q`, `R-4QMTF`, `R-8AQQD`, `R-ZXHK1`, `R-43P5B`, `R-6JJR1`, `R-S3PJN`,
  `R-SCPF4`, `R-PPBCM`, `R-YPT41`, `R-CEG08`, `R-XNP4W`, `R-PFA82`, `R-J76YW`, `R-B403W`, `R-30C28`, `R-XBJDM`.

### Must change

Each edit lands in the owning PR named below alongside its `spec-lore/` history entry:

#### Confirmed with the maintainer on the planning questions page (2026-12-23)

1. **New rule in `CONTRACT/direct-agents.md`** (PR 4) — **confirmed with the maintainer (2026-12-23)**:
   - **Current**: No current rule.
   - **Planned new text**: Summary:
     `"A directly integrated agent that negotiates structured form questions pins them in the editor area (never a window modal, URL mode, HTML, clickable links, fetches, or command grants), treats all form content as untrusted escaped plain text with a secret-entry warning and refusal of recognized sensitive requests (without promising heuristic completeness), opens automatically only on first visible presentation in an active, visible, uncovered pane when focus already rests in the prompt editor or session home (R-QTNR6) and the editor is empty and idle for 400 ms — or immediately on switching to a previously hidden session whose form is already waiting with an empty editor — with typing-race fallback to the draft before deliberate interaction (otherwise minimized), presents single/two-field forms on one screen ('Both answers will be sent' when both filled) and larger forms one step at a time with Review and explicit Submit, applies R-N40W8's 400 ms uncovered active-window guard to Submit, Decline, and Cancel question, keeps plain chat unchanged, and records outcomes in one compact expandable row."`
     Detail spells out the full product contract from Acceptance Criterion 5 (plain-chat boundary, no `q1_other`
     heuristics, priority behind permissions, disjoint shortcuts, locking/uncertainty, Decline/Cancel vs. Stop turn,
     answered vs. withdrawn rows, minted `tool_call`-only empty-tool suppression).
2. **`R-N40W8`** (`CONTRACT/direct-agents.md`, PR 4) — **confirmed with the maintainer (2026-12-23)**:
   - **Current**: Covers only the permission ask bar's 400 ms uncovered active-window guard (including Plan 1's open
     approval cards), key interception, and option visibility.
   - **Planned new text**: Pending permission requests take priority over question forms (a minimized form never hides a
     pending permission), permission and question shortcuts stay strictly disjoint, and irreversible question actions
     (Submit, Decline, Cancel question) share the 400 ms uncovered active-window guard (rearming on reconnect, review
     transition, covering approval card/layer, inactivity, hide, or changed request).
3. **`R-K1HWE`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, PR 4) — **confirmed with the maintainer
   (2026-12-23)**:
   - **Current**: Covers only the permission ask bar's 400 ms uncovered active-window guard and key reading.
   - **Planned new text**: Extend the 400 ms uncovered active-window guard (including approval-card cover and review
     transitions) and disjoint-shortcut enforcement to irreversible question-form actions, and specify the typing-race
     fallback routing unbound printable text, paste, composition, and guarded digits back to the draft (minimizing the
     form) before deliberate interaction.
4. **`R-27FD6`** (`CONTRACT/voice-dictation.md`, PR 4) — **confirmed with the maintainer (2026-12-23)**:
   - **Current**:
     `"Auto-send only into an otherwise empty draft on the same visible live surface with no history walk, other upload, permission question or focus-taking layer."`
   - **Planned new text**:
     `"Auto-send only into an otherwise empty draft on the same visible live surface with no history walk, other upload, permission request, pending blocking question form (open or minimized), or focus-taking layer."`
5. **`R-1AA63` and `R-GF2M4`** (`CONTRACT/keyboard-focus.md`, PR 4) — **confirmed with the maintainer (2026-12-23)**:
   - **Current**: `R-1AA63` allows only user focus moves (except `R-DJG9G`, `R-2A0B1`, `R-AMC9A`); `R-GF2M4` forbids
     agent-started things from taking focus or opening over work (except `R-2A0B1`, `R-AMC9A`).
   - **Planned new text**: Add the narrow exception for a direct agent's blocking question form: it may open
     automatically in the editor area only on first visible presentation (including immediately on switching to a
     previously hidden session) when the window is active, the pane is uncovered, focus is already in the prompt editor
     (or session home), and the editor is empty and idle for 400 ms (never stealing focus from another session, shell,
     selection, control, dialog, or menu, and falling back to the draft on a typing race).
6. **`R-ATSYP`** (`CONTRACT/direct-agents.md`, PR 4) — **confirmed with the maintainer (2026-12-23)**:
   - **Current**: Enter sends to the host prompt queue whatever the agent is doing; `Esc` in an empty editor retracts
     the newest queued prompt or cancels the running turn (`Ctrl+C` in detail).
   - **Planned new text**: While a blocking question form is pending (open or minimized), ordinary draft Enter stays
     local with an explanation (permission-only waits keep queueing; already-queued prompts remain held and
     retractable); while minimized, empty-editor `Escape` retracts a pre-existing queued prompt if any and never cancels
     the turn, and empty-editor `Ctrl+C` clears draft text only (leaving stopping the turn to the explicit Stop turn
     action).
7. **`R-Y35VV`** (`CONTRACT/keyboard-focus.md`, PR 4) — **confirmed with the maintainer (2026-12-23)**:
   - **Current**: Lists the direct-agent surface's key takers as its ask bar (when uncovered per Plan 1), open
     slash-command menu, and active dictation.
   - **Planned new text**: Name the surface's blocking question dock alongside its ask bar, slash-command menu, and
     active dictation (including open-form keys, typing-race fallback to the draft, and minimized-form
     Enter/Escape/Ctrl+C rules).

#### Follows directly from settled behavior

8. **`R-1RGP7`** (`crates/farhelm-proto/CONTRACT.md`, PR 1): Detail adds
   `"A dropped question-response refusal settles when the question resolves or the viewer reconnects."`
9. **`R-MG4R6`** (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`, PR 1): Add live-only `QuestionRequested` and
   `QuestionResponseRefused`, retained `QuestionResolved`, `RespondQuestion`, and live-only optional question timestamps
   that never identify a question.
10. **`R-6A50T`** (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`, PR 1): Add
    `DirectAgentSnapshot.pending_questions` (independent of transcript trimming) and refuse live-only
    `QuestionRequested` and `QuestionResponseRefused` in snapshot transcripts.
11. **`R-5B6V2`** (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`, PR 1): State that an optional tool-correlated
    form question carries the supervisor-minted stream `id` of the unambiguously matched tracked call in the current run
    (`None` otherwise), and the agent's raw `toolCallId` never reaches the stream.
12. **`R-77XBE`** (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`, PR 1): Add hardened decode bounds and invariants
    for question requests, ordered fields, choices, unique control-free handles (`request_id`, `submission_id`,
    field/option handles), duplicate-key rejection before lossy map decoding, typed answers, and bounded resolved
    question history events.
13. **`R-7KWMV`** (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`, PR 1): Add shared question-response input
    ceiling (strictly below `64 KiB`, enforced by both desktop and supervisor), shared pending-question
    count/field/choice/byte bounds, and single-event resolved-history fit (bumping protocol on change per `R-BHMV9`).
14. **`R-KAMR0`** (`CONTRACT/session-status-row.md`, PR 1), **`R-8XZ82`** (`CONTRACT/notifications-alerts.md`, PR 1),
    **`R-X79PX`** (`crates/farhelm-helm/src/session_list/CONTRACT.md`, PR 1), and **`R-QFDQ8`**
    (`crates/farhelm-helm/src/session_list/INTERNALS.md`, PR 1): Include `respond_question` (answering, declining, or
    cancelling a form question, reading only `t`) among direct-agent inputs that count as attention and clear blocked
    marks.
15. **Manifest `[[owns]]` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 1)**: Add `[[owns]]` claims for
    `crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v8/` (directory or per-file claims naming the
    format-8 checkpoint golden set).
16. **`R-AE47K`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 1): Document `FORMAT_V8` as current
    (negotiated form capability, local identity allocator, pending forms, `OutboundKind::QuestionResponse`), raw-JSON
    refusal under v1–v7 (`R-HADPJ`), restoring v1–v7 with no form support/pending questions, and v8 golden adoption
    tests.
17. **`R-PS4ZX`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 1): Hold pending question forms whole
    beside pending permission requests, bound resolved history events to fit a single retained event, and add pending
    form cancellations to ACP `STEP_BOUND`.
18. **`R-ZE9PQ`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 1 & PR 2): Keep pending question forms
    as mandatory snapshot state that never gives way to shedding, mark `QuestionRequested` and `QuestionResponseRefused`
    live-only, and specify `Phase::Lost` on unrecoverable duplicate live JSON-RPC IDs or post-gap unresolvable question
    ownership.
19. **Manifest `implements_rules` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 2)**: Update
    `implements_rules = ["R-CH7N8"]` to `implements_rules = ["R-CH7N8", "R-07RYQ"]` so `acp/elicitation.rs` enforcing
    and citing `R-07RYQ` (rejecting presentation-unsafe string defaults) routes `CONTRACT/security.md` honestly.
20. **`R-650Q4`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 2): Include
    `OutboundKind::QuestionResponse` in write-ahead checkpointed outbound delivery and loss warnings.
21. **`R-GB1W8`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 2): Document `elicitation/create` (when
    negotiated; `-32602` on malformed params or unadvertised mode; refused as unhandled on unnegotiated connections) and
    `$/cancel_request` (handled notification cancelling matching outstanding forms and ignoring unknown/resolved IDs).
22. **`R-HCKBW`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 2 & PR 3): Cover
    `QuestionResponseRefused { request_id, submission_id, text }` on the per-attachment refusal path, atomic refusal of
    stale/competing answers and of `SetConfigOption`/`SetMode` during a pending form, `CancelTurn` cancelling pending
    and later forms without reversing a committed answer, and turn-end cancellation on a usable connection.
23. **New rule in `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`** (PR 2): Document ACP form elicitation
    negotiation (fresh connections only, never `url`), strict raw-JSON schema validation (duplicate keys, unsafe string
    defaults, sensitive requests, `-32602`/`decline`), opaque local identity, duplicate live RPC ID failure across
    permissions and questions, budgets, full reply table, post-gap handling, and log redaction.
24. **`R-A6JEC` & `R-3CZP5`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 2 & PR 3): Setup, failed
    resume, `session/load` replay, and failed Guarded start/clear answer incoming form requests `cancel` and refuse form
    answers; `SetConfigOption` and `SetMode` are refused while any form question is pending.
25. **`R-CGZ9J` & `R-7SXR6`** (`CONTRACT/harness-antigravity.md`, PR 3), **`R-E7RV8`**
    (`CONTRACT/notifications-alerts.md`, PR 3), **`R-N0Z5E`**, **`R-BWGME`**, **`R-S4ME6`**, and **`R-ACCKR`**
    (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 3), plus **`R-QHC43`** (`CONTRACT/direct-agents.md`,
    PR 3): Pending blocking forms set `Waiting` (preserving Error/Exited/Unknown precedence, with unrecoverable question
    protocol failures setting `Error`), hold mid-turn/queued prompts (releasing behind the answer and dropping on run
    failure), block `/clear`'s new conversation switch while still discarding held prompts (and cancelling forms
    arriving during clear/for wrong session), and refuse `/model`/`/effort`/mode changes.
26. **`R-DKAHM` & `R-M0DN7`** (`CONTRACT/terminal-tabs.md`, PR 4): Extend the IME tab-chord guard from the focused
    direct-agent prompt editor to any focused direct-agent text field (prompt editor or question-form input).
27. **`R-3WY57`, `R-P2FZ3`, `R-TVR0D`, `R-Z6HX9`** (`CONTRACT/direct-agents.md`, PR 4), **`R-07RYQ`**
    (`CONTRACT/security.md`, PR 4), and **`R-6VHWT`** (`CONTRACT/voice-dictation.md`, PR 4): Extend session age buckets
    and hover time to answered question rows (with pending forms showing total turn time, no separate wait timer), add
    pending forms on the activity line behind permissions and expandable answered/withdrawn rows outside work groups,
    include form content and rows in escaped-text and intact-path lists, and extend consumed voice-cancel keys /
    non-recording boundary to open question docks.
28. **`R-CZFGC`, `R-67S0N`, `R-P8XKC`, `R-F20D9`** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, PR 4),
    **`R-DBDAA`, `R-W4Y0S`, `R-Q76YA`, `R-9AFFA`, `R-40VYY`, `R-7Q1B1`, `R-51AQN`, `R-F8PMQ`, `R-NZ6AQ`, and new
    `question.rs` rule** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, PR 4), **`R-2JEE1`**
    (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`, PR 4), **`R-X7RG1`**
    (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`, PR 4), and **`R-AMSNJ`**
    (`crates/gui/farhelm-gui/src/focus/CONTRACT.md`, PR 4): Document in-flight terminal-set parking (`R-CZFGC`),
    `HostText` escaping, blocking-form Enter/Escape/`Ctrl+C`, steady question header + 720×560 dock layout,
    `FoldKey::Question` folding and scroll anchoring, trim exclusion, home-focus forwarding, Tab order/scroll stop,
    slash-menu interaction, editor swap and UI-session-scoped unsent form edits, escaped row copy, `question.rs` state
    machine, `prompt::Question` exemption, Escape priority, and non-keymap choice-number listeners.

### Planning concern checklist

- **`R-3BX7G` (supervisor wire)**: **Yes** — bumps `PROTOCOL_VERSION`, adds `DirectAgentSnapshot.pending_questions`,
  `DirectAgentOutput::{QuestionRequested, QuestionResolved, QuestionResponseRefused}`, and
  `DirectAgentInput::RespondQuestion`. Opened `crates/farhelm-proto/CONTRACT.md`,
  `crates/farhelm-proto/src/direct_agent/CONTRACT.md`, `CONTRACT/durability-and-upgrades.md`,
  `crates/SHARED/agent-credentials.md`, `crates/farhelm-helm/src/sessions/CONTRACT.md`, and
  `crates/gui/farhelm-gui/src/direct_agent/{CONTRACT.md, INTERNALS.md}`.
- **`R-6D400` (terminal/agent host wire, adoption, checkpoints)**: **Yes** — adds checkpoint `FORMAT_V8` and
  `OutboundKind::QuestionResponse` in the opaque checkpoint slot while leaving `crates/agent-host` and
  `crates/terminal-host` wire protocols untouched. Opened `crates/agent-host/CONTRACT.md`,
  `crates/terminal-host/CONTRACT.md`, `crates/terminal-host/SPEC.md`, `crates/farhelm-supervisor/src/hosts/CONTRACT.md`,
  `SHARED/running-sessions.md`, `CONTRACT/durability-and-upgrades.md`, and
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`.
- **`R-RDJKN` (release site and web fetches)**: No.
- **`R-ZM4W8` (persisted state, schemas, defaults)**: **Yes** — adds checkpoint `FORMAT_V8` (v1–v7 decode cleanly as no
  form support / no pending questions); no SQLite schema or preferences change. Opened
  `CONTRACT/durability-and-upgrades.md`, `crates/farhelm-supervisor/src/store/CONTRACT.md`, and
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`.
- **`R-QMPWJ` (older sessions compatibility)**: **Yes** — existing live ACP connections keep their negotiated
  capabilities (no mid-session advertisement or restart) and v1–v7 checkpoints remain readable. Opened
  `SHARED/running-sessions.md`, `crates/agent-host/CONTRACT.md`, `crates/terminal-host/CONTRACT.md`,
  `CONTRACT/durability-and-upgrades.md`, and `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`.
- **`R-C5698` (installer, updater, release site)**: No.
- **Path-independent concerns**:
  - Wire message, protocol version, persisted format, snapshot fixtures: **Yes** — protocol bump, new direct-agent
    stream variants, checkpoint `FORMAT_V8` + `v8/` goldens (`[[owns]]` added in PR 1), and desktop goldens.
  - Restart survival or running session after update: **Yes** — pending forms survive viewer disconnect and supervisor
    re-adoption via checkpoint v8; unsent local form edits are intentionally ephemeral across app exit; existing
    sessions continue without form elicitation.
  - Installer/updater/Mac bundle/release site: No.
  - CLI surface or terminal output: No — experimental direct-agent ACP surface only.
  - Outbound connection, credential flow, trust decision, or destructive action: **Yes** — no new outbound connection or
    credential flow (`url` mode refused `-32602`, no HTML/links/fetches); untrusted form content (`R-BN9KY`, `R-07RYQ`,
    `R-TVR0D`, `R-3K9DF`), sensitive-request refusal, secret-entry warning, log redaction, and 400 ms safety guard
    (`R-N40W8`, `R-K1HWE`, `R-27FD6`). Opened `CONTRACT/global.md`, `CONTRACT/security.md`, `CONTRACT/direct-agents.md`,
    `CONTRACT/voice-dictation.md`, and `CONTRACT/keyboard-focus.md`.
  - Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": **No** — ACP elicitation stays inside
    `crates/farhelm-supervisor/src/direct_agent/{acp.rs, acp/elicitation.rs}` and shared wire/UI stays protocol-neutral
    (`R-48XTJ`).

## Release note

No release note needed.
