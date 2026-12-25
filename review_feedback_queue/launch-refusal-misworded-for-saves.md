# A host setting refused during a session launch never says that it was not saved

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A session is launching, perhaps on another host. The user edits a tunnel and presses Save. The dialog says "Tunnels:
can't start while a session is launching. Try again once it finishes." They pressed Save, not Start, so it reads like a
fault of the tunnels. For the Tailscale switch the sentence has no subject at all. When the launch is over, the line for
the destination or the switch still says that a session is launching.

## Details

`LAUNCH_IN_FLIGHT` (`crates/gui/farhelm-gui/src/hosts.rs:193-194`) is worded for starting an operation such as Update.
Tunnels puts "Tunnels: " before it (`crates/gui/farhelm-gui/src/hosts/settings/tunnels.rs:278-279`), a destination
"Destination: " (`crates/gui/farhelm-gui/src/hosts/settings.rs:1994-2005`), and the Tailscale switch nothing
(`crates/gui/farhelm-gui/src/hosts/settings.rs:1858-1864`).

The line for a destination ends when its field closes, when Save is pressed again or when the section changes. The one
for the switch ends only with its next press (`crates/gui/farhelm-gui/src/hosts/settings.rs:1113-1119`). Neither ends
with the launch.

Fix: for a save, say "Not saved: a session is launching. Try again once it finishes." The dialog already words the other
refusal that way ("Not saved: another change was already saving. Try again."). Draw the line only while a launch is in
flight.

Bucket: `other`. It misleads for a moment, and pressing Save again after the launch works.

Confidence: confirmed from source and tests. The cited code is unchanged on main at `f3cacd97a`.

Possible cover: R-0762X and R-9XYC5 cover the refusal itself, not its words. The stale lines in the Hosts panel are
added to `host-command-refusal-hidden-from-rail.md`.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.
