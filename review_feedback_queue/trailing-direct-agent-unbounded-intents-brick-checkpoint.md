# Unbounded pending driver replies can brick a direct-agent session's checkpoint on re-adoption

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15

## TLDR

If a directly integrated agent sends a burst of more than 4,096 unhandled requests (or permission requests past the
pending limit) faster than it reads stdin, Farhelm writes a checkpoint containing all of those pending replies and then
permanently refuses to read its own checkpoint after a reconnect or supervisor restart — locking the session so it
cannot be viewed, stopped, or restarted, only deleted. Bucket uncertain between `highest` and `high`.

## Details

Bucket: `highest`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### Unbounded driver-generated intents in Core::apply can exceed MAX_INTENTS/MAX_INTENT_BYTES and brick the session's own checkpoint on re-adoption

Reviewer record `g14/l1` (finding); location: crates/farhelm-supervisor/src/direct_agent/runtime.rs:653-672,782-824;
crates/farhelm-supervisor/src/direct_agent/checkpoint.rs:68-73,314-347 (commit e527fe255).

Revised to use exact repo file line numbers (previous record used patch line offsets).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: highest (uncertain between highest
and high: stranding a live session so it can never be re-adopted, Stopped, or Restarted and can only be Deleted can lose
the running agent process and uncaptured session work, though the trigger requires an agent emitting >4096
unhandled/refused JSON-RPC requests before stdin drains; recording highest per Priority buckets uncertainty rule)
**Confidence**: confirmed **TLDR**: If a directly integrated agent sends a burst of more than 4,096 unhandled requests
(or permission requests past the pending limit) faster than it reads stdin, Farhelm writes a checkpoint containing all
of those pending replies that the host accepts, and then permanently refuses to read its own checkpoint after a
reconnect or supervisor restart—locking the user out of the session so it cannot be viewed, stopped, or restarted, only
deleted. **Details**:

- In `crates/farhelm-supervisor/src/direct_agent/checkpoint.rs:68-73`, `MAX_INTENTS = 4096` and
  `MAX_INTENT_BYTES = 2 * 1024 * 1024`. On restore, `decode_v1` (lines 314-319 and 343-345) rejects the entire
  checkpoint as `Unreadable::Bound` if `runtime.intents.len() > MAX_INTENTS` or total decoded intent bytes exceed
  `MAX_INTENT_BYTES + agent_host::protocol::MAX_INPUT` (3 MiB).
- In `crates/farhelm-supervisor/src/direct_agent/runtime.rs:657-659`, `Core::on_input` checks only
  `self.intent_bytes() > MAX_INTENT_BYTES` (no count check against `MAX_INTENTS`). More critically, `Core::apply`
  (`runtime.rs:812-823`) unconditionally appends every `Outbound` message returned by the driver to `self.intents` with
  neither a count check nor a byte check.
- In `crates/farhelm-supervisor/src/direct_agent/acp.rs:1200-1230,1263-1270,1800-1805`, `AcpDriver::on_request` emits a
  ~75-byte `Outbound` JSON-RPC reply for every unhandled method (`METHOD_NOT_FOUND`) and every permission request past
  `MAX_PENDING_PERMISSIONS` (8) or `MAX_PENDING_PERMISSION_BYTES`.
- Concrete failure route:
  1. `AgentConnection` enforces one unacknowledged `Input` at a time (`hosts/agent_client.rs:176-178`), while
     `Core::on_output` processes incoming stdout in up to 64 KiB chunks (including inside `Feed::take` during
     `checkpoint` / `send_input`).
  2. An agent that writes 4,097 small unhandled requests (~155 KiB of stdout, e.g.,
     `{"jsonrpc":"2.0","id":1,"method":"x"}\n`) before reading all replies (or after stalling on stdin) causes
     `Core::apply` to push 4,097 `Intent`s (~300 KiB total) into `self.intents`.
  3. `publish_checkpoint` (`runtime.rs:2135-2180`) encodes all 4,097 intents into a ~400 KiB blob (well within
     `CHECKPOINT_BUDGET` 12 MiB and `MAX_CHECKPOINT` 16 MiB), which `agent-host` accepts and stores as the sole latest
     checkpoint.
  4. On any subsequent connection loss or supervisor restart, `serve()` (`runtime.rs:1828-1840`) calls
     `checkpoint::decode(&blob)`, which fails with `Unreadable::Bound("4097 unwritten messages, over 4096")`, returning
     `Ended::Unusable { stopped: Stopped::Unusable }`.
  5. Even without a reconnect, if the agent continues emitting requests while stdin is blocked until `self.intents`
     exceeds 16 MiB, `encode_v1` (`checkpoint.rs:239-264`) sheds only `set_aside` and `transcript` and still returns
     a >16 MiB blob, which `AgentConnection::checkpoint` refuses with `ClientError::InvalidRequest`, also wedging the
     runtime in `Ended::Unusable`.
