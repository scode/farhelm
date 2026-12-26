### What this was about

Agents run `farhelm` commands to list, start and manage sessions, and act on what those commands print. Eleven findings
from the review queue said that a command could crash, say something untrue or misleading, or leave out what to change,
that an over-long link could disconnect a host, and that a long thought could be lost after a restart. On 2026-12-24 you
decided to fix nine of them as part of broader answers: untrue messages get the smallest correction that makes them
true, a failure is always said where the user looks, every question and approval shows the whole action (for the
listings, that means spelling out invisible characters), and a request that is too large is refused instead of dropping
a connection. The other two, the agent manual's list of actions that wait for you and the size limit on long thoughts,
were recorded without asking, because existing rules already required the fixes. All eleven are fixed as recorded.

### Things you should know

**What went wrong before, and what happens now**

- **A command that waited for your approval could crash.** This happened when its error output went to a pipe that
  nobody read any more. You could still approve the request, while the agent had been told that it failed and might ask
  again. The command now carries on and prints its result. The notices after a delete and with a listing that was cut
  short had the same fault and are fixed too. The warning before a session restarts itself still stops the command in
  that case. That is on purpose: nothing has been sent yet, so nothing is lost.
- **`farhelm licenses` ended with a crash message** when you quit the pager early. It now ends quietly. Any other write
  failure, such as a full disk, is still an error.
- **When the connection to a remote host broke while Farhelm was sending to it, the logged line left out the operating
  system's reason.** It is there now.
- **A message file over 64 KiB with accented or non-Latin text could be refused as "not UTF-8".** It is now refused as
  too long. Only a file within the limit that really isn't UTF-8 gets that message.
- **The `--json` listings printed invisible and direction-changing characters as they were,** so a session title could
  mislead whoever read the output. They are now written as JSON escapes. A program reads exactly the same values as
  before.
- **The help of `farhelm agent clone` said that an omitted title or folder comes from the agent's own session.** It
  comes from the session being copied, and the help says so. It also says that a copy of a sandbox or container session
  starts in its new home or its own checkout instead.
- **The manual that agents read didn't say that opening a link can wait for your approval.** It does now.
- **`farhelm helm checkout-config` showed machines only by number,** although the app shows names, so you could change
  the wrong one. The name now stands beside the number in the settings output, in the confirmations and in the list you
  get for a wrong number. `--host` still takes only the number. The guide to GitHub checkouts now says that a wrong
  number gives you this list.
- **When an agent asked for a new sandbox or container with a wrong recipe name, or in a folder other than home, the
  refusal said "a flag" instead of naming the option.** It now names `--recipe` or `--cwd`. The wording about the folder
  also appears in the app when a template sets both a recipe and another folder.
- **A program that asked to open a link of almost 8 MiB could cut its host off for a moment,** and every session there
  had to reconnect. A link over the existing limit of 4,096 bytes is now refused on the host itself. This was rare: on
  Linux, `farhelm agent open-url` can't pass on a link that long, so it took a program that talks to Farhelm directly.
  The disconnect was found by reading the code, not seen.
- **After a restart, part of a long thought in the Farhelm interface could be replaced by a line saying that it couldn't
  be read.** It took about 20 KB of almost only unprintable characters. The thought is kept now. A notice or a prompt
  could fail the same way only within a few bytes of that length, and that is fixed too.

**Small choices made while building**

- **One more oversized request is refused on the host.** The review of the link change found that the number key in an
  agent's request to create or edit a template was the only other text without a limit there, so it could still cause
  the same disconnect. A key longer than one character is now refused with the words the helm already used. You didn't
  decide this one separately. I added it because it is the same fault and takes about six lines, plus a test.
- **Four written rules now say what is described above, and I made a few small additions without asking.** The planned
  changes: notices around a request that was sent never make the command fail when nobody can read them (R-MCNT4), the
  `--json` listings escape invisible characters (R-RMDS0, in the wording you approved on 2026-12-25), `checkout-config`
  shows a machine's name beside its number (R-BBSA6), and a host refuses a link over 4,096 bytes itself (R-QYJS7). The
  additions: one more sentence says that every text in an agent's request is held to a size limit on its host, which the
  code does and the link fix relies on (also R-QYJS7). The others only help reviewers find the right rules: five rule
  files now list a rule or a component that they already depended on, the index tells reviewers which rules to read when
  the shared list of invisible characters changes, and your approval of the listings rule is recorded in its history.
  None of the additions changes a promise to users.
