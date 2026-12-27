# Reattaching after a repeated start can move an open group to a different stretch even with no cut

Reviewed commit: e4817989eb61ff9dedea5db0e3bce3c710ae63b5

## TLDR

A reader can return to find the work they opened closed and later work they never opened expanded instead.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `work-1/l13` at `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:666`.

Commit `e4817989eb61ff9dedea5db0e3bce3c710ae63b5` (activated by b359d2984b8e09a5a88ee5123555a6b15c63d660).

Source only. A single running call is opened as a group. While disconnected a reply arrives and then another start of
that running call. crates/farhelm-supervisor/src/direct_agent/acp.rs:4806–4848 emits the same ID per R-5B6V2. Both
occurrences survive in the full snapshot (crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1258–1280). At
638–679,878–883,928–941 the single stored open and inspected entries go to the newest occurrence, leaving the original
group closed across the intervening reply. Compare live append at 1086–1092, which leaves the original open. R-P2FZ3
requires retaining that choice. R-W4Y0S at INTERNALS.md:264–276 prescribes newest-first matching but also requires
surviving members to keep their choices. Resolve both together by aligning known common beginnings from the front and
limiting suffix matching to cuts with ambiguous identity. Check a full growing snapshot alongside the existing
suffix-only case at transcript/work.rs:1334–1345.

Suggested bucket: other, recoverable fold and reading state.

Confidence: confirmed by source, no execution.

Possible cover: R-W4Y0S says “Across a snapshot, match repeated IDs from the newest end.” It does not accept losing an
unambiguously retained occurrence on a full replay or explain that tradeoff. R-5B6V2’s legacy and loss exceptions are
not involved.

Proposed drop: none.
