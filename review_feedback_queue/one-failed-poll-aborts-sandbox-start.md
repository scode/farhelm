# One failed status check while a new sandbox starts fails the whole launch or setup

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

While Farhelm waits for a new Tensorlake sandbox to start, a single brief network or Tensorlake error ends the wait. A
session launch shows 'Not launched.' and deletes the new sandbox; an added sandbox shows failed setup and must be rerun.

## Details

Bucket: `other`. The launch or setup fails for no good reason, but the sandbox holds no user work yet and trying again
works.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-tensorlake-2/l9`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-1T7K3 ('Tensorlake requests follow no redirects and are never retried') describes single
requests and does not say that a wait may fail on one unanswered poll. R-DS5H8 prescribes the deletion once a launch has
failed, not when it counts as failed. FILTER.md's rare, self-correcting glitches filter does not clearly match, because
one failed request among many polls is not shown to be rare.

Location: `crates/farhelm-helm/src/tensorlake/hosts.rs:531`.

After the create is recorded, `create_recorded` polls `get_sandbox` once a second for up to 15 minutes
(`hosts.rs:529-546`). Line 531 is `get_sandbox(&key, &id).await?`, so any transport error, rate limit or server error on
any one poll leaves the loop, although the next poll a second later could succeed and the deadline has time left. A
session launch then reaches the Err arm of `finish_session_launch` (`provisioning/tensorlake_add.rs`), which calls
`forget_host_locked` and removes the fresh sandbox. `wait_running` in `tensorlake/build.rs` has the same shape for a
build.

Verify by reading; or have the API fake fail one `get_sandbox` after the create and leave the sandbox Pending, and
expect the wait to go on.

Fix: inside the loop, tolerate transport, rate-limit and server errors until the deadline (or a few in a row), and keep
failing at once on Auth and NotFound.

Confidence: confirmed by source; how often Tensorlake fails a poll is not known.

Possible cover: R-1T7K3 ('Tensorlake requests follow no redirects and are never retried') describes single requests and
does not say that a wait may fail on one unanswered poll. R-DS5H8 prescribes the deletion once a launch has failed, not
when it counts as failed. `FILTER.md`'s rare, self-correcting glitches filter does not clearly match, because one failed
request among many polls is not shown to be rare.
