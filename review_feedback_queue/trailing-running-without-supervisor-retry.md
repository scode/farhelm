# After Podman reports Running without a supervisor connection, a later stop gets no automatic start

Reviewed commit: a0074f6bfa0191327f5153bc9e35a56e26375e58

## TLDR

A container can start successfully, run while its supervisor is unavailable, and stop again. Farhelm skips the next
automatic start and can still show a failure from the earlier stop.

## Details

The reviewer traced this behavior to an earlier change, 56659839785691f76da3af5d8f51b511cff4ba8b. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

The reviewer traced this behavior to an earlier change, 56659839785691f76da3af5d8f51b511cff4ba8b. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `containers-1/l21` at `crates/farhelm-helm/src/manager.rs:5425-5431`.

Commit `56659839785691f76da3af5d8f51b511cff4ba8b` (pre-existing reset policy retained by
5713b1333b9fcc1eef9cc8df0b5700f47e6f565c and 332d3a8eca1c50c696935a118766449fdcacbafe).

Under crates/farhelm-helm/src/, environment/podman.rs:1786-1790 distinguishes running from exited. manager.rs:5425-5431
spends the attempt. A subsequent Running check records this fact at :5993-5996 before dialing. A failed dial or version
skew (:5184-5215) leaves the same episode in place. Only Connected and Suspended reset it at :5133,5375. After a later
external stop :5420-5429 therefore reuses the earlier result and skips starting. R-3B3G0 covers an external stop.
R-JXX48 excludes repeated observations of a failed start, but an intervening positive Running observation distinguishes
two stops. Track positive provider Running across the dial and retry ladder to rearm for the next stop. Contrast the
unanswered-read case at :18047-18133 with Running followed by a failed connection then Stopped.

Suggested bucket: other, manual Resume remains available.

Confidence: confirmed by source. No execution.

Possible cover: manager.rs:4236-4240 documents the narrower reset policy but neither rule states this exception.

Proposed drop: none
