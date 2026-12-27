### What this was about

Codex users had to work in the terminal even when they wanted Farhelm's conversation view. The experimental Codex
(Farhelm) choice puts replies, commands, decisions and child activity there. During a turn, Enter steers it and
Ctrl+Enter queues the next prompt. Terminal Codex stays available and remains the default Codex choice.

### Things you should know

- On December 27 the maintainer accepted an uncertainty about the host's existing ChatGPT sign-in. The guidance reviewed
  during planning covered existing local apps without clearly addressing a new one. The decision was to proceed without
  a second sign-in. Codex handles credentials on the destination host. Farhelm doesn't read or transfer them.
- Turning automatic folder trust off means Farhelm omits its override. On Codex 0.177.4 through 0.180.0 a writable chat
  could still save trust for a previously undecided project before the first message. Future sessions can then load
  project settings. Forcing distrust also suppressed instructions in already trusted folders. On December 27 the
  maintainer chose to accept Codex's behavior and explain it in Settings. Explicit saved choices stand.
- Restart and named starts need a conversation Farhelm captured on that host in the same folder. To check a goal for
  another agent, Farhelm first needs permission to run the displayed command, including any wrapper. If the goal is
  active or its state is unknown, you must separately allow resuming. Work and spending can begin before the first
  message. For agent requests, both questions share one nine-minute limit. Bulk Replace skips sessions that need this
  check. A standing command permission can skip only the first question.
- Guarded uses automatic review. Human review stays unavailable because the integration cannot prove all the permissions
  a grant would cover. You can see linked activity while the session runs. Browsing a child's full history stays outside
  this effort. A gap in the event stream can end the session if Codex doesn't confirm the settings within the 15-second
  recovery window. A slow shell can also exhaust the four-second probe budget during restart. Two probes and cleanup
  have to fit the existing host reply deadline.
- A custom agent called `codex-direct` remains available in the app. The CLI selector now means Codex (Farhelm). To fit
  both experimental badges in two rows at minimum width, the picker and Welcome put Claude after the Antigravity pair.
  Search keeps its order.

### Open questions and possible follow-ups

Keep the shared interface. Codex and Antigravity can share the conversation view, including corrections to streamed
replies, while retaining their own approval rules. Plan one performance investigation next, before extending it to
another agent. An isolated Codex 0.180.0 app server forwarded 120 four-byte updates per run from a simulated provider.
At nominal 20 ms, 5 ms and burst pacing, median/p95 arrival gaps were 22.53/86.47, 7.19/38.14 and 0/0.22 ms. In the
burst, 108 of 119 gaps measured zero. This includes scheduling and buffering. It doesn't predict live provider speed.

In a separate optimized app benchmark with 8,000 plain rows, typing and scrolling took 2.96/3.33 and 3.11/3.71 ms
median/p95 respectively. Pairing each input with four bytes of output and counting the resulting frames raised those to
19.20/27.74 and 17.11/26.97 ms. With 400 rows the paired costs were 5.51/9.15 and 7.93/12.18 ms. Check whether grouping
bursts reduces that cost without delaying decisions or hiding corrections. This plan measured the cost and didn't
establish which optimization to use.

Revisit launching the server in the project and omitting the thread's directory. That preserved both the directory and
saved trust in one isolated 0.180.0 test. The maintainer deferred it until someone verifies all supported versions and
launch paths.

The separate docs refresh should explain why Skip confirmations cannot bypass goal consent and how the two questions
share a deadline. It should also cover Bulk Replace skips, the folder trust exception and why typing a conversation ID
cannot recover a chat the host never saved. Code plans leave these guides to that workflow.

### The PRs

