# Hosts goes on blaming a session launch that is over

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user presses Retry on an unreachable host while a sandbox is being created and reads, in red at the top of Hosts,
that Retry can't start while a session is launching. The launch ends and the host reconnects by itself. The line still
says that a session is launching, and it has no control that removes it.

## Details

`panel_lines` (`crates/gui/farhelm-gui/src/hosts/setup.rs:978-1012`) keeps the line for as long as the operation store
is the same one, and never asks `launch_in_flight`. A refused Retry or Adopt ends only when that remedy starts on some
host, when the other remedy is refused, when Add host opens, or on a reset
(`crates/gui/farhelm-gui/src/hosts/setup.rs:942-947`, 964-970). Uninstall shares a slot with setup and Update.
`refuse_during_launch` in `hosts/uninstall.rs` records an ordinary refusal there, so its message can outlast the launch.

Check the case where a launch starts between drawing the menu and handling the press. Consider applying the same rules
as for setup, Update and removal (R-1AZV3), including what happens to a notice the user hasn't seen yet.

Bucket: `other`. The line is out of date, and nothing is lost by believing it.

Confidence: confirmed from source; nothing was run.

Possible cover: none found. This was one part of `host-command-refusal-hidden-from-rail.md`, whose triage outcome
decided the other parts and not this one; they are fixed. `launch-refusal-misworded-for-saves.md` has the same fault in
Host settings.

From the whole-product user-experience review at the reviewed commit. Source reading only.