- **One fix is slightly over its size limit.** Triage gives a fix that it records without asking you a limit of about
  100 changed lines, above which the work stops and comes back to you. The manual's fix is a few lines. The fix for long
  thoughts is 104: 76 added and 28 removed, tests included. I read that as "about 100" and did not stop.

### Open questions and possible follow-ups

- **The list you get for a wrong number in `checkout-config` includes sandboxes and containers that belong to single
  sessions, and doesn't mark them.** They appear under their technical names, where the app shows friendlier ones. The
  old list had them too, as bare numbers. The finding's own text suggested leaving them out or marking them. The plan's
  wording of the rule says that every registered host is listed (R-BBSA6). It was written from your decision to show
  names, and neither mentions these entries, so I left this open. Somebody looking for a machine's number has to read
  past entries they never added and may not recognize. The options are to leave it, to mark them (a few lines), or to
  leave them out, which changes that rule. I recommend marking them.
- **Long listings and `farhelm-desktop --licenses` still end with a crash message when their output is closed early.**
  This plan was limited to `farhelm licenses`. The rest is already in the review queue
  (`closed-output-crashes-listings-and-desktop-licenses.md`), and nothing is lost when it happens. I recommend fixing it
  the same way when that item is triaged.
- **The helper process that carries a remote host's connection could still crash while printing its last error line.** I
  read this in the code and haven't seen it happen. It needs that process's error output to be closed already, and by
  then the connection is gone and nobody reads how the process ended. It was there before this plan and is not in the
  queue. I left it because it has no effect a user could see, and I recommend leaving it.
- **The manual that agents read calls the approval dialog a "card",** which your wording rule of 2026-12-16 replaces
  with "approval dialog" in text for users. The wording review noticed it in the line this plan changed. I left it,
  because the manual says "card" everywhere and one changed line would be the odd one out. Changing all of it is outside
  this plan and its size limit for that fix. Users don't normally see this text, so I recommend changing it only when
  the manual is next revised.

### The PRs

