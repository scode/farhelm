# A quick launch that starts under the Uninstall question makes the confirmed Uninstall do nothing

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Start a quick launch, then choose Uninstall on a host from the rail. The launch can go out while the uninstall
confirmation is on screen. Pressing Uninstall then closes the confirmation as if it worked, but Farhelm stays installed,
and the only explanation is a line in the Hosts panel, which is not showing.

## Details

Bucket: `other`. The question closes as though Farhelm were being removed, but nothing is lost and Uninstall can be
chosen again once the launch settles.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-hosts-manage-4/l6`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-0762X covers the refusal, not where it is shown.

Location: `crates/gui/farhelm-gui/src/hosts/uninstall.rs:356`.

(1) While a quick launch is prepared out of sight nothing refuses Uninstall: `hosts::launch_in_flight` (`hosts.rs`,
about 1290) counts wakes, running environment creates and session work, and `launcher/launch.rs`
`environment_create_running` says a quick launch still being prepared does not count. (2) The preparation chains reads,
each sent when the previous one answers: the catalog, then the host's launch history (`launcher/view/history.rs`
`send_history_read`), or a managed checkout's preview, and another preview whenever the default folder name is taken
(`launcher/view/checkout.rs` `send_preview`, `advance_checkout_name` in `launcher/draft.rs:1401`,
`settle_waiting_launch`). (3) Those reads and the uninstall plan request all use the ordered lane, which the helm runs
one at a time in arrival order (`farhelm-helm/src/ui_channel.rs`, about 1046-1100). So with preview 1 out, Uninstall
pressed, and preview 1 answering 'taken', preview 2 is queued behind the plan. (4) The plan answers and the question
opens; its key is free again, so `host_change_in_flight` is false. (5) Preview 2 answers and `settle_waiting_launch`
calls `Launcher::submit` and `launch::start`; neither checks for an open question. (6) Until that create is answered,
`uninstall.rs` submit takes its `launch_in_flight` branch: `refuse_during_launch` writes the Hosts panel's line and
returns. The question has already closed, because `prompt::ask` closes before running the answer.

The one-press order without a chained read does not reach this: the read answers while the plan is still in flight and
the launch is refused. The host being uninstalled and the launch's host need not be the same. R-0GZCQ requires a failed
operation to surface an actionable error. Remove shows the same refusal inside its question, which stays up
(`hosts/remove.rs:367-368` and its module docs, 'Not started'). `a_launch_in_flight_refuses_uninstall_before_sending`
does not cover a launch that starts under the question from a preparing quick launch.

Verify by reading; a test would hold a quick launch on its first preview, choose Uninstall, answer 'taken', the plan,
then the second preview, and confirm. Fix: open the host refusal dialog through the answer's mark, as a helm refusal
does, or use `prompt::ask_fallible` as Remove does.

Confidence: confirmed from source, not executed.

Possible cover: R-0762X covers the refusal, not where it is shown.
