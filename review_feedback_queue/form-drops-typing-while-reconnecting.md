# Words typed into an answer while the connection is down are thrown away

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user is answering a question from an agent on a remote host while the connection drops for a few seconds. Looking at
the keyboard, they type on. The words from that time are missing from the answer, and nothing says so. The same drop
while they write a prompt loses nothing.

## Details

`sync_field` runs on every draw and calls `set_read_only(!live || dock.sending, cx)` on the form's text box
(`crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:610-612`). It is the only such call in the view, so the
prompt editor stays editable while the connection is down and only its sending is refused. The reconnect card says that
it will reconnect automatically (`crates/gui/farhelm-gui/src/terminal/chrome.rs:52-56`) and nothing about typing.

Locking the text box for the connection protects nothing: `dock_ready` and `go` already refuse to send or move on while
the view isn't live. A fix would make the box read-only only while an answer is on its way.

Confidence: confirmed from source that the box is read-only then. That the keys are dropped and not kept follows from
that and was not observed.

Suggested bucket: `other`: the card is plain to see, and the words can be typed again.

Possible cover: R-YC4WY says 'An answer on its way locks the form until the host settles it.' Nothing there locks a form
because the connection is down.

This comes from the whole-product user-experience review of the reviewed commit. It was read from source and nothing was
run. The code concerned is unchanged on main at `f3cacd97a`.
