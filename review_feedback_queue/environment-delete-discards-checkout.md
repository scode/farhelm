# Deleting one session of an environment removes its checkout for good, and the question does not say it skips the trash

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Deleting one session of a sandbox or container that keeps running removes that session's checkout without a trash copy.
The question the user confirms says that the checkout is deleted.

## Details

Bucket: `highest`. Uncertain. A checkout with uncommitted work is removed for good. The contract asks for this and the
user confirms that the checkout is deleted, but nothing says that it skips the trash, which an ordinary Delete uses. If
the confirmation is judged clear enough, this is a wording matter for `other`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-handlers-1/l4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Possible cover, judged insufficient. (CONTRACT/environments-sandbox-sessions.md, "R-NZZMZ:
A Delete that is not the last")

handle_delete_session_or_seal passes CheckoutDisposition::Discard when other sessions remain;
crates/farhelm-supervisor/src/service/teardown.rs:826-835 keeps a checkout another retained session still references.
The question, which is never skipped, says 'Delete this session and its checkout? Running processes will stop and
terminal tabs will close (if another session uses the same checkout, the files stay).'
(crates/gui/farhelm-gui/src/environment_ui.rs:1301-1312), so the user is told.

Confidence: confirmed as behavior, not as a defect.

Possible cover: R-NZZMZ, R-S3E58.

Added when recorded: this was first proposed as covered by R-NZZMZ. An independent check found that the rule specifies
the behavior but does not say why the trash is skipped, and that the question never says so, while the ordinary Delete
promises that the folder moves to the trash. The fix may be one sentence of reason in the rule, or clearer wording in
the question.
