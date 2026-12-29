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
