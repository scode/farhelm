# New sandbox hides the account read error after returning from Settings with previously usable keys

Reviewed commit: 6e5b37ca5b6423183ab08235e0dab403db733fc2

## TLDR

A user who returns from Tensorlake settings can see the registration reminder or no setup message at all even though
Farhelm could not check their updated setup.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `templates-1/l4` at `crates/gui/farhelm-gui/src/launcher/view/placement.rs:381`.

CONTRACT/environments-sandbox-sessions.md:295 (R-DHHS2) says “When the account could not be read, it gives that reason.”
In crates/gui/farhelm-gui/src/launcher/view.rs:3584-3585 closing Settings rereads the account. The pre-existing
view/placement.rs:96-103 preserves a usable account on failure and only logs the reason. The new setup_needed at 379-396
uses that cached readiness for the message too, losing the error. Trace launcher/recipe_build_tests.rs:497-512,530-534
with the built ready recipe. It checks that Build stays available and no per-row hint appears, never the new setup line.
Keep the cached eligibility if desired, but retain the latest refresh error separately for the setup line until a
successful read. Check that line for both built and unbuilt catalogs.

Suggested bucket: other, hidden diagnostic, no evidence of incorrect admission.

Confidence: confirmed by source.

Possible cover: the prior test preserves Build availability, not an exception to the setup-line rule. R-0GZCQ names no
such exception.

Proposed drop: none
