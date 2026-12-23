### What this was about

In an Antigravity (ACP) session, Farhelm asks you before the agent runs a command or edits a file. The agent's request
can leave out the command and give only a summary, because it assumes Farhelm already knows about that tool call.

That broke when Farhelm lost some of the agent's output. This happens when an agent writes more than Farhelm keeps while
nothing reads it, for example while the supervisor restarts. The lost part could have changed the command, or started a
new one. Farhelm then showed the older command, or only the summary, and still offered Allow. You could approve
something other than what you saw.

You chose to refuse such requests until Farhelm can tell again what the agent is asking. At planning you also decided
that this must survive a supervisor restart, and that only the agent finishing a turn, or `/clear`, ends it.

### Things you should know

- After lost output, Farhelm shows the tools that were running as cancelled, because it can no longer say how they
  ended. They may still be running. If the agent reports one finished later, its entry shows that.
- Until the agent finishes a turn or you run `/clear`, Farhelm refuses each request about a tool it didn't see start
  after the loss, and a warning says why. A tool the agent starts afterwards can be approved as usual.
- Some harmless requests are refused too, mainly for tools that started before or during the loss. I expect few: in the
  three requests measured from a real Antigravity during planning, the agent reported the tool before asking, and such a
  tool can be approved if it starts after the loss. That is a small sample.
- If you cancel the turn after a loss, the refusals go on into the next turn and stop when the agent finishes that one.
- An update to this version can meet a session whose open turn had already lost output. A request waiting there loses
  its details and can only be refused, and a warning says so. You approved this at planning.
- The same protection applies when output is lost while `/clear` is running and Farhelm then abandons the clear. The
  plan didn't mention this case. I included it because the old conversation then goes on, and the same wrong approval
  was possible.
- The plan called for no release note. I left a short one for the release to consider, because the change is a fix users
  can see.

### Open questions and possible follow-ups

- Two other ways to lose track of a tool call aren't covered yet: an over-long message about a tool, and more tools
  running at once than Farhelm keeps track of. Until they are, a request after either one can still show an older
  command or only a summary, and offer Allow. They are left over because each has its own plan in the queue
  (`acp-overlong-tool-call-guard` and `acp-max-open-tools-eviction-guard`).
- After lost output, a tool's updates can show up under an older tool's entry, so that entry describes the wrong tool.
  It takes an agent that uses one ID for two tools in a row, with the end of the first and the start of the second both
  in the lost output. This was so before this change. No wrong approval can come from it, because Farhelm didn't see the
  second tool start and so refuses requests about it. I left it because Farhelm can't tell this case from the first tool
  still running. I recommend accepting it and recording it as an accepted gap. The alternative is to stop updating any
  entry from before a loss, and then tools that really did finish later would stay shown as cancelled.

### The PRs

- [#6002](https://github.com/scode/farhelm/pull/6002/changes): refuse permission requests Farhelm can't vouch for after
  lost output.

### Checks

Run on the delivered version:

- `cargo nextest run -p farhelm-supervisor --lib -E 'test(/^direct_agent::(acp|checkpoint|runtime)::tests::/)'`: the 300
  tests of the code that speaks the agent's protocol, saves its state and runs its sessions. All passed (run
  `37831ca9-78c5-4f38-916a-ac7dcb2232c7`).
- `cargo fmt --check` and `cargo clippy` with warnings denied for the supervisor, the test-sleep check, the changelog
  format check and the spec tree check, all passing.

Reused, from an earlier version of this change:

- Two runs of the same tests with part of the protection taken out, to prove the tests notice. Each failed one test, as
  it should. Since then only comments, one warning's wording and tests have changed.
  - With the refusals wrongly ending when you cancel a turn: run `802b1c98-f59e-43aa-9c42-1564ccafc0df`.
  - With a loss during `/clear` ignored: run `65f14711-dd94-400a-81ec-879bdbb0cc55`.

Skipped:

- The end-to-end tests of the real program. The change is inside the code that speaks the agent's protocol and saves its
  state. The tests above run that code with Farhelm's real agent-hosting process and a scripted agent, and load every
  saved format.
- A run with a real Antigravity. It can't be made to lose output at a chosen point.

### Review gate

- The code review (opus, high effort) found nothing serious. It raised four small points, all fixed: comments that no
  longer matched the code, and two gaps in the tests.
- The spec-compliance review covered the whole change: reviewed, then corrected locally. It found one summary sentence
  in the permission rule (R-2G0T3) that was looser than the detail you approved about when the refusals end. I brought
  it in line with that detail, and what you approved is unchanged.
- The user-facing text review found one clumsy warning, the one shown after an update for a request that was already
  waiting. I reworded it. It now says Farhelm can no longer show reliable details for that request.

### Landing

#### What else landed

