# Applying a second template gives its free session name the number the first name had reached

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

In New with a managed checkout, a template's session name `review` is taken, so the form moves on to `review-2`. The
user then applies a template named `fix`. The form shows `fix-2` with the note that `fix` is taken, and launches under
that name, although `fix` is free and was never checked.

## Details

Bucket: `other`. The name is wrong and its stated reason false, but it is shown before Launch in an open form and
nothing is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-templates-1/f8`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/templates/apply.rs:691`

The number lives in the chosen checkout, not with the name it was counted for (launcher/draft.rs:192). replay sets a
template's name with edit_name and set_template_name_kind (templates/apply.rs, end of replay). Neither resets the number
(draft.rs:1422-1432). It is reset only by a host change (:1157), typed repository text (:1324), a placement change
(:1521) and by choosing a different repository; choosing the same repository keeps it on purpose (:1341-1345).
checkout_title then builds the name from the new base and the old number (:1369-1371, via CheckoutNameSequence::name in
farhelm-proto/src/github_checkout.rs:75), and template_base reports the base as taken from the same number
(templates/checkout_name.rs:35-41). The helm previews fix-2; when that is free nothing ever tries fix. The numbering
only moves up, so if fix-2 is taken it goes on to fix-3. If the first base had used up the series at -50, the new one
starts there and one taken folder leaves a conflict.

The same carry-over happens from Clone's default name (\<title>-clone, numbered the same way, numbered_base) to a
template's base, and when the user types a name in between, since typing does not reset the number either.

Rules: R-YT3JS, 'a base name is used as-is when free, otherwise numbered -2 through -50 until a free folder is found';
R-M7QSN, a base name 'takes its first free candidate from the base'; R-DAS1X, the note says the base is taken; R-GGHZ4,
templates stack. A single batch that sets two names is not affected, since no preview runs between them.

Tests: checkout_name_tests.rs and the apply tests set one base name each; none changes the base after the number moved.

Verify by reading the lines above.

Fix: start the number over when the base changes, for example in set_template_name_kind when the resulting base differs,
or keep the base with the number.

Confidence: confirmed from source; not executed.

Possible cover: none known. The comment on CheckoutNameSequence says destination ownership stays with the caller and
'changing host or repository starts a fresh sequence'; it does not mention a changed base.
