### What this was about

The agent manual described child sessions but left `farhelm spawn` out of the command list. A sandbox build could look
stuck after approval. Farhelm asked users to approve requests that would fail because of a relative folder or a working
agent. Some refusals sent a command-line caller looking for an Agent tab.

### Things you should know

The manual lists spawn and the flags it accepts. As agreed, a slow command still prints one line after two seconds.
Spawn always gets the ordinary nine-minute approval notice, even with a template. If an agent create using a template or
a clone could start a sandbox or container, or a recipe requests one, the line explains the nine-minute approval wait
and up to 30 more minutes of waiting for the build. Stopping the command after approval leaves the build running. Check
`farhelm agent sessions` before retrying.

For ordinary creates and clones, Farhelm checks the resolved folder spelling before asking. Use an absolute path, `~` or
a path under `~/`. Spawn still resolves relative paths locally. The target host still checks that the folder exists, so
a missing folder can fail after approval.

When the helm sees a resumable session doing work, including background work, it refuses restart without
`--stop-if-running` before asking. A refusal leaves ongoing work alone. Passing the flag authorizes stopping the working
agent to restart it, so a task in progress can be interrupted. Normal approval rules still apply. The listing can be
stale. As agreed, the helm avoids a new trip to the host, so a recently idle session can still get this refusal. If work
starts later, the supervisor checks again and the agent gets the same advice. The desktop app and HTTP callers keep the
original refusal. This uses the unreleased protocol version 129. Recheck at landing if a release intervenes.

Launch errors now identify which options or templates conflict. Templates apply before flags, so a later flag cannot
repair incompatible templates. If an agent removes a declaration from a command template, the advice also explains how
to remove its argument placeholder and resume command.

### Open questions and possible follow-ups

All five findings and their TODO are resolved. The manual already described spawn in prose, so checking the remaining
reports against current behavior still matters. I recommend one more small batch in the user experience effort. Verify
the separate reports about an omitted host option and a template name already in use together. Both concern template
remedies and were outside these five findings. Decide on changes after checking which options work for creation and
which work for edits.

One unrelated error surfaced in review. If the working folder contains bytes that are invalid UTF-8, spawn refuses it
safely but leaves the path out of the explanation. That predates this plan and needs separate work on how to show those
bytes safely.

### PRs

- [#7321](https://github.com/scode/farhelm/pull/7321/changes) lists spawn and explains the build wait.
- [#7326](https://github.com/scode/farhelm/pull/7326/changes) checks folder spelling and restart consent before
  approval.
- [#7329](https://github.com/scode/farhelm/pull/7329/changes) explains launch conflicts in command-line terms.

### Checks run, reused and skipped

Linux x86-64 recorded nextest runs used four slots and no retries. The manual and waiting checks passed twice, 40 tests
each, on 9dc371ae (df428d71-4467-4b78-804b-24ada9a75c6a) and f349155a after review
(3fb798b7-f4a6-43db-8f04-3d45ba85b876). I reused the spawn process results because later changes leave its timing and
output path alone.

- `cargo nextest run --locked -p farhelm --bin farhelm --test spawn_cli -E 'test(agent_instructions) | test(agent_client) | binary(spawn_cli)'`

The pre-approval, protocol, storage and restart run passed 1,081 tests including five end-to-end cases on 37cd0793, the
tree of dd841746 (8de8fc2e-5fc9-4a7f-bf1e-a4e32368292a). I reused the restart and wire results because later edits left
them unchanged. The later exhaustive match for folder errors was exercised with the launch tests.

- `cargo nextest run --locked -p farhelm-proto -p farhelm-supervisor -p farhelm-helm -p farhelm --lib --test e2e -E 'package(=farhelm-proto) | test(agent_launch::) | test(agent_requests::) | test(restart_needs_stop_consent) | (package(=farhelm-supervisor) & (test(store::tests) | test(restart))) | (binary(e2e) & (test(agent_restart_keeps_the_choices) | test(restarting_a_working_session_without_consent) | test(a_second_restart_cannot_reap) | test(restored_backup)))'`

Two combined builds stopped during compilation with exit 143 (8f7a9de5-cc84-4ee1-8318-c183683451e2 and
7b62b3ae-c4b5-41a4-be72-f5b8c9b583aa). I split the selection. The CLI, template and helm run passed 501 tests at
07d24446, the tree of cb3956b1 (186adc6d-c5a2-41dc-b8f5-f84d3d0c350c).

- `cargo nextest run --locked -p farhelm-proto -p farhelm-helm -p farhelm --lib --bin farhelm -E 'test(agent_launch::) | test(agent_requests::) | test(template) | test(launcher::) | binary(=farhelm)'`

The recorder declined a per-package configuration option before launch. With test debug information and incremental
compilation disabled, `cargo nextest run --locked -p farhelm-gui --lib -E 'test(template)'` passed 634 tests on the same
tree (a54064a8-ff5a-4b87-a98e-4c7fb53163c8). I reused that result because the corrections only affect CLI advice and
comments.

After review the recorder ran
`cargo nextest run --locked -p farhelm-helm -p farhelm --lib --bin farhelm --test spawn_cli -E 'test(agent_launch::) | test(agent_requests::) | binary(=farhelm) | binary(spawn_cli)'`.
All 417 passed on 851cee40, the tree of 8e2091a0 (c686371a-9e21-4a80-913d-3049c441d5ce). After the wording changes the
same 417 passed on 43bf9dd4, the tree of 40b27144 (8070437c-542d-4446-8d8f-e7c3d26cfbb2). No runtime skips in these
selections.

Strict Clippy stopped on an existing chat event size warning and then a cloned slice in a host tab test. All targets of
the four touched crates passed with only `large_enum_variant`, `cloned_ref_to_slice_refs` and the previously observed
teardown test lint `err_expect` allowed on the command line. Those warnings are outside this work. Formatting,
whitespace, changelog, TODO, delay annotations, instruction and spec checks passed. One delay check timed out, then
passed on retry and on the final revision. Two unrelated queued plans cite missing headings and the spec checker
reported 364 warnings. Review of the affected files found no new routing issue. I left existing cross-references alone
because changing what other modules own is outside these fixes. I skipped full workspace and screenshot runs because no
rendering or other product surfaces changed.

### Review gate

Opus High reviewed each draft. I corrected the effort counts, made future verbs require a notice choice, clarified the
cached checks and fixed advice about conflicting templates and undeclarable agents. The whole-stack spec review found
that choosing an agent indirectly through a model could suggest a permission mode the agent lacks. It also caught stale
spawn help and a rule that could be read as giving spawn the longer wait notice. I corrected those and added a
model-only test. Independent delta review verified the fixes. I then shortened a comment and applied the Gemini 4 Neon
High wording review locally, including clearer folder help and template advice. I kept the explicit agent flag where the
plan calls for it.
