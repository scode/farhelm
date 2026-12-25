# A recipe deletion that fails after 20 seconds keeps saying that the deletion carries on

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user deletes a recipe whose images are on a slow host. After 20 seconds the list says that the cleanup did not
finish in time, that the deletion carries on, and that they should delete again later to see why if the recipe is still
listed. If the cleanup then fails, nothing changes on screen. The user cannot tell waiting from failed, and is not told
how long 'later' is.

## Details

The doc comment of `delete_recipe` (`crates/farhelm-helm/src/environment/recipes.rs`, about 1268-1300) says that a late
failure keeps the row and reaches only the helm's log. The app keeps the words of the 504 answer on the recipe and draws
them in the error color (`crates/gui/farhelm-gui/src/settings/recipes/build.rs`, `refusal_line`). They go away only when
a new build or a new request for that recipe starts. The recipe views that the helm pushes carry no deleting or failed
state. While the deletion runs, the row still offers Edit, although the helm refuses to save then.

To verify, follow a late error from `delete_recipe` and look for a pushed state.
`a_delete_that_carries_on_closes_the_editor_and_the_row_says_so` in `settings/recipe_leave_tests.rs` pins the present
words. A fix pushes 'Deleting' and 'Delete failed: <reason>' as recipe state, as hosts already do, and draws the first
as ordinary status.

Confidence: confirmed from source.

Suggested bucket: `other`. It needs a slow cleanup that also fails, and the message does name a way to find out.

Possible cover: R-KF51V and R-M101V specify that a late failure reaches only the log and that deleting again shows why.
Neither gives a reason or calls it accepted. `late-delete-replace-failure-only-logged.md` and
`late-whole-environment-delete-failure-only-logged.md` are the same kind of gap for sessions and environments, with
other code and rules.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.

On a machine whose connection hangs, the advice to delete the recipe again to see why never works. The deletion first
checks the host, and each Podman command may take 30 seconds (`crates/farhelm-helm/src/environment/podman.rs:32`), so
the reason always comes after the answer. The user gets the same sentence every time and is not told which machine is
the problem. The result kept on the recipe should name the host. `recipe-delete-names-host-by-number.md` concerns the
words of a reason that does arrive.
