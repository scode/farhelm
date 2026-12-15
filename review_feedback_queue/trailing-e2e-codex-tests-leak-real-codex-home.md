# Ordinary E2E Codex tests using harness() leak orphaned profile files into real CODEX_HOME when login-shell startup files export CODEX_HOME

Reviewed commit: 8b75450e0542233f3e2eccc0ea2461444dfa6e4b

## TLDR

Running the ordinary non-opt-in E2E tests on a developer machine whose login-shell startup files export `CODEX_HOME`
writes four orphaned `farhelm-*.config.toml` profile files into the developer's real `CODEX_HOME` on every test run and
never deletes them, contradicting the test suite's isolation guarantee.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Ordinary E2E Codex tests using harness() leak orphaned profile files into real CODEX_HOME when login-shell startup files export CODEX_HOME

Reviewer record `codex-profile-e2e-and-drift/f2` (finding, log line 8); location:
`crates/farhelm/tests/e2e/structured_launches.rs:1057`.

Reviewed commit: 8b75450e0542233f3e2eccc0ea2461444dfa6e4b, 7e2c671f7c313e1fb887b2581203e6382ba0ad77 Suggested bucket:
other Confidence: confirmed proposed_drop: none possible_cover: none TLDR: Running the ordinary non-opt-in E2E tests on
a developer machine whose login-shell startup files export `CODEX_HOME` writes four orphaned `farhelm-*.config.toml`
profile files into the developer's real `CODEX_HOME` on every test run and never deletes them, contradicting the test
suite's isolation guarantee. Details: At `eb65f30ac97ace103892d916d4adaabb1ef9858b`:

- `crates/farhelm/tests/e2e/harness.rs:2086-2135` (`new_supervisor` / `with_private_codex_home`) claims "no test can
  launch a Codex session against the developer's own Codex home" by adding `CODEX_HOME=<state_dir>/codex-home` to
  `seams.launch_env`.
- `SupervisorSeams::launch_env` is applied to the terminal host child BEFORE
  `$SHELL -l -i -c 'exec farhelm internal launch ...'` runs
  (`crates/farhelm-supervisor/src/service/core/host_launch.rs:152`).
- `crates/farhelm/tests/e2e/structured_launches.rs:1244-1250` (`codex_profile_seams`, added in `7e2c671f`) explicitly
  notes this hazard: "The suite's private `CODEX_HOME` reaches that shell through the launch environment
  (`new_supervisor`), but a developer's own startup files could export another one and send the file into their real
  Codex home; the fixture-owned login home keeps those files out of the run".
- However, three other ordinary E2E tests in the same file launch hooked Codex sessions through plain `harness().await`
  (using the developer's real `HOME` and real login shell, NOT `fixture.login_shell_seams(...)`) and never call
  `delete_session` before dropping `h`:
  1. `crates/farhelm/tests/e2e/structured_launches.rs:1056-1162`
     (`structured_launches_forward_to_ready_processes_and_survive_a_fresh_generation` — creates 2 Codex sessions:
     default at line 1060 and explicit at line 1123).
  2. `crates/farhelm/tests/e2e/structured_launches.rs:2151-2168`
     (`explicit_spawn_inheritance_relays_the_parents_stored_launch` — creates 1 Codex session).
  3. `crates/farhelm/tests/e2e/structured_launches.rs:2258-2273` (`restricted_raw_data_is_refused` — creates 1 Codex
     session).
- In all three tests, the fake `codex` binary (`structured_launches.rs:365-366`) answers the home probe with
  `${CODEX_HOME:-$HOME/.codex}` as seen AFTER the developer's login shell startup files ran. If the developer's
  `~/.profile`, `~/.bash_profile`, `~/.bashrc`, `~/.zprofile`, or `~/.zshrc` exports `CODEX_HOME`, the login shell
  overwrites `launch_env`'s `CODEX_HOME`, the fake `codex` reports the developer's real `CODEX_HOME`, the shim writes
  `farhelm-<uuid>-0.config.toml` there, and because none of these tests delete their sessions, four files remain
  permanently in the developer's real `CODEX_HOME` after every test run.
- How to verify: source inspection of `crates/farhelm/tests/e2e/harness.rs:2086-2135` and
  `crates/farhelm/tests/e2e/structured_launches.rs:1056-1162,1244-1260,2151-2168,2258-2273`.
- Fix: construct the supervisor in those three tests with
  `harness_with_seams(SupervisorTimeouts::default(), fixture.login_shell_seams(SupervisorSeams::default()))` (the same
  fixture-owned login home `codex_profile_seams` already uses), and note in `harness.rs::with_private_codex_home` that
  `launch_env` only isolates `CODEX_HOME` when the test's login shell does not re-export `CODEX_HOME` (or when the test
  isolates `HOME`/`SHELL`).

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `codex-profile-e2e-and-drift/f2` (finding), group `codex-profile-e2e-and-drift`, findings log line 8
