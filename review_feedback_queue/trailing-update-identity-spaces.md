# Update’s new identity comparison does not visibly spell spaces as required

Reviewed commit: ceb78c6a09e619c44b5359c1a5ca59537163625a

## TLDR

The refusal compares two host IDs but can leave their spacing differences hard to see.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `updates-1/l10` at `crates/farhelm-helm/src/provisioning/service.rs:576–582`.

Source only. service.rs:576–582 uses manager.rs:828–845 debug quoting for both IDs. Ordinary spaces remain spaces.
farhelm-proto/src/io.rs:518–519 bounds the opaque identity by length. The GUI receives the sentence as a whole,
hosts/refusal.rs:95,240 and hosts/progress.rs:791, so the comparison bypasses gui/farhelm-gui/src/host_text.rs:117–124.
R-ZTSHZ requires visible spacing. Use shared identity spelling for each ID before interpolation and check formatting
against the GUI identity convention.

Suggested bucket: other, presentation contract only. Normal UUIDs have no spaces and no adoption is performed by this
refusal.

Confidence: confirmed by source for accepted strings.

Possible cover: none.

Proposed drop: none.
