# The resize test descriptions assume the old route has gone before an asynchronous detach is ordered

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

The two tests show that the new window keeps its size. Their revised explanations attribute that result to a particular
order of events that the tests cannot establish.

## Details

### Source from `terminal-tests/l9`

Change under review: 70eaccb948b7cded76d53ddd61355c9b50757e67

Location: `crates/farhelm/tests/e2e/session_lifecycle.rs:1640-1646,1694-1696`

crates/farhelm-helm/src/client.rs:2392-2418,2628-2649 starts a separate task to enqueue Detach without waiting. Resize
queues directly at 4473-4486. session_lifecycle.rs:1668-1680,1720-1731 waits for the winner's geometry and issues a
barrier only after the late resize. Neither orders that task ahead of the resize. Trace a delayed detach and the
supervisor can still see the route and use its ownership check at
crates/farhelm-supervisor/src/service/handlers.rs:2304-2365. Thus these tests can exercise either branch. Describe route
removal as one possible reason the tests pass without the check, and keep the raw peer as the way to guarantee a
retained route. This is a new false ordering claim, not a production failure.

Suggested bucket: other, test coverage explanation only. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