- [#6988](https://github.com/scode/farhelm/pull/6988/changes) reserves the CLI name and checks how Codex starts.
- [#6990](https://github.com/scode/farhelm/pull/6990/changes) opens a conversation and saves enough state to reattach.
- [#6995](https://github.com/scode/farhelm/pull/6995/changes) lets you steer a turn or queue another prompt.
- [#6996](https://github.com/scode/farhelm/pull/6996/changes) displays streamed replies, revisions and command output.
- [#6998](https://github.com/scode/farhelm/pull/6998/changes) handles decisions, questions and linked child activity.
- [#7000](https://github.com/scode/farhelm/pull/7000/changes) checks the conversation and goal before resuming.
- [#7002](https://github.com/scode/farhelm/pull/7002/changes) makes the experimental choice available and explains
  folder trust.

### Checks run, reused and skipped

- Rechecked supervisor, helm, app, protocol and CLI behavior with simulated Codex conversations. Covered launch and
  restart, approvals, saved conversations, interruptions and reconnects. Compared the desktop screenshots to check the
  picker and Settings. Checked formatting, changelog, instruction links, test delays and spec routing. Clippy covered
  all targets in six crates with one existing lint allowed (`cloned_ref_to_slice_refs`).
- Reused the separate zsh 5.9 login check on `0c3bec38` because the login path was unchanged and the ordinary test image
  lacks zsh. The 220 targeted UI cases and 1,240 launcher checks on the tree of `97917c3c` still cover focus, layout and
  timing. The last edits changed wording and related tests.
- Skipped live provider turns and upgrades because those require a separate opt-in. The simulated tests cannot establish
  current provider behavior or permission to use the host's sign-in.

The recorder ran these checks on Linux x86-64 with systemd and SSH. The nextest selections below omit unrelated cases.

| Check                       | Command (abridged)                                                                     | Run ID                                 |
| --------------------------- | -------------------------------------------------------------------------------------- | -------------------------------------- |
| Supervisor                  | `cargo nextest run -p farhelm-supervisor --lib -E 'test(direct_agent) …'`              | `a5eda754-233e-4abf-9b2f-9ef08cf96d9b` |
| App, helm, protocol and CLI | `cargo nextest run --lib -E 'test(codex) …'`                                           | `cee8c989-ea31-46c2-ba52-b8cfa0142eeb` |
| End to end                  | `cargo nextest run -p farhelm --test e2e -E 'test(/^direct_agents::/) …'`              | `c2da0396-e939-48d8-9bc4-a4d7d7fedafd` |
| Desktop screenshots         | `python3 scripts/check-gui-goldens.py --jobs 16 --update`                              | `2075da25-c6b1-4772-8102-497cb46f9710` |
| Login shell                 | `cargo nextest run -p farhelm --test e2e -E 'test(the_protocol_survives_a_login_zsh)'` | `13407778-21cf-4aeb-aaa0-71f1878cfee2` |
| UI                          | `cargo nextest run -p farhelm-gui --lib -E 'test(goal) …'`                             | `038e8e19-76a5-42a5-b7bb-4d5b2ac178de` |
| Launcher                    | `cargo nextest run -p farhelm-gui --lib -E 'test(/^launcher::/) …'`                    | `50fdf790-fc83-4332-8324-680a8df4c351` |

### Review gate

All seven PRs passed independent Opus high reviews. The whole stack received a spec review followed by two reviews of
the changes. We verified the final summary and comment corrections locally. The Gemini 4 Neon high wording review raised
30 points. We addressed all 30, keeping the underlying error details and tailoring trust warnings to the particular
launch. We checked those edits locally against the same rules. No product council decision was needed.

### Landing

The landing kept the newer Restart and reconnect behavior on main alongside the Codex goal check. If a recovered process
might have changed the goal, Restart checks again after stopping it. On a host without an installation identity, the
helm now takes the launch and connection from the same live session list. Host permissions explain that allowing
commands never waives goal approval.

A recording stays in the draft if you clear the text, remove an attachment or run a setting command during upload.
Continue checks the model again before opening the microphone. Codex can split a configuration or history reply across
reads. Recovery now gets the unfinished line from the host journal so the checkpoint doesn't contain a raw copy. If the
journal has lost the prefix, normal missing-output handling applies.

The maintainer accepted that Codex can persist folder trust before the first message even when the switch is off. The
executor left one question for follow-up because only one version was tested with the alternative. Check whether
omitting the explicit folder on thread creation preserves the intended working folder and saved trust across every
supported launch path. At landing we also noted a possible improvement. Consider making the Codex endpoint and goal
rules easier to find from the individual host setup and client files. The combined review covered both rules. We left
the question of which files should point to them for a separate review because those files pass the requests along and
do not decide the policy.

We kept protocol 127 with the other unreleased changes. The launcher wording plan shared the agent picker, so we updated
the focus tests and reviewed the combined screenshots. The sandbox advice was independent of how Codex runs. The
seven-part review found the issues above. We also corrected the descriptions of when a prompt appears, which questions
count as waiting and when Stop clears activity.

Independent readers checked the three plans together and reviewed each rebased plan in full. Two further reviews covered
the corrections. We checked the final disk wording and the test’s empty-editor assertion against the review findings.
The wording review covered the new help and refusals. We kept the separate approval warning on both permissions and the
distinction between a preparation limit and a host's actual disk.

The SSH test worker used Linux on arm64 and the screenshot workers used Linux on x86-64. Checks ran through
`python3 scripts/record-test-run.py`. The first `cargo nextest run --locked` selection covered Codex, restart, launch,
permissions, templates, environments and related integration tests. Of 7,442 tests, eight failed
(`b32b3840-5980-473a-8d21-7241248f1bd6`). The login-shell check returned early because zsh was absent. A second worker
reproduced the seven template failures (`33d5ec83-1634-4318-b191-82665c367c10`). We focused the intended agent directly,
scrolled Save into view and limited the hook timing test to agents that use terminal hooks.

The narrower run cleared four failures and reproduced the four Save cases (`fae6bef0-bd95-49d6-bd91-f1be2c3fa38f`). A
further build stopped on a borrow error before tests (`f8126927-85d3-4ac1-b14f-fd3aa9deebf4`). After moving the
recording guard past the last use of the connection, all six focused checks passed
(`6ecb4b87-bc1f-4232-944b-2fb7121262d5`).

We reviewed the light and dark captures from `python3 scripts/check-gui-goldens.py --update` for Codex
(`ae6fcd32-aed9-4a86-8b45-714d6189d061`) and the combined launcher (`0ef1abe2-8fb0-42be-b5e5-74f1f06bd65f`). They cover
the overlapping settings and launcher scenes. Later changes to recording eligibility and command help don't change these
scenes.

Formatting, instruction, changelog, TODO and test-delay checks passed. `python3 -B scripts/spec-for check` reported no
errors and 376 warnings. We skipped unrelated workspace suites, release checks and live vendor sessions. The changed
paths had focused coverage and real agent runs require a separate request. CI runs only on demand.

A separate `cargo nextest run --locked --lib` selection covering the helm, supervisor and protocol passed 1,461 of 1,462
cases (`6aa96498-9c82-48d8-9e68-b714cc470df9`). We preserved “above the” in the disk message so the test still
recognizes the refusal. After the client disconnected we found the completed x86-64 GUI and supervisor run in the saved
output. All 5,688 selected tests passed at `39a0db71` (`cargo nextest run --locked --lib`,
`dd1b1b1c-a06c-48b5-b4d5-1851a246e921`). The final arm64 run below covers the later edits.

The final arm64 run passed all 6,005 selected GUI, supervisor and helm tests, including the disk limit and empty draft
regressions (`cargo nextest run --locked --lib`, four slots, `6454c3eb-17a2-4061-ba0e-dbb52163eae6`). We retrieved the
result by invocation after the local client disconnected. The two screenshot runs used the same picker and settings
layout as the merged code. We reused those captures from `d28a483f` and `6debccf0` and verified the combined reference
list after folding them into their respective PRs.
