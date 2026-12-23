### What this was about

An Antigravity (ACP) session runs its agent in a small host process that Farhelm reconnects to after a restart. Farhelm
can refuse that process for good: because a newer Farhelm wrote its saved state, because the state is damaged, or
because it belongs to another launch. From then on Farhelm cannot say whether an agent is still running there.

If the session had already been recorded as ended, the app kept showing it as ended. That had three consequences. Delete
promised that no agent was running, and it failed every time with "cannot be read right now … try again", so the session
could not be deleted from the app. Replace started the new session and then failed to delete the old one. Uninstall
counted the agent as ended and went ahead, although one might still be running.

In triage you chose to report such a session's status as unknown, so that the session list, Delete, Replace and
Uninstall all agree. On the planning page you chose to mark this unknown as final when a host reports it to the helm,
because the helm otherwise keeps the last status it knew whenever it receives an unknown.

### Things you should know

- Both choices are in place. Such a session loses its "Exited" mark and shows no status. Delete and Replace say the
  status is unknown and ask whether to end an agent that may still be running; after a yes, Delete works. The exception
  is a process that turns out not to belong to the session at all: Farhelm still refuses to delete through it and says
  why, as before. Uninstall refuses until the session is deleted. A session that had failed still shows its error.
- A Delete that still insists on an ended agent, for example from a dialog opened before the status changed, is refused
  with the real reason and told what to do: delete the session again and confirm ending the agent, or, when a newer
  Farhelm wrote the state, update Farhelm on that host.
- A billed sandbox holding such a session no longer suspends itself when idle, until the session is deleted. Farhelm
  already keeps a sandbox awake while any session's status is unknown; before, the wrong "Exited" let it sleep.
- Right after Farhelm restarts on the host, the old "Exited" can show again for the moment it takes to refuse the
  process once more. During that moment Uninstall can still count the agent as ended, and Delete asks you to try again,
  which then works. I left this because until Farhelm has contacted the process, its record of the exit is all it has,
  and for most ended sessions that record is right. The rule in the plan keeps it that way.
- The protocol version goes up by one, so the app and its hosts have to be updated together, as with any such change.
- The plan said no release note was needed. The repository requires a changelog entry for a fix, so I wrote one
  describing this change. Its notes mention the departure from the plan.

### Open questions and possible follow-ups

No question needs an answer. One leftover:

- Replacing several sessions at once has its own check, which still answers such a session with "Farhelm couldn't verify
  whether the original session can resume. Check the session list and try again." It refuses correctly and changes
  nothing, and the app no longer offers that action for such a session. I left the wording because it predates this
  change and only an outdated session list can still reach it.

### The PRs

- [#6008](https://github.com/scode/farhelm/pull/6008/changes): sessions whose agent process Farhelm refused for good are
  no longer listed as ended.

### Checks

- Run: the supervisor's tests for these sessions, status, session operations and requests: 963 passed (recorder run
  `4720d4f0-7aaa-4f09-8d13-2f120d1a089b`). After that the wording of the new Delete message changed, so I re-ran the
  tests for these sessions and for status: 425 passed (`6741d4ad-19d8-4fb0-ada4-f949f011d516`).
- Run: the protocol library's tests: 393 passed (`ecd067b0-032b-4657-bf48-4f70b82c6277`).
- Run: the helm's tests for its session cache, store, host connections, provisioning and session API: 943 passed and 2
  failed (`2187669e-954c-473b-a31b-c94de16d0c51`). Both failures installed a `farhelm` program left over from an earlier
  build with the old protocol version. With the program rebuilt, both passed (`b90a3dfa-ad68-4b78-84f6-912fdf837e9f`).
- Run: end-to-end tests of these sessions, orderly stop, change notices, version mismatch and creating sessions from the
  command line: 52 passed (`e09fb678-54f6-49b8-b6c3-cbd882fbc094`). One of them skipped its zsh part, because zsh is not
  installed on the test machine.
- After those protocol, helm and end-to-end runs, only comments, text files, the wording of the new Delete message and a
  simplification inside the supervisor changed. The simplification keeps the same behavior and was in place before the
  963-test run. The 425-test run covers the message.
