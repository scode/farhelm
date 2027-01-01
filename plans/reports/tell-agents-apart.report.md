# Tell a session's agents apart

## What this was about

Suppose you back up a session running Codex, replace it with Claude and restore the backup while Claude is still
running. Once Replace keeps the session, both agents will have the same session ID. Even the launch number can repeat if
you restore the launch files too. Taking over the wrong host could bring back the wrong conversation.

This is milestone 4. Replace still creates a separate session today. The new recovery behavior only comes into play once
a session can have had more than one agent.

## Things you should know

As agreed, Farhelm can recover a later launch of the same agent. When it finds another agent's later host instead, the
session shows as unknown and Restart refuses. Delete and the app's Replace still work with the usual confirmation. A
terminal host can outlive its program, so even an agent that's finished can keep Restart unavailable. If the host goes
away, the supervisor may need to restart before the session reflects that.

Restoring the launch files as well can hide a newer chat, or a newer terminal in a session the backup knows as a chat.
Without the newer launch record, finding those agents would take a wider startup search, which the plan excludes.
Farhelm can then show the backed-up session and resume its old conversation while the newer agent still runs unnoticed.
It won't import the missing agent's conversation into that session.

Going back to an older supervisor requires a copy of the state from before the update. The older build can still read
the hosts this build starts.

## Open questions and possible follow-ups

I recommend planning milestone 5 alone. It builds Replace in the supervisor for tests. Start when milestone 6 can follow
promptly to switch the app and CLI together and remove the old implementation. Until then, fixes to Replace can easily
reach only one of the two versions.

The tests still recover the same agent after interruption before and after the new terminal starts, and find later
terminal and chat launches after restoring a backup. They exercise specific interruption points and saved states. All
cases involving two agents, including both directions between chat and terminal, use constructed rows, tags or records.
No user can perform that swap yet.

The next step needs to save a fresh random ID with the new launch and restore the old ID only with a successful undo. An
ambiguous start or failed undo must keep the new identity and keep the old chat's undelivered text separate. Suppose the
app replaces an agent after a backup restore left the session unknown. The replacement definitely fails to start and
Farhelm successfully puts the old session back. That tells us nothing new about whose conversation the backup describes.
I'd keep the session unknown, with Restart unavailable and Replace and Delete still available with confirmation. Marking
it stopped could let someone restart the backed-up conversation as if it were current. This choice belongs to milestone
5 because only then can Replace undo a switch in the same session. A late conversation report or failure file from the
failed start must never be attributed to the restored agent.

Switching kinds also means keeping track of connections until cleanup finishes. Even a lookup can displace the
connection that owns a terminal. A terminal and a chat can both survive with the same launch number after a restore. The
terminal's exit alone can't establish that both agents stopped.

One existing problem deserves separate review. A damaged terminal launch record naming an open tab can displace that
tab's connection during a terminal-to-terminal Restart. This plan expressly keeps that path unchanged. The existing
reports about missed background cleanup, an older chat displacing newer unsaved work after multiple failures, and a
refused Restart losing track of a process also remain separate as requested.

## The PRs

- [#7597](https://github.com/scode/farhelm/pull/7597/changes) carries the current agent's ID through Restart.
- [#7601](https://github.com/scode/farhelm/pull/7601/changes) checks which agent a surviving host belongs to.
- [#7603](https://github.com/scode/farhelm/pull/7603/changes) handles terminal and chat launches in one session.

## Checks run, reused and skipped

On Linux x86-64 with systemd, tmux, self-SSH and Podman, each PR built the workspace tests with
`scripts/boat/sandbox/build-workspace-tests.sh` and passed
`cargo clippy --locked --all-targets <affected packages> -- -D warnings`. Two builds stopped during compilation. Both
passed on retry with two build jobs. The second interruption was in `a6813117-9851-4d21-ba29-ffec9329c346`, before tests
ran. Cargo also emitted unrelated manifest warnings.

Recorded with
`python3 scripts/record-test-run.py --runner nextest <selection and budget> -- cargo nextest run --locked --workspace --exclude farhelm-desktop -E <filter>`,
four slots and no retries. The first two selections covered host tags, migration, creation, recovery, Restart and
Delete. The second included the full supervisor suite.

- `033e4e22` passed 2,552 tests in `234bcdcf-e227-4eb3-892a-c23ef1ecb692`.
- `6e1f1ee3` passed 3,891 in `0562e6f2-2b01-4e88-98db-7083515e9cec`.
- Two new shell fixtures used an invalid tab ID. Both failed in `35fbfe33-efca-41c4-8b32-242794c2a665` and
  `8625f2ff-d4ce-4767-a6ff-1408faa38763`, then passed with real tab IDs in `056cb5c0-2d57-49e2-8c14-4436880c5906`. A
  systemd case skipped in the first run passed alone in `1b772f70-a959-4944-aa42-4d886efddd8d`.
- `24c49e1e` passed all 4,257 selected supervisor, end-to-end and terminal host integration tests in
  `b2fcc655-8ea4-4b17-a9dd-9b3b4250fdc1`, including the real local Podman lifecycle.

- After review, 53 guard tests passed in `c09468c2-11bb-4251-b8c9-0f98b064cef2`. The wider run on `fdc06ce4` passed all
  4,259 in `734e02ff-505f-4add-aca4-8843b1baca19`.
- With the last change to Delete, `37976925-4fb2-4b69-a80f-3de13da38760` passed 4,258 of 4,259. The GitHub checkout test
  saw its stand-in exit before Farhelm could read the process. This matches the known race recorded on December 26 in
  FLAKES.md. The test passed alone in `fdf5c9a0-6e73-4e44-b306-6bc476111cf6`. The fixture is unchanged and its separate
  fix is outside this plan.
- I reused that wider coverage and Clippy from `31f1a4d5` (same tree as `b249106e`). Only review routing, messages and
  two matching assertions changed afterwards. On the delivered tree, `cargo nextest run -p farhelm-supervisor --lib`
  with the host_terminals and direct_agents filters passed all 398 in `8418777e-3919-4606-89cb-09116f740237`.

Rust formatting, `dprint check`, `git diff --check`, the instructions and TODO checks, and the test delay check passed.
All 335 delays had explanations. `scripts/spec-for check` found 378 warnings and no errors. The login-shell precheck
lacked zsh. Real vendor turns, unrelated suites and on-demand CI were outside the plan.

## Review gate

Opus and GPT 6.3 Astra reviewed each PR independently at high effort. The resulting changes included stronger tests,
keeping an unavailable terminal's status unknown on retry and protecting terminals during concurrent Restarts.

The whole stack was reviewed against the specs, then verified through focused reviews of the repairs. If Delete
discovers another agent, the next listing now drops the old exit even when a second host prevents deletion. The checks
before an agent creates a replacement still leave the original session alone. The last two references for future reviews
were checked locally. Gemini 4 Neon reviewed the in-app text at high effort. I applied five wording fixes, including
clarifying what history Replace and Delete can lose.
