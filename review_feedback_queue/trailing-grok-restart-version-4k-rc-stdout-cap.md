# Grok Build Restart version check shares a 4 KiB stdout cap with interactive login-shell startup

Reviewed commit: 65877eaec99edf83a8de31c8ac5019985cb8293a

## TLDR

On a host whose interactive shell startup (`.zshrc` or `.bashrc`) prints more than 4 KiB to stdout, creating a Grok
Build 2.x session succeeds, but every Restart fails before stopping the agent with a misleading message claiming Farhelm
could not verify Grok Build 2.x.

## Details

Bucket: `other`. From the trailing review of
`f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Grok Build Restart version check shares a 4 KiB stdout cap with interactive login-shell startup, refusing Restart on verbose rc files where Create succeeded

Reviewer record `grok-sup/f2` (finding, log line 6); location: `crates/farhelm-supervisor/src/launch.rs:1545-1591`.

Reviewed commit: 65877eaec99edf83a8de31c8ac5019985cb8293a Suggested bucket: other Confidence: confirmed Proposed drop:
none Possible cover: none (R-XQKAZ notes "Startup files can set a different PATH in a terminal, and the installed
executable can change between checks", but does not accept interactive rc stdout exceeding the version probe's 4 KiB
cap)

TLDR: On a host whose interactive login shell startup (`.zshrc` / `.bashrc`) prints more than 4 KiB to stdout (for
example, an ANSI-colored startup banner or system info tool), creating a Grok Build 2.x session succeeds, but every
Restart of that session fails before stopping the agent with a misleading message claiming Farhelm couldn't verify Grok
Build 2.x and suggesting upgrading from 1.x.

Details: In `crates/farhelm-supervisor/src/launch.rs:1566-1591`, `grok_restart_version_ok` runs the user's login shell
with `["-l", "-i", "-c", &script]` and explicitly expects interactive rc files to print to stdout (which is why the
script emits `printf '\000'` after shell startup and parses only the slice after the NUL byte). However, it delegates
execution to `grok_version_output` (`launch.rs:1545-1557`), which sets `OutputCaps { stdout: 4096, stderr: None }`.

`bounded_command::run` (`crates/farhelm-supervisor/src/bounded_command.rs:24,158-161`) kills the child and returns
`Ended::OutputOverCap` as soon as total stdout exceeds 4096 bytes. Because `-i` is passed, interactive startup banners
in `.zshrc`/`.bashrc` run and consume that 4096-byte budget before `printf '\000'` and `grok --version` even execute. By
contrast, on Create (`shim_grok_version_ok`, `launch.rs:1598-1616`), the login shell already ran on the PTY before
`exec`ing the launch shim, so the 4096-byte cap applies only to `grok --version`'s own ~50-byte output. When
`Ended::OutputOverCap` occurs on Restart, `grok_restart_version_ok` returns `false`, and `check_restart_version`
(`crates/farhelm-supervisor/src/service/core/host_launch.rs:448-451`) returns `Conflict` with `GROK_BUILD_REQUIRED`
(`"Farhelm couldn't verify Grok Build 2.x. Check `grok --version`on this host. To upgrade from 1.x, run`grok update
--channel unified`."`).

How to verify:

- Source trace of `grok_restart_version_ok` (`launch.rs:1566-1591`), `grok_version_output` (`launch.rs:1545-1557`),
  `shim_grok_version_ok` (`launch.rs:1598-1616`), and `GroupChild::finish` (`bounded_command.rs:145-161`).
- In `grok_version_preflight_separates_shell_startup_from_the_program`, having the fake shell print 4100 bytes before
  `exec /bin/sh -c "$4"` causes `grok_restart_version_ok` to return `false` even though `fake-agent --version` prints
  `grok 2.0.15`.

Fix direction:

- Either pass a larger stdout cap (or redirect pre-probe shell startup stdout separately, e.g., pass a dedicated fd/pipe
  or bounded pre-NUL drain for the `grok --version` output while keeping the probe's own post-NUL output strictly capped
  at 4096 bytes) so interactive rc stdout cannot trip the version-output cap.

### Provenance

Trailing code review of `f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `grok-sup/f2` (finding), group `grok-sup`, findings log line 6
