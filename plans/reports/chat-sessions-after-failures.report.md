### What this was about

The maintainer chose to protect chat sessions in two rare failures. Replacing several sessions could delete a chat with
unread output, its attachments and unsent text if the agent's host died during reconnection. After a backup restore, a
script repeating a request to create a session could start a second agent in the same conversation.

### Things you should know

Bulk Replace now leaves the chat alone if the host answered but disappeared during the process check, unless Farhelm
knows it read all the output. You can still use the session's own Replace. A reply about pending input can also reveal
unread output. Farhelm remembers that even if Restart or Delete closed the connection while the reply was on its way.

When the database still shows a pending request, even a damaged record of a later launch is enough to return the
existing session. If Farhelm can't list the records and no other evidence settles the request, it refuses the retry and
keeps the request pending. A failed retry also leaves the session intact in either case. This covers the separate report
of a second agent starting while an earlier one was still running. The app itself doesn't repeat these requests.

### Open questions and possible follow-ups

No decision is needed for these fixes. The plan keeps two accepted limits on bulk Replace. Farhelm can still miss a
conversation if the agent ended unseen while the supervisor was down or its opening reply fell outside the 32 MiB of
output kept during disconnection. In either case, bulk Replace can still delete the chat, its attachments and unsent
text if the session otherwise qualifies.

The retry fix relies on surviving evidence. If a reboot or a confirmed exit removed the later record and nothing else
shows a launch, a retry can still send the prompt again. The old agent is then gone. Without a surviving record, Farhelm
can't distinguish that case from a request that never started. Refusing both would prevent a legitimate retry. The plan
keeps that retry available and adds no permanent launch history.

A separate queued question concerns terminal sessions. An unavailable terminal can count as a successful start after a
folder read error. Ignoring it could start a duplicate, so this plan leaves that decision to triage.

### PRs

- [#7214](https://github.com/scode/farhelm/pull/7214/changes) Keeps chats with potentially unread output during bulk
  Replace.
- [#7223](https://github.com/scode/farhelm/pull/7223/changes) Checks for later launches before retrying or removing a
  session.

### Checks run, reused and skipped

- On Linux x86_64, recorded `cargo nextest run --locked -p farhelm-supervisor --lib -E <selection>` with four slots and
  no retries. All 16 selected reconnect, input and bulk Replace tests passed at `ff3fc464`
  (`d44d57a4-136c-443c-b20a-eead038f1cdb`). All 28 selected retry and regression tests passed at `e93970f3`
  (`4dfb6984-e417-41e8-bc57-503abef90e57`). These runs overlap. Later edits to the tested behavior were comments only.
  No full workspace or GUI run because the changes are confined to supervisor decisions with direct tests.
- Spec structure, instruction links, changelog format, Rust formatting, test delays and whitespace checks passed.
  Repository-wide `dprint check` flagged older archive entries and five unrelated release guides. Checked the new
  entries separately and the rest with those files excluded. Left existing formatting alone to preserve the archive and
  keep the release guides outside this change.
- `cargo clippy --locked -p farhelm-supervisor --all-targets` completed. Treating warnings as errors failed on existing
  large enums in the protocol and supervisor and an existing error assertion in teardown. None is on a changed line.

### Review gate

Opus reviewed each PR at high effort. Its first review caught the case where a reply arrives during a close. The fix and
regression test passed recheck. The second review led to clearer comments and release wording. The whole-stack spec
review covered three shards at `1244776e`. I corrected and verified the retry check order, host recovery wording and
related comments locally at `f54d490f`. No behavior changed. The user-facing text review was clean.
