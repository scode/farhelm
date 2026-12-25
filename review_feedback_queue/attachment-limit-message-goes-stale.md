# The attachment limit message speaks of slots and goes out of date

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You have 32 files attached and drop one more. The message reads "1 file couldn't be attached" and "only 0 of 32
attachment slots left". It doesn't say what to do. You remove an attachment to make room, and the message still says
that 0 slots are left, so removing one seems not to help. Dropping the file again would work.

## Details

`offer` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:5779-5802`) builds the sentence with the number of free slots
at the time of the drop. It is cleared by the next offer or the next prompt sent. `remove_chip` (5953) leaves it.
Uploads under way take slots too, which the message doesn't say. The test
`a_starting_agent_can_reuse_a_failed_uploads_slot` in `direct_agent/tests.rs` expects the outdated count.

Words that say what happened stay true while they stand: "1 file wasn't attached: a prompt can carry 32 files and 32
were attached. Remove one and add it again." That also keeps the count the rules ask for.

Confidence: confirmed from source.

Suggested bucket: `other`. Few people reach 32 files.

Possible cover: `R-1S9PD` in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` says that the refusal must not be
hidden by an upload finishing or by scrolling, and that a later offer or prompt can replace it. It doesn't accept a
count that is no longer true. `R-PRYFD` in `CONTRACT/attachments.md` requires showing how many slots were free.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
