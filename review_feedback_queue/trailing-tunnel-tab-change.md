# An old link press survives keyboard switches to a shell tab

Reviewed commit: dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f

## TLDR

A link press can survive switching to a shell tab and back, opening a tunnel after a drag intended to cancel.

## Details

Recorded in `highest`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `link/l3`, log line 70, reviewed `dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f`.

Location — `crates/gui/farhelm-gui/src/direct_agent/links.rs:703-717,743-774`

TLDR: A mouse release back in an ACP transcript can open a page or start a tunnel even though the drag or original
release took place on another tab.

Details: crates/gui/farhelm-gui/src/direct_agent/view.rs:2006-2025,2785-2801,2965-2968 registers the move follower and
releases only in the drawn transcript. terminal/set.rs:1354-1384,1391-1404,2722-2740 keeps the main entity but draws
just the chosen tab. main_view.rs:213-225,402-406 and session_pane.rs:648-662 allow keyboard switches under a held
button (CONTRACT/terminal-tabs.md R-KGT1P and R-T9ZRX). A press on a disclosed link followed by switching to a shell tab
with the keyboard can have moves past jitter and back, or its release and a second press at the same position, handled
entirely by the shell tab. On switching back, direct_agent/links.rs:262-284 retains a matching row/link/URL and 703-717
has missed the movement. After mouse modality resumes within jitter, a release at that position reuses the first press's
visibility at 743-774. Cmd at release with prior consent dispatches a tunnel without a second check.

R-Y6G4A (CONTRACT/terminal-links.md:61-62) and R-NFHM0 (direct_agent/INTERNALS.md:252-263) require drag cancellation.
Clear the press and dragging state when hiding the main surface, or own gesture lifetime in the always-mounted set.

Check the held-button tab-switch path and a release on a hidden transcript’s sibling.

Bucket highest for unrequested opening of a remote page under Mac localhost trust (R-NM54E), rare interaction, no
subsequent compromise claimed. Confirmed Farhelm source path, no runtime observation. direct_agent/tests.rs:3264-3312
covers a drag with the main surface continuously rendered. While mounted, sidebar and divider movement stops require a
drag of their own (session_list/pin_drag.rs:931-948 and components/divider.rs:297-302). Caveat: requires a mounted shell
tab and the same link at the same position on return, needs the ACP tab to be painted again before release.

possible_cover: related to preexisting transcript gesture state, proposed_drop: false. No exception found. Synthesis at
f677bd92fbe8e8a2e05117c293808c31e9ce5f61: The release is routed to the newly painted ACP listener. No hidden listener
fires during a shell frame. Cargo.toml:294 pins vendor/gpui-pre. Its src/window.rs:5914-5932,3799-3805,6429-6463
registers per paint, swaps frames, then hit-tests and dispatches only rendered listeners in capture and reverse bubble
order. src/elements/div.rs:211-225,284-298,2884-2889 requires a hovered row for mouse-up, not a mouse-down on that
incarnation.

At tip crates/gui/farhelm-gui/src/actions.rs:1317-1318, main_view.rs:213-225 and terminal/set.rs:1327-1384,2722-2740
switch the painted subtree while retaining the agent entity. Thus the minimal route is one held left button with
movement past jitter and back entirely during a painted shell frame, then the ACP frame restored at the same position
before a small in-jitter move and release. Its row listener (direct_agent/view.rs:2589-2609) precedes scroller cleanup
(3551-3567), with no fresh press required. Inert cancellation (827-838) does not run on ordinary choice. Merely
releasing while the shell is visible opens nothing. This establishes the drag route independently of any second press.
Source only. At the pin R-NFHM0 (direct_agent/INTERNALS.md:437-443) explicitly covers movement anywhere in the window.
main_view.rs:180-183 checks focus layers and composition, neither required for this gesture.
vendor/gpui-pre-macos/src/window.rs:2942-2963,2977-3002,3025-3028,3851-3877 remaps Control-left only, forwards Cmd-left
release, and synthetic moves repeat only the latest drag position. Once the pointer has returned during the shell frame
the earlier excursion is not replayed into ACP. Important trigger qualification:
vendor/gpui-pre/src/window.rs:789-797,6086-6098,6118-6122 suppresses hover in keyboard modality and MouseUp alone does
not restore it. An immediate release after a keyboard switch without an intervening move therefore need not fire the row
action. A single in-jitter mouse move on the same link in the restored frame switches modality back to mouse. At
direct_agent/view.rs:2210-2231 and direct_agent/links.rs:690-697 neither drag threshold is crossed by this final move.
This input is sufficient and the Mac's latest-position synthetic move can also supply it. No dependence on a background
listener, hidden click or missing release. The trigger specifically includes returning, repainting and resuming mouse
modality.
