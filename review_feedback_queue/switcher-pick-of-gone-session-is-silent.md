# Picking a session that is already gone in the quick switcher silently returns to the previous session

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The quick switcher lists sessions as they were when it opened. If the picked one has since been deleted or replaced, the
switcher closes as though the pick had worked, but the previous session is what ends up open, with no message. If the
sidebar was filtered, the filters are reset too.

## Details

Bucket: `other`. The user stays in the previous session and may lose the sidebar filters. Typing into the wrong agent
would need the user not to notice which session is shown, which is a misreading of a correct display, so it does not
raise the bucket.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-nav-3/l3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-NX2GG accepts stale controls when the helm refuses or the result is trivially undone.
Here nothing refuses and nothing is said. (CONTRACT/helm-connection.md R-NX2GG)

Location: `crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:817`

`read_sessions` fetches once per opening (`quick_switcher.rs:445-475`). pick() (:817-836) closes the layer and calls
`selection::switch_to` without asking whether the session still exists, though the store can prove it gone
(`session.rs:302-310`, `listing_proves_gone`). `switch_to` records the choice, selects the missing key and writes it as
`last_selected` (`selection.rs:351-370`, 443-459).

With no filter in force, everything that follows runs from the global observers in the same effect flush: the session
list observes LocalState and calls settle directly (`session_list.rs`, `SessionList::new`); it is created before the
session pane (`main_view.rs:137`, 161), so its LocalState observer is registered first. settle finds the key proven gone
and automatic() picks the first listed session in the visit history, normally the one that was open (`selection.rs`,
settle and automatic). The pane syncs to that session, makes its terminal home and has nothing left to focus for the
choice (`session_pane.rs`, sync and `act_on_choice`), so focus is recovered to the previous session's terminal. The
choice's own observer runs earlier, so the pane first mounts terminals for the gone session, then remounts the old one.

With a host or status filter in force the listing is filtered and proves nothing yet: `pick_hidden` finds no row and
returns true (`filters.rs:511-528`), both filters reset to All, and the same fallback happens once the helm's unfiltered
listing arrives. The filters stay reset.

R-0GZCQ: a dialog never closes as though a failed operation succeeded; none of its listed exceptions fits.

Route: open Cmd+K; an agent or the command line deletes or replaces a listed session; pick its row. No test picks a
session the store lacks because it is gone.

Fix: at the pick, if the store proves the session gone, keep the switcher open, say so and drop the row.

Reviewer's suggested bucket: other. Typing into the previous agent would depend on the user not noticing which session
is shown.

Confidence: confirmed by source for the selection, silence and filter reset; likely for focus. Not executed.

Possible cover: R-NX2GG (`CONTRACT/helm-connection.md`) accepts stale controls when the helm refuses or 'the result is
trivially undone'; here nothing refuses and nothing is said.
