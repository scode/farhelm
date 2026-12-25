# The question about setting up Restart does not say what the user gains or loses

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The first time a user picks Grok Build or Antigravity, Farhelm asks "Set up Restart for Grok Build 2.x?". The text says
only that hooks will be installed in that agent's configuration on every host and will stay there. It does not say that
without them Farhelm cannot bring a session back into the same conversation after a crash or a reboot. The user has to
choose between a lasting change and "Launch without" without knowing what either one costs.

## Details

The whole body of the question is the consent text at `crates/gui/farhelm-gui/src/hook_setup.rs:107`, shown by
`crates/gui/farhelm-gui/src/launcher/view/hook_question.rs:298`. The hover help of the answers adds only "Turn on
automatic Restart setup" and, for "Don't ask again", that it dismisses the prompt and the session hint
(`hook_question.rs:277-316`). The sentence a user needs comes after the choice, in the strip above a session that was
launched without setup (`crates/gui/farhelm-gui/src/session_pane/hook_band.rs:207-212`). A user who answered "Don't ask
again" never sees that strip.

Settings has the same gap and uses other names. The switch is "Set up conversation hooks on all hosts"
(`crates/gui/farhelm-gui/src/settings/hook_settings.rs:8-9`), the reminder is "Offer hook setup reminders"
(`settings/choices.rs:368` and `:394`), the question says "Restart setup" and the strip says "conversation tracking".
Nothing visible tells the user that these are one feature.

To verify, open the launcher on a fresh profile, pick Grok Build and read the question, then find the matching switch in
Settings.

Fix: begin the question with the cost of declining, for example "Without this, Farhelm can't restart a Grok Build
session into the same conversation", and follow with the lasting change. Say the same beside the Settings switch, and
use one name in all four places.

Suggested bucket: other. This is wording, and the choice can be changed in Settings for later sessions. Confidence:
confirmed from source.

Possible cover: R-0WHNW (`CONTRACT/agent-integration.md`) requires the question to explain the lasting change. It does
not say the benefit may be left out. The queued item about the wording of the strip above the session concerns only that
strip.

Found by the whole-product user-experience review of the commit above, by reading source and rules; nothing was run.
