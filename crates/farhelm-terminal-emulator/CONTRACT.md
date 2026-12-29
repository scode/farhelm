+++
summary = "The supervisor's terminal emulator over patched vendored alacritty/vte: query answers, modes, Unicode width policy and accepted gaps, the per-terminal memory budget; and the snapshot format (every shipped version readable forever, goldens never regenerated, blobs untrusted on restore, never fail for size)."
depends = ["vendor"]
implements = ["terminal-core","terminal-links","durability-and-upgrades"]
implements_rules = ["R-KXZG3","R-TK73X","R-YHMHC"]

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "23 rule summaries come to 4.2 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "R-K1786's list of the moments an open synchronized update is drawn, with the tests that check it, takes the file just over 15 KB; the rule belongs with the other rules on interpreting output."
+++

# Terminal emulator: contract

What the supervisor's terminal runtime, status detection and grid stream may rely on from the emulator that interprets
each host terminal's output, and what a program running in a Farhelm terminal sees from it: query answers, input modes,
character widths, the snapshot a terminal host keeps across supervisor restarts, and the memory one terminal may take.
The emulator is the vendored `alacritty_terminal` and `vte` with Farhelm's patches (`vendor/README.md`), plus the policy
in this crate.

## Summary

**Interpreting a terminal's output**

- R-N9F0B: For a terminal in a terminal host, the supervisor's emulator, one per terminal and held by that terminal's
  runtime, is the one place its output is interpreted.
- R-DRWQE: The screen text status detection reads is Farhelm's own format, deliberately shaped like tmux's
  `capture-pane -p`.
- R-C4TV8: Query answers are Farhelm's own table: each answer is true of this emulator or names the assumption it makes,
  and the emulator declines rather than claim a feature it lacks.
- R-JJZJ6: Accepted: a few queries `vte` does not parse go unanswered, and a query inside an open synchronized update is
  answered only when the update ends.
- R-9066H: Keyboard input keeps the legacy xterm encoding: the kitty keyboard protocol stays off and its query
  unanswered; OSC 52 writes are honored and reads never answered.
- R-K1786: `vte` holds a synchronized update until it ends or its bytes reach its 2 MiB buffer; the terminal runtime
  must wake at its 150 ms deadline on its own clock to draw it, and also draws an open one on child exit, at replay end,
  at a gap in the output (R-KWAS6) and before a resize.
- R-HWSRK: Frames are never drawn half done except deliberately: those draws, `vte`'s own at its buffer limit, and a
  recovering replay's crossings can show a frame the program had not finished (examples in detail).

**Character widths and what is stored**

- R-GPT7A: Emoji and text variation selectors follow Ghostty's default Unicode width rules, with two exceptions
  (detail).
- R-Q2MW7: An unattached vowel or trailing sign prints as an ordinary scalar; a selector applies only to the immediately
  preceding stored character, so a retained sign blocks it (exception: R-TGVGK).
- R-TGVGK: Accepted: at the right edge with autowrap off, an unattached zero-width sign joins the cell before the
  last-column character, so a following selector applies to the last-column character.
- R-EBX5D: Accepted: terminals discard the ignored-format characters (zero-width space, directional marks, BOM and the
  rest of the class) before storing output, so scrollback, snapshots and copied text omit them.

**Snapshots**

- R-5JYNS: A restarted supervisor rebuilds a terminal's emulator from the host's latest snapshot plus the output since;
  the host drops output once it accepts a snapshot.
- R-N3SAM: Every snapshot format ever shipped stays readable by every later supervisor, forever: a shipped version never
  changes, and a new format is a new version.
- R-VTYRT: A blob of an unknown version, or one that does not decode, is an error and the terminal shows as unavailable;
  the supervisor never guesses at a state.
- R-4QTDA: A restored blob is untrusted: a corrupt or forged one costs a typed error, never a panic, unbounded memory or
  unbounded work.
- R-GW0RR: A restore refuses screens over its cell bound before allocating anything and drops history beyond it, marked
  trimmed. Live resizes and v2 restores allow 1,000,000 extra cells above the 2,400,000-cell history budget. A v1
  upgrade starts with no surplus. Each build sets these bounds independently of the format.
- R-JMPVP: A snapshot is taken only at a clean boundary (parser between sequences, no synchronized update open);
  elsewhere it is refused and the previous snapshot stays.
- R-ZYGKM: A blob records the character width table it was painted with; a reader with another table restores it anyway
  and the program is asked to redraw.
