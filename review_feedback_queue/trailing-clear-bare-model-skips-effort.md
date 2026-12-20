# `/clear` skips re-applying carried effort after a bare `{}` model-switch reply

Reviewed commit: b664e66ff3228ebb7b49f5ac51840f2c42a58652

## TLDR

After running `/clear` in a direct-agent session, if the new conversation starts on a different model whose default
effort happens to match your carried effort, and the agent accepts the model switch with an empty `{}` reply while
resetting its effort internally, Farhelm skips re-applying your effort choice instead of sending it as launch and plain
Restart do.

## Details

Bucket: `other` (minor correctness edge case; affects only agents that report `configOptions` on `session/new` and then
return a bare `{}` on `session/set_config_option` while resetting effort). From the trailing review of
`0acd7fe23bd78474a03fca8b0b394ad91f22c00f..274581c8466adfc168f352c382fb289a0ff925d4` (run
`4def9ebb-0c4c-435f-8dda-a0c970d9c7b8`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `next_startup_step` gates `*unknown = true` on `Phase::Configuring`, omitting `Phase::Clearing`

Reviewer record `acp-checkpoint-v4/l1` (finding, log line 3; initially logged as lead at line 2; corroborated as
cross-group duplicate by `acp-restart-runtime-and-hosts/c5` at log line 7); location:
`crates/farhelm-supervisor/src/direct_agent/acp.rs:2159`.

- Reviewed commit: `274581c8466adfc168f352c382fb289a0ff925d4` (group commit `b664e66ff3228ebb7b49f5ac51840f2c42a58652`,
  `#5752`)
- Suggested bucket: `other`
- Confidence: `confirmed` (source and contract analysis)
- `proposed_drop`: none
- `possible_cover`: none (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` `R-A6JEC` describes the `/clear`
  difference without stating it as an accepted gap with rationale)

In `crates/farhelm-supervisor/src/direct_agent/acp.rs` (line 2149 in `b664e66ff3228ebb7b49f5ac51840f2c42a58652`, line
2159 at tip `274581c8466adfc168f352c382fb289a0ff925d4`), `AcpDriver::next_startup_step` marks the queued
`StartupStep::Carry` for effort as `unknown = true` when sending the model step only in `Phase::Configuring`:

```rust
if self.state.phase == Phase::Configuring
    && setting == Carried::Model
    && let Some(StartupStep::Carry { unknown, .. }) =
        self.state.startup.front_mut()
{
    *unknown = true;
}
```

The comment explains why plain Restart needs this: an effort that looked current before Restart changed the model may
have been reset, and only a new report confirms it. The same sequence happens on `/clear` (`Phase::Clearing`): when
`new_conversation_opened` receives `configOptions` from `session/new` with `model != carried_model` and
`effort == carried_effort`, both `Carry` steps are queued with `unknown: false`. Sending `session/set_config_option` for
the model does not set `unknown = true` on the following effort step because the phase is `Phase::Clearing`. If the
agent answers the model change with a bare `{}` (no `configOptions`, which ACP allows and `acp.rs` handles elsewhere),
`reported_config_options` is not called, and `carried_choice` sees the pre-model-switch effort as `Current` and skips
sending it.

When the agent does return `configOptions` in the model reply, `reported_config_options` clears `unknown = false` on all
remaining `StartupStep::Carry` steps anyway (`acp.rs:2301`), so allowing both `Phase::Configuring | Phase::Clearing`
adds no extra requests when options are reported and aligns `/clear` with launch and Restart on bare replies.
Neighboring group `acp-restart-runtime-and-hosts` confirmed `#5754` (`c7766479`) neither causes nor amplifies this gap
(`config_fallback` stays `false`, so `persisted_overrides` retains the user's pair and widening `acp.rs:2159` integrates
cleanly with `setup_finished()`).

Note on spec (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, `R-A6JEC`): `R-A6JEC` currently says for
`/clear` that "a value is sent although it looks current only while the agent has not yet reported the new
conversation's options", whereas for launch/Restart it says "Effort is sent although it looks current until that answer
reports the options." Aligning the code should update that sentence in `R-A6JEC` as well.

How to verify: add a unit test in `crates/farhelm-supervisor/src/direct_agent/acp/tests.rs` where a session on
`(pro, high)` runs `/clear`, `session/new` answers with `configOptions: config_at("flash", "high")`, and the `model=pro`
`session/set_config_option` answers with `{}`; assert a second `session/set_config_option` for `thinking=high` is sent
before returning to `Phase::Ready`.

### Provenance

Trailing code review of `0acd7fe23bd78474a03fca8b0b394ad91f22c00f..274581c8466adfc168f352c382fb289a0ff925d4` (run
`4def9ebb-0c4c-435f-8dda-a0c970d9c7b8`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `acp-checkpoint-v4/l1` (finding), group `acp-checkpoint-v4`, findings log line 3 (opened as lead at line 2)
- `acp-restart-runtime-and-hosts/c5` (duplicate candidate), group `acp-restart-runtime-and-hosts`, findings log line 7
  (revised from line 6)
