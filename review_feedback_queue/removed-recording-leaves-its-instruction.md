# Removing a voice recording leaves Farhelm's instruction behind

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You dictate while something else is in the editor, so the recording waits as an attachment and Farhelm adds its
instruction under your text. You change your mind, click the recording away and press Enter. The agent gets your text
and an instruction about a recording that isn't there, and may go looking for it. The instruction is visible in the
editor, but nothing says that Farhelm wrote it or that it no longer applies.

## Details

`remove_chip` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:5953-5970`) removes the file and its recording record
and leaves the draft's text alone. The app already tracks the byte range of the instruction it inserted for as long as
the user hasn't edited it (`R-04EA0`), so it can tell its own words from the user's. The test
`voice_appends_to_a_late_draft` in `direct_agent/tests.rs` (about 10370) pins the present result.

A fix is to take out the tracked, unedited instruction together with the recording, and to leave any text the user has
touched.

Confidence: confirmed from source.

Suggested bucket: `other`. The leftover text is visible and can be deleted.

Possible cover: `R-04EA0` in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` says "Removing the chip drops the
recording and leaves the text." It gives no reason, so a fix changes that sentence.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
