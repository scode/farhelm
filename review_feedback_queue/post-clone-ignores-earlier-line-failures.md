# In a post-clone command of several lines, only the last line's failure stops the launch

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user writes two lines in Settings, Checkouts, Post-clone command: `npm ci`, then `cp .env.example .env`. In a new
checkout the install fails and the copy works. Farhelm treats the setup as done and starts the agent, which usually
draws over the error. With `npm ci` alone, the same failure would have stopped the launch. The user finds out later,
from an agent that struggles with missing packages.

## Details

`post_clone_command` (`crates/farhelm-supervisor/src/launch.rs:3138-3145`) runs the text as `<shell> -c <text>` with
nothing added, and `run_preparation_child_process` (`:3344-3356`) looks only at the shell's final status, which is the
last command's. The checkout is then recorded as ready, so nothing runs the command again.

The box starts at four rows (`crates/gui/farhelm-gui/src/settings/checkout_field.rs:58`). Its note (`:60-62`) says when
the command runs, not what a failure does, and the website calls it "an optional multi-line command"
(`website/src/content/docs/docs/using/settings.md:182`).

In a session with an agent that has no terminal, the evidence goes completely. Startup output is kept as checkout
notices (`direct_agent/runtime.rs:1121-1148`), which the app hides once the agent is ready
(`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1690-1700`), with no row to open them again.

A fix says under the field that the lines run as one shell script, that only the last result counts, and that `set -e`
or `&&` stops at the first failure. Stopping at the first failing line by default would be stronger but changes existing
commands. For an agent without a terminal, folding the startup output into one closed row would keep it available.

Confidence: confirmed from source. That the agent's screen covers the error depends on the agent.

Suggested bucket: `other`. This is how a shell script behaves, and the agent or the scrollback often shows the problem.
It could be `high`, because setup fails silently.

Possible cover: `R-20EX4` says a failed stage stops later stages, which does not say that earlier lines are ignored, and
specifies hiding the notices without a reason. `R-YW714` lists the help's contents without this.

This came from the whole-product user-experience review, by reading source. Nothing was run. The defect is still there
on main at f3cacd97a.
