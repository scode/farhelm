# Stopping a turn at once starts the agent on the queued prompts

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The agent asks for a permission. The user queues two follow-ups that assume it will go ahead. Then they see that the
agent is on the wrong track and press Ctrl+C, or Stop turn under a question. The turn ends as cancelled and both
follow-ups are sent at once, so the agent works again on something that no longer makes sense. The user has to stop it a
second time. Escape behaves differently: it first gives the queued prompts back.

## Details

Bucket: `other`. The prompts are listed as queued and a second stop works, but unwanted work can begin.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source analysis only:
nothing was run.

`end_turn` (`crates/farhelm-supervisor/src/direct_agent/acp.rs:3518-3556`) sends the held prompts after every turn that
ended in the ordinary way, a cancelled one included. `send_queued` (`acp.rs:3497`) goes on while the agent takes
prompts, and Antigravity takes them during a turn, so all of them go. In the app `interrupt` cancels 'leaving the queue
alone' (`crates/gui/farhelm-gui/src/direct_agent/view.rs:4289-4322`), and the Stop turn button's help says only 'Stop
the agent's turn and withdraw its questions' (`direct_agent/view/question_dock.rs:1085-1112`).

Verify with `a_held_prompt_waits_for_everything_asked_of_the_user`
(`crates/farhelm-supervisor/src/direct_agent/acp/tests/questions.rs`), whose 'stopped' case pins the send.

Fix: after a cancel by the user, keep the queue waiting until they send or take back a prompt. The smaller change is to
say on the button, and beside the queue, that the queued prompts are sent next.

Confidence: confirmed from source and the pinned test, assuming that the agent answers the cancel. Possible cover:
`R-S4ME6` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`): after a cancel 'held prompts go when it has'
ended. It specifies the release and gives no reason. `ctrl-c-interrupts-next-queued-turn.md` is another defect, a late
press that hits the next turn.
