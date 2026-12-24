# The test for an unreadable cached program never reaches the read it claims to cover

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

No direct harm to users today. The rule that a damaged cached download is thrown away and fetched again, instead of
blocking every later setup and update of that kind of host, is not protected by the test written for it.

## Details

Bucket: `other`. Test strength only; the shipped code behaves as intended today.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-payloads-1/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/provisioning/release_payloads.rs:2943`

`an_unhashable_cached_binary_is_discarded_and_refetched` (`release_payloads.rs:2943`) says it plants a directory at
`<asset>.bin` because 'opening it succeeds, reading it does not', standing in for changed permissions, an ACL or a
damaged filesystem. `cached_binary_matches` now first requires a regular file through `symlink_metadata`, so the
directory is refused there and `sha256_file` is never called. The branch the test names is the last line of
`cached_binary_matches`, `sha256_file(&binary).is_ok_and(...)`. If that were changed to propagate the I/O error, this
test and `a_cached_binary_that_is_not_a_regular_file_is_discarded` (:3659) would both still pass, and no other test
found in this file gives it an unreadable regular file.

How to verify: read `cached_binary_matches` beside the test.

Fix: plant a regular file with mode 0 (skipping as root, as `remove_if_present_reports_a_removal_it_could_not_perform`
does).

Confidence: confirmed from source.
