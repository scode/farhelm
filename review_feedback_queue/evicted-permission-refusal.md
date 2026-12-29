# Evicting a reconnected chat loses a late permission refusal while keeping its uncertainty note

Reviewed commit: 9aa187205d56180c4874c5069033aee1b120e79d

## TLDR

A user who visits several chats before a delayed refusal arrives can return to a warning that a permission choice or
restoring clear might have succeeded even though Farhelm received a definite refusal.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review codex/l12 at `crates/gui/farhelm-gui/src/direct_agent/view.rs:7306`.

Corrected attribution after comparing parent and end blame. The weak callback at view.rs:7236 predates this change
(dfd616578b). The parent at 9aa187205d56^:crates/gui/farhelm-gui/src/direct_agent/view.rs:7037-7039 ignored all
noncurrent replies. The assigned commit adds late settlement at view.rs:7295-7313 and action_notes.rs:192-203 and
switches to send_judged at :7228. This is incomplete coverage of newly promised behavior, not a regression of the old
callback. Under crates/gui/farhelm-gui/src/, direct_agent/view.rs:4698-4703,4370-4376 and action_notes.rs:433-460 keep
unresolved actions across a same-run stream reconnect. With no prompts or answers outstanding, view.rs:3518-3545 does
not protect the view. session_pane.rs:401,428-435,936-942 evicts it after five other direct sessions.
operations.rs:927-931 still delivers the result in the same UI session but view.rs:7226-7240 uses only the original weak
view. If gone, the late refusal never reaches :7306-7314. The stored action survives via :1572-1579,3123-3128 and
action_notes.rs:134-138. This contradicts CONTRACT/direct-agents.md:1268-1274 and direct_agent/INTERNALS.md:1342-1345.
Settle a definitive refusal by request ID in shared action state and retain its words for the next view. Extend
tests/slash_menu.rs:1399-1410 with eviction before the refusal and same-run remount, checking both command types.

Reviewer priority — other, misleading warning requiring a delayed response and several switches. Confidence: confirmed
by source only.

Possible overlap — R-A70GF direct_agent/CONTRACT.md:327-331 keeps notes across session switches. approval-ui/l15
concerns acknowledged drafts on live exit.
