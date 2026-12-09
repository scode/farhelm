# A cancelled contents copy says something newer was copied when the newer copy failed

Reviewed commit: 05fcaec690ded8b7748d9bffc9eabfa14fa9d684

## TLDR

The user Shift-Cmd-clicks a large file in one terminal, then, while it is still reading, copies another file's contents
in a second terminal, and that second copy fails. The first terminal says "Copy skipped: something newer was copied" and
fades as if all is well, yet nothing newer reached the clipboard. The second terminal does show its own failure.

## Details

Bucket: `other`. From the trailing review of `b2d540a8..0707b891` (run bfc60e63-3574-41fe-ad2f-3f5afa0bed46). The
section below is the reviewer's record, copied from its findings log; line numbers are against the reviewed commit.

### A cancelled contents copy claims something newer was copied when the newer contents copy failed.

Reviewer record `c11/f1` (finding); location: crates/gui/farhelm-gui/src/terminal/files/copy.rs:214.

Reviewed commit: 05fcaec690ded8b7748d9bffc9eabfa14fa9d684

copy.rs:214 counts a clipboard write at the click of any copy that will read (`components::note_clipboard_write(cx)`
before the read is spawned), not when it writes. The module docs at copy.rs:27-28 say so on purpose. A copy pending in
another terminal compares the count when its bytes arrive (copy.rs:246) and shows SKIPPED with Leaves::Fading whenever
it moved. If the newer copy then fails in `read()` (TooLarge at copy.rs:256, a host error at 259, `classify` refusing at
265), it never calls `write_clipboard`.

Three texts are false in that case:

- SKIPPED's wording (copy.rs:51, "Copy skipped: something newer was copied").
- SKIPPED's docstring (copy.rs:52-53): "It fades as a success does: the user's later copy is on the clipboard, so
  nothing needs their attention".
- R-NY7J3 (CONTRACT/file-links.md): "A copy cancelled by a newer clipboard write says it was skipped". R-1JGRX frames
  every canceller as a clipboard write, but here the canceller was a click that never wrote.

Cancelling at the newer click is itself defensible (latest click wins, as it already did within one terminal). The
defect is the user-facing status and the spec and doc wording.

Test gap: a_later_clipboard_write_in_the_app_cancels_a_pending_copy
(crates/gui/farhelm-gui/src/terminal/files/tests.rs:1696) pins cancellation by writes that did happen. For a newer
contents copy, it checks only that the click moves the count (lines 1759-1769). No test has a newer contents copy that
fails.

Verify by reading copy.rs:186-277 and that test. Fix options:

- Word the status so it is true either way (for example "Copy skipped: a newer copy was started"), and correct the
  SKIPPED docstring.
- Or count a starting contents copy separately from a write, so a pending copy skips only after an actual write, or
  after a newer copy that succeeds. Either way, say in R-1JGRX that starting another contents copy cancels at its click.

Reviewer's suggested bucket: other. The status text is misleading, but no data is lost: the second terminal shows its
own "Copy failed:" line, and clipboard contents are not user-owned work. It is not high either: the user can see the
failure and click again.

Confidence: confirmed (from source; not executed).

proposed_drop: none

possible_cover: none known
