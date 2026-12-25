# A refused Restart advises throwing away prompts that Escape would give back

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user runs `/clear` and types the next prompt, which waits because the agent is slow to open the new conversation.
They press Restart to get things moving. It is refused: 'try again once they have been sent, or stop the agent to give
them up'. If the agent is stuck, waiting doesn't help, so they press Stop, and the chat keeps only the first 60
characters of what they wrote. Pressing Escape in the empty editor would have given back the whole prompt, and Restart
would then have worked.

## Details

Bucket: `other`. It is advice in an uncommon state. The text that is lost after a Stop is the subject of
`plans/queue/keep-typed-messages.md`, which will keep it.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source analysis only:
nothing was run.

`clear_holds_refusal` (`crates/farhelm-supervisor/src/service/core/direct_agents.rs:1023-1030`) names only those two
ways. Restart is held while a clear is under way and its queue is not empty, so taking the prompts back ends the
refusal. Escape does that for the newest queued prompt (`crates/gui/farhelm-gui/src/direct_agent/view.rs:4217-4290`,
`R-ATSYP`). An agent's end drops the queue with one shortened warning per prompt
(`crates/farhelm-supervisor/src/direct_agent/acp.rs:1915-1930`).

Verify with `a_restart_refuses_a_prompt_a_clear_holds_from_while_it_settles`
(`crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs`), adding a take-back before a second Restart.

Fix: say to press Escape in the empty prompt editor to take the waiting prompts back and then restart. If Stop is still
named, say that it discards them. A prompt another agent sent can be taken back the same way.

Confidence: confirmed from source for the text, the take-back and the drop. How often a clear stalls is not known.
Possible cover: `R-BWGME` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`) says that the user 'stops the agent
to give it up'. It gives no reason and does not mention taking the prompt back.
