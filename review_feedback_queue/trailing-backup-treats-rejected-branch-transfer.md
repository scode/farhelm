# Backup treats a rejected new branch as a transfer failure and omits its ref update report

Reviewed commit: 9b0a07a504707ce05dbde48df6494da40ee01b80

## TLDR

If the backup cannot create a branch after fetching it, the maintainer loses the update line showing which commit failed
to install.

## Details

Review agent-5/l10 at 9b0a07a504707ce05dbde48df6494da40ee01b80

Confirmed that the fallback omits stdout. xtask/src/records/backup.rs:141-152 uses refused_updates to detect local
failures. At :165-171 this iterator deliberately skips a zero old ID for ancestry checks. The fixture at :369-382
includes just such a refused new branch. With that as the only refusal the transfer report receives only attempts, which
carry stderr but no porcelain stdout (git.rs:335-346, remote.rs:255-260). The previous error included both. Use all
refused updates for the local error branch and filter new refs only for the rewrite check. Check the existing
refused-new fixture without a refused existing branch.

Suggested bucket: other, diagnostic regression only. Confidence: confirmed by source.

Possible coverage: none. Independent of l9 and occurs even on the first attempt.
