# Trash confirmation opens with a dangling "Also try to delete..." when only unchecked entries exist

Reviewed commit: 6add9ae0fa3031f713300ec3e064f2615a818e5d

## TLDR

When deleting trashed checkouts on hosts that have only unchecked entries and zero normal trashed checkouts, the
confirmation prompt opens with a dangling "Also try to delete N unchecked entries..." even though nothing precedes it.

## Details

Bucket: `other`. From the trailing review of
`ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Trash confirmation starts with 'Also try to delete...' when only unchecked entries are present

Reviewer record `copy-sessions-terminal-and-smoke/f5` (finding, log line 5); location:
`crates/gui/farhelm-gui/src/trash/listing.rs:274`.

- Reviewed commit: `6add9ae0fa3031f713300ec3e064f2615a818e5d` (verified present at pinned tip
  `9236782a9d43bff28bef935e336314d2cd6887aa`)
- Suggested bucket: other (minor phrasing glitch in a confirmation prompt; destructive meaning remains clear).
- Confidence: confirmed.
- `proposed_drop`: none
- `possible_cover`: none

In `crates/gui/farhelm-gui/src/trash/listing.rs:268-277` (`confirmation_text`), commit
`6add9ae0fa3031f713300ec3e064f2615a818e5d` changed `"Attempt cleanup of {unchecked} unchecked {noun} on "` to
`"Also try to delete {unchecked} unchecked {noun} on "` unconditionally. When `count == 0` and `unchecked > 0`, the
`if count > 0` block (lines 250–267) pushes nothing, so `"Also try to delete ..."` becomes the very first line of the
confirmation prompt (as pinned in `crates/gui/farhelm-gui/src/trash/listing/tests.rs:320`:
`"Also try to delete 2 unchecked entries on this machine."`).

- Verification: Read `crates/gui/farhelm-gui/src/trash/listing.rs:250-285` and
  `crates/gui/farhelm-gui/src/trash/listing/tests.rs:314-323`.
- Fix: Use `"Also try to delete"` only when `count > 0`, and `"Try to delete"` (or `"Attempt to delete"`) when
  `count == 0`.

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `copy-sessions-terminal-and-smoke/f5` (finding), group `copy-sessions-terminal-and-smoke`, findings log line 5
