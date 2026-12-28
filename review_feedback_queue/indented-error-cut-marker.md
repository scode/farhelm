# An indented long error can show only a cut marker and push the actual reason out

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

When a long startup diagnostic is padded, the error can replace a useful earlier line with whitespace and a cut marker.

## Details

### Source from `reconnect/f1`

Change under review: 5fa3938cbe970d2769503828e8c0e72492269dc0

Location: `crates/farhelm-supervisor/src/direct_agent/runtime.rs:1223-1233`

crates/farhelm-supervisor/src/direct_agent/runtime.rs:520-529 keeps 512 bytes. At 1223-1233 the blank check examines
that whole head before shortening to 400 bytes including the marker. If the first nonspace is between the displayed
cutoff and byte 512, only whitespace and the marker survive. That counts as nonblank at 1241-1263 and enters the
excerpt. If padding fills the head the nonblank line disappears entirely. Compare the all-spaces case in
runtime/tests.rs:1138-1149 and R-8SQ2T. Check the retained prefix for useful text before appending the marker,
preferably retain from the first nonspace while collecting a long line.

Suggested bucket: other, narrow diagnostic failure. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
