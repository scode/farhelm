# The guarded answer can launch in the original folder even when the question now shows a different folder

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A reconnect can change the folder displayed while the question is open. If the first folder becomes available again,
Start guarded can launch there instead of the folder the user just saw.

## Details

### Source from `launch-confirm/l7`

Change under review: 8b8b4e4020f5b5d7425337e191fa2a7bdbc62d1c (incomplete fix for a pre-existing issue)

Location: `crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs:202-207,333-338`

Source only. crates/gui/farhelm-gui/src/launcher/checkout_tests.rs:3773-3792 establishes that the question can show
bar-2 after first asking about bar-1. The supervisor scans for the lowest free number each time
(crates/farhelm-supervisor/src/service/core.rs:6195-6215). If bar-1 is freed before the guarded preview, it can return
bar-1 again. In the GUI launcher, view.rs:2921-2925 captures the displayed request, but
view/yolo_question.rs:202-207,333-338 ignores it for guarded and view.rs:1937 compares only to bar-1. Require a fresh
press if a ready folder shown beside the answer differs from the original, even when the new preview returns the
original. Check both directions of folder change. Synthesis: the first dispatch in checkout_tests.rs:3629-3655 has an
empty title. crates/farhelm-proto/src/github_checkout.rs:366-375 starts at 1 on every preview.
crates/farhelm-supervisor/src/service/core.rs:6216-6223 checks both disk and registry, so a temporary ordinary directory
that disappears between previews suffices, with no registered checkout removed. The rendered path is read at
launcher/view/checkout.rs:1162-1165. No early-input assumption is needed. This also conflicts with R-Y0FQK in
CONTRACT/launch-agent-options.md:133-134.

Suggested bucket: other, requires two folder changes. Confidence: confirmed by source.

Possible cover: R-JKVMN requires the original path but does not require launching if it differs from the answer frame.
R-CYFE7 requires the presented target.

Proposed drop: none
