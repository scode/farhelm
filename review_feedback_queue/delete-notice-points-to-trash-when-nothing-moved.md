# Delete's not-archived notice says the checkout may be in the trash when nothing was moved

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When Farhelm cannot archive a deleted session's checkout because of a problem with the trash folder itself, it moves
nothing. The notice still says the folder may be in the archive folder. The user is sent to look in a place where the
checkout cannot be.

## Details

Bucket: `other`. A wrong location hint in a notice whose reason and first path are right. Nothing is lost. It does not
match the diagnostics filter, because the trigger is a lasting setup (a symlinked or uncreatable trash folder), not a
rare timing.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `checkouts-1/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: CONTRACT/sessions-delete.md R-74JV4 lets the notice name the archive destination only
'After a failed move'. Here no move was attempted, so the rule does not accept the text.

archive_move_with_effects makes these refusals before persist_journal and before any rename: overlap refusals
(working_copies.rs:1703-1704), a root mismatch (1705), IdentityMismatch (1714), every ensure_archive_root failure (1720:
ArchiveRootSymlink, ArchiveRootNotDirectory, a legacy migration refusal, EACCES or EROFS from creating .farhelm-trash)
and ArchiveRootForeignDevice (1722). rename_refused (teardown.rs:185-194) classifies only RenameRefused and
CreationTimeUnconfirmed as having moved nothing. Every other error reaches teardown.rs:1273-1276, which sets
may_have_moved to Some(current_archive_destination). No destination is journaled, so that is Some(None), and
teardown.rs:886-888 prints 'may be there or in its root's archive folder'. The ArchiveSkipped doc (teardown.rs:168-174)
says None means nothing was moved and Some means a rename was attempted or journaled. Routes: the user made
.farhelm-trash a symlink to a bigger disk; or the checkout root became unwritable before its first archive, so
.farhelm-trash cannot be created. With an unwritable root the notice depends on whether the trash folder already exists:
if it does, the refused rename correctly reports 'stays where it is'.

Test gap: `teardown.rs`, a_refused_archive_rename_leaves_the_checkout_with_a_notice gives exactly this harm as its
reason ('would send the user looking for a folder that was never moved') but creates the archive folder first, so it
covers only the rename refusal.

Verify: repeat that test without creating the archive folder and with the root itself read-only, or with .farhelm-trash
as a symlink.

Fix: treat an error as 'may have moved' only when the registry row is archive_pending after the failure, instead of
listing refusal variants. The reason text in the notice is already correct.

Confidence: confirmed by source, not executed.

Possible cover: CONTRACT/sessions-delete.md R-74JV4 allows naming the archive destination 'After a failed move'; it does
not accept this case.
