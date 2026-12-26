# Refusals and notices for a Bash or Zsh session speak of an agent

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user runs a plain Bash session. The app asks "Stop the shell and close 2 terminal tabs?". One tab does not close, and
the notice says "The agent stopped, but some terminal tabs could not be closed". Or their window showed older
information and the answer is "this session's agent is running again; Stop was requested from a display with an ended
agent, so nothing was stopped". There is no agent, so the user may think that another session was meant.

## Details

Bucket: `other`. Wording only.

The words are fixed in `crates/farhelm-supervisor/src/service/handlers.rs:924` and in `service/core.rs:15050`, `15071`
and `15253`. The session's launch, which says whether it is a shell, is at hand in each place. The app chooses the word
in `program_word` (`crates/gui/farhelm-gui/src/session_list/stop.rs:108`).

"Stop was requested from a display with an ended agent" is also hard to read for any session. It means that the window
showed older information.

Fix: choose "shell" or "agent" as the app does, and say "This window still showed it as ended, so nothing was stopped."

Rule: R-6PA0Z (`CONTRACT/session-creation.md`): wording that also applies to Bash or Zsh "does not call a shell an agent
or harness".

Confidence: confirmed from source; nothing was run. Found in the whole-product user-experience review.
