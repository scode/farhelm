# The permission rule summary leaves out how a repeated start preserves or recovers the running action

Reviewed commit: 86970f9212de0c5101504c4c2c65b3b3e1d0772e

## TLDR

Someone implementing the summary can forget a running step’s edit on a second start and show an incomplete permission
request.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `streams-1/f3` at `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:642`.

Source comparison. crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:642-644 says “Pending permission requests
survive viewer disconnects and supervisor restarts with their fixed arrival action and options independent of trimmed
history; cancel oversize, unshowable, or lost-tool-state/gap-invalidated requests with a notice”. Lines 1192-1194 add “a
field it leaves out stays as last reported, and when the action was not kept, only one giving the title, paths and body
makes it known again.” With no loss, a repeated title alone before the first request could reset the body to empty while
retaining the same ID under R-5B6V2 and satisfying all the pending-request summary terms. acp.rs:4809-4840 correctly
preserves it. State that repeated starts merge into the running action and only a complete report restores an unknown
one.

Suggested bucket: other for missing spec obligation, implementation already handles this case.

Confidence: confirmed.

Possible cover: R-5B6V2 covers identity only.

Proposed drop: none
