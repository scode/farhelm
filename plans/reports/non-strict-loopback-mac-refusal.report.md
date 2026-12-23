### What this was about

A localhost link printed in a session on a remote host means that host's localhost. In the Mac app, a plain click still
opens it on your Mac, and ⌘-click opens it on the remote host through a tunnel. Farhelm shows which host the link means
before either click counts.

That protection only covered links Farhelm can open through a tunnel. A few kinds of localhost link can't be: clickable
text whose hidden address a program wrote in an unusual form (`http:localhost:5173`, or with a space in front of the
address), addresses over 4096 bytes, and addresses on port 0. Farhelm treated those as ordinary web links. ⌘-click on
one opened whatever runs on the same port of your Mac, with no warning, when you had asked for the remote host.

You chose to protect every link that leads to localhost, however it is written. At planning you chose to keep the
unusually written ones clickable, with the full protection, rather than make them plain text.

### Things you should know

- Pointing at one of these links in a remote session now shows the port and host, says Farhelm can't open the link
  through a tunnel so ⌘-click won't open it, and says a plain click opens it on your Mac. That is the same panel
  ordinary localhost links get, with a different last line.
- ⌘-click on one opens nothing. A message says Farhelm can't open the link through a tunnel, and how to open it on your
  Mac instead.
- Neither click works until Farhelm knows whether the session is on your Mac, as with other localhost links. For these
  links that wait is new, and it covers sessions on your Mac too, where they used to open at once. A click that comes
  too early is refused with a message.
- A plain click now needs the whole panel to be visible first. An address over 4096 bytes can be too long to fit in a
  small window. The click is then refused, and the message says to enlarge the window. Before, it opened without a panel
  if it was printed as text.
- Once Farhelm knows a session is on your Mac, its links open as before. Farhelm on Linux is unchanged.
- The plan called for no release note. I left a short one for the release to consider, because the change is a fix users
  can see.

### Open questions and possible follow-ups

- One rare spelling of localhost still has no protection: `http://[::ffff:127.0.0.1]:5173`, the IPv4 address written
  inside an IPv6 one. On a Mac it reaches your Mac's own localhost, but Farhelm treats it as an ordinary web address, so
  either click in a remote session opens it on your Mac without a warning. It was like this before. I left it because
  the rule you approved protects the addresses on Farhelm's list of localhost addresses, and that list leaves this one
  out on purpose. Protecting it would widen the rule, which is your decision. I recommend leaving it unless you see a
  program print it. If you do, the small fix is to give it the same warning and ⌘-click refusal, without tunneling it.

### The PRs

- [#6009](https://github.com/scode/farhelm/pull/6009/changes): protect remote localhost links on the Mac whether or not
  they can be tunneled.

### Checks

Run on this change (the tests through the test recorder):

- The link tests of the shared terminal model (`cargo nextest run -p farhelm-grid-model`, filtered to the links tests):
  54 passed, run `9ef8e680`.
- Every desktop app test of terminals and of directly integrated agents (`cargo nextest run -p farhelm-gui`, filtered to
  those two areas, 1164 tests): passed, run `4fef54b2`. Two things changed after it. First, code review led me to
  rewrite one test. The rewritten test failed once because its made-up terminal output was invalid (run `90f3af2f`), and
  passed once that was fixed (run `e03a7f8e`). Second, the wording review changed one sentence of the new panel text,
  the only app change since the big run. The 85 localhost and tunnel tests then passed on the final version (run
  `c3977aeb`).
- Formatting, lints with warnings as errors for both crates, the test-delay check, the changelog format check, the spec
  check and the instruction-file link check: passed.

Reused: none from outside this plan.

Skipped:

- The desktop app's image comparisons, because no compared screen shows these links.
- Any run on a real Mac. The tests run the Mac behavior on Linux through the app's own platform setting, and this change
  adds no code that only a Mac can run.
- The helm, supervisor and web suites, because none of their code changed.

### Review gate

- Code review (opus, high effort): no bugs found in the app. It raised four smaller points, and all are fixed: leftover
  lines in the feedback index, one test that didn't cover what it claimed, a missing caveat in the release note draft,
  and one imprecise rule summary.
- Spec-compliance review: reviewed, then corrected locally. It found one rule summary that forgot to say the ⌘-click
  refusal applies only in remote sessions. The app already behaved correctly.
- User-facing text review (Gemini 4 Neon, high effort): one finding on the hint's wording, applied with a small change
  so the hint still mentions ⌘-click.

### Landing

#### What else landed

This plan was one of seven that landed together, in this order: remote localhost links on the Mac
(`non-strict-loopback-mac-refusal`, #6009), permission requests after lost agent output (`acp-gap-stale-tool-actions`,
#6002), ended sessions whose agent process Farhelm refused for good (`exited-unusable-direct-agent-unknown`, #6008),
sandbox size on approval cards (`agent-launch-env-card-size-prepare`, #5993), warnings about old agent settings
(`clear-withheld-credentials`, #6003), three small gaps around hosts and launches (`helm-hosts-and-launch-gaps`, #5995,
#6005 and #6006), and choices and processes lost with an agent's background process (`direct-agent-host-loss`, #6001,
#6004 and #6010).

Nothing that reached main after this plan was built changes links to localhost, and none of the round's other plans
does. The rebase left the change as it was.

#### The landing's review

One reviewer checked the rebased change against the specs and for bugs. Three more reviewers checked how the seven plans
and the recent changes on main work together: one for the desktop app, one for the helm, and one for the supervisor and
the protocol. They found nothing to fix here.

The executor's report still stands, except that its test runs were made before the rebase. The suites under Checks ran
on the rebased code.

#### Leftover

**One rare spelling of localhost still has no protection:** `http://[::ffff:127.0.0.1]:5173`. This is the open point in
the executor's report, and it was so before. I left it for the executor's reason: the rule you approved leaves this
address out on purpose, and widening it is your decision. I also recommend leaving it unless a program turns out to
print it.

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
