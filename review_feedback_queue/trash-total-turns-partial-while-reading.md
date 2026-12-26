# The Trash total keeps switching to "partial" while Farhelm rereads sizes it already has

Reviewed commit: dec019413019b07ae7dc5b7ba799df62b8dffc2f

## TLDR

The Trash dialog's total says "partial" each time a host is being read again, although the sizes are known from the last
read and the number doesn't change. While a host is freeing space it is read every few seconds, so the word comes and
goes.

## Details

Bucket: `other`. A flickering, misleading word; the number is the same and nothing is blocked.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; nothing was executed.

Coverage check when recorded: not covered.

- `trash-reading-shown-as-failed-check.md` has the same cause but concerns the Trash button. Its fix in the plan
  `trash-counts-and-warnings` changes the button's `summary` and `help`, not `total`.
- `trash-recheck-disables-buttons-and-moves-focus.md` is about the buttons and focus during the same reads.
- The entry on Trash under "Plan follow-ups" in TODO.md is about a removal shown too long. BUGS.md has nothing on it.

Location: `crates/gui/farhelm-gui/src/trash/listing.rs:630` (`total`), drawn by
`crates/gui/farhelm-gui/src/trash/dialog.rs:600`

`total` adds up the listings it holds, and calls the sum partial if any reachable host is `pending`, has no listing, or
has an unknown size. `pending` is true during every read, also when the last listing is still held and used in the sum.
A host that reports active removal is read again every 3 seconds (R-HHXP7), so the word appears for the length of each
read.

The first read after opening is different: if sizes aren't known yet, "partial" is right.

The host's own total also turns to "Measuring…" during a read (`trash-recheck-disables-buttons-and-moves-focus.md`).
This item is only about the dialog's total.

What the rules say: R-DNR1S has unknown sizes make totals explicitly partial. A size held from the last read is known,
though it may be slightly old while a removal runs.

Verify: in `trash/listing/tests.rs`, give a host a complete listing with known sizes, start another read, and check
`total()`. It should not be partial.

Fix: drop `host.pending` from the condition, so that only a missing listing, a failed read or an unknown size makes the
total partial. Check that a failed read still counts when an older listing is held.

Confidence: confirmed from source. Not confirmed: how long each read takes, and so how visible the flicker is. Not
executed.

Possible cover: none found. The doc comment on `total` describes the behavior but no rule asks for it.
