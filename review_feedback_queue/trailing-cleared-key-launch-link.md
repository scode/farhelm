# Clearing the Tensorlake key can leave Launch showing a missing-key refusal without its Settings link even after the account refresh

Reviewed commit: f3b5e56ca76f917209ce712e063a0ae27a4019c9

## TLDR

Clear a saved API key in Settings over New sandbox, close Settings and press Launch before the account refresh returns.
The missing-key message can lack its promised button and stay even after the key is restored.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `settings-1/l8` at `crates/gui/farhelm-gui/src/launcher/view/sandbox_question.rs:125-131`.

Source trace from crates/gui/farhelm-gui/src/settings/tensorlake_key.rs:501,654. Clearing bumps the feed
(crates/farhelm-helm/src/tensorlake/mod.rs:482). Corrected the producer citation to the pushed collection path.
tensorlake/hosts.rs:275-298, hosts.rs:6685 and environment/build.rs:527-539 put API_KEY_MISSING (environment/mod.rs:591)
on the session proposal. In the GUI, launcher/view/placement.rs:89-105 retains the previously usable account while the
new GET is pending. With a built, correctly sized recipe, launcher/request.rs:915-940 passes, view.rs:1735-1741 checks
the pushed proposal, and view/sandbox_question.rs:125-131 stores its bare host text as a wake refusal. view.rs:3159-3176
prioritizes that over local validation even once the GET answers, and :3584-3592 only clears wake refusals with a link.
R-9BKQW covers this missing-key refusal. Preserve typed prerequisite information on the proposal or defer the decision
for the pending read and reconcile the message with the returned account. Check the interval with an updated proposal
and an unanswered account read, then successful reads before and after restoring the key.

Suggested bucket: other, stale guidance and missing shortcut. No unintended launch.

Confidence: confirmed by source, requires the push to arrive before the press and the account read to answer later. No
execution.

Possible cover: templates-1/l4 concerns a failed read. This route needs no failure.

Proposed drop: none