- [#6698](https://github.com/scode/farhelm/pull/6698/changes): commands carry on when nobody reads their error output,
  `farhelm licenses` ends quietly, and a broken host connection's logged line gives the reason.
- [#6699](https://github.com/scode/farhelm/pull/6699/changes): message files over the limit are refused as too long,
  listings escape invisible characters, and the clone help and the agent manual say what really happens.
- [#6700](https://github.com/scode/farhelm/pull/6700/changes): machine names beside the numbers in
  `farhelm helm checkout-config`.
- [#6701](https://github.com/scode/farhelm/pull/6701/changes): a refused launch in a new sandbox or container names the
  option to change.
- [#6702](https://github.com/scode/farhelm/pull/6702/changes): links over 4,096 bytes are refused on the session's host.
- [#6703](https://github.com/scode/farhelm/pull/6703/changes): long thoughts made of unprintable characters are kept.

### Checks

The slow checks ran on a rented Linux machine, the rest on the development machine. All of them passed.

**Run on the final code**

- Lint of the `farhelm` command, the protocol, the helm, the host's supervisor and the terminal grid:
  `cargo clippy -p farhelm -p farhelm-proto -p farhelm-helm -p farhelm-supervisor -p farhelm-grid-model --all-targets --locked -- -D warnings`.
- 1,011 tests with `cargo nextest run` on the same packages: all of the protocol's, the command's unit tests, its
  `agent_cli` and `checkout_config_cli` suites, and the helm's tests of checkout settings, agent launches, agent
  requests, recipes and templates (run `1e5b20c5-0ae7-4a2d-b5ae-fcfd78dcd605`).
- Source checks: `dprint check`, `cargo fmt --check`, `scripts/spec-for check`, `scripts/check-agents-md.py`,
  `scripts/check-test-sleeps.py` and `releasing/check-changelog.py format`.

**Reused from earlier versions of the same work**

- 6,172 tests with `cargo nextest run` on the same packages, before the review fixes: every unit test of the five, the
  suites `agent_cli`, `spawn_cli`, `stdio_exit` and `checkout_config_cli`, and the end-to-end tests about agents (run
  `20ffe3e6-a151-4980-90b4-702202758ed8`).
- 1,512 tests after the review fixes and before the wording fixes: the parts those fixes could affect, and the
  end-to-end tests about agents again (run `13fc6f8f-b566-4dd0-8d5a-3c8b71db976c`).
- The desktop app's lint (`cargo clippy -p farhelm-gui --all-targets --locked -- -D warnings`), before the wording
  fixes, because the app shares code with this change.

These still count because each later run covers the code that changed after the one before it, and the wording fixes
changed only three sentences. In the two earlier test runs, one test skipped its zsh check because that machine has no
zsh. This plan doesn't touch what it checks.

**Skipped**

- The desktop app's tests and screenshots: no screen changed, only one sentence that the app can show.
- macOS runs, and trying the fixes with real agents: no fix here depends on the platform or on an agent's own behavior.

### The review gate

- **Code review:** a fresh reviewer read each PR. Five of the six had findings, all minor except one of medium weight in
  the link change: its description overstated how large a link could be before the connection dropped. Everything is
  fixed, except two points. Marking session sandboxes in the machine list is left for you to decide (see the open
  questions). I declined to reword the queue item about listings that crash on closed output, because it still reads
  correctly once this lands.
- **Rules review:** the four PRs that change written rules were each reviewed in full, corrected, and checked again
  without findings. The whole stack then got one more full review. It found no broken rule and nothing for you to
  decide, only that two rule files didn't list a rule about where a cloned session starts. That is fixed, and the
  changes made since were checked once more without findings. After that check I only updated two queue items about
  refused templates, which quoted the old folder message.
- **Wording review:** seven suggestions, of which I took three. One gives the folder refusal the app's usual words, one
  removes brackets inside brackets from the refusal of a wrong machine number, and one stops calling a message read from
  standard input a file. I left the other four, because they would make a line differ from the texts around it.

### Landing

#### What else landed

Six plans landed together in this round.

- Before this one: `recipes-and-containers-settings` (#6683 to #6690); `screen-readers-hear-changes` (#6660 to #6670);
  `screen-readers-reach-controls` (#6651 to #6659); `launcher-finds-agents-and-models` (#6649, #6650, #6682, #6704,
  #6705, #6707, #6710 and #6711); `replies-match-session-changes` (#6712 to #6720).

One of the other plans meets this one: `replies-match-session-changes` changes one of the same files of rules, about
tunnels. This plan's change there is about opening links.

Main had gained all fifteen plans of the round before this one (#6540 to #6695, with gaps), and `tests-helm-store` of
the round before that one. `tests-direct-agent` had changed the code that saves an agent's thoughts, near this plan's
fix (#6703). The two fit. No line of this plan's code had to change. One entry that the plan had added to a list of
rules was already on main, so it is no longer part of the plan. While I checked the round, you merged two more fixes in
the app. #6734 ignores the later clicks of a double-click on permission requests, forms and approval cards. #6739 puts
the warning at the top of the question about importing settings. Neither touches what this plan changes. The rest that
main gained is one small correction to a message, and bookkeeping.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all six plans against each other and against what main gained, partly in samples. They worked by
reading, before #6734 and #6739 came in. I read those two against the round myself. They found no broken rule, no bug,
and nothing that needs a decision from you.

I changed nothing in this plan. No words on screen changed at landing, so the wording review was not repeated.

#### What changed in the report

- The PRs are no longer drafts. The test results in the report are from before the landing's rebase onto a newer main,
  also those it calls "final". The results below are from after it.

#### Leftovers

The executor's four open points still stand, with the reasons and recommendations given in the report:

- The list for a wrong machine number includes the sandboxes and containers of single sessions, unmarked. The executor
  recommends marking them, and this one needs your answer.
- Long listings and `farhelm-desktop --licenses` still end with a crash message when their output is closed early. That
  is in the review queue.
- The helper process for a remote host could crash while printing its last line.
- The manual for agents says "card".

The landing's reviewers added two notes about the code. I left both, because nothing is wrong today and they matter only
to a developer who changes these limits later. The message about a link that is too long spells out the limit of 4,096
bytes beside the constant for it. A test catches it if only one of them is changed. And the check of an agent's request
to create or edit a template would not remind a developer to limit a new text. All of today's texts are limited.

#### Checks

Checks run now, on the six plans of this round together. What lands is the content of commit 581f6aec, which includes
#6734 and #6739. Merging gives the commits new ids. A few runs are from earlier states of the round, and each says so.
Between those states and 581f6aec, the landing changed only tests, comments, the text of rules, a release entry and
review records. The only other difference is #6734, #6739 and a TODO entry from main. Both of these PRs change only the
app. #6741 reached main while this round was landing and is not in 581f6aec. It changes only an explanation in
`vendor/README.md`, next to one that `screen-readers-hear-changes` adds, so I rebased the plans that were still to land
and kept both texts. What lands otherwise equals 581f6aec. After that rebase I repeated only the checks that read the
documentation, and they passed.

On the test worker (Linux on arm64):

- On 581f6aec: all unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6277 passed, and
  the 19 others are ignored by design (run 16b1f8bc-52a9-4768-8463-b4b42adf1d0a).
  `cargo clippy --locked --workspace --all-targets -- -D warnings` passed.
- On an earlier state, 9c6722f2: the two suites that drive the real app,
  `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49 steps in the first, 48 passed, and the one that pastes
  is always skipped on Linux (run ca8e533b-a334-4799-9f7b-49e21540c289). Every step of the second passed (run
  77df37e3-720b-4946-a460-3254976e628e).
- On an earlier state, 0274a3b7: Farhelm's own tests of the interface toolkit,
  `cargo test --locked --manifest-path vendor/gpui/Cargo.toml --features test-support` with the test files that
  `.agents/validation.md` lists; all passed (run c72167ce-c649-4714-b044-3162b98dc9cd). The toolkit has not changed
  since.

Two earlier runs of the app's tests, while I fitted the plans to main, failed: 5 of 6274 tests (run
b68987b9-7795-43fe-986b-eb5399ac1d86), then one (run 582861ab-1900-439c-a1a2-a13c6b5af790). These tests, some from main
and some from the plans, still expected what one side alone did. I adapted them, and they pass in the run above.

On a rented cloud machine (Linux on x86_64):

- On an earlier state, fa014cc6: all tests except the app's,
  `cargo nextest run --locked --workspace --exclude farhelm-gui`; 7654 passed, one failed, and the 180 others are
  ignored by design (run 2630b34c-4530-4b36-b402-10fe82e6406b). The end-to-end tests are among them, also the one that
  builds a real container image. One of those that passed checked nothing, because it needs zsh and the machine had
  none.
- **The one failure is a known fault in a test, not in this round's work.** The test is
  `a_scoped_stop_leaves_jobs_in_a_session_started_stock_tmux_server`. It looks too early whether tmux has moved its
  program to a place of its own, and fails before it reaches what it is about. FLAKES.md and TODO.md already describe it
  with that cause, and no plan of this round changes the test. On the final tree I ran it alone on the same machine, and
  it passed (run b73f8a20-da23-4c37-a02b-e8039bc9175a).

On a Mac hosted by GitHub, started for this landing because `screen-readers-reach-controls` changes how the interface
toolkit reports to a screen reader on each system:

- On 581f6aec: the tests of the app, of the desktop program around it, of the terminal's text model and of the key
  mapping, `cargo nextest run --locked -p farhelm-desktop -p farhelm-gui -p farhelm-grid-model -p farhelm-input-mapping`
  (run 75456827-84eb-4da1-8d91-26f5a3ce2ca9). It started 6653 tests, left out the 19 that are ignored by design, and
  ended as a success. GitHub's copy of the log lost lines, the closing summary among them: it shows 5543 of the tests
  passing and none failing, so for the rest the evidence is the run's own successful result. Also the tests of the
  interface toolkit's Mac part, `cargo test --locked -p gpui_platform_macos --lib` (run
  63521959-de1d-4184-b6dc-7410d9c94129): 23 passed, and one is ignored because it needs someone logged in at the Mac.
  Both are in GitHub's run 51893164635.

On the development machine, all on 581f6aec:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  497ffb48-2eb8-45f3-93b7-e2e9119ca8c7).
- `python3 -B scripts/test-gui-agent.py`, the tests of the tool with which agents drive the app; 98 of 98 passed (run
  843c9257-f174-43b9-9ff7-c1598ee7f79d).
- These passed: `python3 -B scripts/spec-for check` (0 errors, also at each of the round's 51 commits),
  `cargo fmt --all --check`, `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter. Farhelm's patches to the interface toolkit
  still rebuild the changed files from the originals.
- `dprint check` (Markdown formatting) on the changed files names only two files that main already had unformatted.

Skipped:

- A real screen reader. An unattended run can't judge what one says.
- Trying the changes by hand, on Linux or on a Mac. The tests draw the real window in a simulation, and the suites above
  drive the real app through its basic steps.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- A real Tensorlake account. Tests imitate it.
- The tests of the installer. The round changes nothing that they cover.
- Repeating the deliberate mistakes with which the plans showed that their new tests can fail. Those runs are from
  before the rebase. The reviewers judged only by reading that the tests can still fail.
- The project's own on-demand CI. Landing does not require it. The run on a hosted Mac above was a separate one, made
  for this landing.
