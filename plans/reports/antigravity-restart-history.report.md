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
