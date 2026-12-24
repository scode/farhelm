# Codex can never start behind a wrapper that asks for a password or passphrase

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A user who starts Codex through a wrapper prefix that prompts on the terminal, such as sudo or a secrets tool, gets a
30-second pause and then an error saying that Codex did not say where its configuration folder is. The prompt can't be
answered, so the session never starts. The same wrapper works for agents that have no such check.

## Details

Bucket: `high`. Terminal Codex sessions behind such a wrapper can never start, with an error that doesn't name the
cause. Nothing is lost. How common prompting wrappers are is unknown, so the higher of high and other was taken.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-launch-4/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-JNRYZ prescribes the separate process group and the 30-second limit, and R-T7RS3 and
R-ERPMS say that a launch fails when Codex can't be asked. None names a wrapper that needs the terminal. R-85Y2P makes
the user assert only that the wrapper passes the program, arguments and environment through, which a prompting wrapper
does.

Location: `crates/farhelm-supervisor/src/bounded_command.rs:85`

Before starting a structured Codex launch that carries a profile, the launch shim runs the wrapper and program once as
`app-server --listen stdio://` (launch.rs:1866-1940, 2011-2026). It uses run_until_answered, whose spawn_with_stdin sets
process_group(0) (bounded_command.rs:74-97) while keeping the shim's session and controlling terminal. The child is
therefore in a background process group of the session's terminal. A program in it that reads /dev/tty gets SIGTTIN, and
one that changes terminal modes (sudo and ssh do, to turn echo off) gets SIGTTOU; the default action of both is to stop.
Nothing notices a stopped child: a search of crates/ for tcsetpgrp, SIGTTOU, SIGTTIN and WUNTRACED finds only test code
in service/sweep.rs (about 2755-2786), nothing in the launch or probe path. run_until_answered waits for stdout or its
deadline (HOME_PROBE_DEADLINE, 30 s, launch.rs:1819), then kills the group, and home_probe_refusal (launch.rs:2035)
refuses the launch. The probe's stderr is captured too, so a prompt written there is not shown while it waits.

Wrapped launches are supported and probed through the wrapper (R-3E2NR: 'a wrapped one runs the raw prefix and that word
through bash -c'), and the deadline is explicitly sized for slow wrappers (launch.rs:1811-1818). Reached by starting
Codex from the New session form with a wrapper prefix set, whenever the profile is non-empty (hooks are on by default).

How to verify: launch structured Codex with a prefix that runs a script doing `read x < /dev/tty` before `exec "$@"`;
expect the refusal after 30 s with no usable prompt. Not run here.

Fix: options are to make the probe's group the terminal's foreground group for its duration and restore it afterwards,
to detect a stopped child (waitpid with WUNTRACED) and fail at once with a message naming the cause, or to state in the
rule and the wrapper-prefix help that a prefix must not prompt. Any prompt would also be asked twice, once per run.

Confidence: likely. Confirmed from source: new process group, same session, no foreground handoff, no stop detection,
refusal at the deadline. Supported by spec: the session's child is 'the leader of a new session whose controlling
terminal is the pty slave' with every signal at its default disposition (crates/terminal-host/SPEC.md, 'The child'), and
the shim runs inside that session. Unverified premise: the standard job-control behavior described (stop on SIGTTIN and
SIGTTOU), which was not observed by running it. A directly integrated agent has no terminal, so this applies to terminal
Codex sessions only.

possible_cover: R-JNRYZ (launch/CONTRACT.md) prescribes 'as its own process group', one deadline and refusal through the
sentinel, so the mechanism is as specified, but it does not say that a wrapper needing the terminal is thereby unusable;
its stated concern is a wrapper that 'may start a container or fetch Codex first'. R-T7RS3 says the probe 'runs any
wrapper a second time' and that a launch fails when Codex cannot be asked. R-ERPMS says the wrapper runs twice and that
the launch fails when 'the wrapper does not pass that subcommand through or Codex behind it does not answer'. R-85Y2P
makes the user assert that the wrapper runs the program with arguments and environment passed through, which a prompting
wrapper does. None accepts this case by name. This is therefore as much a gap in the spec as in the code.
