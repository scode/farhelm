### What this was about

If you sent a message just after Farhelm checked that a chat was idle, the agent could start work and then get killed by
the same Stop. Farhelm now checks for work and blocks new messages in one step. If the message gets through first, the
usual check for work still applies. If Stop wins, Farhelm tells you the message wasn't sent and keeps it available to
try again. You can still read the chat and take back queued messages.

### Things you should know

If Stop fails while the agent is still running, you can send new messages again. A permission answer can still get
stuck. If you click Allow or Reject during Stop, Farhelm refuses the answer so Allow can't start work just as the agent
shuts down. If Stop then fails, the buttons can stay disabled even though the agent is waiting. You can reconnect to
answer, retry Stop, or press Escape in the message box to stop the turn.

### Open questions and possible follow-ups

The landing monitor accepted this limitation under its delegated authority, following the earlier decision to accept the
same symptom when an agent was too busy to take an answer. The refusal doesn't identify which input failed. Re-enabling
the buttons on any refusal could let you answer twice. Identifying the exact attempt would require a protocol change and
host updates for a rare failure with a recovery path.

### PRs

- [#7273](https://github.com/scode/farhelm/pull/7273/changes) Reject chat input while a session stops.

### Checks run, reused and skipped

- Ran the supervisor chat runtime and service tests on Linux to exercise both orders of the race, failed stops, retries,
  and access to the transcript. All 447 passed before and after the wording change.
- Rust and Markdown formatting, test delay rationales, changelog format, whitespace, spec and instruction checks passed.
  The last two reported existing warnings.
- The previous executor's strict Clippy runs for the supervisor and CLI stopped on an unchanged large protocol enum.
  Checking without dependencies also flagged existing supervisor warnings about enum size and error handling. The CLI
  passed without dependencies. The supervisor passed with those two lints set to warn. I didn't repeat those lint runs
  because only rule references, a spec clarification, the refusal wording and matching test strings changed here.
- Skipped the full suite because the race is in the supervisor and the targeted tests exercise both the live chat and
  the Stop request. The rebase brought in launcher, template and uninstall changes outside that path.

### Review gate

The earlier Opus high review led to applying the same protection to permission changes and adding failure coverage. The
full spec review found two missing links from the service to the rules for background work and permission checks. I
added both and verified them locally. The wording review led to one change, also verified locally. Farhelm now says “The
session is stopping, so nothing was sent.”
