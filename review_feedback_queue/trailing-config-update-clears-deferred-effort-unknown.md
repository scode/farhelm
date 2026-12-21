# config_option_update during startup clears unknown on deferred launch effort before the model change answers, letting effort be skipped

Reviewed commit: b26a3c63594873863aa7ade6337d2cdc939dfb38

## TLDR

When launching a direct agent with both a model and an effort setting, if the agent sends an asynchronous configuration
update before answering the model change (for example, while Guarded mode or the model switch is still in flight),
Farhelm can skip applying the requested effort if it looked current before the model switch, even if switching models
reset the agent's effort.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### config_option_update during startup clears unknown on deferred launch effort before the model change answers, letting effort be skipped

Reviewer record `direct-agent-runtime-hardening/l2` (finding, log line 3); location:
`crates/farhelm-supervisor/src/direct_agent/acp.rs:2022`.

Reviewed commit: b26a3c63594873863aa7ade6337d2cdc939dfb38 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: When launching a direct agent with both a model and an effort setting, if the agent
sends an asynchronous configuration update before answering the model change (for example, while Guarded mode or the
model switch is still in flight), Farhelm can skip applying the requested effort if it looked current before the model
switch, even if switching models reset the agent's effort. Details: Commit b26a3c63594873863aa7ade6337d2cdc939dfb38
deferred a launch's effort behind a model change in `opened()`
(`crates/farhelm-supervisor/src/direct_agent/acp.rs:1707-1721`) by queueing
`StartupStep::Carry { setting: Carried::Effort, value, unknown: true }` behind `StartupStep::SetConfig` for the model
(and behind `StartupStep::SetMode` on Guarded launches).

However, `reported_config_options()` (`acp.rs:2022-2029`) clears `*unknown = false` on every queued `StartupStep::Carry`
unconditionally whenever it is called, and `on_update()` (`acp.rs:3188-3195`) calls `self.reported_config_options(...)`
on every `session/update` with `sessionUpdate == "config_option_update"`. Consequently:

1. If a `config_option_update` arrives while `StartupStep::SetMode` (Guarded) is in flight—before `SetConfig` for the
   model has even been sent—or while `SetConfig` for the model is still in flight, `unknown` on the deferred
   `Carry(Effort)` is cleared to `false` using pre-model-change options.
2. When `SetConfig` for the model then succeeds without returning `configOptions` (`acp.rs:2763-2773`),
   `next_startup_step()` (`acp.rs:1897-1906`) calls
   `launch_choice(&self.state.meta, ConfigCategory::Effort, &value, false)`. If the pre-model effort happened to match
   the requested effort, `launch_choice` returns `CarriedChoice::Current` and skips sending `session/set_config_option`
   for effort—violating `R-A6JEC` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:675-678`: "A launch's own
   effort waits the same way behind a model it changes: it is judged when its turn comes, against the configuration the
   model's answer reports, its selector matched by choice ID or label as at launch, and is sent although it looks
   current until that answer reports the options").

Note also that the same premature clearing occurs during `/clear` (`Phase::Clearing`) when `config_option_update`
arrives while Guarded `SetMode` or `Carry(Model)` is in flight.

Fix: Either only clear `unknown` on `StartupStep::Carry` entries that are not still waiting behind an earlier
`SetMode`/`SetConfig`/`Carry(Model)` step (and/or re-mark any remaining `Carry(Effort)` as `unknown = true` when sending
a startup `SetConfig` for `Model`, clearing it only from that `SetConfig`'s own `Ok(result)` carrying `config_options`
or a subsequent update after the model step completes).

How to verify: In `acp/tests.rs`, extend `a_launch_effort_is_chosen_after_its_model`'s `unreported` case by delivering a
`session/update` `config_option_update` (still showing `model: flash, effort: high`) while `session/set_config_option`
for `model: pro` is in flight, then answering that request with `{}`: no effort `session/set_config_option` is sent.

### Guarded mode confirmation deterministically clears deferred effort's `unknown` flag before the model switch (`#5860`)

