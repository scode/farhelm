# Suspend chosen just before a session starts on the host does nothing and says nothing

Reviewed commit: dec019413019b07ae7dc5b7ba799df62b8dffc2f

## TLDR

Choose Suspend for a sandbox host. Farhelm first checks whether its sessions are busy. If a new session begins starting
on that host during the check, Farhelm drops the Suspend. No question opens and no message appears, so the sandbox keeps
running, and billing, while the user may believe it is being suspended.

## Details

Bucket: `other`. The sandbox keeps billing unnoticed, but the check is normally very short and Suspend can be chosen
again.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; nothing was executed.

Coverage check when recorded: not covered.

- `trailing-single-stop-suspend-moved-on-silent-drop.md` covers Suspend chosen from a session. It notes in passing that
  the send in `hosts/lifecycle.rs` is silent on a launch, but its plan, `bulk-actions-cover-what-you-see`, doesn't
  change that.
- `opening-hosts-cancels-marked-suspend-silently.md` is about suspending marked sessions.
- `host-command-refusal-hidden-from-rail.md` lists only the Suspend whose check answered after the user moved on. The
  plan `host-setup-questions-hold` shows that message elsewhere, but not this silent return.
- No TODO.md or BUGS.md entry covers it.

Location: `crates/gui/farhelm-gui/src/hosts/lifecycle.rs:135` (`suspend`), `:176` (`ask`) and `:257` (`send`)

`suspend` reads the host's session activity, then either sends the Suspend or asks first. Both paths check again with
`offering_suspend` (`:156`), which gives nothing while `host_lifecycle_refusal` has a reason. The recheck is right. What
follows it is silent:

- If the sessions are quiet, `send` returns early.
- If a question is needed, `ask` returns `Asked::Not`, and `suspend` reports only `Asked::MovedOn`.

The reason exists and is thrown away: "A session is still starting on this host. Try again once it finishes."
(`launcher/launch.rs:236`). A launch that is still being prepared doesn't hold the host yet, so it can start to do so
during the check without any new input from the user.

The neighboring cases do explain themselves. The host menu disables Suspend with this reason if the launch already holds
the host, an open question disables its Suspend answer, and a check that answers after the user moved on leaves a line
on the host's row (`moved_on`, `:241`).

What the rules say: R-ETMN8 wants lifecycle actions refused during a launch and rechecked after reads and at dispatch.
It doesn't ask for silence. R-97RYH says an action the user started is never lost silently, and R-0GZCQ wants a failed
operation to give an actionable error.

Verify: in `hosts/environment_tests.rs`, choose Suspend, hold the activity reply, start a launch on that host, then
answer the read. Do it once with quiet sessions and once with a working one. Neither should end without a message.
`a_suspend_read_after_the_user_moved_on_says_so` is the closest existing test.

Fix: when the recheck finds a refusal, put its words on the host's row as `moved_on` does, from both paths.

Confidence: confirmed from source that both paths drop the action without a message. Not confirmed: how often a launch
lands in the check, which was not measured. Not executed.

Possible cover: none found.
