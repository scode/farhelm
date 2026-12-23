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
