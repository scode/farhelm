# Unbounded direct-agent startup error messages can break the host's entire session list

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15

## TLDR

If a directly integrated agent returns a very large error message while initializing or opening a session, Farhelm
stores it untruncated as the session's error status, which can push the supervisor's session-list reply past the 8 MiB
wire frame limit and make the entire host's session list fail to load.

## Details

Bucket: `high`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### Unbounded initialize and session/new error messages can blow past MAX_FRAME_LEN and break ListSessions for the entire host

Reviewer record `g13/f4` (finding); location: crates/farhelm-supervisor/src/direct_agent/acp.rs:1027 (commit e527fe255).

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15 Suggested bucket: high (one failing direct-agent session on a
host can break ListSessions for every session on that host via R-17MFR; note that R-CZJE4 says a remote host's failure
must not disrupt other hosts, and R-0T985/R-S4PS3 accept hostile same-account processes on that host, so this is a
supervisor availability/robustness bug rather than cross-host security) Confidence: confirmed

TLDR: If a directly integrated agent returns a very large error message when initializing or opening a session, Farhelm
stores it untruncated as the session's error status, which can push the supervisor's SessionList reply past the 8 MiB
wire frame limit and make the entire host's session list fail to load.

Details:

- `crates/farhelm-supervisor/src/direct_agent/acp.rs:1027-1037` (`AcpDriver::on_response`): unlike `LoadSession`
  (`acp.rs:1047`), `ResumeSession` (`acp.rs:1058,1072`), `SetMode` (`acp.rs:1115`), and `SetConfig` (`acp.rs:1164`),
  which all pass the JSON-RPC error `message` through `clamp_label` (1024 bytes), and `Prompt` (`acp.rs:1087`), which
  passes it through `clamp_text(&message, 4096)`, the `Call::Initialize` and `Call::NewSession` error arms pass
  `message` directly into `self.fail(...)` with no length cap:
  ```rust
  (Call::Initialize, Err(message)) => self.fail(
      format!("the agent refused to start its protocol: {message}"),
      out,
  ),
  ...
  (Call::NewSession, Err(message)) => {
      self.fail(
          format!("the agent could not open a session: {message}"),
          out,
      );
  }
  ```
- A single stdout line may be up to `MAX_PARTIAL` = 4 MiB (`checkpoint.rs:64`). A multi-megabyte JSON-RPC error message
  (e.g., an agent dumping a huge error/stack trace, or containing characters that expand 2x-6x when JSON-escaped) is
  stored verbatim in `AcpState.phase = Phase::Failed { detail }` (`acp.rs:588`).
- `AcpDriver::restore()` (`acp.rs:460-550`) also does not bound `Phase::Failed { detail }` (unlike
  `checkpoint::decode_v1` at `checkpoint.rs:362-364`, which clamps `runtime.error` via `clamp_label`).
- `Core::status()` (`runtime.rs:1002-1005`) returns `DriverPhase::Failed(detail)` as `CoreStatus.error`,
  `service::status::session_status()` (`status.rs:248-255`) returns it verbatim as `SessionStatus::Error { detail }`,
  and `service::listing::list_all()` (`listing.rs:132-138`) embeds it verbatim in `ControlMsg::SessionList`. If the
  encoded `SessionList` exceeds `MAX_FRAME_LEN` (8 MiB, `farhelm-proto/CONTRACT.md` R-069ZK / `service/CONTRACT.md`
  R-17MFR), the supervisor refuses the entire listing for that host until the session is deleted.
- How to verify: in `acp/tests.rs`, answer `initialize` or `session/new` with an error message of 100 KiB (or 2 MiB of
  quotes) and inspect `driver.view().phase`; observe `DriverPhase::Failed(detail)` keeps the full message unclipped.
- Fix: clamp `message` with `clamp_label(&message)` (or `clamp_text(&message, 4096)` matching `Call::Prompt`) in both
  `Call::Initialize` and `Call::NewSession` error arms, and clamp `Phase::Failed { detail }` on `AcpDriver::restore()`.

possible_cover: none proposed_drop: none

### Cross-group confirmation of g13 f4: status.rs and listing.rs forward CoreStatus.error into SessionList without per-row truncation

Reviewer record `g17/c8` (candidate (set-aside candidate merged with finding)); location:
crates/farhelm-supervisor/src/service/status.rs:248 (commit e527fe255).

could_be_highest: no reason: refuted Recorded as cross-group confirmation of `g13 f4` (not a separate duplicate finding
in `g17`): confirmed that `session_status` (`crates/farhelm-supervisor/src/service/status.rs:248-255`) and `entry_info`
(`status.rs:549-584`) place `CoreStatus.error` verbatim into `SessionStatus::Error { detail }` with no per-row
truncation, `list_all` (`crates/farhelm-supervisor/src/service/listing.rs:132-138`) includes every row's `SessionInfo`
unmodified, and `list_reply` (`crates/farhelm-supervisor/src/service/handlers.rs:637-645`) packs all rows into one
`ControlMsg::SessionList`. If an oversized `CoreStatus.error` (per `g13 f4`) pushes the encoded `SessionList` over
`MAX_FRAME_LEN` (8 MiB, `crates/farhelm-proto/src/lib.rs:580`), `reply_frame`
(`crates/farhelm-supervisor/src/service/connection.rs:1082-1122`) substitutes
`ControlMsg::Error { kind: ErrorKind::Internal }` for the entire reply, breaking `ListSessions` for every session on the
host.

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g13/f4` (finding, verified), group `g13-direct-agent-acp-protocol-and-antigravity`, findings log line 9
- `g17/c8` (candidate, duplicate), group `g17-direct-agent-supervisor-lifecycle-helm-proto`, findings log line 18
