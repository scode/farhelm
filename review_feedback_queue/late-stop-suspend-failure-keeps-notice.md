# A Stop and suspend that fails after 20 seconds keeps saying it may still be running

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Stop and suspend is how a user puts a sandbox away so that it stops costing money. When it takes longer than 20 seconds,
the session says "Stop and suspend did not finish within 20 seconds and may or may not still be running", and tells the
user to check the session list for the result.

If the suspension then fails, that text stays as it is. The list shows a stopped session and no failure. The user does
not learn that the sandbox is still running, nor why. A failure within 20 seconds would have shown the reason and a
Suspend button.

## Details

Bucket: `high`. The message looks final and is wrong, on an action whose purpose is to stop a cost. `other` is
defensible: nothing is lost, the user can press Suspend again, and an idle timeout may suspend the sandbox later.

`stop_and_suspend` (`crates/farhelm-helm/src/sessions/sandbox.rs:563`) covers both steps with one 20-second bound.
Tensorlake alone may take 60 seconds to suspend. `stop_then_suspend` (`sandbox.rs:624`) has good outcomes for the two
failures after a successful Stop: "The session stopped. Cleanup was incomplete, so Farhelm skipped suspension" and "The
session stopped. Farhelm could not suspend the environment", each with a marker that makes the window offer Suspend.
Both travel only on the reply, so after the bound they are only logged.

In the window, `settle` (`crates/gui/farhelm-gui/src/session_list/environment.rs:814`) keeps the deadline text as a
notice, and `forget_settled_notices` (`environment.rs:862`) clears it only when the host is suspended or being deleted.
A failure leaves the host connected, so the notice stays until the user starts another action on the session.

Rules: R-KND66 and R-QNYE5 (`CONTRACT/environments-sandbox-sessions.md`) specify the notice and its end. Neither says
that a later failure may go unreported. R-CCZG5 there says that an incomplete cleanup or a failed Suspend "offers
activity-checked Suspend", which does not happen here.

Fix: publish the outcome of a Stop and suspend that outlived its reply, and turn the notice into the existing recovery
line with its Suspend button. `late-suspend-resume-failure-shown-nowhere.md` describes the same missing channel for the
plain Suspend, so one mechanism can serve both.

Verify: a helm test that passes the bound, then fails the Suspend, and looks for the outcome in pushed state; a GUI test
that the notice becomes the recovery line.

Confidence: confirmed from source; nothing was run. Found in the whole-product user-experience review.
