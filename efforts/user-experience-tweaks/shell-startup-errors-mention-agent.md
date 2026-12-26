# A Bash or Zsh session that fails to start says that "the agent" never started

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user's shell configuration on a host exits early, so agents do not start there. They launch a Zsh session to look into
it. The row shows an error that starts "the agent was never started: your login shell exited". They launched no agent,
so the message seems to be about something else. Stopping a Bash session while its startup files are still running gives
"stopped before the agent finished starting". Elsewhere Farhelm calls such a session a shell.

## Details

This came from the whole-product user-experience review. It rests on reading the source; nothing was run.

The three texts for a launch that never reached its program all begin "the agent was never started"
(`crates/farhelm-supervisor/src/service/launch_artifacts.rs:221`, :232, :237), and the function that builds them is not
told what was launched. The stop wording is the constant `STOP_BEFORE_START_ANNOTATION`
(`crates/farhelm-proto/src/lib.rs:2321`), written at `crates/farhelm-supervisor/src/store.rs:494-503`. The app prints
both as they come. A session launched from a custom command gets the same words.

To verify, read the texts, or start a shell session on a host whose login shell exits at once.

Fix: use words that fit every launch, such as "the session's program never started" and "stopped before it finished
starting". The app chooses the Stopped icon by comparing the annotation with the exact constant
(`crates/gui/farhelm-gui/src/session_list/status.rs:239-243`), so both must change together, and text already stored by
earlier versions must still be recognized.

Confidence: confirmed from source.

Suggested bucket: `other`. The cause given is correct, and only the subject is wrong.

Possible cover: none that accepts it. R-6PA0Z requires program-neutral wording for shells, so this breaks a rule.
R-ZKTPS quotes the stop wording, so a fix updates that rule.
