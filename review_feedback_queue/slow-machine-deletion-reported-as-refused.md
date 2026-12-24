# A sandbox or container deletion that takes over 20 seconds is shown as "Couldn't remove this host"

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user confirms Delete sandbox or Delete container. If the deletion takes longer than 20 seconds, the question stays
open and says "Couldn't remove this host", with a Cancel whose help is "Keep this host". Nothing was refused: the
machine is still being destroyed. Cancel keeps nothing, and pressing Delete again is refused as busy.

## Details

Bucket: `other`. The words are wrong, but the same sentence says the removal carries on, and nothing beyond what the
user confirmed is destroyed.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-hosts-manage-2/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-9DAVH and R-19PR4 accept the 20-second answer itself, not calling it a failure.

Location: `crates/gui/farhelm-gui/src/hosts/remove.rs:399`.

In submit (`remove.rs`) every `Outcome::Refused` goes to attempt.failed(`refused_line`(..)), with no look at
refusal.status. `refused_line` prepends REFUSED_LEAD_IN, "Couldn't remove this host: ".
`crates/farhelm-helm/src/hosts.rs`, `remove_host` answers past HOST_REPLY_BOUND with a 504 saying the removal carries
on, runs the removal on its own task, and `provision_lock_or_busy` refuses a second DELETE until it ends;
`forget_host_locked` puts the host in `HostState::Deleting` meanwhile, so the row behind the question says it is being
deleted. The Cancel help "Keep this host" is set in `ask_shown`. The `remove.rs` module docs and
`hosts/environment_tests.rs`, `a_deletion_the_helm_answers_at_its_bound_shows_in_the_question`, choose to show the 504
in the question, but the test's own comment still quotes the older neutral lead-in "Farhelm refused this action:"; the
present words state an outcome that is false. The same machine deleted from the session list treats this 504 as routine,
not a failure (`session_list/environment_delete.rs` module docs), and so do Suspend and Resume in the Hosts panel
(`hosts/lifecycle.rs`, send, CARRIES_ON), so R-KJ5VF (same operation on the same target behaves identically) also points
against it. The failed-deletion Retry has a milder form: `remedies.rs`, send opens the refusal dialog headed "Couldn't
complete this action" (`refusal.rs`) over the helm's 504 that the deletion carries on, pinned by
`retry_on_a_failed_deletion_deletes_again_and_a_late_answer_is_a_refusal`.

Verify: read the two paths above; no run needed. Fix: on status 504 (CARRIES_ON), close the question and drop the
store's record, as `lifecycle.rs` does, leaving the pushed Deleting phase to report; the same for `Remedy::DeleteAgain`.

Confidence: confirmed from source; not observed running. How often a deletion passes 20 seconds is not established; the
helm's docs say Tensorlake calls may take up to 20 seconds each and Podman commands up to 30.

Possible cover: R-9DAVH and R-19PR4 accept the 20-second answer itself, not calling it a failure.
