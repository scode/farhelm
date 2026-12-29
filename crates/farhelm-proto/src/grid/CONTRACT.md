+++
summary = "Grid stream format: how a terminal reaches its viewer as styled runs; JSON control and binary row/frame/history payloads, bounds, tolerance of unknown fields; golden fixtures replayed by proto and the GUI grid model."
implements = ["terminal-core","terminal-links"]
implements_rules = ["R-DMFXM"]

[[owns]]
path = "crates/farhelm-proto/grid-fixtures/"
tag = "permanent"
reason = "golden framing cases pinning the grid format; farhelm-grid-model replays them in place"

[[owns]]
path = "crates/farhelm-proto/src/grid_tests.rs"
tag = "move"
reason = "grid format tests; belong in src/grid/"

[[owns]]
path = "crates/farhelm-proto/src/grid.rs"
tag = "permanent"
reason = "module file beside its directory"
+++

# Grid streams

How a terminal reaches its viewers: the supervisor interprets the terminal host's output and sends the screen as rows of
styled runs. The format, its bounds and its golden fixtures are in `crates/farhelm-proto/src/grid.rs` and
`crates/farhelm-proto/grid-fixtures/`; the GUI's grid model replays those fixtures in place.

## Summary

**What a grid stream is**

- R-HJEGZ: A PTY terminal's attachment carries a grid stream on its data channel: rows of styled runs from the
  supervisor's interpretation of the host terminal's output. A directly integrated agent's main surface carries the
  direct-agent stream instead; `Attach` names the stream and the supervisor refuses one that is not the terminal's own
  before it takes anything over.
- R-D8EV6: The grid stream format is not permanent: it changes with ordinary protocol bumps, unlike the terminal host's
  protocol and snapshots.

**Framing and decoding**

- R-VMZVR: Rows, frame and history are binary records marked by a zero byte then kind (1 rows, 2 frame, 3 history);
  controls and viewer input stay JSON. Only agent terminals can name the run in `hello`. Absence means unknown. An
  optional `origin` in `hello` and `history_reset` identifies the history and its range before wrapping.
- R-N619G: A peer never accepts the former row-bearing JSON as a fallback; the hello's protocol check must refuse
  mismatched helms and supervisors before an attachment starts.
- R-ZNM9G: Row flag bit 1 (wide-wrap padding) requires bit 0; unknown bits are refused; copy, selection and link
  detection omit that column but keep ordinary spaces.
- R-JA2Q5: Present default foreground/background colors are refused, while an explicit default underline stays distinct
  from absence.
- R-29ZYE: Binary grid decode is hardened: bounds before allocation, checked reads, counters within JavaScript's exact
  integers; unknown kinds, bad UTF-8, truncation, trailing bytes are errors; no style or hyperlink dictionary survives a
  message.
- R-DRV2Q: Packing counts the actual binary envelope, rows and links against the 32 KiB target and 1 MiB hard bound; a
  row over the target goes alone.

**Pause, stall and their limits**

- R-HXE7S: The supervisor ends an attachment that stays paused past its 60 s stall timeout, counted from the pause (what
  ends a client that stopped reading).
- R-1ARWD: The stall timeout sets a slowest still-reading client: about 47 KB/s locally in catch-up, 10 KB/s with little
  in flight, about 110 KB/s over ssh if the link holds about 4 MiB more (a figure that moves with the link); deadline
  rearming is not built (accepted gap).
- R-0FJN8: Huge rows (alone in messages up to 1 MiB) can overflow the 16 MiB budget and end the attachment as stalled,
  shown with Reconnect; per-attachment credits are not built (known gap).

## Rules

### R-HJEGZ: An attachment carries its terminal's own stream

A PTY terminal runs in a terminal host and the supervisor interprets its output; a directly integrated agent runs in an
agent host and the supervisor speaks its protocol. `Attach` names the stream the viewer reads (`grid` or
`direct_agent`), the client's terminal socket asks for it with `?stream=` (absent means the grid), and `Attached` echoes
it. The stream is the terminal's, never the viewer's choice: a tab's is always the grid, and an agent terminal's is its
agent kind's (`AgentKind::stream_kind`), so a mismatched attach is refused before it takes anything over. `SessionInfo`
and `TabInfo` report no terminal kind. The direct-agent stream's format is in
`crates/farhelm-proto/src/direct_agent/CONTRACT.md`.

enforced_by: test:crates/farhelm-proto/src/lib.rs::attached_json_shape_is_pinned,
test:crates/farhelm-proto/src/lib.rs::only_directly_integrated_kinds_stream_as_direct_agents,
test:crates/farhelm-helm/src/client.rs::a_mismatched_attached_echo_releases_the_channel_upstream,
test:crates/farhelm/tests/e2e/session_lifecycle.rs::a_direct_agent_attach_to_a_terminal_session_is_refused_without_detaching_the_holder,
test:crates/farhelm/tests/e2e/structured_launches.rs::a_stored_direct_agent_session_without_a_conversation_refuses_a_plain_restart,
test:crates/farhelm-proto/src/lib.rs::a_session_cached_with_terminal_kinds_still_decodes, review

### R-D8EV6: The format follows the protocol version

The terminal host's protocol and snapshots are permanent; this format is not.

enforced_by: review

### R-VMZVR: Binary records and JSON controls

The `rows`, `frame` and `history` messages are fixed-field little-endian binary records. The controls are `hello`,
`state`, `history_reset` and `clipboard`. The optional `agent_generation` in `hello` is a signed 64-bit integer. Zero
identifies a run. A sender without the number omits the field, so older peers can still exchange the message (R-GHG95).

