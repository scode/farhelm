# A terminal's history cannot be searched

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent has worked for hours and the user wants the line where a test first failed. They press the usual Find shortcut
in the terminal and nothing happens. The only ways are to scroll through as many as 12,000 lines and read, or to select
everything, copy it, and search in an editor. On Linux there is no select-all key in a terminal either.

## Details

Confidence: confirmed from source that no search exists. Suggested bucket: `other`, a missing convenience with a clumsy
workaround. This is a feature request as much as a defect; triage may prefer a `TODO.md` entry.

The terminal's own commands are listed at `crates/gui/farhelm-gui/src/terminal/attached.rs:192-197` and in
`TERMINAL_KEYS` (`crates/gui/farhelm-gui/src/actions.rs:1296-1455`): the page keys, select all and copy (macOS), and the
pastes. `TerminalView` has no search apart from a helper for tests and staged captures (`find_shown`).

The whole history is already in the window's grid model, so a search can be local. It needs to handle wrapped lines, and
the anchor it scrolls to is lost on a resize today.

Possible cover: none. The non-goals in R-B9WN9 (`CONTRACT/global.md`) do not name it. `TODO.md`, "Mid term", has "Search
sessions by content or action", which is about finding a session and not a line within a terminal.

This came from the whole-product user-experience review, by source reading only.
