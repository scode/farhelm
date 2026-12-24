# Deleting a saved credential takes one click, with no question and no way back

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

In Settings, Credentials, open a saved GitHub or endpoint token that nothing uses at the moment and press Delete: it is
removed at once and for good. Delete sits next to Cancel and Save. Farhelm never shows a saved token again, and GitHub
never shows an issued one twice, so a slip costs you the credential.

## Details

Bucket: `highest`. An ordinary click in shipped code destroys the only copy Farhelm has of a stored credential.
Uncertain: the user did press Delete, only unused credentials can be deleted, and no rule requires a question.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-settings-env-1/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-RW2E7 (CONTRACT/environments-credentials.md) lists Delete among the editor's controls
without mentioning a question; it accepts nothing. The code comment 'No question, as in the old editor' is not a
recorded decision.

Location: `crates/gui/farhelm-gui/src/settings/credentials/editor.rs:255`.

Editor::footer wires 'credential-delete' straight to Editor::delete (editor.rs:335-361), which sends DELETE
/api/credentials/\<name> at once (editor.rs:255-306); its doc comment says 'No question, as in the old editor'
(editor.rs:252-254). Delete, Cancel and Save are adjacent in one right-justified row (editor.rs:386-393). The row is
disabled only while a recipe or SSH host uses the credential. The sibling editors in the same footer slot ask first:
recipes (R-TCEW9, 'Recipe Delete confirms in the pinned footer') and custom agents
(crates/gui/farhelm-gui/src/settings/custom_agents.rs:3, 537-575), as do the container and sandbox leftover lists. The
catalog secret is write-only (R-4G1V6), so nothing in the app can recover it.

Verify: read the click handler; crates/gui/farhelm-gui/src/settings/credential_tests.rs drives the delete with a single
press.

A fix: ask through prompt::ask_inline in the pinned footer, frozen on the credential's name, as custom agents do
(R-T2QB1 already describes how such a footer question interacts with a close).

R-MSEN9 (CONTRACT/destructive-consent.md) lists the destructive confirmations it covers (Stop, Delete, Restart, Replace,
tab Close, trash deletion, configuration import) and does not mention a saved credential, and no rule there exempts one
or accepts an unasked deletion. The spec is therefore silent: this is not a breach of a written rule, but the loss of
the credential cannot be undone. R-T2QB1 (CONTRACT/settings-and-preferences.md) shows the pattern a fix would follow: a
form's own Delete confirmation in its pinned footer.

No recorded decision that accepts an unconfirmed credential Delete was found. Searched: the helm credentials spec
(R-K187S only refuses deletion while a recipe or host references the credential), spec-lore/ledger (conflicts.jsonl,
old-index.jsonl: no credential line mentioning delete, confirm or editor), spec-lore/HISTORY.md:1674 (R-8C32M, R-CQFT2:
Delete unavailable while in use), spec-lore/frozen/SPEC.md:2830-2841 (the editor's controls, Delete unavailable while a
recipe uses it), spec-lore/frozen/SPEC_impl.md:6655 (the editor waits for Delete),
docs/gpui/parity/settings-and-hosts.md (the port's Delete tests; no word on a question). The only statement is the
code's own doc, editor.rs:252-254, 'No question, as in the old editor': it records that the behavior was carried over,
not that anyone accepted the loss.

Confidence: confirmed from source for the behavior; whether it is intended is a product judgment.

Possible cover: docs/gpui/parity/settings-and-hosts.md 'Credentials' deviations do not mention it; R-RW2E7 lists Delete
without a confirmation but does not accept its absence; the only statement is the code comment 'No question, as in the
old editor'.