- Run: eight deliberate breakages, each switching off one part of the fix. Every one made at least one of the new or
  extended tests fail (`4c641383-05dd-4601-8336-4aa6c07d6268`, `a3eef9ce-91ae-4d59-b81a-7419305ddfef`,
  `42b4499e-96ec-4d70-9777-8190f5905726`, `3c07cef6-5796-4088-b023-faedb1585653`,
  `8c30c068-a166-4577-8f9b-8433d9009843`, `d4e29c47-cf1e-45ff-b30f-9c4015fd6434`,
  `e315d1c1-6bcb-40b9-99eb-409e46c802c9`, `f745954a-4986-4136-b231-5c2d2380258a`). With nothing broken, the same build
  passed (`bfb74c42-dcdb-4d38-bcbf-688926a9074d`, `59623889-f996-4f69-92f3-ffb1f1767bb4`).
- Run: formatting, clippy for the whole workspace, the test sleep check, the changelog format check, the spec structure
  check, the instruction-file check and the TODO check, all clean, except that the Markdown formatter still complains
  about older entries in the triage archive, as it did before this change. Those are frozen, so I left them.
- Skipped: the desktop app's own tests, because its code did not change and it already handled an unknown status.
  Skipped: a try with a real Antigravity agent. The tests use real host processes with stand-in agents, and the
  condition depends on the saved state, not on the agent.

### Review gate

- Code review (Opus, high effort): no defects. It suggested correcting a comment and removing a duplicated check; both
  are done.
- Spec-compliance review: the behavior agreed with every rule, and nothing needed your decision. The review found that
  two explanatory passages were inaccurate and that two parts of the spec did not list a Delete rule that applies to
  them. I fixed those and had the follow-up changes reviewed again, which led to one more wording correction that I
  checked myself. It also noted, as acceptable, that a general rule about ended sessions keeping their status after a
  restart (R-CZ0W6) now has this exception, which the rules for these agents state.
- User-facing text review: two rewordings of the new Delete message, both applied. It now reads, for example: "this
  session's agent host holds state written by a newer Farhelm, so the agent may still be running and nothing was
  deleted. Update Farhelm on this host to use this session, or delete the session again and confirm ending the agent".

### Landing

#### What else landed

This plan was one of seven that landed together, in this order: remote localhost links on the Mac
(`non-strict-loopback-mac-refusal`, #6009), permission requests after lost agent output (`acp-gap-stale-tool-actions`,
#6002), ended sessions whose agent process Farhelm refused for good (`exited-unusable-direct-agent-unknown`, #6008),
sandbox size on approval cards (`agent-launch-env-card-size-prepare`, #5993), warnings about old agent settings
(`clear-withheld-credentials`, #6003), three small gaps around hosts and launches (`helm-hosts-and-launch-gaps`, #5995,
#6005 and #6006), and choices and processes lost with an agent's background process (`direct-agent-host-loss`, #6001,
#6004 and #6010).

One other plan in this landing works on the same code: `direct-agent-host-loss`, which keeps more of what Farhelm knows
when an agent's background process goes away. I merged the two by hand. Reviewing them together showed a gap that this
plan had left. If you confirmed the Delete of such a session and that Delete then failed, Farhelm forgot that it had
refused the process. The session showed as ended again, for as long as the process hung, and an uninstall of the host
could have gone ahead although an agent might still run. The landing fixed this in #6010: the session keeps its unknown
status until Farhelm can use the process or finds it gone.

#### The landing's review

Four reviewers, each with a part of the rules, checked the rebased change against the specs and for bugs, and found
nothing to fix. Three more reviewers checked how the seven plans and the recent changes on main work together: one for
the desktop app, one for the helm, and one for the supervisor and the protocol. The supervisor's reviewer found the gap
described above. The desktop app's reviewer pointed out two comments in the app's code that described the unknown status
as it was before this plan, and I corrected them. Because the fix in #6010 changes code, two more reviewers checked it
afterwards and found nothing to fix.

The executor's report still stands, with two exceptions. It says that a session that had failed still shows its error.
After a failed Delete, an error that Farhelm knew only from its previous connection to the process now shows as unknown
instead, until Farhelm can use the process or finds it gone. I left that because it takes three failures at once, and
unknown is the cautious answer. The report's test runs were also made before the rebase. The suites under Checks ran on
the rebased code. The executor's runs with parts of the change deliberately broken were not repeated.

#### Leftover

**Replacing several sessions at once still answers such a session with "Farhelm couldn't verify whether the original
session can resume."** It is the leftover in the executor's report. I left it for the executor's reason: it refuses
correctly, and only an outdated session list can still reach it.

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
