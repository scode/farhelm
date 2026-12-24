# The "must be reinstalled" warning stays although a later automatic check found nothing newer

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm can keep telling the user that it can no longer verify updates and must be reinstalled, after its own daily
check has found there is nothing to install. The warning goes only when the user checks by hand, restarts Farhelm, or
installs something else.

## Details

Bucket: `other`. It needs a bad release that is then pulled back, and following the advice does no harm.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `desktop-2/l4`. Source and contract analysis only, unless the text says otherwise.

Location: `crates/farhelm-desktop/src/updater.rs:1177`

In `Engine::check_and_install` the hold-back for a waiting update returns first (`automatic_should_wait`,
`updater.rs:1177-1182`), before the 'nothing newer' branch that clears the notice (`set_needs_reinstall(None)`,
`updater.rs:1183-1188`). So an automatic check that no user has joined never clears the notice while an update waits,
even when /latest is not newer than the installed version.

Route, each step a shipped path: running 1.0; 1.1 was installed in the background and waits for a restart; the user
picks Check for updates (R-A2W40 allows it with an update waiting); /latest names 1.2, whose files do not verify, so the
notice is set (`updater.rs:1219-1228`); the publisher moves /latest back to 1.1; the daily automatic check runs and
leaves the notice up.

Why it is wrong: R-B4A43 (updater CONTRACT) says the notice stays 'until a later check verifies and installs or finds
nothing newer', and R-VJ0SC says the same; neither limits that to on-demand checks. The code comment at 1185 ('Nothing
newer to verify, so nothing this app cannot install') applies equally here.

Tests: `an_unverifiable_release_leaves_a_lasting_reinstall_notice` (2980) covers clearing only with no update waiting.

How to verify: source reading; a rig test with installed 1.1, running 1.0 and the notice set, then an automatic wake
with latest 1.1. Not reproduced.

Fix: decide 'not newer than the baseline' before the hold-back, or clear the notice in the hold-back when latest is not
newer.

Confidence: confirmed by source.
