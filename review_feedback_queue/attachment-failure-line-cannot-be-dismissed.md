# One failed attachment leaves a message over the terminal that cannot be closed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user drops a folder by mistake, or one upload fails because the connection dropped. A red message appears over the
bottom right of the terminal, up to 80% of its width and on several rows when it is long. That is where agents draw
their input box and status line. The user reads it and goes on working, but it stays. Typing, clicking and reconnecting
do not remove it, and leaving the session and coming back brings it back. The only way to clear it is to paste or drop
another file or image.

## Details

`strip` (`crates/gui/farhelm-gui/src/terminal/attachments.rs:317-341`) is an absolute overlay with no listener. The
lines are cleared only by `attach` (`:846`) and `refuse` (`:923`); `live` (`:941`) removes only the not-connected
refusal, and `hand_over` (`:1073`) carries failures to the session's next terminal. The module docs state this lifetime.
In a chat the lines are a row of their own and cover nothing, but they cannot be closed there either, and sending a
prompt does not clear them.

`attachment-failure-strip-unbounded.md` records that many failures grow without a limit. Its triage outcome allows a
capped scrolling strip, a count or a dismiss button, and `plans/queue/files-arrive-whole.md` chose the first: "The strip
scrolls; it has no count and no dismiss button." Its reason is that a line can be the only record of where a file
landed. That is a reason not to hide a line by itself. It is no reason to keep one the user has read and wants gone, and
a single line never reaches the cap.

Fix: a small close button on the strip, as the tunnel notice in the same terminal has (R-14Z7Z). It fits the plan's PRs
4 and 5, which already give the strip scrolling, a keyboard stop and its own handling of clicks. To verify, let one
upload fail, then type, click and reconnect; the line stays.

Confidence: confirmed from source; how much text it hides depends on the agent's screen. Suggested bucket: `other`,
because it follows only a failure and attaching anything clears it. One reviewer suggested `high`.

Possible cover: R-EDBS2 (`CONTRACT/attachments.md`) says that a failure must be visible and must not disappear silently.
It does not say that the user may not close it, and the notice for a cut-off upload (R-DYVZK) can be dismissed.

This came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Nothing was run.

In a chat, sending a prompt clears the other notes above the editor
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:4167-4170`) and leaves these. Dropping failed lines with the next sent
prompt would do there. The plan's reason for having no dismiss button, that a line can be the only record of an uploaded
file's path, does not hold in a chat, where an uploaded file shows as an attachment. A comment in
`direct_agent/tests.rs`, about line 18147, states that "a failure stays there until the next admitted offer". Escape
does not affect the line.
