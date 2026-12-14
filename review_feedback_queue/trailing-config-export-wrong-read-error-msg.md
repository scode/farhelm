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
