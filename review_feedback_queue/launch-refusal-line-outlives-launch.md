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
(`crates/gui/farhelm-gui/src/hosts/setup.rs:942-947`, 964-970). Set up, Re-run, Update and Uninstall share a second
slot, and Remove has its own.

Fix: draw these lines only while a launch is in flight. Since the plan `host-setup-questions-hold`, a host's menu greys
these commands during a launch, which removes most of the ways to get the line, but a launch that starts while a
confirmation is open still leaves one. That plan also posts a window notice for the line while Hosts is closed
(R-1AZV3), and the notice goes with the line, so it would have to go when the launch ends too.

Bucket: `other`. The line is out of date, and nothing is lost by believing it.

Confidence: confirmed from source; nothing was run.

Possible cover: none found. This was one part of `host-command-refusal-hidden-from-rail.md`, whose triage outcome
decided the other parts and not this one; they are fixed. `launch-refusal-misworded-for-saves.md` has the same fault in
Host settings.

From the whole-product user-experience review at the reviewed commit. Source reading only.
