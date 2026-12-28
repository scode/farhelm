# Setup can validate the pre-attach connection while its requested reconnect goes to a different peer

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Setup can report success on the original machine without checking the sessions connection that replaces it.

## Details

### Source from `ssh/l6`

Change under review: 5d00c45d6e339ba501c4e76c2f8e60f2dbce6476

Location: `crates/farhelm-helm/src/provisioning/service.rs:4635-4690`

Confirmed an ordering in crates/farhelm-helm/src/. Registration triggers a dial (provisioning/service.rs:1752-1773).
Attach reads the previous incarnation at :4635-4636. An in-flight dial to the checked peer can publish between that read
and the nudge at :4657-4673. manager.rs:6871-6883,7690-7702 increments incarnation on publication, not dial start. The
nudge just queues a request (:3988-3990), so Attach can immediately accept that client at :4683-4690 before serve
consumes the nudge (:6921). Only refusals use the attempt ticket. The requested redial can then reach a different peer
with no R-HG9BC failure (CONTRACT/hosts-connection.md:559-561). provisioning.rs:9920-9933 explicitly avoids this
ordering. Require a qualifying attempt number on successful connections too, including preserved sign-in attempts.
Pre-existing attach race undermines the new peer check.

Suggested bucket: other, narrow race during concurrent redial and peer movement. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
