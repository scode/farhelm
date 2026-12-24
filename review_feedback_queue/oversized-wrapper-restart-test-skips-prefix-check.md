# The test that oversized stored wrapper prefixes still restart never reaches the prefix checks

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Sessions created before Farhelm limited the size of a wrapper prefix must stay restartable. If a later change applied
the new limit when restarting them, every such session would become impossible to restart, and the test written to catch
exactly that would still pass. No current misbehavior was found.

## Details

Bucket: `other`. Test gap only; both production checks use the shape-only function today.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-core-5/f3`. Source and contract analysis only, unless the text says
otherwise.

a_stored_wrapper_prefix_over_the_limits_still_restarts (`crates/farhelm-supervisor/src/service/core.rs:20252`) says
'Applying the new limits when a launch is prepared would leave those sessions impossible to restart (R-75ND8)'. Its
helper restart_ambiguous_create (core.rs:20301) stores the wrapped SessionLaunch::Agent in the database row, but
publishes the in-memory entry from entry_with(None, Launching) (core.rs:21441), overriding only id, cwd and
canonical_cwd. That entry keeps launch = SessionLaunch::plain_command("agent") and a Generic snapshot with
wrapper_prefix_words 0. A plain Restart builds only its argv from the stored row (session_snapshot, relaunch_argv);
Supervisor::relaunch then passes (&entry.info.launch, &entry.snapshot) to relaunch_into_terminal, which hands them to
prepare_launch. ShellSource::of (core.rs:3127) gives None for a command launch with no resume text, so `selection` is
None and wrapped_agent is false. Both places that check the prefix during preparation are therefore skipped:
prepare_launch (core.rs:16038) and wrapped_agent_shell_line (core.rs:3151). The oversized words travel as ordinary argv.
The row-side launch is the only part of the fixture that carries a wrapper selection. Production publishes both from the
same launch, so the mismatch exists only in the fixture. A search of crates/ for WRAPPER_PREFIX_MAX_BYTES and
WRAPPER_PREFIX_MAX_WORDS found no other supervisor test using the limits; the farhelm-proto tests cover the two check
functions, not which one launch preparation calls.

Verify: change check_wrapper_prefix_shape to check_wrapper_prefix at core.rs:16038 and 3151; by this reading the test
still passes (not run).

Fix: have restart_ambiguous_create set the entry's info.launch, info.agent_kind, info.invocation and snapshot
(IntegrationSnapshot::of(&launch)) from the launch it stores, or load the entry through reload_sessions.

Confidence: confirmed from source.
