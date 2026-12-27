# The before-setup test checks a recipe tooltip but would pass if the recipe were selectable

Reviewed commit: 6e5b37ca5b6423183ab08235e0dab403db733fc2

## TLDR

A regression letting users choose a recipe that cannot launch before setup could pass the new test claiming to guard
this.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `templates-1/l5` at `crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs:105`.

Resolves l5. crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs:87-116 claims the open Recipe list disables
ready. It checks hover help and presses Escape. In launcher/destination_rows.rs:230-237 the help is formed before the
independent option.unavailable call. Omitting that call would preserve the help and the separate Launch refusal, while
components/select.rs:737 would enable the item. Check the rendered disabled state directly or attempt to choose a
different built recipe without a key and verify the selection remains unchanged.

Suggested bucket: other, test coverage only.

Confidence: confirmed by source, no observed runtime regression.

Possible cover: component tests for unavailable options do not check the launcher's wiring.

Proposed drop: none
