# The new loss-retention test’s three list waits time out without reporting whether the host or gated connection survived

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

If the reconnect test stalls, the failure gives no way to distinguish a missing list from a fixture that lost the
expected connection.

## Details

Review report reconnect-1/f1 on 6836ea366a16417671beed978cb6014b5d267ece

crates/farhelm-helm/src/manager.rs:13660–13726 waits for three list requests using wait_for_requests at :15821–15827.
Its timeout only says “no refresh” and the supplied phase. Compare the adjacent bounded status waits which include
manager.state. The assertions after these waits never execute on timeout. Include host status, incarnation, dial and
request counts and gate state on timeout while the fixture is alive, per the supplied test checklist.

Suggested bucket: other, test failure diagnosis only. Confidence: confirmed by source.

Possible cover: none.

Proposed drop: none.
