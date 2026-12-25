# Nothing shows that /clear or a setting change is under way or was lost

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You run `/clear`. The editor empties and nothing else changes: the old conversation stays, and no line says that a new
one is being started. You wonder whether it worked, run it again, and are told that a fresh conversation is already
being started. After `/model` and a choice, the old model likewise stays on the strip until the agent confirms. If the
connection was already dying, the command never arrives. The app comes back to the old conversation or model and says
nothing, although it does tell you about a prompt lost in the same way.

## Details

`run_slash` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:5355-5387`) hands the command to the connection, empties
the editor and keeps no record that anything is on its way. The line that says "Sending" looks only at prompts and turns
(`prompt_on_its_way`, 3852). The host reports a clear in progress as a ready session, and one that discards nothing
sends no notice (`crates/farhelm-supervisor/src/direct_agent/acp.rs:3139-3143`). After a reconnect only prompts and
take-backs are settled (`settle_cut_off`, view.rs:3478).

A fix is to remember the command until the matching update, refusal or new conversation arrives and to show "Starting a
new conversation…" or "Changing the model…" meanwhile. If a reconnect's snapshot doesn't reflect it, the app should say
that the command may not have gone through. It should still never send it again by itself.

Confidence: confirmed from source that nothing is shown or recorded. How long an agent takes to open a conversation or
change a model wasn't measured. If it is always near instant, only the lost command matters.

Suggested bucket: `other`. The state settles by itself, a refusal does get a notice, and a careful look at the screen
shows the old conversation and model.

Possible cover: `R-BWGME` in the supervisor's direct agent contract says that the session stays Idle and viewers keep
the old conversation meanwhile. `R-QHC43` in `CONTRACT/direct-agents.md` says that Farhelm "never retries the command on
a guess". Neither says that the user isn't told. `R-0GZCQ` asks that failures surface.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.

A prompt typed meanwhile shows as queued under an agent that seems idle. A second `/clear` takes the queue before it
says why it was refused (`crates/farhelm-supervisor/src/direct_agent/acp.rs:3112-3138`), so it also throws that prompt
away. It could be refused without discarding anything while the first one is under way.

Nothing limits the wait, Escape has no turn to stop, and Restart is refused while the clear holds a prompt. If the agent
never answers, this lasts for good. The host should tell viewers that a clear is under way, and the line can then also
give the reason why a prompt waits. R-N0Z5E also says that the session stays Idle. The bucket would be `high` if the
shipped agent often takes seconds to open a conversation.
