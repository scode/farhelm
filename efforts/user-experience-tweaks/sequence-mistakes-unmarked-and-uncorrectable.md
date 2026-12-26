# A mistake in a template sequence is not shown and cannot be taken back

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user combines templates by typing their names in the amber sequence bar. They type "codex", Space, "myprjo", Space,
"fast". The misspelled name becomes a chip that looks exactly like the valid ones. If they notice, Backspace deletes
letters of the last word and then stops: it never removes a queued chip, and the bar does not say so. Pressing the wrong
number key has the same effect. If they do not notice, Enter closes the bar and opens New with "No template matches" and
none of the templates applied, so everything must be typed again. A name that matches several templates behaves the same
way.

## Details

`Sequence::input` (`crates/gui/farhelm-gui/src/templates/sequence.rs:137-165`): Space queues any word, and Backspace
only shortens the unfinished word. `view` (`:180-213`) draws every queued word as `Chip::Name`, the same as a resolved
template, although the current names are passed in and unbound number keys do get their own "Unbound key N" chip. For a
word in progress, no match simply shows no list, and more than five matches are cut to five without saying so (`:199`).
`enter` (`:220`) is all or nothing. The hints (`crates/gui/farhelm-gui/src/templates/armed.rs:71-73`) mention none of
this.

Fix: mark a queued or finished word that matches no template or several, the way unbound keys are marked; let Backspace
with no word in progress remove the last queued entry; and show that the candidate list was cut. Verify with a typo, an
ambiguous prefix and a wrong digit.

Confidence: confirmed from source, not run. Suggested bucket: other; Escape or a retry recovers it, and a few typed
words are lost. Possible cover: R-93XYS says that Backspace removes "the last character of the unfinished word, never a
queued entry", and R-G97KT that an unknown word refuses the whole sequence. Both specify it, and neither says why or
accepts the cost. The website mentions the Backspace rule; the application does not. Pressing an arrow or
Shift+Backspace instead is worse and is recorded in `stray-key-hands-sequence-to-agent.md`.

Source: the whole-product user-experience review of the commit above; source analysis only.
