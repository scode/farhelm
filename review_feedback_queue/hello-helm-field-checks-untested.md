# No test covers the greeting's checks on the owning helm's ID, tags and ownership fields

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm's connection greeting carries the owning helm's ID, its four-character tag and ownership revisions, and the code
refuses badly shaped or over-long ones. The test that the spec names for those checks never sends these fields. If the
checks were removed, nothing would fail.

## Details

Bucket: `other`. Test gap; the shipped checks are correct.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `proto-core-1/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-GC02T also lists `review` under enforced_by, which does not excuse the named test's gap.

Location: `crates/farhelm-proto/src/io.rs:723`

read_hello checks helm.identity.id (io.rs:530-534), helm.identity.tag (535), helm.expected_host_identity (536-542),
helm.take_over (543-545), helm_owner_refusal.tag (547-548) and owner_revision (549-553).
handshake_refuses_over_long_hello_fields (io.rs:723-787) has four cases, build_version, host_identity, auth.session_id
and auth.token, and always sends helm: None and helm_owner_refusal: None. crates/farhelm-proto/CONTRACT.md R-GC02T lists
all of these fields and names that test and handshake_accepts_ordinary_hello_field_lengths under enforced_by.
helm_hello_claim_and_refusal_are_structured (lib.rs:6260) is a serde round trip and does not call read_hello. The
supervisor ownership tests (crates/farhelm-supervisor/src/service/connection.rs:2370-2525) and
handshake_distinguishes_host_connection_probe_and_tool use only valid values. A grep over crates for the error texts
'invalid helm id' and 'invalid helm tag' finds only the code. Verify: delete lines 530-554; every listed test still
passes by reading. Fix: add cases for each of these fields to the refusal test and one inclusive-limit case to the
accepting test.

Confidence: confirmed by reading and search; tests were not run.

possible_cover: R-GC02T's enforced_by also lists 'review'.
