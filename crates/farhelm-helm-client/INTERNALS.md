# The helm client: internals

Rules for changing the UI channel client's watchdog and reply matching.

## Summary

- R-MGP5E: Watchdog clocks: an ordered command's starts at the preceding ordered reply, or at send if its lane is empty;
  an unordered one's at send; earliest deadline wins; N is above the helm's host-wait bound.
- R-1Y0Y3: A reply must name the first pending ordered command or a pending unordered command; any other reply id breaks
  the channel.

## Rules

### R-MGP5E: Watchdog clocks

An ordered command's clock starts when the preceding ordered reply arrives, or at send when that lane is empty. An
unordered command's clock starts at send. The watchdog uses the earliest deadline among both lanes, the snapshot and the
outstanding heartbeat. N is set above the helm's own bound on host waits.

enforced_by:
test:crates/farhelm-helm-client/src/channel/tests.rs::the_watchdog_counts_a_queued_command_from_its_admission,
test:crates/farhelm-helm-client/src/channel/tests.rs::the_unordered_clock_starts_at_send_and_survives_other_replies,
test:crates/farhelm-helm-client/src/channel/tests.rs::an_ordered_command_keeps_its_own_deadline_behind_unordered_work,
test:crates/farhelm-helm-client/src/channel/tests.rs::a_missing_snapshot_trips_the_watchdog, review

### R-1Y0Y3: Reply ids that break the channel

enforced_by: test:crates/farhelm-helm-client/src/channel/tests.rs::an_out_of_order_reply_breaks_the_channel,
test:crates/farhelm-helm-client/src/channel/tests.rs::unknown_and_duplicate_reply_ids_break_the_channel
