# Closing a credential or recipe editor puts focus on Add

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A keyboard user replaces several expired tokens in Settings. They open the fourth, save it and expect to go on to the
fifth. The keyboard is now on Add at the top of the list, so they tab past every row again, once for each token.
Pressing Enter there opens an empty form for a new token. Recipes behave the same way.

## Details

Suggested bucket: `other`. Most people have few tokens, and nothing is lost. Confirmed from source.

Paths are under `crates/gui/farhelm-gui/src/` unless they say otherwise, with line numbers from the reviewed commit.

Closing a credential's editor always focuses the Add button of its group (`settings/credentials.rs:499`), and the rows'
Edit buttons keep no handle that focus could return to (`:514-600`). Closing a recipe's editor focuses New recipe in the
same way (`settings/recipes.rs:617-635`). Custom agents are not affected, since each has its own page.

Possible cover: none. R-DK175 (`CONTRACT/keyboard-focus.md`) says the opposite: "Closing something the user opened
returns focus to where it was before it opened".

Verify with a test that opens the second of two credentials by keyboard, closes the editor and checks focus. Fix: return
focus to the Edit button of the item that was edited, to its neighbour after a delete, and to Add only when the editor
was opened from Add. Do the same for recipes.

On 2026-12-24 the maintainer answered the triage question "Should everything work with only the keyboard, and be read
out by a screen reader?" with "Fix them all" for 20 other recorded findings. This one was not among them.

This comes from the whole-product user-experience review at the reviewed commit. It was read from source and not run.
The defect was still on main on 2026-12-24.

For recipes the lost place comes just before the next step, because an edit of the packages or the base applies only
after pressing Rebuild on the recipe's own row. That row, with its warning, is then probably scrolled out of view. The
tests at `crates/gui/farhelm-gui/src/settings/recipe_editor_tests.rs:260` and 312 pin New recipe as the target. A focus
handle for the Edit button of one row already exists for links into Settings.
