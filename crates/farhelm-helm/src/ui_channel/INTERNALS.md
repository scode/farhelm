# The UI channel, helm side: internals

Rules for changing how the helm's channel finds and sends changes, runs commands, and keeps to a single UI.

## Summary

**Finding changes**

- R-FV7FT: The helm finds changes by re-running the collections' GET handlers in process after every fleet feed bump and
  every command, diffing against what it last sent this UI.

**Running commands**

- R-6667Z: Running commands through the router keeps its contracts: the cancellable group is dropped when its caller
  goes away, and work behind `own_state_change` finishes after a reset.
- R-ZQZ2A: An SSH question reply reads its bounded body in the cancellable group; validation and handoff happen in one
  poll, after which the SSH attempt owns forwarding or stopping.

**One UI**

- R-RVNEP: Recording reports bypass both command lanes and replace the UI channel's one host activity guard. Stop,
  disconnect or displacement releases it and restarts the full idle interval.
- R-RZ0MY: Code adds no handling for several UIs, or several viewers of one session through one helm; a displaced window
  keeps no terminal screen.
- R-ESV2F: The seat holder can lose a terminal only in the displacement race; it reattaches through the ordinary
  replaced-attachment path, with no state, flag or branch of its own (accepted race in detail).

## Rules

### R-FV7FT: Changes are found by re-running GETs

The helm re-runs the collections' existing GET handlers in process, after every fleet feed bump and after each command's
handler returns.

enforced_by:
test:crates/farhelm-helm/src/ui_channel_tests.rs::a_feed_bump_pushes_changes_and_a_failed_read_removes_nothing,
test:crates/farhelm-helm/src/ui_channel_tests.rs::a_feed_bump_pushes_changes_while_a_command_is_held,
test:crates/farhelm-helm/src/ui_channel_tests.rs::the_changes_a_command_causes_arrive_before_its_reply

### R-6667Z: The router's contracts hold for commands

Beyond R-97TAW (ownership of accepted actions is the router's default for authenticated routes other than GET and HEAD):
the cancellable group in `api_router` is dropped when its caller goes away, as for an HTTP request, and work behind
`own_state_change` finishes after a reset.

enforced_by: review

### R-ZQZ2A: SSH question replies

An SSH reply (the answer to an SSH question) reads its bounded body in the cancellable group. Validation and handoff to
the waiting attempt happen in one poll. That attempt owns forwarding the answer or stopping its process after the
handoff.

enforced_by: test:crates/farhelm-helm/src/ui_channel_tests.rs::ssh_answers_reach_only_the_waiting_attempt, review

### R-RVNEP: Recording keeps the host active

Handle `VoiceRecording` alongside heartbeats so it needn't wait for an ordered command. The message replaces the
channel's one recording guard (R-G5W07). Clearing it or losing the channel starts a full idle interval on that host
(R-AM9XZ, R-2P4J5). No recording state survives a reconnect.

enforced_by: test:crates/farhelm-helm/src/ui_channel_tests.rs::voice_recording_blocks_idle_until_stop_or_disconnect,
test:crates/farhelm-helm/src/ui_channel_tests.rs::displacement_releases_the_voice_recording_hold, review

### R-RZ0MY: Nothing for several UIs

Beyond R-8TQGA (Farhelm adds nothing to cope with several UIs at once): code must not add handling for several viewers
of one session through one helm either. The window holding the seat is the only UI and the only viewer, and a displaced
window keeps no terminal screen (R-D7EJM: it goes wholly inert, terminals included).

enforced_by:
test:crates/gui/farhelm-gui/src/session_tests.rs::a_retired_session_opens_no_terminal_even_through_an_earlier_opener,
review

### R-ESV2F: The displacement race

Beyond R-PG5C8 (the race is accepted, and the seat holder reattaches by itself): the one way a terminal can still be
taken from the window holding the seat is a race: a window that was just displaced can have a terminal reconnect land
before its Displaced notice. The window holding the seat then reattaches through the same path as for a replaced
attachment, after the same reconnect wait. The displaced window's terminal is then taken over in turn and would reattach
the same way a wait later, until its Displaced notice arrives and tears its terminals down.

Accepted gap: during the race the two windows can take the terminal from each other, one reconnect wait apart, until the
displaced window's Displaced notice arrives.

enforced_by: review
