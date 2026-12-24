# An open host menu inserts and removes commands, so a click can land on Update

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

While a host's actions menu is open, commands appear and disappear as the host changes state, and the ones below jump up
or down. A click aimed at one item can land on another. Most destructive items then ask first, but Update starts at
once.

## Details

Bucket: `other`. An unintended Update restarts Farhelm's supervisor on a host the user could update anyway; no loss was
established.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-hosts-manage-1/f8`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: For a press on a frame not shown yet, R-5NHH8 (`CONTRACT/helm-connection.md`) accepts an
action taken in the sub-second window before the screen updates; its detail gives the acceptance date but no reason.
R-NX2GG covers a stale control only where the helm refuses it or the result is trivially undone, which an Update that
succeeds is not.

Location: `crates/gui/farhelm-gui/src/hosts/menu.rs:311`.

`HostMenu::render` rereads current() on every draw. offers() withdraws Update and Re-run while work is in flight or a
run is active and returns them when it ends, so a run ending inserts Update directly above Settings at the moment
Settings becomes available. A mismatch that resolves removes Adopt and moves Update up into its place. Two cases follow.
(1) A press after the new frame shows acts on the item drawn there; the user had no time to react. No rule on layout
stability inside a menu was found. The nearest, R-M37S7 (`CONTRACT/hosts-ui.md`), closes the session list's menus when
the attention list above them moves, which shows the hazard is recognized elsewhere. (2) A press on a frame built but
not yet shown: only Re-run and Remove carry an ActionFrame and ignore it. Update, Retry, Suspend, Resume, Adopt, Take
over, Settings and Delete do not. MenuItem's shared guard, `menu_highlight_shown` (`focus.rs:1896`), covers key
activation only, and only after the pointer moved the highlight.

Tests: `an_open_menu_follows_its_row_and_closes_when_its_host_goes` (`menu/tests.rs:682`) asserts the commands stay the
same, but in each of its cases that pushes a run, the menu belongs to another host, so its own host's commands never
change. `rerun_waits_for_its_changed_operation_to_be_shown` covers Re-run alone.

Fix: keep the drawn commands for as long as the menu is open and grey what no longer applies, and give Update a frame
check.

Confidence: likely; the item shifts are confirmed from source, a misdirected click was not observed.

Possible cover: For a press on a frame not shown yet, R-5NHH8 (`CONTRACT/helm-connection.md`) accepts an action taken in
the sub-second window before the screen updates; its detail gives the acceptance date but no reason. R-NX2GG covers a
stale control only where the helm refuses it or the result is trivially undone, which an Update that succeeds is not.
