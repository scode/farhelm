+++
summary = "Viewer pipeline: an emulator's screen and history as grid messages, viewer input as program bytes from the program's modes, and the grid stream sender's pacing, stall timeout and coalescing."
depends = ["crates/farhelm-proto","crates/farhelm-proto/src/grid","crates/farhelm-supervisor/src/hosts","crates/farhelm-supervisor/src/hosts/terminal","crates/farhelm-supervisor/src/service","crates/farhelm-supervisor/src/service/capture","crates/farhelm-supervisor/src/service/core","crates/farhelm-terminal-emulator","crates/terminal-host"]
wire_depends = ["crates/farhelm-helm-client"]
implements = ["terminal-core","terminal-links","host-operation-waits","keyboard-focus"]
implements_rules = ["R-C7QWK","R-DMFXM","R-RSRBF","R-KXZG3","R-H041Z","R-T1YQK","R-4WQD3","R-5SAXR","R-48MNQ"]

[[owns]]
path = "crates/farhelm-supervisor/examples/grid_stream_bench.rs"
tag = "permanent"
reason = "benchmark of the grid stream; cargo examples dir"

[[owns]]
path = "crates/farhelm-supervisor/grid-ported-code-LICENSES.txt"
tag = "permanent"
reason = "license notices for the xterm.js port in grid_input.rs, embedded in every binary; stays at the crate root"

[[owns]]
path = "crates/farhelm-supervisor/src/grid_input.rs"
tag = "move"
reason = "viewer input -> program bytes (xterm.js port); to src/grid/, re-exported at crate root for the GUI tests and desktop"

[[owns]]
path = "crates/farhelm-supervisor/src/grid_input/tests.rs"
tag = "move"
reason = "grid_input tests; to src/grid/"

[[owns]]
path = "crates/farhelm-supervisor/src/grid_output.rs"
tag = "move"
reason = "screen/history -> grid messages; to src/grid/"

[[owns]]
path = "crates/farhelm-supervisor/src/grid_output/test_client.rs"
tag = "move"
reason = "grid_output test client; to src/grid/"

[[owns]]
path = "crates/farhelm-supervisor/src/grid_output/tests.rs"
tag = "move"
reason = "grid_output tests; to src/grid/"

[[owns]]
path = "crates/farhelm-supervisor/src/service/grid_stream.rs"
tag = "move"
reason = "grid stream sender; to src/grid/ once it reaches the supervisor core through a narrow interface (uses super::core::Supervisor today)"

[[owns]]
path = "crates/farhelm-supervisor/src/service/grid_stream/tests.rs"
tag = "move"
reason = "grid stream sender tests; moves with grid_stream.rs"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/grid-keys.jsonl"
tag = "permanent"
reason = "key-encoding table pinned by grid_input tests; crate fixture dir"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/grid-mouse.jsonl"
tag = "permanent"
reason = "mouse-encoding table pinned by grid_input tests; crate fixture dir"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "19 rule summaries come to 3.2 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"
+++

# The viewer pipeline

What a viewer of a terminal, and the connection code that serves it, may rely on: how an attach is answered, how the
screen and history are paced to a viewer, and what happens to the input a viewer sends. The grid wire format itself is
`crates/farhelm-proto/src/grid`'s; the user-visible terminal is the terminal-core part.

## Summary

**Attach and size**

- R-Z875H: An attach with zero columns or rows gets an invalid-request reply before it can displace a viewer or change
  the terminal's size.
- R-E4A3Z: A resize request gets no reply; a rejected size is logged as a rejected size.
- R-07JHA: The terminal's starting size at create is clamped to at least one column and one row.
- R-YP71A: An attach to a host that cannot be read is refused as `Unavailable` before any takeover, with a message
  saying whether re-adoption can make it attachable or only a supervisor restart.
- R-M37BD: An attach waits up to three seconds for journal replay, then up to a second for the viewer's size unless the
  terminal keeps an ended program's full-screen dimensions (R-7BF1B). It sends `hello`, `state`, the visible screen, the
  history once oldest first in messages of about 32 KiB, and `ReplayComplete`. After a longer replay the viewer's input
  can still be encoded for a past screen (accepted gap).
- R-TZ3PE: The attach's catch-up ends early when history changes shape under it, leaving the reset to the live settle
  rule, and is followed at once by a live cycle.

**Live updates**

- R-AT0XX: After the attach, each terminal change triggers at most one cycle per 8 ms: `state`, the lines that entered
  history, and the screen rows that differ from what this viewer was last sent.
- R-X286W: While the writer queue is full or the viewer has paused, the sender sends nothing, and the next cycle starts
  from the emulator as it is then.
- R-ARNEJ: History is never skipped: the viewer gets every line from the one it is owed, or a `history_reset` and the
  held history when that line is gone or history changed shape; when no lines are held but some scrolled off before, an
  empty `history` gives it the next line's number.
- R-7MX1P: A change of history shape is acted on after it holds 250 ms, or 2 s after a run of changes began; after such
  a forced reset the next run waits until it settles.
