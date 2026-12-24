# In a window below the minimum size, Enter follows a command menu state not yet on screen

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When the pane is too short, Farhelm hides the command menu and Enter sends what was typed. If the menu has just come
back or just gone and the screen has not caught up, Enter acts on the new state: it can run /clear from "/cl" with no
menu showing, or send "/cl" as a prompt with the menu still showing. This needs a window shorter than the smallest size
the app asks for.

## Details

Bucket: `other`. Running /clear without a menu on screen would discard queued prompts, which is highest. It needs a
window below 720 by 560, which no one has shown to happen. A window manager seen to go below that moves it to highest.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-direct-tests-5/l5`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Possible cover: R-5NHH8 and R-XRNS6 (early input), and the filter for harm without an
established route, since nobody has shown a window manager that goes below the app's minimum size. The source shows no
lower bound on the size taken from a Wayland compositor, so the filter was not applied.

Location: `crates/gui/farhelm-gui/src/direct_agent/view.rs:4879`. Bare names such as `view.rs`, `slash.rs`,
`transcript.rs`, `links.rs`, `grid.rs`, `tests.rs`, `tests/work.rs` and `transcript/work.rs` are in
`crates/gui/farhelm-gui/src/direct_agent/`. Bare `acp.rs` and `runtime.rs` are in
`crates/farhelm-supervisor/src/direct_agent/`. Line numbers are at the reviewed commit. Everything here comes from
reading source and spec; nothing was run.

The menu is hidden when the room above the prompt area is under 44 px. That room is measured from the top of the
window's content area, not of the pane, less a 4 px gap (layers.rs:646-652, 2831-2833). So everything above the pane
counts, and the session's top row alone is at least 30 px (header.rs:156). Hiding therefore needs under 18 px of the
pane above the prompt area. Notice banners and the session bands sit above the pane and only add room. Below it is only
the details bar, 30 px and never wrapping (details.rs:116-119). At 560 px of content the pane is then about 500 px when
nothing else is shown. (a) With a request up: the pane reserves 44 px above the prompt area while its height less the
voice allowance is at least 354 px (view.rs:8380, 9551-9555, 9708). The voice allowance with a request up is at most 78
px (voice/overlay.rs:72-90), leaving about 422. The reserve holds at every text size, so the menu cannot hide. (b) With
no request there is no reserve. A one-line draft uses, at the largest text size (28 pt, line height taken as about 37
px): activity line, one editor row and status line, about 154 px with their padding; chips at most 85
(view.rs:8478-8494); warnings and notes, budgeted at eight 17 px lines, 136. That is about 375 of 500, so the menu
cannot hide without voice. (c) The same with voice at its tallest budget, 110 px: about 485, leaving about 15, some 3 px
under what the menu needs. That needs the largest text, three chip rows, all eight warning lines and the tallest
recording row at once over a `/` draft. I did not establish that these can coincide; an edit or a command run clears
some of the notes. So no practical route exists at or above the minimum window, with zoom or voice. Below it the route
is ordinary: with a request whose details fill the bar, the reserve goes once the pane is under 354 px, a content height
under about 414 (about 492 with a voice notice up), and the menu hides and returns as the request comes and goes.

Mechanism: slash_shown_open (view.rs:4879) uses the anchor of the last frame drawn, which may not be on screen;
Slash::in_view (slash.rs:1588) does not notice an intervening hidden frame, though a click is refused there
(slash.rs:1711; tests.rs:25364). No test covers Enter on a default in either direction. Fix: Enter and Tab on a default
also require the shown frame to agree with the drawn one on whether the menu was drawn.

Confidence: likely. Key handling and geometry are from source, not executed; the unverified premise is now only whether
a user's window manager goes below the minimum. Checked: the app relies on the platform for it. macOS gets a content
minimum (vendor/gpui_platform_macos/src/window.rs:1268). On Linux it is a request to the window manager
(gpui_platform_linux wayland/window.rs:290, x11/window.rs:793), and on Wayland the size the compositor sends back is
applied with no lower bound in the code read (wayland/window.rs:1134-1145, 1243-1252). So a compositor that ignores the
request reaches this. R-A373P says the window cannot be made smaller than 720 by 560.

Possible cover: R-5NHH8 and R-XRNS6 (sub-second early input). R-51AQN names the hidden case for clicks only.
