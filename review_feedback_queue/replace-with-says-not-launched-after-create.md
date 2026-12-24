# Replace with says 'Not launched.' when the replacement is running and only the old session remained

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user launches Replace with. The new session starts, but the old one cannot be removed, for example because a
terminal tab was opened in it meanwhile. The launcher comes back saying 'Not launched.', or, if the user had moved on, a
banner says the session didn't start. The new session is running with the prompt already sent, and pressing Launch again
starts another one in the same folder.

## Details

Bucket: `high`. A running session is reported as not started, which invites a second agent on the same prompt in the
same folder. The report itself loses nothing.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-sessions-4/f2`, `gui-launcher-launch-1/l1`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: None accepts it. R-2PHC8's known gap covers both sessions being left running 'with
Replace's both-sessions-exist error', not a statement that nothing launched. R-5ET5A accepts uncertainty about the
source only. R-Q8HQG says every refused helm launch starts 'Not launched.' with no exception for a create that
succeeded, so the fix has to settle that conflict.

Location: `crates/gui/farhelm-gui/src/launcher/launch.rs:861`

`crates/farhelm-helm/src/sessions.rs`, `finish_replacement` (about 5355-5395), answers a failed source removal with
`ErrorKind::Internal` and words naming the created session, with no marker header.
`crates/gui/farhelm-gui/src/launcher/launch.rs:861-895` treats every refusal without the YOLO marker alike:
`may_still_start` only for a 504, complete=false. `launcher/view.rs:3112-3151` then draws the 'Not launched.' lead
before the helm's words, and `launch.rs` refused() posts `Notice::LaunchNotStarted` (`notices.rs:71-75`) when the user
moved on. `view.rs` refused() (1263) only records the refusal, so Launch works again: the retry test just above
`a_refused_replace_with_falls_back_after_the_source_disappears` (`launcher/replace_with_tests.rs`, about 720-752)
presses it after a refusal. A second press runs a new create, since the app sends no intent key. The trigger is
reachable: R-2PHC8's known gap (`CONTRACT/sessions-lifecycle.md`) says a tab opened unseen, or a source that changes
during creation, is checked only when removing the source, 'leaving both sessions running with Replace's
both-sessions-exist error'. Against the spec: R-FZD2N gives Replace with 'exactly Replace's contract and failure
reporting', and R-WBB7X requires the reply to say the replacement exists. R-Q8HQG (`CONTRACT/session-creation.md`) says
every refused helm launch starts 'Not launched.', but here the launch did happen, so the two rules pull against each
other. Plain Replace is not affected: its line reads 'Replace: \<words>'. No launcher test feeds it these words; the
refused Replace with tests (`replace_with_tests.rs` \~794, \~853) use refusals from before any create.

Verify by reading that path, or with a launcher test that replies 500 with the partial-failure words.

Fix: have the helm mark this reply (a HelmMarker, as for CreateUnaccepted) and let the launcher show it as the source's
Replace outcome, without the lead or the didn't-start notice, and not offer the same draft for another launch.

The app side: `settle`'s Refused arm (`launch.rs:860-893`) treats only a 504 without `CreateUnaccepted` as possibly
started. `finish_replacement` also fails after the create when `inherit_viewer_state` fails ("created replacement
session X but could not copy the original's group, pin or mute"); `http_error` maps that to an unmarked 500 too.

Other refusals that arrive after a session may exist: a lost host connection after the create was sent (a separate
defect with the same wording), and the 504, which is worded correctly. For New and Clone the helm's own bookkeeping
after an accepted create is best effort and cannot fail the reply (`accept_created_session`, `sessions.rs`); its one
veto, a replayed source, needs a request key the app never sends. A failed environment run is shown in the helm's own
words, without the launcher's lead.

R-QH0VN (`crates/gui/farhelm-gui/src/launcher/launch/INTERNALS.md`) says "never treat uncertain/partial attempts as
settled". R-Q8HQG has no exception for a create that succeeded, for the 504, or for an environment run; the code already
departs from it for the last two. The replacement text of the notice should say that the replacement exists.

Confidence: confirmed from source; not observed in execution.

Possible cover: R-2PHC8's known gap covers both sessions being left running, not the wrong statement; R-5ET5A accepts
uncertainty about the source, not a claim that nothing launched.
