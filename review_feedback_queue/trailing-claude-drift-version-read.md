# Claude drift can mistake a failed version read for an absent prerequisite

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A category-wide drift run can skip checking Claude and suggest installing software already present.

## Details

Review report launch-4/l2 on 8527a2781a05e0e8258fa0dd3812f9b3b3b75ce6

Narrowed after rereading claude_direct.rs:157-175. The fixture deliberately treats failure to start as absence. But at
:229-255 output.ok()? also erases I/O errors after successful spawn, including failure reading a pipe. An npm read error
then reports that the SDK isn't installed. At :211-220 a missing package.json in an existing package directory likewise
returns None. Both defeat the stated choice to let Start judge unreadable installations.
scripts/run-harness-drift.py:343 and :399-446 allow could_not_run when selecting --category all or --category
claude_direct without --harness. Correction after checking category selection, the no-argument runner selects base only.
Separate spawn from collection, preserve read errors as failures or unreadable, and verify absence of the package
directory before calling the SDK missing. The parsed host test at :440 doesn't exercise the conversion.

Suggested bucket: other, test verdict only.

Confidence: confirmed conversion by source, no observation of frequency.

Possible cover: none

Proposed drop: none
