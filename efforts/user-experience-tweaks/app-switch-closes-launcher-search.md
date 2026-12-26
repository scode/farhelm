# Switching to another app and back closes the launcher's search results and forgets the picked row

Reviewed commit: dec019413019b07ae7dc5b7ba799df62b8dffc2f

## TLDR

The user types in the launcher's search field, moves to a result with the arrow keys, looks something up in another app
and comes back. The typed text is still there, but the results are closed and the picked row is forgotten. The first
Enter only opens the results again, with the default row highlighted, so a second Enter can take a different row than
the one the user had picked.

## Details

Bucket: `other`. The text stays, the results come back with one key, and the screen shows what is highlighted.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; nothing was executed.

Coverage check when recorded: not covered.

- `app-switch-wipes-typed-model.md` (`fix code`) has the same cause in the model field only. Its plan,
  `launcher-finds-agents-and-models`, changes that field in PR 5 and lists the same treatment for the search box under
  "Not built", because its text already stays.
- `app-switch-resets-launcher-lists.md`, recorded together with this one, covers the folder, host and repository lists.
- No accepted gap, TODO.md entry or BUGS.md entry covers it.

Location: `crates/gui/farhelm-gui/src/launcher/view.rs:882` (`search_blur`)

GPUI reports a blur also when the window loses activation: `Window::draw` compares `window_active` with the previous
frame and gives the inactive side an empty focus path (`vendor/gpui/src/window.rs:4346-4385`). The listener calls
`close_search` on every blur. That closes the results, in the wide pane and in the narrow popover, and drops the picked
row (`launcher/view/search.rs:699`). Nothing opens them again when the window becomes active. `search_enter` (`:343`)
then finds a nonempty query with closed results, resets the highlight, opens the results and returns (`:377`).

With an empty field the same call drops the recent setup or template picked with the arrows (`start_highlight`). There
the next Enter doesn't reopen anything: it presses the main button, as it does whenever no row is highlighted. The
screen no longer shows the highlight by then, so this needs the user to miss that. If triage counts it as more than a
misread display, the bucket should go up, since in Replace with the main button deletes the source session.

What the rules say: R-9TKH5 lets Escape or a click outside search close the results, and has Enter reopen them. It
doesn't name an app switch. R-W091R says that with text in the field the results replace the column. R-P7CB7 and R-8E0C9
say that switching apps is not moving on; they are about work that finishes later, so they support this by analogy only.

Verify: a launcher view test that types a query, presses Down, calls `deactivate_window`, activates the window again and
checks that the results are open with the same row highlighted. A second one does the same with an empty field and a
picked recent setup. By reading, both fail today.

Fix: ignore a blur that comes from the window losing activation, as PR 5 of the plan does for the model field
(`window.is_window_active()` in the deferred listener). Leaving the field with Tab must still close the results, and so
must coming back with a click on another control, which may produce no blur of its own. Best done after that PR, sharing
its mechanism, and together with `app-switch-resets-launcher-lists.md`.

Confidence: confirmed from source; not observed in a running app.

Possible cover: none found.
