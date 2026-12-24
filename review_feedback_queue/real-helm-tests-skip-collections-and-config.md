# Tests against a real helm skip three pushed lists and all configuration transfers

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Nothing goes wrong for the user today. The tests meant to catch the app and its helm disagreeing do not look at SSH
sign-in questions, SSH sign-in results, custom agents, or configuration export and import, while their descriptions say
they cover everything.

## Details

Bucket: `other`. A test gap, partly covered by tests on the helm side.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-client-crate-2/f4`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm-client/tests/real_helm.rs:188`.

1. `a_command_s_changes_are_applied_before_its_reply_resolves` says 'all ten pushed collections arrive on open' and
   checks ten. The Collection enum (`crates/farhelm-proto/src/ui_channel.rs:353-394`) has 13; SshQuestions,
   SshSignInCompletions and CustomAgents are missing, and R-SHJD9 (`crates/farhelm-helm/src/ui_channel/CONTRACT.md`)
   lists them as pushed. If the opening snapshot lost one of them this test stays green.

2. The module doc of `crates/farhelm-helm-client/src/transfers/tests.rs:3-7` says the real routes' paths, credential
   check and request decoding are pinned in `tests/real_helm.rs`.
   `transfers_reach_the_helms_routes_with_the_device_credential` calls only stat, download, `download_bytes` and upload.
   `export_config`, `inspect_config_import` and `import_config` have never run against a real helm from this client,
   although unlike the file routes they need no supervisor, so a full export, inspect and import round trip is possible
   there.

Mitigation: the helm's own tests check every collection in the snapshot (`ui_channel_tests.rs:1589-1633`,
`the_snapshot_on_open_holds_every_collection_as_served`) and call the configuration routes directly
(`config_routes_tests.rs`), and both sides share proto types, so the unpinned part is the client and helm together.

Verify: compare the list at `real_helm.rs:200-211` with the enum; search `real_helm.rs` for 'config'.

Fix: add the three collections, ideally through an exhaustive match so a new variant fails to compile, and one
round-trip test for the configuration transfers.

Confidence: confirmed from source.

Possible cover: none.
