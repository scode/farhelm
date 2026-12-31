### What this was about

After a reboot, Antigravity could answer questions about yesterday's conversation while the chat showed only today's
messages. When Farhelm has no conversation left to display, Restart now asks Antigravity for earlier messages if it can
return them. In the scripted reboot test the previous prompt and answer both appeared once, the model and effort stayed
selected, and the next turn continued the same conversation.

### Things you should know

Antigravity may return part of the conversation or none. Farhelm says when it gets no messages. If Antigravity refuses
to load them but can resume, Farhelm drops any partial replay and warns when the conversation is ready. If both attempts
fail, Restart reports both failures. It never opens a different chat.

If loading hangs, try Restart again. While the supervisor remembers the interruption, it tries to resume without history
first if it can. Another reboot can lose that reminder. Once you exchange new messages on that retry, Restart keeps them
and won't fill in the older gap. This also applies to sessions already restarted before this fix.

### Open questions and possible follow-ups

The scripted test proves Farhelm can display both sides of a replay. What the installed Antigravity returns is still
unverified. The plan requires separate authorization for a real conversation. I recommend just one next check, with that
authorization, in a disposable chat. Verify both earlier messages on screen after reboot and a new turn in the same
conversation. This leaves the shared SQLite history work separate. Replay alone can't guarantee a complete history.

### PRs

