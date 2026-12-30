# Records tool trim_log re-reads disk instead of HEAD and rolls back without checking if MAIN moved

Reviewed commit: b104ebf559ce63a6a27cb9fff9f7cbd74537a04f

## TLDR

When the maintainer records tool trims an agent log, a concurrent write arriving right after the pre-trim check can slip
past the check because the tool re-reads the file from disk instead of the pushed commit, and a failed trim push can
restore the pre-trim log even if syncing during that push already moved local `MAIN` to a newer commit.

## Details

1. In `xtask/src/records/clone.rs:868-899` (`SlotClone::trim_log`), the code verifies `self.matches(&head, &path)?` and
   then reads `let whole = fs::read(&file)?`, later re-checking `if fs::read(&file)? != whole` before
   `fs::rename(&scratch, &file)`. Because `whole` is read from the working tree rather than from `head:path` (or
   verified against `head`'s blob hash), any edit made to `log.md` between `self.matches` and `fs::read(&file)` becomes
   part of `whole`, passes the second `!= whole` check, and gets trimmed. For an append at the tail, the trim note
   falsely claims the pre-trim log matches commit `head` (even though `head` lacks the new entry); for an edit above the
   cut point, the unpushed edit is dropped from `log.md` (remaining only locally in `.git/records-trimmed/`) despite the
   invariant that nothing is dropped unless the remote already has it.
2. In `xtask/src/records/clone.rs:903-918`, when `self.push(&[directory.to_string()], &message, slot, host)` fails and
   `fs::read(&file)? == short.as_bytes()`, `trim_log` unconditionally runs `fs::rename(&saved, &file)?` and reports "it
   is whole again". If `self.push`'s internal `self.sync` (`xtask/src/records/clone.rs:550-630`) advanced `MAIN` to a
   newer commit touching `log.md` before `send` failed, restoring `saved` leaves the older `whole` bytes as a dirty
   local edit on top of the newer `MAIN`.

To verify: trace `self.matches` -> `fs::read(&file)` -> `fs::read(&file) != whole` and the `self.push` failure branch in
`xtask/src/records/clone.rs:868-918` against `SlotClone::sync` (`xtask/src/records/clone.rs:550-630`).

Fix: read `whole` directly from commit `head` (`git cat-file blob {head}:{path}` or equivalent, or verify `whole`'s blob
hash equals `head:path`) so the post-hard-link check `fs::read(&file) == whole` proves the on-disk file still matches
`head` byte for byte. On trim-push failure, verify `self.resolve(MAIN)? == Some(head)` before restoring `saved` as a
clean rollback.

- **Suggested bucket**: `other` (confined to maintainer/executor records tooling in `xtask/src/records`, requires a
  narrow concurrent-write race, and retains the pre-trim log in `.git/records-trimmed/` and remote git history).
- **Confidence**: confirmed (source inspection at `714c95a7238ddf6eb66c5f2e0f8ae7cdb13da44b`).
- **Possible cover**: none.
- **Provenance**: trailing code review (`9fd21953..714c95a7`, `agent-cli-and-records/f1`).