This plan was one of seven that landed together, in this order: remote localhost links on the Mac
(`non-strict-loopback-mac-refusal`, #6009), permission requests after lost agent output (`acp-gap-stale-tool-actions`,
#6002), ended sessions whose agent process Farhelm refused for good (`exited-unusable-direct-agent-unknown`, #6008),
sandbox size on approval cards (`agent-launch-env-card-size-prepare`, #5993), warnings about old agent settings
(`clear-withheld-credentials`, #6003), three small gaps around hosts and launches (`helm-hosts-and-launch-gaps`, #5995,
#6005 and #6006), and choices and processes lost with an agent's background process (`direct-agent-host-loss`, #6001,
#6004 and #6010).

Other fixes for Antigravity (ACP) sessions reached main after this plan was built, among them stricter handling of a
`/clear` that is cut short. They work with this one. Farhelm still refuses the affected requests until the agent
finishes a turn or a `/clear` succeeds. In a session with Guarded permissions, if output is lost after a `/clear` has
already opened the new conversation, Farhelm now ends the run with an error instead, and then there are no requests to
approve. None of the round's other plans changes this protection. The rebase had no conflicts in the code.

#### The landing's review

Two reviewers, each with a part of the rules, checked the rebased change against the specs and for bugs. They found one
thing to fix. A sentence in the rule about permission requests said that the protection applies to a session that is
ready, and left out a `/clear` that is still running. The code covers both, as the executor's report says, and so does
the rule's own summary. I corrected that sentence. Nothing in how Farhelm behaves changed. Three more reviewers checked
how the seven plans and the recent changes on main work together: one for the desktop app, one for the helm, and one for
the supervisor and the protocol. They found nothing to fix here.

The executor's report still stands, except that its test runs were made before the rebase. The suites under Checks ran
on the rebased code. The executor's runs with parts of the change deliberately broken were not repeated.

#### Leftover

Both are open points in the executor's report. I added one case to the first.

- **Some other ways to lose track of a tool can still lead to an approval that shows an older command or only a
  summary.** They are an over-long message about a tool, more running tools than Farhelm tracks, and a damaged message
  about a tool, which the executor's report doesn't mention. I left them because each has its own plan in the queue
  (`acp-overlong-tool-call-guard`, `acp-max-open-tools-eviction-guard` and `lost-tool-details`).
- **After lost output, a tool's updates can show up under an older tool's entry.** It was so before, and it can't lead
  to a wrong approval. I left it for the executor's reason: Farhelm can't tell the two tools apart. Accepting it as a
  known gap, as the executor recommends, is your decision, and I recommend the same.

#### Checks

Checks run now, on Linux, on the round's seven plans together. The code that landed is the same as in commit 62b530b1.
The commits on main have other IDs, and main also gained two small changes meanwhile, to the agents' records tool and to
planning documents, which do not touch this code. Part of the checks ran just before the landing's own fixes, on commit
4bc0c3a6. After that commit only one fix changed code, the one for a refused process after a failed Delete. It is in the
supervisor alone, and the supervisor's checks were run again with it. The other fixes changed comments and the wording
of rules.

On the version that landed:

- The supervisor library suite, `cargo nextest run --locked -p farhelm-supervisor --lib`, on a boat sandbox: 2209
  passed, and the 12 others are ignored by design (run 275b660b-6e70-4450-92a2-8341ac1ad429).
- The new test for that fix, run once with the fix taken out, on a boat sandbox: it fails as it should, because the
  session shows as ended again (run 419b34e1-d746-4ae9-b55d-0189bca9647b).
- `cargo clippy --locked -p farhelm-supervisor --all-targets -- -D warnings` passed, on a boat sandbox.
- End-to-end tests with real helm and supervisor processes, on a boat sandbox:
  `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^(MODULES)::/)'` with the modules `direct_agents`,
  `session_lifecycle`, `agent_relay`, `host_connection`, `host_restarts`, `structured_launches`, `restart_with_resume`
  and `merged_hosts`: 181 passed (run 5ee15e6d-8fb7-487a-ad3a-c23aca4c575e). One of them printed `SKIPPED`: the sandbox
  has no zsh, so the connection to a remote host whose login shell is zsh was not checked.
- `cargo fmt --all --check` and `python3 -B scripts/spec-for check` passed.

Just before the landing's fixes:

- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`, in two halves on two boat
  sandboxes: 5008 passed in all (runs ecd32f7d-f47d-4847-9e57-d02107f4eb88 and 416d6dd9-a42b-47ce-9fbb-2d1c46abc87a).
  The 4 other tests in the suite are ignored by design.
- The helm library suite, `cargo nextest run --locked -p farhelm-helm --lib`, on a boat sandbox: 2349 passed, and the 2
  others are ignored by design (run dcfe23fa-5454-418d-a8f4-cc5f630a4bf1).
- The supervisor and protocol library suites, `cargo nextest run --locked -p farhelm-supervisor -p farhelm-proto --lib`,
  on a boat sandbox: 2600 passed, and the 13 others are ignored by design (run 4e2df822-29eb-42b3-9d6c-a86323fa18ce).
- The tests of the terminal model and of the command that starts a session from another one,
  `cargo nextest run --locked -p farhelm-grid-model -p farhelm --lib --test links --test model --test paths --test fixtures --test spawn_cli`,
  on a boat sandbox: 156 passed (run 5b9f07d0-bfe3-4339-bd99-939cbdc7a994).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed, on a boat sandbox.
- `python3 scripts/check-gui-goldens.py`, which compares every scene of the app with its reference picture: all match
  (run 17da28bc-7ed9-4fed-ad6f-291e9dbfdac9).
- `python -B scripts/check-test-sleeps.py` with the isolated interpreter, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`,
  `python3 scripts/check-agents-md.py` and `python3 -B scripts/test-gui-agent.py` passed.

Not a clean pass: `dprint check` on the changed Markdown files reports only an older entry in the archive of triage
decisions. That file's older records are not edited, so it was left alone.

Reused: no executor run is counted here as a pass of the landed code. The executors' runs with parts of a change
deliberately broken were not repeated. They show that the new tests notice the problems, on the code before the rebase.

Skipped:

- The other end-to-end tests, the smoke test that drives the real app, and the installer and provisioning tests. The
  library suites and the end-to-end tests above cover the code this round changes.
- A Mac. The landing has none, so the change to remote localhost links ran only in its unit tests.
- Live agents, which cost paid turns.
- On-demand CI. Landing does not require it.
