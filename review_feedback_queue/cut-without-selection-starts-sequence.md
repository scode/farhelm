# On a Mac, Cut with nothing selected in New starts a template sequence that takes the typing

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A Mac user writes a longer first message in New and presses Cmd+X with nothing selected, either because their code
editor cuts the whole line that way or because they think a word is still selected. Nothing is cut. An amber bar for
combining templates appears at the bottom of the window and takes the keyboard. If they look at the prompt and go on
typing, no letter arrives. A click ends the mode and the typed words are gone. Enter ends it with a refusal about an
unknown template, and a digit typed first queues that numbered template for the form. Cut in the Edit menu does the
same.

## Details

Every field of New is made by `launcher_input` (`crates/gui/farhelm-gui/src/launcher/view.rs:1844-1858`), which starts a
sequence through `on_unselected_prefix` (`crates/gui/farhelm-gui/src/components/text_input.rs:1294`). On a Mac the field
takes the Cut action when its selection is empty, and the Edit menu sends the same action. The sequence then captures
every key (`on_key`, `crates/gui/farhelm-gui/src/templates/armed.rs`), a click drops it, and nothing hands the typed
characters back. Linux is not affected, because its sequence shortcut is Ctrl+Shift+X and Ctrl+X stays Cut. The website
contradicts itself: `keyboard-shortcuts.mdx:102` says that Cmd+X is a standard editing key in every text field, New
included, while line 42 of the same page gives the exception.

Fix: leave Cmd+X alone in New's prompt and command boxes, or in all its text fields, and start a sequence there from
another control. At the least, Cut from the Edit menu should never start one. Decide it together with
`sequence-key-dead-in-farhelm-prompt.md`, so that text fields follow one rule.

Confidence: confirmed from source, not run. How often users press Cut with nothing selected is an assumption. Suggested
bucket: other; the bar is visible, Escape or a click leaves it, and only the text typed meanwhile is lost. Possible
cover: R-NJ651 and R-V68XJ specify it, the second one for the Edit menu too; the text read gives no reason that accepts
this effect. `block-selection-with-empty-top-row-ignored.md` is another trigger of the same mode, and fixing it leaves
this one. Holding Cmd+X after a cut no longer starts one (R-22S0V).

Source: the whole-product user-experience review of the commit above; source analysis only.
