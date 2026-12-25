# The slash menu's key hint is hidden in ordinary sessions

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You type `/` in an ordinary session, whose strip shows Model, Effort and Permissions. The menu opens with `/clear`
highlighted. Farhelm has a line that explains the keys: Enter runs the row, Tab only completes it, Escape closes the
menu. It isn't shown, because the settings take its place. Many programs complete on Enter, so you press it, and the
command runs.

## Details

The strip draws a key hint only while it has neither a setting nor a queued prompt to show
(`crates/gui/farhelm-gui/src/direct_agent/view/prompt_strip.rs:663-670`), and the menu's own hint (`SLASH_KEYS_TEXT`,
`crates/gui/farhelm-gui/src/direct_agent/view.rs:1105`) is inside that condition. The menu draws headers and rows only.

A fix is to draw the keys at the foot of the menu, or to let the hint take the strip's place while the menu is open.

Confidence: confirmed from source. That the shipped agent always reports at least one setting was not verified.

Suggested bucket: `other` by itself. It makes an accidental `/clear`, recorded separately, more likely.

Possible cover: `R-P8XKC` in the app's direct agent contract specifies the condition, "there only while the strip has
neither a setting nor a queued prompt to show", without a reason. Its summary says that the hint "names the menu's keys
while it is drawn". The queue item `trailing-status-line-hints-highlighted-row-when-none.md` is about the hint's words
when no row is highlighted.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
