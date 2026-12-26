# The quick switcher does not tell screen readers which session is highlighted

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A person using a screen reader opens the quick switcher, types part of a title and presses Down. Focus stays in the
search field while a highlight moves in the list, and nothing tells them which session is highlighted. Enter opens it
unheard. If they explore the list with the reader's own keys, a row gives its title, agent, status and last activity,
but not its host or folder, so two sessions both called "fix login" cannot be told apart. The list of templates on Cmd+J
has the same silent highlight, and there Enter starts a session.

## Details

Suggested bucket: `high`. The switcher is the main keyboard route between sessions, and for these users its main action
is blind. Confirmed from source that the highlight is not reported and that a row's name and description lack the host.
Unverified: what a given screen reader says, since none was run.

Paths are under `crates/gui/farhelm-gui/src/` unless they say otherwise, with line numbers from the reviewed commit.

The switcher's rows (`session_list/quick_switcher.rs:1555-1575`) use the shared option row, which sets a selected state
and holds no focus (`components/option_row.rs:160-215`). The toolkit has a link from a focused control to the
highlighted row for this pattern (`vendor/gpui/src/elements/div.rs:1417-1429`), and nothing under `crates/gui` uses it.
The row's accessible name is the title alone, and the text that becomes its description (`result_help`,
`session_list/quick_switcher.rs:1698-1732`) has no host or folder.

Possible cover: R-CE2QH (`launcher/model/INTERNALS.md:52-57`) records an accepted gap: the launcher's model input does
not wire that link, because the toolkit honours it only when an ancestor of the highlighted row has focus. It is worded
for the model input and not for the switcher. R-EC8PY says that focus stays in the field and nothing about the silence.

Verify by looking for the highlighted row in the accessibility tree while the field has focus. Fix: report the
highlighted row. Either arrange the elements so that the toolkit honours the link, or announce the row on a polite live
label with a value as the highlight moves. Add the host and folder to the row's description. The launcher's other lists
share the option row and should be checked in the same change.

On 2026-12-24 the maintainer answered the triage question "Should everything work with only the keyboard, and be read
out by a screen reader?" with "Fix them all" for 20 other recorded findings. This one was not among them.

This comes from the whole-product user-experience review at the reviewed commit. It was read from source and not run.
The defect was still on main on 2026-12-24.
