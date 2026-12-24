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
