# Evicting a hidden chat loses a refused /clear and its explanation before the user returns

Reviewed commit: 8bf83ef567f1f359fd0ddcfab39a91f64626d4e1

## TLDR

If the host refuses a new conversation while the user is away, visiting five other chats can erase both the command and
the reason it failed.

## Details

Review messages-2/l3 at 8bf83ef567f1f359fd0ddcfab39a91f64626d4e1

Source analysis only. Synthesis adds a concrete refusal path independent of this viewer's outbox. A second viewer starts
a turn after the displayed idle frame. The host checks active work at
crates/farhelm-supervisor/src/direct_agent/codex/open.rs:222-236 and maps NewConversation refusal to ClearRefused at
crates/farhelm-supervisor/src/service/direct_stream.rs:142,164-166. No disconnect is needed, so this is not the
interrupted-action exception. Under crates/gui/farhelm-gui/src/, direct_agent/view.rs:6588-6591,6614-6623 empties the
editor on dispatch. Switch away before a host refusal, with no submitted prompts or form answer. At 3939-3942 the
refusal sets a view-local flag, consumed only by the next editor draw (11068-11077,6738-6759). A recent hidden chat
still receives events without drawing (direct_agent/CONTRACT.md R-CZFGC). The parking checks at 3272-3299 leave it
subject to session_pane.rs:935-942,401,428-435, so visiting five other direct sessions evicts it. The new view
initializes the flag to false (2949). The refusal is viewer-only
(crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:2754), and direct_agent/action_notes.rs:291-301,146-149,124-126
removes live refusals on remount. Trace that order against direct_agent/INTERNALS.md:862-865 (R-51AQN). Save an unplaced
refusal, its command kind and run in UI-session state and settle on return after checking the run and placing held
messages. Keep the explanation until presented.

Suggested bucket: other. The command is trivial to retype and no user prompt is lost. Confidence: confirmed by source.

Possible coverage: R-CZFGC requires eviction but does not waive command restoration.
