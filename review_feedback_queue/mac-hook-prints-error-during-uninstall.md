# On the Mac app, agent hooks fail loudly while Farhelm is being uninstalled, against a promise of silence

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On a Mac, if an agent is still running while Farhelm is being uninstalled, the agent's callbacks into Farhelm can print
an error and report failure inside the agent's session. Farhelm promises those callbacks stay silent.

## Details

Bucket: `other`. A short window that the documented preparation avoids, with a line or a hook error in the agent's
session. How each vendor shows a 127 was not established.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `cli-3/f2`. Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: R-7340V and R-YMYVG describe the loud exit, but name only the custom agent's reporter as
an exception and give no reason for hooks. FILTER.md's rare-glitch filter fits the visible effect in part, but not the
conflict between rules, which stays.

Location: scripts/install.sh (forwarder heredoc, final printf and exit 127)

In the app's version layout the hook command lines name the forwarder (R-ND8DR,
`crates/farhelm-supervisor/src/installation/CONTRACT.md`; `session_farhelm_exe_str` in
`crates/farhelm-supervisor/src/service/core.rs` `new_claiming`, passed at `core.rs:15941` and :16356). `hook_command`
(`crates/farhelm-supervisor/src/agent_kind/mod.rs`, from line 1188) adds no shell guard. When the version stays
exclusively held, the claim helper returns 75, the forwarder tries up to three times (each helper waits up to 5 s),
prints 'farhelm: could not start version ...' and exits 127. Only 'custom-agent report-conversation' gets the quiet
trap. The binary's silent status-0 path, with Antigravity's JSON reply (`hold_own_version`,
`crates/farhelm/src/main.rs:1812-1890`), is therefore not what a session's hook meets: the forwarder must hold the lock
before it starts the binary at all.

Is it intended? No installation rule says so. R-6XA7Y, the installation module's own rule, says the opposite: 'Agent
hooks refuse too, silently and with status 0', because 'a hook's stderr is the agent's terminal'. The commit that added
the locks and rewrote the forwarder (4f6897755) says 'agent hooks quietly do nothing'. The rules that produce the loud
exit are in `SHARED/mac-bundle-layout.md`: R-7340V (one line, exit 127) and R-YMYVG (streams unchanged for every
invocation but the custom reporter), repeated in R-V7BFG (`SHARED/running-sessions.md`). The decision behind that one
exception (`spec-lore/HISTORY.md`, 2026-12-08, R-V7BFG and R-YMYVG) settles the custom reporter and does not mention
built-in hooks. So the shared rules and R-6XA7Y / R-Z9T8Q (`CONTRACT/agent-integration.md`) contradict each other for
hooks, and nothing accepts the result.

Reach: installs hold a version only for a rename and a retry then succeeds, so the lasting case is an uninstall in
progress. Users are told to stop sessions first (R-3A4GF), but sessions left running keep running by design (R-CR8RW,
`crates/farhelm/src/uninstall/CONTRACT.md`). Once uninstall finishes the forwarder is gone, so such a hook's command is
missing anyway; this finding is only about the window before that, and an uninstall that stopped partway.

Test gap: `version_lock_forwarder.rs` `a_program_whose_version_is_held_exclusively_refuses_to_run` is cited as R-6XA7Y's
proof but runs the versioned program directly, a path sessions do not use for hooks. The forwarder test beside it covers
only report-conversation.

Fix: give 'internal hook' and 'internal goose-hook' a quiet failure in the forwarder (deciding what Antigravity should
receive) with a forwarder test, or change R-6XA7Y and R-Z9T8Q.

Confidence: confirmed from source; not executed.

Possible cover: R-7340V and R-YMYVG describe the behavior but do not accept it for hooks.