The optional `origin` in `hello` and `history_reset` carries an emulator generation (16 bytes), its history clear count,
the number of whole logical lines dropped and the exclusive end of history as a logical line and cell offset. The counts
and coordinates are unsigned 64-bit integers. Without it a viewer has no place to restore. The display row numbers in
binary history messages are independent of these coordinates.

The generation lasts through resize and reattachment. A reconstruction gets a new generation. Only dropping a hard line
ending advances the oldest line. A line continuing onto the screen contributes its retained cells to the end offset,
excluding unused padding before a wide glyph. Later batches may include output beyond that position.

enforced_by: test:crates/farhelm-proto/src/grid_tests.rs::json_rows_frame_and_history_are_refused_on_the_wire,
test:crates/farhelm-proto/src/grid_tests.rs::grid_hello_distinguishes_an_unknown_run_from_zero,
test:crates/farhelm-proto/src/grid_tests.rs::history_origin_is_optional_in_both_directions,
test:crates/farhelm-proto/src/grid_tests.rs::binary_fixtures_match_the_rust_encoder_and_refusal_premises

### R-N619G: No JSON fallback

Replacing the row-bearing JSON with binary records is an incompatible wire change, which is why the hello must refuse
the mismatch. The desktop app needs no check of its own.

enforced_by: test:crates/farhelm-proto/src/grid_tests.rs::json_rows_frame_and_history_are_refused_on_the_wire,
test:crates/farhelm-proto/src/io.rs::handshake_refuses_protocol_mismatch

### R-ZNM9G: Wide-wrap padding

Bit 1 of a row's flags marks the unused last column left when a wide character wraps; bit 0 marks a soft wrap. Copy,
selection and link detection omit the padding column even when it has its own styled run.

Why: an older receiver would either reject the bit or infer padding from the next row and lose a printed space, so the
bit needed a protocol bump.

enforced_by: test:crates/farhelm-proto/src/grid_tests.rs::padding_without_a_soft_wrap_cannot_be_encoded,
test:crates/farhelm-proto/src/grid_tests.rs::invalid_fixtures_are_rejected_for_their_own_reason,
test:crates/gui/farhelm-grid-model/tests/model.rs::copy_and_word_selection_respect_the_padding_bit,
test:crates/gui/farhelm-grid-model/tests/links.rs::a_styled_padding_run_is_outside_the_printed_url

### R-JA2Q5: Default colors

enforced_by: test:crates/farhelm-proto/src/grid_tests.rs::invalid_fixtures_are_rejected_for_their_own_reason,
test:crates/farhelm-proto/src/grid_tests.rs::color_wire_values_and_their_gaps

### R-29ZYE: Hardened binary decode

Counts and lengths are bounded before allocation or slicing, and every read checks the remaining bytes. Shared row,
color, link and ordering validation still applies. Text and message-local hyperlink strings are length-prefixed UTF-8,
and no style or hyperlink dictionary survives a message.

enforced_by:
test:crates/farhelm-proto/src/grid_tests.rs::every_binary_prefix_is_refused_until_the_complete_message_arrives,
test:crates/farhelm-proto/src/grid_tests.rs::every_bound_accepts_its_limit_and_refuses_one_past_it,
test:crates/farhelm-proto/src/grid_tests.rs::invalid_fixtures_are_rejected_for_their_own_reason,
test:crates/farhelm-proto/src/grid_tests.rs::binary_fixtures_match_the_rust_encoder_and_refusal_premises, review

### R-DRV2Q: Packing

A whole row that exceeds the target still goes in a message of its own.

enforced_by: test:crates/farhelm-proto/src/grid_tests.rs::message_size_limits_are_inclusive_and_enforced_on_both_sides,
review

### R-HXE7S: The stall timeout

The resume's own wait in the helm's shared writer queue, behind other input, uploads and control messages, comes out of
the same 60 seconds.

enforced_by:
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::a_pause_past_the_stall_timeout_ends_the_stream,
test:crates/farhelm-supervisor/src/service/connection.rs::repeated_pause_spam_never_moves_the_stall_anchor

### R-1ARWD: The slowest client the stall timeout allows

From the pause a client must drain the 512 KiB between the marks plus whatever was already on its way (up to the
supervisor's writer queue, 64 messages of about 32 KiB, and what the link holds) within the 60 seconds. That is about 47
KB/s locally during a scrollback catch-up, the realistic case for a pause, since the sender then fills its writer queue;
about 10 KB/s when little was in flight, such as live output that falls behind slowly; and about 110 KB/s over ssh if
its channel window and socket buffers hold about 4 MiB more, a figure that moves with however much the link actually
holds.

Accepted gap: rearming the deadline while the client keeps draining would remove the floor, but needs the helm to report
progress and the supervisor to act on it, a protocol and supervisor change; the marks keep the floor low enough without
it.

enforced_by: review

### R-0FJN8: Huge rows can overflow the budget

The pause leaves 14 MiB of the budget for what arrives after it, plenty at the sender's 32 KiB packing. Rows too large
for that packing go alone in messages of up to 1 MiB, and a writer queue full of them (output that makes huge rows) can
exceed the budget; that ends the attachment as stalled, and the desktop app shows it as any stall, with Reconnect, until
the user reconnects.

Known gap: the budget stays the hard bound; per-attachment credits that would avoid it are not built.

enforced_by: review
