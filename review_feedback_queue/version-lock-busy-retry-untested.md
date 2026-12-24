# The test of the version lock's busy case only exercises other cases

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Nobody using Farhelm sees this directly. The test that says it covers a Farhelm starting while an uninstall or update
holds its version does not exercise that case, so a regression there could slip through.

## Details

Bucket: `other`. A test gap only; the started program's own lock attempt limits the harm of a regression.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `installation-2/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-supervisor/src/version_lock.rs:426-438`,
`the_helper_asks_for_a_retry_when_the_version_is_gone`.

The doc comment says the helper reports retry "when an exclusive holder does not let go in time; both make the forwarder
pick a version again". The body only renames the folder away and passes fd -1. The `Shared::Busy` arm of `run_helper`
(line 309) is never reached.

No other test checks it. `crates/farhelm/tests/version_lock_forwarder.rs` runs the real helper only on a free version
(`the_real_helpers_claim_outlives_the_helper_process`). Its one exclusive-hold run through the forwarder
(`the_forwarder_keeps_a_custom_report_quiet_during_an_exclusive_version_hold`) uses the reporter, which exits 0 silently
either way. `scripts/test-install-sh.sh:1221-1240` uses a stub helper with a chosen exit status and says the real lock
is tested on the Rust side.

Mapping `Busy` to 69, which makes the forwarder start the version unlocked (`R-7340V`), would keep these tests green.
The started program's own lock attempt would still refuse, which limits the harm.

Fix: hold the program exclusively through a second open file and assert `HELPER_RETRY`, with an injectable wait, or drop
the claim.

Confidence: confirmed for the Rust tests.
