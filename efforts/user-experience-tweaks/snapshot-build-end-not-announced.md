# Nothing announces that a snapshot build has finished or failed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user starts a snapshot build, closes Settings and goes back to work. The build fails after two minutes on a mistyped
package. Half an hour later they open the launcher, find that there is still no snapshot, and the wait begins again.

## Details

`run` in `crates/farhelm-helm/src/tensorlake/build.rs:655-725` stores the outcome and refreshes the views, but raises no
notice. The build's state is drawn only in Settings, Recipes and in the launcher's recipe view
(`crates/gui/farhelm-gui/src/launcher/view/recipe_build.rs`). Closing either does not stop the build, so leaving is the
expected use.

To verify, search for other places that read the build's state. A fix raises a notice when a build that the user started
ends, at least when it fails.

Confidence: confirmed from source by search.

Suggested bucket: `other`. It wastes time, and the state is right once the user looks.

Possible cover: R-1927H specifies the recipe's row only.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
