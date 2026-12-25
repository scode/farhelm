# The Trash button says a delete failed when Farhelm only didn't hear back

Reviewed commit: dec019413019b07ae7dc5b7ba799df62b8dffc2f

## TLDR

Delete checkouts from the trash on a slow host, or lose the connection before the answer arrives. The Trash button's
hover text then says "Some checkouts could not be deleted", although Farhelm doesn't know that, and the delete may well
be running or done. The Trash dialog words the same event correctly.

## Details

Bucket: `other`. Wrong hover text; the dialog one click away is right and nothing is lost.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; nothing was executed.

Coverage check when recorded: not covered.

- `trash-delete-warning-never-clears.md` is about how long the message stays. Its fix, in the plan
  `trash-counts-and-warnings`, removes it once a listing shows the checkouts gone, and leaves the words alone.
- `trash-help-cuts-off-failure-sentence.md`, in the same plan, moves the sentence without changing it.
- `trash-reading-shown-as-failed-check.md` is about a different sentence, for hosts that are still being read.
- No TODO.md or BUGS.md entry covers it.

Location: `crates/gui/farhelm-gui/src/trash/listing.rs:591` (`help`) and `:582` (`has_refusals`)

A delete that gets no usable answer (the helm's timeout reply, a lost connection) is kept as a notice marked
`unconfirmed` (`record_outcome`, `:321`). `has_refusals` is true for any notice, confirmed or not, and `help` then adds
" Some checkouts could not be deleted. Open the trash to see why."

The dialog does read the mark: "Couldn't confirm whether deletion finished — some folders may already be gone."
(`trash/dialog.rs:1148`, `notice_block`).

`has_refusals` is also true when the helm couldn't save its shared trash notices (`notice_error`). The sentence is then
wrong as well, since that says nothing about whether a checkout was deleted.

What the rules say: R-S3KCS has a slow trash delete answer with a timeout while the cleanup goes on, so a missing answer
is an expected outcome and not a failure. R-WC0GZ asks the tooltip to point to the trash for refusals the helm reports,
which this is not.

Verify: in `trash/listing/tests.rs`, record an unconfirmed outcome and read `help()`. The existing assertion on this
sentence (around `:526`) uses a real refusal.

Fix: keep the sentence for real refusals. When every notice is unconfirmed, say something like "Farhelm couldn't confirm
that some checkouts were deleted. Open the trash to see more." Give `notice_error` its own words.

Confidence: confirmed from source. Not executed.

Possible cover: none found.
