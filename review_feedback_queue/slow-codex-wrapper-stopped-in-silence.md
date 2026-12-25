# A Codex wrapper that is slow the first time shows a blank terminal and is stopped after 30 seconds

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user starts Codex through a wrapper that needs time on first use, for example one that pulls a container image or
downloads a toolchain. In their own terminal they would watch the progress. In Farhelm the terminal stays empty, the
session changes to Idle after several seconds as if Codex had finished, and after 30 seconds it fails. The error says to
check that the wrapper passes `app-server --listen stdio://` through, which it does. It does mention that there was no
answer within 30 seconds, but does not say that slowness is the likely cause or that running the wrapper once in a
terminal first may help. Trying again can hit the same limit each time.

## Details

Confidence: confirmed from source for the silence, the limit, the status and the text. How often a wrapper needs more
than 30 seconds, and whether a given one keeps partial progress between tries, was not checked. Suggested bucket:
`other`, because it needs a slow Codex wrapper and has a workaround.

Before starting Codex, Farhelm runs the wrapper and program once to ask for Codex's configuration folder.
`HOME_PROBE_DEADLINE` is 30 seconds (`crates/farhelm-supervisor/src/launch.rs:1819`), and its comment names wrappers
that start a container or fetch Codex. `ask_profile_home` (`launch.rs:1880-1937`) captures the program's output and
kills its process group at the limit. Nothing is printed to the terminal before or during the wait. The error quotes a
short excerpt of the wrapper's error output and then the fixed advice from
`crates/farhelm-supervisor/src/agent_kind/codex.rs:465-467`, whatever the failure was. It also shows the signal Farhelm
itself sent as if it were evidence (`launch.rs:1919-1922`).

The false Idle: an empty screen matches no Codex rule, so the reader falls back to `generic_reading`
(`crates/farhelm-supervisor/src/agent_kind/screen_reader.rs:458-471`), which reads idle after three unchanged
comparisons. Samples are taken every two seconds (`crates/farhelm-supervisor/src/service/ticker.rs:200`).

The user docs recommend such wrappers and say that the check adds about a second and runs the wrapper twice. They
mention neither the limit nor the hidden output.

Fix: print a line in the terminal once the check has taken a second or two, pass the wrapper's error output through to
the terminal, keep the status at Running until the agent has been started, and give the timeout its own advice, for
example "Your wrapper took longer than 30 seconds. If it downloads something on first use, run it once in a terminal,
then try again."

Rules that might seem to cover it: R-JNRYZ specifies the 30 seconds and explains why the check is bounded, R-T7RS3 says
that no answer in time fails the launch, and R-ERPMS says that the wrapper runs twice. None accepts the silent wait or
the advice. A wrapper that asks for a password during the check was a separate finding, settled by triage outcome
`codex-wrapper-prompt-blocks-launch.md`; its fix changed the same advice text and built nothing for slow wrappers.

From the whole-product user-experience review at the reviewed commit. Source analysis only; nothing was run.
