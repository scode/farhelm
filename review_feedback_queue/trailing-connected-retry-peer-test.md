# The connected Retry test counts any peer exit as proof that the original connection closed

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The revised test can miss an old connection staying open if a replacement attempt closes before another succeeds.

## Details

Review report reconnect-2/l4 on 6fd7325914a6df73099b6c6c0ca5018224c8f9f8

Pass 2 corrects attribution. The host-only closure count was already present in
6fd73259^:crates/farhelm-helm/src/manager.rs:17225–17238. The reviewed commit retains it inside the new bounded wait and
explicitly adds the old-peer closure promise to the test description. It did not introduce a runtime regression.
crates/farhelm-helm/src/manager.rs:17412–17415 specifically promises closure of the old peer, in addition to proving a
new hello under manager/CONTRACT.md:366–379 R-AGKEP and client/CONTRACT.md:710–717 R-RMEXQ. Lines 17434–17463 establish
one initial dial, then require at least one host closure, at least two dials and the new build. At
12054–12059,12118–12123,12198–12206,12258–12266 every exit counts by host alone. Every subsequent hello uses the same
changed build (12295–12304). Trace a regression that leaves the original alive, drops a first replacement and connects
the next. The one-second retry fits the 30-second bound and all three checks pass. The default script at 11928–11954
does not cause this itself. This is a test oracle gap only. Tag the initial peer by dial number and wait for its
closure, printing that evidence on timeout.

Suggested bucket: other, test coverage only. Confidence: confirmed from source, no observed runtime failure.

Possible cover: none. The new build does distinguish a refresh, but does not identify the closed peer.

Proposed drop: none.
