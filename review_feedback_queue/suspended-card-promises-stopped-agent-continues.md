# After Stop and suspend, the card promises that the session's processes continue

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user chooses Stop and suspend for a sandbox session. The agent is stopped, then the sandbox is suspended. The
session's card says: "This session's sandbox is suspended. Its processes are preserved and continue when you resume it."

The agent, which is the process the user cares about, does not continue. The next day they press Resume and find an
ended session that needs a separate Restart. The question before the Stop said so, but it does not show when the session
has no terminal tabs and nothing else is running.

## Details

Bucket: `other`. It misleads but nothing is lost, and the bar above the card shows that the agent has ended.

`environment_notice` (`crates/gui/farhelm-gui/src/session_pane/unavailable.rs:348`) uses `suspended_explanation`
(`crates/gui/farhelm-gui/src/environment_ui.rs:1415`) for every suspended environment. It knows the host and its state,
and not the session's last status. The same happens when the agent had exited on its own before a Suspend. The Stop and
suspend question already tells the two apart: "The stopped agent does not continue" (`environment_ui.rs:1532`).

`plans/queue/host-settings-keep-edits.md` gives the card for an unreachable host the session's last status, for a
similar wrong claim. It states that a session's own suspended environment keeps its words. Once that plan has landed,
the status is at hand here too.

Fix: when the session's last status has ended, say so: "This session's agent has ended. Resume the sandbox to reach its
files, then use Restart to continue the conversation." Mention Restart only where it is offered.

Confidence: confirmed from source; nothing was run. Found in the whole-product user-experience review.
