# New fallback can publish into a non-UTF-8 Downloads directory without the required refusal

Reviewed commit: 64b6652811919c47742556f6dd470fdc44ee219e

## TLDR

On Linux a download to an unsupported folder can succeed with an inaccurate path in the app instead of explaining why
the folder is unsupported.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `download-1/l10` at `crates/farhelm-helm/src/downloads.rs:398-403`.

CONTRACT/global.md:78-79,307-315 R-039HR requires every surface to refuse invalid UTF-8 paths.
crates/farhelm-desktop/src/lib.rs:724 injects dirs 6.0.0's download_dir, whose Linux implementation (src/lin.rs:21,
dirs-sys 0.5.0 src/xdg_user_dirs.rs:18-20,74-84) reads the XDG directory as bytes into OsString.
crates/farhelm-helm/src/lib.rs:1672 passes it unchanged. downloads.rs:317-332,398-403 and
crates/farhelm-common/src/files.rs:829-845 now permit a save even when the directory refuses hard links but accepts
reservation and rename. Previously that link failure stopped publication. The returned path uses replacement characters
at downloads.rs:197. Display substitution alone is allowed, the missing refusal is the defect. Check directory.to_str
before staging and return a clear path-specific refusal. The missing check on hard-link drives predates the group.

Suggested bucket: other, unsupported configuration with misleading result.

Confidence: confirmed by source, conditional on a byte-preserving Linux filesystem and a link refusal.

Possible cover: upload-1/l19 covers a different path, the upload source.

Proposed drop: none
