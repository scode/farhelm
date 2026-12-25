# Keyboard shortcuts lists Cmd+W for both deleting a session and closing a tab

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A Mac user opens Keyboard shortcuts to learn how to close a terminal tab. Under Terminal they read "Close terminal tab"
with Cmd+W, and under Sessions "Delete session" with the same keys. Nothing says that it closes an extra terminal tab
when one is shown and deletes the session when the agent's own terminal is shown. They find out by trying, and learn it
from a Delete question. Only if they have turned session confirmations off and the session has no terminal tab open do
they learn it from the deletion itself.

## Details

`sections` (`crates/gui/farhelm-gui/src/shortcuts.rs`) gives both rows the same chord on a Mac: "Delete session" at line
216 and "Close terminal tab" at line 274. The condition is only in a source comment above the terminal rows, in
`delete_or_close_tab` (`crates/gui/farhelm-gui/src/main_view.rs:198`) and in the user documentation. The rows have no
hover help. Linux uses two different chords, so only the Mac is affected.
`each_platform_shows_only_its_own_forms_with_new_on_the_mac_alone` (`crates/gui/farhelm-gui/src/shortcuts/tests.rs`)
pins the rows.

Fix: put the condition in the Mac rows, for example "Delete session (agent terminal shown)" and "Close terminal tab
(extra tab shown)".

Suggested bucket: `other`. The defect is the wording of a list, and Delete asks first by default. With confirmations
skipped, a session that still lists a terminal tab, or that runs in a sandbox or container, is asked about all the same
(`asks_despite_skipping`, `crates/gui/farhelm-gui/src/session_list/delete.rs:295-306`, R-PAD9D). So only a session
without tabs can be deleted at once through this misunderstanding. Confidence: confirmed from source.

Possible cover: R-X3S14 and R-453WA specify the shared chord, and R-8SP9C (all but R-453WA in
`CONTRACT/desktop-chrome-and-ui.md`) says what the dialog lists. None addresses the unexplained pair.
`cmd-w-after-tab-exit-deletes-session.md` is about a press right after a tab closed by itself.

This comes from the whole-product user-experience review at the reviewed commit, by source reading. Nothing was built or
run.
