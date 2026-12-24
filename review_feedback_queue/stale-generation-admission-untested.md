# No test would notice if a replaced run could overwrite a session's saved conversation

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a session is restarted, a late report from the old run must not change which conversation the session resumes. The
last database check that prevents this has no test that would notice its removal, although two tests say they cover it.
The shipped code is correct today.

## Details

Bucket: `other`. Missing coverage of an important guard; the shipped condition is present and correct.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-store-3/f2`, `sup-store-1/l5`, `sup-store-2/f4`, `sup-store-4/f4`. Source
and contract analysis only, unless the text says otherwise.

Location: `crates/farhelm-supervisor/src/store.rs:9696`

admit_ownership_proven_conversation (store.rs:6187) and admit_pinned_conversation (store.rs:6254) both require
'generation = ?2' in their UPDATE.

1. admitting_a_proven_binding_commits_version_atomically_with_cas (store.rs:9696) says the write compares 'the complete
   prior binding - generation, exact locator, AND proof version'. Every call passes generation 0 to a row at
   generation 0. It varies only the locator (store.rs:9733) and the version (store.rs:9741).
2. report_pin_cas_reload_and_relaunch_share_the_launch_contract (store.rs:11082) has a 'late' admission after a relaunch
   and abort (store.rs:11169-11174, call at 11171). It passes the old row and Some(pin), but the relaunch cleared the
   stored pin, which the test asserts at store.rs:11168. The pin condition alone refuses the write, so the generation
   condition is not isolated. A later admission with expected pin None would isolate it.

The reviewer searched all callers and tests of both functions in crates/. The service test
a_report_anchored_at_an_earlier_generation_is_refused (service/core.rs:24358) checks an earlier refusal in the service,
not this write.

Verify: delete 'AND generation = ?2' from either UPDATE and read the cases again; none depends on it.

Fix: relaunch the row, then admit with the old generation and otherwise current conversation, version and pin (None),
and expect false.

The product conditions are present and correct today.

Confidence: confirmed from source; no mutation was run.

possible_cover: R-ARM0G and R-BT97N step 4 name these two tests as enforcement of the full comparison.

For the write that needs proof of ownership, the generation is the only condition that rejects a report verified before
a Restart and committed after it, because Restart keeps the conversation and the ownership version. The window it guards
is a relaunch that commits between the service's own check (for example `row.generation != generation` in
`service/core/vendor/positional.rs`) and this write.

Other tests checked: a_report_with_a_stale_generation_changes_nothing (store.rs:16346) covers only
record_reported_conversation. The tests of replace_reported_conversation_if_current (store.rs:16269, 16293) also use
only the current generation, so that write has the same gap. a_report_for_a_superseded_launch_is_refused_as_a_conflict
(service/handlers.rs:9476) uses a Goose session, which takes the plain write, and it sets the mismatch up before
admission starts.

The rules that require the condition: R-BT97N step 4 asks for an 'atomic generation-plus-complete-binding
compare-and-swap' and lists the first test; R-ARM0G asks for 'fencing the complete prior binding' and lists the second.
The remaining direct test callers (service/core.rs:23074 and 23946, service/capture.rs:726, 759 and 769,
service/core/tests/claude_pin.rs:426) are all admissions expected to succeed.
