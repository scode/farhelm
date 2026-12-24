# While a credential is being deleted, the editor's footer says "Saving…"

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Press Delete on a saved credential and the footer says "Saving…" until the helm answers, the opposite of what you asked.
Screen readers hear the same word.

## Details

Bucket: `other`. Wrong words for a short time, with no effect on data.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-settings-env-1/f5`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/settings/credentials/editor.rs:411`.

Editor::footer draws the credential-saving line whenever busy (editor.rs, the busy.then block after 'let outcome'), with
both the visible text and the accessible name fixed to 'Saving…'; busy covers deleting as well as saving.

Verify by reading Editor::busy and that block.

Fix: word the line from deleting ('Deleting…').

Confidence: confirmed from source, not observed running.
