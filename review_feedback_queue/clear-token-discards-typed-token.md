# Typing a new ntfy token and also turning on Clear saved token saves no token

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user replaces an expired ntfy token. They paste the new one, see Clear saved token below it, and turn that on so that
the old one goes. The field turns read-only but still shows the dots of the pasted token. Save says "ntfy alert settings
saved", and Farhelm now has no token at all. On a server that needs one, later alerts are refused, and nothing in the
app reports that.

## Details

`Form::save` sends an empty token whenever the switch is on, whatever was typed
(`crates/gui/farhelm-gui/src/settings/ntfy.rs:257`). `hold` (736) makes the field read-only but leaves its text. The
placeholder "Saved token will be cleared" (`sync`, 775) cannot show behind typed text, and `TOKEN_CLEAR_HELP` replaces
only the field's hover help. A new token replaces the saved one by itself, so the switch is never needed here, but the
form does not say so. The switch is also offered when no token is saved, where it creates an unsaved change that does
nothing.

Fix: empty the field when the switch goes on, or turn the switch off when a token is typed, and show the switch only
while a token is saved.

Confidence: confirmed from source, not run. Suggested bucket: `other`: it takes an unnecessary, if natural, extra step,
and the user can paste the token again. The silent refusals afterwards are the subject of
`failing-phone-alerts-never-reported.md`.

Possible cover: none. R-FN3SH (`CONTRACT/notifications-alerts.md`) says only that the form allows replacing or clearing
the token.

This came from the whole-product user-experience review of Farhelm at the reviewed commit, which read source,
specification and docs and ran nothing. Current main at the time of recording still has it.
