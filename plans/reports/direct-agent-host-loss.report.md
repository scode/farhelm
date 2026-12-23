### What this was about

Each agent runs in a small background process of its own. When that process died, hung or lost its connection, Farhelm
could forget what the user had done last, and could lose track of processes it had to clean up. This plan fixes that for
agents Farhelm shows as a conversation, today Antigravity (ACP). It came from the structural assessment of 2026-12-22,
by way of a TODO entry. You had asked for a fix without a full redesign of how Farhelm tracks that process, and for the
related findings from code review to be included. All of it was found in review; nobody is known to have hit it.

What went wrong before, and what happens now:

- **Lost choice.** A model or effort picked just before the background process died could be gone after Restart. Restart
  now uses it.
- **Lost error text.** If the agent never got started, its last error output could vanish from the error once the
  process was gone. It stays.
- **A replace that deleted too much.** With **Skip session confirmations** on, replacing several sessions at once could
  delete one that showed a launch error while its agent was still starting. Farhelm now keeps the original and asks to
  try again.
- **A session Delete refused.** After a failed Restart or Delete had left a session on its earlier background process,
  and that process then hung, the app's Delete refused. It now ends the process and deletes the session. A new
  background process that hangs is a separate case (see the open questions).
- **Processes left running.** When a Restart failed partway and the new background process died or hung, the new agent
  could keep running unseen. This could happen on a Mac, or on Linux without systemd user services. The agent is now
  stopped, unless a second failure hits the same Restart (see the open questions).

### Things you should know

- **The old transcript is still dropped when the background process dies,** as you decided. The next Restart starts with
  an empty transcript and one warning for each prompt that was never sent. That now also holds after a failed Delete.
- **Replacing one session by itself works as before.** Only a replace of several sessions became stricter, and only for
  a launch error shown beside an agent that hasn't ended.
- **Restarting Farhelm's supervisor still loses what was kept for the next Restart.** If it restarts after the
  background process has died and before the user presses Restart, the unsaved model choice, the unsent prompts'
  warnings and the agent's last error output are gone, as before. Everything new is kept in memory, as planned.
- **Two parts of the plan were already on main** when work started, from the plan before it: judging each session in a
  multiple replace from a single look at it, and one bookkeeping line in the product rules. They weren't built again.
- **Changelog.** There are three entries, each describing fixes to behavior that has been released. The part about
  keeping a model choice corrects a change that isn't released yet, so it is only noted as context there.

### Open questions and possible follow-ups

- **The app's Delete can still refuse a session when the new background process of a failed Restart hangs.** Farhelm
  stops the agent, but it couldn't confirm that the hung process is its own, so the app's ordinary Delete won't kill it.
  From reading the code, two deletes still work, because they permit stopping whatever is there: the app's Delete while
  the session has a terminal tab open, and an agent's delete with `--stop-if-running` once you approve it. This was so
  before this plan. I left it because the plan covers only the earlier background process, and widening what an ordinary
  Delete may kill is your decision. I don't recommend widening Delete unless someone actually hits this.
- **An agent can still be missed when two things fail in the same Restart.** The new background process dies, and then
  Farhelm also can't confirm that the agent's processes ended. On a Mac or on Linux without systemd user services, a
  later Delete then has no way to find that agent. This was so before this plan. I left it because the product rules
  already accept leftovers when two rare faults coincide (R-XJFA6), and closing it means keeping a session attached to a
  process known to be gone. I don't recommend work on it unless it turns up.
- **Delete can lose a race with Farhelm's own reconnect.** If a session is deleted at the moment Farhelm is connecting
  to its background process, that connection can displace the one Delete uses. I saw this only in a test's cleanup. I
  expect Delete to fail with a request to try again, or, where Farhelm already knows the process, to end it directly. I
  left it because it is older than this plan and, as far as I can tell, nothing is lost. I don't recommend work on it.

### The PRs

- #6001: keep the last model choice and error output when the background process goes.
- #6004: a replace of several sessions keeps one whose agent may still be running.
- #6010: keep track of the processes to clean up after a failed Restart or Delete.

### Checks

Run on the final code, except that one comment changed afterwards:

- The 228 tests of the modules this touches (the code that follows an agent's background process, and Restart, Delete
  and Replace for these agents): all pass (run `2109aea8-4448-4204-90e8-03911e0449dc`).
- `cargo clippy -p farhelm-supervisor --all-targets`, `cargo fmt --all -- --check`, `dprint check` on the changed files,
  `scripts/check-test-sleeps.py`, `releasing/check-changelog.py format` and `scripts/spec-for check`: all pass.

Run once on the whole stack, before the last changes, which touched only comments, the changelog and one test:

- 14 end-to-end tests: every one for these agents with "restart" in its name, and one for replacing several sessions
  when an agent named its conversation just as it exited. All pass, none skipped (run
  `8b9e7a72-34d8-47cf-9d10-7dc5c93bd3ec`).

Run to show that the new tests catch the problems, each with a part of the fix taken out. The new tests failed, as they
should:

