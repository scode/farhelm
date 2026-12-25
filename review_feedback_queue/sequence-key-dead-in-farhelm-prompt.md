# The template sequence shortcut does nothing in an Antigravity (Farhelm) session's prompt box

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In sessions that run in a terminal, a user starts templates by pressing the sequence shortcut, typing a name and
pressing Enter. In an Antigravity (Farhelm) session the keyboard normally rests in Farhelm's own prompt box, where the
shortcut is Cut on a Mac and does nothing on Linux, even when the box is empty. No amber bar appears. A user who types
on from habit puts "review" in the prompt box, and Enter sends it to the agent. The Keyboard shortcuts overview lists
the shortcut without this exception.

## Details

`TEXT_FIELD_KEYS` (`crates/gui/farhelm-gui/src/actions.rs:328-345`) keeps the Linux shortcut from every text field, and
on a Mac the text field's own Cut comes first. New's fields have an exception for a field with nothing selected
(`on_unselected_prefix`, `crates/gui/farhelm-gui/src/components/text_input.rs:1294`, used at
`crates/gui/farhelm-gui/src/launcher/view.rs:1855`); the agent prompt box does not use it. The overview row is
`crates/gui/farhelm-gui/src/shortcuts.rs:231`. The website says that text fields outside New keep Cut, without
mentioning these sessions.

Fix: name the exception in the overview, or show a short hint when the shortcut is pressed in an empty prompt box.
Starting a sequence from an empty box would match the terminal. Decide it together with
`cut-without-selection-starts-sequence.md`, which reports harm from that same exception in New.

Confidence: the key handling is confirmed from source, not run. The unverified premise is that the user types on without
noticing that no bar appeared. Suggested bucket: other; one agent type, and the text is visible in the box before Enter.
Possible cover: R-NJ651 says that "a directly integrated agent's prompt editor is a text field and keeps its key". It
gives no reason and does not mention this consequence.

Source: the whole-product user-experience review of the commit above; source analysis only.
