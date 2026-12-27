# Terminal host runtime: internals

Rules for changing a terminal host's supervisor-side runtime: replay ordering, paste-closing markers, checkpoint
scheduling, and encode tasks.

## Summary

**The runtime**

- R-KVE6W: A host terminal's runtime is one task per host that owns the host's one connection and the terminal's
  emulator.
- R-WH9G6: The runtime learns the snapshot record has arrived through the host's ordered exchange: `Read`, one `Info`,
  wait, then a second `Info` whose reply follows the stream's first record.
- R-NV78E: The runtime answers the program's queries as input, and draws a synchronized update left open once its 150 ms
  deadline passes on the runtime's own clock, which tests advance by hand.
- R-MZQ92: Query answers waiting for room in the input window are capped at 64 KiB and dropped past it.
- R-4TBST: The child's pid is a kill root only while the pid still has the start identity pinned at adoption, re-read on
  each request; the host need not still report the child alive (R-KQHJK).
- R-8G546: A resize to the size the host already has is not sent to it.

**Replay**

- R-P2FQD: The replay policy decides what replayed output may do, by the host's `delivered_end` (the end of output
  written whole to some client).
- R-XXNWX: Output in the stored snapshot is never replayed: a restore has no side effects.
- R-XKKMQ: Replayed output below `delivered_end` (sent to an earlier supervisor) is fed with no side effects at all.
- R-D6WTX: Output written while no supervisor was attached has its queries answered on replay, but its bells and
  clipboard writes dropped.
- R-0M7ZV: Replay effects follow the bytes: at `delivered_end` an open synchronized update is drawn with seen effects,
  and at the end with unseen ones; no query is answered twice.
- R-ED8NV: Accepted delivery ambiguity: output written whole to a supervisor counts as seen even if never interpreted,
  so a query in it may go unanswered and a computed answer may be lost.

**The paste-closing marker**

- R-NY0A3: A connection loss during an open bracketed paste with unacknowledged input owes one closing marker, sent
  first on the new connection and owed until acknowledged.
- R-KNG1T: Accepted: after a loss mid-paste the program may read a lone or a doubled closing paste marker.
- R-YYRR6: Accepted: a runtime that ends with a paste-closing marker owed closes nothing, and neither does the next
  runtime that adopts the host.

**Checkpoints and encodes**

- R-FPTP7: A checkpoint is due once output since the last attempt reaches four times the latest snapshot (at least 1
  MiB, at most a quarter of the journal cap); it is taken at the next clean boundary.
- R-Y1YJ3: Nothing makes a checkpoint due by time.
- R-CD4XT: A host's journal cap is 32 MiB by default; output-only checkpoint thresholds are at most a quarter of it, and
  resize records consume it independently.
- R-9TH3V: The runtime assumes the default journal cap unless its creator passes a policy for another, since the host's
  `Info` does not report the cap.
- R-0FVFV: Accepted: a connected terminal can still gap under heavy output (peak tail about
  `8 MiB + rate * (encode + catch-up)`); the 1 MiB/s case is improved, not guaranteed gap-free.
- R-KWAS6: A gap never resets a healthy emulator's screen, history or modes: where output was lost, the runtime draws an
  open synchronized update and drops a control sequence or character the gap cut short without acting on it; it carries
  on, marks history trimmed for this runtime's life, and after any replay asks the program to redraw with a one-row
  resize and back. The redraw waits while an exited program's alternate screen shows. The same resize brings the
  emulator and host back to the same size if they still differ after that screen closes.
- R-A0SMK: Snapshot encodes and restores run on tokio's blocking pool, never on an async worker.
- R-41QPH: The runtime waits for an encode before doing anything else, so input, resizes and requests wait; letting
  input through was decided against.
- R-4C1PW: An encode task lost with the emulator (not an encoder panic, which hands it back) ends the runtime,
  unavailable.

## Rules

### R-KVE6W: One task per host