Reviewer record `antigravity-acp-mode-config/f3` (finding, log line 9); location:
`crates/farhelm-supervisor/src/direct_agent/acp.rs:2387`.

- Reviewed commit: `171c1d10761252263a8a5484a87537bc1382f8c1`
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`

After `#5860` moved Guarded mode off `session/set_mode` onto `session/set_config_option` (`configId: "mode"`), this bug
no longer requires an asynchronous `config_option_update`: `R-3CZP5` requires Guarded's reply to carry `configOptions`
(and `fake_acp` also emits `config_option_update` before replying), so `on_response` deterministically calls
`reported_config_options` (`acp.rs:2359-2392`) before the model step is even sent:

1. On a Guarded launch (`plan.guarded = true`, `plan.model = Some("pro")`, `plan.effort = Some("high")`) when
   `session/new` reports `mode = default`, `model = flash`, `thinking = high`, `opened()` (`acp.rs:1925-1949`) queues
   `StartupStep::SetConfig("mode", "auto")`, `StartupStep::SetConfig("model", "pro")`, and
   `StartupStep::Carry { setting: Carried::Effort, value: "high", unknown: true }`.
2. Guarded's mandatory `configOptions` reply clears `unknown = false` on the queued `Carry(Effort)` step
   (`acp.rs:2387-2391`).
3. `next_startup_step` (`acp.rs:2196-2198`) then pops `StartupStep::SetConfig("model", "pro")` without re-arming
   `*unknown = true` on the following `Carry(Effort)` (unlike `StartupStep::Carry { setting: Carried::Model, .. }` at
   lines 2218-2226, which only re-arms during `Phase::Configuring`).
4. If the agent answers the model switch with `{}` (bare success, no `configOptions`), `launch_choice`
   (`acp.rs:5835-5846`) sees pre-switch `thinking.current == "high"` with `!unknown`, returns `CarriedChoice::Current`,
   and skips sending `thinking = high` against `R-A6JEC`.

The same premature clearing occurs in `Phase::Clearing` when a Guarded `/clear`'s `session/new` omits `configOptions`
(queuing `SetConfig(mode)`, `Carry(Model, unknown: true)`, `Carry(Effort, unknown: true)`): Guarded's mandatory
`configOptions` reply clears `unknown` on `Carry(Effort)`, and `acp.rs:2221` gates re-arming `*unknown = true` on
`self.state.phase == Phase::Configuring` (related to `trailing-clear-bare-model-skips-effort.md`), so sending
`Carry(Model)` in `Phase::Clearing` does not re-arm `Carry(Effort)` either.

Existing test `a_launch_effort_is_chosen_after_its_model` (`acp/tests.rs:8690`) missed this because its `unreported`
case uses `plan()` with `guarded: false`.

How to verify: In `crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_launch_effort_is_chosen_after_its_model`,
run the `unreported` sub-case with `guarded: true`, answer Guarded's `session/set_config_option` with
`{"configOptions": with_mode(config_at("flash", "high"), mode_option("auto"))}`, then answer the model
`session/set_config_option` with `{}`: the driver reaches `Phase::Ready` without sending the effort request.

Fix: Re-arm `*unknown = true` on a following `StartupStep::Carry { setting: Carried::Effort, .. }` step whenever
`next_startup_step` sends a model change — both in `StartupStep::SetConfig` (for a model option) and in
`StartupStep::Carry { setting: Carried::Model, .. }` across both `Phase::Configuring` and `Phase::Clearing` — and/or
avoid clearing `unknown` on `Carry(Effort)` in `reported_config_options` while a preceding model step is still queued.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-runtime-hardening/l2` (finding), group `direct-agent-runtime-hardening`, findings log line 3

Extended by trailing code review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282`
(run `69d3f120-286b-4b3f-a916-8cfe1abd748b`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `antigravity-acp-mode-config/f3` (finding), group `antigravity-acp-mode-config`, findings log line 9
