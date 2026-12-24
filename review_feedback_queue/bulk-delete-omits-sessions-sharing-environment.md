# Bulk Delete names only one of several marked sessions that share an unreachable sandbox

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A user marks several sessions in one sandbox or container that Farhelm can't reach, and presses Delete. The question
lists only the first of them, although all are destroyed along with the whole sandbox. The others' names and statuses
are missing, so the user can't see that one of them is, say, still working. The warning that everything in the sandbox
goes is shown.

## Details

Bucket: `other`. The question does say that the entire sandbox or container and all its sessions will be destroyed, and
the user marked these sessions. What is missing is which marked sessions those are and what they are doing. If triage
finds that the consent is incomplete without them, this is highest.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-bulk-1/c1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-FMMJV says the whole-resource Delete is named 'including when several marked sessions
share it; that Delete runs once per resource', and R-F6ZZ7 says 'the modal says which rows are which'. Both limit how
often the Delete runs, not how many rows are shown, and both speak of rows in the plural. Neither accepts leaving a
marked session out. The scope destroyed is covered: the warning says that the entire sandbox and all its sessions go.
(CONTRACT/destructive-consent.md R-FMMJV; CONTRACT/environments-sandbox-sessions.md R-F6ZZ7)

Location: `crates/gui/farhelm-gui/src/session_list/bulk.rs:1580`

`drawn` drops the second and later targets of one environment's whole Delete, and `Rows::render` draws only what is
left. All targets are still in the batch: the first one's Delete destroys the environment, and the marks of all are
cleared.

Why it is wrong: R-MVW5B (`CONTRACT/destructive-consent.md`) says 'The bulk question lists one row per target with
status, name, full host and what the action will do'. The omitted sessions have no row, and nothing on the question
gives a count or says that some are not listed. The confirming button's help says 'Delete all listed sessions, along
with any sandboxes or containers marked for full deletion and everything inside them' (`bulk.rs:1553`), which doesn't
fit a list that leaves some out.

What the question does say, which limits the harm:

- The title is 'Delete marked sessions and whole environments?' and the answer is 'Delete sessions and environments'.
- The remaining row says for a sandbox that 'deleting now will permanently remove the entire sandbox — all sessions
  (including any started while disconnected), processes, files, unpushed changes, and snapshots'
  (`whole_delete_warning`, `crates/gui/farhelm-gui/src/environment_ui.rs:1341-1356`). Containers have the same warning
  without the snapshots.
- Its host line names the environment, and focus starts on Cancel.

The test `an_unconnected_environments_marked_sessions_share_one_whole_delete`
(`crates/gui/farhelm-gui/src/session_list/bulk_tests.rs`, about 2154-2197) marks sessions a and b and asserts that only
a has a row ('one row for the one Delete'). It is cited as enforcing both R-FMMJV and R-F6ZZ7, so it pins the omission
against R-MVW5B.

How to verify: that test shows it as written.

Fix: draw a row for every target. The first row of an environment can carry the full warning, and the others can say
that they go with the same sandbox or container. Then change the test to expect both rows. If one row is preferred, name
the other marked sessions in it with their statuses, and write the exception into R-MVW5B.

Confidence: confirmed from source and from the test's assertion; the test was not run.
