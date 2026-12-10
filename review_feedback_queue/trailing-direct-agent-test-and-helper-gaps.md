# Six test, helper, and comment gaps across direct-agent e2e tests, ACP helpers, and credential tests

Reviewed commit: c077ca07355ee7dc386d6da49e49b9c09bb02aa8

## TLDR

Test and comment accuracy only (no runtime user impact). Covers a stale comment in `request_modes.rs`,
`hook_snapshot(AntigravityAcp)` returning a TUI snapshot, `the_protocol_survives_a_login_zsh` missing `ZDOTDIR`
isolation, unrelated rule-ID citations in `direct_agents.rs`, missing e2e coverage for Linux `launch-wrapped`/scope and
macOS version-lock fd handoff, and `FakeDirectAgent` diverging from `Stream<C>` on unencodable input groups.

## Details

Bucket: `other`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`) (records span commits `15f6ee58e`, `d3fe68d45`, `e527fe255`, `25e286d63`; line numbers in each
section are against that record's reviewed commit). The reviewer records below are copied from the run's findings logs.

### Stale comment in request_modes.rs claims SyncCredentialFile conformance case runs a real write with fsyncs

Reviewer record `g05/f2` (finding); location: crates/farhelm-supervisor/src/service/request_modes.rs:193-203 (commit
15f6ee58e).

**Reviewed commit**: 15f6ee58e67e6c6eafc65fb8965855b14882030b **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: A misleading comment in the supervisor's request-mode conformance declaration says the conformance test
exercises a real credential-file write with fsyncs, whereas the test actually takes the immediate undeclared-connection
refusal path before any file work or blocking task runs. **Details**: In
`crates/farhelm-supervisor/src/service/request_modes.rs:193-203`, the comment above
`SyncCredentialFile => ConnectionTask` states: "A real write (with its fsyncs) into the fixture's own state directory,
rather than a removal of an absent file, so the contention case exercises the slow path." However, in
`crates/farhelm-supervisor/src/service/handlers.rs:11284-11295`,
`declared_nonblocking_requests_process_the_following_frame_under_contention` runs on an undeclared connection
(`helm: None`) and explicitly asserts `ErrorKind::Unauthorized` ("credential files are accepted only on a helm's host
connection"). In `crates/farhelm-supervisor/src/service/credential_files.rs:232-234`, `apply` returns `Err(UNDECLARED)`
before `validate()` or `tokio::task::spawn_blocking`, so no file write or fsync ever runs in the conformance test. (The
real off-reader guarantee under lock contention with a real write IS separately verified by
`credential_files.rs::a_delivery_waiting_for_the_lock_does_not_hold_up_the_connections_reader`, so there is no
test-coverage gap—only a false comment in `request_modes.rs`.) How to verify: Inspect `request_modes.rs:193-203`,
`handlers.rs:11284-11295`, and `credential_files.rs:232-234`. Fix: Update the comment on `request_modes.rs:193-197` to
match `handlers.rs:11284-11287` (that the conformance fixture declares no helm and proves pre-dispatch routing via
`UNDECLARED`, while `credential_files.rs` tests the real off-reader write under lock contention). **possible_cover**:
none **proposed_drop**: none

### Test helper hook_snapshot(AgentKind::AntigravityAcp) returns an Antigravity (TUI) snapshot with a CLI resume template

Reviewer record `g12/f2` (finding); location: crates/farhelm-supervisor/src/service/core.rs:32565-32580 (commit
d3fe68d45).

**Reviewed commit**: d3fe68d45d4a568c0d24bd777a032611ca23cfa4 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: A supervisor test helper (`hook_snapshot`) silently maps `AgentKind::AntigravityAcp` to an
`AgentKind::Antigravity` (TUI) snapshot with a CLI resume template instead of a direct-agent snapshot. No existing test
currently calls it with `AntigravityAcp`, so it causes no user-visible bug today, but any future test calling
`hook_snapshot(AgentKind::AntigravityAcp)` will silently test the wrong agent kind. **Details**:

1. In `crates/farhelm-supervisor/src/service/core.rs:32565-32580` (lines 32044-32060 at commit `d3fe68d45`), commit
   `d3fe68d45` added the arm `AgentKind::AntigravityAcp => "agy"` to `hook_snapshot(kind)`, which delegates to
   `program_snapshot(argv0)` (`crates/farhelm-supervisor/src/service/core.rs:18501-18528`).
2. In `program_snapshot`, `"agy"` matches line 18509: `"agy" => (AgentKind::Antigravity, &["--conversation"])`,
   producing
   `IntegrationSnapshot { kind: AgentKind::Antigravity, resume_template: Some(["agy", "--conversation", "{conversation}"]), .. }`
   (also note the pre-existing mismatch on line 32573 where `AgentKind::Antigravity => "antigravity"` falls through to
   `AgentKind::Generic`).
3. Thus `hook_snapshot(AgentKind::AntigravityAcp)` returns neither `AgentKind::AntigravityAcp` nor
   `resume_template: None`.
4. **How to verify**: Assert `assert_eq!(hook_snapshot(AgentKind::AntigravityAcp).kind, AgentKind::AntigravityAcp)` — it
   fails with `left: Antigravity, right: AntigravityAcp`.
5. **Fix**: Construct `IntegrationSnapshot` directly from `kind` in `hook_snapshot` (setting `kind` explicitly and
   `resume_template: None` for `AntigravityAcp`), or add a distinct case rather than routing through `program_snapshot`
   by basename. **possible_cover**: none **proposed_drop**: none

### the_protocol_survives_a_login_zsh does not set ZDOTDIR in launch_env, breaking test isolation when ZDOTDIR is set

Reviewer record `g18/f2` (finding); location: crates/farhelm/tests/e2e/direct_agents.rs:733-748 (commit e527fe255).

- **Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15
- **Suggested bucket**: other (test-only isolation bug; does not affect shipped product)
- **Confidence**: confirmed (established directly from source)
- **TLDR**: Running the direct-agent e2e test `the_protocol_survives_a_login_zsh` in an environment where `ZDOTDIR` is
  set ignores the test's temporary `.zprofile`, sources the developer's real zsh startup files instead, and fails the
  test.
- **Details**:
  - `crates/farhelm/tests/e2e/direct_agents.rs:709` (`the_protocol_survives_a_login_zsh`) calls
    `login_shell_keeps_the_protocol_apart(zsh, ".zprofile")` (`direct_agents.rs:724-771`), which writes the test
    `.zprofile` into a temporary `home` directory and sets `SupervisorSeams.launch_env` to only `HOME` and `SHELL`
    (`direct_agents.rs:736-743`).
  - `host_child_env` (`crates/farhelm-supervisor/src/service/core/host_launch.rs:141-170`) starts from
    `std::env::vars_os()` (passed at `crates/farhelm-supervisor/src/service/core/direct_agents.rs:693`) and overlays
    `launch_env`. `ZDOTDIR` is not in `NOT_INHERITED`, so any ambient `ZDOTDIR` from the caller's environment is
    inherited by the launched `zsh -l -i`.
  - When `ZDOTDIR` is set, `zsh` reads `$ZDOTDIR/.zshenv`, `$ZDOTDIR/.zprofile`, and `$ZDOTDIR/.zshrc` instead of
    `$HOME/.zprofile`. Thus the test neither isolates itself from the user's real zsh startup files nor executes its own
    `.zprofile`, causing the assertions for `profile-banner-line` and `stdin-was-empty` (`direct_agents.rs:761-769`) to
    fail.
  - By contrast, the existing e2e shell-rc tests (`crates/farhelm/tests/e2e/restart_with_resume.rs:1656-1659` and
    `crates/farhelm/tests/e2e/terminal_tabs.rs:1567-1570`) both explicitly set `("ZDOTDIR", home.path())` in
    `launch_env` for this reason.
  - **How to verify**: inspect `crates/farhelm/tests/e2e/direct_agents.rs:736-743` alongside
    `crates/farhelm-supervisor/src/service/core/host_launch.rs:141-157`, or run
    `ZDOTDIR=/tmp/empty cargo test -p farhelm --test e2e the_protocol_survives_a_login_zsh` on a host with `zsh`.
  - **Fix**: Add `("ZDOTDIR".to_string(), home.path().to_string_lossy().into_owned())` to `launch_env` in
    `login_shell_keeps_the_protocol_apart` (`crates/farhelm/tests/e2e/direct_agents.rs:736-743`).
- **possible_cover**: none
- **proposed_drop**: none

### Multiple e2e tests in direct_agents.rs cite unrelated rule IDs (R-5JTFV, R-ZD519, R-HADPJ, R-2FVZK, R-AE47K)

Reviewer record `g18/f4` (finding); location: crates/farhelm/tests/e2e/direct_agents.rs:480,619,779,1326 (commit
e527fe255).

- **Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15
- **Suggested bucket**: other (documentation/spec-citation inaccuracy in test docstrings; no runtime impact)
- **Confidence**: confirmed (verified each cited rule ID against its definition in the spec tree)
- **TLDR**: Four end-to-end tests in `crates/farhelm/tests/e2e/direct_agents.rs` cite unrelated specification rule IDs
  in their docstrings (for example citing the read-only vendor-directory rule `R-5JTFV` on the test for viewing a
  stopped direct agent's transcript), which misleads future readers and rule-ID grep audits.
- **Details**:
  - `crates/farhelm/tests/e2e/direct_agents.rs:1326` (`stop_leaves_the_final_transcript_viewable`): cites `R-5JTFV`
    (`CONTRACT/sessions-restart.md:109`: "Conversation capture uses the agent's record directories read-only") instead
    of `R-0HQSX` (`CONTRACT/direct-agents.md:154`: "After the agent exits or is stopped, its final transcript stays
    viewable in the session") and `R-KS6WW` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:159`).
  - `crates/farhelm/tests/e2e/direct_agents.rs:480`
    (`a_direct_agent_starts_streams_and_takes_prompts_from_viewers_and_agents`): cites `R-ZD519`
    (`crates/farhelm-supervisor/src/service/core/CONTRACT.md:122`: "Delivery to a terminal agent is one bracketed paste
    then the submit bytes") instead of `R-D4659` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:377`: "A
    prompt another agent delivers is sent as the agent's next turn").
  - `crates/farhelm/tests/e2e/direct_agents.rs:619` (`a_pending_permission_survives_a_supervisor_restart`): cites
    `R-HADPJ` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:103`: "A checkpoint this build cannot read leaves
    the host running and untouched, and the session Unknown") and `R-2FVZK` (`CONTRACT/session-status-row.md:89`: "After
    a supervisor restart a live terminal keeps its cached status until real evidence") instead of `R-2G0T3`
    (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:111`) and `R-RRTQ6` (`CONTRACT/direct-agents.md:139`).
  - `crates/farhelm/tests/e2e/direct_agents.rs:779` (`an_output_gap_while_no_supervisor_reads_is_recovered`): cites
    `R-AE47K` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:101`: checkpoint forward readability) instead of
    `R-VVYHG` (`CONTRACT/direct-agents.md:147`) and `R-2G0T3` / `R-G7KCV`.
  - **How to verify**: grep each rule ID in `CONTRACT/` and `crates/` and compare against the four test docstrings.
  - **Fix**: Replace the mismatched rule IDs in those four docstrings with the governing rule IDs (`R-D4659`,
    `R-2G0T3`/`R-RRTQ6`, `R-VVYHG`/`R-G7KCV`, `R-0HQSX`/`R-KS6WW`).
- **possible_cover**: none
- **proposed_drop**: none

### No e2e or integration test exercises direct-agent protocol fd handoff through Linux launch-wrapped/systemd-run --scope or Mac version-lock hold

Reviewer record `g18/f5` (finding); location: crates/farhelm/tests/e2e/direct_agents.rs:180-182,668-771 (commit
e527fe255).

- **Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15
- **Suggested bucket**: other (test coverage gap; hides production launch-chain regressions such as `f1` and leaves
  Linux `systemd-run --user --scope` fd preservation untested)
- **Confidence**: confirmed (verified by grepping `AntigravityAcp` and `agent-stdio` across all tests in `crates/`)
- **TLDR**: Every end-to-end test for directly integrated agents disables systemd scopes (`scopeless_seams`) and runs
  outside the Mac versioned app layout, so neither of the two production wrappers that sit between
  `farhelm internal agent-stdio` and `farhelm internal launch` (`farhelm internal launch-wrapped` +
  `systemd-run --user --scope` on Linux, and `farhelm internal hold` on macOS) is ever tested with parked protocol
  descriptors (fds 40 and 41).
- **Details**:
  - All 16 tests in `crates/farhelm/tests/e2e/direct_agents.rs` use `direct_harness()` (`direct_agents.rs:180-182`) or
    `..scopeless_seams()` (`direct_agents.rs:744`), which passes `ScopeManager::disabled()`. While `scopeless_seams()`
    is intentional for ordinary tests (`crates/farhelm/tests/e2e/harness.rs:1891-1908`), `harness.rs:1902` notes that
    tests covering the scope path use `probed_scope_manager` (as terminal hosts do in
    `crates/farhelm/tests/e2e/host_creates.rs:819`, `the_agent_in_a_host_keeps_its_launch_scope`).
  - In production on Linux with a systemd user manager, `spawn_direct_agent_in_host`
    (`crates/farhelm-supervisor/src/service/core/direct_agents.rs:605,634,817,1769`) runs
    `farhelm internal agent-stdio -- $SHELL -l -i -c 'exec farhelm internal launch-wrapped <spec> --farhelm-exe <exe> -- systemd-run --user --scope ... -- farhelm internal launch <spec>'`.
    Neither `crates/farhelm/tests/e2e/direct_agents.rs` nor `R-HRGEV`'s audit
    (`crates/farhelm-supervisor/src/launch/CONTRACT.md:144-146`) verifies that `farhelm internal launch-wrapped` and
    `systemd-run --user --scope` preserve descriptors 40 and 41 across `exec` without leaking or closing them.
  - Likewise, no test anywhere in `crates/` runs `farhelm internal agent-stdio -- farhelm internal hold <spec> -- ...`
    (the Mac versioned layout path), which allowed `f1` (the detached `keep-version` helper inheriting fds 40 and 41) to
    land undetected.
  - **How to verify**: grep `AntigravityAcp` and `agent-stdio` across `crates/farhelm/tests/` and
    `crates/farhelm-supervisor/`; confirm no test combines `protocol_stdio_command` with either `probed_scope_manager` /
    `launch-wrapped` or `held_window_command`.
  - **Fix**: Add (1) a scoped direct-agent e2e test in `crates/farhelm/tests/e2e/direct_agents.rs` using
    `probed_scope_manager` verifying a direct agent starts, answers a prompt, and runs inside its launch scope with fds
    40/41 intact across `launch-wrapped` + `systemd-run --user --scope`; and (2) a test combining `agent-stdio` + `hold`
    verifying the protocol works and `keep-version` does not hold fds 40/41.
- **possible_cover**: none
- **proposed_drop**: none

### FakeStream/FakeDirectAgent marks unencodable input groups as delivered, diverging from Stream<C>

Reviewer record `g19/f5` (finding); location: crates/farhelm-helm-client/src/fake/terminal.rs:430-441 (commit
25e286d63).

**Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22 **Suggested bucket**: other (test-double fidelity gap; no
shipped runtime impact while callers pre-validate) **Confidence**: confirmed (established directly from source)
**TLDR**: In GUI tests, `FakeDirectAgent` (and `FakeTerminal`) reports invalid input messages (such as an over-limit
prompt, bad attachment path, or invalid ID) as delivered, whereas the real stream silently drops the entire group on
encode failure. **Details**:

- In `crates/farhelm-helm-client/src/terminal.rs:289-292` and `865-875`, `Stream::<C>::serve` encodes every item in an
  input group via `C::encode` (`DirectAgentInput::encode` / `GridInput::encode`) and drops the whole group (logging a
  warning and sending nothing on the wire) if any item fails to encode (pinned by
  `a_prompt_over_the_bound_is_dropped_without_ending_the_attachment` in
  `crates/farhelm-helm-client/src/terminal/tests/direct_agent.rs:362-377`).
- In `crates/farhelm-helm-client/src/fake/terminal.rs:51-54`, `FakeStreamRequest::Input` documents "Undelivered input is
  what the real stream drops. A group sent as one request is recorded as one entry per part, in order, all delivered or
  none."
- However, `FakeStream::act` (`fake/terminal.rs:432-441`) computes `delivered` solely from
  `self.phase == FakePhase::Attached && attachment == Attachment(self.attachments)` without checking whether every item
  in `group` encodes.
- Consequently, GUI tests running against `FakeDirectAgent` (such as `crates/gui/farhelm-gui/src/direct_agent/tests.rs`)
  cannot catch a regression where `DirectAgentView` sends a `DirectAgentInput` that fails `DirectAgentInput::encode()`
  (e.g., over `DIRECT_AGENT_MAX_PROMPT_MESSAGE`, >32 attachments, non-absolute or control-char attachment path, or an
  invalid `SetMode`/`SetConfigOption`/`RespondPermission` ID)—the fake reports `delivered: true` while the real stream
  would drop it silently (leaving a prompt stuck in `sending…` until the next reconnect).
- Neither `crates/farhelm-helm-client/src/terminal/tests/parity.rs` nor `fake/terminal.rs` tests unencodable inputs
  against the fake.
- **How to verify**: Compare `crates/farhelm-helm-client/src/terminal.rs:865-875` with
  `crates/farhelm-helm-client/src/fake/terminal.rs:432-441`.
- **Fix**: Check `group.iter().all(...)` via `C::encode` (by parameterizing `FakeStream` over `Codec` or a crate-private
  encoding trait on `I`) when computing `delivered` in `FakeStream::act`, and add an unencodable-input step to
  `parity.rs` and `the_direct_agent_fake_carries_its_codec_on_the_same_states`. **possible_cover**: none
  **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g05/f2` (finding, verified), group `g05-ssh-creds-proto-and-supervisor`, findings log line 2
- `g12/f2` (finding, verified), group `g12-acp-type-helm-and-supervisor`, findings log line 3
- `g18/f2` (finding, verified), group `g18-direct-agent-fixtures-and-e2e`, findings log line 2
- `g18/f4` (finding, verified), group `g18-direct-agent-fixtures-and-e2e`, findings log line 4
- `g18/f5` (finding, verified), group `g18-direct-agent-fixtures-and-e2e`, findings log line 10
- `g19/f5` (finding, verified), group `g19-gui-helm-client-and-grid-model`, findings log line 8
