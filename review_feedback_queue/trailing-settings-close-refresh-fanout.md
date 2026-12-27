# Closing Settings queues a separate account read and full collection refresh for every waiting form

Reviewed commit: 06452fca3f8465d7b8ee5b34f042f150164aaccd

## TLDR

Leaving several failed launches unopened makes every Settings close repeat identical work ahead of the next user
command.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `menus-1/l9` at `crates/gui/farhelm-gui/src/launcher/view.rs:3585`.

Source only under crates/gui/farhelm-gui/src. launcher/launch.rs:90-98,1255-1264 keeps a whole launcher for each waiting
action and session. Each subscribes via launcher/view.rs:1091 and launcher/view/recipe_build.rs:83-87 to
settings.rs:1049. Even hidden forms each reread the same account at launcher/view.rs:3585,
launcher/view/placement.rs:89-105 and environment_ui.rs:70-77. operations.rs:874-880 and session.rs:703-715 issue
separate ordered commands through crates/farhelm-helm-client/src/channel.rs:203-218. Each reply triggers another pass
through every collection in crates/farhelm-helm/src/ui_channel.rs:830-853,1087-1091,1107-1127. Count these GETs for two
waiting replacements and one Settings close. Share one refresh per close, applying read_again to each draft with its own
original skip authorization.

Suggested bucket: other, confirmed redundant serialized work and potential latency, no timing or connection failure
claimed.

Confidence: confirmed by source.

Possible cover: templates-1/f1 addresses per-push copying, a separate cost. R-9BKQW calls for refreshing settings, not
duplicate requests.

Proposed drop: none.
