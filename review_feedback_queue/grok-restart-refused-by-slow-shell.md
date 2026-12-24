# Restart of a Grok session is refused when the login shell starts slowly or leaves a background job

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If shell startup takes more than about five seconds, or a startup file leaves a background program holding the shell's
output, Farhelm refuses to restart a Grok session on that host every time. The message says it could not verify Grok
2.x, although Grok 2 is installed and new sessions start normally. The running session is left alone.

## Details

Bucket: `other`. Restart is unavailable on hosts with unusual startup files, with misleading advice, but it is refused
before anything stops and nothing is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-launch-1/f2`, `sup-launch-4/f3`. Source and contract analysis only, unless
the text says otherwise.

Coverage check when recorded: R-XQKAZ requires 'a bounded version check' but does not say that shell startup counts
against the bound. The queued `trailing-grok-restart-version-4k-rc-stdout-cap.md` is about the same helper's 4096-byte
output cap, not its deadline or its wait for end of file.

Location: `crates/farhelm-supervisor/src/launch.rs:2252`

Before stopping the old run, Restart runs the full interactive login shell and then `grok --version`
(check_restart_version, service/core/host_launch.rs:417-447, calling grok_restart_version_ok, launch.rs:2273-2299).
grok_version_output (launch.rs:2252-2265) gives shell startup, the version command and end-of-file on the output pipe
one shared 5 second deadline and maps every non-success to None. bounded_command::GroupChild::finish
(bounded_command.rs) reads stdout to end of file before it waits for the leader, so a process the startup files leave
running with inherited stdout (`something &` in an rc file) holds the pipe open until the deadline even though the shell
exited 0 and the version was printed; on the timeout the process group, that background process included, is also
killed. The caller then reports GROK_BUILD_REQUIRED (launch.rs:2222), which names neither a timeout nor the shell. The
real launch has no such limit: the login shell runs untimed there and the shim times only `grok --version`
(shim_grok_version_ok, 2305), so a create succeeds on the same host where every Restart is refused. R-XQKAZ asks for 'a
bounded version check' and explains that the two checks may see different environments, but does not say shell startup
counts against the bound or that slow shells are refused. The test
grok_version_preflight_separates_shell_startup_from_the_program (5957) covers no slow startup or retained pipe. Verify
by reading the two functions; the refusal is before the stop, so nothing is lost. Fix: give shell startup its own larger
allowance (start the short deadline at the NUL marker), accept a complete version line once the leader exits
successfully instead of requiring end of file, and report a timeout as a timeout.

Confidence: confirmed from source for the mechanism; how many users have such startup files is unknown.

possible_cover: R-XQKAZ ('a bounded version check') covers having a bound, not this outcome. R-RW2D3
(CONTRACT/agent-integration.md) calls partial Grok integration 'not worth raising in code review', but its Exceptions
paragraph says the allowance 'does not cover ... a session that fails to launch or run', so it does not cover this.
R-J5SR4 (support window) has no detail text about it.

Elsewhere the code allows for both conditions: `crates/farhelm-desktop/src/login_path.rs` gives login shell startup 30
seconds and ends on the shell's exit even if a background job still holds the writer, and the Codex home probe has 30
seconds. The comment on `grok_version_output` chooses the end-of-file requirement on purpose ('A successful prefix
followed by a hang or an error proves nothing').

Related: `trailing-grok-restart-version-4k-rc-stdout-cap.md` is about the same helper's 4096-byte output cap. One fix
that separates shell startup from the version command's own limits would settle both.
