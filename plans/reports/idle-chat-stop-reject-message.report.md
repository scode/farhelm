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

### Landing

If a chat is idle and you press Stop, a message that arrives after Farhelm has checked for work is now refused and kept
for you to send again. It can no longer start work that the same Stop then ends. One older case remains, described
below.

This landed in the same round as voice-upload-in-prompt-history and ime-cancel-upload-returned-clear. Neither changes
Stop. Since the work began, main had also gained the eleven plans from the last two rounds. One of them,
replace-readonly-prompt-box, makes the prompt box read-only while Replace waits. If Stop refuses a message during that
time, the text goes to prompt history instead of back into the prompt box. Farhelm already does this whenever the box is
in use.

Three independent reviewers checked the whole change again because it is about ending work without asking. Another
reviewer compared it with the other plans and everything main had gained, and found no conflict. They found no bug in
the change. A code comment said it covered every message sent around the same time as Stop, which isn't true, so I
corrected it and checked that myself. I also added the stuck permission buttons from the report to the release note.

**The case that remains.** A message that was already waiting when you press Stop can still start work, and Stop then
ends it without asking. The check for work doesn't count a message that is still waiting, so the report is too broad
where it says the usual check still applies to a message that gets through first. The reviewers found two ways to get
there by reading the code. I haven't reproduced either.

- In Antigravity (Farhelm), you use `/clear` and send a message while the new conversation is still being set up.
- In Codex, you switch model or effort and send a message after the turn ends. Farhelm can hold the message for up to
  two seconds while it checks that the switch worked.

Farhelm lists the message as undelivered afterwards, so you don't lose the text. If the agent had already received it,
the list may say it's uncertain whether it arrived. This is older than the plan, which covers only messages that arrive
after the check. I left it alone because fixing it needs a product decision. Stop could ask first whenever a message is
waiting, which adds a question to some Stops. Or it could hold the message back and return it to you, which needs no
question but means sending it again. I recommend the second, because it matches what this plan does with later messages.
This isn't on the to-do list, so ask for a follow-up if you want it fixed.

**Run at landing.** I ran the tests and the lint on all three plans together, on Linux cloud machines because the test
worker couldn't be reached.

- In the desktop app's unit tests, 7,774 passed and one failed (`31a692d8-5d3f-4e4b-b35e-775be448e6d7`). Another 28
  aren't part of a normal run and were left out. The failure was the outdated test in voice-upload-in-prompt-history.
  After I corrected it, all 1,606 tests for chat, drafts and recordings passed (`37a7a721-4e87-4cbe-b0bc-a0ab7389b043`).
  Nothing outside that test changed between the two runs, and only comments in the test and one release note changed
  afterwards.
- In the supervisor's unit tests, 3,101 passed and one failed (`97daa12f-9781-4241-9aef-7f5e6178259c`), with 12 left out
  of a normal run. The one that failed creates a session in a GitHub checkout when the agent's terminal can't start. It
  is a known unreliable test that these plans don't touch, and it failed with exactly the message already on record. I
  ran it five more times on its own. It passed twice (`492b8b4d-bd7a-4c7f-85a3-4e9b54ab7101` and
  `4cb83d6f-7491-416c-8677-1ea738efc0f5`) and failed three times with the same message
  (`0b8ef1bf-4a39-43a4-8aea-c36448b8da2f`, `1239d1b9-99cc-49d6-92d3-deb58198f55f` and
  `ac017501-f002-41e7-abde-8b434fed1531`). The record shows it failing in 164 of 400 tries before these plans. Its fix
  is already on the to-do list. This ran before I corrected a comment in idle-chat-stop-reject-message, which can't
  change the result.
- All 97 end-to-end tests about chats and Stop passed (`96c5cbfb-dbf3-4e10-9c94-c715b9092db3`). They use a real helm and
  supervisor with stand-in agents. This ran before I corrected the test above.
- The full screenshot comparison matched (`3a47e3d6-6707-41f3-8e81-bdc53191b23c`). It ran before I changed the text on
  the recording bar in voice-upload-in-prompt-history. No screenshot shows that text.
- The lint passed for the desktop app, the supervisor and the `farhelm` command, and again for the desktop app after I
  corrected the test. I allowed three kinds of warning that main already had, because fixing them means changing code
  these plans don't touch.
- The specification, changelog, instruction, test delay, formatting and whitespace checks passed on the final version.
  The Markdown formatter complains only about older entries in the archive of triage outcomes, which must stay as they
  are.

```sh
cargo nextest run --locked -p farhelm-gui --lib
cargo nextest run --locked -p farhelm-gui --lib -E 'test(/direct_agent::|voice|drafts::/)'
cargo nextest run --locked -p farhelm-supervisor --lib
cargo nextest run --locked -p farhelm-supervisor --lib -E '<the unreliable checkout test>'
cargo nextest run --locked -p farhelm --test e2e -E 'test(/direct_agents/) | test(/stop/)'
python3 scripts/check-gui-goldens.py
cargo clippy --locked -p farhelm-gui -p farhelm-supervisor -p farhelm --all-targets -- -D warnings <3 older lints off>
python3 -B scripts/spec-for check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python -B scripts/check-test-sleeps.py
rustfmt --edition 2024 --check <changed Rust files>
dprint check <changed Markdown files>
git diff --check
```

**Reused.** Nothing. The executor's tests ran again as part of the supervisor's unit tests.

**Skipped.** I ran nothing on a Mac. This change is in the supervisor and has no Mac-specific part. No test makes the
shutdown itself fail and then checks that you can send again. The tests cover a Stop that fails earlier, and both
failures lift the block in the same way.
