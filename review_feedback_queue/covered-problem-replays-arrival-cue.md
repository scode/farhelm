# After a reconnect, an old host problem hidden by a sign-in question flashes as if it were new

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When the app connects, host problems that already existed should stay quiet. If a host known to belong to another
Farhelm also has a sign-in question open at that moment, its old problem flashes as new once the question goes away. The
same happens with the second of two sign-in questions that were both already waiting.

## Details

Bucket: `other`. One extra animation of about a second that takes no focus.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-bulk-3/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: The consequence fits the filter (one extra animation). The trigger is a reconnect while a
sign-in question is open, which can last as long as the user leaves it, so it is not clearly a narrow window. R-GE1TY
could be read as allowing the cue; R-H9CKS is the more specific rule. (review_feedback_queue/FILTER.md, 'Rare,
self-correcting glitches and imprecise diagnostics')

Location: `crates/gui/farhelm-gui/src/session_list/attention.rs:409`

`Memory::new_cues` (`attention.rs:405-455`) computes `present`, every host's underlying reasons including covered ones,
but uses it only to forget ended reasons (seen.retain). On the first frame (`baseline`) `seen` receives only the reasons
of drawn rows (row.warning and row.cue). classify gives a sign-in row the cue Question, so the host's
`CueReason::Identity` is not recorded. When the question goes, classify returns the Problem row with
`CueReason::Identity`, seen.insert succeeds, baseline is false, and the cue plays. R-H9CKS (`CONTRACT/hosts-ui.md:740`):
'Problems already present in the first snapshot after the app connects or reconnects do not replay the cue.'

Second reason: `question_attempts` is seeded only through `sign_in::pending_on`, which returns one question per host.
Setup and sessions can each ask at once for one host (`sign_in.rs:100-101`, 'A confirmed Add can start both masters
independently'). If both are in the first snapshot, the other purpose's attempt is not recorded, and its cue plays when
the first question is answered.

Route, from source: `publish_sign_in_stage` (`crates/farhelm-helm/src/manager.rs:5779`) returns early for
`HostState::OwnedElsewhere`, so the phase stays while a question is open. The question list is one of the collections
read into the connect snapshot (`crates/farhelm-helm/src/ui_channel.rs:275`, snapshot() at 791), and questions are held
by the helm's SSH attempt, not by the UI channel. So: a host owned elsewhere is retried, SSH asks a question, the app's
channel connects or reconnects, then the question is cancelled or expires and the ownership row returns. The other
identity phases are replaced by Connecting when a connection question opens.

A live run covers a problem row in the same way (cue None). The helm's `lifecycle_refusal` and `known_owner_refusal`
(`crates/farhelm-helm/src/provisioning/service.rs:3622-3702`) let Setup start on a host in IdentityMismatch,
IdentityUnverified or Duplicate, so that cover can exist. Not established: whether the phase passes through Connecting
when such a run ends, in which case the reason would end and return, and the cue would be ordinary.

Test: `cue_reasons_follow_one_sign_in_and_distinguish_retrying_from_identity_failure` (`attention/tests.rs:57`), cited
for R-H9CKS, checks the baseline only with an uncovered identity problem, so it passes with this defect. Verify by
reading; a unit case would give a fresh Memory (identity, waiting, question), then (identity, quiet), and expect no cue.

Fix: at the baseline, extend `seen` with all of `present`, and seed `question_attempts` from every pending question of
each host. Later frames keep today's behavior.

Reviewer's suggested bucket: other. One extra animation of about a second that takes no focus.

Confidence: confirmed by source for the ownership and two-question cases, not observed running.

Possible cover: R-GE1TY plays the cue when a condition first appears in a visible row, which could be read as allowing
it; R-H9CKS is the more specific rule for the first snapshot.