- [#7514](https://github.com/scode/farhelm/pull/7514/changes) recovers Antigravity messages on Restart and keeps a way
  to resume if history is unavailable.

### Checks run, reused and skipped

On Linux, 631 selected tests passed at `c4fcbdd4` in run `d42c96a2-55cc-4197-a2c8-7991bc3106b0`. This included 20
end-to-end cases, checkpoint compatibility, host recovery and the scripted agent. The last behavior change discarded a
failed resume's model menu before loading. I reused the unaffected cases and reran the agent tests and affected host and
checkpoint cases. At `e2fcd7b4`, 281 of 282 passed in `c750d726-06b4-4688-aae6-3c5d0da4cd4d`. The new checkpoint test
had omitted the reply confirming Guarded mode. I corrected only that test and it passed at `5ada29cf` in
`9d64b81f-2f34-4343-809e-b9ad89ebe5a5`. The final changes only reworded errors. All 275 agent protocol tests passed at
`c7f6f270` in `4084bb12-dd7c-4440-8600-879d0f4aedf0` with
`cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(/^direct_agent::acp::/)'`. The other checks still apply
because setup, host lifetime and checkpoint data didn't change. No runtime skips in these selections.

The earlier three runs used these selections with `cargo nextest run --locked`, in order.

- `-p farhelm-supervisor --lib -p farhelm --test e2e -E 'test(/^direct_agent::(acp|checkpoint|transcript)::/) | test(/^direct_agent::runtime::.*(restart|replay|checkpoint|load|empty_history|adopt|unusable|host_read)/) | test(/^service::core::tests::direct_agents::.*(restart|host|checkpoint|adopt|unreadable|unusable)/) | test(inconsistent_claude_checkpoint) | test(/^direct_agents::.*(restart|replay|clear|named_create)/)'`
- `-p farhelm-supervisor --lib -E 'test(/^direct_agent::acp::/) | test(/^direct_agent::checkpoint::.*(format_16|old_cold)/) | test(/^service::core::tests::direct_agents::a_failed_restart_keeps/)'`
- `-p farhelm-supervisor --lib -E 'test(format_16_remembers_an_interruption_before_initialize)'`

Rust formatting, changed Markdown and fixture formatting, whitespace, test delays, changelog, instruction and spec
checks passed. The spec checker reported 370 warnings. The desktop app and other agent protocols didn't need a wider run
for this supervisor change.

### Review gate

Opus and the full spec review identified cases involving stale settings, fallback errors, warnings and losing the only
record of an interrupted load. The fixes went through independent reviews of the changes, ending with a clean review of
the corrected checkpoint test. The user-facing text review found four errors that repeated the conversation ID or
obscured the order of the attempts. I applied the wording fixes and verified them locally against the reviewed rules.

### Landing

The independent full review found that a gap during history loading could let the tail of the old reply appear as a new
message. That partial reply could then prevent another attempt to load the history. I stopped accepting those updates
after a failed opening, including after a new supervisor takes over. If the agent returns an unusable conversation ID,
the error now names the conversation you tried to reopen. A fresh review checked both fixes and the wording review
passed. The changes to session warnings and transcript selection leave the rules for replacing history intact.

One older rule about failed starts appears to exclude replies to Antigravity requests. The rule for forms requires a
cancellation reply. I left that reply intact because the fix only changes which incoming updates Farhelm accepts.

#### Checks across the five plans

I reviewed launcher validation, Antigravity history, transcript selection, session warnings after Rename and literal
prompts after cancelled composition together. Independent readers checked interactions across the plans. The final
combined tree was `450c6b36` (working copy `366f984f`). I compared each rebased stack with its tested version outside
the plan records.

I used the test recorder on Linux x86-64 with four nextest slots and retries off. The first run,
`e56f39e6-a5a5-4c62-a216-d02314bca291`, tested `94b0b0ec` on `21a1dd22` before the last fixes. Nextest counted 6,819
passes out of 6,820 selected. One counted pass skipped its login shell check because zsh was missing. The custom agent
test failed on an outdated catalog expectation. I kept the unaffected launcher field and path results because the later
fixes left their validation unchanged.

`cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model -p farhelm-helm -p farhelm-proto -p farhelm-supervisor -p farhelm --lib --test e2e --test spawn_cli -E 'test(/^(direct_agent|launcher|host_text|selection|components::tests::text_input|session_list|session_cache|direct_agents|session_lifecycle|launch|agent_kind|launches|service::core::tests::direct_agents)::/) | test(rename) | test(disputed_launch) | test(permission_reply) | test(restart) | test(launch) | test(model_id) | binary(spawn_cli)'`

After all fixes, the corrected catalog test passed alone in `053ef656-65eb-4775-a757-19a06199c2dc`.

`cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model -p farhelm-helm -p farhelm-proto -p farhelm-supervisor -p farhelm --lib --test e2e --test spawn_cli -E 'test(a_custom_named_start_uses_the_catalog_and_restarts_after_removal)'`

Run `0dff166d-8623-449c-a3c7-3ec596e24a0e` passed 4,611 of 4,612 selected tests with no runtime skips. This included the
login shell check with an isolated copy of zsh and the corrected catalog test.

`cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model -p farhelm-helm -p farhelm-proto -p farhelm-supervisor -p farhelm --lib --test e2e --test spawn_cli -E 'test(/^(direct_agent|direct_agents|session_list|components::tests::text_input|service::core::tests::direct_agents)::/) | test(rename) | test(restart) | test(launch_order) | test(held_row) | test(a_listing_during_a_restart_keeps_the_session_as_last_listed) | test(unreadable_tab) | test(restarting) | test(a_custom_named_start_uses_the_catalog_and_restarts_after_removal) | test(permission_summary) | test(disputed_launch)'`

The remaining test had passed in the first run. After aborting the first supervisor, the fixture reported that a
supervisor was already running when it tried to start the second. It failed before reaching the changed listing
behavior. All ten isolated repetitions passed without skips on the same tree in batch
`01f3503a-91e1-49dc-ac45-3fc258cf72f7`. I couldn't reproduce the failure or establish its cause.

`python3 scripts/hunt-rust-tests.py --repeat 10 --timeout 100 --execute -- cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model -p farhelm-helm -p farhelm-proto -p farhelm-supervisor -p farhelm --lib --test e2e --test spawn_cli -E 'test(a_deleted_restarts_scope_is_retried_at_startup_after_its_host_is_gone)'`

The following checks passed with 371 spec warnings and no errors. I left unrelated suites out because these changes were
covered by the selected tests.

`git diff --check origin/main HEAD && python3 -B scripts/spec-for check && python -B scripts/check-test-sleeps.py && cargo fmt --all -- --check && python3 scripts/check-agents-md.py && python3 -B scripts/todo-picker.py check && python3 releasing/check-changelog.py format && git diff --name-only --diff-filter=AM origin/main HEAD -- '*.md' | xargs dprint check`
