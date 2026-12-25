# The menu of an ended session has no Restart and does not say where it is

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent has exited, or its host rebooted. The user right-clicks the session in the list, the usual place for actions on
it, and looks for Restart or Resume. The menu offers Clone, Replace with, Replace, Stop and Delete. Restart exists only
at the top of the opened session, and the menu does not say so. The user may conclude that the conversation cannot be
resumed, or choose Replace, whose hint reads "Fresh conversation, same settings", and give up a conversation that one
click elsewhere would have continued. On a sandbox or container session the menu can show Resume, which resumes the
machine and does not touch the conversation.

## Details

`RowMenu`'s contents (`crates/gui/farhelm-gui/src/session_list/menu.rs`, items built at about 1245-1268) list rename,
seen, pins, group, mute, the environment items, clone, replace with, replace, stop and delete. The documentation of
`session_list/restart.rs` says "The old row menu had no Restart, and neither does this app's", which explains the
history and gives no reason. The list itself can restart a session by another route: marking the one row makes the bar
for marked sessions offer Restart/Replace.

`SessionAvailability` (`session_list/availability.rs`) already works out Restart and Restart with for every row, with
the reason when they are unavailable. A fix offers Restart in the menu at least for ended and interrupted sessions,
greyed with its reason when it cannot resume, as the caret menu at the top of the session does.

Confidence: confirmed from source, not run. Suggested bucket: other, because Replace asks and names the lost
conversation, and the opened session has Restart.

R-08Z5Q says "The row menu omits Restart and Restart with". It gives no reason, so it specifies the omission and does
not accept this effect. A fix changes that rule, which is the maintainer's decision. This came from the whole-product
user-experience review.
