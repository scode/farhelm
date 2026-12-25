# A screen reader user is not told that the open agent asks something

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A person using a screen reader sends a prompt and waits in the empty prompt box. The agent asks a question, or asks
permission to run a command. The screen shows it, but nothing is spoken and no sound plays, because the session is open.
The agent waits for them while they wait for the agent. When they start typing, the first key may answer: a, y or n
answers a permission request, and in a question form Enter, Space or a digit picks an option or moves on.

## Details

Suggested bucket: `highest`, uncertain. With the prompt box empty and 400 ms gone since the request appeared, a message
that starts with "a" answers allow always and one that starts with "y" allows once (`direct_agent/view.rs:4555-4601`). A
user who was never told of the request can approve a command that way. `first-letter-answers-permission-request.md`
records the same keys in `highest`, also uncertain, for users who can see the request, and not being told makes it
worse. If an unintended approval does not count as a security consequence, this is `high`: the agent stops, and these
users have no sign of it. The question form alone, without permission requests, is also `high`. Likely: the roles, the
focus and the keys are confirmed from source, and no screen reader was run.

Paths are under `crates/gui/farhelm-gui/src/` unless they say otherwise, with line numbers from the reviewed commit.

The form that replaces the prompt box is a group named "Agent question"
(`direct_agent/view/question_dock.rs:1213-1217`). It takes no focus when it opens (R-YC4WY), and focus stays on the
prompt box that is no longer drawn. The bar for a permission request has no role on its outer element. The line that
says "Waiting for your answer" is a plain label (`direct_agent/view.rs:8054-8110`). A comment there gives the reason: a
status would announce every turn and plan step. That reason does not apply to a request that needs an answer.

The sound that marks a waiting session does not play for the session that is open while its window is active (R-KTGQA).

Possible cover: R-54J4H (`CONTRACT/keyboard-focus.md`) notes as a known gap that it "does not settle how each kind of
waiting item announces itself". It gives no reason for silence. R-GF2M4 says that waiting items announce themselves and
wait.

Verify by checking for a live label when a request or a form arrives. Fix: announce each arrival once, for example
"Permission request: " and the title, or "The agent asks: " and the message. Use a live label with a value that is
separate from the activity line. Leave focus where it is.

On 2026-12-24 the maintainer answered the triage question "Should everything work with only the keyboard, and be read
out by a screen reader?" with "Fix them all" for 20 other recorded findings. This one was not among them.

This comes from the whole-product user-experience review at the reviewed commit. It was read from source and not run.
The defect was still on main on 2026-12-24.
