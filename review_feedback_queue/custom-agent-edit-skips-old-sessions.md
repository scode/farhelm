# Editing a custom agent does not say that existing sessions keep the old command

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user's agent moved to a new path, so its session fails to start. They correct the command in Settings and press
Restart on the session. It runs the old path again and fails again. In the same way, someone who turns on session
resumption finds that older sessions still offer no Restart. Farhelm keeps each session's command on purpose, and
Restart with picks up the new one, but the editor never says so.

## Details

The editor's help texts are `crates/gui/farhelm-gui/src/settings/custom_agents.rs:34-37` and the page is drawn at
`:1009-1080`. None of them mentions existing sessions. `R-H4WEE` (`CONTRACT/harness-custom.md`) says: "Existing launches
keep their commands and capabilities when a registration changes; Restart with recompiles using the current
registration." `R-1N9V1` says that plain Restart needs the saved resume command.

A fix is one line in the editor of a registered agent, such as "Existing sessions keep their old command and options.
Use Restart with to pick up changes."

Confidence: confirmed for the missing words. That plain Restart runs the old command rests on the two rules and was not
traced through the supervisor.

Suggested bucket: `other`. Restart with solves it once the user knows.

Possible cover: `R-H4WEE` and `R-1N9V1` specify the behavior and do not accept the silence about it. The same editor's
Delete question has a gap of its own, filed as `custom-agent-delete-omits-templates.md`.

This came from the whole-product user-experience review. It was read in source, not run.

Plain Replace repeats the old command too, although its help promises a fresh conversation with the same settings. The
user corrects a mistyped path, presses Replace on the failed session and gets the same error, as if the correction had
not been saved. The helm starts the replacement from the stored launch
(`crates/farhelm-helm/src/sessions.rs:5180-5199`). Replace with, Clone and a new launch use the corrected command, so
the line should name Replace with beside Restart with. The website does not mention Replace in this connection. Letting
Replace use the current registration would change what it promises and needs a decision.
