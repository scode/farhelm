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
