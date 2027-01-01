# Queued prompts lose their row while Codex is still deciding whether to accept them

Reviewed commit: 88d4fd3346988017f7e2ef337539e8392c5fb834

## TLDR

A queued message disappears while Codex decides whether to take it. The same happens to a pending submission on
reconnect.

## Details

Review codex-5/l4 at 88d4fd3346988017f7e2ef337539e8392c5fb834

In crates/farhelm-supervisor/src/direct_agent/codex/input.rs:406-423 the queue update removes a prompt at dispatch. Its
row arrives only on acceptance at 625-628. In crates/gui/farhelm-gui/src/direct_agent/view.rs:3905-16 the app marks
listed IDs queued but does nothing for those that leave for dispatch. outbox.rs:389-394 leaves them Seen(Waiting), or
Seen(Sent) on a snapshot at 492-500. Neither satisfies sending() at 114-116. view.rs:11661-11710 draws neither a queued
nor sending row unless a slow take-back is pending. Compare R-MQKCY and R-F20D9 (CONTRACT.md:794-796). Trace a queued
start released at turn completion with a delayed reply. Render unanswered dispatched copies separately until settled
without making them retractable. Synthesis: crates/farhelm-proto/src/direct_agent/CONTRACT.md:367-390 explicitly orders
removal before echo, while GUI R-A70GF at direct_agent/CONTRACT.md:223-228,250 requires retaining unanswered
submissions. The departure is not acceptance. Account for this separately from sending() because view.rs:5166-87 and
4690-4710 also use that predicate for stop priority and capacity.

Suggested bucket: other, temporary disappearance of the message. Confidence: confirmed by source.

Possible coverage: R-ATSYP addresses travel to host, R-F20D9 also covers awaiting echo.

### The desktop can send into a full queue

Reviewed commit: e2c74cb5a8012de460df0bde3741bde9638853b7

The missing row also makes a full queue look like it has room. Enter clears the draft and sends a message the host
refuses. If you keep typing, the refused message comes back in history instead of the editor.

In `crates/farhelm-supervisor/src/direct_agent/codex/input.rs:292–307,327–333,503–535` the host counts the outstanding
submission against the 16-message and 128 KiB limits but lists only accepted and held messages. Take 15 accepted
messages and one held behind a request. Dispatch removes the last one from the list. The host still counts 16.

Under `crates/gui/farhelm-gui/src/direct_agent/`, the earlier listing already moved the message out of Sending
(`view.rs:4623–4629` and `outbox.rs:428–433`). Reattaching sets Seen(Sent) instead (`outbox.rs:545–555`). Neither passes
`sending()` at lines 137–139, so `view.rs:5570–5613` counts 15 and lines 5925–5953 allow the next send. Compare R-ATSYP
and R-7KWMV. The host still refuses the excess message.

Keep a visible, non-retractable row. Include the outstanding ID and cost in updates and snapshots. Count it once, until
the answer or a matching item. An early item releases the next held message (`codex/input.rs:760–781,834–867`), so
charge the successor alone at that point. Cover dequeue and reconnect alongside the uninterrupted send in
`tests/accepted.rs:256`.

Trailing review outbox/l1, codex/l6 and waiting/l8. Introduced in 4cf12ae12ee356bcf7c638589ddc54613fe2abc1. See also
6ded7d91cbb569d51e213fc00649b588702678db and 33272e3ee5edddc8ca69df1cae30ed68b268af24. Confirmed by source. Other
priority given the short window and return by ID. R-ACCKR permits early pickup but does not waive the desktop check.
