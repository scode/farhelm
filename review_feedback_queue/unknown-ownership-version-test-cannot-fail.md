# The test that an unknown ownership version is never offered Restart cannot fail

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A safety rule says a session whose saved conversation carries an ownership marker this Farhelm does not understand must
keep its data but not offer Restart. The test named as that rule's enforcement passes even if the rule is removed, so a
regression that offers Restart for such sessions would not be caught at the session level. No user harm exists today.

## Details

Bucket: `other`. A test gap with no current product defect.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-core-6/f1`. Source and contract analysis only, unless the text says
otherwise.

an_unknown_provenance_version_is_preserved_with_no_resume (`crates/farhelm-supervisor/src/service/core.rs:25170-25266`)
seeds a Codex row at version 2 with the token from CodexLocator::reported(..).encode() (core.rs:25186-25194). reported()
always sets thread_id None and resumable false (agent_kind/codex.rs:86-93). IntegrationSnapshot::restart_offer
(agent_kind/mod.rs:2507-2513) applies the version gate, then for Codex requires locator.resume_id() (mod.rs:2520-2527),
which is None while resumable is false (codex.rs:123-127). So the seeded token gives NotCaptured and resume_argv None at
version 0, 1 or 2 alike; deleting the version gate, or passing a constant 1 from session_snapshot, leaves both
assertions green. The test's doc says the record is 'genuinely valid ... so that only the version gate can explain the
lack of promotion', and that verification would otherwise acquire a thread. That premise is gone: session_snapshot
documents that it never reads vendor files (core.rs:8155 and the doc above it), and refresh_report_only_captures copies
the stored row without verifying (service/capture.rs:298-368). Nothing on either path could promote the token whatever
its version, so 'refresh must not acquire a thread' cannot fail either. The assertions that do still bite are that
version 2 and the bytes are carried unnormalized. service/capture/CONTRACT.md R-YNEAA cites this test as enforcement of
the gate on 'reload, the list and replay views, direct restart requests and pre-spawn verification'. The other test it
cites, a_historical_codex_row_without_provenance_offers_no_resume_after_reload (core.rs:25124), uses a bare id, which
fails locator parsing before the version matters. The pure predicate is covered with a resumable token at versions 2 and
-1 (agent_kind/codex.rs:756-789); the gap is the session-level surfaces.

Verify by reading: substitute version 1 for 2 in the seed and trace both offer assertions; they still hold. Fix: seed a
verified token (call locator.verify() before encode, as codex_record_restoration_resolves_and_reopens_its_notification
does at core.rs:25010-25016), assert as a premise that the same token offers Resume at version 1, then assert
NotCaptured at version 2 on session_snapshot, on the mirrored entry (status::entry_info) and on restart_session.

Confidence: confirmed by source; not executed.
