# Adding a host under a second SSH spelling fails with an internal error while its other question is open

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm asks a sign-in question before updating a host, and that question may wait up to two minutes. If the user
meanwhile adds the same machine under another SSH spelling, the new check shows no question. After 15 seconds it fails
with 'waiting for an SSH sign-in turn: deadline has elapsed', which does not say that another question is open or how to
continue. Retrying fails the same way until the first question ends.

## Details

Bucket: `other`. The first question can still be answered and the second attempt then works; the cost is an unhelpful
error and a failed attempt.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-payloads-2/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Close to the FILTER.md filter 'Rare, self-correcting glitches and imprecise diagnostics',
since a retry works once the first question ends. The question can stay open for two minutes, so the trigger is not
clearly a narrow window. `R-B4PFN` describes sharing one attempt per entry and route, but not this wait.

Location: `crates/farhelm-helm/src/ssh_sign_in.rs:204`

`SetupSignIn` shares an attempt only for the same registered entry and route; a draft is never matched
(`crates/farhelm-helm/src/provisioning/setup_sign_in.rs`, prepare's and start's `route.entry.is_some()` conditions). Two
spellings that OpenSSH resolves to the same %C (an alias with `HostName`, and that host name typed directly) share one
control path, and `SignIn::establish` serializes them on a gate keyed by that path. The second caller waits only until
its own deadline, `connect_timeout` = CONNECT = 15 seconds (`setup_sign_in.rs:31`), via
`timeout_at(deadline, gate.lock()).context("waiting for an SSH sign-in turn")` (`ssh_sign_in.rs:202-206`). The first
holds the gate for its whole interactive run, and each question resets that deadline to `QUESTION_LIFETIME`. The timeout
error is neither `SignInNeeded` nor `BeforeQuestion` and has no command card, so `gui_reason` falls through to
`format!("{error:#}")`. That becomes `SshSignInOutcome::Failed`, whose reason the GUI passes on unchanged to the
operation that was waiting (`crates/gui/farhelm-gui/src/hosts/setup_sign_in.rs`, `Waiting::changed`).
`establish_for_run` uses the same gate and does not consult the active map, so a confirmed run that meets such a draft
fails the same way.

This contradicts R-0GZCQ (`CONTRACT/global.md:51`): 'Every failed operation surfaces a concrete, actionable error in the
client'.

Verify by reading the paths above; not executed, and no existing test in `ssh_sign_in/tests.rs` covers two attempts on
one gate.

Fix: let the second caller wait as long as the holder's question lives, or report that another sign-in question for this
machine must be answered first.

Confidence: likely. The unverified premise is that the two spellings hash to the same %C on the user's OpenSSH.

Possible cover: R-B4PFN (one attempt per entry and route) describes the sharing but not this wait.
`CONTRACT/host-operation-waits.md` was read in full; its accepted waits and busy refusals (R-F39XV, R-AJH9F, R-WWEPC) do
not cover it.
