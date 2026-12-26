# A reply typed to a permission request is only marked as queued

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The agent asks to run a command. The user types `please use the other folder` and presses Enter, believing that they
have answered. The message moves to a dim row marked `queued`, and the status still says `Waiting for your answer`. The
agent sits idle until the user picks one of the answers, and nothing says so. A user who switches to another session
leaves it stalled.

## Details

`send_prompt` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:4082-4117`) handles the same mistake when a question
form waits. Its comment says that the user may think they are answering, and it keeps the draft and says
`Answer the agent's question first. Your draft is kept here.` The next sentence of the comment says that a prompt behind
a permission is held as ever. The host then holds the prompt while any request waits (R-S4ME6), and the row's only
status is `HELD_SUFFIX` (`local_rows`, 9080-9126). The test `a_pending_permission_request_holds_a_mid_turn_prompt` pins
that the prompt is sent and queued.

A fix could mark the row `queued until you answer the request above`, or treat the draft as the form does. The second
would stop users from queueing a prompt on purpose, which the docs describe (`agents/antigravity.md`), so the wording is
the smaller change.

Confidence: confirmed from source and that test. Suggested bucket: `high`: replying in words is ordinary, and it stalls
the agent while the user believes they have answered. If they then press Enter again,
`second-enter-approves-permission-request.md` follows.

Possible cover: R-ATSYP and R-7SXR6 specify that a prompt waits while a request does. Neither accepts that the wait goes
unexplained.

This comes from the whole-product user-experience review of the reviewed commit. It was read from source and nothing was
run. The code concerned is unchanged on main at `f3cacd97a`.
