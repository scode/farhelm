# An answer that finishes within a minute of the last recorded activity is never marked unread

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user sends a prompt, switches to another session and keeps working. The agent finishes 45 seconds later. Its row turns
grey, the colour that means its last output has been read, although the user has seen none of the answer. Nothing
corrects this later. Someone who runs several agents looks for blue dots to find the ones that have finished, sees none
here, and leaves this one waiting. The sound for a finished turn is off by default, so nothing else tells them.

It also happens at the end of a long turn, when the user looked in shortly before the end. When the timing falls the
other way the dot does turn blue, so the mark works sometimes and not at others.

## Details

This came from the whole-product user-experience review. It rests on reading the source; nothing was run.

The supervisor moves a session's activity time only when what it observes is at least 60 seconds newer than the
published time (`crates/farhelm-supervisor/src/service/ticker.rs:256`, :272). Activity inside that minute is not kept at
all: `activity_to_hold` returns nothing (:1797). When the session goes from working to idle, the supervisor publishes
what it held (:1618), which in this case is nothing. Directly integrated agents pass through the same gate (:1222).
Later passes compare the same two times, so the activity never counts.

In the app, leaving a running session records it as seen again at that moment
(`crates/gui/farhelm-gui/src/session_list/selection.rs:323`, `leave_due`). `unseen`
(`crates/gui/farhelm-gui/src/session_list/status.rs:341`) needs activity newer than both the seen stamp and the time of
the mark. The published activity is older than both, so the session reads as read.

An example: the prompt is sent at 0 seconds and becomes the published activity. The user leaves at 5 seconds, which
marks the session as seen. The agent finishes at 45 seconds. The published activity stays at 0.

To verify, set the published time to T, observe work at T+40 and idle at T+45, and read the published time. The existing
test of `activity_to_hold` already expects nothing to be held inside the minute.

Fix: remember the newest observed activity inside the minute too, and publish it whatever the gate when the session goes
idle. That moment already causes a refresh, so the gate would still limit the steady updates it exists for.

Confidence: confirmed from source for the path, for both kinds of agent. How often it happens depends on timing.

Suggested bucket: `high`. Sending a short prompt and switching away is everyday use, and the unread mark is the default
sign that an agent finished. No work is lost.

Possible cover: R-DNNJY needs a decision at triage. It accepts that "work landing within that minute after a mark-read
does not yet register as unseen", as cosmetic and not worth a finer stamp. It reads as accepting a delay. Here the
answer is complete and the mark never comes, and the fix above needs no finer stamp. R-88N50 says that the unseen dot is
not delayed. R-RRR6Z and R-N51NF explain the one-minute gate by its cost, and R-G369D accepts it for the displayed age
of a question, which has a red dot anyway.
