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
