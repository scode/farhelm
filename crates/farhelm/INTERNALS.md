# farhelm: internals

Rules for changing the binary as a whole: why it is one binary, the check that keeps its dependency notices current, how
the `internal stdio` watchdog's process tests set its budget, and the opt-in real-agent drift tests under
`crates/farhelm/tests/e2e/real_agent_capture/`. Those tests (`docs/harness-drift-tests.md`) run each installed vendor
CLI through the shipped launch, a conversation report and Restart. Rules about one subcommand family live in its
submodule (`crates/farhelm/src/agent`, `crates/farhelm/src/hook`, `crates/farhelm/src/uninstall`).

## Summary

- R-02HMA: The CLI is one multi-call binary named `farhelm`, built with clap derive, with a clean subcommand grammar.
- R-JXKJC: The ordinary checks fail when `crates/farhelm/notices/dependencies.txt` does not match the dependency graph,
  or a text that must carry a copyright line carries a template placeholder.
- R-WEVKW: Watchdog process tests pass a short budget directly to their child and never change the test process's
  environment.

**Real-agent drift tests**

- R-J8PDG: Drift tests never write Farhelm's persistent hook files into the user's real vendor configuration; a
  real-Codex case may let its per-launch profile (R-T7RS3) land in the real Codex home only if it Deletes every session
  it creates, and one a crash leaves behind runs nowhere.
- R-TX2BM: For agents with persistent hook files, each drift case runs Farhelm's own setup into a private mirror of the
  vendor directory, with the paths planned by the supervisor's setup code. A Grok case also gets its own copy of Grok's
  settings and an empty record of trusted folders, and neither file is copied back.
- R-7241Y: A guard test fails when an agent with persistent hooks has no drift profile, or its setup plans a path
  outside the home directory and Grok's home.

## Rules

### R-02HMA: One binary

Why: one binary is one provisioning artifact and guarantees the spawn CLI exists inside every session (the supervisor
puts its own binary on the session PATH, or in the Mac app's versioned layout the forwarder that reaches the running
version); clap derive is the standard and keeps the grammar declared next to the types.

enforced_by: review

### R-JXKJC: The notices check

The check is `scripts/dependency-notices.py --check`.

enforced_by: check:scripts/dependency-notices.py --check,
test:scripts/test-dependency-notices.py::test_check_fails_on_a_stale_or_missing_file_and_passes_on_a_current_one,
test:scripts/test-dependency-notices.py::test_a_template_or_holderless_text_fails_naming_its_crates

### R-WEVKW: Watchdog tests pass their budget as an option

The process tests of the `internal stdio` input watchdog (`crates/farhelm/tests/stdio_exit.rs`) give their child a short
budget through `--stdin-idle-limit-secs`, without changing the test process's environment.

enforced_by: review

### R-J8PDG: Drift tests leave the real vendor configuration alone

Why: those files name the `farhelm` that wrote them and run in every session of that agent on the machine.

A per-launch Codex profile is not such a file: Codex reads it only when started with `--profile` naming it, so the drift
cases that need the user's logged-in Codex may let the shipped launch write it into the real home, provided every case
Deletes its sessions.

enforced_by:
test:crates/farhelm/tests/e2e/real_agent_capture/drift/private_config.rs::the_mirror_keeps_hook_files_private_and_links_everything_else,
review

### R-TX2BM: A private mirror per drift case

An agent's hooks are such files when `AgentKind::offers_persistent_hooks` is true for it. Because the paths to keep
private come from the supervisor's setup code, a vendor's paths are stated once.

Grok's settings and its trust file (trusted_folders.toml) are kept private too, though the setup code doesn't plan them.
Grok writes the trust file whenever a case answers its question or launches with trust on (R-NGR7Y), and its entries
would name folders the test deletes.

enforced_by:
test:crates/farhelm/tests/e2e/real_agent_capture/drift/private_config.rs::every_agent_with_global_hook_files_runs_its_setup_in_a_private_copy,
test:crates/farhelm/tests/e2e/real_agent_capture/drift/private_config.rs::grok_settings_and_trust_answers_stay_in_the_mirror

### R-7241Y: The persistent-hooks guard

The home directory and Grok's home are the two directories the mirror can stand in for.

enforced_by:
test:crates/farhelm/tests/e2e/real_agent_capture/drift/persistent_hooks.rs::the_category_covers_every_agent_with_persistent_hooks,
test:crates/farhelm/tests/e2e/real_agent_capture/drift/private_config.rs::a_hook_path_outside_both_roots_is_refused
