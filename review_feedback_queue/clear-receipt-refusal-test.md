# The late /clear receipt test injects a refusal the typed route cannot emit

Reviewed commit: a54c031a3f46bf7c7c77df22d0ee308fd375c410

## TLDR

The test can stay green if a failed restoration leaves later messages waiting forever.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review agy/f2 at `crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs:1222`.

Separate test defect from l2. crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs:1211-1230 posts
RestoreOnClear, injects ClearRefused and then acknowledges the POST.
crates/farhelm-supervisor/src/service/direct_stream.rs:164 produces this event for rejected stream input. A typed
command goes through crates/farhelm-helm/src/sessions.rs:3552-3573 and
crates/farhelm-supervisor/src/direct_agent/runtime.rs:5299-5346. A native refusal after acceptance instead runs
acp.rs:4148 and 3323-3330, returning to Ready with a warning. The editor releases that hold via PendingChanged at
view.rs:4109-4117. The test releases it directly at 4201-4204 and would miss a broken PendingChanged path. Exercise
opening then pending removal and warning before receipt. Keep separate pre-admission HTTP refusal coverage.

Reviewer priority — other, test coverage gap only. Confidence: confirmed by source inspection only.
