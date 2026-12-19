# Attachment BadReply error claims "Upload succeeded" and contradicts itself in the same sentence

Reviewed commit: 6add9ae0fa3031f713300ec3e064f2615a818e5d

## TLDR

When an attachment upload receives a malformed or pathless server reply, the terminal error strip prints a
self-contradictory message claiming both "Upload succeeded" and "couldn't confirm whether it uploaded".

## Details

Bucket: `other`. From the trailing review of
`ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Attachment BadReply error claims 'Upload succeeded' and contradicts itself with 'couldn't confirm whether it uploaded'

Reviewer record `copy-sessions-terminal-and-smoke/f2` (finding, log line 2); location:
`crates/gui/farhelm-gui/src/terminal/attachments.rs:249`.

- Reviewed commit: `6add9ae0fa3031f713300ec3e064f2615a818e5d` (verified present at pinned tip
  `9236782a9d43bff28bef935e336314d2cd6887aa`)
- Suggested bucket: other (confusing/contradictory diagnostic message; does not claim unpublished when unknown, and no
  data is lost).
- Confidence: confirmed.
- `proposed_drop`: none
- `possible_cover`: none

In `crates/gui/farhelm-gui/src/terminal/attachments.rs:249`, commit `6add9ae0fa3031f713300ec3e064f2615a818e5d` changed
`NO_PATH_TEXT` from `"The upload reply carried no usable path"` to
`"Upload succeeded, but the server didn't return a file path"`. In `failure_line` (lines 1126–1142),
`TransferError::BadReply(_)` uses `NO_PATH_TEXT` as `reason` and appends `UNKNOWN_TEXT`
(`" — couldn't confirm whether it uploaded, and no path was inserted"`, because `error.upload_outcome()` is
`UploadOutcome::Unknown`). The resulting user-visible line (also pinned in
`crates/gui/farhelm-gui/src/terminal/attachments/tests.rs:937`) is:
`"Attaching Cargo.toml failed: Upload succeeded, but the server didn't return a file path — couldn't confirm whether it uploaded, and no path was inserted"`.
Beyond contradicting itself in the same sentence, asserting "Upload succeeded" on a `BadReply` violates the neutral
unknown-outcome wording intended by `R-632BV` (and documented on `UNKNOWN_TEXT` at lines 240–242).

- Verification: Read `attachments.rs:240-250`, `1126-1142` and `attachments/tests.rs:937`.
- Fix: Change `NO_PATH_TEXT` to avoid claiming success (e.g.,
  `"The server's upload reply didn't include a usable file path"`), and update the test expectation in
  `attachments/tests.rs:937`.

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `copy-sessions-terminal-and-smoke/f2` (finding), group `copy-sessions-terminal-and-smoke`, findings log line 2
