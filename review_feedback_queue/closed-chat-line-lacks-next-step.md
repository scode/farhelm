# The line that replaces the prompt editor does not say what to do next

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The agent stops talking to Farhelm although its process still runs. The prompt editor is replaced by 'Lost connection to
the agent. The transcript above is still available.' The user knows that Farhelm reconnects by itself after a network
drop, so they wait. This state never ends by itself: only Restart or Replace gives them a working session, and the line
does not say so. After a failed start the line is 'The agent couldn't start taking prompts', also without a next step.

## Details

Bucket: `other`. Restart and Replace are in the session's top row and nothing is lost.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source analysis only:
nothing was run.

`ENDED_TEXT`, `FAILED_TEXT` and `LOST_TEXT` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:499-511`) are drawn as a
plain status line (`view.rs:9811-9826`). The lost state is settled for good in `settle_closed_output`
(`crates/farhelm-supervisor/src/direct_agent/runtime.rs:1361-1373`), or when the agent breaks the protocol. The app's
own dropped link uses nearly the same words ('Not connected', 'reconnecting') for something that does heal.

The agent's last error output is added to the session's status only, not to the notice in the transcript that the line
points to (`runtime.rs:1372`, `:2262-2281`).

Verify by reading the three texts in each state.

Fix: say that the lost state is final and name the action the session offers, for example 'Farhelm lost the agent and
cannot reconnect to it. Restart the session to continue.' Name Replace where Restart is not available. After a failed
start the error above is the place for the remedy (see `chat-sign-in-failure-lacks-remedy.md`).

Confidence: confirmed from source for the words and for the state being final; that users read it as temporary is a
judgement. Possible cover: `R-F20D9` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`) says the line names what
happened 'without blame and without promising a way back'. That does not cover words that suggest waiting.