- Violated contracts: `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` R-PS4ZX (checkpoints must stay within
  budget and never stop checkpointing), R-GB1W8 (unhandled agent requests must not break the session), R-HADPJ
  (self-written checkpoints must stay readable).
- How to verify: Feed 4,097 lines of `{"jsonrpc":"2.0","id":N,"method":"unknown"}\n` into `Core::on_output` without
  acknowledging input, call `checkpoint::encode_v1(core.checkpoint_body())`, and pass the resulting blob to
  `checkpoint::decode`; it returns `Err(Unreadable::Bound("4097 unwritten messages, over 4096"))`.
- Fix: Bound `self.intents` in `Core::on_input` (also checking `self.intents.len() >= MAX_INTENTS`) and in `Core::apply`
  / `AcpDriver::on_request` so protocol-level auto-replies (refusals / auto-cancels) are dropped with a bounded warning
  (or the run fails cleanly) once `self.intents.len() >= MAX_INTENTS` or
  `self.intent_bytes() + message.bytes.len() > MAX_INTENT_BYTES`, ensuring the runtime can never produce a checkpoint
  that fails its own `decode_v1` bounds or `MAX_CHECKPOINT`. **possible_cover**: none **proposed_drop**: none

### Triage notes

Recorded in `highest` per unattended bucket-uncertainty rules: stranding a live session so it can only be deleted can
lose the running agent process and uncaptured session work, though the trigger requires a large request burst before
stdin drains.

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g14/l1` (finding, verified), group `g14-direct-agent-runtime-and-checkpoint`, findings log line 13

## Follow-up through f677bd92

Automatic replies can still exhaust the space reserved for a recoverable checkpoint.

From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex `gpt-6.3-astra`, high
effort). Source and contract analysis only.

### Automatic replies can still make a busy session impossible to reattach

Reviewer `send/s1`, log line 52, reviewed `e8c8f0ae711a54939abeca3e16fd4453f046b658`.

Location — `crates/farhelm-supervisor/src/direct_agent/runtime.rs:747-751`

TLDR A busy agent that falls behind on input can leave the session Unknown after a supervisor restart.

Details: new 64-message reserve guards viewer/delivered input only. acp.rs:1819-1825 answers unsupported requests and
1861-1863 refuses excess requests automatically, independently of that gate. At the reviewed commit
direct_agent/runtime.rs:491-515,747-751,915-926,2206-2225,2274-2285 processes all output lines, unconditionally appends
outgoing messages, checkpoints before draining even one and allows just one unacknowledged input. Replies can outnumber
remaining slots while input is blocked. checkpoint.rs:264-272 only checks serialized size, :366-371 rejects more than
4096 on read, though thousands of short messages fit the byte budget.

R-PS4ZX direct_agent/CONTRACT.md:303-309 “so no checkpoint records more than a later runtime can read” and R-HADPJ
leaves it Unknown (runtime.rs:1959-1973). Enforce limits across all producers before committing a batch, with a bounded
failure path preserving user work.

Check adoption with automatic replies outstanding as well as user inputs.

Bucket high, confirmed source route to a severe session outage, no demonstrated user work destroyed. Automatic reply
path predates change, newly unqueued prompts now consume shared budget and reserve specifically promises to cover this.

possible_cover CONTRACT/global.md:72,289-294 R-S4PS3 hostile host DoS does not exempt a writer violating its own reader
bounds. proposed_drop false. Synthesis f677bd92fbe8e8a2e05117c293808c31e9ce5f61: acp.rs:1897-1916,2216-2220 produces
protocol replies on agent output, not viewer input. runtime.rs:545-569,797-816,1037-1058,2229-2244,2397-2409,2455-2482
confirms the 64-slot admission rule does not guard them. checkpoint.rs:264-272 vs :366-371.

R-PS4ZX supervisor direct_agent/CONTRACT.md:326-332 at tip explicitly budgets for those replies. Same availability
window as s10: the last accepted checkpoint remains unreadable if reconnect or upgrade precedes another smaller
checkpoint.

R-HADPJ :304-310, runtime.rs:1953-1964,2165-2179 and crates/agent-host/src/journal.rs:274-291 leave the host running
without a fallback record. A later checkpoint after the backlog drains can prevent the outage. High for severe outage
conditional on backlog and adoption, not evidence of routine vendor traffic or destroyed work. Different input and limit
from s10. No coverage drop.
