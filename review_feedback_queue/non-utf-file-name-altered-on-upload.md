# A dropped file whose name is not valid UTF-8 is uploaded under a silently altered name

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On a Linux desktop, dropping a file whose name contains bytes that cannot be decoded uploads it under a different name
with replacement characters. Nothing says the name was changed.

## Details

Bucket: `other`. The right bytes are uploaded; only the host-side name changes, without a word.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-terminal-files-2/f4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `R-039HR` is the rule it may break, not one that accepts it. Its detail lists working
directories, checkout roots, the program and the state directory, so whether it covers a local file offered as an
attachment is for triage.

Location: `crates/gui/farhelm-gui/src/terminal/attachments.rs:858`

attach() takes path.file_name().to_string_lossy() (attachments.rs:855-859) as both the shown name and the filename
proposed to the host; Transfers::upload (crates/farhelm-helm-client/src/transfers.rs:225) reads the original path and
sends that name. No check refuses the path: utf8_path (transfers.rs:750) is applied to configuration bundles only.
R-039HR (CONTRACT/global.md) says every surface that meets a non-UTF-8 path refuses it with a clear message, and that
acting on the replaced text is not fine. The bytes uploaded are the right file's; only the host-side name is altered.

Verify: attach a PathBuf made from non-UTF-8 bytes against the fake transfers and see an upload start.

Fix: refuse such a path with a strip line, as a directory is.

Confidence: likely; the unverified premise is that R-039HR is meant to cover a local file offered as an attachment,
since its detail lists working directories, checkout roots, the program and the state directory.
