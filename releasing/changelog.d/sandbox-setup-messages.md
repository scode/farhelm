---
kind: fixed
---

Setting up a Tensorlake sandbox now says what really happened. Farhelm keeps trying for a full minute when a new sandbox
doesn't answer at first, instead of giving up after one attempt that hangs. After setup fails, the host no longer says
that Farhelm is still setting it up. An image is reported as already containing Farhelm only when it does, not when the
connection dropped during that check. And when you run setup again on a sandbox Farhelm already created, the question no
longer lists a snapshot build and a new sandbox.

None of these started or billed anything the question had not allowed. The last one was wording only.