- R-N3K87: A history resend transfers the whole retained history like an attach; a redefined palette entry costs a
  resend whether or not any history row uses it (accepted).
- R-8P5PE: A live cycle sends at most about 256 KiB of history ahead of its screen frame, so a resend spreads over many
  cycles with the screen current in each.
- R-MHG07: `state` reports program exit over the final screen. A gone host means a dead terminal, an unavailable host a
  failed stream. Input failure overrides both (R-CR6XP).
- R-HKM8X: Clipboard writes reach the viewer from the attachment's notice subscription; while the viewer is behind, only
  the latest unsent write is kept.
- R-AAM6D: A write to the primary selection advances the terminal's status; the grid stream coalesces these writes into
  a single `clipboard` completion with no text.

**Viewer input**

- R-FV73M: A paste is collected in the attachment and handed on whole with its last part; one whose last part never
  arrives is dropped whole.
- R-25WX5: What an attachment holds (a paste being collected, input waiting for the pump, a paste not yet written) is
  bounded at 8 MiB.
- R-CR6XP: Malformed input, exceeding the input bound, input that was never sent or whose fate is unknown, an
  interrupted paste or the next input after any loss of input with a connection ends the attachment as an input failure.
  Before reporting a dead terminal or failed stream, allow the pump up to one second to check pending writes. Input
  failure wins.
- R-JK0YV: An ending attachment drops input its pump had not handed over and stops the pump at once; input already
  handed over is written before a replacement attachment's input.

## Rules

### R-Z875H: A zero-size attach is refused first

An attach request with zero columns or zero rows receives an invalid-request reply, and this happens before the attach
can displace an existing viewer or alter the terminal's size.

enforced_by:
test:crates/farhelm/tests/e2e/session_lifecycle.rs::attaching_at_zero_size_leaves_the_incumbent_and_its_size

### R-E4A3Z: A rejected resize

A resize request has no reply, and a rejected size is logged as a rejected size.

enforced_by: review

### R-07JHA: The starting size is at least 1x1

enforced_by: test:crates/farhelm/tests/e2e/session_lifecycle.rs::create_with_degenerate_size_clamps_to_1x1

### R-YP71A: Attaching to an unreadable host

An attach to a host that cannot be read is refused as `Unavailable` before anything is taken over, with a message that
says what can help: a handle whose reason may pass becomes attachable once re-adoption replaces it with a runtime (the
viewer attaches again then), while a reason that will not pass stays refused until the supervisor restarts.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_grid_attach_to_a_placeholder_is_refused_until_a_runtime_replaces_it

### R-M37BD: The attach sequence

Beyond R-6F2BJ: while the runtime is still catching up with its host's journal (after a supervisor restart, or after a
running supervisor adopted the host again, R-WQRM7), an attach first waits up to three seconds for it. It then waits up
to a second for the viewer's size to take effect. An ended program's retained full-screen display (R-7BF1B) skips the
size wait. The runtime uses the emulator's dimensions even for a resize record that follows the exit in the journal.

The sender then sends `hello`, `state`, the visible screen, the history once (oldest first, in messages of about 32 KiB,
which bounds what one attachment can have queued on the connection), and `ReplayComplete`. The catch-up comes first
because a new size takes effect only after the replayed output.

Why: a viewer types once it has `ReplayComplete`, and before the catch-up the modes are a past screen's (R-21907), so a
paste of several lines could run line by line. The waits together stay well under the 30 seconds after which a viewer
that got no message gives the attempt up (R-FCWQN).

Accepted gap: when the replay takes longer than the wait, the viewer goes live anyway, and until the replay ends its
keys, pastes and mouse input can be encoded for a past screen's modes.

enforced_by:
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::an_attach_during_output_sends_the_screen_then_the_history,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::an_attach_during_a_replay_waits_for_its_end,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::an_attach_during_a_replay_waits_for_its_size_after_it,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::an_attach_during_a_replay_that_does_not_end_goes_ahead,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::an_attach_during_a_replay_ends_with_the_runtime,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::reattaching_keeps_the_final_alternate_screen_and_primary_history,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::live_and_normally_restored_screens_still_resize,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_resize_journaled_after_exit_keeps_the_final_alternate_screen,
test:crates/farhelm/tests/e2e/host_terminals.rs::a_host_agent_attaches_as_a_grid

### R-TZ3PE: The catch-up hands over to the live path

The attach's catch-up ends early when history changes shape under it, leaving the reset to the live path's settle rule
(R-7MX1P), and is followed at once by a live cycle, since its later reads take history only.

enforced_by:
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::a_resize_drag_during_a_long_catch_up_resets_once_it_settles,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::output_during_a_long_catch_up_is_not_lost,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::an_exit_during_a_long_catch_up_is_not_lost

### R-AT0XX: Live cycles

After the attach, whenever the terminal changes, at most every 8 ms, the sender sends one cycle of what changed:
`state`, the lines that entered history, and the screen rows that differ from what this viewer was last sent, shifted
when output scrolled.

enforced_by: review

