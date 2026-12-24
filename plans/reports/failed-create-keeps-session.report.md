### What this was about

Starting a session can fail after its agent is already running, for example when Farhelm's database refuses the write
that records the launch as running. Farhelm then stops what it started and removes the session. It removed the session
even when it could not confirm that everything had stopped: when systemd did not confirm the end of the session's scope,
or when the search for leftover processes failed. Whatever still ran then had no session left to delete it by.

You decided on 2026-10-02 and 2026-10-11 that such a start should fail visibly and keep its session, so that a later
Delete can retry the cleanup. This plan does that. Requiring systemd on Linux is the separate plan that comes after this
one.

### Things you should know

- **When a session is kept.** If a start fails and Farhelm can't confirm its cleanup, the session stays in the list with
  the status Error, also after Farhelm restarts. (If Farhelm can't even end the process that runs the agent's terminal
  or connection, the session is kept as a launch that was never confirmed, as before.) The error says: "Farhelm could
  not confirm that everything it started has stopped, so it kept the new session "…". If the new session is still in the
  session list, delete it to retry cleanup. Details: …", followed by the causes. Sending the same request again gives
  the same error and starts nothing, until you delete that session. If everything is confirmed stopped, no session is
  left, as before, unless the start had already made a managed checkout, which still keeps a failed session.
- **It says "new session" because of Replace.** A failed Replace leaves the old session untouched beside the kept one,
  with the same title. Deleting the old one would lose its conversation.
- **A new sandbox or container is still removed.** When the failed start was the first one in it, Farhelm still tries to
  delete it, and the kept session goes with it.
- **Cleanup after a failed start now also finds an agent that hides its session marker** (the environment variable by
  which Farhelm recognizes a session's processes), on launches without a systemd scope (all of macOS, and Linux without
  a user manager). The failed start's own cleanup looks for the agent's process directly, and the kept session remembers
  that process for its Delete, Stop and Restart. Farhelm remembers it only until it restarts, because by then the number
  may belong to another process. A Delete after a restart finds such an agent only by its marker.
- **Three questions in the app changed.** Delete, Replace and Restart said that the agent (or shell) "never started"
  about every session with the status Error, except Antigravity (Farhelm) sessions, which have their own wording and
  keep it. That can be false, and already could be for a failed start with a managed checkout. They now say "the agent's
  launch failed" (or "the shell's launch failed"). For a kept Antigravity (Farhelm) session, Delete and Replace say that
  the agent "failed and has ended", although it may be what is still running. Its Delete looks for it anyway. The plan
  accepted this.
- **When the start fails because you deleted the session meanwhile, there is still nothing to keep.** The error now
  names what was not confirmed. In that case the agent's private Codex profile file (settings Farhelm writes for one
  session; it holds no credentials) can now stay behind for good, because an agent that may still run could be using it.
  This makes an existing review queue finding, about profile records that nothing removes, a little more likely.
- **One failure can still lead to a second agent.** If the disk also refuses the write that records the failure, the
  session is listed as a launch that was never confirmed, and sending the request again may start a second agent. The
  plan accepted this.
- **Beyond the plan: an Antigravity (Farhelm) session whose start fails very early.** The code review found that such a
  start can fail before Farhelm has identified the agent's process. On a launch without a scope the cleanup could then
  miss the agent and still count as confirmed. I fixed this here, because it is the same bug. Such a failure now waits
  up to five seconds for the agent to be identified before it is reported.
- **Some written rules changed beyond the plan's list.** The plan listed the rule edits. I also changed two rules: the
  short summary of how a launch error is recognized (R-HWJTJ), and the summary and detail of when an Antigravity
  (Farhelm) session's agent counts as ended, which now says so also for an agent that may have outlived the process it
  ran in (R-CF6Z6). One sentence was added to the rule about what Delete looks for (R-E9QT5). They now fit a session
  kept after a failed start. The rule about where cleanup starts looking for processes (R-KQHJK) also says that a failed
  start waits for the agent to be identified, counts as unconfirmed if it can't be, and does not cover the gap described
  below. The short summary of the general cleanup rule (R-A2RY0) says what the plan proposed in fewer words, because its
  file has a size limit. You were not asked about these; they describe the behavior in this report.
