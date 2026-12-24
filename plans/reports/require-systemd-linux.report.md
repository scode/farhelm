### What this was about

On Linux, Farhelm runs each session and terminal tab in its own systemd scope, a group of processes that systemd tracks,
which lets Farhelm end every process the session started. When the account's systemd user manager was missing, broken or
just slow, Farhelm quietly started sessions and tabs without one and cleaned up with a process scan instead. That scan
misses processes that hide from it. The choice was made per launch, so one session could mix the two, and then Delete
could report success while a process from a tab (an `ssh-agent` started by the shell's startup files, say) kept running
with nothing left that could find it.

You decided on 2026-10-02 that a Linux host without a working user manager is a broken host, with no fallback, and on
2026-12-23 how Delete, Restart and the product rules should behave. This plan builds that.

### Things you should know

- **On Linux, a new session, a Restart and a new terminal tab are now refused when the systemd user manager does not
  work.** Nothing is started, nothing is stopped, and the message names the manager and the command to check it with. It
  distinguishes a manager that is broken from one that did not answer in time. The exception is a new session on a host
  whose manager worked earlier; see "What can still go wrong".
- **Restart checks before it stops the agent**, so a refused Restart leaves the agent, its terminal and its tabs
  running. Until now it stopped the agent first.
- **A "no" does not block the next new session, Restart or tab.** Each asks again at once and works as soon as the host
  is fixed, without restarting Farhelm. Each refused try can take up to 15 seconds on a host whose manager is silent.
  Stop, Delete and closing a tab are different: after a check that ran out of time they are refused for a minute without
  asking again, unless another action's check gets an answer first (Stop and closing a tab only where a scope is on
  record). Each further timed-out try to start something restarts that minute.
- **Delete asks again after an earlier "no".** If the manager doesn't answer in time, Delete is refused, the session is
  kept, and it can be tried again a minute later. That holds for every session on the host, also those that never had a
  scope. If the check finds definitely no manager, Delete goes ahead with the process scan only when no scope is on
  record, as you decided. A session with a scope on record is kept until the manager works. A manager that worked
  earlier and has died since also refuses Delete, for every session.
- **Sessions already running without a scope keep running** and can be used, stopped and deleted (Delete within the
  limits above). Their next Restart gives them a scope.
- **This is a breaking change for Linux hosts that ran without a user manager.** After the update they start no new
  session, Restart or tab until the manager works. As you decided, nothing warns about such a host in advance: the user
  learns it from the first refusal or from host setup. The changelog entry is marked as breaking.
- **What can still go wrong.** If the manager dies in the moments between Restart's check and the new launch, the
  session is left stopped and shows the failure. A new tab can close by itself in the same way, if the manager dies
  between the tab's check and its start. A new session is checked less strictly: once Farhelm has found the manager
  working, it does not ask again for new sessions. If the manager dies later, each new session is created and shows the
  launch error until the manager works again. The plan accepted all three.
- **A retried request to create a session can stay open.** If Farhelm was stopped in the middle of creating a session
  and the manager doesn't work when the request is sent again, Farhelm looks for other traces of the first try and
  returns that session if it finds one. If it finds none, it can't be sure that no agent is running. It then starts
  nothing, says that it can't tell, and settles the request on the next try once the manager works.
- **Host setup no longer suggests running the supervisor by hand** on a Linux host without a user manager, since that no
  longer helps. It says what to fix.
- **A damaged session ID** (only a hand-edited database has one) is now refused for a Restart or tab. It used to run
  without a scope.
- **Debug builds have a switch that turns scopes off**, `FARHELM_TEST_NO_SCOPES=1`, for test runs that cannot reach a
  user manager, such as the headless app runs. Release, prerelease and devbuild binaries do not contain it.
- **Most end-to-end tests now run without scopes**, so that a slow user manager on a shared machine can't fail tests
  that are not about scopes. Named tests still cover create, Restart, tab and Delete on the real manager.
- **Sessions that run on a Mac are unchanged by design** (the Mac app shows the refusals above for its Linux hosts), but
  no Mac was used: see the checks.

You approved the wording of the main product rules in the plan, and it was used as written: Linux sessions need a user
manager (R-CEY1Z), running the supervisor by hand (R-FNKWQ), what setup refuses (R-5TGQN), how long Stop, Delete and tab
close wait after a timed-out check (R-EJ80N), and when Delete may go ahead without looking for scopes (R-TMNM3). Beyond
the plan's list, the details of two rules and a few bookkeeping entries changed, none of which needed your decision:

