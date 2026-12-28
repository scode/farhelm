# Update all summary omits holding the waiting hosts’ keys before sending their plans

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Following the shorter rule could let a second Update start on a fifth host while it waits for the first four checks.

## Details

### Source from `host-check/f3`

Change under review: f6b4f79409a7e1eea4388d34ad9bdb51fee6a38b

Location: `crates/gui/farhelm-gui/src/hosts/INTERNALS.md:11`

crates/gui/farhelm-gui/src/hosts/INTERNALS.md:11-13 R-WG0C4 requires work under each key and limits outstanding plans,
but acquiring each key just before sending would satisfy both. Lines 76-79 require holding the waiting keys too. With
five available hosts that difference leaves host five free for another action until one answer arrives. The current code
at hosts/update.rs:225-244 reserves ahead. State that waiting hosts are reserved from the press and that sign-in replays
do not count in the summary. Check the fifth host's busy state against both readings.

Suggested bucket: other, rule defect only

Confidence: confirmed by source and text

Possible cover: R-XTSRJ governs exclusion but does not by itself identify when a queued host enters the batch.

Proposed drop: none
