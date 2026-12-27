# The amended task ownership rules disagree on who holds export and inspection tasks

Reviewed commit: 25e8eba9fd0a6a1fdd150b2435289d46571e229f

## TLDR

The rules give conflicting instructions for how long a running export or inspection should remain attached to Settings.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `config-1/f2` at `crates/gui/farhelm-gui/src/store/CONTRACT.md:121`.

crates/gui/farhelm-gui/src/store/CONTRACT.md:121-122,338-341 (R-6HJWY) prohibits task handles in views and requires
operation-store ownership, except panel waits. crates/gui/farhelm-gui/src/settings/INTERNALS.md:26-29,74-85 (R-YBFYG)
requires the page to hold export and inspection tasks themselves, exactly as settings/transfer.rs:197-200,432,569 does.
Moving them into the store to comply would change the lifetime on loss of the page. Clarify the exception for these two
waits in both summary and detail, preserving separate ownership of confirmed import and panel waits.

Suggested bucket: other, concrete specification conflict without a newly established runtime regression.

Confidence: confirmed by source.

Possible cover: R-YBFYG explicitly names an exception for panel waits only.

Proposed drop: none
