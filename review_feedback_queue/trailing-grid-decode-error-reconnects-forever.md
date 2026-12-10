# A terminal stream that sends undecodable grid messages reconnects forever instead of stopping

Reviewed commit: 0707b8918569d7e6cbfe7be26310413179fc1784

## TLDR

If a host's terminal stream sends a message the desktop app cannot decode (a supervisor bug), the terminal never stops
on the red "Terminal stream error" band the product promises. It shows "Reconnecting" and keeps reconnecting forever,
every half second when the stream delivered any good output first, replaying the whole screen each time.

## Details

Bucket: `other`. From the trailing review of `b2d540a8..0707b891` (run bfc60e63-3574-41fe-ad2f-3f5afa0bed46). The
section below is the reviewer's record, copied from its findings log; line numbers are against the reviewed commit.

### A terminal stream that keeps sending undecodable grid messages is treated as a lost link and re-probed forever, never stopping as R-13JEK and the helm client's own R-FCWQN promise

Reviewer record `m13/f4` (finding); location: crates/farhelm-helm-client/src/terminal.rs:634-638.

- Product rule CONTRACT/terminal-core.md R-13JEK (summary line 172, detail line 717): "A stream that keeps sending
  messages the terminal cannot read gets the bounded retries, then stops on an error line with a way to retry, without
  re-probing." Why: "re-probing would only replay the same break."
- Helm client rule crates/farhelm-helm-client/CONTRACT.md, ### R-FCWQN (about line 126-130 at tip): "Recovery stops
  instead of climbing the ladder for a non-5xx attach refusal (R-MSPRF) and for a stream that keeps sending unreadable
  messages (R-13JEK)."
- Code: crates/farhelm-helm-client/src/terminal.rs:630-638: a binary message that `GridOutput::decode` refuses logs a
  warning and `break Ended::Dropped { attached, skip_wait: false }`, the same as a lost link. terminal.rs:455-483:
  `Ended::Dropped` resets the ladder when `attached` is true, then schedules the next rung; `attached` becomes true on
  the first decoded output or `ReplayComplete` (`mark_attached`, terminal.rs:632). So a stream that sends valid replay
  rows and then an undecodable record restarts at the first rung (0.5 s) on every attempt and never advances; a stream
  that never decodes anything climbs to the 30 s probe and probes forever. No event tells the GUI a protocol fault
  happened.
- The parity test pins this as intended: crates/farhelm-helm-client/src/terminal/tests/parity.rs:108-109 ("An
  undecodable message is a lost link.") and the parity doc at :484.
- The GUI's bound (crates/gui/farhelm-gui/src/terminal/CONTRACT.md R-MGAHC,
  crates/gui/farhelm-gui/src/terminal/attached.rs module docs "Protocol faults") counts only messages the grid model
  refuses after decoding, so it never sees wire-decode failures, and R-29ZYE puts most format validation (bounds,
  colors, links, ordering, UTF-8) into that decode.
- Which side is wrong: the product rule (R-STXSN) and the helm client's own contract agree the stream should stop; the
  code and its parity test treat the fault as transport loss. I believe the code is wrong: R-13JEK's reason (a replay
  reproduces the same break) applies equally to a wire-decode fault, and the reset-on-attached path turns it into a 0.5
  s replay loop. A fix: surface a decode failure to the GUI as a protocol fault (or count it in the helm client) so it
  follows R-MGAHC's six rungs and ends on the red band, and do not reset the ladder for an attachment that ended in a
  fault. If the maintainer prefers the current behavior, R-FCWQN's sentence and R-13JEK need to say wire-decode faults
  are treated as a lost link.
- Verify: read terminal.rs:455-483 and 630-638; note no ladder bound on `Dropped`; compare with R-13JEK and R-FCWQN.
- Hostile hosts: denial of service by a malicious host is accepted (CONTRACT/global.md R-S4PS3), so this finding rests
  on a merely buggy supervisor, which R-13JEK covers.

Reviewer's suggested bucket: other, arguably high (a rare trigger, a supervisor that emits a malformed grid record, but
an endless full-replay loop every 0.5 s per affected terminal with a misleading "Reconnecting" display). No security or
data-loss route.

Confidence: confirmed from source (control flow read; not executed).

proposed_drop: none

possible_cover: none known

### Triage notes

The reviewer suggested other, arguably high. Recorded as other because the trigger, a supervisor emitting a malformed
grid record, has not been shown to happen in shipped code; that is what would move it up. For the same reason triage may
find it matches FILTER.md, "Harm whose route is not established in shipped code". I recorded it because version skew
between a helm and a supervisor that share a protocol version is a possible route nobody has ruled out, and an unclear
filter match does not match.

