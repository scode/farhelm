# A number question refuses .5 or 1,000 and only says to enter a number

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent asks for a number, such as a threshold or a timeout. The user types `.5` or `1,000` and presses Enter. The form
answers `Enter a number`. Nothing says that a leading zero is missing or that the comma has to go, so the user has to
guess.

## Details

`Form::value` in `crates/gui/farhelm-gui/src/direct_agent/question.rs:379-392` reads a number box with
`serde_json::from_str`. JSON's grammar has no leading or trailing decimal point, no leading plus and no digit grouping.
A whole-number box uses `str::parse` for an integer, which takes `+5` but refuses `1,000` and `5.0`. Each failure gives
the same words, `Enter a number` or `Enter a whole number`. The comment there says that what passes is what the wire can
carry, but the wire carries the parsed value and not its spelling.

A fix could read `.5`, `5.` and `+2.5` as the numbers they are, keeping only finite values, and give an example in the
refusal, such as `Enter a number without commas, such as 1000 or 0.5`. Commas can stay refused, since their meaning
differs by country.

Confidence: confirmed from source. Unverified premise: that an agent in use sends number fields. The recorded
Antigravity questions have none, but R-FW5K0 lists them as supported.

Suggested bucket: `other`. The user can get past it, and nothing is lost. R-2TX7X says only that the form checks whether
what was typed is a number at all, which `.5` is.

This comes from the whole-product user-experience review of the reviewed commit. It was read from source and nothing was
run. The code concerned is unchanged on main at `f3cacd97a`.
