# After a window reset each cut-off upload is reported, which the reset rules forbid

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When the app loses its helm connection during an upload, the user gets the generic "Lost connection" notice and then a
second message for each file saying Farhelm can't tell whether it uploaded. The product spec says a reset gives only the
generic notice, while the terminal module's spec requires the second message.

## Details

Bucket: `other`. The extra message is truthful and loses nothing, but the rules contradict each other about shipped
behavior.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-terminal-files-2/f7`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `R-6YTCT` requires the behavior but does not say it is an accepted exception to `R-2N7QS`
and `R-EYM56`.

Location: `crates/gui/farhelm-gui/src/terminal/attachments.rs:1073`

hand_over() (attachments.rs:1073) runs when the reset drops the terminals and puts the running and queued uploads into
Carried, a plain app global that outlives the UI session. The new terminal takes them (take_carried,
attachments.rs:1108) and shows interrupted_line(); a session no longer selected gets a window notice from
post_window_uploads (attachments.rs:644). CONTRACT/helm-connection.md says the opposite: R-2N7QS 'No action tracks its
own fate across a reset, and there is no per-action report that an outcome is unknown', detail 'the generic notice is
the only report of what a break did to actions in flight'; and R-EYM56 'A file transfer still in flight when the window
resets is covered by the generic notice.' terminal/INTERNALS.md R-6YTCT requires what the code does ('pending upload
interruptions survive the reset and go to the restored terminal') and names no exception to those rules. The tunnel code
beside it follows R-2N7QS and drops its state at a reset (a_reset_drops_a_kept_tunnel_failure). The test
a_reset_reports_a_cut_off_upload_in_the_new_agent_terminal pins the extra report, so it fails if the product rule is
applied. R-DYVZK covers leaving a session, not a reset.

How to verify: read the four rules beside that test.

Fix: decide which rule holds; either drop the interrupted entries at a reset, or state the upload exception in R-2N7QS
and R-EYM56.

Confidence: confirmed from source, not executed.

Possible cover: R-6YTCT describes the behavior but does not say it is an accepted exception; R-EDBS2 ('an attachment
must never disappear silently') is the test's stated reason.
