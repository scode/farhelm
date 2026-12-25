---
kind: fixed
---

On a Mac, terminals and agents now start with a UTF-8 language when nothing else has set one, so tools such as `ls` no
longer show question marks for file names with accents or Japanese in them. Your shell's startup files can still choose
another language, unless they do so only when none is set.

The language is `en_US.UTF-8`, whatever the Mac itself is set to. On a Mac whose own system startup files give zsh
`C.UTF-8` when no language is set, zsh sessions change to `en_US.UTF-8`, which can change how names are sorted and dates
are written. Sessions that are already running keep what they have until they are restarted, but new
tabs in them get the language.
