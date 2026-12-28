# Tab-shell test accepts an exported empty agent marker as removed

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

The new test can pass even if the shell inherits an empty agent label.

## Details

### Source from `agent-setup/l3`

Change under review: 91f6b6a8f6e1dfcc3549e41c3e210785aed0771d

Location: `crates/farhelm/tests/version_lock_forwarder.rs:495-496`

crates/farhelm-supervisor/src/service/sweep/INTERNALS.md:145-152 R-17VA6 requires removal.
crates/farhelm/tests/version_lock_forwarder.rs:495-496 uses the shell's :-unset expansion, which prints unset for both
missing and empty, and 524-527 accepts that output. An implementation setting the variable to an empty string passes.
Check presence via the shell's + expansion with a constant marker. The reverse direction is properly checked by the
explicit removal in the command environment at crates/farhelm-supervisor/src/launch.rs:5005.

Suggested bucket: other, test coverage only. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
