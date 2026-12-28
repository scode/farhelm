### What this was about

A host goes offline while you're writing a message. The editor disappears behind **Session unavailable**. If you filter
that session out and quit, the warning can leave you with just an ID to work out which session has text at risk.

You can now read and copy the text Farhelm still has on this desktop, even if you open the session after the outage. The
warning includes the last known title and host alongside the full session ID when available. Current names win. A
remembered title can predate a rename. The ID still works when neither name is known.

### Things you should know

- **Unsent draft** means you haven't sent that draft. A message the agent didn't receive is marked separately. If
  delivery is uncertain, check before sending it again. Copy puts only the original text on the clipboard. It never
  resends anything. You still need a connection to retrieve files or check delivery.
- If you take back the first message and the agent exits, you get one copy while the original and the returned draft are
  identical. Edit the draft and you can copy both. A separate message with identical words stays separate.
- These copies live in memory. Copy what you need before quitting. The warning covers the same kinds of work as before.
  History alone doesn't trigger it. An unidentified launch still has its copy in the session launcher.

### Open questions and possible follow-ups

I recommend stopping here for offline draft recovery. The existing local copies and delivery evidence were enough. The
separate feedback about losing your selection and being unable to scroll or copy a transcript remains open. That would
require deciding how to let people read a disconnected session while keeping input disabled. This plan covered
unfinished messages only. The earlier review also left two cases outside this change.

- If the host goes offline halfway through answering a form, Quit still warns about the unfinished answer. Session
  unavailable doesn't offer Copy for it. Cancel Quit and return to the form when the host reconnects if the question is
  still open. Discarding the answer loses it.
- When you launch in a new environment, the session list and the new host can disagree about whether the agent started.
  While a filter hides the session, Quit can still warn unnecessarily or miss a first message you could lose. Clear the
  filter and look for **Copy first message** before quitting. Knowing which report is newer would require a protocol
  change.

### PRs

