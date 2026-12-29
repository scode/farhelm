# The parking test can pass when Escape never stops the prompt and /clear never runs

Reviewed commit: 8bf83ef567f1f359fd0ddcfab39a91f64626d4e1

## TLDR

The changed regression test can miss a failure to exercise switching chats after a clear. No user-visible failure
follows from the test itself.

## Details

Review messages-2/l4 at 8bf83ef567f1f359fd0ddcfab39a91f64626d4e1

Source inspection under crates/gui/farhelm-gui/src/. terminal/set/tests.rs:10515-10543 adds the stop premise but never
checks either command. sent_prompts at 8935-8944 filters both out. Even with a local refusal, the pending first send
parks the view under R-CZFGC. The new snapshot at 8858-8873 via direct_agent/tests.rs:394-405 sets accepted to 100.
direct_agent/outbox.rs:510-525 therefore returns Possible for the missing send regardless of clear dispatch (R-A70GF),
satisfying the remaining checks at 10547-10577. Assert the stop and NewConversation sequence with sent_inputs before
leaving. Keep the final no-resend check.

Suggested bucket: other, test coverage only. Confidence: confirmed by source.

Possible coverage: Discovery cross-check confirms messages-9/l6 is the same test gap. Merge these reports. #6723 adds
the unasserted stop premise, 6a14eb78ef changes the acceptance fixture. direct_agent/tests.rs:24251 checks a separate
editor path without parking.

### Related report from messages-9/l6

A regression blocking a new conversation after the user asks to stop a send could go unnoticed by the test for that
sequence.

Review messages-9/l6 at 6a14eb78efda24869ad0080499f599da11513e97

In crates/gui/farhelm-gui/src/terminal/set/tests.rs:10513-10577 the test checks the initial send, then types Escape and
/clear without checking either request. The final sent_prompts at :8935-44 discards all non-message input. The changed
fixture at :8858-74 calls direct_agent/tests.rs:394-405 to force 100 acceptances. That alone forces the ordinary
outstanding send into possible delivery at direct_agent/outbox.rs:512-525, so even a local refusal at view.rs:6570-76
gives the same asserted protection and no resend. The test does check parking, but cannot establish the stated pre-clear
premise. Assert the matching prompt stop and clear in sent_inputs before switching, then retain the parking checks.

Suggested bucket: other, test coverage only. Confidence: confirmed by source.

Possible coverage: Discovery 1 confirms messages-2/l4 covers the same test. Consolidate. Attribution clarification from
the overlapping changes — 8bf83ef567f1f359fd0ddcfab39a91f64626d4e1 added the unasserted stop premise, #6771 supplied the
acceptance fixture that lets the assertion pass without it.
