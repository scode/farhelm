# Export write failures and non-UTF-8 destination refusals report 'the file could not be read'

Reviewed commit: 6c1f41d8b10806eb9025fe2b21f57fde02d01420

## TLDR

When exporting a configuration fails because the destination cannot be written (for example permission denied, disk
full, or a non-UTF-8 path), the error message tells the user "the file could not be read" instead of that the file could
not be written or saved.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Export write failures and non-UTF-8 destination refusals report 'the file could not be read'

Reviewer record `config-bundle-http/f1` (finding, log line 1); location:
`crates/farhelm-helm-client/src/transfers.rs:125`.

Reviewed commit: 6c1f41d8b10806eb9025fe2b21f57fde02d01420 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: When exporting a configuration fails because the destination cannot be written (for
example permission denied, disk full, or a non-UTF-8 path), the error message tells the user "the file could not be
read" instead of that the file could not be written or saved. Details: In `crates/farhelm-helm-client/src/transfers.rs`
(lines 120-126 at `eb65f30ac97ace103892d916d4adaabb1ef9858b`), `TransferError::File(String)` has the `thiserror` Display
string `#[error("the file could not be read: {0}")]` inherited from upload-only callers. Commit `6c1f41d8` reused
`TransferError::File` for `export_config` write errors (`write_private_atomically` at
`crates/farhelm-helm-client/src/transfers.rs:777-781`) and for non-UTF-8 paths in `utf8_path`
(`crates/farhelm-helm-client/src/transfers.rs:747-754`). The Settings UI renders `TransferError::File` via
`other.to_string()` in `crates/gui/farhelm-gui/src/settings/transfer.rs:681-691`, producing misleading text such as "the
file could not be read: Permission denied (os error 13)" or "the file could not be read: the path ... is not valid
UTF-8..." during an export save. Fix: either give `TransferError::File` neutral wording (e.g. `"{0}"` with read/write
context supplied at the call sites, or a separate `WriteFile(String)` / `LocalPath(String)` variant) so export write
failures and non-UTF-8 paths describe the actual operation. Verify by checking `TransferError::File(...).to_string()`
for `export_config` failing on a read-only directory or non-UTF-8 path.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `config-bundle-http/f1` (finding), group `config-bundle-http`, findings log line 1

Extended from the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-client-crate-2/f6`.

### Tests, and a limit on the fix (at `4e37eb7dfda23b360aa77897bab84c00336c7631`)

The defect is still present: `export_config` maps every failure of `write_private_atomically` to `TransferError::File`
(`crates/farhelm-helm-client/src/transfers.rs:784-787`), whose Display is fixed at `:128`, and Settings puts "Not
exported: " before it (`crates/gui/farhelm-gui/src/settings/transfer.rs:357`, `reason()` at `:718-728`). A full disk
therefore reads "Not exported: the file could not be read: No space left on device (os error 28)". `R-0GZCQ`
(`CONTRACT/global.md`) asks for "a concrete, actionable error".

No test pins the wording. The one Settings test that fails an export,
`a_failed_export_that_stops_a_close_is_scrolled_into_view`
(`crates/gui/farhelm-gui/src/settings/transfer_tests.rs:520`), answers `TransferError::Lost` and never checks the line's
text. In the client, `a_failed_export_leaves_the_destination_alone`
(`crates/farhelm-helm-client/src/transfers/tests.rs:905`) never reaches the writer.

Do not simply reword the shared variant. The attachment tests pin "the file could not be read: Permission denied"
(`crates/gui/farhelm-gui/src/terminal/attachments/tests.rs:1130`), which is right for an upload. Use a separate variant
or wording for a destination that could not be written, with a Settings test on the line's text.
