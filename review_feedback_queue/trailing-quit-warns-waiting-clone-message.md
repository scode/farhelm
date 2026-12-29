# Quit warns of a waiting Clone message that has no direct way back after notice dismissal and source deletion

Reviewed commit: 8bf54d0e44da6fdbc9f56c8bf5325e2f91f6d35e

## TLDR

A user who cancels Quit to save an edited first message can be unable to find the launcher it refers to.

## Details

Review chat-4/l5 at 8bf54d0e44da6fdbc9f56c8bf5325e2f91f6d35e

Cross-check of messages-13. In crates/gui/farhelm-gui/src/launcher/launch.rs:1314-1342,1699-1719 a definite Clone
refusal after moving on leaves the form behind NotStarted, without an unidentified copy. Dismissal leaves it counted by
exit_loss at :346-385, but :1755-1780 updates only posted notices. Once the source is deleted,
session_pane/header.rs:877-885 no longer offers entry.rs:262-280 for its key. New at launcher/entry.rs:110,171 matches
New only. Clone itself needs no source (launcher/draft.rs:81-84). Another waiting failure of the same kind can
incidentally restore notice access. Offer an explicit way back from the warning or a list of waiting forms. The warning
is new here, the access limitation predates it. Static source only.

Suggested bucket: highest, uncertain because the message can represent substantial composed work, though it remains in
memory and another waiting failure could expose it. No silent erasure on Quit established. Confidence: confirmed loss of
direct access.

Possible coverage: messages-13 source-deletion record, R-G2CDR, R-WP6AH
