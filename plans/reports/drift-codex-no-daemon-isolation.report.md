### What this was about

Codex can hand the shell commands it runs to a shared background server instead of running them itself. A command run
there sits outside the Farhelm session, so Stop and Delete cannot reach it. Farhelm's Codex launch passes `--no-daemon`
to prevent that. The Codex drift test checked that a shell command stayed inside the session, but only for Farhelm's
default launch. That launch's hook flags already keep Codex off the shared server by themselves, so a Codex that ignored
`--no-daemon` would still have passed. The TODO entry asked for a check that rests on `--no-daemon` alone, with a
negative control against a real shared server, without touching the real `~/.codex`.

The Codex base drift case now does this, after its usual turns. It starts a real shared Codex server in a throwaway
private Codex home that holds only a dummy API key. That part needs no login and spends no vendor turn. The server runs
in a transient systemd user scope that the test owns, with Codex's self-updater switched off. Two sessions follow, with
Farhelm's hooks off. First comes Farhelm's own Codex launch with no model, effort, permission or trust choice. A shell
command it runs through Codex's `!` shell mode must stay inside the session's process tree. Then comes the negative
control: exactly that launch's command line with `--no-daemon` removed. The same command must land in the private
server, which the test confirms by tracing the command's process ancestry into the server's scope. Teardown stops the
server and removes its scope on success, failure and panic. The scope also ends itself after 720 seconds, so a run that
times out or is interrupted cannot leave a server behind. Without a systemd user manager the case reports COULD NOT RUN.

### Things you should know

- The plan assumed Farhelm's Codex launch could carry `--no-daemon` as its only argument. It cannot. Every Codex launch
  Farhelm builds (as opposed to a plain command session) carries a permission mode, and with no choice made Farhelm
  fills in the guarded mode (`-a on-request -s workspace-write`). A live run that required `--no-daemon` to be the
  launch's only option failed on exactly that. So the negative control is not the bare `codex` the plan described. It is
  the checked launch's own command line minus `--no-daemon`, and it runs second. The two command lines therefore differ
  only by `--no-daemon`, which is what the TODO entry was after. The two sessions' environments are checked only for
  pointing at the private Codex home; the rest of their environment is not compared. Both are sessions of the same
  supervisor, and nothing else in the environment is known to steer Codex toward or away from its shared server.
- The plan's assumption that the live case spends no vendor turns holds only for the new probe. The Codex base case
  still runs its usual two short turns on your real Codex login before the probe.
- As the plan required, every Codex drift category now waits at startup for the footer's context segment (`· Context`).
  Only the base case ran that wait live in this work. In the private home with a dummy API key the footer had no context
  segment, so a Codex login whose footer lacks it would make every Codex category time out at startup. The new probe
  therefore waits on the composer's "Ask Codex to do anything" hint instead, which the plan had warned can paint before
  the trust question. It accepts the hint only after Codex has asked whether to trust the fresh folder and the test has
  answered, and the shared startup wait does not use the hint at all.
- The live drift run upgraded the installed Codex from 0.172.0 to 0.175.0, the runner's default. The first attempt,
  without the upgrade, never reached the composer: Codex's own "update available" prompt stood in the way.
- The plan said no spec files would change. One did, as a routing fix only: the farhelm crate's manifest now declares
  its dependency on the launch contract and the agent-integration contract. The spec-compliance review found that
  without it the rules this test leans on (how Codex is launched and how an omitted permission is filled) were never
  routed to reviewers of the drift tests. No rule text changed.
- The workspace-wide clippy check with warnings denied currently fails on main, independently of this change: the helm
  has a notification-settings save method that only tests call (`save_ntfy_config`), which clippy reports as unused.

### Open questions and possible follow-ups

- One full Codex drift run (`--category all --harness codex`) would show whether the stricter startup wait holds in the
  other Codex categories, which this work did not run because they spend vendor turns.
- If API-key-only Codex logins matter for the drift suite, a follow-up could check whether their footer shows the
  context segment. If it does not, the startup wait would need to accept something else.
- The unused notification-settings method above is worth a small fix of its own, so the workspace-wide clippy check is
  green again.

### PRs

- #5219 `test: isolate codex --no-daemon in the drift process-tree check`: the isolated probe and its negative control,
  the stricter Codex startup wait, the farhelm manifest's routing fix, the drift docs, and removal of the TODO entry.

### Checks

- Ran: the live Codex base drift case, `python3 -B scripts/run-harness-drift.py --harness codex`. It passed on Codex
  0.175.0, run 9fe77fec-ea31-44a8-b40c-7afc7c3e4874, with both verdicts printed. Earlier attempts were kept as evidence.
  Run ad701ad4-155f-4258-acd5-2b9900c045fb failed: with `--no-upgrade` on Codex 0.172.0, the update prompt blocked
  startup. Run b6516f71-7127-4c5d-84ce-a0b97621128b passed with the earlier bare-codex control. Run
  990d6f2f-a64a-4161-95a3-5344511649e7 failed and exposed the filled-in permission flags. No private server scope was
  left after any run.
- Ran: the drift module's non-ignored tests,
  `cargo nextest run -p farhelm --test e2e -E 'test(/real_agent_capture::drift::/)'` through the recorder. 74 passed,
  run fc23aac0-281e-4843-a04e-2a51e634d18a.
- Ran: `cargo clippy --all-targets -- -D warnings`, which fails only on the unused helm method above, in a file this
  change does not touch; and `cargo clippy -p farhelm --tests`, with no warnings in the changed code.
- Ran: `cargo fmt`, `dprint check`, `scripts/check-test-sleeps.py` (0 delays lacking a rationale) and
  `scripts/spec-for check` (0 errors).
- Reused: the final commit differs from the one run 9fe77fec tested only in comments, docs, the manifest's dependency
  list and one equivalent code rewrite, none of which changes what the test does, so that run still covers it.
- Skipped: the other Codex drift categories under the new startup wait (they spend vendor turns, and the plan asked only
  for the base case), and the full test battery (the change touches only opt-in drift tests and their docs).

### Review gate

A fresh-context Opus 5.5 reviewer at high effort found no blockers. It had two medium findings, both fixed. First, the
check that the private server runs the same Codex version as the CLI under test passed when the server's report lacked
both version numbers. It now requires them. Second, the launch's options were checked against a list of forbidden flags
rather than exactly. That led to the discovery above and the reworked control. Its low findings were also fixed. The
part of Farhelm's launch that points Codex at the private home had no unit test. A server could outlive a run that timed
out; the scope's own lifetime now bounds it. Teardown stopped sending kill signals after a single failed query of the
scope. Its wording nits were fixed too. A re-review of the reworked control found it sound, including running the
negative control second.

The execution-time spec-compliance review was clean once the farhelm manifest's dependency on the launch and
agent-integration contracts was added. That was its one fix-in-this-work finding, a routing gap that predates this work.
Every rule the plan listed complies, and so do the Codex launch rules routing had missed. Two routing limits were
recorded with nothing to do now. The test files cannot be routed to the Codex product spec, and the systemd scope
helper's dependency cannot be declared, so future reviews of these tests need those rules brought in by hand.