- R-AHE63: A snapshot never fails for size: over the host's `MAX_SNAPSHOT` (16 MiB) it drops only as much as it must,
  the oldest titles first, the oldest history (marked trimmed) only once no titles remain, and the screens' contents
  only once no history remains.
- R-H5R7V: The history-trimmed mark survives later snapshots and restores until the program clears its history or new
  output has turned the history over (what counts as turned over is in detail).
- R-N0G1M: Restart seeds the new host with a snapshot of the old host's history above a blank screen in default modes,
  read from the old host's emulator.

**Memory**

- R-B1E1E: One supervisor-side terminal at full scrollback (12,000 lines of 200 columns) is budgeted 80 MiB for ordinary
  output and bounded at about 190 MiB for hostile output. Live resizes allow at most 1,000,000 extra cells above the
  2,400,000-cell history budget.
- R-Q0KMA: A terminal's cell extras are capped at 64 MiB by a vendored cap no path can exceed; past it marks are
  dropped, colors fall back to the default and links end.

## Rules

### R-N9F0B: One place output is interpreted

There is one `farhelm_terminal_emulator::Emulator` per terminal, held by that terminal's runtime. It answers the
program's terminal queries, tracks the modes that input encoding needs, gives status detection its screen text and
title, serves the grid stream, and is snapshotted (R-5JYNS).

enforced_by: test:tests/modes.rs::a_fresh_terminal_has_default_modes,
test:tests/modes.rs::each_mode_follows_its_sequences, review

### R-DRWQE: The screen-text format

The format is defined in the crate's `screen` module: the visible or alternate screen, one line per row, trailing blanks
trimmed, tabs over blank cells kept as tabs.

Why: many of the captured agent screens status detection is tested against were captured with `capture-pane`, and one
set of status reader rules reads both.

enforced_by: test:tests/screen.rs::screens_read_in_the_screen_text_format,
test:tests/screen.rs::tabs_read_as_their_spans,
test:crates/farhelm-supervisor/src/agent_kind/screen_fixtures.rs::screen_fixtures_read_the_same_from_the_emulator

### R-C4TV8: The query answer table

The table is recorded in the crate's `queries` module, with the reason for each row, and pinned by its tests. Its rows
are answers the supported agents are tested against, each kept only where it is true of this emulator; the rows that
depart say why. Declining means answering nothing.

enforced_by: test:tests/queries.rs::identification_status_and_window_queries,
test:tests/queries.rs::color_and_clipboard_queries,
test:tests/queries.rs::recorded_agent_startup_probes_get_their_answers

### R-JJZJ6: Accepted query gaps

enforced_by: test:tests/queries.rs::identification_status_and_window_queries,
test:tests/queries.rs::a_query_inside_an_open_update_is_answered_when_it_ends

### R-9066H: Keyboard encoding and OSC 52

Beyond R-376YQ (an OSC 52 read is never answered with clipboard contents): the kitty keyboard protocol stays off and its
query unanswered, so keyboard input keeps the legacy xterm encoding, and OSC 52 writes are honored. The encoding itself
is the supervisor's (`crates/farhelm-supervisor/src/grid_input.rs`).

Why: turning the kitty keyboard protocol on would change the Shift+Enter and Escape handling the product promises.

enforced_by: test:tests/queries.rs::kitty_keyboard_requests_are_ignored,
test:tests/queries.rs::color_and_clipboard_queries, test:tests/side_effects.rs::clipboard_writes_name_their_target

### R-K1786: Drawing synchronized updates

`vte`'s 150 ms safety deadline is not self-driving: the terminal runtime wakes at the deadline on its own clock and
draws the update. It also draws one left open when the child exits, when a replay ends, at a gap in the output and
before a resize. What else happens at a gap is R-KWAS6.

enforced_by: test:tests/sync.rs::a_missing_end_marker_is_flushed_at_the_deadline,
test:tests/sync.rs::a_child_exit_flushes_an_open_update, test:tests/sync.rs::a_resize_flushes_an_open_update_first,
test:tests/lost_output.rs::an_open_update_is_drawn_at_a_loss_and_its_cut_sequence_dropped,
test:tests/hostile.rs::an_endless_update_is_bounded_by_the_sync_buffer, review

### R-HWSRK: Deliberately half-drawn frames

Frames are never drawn half done except deliberately. The safety deadline, the buffer limit, a resize, the child's exit
and the end of a replay are examples of those deliberate exceptions: each can draw a frame the program had not finished.
A recovering replay also draws an open update where it crosses from output an earlier supervisor was sent to output none
was, and where it crosses a gap, though it carries on to the same final state.

enforced_by: review

