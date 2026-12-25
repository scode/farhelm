# A mistyped repository whose clone failed is remembered as a suggestion and cannot be removed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user types "acme/wbesite" instead of "acme/website" and launches. The session is created, and then the clone fails in
its terminal. The user deletes the session and opens New again. The first repository suggested is the mistyped one, and
it looks exactly like one that works. After the right repository has been launched, both stay in the list, one letter
apart, on every host. The failed launch is probably offered under recent setups too. Nothing in the app removes a
remembered repository. It goes away only after about a hundred others have been used.

## Details

`accept_created_session` (crates/farhelm-helm/src/sessions.rs:2228-2252) records the launch as soon as the host accepts
the create (`record_created_history`, lines 2262-2360). The clone runs later, in the session's terminal, and its failure
is reported there (crates/farhelm-supervisor/src/launch.rs:3370-3408). Nothing goes back to the history. The store puts
the repository first and removes entries only beyond the newest 100
(crates/farhelm-helm/src/store/repository_history.rs:87-105). An end-to-end test in
`crates/farhelm/tests/e2e/github_checkouts.rs` reads the repository from the history before the clone has finished.

A fix records the repository and the setup once the checkout is ready, or takes them back when the preparation fails.
Being able to remove a single entry from the recent repositories, folders and setups would also help with a folder that
was deleted since. It is a separate and larger choice.

R-WX9YP in `CONTRACT/checkouts.md` says: "Only successful user-initiated managed-checkout launches add new repository
suggestions", and its detail section adds that "Agent-requested or failed launches add none". A user would call a launch
whose clone failed a failed launch. If "successful" only means that the session was created, the rule should say so.
R-HZ6W7 orders the list by when launches were accepted and does not mention failed clones.

`repository-enter-loops-without-launching.md` makes this worse, because Enter takes the first suggestion without showing
it as highlighted.

Confidence: confirmed from source for the repository suggestions. That the failed launch also shows under recent setups
is likely, because the same call records it. Suggested bucket: other, because it is a small but lasting annoyance.

This entry came from the whole-product user-experience review.
