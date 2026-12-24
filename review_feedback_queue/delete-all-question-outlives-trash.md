# Trash's Delete all question stays open after everything it names is gone

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the trash empties while the 'Delete all' question is open, the question stays, asking to delete checkouts that no
longer exist, next to the line saying the trash is empty. Confirming it then leaves messages saying those checkouts
could not be deleted, which cannot be cleared.

## Details

Bucket: `other`. A stale question and false failure messages; the frozen IDs are already gone, so nothing the user kept
is deleted.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-misc-3/l4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-HYK37 and R-3Q9K1 freeze the IDs, but neither says the question outlives them.

Location: `crates/gui/farhelm-gui/src/trash/dialog.rs:551`.

`render` works out `subject_gone` from `asked.host`, which is None for the footer's Delete all
(`trash/dialog.rs:551-570`), so only a host's own question is released when its host settles empty. The global question
keeps its frozen batches. R-2805S (`CONTRACT/keyboard-focus.md`): each confirmation goes away 'when the thing it is
about is gone'. On confirmation `delete_batches` (`trash.rs`) checks only busy work, the registry and the connections,
so the old IDs go out. The host answers each with 'no recorded archive with this id; nothing was touched'
(`crates/farhelm-supervisor/src/checkout_trash.rs:682-686`), which `record_outcome` keeps as a refusal; no later delete
can name an unlisted ID, so nothing clears it. Routes: another client empties the trash while the question is open; or,
in one window, the user confirms Delete all, reopens the Trash while folders are still being removed, asks again (Delete
all includes rows already being removed) and the removals finish under the question. Fix: also release the global
question when none of its frozen IDs is still listed on a settled host. Verify: read the lines named;
`a_host_question_releases_trash_when_its_targets_are_gone` covers host questions only, and
`delete_all_sends_one_frozen_delete_per_reachable_host` keeps the targets listed.

Confidence: confirmed from source; not observed running.

Commit 9d7ceb285 fixed the host's own question and did not mention the global one.

Possible cover: R-HYK37 and R-3Q9K1 freeze the IDs, but neither says the question outlives them.
