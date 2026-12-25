# Launching after the previewed checkout folder was taken gives two conflicting instructions

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user prepares a managed checkout and sees the folder it will use, for example bar-1. While they write the prompt,
another session takes that folder. They press Launch and read: "Not launched. the checkout preview is no longer current;
obtain a new preview before resubmitting", possibly followed by an internal cause, and then "Nothing was created. Review
the updated folder path and press Launch again." The first half orders something that has no control in the window and
that the launcher has already done. Only the last sentence says what the user needs. The same happens when the checkout
folder setting changed while the form was open.

## Details

The host writes the sentence for callers of its interface (`classify_unallocated_checkout_conflict`,
crates/farhelm-supervisor/src/service/core.rs:1809). For changed settings the helm writes "checkout settings changed
since the accepted preview; request a new preview" (crates/farhelm-helm/src/sessions.rs:1496). The launcher shows these
words as they are and adds `NOTHING_ACCEPTED` (crates/gui/farhelm-gui/src/launcher/view/checkout.rs:93, joined in
`refusal_suffix`, line 553). `checkout_refused` (line 544) has already asked for the new preview at that point. The
host's error can also carry its inner cause after a colon, such as "cannot use the preview's checkout name: a directory
with that name already exists", so the reason is sometimes there, in the middle of the text.

A fix lets the launcher write its own sentence whenever the create is marked as never accepted because of the checkout:
"The folder shown was taken, or the checkout settings changed. Nothing was created. Check the updated folder and press
Launch again." The host's text can stay for the command line. The test
`a_lost_race_takes_a_new_preview_and_sends_nothing` in crates/gui/farhelm-gui/src/launcher/checkout_tests.rs pins the
joined text.

R-3AJV4 in `CONTRACT/checkouts.md` requires reporting the conflict and previewing again, and does not fix the words.

Confidence: confirmed from source for the text; not run. Suggested bucket: other, because it is uncommon and the last
sentence gives the right step.

This entry came from the whole-product user-experience review.
