# Settings doesn't tell screen readers that changing the alert server clears the saved token

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

In Settings, a screen reader user who changes the notification server is not told that saving will clear the saved
token. The same goes for why a credential's Delete is unavailable.

## Details

Bucket: `other`. Two explanations are missing for screen reader users. The unannounced one costs a saved notification
token, which the user can enter again. If clearing that token unannounced counts as losing a credential, it is higher.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-components-1/f7`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-R42A3's gap list names approval text only.

Location: `crates/gui/farhelm-gui/src/settings/ntfy.rs:1293`

These lines are drawn with `choices::help` (settings/choices.rs:706), a plain div around a bare string. GPUI makes no
accessibility node for either, and does not copy painted text into another node (`Interactivity::write_a11y_info`,
vendor/gpui/src/elements/div.rs:3710-3793).

- settings/ntfy.rs:1293: "Changing the server clears the saved token when you save" gets an id and no role, so it has no
  node. It shows when a token is saved, the server was changed and no new token was typed.
- settings/credentials/editor.rs:543: "Delete is unavailable while a recipe or SSH host uses this credential." has no
  node. Neighbouring code does it properly: card::help (settings/card.rs:113) sets a Label role and value, and the
  credential storage warning sets a Note role and name (credentials.rs:777). Why it is wrong: R-R6TZG
  (CONTRACT/keyboard-focus.md): "All consent, warning and status text shown in the desktop app is exposed to assistive
  technology". How to verify: with a token saved, change the server in a window test and look for a node whose label or
  value is the warning. Fix: use card::help for both. Limits: only lines drawn through the Settings help helpers were
  checked. The rest of the app was not searched for status roles without a name. Basis: source reading only; no screen
  reader was run.

Reviewer's bucket suggestion: other. The token can be entered again. The token line is the one that could argue for
high. Confidence: confirmed by source. Possible cover: R-R42A3's gap list names approval text only. The confirmation
questions, the window notices and the recipes and credentials loading lines have the same cause, with different places
to fix.