The runtime (`crates/farhelm-supervisor/src/hosts/terminal.rs`) is one task per host that owns the host's one connection
and the terminal's emulator.

enforced_by: review

### R-WH9G6: Knowing the snapshot record arrived

The runtime knows the snapshot record has arrived from the one exchange whose order every host promises
(`crates/terminal-host/SPEC.md`, "Reading"): owed nothing else, it sends `Read` and one `Info`, waits for that reply,
and sends a second `Info`, whose reply comes behind the stream's first record when the stream holds one.

enforced_by: test:crates/farhelm/tests/terminal_host_runtime.rs::a_large_seed_is_restored_before_adoption_returns,
review

### R-NV78E: Query answers and open updates

The runtime writes the emulator's answers to the program's queries back as input, and draws a synchronized update the
program left open once its 150 ms deadline passes on the runtime's own clock, which tests advance by hand.

enforced_by: test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::an_update_left_open_is_drawn_at_its_deadline,
test:crates/farhelm/tests/terminal_host_runtime.rs::an_update_never_ended_is_drawn_at_its_deadline,
test:crates/farhelm/tests/terminal_host_runtime.rs::a_device_attributes_query_is_answered_end_to_end

### R-MZQ92: The answer bound

Why: a program that floods queries without reading its terminal would otherwise grow the supervisor without bound.

enforced_by: test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::answers_past_the_bound_are_dropped

### R-4TBST: Kill-root pinning

The child's pid is a kill root only while the process under that pid still has the start identity pinned at adoption
(between two `Info` replies that both say it runs; a pid is not reused before the host reaps it), re-read each time a
root is asked for. The host need not still report the child alive: a child that outlived a host killed outright is
rooted the same way (`crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md`, R-KQHJK;
`crates/farhelm-supervisor/src/service/sweep/INTERNALS.md`, R-E9QT5).

enforced_by: test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::the_childs_exit_ends_its_root_and_is_announced,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_reconnect_finding_the_child_reaped_withdraws_only_the_root

### R-8G546: No resize to the size in force

enforced_by: test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_resize_to_the_size_in_force_is_not_sent,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_resize_already_in_force_is_not_sent_again

### R-P2FQD: The replay policy

The replay policy (`crates/farhelm-supervisor/src/hosts/terminal.rs`, with checkpoints in
`crates/farhelm-supervisor/src/hosts/terminal/checkpoint.rs`) decides what replayed output may do, by the host's
`delivered_end`: the end of the output it wrote whole to some client.

enforced_by:
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_recovery_answers_and_reports_only_what_no_supervisor_saw

### R-XXNWX: A restore has no side effects

enforced_by:
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_recovered_adoption_answers_only_what_no_supervisor_saw,
review

### R-XKKMQ: Output an earlier supervisor was sent

Output below `delivered_end` was sent to an earlier supervisor, so it is fed with no side effects at all.

enforced_by:
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_recovered_adoption_answers_only_what_no_supervisor_saw,
test:crates/farhelm/tests/terminal_host_runtime.rs::the_replay_answers_only_what_no_supervisor_saw

### R-D6WTX: Output written while no supervisor was attached

Output from `delivered_end` to where the journal ended at adoption was written while no supervisor was attached: its
queries are answered, and its bells and clipboard writes are dropped.

Why: the program may still be waiting for the answers, and acting on bells and clipboard writes minutes later would
surprise the user.

enforced_by:
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_recovery_answers_and_reports_only_what_no_supervisor_saw

### R-0M7ZV: Effects follow the bytes

Effects follow the bytes, not the moment they are interpreted: a synchronized update holds its bytes until something
ends it, and the emulator gives what it then interprets the effects of that moment, so where the replay crosses
`delivered_end` it draws any update still open with seen effects, and it ends by drawing any update still open with
unseen ones. No query is answered twice.

