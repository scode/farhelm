### What this was about

After Stop, a message could stay marked “queued” without saying what it was waiting for. If you pressed Escape to take a
message back, you couldn't tell whether the request was still pending.

### Things you should know

The message now says when it’s waiting for the turn to end. Reconnecting restores the explanation from the current queue
and turn. It doesn't assume Stop succeeded or restart the old Stop timer.

Codex can accept a message during a turn. If a new viewer can't tell which turn a message was meant for, Farhelm
explains when next-turn messages go through. The host's queue listing omits that choice.

After a second, a pending take-back shows progress beside the message. The queue count can drop before the agent accepts
it. Progress stays visible through that gap. Only a confirmed return puts the message back in the editor. Reconnecting
doesn't retry the request.

### Open questions and possible follow-ups

The session and Antigravity guides still say that clearing the conversation discards queued messages. The existing
product rule says it leaves those messages alone. This predates the change and belongs in the docs refresh because code
plans leave those pages alone.

### PRs

- [#7078](https://github.com/scode/farhelm/pull/7078/changes) Explain queued messages and show pending take-backs.

### Checks run, reused and skipped

The desktop tests covered Stop, reconnect, questions, delivery races, staggered take-backs, closure, accessibility and
voice recordings at minimum pane width. All selected tests passed on each revision.

- `23def67e` ran 1,169 tests (`3596893a-4249-4eb9-8ad4-364a5080affb`).
- `100931c2` ran 1,173 (`8feab783-b7dc-4df5-a01b-859c9435dee0`).
- `69fc7790` ran 1,174 (`08b65b4a-0798-4cf2-90d5-7c8c9a91fee9`).
- `8e8549a6` ran 1,174 (`8a529745-9c47-4ff4-865c-081650ca9ac0`).

```sh
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Direct agent queue, stopping and view' --concurrency '4 nextest slots, zero retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^direct_agent::/)'
```

I reused the last run for unchanged behavior. After adding an explicit maximum text size check, I reran that test at
`5a0264d4` (`1f33ef3c-8ec6-4c4c-93f7-9036b1cc8cd8`). After the final label edit, all 28 stopping tests passed at
`2207549c` (`8d9429bc-ac89-4ce1-bcc8-d93df3f178c8`), including that layout.

```sh
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Maximum text size recording and take-back layout' --concurrency '4 nextest slots, zero retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/a_slow_take_back_leaves_the_turn_wait_readable$/)'
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Take-back labels and stopping' --concurrency '4 nextest slots, zero retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^direct_agent::tests::stopping::/)'
```

Formatting, whitespace, test delay, instruction and changelog checks passed. The spec checker reported 371 warnings and
no errors. I skipped live agent sessions and unrelated suites because only the desktop display changed. The fake host
lets the tests delay each answer independently.

### Review gate

Opus High caught waits after Stop in Antigravity, turns that lost timing information, and unknown destinations after
reconnect. I corrected all three. The spec already allowed both permission requests and forms between turns, so that
planned correction was unnecessary.

The whole-stack spec review found the gap before acceptance. Delta review caught clipped progress for a voice recording
at maximum text size. I corrected both and verified the result through delta review. The wording review suggested
“Taking it back…” so the action reads naturally on its own line. I applied that edit and verified it and the test
assertion locally.
