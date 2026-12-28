# Grid replay wait depends on a terminal contract omitted from standalone routing

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A future review of the typing delay can miss the rules for determining when the terminal is ready.

## Details

### Source from `reconnect/l4`

Change under review: 15a3d92d84d3cd98ceae238ab1eb22b2c245290d

Location: `crates/farhelm-supervisor/src/grid/CONTRACT.md:3-6`

The change adds a direct reliance on HostStatus.caught_up in
crates/farhelm-supervisor/src/service/grid_stream.rs:532-540, published with the modes in
crates/farhelm-supervisor/src/hosts/terminal.rs:4191-4207. The tests import hosts::terminal::test_host directly. The
grid manifest names hosts but omits hosts/terminal. hosts/CONTRACT.md:4 exports it for visibility, but scripts/spec-for
crates/farhelm-supervisor/src/service/grid_stream.rs routes only the parent, missing R-Z2KD2 and R-21907. Add
hosts/terminal to depends. This revises the lead after checking the actual routing.

Suggested bucket: other, review coverage only. Confidence: confirmed by source and routing.

Possible cover: none

Proposed drop: none
