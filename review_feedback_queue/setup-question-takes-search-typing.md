# The Restart setup question takes the keyboard from the launcher's search box

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In the launcher's search box a user can type "grok", press Enter and go straight on with the next word. If Restart setup
is off for that agent, a question appears a moment later and moves the keyboard to its Cancel button. The next word goes
nowhere, and Enter then presses Cancel, so the question disappears before it was read. Someone who types a little faster
does not see this, which makes it look random.

## Details

Taking a search result deliberately leaves the keyboard in the box ("The box keeps focus for the next word",
`take_search_row` in `crates/gui/farhelm-gui/src/launcher/view/search.rs:441`). It then chooses the agent, which starts
the setup check (`launcher/view/choices.rs:121-133`; model rows do the same at `search.rs:623` and `:647`). The check
remembers the moment of the pick (`launcher/view/hook_question.rs:188`) and, when the answer arrives, asks the question
with it (`:208`). The question then moves the keyboard to Cancel unless the user has pressed a key or clicked since the
pick (`crates/gui/farhelm-gui/src/prompt.rs:1784-1790`). A user who pauses to look at the result has not, so the
keyboard moves.

To verify, turn setup off for Grok, open the launcher, type "grok", press Enter, wait a second, then type "high" and
press Enter.

Fix: when the agent was picked from the search box, show the question without moving the keyboard. The launcher already
holds Launch until the question is answered, so nothing would be skipped.

Suggested bucket: other. It needs one of two agents without its setup, keyboard search and an ordinary pause. The loss
is one word and a question that is asked again later. Confidence: confirmed from source, not observed running.

Possible cover: R-DJG9G and R-8E0C9 specify when a result may take the keyboard. R-1AA63 allows it for a result the user
sat and waited for, and this question is not one. None discusses a question that arrives while the search box is in use.

Found by the whole-product user-experience review of the commit above, by reading source and rules; nothing was run.
