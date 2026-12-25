# The quick switcher says "Running" for a session whose host is unreachable or suspended

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A sandbox is suspended, or a remote host has not reconnected after the laptop woke. The user opens the quick switcher to
return to a session there. Its row looks like the others except for a grey, still dot, and hovering says "Running". The
sidebar would have said "Host suspended" or "Sign-in needed" first. The user learns the real state only after opening
the session.

## Details

This came from the whole-product user-experience review. It rests on reading the source; nothing was run.

`result_help` (`crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:1698-1732`) builds the hover from the agent,
the status word, the last activity and "Open this session". It never looks at whether the row is stale. Staleness is
passed only to the status mark (:1624-1628), which turns grey, and on the selected row the mark takes the selection's
ink. The sidebar row names the cause or draws a Suspended badge, and `status::stale_cause` and `cause_help`
(`crates/gui/farhelm-gui/src/session_list/status.rs:536-556`) already hold the words.

To verify, draw a switcher row for a stale session and read its help.

Fix: add the cause to the hover and say that the status is the last known one. A short cause or a Suspended mark on the
row itself would help people who do not hover.

Confidence: confirmed from source.

Suggested bucket: `other`. The opened session explains the state, and nothing is lost.

Possible cover: R-KBCWJ says the hover "gives the status details". That supports showing the cause and does not accept
leaving it out.
