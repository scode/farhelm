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

### Landing

When you replace sessions, the warning about what you lose now stays on screen while you answer Farhelm's question. If
the warning changes while you are pressing an answer other than Cancel, that press does nothing.

This was the only plan in its round. Five other plans had landed since the work began: import-waits-for-recipe-delete,
ignore-stray-clicks, protect-dictated-speech, credential-copy-cleanup and chat-sessions-after-failures. Two independent
reviewers checked the whole change again, because it changes the rules about consent to deleting a session. A third
compared it with everything main had gained. None of them found anything to fix.

Two of the changes on main come close to this one:

- Farhelm now drops a held click when its button becomes unavailable
  ([#7224](https://github.com/scode/farhelm/pull/7224/changes)). The launch notice's Open launcher and Dismiss stay
  available when another failure takes over, so they still act on the launch you pressed.
- Replacing several sessions at once now also spares a chat if Farhelm lost contact with its agent while reconnecting
  and can't tell whether it read the last reply ([#7214](https://github.com/scode/farhelm/pull/7214/changes)). That
  check comes after you confirm. The new counts above the list can therefore include a session that ends up being kept.

I changed nothing. I looked at the new screenshot of the launcher at its smallest size, and the warning about the open
tab stays in place while the question below it scrolls. The two limits in the executor's report still stand. I left them
because the decision behind this plan asked for no more than folder and host, and covered only answers to a question,
not the main Replace button.

**Run at landing.** I ran these on the rebased work before merging. Everything ran on Linux. The unit tests, screenshot
comparison and lint ran on cloud machines, because the test worker couldn't be reached. The quick checks of the source
ran on the landing machine. All 7,646 unit tests of the desktop app passed (`7ac4885a-4202-4231-a084-dd5d32d873cd`).
They include the held clicks and the late terminal tab this plan is about. Another 28 aren't part of a normal run and
were left out. The full screenshot comparison matched (`bd9fcca8-1ffd-4e74-94c1-6e60e88c8018`), with the plan's two new
pictures. A lint of the whole project passed. I turned off three style rules that earlier landings found main already
breaks. The formatting, specification, changelog, instruction, TODO and test delay checks passed. The Markdown check
only complained about other plans' entries in the triage archive, which were there before this plan landed.

**Skipped.** The helm and supervisor tests, because this plan only changes the desktop app. I also skipped end-to-end
tests, and ran nothing on a Mac.

```sh
cargo nextest run --locked -p farhelm-gui --lib
python3 scripts/check-gui-goldens.py
cargo clippy --locked --workspace --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
python3 -B scripts/spec-for check
python3 -B scripts/todo-picker.py check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python -B scripts/check-test-sleeps.py
python -B scripts/test-check-test-sleeps.py
dprint check <changed Markdown files>
cargo fmt --check
```
