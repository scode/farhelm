# An unrelated settings edit can publish unreadable TOML after a hand-edited executor name

Reviewed commit: 76b190f41559a798f6f27997409949687dcd7157

## TLDR

A typo in a quoted executor name can leave the shared file readable until the maintainer changes another setting. That
change can break settings reads for every agent.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tools-1/l18` at `xtask/src/records/settings.rs:328`.

.agents/agent-records.md:140–144 says a broken hand edit should be refused by set. Although documented slot names need
no quoting, settings.rs:103–104,264–273 accepts any TOML string key under executor. A quoted key containing an internal
space with a known setting passes the unknown-key check (289–302) and survives an unrelated landing change (316–319).
Lines 244–245,327–328 write it as a bare table component, which cannot contain that space. mod.rs:323–334 returns this
rendering to clone.rs:360–369 for publication before parsing it again. Refuse unsupported slot names before writing, or
serialize the keys with TOML quoting and verify round-trip equality before pushing. Extend settings.rs:464–466 beyond
CLI-generated slot names.

Suggested bucket: other, maintainer tooling failure requiring a hand-edited name.

Confidence: confirmed by source and format analysis only.

Possible cover: none

Proposed drop: none
