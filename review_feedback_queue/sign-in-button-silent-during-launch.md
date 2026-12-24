# Sign in on a sidebar host does nothing, without a word, while any session is launching

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A host needs SSH sign-in and the sidebar offers a Sign in button. If the user presses it while any session on any host
is being launched (creating a sandbox or container can keep a launch running for a long time), nothing happens and
nothing explains why. The same silence follows when that host has other work running. The button looks and stays
enabled. Other host buttons in the same sidebar list are held with an explanation during a launch.

## Details

Bucket: `high`. Borderline `high`/`other`. The button is the way back to a host's sessions, and it silently does nothing
on a plausible route that can last minutes. Pressing it again after the launch works.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-shell-3/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-0762X and R-XTSRJ exclude launches and registry changes, but they do not accept a silent
refusal.

Location: `crates/gui/farhelm-gui/src/sign_in.rs:549`.

`sign_in.rs:549-559`, `Action::on_click`, calls `hosts::remedies::retry` when the host is SignInNeeded with no pending
question, and ignores a false result.

(1) Launch in flight: `remedies.rs:226-236` (send) returns false if `hosts::launch_in_flight`(cx), after recording the
reason only through `setup::remedy_not_started` (`setup.rs:671`), whose line is drawn only by HostsPanel (`hosts.rs:732`
via `setup::panel_lines`, `setup.rs:978`). `session_list.rs:1093-1105` draws the Hosts panel in place of the session
list, so that line is never on screen beside the attention row. It is not on the unavailable session card either
(`session_pane/unavailable.rs:396`) unless Hosts happens to be open. `session_list/attention.rs:36-41` states this very
problem for Update ('its reason goes to the Hosts panel's line, which is not drawn while this list is') and draws Update
busy with an explanation (`attention.rs:961-984`). The `Kind::SignIn` branch (`attention.rs:993-1000`) passes no launch
state and Action has no disabled or explained state. `launch_in_flight` (`hosts.rs:1287`) is window-wide: any create, a
launcher wake, or a followed environment create, whatever the host.

(2) Host busy: operations.start admits one work per key (`operations.rs:1048`, 1062) and `remedies.rs:271-274` only logs
`NotStarted::Busy` at debug level. Its comment relies on the host menu offering Retry only on an idle host, but Action
is drawn from `sign_in::status` alone (`hosts.rs:878-881`, `attention.rs:993`) and has no idle check. A planning hold
(`operations.rs:1355`, kept by `hosts/setup_sign_in.rs` while an Update or Setup waits on SSH) is one such work.

R-0GZCQ (`CONTRACT/global.md`) requires a failed operation to surface an actionable error; none of its listed silent
exceptions is this one. In case (1) the refused line also stays in the Hosts panel until a later Retry starts, so
opening Hosts later shows a stale 'Retry `<name>`' refusal for an action the user knew as Sign in. Verify by reading:
with a create in the operation store and a SignInNeeded host, a click sends no /retry and changes nothing in the
sidebar. The test `explicit_sign_in_waits_for_the_requested_hosts_question` covers only the case with nothing in flight.
Fix: draw Action unavailable with LAUNCH_PENDING while `launch_in_flight`, as the Update row does, and busy while the
host's key is; or let the sign-in retry run during a launch, since `remedies.rs` gives the reason for the exclusion as
dropping the connection of a connected host and a SignInNeeded host has none.

Confidence: confirmed by source reading; not executed.

Possible cover: R-0762X and R-XTSRJ exclude launches and registry changes, but they do not accept a silent refusal.
