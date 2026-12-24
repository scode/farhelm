# False lost-prompt and lost-permission-answer warnings repeat into a fresh /clear transcript

Reviewed commit: fc7d5b67ee1118b15213df31c94cd708c86c87a6

## TLDR

After reconnecting during `/clear`, the fresh conversation's transcript can repeat misleading warnings claiming prompts
or permission answers were lost even when they were already checkpointed or synthesized internally.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### False lost-prompt and lost-permission-answer warnings repeated into fresh /clear transcript for already-checkpointed or driver-synthesized intents

Reviewer record `acp-clear-restart/f1` (finding, log line 10); location:
`crates/farhelm-supervisor/src/direct_agent/runtime.rs:1108-1185`.

Turn 2 synthesis revision of f1: expanded to include driver-synthesized `OutboundKind::PermissionAnswer`
(`cancel_permission` / `withdraw_permissions`) and `StartupStep::Prompt` alongside checkpointed `send_queued` prompts —
all share the same root cause in `Core::unrecorded_user_messages()` (`runtime.rs:1108-1114`) and
`repeat_recovery_warnings` (`runtime.rs:1151-1185, 1311-1313`). Reviewed commit:
fc7d5b67ee1118b15213df31c94cd708c86c87a6, faf3cef1610bd92c80765561b5c6bdc794b5a356 Suggested bucket: other Confidence:
confirmed proposed_drop: none possible_cover: none Caveats: The warnings say 'may not have been delivered ... Send it
again if the agent did not act on it'. For a checkpointed queued prompt, the prompt's own UserPrompt row appears right
after the warning in `s2`'s transcript on replay; for an auto-cancelled permission request during `/clear`, there is no
pending request in `s2` for the user to re-answer anyway. Outside `/clear`, the same `unrecorded_user_messages()` check
also fires for checkpointed queued prompts drained at turn end, `StartupStep::Prompt` (`acp.rs:1660`), and
`withdraw_permissions` (`acp.rs:2302`), while commit `fc7d5b67ee1118b15213df31c94cd708c86c87a6` newly persists all
`warn_about_lost_input` warnings across `fresh_transcript` into the cleared conversation's snapshot. TLDR: If the
connection to the agent host drops while `/clear` is opening — right after a saved queued prompt drains into the new
conversation or after Farhelm auto-cancels an agent permission request during the clear — Farhelm falsely warns in the
new conversation's transcript that a prompt or permission answer may not have been delivered and advises sending it
again, even though nothing the user sent was lost. Details: `Core::unrecorded_user_messages()`
(`crates/farhelm-supervisor/src/direct_agent/runtime.rs:1108-1114`) flags every intent in `old.intents` with
`!intent.recorded && intent.kind.is_users()`, and `Core::warn_about_lost_input()` (`runtime.rs:1151-1185`) emits one
warning per flagged intent and stores all of them in `repeat_recovery_warnings` so `Core::apply()`
(`runtime.rs:1311-1313`) re-emits them into the fresh transcript when `fresh_transcript` runs.

Two `/clear` trigger paths (both confirmed from source):

1. Already-checkpointed queued prompt drained by `/clear`: User runs `/clear` (`session/new` sent and checkpointed),
   queues prompt P1 (checkpoint C1 accepted holding `Phase::Clearing` and `queued = [P1]`), then the agent answers
   `session/new` naming `s2` with no setup steps needed. `new_conversation_opened` (`acp.rs:2035-2060`) ->
   `next_startup_step` (`acp.rs:1643-1648`) -> `send_queued` (`acp.rs:2249-2259`) -> `send_prompt` (`acp.rs:2195-2199`)
   emits `OutboundKind::Prompt` (`is_users() == true`, `driver.rs:126`), appending an `Intent { recorded: false, .. }`
   to `old.intents`. If the connection drops before checkpoint C2 is accepted (the exact window of commit
   `faf3cef1610bd92c80765561b5c6bdc794b5a356`), `restored` rebuilds from C1 (which still holds `[P1]` in `queued`),
   `warn_about_lost_input(&old)` emits 'A prompt may not have been delivered... Send it again if the agent did not act
   on it' and saves it in `repeat_recovery_warnings`, and replaying `session/new` copies that false warning into `s2`'s
   fresh transcript right before delivering P1 from C1's queue (or on a journal gap, `clear_cut_short` -> `send_queued`
   delivers P1 to `s1` right after the warning).
