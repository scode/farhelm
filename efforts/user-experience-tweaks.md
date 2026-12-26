# User experience tweaks

Status: open

Make everyday tasks in Farhelm easier to discover and use. The [findings by area](user-experience-tweaks/INDEX.md) let
us pick up related annoyances together without having to schedule or decide the whole list up front.

These are unverified review findings. The initial sort used names and summaries. Nobody rechecked the implementation or
the spec as part of the move. Each link in the index leads to the original report, including whatever assumptions the
reviewer made about a fix.

## Scope

Include wording, guidance, keyboard navigation, focus, sorting and small conveniences such as searching history or
duplicating a recipe. Leave decisions about changing what happens to running work, permissions or user data for separate
review. If a seemingly minor annoyance turns out to be a correctness issue or needs a change to a contract, raise it
separately before proceeding.

## Where to start

A first pass could cover the [tunnel settings](user-experience-tweaks/INDEX.md#tunnels) form. Keeping the field labels
visible, pointing out which port failed validation and explaining why Add is disabled all concern the same task. Check
those reports against the current UI and spec together. They can be decided independently of changes to how tunnels
work.

After each pass, revisit what's still worth doing. Did the change address other reports in the same area? Does the same
problem recur elsewhere often enough to fix in a shared control? Keep the index and the individual reports in step as
items are resolved.
