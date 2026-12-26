## What this was about

After a disconnect or failed Delete, Farhelm could see a chat agent switch conversations without saving the new ID.
Restart could then quietly resume the older conversation. It now stops before interrupting anything and names both IDs
when you can use either in Restart with…. If nothing was saved, the disabled Restart explanation shows the usable ID. A
failed attempt to open a conversation doesn't erase the warning. A new report from the agent supersedes it.

## Things you should know

- The supervisor remembers that unsaved ID only until it restarts on the host. After that, Restart uses the saved ID. If
  the process holding the chat disappears before saving a switch from `/clear`, Restart also uses the saved ID. While an
  earlier process still has the new transcript, Restart checks its conversation so the two stay together.
- When Farhelm can't read the history, it suggests retrying first. It suggests Delete only after the initial connection
  and process checks and only if Delete isn't known to be blocked. That removes the history shown in Farhelm. Deleting
  the sandbox or container with the session can also remove the agent's own copy.
- A failed Restart now warns when its helper replied but vanished before identifying the agent and cleanup can't be
  confirmed. The agent may still be running. Farhelm checks for processes marked as belonging to the session, but
  without a verified process ID it can’t safely stop an unidentified process. The session keeps the new launch marked as
  starting instead of reverting to the previous run. A failed new session still shows the warning if its verified helper
  freezes, even though Farhelm now tries to stop that helper.
- A non-text conversation ID fails the opening. A missing or null ID on resume or load still means the requested
  conversation. A failed clear keeps the conversation you were in.

## Open questions and possible follow-ups

No decision needed. The limits above were agreed during planning. Terminal-session errors are separate from chat history
and outside this plan.

## Pull requests

- [#6830](https://github.com/scode/farhelm/pull/6830/changes) Reject unreadable conversation IDs.
- [#6836](https://github.com/scode/farhelm/pull/6836/changes) Stop verified helpers and report uncertain cleanup.
- [#6838](https://github.com/scode/farhelm/pull/6838/changes) Explain why Restart couldn't read the chat history.
- [#6849](https://github.com/scode/farhelm/pull/6849/changes) Refuse a silent return to an older conversation.

## Checks run, reused and skipped

- On Linux,
  `python3 scripts/record-test-run.py … -- cargo nextest run --locked -p farhelm-supervisor -p farhelm-proto -p farhelm-gui --lib -E …`
  passed 674 selected tests covering chat opening, recovery, cleanup, status, wire compatibility, menus and cards. Run
  `be35f0fb-4ccb-478b-9ff2-18d3de31bf63` used the same tree as `67a2c189e03f`, with no runtime skips. Earlier runs
  `88332ef9-cc07-4ac3-aea0-e11557109ddc` and `864dac71-08c3-480f-80ef-f39505d97115` exposed a bad test setup. A clear
  refuses an unrecordable ID, so the test now uses an initial opening for that case.
- `cargo clippy --locked … --all-targets -- -D warnings` passed for the supervisor, helm, protocol, GUI and CLI. The
  first run flagged a redundant clone in a test assertion, now fixed.
- `git diff --check`, `cargo fmt --all --check`, `dprint check` on changed Markdown, the changelog format and test delay
  checks passed. `python3 -B scripts/spec-for check` reported 384 warnings and no errors.
- No earlier runtime result needed for the final selection. Skipped the full suite, CI and live agent runs. The focused
  tests exercise the failure paths with controlled replies. The assigned worker runs Linux, so Mac process cleanup
  remains untested. No existing screenshot scene sets the new optional ID. The GUI tests check the displayed and
  accessible text.

## Review gate

Opus High reviewed each draft. The fixes include keeping the warning through a failed named restart and distinguishing
an already reaped agent from one whose identity Farhelm never learned. The whole stack was reviewed against the specs,
then verified by delta review after correcting a missing dependency and revising messages. Antigravity's Gemini 4 Neon
High review led to six wording fixes, including removing repeated explanations and pointing directly to the ID shown.
