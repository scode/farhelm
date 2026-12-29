# Launch without can close the setup question without ever showing why a pending checkout prevented launch

Reviewed commit: 15db8297312c121e6bd384ba058f1096683aa2d7

## TLDR

If a checkout preview finishes just after Launch without, the question can disappear without starting a session or
saying to press Launch again.

## Details

Review launch-2/l8 at 15db8297312c121e6bd384ba058f1096683aa2d7

Under crates/gui/farhelm-gui/src/launcher, a connected checkout waiting at request.rs:520-522 refuses the answer
(launch/INTERNALS.md R-NGHY8). view/hook_question.rs:664-687 removes the question, clears the note and sets pressed
without retaining the reason. Trace a successful reply at view/checkout.rs:790-799,843-852 before the next draw.
view.rs:3603,4789-4806 recomputes the refusal as None and has nothing to show. No launch continuation was armed. R-5BEXS
promises a reason beside Launch. Retain the refusal until presented or give a fresh-press message if it clears first.
view_tests.rs:787-824 uses persistent input errors and cannot detect this ordering.

Suggested bucket: other, narrow timing window and extra press. Confidence: confirmed by source after checking order.
With the question already open, editing Name at view.rs:1367-1370 retains it (view/hook_question.rs:471-495) and issues
a later preview (view/checkout.rs:420-440). Launch without remains enabled at hook_question.rs:554-569. GPUI schedules
repaint on frame demand (vendor/gpui/src/window.rs:2236,2398,3078), so an asynchronous reply can settle between mouse
release and draw. With no earlier failure, view.rs:4125-4162 has no fallback.

Possible coverage: none. launch-3 l3 concerns a different branch, a launch actually sent.
