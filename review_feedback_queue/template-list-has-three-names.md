# The Cmd+J template list goes by three names, one of them the name of another dialog

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user who wants to edit a template opens Keyboard shortcuts, reads "Templates" next to Cmd+J (Ctrl+Shift+J on Linux)
and presses it. They expect the Templates window behind the sidebar's Templates button. They get a list titled "Template
launcher", in which Enter starts the highlighted template at once. The Close button's help there says "Close the quick
switcher", which names a dialog they did not open.

## Details

`crates/gui/farhelm-gui/src/shortcuts.rs:222` names the row "Templates".
`crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:868` titles the list "Template launcher", and `:1102` uses
"Close the quick switcher" in both modes. The user documentation calls it "the template list"
(`website/src/content/docs/docs/using/launch-templates.mdx`, `keyboard-shortcuts.mdx`).

Fix: use one name in the shortcuts overview, the title and the Close help, distinct from the Templates window, and
choose the Close help by mode. Verify by reading the three strings.

Confidence: confirmed from source, not run. Suggested bucket: other; it is wording, although an Enter pressed by mistake
there starts a session. Possible cover: none found. R-KC5PG names the sidebar's Templates control only.

Source: the whole-product user-experience review of the commit above; source analysis only.