enforced_by:
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_replay_ending_inside_an_update_answers_nothing_of_it,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_replay_ending_inside_an_unseen_update_answers_it_once,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::an_update_straddling_delivered_end_answers_its_seen_part_never,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::an_update_drawn_at_a_gap_answers_nothing_seen,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_resize_at_delivered_end_answers_nothing_seen

### R-ED8NV: The delivery ambiguity

Accepted gap, a decision rather than an oversight: output written whole to a supervisor counts as seen even if that
supervisor never interpreted it, so a query in it goes unanswered and the program waits out its own timeout; and an
answer a supervisor had worked out but not written is lost the same way. That holds for a crash, and for an orderly stop
too, for the output in flight between the host and the stopping supervisor when it lets the connection go. Only an
acknowledgement in the host's protocol, which only grows, could remove it.

enforced_by: review

### R-NY0A3: The owed closing marker

The runtime counts the bracketed pastes begun on a connection (an opening piece sent) and not closed (a closing piece
acknowledged); a loss while one is open and anything is unacknowledged owes the program a closing marker, which goes
first on the new connection, ahead of the answers kept from before the loss. The marker is input of its own, never
packed with answers, and stays owed until the host acknowledges it, so a second loss before then owes it again; one
marker closes any number of pastes. A loss with nothing unacknowledged owes nothing: the rest of the paste goes on
whole.

enforced_by:
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_paste_goes_out_whole_and_is_closed_after_a_loss,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_closing_marker_stays_owed_until_acknowledged

### R-KNG1T: A lone or doubled closing marker

Accepted gap: since an unacknowledged `Input` may have been written whole, in part or not at all, the program can read a
closing marker alone (when the loss caught the paste's opening piece unwritten) or twice (when a lost closing piece or
marker was written after all). This was accepted over leaving it inside a paste.

enforced_by: review

### R-YYRR6: An owed marker dies with its runtime

Accepted gap: a runtime that ends with a marker owed closes nothing, and neither does the runtime that adopts the host
next.

enforced_by: review

### R-FPTP7: When a checkpoint is due

Checkpoints keep the host's tail short: once the output since the previous attempt reaches four times the latest
snapshot's size (at least 1 MiB, at most a quarter of the host's journal cap), the runtime snapshots its emulator at the
next clean boundary (after a read's split candidate, at a read's end, after a synchronized update's deadline draws it,
or where the replay finishes) and hands the snapshot to the host, which then drops the output before it; a rejected
snapshot leaves the previous one.

enforced_by: test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::checkpoints_are_taken_at_clean_reads_once_due,
test:crates/farhelm-supervisor/src/hosts/terminal/checkpoint.rs::the_threshold_scales_with_the_snapshot_within_bounds,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_checkpoint_is_taken_at_the_split_candidate,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_split_before_the_threshold_waits_for_the_read_end,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_checkpoint_follows_a_long_sequence_at_once,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_replay_ending_with_a_due_checkpoint_takes_it

### R-Y1YJ3: Not by time

Why: a quiet terminal's short tail replays in milliseconds, so it costs nothing.

enforced_by: test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::time_alone_never_makes_a_checkpoint_due,
test:crates/farhelm-supervisor/src/hosts/terminal/checkpoint.rs::a_checkpoint_falls_due_by_output_only

### R-CD4XT: The journal cap

Beyond R-Z3D04: a host's journal cap is 32 MiB by default; output-only checkpoint thresholds are at most a quarter of
it, and resize records consume that cap independently. This normally leaves about four minutes of an agent's heaviest
redraw traffic, and hours of a shell's, for a supervisor's absence before the oldest output is trimmed into a gap.

enforced_by:
test:crates/farhelm-supervisor/src/hosts/terminal/checkpoint.rs::the_threshold_scales_with_the_snapshot_within_bounds,
review

### R-9TH3V: The assumed journal cap

The host's `Info` does not report its cap, so a runtime assumes the default unless its creator passes the policy for
another.

enforced_by: review

### R-0FVFV: A connected terminal can still gap

