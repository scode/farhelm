# The viewer pipeline: internals

Rules for changing the grid sender and the input path: when the sender may read the emulator, and where viewer input is
encoded.

## Summary

- R-JH5V2: The sender reads the emulator only when it is home, never waiting through a snapshot encode, and marks the
  status seen just before each read.
- R-GMX29: Viewer input is encoded where the connection reads it, with the status's modes and size, never waiting there,
  and written by the attachment's own pump through one input sequence.

## Rules

### R-JH5V2: Read only a home emulator

The sender reads the emulator only when it is home (never waiting through a snapshot encode), marking the status seen
just before each read, so a change published after a read wakes it again.

enforced_by:
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::a_change_published_after_a_read_is_not_lost, review

### R-GMX29: Input is encoded without waiting

Viewer input is decoded and encoded where the connection reads it, with the modes and size the status carries (R-Z2KD2),
never waiting there, and handed to the attachment's own input pump, which writes it through one input sequence per
attachment.

enforced_by: test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::input_does_not_wait_on_the_emulator,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::keys_and_text_reach_the_program
