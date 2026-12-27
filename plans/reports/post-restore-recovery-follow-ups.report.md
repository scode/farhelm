### What this was about

Restoring a backup can leave Farhelm looking at an older launch while a newer agent still runs. Restart could reuse the
newer launch’s number, or stop a working chat without asking. If Farhelm couldn’t list the host’s past launches, even
sessions it could still reach stayed unknown until the supervisor restarted.

### Things you should know

- Restart now takes the next number above every surviving launch file for that session. If Restart fails and Farhelm
  undoes it, the surviving conversation remains available across a supervisor restart.
- A newer chat verified after restore drops the backup’s status immediately and reports its own when ready. If Restart
  finds it working, Farhelm reconnects it and refuses to stop it without consent. The next attempt can ask. Idle,
  waiting and ended chats keep their previous behavior. If Farhelm knows the backup’s status is unreliable, Delete and
  Replace still ask even when Skip is on.
- When Farhelm can’t list past launches, it keeps verified running agents available. It retries missing sessions and
  tabs automatically. An agent that exits meanwhile still shows as unknown until Farhelm can check its tabs. If the user
  didn’t agree to close tabs, Stop refuses while that check is impossible. If allowed to close tabs it closes those it
  knows, explains the uncertainty and skips any requested suspension.
- An OMP session without a record of how conversation tracking was set up now explains why Farhelm can’t follow
  conversation switches. Farhelm only blames an upgrade when the record shows an older version.

### Open questions and possible follow-ups

No decision needed. Automatic recovery covers a failed directory listing. It still requires a private state directory
and doesn’t override failures reading individual launch files. An unreadable later host can still require another
supervisor start. The plan limits automatic retries to the missing folder listing.

The next docs refresh should explain the exception to Skip in Settings, the working-chat refusal in Stop, Restart and
Resume, and when open tabs prevent replacement instead of prompting. The session list page already blurs that
distinction. The repository reserves these docs pages for separate docs work.

