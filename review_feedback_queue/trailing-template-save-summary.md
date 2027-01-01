# The explicit-save summary leaves out the ban on autosave and the Initial prompt newline requirement

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Following the short rule alone would allow saving a half-written template on blur or swallowing Enter in a multiline
prompt. The full rule forbids both.

## Details

Review report templates-2/f2 on 3816a07e90b17a243ecc8e0f837905cc530f80d9

CONTRACT/templates.md:94-95 replaces the explicit-only statement with two ways to save, but 531-534 separately bans
autosave and requires a line break. A field that ignores Enter in Initial prompt satisfies the stated one-line behavior
yet loses the requested paragraph break. Also preserve fresh-only and no busy retry in the summary so a held Enter
cannot retry after a refusal. Consolidate the summary to cover explicit saving only, fresh Enter and Save sharing
availability, preserved focus, and newline in Initial prompt. The current growing field at
crates/gui/farhelm-gui/src/templates/editor.rs:1880-1884 and components/text_input.rs:1647-1650 already separates
multiline input.

Suggested bucket: other, spec omission without an observed runtime failure. Confidence: confirmed by text.

Possible cover: .agents/spec-compliance-review.md Checks beyond the verdicts, Spec edits.

Proposed drop: none.
