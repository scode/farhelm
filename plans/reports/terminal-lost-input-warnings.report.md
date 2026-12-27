## What this was about

A fast reconnect could erase the only sign that the terminal missed part of a command. Sending it again could run it
twice. You asked Farhelm to keep a warning after reconnecting and to refuse ordinary text pastes over 8 MiB before
sending any of the text.

## Things you should know

When Farhelm learns that input failed or lost confirmation, a warning names the affected terminal and asks you to check
what arrived. Switching sessions or closing the tab leaves it in place. Dismiss clears only the reports you saw.
Removing the session or ending the app's UI session clears it too. Farhelm never resends uncertain input. If the
terminal host disappears at the same time, Farhelm allows up to a second for outstanding writes to report a failure
before showing a generic disconnect.

Terminals and chats now show the reason for a disconnect when available. Only a failed retry gets “Last attempt failed”.
A chat's shell tabs get input warnings just like other terminals.

Farhelm counts the original clipboard text in UTF-8 bytes. Over 8 MiB it offers **Paste via file upload** and leaves the
choice to you. Exactly 8 MiB passes the local check. Extra bytes around a paste or other input waiting to be written can
still push it over the supervisor's separate limit.

## Open questions and possible follow-ups

A dropped connection alone cannot tell us whether typing arrived. If the supervisor disappears without reporting a
failure, there may be no warning. The plan left silent connections and advice for permanent refusals to separate work
because detecting a dead link and choosing a remedy require different evidence. The next docs refresh can add the paste
limit and the warning to the session and keyboard guides. Code plans leave those pages to that refresh.

## PRs

- [#6965](https://github.com/scode/farhelm/pull/6965/changes) refuses oversized text pastes before sending anything.
- [#6972](https://github.com/scode/farhelm/pull/6972/changes) keeps terminal input warnings visible across reconnects.

## Checks run, reused and skipped

- Recorded Linux `cargo nextest run --locked --lib` selections covered paste boundaries, explicit upload, retry timing,
  warning lifetime, both stream formats, relay and supervisor failures. The first 80 GUI cases passed in
  `86e088d9-294a-49e0-b0d9-991efc4b1762`. In `87f72dc4-1470-44ef-b029-ca9ab810dd8e` the new upload test checked for
  replacement before upload finished. It now checks after success and passed alone in
  `5347a690-900e-487f-8ffb-8b7e62d5374c`. A rejected filter and a busy worker stopped two launches before testing.
- The first combined runs passed 214 GUI and client tests (`ef78b558-7522-4c42-b686-d495edd8331d`) and 147 server and
  protocol tests (`a3ac709a-1349-4d0c-809c-830f262bf8f8`). After review, all 218 GUI and client tests
  (`842634d6-88a8-471b-bb51-80cbf4610459`) and 149 server and protocol tests (`6b116af3-13ef-4956-bec3-ffad35545d32`)
  passed at `eca47b71`. Selected terminal, unavailable session, chat and interrupted upload screenshot comparisons
  passed in `224a1491-abe7-49c7-8769-aaa6d426f7c4`.
- After the wording review I repeated both selections at `60c565db`. All 149 server and protocol tests passed
  (`4f878ce2-f111-43e8-b2f0-4a99bf4620c8`), as did the 218 GUI and client cases
  (`25a5bef8-744c-43cb-a1c5-b133787c5368`). I reused the screenshot comparisons from `eca47b71` because those scenes
  show none of the revised failure messages.
- Rust and Markdown formatting on edited sections, the test delay checker, agent instructions, changelog validation and
  `git diff --check` passed. I shortened the grid contract after a spec size error. Final spec checks passed with 384
  existing warnings.
- The focused runs exercise the failure orderings directly. I skipped the full suite and live agents because the changes
  leave agent behavior and the permanent terminal host protocol alone.

## Review gate

Opus High caught a stale paste refusal and a race that could hide unconfirmed input when the terminal host failed. Both
have regression coverage. The full spec review found gaps in the summaries and duplicate policy descriptions in
comments. I corrected those and the independent follow-up review passed. I addressed all seven Gemini 4 Neon High
wording findings, including how the warning lists terminals and how chat describes an oversized message. I verified
these copy and test updates locally.
