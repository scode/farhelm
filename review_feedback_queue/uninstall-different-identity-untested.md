# No test has uninstall's fresh check reach a machine with a different identity on a connected host

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Before removing Farhelm from a connected host, the app dials again and must reach the same machine whose sessions it
just checked. The code does this today, but no test has a different machine answer with its own identity, so losing that
part of the check would go unnoticed.

## Details

Bucket: `other`. Test strength only; the shipped code behaves as intended today.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-provisioning-5/f4`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/provisioning.rs:9182`

R-G0382 (`crates/farhelm-helm/src/provisioning/CONTRACT.md:1027`) requires the fresh probe to report exactly the
recorded identity. The check is `host_identity != row.host_identity`
(`crates/farhelm-helm/src/provisioning/service.rs:2506-2508`). Tests that reach it cover two of the three mismatches:

- recorded, none reported: `uninstall_refuses_an_unverified_peer_and_a_foreign_unit` (`provisioning.rs:9182-9196`);
- none recorded, one reported: `uninstall_refuses_an_identity_reported_for_a_host_with_none_on_record` (9227).

Both recorded and reported but different is not covered. The rule cites
`uninstall_refuses_a_host_with_an_identity_problem` (8987), but that host is already in the frozen `IdentityMismatch`
state, so planning takes the disconnected arm and refuses through `unusable_host` (`service.rs:2547` area) before any
probe. The reviewer checked every place in `provisioning.rs` that sets a probe identity; none in an uninstall test sets
a second non-empty value against a recorded one. Replacing the comparison with one that only checks whether both sides
have an identity would leave these tests green.

Verify by reading; not executed.

Fix: add a case to the 9182 test with a different reported identity, at planning and at confirmation, asserting no host
action; cite that test from R-G0382.

Confidence: confirmed from source.
