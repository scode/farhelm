# Four Linux uninstall tests cannot fail for part of what they claim

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Nothing goes wrong for a user today. Tests listed as proof that Linux uninstall accepts only the user's own regular
files, and only a small well-formed record, would keep passing if parts of those checks were removed.

## Details

Bucket: `other`. Test gaps; the production checks are present and correct as read.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `installation-2/f4`. Source and contract analysis only, unless the text says
otherwise.

All in `crates/farhelm/src/uninstall/ownership.rs`:

1. `symlink_and_nonregular_paths_refuse` (597), second half: replaces `<install>/farhelm` with a symlink to
   `<root>/outside` and asserts only `is_err()`. `current_exe` is that path, so `inspect_flat` canonicalizes it and
   fails the basename check (112-124) before reading a record or payload. `open_regular`'s no-follow refusal is not
   reached for the payload.
2. `nonregular_record_and_payload_refuse_without_reading` (664): despite its name it loops over `[FLAT_RECORD]` only
   (665), so no payload case runs. With the first gap, no Linux test shows that a FIFO, folder or link in place of the
   program is refused by type.
3. `malformed_truncated_and_oversized_records_refuse` (541): the oversized record (547) is all "x" with no NUL and the
   assertion is `is_err()`. With both size checks in `read_record` removed it would still be refused as "not the
   expected NUL-terminated field layout". `R-K6457` (`CONTRACT/install-local.md:476`) cites this test.
4. `foreign_uid_classifier_refuses_a_real_record` (618): the injected classifier makes every file foreign and the
   assertion matches only "effective user". If the owner check on the record were lost, the program's own check in
   `verify_payload` would give the same text. The macOS counterpart `a_foreign_owner_refuses` (`app.rs`) marks one inode
   and asserts the path, which is the shape needed here.

`R-FNGF0` (`crates/farhelm/src/uninstall/CONTRACT.md:102`) cites the first and the fourth. In production the payload is
the canonicalized executable, so a symlinked payload cannot normally get past the earlier step; the type check guards a
replacement during inspection.

Fix: assert the refusal's reason and path. Give the third test a well-formed four-field record padded past the limit.
Mark one inode in the fourth. In the second, test the payload through `verify_payload` directly or drop it from the
name.

Confidence: confirmed from source.
