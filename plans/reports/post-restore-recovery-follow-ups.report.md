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
