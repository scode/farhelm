# Confirming actions on marked sessions

## What this was about

A confirmation could ask another question on each row or end with a colon and no session title. The rows now say what
will happen. Restart at the top of a session explains that the conversation resumes and terminal tabs stay open. Replace
on an interrupted session also reads as a complete sentence.

## Things you should know

- When Farhelm has permanently lost a session's status, the agent may still be running. Replace now asks even with
  **Skip session confirmations** on, just as Delete does. Waiting for the first status after a supervisor restart
  doesn't force a question. Restart itself still doesn't ask about an unknown status.
- With confirmations skipped, one question covers the marked sessions if any Replace would close a terminal tab or act
  on a permanently lost status. Confirm attempts that Replace as part of the batch. The supervisor can still refuse it
  if it cannot verify the session. With confirmations on, Restart/Replace still leaves out a session whose agent may be
  running and points you to its own Replace. This avoids asking you to confirm a bulk replacement the supervisor may
  have to refuse. An open tab alone triggers a question.
- A session skipped because it changed while waiting for Restart/Replace stays marked for another try. Changing your
  selection during the batch still takes precedence.
- Delete counts each whole sandbox and container once. The title, button, help and warnings update together if a session
  drops out. Marking every listed session on a connected host doesn't establish that the host itself will go. Disabled
  buttons now distinguish deletion in progress from a failed deletion you can retry in Hosts.

## Open questions and possible follow-ups

Failed and busy rows and those refused during a host change still clear with the batch. The decision about keeping
failed rows marked belongs to a separate review item, as requested.

The next docs refresh should cover the lost-status exception in Settings, the session list and the Restart guide, and
correct older advice about skipping sessions with open tabs. Code plans leave those pages to the docs flow. The session
list mapping in `website/CONTRACT.md` now includes destructive consent.

## PRs

- [#6827](https://github.com/scode/farhelm/pull/6827/changes) explains each action and closes the two reports that moved
  to the user experience effort.
- [#6831](https://github.com/scode/farhelm/pull/6831/changes) keeps changed sessions marked.
- [#6839](https://github.com/scode/farhelm/pull/6839/changes) asks before Replace on lost status and names what Delete
  removes.

## Checks run, reused and skipped

- Recorded `cargo nextest run --locked -p farhelm-gui --lib` selections on Linux with four slots and no retries. Session
  list, session view and prompts passed 1,266 tests (46359cd8-7313-4d57-8434-ea175000d714). Restart wording passed 10
  (f2be95bd-b586-4dbd-a0fd-575118b5609c), bulk actions 175 (e5bfe7cb-dcba-4595-9696-17db749acd23).
- Adding Settings transfer and provider wording exposed five failures (5a470907-248f-4640-9880-ae056cadeece). Four tests
  aimed the pointer at a missing selector and one assertion landed in the wrong fixture. The corrected selection passed
  59 tests (007a6d61-4a53-48e7-a423-b2abff56972b), then all 1,335 passed (5c81544a-ae3b-48a0-9f68-1b936a57813f).
- After wording edits, three Stop tests passed (3a24a3c5-482b-438d-9c5d-0aefd8c41b7b), then 99 Delete, Restart and bulk
  tests on the first PR (a7d3eac9-4a1e-470a-b498-f2b692e0550e). All 1,335 selected tests passed on d2d9d3132c19
  (ce669a5e-2b3d-453b-91ec-1506bd1d22dc), including the 720 px layout.
- Reused the full `scripts/check-gui-goldens.py --update` at 116364335c60 (9e5ad0ef-9c4e-4c6f-b906-e85a80d5eab8).
  Inspected and published four Settings pictures. Later changes didn't touch those scenes or the Settings wording.
- GUI Clippy with warnings denied, Rust formatting, dprint on included changed Markdown, changelog format, TODO picker,
  agent instructions, spec and test sleep checks passed. Skipped full workspace and end-to-end runs because the changes
  are confined to GUI prompts and selection state with direct tests. No protocol, storage or service changes.

## Review gate

Opus High reviewed each PR. Corrections included the moved reports, a mixed selection with a retired session, header
confirmation coverage and stale comments. The marks PR passed spec review clean. The final PR and the three-part
whole-stack review were corrected and verified locally after review, including the mixed Stop explanation and comments.
No approval gaps remained. The first PR needed only the whole-stack spec pass. The final Gemini 4 Neon High wording
review led to four changes, including counts in Delete titles, clearer Stop help and shorter Restart and Delete
sentences.
