# Failure can go unreported when the asking connection closes before failure but the waiter has yet to run

Reviewed commit: c90d102832c95ea77a8ab146f4843ce64501a589

## TLDR

An agent can lose its connection before its launch fails and leave the user with neither an answer nor a bell notice
explaining the failure.

## Details

Review launch-5/l4 at c90d102832c95ea77a8ab146f4843ce64501a589

crates/farhelm-helm/src/agent_requests.rs:5414-5426 takes a ready result ahead of a closed or absent connection. Let the
asking connection retire (client.rs:2238,3299), then cleanup finish before the request task next polls.
provisioning/tensorlake_add.rs:1450,1486-1503 counts a successful oneshot send as a waiting agent. The receiver still
exists so this skips the notice, and the biased select takes the result even though the link was already lost. Compare
the ordering in agent_requests.rs:19849 where retirement ends the wait before completion. Reordering select alone still
permits send before receiver drop. Give the waiter a way to acknowledge accepting the failure on a live link and post on
missing acknowledgement. Discovery correction: the prior revision incorrectly applied cancellation of read tasks to
mutations. client.rs:2871,2977 and agent_requests.rs:5391-5395 show that an admitted mutation runs on after retirement.
Its still-live waiter can therefore take the ready result branch as described. R-GX2TV explicitly ends the wait at
connection loss.

Suggested bucket: other, narrow scheduling window with a lost diagnostic. Confidence: confirmed from source.

Possible coverage: CONTRACT/agent-cli-environments.md:377 R-6Y7V6 accepts “the connection ended with the answer already
on its way.” Here it ends before the failure exists.
