# The helm client: internals

Rules for changing the UI channel client's watchdog and reply matching, and an attachment stream's catch-up bounds.

## Summary

- R-MGP5E: Watchdog clocks: an ordered command's starts at the preceding ordered reply, or at send if its lane is empty;
  an unordered one's at send; earliest deadline wins; N is above the helm's host-wait bound.
- R-5JX22: A terminal attachment's first message may take as long as the watchdog's period, and a directly integrated
  agent's 60 s (R-FCWQN), but only about 35 s while the supervisor has not answered the attach; after the first message,
  five seconds of silence ends the catch-up.
- R-1Y0Y3: A reply must name the first pending ordered command or a pending unordered command (the session query counts
  as unordered here); any other reply id breaks the channel.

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

### R-5JX22: The catch-up's two bounds

An attach waits behind upload data already sent to the host, so on a slow uplink its first message can be late although
nothing is wrong. Accepted: an attach that was answered but never sends anything is retried only after that longer time.
Until the supervisor has answered the attach, the helm answers no pings, so an unanswered ping ends a direct agent's
attempt after about 35 s; its 60 s cover a snapshot on its way.

enforced_by: test:crates/farhelm-helm-client/src/terminal/tests/catch_up.rs::a_late_first_message_still_attaches,
test:crates/farhelm-helm-client/src/terminal/tests/direct_agent.rs::a_snapshot_that_takes_long_to_arrive_still_attaches,
test:crates/farhelm-helm-client/src/terminal/tests/direct_agent.rs::a_reattach_that_answers_no_ping_ends_before_the_wait_for_its_snapshot,
test:crates/farhelm-helm-client/src/terminal/tests/catch_up.rs::a_replay_that_goes_quiet_partway_ends_its_catch_up_on_what_arrived

### R-1Y0Y3: Reply ids that break the channel

The session query counts as unordered for matching and for its watchdog clock (R-RQCY2, R-MGP5E).

enforced_by: test:crates/farhelm-helm-client/src/channel/tests.rs::an_out_of_order_reply_breaks_the_channel,
test:crates/farhelm-helm-client/src/channel/tests.rs::unknown_and_duplicate_reply_ids_break_the_channel