Two changes reached main after this stack started. Landing should preserve both the refusal to restart while a
conversation read is pending ([#7001](https://github.com/scode/farhelm/pull/7001/changes)) and the newer session action
and alert wording ([#7011](https://github.com/scode/farhelm/pull/7011/changes)). The landing monitor handles that
rebase.

### The PRs

- [#7020](https://github.com/scode/farhelm/pull/7020/changes) explains missing OMP reporter information.
- [#7022](https://github.com/scode/farhelm/pull/7022/changes) avoids reused launch numbers and preserves a surviving
  conversation after an undone Restart.
- [#7024](https://github.com/scode/farhelm/pull/7024/changes) uses the verified chat host for recovery and drops the
  backup’s stale status.
- [#7025](https://github.com/scode/farhelm/pull/7025/changes) checks for work before Restart stops a recovered chat.
- [#7027](https://github.com/scode/farhelm/pull/7027/changes) retries missing sessions and tabs and explains Stop’s
  limits.

### Checks run, reused and skipped

Targeted `cargo nextest run --locked` runs through `scripts/record-test-run.py` covered the affected paths.

- OMP had 47 passes (`1de12589-bd7c-465e-a2bb-ece919c5f826`, reused from `57b18f60` after comment and release note
  edits).
- Launch numbering and undo had 124 passes (`3b583216-0096-4e28-bdf9-9fd38cb84df2`, reused from `72e2f4fb` after test
  and documentation edits). All 18 focused checks passed after strengthening the tests
  (`cfcb4ed7-0850-4659-9f15-b9fe6b4e5e35`).
- After a combined build was terminated, separate supervisor, helm and GUI runs passed 11, 1 and 13 recovery and
  confirmation tests (`81625e94-bd87-42f0-9b58-42a363dfa58d`, `b3e734e9-1094-4913-a524-7ccbd7eef250`,
  `5ee98cd4-0b68-4191-835c-0836ff481b44`).
- Restart consent passed 25 supervisor and end-to-end cases and six focused cases including idle chats
  (`a29f4329-e6ba-403e-bcc5-c750a8e3f9fd`, `8497b59c-514e-43ce-8937-575c64e97146`). Three GUI checks passed after
  matching the shared bulk confirmation punctuation (`cd9c7240-5228-42ad-9bc7-0669e8cac98c`).
- Directory recovery passed 37 of 38 cases on `f4a56c6c` (`8863d5fe-777e-4c95-bf37-c87bf52f46b1`). The exit fixture also
  prevented individual file reads. After restricting only listing, that case passed
  (`5f0f9572-4bbe-4646-8995-3d078f90ae69`). Only that test changed in the retry. Four helm checks and one GUI check
  passed for notices, suspension and uninstall (`5418e081-e9b6-4404-b058-ca4144b46c28`,
  `507ce47b-5567-4a27-839c-dd92b64ccd0b`).
- After review, 43 supervisor checks passed, including cleanup of a replaced terminal during a listing failure, and four
  helm checks passed (`cf9c0b07-87df-4515-bafa-4f84473a7e13`, `2f6475e9-c50f-47d3-a3d6-38746a907706`). After the final
  wording changes, all 29 affected checks passed across supervisor, GUI, CLI and helm
  (`1466b341-7436-4907-835c-f1aa6b705355`, `5ce3ef4c-e0bc-4626-98f3-ae2dfb2ddebb`,
  `4cbd734e-9e2c-4e72-b743-851b55419b39`, `eb532359-23f1-403e-a4f7-c9e5ada2b6c9`). Earlier results still cover the
  unchanged recovery and consent paths.
- `cargo fmt --all -- --check`, `scripts/spec-for check`, `scripts/check-agents-md.py`,
  `releasing/check-changelog.py format`, `scripts/check-test-sleeps.py` and `scripts/todo-picker.py check` passed. The
  full suite and real vendor sessions were skipped because targeted tests exercise these recovery and consent boundaries
  without live accounts.

### Review gate

Opus at high effort reviewed all five PRs independently. Findings were resolved, including keeping live agents’
provisional status while tabs are unknown and respecting read-only startup during recovery. The full spec review found
that startup could leave a replaced terminal alive when it couldn’t list launches. Startup now ends it when the saved
row confirms a replacement on another socket. The independent review of the corrections passed. Gemini 4 Neon at high
effort suggested six wording changes. All six were applied and verified locally.

### Landing

This was the only plan in the round. Since the plan started, Farhelm gained the draft warnings in
[#7028](https://github.com/scode/farhelm/pull/7028/changes). Recovery can hide a failed launch or an interruption while
Farhelm checks the host. That could hide Copy and let Quit discard a first message or a saved queue without warning. The
desktop now treats those messages as at risk when the host says the last status is unreliable. It may ask even if the
host later confirms delivery. An ordinary wait for the first status still adds no warning.

The independent cross-plan review and full five-part spec review also caught a race. A session list could combine an old
empty tab list with a new report that recovery had finished. That could let Uninstall offer to proceed despite a running
shell. Farhelm now checks whether recovery finished before copying the tabs. It either sees the recovered tabs or keeps
the exit uncertain for that reply.

The rebase kept the pending conversation check in [#7001](https://github.com/scode/farhelm/pull/7001/changes) and the
session wording in [#7011](https://github.com/scode/farhelm/pull/7011/changes). Other changes on main, including host
cleanup and alerts, needed no adjustment. Gemini 4 Neon reviewed the combined Settings help and found no issue. I
aligned the late Stop summary and comments with the warning for tabs Farhelm could not check, corrected the consent
summary size and fixed formatting. I verified those wording and formatting corrections locally.

The independent review of the tab and message fixes found that an unreadable folder could hide a fresh chat error while
the agent still ran. Farhelm now keeps that error visible so Stop checks that it still targets the same run. Review also
caught a case where the agent exits between the click and the check. Farhelm keeps the run identity for Stop, Delete and
Replace even when the public list must show unknown. Other runs still fail the check. Two independent reviewers checked
the final correction and found no further issues.

I left the launch number limit unchanged because normal use cannot realistically exhaust it. A manually created launch
file with the highest possible number could make Restart fail after stopping the agent. The database refuses to wrap the
number or move the row.

The Linux arm64 test worker ran these selections through `python3 scripts/record-test-run.py`. No selected test reported
a runtime skip.

- `cargo nextest run --locked -p farhelm-supervisor -p farhelm-helm -p farhelm -p farhelm-gui -E '<recovery>'` passed
  1,439 tests at `dafe6ab2` (`f857c68f-95c1-4319-82d8-d83d13c4e39f`). Reused for the unchanged launch numbering, consent
  and restart paths.
- `cargo nextest run --locked -p farhelm-supervisor -p farhelm-helm -p farhelm-gui --lib -E '<status>'` passed 174 tests
  at `7902bb41` (`37d91f87-e7a7-49d6-8f25-cb8985a0aaf5`). The desktop tests include the new Copy and loss-warning cases.
  The later changes affect only supervisor status and run checks, plus a test reference.
- `cargo nextest run --locked -p farhelm-supervisor --lib -E '<status and recovery>'` passed 35 tests at `719a582b`
  (`a35975bd-65b8-4601-8088-e05105d05793`), including the live and exited chat error cases. The last run repeats these
  after the guard fix.
- `cargo nextest run --locked -p farhelm-supervisor --lib -E '<status, listing and failed runs>'` passed 47 tests at
  `1f7d404d` (`0e29b788-e47b-4d5f-854c-c86fce154627`). The same-run check accepted the original identity and rejected a
  different one during tab recovery.

`python3 -B scripts/spec-for check` reported no errors and 374 warnings. `python3 scripts/check-agents-md.py`,
`python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
`python -B scripts/check-test-sleeps.py`, `git diff --check`, `dprint check` and `rustfmt --check` passed on the
relevant files. Skipped the full suite and live vendor sessions. The focused checks exercise the changed paths with
controlled hosts. The tab publication race was checked by tracing the read and write order, without forcing the precise
interleaving in a test.
