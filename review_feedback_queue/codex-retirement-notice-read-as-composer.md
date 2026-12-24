# Most Codex drift checks take the model retirement notice for the normal prompt

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When Codex announces that the drift suite's model is being retired, most Codex drift checks take its question about
switching models for the normal prompt. They type a test message into it, in the maintainer's logged-in Codex, and
usually report a misleading failure. One check can report success although Codex's prompt never opened. The documented
behavior is to leave the question to the user and report the check as unable to run.

## Details

Bucket: `other`. Harm is confined to opt-in maintainer test tooling. It needs the suite's model to be under a retirement
notice. Whether a typed digit can change the maintainer's saved model is not established.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `e2e-drift-1/l4`, `e2e-drift-2/f2`, `e2e-drift-3/c3`. Source and contract
analysis only, unless the text says otherwise.

Location: `crates/farhelm/tests/e2e/real_agent_capture/drift/mod.rs:226`.

`profile(Codex).composer` is `[" · context ", "use existing model"]` (`drift/mod.rs:226`). The second cue is an option
in Codex's model retirement notice, so `Terminal::ready` returns `Ok` while the notice is up. The comment above it says
this lets `model_selection` report COULD NOT RUN through `startup_interruption`, but `startup_interruption` and
`codex_retirement_prompt` are called only in `model_selection.rs` (118, 163). No other case looks for the notice after
`ready`.

`docs/harness-drift-tests.md`, "Reading the result" (415-416), says COULD NOT RUN covers "a vendor prompt the test
leaves for the vendor's user to answer", "such as Codex's model retirement notice".

`type_text` sends the whole prompt and only then looks for its echo; Enter normally follows only after the echo. The
notice as pinned in `model_selection.rs:429-430` is a numbered menu ('1. try new model', '2. use existing model',
'enter/esc confirm'), and most prompts contain digits (random hex labels, 'sleep 12'). If the menu ignores text, the
result is 'composer did not echo the new input' after 20 s, reported as FAILED.

Affected cases:

- `check_tracked_restart` with `TrustPolicy::AutoAnswer` (`base`, and `wrapper_prefix` through it) types right after
  `ready`. The `after_ready` callback of `wrapper_prefix` only inspects the process.
- `capture_timing_hooks.rs`: neither half checks. For Codex both wait in `early_capture` for three seconds, which only
  looks for a capture or a refusal, and then type.
- `conversation_rotation.rs:1273` is followed by `seed()` and `type_text`; `named_conversation.rs:64` and
  `instructions_delivery.rs:65` type a prompt too.
- `permission_modes.rs:132` (`check_mode`): for Codex YOLO nothing follows `ready`, because Codex has no footer reader
  (`screen_reader.rs:125`) and the mode is not Custom. The mode is reported as confirmed with the notice on screen. The
  Codex Custom modes go on to type a prompt.
- `initial_prompt.rs:80` types nothing, waits out `TURN_LIMIT` and fails.
- `reasoning_effort.rs`, `check_launch`: the 12 s display wait ends with no effort read, and when `play_turn` is set
  `live_reply` types the prompt before the missing effort is judged. An effort without a turn fails without typing.
- `screen_status.rs`, `check_activity`: `ready`, then `Session::idle`, then `approved_command` types the request. `idle`
  may not stop it: the rules of `CodexReader` know none of the notice's words, and `codex_has_composer` accepts a last
  '›' row with only indented rows below, unless the title says action is required. If the notice's lower rows are not
  indented, the case fails at `idle` after 30 s without typing.
- `subagent_rejection.rs`, `seed_parent`: `send_prompt` right after `ready`.
- `prompt_delivery.rs`, `check_delivery`: `wait_until_idle` and the paste-mode check, then the supervisor pastes the
  prompt and sends Tab, with no echo check between them. It depends on the same Idle reading as `screen_status`.

Not affected: `declared_command` and `workspace_trust` use `workspace_trust::composer_cues`, which for Codex is only ' ·
context '. They wait out `START_LIMIT` and report FAILED without typing, which is still not the documented verdict.

These cases use the user's real Codex home, so an answer chosen by a typed digit could change their saved model. Not
established: whether a digit, a paste or Tab acts in that menu, what Codex would then save, and the notice's exact
indentation.

How to verify: compare the callers of `ready` with the callers of `startup_interruption`, or feed the notice text in the
`model_selection` unit test to the profile cues.

Fix: have `Terminal::ready`, or one shared step after it, return `CouldNotRun` while the notice is on screen before the
first turn, and keep the model check of `model_selection` there.

Reviewers' suggested bucket: other. The defect needs the suite's Codex model (gpt-6-luna) to be under a retirement
notice.

Confidence: confirmed from source for the readiness result, the missing checks, the wrong verdict and the YOLO pass. The
effect of the keys is unverified, and nothing was run.

Possible cover: none known.
