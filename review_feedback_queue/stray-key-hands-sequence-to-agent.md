# A keypad digit, arrow or Shift+Backspace in a template sequence sends the rest of the typing to the agent

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

While a template sequence is being typed, the keyboard belongs to the amber bar. Several ordinary keys end that at once
and without a message. The bar says "Type names or number keys", so a user with a full keyboard presses 3 and Enter on
the numeric keypad. The bar disappears, and "3" and Enter go to the agent, as a message or as the answer to a numbered
question it had open.

The same happens to a user who presses an arrow to pick one of the names listed under the bar, or to go back to a typo,
and to one who still holds Shift while pressing Backspace. The key, the rest of the name and Enter reach the agent. No
template starts, and the only sign is that the bar went away.

## Details

`classify` (`crates/gui/farhelm-gui/src/templates/armed.rs:110-166`) returns `Key::Other` for keypad digits
(`:146-147`), for arrows and other editing keys, and for Backspace and Tab with Shift held (`:152`); Space does accept
Shift. `on_key` (`:347-350`) then ends the sequence and lets the key through, and nothing captures the keys that follow.
`armed_tests.rs:139` and `:505` pin this. The module docs say the keypad rule was kept from the old application so that
a word never starts with a keypad digit by accident. The hints at `:71-73` say "number keys" without an exception. The
website says that typed keys never reach the terminal while a sequence is active, and names only Escape, a click and
switching windows as ways to end it (`website/src/content/docs/docs/using/launch-templates.mdx`).

Fix: treat a keypad digit as that number and Shift+Backspace as Backspace. Take arrows, Home, End and Delete without
effect, or let arrows move through the listed names. If a key must cancel, keep the keyboard until Escape or Enter, or
show that the sequence was cancelled. Chords such as Ctrl+C can keep passing through. Verify each key over a terminal
and check what the terminal receives.

Confidence: the routing is confirmed from source and tests, not run. Unverified: that a user keeps typing after the bar
has gone. Suggested bucket: `highest`, uncertain. The bar's own hint invites the keypad, and the Enter that follows can
approve a pending command. Codex's captured permission screen has "1. Yes, proceed" selected and says "Press enter to
confirm" (`crates/farhelm-supervisor/tests/fixtures/screens/codex/0.166.0/waiting-permission.txt:38-42`), and Claude
Code's opens on "1. Yes"
(`crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.319/waiting-permission.txt:26-31`). Down and then Enter
would take the second choice, which in both also allows similar actions from then on. It needs such a question to be
open. Triage found that `high` "fits better" for a similar approval by a stray Enter, so it may lower this one too. That
finding, `history-walk-blocks-permission-arrows.md`, has since been fixed in pull request 6171 and is no longer in the
queue; its outcome is in `TRIAGE_OUTCOMES_ARCHIVE.md`.

Possible cover: R-APRGK says that keys which are not part of the sequence "cancel and reach their normal target",
R-RQRZR repeats it, and R-1SFYJ excludes the numeric keypad. None gives a reason that accepts input landing in the
agent.

Source: the whole-product user-experience review of the commit above; source analysis only.
