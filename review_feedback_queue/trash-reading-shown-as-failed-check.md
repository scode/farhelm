# The Trash button says hosts 'couldn't be checked' while they are merely being read

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The Trash button's help and spoken name say '(some entries or hosts couldn't be checked)' while Farhelm is only waiting
for a host's answer. Nothing failed. It shows right after the app starts, after each change to a host's trash, and again
about every three seconds while a host is freeing space, each time until the answer comes, even though the last count is
still known and shown.

## Details

Bucket: `other`. A false status text with no effect on what is deleted.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-misc-3/f6`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-G6BXJ and R-DNR1S ask for a count and explicitly partial totals; neither gives this
wording. Two tests assert it but quote no rule for it.

Location: `crates/gui/farhelm-gui/src/trash/listing.rs:556`.

`Snapshot::summary` (`trash/listing.rs`) uses that wording whenever `all_ready()` is false, and `all_ready` is false
while any reachable host is `pending`. `pending` is true during every read, including the three-second rechecks of a
removing host (`trash.rs` `listed` and `read`; `snapshot` sets it from `loading`). `summary` is the button's accessible
name (`trash.rs` `render`, 'Checkout trash, {summary}') and `help` repeats it. While pending, `help` also drops the
sentence that says what the trash is for. So a host with 2 known checkouts alternates between '2 trashed checkouts' and
'2 trashed checkouts found (some entries or hosts couldn't be checked)'. With the dialog closed the reads do not measure
sizes, so each wrong spell is about one round trip to the host; it is longer on a slow link, and up to the helm's 20 s
bound when the read waits behind a cleanup. The old wording, 'N known archived checkouts, some entries or hosts
unchecked', was true of a read in progress. Commit 6add9ae0f (#5669, a plain-language rewrite) changed 'unchecked' to
'couldn't be checked', which claims a failure. The same condition also covers a host over the 10,000 item limit, which
was checked. Fix: say a read is in progress when hosts are only pending, keep the settled wording during a recheck whose
previous listing is still held, and keep 'couldn't be checked' for failed reads and listed issues. Verify: read the
lines named. `trash/tests.rs` `the_can_is_outlined_when_empty_and_open_with_a_count_when_full` and
`trash/listing/tests.rs` both assert the current words for a host that has not answered yet, so they would need
changing.

Confidence: confirmed from source; not observed running.

Possible cover: R-G6BXJ and R-DNR1S ask for a count and explicitly partial totals; neither gives this wording. Two tests
assert it but quote no rule for it.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds this. The dialog's own header
has the same fault. Opened while the first reads are out, it says "0 checkouts", "0 B measured" and "partial on
reachable hosts" (`crates/gui/farhelm-gui/src/trash/dialog.rs:749-753`, with the total from `trash/listing.rs:629`). A
slow host can take up to 20 seconds to answer, and until then a user looking for a deleted session's work reads that the
trash is empty. A fix for the button should also say in the header that trash is still being checked.
