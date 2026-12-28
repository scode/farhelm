# Reversed filter callbacks can silence status changes until another query settles

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

After two quick changes, status sounds can go quiet and the window can show the wrong filter name for an empty list and
no longer recognize when the open session disappears.

## Details

### Source from `transport/l7`

Change under review: 8275f63a2ea07b96ba166ce70199fa5948ae5ce2 (relies on this pre-existing assumption and renews it in
the comment at :207)

Location: `crates/gui/farhelm-gui/src/session_list/filters.rs:321`

Resolved by tracing foreground scheduling. R-RQCY2 and crates/farhelm-helm/src/ui_channel.rs:1069-1078 keep replies in
send order. But crates/farhelm-helm-client/src/channel.rs:278-299 only signals oneshots in that order.
crates/gui/farhelm-gui/src/session.rs:178-185,703-715 runs a separate foreground waiter per send. The first can be
asleep while the pump queues during another input handler, before the second waiter's initial poll is enqueued. If both
answers are ready when the pump drains, it wakes the first behind the already queued second, even on a FIFO main thread
(vendor/gpui/src/app.rs:2771-2781, vendor/gpui/src/executor.rs:378-396). operations.rs:836-839 defers in task order.
filters.rs:314-337 overwrites replied and answered unconditionally, so after callbacks 2 then 1, serves_named (:294)
stays false and listing_view (:308) can remain None until a further query. Additional impact verified in synthesis:
sounds/owner.rs:117-130,206-212 increments the view on every observation with no listing number, so later status changes
continue counting as view changes (R-J5VZS). Foreground runnable dispatch is in
vendor/gpui/src/platform_scheduler.rs:45-53,108-113. Settle in send order, buffering out-of-order callbacks including
refusals. The server test checks only wire order.

Suggested bucket: other, timing-dependent stale UI. Confidence: confirmed by source interleaving, not observed at
runtime.

Possible cover: none known for reversed callbacks

Proposed drop: none
