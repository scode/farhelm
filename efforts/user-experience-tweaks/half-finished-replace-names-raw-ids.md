# A half-finished Replace tells the two sessions apart only by internal ids the app never shows

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Replace first starts the new session and then deletes the old one. If the second step fails, for example because the
connection drops or a terminal was opened meanwhile, the user is left with two sessions that have the same title, folder
and agent. The message says something like "created replacement session 3f2c… but could not remove the original 91ab…;
both sessions still exist", or asks the user to "check 91ab… before deleting it or retrying". The app shows such ids
nowhere on a session, so the message does not tell the user which of the two rows to delete. A wrong guess deletes the
new agent.

## Details

`finish_replacement` in `crates/farhelm-helm/src/sessions.rs` writes three such messages: the definite failure and the
unknown outcome at about 5355-5370, and the failed copy of group, pin and mute at about 5298 ("the original {id} was not
removed"). The app shows them verbatim after "Replace: " (`crates/gui/farhelm-gui/src/session_list/outcome.rs:77-83`),
which `session_list/lifecycle_tests.rs` near 1629 pins. A search of the session list, its menu and the session pane
found no place that draws a session's id. Ids appear only on approval cards. A plain Replace copies the title.

The line is drawn on the old session's row. That is a real clue, but nothing says so. In the unknown case, if the old
session was in fact removed, the row goes and takes the message with it.

A fix words the message from the row it stands on: "The new session started, but this one could not be removed:
<reason>. Delete this one when you are ready." For the unknown case: "The new session started, but Farhelm lost contact
before this one was removed. If this one is still listed when the host is back, delete it." The ids can stay in the log
and in the replies that agents read.

Confidence: confirmed from source for the messages, and by search for the absence of ids. Suggested bucket: other,
because it is uncommon and the position of the line helps. One reviewer suggested high because the user has to make a
destructive choice.

R-WBB7X says "the reply names both ids", so the change needs a decision about that rule or separate words for the app.
R-5ET5A accepts that a failed removal can leave the old session for the user to check or remove by hand. It does not
address that the names are of no use for this. The "Not launched." lead in the launcher is a separate item,
`replace-with-says-not-launched-after-create.md`. This came from the whole-product user-experience review.
