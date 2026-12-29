# A refused steer erases the reconnect warning for a Ctrl+C interrupt already sent

Reviewed commit: 88d4fd3346988017f7e2ef337539e8392c5fb834

## TLDR

After asking Codex to stop, a user whose steering message is returned can reconnect to the same still-running turn
without any warning that stopping is unresolved.

## Details

Review codex-5/l7 at 88d4fd3346988017f7e2ef337539e8392c5fb834

Under crates/gui/farhelm-gui/src/direct_agent/, view.rs:5320-26 and action_notes.rs:231-241 track both the prompt and
shown turn. Take the stop-first ordering in crates/farhelm-supervisor/src/direct_agent/codex/tests.rs:729-761. An
interrupt goes out independently before Codex refuses the steer. While that interrupt remains unanswered,
view.rs:3814-16 calls action_notes.rs:321-325, which drops the entire action on PromptRefused. On disconnect and
reattach action_notes.rs:130-136,387-416 has no target left, and view.rs:4164 resets the live clock. The steer refusal
did not answer the stop. CONTRACT/direct-agents.md:879-884 and GUI CONTRACT.md:304-315 require a separate note. Preserve
older as Action::Turn just as on retraction at action_notes.rs:309-318, then use the normal turn check.

Suggested bucket: other, missing reconnect feedback while the turn remains visible. Confidence: confirmed by static
source.

Possible coverage: Same as chat-5/l9. Consolidate once. Attribution clarified by git blame: 4309f9fe7 introduced
action_notes.rs:321-325, while 88d4fd334 introduced the independent Codex interrupt at codex/input.rs:925-936 that makes
this ordering reachable. Distinct from codex-5 l3 which has no interrupt and messages-9 l5 which loses a live timer
after two presses.

### Related report from chat-5/l9

If Codex rejects a follow-up message after the user presses Ctrl+C, reconnecting can leave no warning that the request
to stop the current turn may have failed.

Review chat-5/l9 at 4309f9fe728ab3f4ca55b5c1beb5fa89b86fc35b

Static trace. Under crates/gui/farhelm-gui/src/direct_agent/, view.rs:5167–5190,5319–5326 names the unconfirmed steer
and the current turn. action_notes.rs:231–244 tracks both.
crates/farhelm-supervisor/src/direct_agent/codex/input.rs:920–936,958–972 explicitly interrupts that turn regardless of
steer acceptance. Rejection at :611–624,653–657 returns the prompt separately via runtime.rs:2590–2605,5337–5347. If
this refusal arrives before a disconnect, action_notes.rs:321–325 discards the stop entirely. The turn can still be
open, and its interrupt remains unresolved. Unlike the queue retraction path at :305–320, nothing remains for snapshot
at :390–414. Compare tests/action_notes.rs:664–698 with a private refusal for an in-flight steer before the break and
the same open turn after it. Retain the older turn target on this path and retire it when the turn ends. R-A70GF
requires checking the stop independently. Additional source check confirms that the two outcomes are independent.
crates/farhelm-supervisor/src/direct_agent/codex/tests.rs:729–761 specifies this same Ctrl+C followed by refusal.
codex/input.rs:985–996 keeps the submission for that reply. view.rs:5253–5257 dispatches from the empty editor and
:4161–4164 clears the live stop timer at stream loss. The timer cannot substitute for the lost warning. No test was run.

Suggested bucket: other, a missed recovery warning under a specific event ordering. Confidence: confirmed from source,
no runtime observation.

Possible coverage: messages-9 l5 and lifecycle-4 l5 concern the live timer after multiple presses, not
interrupted-action tracking after one press.
