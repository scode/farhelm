# Nothing says that removing a dead machine is how to clear its sessions

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user has wiped or given back a remote machine and wants its old sessions out of the list. Delete on a session is
enabled. They read the question, confirm, and get a refusal, each time they try.

What works is removing the machine in Hosts, and no screen says so. The question for it even suggests the opposite:
"Farhelm will remove this host from your list. Its supervisor and sessions keep running". A user whose machine is only
asleep also has to read and answer Delete's or Replace's question before learning that the action could not have worked.
Stop, in the same menu, is greyed out with the reason.

## Details

Bucket: `other`. Nothing is lost and an error is shown, but a user with a dead machine is stuck without guidance.

`SessionAvailability::blocker` (`crates/gui/farhelm-gui/src/session_list/availability.rs:303`) returns the offline
reason only for the two Stops. Restart, Replace and Delete stay available, and the helm refuses them (`refusal_text`,
`crates/farhelm-helm/src/sessions.rs:884`). The test `session_action_matrix` pins this.

R-5P8XB (`CONTRACT/hosts-connection.md`) says that the sessions of a permanently gone host "are disposed of by removing
the host from the registry", and `removing_a_host_forgets_it_and_its_cached_sessions` enforces it. The texts of the
Remove question (`EXPLANATION` and `REMOVE_HELP`, `crates/gui/farhelm-gui/src/hosts/remove.rs:114`) do not mention that
the sessions leave the list.

Rules: R-S63QS (`CONTRACT/session-view.md`) leaves the other actions to the helm's refusal, and R-5Z5D9 asks for a clear
error. Neither says why the user should be asked first. Some actions rightly stay available: Clone, Restart with and
Replace with open the launcher, and the Delete of a session's own sandbox or container goes through its provider.

Already planned: `plans/queue/host-settings-keep-edits.md` corrects the open session's card, which claims that the
session is still running on a machine that does not answer. `offline-host-refusal-names-number.md` is about the words of
the refusal.

Fix: give Restart, Replace and Delete on an ordinary host the reason Stop has while the host is not connected. For
Delete, add the way out: "To clear the sessions of a machine that is gone, remove it in Hosts." Say in the Remove
question that the host's sessions leave the list.

Verify: extend `session_action_matrix` for an unreachable ordinary host, and read the Remove question.

Confidence: confirmed from source; nothing was run. Found in the whole-product user-experience review.
