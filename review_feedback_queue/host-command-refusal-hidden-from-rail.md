# Host commands chosen from the sidebar can be refused with the reason only in the closed Hosts panel

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Right-clicking a host in the sidebar opens a menu with commands such as Update, Uninstall, Remove, Retry and Re-run.
While any session is being started, which can take minutes for a new sandbox or container, choosing one closes the menu
and does nothing. The reason is written only in the Hosts panel, which is not showing. A few other refusals and late
results end the same way.

## Details

Bucket: `high`. Borderline `high`/`other`. A command the user asked for does nothing and gives no reason, during a state
that ordinary use reaches and that can last minutes. Nothing is lost, and trying again later works.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-hosts-manage-4/f1`, `gui-hosts-manage-1/f7`, `gui-hosts-manage-3/f2`,
`gui-hosts-setup-3/f1`. Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: R-0762X (`CONTRACT/launcher-flow.md`) covers the refusal, not where it is shown. R-V4P1S
lets a result the user moved on from wait where it belongs or as a clickable notice; that may cover late answers left
under the row, not a refusal given at once. The TODO in `start_shown` (`hosts/remove.rs`) covers only the missing dialog
for a refused Remove. The `hosts/setup.rs` module docs describe the panel line as the intended place, but no rule
accepts that it is invisible while Hosts is closed.

Location: `crates/gui/farhelm-gui/src/hosts/uninstall.rs:174` and the entry points listed below.

How the user gets there: a secondary click or Shift+F10 on a host's avatar opens the host menu while Sessions shows
(`session_list/host_rail.rs:271-292`, `open_avatar_menu`; R-JB20V keeps these menus available there). Only `show_hosts`
opens the Hosts panel. R-TK8NV says Hosts never opens by itself and names the warning mark and the attention list as
what leads the user there; neither appears here.

Why nothing shows: `launch_in_flight` (`hosts.rs:1272-1291`) is true for New, Clone, Restart, Replace, a host being
woken, and a whole environment create, which its own doc says 'goes on for minutes'. `offers::current_menu_offers`
(`hosts/offers.rs:657-680`) does not consult it, so the items stay enabled; only Suspend and Resume are disabled with
the launch as the reason (`menu.rs:359-368`, `host_lifecycle_refusal`). Each entry point then records a line in a global
and returns. Those lines are drawn only by HostsPanel (`hosts.rs:732-742`, through `setup::panel_lines` and
`remove::panel_lines`). None of these paths calls `hosts::status::failed`, whose Action has only Setup and Update, so
neither the avatar nor the attention list gets a mark.

Routes refused because of a launch:

- Update, and Re-run of an Update: `update.rs:145-151` (`start_as`).
- Re-run of a setup: `setup.rs:765-772` (rerun).
- Setup confirmed for a registered host: `refuse_during_launch` (`setup.rs:653-674`) writes the same line after the
  question has closed, as if setup had started.
- Uninstall: `uninstall.rs:175-178`, and `refuse_during_launch` (`uninstall.rs:156`, called at :357) after its question
  has closed.
- Retry, Adopt and Take over: `remedies.rs:227-235` (send), through `setup::remedy_not_started`.
- Remove and the provider's Delete: `remove.rs:161-162` (`start_shown`), before any question opens. A Remove whose
  question is already open is not affected: `remove.rs` `not_started` puts the refusal in the question.
- The SSH Sign in control, which calls `remedies::retry` (`sign_in.rs:556`) and ignores its result.

Routes without a launch:

- Remove with 'Remove hosts without asking' on, refused by the helm: submit(&removal, None, cx) in `remove.rs` returns
  from its completion when attempt is None, leaving only the operation store's failure under the host key, which only
  the Hosts panel's rows draw (`hosts.rs:603`).
- Re-run whose plan arrives after the user pressed or clicked anything: only `note_rerun`(RERUN_MOVED_ON) under the
  host's operation key (`setup.rs:868` and :901), and `status::failed` is skipped on purpose (comment at
  `setup.rs:853-855`). This needs only ordinary typing while the check runs.
- Suspend whose activity read answers after the user moved on: `lifecycle.rs` `moved_on()` leaves only a note under the
  row, so the Suspend was not done and nothing on screen says so.
- A helm refusal of Retry, Adopt, Take over, Suspend, Resume or Uninstall opens a dialog, unless the user has moved on;
  then the text goes under the hidden row.

What is visible today, as a model: a refused Update plan (dialog plus avatar warning), a refused Update confirmation, a
refused setup probe or submission (`status::failed` at `setup.rs:792`, :851 and :582), and the attention list, which
disables its Update buttons with the launch as the reason (`session_list/attention.rs:484-488`, 596).

Rule: R-0GZCQ (`CONTRACT/global.md`): 'Every failed operation surfaces a concrete, actionable error in the client, and a
dialog never closes as though a failed operation succeeded'. None of its listed silent exceptions covers this.

Tests: the existing launch tests of Update and Uninstall check the line only with the Hosts panel drawn. The panel-line
tests (`hosts/setup/tests.rs:1130-1238`) and `a_reruns_plan_after_the_user_moved_on_opens_nothing_and_says_so`
(`hosts/setup/tests.rs:1031`) also run with it drawn, and `a_refused_setup_rerun_and_a_refused_submission_warn`
(`hosts/status/tests.rs:597`) covers only refusals by the helm.

How to verify: list the readers of `setup::panel_lines`, `remove::panel_lines` and `Operations::failure` for host keys.
Or write a main-view test: Sessions shown, a launch in flight, a command from the avatar menu, then look for any text or
avatar mark.

Fix: disable these items during a launch with the launch as the reason, as Suspend and the attention list do. For the
other routes, open the host refusal dialog through the press's mark, or raise a notice or the host's warning mark when
Hosts is not shown.

Confidence: confirmed from source for every route; not observed running.

Possible cover: R-0762X (`CONTRACT/launcher-flow.md`) covers the refusal, not where it is shown. R-V4P1S lets a result
the user moved on from wait where it belongs or as a clickable notice; that may cover late answers left under the row,
not a refusal given at once. The TODO in `start_shown` (`hosts/remove.rs`) covers only the missing dialog for a refused
Remove. The `hosts/setup.rs` module docs describe the panel line as the intended place, but no rule accepts that it is
invisible while Hosts is closed.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds that the line in the Hosts
panel outlives the launch it blames. The user presses Retry on an unreachable host while a sandbox is being created and
reads, in red at the top of Hosts, that Retry can't start while a session is launching. The launch ends and the host
reconnects by itself. The line still says that a session is launching, and it has no control that removes it.

`panel_lines` (`crates/gui/farhelm-gui/src/hosts/setup.rs:978-1012`) keeps the line for as long as the operation store
is the same one, and never asks `launch_in_flight`. A refused Retry or Adopt ends only when that remedy starts on some
host, when the other remedy is refused, when Add host opens, or on a reset
(`crates/gui/farhelm-gui/src/hosts/setup.rs:942-947`, 964-970). Set up, Re-run, Update and Uninstall share a second
slot, and Remove has its own.

Fix: draw these lines only while a launch is in flight. Disabling the menu items during a launch, as decided for this
entry, removes most of the ways to get the line, but a launch that starts while a confirmation is open still leaves one.
Confirmed from source; nothing was run. Suggested bucket for this part alone: `other`.
