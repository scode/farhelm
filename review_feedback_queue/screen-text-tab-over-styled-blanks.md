# The screen text used for agent status reads a tab as spaces over linked or underlined blanks

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm reads a plain-text copy of the screen to work out an agent's status. That text can show spaces where its own
format calls for a tab, if the blank cells under the tab were printed with a link or a colored underline. No status
mistake is known to follow from it.

## Details

Bucket: `other`. A text-format difference with no known effect on what the user sees.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `terminal-emulator-1/f4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: No cover. The `screen` module lists tabs as "the one inexact part" of the format, but its
listed cases are erases, shifts and changed tab stops, not this one.

Location: `crates/farhelm-terminal-emulator/src/screen.rs:122`

`is_blank` (`screen.rs:122-124`) requires cell.zerowidth()`.is_none()`. `Cell::zerowidth`
(`vendor/alacritty_terminal/src/term/cell.rs:360-362`) returns Some(empty slice), not None, whenever the cell has an
extra at all, which an underline color or a hyperlink also creates. So a printed space with either is not blank here,
and a tab whose span includes one prints as a space followed by the span's spaces instead of one tab
(`screen.rs:75-86`). The module's contract says a tab over blank cells is one tab character and that blankness ignores
colors (`screen.rs:17-29`); its listed inexact cases (35-43) are erases, shifts and changed tab stops, not this. The
painter handles the same trap correctly with `is_none_or`(<[char]>::`is_empty`) (`snapshot/v1/paint.rs:471-475`). Route:
print spaces under OSC 8 or SGR 58, return to column 0, send HT. Fix: compare with `is_none_or`(`is_empty`). R-DRWQE
defines the format.

Reviewer's suggested bucket: other. A text-format difference with no established user-visible consequence; it would move
up only if a status reader were shown to depend on such a tab. Confidence: confirmed from source, not executed.

Possible cover: none known (the module's 'Tabs are the one inexact part' paragraph does not list this case).
