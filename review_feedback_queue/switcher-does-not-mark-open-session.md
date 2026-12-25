# The quick switcher does not show which session is already open and often selects it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user works in one session, whose agent has just started on a prompt, and opens the quick switcher to go back to the
one they were in before. The current session is first and already selected, and nothing says that it is the current one.
Enter closes the switcher and nothing has changed. With several similar titles they cannot tell whether the switch
failed or they picked the wrong row.

## Details

`result_row` (`crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:1563`) is given no information about the open
session, and `result_help` (about 1697) says "Open this session" for it as well. The first selection is always the first
row of the helm's activity order (`QuickSwitcher::new`, `selected: 0`). The preferences already hold the order in which
sessions were visited, which automatic selection uses (`crates/gui/farhelm-gui/src/session_list/selection.rs:216-232`).

Verify by opening the switcher while the open session is the most recently active one.

A fix marks the open session's row as open and, with nothing typed, starts the selection on another session, ideally the
one visited last.

Confidence: confirmed from source for the missing mark. How often the open session is first is likely and was not
observed. Suggested bucket: `other`; a small, repeated annoyance.

Possible cover: R-6HPXC and R-4F4BY (`CONTRACT/desktop-chrome-and-ui.md`) specify activity order with nothing typed and
that the first match starts selected. No rule covers the missing mark.

This comes from the whole-product user-experience review.
