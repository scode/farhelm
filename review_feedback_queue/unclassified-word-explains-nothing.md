# "Unclassified" is shown for two different unknowns, and neither hover says what is unknown

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user updates Farhelm and sees an amber question mark on an old Claude session. The hover starts with "Command", then
"Unclassified (started with an older version of Farhelm)". It does not mention permissions, so the user cannot tell that
the mark means Farhelm does not know whether this agent asks before acting. It also calls the session a command beside
Claude's own icon.

The same word appears for something else. For a short time after Farhelm's service on a host restarts, a muted session's
bell reads "Unclassified", where it means only that the session's status is not known yet.

## Details

This came from the whole-product user-experience review. It rests on reading the source; nothing was run.

The text for a session saved before Farhelm recorded permission choices is built at
`crates/gui/farhelm-gui/src/session_list/row_marks.rs:270` and always starts with "Command", while the mark beside it is
the stored agent's. The other use replaces a missing status word: `crates/gui/farhelm-gui/src/session_list/mute.rs:153`
for the bell, and `crates/gui/farhelm-gui/src/session_list/row.rs:353` and :901 for the row's accessible words. A
session that is not muted and has no known status shows no word at all.

To verify, read those lines.

Fix: say what is unknown in each case. For the first, for example, "Farhelm doesn't know this session's permission mode,
because an older version started it", with the agent's name in place of "Command". For the second, "Status not known
yet".

Confidence: confirmed from source.

Suggested bucket: `other`. The first case needs a session from an old version, and the second is brief.

Possible cover: R-PE5YE requires the text for such a session to say that its command was never classified. It specifies
the fact and does not accept an unclear wording. R-A2A3P accepts a gap without a status and does not mention this word.
