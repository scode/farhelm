# Restarting while the agent waits for an answer erases the question

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user comes back to a session that is waiting for them, thinks it is stuck and presses Restart. It goes ahead at
once, since the agent isn't working. The question is gone. The chat shows the earlier messages and 'Restarted: the
conversation continues below', and nothing follows. The user can no longer read what the agent had asked, and waits for
work that won't go on until they write something.

## Details

Bucket: `other`. The conversation is kept and the user can ask the agent to repeat its question.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source analysis only:
nothing was run.

`tidy_carried` (`crates/farhelm-supervisor/src/service/core/direct_agents.rs:934-975`) marks the old run's open tool
calls as cancelled so that they don't look alive. It adds nothing for a waiting permission request or form, or for the
turn that was cut off. At the separator the app drops its waiting requests, questions and turn without a row
(`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1302-1323`). The ordinary end of a turn or an agent records each
one as withdrawn (`crates/farhelm-supervisor/src/direct_agent/acp.rs:3518-3556`, `:5497-5517`). The new run starts
without a prompt (`direct_agents.rs:3711`).

Verify by passing `tidy_carried` a transcript with an unanswered request and drawing the result.

Fix: have `tidy_carried` add a withdrawn record for each waiting request and form and an end for the open turn. Say that
the agent needs a new prompt to go on.

Confidence: confirmed from source that no record is left and no prompt is sent. That the agent stays idle and does not
ask again rests on its behavior after a resume, which was not observed. Possible cover: `R-TK73X`
(`CONTRACT/sessions-restart.md`) mentions only the cancelled tool calls.
