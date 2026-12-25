# Setting up phone alerts never visibly says to subscribe on the phone, and the test still says it was sent

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Someone who has never used ntfy wants an alert on the phone. They turn it on, invent a topic, save and press Send test.
The page says "Test alert sent (Default)" and nothing arrives, because no phone is subscribed to that topic. No visible
text says to install the ntfy app or to subscribe. The user suspects the server, the topic or Farhelm.

## Details

The missing sentence, "Subscribe to the same topic in your ntfy app", exists only as the Topic field's help
(`crates/gui/farhelm-gui/src/settings/ntfy.rs:472`), which `field` passes to a hover tooltip (979). The visible text is
`INTRO` (97), which does not say where alerts arrive, and a warning about topics that are easy to guess. `tested_line`
(178) reports that the server accepted the message, which it does without any subscriber. The website's ntfy section
links ntfy.sh and does not mention the app or subscribing either.

Fix: one visible line in the card, with a link: "Install the ntfy app on your phone and subscribe to this topic." After
a test: "The server accepted the test. If nothing arrived, check that your ntfy app is subscribed to this topic."

Confidence: confirmed from source for the words. That ntfy accepts a message nobody is subscribed to is general
knowledge and was not checked. Suggested bucket: `other`, near `high`: it stops a first-time user at the last step, but
the tooltip or ntfy's own site has the answer.

Possible cover: none. R-YAFDH (`CONTRACT/notifications-alerts.md`) says only that Send test reports inline.

This came from the whole-product user-experience review of Farhelm at the reviewed commit, which read source,
specification and docs and ran nothing. Current main at the time of recording still has it.
