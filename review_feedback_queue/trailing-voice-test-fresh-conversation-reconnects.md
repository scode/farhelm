# The voice test for a fresh conversation reconnects twice to the old one

Reviewed commit: 6a14eb78efda24869ad0080499f599da11513e97

## TLDR

The recording test could pass if sending kept audio broke only after a successful conversation change.

## Details

Review messages-9/l7 at 6a14eb78efda24869ad0080499f599da11513e97

In crates/gui/farhelm-gui/src/session_pane/tests.rs:3973-3985,4046-48,5101-07 both the initial and replacement snapshots
name the same run, conversation 0, no pending change. The test at :5171-5223 verifies that NewConversation went out via
:5081-97 and checks a manual send after each reconnect. Under R-6A50T and R-A70GF an unchanged number means neither
clear opened a fresh conversation. direct_agent/outbox.rs:466-477 distinguishes these paths. The test exercises
recording retention on disconnect but never its stated new conversation. Pass 1 then 2 to the reattach fixture and check
the existing upload, retention and delivery assertions on those snapshots. Keep the unchanged-number case separately if
desired.

Suggested bucket: other, test coverage only. Confidence: confirmed in source.

Possible coverage: direct_agent/tests/clear_hold.rs:95 covers ordinary held messages, not kept audio.
