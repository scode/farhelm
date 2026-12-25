# A terminal forgets where you were reading after a resize, a text size step, a reconnect or a session switch

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user scrolls far back in a session to read something. They enlarge the text, resize the window, have a short network
drop, or click another session and come back. Each time the terminal jumps to the newest output, and any selection is
gone. They must find the passage again by scrolling, and there is no search. With several agents running side by side,
switching sessions is an everyday action, so this happens often.

## Details

Confidence: confirmed from source, not run. Suggested bucket: `high`, a moderate annoyance in very common actions.
Nothing is lost for good, so `other` is defensible for the resize half alone.

Four routes lead here, and one remembered reading place would serve them all:

- Resize and text size. `Viewport::synchronize` (`crates/gui/farhelm-grid-model/src/viewport.rs:48-57`) clears the
  anchor whenever the size changes, the history is reset or the alternate screen changes. `TerminalView::sync`
  (`crates/gui/farhelm-gui/src/terminal.rs:606-619`) drops the selection on the same reset. A text size step resizes
  every open terminal, hidden tabs included (R-1G35Z).
- A history reset without a resize. The supervisor also sends the history again when a program redefines a palette
  color, or when lines the viewer was still owed fell off the far end (R-1Q9ZE).
- Reconnect. Each attachment gets a new `TerminalView` (`crates/gui/farhelm-gui/src/terminal/attached.rs:1264`), and
  `replay_complete` (`crates/gui/farhelm-gui/src/terminal/attached.rs:1189-1206`) shows it. A new view follows the
  bottom, and nothing is carried over from the replaced view, which still exists at that moment.
- Session switch. `SessionPane::sync` (`crates/gui/farhelm-gui/src/session_pane.rs:544-571`) drops the old session's
  terminals, except those of a directly integrated agent with submitted work. Shell tabs within one session keep their
  place, because they all stay attached.

The affected terminals are shells and agents that print into the ordinary screen. A running full-screen program hides
the history, so there is no place to lose there.

A rewrap does change what the line numbers mean, so the code cannot simply keep the number. A fix can remember the place
in another form, such as the distance from the end in unwrapped lines or the text of the top line, and look it up once
the history has arrived. Across a session switch the place can be kept per session and tab.

To verify: scroll up, step the text size, and see the view at the bottom. `crates/gui/farhelm-grid-model/tests/model.rs`
pins the reset on a relayout in `viewport_resets_on_relayout...`.

Possible cover: R-1Q9ZE, R-1G35Z and R-SXBM3 describe the resend, the resize and the attach and do not mention the
reading place. R-X2Z4P says a recovered terminal lands "where the session is now" without accepting the cost. R-RSRBF
says reconnecting makes the session look "as if the client had stayed attached", which points the other way.

This came from the whole-product user-experience review, by source reading only.
