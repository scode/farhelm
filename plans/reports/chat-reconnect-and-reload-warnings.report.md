### What this was about

A reconnect could erase the only indication that Farhelm had refused a chat action. Someone pressing Escape to take back
a queued message might not know whether the agent already had it. In both chats and terminals, Reconnect now still
looked available during an attempt. Separately, another failed Restart could hide warnings from an earlier attempt to
reopen an Antigravity (Farhelm) conversation.

### Things you should know

Farhelm checks the refreshed chat before showing a note outside the conversation. It reports whether a message is still
queued or already went to the agent. It keeps refusals and flags stops, model or effort changes and `/clear` that may
have been lost. It never retries them. As agreed, switching chats alone doesn't trigger a note. A note survives
switching until the user acts or the session settles the issue. Asking for Restart here clears it. If the run changes
elsewhere, the warning that the agent already got a message stays.

A setting can still take effect when the turn ends. The note appears in the meantime. A newer pending change can make a
stop look unresolved even when its target has gone away. Both are reasons to check before trying again.

Reconnect now dims after a quarter second to avoid flashing on quick attempts. It keeps keyboard focus and becomes
available as soon as the retry wait starts. The 60-second wait is unchanged.

Warnings now appear once below the Restart divider until the conversation opens successfully. The tests also reproduced
a missing warning about waiting messages after repeated failures, including when a replacement process became
unreachable. Up can recall those messages while the same supervisor is running. Recovery from a lost host covers
prompts, without restoring that host's transcript or reload warnings.

### Open questions and possible follow-ups

The existing session guide says `/clear` immediately discards waiting messages. They can still be waiting when clearing
fails. Correct that in the next website docs pass. Product code plans leave those pages to that separate review.

### PRs

- [#6958](https://github.com/scode/farhelm/pull/6958/changes) keeps warnings and waiting messages through failed
  Restarts.
- [#6959](https://github.com/scode/farhelm/pull/6959/changes) shows when Reconnect now is busy.
- [#6960](https://github.com/scode/farhelm/pull/6960/changes) reports interrupted chat actions.

### Checks run, reused and skipped

- On Linux x86-64,
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(direct_agent::tests::) | test(direct_agent::outbox::) | test(reconnect_now) | test(reconnect_card) | test(a_host_that_answers_again_reattaches_the_open_terminal_at_once) | test(returning_to_a_parked_session_reconnects_it_at_once)'`
  passed 939 tests at `bc430599` (run `472cc59b-a994-4177-8a03-4e1aa90eaaad`). This covers reconnect timing and focus,
  interrupted actions and layout at maximum text size.
- Reused
  `cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(direct_agent::runtime::tests::) | test(service::core::tests::direct_agents::)'`
  on Linux x86-64 at `e678b1b8` (run `ab2e5c35-4bbc-4ea5-af70-cecadab26f7a`, 351 passed). This includes the reproduced
  losses. Later changes left the tested supervisor behavior and shared message tracking unchanged.
- `cargo fmt -p farhelm-gui -- --check`, `dprint check`, the instruction, changelog and test sleep checks, and
  `scripts/spec-for check` passed for the changes. The spec check reported 382 existing warnings. Skipped the full suite
  and live agents because the focused tests exercise the failures with controlled process and connection states.

### Review gate

Each PR passed its independent Opus review after corrections. The reviews led to fixes including recovery of unsaved
waiting messages and handling ambiguous refusals. The whole-stack spec review and two follow-up reviews checked the
corrections, including Ctrl+C followed by taking back a queued message while an older turn was still running. I added
the final missing test references locally and verified the review scope stayed the same. The final wording review led to
three edits to shorten refusals and remove repeated message labels. The GUI run above covers those edits.
