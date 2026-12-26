# Version mismatch advice sends users away from Update in Hosts

Reviewed commit: ca52fce61a389d03d6dd0e6e7a7bf5eb61419f71

## TLDR

A session card tells the user to update a binary by hand. If the host is older, Hosts already has an Update action. If
it is newer, this computer needs the update.

## Details

See `review_feedback_queue/outdated-host-card-advises-manual-update.md`. Check `skew_remediation` in
`crates/farhelm-helm/src/manager.rs` and the sentences that include it in Hosts, session cards, session refusals and
setup. Use complete sentences and keep Farhelm capitalized. Say which side to update and where. Give any warning about
another Farhelm managing the host its own sentence.