- The rule on the debug-only switch now says that tests that are not about scopes use it too (R-S4XJZ).
- The rule on a macOS cleanup limit now speaks of launches without a scope instead of hosts without one (R-W3ZFV). Its
  meaning is the same.
- The spec file on process cleanup is now slightly over its size limit, and the exception is recorded.

### Open questions and possible follow-ups

- **What the process scan still has to do on Linux.** The scan has two parts. Following the processes down from a
  session's terminals is now needed only for sessions and tabs from earlier releases. Searching for processes that carry
  the session's marker is also a backstop, for example for a process that moved itself out of the scope. The finished
  `TODO.md` entry is replaced by one that asks when the first part can go and whether the second stays, to be settled
  together with what cleanup promises on a Mac. It needs a product decision, so the plan left it open.
- **Two weak cleanup tests.** Running the end-to-end tests without scopes settled most of a queued review finding, that
  several cleanup tests never reached the process scan. Two tests still can't fail for the reason they give: one about
  an agent that carries another tab's marker, one about stopping a wrapper script. No product defect is shown, and
  fixing them is outside this plan, so a narrower item stays in the review feedback queue.
- **User docs.** The agent wrappers page still describes Linux hosts without a user manager, and the page on stopping,
  restarting and resuming doesn't mention that a Restart can be refused. Code changes may not edit those pages, so a
  note for the next docs refresh lists both.

### The PRs

- #6096: a debug-build switch that lets test runs do without systemd scopes.
- #6097: Delete asks systemd again before it skips a tab's scope.
- #6098: Restart is refused before the stop when the user manager doesn't work.
- #6104: new sessions and tabs are refused too, the fallback is gone, and host setup says what to fix.

### Checks

Run on this Linux machine, which has a working systemd user manager. A broken or silent manager was simulated in tests,
because stopping the real one would have hit other work on the machine. "Final code" below means the code of #6104 as
pushed, except for later edits to comments, rule files, the fake agents of two tests and the wording of four messages.
Whatever those edits touched was tested again, as noted.

- **Supervisor tests, final code**: all 2305 passed, 12 skipped (run `aa89981a-4985-46cc-9108-2daba9f85fb1`).
- **End-to-end tests, final code, without the Podman one**: 972 of 973 passed (run
  `ce70de4d-69ed-43b8-81c2-94a8234e6a0b`). The failure is a race in an older test about Codex endpoints, not in Farhelm:
  the test read the agent's environment at a moment when Linux briefly reports it as empty. I fixed that test and a
  second one with the same race. Afterwards the changed test files passed (31 tests, run
  `28f5fc71-1d61-4f5f-b87c-e1cdedbca5a6`) and the two tests passed ten more times.
- **Podman container, first launch**: passed (run `bdf079f4-faa9-4a0a-a443-306745e13a8c`), on a scratch copy of the four
  PRs whose program code was the same apart from a tidied return value.
- **Host setup tests in the helm, final code**: 671 passed (run `acc67cd0-e3d2-420e-9da7-3b728d51d669`).
- **The desktop app, final code, on a private display**: the GUI smoke test passed all its 49 steps but one, which it
  skips because it needs a clipboard (run `e3fe1339-b25e-421a-92a4-e47ebf4c8b4d`). In a separate run the app started two
  sessions with the switch on. The quit and relaunch check (run `575cb20f-da85-4267-90f0-b795753ce523`) was done on
  #6096's code only: no later PR changes how the app starts or quits.
- **The desktop app on the real user manager, final code**: I started a session, opened a terminal tab, stopped the
  session and deleted it. The session and the tab each got a scope, Stop ended both, and Delete left none behind. The
  agent used there is a stand-in that can't be restarted, so Restart on the real manager is covered by the end-to-end
  tests only.
- **The switch is not in shipped builds**: a build with the release profile doesn't contain its name. Checked on #6096's
  code; no later PR touches where it is read.
- **Lint, formatting, spec and changelog checks** pass on the final code.
- **Two earlier failures did not come back.** Two supervisor tests each failed once on earlier versions of this work
  while the machine was busy: a scope cleanup retried at startup (it passed in twelve repeats) and a Delete of a
  reopened direct agent, where the test's own trace file couldn't be written. Both passed in the final full run. I did
  not record them as flaky, because each failed only once and on a busy machine.
