# Pressing Cmd can admit a tunnel click before its hover is shown

Reviewed commit: dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f

## TLDR

With consent already granted, Cmd-click can open a remote page before its destination appears on screen.

## Details

Recorded in `highest`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `link/l26`, log line 82, reviewed `dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f`.

Location — `crates/gui/farhelm-gui/src/direct_agent/links.rs:645-655,757-771`

Reviewed commit: dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f, checked at f677bd92fbe8e8a2e05117c293808c31e9ce5f61

TLDR: With tunnel consent already given, pressing Cmd as the destination hover is about to appear and clicking before
the next screen update can open the remote page without ever showing where the click goes.

Details: direct_agent/links.rs:390-402,433-454,483-494 opens a deferred popover. Once it has been installed but before
its first presentation the window is dirty. A Mac modifier change is keyboard input
(vendor/gpui-pre/src/interactive.rs:878-882, vendor/gpui-pre-macos/src/window.rs:3004-3028).
vendor/gpui-pre/src/window.rs:6220-6224,6509-6519 draws a dirty window for that input without presenting. At
3804-3805,3855 this installs rendered hitboxes with presentation still needed. Presentation normally follows separately
at 2066-2098,3893-3906. A mouse down in that interval uses this rendered frame (6429-6463).
terminal/disclosure.rs:176-191 records the panel at paint and 125-134 checks only hitbox and bounds.
direct_agent/links.rs:615-655,659-684,757-771 counts that as prior visibility at press and opens on release with Cmd.
The press can close the panel before it is presented (layers.rs:2571-2598 at tip).

R-99F5K (direct_agent/CONTRACT.md:205-217 at tip) requires “only once that display was visible to read”.

R-YT23K (CONTRACT/helm-connection.md:87-88) preserves named guards and R-TS3VJ (prompt/CONTRACT.md:162-166)
distinguishes drawn from shown. Gate acceptance on a presented disclosure generation, using prompt.rs:1194-1208 as the
pattern.

Check a first hover drawn early for a modifier before the next frame callback.

Bucket highest because the explicit destination safeguard for a remote page opened with localhost trust (R-NM54E) can be
skipped, no successful page load or harm asserted. Confirmed source path conditional on close input timing, no
execution. Caveat: distinct from l1, here the remote listing is known and the browser is directed to the tunnel as
requested.

possible_cover: R-5NHH8 (CONTRACT/helm-connection.md:83-88,321-325) permits early input as delivered, but does not
explain waiving a named safeguard. proposed_drop: false. Dirty-frame premise at tip: the initial hover draw schedules
the layer after the current effect cycle (vendor/gpui-pre/src/window.rs:2873-2880), with the stack mutation notifying
the root (layers.rs:500,1379-1396). vendor/gpui-pre/src/app.rs:2233-2256 draws dirty windows synchronously there only in
test mode. Production schedules a frame. vendor/gpui-pre-macos/src/window.rs:192-195,2173-2187,3433-3479 routes
flagsChanged separately from display-link updates and wakes rather than presenting synchronously. The early mouse-down
sees the newly painted hover via vendor/gpui-pre/src/elements/div.rs:147-156 before the popover's outside-press closure
at 264-276. Only the press needs to beat presentation. No need for the release to do so.
