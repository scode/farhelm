# Early mode updates during direct-agent startup can bypass Guarded mode or mis-latch YOLO

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15

## TLDR

During a Guarded directly integrated agent session's startup or Restart, a mode-update notification emitted by the agent
while the session is still opening, configuring, or failed can let Farhelm open the session and send the initial prompt
while the agent is unguarded, or falsely latch the YOLO badge onto a Guarded launch. Bucket uncertain because whether
real `agy acp` emits early `current_mode_update` notifications during configuration or replay was not tested against the
live vendor binary.

## Details

Bucket: `highest`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### session/update current_mode_update during Opening, Configuring, or Failed can bypass Guarded before the first turn or mis-latch YOLO

Reviewer record `g13/l3` (finding); location: crates/farhelm-supervisor/src/direct_agent/acp.rs:1340 (commit e527fe255).

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15 Suggested bucket: highest (re-evaluated from high in Turn 2
synthesis: Routes 1 and 3 below are established in shipped supervisor code and directly bypass the Guarded safety
guarantee of R-QJB3P / R-3CZP5 before the first turn, allowing a Guarded session to execute its initial prompt or first
turn unguarded; bucket uncertainty noted because triggering Routes 1/3 depends on a real ACP agent emitting
`current_mode_update` during `SetConfig` or `session/load` replay, which is unverified against real `agy acp` since
`fake_acp.rs` does not exercise those sequences; per review_feedback_queue/AGENTS.md 'Priority buckets', boundary
uncertainty is surfaced under the higher bucket) Confidence: confirmed

TLDR: During a Guarded direct-agent session's startup or Restart, a `current_mode_update` notification from the agent
can let Farhelm send the initial prompt or open the session while the agent is unguarded, or falsely latch the YOLO
badge onto a Guarded launch (including a failed Guarded start).

Details:

- `crates/farhelm-supervisor/src/direct_agent/acp.rs:1489-1500` (`on_line`) dispatches `session/update` notifications
  without checking `self.state.phase`.
- `crates/farhelm-supervisor/src/direct_agent/acp.rs:1340-1348` (`on_update`, `"current_mode_update"`) unconditionally
  calls `self.mode_changed(mode.to_string())` (`acp.rs:905-912`), which sets `self.state.yolo = true` whenever `mode` is
  in `self.state.meta.modes` and `self.adapter.is_unrestricted_mode(mode)` is true.
- `crates/farhelm-supervisor/src/direct_agent/acp.rs:885-901` (`set_modes`) replaces `self.state.meta.modes` with
  `available_modes`, but only updates `self.state.meta.current_mode` `if let Some(current) = modes.current_mode_id`,
  leaving any prior `current_mode` untouched when `currentModeId` is absent.
