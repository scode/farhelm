### What this was about

In Antigravity (Farhelm), starting a message with “a” in an empty chat could grant lasting permission if the agent
offered that choice. Other letters and numbers could answer too. The decision was to keep typing in chat and let Tab
move to the answers.

### Things you should know

A new request leaves focus where it was. Plain letters and numbers type in chat. Tab moves to the first answer, even on
a Mac that skips buttons. Only while an answer has focus do y, a, n and numbers choose the offered answers. Escape
returns to the draft without answering or stopping the agent. Option or Alt plus a number still answers directly from
chat, even with a draft or attachments. For 400 ms after the request appears uncovered, keys and clicks cannot answer.
Tab can move focus during that wait. Emptying the editor restarts the wait. An open slash menu gets Tab first to
complete the command.

### Open questions and possible follow-ups

Enter can still approve the highlighted choice in an empty editor. The decision left Enter to a separate plan.

### PRs

- [#6974](https://github.com/scode/farhelm/pull/6974/changes) separates typing from permission shortcuts.

### Checks run, reused and skipped

- Recorded Linux runs with four slots used `cargo nextest run --locked -p farhelm-gui --lib -E 'FILTER'`.
  - `test(a_double_click_never_answers_a_permission_request)` failed to compile on `60edd964dca4`
    (e1e56eb6-2341-423b-84fa-a2642a5e23b5). After correcting two mutable receivers it passed on `e1cb2f8d495c`
    (3508ff4b-6106-48e7-a03f-8ad1d6296958).
  - `test(direct_agent::)` passed 1,109 of 1,111 on `ab8867bbb379` (73a9d05c-8149-423f-b76f-b5e9973e514a). Changing
    focus could move buttons under the pointer. At maximum zoom a hint crowded out a missing file warning. After
    reserving space for shortcut labels and shortening the menu hint,
    `test(nothing_moves_when_the_ask_bars_look_changes) | test(a_missing_file_fits_with_a_request_menu_and_recording)`
    passed both on `5975aafda6c5` (51526c9c-4fbe-44db-a333-b99455ea677f). The full selection passed all 1,111 there
    (628722cc-e1dc-440d-91ee-41f696e30671) and again after wording changes on `c1f4ab47a37c`
    (f9fe1335-1c27-4d31-8e1e-14f0537fc1cc). Only the archive link changed afterward. An interrupted attempt before that
    last run returned no test evidence and was excluded.
- Reused the full Linux screenshot update on `5975aafda6c5` (`python3 scripts/check-gui-goldens.py --jobs 16 --update`,
  ee550363-74ca-4b28-b3c2-d60e218b7764). Inspected and updated all 12 changed pictures. Later wording edits only affect
  permission hints with the slash menu open, a combination these scenes do not show.
- Formatting of changed Rust and Markdown, whitespace, sleep rationales, instruction links, changelog format and spec
  structure passed with 384 spec warnings.
- Skipped live agent runs and unrelated suites. The desktop tests drive requests, focus, guard timing, repeats, drafts
  and menu completion directly. They exercise the Mac focus setting on Linux.

### Review

Opus High prompted layout fixes, stronger traversal tests, updated pictures and clearer documentation. A second reader
checked the focus order and layout. Applied both Antigravity wording suggestions to clarify how to answer with the menu
open. Spec review deferred to landing (#6855).
