# The test of a session row's cause for each host state skips the sign-in and ownership states

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a host waits for an SSH sign-in, its sessions' rows should say so rather than say they are waiting for the
supervisor. The shipped wording is right today, but the test that claims to cover every host state does not check it, so
a regression would go unnoticed.

## Details

Bucket: `other`. A test gap over display wording; the shipped wording reads correct.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-core-4/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/session_list/row_tests.rs:409`

`status::cause` (`crates/gui/farhelm-gui/src/session_list/status.rs`, the match on host.state) has its own words for
Connecting at stage WaitingForSignIn (`status.rs:511-514`), SignInNeeded (`status.rs:515`) and OwnedElsewhere
(`status.rs:527`). `status::stale_cause` (`status.rs:542-550`) also puts an open sign-in question ahead of the host's
phase, because that phase can still record an earlier refusal (`crates/gui/farhelm-gui/src/sign_in.rs`, docs of Status
and `pending_on`). `each_host_state_names_its_cause` (`row_tests.rs:396-467`) says 'Specified, for each host state' and
lists the states it asserts; none of these three is asserted, and it calls cause directly, so `stale_cause`'s override
is not reached. `a_stale_row_names_its_cause_with_hover_help` covers an unreachable and a removed host only. Searches of
crates/gui/farhelm-gui/src for the three wordings, for the state names and for `pending_on` found no test asserting any
of them for a session row; `pending_on` is named by no test in `session_list`, `sign_in` or `unavailable_tests.rs`. What
does exist: the sign-in golden scenes (`goldens/sign_in.rs:25-62`) draw a stale row on a SignInNeeded host, so that one
wording is probably held by pixels (inferred from the scene's setup, image not opened); the scene's host with the open
question has no session row, so the override is not drawn there. Moving the WaitingForSignIn arm below the general
Connecting arm, or dropping the override, would turn the row's cause into 'Waiting for supervisor' with every behavior
test passing.

How to verify: read the assertions at `row_tests.rs:409-467` against the match arms.

Fix: assert the three missing states in that test, and add a stale row whose host has an open question while its phase
says something else, expecting 'Waiting for sign-in'.

Reviewer's suggested bucket: other. A test gap over display wording; no wrong behavior was found.

Confidence: confirmed from source; nothing was run.

Possible cover: none known.