- [#7178](https://github.com/scode/farhelm/pull/7178/changes) identifies filtered sessions at Quit and makes unfinished
  messages copyable offline.

### Checks run, reused and skipped

- Ran `cargo nextest run --locked -p farhelm-gui --lib -E <focused selection>` through the recorder on Linux. All 299
  selected tests passed in run `422df7b0-f103-40a8-af57-ce9ecd3bc27a` at `3f42f5e9`, identical in content to `fd2d5ac7`.
  Covered Quit, filtering, launcher replies, delivery, attachment handoff, history, copying and reconnection. Earlier
  development runs caught two first-message test assumptions and a misplaced test assertion that prevented compilation.
  Both fixtures and the assertion were corrected before the passing run.
- Reused `check-gui-goldens.py` comparisons of both unavailable scenes at `b181574e`, run
  `7262f323-2f21-4b5b-ab68-51e0adb7a1bc`. Both matched. Neither contains local messages, so later changes to message
  rows and their lifetime don't affect them. The GUI tests exercise the populated states.
- Ran rustfmt, dprint, diff whitespace, changelog format, agent instructions, spec and test-delay checks. All passed.
  The spec checker reported 366 warnings, none on the two files in the final wording change.
- Skipped the full workspace and platform suites. The affected paths use the shared desktop UI and existing clipboard
  writer. The focused tests cover those paths. No host protocol, storage or platform integration changed.

### Review outcome

Opus review led to fixes for names during uploads and pending sends, first-message recovery and message numbering. The
whole stack was reviewed against the specs, then verified via delta reviews. Those checks caught names surviving the
last input and a taken-back first message appearing twice after exit. The Escape explanation now accounts for a launch
prompt waiting behind another turn. The final wording review led to three locally verified corrections covering returned
messages, first-message notices and attachment counts. No open review findings require a decision.

### Landing

You can copy drafts and unfinished messages while a host is offline, and Quit names the sessions a filter hides.

This landed first of three plans in the round. The others were claude-host-proof and folder-choice-feedback. Main had
also gained several focus, launcher and prompt editing fixes since this plan was based. Two independent reviewers
checked the whole change again. A third compared everything landing together and found no conflict.

**One bug fixed at landing.** Suppose the first message of a session is still waiting and you press Escape to take it
back. You then correct it and send it, or clear it. If the agent exited later, Farhelm showed the old text again and
said your first message wasn't delivered. Quit and Replace also warned about losing it. Someone could have sent the same
request twice. Both reviewers found this. It needs a first message that has to wait, for example behind a goal that a
resumed Codex session is still running, so few people would have seen it.

A first message you take back now works like any other message you take back. It returns to the editor if that is empty.
Otherwise it goes to the prompt history you reach with Up. The original is no longer kept beside it. That changes the
report's second point under "Things you should know": once you edit the draft you can copy only the edited text, not
both. The rest of that point still holds. I added a test for keeping, editing, sending and clearing the returned text.
Without the fix it fails because the old text comes back. Two more reviewers checked the fix and found no way for it to
lose the text or show it twice. They also had me correct two code comments and remove a branch that could never run.

I agree with the executor that offline drafts need no more work. Its leftovers still stand. You can't copy a
half-finished form answer while the host is offline, because the plan covered messages only. When you launch in a new
environment and a filter hides the session, Quit can also warn needlessly or miss a first message you could lose. Fixing
that needs a protocol change. Neither has a TODO entry. Reading and copying the rest of a chat while its host is offline
stays in the review feedback queue.

**Run at landing, for all three plans together.** The unit tests of the four parts these plans touch passed on Linux
cloud machines, because the test worker couldn't be reached. Another 43 aren't part of a normal run, such as benchmarks
and tests that need a real Mac, so these runs left them out. The passing tests were 7,618 for the desktop app
(`cf472a1c-ed89-4ba0-8e84-063518299d5b`), 3,393 for the helm and protocol (`cf37502e-d189-4a7d-86fc-6e0e2fd6539c`) and
3,047 for the supervisor (`5436cc5e-5f18-44a8-8af0-77bb583ac317`). Two earlier starts ran out of memory while compiling,
before any test ran. The full Linux screenshot comparison matched (`8f3d37ca-67dd-4664-b1be-7e91dd1c18c6`). After it and
the helm and protocol tests I only corrected two comments and removed the branch that could never run, all in the
desktop part of copy-unavailable-drafts, so I didn't repeat them. A lint of the whole project passed. I turned off three
style rules that earlier landings found main already breaks. All six scripted Claude host cases passed, including the
two SSH connections (`5467ec9f-c74f-41cc-b98b-8442a617a1bb`). The tests of the script that starts them passed too
(`e894a568-38f4-423f-8a71-268c0c4721e8`). The formatting, whitespace, specification, changelog, instruction, test delay
and Deno type checks passed.

**Reused.** The executor's run with the real Claude SDK (`585adb45-348d-4b9e-9fb9-4d91c61a8360`). Landing changed only
documentation around it.

**Skipped.** End-to-end tests, because no host, storage or connection behavior changed apart from one optional field
that the unit tests cover. I ran nothing on a Mac.

```sh
cargo nextest run --locked -p farhelm-gui --lib
cargo nextest run --locked -p farhelm-helm -p farhelm-proto --lib
cargo nextest run --locked -p farhelm-supervisor --lib
python3 scripts/check-gui-goldens.py
cargo clippy --locked --workspace --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
python3 -B scripts/claude-host-proof/run.py --scripted-only --ssh-localhost
python3 -B scripts/test-run-harness-drift.py
python3 -B scripts/spec-for check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python -B scripts/check-test-sleeps.py
python -B scripts/test-check-test-sleeps.py
deno check --no-config --no-lock --no-npm --cached-only scripts/claude-host-proof/*.ts
dprint check <changed Markdown files>
cargo fmt --check
git diff --check <base> <tip>
```
