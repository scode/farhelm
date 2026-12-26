# Switching to another app and back resets the launcher's folder, host and repository lists

Reviewed commit: dec019413019b07ae7dc5b7ba799df62b8dffc2f

## TLDR

The user is choosing a folder, host or repository in the launcher, switches to another app and comes back. The row they
had moved to with the arrow keys is no longer highlighted. The host list is closed. The folder and repository lists are
open, even if the user had closed them with Escape before leaving. What was typed stays.

## Details

Bucket: `other`. Nothing typed or chosen is lost, and the screen shows the list as it now is.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; nothing was executed.

Coverage check when recorded: not covered.

- `app-switch-wipes-typed-model.md` (`fix code`) has the same cause in the model field. It mentions that the folder
  field's dropdown reopens, but its outcome asks only for the model field.
- That finding's plan, `launcher-finds-agents-and-models`, changes the model field in PR 5 and lists the same treatment
  for the folder field under "Not built". It doesn't mention the host and repository lists.
- `app-switch-closes-launcher-search.md`, recorded together with this one, covers the search results.
- No accepted gap, TODO.md entry or BUGS.md entry covers it. For R-NE0C2, see "Possible cover".

Location: `crates/gui/farhelm-gui/src/launcher/view.rs:891` (`folder_focus`, `folder_blur`), `:930` (`host_blur`) and
`crates/gui/farhelm-gui/src/launcher/view/checkout.rs:223` (the repository field's `focus` and `blur`)

GPUI reports a blur when the window loses activation and a focus when it regains it
(`vendor/gpui/src/window.rs:4346-4385`). The three controls treat both like a move within the window:

- **Folder.** `folder_blurred` (`launcher/view/folder_list.rs:187`) closes the list and drops the highlight.
  `folder_focused` (`:151`) opens the list on return with nothing highlighted, also after Escape had closed it.
- **Repository.** The same, through `open_repository_list` (`checkout.rs:773`).
- **Host.** The blur calls `close_host_list` (`launcher/view/host_picker.rs:356`). Nothing opens the list on return.

Enter after coming back then does something else than before. In the folder field it launches with the folder the field
holds instead of taking the row. On the host button it launches with the shown host (R-D5KC3). In the repository field
it takes the first row. The screen shows the new state each time, so the wrong result needs the user to miss that the
highlight or the list is gone.

What the rules say: R-ZW3TV opens the folder dropdown "on focus". R-P7CB7 and R-8E0C9 say that switching apps is not
moving on; they are about work that finishes later, so they support this by analogy only.

Verify: launcher view tests that move to a row, call `deactivate_window`, activate the window again and check that the
list and its highlight are as before, for each of the three lists. For the folder and repository fields, also close the
list with Escape first and check that it stays closed.

Fix: ignore the focus and blur that come from the window's activation, as PR 5 of the plan does for the model field.
Leaving the control with Tab must still close its list, and so must coming back with a click on another control, which
may produce no blur of its own. One shared mechanism for these three, the model field and the search field is better
than five copies.

Confidence: confirmed from source; not observed in a running app.

Possible cover: R-NE0C2 (`CONTRACT/launcher-flow.md`) says that "Tab, blur and choosing close the list", for the folder
dropdown. Read literally, that covers closing it when the window loses focus. It doesn't say why, it doesn't cover the
list opening again after Escape, and it doesn't cover the other two lists.
