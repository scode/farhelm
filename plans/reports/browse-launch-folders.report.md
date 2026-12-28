### What this was about

In New and Clone, the list used to appear below the form and clicking a child replaced Folder immediately. To explore
several levels you had to keep changing the launch path. Browse now shows progress, errors and folders in Destination.
You can open work, then api, go back to work with Parent and choose Use without launching. If api refuses the read, you
see which path failed and can still choose work.

### Things you should know

- Use picks the resolved path. Opening a link follows its target, including for Parent. If you can enter a folder but
  can't list it, you can still type the full path.
- Cancel keeps the value in Folder. Search's Browse this path already put its typed path there. Use and Cancel both
  return focus to Browse so Enter won't launch by accident. Escape closes a higher layer first. Cancelling can't undo a
  read that already reached the host or the helm's update to folder history.
- While a read is pending, the launcher blocks Launch, Save and another Browse. Editing Folder or choosing a folder in
  search or the dropdown cancels the read. Its reply cannot reopen the list, even if you return to the same path. I
  removed a temporary lock after reproducing how it erased Undo for a pasted path.
- Dot folders come last. The host checks at most 1,024 entries and favors ordinary folders before cutting the reply to
  200 folders or 64 KiB. The app sorts what an older supervisor returns. It cannot recover omitted folders.

### Open questions and possible follow-ups

I recommend stopping here for folder browsing. The existing one-level request was enough, including for links and failed
reads. Completion while typing remains a separate decision, as requested. The launcher filters history and checks an
exact path today, so the existing completion promise remains open. The other selected work on labels and error focus for
tunnels can proceed separately without changing routing.

Review also found two older issues outside this change. The host silently skips child names it can't represent as UTF-8
despite the rule calling for a diagnostic. The recent-folder dropdown still identifies rows by position, unlike the new
browser, which identifies children by path. If history changes while the dropdown is open, a different folder can occupy
the same position. Review flagged a potential risk of a press following the position and found no example of a wrong
selection. Neither the handling of unsupported names nor a redesign of the existing recent-folder list was part of this
plan. The screenshot scenario description still mentions the old placement because the plan excluded screenshot changes.

### PRs