- **One unrelated test is fixed.** A Restart test failed once while I was checking this change. The test counted a
  process that had just exited as still running. Restart itself was right.

### Open questions and possible follow-ups

Nothing here needs a decision from you. One gap remains, older than this change and outside the plan: when the small
Farhelm process that runs the agent (its terminal, or its connection for Antigravity (Farhelm)) does not start properly,
or Farhelm can't connect to it, the cleanup still goes by the scope and the session marker alone. Without a scope, an
agent that hides its marker and also ignores the signal sent when that process ends could survive and leave no session.
Nobody has shown an agent that does both. The review queue has it for a failed start and for a failed Restart.

### The PRs

- [#6090](https://github.com/scode/farhelm/pull/6090/changes): the kept session, the cleanup, the app's three questions,
  tests, the written rules and the changelog. It also removes the TODO.md entry, as planned, and one review queue entry
  that this fixes ("a create that fails after its agent started can leave that agent running"), which the plan had not
  listed. Its unfixed part moved into the related entry that stays.

### Checks

Run on this change, through the test recorder:

- `cargo nextest run -p farhelm-supervisor -E 'test(service::) + test(store::) + test(hosts::) + test(direct_agent::)'`
  (`e4b8606b-6ac0-480d-b8dc-d0f575174d8c`): 1625 of 1626 passed. The one failure is a test of how fast a stubborn tab
  process ends. It took 2.8 seconds, and its limit is 2.5. The machine was busy with other work, and this change doesn't
  touch the code it times.
- `cargo nextest run -p farhelm-supervisor -E 'test(service::sweep::) + test(claude_restart::) + test(failed_creates::)'`
  on the final code (`58ca69e5-1e19-42f5-be64-812a339da903`): 68 of 68, the timing test and all 12 new tests included.
  After the full run above only the line breaks of one comment changed.
- The same wide run on an earlier revision (`c4842b9e-9da4-4952-8c66-8bdab6b40ac8`): 1625 of 1626. That failure was the
  Restart test fixed here. Its cause was confirmed by making it fail again (`52b47917-ba3a-4f54-84b2-4e2887feb4d4`), and
  the fixed test then passed ten times out of ten.
- Lints on the five crates that changed, formatting, and the checks of specs, changelog, TODO.md and test delays: clean.

Reused from earlier revisions of this change:

- `cargo nextest run -p farhelm -E 'test(host_creates) + test(create_idempotency) + test(host_terminals)'`
  (`5e0021c7-9b9b-498f-98cc-4b1524b31ab8`): 50 of 50. Since then only message wording, comments, written rules and tests
  changed.
- `cargo nextest run -p farhelm-gui -E 'test(session_list::)'` (`06f38e68-85d3-46ba-b298-478447262637`): 713 of 713.
  Since then only comments changed in the app.
- Breaking the change on purpose, to see the new tests fail. The first three were run before the cleanup for the very
  early failure was simplified: accepting an unconfirmed cleanup (`edbd044c-3b04-47ee-adb9-d87d4c7eb413`), searching
  without the agent's process (`e3459080-04c0-4a6c-b284-9b6ed1728c0e`), forgetting that process
  (`40c505cc-f4fb-40f9-8bd7-47639e1f9e5a`), and not waiting for the agent to be identified
  (`46f0135e-1537-4580-9c23-03e1e43aac35`). Each made at least one new test fail. The tests that caught them are still
  there and pass on the final code. The last review round adjusted the wait once more and added a test case for it.

Skipped:

- A run on a Mac. This session has none. The case where a launch has no scope and the cleanup fails, which is what a Mac
  would show, is tested on Linux instead.
- The rest of the end-to-end tests, and the helm's tests. Outside the supervisor and the app's session list, only
  comments changed.
- A real hung systemd user manager, because other agents share this machine. A stand-in that never confirms was used,
  and one test with a real scope (it ran, and was not skipped).

### Review gate

- **Code review** (Opus, high effort): four rounds. The first found two problems and the later ones four, six and two.
  All are fixed, or gone because the code they were about was removed. The third round led to a simpler cleanup for the
  very early failure described above, after a separate review of whether the design had grown too large. The last two
  findings were small, and their fixes were tested but not reviewed again.
- **Spec review**: reviewed in full, then corrected locally. It asked for wording fixes in the written rules and in
  comments, and found nothing that needs you.
- **Wording review** (Gemini): the app's three questions were fine. It suggested plainer words for eight error messages,
  and all eight were reworded.
- **Noticed and left alone**: two pages of the user documentation describe the Error status too narrowly. They wait for
  the next docs refresh, because code changes don't edit those pages.

### Landing

#### What else landed

This was the only plan in its round. While it was being built and waiting to land, main gained fifteen other changes.
One of them clashed with this plan: main stopped recording which session started another (#6086), and the plan's new
tests still filled in that field. Version control saw no conflict, but the supervisor's tests no longer compiled. See
the landing fixes.

The others don't affect this plan. Two of them also work on how sessions start or on Antigravity (Farhelm) sessions: the
GitHub token for Git (#6080) and the Guarded `/clear` (#6072). Neither touches what happens after a start fails.

#### What the landing fixed

None of these fixes changes Farhelm itself.

- I removed the field that no longer exists from the new tests. All of them compile and pass on the code that landed.
  The test results in the report are from before main's changes came in; the ones under Checks below are from after.
- Two comments in the new tests promised more than the tests do. They now say what is true.
- An entry in the review feedback queue described a bug using an internal name from the code that this plan removes. The
  bug is still there, and the entry now describes it without that name. It is about sessions from before a reboot on a
  machine whose systemd user manager no longer works.

#### The landing's review

Four reviewers shared the written rules between them, checked the rebased plan and read its code and tests for bugs.
Three of them found the tests that didn't compile. They found no other bug that has to be fixed, and nothing in the
rules that needs you. They worked by reading and ran no tests. I made the fixes above after their review, and they
needed no second one because they change only tests, comments and that entry.

One reviewer checked specifically whether the process that a kept session remembers could lead Farhelm to end the wrong
process later. Farhelm checks that it is still the same process each time, and again right before each signal.

#### Leftovers

- **Deleting a kept session can fail for the same reason.** While a machine's systemd user manager still doesn't answer,
  Delete can't confirm the cleanup of a session with a systemd scope either. The session then stays, and you can delete
  it once the manager answers. I left it because Delete already treats every such session this way, and the plan asks
  for it.
- **Other starts on the same host can wait up to five seconds longer.** The report says that an Antigravity (Farhelm)
  session whose start fails very early now waits up to five seconds for its agent to be identified. Other new sessions
  on that host, and some Deletes and Restarts, can have to wait for that too. Cleaning up after such a failed start
  already made them wait before this plan, for up to 15 seconds or more. I left it because it is rare and has a limit.
- **A very small gap is left in that wait.** On a launch without a systemd scope, the agent could be identified in the
  instant after the five seconds run out. Farhelm could then take the cleanup as confirmed and drop the session,
  although an agent that hides its marker still runs. Before this plan, Farhelm didn't wait at all. I left it because it
  needs several unlikely things at once.
- **One new test depends on timing.** It holds the agent's identification back by half a second. If the start itself
  takes longer than that, the test passes without having checked the wait. On an extremely slow machine it could also
  fail although Farhelm is right. I left it because its comment now says both, and it passed here.
- **An older test failed once and then passed.** A test of Delete got no answer within its ten seconds. It asks the
  machine's real systemd user manager, for which Farhelm itself waits up to 15 seconds, so a slow answer there would
  explain it. I haven't proven that. The plan did change Delete, but only by a check for the process that a kept session
  remembers, and this test's session has none. The test then passed 13 times out of 13. I left the test alone because
  one failure is too little to go on.
- The executor's leftovers still stand:
  - On a launch without a systemd scope, when the process that runs the agent doesn't start properly or Farhelm can't
    connect to it, an agent that hides its marker and ignores the signal sent when that process ends could still survive
    without a session. The executor left it because it is older than this plan and outside it. It is in the review
    queue.
  - If the disk also refuses the write that records the failed start, sending the request again may start a second
    agent. The plan accepted this.
  - When a start fails because you deleted the session meanwhile, and Farhelm can't confirm the cleanup, the agent's
    private Codex profile file can stay behind for good. The plan accepted this, because an agent that still runs could
    be using the file. The review queue has the wider problem of such files.
  - For a kept Antigravity (Farhelm) session, Delete and Replace say that the agent "failed and has ended", although it
    may still run. The plan accepted this, and Delete looks for the agent anyway.
  - Two docs pages describe the Error status too narrowly. Code plans don't edit them, so they wait for the next docs
    refresh.

#### Checks

Checks run now, on Linux, on the rebased plan. The tests and `cargo clippy` ran on the test worker (Linux on arm64),
everything else on the development machine. Unless noted, they ran on commit 1ebe81d3, which has the compile fix. Only
the two comments and the review queue entry changed after that. The code that landed is the same, though its commit on
main has another id.

- All unit tests of the messages between the helm and a host, the helm, the supervisor, the `farhelm` command and the
  test stand-ins,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-helm -p farhelm-helm-client -p farhelm-supervisor -p farhelm-fixtures -p farhelm --lib --bins`;
  5340 of 5341 passed, and the 15 others are ignored by design (run 42de7563-5377-405d-b749-06f307c5debd). The plan's 12
  new tests are among those that passed, and the one with a real systemd scope did run. The failure is
  `delete_leaves_the_record_of_the_runtimes_host_to_the_runtime`, described under Leftovers.
- That test again, eight times alone and four times together with the other tests of Delete; it passed every time (the
  first of these runs is 438abd0e-2b4b-4771-b605-4973cca7149b, the last 7335b50f-5b0b-4005-81b2-92e4898bc981). Then all
  unit tests of the supervisor again, `cargo nextest run --locked -p farhelm-supervisor --lib`, on the final commit
  4f0f7c30; all 2283 passed, that one included (run b7a5b6db-5749-48a9-9271-77f083c31320).
- Three of the 5341 count as passed but checked nothing, because they didn't find a built `farhelm` program where they
  look for it: installing Farhelm on a host over SSH, installing it on the same machine, and uninstalling while a
  terminal is running. They did that before this plan too, and it changes neither installing nor uninstalling.
- The tests of the `farhelm spawn` and `farhelm agent` commands,
  `cargo nextest run --locked -p farhelm --test spawn_cli --test agent_cli`; 70 passed (run
  28112066-55be-400d-9951-4e506c48d652).
- The end-to-end tests of session listings, requests from agents, new sessions, retries, stopping and restarting,
  terminals, checkouts, launch settings and Podman cleanup, `cargo nextest run --locked -p farhelm --test e2e` limited
  to those; 196 passed (run 7ab78441-b8ea-452d-a149-d813082f99ce).
- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 5182 passed, and the 4 others
  are ignored by design (run 4dd2e780-d58f-49c4-9fd8-7855c4f31e35).
- The app's reference pictures, `python3 scripts/check-gui-goldens.py`; all matched (run
  7a6c447d-5c36-482f-971a-6567fb1a35de). None of them shows the three reworded questions. The unit tests check those.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- These passed on the final commit: `cargo fmt --all --check`, `python3 -B scripts/spec-for check`,
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`,
  `python3 scripts/check-agents-md.py`, `python3 -B scripts/test-gui-agent.py` and `dprint check` (Markdown formatting)
  on the documents that the plan changes.

Reused: the executor's deliberately broken versions of the code, which made the new tests fail, and its review of the
on-screen wording. The rebase left the plan's code and words unchanged.

Skipped:

- A Mac, where every launch is without a systemd scope. None was available. Tests on Linux cover that case, as the
  report says.
- A systemd user manager that really hangs, as in the report. A stand-in is used, because other agents share the
  machines.
- The end-to-end tests of areas that the plan doesn't change, such as tunnels and file transfers, and the desktop app's
  end-to-end smoke test.
- The installer's tests. Nothing in it changed.
- On-demand CI. Landing does not require it.
