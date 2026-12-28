### What this was about

Up could put a draft's files on an older prompt. A prompt that came back while you were typing could lose its files
altogether.

### Things you should know

Up brings back each message with its own files and recordings, even if you sent only files. Down takes you back to the
draft you were writing. Edit or send a recalled message and you can still find that draft with Up. Files that finish
uploading follow the draft they belong to.

Check the chips before sending again. If the host couldn't keep a complete message, Farhelm names missing files or gives
a count if the host kept no names. If the host lost the text and this window has no copy, Up won't offer the files as a
message on their own. Nothing is resent automatically.

### Open questions and possible follow-ups

The Antigravity and Stop, Restart and Resume guides still suggest adding all the files again. They should say to add
only missing files. The docs refresh owns those pages.

### PRs

- [#7119](https://github.com/scode/farhelm/pull/7119/changes) Recall each prompt with its own attachments.

### Checks run, reused and skipped

All 231 selected supervisor tests passed at `457cd4a2` (`a48bf03a-615e-426c-be97-7264b9bf9cdd`). I reran both selections
after the wording changes.

```sh
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Supervisor prompt recovery' --concurrency '4 nextest slots, zero retries' -- cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(/^direct_agent::runtime::tests::/) | test(/^direct_agent::prompts::/)'
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Prompt history, uploads, recordings and session switches' --concurrency '4 nextest slots, zero retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^(direct_agent|drafts|terminal::attachments|terminal::set|voice)::/)'
```

The GUI runs passed 1,577 tests at `7922d2fb` (`d397b1bf-febe-44ec-991e-4d83faa32e6a`) and 1,581 at `06188415`
(`29eec816-d0e9-4411-8c09-9aa6fe58a3fa`). A new test at `27abe0c1` tried to read a private field. That build failed
before tests ran (`c50d4f4f-a078-4899-b411-6589b71bb50b`). I checked the recording offsets in saved drafts instead. All
1,585 selected GUI tests passed at `42104cee` (`35bbecf5-8c4b-4808-ab5f-e24377cc7c12`).

The cases include explicit sends, identical messages with different files, uploads finishing after an edit or session
switch, missing names, closed chats, forms and permission requests. I skipped the full workspace and live agents because
the change uses existing host messages and the tests control when each reply arrives.

On the final revision `d2290e2c`, all 231 supervisor tests in the selection passed
(`dca11410-b174-4290-a8e5-2363339249a6`) and all 1,585 selected GUI tests passed
(`54a9d691-a8c8-4c69-af72-4d7b2bf8b832`). No earlier run substitutes for these. Rust formatting for both packages,
Markdown formatting, diff whitespace, test delays, changelog format and instruction checks passed. The spec checker
reported zero errors and 370 warnings.

### Review gate

Opus High found cases where a late upload could miss the editor or hold a form back, and where replacing a session
warned about losing text for a draft with only files. I fixed those and checked the missing-file reminder in a narrow
pane. The spec review found missing links to the Replace and Restart to update rules, and imprecise wording about
recordings and file lifetime. I corrected them. Both follow-up reviewers verified the corrections. The wording review
led to two more edits, one to clarify the host's advice and one to identify missing files in the reminder. I checked
these locally against the reviewed behavior and reran the tests.
