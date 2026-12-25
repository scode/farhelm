# When a conversation was not captured, Farhelm offers only Replace although Restart with could reopen it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

After a reboot or a crash, a Claude, Codex or other terminal session whose conversation Farhelm did not record says that
Restart cannot resume it and that the user should choose Replace, which starts over. The agent usually still has the
conversation, and "Restart with..." in the same menu can reopen it when given its ID. Nothing says so, and users give up
work they could have continued.

## Details

The words come from `not_captured_clause` in `crates/gui/farhelm-gui/src/session_list/restart.rs:263-285`, which feeds
both the card of an interrupted session and the help of the greyed Restart. `restart_with_pointer` in the same file adds
the hint about Restart with only for agents that Farhelm talks to directly, and returns nothing for terminal agents. The
test at `crates/gui/farhelm-gui/src/session_pane/card_tests.rs:242` pins the difference. The supervisor's refusal
(`crates/farhelm-proto/src/lib.rs:1871-1880`) and the notification about a missing report also name only Replace or
feedback.

Restart with is offered for every session started from the Agent tab with a resume command, captured or not
(`crates/gui/farhelm-gui/src/launcher/entry.rs:405-428`). Its form then asks for the ID
(`launcher/view/more_options.rs:352-362`). A session started from the Command tab does not have this route (R-GAJC1), so
its words can stay.

To verify, compare the card of an interrupted Claude session without a captured conversation with its Restart menu.

Fix: wherever Restart with is offered, name it before Replace, for example: "If you have the conversation's ID, Restart
with... can reopen it." Say how to find the ID for agents that list their conversations.

Suggested bucket: other. The conversation survives in the agent's own history, and the cost is misleading advice at a
bad moment. Confidence: confirmed from source.

Possible cover: R-1DHJ0 (`CONTRACT/session-view.md`) specifies the words and gives the pointer only to directly
integrated agents, with no reason for leaving the others out. R-0B625 describes the form that asks for the ID.

Found by the whole-product user-experience review of the commit above, by reading source and rules; nothing was run.
