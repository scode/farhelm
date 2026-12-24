# No test clones a sandbox or container session that has a repository

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Cloning a session that lives in a sandbox or container should carry its GitHub repository into the new one. No test
clones such a session, so a regression that starts the clone without the repository would pass. The code reads as
correct.

## Details

Bucket: `other`. Missing coverage only; no wrong behavior found.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-agent-requests-3/f3`. Source and contract analysis only, unless the text
says otherwise.

Location: `crates/farhelm-helm/src/agent_requests.rs:17910`

`clone_environment_for_agent` takes the repository from the source session (`agent_requests.rs`, around 4739-4745) and
passes it on to the card and the launch. R-PQX7A (the agent-cli-environments spec) promises that the clone keeps the
source's repository intent and starts in its own checkout. It names only
`environment_launches_refuse_what_they_cannot_honor_without_a_card` (17330) and
`an_environment_clone_keeps_a_launch_todays_catalog_would_refuse` (17910), with no review entry. Neither those tests nor
the other environment-clone test (18035) gives the source a repository or asserts the card's repository. Replacing the
mapping with none would leave them green.

Verify: read the source fixtures and card assertions of the three tests.

Fix: give the source in 17910 a repository and assert it on the card and in the launch request.

Confidence: high.
