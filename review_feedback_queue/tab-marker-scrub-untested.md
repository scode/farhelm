# The tests cited for stripping the wrong process label check only test helpers

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm labels the processes it starts so that Stop and Restart can tell an agent from a terminal tab, and it strips the
other kind's label at launch. The two tests listed as protecting that stripping check code used only by tests, so
removing it from terminal tabs would go unnoticed. No harm to a user was established.

## Details

Bucket: `other`. A test gap with a limited consequence; no harm to a user was established.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-sessions-3/f6`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/marker_model.rs:152`.

R-17VA6 (`crates/farhelm-supervisor/src/service/sweep/INTERNALS.md:138-145`) is `enforced_by`
`the_marked_decoy_scrubs_inherited_kind_markers_from_its_child` (`marker_model.rs:152`), which inspects
MarkedDecoy::command from the e2e harness (`harness.rs`, about 2989), and
`sleeper_command_scrubs_ambient_markers_but_keeps_declared_ones` (`crates/farhelm-supervisor/src/procs.rs:1864`), which
inspects a test sleeper. Neither calls shipped launch code. Shipped agent half: `scrub_preparation_authority`
(`launch.rs:2518-2527`), covered by the uncited unit test `agent_command_injects_the_spawn_contract` (`launch.rs:4903`).
Shipped tab half: `exec_tab_shell` removes FARHELM_AGENT_ID (`launch.rs:2375-2386`); the reviewer searched the crates
for both the variable name and its constant and found no test asserting it. R-KEMQY
(`crates/farhelm-supervisor/src/launch/CONTRACT.md`) also says the tab helper strips the agent markers. Its cited
`launch.rs` test, `tab_window_command_enters_directory_before_login_shell` (about 4968), checks only the helper's
argument list. The one test found that runs the real helper with a stand-in shell,
`a_tab_started_through_the_forwarder_hands_a_clean_shell_its_folder` (`crates/farhelm/tests/version_lock_forwarder.rs`,
about 370), starts from a cleared environment and reports no marker, so adding FARHELM_AGENT_ID to that fixture's
environment and its report would be a cheap fix. Consequence is limited: agent selection needs the agent marker's value
to equal the swept session's id (`service/sweep.rs`, `environ_markers`), so an unrelated outer session's marker leaking
into a tab would not make Stop or Restart claim that tab.

How to verify: read the two cited tests and that search.

Fix: cite the `launch.rs` test for the agent half, and split `exec_tab_shell`'s command construction out so a unit test
can assert the removal. Source conclusion only; nothing was executed.

Reviewer's suggested bucket: other, at the low end.

Confidence: confirmed that the cited tests touch only helpers; likely that the tab half is untested (text search, not a
read of every test).

Possible cover: none
