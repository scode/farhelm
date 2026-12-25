# A slash menu closed by a click or a session switch doesn't come back

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You pick `/model` and the list of models opens. You click the conversation to check something, which closes the list,
then click back into the prompt. It still reads `/model `, but no list appears. You press Enter: nothing is sent,
nothing opens and nothing is said, however often you press it. With a partial name such as `/mod`, Enter a moment ago
would have run the highlighted command, and now it sends "/mod" to the agent and spends a turn. After you picked an
agent's own `/clear` and looked at another session, Enter answers "That command is no longer shown. Choose again." with
no list on screen. Only editing the text brings the list back, and nothing says so.

## Details

`follow_slash` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:5125-5170`) opens the menu only for the user's own
edit. A press outside closes it until the next one (`crates/gui/farhelm-gui/src/direct_agent/slash.rs:1316-1318`). With
the menu closed, Enter on `/model ` puts the same text back and asks for no menu (view.rs:5318-5331). A partial name
reads as an ordinary prompt (`typed`, slash.rs:750-785). The "Choose again" refusal is `PICK_GONE_TEXT` (view.rs:1099,
raised from `submit` at 4050) and repeats at every Enter until an edit.

A session switch has a further trap: the restored draft puts the caret before the slash, so what is typed next lands in
front of it and no menu opens. That caret problem is recorded separately.

A fix is to open the menu again when Enter fills in `/model` or `/effort`, when "Choose again" is shown, and when the
prompt is clicked or focused over a slash draft whose menu the user didn't close with Escape. The first two are enough
to end the dead ends.

Confidence: confirmed from source and tests.

Suggested bucket: `other`. An edit after the slash gets out of it, and the worst case costs a turn.

Possible cover: `R-51AQN` in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` says that the menu "opens only on
the user's own edit" and that the view's own changes never open it. It explains why Enter must refuse a lost pick. It
gives no reason for leaving the user without the list, and doesn't mention that Enter can do nothing at all. A fix
changes that rule.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
