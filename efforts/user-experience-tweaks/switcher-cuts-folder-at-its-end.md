# The quick switcher cuts long folders at the end and never shows the full path

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user has several sessions with similar titles in deep folders. They open the quick switcher and type part of a
folder's name. The rows show the same beginning of the path followed by dots, so the part that differs, and the letters
that matched, are out of view. Resting the pointer on a row shows the agent, the status and the age, but not the folder.
They have to open the sessions one by one or go back to the sidebar, which cuts such paths at the start.

## Details

The folder is drawn with an ellipsis at its end (`crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:1608-1618`),
after a host name that may take up to 40% of the line (1601-1606). The sidebar draws the same value with
`text_ellipsis_start` (`crates/gui/farhelm-gui/src/session_list/row.rs:1030-1041`), which keeps the last part.
`result_help` (about 1697-1734) builds lines for the agent, status and age only.

Verify with a folder longer than the line.

A fix cuts the folder at its start here too and adds the host and the full folder to the hover help.

Confidence: confirmed from source, not run. The length at which a path is cut was not measured. Suggested bucket:
`other`; it needs long paths, but then the second line loses its purpose.

Possible cover: R-KBCWJ (`CONTRACT/desktop-chrome-and-ui.md`) lists the hover contents without the folder. R-SEM24
(`CONTRACT/session-status-row.md`) says that a shortened directory is never the only place it is shown, but it describes
the sidebar row.

This comes from the whole-product user-experience review.