### R-GPT7A: Variation selectors follow Ghostty

Only eligible bases change width, selectors after a combining mark are ignored, and text presentation can narrow a wide
character. The two exceptions keep the existing saved state (the snapshot) sufficient:

1. With autowrap off at the right edge, a plain space counts as empty when choosing the selector's target, where Ghostty
   distinguishes a printed space from an erased cell.
2. A one-column terminal keeps the existing drop of too-wide input before processing a pending wrap.

Both exceptions are pinned against the source-derived behavior of Ghostty commit
`c7f68a7f48c6a5b357689eb8c2328bc2dab5d8ed` (target selection, Terminal.zig lines 1939-1967; one-column input, lines
2189-2262).

Why: the two exceptions keep the existing saved state sufficient.

enforced_by: test:vendor/alacritty_terminal/src/term/mod.rs::emoji_selector_keeps_the_two_approved_ghostty_exceptions,
test:vendor/alacritty_terminal/src/term/mod.rs::emoji_text_selector_narrows_the_eight_exceptional_bases,
test:vendor/alacritty_terminal/src/term/mod.rs::emoji_selector_eligibility_uses_the_stored_predecessor

### R-Q2MW7: Unattached signs and selectors

Unattached vowel or trailing signs use ordinary scalar printing, including zero-width combining storage.

enforced_by: test:vendor/alacritty_terminal/src/term/mod.rs::emoji_selectors_stop_at_unattached_jamo

### R-TGVGK: A zero-width sign at the right edge

This is how Farhelm's terminals behaved before terminal hosts, kept as it is, and the resulting order of the retained
text is accepted.

enforced_by: review

### R-EBX5D: Ignored-format characters are not stored

The class is the vendored `emoji_ignored_format` classifier: zero-width space, directional marks, embeddings and
isolates, line and paragraph separators, word joiner, BOM, two Hangul fillers, and the remaining ranges it lists. They
are discarded even without an emoji or selector. The program's input and files are unaffected. This broader formatting
policy is accepted; it is not a promise to preserve every codepoint a program prints.

enforced_by: test:vendor/alacritty_terminal/src/term/mod.rs::emoji_selectors_ignore_discarded_formatting_input, review

### R-5JYNS: Rebuilding from a snapshot

The supervisor gives the terminal host snapshots of its emulator. Because the host drops output once it accepts one,
there is no replaying from the start.

enforced_by: test:tests/snapshot_roundtrip.rs::synthetic_recordings_round_trip,
test:tests/snapshot_roundtrip.rs::generated_output_round_trips, review

### R-N3SAM: Snapshot formats are readable forever

A blob starts with magic bytes and a format version. A shipped version never changes; a new format is a new version
whose reader sits beside the old ones.

Why: the host drops output once it accepts a snapshot, so there is no replaying from the start.

enforced_by: test:tests/snapshot_golden.rs::golden_blobs_restore_to_their_recorded_state,
test:tests/snapshot_golden.rs::scripts_still_encode_to_their_golden_blobs

### R-VTYRT: An unreadable blob is an error

An unknown version is, for example, a newer supervisor's blob after a downgrade.

enforced_by: test:tests/snapshot.rs::foreign_blobs_and_unknown_versions_are_refused,
test:tests/snapshot.rs::truncated_and_extended_blobs_are_refused, review

### R-4QTDA: Restored blobs are untrusted

enforced_by: test:tests/snapshot_fuzz.rs::mutated_golden_blobs_never_panic,
test:tests/snapshot_fuzz.rs::crafted_fixup_blobs_never_panic,
test:tests/snapshot_fuzz.rs::hostile_blobs_never_panic_at_review_size,
test:tests/snapshot.rs::streams_that_would_take_too_much_work_are_refused

### R-GW0RR: The restore's cell bound

The two screens and history together must fit `MAX_RESTORE_CELLS`. History also has a `MAX_RESTORE_ROWS` limit of
4,000,000 rows. This bounds the cost of row storage even at one column. The encoder uses the same limits.

Budgeted terminals allow 1,000,000 extra cells above the 2,400,000-cell content budget on live resize and v2 restore.
Both drop the oldest rows until the surplus fits and mark history evicted. A v1 upgrade trims to the content budget
before adopting the live resize allowance. A checkpoint can still drop rows to fit `MAX_RESTORE_CELLS`,
`MAX_RESTORE_ROWS` or the 16 MiB `MAX_SNAPSHOT` limit (R-AHE63).