- the first PR: runs `317f3911` and `22d6b4bb`;
- the second PR: run `68ae605d`;
- the third PR: runs `9c7361d2` and `d3396eeb`. An earlier such run (`0393517c`) showed two tests hanging instead of
  failing, which is fixed.

Repeated, because these tests kill or suspend processes:

- The first PR's race tests: ten times, all passing (first run `2170c34c`).
- The third PR's new tests: ten times (first run `d66dcb28`, last `fc95eb1e`). One failed once (run `a36d53a3`), because
  its cleanup raced with a reconnect. My first correction to that test waited for the wrong thing and failed twenty
  times out of twenty (first run `cc5a1f5c`, last `880ac3c4`). With the final version, that test and the other
  failed-Restart test passed twenty times in a row (first run `042235d3`, last `35c590b1`).

Skipped:

- The GUI, website, installer, provisioning and Podman suites, because nothing here reaches them.
- Tests with real agents, because they spend paid vendor turns and run only when you ask for them.
- Any run on a Mac, because this work ran on a Linux machine. The leftover-agent problem is most likely on a Mac. The
  tests imitate it on Linux by running without systemd.

### Review outcomes

- **Code review:** an independent review of each PR found no bugs. It gave three small findings on the first PR, two on
  the second and four on the third. All were fixed, except the case where two things fail in the same Restart (second
  open question), which was only documented.
- **Check against the product rules:** each PR was reviewed on its own, then the whole stack together. The second PR's
  review found a summary line that left out an exception; I corrected it and checked it myself. The third's found two
  outdated comments; I corrected them, and a narrower review confirmed them clean. The whole-stack review was clean. One
  comment then gained a reference, which I checked myself. The product rules now describe the behavior above, with the
  wording you approved in the plan. I also changed that one summary line: it now says that replacing several sessions
  refuses one Farhelm can't verify, even where deleting it alone would be allowed. It only repeats the approved detail.
- **Wording review:** skipped, because no text in the app was added or changed.

### Landing

#### What else landed

This plan was one of seven that landed together, in this order: remote localhost links on the Mac
(`non-strict-loopback-mac-refusal`, #6009), permission requests after lost agent output (`acp-gap-stale-tool-actions`,
#6002), ended sessions whose agent process Farhelm refused for good (`exited-unusable-direct-agent-unknown`, #6008),
sandbox size on approval cards (`agent-launch-env-card-size-prepare`, #5993), warnings about old agent settings
(`clear-withheld-credentials`, #6003), three small gaps around hosts and launches (`helm-hosts-and-launch-gaps`, #5995,
#6005 and #6006), and choices and processes lost with an agent's background process (`direct-agent-host-loss`, #6001,
#6004 and #6010).

Another plan in this landing works on the same code: `exited-unusable-direct-agent-unknown`, which shows a session as
unknown when Farhelm has refused its background process for good. I merged the two by hand. Reviewing them together
showed a gap that the other plan had left. After a failed Delete, Farhelm connects to the background process afresh, and
it then forgot that it had refused that process. The session showed as ended again, for as long as the process hung, and
an uninstall of the host could have gone ahead although an agent might still run. This plan already carries what Farhelm
knew about the process over to the new connection, so I made it carry the refusal too, in #6010, with two new tests. The
refusal holds until Farhelm can use the process or finds it gone.

#### The landing's review

Three reviewers, each with a part of the rules, checked the rebased change against the specs and for bugs, and found
nothing to fix. Three more reviewers checked how the seven plans and the recent changes on main work together: one for
the desktop app, one for the helm, and one for the supervisor and the protocol. The supervisor's reviewer found the gap
described above. Because that fix changes code, two more reviewers checked it afterwards, against the rules and for
bugs, and found nothing to fix.

The executor's report still stands, except where it says that its tests ran on the final code. They ran before the
rebase and before this fix. The suites under Checks ran on the rebased code. The executor's runs with parts of the
change deliberately broken were not repeated. Nor were its repeated runs of the tests that kill processes.

#### Leftover

The first three are open points in the executor's report. All three existed before this plan.

- **Delete can still refuse a session when the new background process of a failed Restart hangs.** I left it for the
  executor's reason: widening what an ordinary Delete may end is your decision. I also don't recommend it unless someone
  hits this.
- **An agent can still be left running when two things fail in the same Restart.** I left it because the product rules
  already accept leftovers when two rare faults coincide.
- **Delete can lose a race with Farhelm's own reconnect.** I left it because it is older than this plan and, as far as
  the executor could tell, nothing is lost: Delete either asks you to try again or ends the process directly.

One more comes from the review of the landing's fix. **A session's error can turn into an unknown status after a failed
Delete.** It takes three failures: the agent's run failed, Farhelm then refused its background process for good, and a
Delete failed too. The error text is then gone from the session until Farhelm can use the process again. I left it
because that is rare and the unknown status is the cautious one: the session isn't counted as ended, and you can still
delete it.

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
