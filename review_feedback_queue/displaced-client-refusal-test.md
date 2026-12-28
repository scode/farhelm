# The cross-connection typing test cannot establish the local refusal its new description claims

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A test described as showing that the displaced window stops sending can pass even when it still sends. The supervisor
independently drops the text.

## Details

### Source from `terminal-tests/l8`

Change under review: e0b3fbab882d4d8b73ccef5e7c02d53263a69128

Location: `crates/farhelm/tests/e2e/session_lifecycle.rs:2090-2096,2112-2141`

The changed explanation at session_lifecycle.rs:2090-2096 assigns the refusal to the client. Unlike the lease case at
408-412, this test never observes the loser's detach before typing. Winner readiness on a different connection does not
order that notice. The later list request at 2126-2132 cannot establish what the client decided earlier.
crates/farhelm/tests/e2e/harness.rs:371-376 discards the send result and
crates/farhelm-supervisor/src/service/connection.rs:508-518 independently rejects the stale input. Trace either a
delayed notice or a removed client check through those branches and the winner still sees only its marker. For actual
client coverage wait for TakenOver on rx1, send a valid encoded grid text via
crates/farhelm-helm/src/client.rs:4397-4422 and assert Err. Otherwise describe only the observed end-to-end effect. The
ambiguity predates the commit. Its attribution to the client is new. The new raw supervisor tests are independent.

Suggested bucket: other, inaccurate test coverage claim only. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
