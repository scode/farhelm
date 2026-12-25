# Template names with accents or in Chinese, Japanese or Korean cannot be typed in a sequence

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A template may have a name in any language, but the sequence bar accepts only characters that one plain key press makes.
A Spanish user with a template "análisis" types "an" and then the accent key. On Linux the bar disappears, and the rest
of the word and Enter go to the agent. A user with a Japanese input method types a name and confirms it; the bar stays
empty and nothing says why. Characters that need Option on a Mac end the sequence too.

## Details

`classify` (`crates/gui/farhelm-gui/src/templates/armed.rs:110-166`) counts a dead key, or any key with a modifier other
than Shift, as a key outside the sequence. Text that an input method commits does not arrive as a key press at all. Over
a terminal, `commit_text` (`crates/gui/farhelm-gui/src/terminal/attached.rs:4539`) drops it while a sequence is active,
which the test `a_composed_commit_during_quick_launch_stays_out_of_the_terminal`
(`crates/gui/farhelm-gui/src/templates/armed_tests.rs:338`) pins. In New the same text goes into the focused field
instead of the sequence. New template names refuse only whitespace and a few unsafe forms, so such names are allowed.

Ways around it: the template's number key, the Cmd+J list, or typing the letters before the accent and pressing Tab when
that part is unambiguous.

Fix: hand committed text to the active sequence as typed characters, and keep the sequence open during a dead key.
Failing that, the bar should say that composed text is not accepted.

Confidence: confirmed from source and existing tests, not run. How each platform's input method delivers its keys was
not observed. Suggested bucket: other; it needs such a name together with the sequence, and other routes exist. Possible
cover: R-52JBW names a known gap about keeping composed text away from the terminal, and R-TWPXK describes the
mechanism. Neither says that names which cannot be typed are accepted. The passing on of keys after a cancel is
`stray-key-hands-sequence-to-agent.md`.

Source: the whole-product user-experience review of the commit above; source analysis only.
