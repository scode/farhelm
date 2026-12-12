# The agent can supply apparent sent prompts outside history replay

Reviewed commit: 9b2ddc5f806ac2aa203bef3df570abd5d210a0cf

## TLDR

Unexpected agent text can look like a sent prompt and let an idle viewer send an interrupt.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

### The agent can supply apparent sent prompts outside history replay

Reviewer `ready/r8`, log line 46, reviewed `9b2ddc5f806ac2aa203bef3df570abd5d210a0cf`.

Location — `crates/farhelm-supervisor/src/direct_agent/acp.rs:1937-1942,2131-2142`

TLDR A stray user-text update from an agent can make the desktop show a prompt as sent and hide its ready cue even
though no turn began.

Details: crates/farhelm-proto/src/direct_agent/CONTRACT.md R-6A50T requires sent UserPrompt to be followed directly by
TurnStarted except load replay while starting. crates/farhelm-supervisor/src/direct_agent/acp.rs:2131-2142 admits
session/update on matching or absent session ID, and :1937-1942 converts every user_message_chunk to UserPrompt without
checking for pending load. There is no paired TurnStarted. crates/gui/farhelm-gui/src/direct_agent/view.rs:1049-1063
clears matching sending and sets turn_pending when ready, suppressing the new Agent ready cue (:2630-2644) until an
actual turn or reset. transcript.rs:381-388 can remove matching held text. A between-turn client would also strand its
queue (:1352-1357), but current Antigravity supports mid-turn input. Restrict historical echoes to load or give other
agent-provided text its own non-acknowledging representation.

Check an unexpected late user chunk in the Ready phase.

Bucket other, confirmed source handling of unexpected input. No claim about actual agent emissions or security
escalation.

possible_cover none. proposed_drop false. Pinned tip acp.rs:2027,2231 unchanged. Synthesis: same underlying producer as
send s7.

At tip acp.rs:2011-2035,2221-2232 maps an unsolicited matching user update in Ready to an apparent local prompt. GUI
direct_agent/view.rs:1088-1107,2761-2767 can suppress the startup cue or clear matching sending, and :1596-1607 allows a
later key to send CancelTurn with no known turn. GUI INTERNALS.md R-DBDAA:139-141 and acp.rs:2292-2295 make that
interrupt a no-op with no open turn. No established unintended cancellation, no claim of ordinary vendor emission.
Confirmed parser/consumer contract issue only, bucket other, proposed_drop false.

### Agent-reported text can make an idle viewer send a spurious interrupt

Reviewer `send/s7`, log line 55, reviewed `453f7e5eeff9b78ed802ad2599ef2cdb984493b8`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:1088-1108,1603-1604`

TLDR After an unsolicited copy of a user message, Escape or Ctrl+C in an idle session can register as an interrupt
indefinitely, even though no prompt went out.

Details crates/farhelm-supervisor/src/direct_agent/acp.rs:2018-2032,2221-2232 forwards user_message_chunk as UserPrompt
even when ready, without TurnStarted. In the desktop, view.rs:1088-1108 sets turn_pending then only clears for a turn
boundary, snapshot or exit. 1603-1604 newly treats that as sufficient to send CancelTurn. The key then counts as user
input (R-DBDAA GUI direct_agent/INTERNALS.md:139-141; crates/farhelm-helm/src/attention.rs:164-183 treats a cancel as
attention per CONTRACT/session-status-row.md:570-582 and CONTRACT/notifications-alerts.md:248-255).

R-6A50T farhelm-proto/src/direct_agent/CONTRACT.md:115-127 guarantees a real turn directly after a ready UserPrompt,
with replay restricted to starting. Constrain replay output to a load and keep unexpected updates distinct from prompt
delivery.

Check a ready-phase user message with no real send, then an empty-editor interrupt.

Bucket other, confirmed conditional on unsolicited update, not demonstrated vendor behavior. No security or process loss
shown.

possible_cover R-HCKBW supervisor direct_agent/CONTRACT.md:631-637 “With no turn open, a cancel is accepted and changes
nothing” limits consequence at the agent but does not prevent the spurious input. proposed_drop false. Synthesis
f677bd92fbe8e8a2e05117c293808c31e9ce5f61: same server cause as ready/r8. Distinct early-interrupt effect.
acp.rs:2221-2232 filters a foreign session ID but does not test for a load. In the ready phase GUI view.rs:1088-1108
treats the event as pending and also clears an in-flight send when its text matches.

R-A70GF GUI direct_agent/CONTRACT.md:96-114 accepts a lost prompt matching the previously delivered text after reattach.
That is not the live unsolicited event here. The strongest established result is a protocol violation on such input,
including the false eligibility to interrupt. No user work loss or vendor frequency inferred. Other retained,
possible_cover ready/r8 for common fix, proposed_drop false.
