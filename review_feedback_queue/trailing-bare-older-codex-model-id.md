# A bare older Codex model ID can preselect experimental Codex after a previous direct launch

Reviewed commit: ee9bd6df42a48ad3f1bc2115573700fa8a8dc80f

## TLDR

Typing a known older model into New and pressing Enter can select Codex (Farhelm) instead of terminal Codex based on a
past launch.

## Details

Review codex-13/l7 at ee9bd6df42a48ad3f1bc2115573700fa8a8dc80f

Offering CodexDirect creates this case for gpt-6.1-sol (crates/farhelm-helm/src/launches.rs:408-413). In
crates/gui/farhelm-gui/src/launcher/search.rs:797-842 with no choice the catalog offers terminal Codex, but a past
direct launch is retained because only latest models suppress history. Lines 349-350,527,1040-1068 give that matching
history row priority over OlderModels. view/search.rs:636-654 and draft.rs:1062-1078 apply the historical harness.
R-98DHP (CONTRACT/launch-agent-options.md:433-440) gives typed known IDs to the owner. search_tests.rs:241-256 promises
the same in search but uses a current model without history, while :591-597 removes history before checking the older
default. Prefer the exact catalog owner when no agent is selected, preserving the badged history row for deliberate
selection.

Suggested bucket: other. Wrong preselection is visible and reversible before launching. Confidence: confirmed by source
for the ordering and edit. The contract reading relies on the stated search test intent as well as R-98DHP.

Possible coverage: R-SBTHP and R-KT8B8 require offering history, without requiring its preselection.