enforced_by: test:tests/snapshot.rs::oversized_blobs_are_refused_before_allocating,
test:tests/snapshot.rs::redraws_hit_the_live_limit_before_a_full_checkpoint,
test:tests/snapshot.rs::a_v1_upgrade_gets_resize_surplus_only_after_restore,
test:tests/snapshot.rs::history_past_the_restore_bound_is_dropped_and_marked_trimmed

### R-JMPVP: Snapshots only at clean boundaries

enforced_by: test:tests/snapshot.rs::snapshots_are_refused_away_from_clean_boundaries,
test:tests/boundary.rs::clean_means_ground_with_no_open_update

### R-ZYGKM: A different width table restores anyway

The table is recorded as the Unicode version its crate names and a fingerprint of the width it gives every character;
the fingerprint is what tells two tables apart, since the crate has changed widths without changing the version.

Why: refusing would make every running terminal unavailable after a dependency upgrade.

enforced_by: test:tests/snapshot.rs::a_different_width_table_restores_and_is_reported,
test:tests/snapshot.rs::the_width_fingerprint_is_as_documented, review

### R-AHE63: Never fail for size

It drops the oldest title-stack entries first, as many as it must; with no titles left, the oldest history lines, and
marks the history trimmed. Only if no history is left either does it drop the screens' contents, and the supervisor then
asks for a redraw.

enforced_by: test:tests/snapshot.rs::oversized_snapshots_drop_the_oldest_history,
test:tests/snapshot.rs::the_last_resorts_still_fit

### R-H5R7V: The trimmed mark persists

The blob carries how many more lines must enter history before the mark ends, so the viewer can say history was trimmed
until the program clears its history or the history has turned over. In a terminal with a content budget, count new rows
against the larger of the configured allowance in ordinary lines and the row count at the cut. A narrow window can fill
that count before anything leaves history. Keep the mark until output or the resize surplus cap has also displaced older
content since the cut. Resizing alone never advances the count.

enforced_by: test:tests/snapshot.rs::the_trimmed_mark_survives_restores_with_its_progress,
test:tests/snapshot.rs::resize_eviction_respects_the_checkpoint_countdown,
test:tests/snapshot.rs::the_trimmed_mark_ends_when_the_history_has_turned_over,
test:tests/snapshot.rs::partly_full_snapshots_count_down_a_full_allowance,
test:tests/snapshot.rs::a_wrapped_line_cannot_expire_a_checkpoint_gap_by_itself

### R-N0G1M: The Restart seed

The seed is a snapshot like any other, taken from the old host's emulator: its history, a blank screen and default
modes.

enforced_by: test:tests/snapshot.rs::the_history_seed_keeps_history_and_nothing_else

### R-B1E1E: The per-terminal memory budget

Ordinary output measured 56 MiB (about 24 bytes a cell). The hostile bound adds up: the grid (56 MiB), at most 64 MiB of
cell extras (R-Q0KMA), 38 MiB measured outside the grid (title stack, an unterminated OSC, the update buffer: 34 MiB of
buffers and the allocator's overhead), and about 32 MiB while a snapshot is taken (twice the blob). Measured hostile
cases reach 120 MiB; without the extras cap the same output takes 387 MiB, or about 6 GB with hyperlinks. A supervisor
therefore holds at least 12 terminals per GiB doing ordinary work and at least 5 per GiB if all of them are hostile at
once. Each terminal host process is bounded on its own by its journal cap and `MAX_SNAPSHOT`. The crate docs ("Memory
budget") have the measurements and the arithmetic.

Those figures describe the reference workload before any resize surplus. Repeated redraws between width changes can add
history without scrolling. Live resizes cap the surplus at 1,000,000 cells above the 2,400,000-cell history budget,
matching recovery and viewer bounds.

enforced_by: test:tests/memory.rs::typical_output_at_full_scrollback,
test:tests/history.rs::a_full_maximum_screen_fits_above_a_full_history,
test:tests/snapshot.rs::redraws_hit_the_live_limit_before_a_full_checkpoint,
test:tests/memory.rs::ordinary_reflow_uses_the_ordinary_memory_budget,
test:tests/memory.rs::ordinary_wraps_use_the_ordinary_memory_budget,
test:tests/memory.rs::combining_marks_and_underline_colors_on_every_cell,
test:tests/memory.rs::a_full_title_stack_and_an_open_osc

### R-Q0KMA: The cell-extras cap

Cell extras are combining characters, underline colors and hyperlinks varied from cell to cell.

enforced_by: test:tests/hostile.rs::floods_of_cell_extras_are_bounded,
test:tests/memory.rs::combining_marks_and_underline_colors_on_every_cell
