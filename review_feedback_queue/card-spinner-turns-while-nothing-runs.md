# The unavailable card turns a spinner when Farhelm is waiting for the user

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user opens a session whose host needs a sign-in, was removed, is stopped or is managed by another Farhelm. Beside the
heading a spinner turns, as if Farhelm were working on it. Nothing happens until the user acts. The words below usually
say what to do, but the motion says to wait.

## Details

Bucket: `other`. The text on the card is usually right; only the motion misleads.

The drawing code in `crates/gui/farhelm-gui/src/session_pane/unavailable.rs` (lines 425-435) uses a still pause mark
when `notice.suspended` is set, and the spinner for everything else; its comment says "where any other cause turns the
spinner". That flag is set only for a session's own suspended environment. `crates/gui/farhelm-gui/src/session_pane.rs`
(about line 1036) keeps the spinner animated whenever the card has a notice.

The causes come from `cause` in `crates/gui/farhelm-gui/src/session_list/status.rs` (line 504). Those that wait for the
user include Host removed, Sign-in needed, Host needs update, Host is too new, Host identity mismatch, Host managed by
another Farhelm, Duplicate host and Host stopped. A connecting or unreachable host, one whose identity is being checked
again, and one that is resuming or being deleted are really being worked on, so their spinner is right.

R-08DR0 specifies the card and does not mention the spinner. A fix: decide in one exhaustive match over the host's state
whether Farhelm is working, turn the spinner only then, and show a still warning mark otherwise. While an automatic
update of the host is running, the spinner is fair. A card test can check the glyph for a removed host and for an
unreachable one. Confidence: confirmed from source.

This came from the whole-product user-experience review. It was read from source and not reproduced.

The helm waits for a press or an edit in these states (`crates/farhelm-helm/src/manager.rs:5186-5233` and 5274-5303),
and R-K0SBY and R-Y54PP say so. The amber key would suit a needed sign-in, and a warning mark the other states.