### R-X286W: A blocked viewer costs frames, not memory

While the connection's writer queue is full or the viewer has paused, the sender sends nothing, and the next cycle
starts from the emulator as it is then, so skipped screen revisions cost nothing.

enforced_by:
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::a_paused_flood_is_withheld_and_loses_no_history_line,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::a_full_writer_queue_loses_no_history_line

### R-ARNEJ: History is never skipped

Beyond R-1Q9ZE: lines are numbered by the vendored emulator's count of lines scrolled into history, and the viewer is
sent every line from the one it is owed, unless that line scrolled off the far end or history changed shape (a rebuild
or a size-changing resize, which the runtime counts; an erasure, which the emulator counts; or a redefined palette
entry, which recolors rows already sent). In those cases it is sent `history_reset` and the history held. When no
history is held after a reset or at an attach, and lines have scrolled off before, an empty `history` message tells the
viewer the next line's number. Without it the viewer would number the screen from zero and renumber it at the next line,
which moves a selection.

enforced_by:
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::eviction_at_the_cap_resets_the_viewers_history,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::a_resize_resets_the_viewers_history,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::an_erasure_and_a_restore_reset_the_viewers_history,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::an_erasure_leaves_viewers_knowing_the_next_lines_number,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::a_terminal_that_never_scrolled_sends_no_history,
test:crates/gui/farhelm-gui/src/terminal/tests.rs::a_selection_made_after_the_scrollback_was_cleared_keeps_its_text,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::a_full_writer_queue_loses_no_history_line, review

### R-7MX1P: History resets wait for the change to settle

Beyond R-1Q9ZE: a change of history shape is acted on once it has held for a quarter second, or two seconds after the
first of a run of changes that does not settle, so a window dragged to a new size resends the history once, not at every
step. After a reset forced by the two seconds, the next run waits until it settles, so changes that never stop resend
the history once, not every two seconds.

enforced_by:
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::a_resize_drag_resets_history_once_it_settles, review

### R-N3K87: What a resend costs

A resend transfers the whole retained history, as an attach does (the opt-in grid benchmark measures its bytes and
attach cost).

Accepted gap: a redefined palette entry costs one resend whether or not any history row uses it.

Why: telling whether a row uses the entry would mean scanning the history.

enforced_by: review

### R-8P5PE: History yields to the screen

A live cycle sends at most about 256 KiB of history ahead of its screen frame (an estimate that errs high, counting
escaped text and each run's link target, plus at most one row more), so a resend goes out over many cycles with the
screen current in each.

enforced_by: review

### R-MHG07: Exit and end

`state` reports program exit over the final screen without detaching. A gone host ends the attachment as a dead
terminal, an unavailable host as a failed stream. Input failure overrides both (R-CR6XP).

enforced_by:
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::the_exit_shows_in_state_and_the_stream_goes_on,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::an_unreadable_host_ends_the_stream

### R-HKM8X: Clipboard writes to the viewer

A program's clipboard writes reach the viewer from the attachment's notice subscription; while the viewer is behind,
only the latest unsent write is kept.

enforced_by:
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::clipboard_writes_arrive_whole_and_latest_per_target

### R-AAM6D: Primary-selection completions

A write to the primary selection advances the live terminal's status rather than entering the clipboard notice backlog
(R-0FBN9). The grid stream coalesces these writes into a single `clipboard` completion with no text. What the viewer
does with it is R-376YQ.

enforced_by:
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::clipboard_writes_arrive_whole_and_latest_per_target

### R-FV73M: A paste is written whole or not at all

A paste is collected in the attachment and handed on only with its last part, as one paste the runtime writes whole
(R-VE2JB). A paste whose last part never arrives is dropped whole: nothing of it is written.

enforced_by:
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::a_paste_whose_last_part_never_arrives_writes_nothing,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::a_takeover_writes_nothing_of_a_half_collected_paste

### R-25WX5: The attachment's input bound

enforced_by: test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::a_paste_past_the_backlog_writes_nothing

### R-CR6XP: Input failures end the attachment

Malformed input, an interrupted paste, exceeding the input bound or input that was never sent or whose fate is unknown
ends the attachment as an input failure. The sender notices at every wait, even while paused. Losing input with a
connection advances the input epoch (R-AYC5X), so even another producer's loss fails the next input and the viewer
reattaches. Before reporting a dead terminal or failed stream, give the pump up to one second to check outstanding
writes. An input failure takes precedence.

enforced_by: test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::broken_input_is_refused,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::a_paused_stream_ends_when_its_input_fails,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::an_unreadable_host_does_not_hide_an_input_failure,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::settling_input_waits_for_the_last_write,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::an_attach_during_a_replay_ends_when_its_input_fails,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::a_paste_past_the_backlog_writes_nothing

### R-JK0YV: The pump ends with the attachment

An attachment that ends drops the input its pump had not handed to the runtime and stops the pump at once; what the pump
handed over is written before anything a replacement attachment sends.

enforced_by:
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::a_takeover_writes_nothing_of_a_half_collected_paste,
review
