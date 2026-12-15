# Private-home Codex drift cases regress CODEX_HOME isolation when login-shell startup files export CODEX_HOME

Reviewed commit: 8b75450e0542233f3e2eccc0ea2461444dfa6e4b

## TLDR

The real-agent drift tests meant to run Codex against a private dummy home no longer override a developer's login-shell
`CODEX_HOME` export, so running drift tests on a machine whose shell startup files export `CODEX_HOME` escapes the
private home and runs those cases against the user's real Codex home and credentials.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Private-home Codex drift cases regress CODEX_HOME isolation when login-shell startup files export CODEX_HOME

Reviewer record `codex-profile-e2e-and-drift/f1` (finding, log line 3); location:
`crates/farhelm/tests/e2e/real_agent_capture/drift/base.rs:402`.

Reviewed commit: 8b75450e0542233f3e2eccc0ea2461444dfa6e4b, 7e2c671f7c313e1fb887b2581203e6382ba0ad77 Suggested bucket:
other Confidence: confirmed proposed_drop: none possible_cover: none TLDR: The real-agent drift tests meant to run Codex
against a private dummy home no longer override a developer's login-shell `CODEX_HOME` export, so running drift tests on
a machine whose shell startup files export `CODEX_HOME` escapes the private home and runs those cases against the user's
real Codex home and credentials. Details: At `eb65f30ac97ace103892d916d4adaabb1ef9858b` (introduced by
`8b75450e0542233f3e2eccc0ea2461444dfa6e4b`, caveat added to non-spec doc in `7e2c671f7c313e1fb887b2581203e6382ba0ad77`):

- `crates/farhelm/tests/e2e/real_agent_capture/drift/base.rs:398-406` (`codex_command_tree_probe`) and
  `crates/farhelm/tests/e2e/real_agent_capture/drift/screen_status.rs:158-168` (`check_untrusted` ->
  `UntrustedLaunch::CodexPrivateHome`) replaced `selection.wrapper_prefix = Some(codex_home_prefix(&home_entry))` with
  `seams.launch_env = vec![codex_home_launch_env(home.path())?]` (helper in
  `crates/farhelm/tests/e2e/real_agent_capture/drift/mod.rs:1490-1505`).
- `SupervisorSeams::launch_env` is applied to the terminal host child's environment
  (`crates/farhelm-supervisor/src/service/core/host_launch.rs:152`) BEFORE the child executes
  `$SHELL -l -i -c 'exec farhelm internal launch ...'` (`R-ZBF29`, `R-0FF8E`).
- Because Codex has no persistent hook files (`offers_persistent_hooks() == false`), `with_drift_supervisor_using`
  (`crates/farhelm/tests/e2e/real_agent_capture/drift/mod.rs:1626-1636`) runs the developer's real login shell with
  their real `HOME`. Any login-shell startup file (`~/.profile`, `~/.bash_profile`, `~/.bashrc`, `~/.zprofile`,
  `~/.zshrc`) that exports `CODEX_HOME` overwrites `seams.launch_env`'s `CODEX_HOME` before `farhelm internal launch`
  runs.
- Contrast with `GROK_HOME` in the same file (`drift/mod.rs:1640-1644`), which explicitly places `env GROK_HOME=...` in
  `wrapper_prefix` "after the login shell has loaded its startup files", and with
  `crates/farhelm/tests/e2e/structured_launches.rs:1244-1250`, which notes that `launch_env` alone can be overwritten by
  a developer's startup files.
- Consequences when a developer's login-shell rc exports `CODEX_HOME`:
  1. In `screen_status.rs` (`CodexPrivateHome`), the home probe and Codex both resolve the developer's real `CODEX_HOME`
     (and real login) instead of the private dummy home, writing the per-session profile into the real home and failing
     the isolation goal (`drift/mod.rs:1454-1456`).
  2. In `base.rs` (`codex_command_tree_probe`), the positive check runs its home probe and Codex against the developer's
     real `CODEX_HOME` (writing the profile there) instead of the private home where the private shared daemon is
     running, then fails `check_child_words(&terminal, "environ", &[&home_entry])` (while the negative control at
     `base.rs:553-558` still wraps `exec env CODEX_HOME=...` after the login shell).
- Note: `docs/harness-drift-tests.md:47-48,83-86` (edited in `7e2c671f`, outside this group's patch) documents this
  behavior as a caveat ("pass it through the session's launch environment rather than a wrapper prefix, so both the
  question and Codex itself see the private home ... A `CODEX_HOME` your shell startup files export wins over it and
  sends those cases to that directory instead"). That is neither a spec-tree acceptance (`R-J8PDG` does not accept it)
  nor technically necessary: the home probe DOES follow `wrapper_prefix` (`R-T7RS3`, `R-ERPMS`, `drift/mod.rs:1495`, and
  `structured_launches.rs::a_wrapper_prefix_that_moves_codex_home_gets_the_profile_there`).
- How to verify: source inspection of `host_launch.rs:144-155`, `drift/mod.rs:1490-1505,1626-1654`, `base.rs:398-406`,
  `screen_status.rs:158-168`, and `docs/harness-drift-tests.md:83-86`.
- Fix: put `env CODEX_HOME=<quoted_private_home>` back in `selection.wrapper_prefix` (in addition to or instead of
  `seams.launch_env`) in `base.rs` and `screen_status.rs` so `CODEX_HOME` is enforced after login-shell startup files
  for both the home probe and Codex, and remove the caveat from `docs/harness-drift-tests.md`. (In `base.rs`,
  `child_argv` reads `/proc/<child>/cmdline` of the `codex` process after `env` execs it, so `without_no_daemon` and
  `negative_control_command` still see the same Codex argv.)

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `codex-profile-e2e-and-drift/f1` (finding), group `codex-profile-e2e-and-drift`, findings log line 3
