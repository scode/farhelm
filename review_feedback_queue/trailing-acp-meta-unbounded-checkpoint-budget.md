# AcpState::meta (and restored plan) has no byte budget live or on restore, letting large advertised settings push checkpoints past CHECKPOINT_BUDGET (wiping transcript) or MAX_CHECKPOINT (bricking the runtime)

Reviewed commit: 8c4177316f3caf3003414a2b2dbdf68b42c175c7

## TLDR

Because the supervisor keeps a direct agent's advertised settings whole inside its checkpoint without a byte cap, huge
settings lists can push checkpoints past the 12 MiB budget (wiping the entire saved transcript and `/clear` discard
notices) or, if restored near the 16 MiB host limit, cause the next checkpoint to be refused and permanently mark the
session unusable.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### AcpState::meta (and restored plan) has no byte budget live or on restore, letting large advertised settings push checkpoints past CHECKPOINT_BUDGET (wiping transcript) or MAX_CHECKPOINT (bricking the runtime)

Reviewer record `direct-agent-runtime-hardening/f6` (finding, log line 12); location:
`crates/farhelm-supervisor/src/direct_agent/acp.rs:4573`.

Reviewed commit: 8c4177316f3caf3003414a2b2dbdf68b42c175c7, b26a3c63594873863aa7ade6337d2cdc939dfb38 Suggested bucket:
other Confidence: confirmed proposed_drop: none possible_cover: none TLDR: Because the supervisor keeps a direct agent's
advertised settings whole inside its checkpoint without a byte cap, huge settings lists can push checkpoints past the 12
MiB budget (wiping the entire saved transcript and `/clear` discard notices) or, if restored near the 16 MiB host limit,
cause the next checkpoint to be refused and permanently mark the session unusable. Details: Commit
8c4177316f3caf3003414a2b2dbdf68b42c175c7 (#5549) updated `R-PS4ZX` ("Compact checkpoints") to keep `SessionMeta` and
`plan` whole in `AcpState` while cutting live updates to `MAX_EVENT_BYTES` and dropping them from `Transcript`,
specifically so huge advertised settings neither cut off viewers nor push `/clear` discard counts out of snapshots.
However, `AcpDriver::save()` (`crates/farhelm-supervisor/src/direct_agent/acp.rs:4012-4014`) serializes
`self.state.meta` and `self.state.plan` whole into every checkpoint (`CheckpointV1Out.driver`), and `checkpoint::encode`
(`crates/farhelm-supervisor/src/direct_agent/checkpoint.rs:294-321`) only sheds `runtime.set_aside` and
`runtime.transcript` when the blob exceeds `CHECKPOINT_BUDGET` (12 MiB):

1. **Live agent path**: `config_options()` / `collect_choices()` (`acp.rs:4573-4632`) caps only counts
   (`MAX_KEPT_LIST = 64` options × `64` choices) and label length (`MAX_KEPT_LABEL = 1024`), with no total byte budget.
   Even constrained by a single `<= MAX_PARTIAL` (4 MiB) stdout line, omitting `name` on 64×64 choices with 256-byte
   `"`-heavy `value`s (~2.05 MiB input line) duplicates `value` into both `id` and `name`, expanding to ~4.1 MiB JSON in
   `state.meta.config_options`; combined with `modes` (up to ~0.8 MiB), `commands` (~0.4 MiB), `plan` (~0.4 MiB),
   `calls` (`0.5 MiB`), `permissions` (`0.25 MiB`), `queued` (`0.125 MiB`), `stdout_partial` (`4 MiB` raw = `5.33 MiB`
   base64), and `intents` (`2 MiB` raw = `2.67 MiB` base64), the non-transcript checkpoint state reaches ~14.6 MiB >
   `CHECKPOINT_BUDGET` (12 MiB). `checkpoint::encode` then logs `tracing::error!` and drains both `set_aside` and the
   entire `transcript` to empty (losing history and `/clear` discard warnings despite #5549's goal).
2. **Restored checkpoint path (`R-HADPJ`)**: `AcpDriver::restore()` (`acp.rs:1257-1268`) checks only
   `SessionMetaUpdated(state.meta.clone()).validate()` and `PlanUpdated { entries: state.plan.clone() }.validate()`,
   which enforce `DIRECT_AGENT_MAX_LIST = 512` and `DIRECT_AGENT_MAX_LABEL_BYTES = 4096` with no byte bound (allowing up
   to ~15.9 MiB of `meta` and/or up to ~12 MiB of `plan`). A restored checkpoint carrying ~15.9 MiB of `meta` (or
   `meta` + `plan`) passes `checkpoint::decode` and `AcpDriver::restore`; on the next event or partial line,
   `checkpoint::encode` returns a blob > `agent_host::protocol::MAX_CHECKPOINT` (16 MiB) even after shedding the whole
   transcript, causing `publish_checkpoint` (`runtime.rs:3797-3804`) to return
   `Ended::Unusable { stopped: Stopped::Unusable }` and permanently stop the runtime.

Fix: Impose a total encoded byte budget on `AcpState::meta` (and `AcpState::plan` on restore), both when ingesting
updates/openings—or trimming non-essential labels/descriptions/non-model-or-effort options while preserving choice IDs
needed by `R-A6JEC`—and during `AcpDriver::restore` (falling back to default or fitting when exceeded), so the
worst-case non-transcript checkpoint stays strictly below `CHECKPOINT_BUDGET` (12 MiB).

How to verify: (a) Construct a valid <=4 MiB `config_option_update` line with 64×64 choices of 256 `"` characters (no
`name` field) alongside a 4 MiB `stdout_partial` and 2 MiB `intents`, call `checkpoint::encode`, and observe
`transcript` and `set_aside` completely drained and the blob exceeding 12 MiB; (b) decode and restore a <=16 MiB
checkpoint whose `driver.meta` (or `driver.meta` + `driver.plan`) is ~15.9 MiB, add one event, and observe
`checkpoint::encode` exceeding `agent_host::protocol::MAX_CHECKPOINT` (16 MiB).

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-runtime-hardening/f6` (finding), group `direct-agent-runtime-hardening`, findings log line 12
