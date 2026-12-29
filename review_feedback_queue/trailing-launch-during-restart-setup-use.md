# Launch during Restart setup can use a just-arrived checkout path that has never been shown

Reviewed commit: f2fb8ca15d10cf637fbfaafb71ea6431a970858c

## TLDR

New or Clone can launch a managed checkout without first showing its exact folder if the preview arrives just before
Launch while Restart setup is being checked.

## Details

Review launch-3/l3 at f2fb8ca15d10cf637fbfaafb71ea6431a970858c

Static analysis under crates/gui/farhelm-gui/src/launcher/. Choose a connected host and a managed checkout with Grok
Build selected. Clarification after checking ordered reads: with a preview already pending for that agent, pick the same
agent again. view/choices.rs:147-160 starts a new setup read even for the same agent (view/hook_question.rs:273-304,
view_tests.rs case AlreadyChosen), so the preview can answer first. The preview key includes the agent
(view/checkout.rs:395-414). A preview completion updates the live answer and requests redraw (view/checkout.rs:790-813).
With setup still unread, the main button now accepts presses. view.rs:4379-4407 checks the default folder, launch
revision and wake disclosure, none of which captures this checkout (draft.rs:1499-1503, view.rs:2152-2175).
view/hook_question.rs:359-369 records the live path from lines 144-156 and view/checkout.rs:841-851, even if the last
presented frame showed a pending preview. Lines 418-420 compare against that same live path at completion and launch if
setup is enabled. Check presentation before accepting a press on an ordinary connected checkout. Bind the preview path
to the shown action and require another press if it differs. Preserve the three R-2FHV4 exceptions.

Suggested bucket: other. Short timing window, explicitly requested checkout, no established loss. Confidence: likely,
depends on treating R-2FHV4 as an explicit presentation requirement under R-YT23K.

Possible coverage: CONTRACT/helm-connection.md R-XRNS6 and R-5NHH8 permit early input on ordinary background changes,
but R-2FHV4 explicitly requires showing the exact path before Launch and the reviewer brief asks to flag live target
selection.

Possible overlap with CONTRACT/checkouts.md — R-2FHV4: The exact path before Launch. The preview arrives before Launch
but has never been presented. Applicability of the general early-input allowance turns on whether this is a named guard.
