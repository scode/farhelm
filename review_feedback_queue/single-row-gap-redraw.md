# The gap redraw rule requires an invalid zero-row resize for a one-row terminal

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A one-row terminal can recover correctly but the specification would require shrinking it below the smallest supported
size.

## Details

### Source from `reconnect/l20`

Change under review: 12d9a4220caf38e310eda0c22c7e312e396c53f2 rewrites R-KWAS6 retaining the pre-existing direction
mismatch.

Location: `crates/farhelm-supervisor/src/hosts/terminal/INTERNALS.md:257-260`

R-KWAS6 and CONTRACT/terminal-core.md:126-127 R-RVW58 say one row smaller and back. Check the one-row case in
crates/gui/farhelm-gui/src/terminal/attached.rs:2174-2191.
crates/farhelm-supervisor/src/service/handlers.rs:1804-1813,2164,2367 passes one row through to
hosts/terminal.rs:2453-2464,3303-3307. crates/terminal-host/src/protocol.rs:144-146 accepts one and rejects zero, as
required by crates/terminal-host/SPEC.md:332. hosts/terminal.rs:4024-4043 therefore grows to two and returns to one.
Clarify both rules to allow the upward nudge at minimum height and preserve the implementation.

Suggested bucket: other, contract accuracy only. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
