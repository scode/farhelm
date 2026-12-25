# An interrupted container image build is shown as never built

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user starts building a container recipe and Farhelm restarts before it ends. Settings, Recipes then says "Not built;
builds on first launch · Previous image cleanup is unfinished". They were waiting for a build, and nothing says that it
was cut short. The cleanup note refers to a previous image that may never have existed. A Tensorlake recipe says that
its build was interrupted.

## Details

Bucket: `other`. The user can press Rebuild; only the explanation is wrong.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

`place_view` (`crates/farhelm-helm/src/environment/build.rs:527-670`) folds a recorded start without a live job into
`cleanup_pending` (590) and gives no reason. For the Tensorlake account the same facts become `BuildView::Interrupted`
(231) and `PrepareView::Interrupted` (266).

Fix: send an interrupted state for a container host too, and show 'Build interrupted' with the time.

Confidence: confirmed from source, and unchanged on the main branch checked while recording.

Possible cover: R-M56KF says that the list shows an interrupted build for every recipe, which supports the finding.
`interrupted-container-work-blocks-retries.md` records what a retry meets in this state.
