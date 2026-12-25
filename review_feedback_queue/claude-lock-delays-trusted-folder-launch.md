# A leftover Claude settings lock delays a launch by 12 seconds and wrongly says the folder is not trusted

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user has turned on Farhelm's setting that answers Claude's folder trust question. A Claude process was killed while it
held its settings lock, so the lock folder stays behind. The user starts Claude in a folder that has been trusted for
months. The terminal is blank for 12 seconds and then says "Farhelm did not mark this folder trusted. Claude may ask.",
followed by "acquiring Claude config lock: File exists (os error 17)". Claude starts and does not ask. The user thinks
the trust was lost, and the message names no file to look at.

## Details

Confidence: confirmed from source for the wait, the order and the text. That Claude removes a stale lock itself at its
next locked write, so that this tends to last one launch, comes from the module's comments and was not checked.
Suggested bucket: `other`. The setting is off by default and the trigger is uncommon.

`edit_with_retry` (`crates/farhelm-supervisor/src/agent_kind/claude/trust.rs`) takes the lock at line 281, before it
reads Claude's settings and finds at line 298 that the folder is already trusted. A launch that needs no change
therefore waits the whole 12 seconds (`trust.rs:248`) when the lock is held. `ConfigLock::acquire` reports only
"acquiring Claude config lock" (`trust.rs:214`), without the path. `apply_claude_workspace_trust` prints the line
(`crates/farhelm-supervisor/src/launch.rs:3101-3105`), and nothing is printed while it waits. For the home folder there
is already a check without the lock (`home_already_trusted`, `trust.rs:144-153`).

Fix: read the settings without the lock first and return when the folder's key is already true. This also spares every
ordinary launch in a trusted folder the lock. Name the lock's path in the message and say that it can be removed when no
Claude is running.

Rules that might seem to cover it: R-N049R and R-EW2HJ say that Farhelm waits for the lock and never takes over a stale
one, and accept that an update can be lost. R-MMSDP says that a launch never fails because of this edit. None accepts a
wait or a wrong warning when nothing has to be edited. FILTER.md, "Rare, self-correcting glitches and imprecise
diagnostics", covers the misleading line but not the 12 second blank start.

From the whole-product user-experience review at the reviewed commit. Source analysis only; nothing was run.
