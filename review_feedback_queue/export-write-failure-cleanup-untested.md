# No test checks that a failed configuration export removes its partial file

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Nothing goes wrong for the user today. If a later change stopped cleaning up after a configuration export that could not
be written (a full disk, a destination that cannot be replaced), a hidden file holding unencrypted credentials could
stay in the user's folder and no test would notice.

## Details

Bucket: `other`. A test gap; the shipped cleanup is correct by reading.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-client-crate-2/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-BX66A states the behavior and names this test as its enforcement; it does not cover the
gap. (crates/farhelm-helm-client/CONTRACT.md R-BX66A)

Location: `crates/farhelm-helm-client/src/transfers/tests.rs:905`.

R-BX66A (`crates/farhelm-helm-client/CONTRACT.md`) says the client writes a new mode-0600 file, syncs and renames it,
'and on any failure removes it and leaves the destination as it was', and names
`a_failed_export_leaves_the_destination_alone` as enforcement. That test's three scripts (500 answer, cut-short body,
dropped connection; `tests.rs:911-915`) all fail in `post_json_request`, `check_status` or `read_capped`, before
`export_config` calls `write_private_atomically` (`transfers.rs:775-787`). So the temporary file never exists in the
test, and its 'no temporary file' assertion cannot fail because of the writer. The cleanup branch
(`transfers.rs:828-831`) has no coverage anywhere in the crate.

Verify: delete the `remove_file` line; by source reading every test in this file still passes.

Fix: export with a full valid body to a destination that is an existing non-empty directory, so the rename fails after
the write, and assert File error, directory untouched, no leftover entry.

Confidence: confirmed from source, not executed.

Possible cover: none.
