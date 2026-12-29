# Conflicting turn test never holds a steer or checks whether one was sent

Reviewed commit: 88d4fd3346988017f7e2ef337539e8392c5fb834

## TLDR

A regression sending a waiting message to the wrong turn could pass the test intended to prevent it.

## Details

Review codex-5/f3 at 88d4fd3346988017f7e2ef337539e8392c5fb834

crates/farhelm-supervisor/src/direct_agent/codex/tests.rs:1028-1052 creates a start and conflicting notifications, then
checks lost session and absent echoes. No steer is queued and a dispatched steer has no echo until accepted
(codex/input.rs:623-630). Add a waiting steer before the conflicting answer, assert it waits and inspect outbound
methods for both branches, allowing any required interrupt.

Suggested bucket: other, test coverage only. Confidence: confirmed by source.

Possible coverage: none
