# The test for taking over a host from Add host never checks that a takeover is requested

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

No default test would notice if confirming Take over in Add host stopped taking the host over. The user would confirm,
the host would appear in the list, and it would still belong to the other Farhelm.

## Details

Bucket: `other`. No wrong behavior today; this is a test gap.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-provisioning-4/f5`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/provisioning.rs:5870`

`takeover_discovery_waits_for_one_user_confirmation` confirms the offer and then checks the reply, the stored
destination and program path, and that the offer works once. It does not check that the connection was authorized to
take over. That authorization is one call in register (`crates/farhelm-helm/src/provisioning/service.rs:1614-1616`,
`take_over_discovered`), which hands the confirmed identity and owner revision to the host's connection
(`crates/farhelm-helm/src/manager.rs:1358-1383`, 3763-3777). Dropping the call, or passing a wrong owner revision,
leaves every assertion true. The connection's check compares only the identity.

Other coverage: R-T95MM (`CONTRACT/hosts-connection.md:520-528`) cites this test, a supervisor-side test and a GUI test
that ends at the request. The manager's takeover test (`manager.rs:12213`) uses `take_over`, the Hosts row's entry
point. A search for `confirm_takeover` and `take_over_discovered` found one other caller in tests, the opt-in real-Mac
test (`crates/farhelm-helm/src/provisioning/tests/macos_real_tests.rs:744`).

The shipped code is correct as read; this is a test gap only.

Fix: script an owned supervisor for the new host in the fleet fixture and assert that its next hello asks to take over
with the confirmed owner revision, or that the host ends up Connected.

Confidence: confirmed.
