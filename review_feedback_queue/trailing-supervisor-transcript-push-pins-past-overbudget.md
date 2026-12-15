# Transcript::push pins later small startup notices past an over-budget notice, punching a hole during trim

Reviewed commit: a52d2192f8fd84035300b4e17a4d697f1ede2495

## TLDR

When a direct agent's startup output exceeds 128 KiB and a long conversation replay overflows the transcript bound, a
long startup notice that crossed the 128 KiB cap can be silently dropped while shorter startup notices printed after it
stay pinned, leaving an unannounced gap in the middle of the startup notices.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Transcript::push pins later small startup notices past an over-budget notice, punching a hole during trim

Reviewer record `direct-agent-startup-replay/f1` (finding, log line 3); location:
`crates/farhelm-supervisor/src/direct_agent/transcript.rs:764-775`.

Reviewed commit: a52d2192f8fd84035300b4e17a4d697f1ede2495 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: When a direct agent's startup output exceeds 128 KiB and a long conversation replay
overflows the transcript bound, a long startup notice that crossed the 128 KiB cap can be silently dropped while shorter
startup notices printed after it stay pinned, leaving an unannounced gap in the middle of the startup notices. Details:
At eb65f30ac97ace103892d916d4adaabb1ef9858b, both supervisor Transcript::pinned_notices()
(crates/farhelm-supervisor/src/direct_agent/transcript.rs:834-853) and GUI Transcript::kept_startup_items()
(crates/gui/farhelm-gui/src/direct_agent/transcript.rs:416-433) break out of their loop as soon as a current-run
CheckoutPrep notice would exceed PINNED_NOTICE_EVENTS (64) or PINNED_NOTICE_BYTES (128 KiB), keeping a contiguous prefix
as specified in R-PS4ZX and R-6A50T. However, Transcript::push()
(crates/farhelm-supervisor/src/direct_agent/transcript.rs:764-775) evaluates
`pins.iter().map(|&at| self.events[at].1).sum::<usize>() + len <= PINNED_NOTICE_BYTES` independently for every arriving
CheckoutPrep notice without latching closed once a notice fails the budget. Route in shipped code: MAX_STDERR_LINE is
4096 bytes (crates/farhelm-supervisor/src/direct_agent/runtime.rs:181), JSON escaping expands control characters up to
6x, and STARTUP_STDERR_NOTICES is 40 (runtime.rs:186). When earlier CheckoutPrep notices total near 128 KiB (e.g., 127
KiB), notice N (say 4.1 KiB) exceeds PINNED_NOTICE_BYTES and is left unpinned; if a shorter notice N+1 (say 100 B) then
arrives (either before Rehydrate::Begin, or live during session/load after Rehydrate::Begin called pin_startup_notices()
which broke at N), push() pins N+1 while N remains unpinned. When the replay exceeds TRANSCRIPT_BYTES (2 MiB) or
TRANSCRIPT_EVENTS (8192), Transcript::trim() (transcript.rs:789-808) picks the first unpinned index—notice N—as the very
first victim, silently deleting notice N between notices N-1 and N+1. This also diverges from re-adoption:
Core::restore() calls pin_startup_notices(), which breaks at N and does not pin N+1 if re-adopted before N is trimmed.
How to verify: Unit test in crates/farhelm-supervisor/src/direct_agent/transcript.rs pushing CheckoutPrep notices
totaling ~127 KiB, then a 4 KiB CheckoutPrep notice, then a 100 B CheckoutPrep notice while pinned, followed by >2 MiB
of replies; observe that the 4 KiB notice is evicted while the 100 B notice remains pinned. Fix: Track whether the
pinned prefix is closed (e.g., an enum `enum Pins { None, Open(Vec<usize>), Closed(Vec<usize>) }` or a boolean alongside
`pins`), setting it closed both in `pin_startup_notices()` whenever `pinned_notices()` breaks on an over-budget notice
and in `push()` whenever a current-run CheckoutPrep notice does not fit.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-startup-replay/f1` (finding), group `direct-agent-startup-replay`, findings log line 3
