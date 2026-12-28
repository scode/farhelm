# A complete short browser link on a long SSH line is silently ignored

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A host waiting for browser confirmation can time out with no notice if SSH prints the link alongside a long message.

## Details

### Source from `ssh/l2`

Change under review: 183f3b1673eaedf8edeaf231b60823998df37356

Location: `crates/farhelm-helm/src/ssh_sign_in.rs:691`

Confirmed the lead. crates/farhelm-helm/src/transport.rs:846-861,1100 discards bytes after 512 per line.
ssh_sign_in.rs:691 skips the whole truncated line even if the entire separated URL was present before the cutoff.
CONTRACT/hosts-connection.md:856-866 promises the whole login address and does not exempt long surrounding lines.
Compare ssh_sign_in/tests.rs:940 which protects against offering partial links. Scan complete bounded words
independently of diagnostic line truncation and document limits for oversized URLs.

Suggested bucket: other, uncommon output formatting. Confidence: confirmed by source for such a line, frequency unknown.

Possible cover: none

Proposed drop: none
