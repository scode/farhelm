# A refused Stop tells the user to reload the window, which the app cannot do

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user opens a terminal tab on a slow host, or from the command line, and presses Stop before the session list shows the
tab. Farhelm rightly refuses, because Stop would close a tab the user was not told about. It explains: "this session has
terminal tabs open; Stop was requested from a display with no tabs, so nothing was stopped. Check the session or reload
this window and try again".

The desktop app has no way to reload a window, so the user looks for a command that does not exist. "A display with no
tabs" sounds like a remark about their monitor. Pressing Stop again, once the tab is listed, is all that is needed.

## Details

Bucket: `other`. It is uncommon, nothing is lost, and a second attempt works.

The text is in `crates/farhelm-supervisor/src/service/handlers.rs:853`. The refusal for an agent that is running again
(`handlers.rs:924`) also speaks of "a display with an ended agent", without the advice to reload. Both reach the session
unchanged after "Stop: ". The wording appears to come from the earlier browser client; a search of
`crates/gui/farhelm-gui/src/actions.rs` and `crates/farhelm-desktop/src` found no reload command.

R-9BG71 (`CONTRACT/destructive-consent.md`) specifies that such a Stop is refused, not the words. R-0GZCQ
(`CONTRACT/global.md`) asks for an actionable error.

Fix: for example "A terminal tab was open that this window had not shown yet, so nothing was stopped. Press Stop again
to close it too." Reword the second refusal in the same way. These texts come from the host, so an older host keeps the
old words until it is updated.

Confidence: confirmed from source; how often the list lags long enough is not known. Found in the whole-product
user-experience review.
