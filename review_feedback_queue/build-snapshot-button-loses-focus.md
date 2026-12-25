# Starting a snapshot build in Settings moves focus to another button

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In Settings, a keyboard user tabs to Build snapshot on one of several recipes and presses Enter. The button disappears
and focus jumps by itself to the nearest control, probably the Build button of the recipe above or below. Not sure
whether the first press worked, they press Enter again and start a build of a different recipe, which costs money.

## Details

Suggested bucket: `other`. It takes a second key press, but the result is an unintended charge. Likely: confirmed from
source that the button goes and that focus moves to the nearest control. Unverified: which control is nearest, since the
distances on screen were not measured.

Paths are under `crates/gui/farhelm-gui/src/` unless they say otherwise, with line numbers from the reviewed commit.

While a build runs, the button function returns nothing for Settings (`settings/recipes/build.rs:253-292`,
`settings/recipes.rs:373-382`). For the launcher the same function keeps the button and draws it busy, because "Taking
it away would move focus to a neighbor as the user presses it" (`settings/recipes/build.rs:256-257`). When the focused
control of a dialog goes, focus moves to the control whose center is closest (`focus.rs:1447-1471`). This recipe's Edit
is at the far right of the row, while the build buttons of the neighbouring recipes share its left edge, one row away.

Possible cover: R-KR9GC says that focus moves to the closest remaining control, without accepting this result. The
triage outcome `trailing-snapshot-build-buttons-missing-action-frame.md` was about a press that acts on a button drawn
but not yet shown. Its fix does not keep the button.

Verify with a test that has two recipes to build: press Enter on the first one's button and check which control has
focus. Fix: in Settings, too, keep the button and draw it busy while the build runs.

On 2026-12-24 the maintainer answered the triage question "Should everything work with only the keyboard, and be read
out by a screen reader?" with "Fix them all" for 20 other recorded findings. This one was not among them.

This comes from the whole-product user-experience review at the reviewed commit. It was read from source and not run.
The defect was still on main on 2026-12-24.
