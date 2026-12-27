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

### Landing

This round also covers lost terminal input and warnings after a launch or restart loses its reply. Chat shares the
reconnect code. Returning to a live chat resets the guard and creates fresh answer buttons, even for the same request.
The first-message recovery that landed since this work started adds a separate Copy action. Neither path moves typing to
the answers. The new confirmation for deleting interrupted sessions doesn't change chat shortcuts.

The independent cross-plan review and both parts of the full spec review found no behavior to change here. I corrected a
test comment about input methods and pointed the Enter rule at the test that actually picks an answer and presses Enter.
I verified both locally. The keyboard and session guides still need the new shortcuts at the next docs refresh because
code plans leave those pages alone.

On the combined tree at `aefe2c75`, the aarch64 test worker passed all 6,460 selected tests in
`bda3966a-18d3-420f-886d-3db6c3c42e1e` with no runtime skips. The recorder ran
`cargo nextest run --locked -p farhelm-gui -p farhelm-helm -p farhelm-helm-client -p farhelm-proto -p farhelm-supervisor --lib -E 'test(/direct_agent|focus::|session_list|session_pane|launcher|terminal|paste|grid_stream|notices|restart|launch|protocol_version|tensorlake_add|input_warning/)'`.
That covers the shared chat, terminal and launcher paths. I skipped live agents and the full workspace because the
fixtures exercise focus and failure orderings directly.

`cargo fmt --all -- --check`, `git diff --check`, `dprint check` on changed Markdown outside the historical archive, a
separate comparison of its new entry with dprint output, `python3 scripts/check-agents-md.py`,
`python3 releasing/check-changelog.py format`, `python -B scripts/check-test-sleeps.py` and
`python3 -B scripts/spec-for check` passed. The archive has unrelated historical formatting differences. The spec
checker reported 384 warnings on the first two plans and 382 on the combined tree.

The x86_64 boat passed the full desktop comparison (`python3 scripts/check-gui-goldens.py --jobs 16`, recorder
`d77fbaad-4fa6-4cc1-abb1-a6546bdfe7e3`) at the same combined revision. I reused the results for unchanged paths and
scenes. Later changes corrected a comment and a test reference in chat and handled terminal write failures and multiple
concurrent warnings, which the screenshots don't exercise.
