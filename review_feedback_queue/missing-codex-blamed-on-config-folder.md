# Starting Codex where it is not installed blames its configuration folder and wrappers

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user picks Codex on a host where it is not installed, or is not on the login shell's PATH. The session's error says
that Farhelm could not ask Codex where its configuration folder is, that it "did not start this session without its
settings", and that the user should check that any wrapper prefix and the `codex` program pass
`app-server --listen stdio://` through. The user has no wrapper and has never heard of that command. The one clue is "No
such file or directory" in brackets, which reads as if the configuration folder were missing. Nothing says that Codex
was not found or should be installed.

## Details

Confidence: confirmed from source. Suggested bucket: `high`. Codex is one of the two first-class agents, a missing agent
is an ordinary first-run failure, and the advice leads away from the fix.

Before a structured Codex launch that carries a per-session profile, Farhelm runs the launch's own Codex program to ask
for its configuration folder. Conversation hooks are on by default, so every default launch does this. When the program
does not exist, `ask_profile_home` returns `HomeProbeFailure::NotStarted`
(`crates/farhelm-supervisor/src/launch.rs:1933-1934`), which prints as "it could not be started: ..."
(`launch.rs:1849`). `home_probe_refusal` (`launch.rs:2035-2045`) wraps every kind of failure in the same sentence and
always appends the one advice text from `crates/farhelm-supervisor/src/agent_kind/codex.rs:465-467`, which fits only a
wrapper that swallows the subcommand. The app shows the text as it is
(`crates/gui/farhelm-gui/src/session_list/status.rs:444-448`).

With a wrapper prefix, Bash runs the check, so a missing Codex shows as "it exited without naming a usable folder, exit
status: 127" with Bash's "command not found" as the error output, followed by the same advice.

Fix: give `NotStarted` its own sentence, for example "Codex was not found on this host. Install it, or make sure your
login shell puts codex on PATH." Treat status 127 through Bash the same way or mention it. Keep the `app-server` advice
for a program that ran and did not answer, and reword "did not start this session without its settings", which is hard
to parse. The timeout case needs its own advice too (`slow-codex-wrapper-stopped-in-silence.md`). The test of a missing
program at `launch.rs:9937-9947` checks only the variant, while `launch.rs:10137-10143` and `10214-10231` pin the
generic wording.

Rules that might seem to cover it: R-T7RS3 (`CONTRACT/harness-codex.md`), R-JNRYZ (launch module) and R-158VX specify
that a missing program fails the launch with an error naming the reason and what to check. They justify refusing the
launch and do not accept advice that is wrong for this cause. Triage outcome `codex-wrapper-prompt-blocks-launch.md` has
since added two sentences to the same advice, about wrappers that ask for input. They don't fit a missing program
either, so a fix leaves them out for this cause.

From the whole-product user-experience review at the reviewed commit. Source analysis only; nothing was run.