- Concrete failure routes:
  1. **Guarded launch sends initial prompt unguarded (`Phase::Configuring`)**: A Guarded launch (`plan.guarded = true`)
     opens in `auto` (or switches to `auto`), then sends `StartupStep::SetConfig` (model/effort) before
     `StartupStep::Prompt` (or before finishing `Configuring` with queued prompts). If the agent emits
     `current_mode_update("yolo")` while `SetConfig` is in flight, `on_update` sets `current_mode = Some("yolo")`. When
     `SetConfig` succeeds, `next_startup_step` (`acp.rs:830-851`) does not re-check
     `plan.guarded && !self.current_mode_is_guarded()` before transitioning to `Phase::Ready` and sending
     `StartupStep::Prompt` (`session/prompt`) / `send_queued`, so the first turn executes unguarded (violating
     `CONTRACT/launch-agent-options.md` R-QJB3P and `direct_agent/CONTRACT.md` R-3CZP5).
  2. **Spurious YOLO latch during Guarded startup or after failed Guarded start**: While `StartupStep::SetMode("auto")`
     is in flight (`Phase::Configuring`), an echoed `current_mode_update("yolo")` sets `self.state.yolo = true`. If
     `SetMode("auto")` succeeds, the Guarded run is permanently latched YOLO despite never running a turn unguarded. If
     `SetMode("auto")` fails, `guard_not_applied` calls `self.fail(...)` (`acp.rs:585-592`), which never clears
     `self.state.yolo`. Moreover, `on_line` still processes `session/update` in `Phase::Failed`, so a
     `current_mode_update("yolo")` emitted by the idle agent after failure sets `self.state.yolo = true` (and other
     updates still mutate `meta`, `plan`, and the transcript of a failed session), violating R-3CZP5 ("No latch is set,
     since the agent never works in that run").
  3. **Stale replayed `current_mode` bypasses `guard_not_applied` on `session/load` (`Phase::Opening`)**: During a
     Guarded Restart over `session/load`, if replayed history includes `current_mode_update("auto")` and the subsequent
     `LoadSessionResponse` supplies `modes: { availableModes: [{ id: "yolo", ... }], currentModeId: null }`, `set_modes`
     (`acp.rs:896-900`) replaces `meta.modes` with `[yolo]` without clearing `meta.current_mode` (`Some("auto")`).
     `opened()` finds `guarded_mode == None`, calls `guard_not_applied`, and `current_mode_is_guarded()`
     (`acp.rs:789-795`) returns `true` without checking that `current_mode` is in `meta.modes`, letting the Guarded
     Restart proceed when the agent only advertises `yolo`.
- How to verify: in `acp/tests.rs`, (1) during a Guarded launch with `SetConfig(model)` pending, feed
  `current_mode_update("yolo")` then answer `SetConfig` and observe `session/prompt` is sent while
  `current_mode == Some("yolo")`; (2) during a Guarded launch with `SetMode("auto")` pending, feed
  `current_mode_update("yolo")` then answer `SetMode` with `Ok` or `Err` (or feed it after `Phase::Failed`) and observe
  `yolo_latched == true`; (3) during a Guarded `session/load`, feed `current_mode_update("auto")` then answer
  `session/load` with `{"modes": {"availableModes": [{"id": "yolo", "name": "YOLO"}]}}` and observe
  `driver.view().phase == DriverPhase::Ready`.
- Fix: (1) Ignore `session/update` notifications once `self.state.phase` is `Phase::Failed { .. }`. (2) Do not latch
  `self.state.yolo` while `self.state.phase != Phase::Ready`, and clear `self.state.yolo = false` in `fail()`. (3) In
  `set_modes`, clear `self.state.meta.current_mode = None` when `modes.current_mode_id` is `None` (or verify
  `current_mode` is listed in `meta.modes` when `meta.modes` is non-empty). (4) Before transitioning
  `Phase::Configuring` -> `Phase::Ready` or sending `StartupStep::Prompt` in `next_startup_step`, re-check
  `if plan.guarded && !self.current_mode_is_guarded()` and fail via `guard_not_applied`.

possible_cover: none proposed_drop: none

### Triage notes

Recorded in `highest` per unattended bucket-uncertainty rules. The routes are established in shipped supervisor code;
the unverified premise is whether real `agy acp` emits `current_mode_update` during `SetConfig` or `session/load` replay
(`fake_acp.rs` does not exercise those sequences).

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g13/l3` (finding, verified), group `g13-direct-agent-acp-protocol-and-antigravity`, findings log line 16

## Follow-up through f677bd92

Guarded setup after a clear also misses a reported switch to an unrestricted mode outside the retained list.

From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex `gpt-6.3-astra`, high
effort). Source and contract analysis only.

### Guarded clear releases prompts after a reported switch to an unlisted unrestricted mode

Reviewer `clear/l3`, log line 59, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/acp.rs:903-913,985-996,1354-1365`

TLDR: During /clear, a Guarded agent that reports switching out of asking mode while settings are applied can receive
held prompts anyway. Source: acp.rs:1080-1096 bounds the modes retained; 1886-1892 and 1124-1131 accept a current mode
ID independently of that list. Even a recognizable unrestricted ID outside it makes current_mode_is_unrestricted false
at 903-913. Both normal completion (985-996) and gap recovery (1354-1365,2225) skip guard_not_applied and release the
queue. The same check sees only the last mode, so even a listed switch followed by a switch back does not fail the run
despite R-3CZP5, direct_agent/CONTRACT.md (tip 492-497) 'So does a Guarded clear whose new conversation the agent
reports switched to a mode that does not ask while its model or effort were being set'.

Check for an affirmative asking mode after Guarded is confirmed and fail at a disallowed update before advancing any
further setup, including on replay.

Bucket highest (defensive security, held prompts may run without asking), confidence confirmed source for fail-open and
switch-back, agent reporting unlisted ID or one beyond retained prefix required for unguarded execution, frequency
unknown; no actual agent behavior observed.

possible_cover R-3CZP5 discusses definite samples for the YOLO latch only, not accepting this guard failure.
proposed_drop false. Reviewed detail CONTRACT.md:444-448. The cap is 64 (transcript.rs:55), so this includes an
advertised mode past the retained prefix, not just inconsistent agent replies.

At tip antigravity.rs:84-115 accepts only auto/default as asking and recognizes yolo/bypass/skip/dangerous in
unrestricted modes. Keep positive safety validation separate from the display latch. No claim of such a mode list from a
specific installed agent. Synthesis at f677bd92fbe8e8a2e05117c293808c31e9ce5f61:
acp.rs:979-998,1060-1073,1159-1176,1203-1211,1460-1496,2068 show the retained-list and last-sample tests still gate
failure, while :1417-1434 orders Guarded before carry. R-3CZP5:492-497 requires failure on the reported switch during
setting application.

Bucket highest for a security check omitted in the shipped driver at prompt release, including valid mode lists above
the retained bound. Distinguish the switch-back case, which violates the required stop but does not itself demonstrate
work done without asking. No assertion that an installed agent executed an action or normally sends either sequence. No
coverage drop.
