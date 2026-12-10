# Restarting an exited or stopped direct-agent session leaves the composer permanently locked as ended

Reviewed commit: c077ca07355ee7dc386d6da49e49b9c09bb02aa8

## TLDR

When you stop (or let exit) a directly integrated agent session and then click Restart (or Restart with), the restarted
session opens in the desktop app showing 'The agent has ended. Its transcript stays here.' with no prompt editor and
refuses all input, even though the restarted agent is alive and ready.

## Details

Bucket: `high`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`) (records span commits `e527fe255`, `25e286d63`; line numbers in each section are against that
record's reviewed commit). The reviewer record below is copied from the run's findings logs.

### DirectAgentHandle::transcript carries prior-run Exited, SessionMetaUpdated, and PlanUpdated events verbatim into a Restart's snapshot.transcript, poisoning the new run's viewer state

Reviewer record `g14/f8` (finding); location:
crates/farhelm-supervisor/src/direct_agent/runtime.rs:334-345,1039-1042,1525-1534;
crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs:206-226 (commit e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: high **Confidence**: confirmed
**TLDR**: When a directly integrated agent session is restarted after exiting or while active, the supervisor copies the
previous run's raw `Exited`, `SessionMetaUpdated`, and `PlanUpdated` events verbatim into the new run's transcript.
Because viewers replay `snapshot.transcript` to build session state, the restarted session can immediately appear exited
(permanently locking out its prompt editor) or display the previous run's stale plan and model/mode metadata.
**Details**:

- `DirectAgentHandle::transcript()` (`crates/farhelm-supervisor/src/direct_agent/runtime.rs:1525-1534`), called by
  Restart in `service/core/direct_agents.rs:1653-1673` to build `DirectStart::carried`, simply calls
  `Core::transcript_events()` (`runtime.rs:1039-1042`), which returns every event in `self.transcript` verbatim—the same
  helper used by `Core::checkpoint_body()` for same-run persistence.
- `initial_checkpoint` -> `Core::fresh(..., carried)` (`runtime.rs:334-345`) seeds the new run's `self.transcript` with
  those raw events, and `Core::snapshot()` (`runtime.rs:1022-1035`) serves them verbatim in
  `DirectAgentSnapshot.transcript`. The golden fixture `restart-carried.blob` (`checkpoint/tests.rs:206-226`) explicitly
  embeds `DirectAgentOutput::Exited { code: Some(0), signal: None }` in a Restart's carried transcript.
- Concrete cross-layer failure routes (coordinating with `g21 f5`):
  1. **Permanent prompt-editor lockout on Restart of an exited/stopped session (`g21 f5`)**: `DirectAgentSnapshot`
     (`farhelm-proto/src/direct_agent.rs:196-220`) has no `exited` field. When the viewer runs `Transcript::rebuild`
     (`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:199-232`), replaying the carried
     `DirectAgentOutput::Exited` calls `self.add(Exited)` (`line 386`), which sets `self.exited = true` and is never
     cleared by `rebuild` or by subsequent live events of the new run. Restarting an exited or stopped direct-agent
     session (`session/resume`, which keeps the carried transcript instead of replacing it via `session/load`)
     permanently locks out the prompt editor.
  2. **Stale `meta` and `plan` clobbering `snapshot.meta` / `snapshot.plan`**: `Transcript::rebuild` initializes
     `self.plan = snapshot.plan` and `self.meta = snapshot.meta` _before_ replaying `snapshot.transcript`
     (`lines 207-208, 222-224`) and never restores them afterwards. Because `Core::transcript` retains
     `SessionMetaUpdated` and `PlanUpdated` (which produce no visible rows of their own) and
     `DirectAgentHandle::transcript()` carries them into the new run, replaying `snapshot.transcript` overwrites the new
     run's `snapshot.plan` and `snapshot.meta` with the previous run's stale plan and metadata (and even within a single
     run, a replay of an untrimmed `SessionMetaUpdated`/`PlanUpdated` in `snapshot.transcript` overwrites
     `snapshot.meta`/`snapshot.plan` that `transcript::snapshot()` had trimmed!).
  3. **Unclosed tool calls from a live Restart**: `service/core/direct_agents.rs:1653-1664` reads `old.transcript()`
     before closing/stopping the old agent, so restarting a working/waiting run carries `ToolCallStarted` events with no
     `ToolCallFinished`, leaving spinning tool rows above the restart separator.
- Violated contracts: `CONTRACT/sessions-restart.md` R-TK73X (carried transcript is history above a separator, not live
  state of the new run), `crates/farhelm-proto/src/direct_agent/CONTRACT.md` R-6A50T (snapshot holds the session's
  current state plus recent transcript).
- How to verify: Inspect `restart-carried.view.json` (which contains `{"code":0,"t":"exited"}` in `snapshot.transcript`
  while `status` is `NotStarted` / `exit: None`) and trace `gui/direct_agent/transcript.rs:199-232`
  (`Transcript::rebuild`) on a snapshot whose `transcript` contains a carried `Exited`, `PlanUpdated`, or
  `SessionMetaUpdated`.
- Fix: On the supervisor side, (a) have `DirectAgentHandle::transcript()` (used only for Restart's carried transcript)
  filter out run-lifecycle/state-snapshot events that do not belong to the new run (`SessionMetaUpdated`, `PlanUpdated`,
  and either strip `Exited` or convert prior-run exit to an informational `Notice` above the restart separator, plus
  close any open tool calls), and (b) consider not storing `SessionMetaUpdated`/`PlanUpdated` in `Core::transcript` at
  all since `DirectAgentSnapshot` already carries authoritative `meta` and `plan` fields (coordinating with `g21 f5` to
  also reset `self.exited` / restore `snapshot.meta` and `snapshot.plan` in `Transcript::rebuild`). **possible_cover**:
  none (cooperates with `g21 f5`) **proposed_drop**: none

### Restarting an exited/stopped direct-agent session leaves it permanently stuck as ended with no prompt editor

Reviewer record `g21/f5` (finding); location: crates/gui/farhelm-gui/src/direct_agent/transcript.rs:199-232,386-392
(commit 25e286d63).

Revised in Turn 2 with exact line numbers and verified end-to-end supervisor Restart trace.

- **Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22
- **Suggested bucket**: high
- **Confidence**: confirmed
- **TLDR**: When the user stops (or lets exit) a directly integrated agent session and then clicks Restart (or Restart
  with), the restarted session opens in the desktop app showing "The agent has ended. Its transcript stays here." with
  no prompt editor and refuses all input, even though the restarted agent is alive and ready.
- **Details**: End-to-end route verified across supervisor and GUI source:
  1. When Run #1 exits or is stopped, `Core::on_exited` (`crates/farhelm-supervisor/src/direct_agent/runtime.rs:536`)
     emits `DirectAgentOutput::Exited` into `self.transcript`.
  2. On Restart (`crates/farhelm-supervisor/src/service/core/direct_agents.rs:1653-1673`), the supervisor copies the
     previous run's transcript via `DirectAgentHandle::transcript()` -> `Core::transcript_events()` (retaining
     `Exited`), appends `DirectAgentOutput::Notice { kind: Info, text: RESTART_SEPARATOR }` (`"── restarted ──"`), and
     seeds Run #2's `Core::fresh` (`runtime.rs:309`) with `Transcript::from_events(carried, false)`. See also
     `crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v1/restart-carried.view.json`, whose
     `snapshot.transcript` ends with `{"code":0,"t":"exited"}` while `CoreStatus.exit` is `None`.
  3. When the agent resumes via `session/resume` (the primary path in
     `crates/farhelm-supervisor/src/direct_agent/acp.rs:16-19,695-709`), `out.rehydrate` is `None` (`Rehydrate::Begin`
     is only set for `Call::LoadSession` at `acp.rs:706-708`), so `runtime.rs:795-808` never sets aside or replaces
     `self.transcript`; Run #1's `Exited` event remains in `Core::snapshot()` (`runtime.rs:1022-1035`) for the entire
     restarted run. Even under `session/load`, any attach before `Call::LoadSession` starts receives the carried
     `Exited`.
  4. `DirectAgentSnapshot` (`crates/farhelm-proto/src/direct_agent.rs:196-220`) has no `exited` field. When the desktop
     app attaches and runs `Transcript::rebuild(snapshot)`
     (`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:199-232`), replaying `snapshot.transcript` hits Run #1's
     `DirectAgentOutput::Exited` (`transcript.rs:386-392`), setting `self.exited = true`. Because `Transcript` never
     clears `self.exited` on subsequent events or after replay, `transcript.exited()` remains `true` permanently.
  5. In `view.rs`, `composer()` returns `None` (`view.rs:2336`), `turn_header()` displays `"ended"` (`view.rs:2100`),
     `render()` draws `ENDED_TEXT` (`view.rs:2842`), `can_send()` returns `false` (`view.rs:1142`), and
     `drop_unsendable()` drops any queued prompts (`view.rs:966`).
  - **How to verify**: Feed a `DirectAgentSnapshot` whose `transcript` contains
    `[UserPrompt, AssistantTextDelta, Exited { code: Some(0), signal: None }, Notice { kind: Info, text: "── restarted ──" }, SessionMetaUpdated(..)]`
    into `Transcript::apply` (or `DirectAgentView` in `tests.rs`). Observe `transcript.exited() == true`,
    `!h.has_element(COMPOSER_ID)`, and `test_support::drawn(h.cx, ENDED_ID)`.
  - **Fix**: Add an explicit `exited: bool` field (`#[serde(default, skip_serializing_if = "std::ops::Not::not")]`,
    wire-additive per `R-GHG95`) to `DirectAgentSnapshot` populated from `self.exit.is_some()` in
    `runtime.rs:1022-1035`, and assign `self.exited = snapshot.exited` at the end of `Transcript::rebuild` (after
    replaying `snapshot.transcript`), matching `turn`, `held`, and `asks`. Add a test in `transcript.rs`/`tests.rs`
    covering a snapshot with a carried `Exited` followed by a restart separator.
- **possible_cover**: none
- **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g14/f8` (finding, duplicate), group `g14-direct-agent-runtime-and-checkpoint`, findings log line 24
- `g21/f5` (finding, verified), group `g21-gui-direct-agent-transcript-and-tests`, findings log line 14
