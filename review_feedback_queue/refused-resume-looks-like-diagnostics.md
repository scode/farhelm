# A refused Resume on a session's card is a small grey line that is easy to miss

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A session's sandbox is suspended. The user presses the large Resume button on the card, and the provider refuses, for
example because a quota is used up. The heading still says "Session suspended" and the button can be pressed again. The
only new thing is a small grey line below, which looks like the technical details around it. Every other refused action
shows in red with the name of the action in front.

## Details

Bucket: `other`. The reason is on screen, near the button. That users overlook it is a judgment.

`crates/gui/farhelm-gui/src/session_pane/unavailable.rs:451` draws only the message, in the size of the card's detail
text and the ordinary ink. The shared line (`pane_line`, `crates/gui/farhelm-gui/src/session_list/outcome.rs:243`) uses
the danger ink and puts "Resume: " in front. The top bar leaves that line out while the card shows its own
(`crates/gui/farhelm-gui/src/session_pane/header.rs:704`), so the user never sees the styled version.

Fix: draw the card's refusal with the shared outcome line. `session_pane/environment_tests.rs` pins the bare words and
that the top bar stays silent, so change the test with it.

Confidence: confirmed from source; nothing was run. Found in the whole-product user-experience review.
