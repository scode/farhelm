# The test for clearing abandoned downloads would pass if the sweep ignored .part files

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

No direct harm to users today. A future change could stop clearing interrupted downloads from the app's data folder and
the tests would not notice.

## Details

Bucket: `other`. Test strength only; the shipped code behaves as intended today.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-payloads-1/c2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/provisioning/release_payloads.rs:2970`

`abandoned_staging_files_are_removed_on_first_use` (`release_payloads.rs:2970`) plants `<asset>.part`,
`<asset>.bin.part` and .tmpAbCdEf, then requests the same asset. That request itself truncates and renames
`<asset>.part` (:740, :794) and replaces and renames `<asset>.bin.part`
(`crates/farhelm-helm/src/provisioning/payloads.rs:680-683`, `release_payloads.rs:848`). With the .part rule in
housekeeping (:1113) removed, both would still be gone; only the .tmp file tests the sweep.

Fix: plant the .part files of a different target.

Confidence: confirmed from source.
