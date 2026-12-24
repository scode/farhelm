# Answering a sign-in question near its two-minute limit can still end in Sign-in needed

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the user answers a password or code question in time but late, for example after 1:55 (fetching a phone, waiting for
a text message), Farhelm may stop the login a few seconds later. The host then shows Sign-in needed as though the
question had not been answered, and the user must start again with a new code.

## Details

Bucket: `other`. Needs a late answer and a login slower than the time left, and signing in again recovers.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-client-4/f5`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-K0SBY's two minutes describe the question, not the login after an answer. The filter
comes close (narrow window, works when retried), but the frozen Sign-in needed state is saved and stays, even across a
restart, until the user acts, which its exclusion for persisting states may cover. (CONTRACT/hosts-connection.md
R-K0SBY; review_feedback_queue/FILTER.md, "Rare, self-correcting glitches and imprecise diagnostics")

Location: `crates/farhelm-helm/src/ssh_sign_in.rs:722`.

`InteractiveChild::run` sets `deadline = Instant::now() + QUESTION_LIFETIME` (120 s) once, when the question arrives
(`crates/farhelm-helm/src/ssh_sign_in.rs:722`). After `Answer::Send` it drops the question and loops (752-770) without
renewing it, so the next `sleep_until(deadline)` (703-704) covers verifying the answer, opening the session and running
the remote `true` with whatever is left of the two minutes. expired() then returns SignInNeeded because `asked` is set
(795-806), establish() kills the process group (281-300) and, on that branch, never checks whether a master already came
up (the check at 304-310 runs only for a natural exit). The manager freezes the host until an explicit retry
(`crates/farhelm-helm/src/manager.rs:5660-5667`; R-K0SBY). R-K0SBY and R-MX1T3 freeze after a question that is
cancelled, expired or failed; here it was answered before it expired.

How to verify: in the `ssh_sign_in` test fixture, answer just before the lifetime ends and let the stand-in run a little
longer.

Fix: after delivering an answer set the deadline to now plus the connect timeout, never earlier than the current one;
optionally check for a live master before reporting an expiry.

Confidence: confirmed from source, not executed.

Possible cover: none; R-K0SBY's 'expires after two minutes' describes the question.
