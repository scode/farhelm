# The test that claims every host phase's words and color skips the two sign-in phases

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The status words and color of a host that is waiting for an SSH sign-in answer, or needs one, could change or break in
the Hosts panel without a test noticing, though a test says it covers every phase.

## Details

Bucket: `other`. A test gap with no defect visible to users.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-hosts-manage-1/f4`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/hosts/identity/phase/tests.rs:47`.

`every_phase_has_its_words_and_tone` (`identity/phase/tests.rs:42-164`) says 'Specified: every phase the helm reports'.
Its case list has no `HostStateView::OwnedElsewhere`, no `HostStateView::SignInNeeded` and no Connecting with
`ConnectionStage::WaitingForSignIn`, though words() and tone() in `phase.rs` give each its own arm. OwnedElsewhere's
words are asserted in `hosts/remedies/tests.rs:131` and `hosts/environment_tests.rs:884`, and its color in this file's
`a_red_phase_stays_red_beside_undelivered_credentials`. For the two sign-in phases no assertion was found under hosts/;
the phrases otherwise appear in `session_list/status.rs`, `sign_in.rs` and `goldens/sign_in.rs`, which have their own
copies. Fix: add the three cases.

Confidence: confirmed by reading this test and by a phrase search; a test asserting the color without the words could
have been missed.
