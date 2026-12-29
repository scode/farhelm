### What this was about

Replace starts a new session and deletes the original. In a long list, you could confirm without seeing that a session
would lose its terminal tabs or unsent text. In the session launcher, a question could scroll the warning away or accept
a click you started before the warning changed. After a failed launch, another failure could take over the notice during
a click and send you to the wrong form.

### Things you should know

As requested in triage, the warning stays above the bulk list and beside the launcher's questions. For example, a mixed
batch can say “Open terminal tabs in 1 session will close.” If a second session marked for replacement gains its first
tab offscreen, the count rises to 2 sessions. Extra tabs in either session change only its row. “Restart and replace
sessions” closes the replaced sessions' tabs and loses their unsent drafts and copies of failed or unconfirmed messages.
Separate counts warn about lost text and agents that may still be running. Restart preserves tabs and drafts.

For example, when asked about YOLO mode, you can cancel or choose “Start YOLO session anyway” to proceed with
replacement. If another tab opens during that press, releasing does nothing. Read the new count and answer again. In a
very short window, Farhelm scrolls the changed warning into view once and leaves keyboard focus where it was.

If creation fails, the original survives. If creation succeeds but removal fails, Farhelm identifies both sessions. When
you move on before a refusal, Open launcher restores the draft behind the notice you pressed. For an untitled original,
the form's explanation and accessible title now name its folder and host. If another failure takes over during the
click, Open launcher still opens the earlier draft if available, and Dismiss leaves the newer notice alone. After two
takeovers neither action applies. A form that's already gone cannot be reopened.

### Open questions and possible follow-ups

Two untitled sessions in the same folder on the same host still read alike. Triage chose those two details to identify
the original. An unknown host is omitted. Long names can be cut short onscreen but remain available to screen readers.

The main Replace button confirms deletion. A second tab opening during that press triggers no extra confirmation. The
decision covered answers to inline questions and kept permission to close any number of tabs. Extending the fresh click
requirement to the main button would be a separate change.

### PRs

- [#7212](https://github.com/scode/farhelm/pull/7212/changes) counts affected sessions above the list.
- [#7213](https://github.com/scode/farhelm/pull/7213/changes) rejects held answers when the warning changes.
- [#7226](https://github.com/scode/farhelm/pull/7226/changes) keeps the warning visible while you answer.
- [#7230](https://github.com/scode/farhelm/pull/7230/changes) keeps notice actions tied to the original launch and
  identifies untitled sessions.

### Checks run, reused and skipped

On Linux the recorder ran
`cargo nextest run --locked -p farhelm-gui --lib -E 'test(launcher::replace_with_tests) | test(components::tests::dialog) | test(typed_model_tests) | test(launcher::yolo_tests) | test(launcher::hook) | test(launcher::restart_with_tests) | test(launcher::view_tests) | test(launcher::search_view_tests) | test(main_view_tests) | test(templates::dispatch_tests) | test(notices::) | test(session_list::bulk)'`
with four slots and no retries. All 812 passed at 690b6a106e45 (084a9d9b-bdf3-4f3e-a464-0a1f87ca0644). Two earlier
failures (d2e63136-10dd-4539-a931-66ba617b54b9) exposed a moving Launch button and a missed model click. The first
correction still missed the border (f852eccd-a142-4e38-8f98-76c388e8c489). Holding the measured height through release
fixed both in the focused run (f6ccd622-325e-48b5-b176-2bedccd2887b) and the larger run.

Reused the larger run for unchanged behavior. After adjusting how long folder and host names fit and adding a missing
host test, all 380 passed at 66f8e53138ca with
`-E 'test(launcher::restart_with_tests) | test(launcher::search_view_tests) | test(launcher::replace_with_tests) | test(launcher::view_tests)'`
(77151773-dcc3-4595-8c94-647698b34fbc). A full `python3 scripts/check-gui-goldens.py --update` added only the two
expected 720×560 pictures (aa4c58e6-7031-48b1-9e17-8d13bdab456f). I checked both themes. The launcher, notice, banner
and dialog comparisons matched (9e717fbb-9377-41e5-8584-b842834c4833). After the wording fix at 29807822fbdd the same
380 tests and a new empty-folder case passed (e255449a-825f-45db-bb6f-d20d3cdca14d). Launcher pictures matched again
(60fd48d6-a30d-4aa9-aa3f-36e4303b6208).

Diff, Rust formatting, changed Markdown outside the historical archive, changelog, agent instructions, test delays and
spec structure passed with 366 existing spec warnings. I left older archive formatting alone. Skipped the workspace
suite because the changes affect desktop dialogs and notices only.

### Review gate

Independent Opus reviews covered each PR. They caught the footer height drift and an early cutoff for ordinary folder
and host names. Both are fixed. The combined spec review was clean at 1ebb84920eb4. The wording review caught a dangling
“in” for sessions without a folder. I corrected it and verified the change locally. I kept the plan's short “message
copies” wording above the list because each row explains that these are copies of failed or unconfirmed messages.