## Additions from the trailing review through c077ca07

Reviewed commit for this section: 25e286d63a03e492e3a73b84ca6c84f641a47c22

In the trailing review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), `g19` found that the direct-agent stream added in `25e286d63` shares the exact
same decode-error reconnect loop in `Stream::<C>::serve` / `Stream::run`, even though `25e286d63` explicitly extended
`crates/farhelm-helm-client/CONTRACT.md` `R-FCWQN` to cover direct-agent streams.

The reviewer suggested `high`; the recorded bucket stays `other` for the same reason noted in Triage notes above (a
supervisor emitting a malformed direct-agent frame has not been shown in shipped code; version skew or a real framing
bug would move it to `high`).

### Direct-agent wire decode errors reconnect forever instead of stopping after six retries (R-13JEK, R-FCWQN)

Reviewer record `g19/f1` (finding); location: crates/farhelm-helm-client/src/terminal.rs:824-834 (commit 25e286d63).

**Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22 **Suggested bucket**: high (degrades UX and causes
perpetual reconnect/full-snapshot replay loops on an unreadable direct-agent stream; no security or data-loss route
established) **Confidence**: confirmed (established directly from source) **TLDR**: When a directly integrated agent's
stream sends messages the desktop app cannot decode, the app never stops on the stream-error band as promised; instead
it reconnects and replays forever—every 0.5 seconds indefinitely if the fault occurs after any decoded frame, or probing
every 30 seconds forever if the first frame fails to decode. **Details**:

- In `crates/farhelm-helm-client/src/terminal.rs:824-834`, `Stream::<C>::serve` handles `C::decode(&bytes)` returning
  `Err(error)` for both `Grid` and the newly added `DirectAgent` codec by breaking with
  `Ended::Dropped { attached, skip_wait: false }`.
- In `crates/farhelm-helm-client/src/terminal.rs:650-679`, `Stream::run` handles `Ended::Dropped` identically to a
  transport drop: it never notifies the caller (`DirectAgentView`) of a protocol fault, so `DirectAgentView`'s fault
  counter (`self.faults`) is never incremented and the red "Agent stream error" band (`R-48NJ4`) is never reached.
- Worse, if at least one frame decoded before the bad frame (for instance, the snapshot succeeded and a subsequent
  replayed or live event fails `DirectAgentOutput::decode`), `attached` is `true`, so line 654
  (`if attached { self.ladder.reset(); }`) resets the reconnect ladder on every fault, locking the stream into a 500 ms
  infinite reconnect-and-full-snapshot-replay loop. If the very first frame fails to decode (e.g., a grid frame arriving
  on a direct-agent attach, `attached == false`), the ladder climbs six rungs and then probes every 30 s forever.
- Commit `25e286d63` explicitly extended `crates/farhelm-helm-client/CONTRACT.md` `R-FCWQN` (lines 45-46, 129-143) to
  cover direct-agent streams ("Recovery stops instead of climbing the ladder for a non-5xx attach refusal (R-MSPRF) and
  for a stream that keeps sending unreadable messages (R-13JEK)") and added
  `an_undecodable_message_ends_the_attachment_and_waits_its_rung`
  (`crates/farhelm-helm-client/src/terminal/tests/direct_agent.rs:238-259`), which only asserts the first wait rung and
  does not catch either the 0.5 s reset loop or endless 30 s probing.
- Violates `CONTRACT/terminal-core.md` `R-13JEK` and `crates/farhelm-helm-client/CONTRACT.md` `R-FCWQN`.
- **How to verify**: Read `crates/farhelm-helm-client/src/terminal.rs:650-679` and `824-834`, and trace a repeated
  `DirectAgentOutput::decode` error after `mark_attached` (`attached == true` resets `self.ladder` every time) and
  before `mark_attached` (`self.ladder.schedule(false)` probes every 30 s forever).
- **Fix**: Surface decode errors distinctly (e.g., a `StreamEvent` / `StreamState` protocol-fault signal or a bounded
  fault counter in `Stream` that stops without resetting on `attached` and lets `DirectAgentView`/`AttachedTerminal`
  enter the stream-error band after six retries, matching `R-MGAHC` / `R-48NJ4` / `R-13JEK`). **possible_cover**: none
  (may overlap an existing pre-direct-agent grid-stream queue item for `R-13JEK`; commit `25e286d63` extends the same
  defect to direct-agent streams and `R-FCWQN`) **proposed_drop**: none

### Provenance (c077ca07 addition)

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g19/f1` (finding, verified), group `g19-gui-helm-client-and-grid-model`, findings log line 1
