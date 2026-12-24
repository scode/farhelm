# Clicking the message at the top of a terminal or transcript also acts on what it hides

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

After a file download, a copy or a link click fails, a solid message covers the top rows of the terminal or the agent's
transcript until the user clicks there. Clicking the message puts it away, but the same click goes to what is
underneath. A printed web address there opens in the browser, and in a transcript a hidden heading folds or unfolds.

## Details

Bucket: `other`. It opens a printed web page or folds a row of the transcript. Clicking the message is the natural way
to put it away, but it needs an address or heading in the covered rows.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-terminal-files-1/l5`, `gui-terminal-attached-1/f3`,
`gui-direct-transcript-2/f4`. Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: `R-FQ0R9` makes pills, including the raised copy of a refusal, pass presses through; it
does not speak of the ordinary line. `trailing-direct-agent-top-link-overlay-collision.md` is about the same message
overflowing a short transcript, not about presses through it.

Location: `crates/gui/farhelm-gui/src/terminal/disclosure.rs:289`

message_line (terminal/disclosure.rs:278-316) draws an opaque box with no occlusion. The owner stretches it across the
pane (terminal/attached.rs, render: `overlay`, absolute with top, left and right set), up to 54 pixels tall, so it hides
whole rows. It carries the download and copy status line (FileLinks::status_line, files/download.rs:246) and a refused
link's explanation (RefusalLine). In GPUI only an occluding hitbox stops the ones behind it (vendor/gpui/src/window.rs,
HitboxBehavior), so the grid still counts as hovered there. hover_moved finds the hidden link and shows the pointing
hand; press (attached.rs:4120) clears the failure or explanation and also records the link; click_visibility (3441)
returns Ok for a printed address, which needs no disclosure; web_link_was_painted compares only grid geometry;
link_released (2874) opens the address.

The code already treats this as wrong for its neighbor: the tunnel notice, stacked in the same box, calls occlude() with
the comment 'Nothing under the notice (the terminal's text, a link in it) takes a press or a hover through it'
(tunnels.rs:1194), and the owner's render comment says a press on the notice's Dismiss must not be a press on 'a link
under it'.

R-2VP7A lets printed addresses open undisclosed 'because what is shown is what opens'; R-G9KB0 says an action is ignored
when 'its target is no longer in view'. R-9XT34 says a failure stays until the next click there, so clicking the message
is an expected way to clear it.

A directly integrated agent's transcript has the same defect. It draws the same line in an absolute box with no
occlusion (direct_agent/view.rs:9192-9206). Each row under it has its own mouse-down and mouse-up listeners
(view.rs:7030-7059), which nothing there blocks. The press first clears the message (links.rs:1157, files.pressed);
pressed (links.rs:1188) finds the link by row and position and accepts an ordinary address with no panel
(click_visibility, links.rs:1168-1178, and the Ok for Destination::Direct); released (links.rs:1306) opens it.

File links and program hyperlinks are safe: they need their own panel, seen whole.

Tests: a_success_fades_and_a_failure_stays_until_the_next_press_or_download presses a blank cell away from the line, so
nothing covers a press on the message.

Verify: print an address on the top row, fail a download, move onto the message and click; the address opens.

Fix: have the line take the pointer and clear itself on a press.

Conclusion from source, not executed.

Confidence: confirmed from source for both surfaces.

Possible cover: R-FQ0R9 makes pills, including the raised copy of a refusal, pass presses through to what they cover; it
does not speak of the ordinary line. The attachment message at the bottom right of a terminal passes the pointer in the
same way, by a stated choice; it is a separate finding.

Further detail for the terminal: the line gets an id, a role and text but no listener (`message_line_in`,
`disclosure.rs:290-302`; `message_frame`, 307-318), so GPUI makes no mouse area for it (`should_insert_hitbox`,
`vendor/gpui/src/elements/div.rs:2560`) and the grid below keeps hover, press and wheel. A program that has taken the
mouse gets the click too. A remote loopback address on a Mac also needs its own visible display, so it is not affected.
A finished download's message passes the click as well as a failed one.

Further detail for a direct agent's transcript: the box is the `links.message` stack (`direct_agent/links.rs:837`) laid
over the transcript. If there is no link under the message, the hidden row's heading gets its click
(`direct_agent/view.rs:6927`) and `toggle_drawer` runs. Its guards look at the selection, live links and the inert
state, not at a cover. Opening work this way also stops following the newest rows (`R-Q76YA`). The same file treats this
as wrong for the new-lines pill, which blocks the mouse because "going to the newest rows must not fold" a heading
behind it (comment near `view.rs:9364`).

The doc comment on `status_line` says "It takes no pointer and no room". That describes the code and gives no reason to
act on what is covered.

To verify in the transcript: put a work heading, or a reply line holding a printed address, at the top of the pane with
a failed copy's status over it, and click the message. The work opens, or the address does. When fixing it, let the line
take the pointer except for the wheel, and have a press on it clear the message itself, because the scroller's capture
listener (`capture_press`, `links.rs:1133`) then no longer hears the press.
