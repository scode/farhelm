# Close direct-agent, agent-host, and /clear test and fixture gaps

- Repository: `scode/farhelm` (the checkout the executing session runs in; every repository path below is
  repo-relative).
- Plan slug: `direct-agent-test-gaps`
- Dependencies: runs after `plans/queue/direct-agent-supervisor-lifecycle.md` (do not start until every listed plan has
  landed and left `plans/queue/INDEX.md`).

## The goal

Execute the 8 triaged review-feedback outcome(s) listed below from `TRIAGE_OUTCOMES.md` in accordance with
`review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": **one reviewable commit, bookmark, and
draft PR per outcome** in a single linear stack.

Each PR carries:

- the agreed code, test, documentation, and/or specification changes for its outcome (never split `fix spec+code` across
  PRs);
- removal of its `review_feedback_queue/<file>` file and its line in `review_feedback_queue/INDEX.md`;
- graduation of its entry from `TRIAGE_OUTCOMES.md` to the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final
  `Execution:` field recording the jj change ID, bookmark, and backfilled draft PR URL;
- any required changelog fragment per `AGENTS.md`, "Changelog fragments";
- any spec rule edit from `## Spec compliance` that belongs to the behavior that PR changes.

Planned stack (one draft PR per outcome):

1. PR 01 (`plan/direct-agent-test-gaps/01-agent-host-accounting-and`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-agent-host-accounting-and-test-gaps.md`
   (`review_feedback_queue/trailing-agent-host-accounting-and-test-gaps.md`)
2. PR 02 (`plan/direct-agent-test-gaps/02-direct-agent-test-and`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-direct-agent-test-and-helper-gaps.md`
   (`review_feedback_queue/trailing-direct-agent-test-and-helper-gaps.md`)
3. PR 03 (`plan/direct-agent-test-gaps/03-clear-checkpoint-tests`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-clear-checkpoint-tests.md` (`review_feedback_queue/trailing-clear-checkpoint-tests.md`)
4. PR 04 (`plan/direct-agent-test-gaps/04-clear-fake-resume`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-clear-fake-resume.md` (`review_feedback_queue/trailing-clear-fake-resume.md`)
5. PR 05 (`plan/direct-agent-test-gaps/05-cancelled-command-fixture`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-cancelled-command-fixture.md` (`review_feedback_queue/trailing-cancelled-command-fixture.md`)
6. PR 06 (`plan/direct-agent-test-gaps/06-clear-mode-test`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-clear-mode-test.md` (`review_feedback_queue/trailing-clear-mode-test.md`)
7. PR 07 (`plan/direct-agent-test-gaps/07-checkpoint-reserve-test`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-checkpoint-reserve-test.md` (`review_feedback_queue/trailing-checkpoint-reserve-test.md`)
8. PR 08 (`plan/direct-agent-test-gaps/08-clear-gap-test`): `TRIAGE_OUTCOMES.md` heading `## trailing-clear-gap-test.md`
   (`review_feedback_queue/trailing-clear-gap-test.md`)

### Acceptance criteria and execution complexity gate

Each PR must satisfy the verbatim **Completion criteria** recorded in its `TRIAGE_OUTCOMES.md` entry (quoted below under
`## Decisions already made`), the maintainer's 2026-12-13 planning answers below, and all applicable spec rules in
`## Spec compliance`.

**Execution complexity gate:** On every code-changing outcome, if implementing the fix reveals significant complexity
that this plan did not anticipate, stop before building complex unapproved machinery, push consistent earlier PRs, and
use `queue block` (`plans/.agents/executing.md`, "Executing one plan", step 10) to explain the cause so the maintainer
can decide whether to simplify, drop, or accept the complexity. This is a judgment gate on actual complexity, not a
line-count threshold.

## Decisions already made

### Global planning decisions (maintainer submission, 2026-12-13)

- **Execution mode:** Explicit No-workhorse mode (no `scode-galaxy-brain` or `scode-model-routing`).
- **Per-PR review gate:** Single fresh-context Opus 5.5 agent at high effort with the general review charter (no swarm).
- **Complexity gate:** Actual-complexity gate only (block via `queue block` on unexpected significant complexity; no
  line-count gate).

### Plan-specific settled design and scope decisions (maintainer submission, 2026-12-13)

- **For the agent-host input-buffer accounting discrepancy, should we update the docs to match the current bound or
  raise the per-segment memory charge?** Settled choice: Keep the current 64-byte charge and update the comment and
  module docs to describe the actual ~2x worst-case bound (zero behavior change) Context: The agent host charges 64
  bytes per queued input segment against its memory cap, while the segment struct itself grew slightly (so worst-case
  memory is ~2x the nominal cap rather than ~1.5x, still well inside the overall limit).

### Settled triage outcomes (verbatim from `TRIAGE_OUTCOMES.md`)

The entries below preserve the maintainer's triage decisions and completion criteria verbatim so the executor and
independent reviewers can check every implementation choice against the original record.

#### PR 01: `trailing-agent-host-accounting-and-test-gaps.md`

- Outcome: `fix spec+code`.
- Assessment: Confirmed on current main (04a8d5a6) across all 5 distinct sub-items (from 6 reviewer records, with
  `g07/f2` and `g08/f2` overlapping): 1. `g07/f1` — `INPUT_COST` accounting (`crates/agent-host/src/tunables.rs:31-39`,
  `crates/agent-host/INTERNALS.md:86,106-108` `R-WK4CM`): `InputSegment` (`crates/agent-host/src/host.rs:141-150`) has
  four fields (`Vec<u8>`, `usize`, `u64`, `u64` = 48 bytes on 64-bit), whereas `tunables.rs:32-38` and
  `INTERNALS.md:107-108` still quote terminal-host's 32-byte entry and "< 1.5x" budget (actual worst-case 1-byte `Input`
  overhead is ~1.7x-2.0x of `MAX_PENDING_INPUT`). Still bounded within `CONTRACT.md` `R-44FSA`; requires choosing either
  updating `R-WK4CM` + doc comment to ~2x, or bumping `INPUT_COST` (e.g., to 96) and updating `R-WK4CM`'s table. 2.
  `g07/f2` + `g08/f2` — oversized `Checkpoint` wire exception & host-decoder per-field ceilings
  (`crates/agent-host/tests/protocol_codec.rs:773-823,942-1074`, `tests/host_lifecycle.rs`, `src/host.rs`): production
  code satisfies `R-WBBN6` and `R-7ZG3F` (decoding `Checkpoint` with `MAX_FRAME` so `blob.len() > MAX_CHECKPOINT` gets
  `CheckpointRejected::TooLarge` without closing the connection), and `decode_host_v1` checks per-field limits, but no
  codec or host test exercises a `MAX_CHECKPOINT + 1` `Checkpoint` frame on the wire or `decode_host` rejecting
  oversized `CheckpointRecord`, `Output`, `InfoReply.tag`, or wire `Error.message`. 3. `g08/f1` — simultaneous
  checkpoint rejection precedence (`crates/agent-host/tests/journal_model.rs:716-749`):
  `checkpoint_rejections_come_in_order` (cited as `enforced_by` for `R-7ZG3F`) tests `TooLarge`, `BeforeCurrent`, and
  `AfterEnd` only in isolation, never testing `TooLarge` + `BeforeCurrent` or `TooLarge` + `AfterEnd` together.
  Production code in `src/journal.rs` currently checks them in the right order. 4. `g09/f2` — `pre_exec` low fd
  collision (`crates/agent-host/tests/host_process.rs:431-455`):
  `descriptors_are_not_inherited_and_the_host_does_not_pin_a_directory` sets `target = if leak_fd == 7 { 8 } else { 7 }`
  and calls `dup2(leak_fd, target)` in `pre_exec` with `stdin(Stdio::piped())`. Under standard fd allocation (0..2
  stdio, 3 `leak`, 4..5 stdin pipe, 6..7 `std::process::Command`'s exec-error pipe), `dup2` onto fd 7 closes the
  exec-error pipe before `execve()` completes, weakening the post-exec premise check (note: stdlib pipe fd numbering
  verified by source analysis, not runtime trace; using a high fd such as 64/65 avoids collision regardless). 5.
  `g09/f3` — `StreamClosed` live-pipe test gap (`crates/agent-host/tests/host_lifecycle.rs`, `host_process.rs`,
  `src/host.rs`): zero references to `StreamClosed` in `host_lifecycle.rs`, `host_process.rs`, or `src/host.rs` (only
  unit-tested in `protocol_codec.rs` and `journal_model.rs`), leaving `R-W8GJX`'s independent single-pipe close
  unverified on real OS pipes (also `InfoReply` during `EXIT_DRAIN_TIME` under `R-BEYC2` and `Shutdown` stdin cutoff
  under `R-2EFTN` are not tested at the process level in `host_lifecycle.rs`). No production bugs; all 5 sub-items are
  internal documentation/accounting accuracy and test-coverage/test-hygiene improvements.
- Decision: Accepted Q7 per-item recommendation (`fix spec+code`: Because running agent hosts outlive Farhelm updates
  and cannot easily be patched in place, tightening the descriptor-leak test, pinning the real-pipe close behavior, and
  fixing the oversized-checkpoint and rejection-precedence tests is worthwhile low-risk insurance alongside correcting
  the internal memory-charge note.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Address the five confirmed sub-items in `crates/agent-host/`: 1. Resolve `INPUT_COST` vs
  `InputSegment` (48 bytes) in `crates/agent-host/src/tunables.rs` and `crates/agent-host/INTERNALS.md` (`R-WK4CM`) —
  either update the prose to reflect the ~2× worst-case bound or raise `INPUT_COST` (e.g., to 96) and update `R-WK4CM`'s
  table. 2. Add tests in `crates/agent-host/tests/protocol_codec.rs` (and an in-process `src/host.rs` test) verifying
  `ClientMessage::Checkpoint` with `MAX_CHECKPOINT + 1` bytes decodes and yields `CheckpointRejected::TooLarge` on an
  open connection (`R-WBBN6`, `R-7ZG3F`), plus `decode_host` refusals for oversized `CheckpointRecord`, `Output`,
  `InfoReply.tag`, and wire `Error.message`. 3. Update `checkpoint_rejections_come_in_order` in
  `crates/agent-host/tests/journal_model.rs` to assert `TooLarge` takes precedence over both `BeforeCurrent` and
  `AfterEnd` when combined. 4. Change `target` in `crates/agent-host/tests/host_process.rs`
  (`descriptors_are_not_inherited_and_the_host_does_not_pin_a_directory`) to a high fd (e.g., 64, fallback 65) so
  `pre_exec` `dup2` cannot collide with `Command::spawn`'s internal exec-error pipe. 5. Add a real-pipe process-level
  test in `crates/agent-host/tests/host_lifecycle.rs` verifying independent `StreamClosed` records per pipe (`R-W8GJX`)
  while the other pipe keeps streaming and the child stays alive, and cite it in `crates/agent-host/CONTRACT.md`
  `R-W8GJX`. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 02: `trailing-direct-agent-test-and-helper-gaps.md`

- Outcome: `fix code`.
- Assessment: Verified on main (04a8d5a6). Bundled 6 sub-items; 5 of 6 fully confirmed and 1 of 6 partly confirmed (4 of
  5 cited rule IDs are wrong, 1 is right): 1. [g05/f2, confirmed]
  crates/farhelm-supervisor/src/service/request_modes.rs:193-203 still comments that the SyncCredentialFile conformance
  case performs "A real write (with its fsyncs) into the fixture's own state directory", whereas
  crates/farhelm-supervisor/src/service/handlers.rs:11287-11298 runs on an undeclared connection and asserts
  ErrorKind::Unauthorized returned immediately by credential_files.rs:232-234 before validate() or spawn_blocking. 2.
  [g12/f2, confirmed] crates/farhelm-supervisor/src/service/core.rs:32906-32921 hook_snapshot(AgentKind::AntigravityAcp)
  passes "agy" to program_snapshot (core.rs:18646-18675), which returns AgentKind::Antigravity with resume_template
  Some(["agy", "--conversation", "{conversation}"]); pre-existing AgentKind::Antigravity => "antigravity" also falls
  through to AgentKind::Generic. No current test calls hook_snapshot(AgentKind::AntigravityAcp). 3. [g18/f2, confirmed]
  crates/farhelm/tests/e2e/direct_agents.rs:1147-1169 login_shell_keeps_the_protocol_apart sets only HOME and SHELL in
  launch_env, omitting ZDOTDIR; ambient ZDOTDIR leaks into zsh -l -i and breaks the_protocol_survives_a_login_zsh. 4.
  [g18/f4, partly confirmed] In crates/farhelm/tests/e2e/direct_agents.rs, four rule-ID citations are genuinely
  unrelated: R-5JTFV at line 1744 (stop_leaves_the_final_transcript_viewable), R-ZD519 at line 494
  (a_direct_agent_starts_streams_and_takes_prompts_from_viewers_and_agents), R-HADPJ at line 1037
  (a_pending_permission_survives_a_supervisor_restart), and R-AE47K at line 1197
  (an_output_gap_while_no_supervisor_reads_is_recovered). However, R-2FVZK at line 1037 IS accurate:
  CONTRACT/session-status-row.md:453-460 explicitly covers direct-agent status restoration after supervisor restart and
  cites a_pending_permission_survives_a_supervisor_restart in enforced_by. 5. [g18/f5, confirmed] All tests in
  crates/farhelm/tests/e2e/direct_agents.rs use scopeless_seams() (ScopeManager::disabled()), and no test in crates/
  combines agent-stdio (protocol_stdio_command) with launch-wrapped/systemd-run --scope or Mac version-lock hold
  (R-HRGEV). 6. [g19/f5, confirmed] crates/farhelm-helm-client/src/fake/terminal.rs:432-441 sets delivered solely from
  phase and attachment without running Codec::encode, diverging from Stream::<C>::serve in
  crates/farhelm-helm-client/src/terminal.rs:869-875 which drops the whole input group on encode failure. Runtime tests
  were not run (read-only verification).
- Decision: Accepted Q7 per-item recommendation (`fix code`: The four comment, citation, helper, and zsh-isolation fixes
  are tiny cleanups, and tightening the desktop test fake plus adding launch-wrapper pipe-handoff tests closes concrete
  regression blind spots (one of which already let a real pipe leak slip past tests).) on the 2026-12-12 triage page
  (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Update the stale SyncCredentialFile comment in
  crates/farhelm-supervisor/src/service/request_modes.rs; fix hook_snapshot in
  crates/farhelm-supervisor/src/service/core.rs so AgentKind::AntigravityAcp (and Antigravity) return matching
  IntegrationSnapshots with resume_template: None for AntigravityAcp; add ZDOTDIR to launch_env in
  login_shell_keeps_the_protocol_apart in crates/farhelm/tests/e2e/direct_agents.rs; replace the four mismatched rule-ID
  citations (R-5JTFV, R-ZD519, R-HADPJ, R-AE47K) in direct_agents.rs while keeping R-2FVZK; add direct-agent protocol fd
  handoff tests covering Linux launch-wrapped/systemd-run --scope (probed_scope_manager) and macOS hold; and check
  Codec::encode in FakeStream::act (crates/farhelm-helm-client/src/fake/terminal.rs) with parity test coverage. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 03: `trailing-clear-checkpoint-tests.md`

- Outcome: `fix code`.
- Assessment: All 4 of 4 sub-items confirmed on main (04a8d5a6) by source inspection; none are fixed or covered by
  queued plans, BUGS.md, or FILTER.md: (1) restore/r1 —
  crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs:236-264,681-722: all three format-1 negative test cases
  ("a clear setting up", "a clear opening", "a clear's message alone") retain an unwritten OutboundKind::NewConversation
  or ClearSetup in intents, so only_format_one (checkpoint.rs:326-341) rejects every one at the intent check (:327-336)
  and never reaches driver_state_in_format_one (:337 / acp.rs:2600-2621). (2) restore/r13 — checkpoint/tests.rs:336-347
  defines six format-2 golden blobs (initial, restart-carried, mid-turn, restart-plan, clear-opening,
  clear-configuring), but format_two_golden_checkpoints_are_adopted (runtime/tests.rs:2704-2784) adopts only three
  (initial, clear-opening, clear-configuring) against a real agent host, leaving mid-turn, restart-carried, and
  restart-plan decoded in memory only, contrary to R-AE47K ("The golden blobs are adopted by a real runtime against a
  real host, not only decoded"). (3) clear/l6 — a_restored_clear_finishes_where_the_saved_one_stood
  (acp/tests.rs:3405-3453) loops while agent.sent.last()["method"] == "session/set_config_option"; if both carried
  settings were skipped, the loop runs zero times and all final assertions still pass. (4) restore/r30 —
  runtime/tests.rs:2736-2755 (clear-opening golden adoption) waits only for SessionStatus::Idle and conversation ==
  Some("s1"), which becomes true immediately on session/new reply while still in Phase::Clearing (before Guarded mode
  and carried model/effort setup finishes), so it would pass even if setup got stuck and never accepted prompts. No live
  runtime bugs are alleged; test-only coverage gaps. Runtime execution not run.
- Decision: Accepted Q7 per-item recommendation (`fix code`: Checkpoint compatibility across supervisor upgrades is a
  permanent contract, and all four fixes are clean, test-only improvements that close real blind spots (especially
  real-host adoption of all format-2 golden fixtures and actually reaching the format-1 driver check).) on the
  2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Fix all four test gaps in crates/farhelm-supervisor/src/direct_agent/: (1) in
  checkpoint/tests.rs, add format-1 refusal cases with empty intents so driver_state_in_format_one is actually exercised
  for Clearing, pending NewConversation, and Carry steps; (2) in runtime/tests.rs, adopt the remaining format-2 golden
  blobs (mid-turn, restart-carried, restart-plan) against a real agent host per R-AE47K; (3) in acp/tests.rs
  (a_restored_clear_finishes_where_the_saved_one_stood), assert the exact two carried model and effort
  session/set_config_option requests in order before Phase::Ready; (4) in runtime/tests.rs
  (format_two_golden_checkpoints_are_adopted clear-opening case), send a prompt after s1 appears and verify its turn
  completes in s1 so setup completion is proven. If execution reveals significant complexity the plan didn’t anticipate,
  use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file
  and its index entry.
- Execution: pending.

#### PR 04: `trailing-clear-fake-resume.md`

- Outcome: `fix code`.
- Assessment: Confirmed in crates/farhelm-fixtures/src/fake_acp.rs:327-358 on main (04a8d5a6). session/load and
  session/resume assign self.session from params.sessionId without incrementing self.sessions_opened or avoiding
  already-used IDs. When a fresh fake-acp process resumes its configured --session-id after Restart, the first
  session/new (/clear) increments sessions_opened to 1 and returns self.options.session_id (the same ID) after resetting
  mode/model/thought to defaults. AcpDriver::new_conversation_opened
  (crates/farhelm-supervisor/src/direct_agent/acp.rs:1366-1373) rejects a duplicate ID under R-BWGME.
  crates/farhelm/tests/e2e/direct_agents.rs:633-724 covers /clear then Restart only. Test-fixture-only bug (R-20YJ5
  keeps farhelm-fixtures out of shipped binaries); no runtime/vendor evidence needed.
- Decision: Accepted Q7 per-item recommendation (`fix code`: It is a very small test-fixture fix that prevents a subtle
  trap whenever a future test exercises clearing a conversation after a Restart.) on the 2026-12-12 triage page
  (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Update crates/farhelm-fixtures/src/fake_acp.rs so session/new never returns the conversation ID
  already active from session/resume or session/load (advance sessions_opened or skip colliding IDs). Add end-to-end
  coverage in crates/farhelm/tests/e2e/direct_agents.rs for Restart followed by /clear. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 05: `trailing-cancelled-command-fixture.md`

- Outcome: `fix code`.
- Assessment: Confirmed in crates/farhelm-fixtures/src/fake_acp.rs:485-496,529-536,548-557 on main (04a8d5a6). When a
  slow or await turn is interrupted (Wait::Cancelled), run_turn sets stop = 'cancelled' and breaks, then lines 551-557
  unconditionally emit tool_call_update with status 'completed' for every call in self.running before replying
  {stopReason: 'cancelled'}. AcpDriver::update_tool (acp.rs:2145-2149) then marks those calls Completed and removes them
  from open_tools before end_turn (acp.rs:1654-1662) can emit Cancelled. Real Antigravity behavior (R-7SXR6) reports
  cancelled commands failed/ended, not completed. Existing driver unit test
  acp/tests.rs::cancelling_after_a_mid_turn_prompt_ends_the_carried_commands feeds the driver directly, bypassing
  fake_acp. Test-fixture-only issue (R-20YJ5 keeps farhelm-fixtures unshipped).
- Decision: Accepted Q7 per-item recommendation (`fix code`: It is a very small fixture fix that makes the fake agent
  match real Antigravity cancellation behavior so future end-to-end tests do not get misled.) on the 2026-12-12 triage
  page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Update crates/farhelm-fixtures/src/fake_acp.rs so that when a turn ends with stop == 'cancelled',
  running/carried tool calls are reported failed (or left without a completed update for the driver's cancellation
  fallback) rather than completed. Add an end-to-end test exercising cancellation of carried commands. If execution
  reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and
  continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 06: `trailing-clear-mode-test.md`

- Outcome: `fix code`.
- Assessment: Confirmed in crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs:236-263,
  crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs:1878-1904, and runtime.rs:1259-1274 on main (04a8d5a6).
  clearing_core(true) leaves the initial ClearSetup mode-switch intent (id 6) assigned at 8192 in core.intents. In
  a_clears_setup_is_told_apart_from_other_protocol_messages, the discarded subcase appends a later Protocol
  (method-not-found) intent, assigns it at 16384, and calls acknowledged(end, InputOutcome::Discarded).
  runtime.rs:1266-1271 removes only that Protocol intent, leaving the earlier ClearSetup mode-switch intent at
  intents.back(). Feeding the id=6 mode reply and asserting intents.back().map(|i| i.kind) ==
  Some(OutboundKind::ClearSetup) therefore passes even if the carried model step was never queued at all, and
  acknowledging a later intent while an earlier one is unacknowledged also violates the host's in-order acknowledgment
  contract. Test-only flaw.
- Decision: Accepted Q7 per-item recommendation (`fix code`: A test whose assertion can pass even when the behavior
  under test is completely broken gives false confidence, and fixing it is a few lines in one unit test.) on the
  2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In
  crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_clears_setup_is_told_apart_from_other_protocol_messages,
  acknowledge the initial ClearSetup mode-switch intent as Written before discarding the later Protocol intent, then
  assert that the mode reply appends a new ClearSetup intent carrying the expected session/set_config_option model
  payload. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 07: `trailing-checkpoint-reserve-test.md`

- Outcome: `fix code`.
- Assessment: Confirmed in source on main (04a8d5a6). Production code in
  crates/farhelm-supervisor/src/direct_agent/runtime.rs:100,801-805 correctly reserves INTENT_HEADROOM (64) slots below
  checkpoint::MAX_INTENTS (4096) when admitting viewer/agent input
  (`self.intents.len() + INTENT_HEADROOM > MAX_INTENTS`). However, its enforcing test cited by R-PS4ZX
  (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:326-335),
  `input_is_refused_before_unwritten_messages_outgrow_a_checkpoint` at
  crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs:305-325, only asserts `taken > 16`, refusal string
  equality, `core.intents.len() <= checkpoint::MAX_INTENTS`, and that the checkpoint decodes. Removing
  `+ INTENT_HEADROOM` from runtime.rs:802 would still pass every assertion in the test. Not covered_plan:
  plans/queue/agent-launch-and-mode.md PR 04 (`trailing-direct-agent-unbounded-intents-brick-checkpoint.md`) addresses
  bounding automatic replies and released batches across producers, not specifically pinning the 64-slot viewer
  admission threshold in this test. Production behavior complies with R-PS4ZX, so not clearly_settled.
- Decision: Accepted Q7 per-item recommendation (`fix code`: The test is explicitly cited as enforcing the reserve rule,
  and pinning the exact headroom threshold is a tiny, low-risk test edit that prevents silent regressions (though
  discarding is also reasonable if you prefer not to spend a PR on a test-only tightening).) on the 2026-12-12 triage
  page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Tighten `input_is_refused_before_unwritten_messages_outgrow_a_checkpoint` in
  crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs so it asserts the exact INTENT_HEADROOM (64) reserve
  boundary (admitting while `intents.len() + INTENT_HEADROOM <= MAX_INTENTS`, refusing once fewer than 64 slots remain)
  in addition to checkpoint decodability. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

#### PR 08: `trailing-clear-gap-test.md`

- Outcome: `fix code`.
- Assessment: Confirmed in source on main (04a8d5a6). Production code in
  crates/farhelm-supervisor/src/direct_agent/runtime.rs:230-241 properly filters out cut post-gap fragments using
  `is_whole_json_object(&line)` so they never reach `driver.on_line`. However, the enforcing test cited by R-2G0T3
  (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:375-377,391), `a_whole_message_right_after_a_gap_is_kept` at
  crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs:1765-1805, asserts in its docstring that "The rest of a
  line the gap did cut must still never reach the driver" but only asserts
  `cut.status().conversation.as_deref() == Some("s1")` after feeding the cut fragment and `Some("s2")` after the
  subsequent valid answer. If `runtime.rs:238` stopped filtering and forwarded the cut fragment to `AcpDriver::on_line`
  (acp.rs:2194-2213), `acp.rs` would fail JSON parsing, emit a noise warning notice, leave the conversation at `s1`, and
  still switch to `s2` on the next answer—so the test would still pass. Pure test-coverage gap; production code already
  obeys R-2G0T3, so not clearly_settled; no filter covers test gaps.
- Decision: Accepted Q7 per-item recommendation (`fix code`: The test is explicitly cited as enforcing post-gap message
  handling and its docstring already promises to test that cut fragments never reach the driver; adding a 2-line
  assertion closes the hole cleanly (though discarding is also fine if you don't want a test-only PR).) on the
  2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In `a_whole_message_right_after_a_gap_is_kept`
  (crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs), drain `cut.take_fresh()` right after feeding the cut
  fragment (before feeding the valid `s2` reply) and assert that no warning/noise notice was emitted, proving the cut
  fragment was dropped before reaching the driver. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the
  feedback file and its index entry.
- Execution: pending.

## Implementation outline and requirement sources

Keep the three requirement sources below distinct during execution and review:

1. **Maintainer requests and settled decisions:** The verbatim `TRIAGE_OUTCOMES.md` entries and 2026-12-13 planning
   decisions in `## Decisions already made`, plus the approved rule texts in `## Spec compliance`. Only the maintainer
   (or a `## Decisions` entry added later) may relax or reverse these.
2. **Binding repository constraints:** `AGENTS.md` (especially "The live install is off-limits", "Sharing the machine
   with other agents", "Code rules", "Conventional Commits", "Changelog fragments", and "Tests and validation"),
   `plans/AGENTS.md`, `plans/.agents/executing.md`, `plans/.agents/outside-files.md`,
   `review_feedback_queue/.agents/execute-outcomes.md`, `.agents/spec-compliance-review.md`, `.agents/validation.md`,
   `.agents/test-evidence.md`, `.agents/test-authoring.md` (whenever changing tests or fixtures), and every applicable
   module spec in `## Spec compliance`.
3. **Planner-proposed implementation outline (below):** Repository-grounded guidance from the fresh-context planning
   scope review, identifying existing mechanisms to reuse, traps to avoid, and stack ordering. The executor may replace
   or simplify planner-proposed mechanics when a smaller coherent design still satisfies all maintainer decisions and
   binding constraints (logging consequential choices as `DECISION`).

### Planner-proposed outline and reuse guidance

Scope and reuse review of `direct-agent-test-gaps` found no unnecessary new subsystems across the 8 PRs, but identified:
(1) a missing cross-plan dependency on `direct-agent-supervisor-lifecycle` (its PR 05 fixes the `keep-version` fd 40/41
leak in `session_hold.rs` that PR 02's macOS hold test would otherwise fail against on `main`, and both tests should
share `crates/farhelm/tests/session_hold.rs` without duplicating assertions); (2) one unresolved fork left open in
`outcomes.md` for PR 01 (`INPUT_COST = 64` prose update vs bumping to `96` in `tunables.rs` and `INTERNALS.md` R-WK4CM);
and (3) concrete reuse/simplification guidance for PR 02 (`fn(&I) -> bool` on `FakeStream` reusing `Codec::encode`
without exposing `Codec` or inventing a duplicate trait; keeping `program_snapshot` separate from `hook_snapshot`), PR
03 (sharing golden-adoption helpers between v1 and v2 in `runtime/tests.rs`), PR 05 (omitting `"completed"` on cancel in
`fake_acp.rs` to exercise `AcpDriver::end_turn`'s `ToolOutcome::Cancelled` path), and PR 01 (avoiding scope creep beyond
the 5 completion criteria).

Plan dependency: update `Dependencies` from `none` to `direct-agent-supervisor-lifecycle.md` (PR 02's macOS
`agent-stdio` + `hold` test depends on `direct-agent-supervisor-lifecycle` PR 05 closing fds 40/41 in
`session_hold::start_keeper`).

PR 01 (`trailing-agent-host-accounting-and-test-gaps.md`): Update `crates/agent-host/src/tunables.rs:31-39` and
`crates/agent-host/INTERNALS.md:86,106-108` (`R-WK4CM`) per chosen `INPUT_COST` option. Extend
`malformed_frames_are_refused` and `invalid_bodies_are_refused` in `crates/agent-host/tests/protocol_codec.rs` (reusing
local `refused` and `host` closures) for `MAX_CHECKPOINT + 1` decode and host-decoder field ceilings
(`CheckpointRecord`, `Output`, `InfoReply.tag`, `Error.message`). Extend `a_whole_session_in_process` (or a sibling test
reusing `serve()`) in `crates/agent-host/src/host.rs:1790-1869` for wire `MAX_CHECKPOINT + 1` ->
`CheckpointRejected::TooLarge` + `conn.info()`. Extend `checkpoint_rejections_come_in_order` in
`crates/agent-host/tests/journal_model.rs:716-749` with simultaneous `TooLarge` + `BeforeCurrent`/`AfterEnd`. Raise
`target` fd to 64/65 in `crates/agent-host/tests/host_process.rs:435`. Add a real-pipe FIFO `StreamClosed` test in
`crates/agent-host/tests/host_lifecycle.rs` reusing `tests/common/mod.rs` (`start`, `spec`, `make_fifo`, `release`,
`Client::until`, `Client::output_until`, `Client::info`) and cite it in `crates/agent-host/CONTRACT.md` `R-W8GJX` (do
not scope-creep into `EXIT_DRAIN_TIME`, `Shutdown` cutoff, or `terminal-host`).

PR 02 (`trailing-direct-agent-test-and-helper-gaps.md`): Fix stale comment in
`crates/farhelm-supervisor/src/service/request_modes.rs:193-197`. Fix `hook_snapshot` in
`crates/farhelm-supervisor/src/service/core.rs:32906-32921` without altering `program_snapshot`
(`Antigravity => program_snapshot("agy")`; direct `IntegrationSnapshot` with `resume_template: None` for
`AntigravityAcp`, `Muse`, `Custom`, `Generic`). Add `ZDOTDIR` to `launch_env` in `login_shell_keeps_the_protocol_apart`
(`crates/farhelm/tests/e2e/direct_agents.rs:1158-1164`, matching `restart_with_resume.rs:1656-1659` /
`terminal_tabs.rs:1567-1570`). Replace the 4 wrong rule IDs in `direct_agents.rs` (lines 494, 1037, 1197, 1744; keep
`R-2FVZK`) and run `scripts/spec-for check`. Add a Linux scoped direct-agent e2e test in `direct_agents.rs` reusing
`harness::probed_scope_manager` + `harness_with_seams` + `FakeAcp` + `DirectViewer` + `scope::unit_name` (patterned on
`host_creates.rs:818-849`). Reuse `crates/farhelm/tests/session_hold.rs` (`fake_layout`, `hold_command`, `ChildGuard`)
wrapped behind `farhelm internal agent-stdio --` for macOS hold protocol fd survival without duplicating
`direct-agent-supervisor-lifecycle` PR 05's test. In `crates/farhelm-helm-client/src/fake/terminal.rs`, pass
`can_encode: fn(&I) -> bool` into private `FakeStream::open_on` from `Grid::encode` / `DirectAgent::encode` (reusing
`Codec::encode` without exposing `Codec` or adding a second trait) and check `group.iter().all(self.can_encode)` in
`FakeStream::act`; add `Step::UnencodableInput` in `crates/farhelm-helm-client/src/terminal/tests/parity.rs` and an
unencodable-group assertion in `fake/terminal.rs::the_direct_agent_fake_carries_its_codec_on_the_same_states`.

PR 03 (`trailing-clear-checkpoint-tests.md`): In
`crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs:681-722`, reuse
`body_of`/`blob_of`/`clearing_core`/`mid_turn_core` with empty `runtime.intents` to hit all 3 branches of
`acp::state_in_format_one`. In `crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs:2614-2784`, factor shared
local golden-adoption helpers (`initial`, `mid-turn`, `restart-carried`, `restart-plan`) between
`golden_checkpoints_are_adopted` and `format_two_golden_checkpoints_are_adopted`, and in `clear-opening` send a prompt
via `handle.input` and wait for `TurnFinished` via `events_until`. In
`crates/farhelm-supervisor/src/direct_agent/acp/tests.rs:3405-3453`, replace the `while` loop with ordered
`expect_request("session/set_config_option")` assertions for carried `model` then `thinking` while `Phase::Clearing`.

PR 04 (`trailing-clear-fake-resume.md`): Track used/resumed session IDs in
`crates/farhelm-fixtures/src/fake_acp.rs:327-358` so `session/new` skips colliding IDs; add Restart -> `/clear` e2e test
in `crates/farhelm/tests/e2e/direct_agents.rs` reusing `direct_harness`, `FakeAcp`, `create`, `restart_and_attach`,
`DirectViewer`, `fake.session_ids`.

PR 05 (`trailing-cancelled-command-fixture.md`): In `crates/farhelm-fixtures/src/fake_acp.rs:551-557`, when
`stop == "cancelled"`, clear `self.running` without emitting `"status": "completed"` so `AcpDriver::end_turn`
(`acp.rs:1654-1662`) marks open tools `ToolOutcome::Cancelled`; add e2e test in `direct_agents.rs` reusing
`a_prompt_during_a_turn_goes_at_once_and_the_turns_commands_carry_over`'s `run` + `await` + mid-turn prompt pattern +
`DirectAgentInput::CancelTurn`.

PR 06 (`trailing-clear-mode-test.md`): In `crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs:1878-1904`,
acknowledge the initial `ClearSetup` mode-switch intent (`next_unsent()` + `acknowledged(..., Written)`) before
injecting `unknown`, then assert the newly appended `ClearSetup` intent carries `"session/set_config_option"` for
`"model"`.

PR 07 (`trailing-checkpoint-reserve-test.md`): In `crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs:305-325`,
pin `runtime.rs:802`'s exact `INTENT_HEADROOM` (64) boundary
(`core.intents.len() == checkpoint::MAX_INTENTS - INTENT_HEADROOM + 1` on refusal).

PR 08 (`trailing-clear-gap-test.md`): In `crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs:1792-1804`, assert
`warnings(&cut.take_fresh()).is_empty()` immediately after feeding the cut fragment.

## Scope reassessment

Before implementing any substantial departure from the planner-proposed outline — for example a new parser, registry,
recovery protocol, compatibility layer, a new mechanism duplicating an existing one, or an unplanned generalization —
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

Supply the maintainer's request and settled decisions, this outline, the current diff, and the proposed departure (what
changed, why it is necessary, and which simpler alternative was ruled out). A close reuse-versus-duplication call that
planning did not foresee is a routine fork when every option stays within agreed scope: decide it after reassessment and
log it as `DECISION`. Repeated corrective reviews of the same component also require reassessing its necessity before
another repair round. Reuse an existing review checkpoint where it can answer this question rather than adding extra
swarms. Give any same-model sub-agents bounded units within the outline; unapproved new mechanisms are outside their
task, and if discovered mid-unit they must leave that part unimplemented and report the dependency honestly.

## Checkout check

Your first action is to confirm that the nearest Git worktree or jj workspace containing your working directory (a
`.git` file counts as well as a `.git` directory; never walk past it to an enclosing checkout) has a remote pointing to
`scode/farhelm` on GitHub (SSH or HTTPS, with or without `.git`). If it does not, stop before the resume protocol, write
nothing (not even a log), and report the wrong checkout. Every project file path in this goal file is relative to the
root of the checkout you are running in.

## Resume protocol

Right after the checkout check (and after claiming the plan and reading the freshly fetched plan file from `main@origin`
with any `## Decisions`), obtain this plan's record directory with
`cargo xtask records path plan/direct-agent-test-gaps` (`plans/.agents/outside-files.md`, "Files outside the
repository"). Its `log.md` is this plan's working log — never create a log file beside the checkout. Invoke the
`agent-resumeable` skill on that `log.md` path. If `log.md` already exists or open `plan/direct-agent-test-gaps/*` PRs
exist on GitHub, read the entire log, all open `plan/direct-agent-test-gaps/*` PRs, and any `## Decisions` section on
`main@origin`, cross-check against GitHub (GitHub is authoritative for what was pushed), and complete the resume check
per `plans/.agents/executing.md`, "Executing one plan", step 7 before doing new work. If neither exists, this is a fresh
start.

## Execution mode

**No-workhorse mode** (explicit maintainer choice on 2026-12-13). Do not send any unit of your own decomposition to a
weaker model or lower effort than your own. Invoking, loading, or following `scode-galaxy-brain` or
`scode-model-routing` is forbidden at any point; if `scode-galaxy-brain` is already active when this run starts, this
explicit choice is the maintainer's instruction to stop it.

Same-model, same-effort sub-agents are allowed whenever they are likely to finish the work sooner without costing
quality, at your judgment (running concurrent writers in separate worktrees or jj workspaces and merging results back if
needed; you still own the `jjstack` stack and every PR). The required sub-agents listed in `plans/AGENTS.md`,
"Sub-agents this file requires" — the resume check, the cold reads of Blocked questions and reports, and the mandatory
spec-compliance reviews — are exempt from any delegation restriction and run as fresh-context, read-only native
sub-agents at your own model. The per-PR review gate below runs at its demanded model and effort, and scope reassessment
runs at your own model and effort. When a demanded model is not available natively, launch it via
`scode-harness-shellout`.

## PR discipline

- Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan". Build a single linear stack based
  on `main@origin` (or on this plan's own open `plan/direct-agent-test-gaps/*` PRs when resuming, after a careful rebase
  onto `main@origin` per `.agents/careful-rebase.md`); never base on another plan's PRs.
- Name bookmarks `plan/direct-agent-test-gaps/<nn>-<short-name>` (for example `plan/direct-agent-test-gaps/01-...`).
- Every PR stays a **draft**. Never mark a PR ready, enable auto-merge, or merge.
- Restructure an earlier PR in this plan's stack rather than stacking a correction commit on top (including open PRs
  created by an earlier run of this plan). Do not create cross-PR churn within the stack.
- Never edit anything under `plans/` in any code or bookkeeping PR of this stack.
- Before every push of a `plan/direct-agent-test-gaps/*` bookmark, run
  `scripts/plans-queue.py --repo scode/farhelm status` and confirm this plan's line still carries your claim ID, then
  push records (`cargo xtask records push plan/direct-agent-test-gaps executor -m 'push <bookmark>'`), then push the
  bookmark, and log the pushed commit ID in `plan/direct-agent-test-gaps`'s `log.md` (`plans/.agents/executing.md`, step
  9).
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", and "Tests and validation" (plus
  `.agents/validation.md`, `.agents/test-evidence.md`, and `.agents/test-authoring.md` when touching tests or fixtures).
  Note that `## Release note` below is for release curation, not a substitute for per-PR changelog fragments
  (`plans/.agents/executing.md`, step 8).
- Record each PR's jj change ID and bookmark in its graduated `TRIAGE_OUTCOMES_ARCHIVE.md` entry before creating the PR,
  then backfill the draft PR URL into the same commit and re-push via `jjstack amend`.

## Review gate

Before finishing any PR in the stack, run an independent review as an explicit demand: a **single fresh-context Opus 5.5
agent at high effort** (no skill, no swarm) with this complete general charter: review the PR's changes for general
correctness (bugs, unhandled cases, broken invariants, wrong behavior against the goal's acceptance criteria), design
(whether the shape of the change fits the codebase and the goal, and whether a simpler shape would), and idiomatic code
for the languages involved; report findings to a named file in the executor's scratch directory, most severe first, with
the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Launch the reviewer natively if Opus 5.5 at high effort is available as a native sub-agent, otherwise through
`scode-harness-shellout` (never hardcode a CLI command here; follow that skill's harness files). Give the reviewer the
full charter above, the repo root resolved at run time, the commit range or bookmark to review, the relevant acceptance
criteria (and `.agents/test-authoring.md` verbatim when the PR changes tests or fixtures), and a private findings file
path in your scratch directory. Address what it finds before moving on.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` resource watchdog
(`scripts/watchdog` inside the `scode-build-goal` skill directory, resolved via `realpath` at run time; requires `deno`)
per `scode-build-goal`, "Resource watchdog" and `plans/.agents/outside-files.md`, "Files outside the repository".

- **Status file:** `farhelm-plan-direct-agent-test-gaps-watchdog.json` in the parent directory of the executing checkout
  (derived per `scode-build-goal`, "Placing the files"), never inside the `plan/direct-agent-test-gaps` record
  directory.
- **Watched paths (`--path`):** the executing checkout root, your home directory, the system temp directory (`/tmp`),
  the directory holding the status file, your session scratch directory, and any worktree or build directory later
  created on another filesystem (restart the sampler with it added). Sampling interval: 60 seconds; default alert
  thresholds.
- **Verification and operation:** Verify the mechanism first on throwaway status files in your scratch directory
  (`--interval 5`, `--synthetic-alert`, killed pid, `--stall-after 2`), then stop the throwaway runs. Arm observer
  first, then sampler (Claude Code Monitor tools at 30-minute timeout, Codex `skillette-codex-wake-on-exit`, or plain
  background fallback if neither mechanism is available or verification fails). Run `watchdog check --status <file>`
  before every new workload launch and at natural boundaries. On `ALERT`, `WORSE`, `STALE`, or `ERROR`, pause new
  launches immediately and reclaim owned worktrees/caches or restart a dead/hung sampler before resuming. Record monitor
  handles, watched paths, and delivery mode in `log.md`, reconcile any fresh earlier sampler on resume, and stop owned
  monitors when done.

## Decision logging

Log major design and implementation decisions in `plan/direct-agent-test-gaps`'s `log.md` as they happen with a
scannable `DECISION` label and the alternatives considered, especially choices that could reasonably have gone another
way.

## Unattended fallback

This plan runs unattended. Never ask the maintainer anything in conversation: no direct questions, no harness question
tool prompts, no offers of extra work, and no turns left waiting for confirmation (`plans/AGENTS.md`, "Unattended means
no questions").

- **Routine implementation forks** within the agreed scope, settled decisions, and module specs are yours to decide:
  pick the simplest option that fits, log it as `DECISION`, and keep going. Remove unnecessary planner-invented
  machinery when the requested behavior and repository constraints still hold.
- **Decisions only the maintainer can make** — a material scope expansion, a weakened guarantee, an omitted required
  behavior, an unlisted product-rule or approval-gated rule change, a rebase conflict needing a design choice, or an
  unexpectedly complex fix that trips the execution complexity gate — must **block** per `plans/.agents/executing.md`,
  "Executing one plan", step 10: push consistent work, write a clear maintainer-facing question (cold-read by a
  sub-agent for completeness and public-repo hygiene), push records, run `queue block`, and close. Never log a required
  authorization as a `DECISION`.
- **Notes and possible follow-ups** are never questions or blocks: record them as statements in the closing report
  (`plans/.agents/executing.md`, step 11).

## Done criterion

This goal is done when the linear stack of open draft `plan/direct-agent-test-gaps/*` PRs (open, not ready, not merged)
covers every outcome listed in `## The goal`, every PR has passed its Opus 5.5 high review gate and required
spec-compliance reviews, all `review_feedback_queue/` removals and `TRIAGE_OUTCOMES.md` -> `TRIAGE_OUTCOMES_ARCHIVE.md`
graduations are in place, and the latest `## Decisions` entry on `main@origin` (if any) is satisfied. Delivering the
closing report (`plans/.agents/executing.md`, step 11) is the executor's closing step after the goal is done.

## Spec compliance

### Planning routing commands

```bash
python3 -B scripts/spec-for CONTRACT/session-status-row.md crates/agent-host/CONTRACT.md crates/agent-host/INTERNALS.md crates/agent-host/src/host.rs crates/agent-host/src/tunables.rs crates/agent-host/tests/host_lifecycle.rs crates/agent-host/tests/host_process.rs crates/agent-host/tests/journal_model.rs crates/agent-host/tests/protocol_codec.rs crates/farhelm-fixtures/src/fake_acp.rs crates/farhelm-helm-client/src/fake/terminal.rs crates/farhelm-helm-client/src/terminal.rs crates/farhelm-supervisor/src/direct_agent/CONTRACT.md crates/farhelm-supervisor/src/direct_agent/acp.rs crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs crates/farhelm-supervisor/src/direct_agent/runtime.rs crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs crates/farhelm-supervisor/src/service/core.rs crates/farhelm-supervisor/src/service/handlers.rs crates/farhelm-supervisor/src/service/request_modes.rs crates/farhelm/tests/e2e/direct_agents.rs
python3 -B scripts/spec-for --part direct-agents
```

### Must honor

- R-D5JYH: Keep agent-host wire/journal/child-spec compatibility and golden fixtures intact, and include the required
  written PR justification in PR 01.
- R-WBBN6: Checkpoint blobs over MAX_CHECKPOINT up to MAX_FRAME decode as valid frames and reject at the journal rather
  than as malformed frames.
- R-7ZG3F: Checkpoint rejections preserve precedence (TooLarge, BeforeCurrent, AfterEnd).
- R-BEYC2: Version-1 host message encodings and per-field ceilings remain fixed.
- R-44FSA: Version-1 decoder ceilings and bounded agent-host memory guarantees hold.
- R-2EFTN: MAX_INPUT + INPUT_COST <= MAX_PENDING_INPUT holds and input acknowledgments arrive in order.
- R-Q3EPQ: Agent-host startup closes all inherited descriptors and leaves nothing behind on failure.
- R-ZS64S: Agent-host child inherits only its three pipes and no extra descriptors.
- R-W8GJX: Independent pipe close journals StreamClosed per pipe while the other pipe and live child continue.
- R-TTX9Q: crates/agent-host stays self-contained (libc runtime dep only, terminal-host test-only dep, no Farhelm
  concepts).
- R-1JM4B: Agent-host golden fixtures in tests/golden/v1/ stay unedited and real-pipe/single-threaded libtest discipline
  holds.
- R-TWWZA: In-process agent-host tests drive the event loop on descriptors and never run the two-stage fork start.
- R-1V0H3: Pending input memory stays bounded within a small multiple of MAX_PENDING_INPUT.
- R-AE47K: Direct-agent checkpoint golden blobs are never regenerated and are all adopted against a real agent host;
  format-1 rejects format-2 states.
- R-HADPJ: Unreadable checkpoints are refused safely without touching the running host.
- R-PS4ZX: Direct-agent input is refused once fewer than 64 (INTENT_HEADROOM) unwritten-message slots remain below
  MAX_INTENTS.
- R-2G0T3: Post-gap recovery keeps a whole first message after a gap and drops cut post-gap fragments before they reach
  the driver.
- R-GB1W8: Non-protocol lines reaching the driver emit noise notices (cut post-gap fragments must not trigger them).
- R-BWGME: /clear rejects duplicate conversation IDs, carries Guarded mode plus model and effort in order, and works
  after Restart.
- R-A6JEC: Launch and post-/clear configuration steps apply in order before Phase::Ready.
- R-650Q4: Write-ahead delivery settles intents in host input-position order.
- R-HCKBW: Cancelling an open turn ends running/carried commands rather than marking them completed.
- R-S4ME6: Mid-turn prompts carry running tool calls across turns and respect cancel/permission holds.
- R-HRGEV: Direct-agent agent-stdio preserves protocol fds 40 and 41 across login shells, Linux scope wrappers, and
  macOS hold.
- R-AB3RT: In the Mac version layout, agent-stdio execs internal hold before the login shell.
- R-SCDAF: Direct agents keep their per-launch systemd scope behind agent-stdio.
- R-4FXJF: SyncCredentialFile stays full-authority, off-reader, and serialized; request_modes.rs comment matches its
  actual test case.
- R-F9K19: Directly integrated agents carry no resume command (hook_snapshot returns resume_template: None for
  AntigravityAcp).
- R-2FVZK: Direct-agent status restoration after supervisor restart stays accurately cited on
  a_pending_permission_survives_a_supervisor_restart.
- R-48XTJ: Exhaustive match over AgentKind is preserved in hook_snapshot with no wildcard arm.
- R-PYF94: crates/farhelm-helm-client (including src/fake/terminal.rs) denies unwrap_used and expect_used outside tests.
- R-B7SE2: New e2e tests use farhelm-teststate owned run directories so agent hosts end on drop/sweep.
- R-20YJ5: farhelm-fixtures remains test-only (dist = false) and never ships.
- R-WKWRY: cargo clippy --all-targets -- -D warnings stays green.
- R-STXSN: Keep observable product behavior unchanged across all test, fixture, helper, and internal-accounting edits
  (INTERNALS.md).
- R-QDBET: Keep all test, fixture, and helper changes in Rust within the workspace (INTERNALS.md).
- R-48XTJ: Keep exhaustive per-harness dispatch in hook_snapshot without adding non-exhaustive harness branches
  (INTERNALS.md).
- R-JZ3D1: Keep host_process.rs descriptor-leak checks free of collisions with Command::spawn's exec-error pipe
  (INTERNALS.md).
- R-3EAYV: Isolate ZDOTDIR alongside HOME/SHELL via SupervisorSeams::launch_env in the zsh login-shell test
  (CONTRACT/global.md).
- R-GB343: Keep direct-agent main surface behavior unchanged and cite the accurate surface rule in direct_agents.rs
  (CONTRACT/direct-agents.md).
- R-0STE1: Preserve direct-agent startup and post-/clear ready transition semantics in E2E and checkpoint-adoption tests
  (CONTRACT/direct-agents.md).
- R-ATSYP: Preserve mid-turn prompt and cancellation semantics when fixing fake_acp cancelled-turn reporting
  (CONTRACT/direct-agents.md).
- R-QHC43: Preserve /clear fresh-conversation, discard, and setting-carry semantics across Restart -> /clear and
  restored-clear tests (CONTRACT/direct-agents.md).
- R-RRTQ6: Preserve host-side durability across supervisor restarts and cite R-RRTQ6 on
  a_pending_permission_survives_a_supervisor_restart (CONTRACT/direct-agents.md).
- R-VVYHG: Preserve bounded-transcript output-gap recovery and cite R-VVYHG on
  an_output_gap_while_no_supervisor_reads_is_recovered (CONTRACT/direct-agents.md).
- R-0HQSX: Preserve post-exit/Stop transcript viewing and cite R-0HQSX on stop_leaves_the_final_transcript_viewable
  (CONTRACT/direct-agents.md).
- R-GXK7M: Keep Antigravity (ACP) test helpers aligned with agy acp and protocol-applied choices
  (CONTRACT/harness-antigravity.md).
- R-X38P6: Keep Guarded protocol-mode setup expectations accurate in direct-agent E2E tests
  (CONTRACT/harness-antigravity.md).
- R-JE2Q9: Keep initial-prompt and named-conversation protocol expectations accurate in direct-agent E2E tests
  (CONTRACT/harness-antigravity.md).
- R-C30Z4: Keep Antigravity (ACP) free of persistent hooks in hook_snapshot (CONTRACT/harness-antigravity.md).
- R-7SXR6: Match real Antigravity (ACP) cancellation of carried commands in fake_acp and E2E tests
  (CONTRACT/harness-antigravity.md).
- R-GTBE3: Keep FakeStream::act in parity with Stream::<C>::serve by validating inputs through Codec::encode and
  dropping the group on encode failure (crates/farhelm-helm-client/CONTRACT.md).
- R-SJNQK: Keep the SyncCredentialFile conformance comment accurate to the undeclared-connection Unauthorized refusal
  (crates/farhelm-proto/CONTRACT.md).
- R-YRX91: Keep SyncCredentialFile wire-contract expectations unchanged when correcting the conformance test comment
  (crates/farhelm-proto/CONTRACT.md).
- R-MG4R6: Keep direct-agent stream messages protocol-neutral in FakeStream and E2E tests
  (crates/farhelm-proto/src/direct_agent/CONTRACT.md).
- R-77XBE: Enforce hardened direct-agent input bounds through Codec::encode in FakeStream::act
  (crates/farhelm-proto/src/direct_agent/CONTRACT.md).
- R-7KWMV: Enforce the 60 KiB encoded prompt bound through Codec::encode in FakeStream::act
  (crates/farhelm-proto/src/direct_agent/CONTRACT.md).
- R-CWSC0: Return resume_template: None for AgentKind::AntigravityAcp in hook_snapshot
  (crates/farhelm-proto/src/launch/CONTRACT.md).

### Must change

Every spec edit below is an explicit step in this plan and MUST land in the PR whose code changes that behavior (never
deferred to a separate PR). Every product-rule (`CONTRACT/<part>.md`) and approval-gated rule (`R-7NVTN`) edit marked as
maintainer-approved below was approved verbatim by the maintainer on 2026-12-13.

#### 1. `R-WK4CM` in `crates/agent-host/INTERNALS.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > - `RUN_COST` and `INPUT_COST` cover what a run's record and a pending `Input`'s bookkeeping really cost, so that
  >   memory stays within a small multiple of the cap and the budget however small the runs and `Input`s are. At the
  >   values above, pending input takes less than one and a half times its budget.

- **Approved / planned new text:**

  > - `RUN_COST` and `INPUT_COST` cover what a run's record and a pending `Input`'s bookkeeping really cost, so that
  >   memory stays within a small multiple of the cap and the budget however small the runs and `Input`s are. At the
  >   values above, pending input takes less than twice its budget.

#### 2. `R-W8GJX` in `crates/agent-host/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > enforced_by: test:tests/host_lifecycle.rs::the_host_outlives_its_child,
  > test:tests/host_lifecycle.rs::the_exit_is_reported_while_a_descendant_holds_the_pipes,
  > test:tests/host_lifecycle.rs::output_before_a_client_connects_is_kept_and_the_exit_follows_it,
  > test:tests/host_lifecycle.rs::the_exited_child_is_reaped,
  > test:tests/host_process.rs::a_signal_exit_is_reported_as_such,
  > test:tests/journal_model.rs::stream_ends_are_replayed_like_the_exit, review

- **Approved / planned new text:**

  > enforced_by: test:tests/host_lifecycle.rs::the_host_outlives_its_child,
  > test:tests/host_lifecycle.rs::the_exit_is_reported_while_a_descendant_holds_the_pipes,
  > test:tests/host_lifecycle.rs::output_before_a_client_connects_is_kept_and_the_exit_follows_it,
  > test:tests/host_lifecycle.rs::the_exited_child_is_reaped,
  > test:tests/host_lifecycle.rs::<new_stream_closed_test_name>,
  > test:tests/host_process.rs::a_signal_exit_is_reported_as_such,
  > test:tests/journal_model.rs::stream_ends_are_replayed_like_the_exit, review

#### 3. `R-D5JYH` in `crates/agent-host/CONTRACT.md`

- **Approval status:** Module/internal spec co-change (no separate maintainer rule approval required).
- **Current text:**

  > - R-D5JYH: The protocol only grows; nothing before a whole `Hello` depends on a version, and a `Hello` offering N
  >   gets only answers a version-N client understands; decoder ceilings belong to a version, host-wide bounds say what
  >   an older connection gets; the journal and process setup are contract too, the tunable internals are not; golden
  >   fixtures stay for good.

- **Approved / planned new text:**

  > - R-D5JYH: The protocol only grows; nothing before a whole `Hello` depends on a version, and a `Hello` offering N
  >   gets only answers a version-N client understands; decoder ceilings belong to a version, host-wide bounds say what
  >   an older connection gets; the journal, process setup, command line and child spec are contract too, the tunable
  >   internals are not; golden fixtures stay for good; every crate change justifies in its PR why the host must change.

### Planning spec-compliance findings carried into execution

- Carry the explicit R-WK4CM edit in PR 01 of the goal file (crates/agent-host/INTERNALS.md), preferring keeping
  INPUT_COST = 64 and updating the prose from '< 1.5x' to '< 2x' (for 48-byte InputSegment) so compiled agent-host
  runtime behavior stays unchanged under R-D5JYH (or justifying a bump to 96 under R-D5JYH).
- Carry the explicit R-W8GJX enforced_by edit in PR 01 of the goal file (crates/agent-host/CONTRACT.md) to cite the new
  real-pipe StreamClosed test in crates/agent-host/tests/host_lifecycle.rs, and run python3 -B scripts/spec-for check.
- Require PR 01 to carry R-D5JYH's written PR justification for modifying crates/agent-host/ (why the host crate is
  changed), and fix the summary-vs-detail wording defect on R-D5JYH in crates/agent-host/CONTRACT.md so its summary
  names command-line/child-spec stability and the PR-justification obligation.

### Concern checklist answers

- **R-3BX7G (supervisor wire):** No. All 8 PRs are test, fixture, test-helper, comment, and internal memory-accounting
  updates; no helm-supervisor wire message, frame format, hello, grid/direct-agent stream format, or stored launch
  changes (FakeStream::act is updated only to match existing Stream::<C>::serve Codec::encode checks).
- **R-6D400 (terminal and agent host wire):** No. PR 01's optional INPUT_COST adjustment (64 -> 96) is a non-contract
  host-wide tunable invisible on the wire (R-WK4CM, R-D5JYH) that preserves MAX_INPUT + INPUT_COST <= MAX_PENDING_INPUT;
  all other agent-host and checkpoint changes are test-only and modify no wire frames or golden checkpoint blobs.
- **R-RDJKN (release site and web):** No. No get.farhelm.io, farhelm.io, updater, announcement, whats-new.json, website,
  or feedback code is touched.
- **R-ZM4W8 (persisted state):** No. No database schema, migration, file format, state-directory layout, checkpoint
  format, or default preference changes.
- **R-QMPWJ (running sessions):** No. No runtime protocol, resume path, checkpoint decoder, or session path changes; PR
  03 only strengthens tests verifying format-1 rejection and format-2 golden adoption (R-AE47K), and PRs 04-05 only fix
  the unshipped fake_acp test fixture (R-20YJ5).
- **R-C5698 (installer and updater layout):** No. No installer, updater, uninstall, Mac bundle, or release packaging
  code is touched.
- **Path-independent: wire/protocol/persisted format, field meaning or default, snapshot fixtures:** No. No wire
  message, protocol version, persisted schema/file format, field meaning, default, or golden/snapshot fixture changes.
- **Path-independent: what survives a restart or what a running session needs after an update:** No. Restart and
  adoption behavior is unchanged; PRs 01, 02, 03, and 04 only add or tighten tests covering existing durability and
  recovery guarantees.
- **Path-independent: installer/updater layout, Mac bundle, release site:** No. No installer, updater, Mac bundle, or
  release-site files are touched.
- **Path-independent: CLI surface agents are taught or what an agent sees in its terminal:** No. No CLI commands, flags,
  output formats, agent instructions, or terminal behavior change.
- **Path-independent: outbound connection, credential flow, trust decision, destructive action:** No. No outbound
  connection, credential flow, trust decision, or destructive action is added or changed (PR 02 only corrects a stale
  comment on the SyncCredentialFile conformance test case).
- **Path-independent: per-harness or per-provider branch outside AGENTS.md Code rules:** No. PR 02 only updates two arms
  of the existing exhaustive match in test helper hook_snapshot in crates/farhelm-supervisor/src/service/core.rs
  (R-48XTJ).

### Execution-time spec-compliance review

Run the mandatory fresh-context spec-compliance review (`.agents/spec-compliance-review.md`, sharded when
`scripts/spec-for` warns) on every PR that edits any spec file (CONTRACT, INTERNALS, product part, `SHARED/` contract,
or manifest) before the push that first carries that edit, and on the whole stack from its base on `main@origin` to its
tip before delivery (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11). If execution uncovers a rule
change not listed under `### Must change` above that needs the maintainer (a root product part rule or an approval-gated
rule), do not edit the rule or work around it — **block** via `queue block` with the rule ID, current text, and proposed
text (`plans/.agents/executing.md`, step 10).

## Release note

No release note needed.
