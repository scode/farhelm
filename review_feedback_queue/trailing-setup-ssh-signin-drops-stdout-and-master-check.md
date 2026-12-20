# Setup SSH sign-in still drops stdout and post-exit-0 master check errors

Reviewed commit: eb972444a4d65b21956919895e9de0c16b50c8ad

## TLDR

When SSH sign-in for Add host, Setup, Update, or Uninstall fails because SSH exited 0 without leaving a shared
connection (or printed an unexpected error on stdout), the GUI omits both SSH's stdout and the `ssh -O check` error text
and exit status that explain why the shared connection could not be verified.

## Details

Bucket: `other` (diagnostic omission during setup SSH sign-in failures; no security or data-loss impact). From the
trailing review of `0acd7fe23bd78474a03fca8b0b394ad91f22c00f..274581c8466adfc168f352c382fb289a0ff925d4` (run
`4def9ebb-0c4c-435f-8dda-a0c970d9c7b8`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Residual `sessions`-only guards in `SignIn::establish`

Reviewer record `diagnostics-ssh-and-podman/f1` (finding, log line 1); location:
`crates/farhelm-helm/src/ssh_sign_in.rs:253-257,304-310`.

- Reviewed commit: `274581c8466adfc168f352c382fb289a0ff925d4` (group commit `eb972444a4d65b21956919895e9de0c16b50c8ad`,
  `#5758`)
- Suggested bucket: `other`
- Confidence: `confirmed` (source and contract analysis)
- `proposed_drop`: none
- `possible_cover`: none

Commit `eb972444a4d65b21956919895e9de0c16b50c8ad` extended interactive SSH sign-in diagnostics (`CommandFailure`) from
host session connections (`SharedConnection::Supervisor`) to setup preflights (`SharedConnection::Provisioning`) to
satisfy `R-9242Z` and `R-9AFPY`. Two `sessions`-only guards from before that change were left in `SignIn::establish`
(`crates/farhelm-helm/src/ssh_sign_in.rs`):

1. Lines 253–257: `.stdout(if sessions { Stdio::piped() } else { Stdio::null() })`. Because `sessions` is `false` for
   `SharedConnection::Provisioning`, any error or unexpected output printed to stdout by `ssh ... true` (or a user's SSH
   wrapper/forced command) is discarded instead of captured in `SignInOutput`.
2. Lines 304–310: `check_master(program, &args, Instant::now() + connect_timeout, sessions && status.success())`. When
   `ssh ... true` exits 0 without creating a usable ControlMaster socket (for example, `ControlMaster no`, a failing
   `ControlPath`, or a wrapper exiting 0 early), `explain_missing` is `false` for `Provisioning`. `check_master` (lines
   423–428) returns `Ok(Master::Missing(None))` instead of `Ok(Master::Missing(Some(evidence)))`, dropping
   `ssh -O check`'s exit status and stderr from the `CommandFailure` attached at lines 331–334. By contrast,
   `SharedConnection::Supervisor` passes `explain_missing = true` and includes that command's diagnostic.

The new test `setup_keeps_a_failed_final_check_alongside_the_ssh_exit`
(`crates/farhelm-helm/src/ssh_sign_in/tests.rs:409-428`) only exercises `lost-client` (where `ssh -O check` fails to
spawn and hits `Err(error)`), not `missing` (where `ssh ... true` exits 0 and `ssh -O check` exits non-zero).

Fix: pipe stdout unconditionally in `SignIn::establish` (`.stdout(Stdio::piped())`), pass `status.success()` to
`check_master` regardless of `sessions` (removing the unused `sessions` binding), and add a setup
(`Attempt::for_draft()`) test covering the `missing` mode and unexpected stdout on exit 0.

### Provenance

Trailing code review of `0acd7fe23bd78474a03fca8b0b394ad91f22c00f..274581c8466adfc168f352c382fb289a0ff925d4` (run
`4def9ebb-0c4c-435f-8dda-a0c970d9c7b8`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `diagnostics-ssh-and-podman/f1` (finding), group `diagnostics-ssh-and-podman`, findings log line 1