- **Not run: anything on a Mac, and any Tensorlake sandbox.** The Mac behavior is meant to be unchanged and is covered
  only by the shared tests on Linux. A first launch in a new Tensorlake sandbox costs money, so the plan left it to you.
  Sandbox images already need a user manager, so I expect no difference there.

### Reviews

- **Code review**: each PR was reviewed by a fresh Opus reviewer at high effort, and all findings were fixed: 6 on
  #6096, 4 on #6097, 5 on #6098 and 6 on #6104. None was rated high and four were rated medium, three of them about
  tests. The fourth was in the Delete change (#6097): a silent manager could block deleting a session with a damaged ID,
  which can never have had a scope.
- **Spec-compliance review, per PR and then on the whole stack**: reviewed, then corrected locally. The last pass
  covered all four PRs in three parts. Two parts were clean. The third found two test comments that still described the
  old behavior, which I corrected. No finding needed your decision.
- **User-facing text review** (Gemini): four wording fixes suggested and all applied. The messages now say "on the host"
  instead of "there", the one for a damaged session ID no longer mentions scopes, and the host setup refusal reads more
  naturally. Their tests passed again (217, runs `4be9be11-74e4-4fda-8453-ccaa3a3bc57d` and
  `4099ef1e-345f-449c-bbda-60545ff02279`).

### Landing

#### What else landed

This was the only plan in its round. While it was being built and waiting to land, main gained the finished work of two
other plans, some newly written plans, and some changes to the agents' own tooling. One plan adds buttons that take you
from a message to the setting it is about (#6089, #6093, #6094, #6095). The other changes which host a recipe is started
on, and what Farhelm says when it can't be (#6091, #6092). It also touches the code that sets up hosts, near the message
this plan rewords. The two don't get in each other's way: the reworded message appears exactly as this plan wrote it,
and the tests of host setup pass with both in.

The test results in the report are from before those changes came in. The ones under Checks below are from after.

#### The landing's review

Three reviewers shared the written rules between them, checked the rebased plan and read its code and tests for bugs.
They found no bug, and nothing in the rules that needs you. The rules that you approved on 2026-12-23 landed with the
wording you approved. The reviewers worked by reading and ran no tests.

They looked specifically for a way that Delete could report success while a process in a recorded scope is still
running, that a retried request could start a second agent, or that a Restart could stop the agent and then be refused.
The only one they found is the one you accepted: the manager dies in the moments after Restart's check.

The landing fixed four small texts and no code. I checked them myself and didn't have them reviewed again:

- One line in the list of checks for agents was too long for the formatter, so the report's statement that the
  formatting checks pass was not quite right.
- Three entries in the review feedback queue described the old behavior. The one about sessions from before a reboot now
  covers only deleting and stopping them, because this plan refuses their Restart on purpose. The one about a failed
  start of a direct agent now names only Macs, not Linux machines without scopes. The one about cleanup tests that would
  pass even if only the agent were ended no longer says that one of them runs with scopes on. It is a separate entry
  from the executor's one on two weak cleanup tests, below.

#### Things to know

- **On a host whose manager stays silent, a session can't be deleted at all until the manager answers**, not even one
  that never had a scope. The report says that Delete can be tried again a minute later, but each try is refused again
  while the silence lasts. This follows from your decision of 2026-12-23. Before, a session without a scope could still
  be deleted there.
- **Other requests can wait on a silent manager too.** While a new session waits up to 15 seconds for the manager, some
  other requests on the same host, such as deleting or restarting another session, can queue behind it. Several new
  sessions at once wait one after the other. Terminals, statuses and the session list don't wait. The plan accepted that
  new sessions wait for each other. It didn't mention the other requests. A reviewer pointed them out, and I landed the
  plan as it is because each check ends after at most 15 seconds.

#### Leftovers

- **A session from before a reboot that has a scope on record can't be deleted while the manager is broken**, although
  the reboot has certainly ended its processes. This is an older problem in the review feedback queue. I left it because
  the plan doesn't set out to fix it, and nobody has shown a real setup that gets there.
- **Only reading the code, and the executor's one search of a release-profile build of the first PR (#6096), show that
  shipped programs don't contain the switch that turns scopes off.** No automatic test checks it. A reviewer suggested
  adding one to the release script's checks. I left that out because it changes how releases are checked, which this
  plan doesn't cover.

The executor's leftovers still stand:

- What the process scan still has to do on Linux is an open entry in `TODO.md`. It needs a product decision.
- Two weak cleanup tests stay in the review feedback queue, because fixing them is outside the plan.
- Two pages of the user docs are out of date until the next docs refresh, because code changes may not edit them. A note
  lists both.
- Nothing was tried on a Mac, because none was available, or in a Tensorlake sandbox, because a launch there costs money
  and the plan left that to you. The landing tried neither.

#### Checks

Checks run now, on Linux, on the rebased plan (commit b9a3895e). The landing's fixes came after them and changed only
documents. The tests ran on two machines: the test worker (Linux on arm64) and an x86_64 cloud machine with a working
systemd user manager.

On the test worker:

- All unit tests of the messages between the helm and a host, the helm, the supervisor, the `farhelm` command and the
  test stand-ins,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-helm -p farhelm-helm-client -p farhelm-supervisor -p farhelm-fixtures -p farhelm --lib --bins`;
  5367 passed, and the 15 others are ignored by design (run 8f2c7c40-91b4-4825-8b10-95ac0b6a7e8c). Three of the 5367
  found no built `farhelm` program there and checked nothing. They ran on the cloud machine instead.
- The tests of the `farhelm spawn` and `farhelm agent` commands,
  `cargo nextest run --locked -p farhelm --test spawn_cli --test agent_cli`; 70 passed (run
  474cf3c7-5f91-422c-a419-1ee5b06c338b).
- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 5205 passed, and the 4 others
  are ignored by design (run 49093385-86c2-4269-9cfe-ed61ecc3ab3f). The tests of the app's package,
  `cargo nextest run --locked -p farhelm-desktop`; 189 passed (run a5dc5022-6f9b-4f20-951a-9e387050ca39).
- The desktop app's end-to-end tests, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. The smoke test passed,
  with one step skipped because the worker has no clipboard (run b2ff8387-65c1-49ef-b74c-6343c6293bea). Every step of
  the lifecycle test passed (run 047527ca-28da-472f-863b-edb59b17d250).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.

On the cloud machine:

- The whole end-to-end suite, `cargo nextest run --locked -p farhelm --test e2e`; 654 passed, and the 113 others are
  ignored by design (run 3acd00f4-c7f8-44fc-bd02-9d3585cbb5f8). That includes the test with real containers. One test
  skipped its zsh part, because zsh isn't installed there. The report's total of 973 is higher because that run also
  included the other tests of the `farhelm` package, which are listed separately here.
- The ignored test of real Podman containers inside scopes,
  `cargo nextest run --locked -p farhelm --test e2e --run-ignored only -E 'test(/^scoped_podman_real::/)'`; it passed
  (run 10f84d57-68f7-44e1-971e-db651d7cd9f3).
- The other 14 test programs of the `farhelm` package; 91 passed (run 8eb898c0-a6a5-4931-bacc-5b5c7b4839a2).
- The three tests that checked nothing on the worker: uninstalling while a terminal is running (run
  c46e0b97-3924-417d-bf37-9a459f4d11bf), and installing and updating Farhelm on a host over SSH and on the same machine
  (run 06d83bd2-2c4d-4308-b425-9a0b35c5f7af). All passed.

On the development machine, these passed: `cargo fmt --all --check`, `python3 -B scripts/spec-for check`,
`python -B scripts/check-test-sleeps.py` with the isolated interpreter, `python3 releasing/check-changelog.py format`,
`python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`, `python3 scripts/check-agents-md.py`
and `python3 -B scripts/test-gui-agent.py`. Three of them ran again after the landing's fixes: the checks of the rules,
of `TODO.md` and of the agents' instructions. `dprint check` (Markdown formatting) passes on the documents the plan
changes, except for `.agents/validation.md`, where it still reports lines that main already had.

Skipped:

- The desktop app's reference pictures. The plan doesn't change how the app draws anything.
- Anything on a Mac, because none was available, or in a Tensorlake sandbox, because a launch there costs money and the
  plan left that to you.
- A real CentOS host. The plan doesn't change the installer.
- On-demand CI. Landing does not require it.