2. Driver auto-cancelled permission request during `/clear`: While `/clear` is in flight (`Phase::Clearing`), the agent
   sends `session/request_permission`. `AcpDriver::on_request` (`acp.rs:2559-2560, 2585-2587`) calls `cancel_permission`
   (`acp.rs:3822-3832`), which emits `OutboundKind::PermissionAnswer` (`is_users() == true`, `driver.rs:127`) without
   any user input. If the connection drops before the next checkpoint is accepted, `warn_about_lost_input(&old)` emits
   'A permission answer may not have been delivered... Send it again if the agent did not act on it' and saves it in
   `repeat_recovery_warnings`. When `restored` replays the journal, the request is auto-cancelled again and the replayed
   `session/new` carries the bogus 'A permission answer may not have been delivered' warning into `s2`'s fresh
   transcript. (`withdraw_permissions` at `acp.rs:2298-2306` during `on_gap` at `acp.rs:3484` similarly emits
   `OutboundKind::PermissionAnswer` without user input.)

Violation: R-650Q4 (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:465-468`) specifies warning about 'what the
user did that no accepted checkpoint holds yet (a message, or a prompt queued behind a turn) ... each lost message or
queued prompt gets a warning, one each.' Neither a prompt already persisted in C1's queue nor a driver-synthesized
permission cancellation is uncheckpointed lost user input.

Verification: Unit tests in `runtime/tests.rs` mirroring `a_replayed_opening_keeps_each_lost_prompt_warning`: (a)
checkpoint C1 after queueing P1 during `/clear`, feed `first_clear_answer(true)` to `core`, restore from C1, call
`warn_about_lost_input(&core)`, replay `first_clear_answer(true)`, and assert 0 lost-prompt warnings while P1 is
delivered; (b) checkpoint C1 after `session/new`, feed a `session/request_permission` line to `core` (auto-cancelled
during `Clearing`), restore from C1, call `warn_about_lost_input(&core)`, replay `first_clear_answer(true)`, and assert
0 lost-permission-answer warnings.

Fix: Distinguish driver-synthesized cancellations (`cancel_permission`, `withdraw_permissions` on gap) from user
`RespondPermission` answers (e.g. a non-user flag on `Intent` or `OutboundKind::Protocol` for automatic cancellations),
and for `OutboundKind::Prompt` intents drained from `queued`, preserve whether the queued prompt was already recorded in
an accepted checkpoint (or compare total unrecorded user prompts in `old` against prompts preserved in
`restored.driver.queued_prompts()`) so prompts still saved in C1 are not warned as lost (while still warning if an
uncheckpointed queued prompt drained into `old.intents` before disconnect).

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `acp-clear-restart/f1` (finding), group `acp-clear-restart`, findings log line 10

Extended from the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-direct-runtime-2/l4`, `sup-direct-runtime-3/f3`.

### The ordinary reconnect, without a /clear

Two reviewers of `4e37eb7dfda23b360aa77897bab84c00336c7631` reported this route on its own (from reading the source;
`direct_agent/runtime.rs:1527-1591`). A prompt waits behind a turn or a permission request, or while the agent starts,
and a checkpoint with it in the queue is accepted. The agent's output or the user's answer releases it, and the
connection ends before the checkpoint holding the new message is accepted. The rebuilt run restores the prompt in its
queue and sends it itself, but the user has already been told that it may not have been delivered and to send it again.
Someone who does that at once gives the agent the same instruction twice. If several prompts were held while the agent
started, each gets a false warning.

When the release came from the user's own unrecorded permission answer, the prompt stays queued behind the question
again instead of being sent at once. It is still not lost.

`queued_prompts_missing_from` does not catch this, because it compares only the two queues and the prompt has left the
old one. A fix is to match the old run's unrecorded prompt messages against the restored queue, by content as the queue
comparison does, before warning.

A core test: queue a prompt behind a question, take the checkpoint body, mark it recorded, feed the turn's end, rebuild
from the body, call `warn_about_lost_input(old)`, and feed the same line. Expect no prompt warning while
`prompts_in_record` holds the prompt.
