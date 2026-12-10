# Desktop app ignores the supervisor's observed-YOLO latch for Antigravity (ACP), showing a Guarded shield on escalated sessions

Reviewed commit: c077ca07355ee7dc386d6da49e49b9c09bb02aa8

## TLDR

When a Guarded Antigravity (ACP) session switches mid-run to an unrestricted (YOLO) mode, the desktop app ignores the
supervisor's YOLO latch and keeps showing a green Guarded shield on the session row, omits 'YOLO observed' on the hover
summary card, and displays a green Guarded shield on agent prompt approval cards targeting that session. Bucket
uncertain between `highest` and `high` because the observed-YOLO shield is display-only, though it directly
misrepresents the target's safety state on prompt approval cards.

## Details

Bucket: `highest`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### GUI ignores supervisor screen_yolo latch for Antigravity (ACP), leaving Guarded shield unescalated on rows and prompt approval cards

Reviewer record `g23/f2` (finding); location: crates/gui/farhelm-gui/src/harness.rs:122 (commit d3fe68d45, left
unaddressed in 25e286d63).

- **Reviewed commit**: d3fe68d45d4a568c0d24bd777a032611ca23cfa4 (and 25e286d63a03e492e3a73b84ca6c84f641a47c22)
- **Suggested bucket**: highest (uncertainty noted: the observed-YOLO shield is display-only under R-9K96Q, not a helm
  admission gate, so a human triager could weigh `high` vs `highest`; however, because the unescalated green Guarded
  shield is also rendered on `ApprovalAction::Prompt` approval cards when another agent requests permission to send a
  prompt into the escalated session, it directly misrepresents the target session's safety checks during a security
  approval decision — recorded as `highest` per `review_feedback_queue/AGENTS.md`, "Priority buckets")
- **Confidence**: confirmed
- **TLDR**: When a Guarded Antigravity (ACP) session switches mid-run to an unrestricted (YOLO) mode, the desktop app
  ignores the supervisor's YOLO latch and continues showing a green Guarded shield on the session row, omits "YOLO
  observed" on the hover summary card, and shows a green Guarded shield on prompt approval cards targeting that session.
- **Details**: Per `CONTRACT/session-status-row.md` R-X3YRS ("A directly integrated agent has no status line to read:
  its protocol reports the mode, and a switch to an unrestricted mode during the run latches the same evidence for the
  rest of that run"), R-P951M, R-XJB4D, and `crates/gui/farhelm-gui/src/harness/CONTRACT.md` R-XK5ZE, the supervisor
  latches `core.yolo_latched` when an ACP agent enters an unrestricted mode
  (`crates/farhelm-supervisor/src/direct_agent/antigravity.rs:89-94`,
  `crates/farhelm-supervisor/src/direct_agent/acp.rs:907`) and publishes it in `SessionInfo::screen_yolo`
  (`crates/farhelm-supervisor/src/service/status.rs:509-513`). The helm forwards `screen_yolo` on both `SessionRow` and
  `ApprovalAction::Prompt` (`crates/farhelm-helm/src/agent_requests.rs:2965`). However, Commit #123 placed
  `LaunchHarness::AntigravityAcp` in the `=> None` arm of `harness::screen_yolo_mode`
  (`crates/gui/farhelm-gui/src/harness.rs:111-128`), and Commit #125 never updated it. Every GUI consumer gates
  escalation through `permission::observed_yolo_mode` (`crates/gui/farhelm-gui/src/permission.rs:111-119`), which calls
  `launch.agent_type().and_then(harness::screen_yolo_mode).filter(|_| screen_yolo)`. Because
  `screen_yolo_mode(LaunchHarness::AntigravityAcp)` is `None`:
  1. `permission::permission(launch, true)` (`crates/gui/farhelm-gui/src/permission.rs:127-136`) returns
     `Shield::Shielded` (green plain shield) instead of `Shield::Yolo` (amber slashed shield).
  2. `session_list/row_marks.rs:179-184` (`Description::of`) never prepends the observed-YOLO paragraph to the shield
     hover/screen-reader description.
  3. `session_list/summary.rs:293-295` (`agent_line`) never appends `", YOLO observed"` to the row hover summary card
     (violating R-XJB4D).
  4. `approvals/model.rs:991-993` (`Chips::of`) renders a green Guarded shield chip on `ApprovalAction::Prompt` cards
     even when `screen_yolo: true`.
  - **How to verify**: Call `permission::permission(&launch, true)` and `Description::of(&launch, true, None)` for a
    Guarded `LaunchHarness::AntigravityAcp` `SessionLaunch::Agent` — `permission()` returns `Some(Shield::Shielded)` and
    `observed_yolo_mode()` returns `None`.
  - **Fix**: Have `harness::screen_yolo_mode` (or a structured observed-YOLO descriptor distinguishing status-line vs
    protocol observation so `session_list/row_marks.rs:180-183` does not falsely say "on the agent's status line" for a
    direct agent — e.g., naming the unrestricted protocol mode) return `Some(...)` for `LaunchHarness::AntigravityAcp`,
    update `harness.rs`'s `each_status_line_reading_names_its_agents_own_words` test, and add a test in
    `session_list/row_marks_tests.rs` and `approvals/model_tests.rs` verifying that `screen_yolo: true` escalates a
    Guarded `AntigravityAcp` session's shield, hover description, summary card, and prompt approval chip.
- **possible_cover**: none
- **proposed_drop**: none

### Triage notes

Recorded in `highest` per unattended bucket-uncertainty rules: while the observed-YOLO shield is display-only (R-9K96Q),
it is also shown on `ApprovalAction::Prompt` approval cards where the user decides whether to let another agent prompt
that session.

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g23/f2` (finding, verified), group `g23-gui-launcher-sessions-settings`, findings log line 2
