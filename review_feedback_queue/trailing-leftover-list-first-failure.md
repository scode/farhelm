# With 31 or more queried container hosts the leftover list can hide the first failure behind a slower host

Reviewed commit: e777422edd43c3b42703e3a92d7a840a9257a2fe

## TLDR

Settings can name the wrong host to fix first, or wait 20 seconds and show only a timeout even though another host
already returned an error.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `containers-1/l12` at `crates/farhelm-helm/src/environment/podman.rs:1097-1105`.

Commit `e777422edd43c3b42703e3a92d7a840a9257a2fe` (new first-failure contract over existing ordered collection)

crates/farhelm-helm/src/environment/podman.rs:1097-1105 passes hosts in ID order to try_join_all. Cargo.lock:2504 pins
futures-util 0.3.34. Its src/future/join_all.rs:35 sets SMALL to 30 and src/future/try_join_all.rs:137-142 collects
larger sets via FuturesOrdered before try_collect sees errors. Trace a later ID failing immediately and the first ID
failing several seconds later. The first ID's error wins despite R-DNXMR. If the first ID stalls instead, the early
failure has already removed itself at :1101 and is absent from the timeout at :1256-1265. podman/tests.rs:2475-2535 uses
only two hosts. Collect in completion order and sort successes by place before projecting rows.

Suggested bucket: other, misleading diagnostics and delayed error on large fleets.

Confidence: confirmed by source, no execution.

Possible cover: R-DNXMR requires first failure, R-TV9YX names unanswered hosts.

Proposed drop: none
