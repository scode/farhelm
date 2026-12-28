# A long diagnostic can hide the startup error even in a readable log

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A long error or backtrace leaves the user with only a log path when the supervisor exits.

## Details

### Source from `desktop/l2`

Change under review: 771032c4e5543a8c25fd7d76701c54bb6657113f

Location: `crates/farhelm-desktop/src/lib.rs:1541-1557`

Closing lead on the length case. Compare crates/farhelm-desktop/INTERNALS.md:273-275 R-WEQAE with
crates/farhelm-desktop/src/lib.rs:1488,1517,1541-1557,3865-3874. The test expects no quotation for an overlong line. The
final 16 KiB can exclude the Error header or discard it as partial, even though this attempt's readable bytes contain
it. crates/farhelm/src/main.rs:1990,2564 and crates/farhelm/CONTRACT.md:119-123 allow a trailing backtrace. Scan back in
bounded chunks to the attempt boundary and cap the excerpt. No execution or evidence of typical backtrace lengths.

Suggested bucket: other, diagnostic degradation on a long log.

Confidence: confirmed by source for that input.

Possible cover: none.

Proposed drop: none.
