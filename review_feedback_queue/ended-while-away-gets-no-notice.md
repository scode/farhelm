# An agent that crashes or exits while the user is away gets no unread mark and no sound

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user has several agents running and steps away. One finishes its turn, and its row turns blue. Another crashes, and
its row turns to a plain grey "Exited (code 1)", the same grey as a clean exit and as sessions that ended last week. No
sound plays, even with the turn-finished sound on. Back at the desk, the user looks for blue and red marks and opens
only the first one.

If the list was filtered to Running or Idle, the crashed session has left the list without a word. In a collapsed group,
the header's mark no longer counts it.

## Details

This came from the whole-product user-experience review. It rests on reading the source; nothing was run.

Several parts act together. `live` returns nothing for every ended status
(`crates/gui/farhelm-gui/src/session_list/status.rs:326-329`), so unread output is never drawn for an ended row,
although opening an ended session is recorded as seen. An exit has one quiet colour whatever its code; failures to start
are red and interrupted sessions amber, so those stand out more. The sound rules treat every ended status as "other" and
ring only on a change to waiting or from running to idle (`crates/gui/farhelm-gui/src/sounds/rules.rs:53-61`). The
status filter lists ended sessions only under All (`crates/gui/farhelm-gui/src/session_list/filters.rs:130`), and a
collapsed group's mark skips members without a live status (`crates/gui/farhelm-gui/src/session_list/groups.rs:78-81`).

To verify, change a running row to Exited with code 1 in the list's tests and look at its mark, the sound decision and
the filtered list.

Fix: give a session that ended by itself an unread look until it is opened, and count that ending as a finished turn for
the sound. Leave out endings the user caused with Stop. A stronger colour for a non-zero exit that nobody asked for
would help too.

Confidence: confirmed from source.

Suggested bucket: `other`. The row does change, and its words are correct.

Possible cover: R-0BYNZ (ended sessions only under All), R-EFWC2 (ended icons do not mark read), R-5SAXR (turn finished
means running to idle) and R-HNZ2V (the dot's colours) specify the parts. None says why an ending should pass without
notice.
