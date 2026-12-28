# The GUI consumes the new marks license file without declaring its owner

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A future change to the license file can miss the app code that embeds it in review routing.

## Details

### Source from `desktop/l5`

Change under review: 092216242b21e947fd35cab53a17ae71e6af0a5e

Location: `crates/gui/farhelm-gui/CONTRACT.md:3`

Closing the license leg on direct ownership evidence. crates/gui/farhelm-gui/CONTRACT.md:31 owns src/lib.rs, which
embeds marks/LICENSES.txt at crates/gui/farhelm-gui/src/lib.rs:153. The file belongs to
crates/gui/farhelm-gui/src/harness/CONTRACT.md:22-25. Add the harness module to depends at line 3 to reflect this direct
dependency. See .agents/spec-compliance-review.md, Manifest honesty.

Suggested bucket: other, routing only. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
