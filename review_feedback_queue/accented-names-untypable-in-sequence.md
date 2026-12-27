# Template names with accents or in Chinese, Japanese or Korean cannot be typed in a sequence

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A template may have a name in any language, but the sequence bar accepts only characters that one plain key press makes.
With an input method running, text it composes never reaches the bar: a user types a name, confirms it, and the bar
stays as it was with nothing to say why. Characters that need Option on a Mac are ignored in the same silent way. A Mac
accent key adds the bare accent and then the plain letter, so `análisis` cannot be typed either.

## Details

On Linux `classify` (`crates/gui/farhelm-gui/src/templates/armed.rs`) ignores a dead key, and on a Mac it ignores Option
with a character. Both keep the bar open (R-RQRZR). On a Mac an accent key without Option adds its own accent to the
word and the letter follows separately, so `análisis` comes out as `an´alisis`. On Linux without an input method, the
letter that finishes a dead key arrives as an ordinary key with its accented character and is added. Text that an input
method commits does not arrive as a key press at all. Over a terminal, `commit_text`
(`crates/gui/farhelm-gui/src/terminal/attached.rs:4539`) drops it while a sequence is active, which the test
`a_composed_commit_during_quick_launch_stays_out_of_the_terminal`
(`crates/gui/farhelm-gui/src/templates/armed_tests.rs:338`) pins. In New the same text goes into the focused field
instead of the sequence. So does the bare accent of a Linux dead key when the next key does not finish it (Backspace,
Escape, or a letter without such an accent), or when a click interrupts it. New template names refuse only whitespace
and a few unsafe forms, so such names are allowed.

Ways around it: the template's number key, the Cmd+J list, or typing the letters before the accent and pressing Tab when
that part is unambiguous.

Fix: hand committed text to the active sequence as typed characters. On a Mac, also let an accent key compose with the
next letter. Failing that, the bar should say that composed text is not accepted.

Confidence: confirmed from source and existing tests, not run. How each platform's input method delivers its keys was
not observed. Suggested bucket: other; it needs such a name together with the sequence, and other routes exist. Possible
cover: R-52JBW names a known gap about keeping composed text away from the terminal, and R-TWPXK describes the
mechanism. Neither says that names which cannot be typed are accepted.

Source: the whole-product user-experience review of the commit above; source analysis only.