- [#7164](https://github.com/scode/farhelm/pull/7164/changes) Browse folders before choosing a launch directory.

### Checks run, reused and skipped

I ran the launcher and supervisor selection on Linux for keyboard and pointer input, slow and refused reads, stale
results and both limits. The final run on `f40adcb9` passed all 1,120 tests (`27187d59-add4-401d-812f-a88733accf0b`).

`python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Folder browsing and launcher interaction' --concurrency '4 nextest slots, 0 retries' -- cargo nextest run --locked -p farhelm-gui -p farhelm-supervisor --lib -E 'test(/^launcher::|directory_browse|sorted_scanned_candidates_apply_item_and_byte_limits|timed_out_browse/)'`

- Baseline passed 1,110 (`4e84cf72-afce-4a7c-b305-b4748503a711`). The first two versions passed 1,116 and 1,117
  (`09b0ebe8-09af-4b40-9bfd-375619781fa1`, `576d6d2f-85f6-4dea-b54d-57eddfe6c41f`).
- With the same command filtered to `test(cancel_keeps_the_folder_paste_undoable)`, the first attempt clicked before
  closing the dropdown (`3d292420-222a-44e2-a275-10564a9007bf`). The corrected test reproduced the lost Undo
  (`e10c1a38-850f-4b64-8a59-4241d46dd05e`) and passed after the fix (`f1e1dfaf-338a-478a-ad71-de5d22b500ed`). The
  broader runs passed 1,119 and 1,120 (`e02980b5-7e0f-41ad-919c-279234e8d134`, `88fb5907-6971-4d01-8adc-0fec87ee734c`).
- The new ranking test failed before it had a pending read (`d89430bc-d9c2-4311-82b0-658b2ef42d1f`). After presenting
  the resized form and checking the outgoing request,
  `test(enter_on_farhelm_only_changes_projects_for_a_match_beyond_the_suffix)` passed
  (`bbbef78b-450b-4037-8b7b-3a1798677aa0`). All 1,120 passed again before the last wording correction
  (`06b8f42a-e32c-43db-8537-707bc42b95a6`).

I compared the app screenshots to catch unintended layout changes. All eight jobs passed in each run
(`7dda5467-b6ea-4edb-8cb9-fc880cfba756`, `3fbfd6e8-5932-4f66-8ef3-cdc9e6ea9383`, `fbe6a2c0-6518-423a-9422-96044d048a33`,
final `81c58fe5-1575-4a00-a3cb-3c20cc023d16`). The launcher tests check actual control visibility after scrolling and in
a narrow window.

`env FARHELM_GOLDENS_DIR=<references> python3 scripts/record-test-run.py --kind development --selection 'GPUI app goldens' --concurrency 'one renderer process per CPU' --keep-farhelm-env FARHELM_GOLDENS_DIR -- python3 scripts/check-gui-goldens.py --jobs 16`

Formatting, whitespace, instruction links, test delays, TODO and changelog checks passed. The spec checker reported 366
warnings and no errors. Clippy on the first draft finished with unrelated warnings in manifests, supervisor and direct
agent code. I didn't reuse earlier runs as final evidence or run unrelated suites, live agents or installers because
this changes only the launcher and folder selection on the host.

### Review gate

Opus review prompted more tests of overlapping actions and kept warnings beside Folder above long lists. The full spec
review and follow-up reviews caught the Undo issue, a mismatch between search and dropdown choices, and a disabled
recent setup outranking an available agent. The focused reviews verified those corrections. The wording review clarified
failures, Cancel and unavailable actions. I kept the plan's exact partial-list warning. I corrected the last search
message locally after review so it still makes sense if the read has already finished.

### Landing

You can now walk through folders in New and Clone and choose one with Use. I fixed three problems before it landed.

- **Browse doesn't wait for another session you are launching.** The version the executor delivered added this wait, so
  it never reached main. Say a New launch was refused and you started a second session in a container. While that
  container started, which can take minutes, you couldn't have browsed from the first form to correct its folder. Now
  you can. If the other session is an ordinary one, a folder read still waits until the host answers that launch,
  because the helm handles those two requests in order.
- **The ✕ at the top now works while a folder is loading.** In the delivered version its label said "Cancel browsing",
  but it was disabled until the read ended. It stops the read and keeps the form.
- **Double-clicking that ✕ can't discard your setup.** The first click may only close the search results, the save panel
  or the folder list. The second click then used to close the whole launcher. The launcher now ignores the second click
  while it is still open. Search results and the save panel already had this problem before this plan. I added this to
  the keyboard and focus rules (R-6V6DF).

I also made two small corrections. The executor left the screenshot scene's description out of date, and I updated it.
The feedback queue still complained that the advice to narrow a long folder list doesn't work. This plan removed that
advice, so the entry now covers only what remains: in a very large folder, Browse can't find a folder beyond its limits.

This was the only plan in the round. Since it was based, main had gained the tunnel form labels (#7165) and planning
text. An independent reviewer read both changes together and found that they don't affect each other. While I was
testing, main also gained a planning change (#7166) that explains what Guarded and YOLO mean. I read it and it has
nothing to do with folders. The only text conflict was in the TODO list, where I removed only this plan's entry.

The launcher keeps one draft that many controls can change, so I had the whole change reviewed against the rules again.
Those reviewers found the first two problems. A fresh review of my fixes found the double-click. Another fresh review
found that fix sound and corrected the wording of its rule. I checked that wording and two test setups myself
afterwards.

The executor left two older problems for later, and landing changed neither. The host silently skips folder names that
aren't valid UTF-8, and the recent-folder dropdown identifies its rows by position. Both are outside this plan and have
no TODO entry. Completing a path while you type also stays a separate decision, as you asked.

**Run at landing.** The executor had run the launcher tests and the folder reading tests. The change also touches the
frame that every dialog uses, so I ran all unit tests for the desktop app, its terminal model and the supervisor. All
10,640 passed on the Linux test worker (`c170e2ec-76f9-4855-a1aa-e215385e077d`). Another 31 are marked to run only on
request, so they did not run. I took each of the three fixes out in turn, and a test failed each time
(`1d28ac91-1574-4cc7-ab9e-af31338bdff7`). The full Linux screenshot comparison matched
(`feaeb48c-185c-49b7-adca-339c3f9e11b4`). I also browsed a folder with a locked child and a link in the real app and
looked at the pictures. A lint of the whole project passed. I turned off three style rules that earlier landings found
main already breaks. The formatting, whitespace, specification, TODO, changelog, instruction and test delay checks
passed.

Two of my new tests failed on their first run (`7f9f0a64-ced3-4900-afd8-07373543a047`). Their setup was wrong, not the
app, and both pass now.

**Reused.** Nothing.

**Skipped.** End-to-end, helm and command line tests, because the change is in the launcher and in how a host lists
folders. I ran nothing on a Mac.

```sh
cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model -p farhelm-supervisor --lib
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
git diff --check <base> <tip>
```
