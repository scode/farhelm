# Terminal emulator: internals

Rules for changing the emulator crate and its snapshot format. The query table, the screen-text format, the modes and
each snapshot version's layout are documented in the crate's own module docs and pinned by its tests; the vendored trees
change only together with their patch files (`vendor/README.md`).

## Summary

- R-5XHEA: Accepted gap: the terminal color theme (Ghostty's default palette) exists twice, in this crate and in the
  desktop app, and no test holds the two copies equal.
- R-3TAKK: The terminal emulator is held to Farhelm's answer table, screen-text format and modes by its own tests;
  status readers by captured agent screens; snapshots by property tests.
- R-HJRFR: Each snapshot version keeps golden fixtures under `tests/fixtures/snapshots/v<N>/`, added to and never
  regenerated.
- R-3NE5W: Version 1 streams replay with the emoji variation-width rule and its REP policy off, and switch to the live
  rule before any host-journal output is replayed.
- R-VT1NV: Before any of a version 1 stream is fed, it must hold only sequences version 1 writes, and the work replaying
  it must stay within a limit set by the stream's length and the grids' size.
- R-2YXHK: The version 1 snapshot reader checks each value of a fixup against version 1's fixed limits, not whether live
  output could make the cell.

## Rules

### R-5XHEA: Two copies of the terminal theme

Color queries are answered from Farhelm's terminal theme, `crates/farhelm-terminal-emulator/src/theme.rs`, which the
desktop app's terminal theme in `crates/gui/farhelm-gui/src/theme.rs` repeats, or from the colors the program set. No
test holds the two copies equal. The desktop app's copy holds only the values: the arithmetic that resolves a cell's
style against them lives in the grid model (`crates/gui/farhelm-grid-model/src/colors.rs`), which the terminal view
creates with that palette.

enforced_by: review

### R-3TAKK: What holds the emulator

The emulator's own tests hold it to Farhelm's answer table, screen-text format and modes, the recorded agents' startup
probes among them. The status readers are held to the captured agent screens painted into it, and its snapshot round
trip is held by property tests. `.agents/validation.md` names the selections.

enforced_by: review

### R-HJRFR: Golden fixtures are never regenerated

The fixtures are blobs from scripted states, the state each must restore to, and a check that the encoder still writes
them byte for byte.

enforced_by: test:tests/snapshot_golden.rs::golden_blobs_restore_to_their_recorded_state,
test:tests/snapshot_golden.rs::scripts_still_encode_to_their_golden_blobs, review

### R-3NE5W: Version 1 replays under the old width rule

Replaying with the rule and its changed REP policy off preserves the layout and repetition state old streams described.
Widened and narrowed cells travel in the existing cell fixups; the encoder's bytes and the per-character width
fingerprint stay unchanged. Version 2 uses the same width and REP rules during replay.

Why: it preserves the layout and repetition state old streams described.

enforced_by: test:tests/snapshot.rs::old_v1_variation_sequences_keep_their_saved_widths_and_rep_character,
test:tests/snapshot.rs::selector_changed_widths_round_trip_and_continue_under_current_rules,
test:vendor/alacritty_terminal/src/term/mod.rs::emoji_selector_legacy_switch_and_rep_policy

### R-VT1NV: Checking a stream before replay

The work is counted with grid-wide operations and scrolls. This is how R-4QTDA's bound on work holds for a forged
stream. Both versions use the same stream grammar and work limit.

enforced_by: test:tests/snapshot.rs::streams_with_sequences_version_1_never_writes_are_refused,
test:tests/snapshot.rs::streams_that_would_take_too_much_work_are_refused,
test:src/snapshot/v1/replay.rs::everything_else_is_refused

### R-2YXHK: What the version 1 reader refuses in a fixup

The limits are in `src/snapshot/v1/mod.rs`, "Layout" and "Reading"; where "Reading" speaks of a cell no live output can
make, it means only the cases it lists. The reader does not check whether live output could store the characters it
reads or combine the flags. A corrupt or forged blob with such a cell is therefore restored instead of costing R-4QTDA's
typed error, and the emulator must survive it. Farhelm writes no such cell, and version 1's reading rules are frozen
(R-N3SAM). Version 2 uses the same fixup limits.

enforced_by: test:tests/snapshot.rs::fixups_at_version_1_s_limits_restore_whole,
test:tests/snapshot.rs::malformed_v1_blobs_are_refused, test:tests/snapshot_fuzz.rs::crafted_fixup_blobs_never_panic
