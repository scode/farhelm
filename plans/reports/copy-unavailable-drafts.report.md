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
