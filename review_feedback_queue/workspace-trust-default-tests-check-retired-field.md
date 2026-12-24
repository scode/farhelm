# Two tests that a reply or Replace cannot make workspace trust a default check a retired field

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A test says it protects against a compromised machine turning on workspace trust as the default for later launches. It
checks a field that is always unset now, so that half cannot fail and a regression would go unnoticed. A second test for
Replace has the same dead check.

## Details

Bucket: `other`. Test-only gap; no shipped route by which a reply changes the current trust settings was found (not
searched for exhaustively).

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-sessions-3/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/sessions_tests.rs:1964`

`remembered_defaults_follow_the_submitted_launch_not_the_reply` (`sessions_tests.rs:1886-1990`) documents that a reply
claiming 'yolo' with workspace trust must move neither default. The trust half is
`assert_ne!(preferences.get("remembered_workspace_trust"), Some(&json!(true)))` at 1964-1968. That wire field is
retired: `store.rs:7139` always reads it as None, PreferencePatch documents it as 'Retired field accepted for older
clients and deliberately ignored' (`store.rs:2225-2231`), and `farhelm-proto/src/ui_channel.rs:892-896` says 'Reads are
always unset ... trust now comes from managed-checkout Settings' and skips it when None. So the key is always absent and
the assertion holds whatever a create records. The permission half (`remembered_permissions`) is live and can fail.

How to verify: read those three places.

Fix: assert on the state that supplies trust defaults now (the managed-checkout trust settings, e.g.
`resolve_checkout_config`'s trust flags) being unchanged after the reply, or drop the trust claim from the test and its
doc.

A second test makes the same dead check at `sessions_tests.rs:4815-4819` ('a plain Replace must not remember the listed
row's workspace trust'). Its permission half and its launch-history check are live. Fix both together.

Confidence: confirmed that the assertion cannot fail.