Beyond R-Z3D04: at 100 KiB/s, the 8 MiB checkpoint spacing of full-scrollback fixtures fills in about 82 s; a quiet
terminal spends nothing.

Accepted gap: a connected terminal can still gap. With the default 32 MiB journal, the rough peak tail is
`8 MiB + output_rate * (encode + catch-up)`. The measured 2.235 s image-like encode alone gives about 10.235 MiB at 1
MiB/s, and fills the remaining 24 MiB at about 11 MiB/s on the measured hardware: at that rate, encoding one snapshot of
a full scrollback colored cell by cell alone can fill the remaining journal space. Catch-up was not measured, and
catch-up time and shared-machine load can make a gap possible at lower rates. The 1 MiB/s case is improved, not
guaranteed gap-free.

enforced_by: review

### R-KWAS6: A gap keeps the emulator

Beyond R-RVW58: a gap never resets a healthy emulator's screen, history or modes. Where output was lost, the runtime
first draws a synchronized update left open, whose held bytes can themselves end in a cut sequence. It then drops an
unfinished control sequence or character without acting on it, so that the text after the gap is not read as the rest of
it. A gap that lost only resizes cuts nothing short, so it does neither (a changed size still draws the update,
R-K1786). The runtime carries on after the gap, marks the history trimmed for the viewer for as long as that runtime
runs (a snapshot cannot carry the mark), and, once any replay is over, asks the program to redraw by resizing the
terminal one row smaller and back. It asks the same after restoring a snapshot that left out the screens or was drawn
with another character width table.

While an exited program's alternate screen shows (R-7BF1B), the redraw waits. A surviving descendant can still restore
the primary screen. If the host and emulator then differ in size after all resize records have arrived, the runtime uses
the same pair of resizes to bring both to the viewer's latest requested size, or the host's size if no viewer has asked.
That gives replay the same resize records at the same point in the output.

Accepted: when the gap ends inside the sequence it cut, the rest of that sequence is read as ordinary output and can
show as text, because the runtime can't tell where the sequence ended.

Why: Linux sends no `SIGWINCH` for a resize to the size in force (checked on Linux 6.8; the BSD tty code macOS uses
compares the same way, read from its source, not tested).

enforced_by: test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_gap_keeps_the_emulator_and_asks_for_a_redraw,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_control_sequence_cut_by_a_gap_does_not_swallow_the_output_after_it,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_gap_of_resizes_alone_cuts_no_control_sequence,
test:crates/farhelm-terminal-emulator/tests/lost_output.rs::a_sequence_cut_by_a_loss_does_not_swallow_what_follows,
test:crates/farhelm-terminal-emulator/tests/lost_output.rs::a_loss_keeps_colors_modes_and_the_repeated_character,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_recovery_across_a_gap_rebuilds_and_then_asks_for_a_redraw,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_recovered_final_screen_keeps_its_size_until_a_descendant_restores_the_primary,
test:crates/farhelm/tests/terminal_host_runtime.rs::an_overflow_while_away_is_marked_and_redrawn

### R-A0SMK: Encodes and restores off the async workers

Why: both take long (a restore 0.25 to 0.46 s, an encode up to seconds).

enforced_by: review

### R-41QPH: Nothing passes an encode

The runtime waits for an encode before it does anything else, so input, resizes and requests wait as long. Letting input
through meanwhile was decided against.

Why: the host stops acting on a client's requests while more than 256 KiB of its output waits unread, so during a flood,
where an encode hurts, a Ctrl-C would not take effect sooner; reading the connection while the emulator is away would
overflow the client's bounded event queue, or need a backlog of megabytes that still runs out; and typed input's echo
cannot be drawn until the emulator is back.

enforced_by: review

### R-4C1PW: A lost encode

enforced_by:
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_lost_encode_ends_the_runtime_and_releases_readers,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::an_encoder_panic_keeps_the_emulator_and_is_reported
