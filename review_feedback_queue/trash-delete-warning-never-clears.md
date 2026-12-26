# A trash delete that got no answer is reported in words that are partly untrue

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When a trash delete gets no usable answer, Trash says "Rechecking Trash", also when nothing is being read, and doesn't
name the checkout it is about. The notifications panel can show the failure of an earlier attempt in red under an entry
that it calls resolved.

## Details

Bucket: `other`. Wrong or missing words; nothing is lost and the listing is right.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, which added these to a
finding about how long the warning stays. That finding is fixed: a listing without the checkouts now ends it (R-77RVK;
`TRIAGE_OUTCOMES_ARCHIVE.md`, under this file's name). Its outcome covered that only, so these points are what remains,
and they have no decision of their own.

- "Rechecking Trash" is untrue after a timeout. `notice_block` (`crates/gui/farhelm-gui/src/trash/dialog.rs`) always
  says it, but after a 504 answer no read is sent until the host reports a change to its trash (R-RN38S; `deleted` in
  `crates/gui/farhelm-gui/src/trash.rs`). A fix says so only while a read is out.
- The notice names no folder. `record_outcome` (`crates/gui/farhelm-gui/src/trash/listing.rs`) builds it without a path,
  so the user can't tell which deletion it means, and one for a whole host doesn't say how many checkouts it covers.
- The notifications panel puts a kept failure under a resolved entry. For a stuck cleanup, `Actions::of`
  (`crates/gui/farhelm-gui/src/rail_notices.rs`) takes the message Trash kept for that checkout, and `entry` draws it in
  red without checking whether the notice is resolved. A listing that resolves the entry now also ends the window's
  warning about a delete without an answer, so this is left for a host's refusal, which no listing ends.

`unconfirmed-trash-delete-called-failed.md` is about the Trash button's sentence for the same event.

Confidence: confirmed from source; not observed running.
