# Save as template from a Clone can store a numbered name as the base name

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user clones a session that lives in a managed checkout. The name `fix-clone` is taken, so the form moves on to
`fix-clone-2`. Save as template then offers `fix-clone-2` as the base name. If the user ticks it, later sessions are
named `fix-clone-2-2` instead of `fix-clone-3`.

## Details

Bucket: `other`. The name starts unticked and its row shows the exact text; the effect is an odd name.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-templates-5/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: The comment in `snapshot` says a name without a template's kind is taken "as the session
would get it", so the reading is deliberate there; no rule read accepts saving a numbered Clone default as a base.

Location: `crates/gui/farhelm-gui/src/templates/save.rs:52`

save.rs from_draft takes the name from apply.rs snapshot (160-163), which uses the raw text only when a template set the
name's kind and otherwise draft.shown_name(). For a Clone whose source repository is still chosen and whose name is
untouched, shown_name() is checkout_title(), the numbered candidate (launcher/draft.rs:1368-1372), whose base comes from
numbered_base (1383-1394: '\<title>-clone'). name_kind stays None, which the panel shows and saves as Base. R-XHRZ4: 'a
base is saved as its original text, never the numbered name', and draft.rs itself calls this value a base.

Route: Clone a managed-checkout session while the '\<title>-clone' folder exists, let the preview move the name on, Save
as template, tick Session name.

Test gap: save_as_template_keeps_the_unnumbered_base_after_the_name_moved_on covers only a base set by a template, and
a_clone_into_a_checkout_offers_no_copied_title only a different repository.

Fix: when numbered_base() is Some, offer that text instead of the shown candidate.

Confidence: confirmed from source, not run.

Possible cover: the comment in snapshot says any name without a template's kind is taken 'as the session would get it',
so the reading is deliberate there; no rule read accepts saving a numbered Clone default as a base.
