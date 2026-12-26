## What this was about

A host could refuse a large upload and tell Farhelm exactly why, only for the app to report a lost connection. The helm
now keeps reading and discarding incoming data long enough to deliver the answer. The app stops sending when it gets the
answer. A folder dropped alongside files gets a refusal that speaks only about that folder.

When Farhelm shows an uploaded path because it can't type it into the terminal, the path used to disappear on the next
upload. It now stays through uploads, session switches and window resets until you dismiss it or the session is gone.
Copy puts the original path on the clipboard. If you scroll the focused Copy button out of view, Enter or Space brings
it back. Press again to copy. Dragging from the message text still selects terminal text.

A file copy cut short partway used to blame the connection to the helm. It now says the file couldn't be read to the end
and suggests retrying. Leaving a session could silently cancel a copy. Now you get a red notice naming the file and the
session when titled. A failure out of view reports its reason. Successful background downloads use a neutral banner. If
the file was saved but couldn't be opened as requested, the banner stays red.

## Things you should know

- On a Mac, Farhelm used to refuse downloads on drives that support hard links but keep the quarantine flag in a
  companion file. It now reserves the name with a marked empty file and replaces it with the complete file. As agreed
  during planning, this extends a short overwrite window to shared drives. Another program that writes to that exact
  name without checking can lose its file. A crash can leave an empty file.
- If the drive drops the flag during replacement, the contents are briefly available unmarked. Farhelm checks again and
  removes the file if it can't confirm the flag. A crash or force-quit before removal can leave an unmarked file. If
  removal fails, the error names the file and warns against opening it. Normal Quit waits.
- Dismiss clears all displayed messages, including paths you haven't copied. It leaves an upload in progress alone.
  Paths live only in the running app. The plan called for Copy and left inserting paths out of scope.
- A chat still working in the background can finish a copy while the app keeps the chat open. If the chat closes first,
  the copy is cancelled. A newer copy in Farhelm wins. Farhelm can't track copies in other apps. A window reset has its
  own notice. Quit stays silent.
- The message retention plan landed while this stack was open. At delivery, the landing monitor still needs to combine
  its chat history edits with the background copy lifetime in the same rule (R-CZFGC).

## Open questions and possible follow-ups

- The plan deliberately leaves double-clicks on Dismiss alone. The second click can land on the terminal, select a word
  and replace a path you just copied. Preventing that would change how fresh input is handled.
- Configuration import can still lose an early refusal. It uses a different transfer path outside this plan. Checks
  before the upload route, such as the credential check, can also still look like a lost connection. This work covers
  refusals from the upload route and host.
- A real Mac check on SMB and NFS would establish which drives keep the quarantine flag through replacement. The Linux
  tests simulate those operations.

## Pull requests

- [#6785](https://github.com/scode/farhelm/pull/6785/changes) saves Mac downloads on drives with companion files.
- [#6794](https://github.com/scode/farhelm/pull/6794/changes) reports upload refusals and cut-short reads.
- [#6803](https://github.com/scode/farhelm/pull/6803/changes) distinguishes successful downloads and reports interrupted
  copies.
- [#6806](https://github.com/scode/farhelm/pull/6806/changes) keeps uploaded paths and adds Copy and Dismiss.

## Checks run, reused and skipped

Ran the following selections with `cargo nextest run --locked` through the test recorder on Linux, four slots and zero
retries. Kept both failed test runs and their narrow reruns.

- Shared file handling and helm downloads passed 57 tests at `2f1da11d` (`41dc7fd7-6c6c-4a37-8331-75e7d9f923c8`). After
  tightening the mark check and cleanup errors, all 24 download tests passed at `5a739972`
  (`3e1692c8-7947-4715-b2ac-c6ecfff6375d`). Reused those results because later PRs leave publication alone.
- Helm uploads, client transfers and the real helm integration selection passed 52 tests at `4bbd9212`
  (`d3d742f3-a02c-44df-a358-d7c339c14556`) and again at `63023648` after strengthening the idle timeout test
  (`53040893-5367-48c8-be0e-b55e9e0edd92`). The real upload route got 20 refusals before any data and 20 partway through
  a 2 GiB request over loopback with a scripted supervisor. Separate client tests checked that sending stopped. All 90
  GUI file and settings transfer tests passed at `bde1c09b` (`1e1e9a9b-42a5-496d-842e-f01fc43b760c`). Later changes
  leave the upload route, client and settings transfer alone.
- At `3f548a15`, 1,371 of 1,372 selected GUI tests passed (`7dbdb6ee-3a54-4510-a431-52ac89eb740d`). The new background
  chat test checked for cancellation before the view had finished closing. After letting that finish, the exact test
  passed at `e1b6ca2a` (`9326089e-484a-43b0-ab93-3b44150a2f20`). A reset and banner run stopped before producing
  evidence. The retry passed all 32 tests at `9d14e084` (`9bd666ec-d9ed-4d71-bc71-e2f6b12bee4d`).
- Ran the full `scripts/check-gui-goldens.py --update` at `e1b6ca2a` (`e7fa99f1-fa0e-4195-abf8-66f6eb0846ad`). Inspected
  and published the two changed download scenes, one per theme.
- At `d332ab61`, 1,672 of 1,673 selected GUI tests passed (`1fb9fd97-3b9e-4bf5-951f-fd43ea6a2d52`). The keyboard test
  tried to drop a file without moving the pointer back onto the strip. With that fixed, the exact test passed
  (`9afe927e-a559-4d05-9d8e-357f8dd22e07`). All 1,675 selected tests for terminals, chats, attachments, file links,
  notices, banners and themes passed at `e4e72e69` (`dfb5e090-84ae-43b3-a343-0da3f0b96805`).
- Ran `cargo clippy --locked --all-targets -- -D warnings` for common, helm, helm client and GUI at `e4e72e69`. Passed
  with existing manifest warnings. Formatting, test delays, instruction links, spec, TODO and changelog checks passed
  with existing instruction and spec warnings.
- Skipped the full workspace suite. The selections cover the changed transfer paths and their interaction with the
  desktop. Mac-specific filesystem operations used test doubles because no Mac with SMB or NFS was available.
- The full screenshot comparison passed at `7814f46b` (`b3731c43-608e-49bf-a013-d00e76a37904`). Reused it and the GUI
  selection for unchanged rendering and interactions. The later keyboard change has its own regression test. It
  reproduced a hidden Copy overwriting the clipboard at `89360c95` (`115272cd-9800-4385-aaa7-9eef4c1c83c2`) and passed
  with the fix at `305ca0fc` (`f43f443e-fa47-427b-ad56-33c4a6f41d79`). Clippy passed there too.
- After the wording changes, all 24 download tests passed at `a67fcee1`, the same tree as `247db108`
  (`d9afb5a7-c658-49eb-97d8-38727e7195ee`). I checked the Mac-only expected error against the code by inspection. Reused
  Clippy because only error strings and one expected string changed.

## Review gate

Each PR received a separate Opus High review. I addressed the findings, including cleanup errors, the upload timeout
test, reset coverage and scrolling over Dismiss. Some code reviewers read only part of the specs. The independent spec
reviews covered the full assigned rules. The whole-stack review found that a focused Copy could still write after
scrolling out of view and that the reset description assumed one callback order. I fixed both and a fresh delta review
verified them at `d4c7dab5`. Gemini 4 Neon High reviewed the wording. I applied all four suggestions to the Mac download
errors, including how to report a failed removal, and verified those text changes locally at `247db108`.

### Landing

#### What else landed

Five plans landed together in this round, this one third. The others are:

- `container-host-and-lifecycle-follow-ups` (#6788, #6795, #6798 and #6808)
- `config-transfer-follow-ups` (#6780, #6793 and #6804)
- `template-validation-and-stacking` (#6801, #6807 and #6810)
- `atomic-template-rename` (#6805 and #6809)

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `keep-typed-messages` (#6763, #6766, #6769, #6770, #6771 and #6773), the move of many review findings into the user
  experience effort (#6796), and a note about an unreliable test (#6799).
- `host-setup-update-and-uninstall-follow-ups` (#6778, #6779, #6789, #6790, #6791 and #6792),
  `credential-delivery-follow-ups` (#6775, #6781, #6786 and #6787) and `tailscale-short-name-scoping` (#6782).
- `ignore-remote-shell-startup-banners` (#6776, #6784, #6797 and #6800) and `tensorlake-snapshot-and-setup-follow-ups`
  (#6777, #6783 and #6802).

Two of those touch this plan. The plan on typed messages changed what a chat keeps when you leave it, which is written
in the same rule as this plan's background copy. The landing joined them. The plan on exporting and importing the
configuration, in this round, shares some transfer code. An export that is cut short still reports a lost connection, as
before. Only copying a file's contents got the new message.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read the five plans against each other and against what main gained. They found no bug and nothing that
needs a decision from you.

The landing changed no code of this plan. It did four small things:

- The rule on downloads said that a file whose Mac download mark can't be confirmed is removed. It now also says what
  the app already did if the removal fails: the file stays, and the error names it and says not to open it (#6785). You
  had confirmed this rule. The landing changed its text only, to say what this plan's code does.
- The rule on what a chat keeps in the background joins this plan's copies with the unsent messages from main (#6803).
- Three review findings that this plan closes had moved into the user experience effort, so they are removed there
  (#6794 and #6806). In TODO.md only this plan's own entries are gone.
- The list of reference pictures keeps this plan's new pictures and main's (#6803).

Three fresh reviewers then checked the fixes of all five plans together. Two found nothing to fix. The third found that
the summary of this plan's rule on downloads didn't mention a failed removal, although its details now did. The summary
now says that the file can then stay unmarked for good. Nobody reviewed that last correction.

#### What changed in the report

- The report says that the landing still has to combine the rule on chat history with the background copy. That is done.
- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PRs are no longer drafts.
- The rest still holds.

#### Leftovers

From the report:

- The second click of a double-click on **Dismiss** can select a word in the terminal and replace a path you just
  copied. The plan itself left this out, because preventing it would change how all fresh input is handled. Nothing
  tracks it.
- Importing a configuration can still show a lost connection instead of an early refusal, and so can an upload that is
  refused before it reaches the upload code, for example because the app's login is no longer valid. The plan itself
  left both out: an import uses a different transfer, and the second is not a refusal by the host. Nothing tracks them.
- Nobody has tried a network drive on a real Mac, because the executor had no Mac. If such a drive loses the download
  mark, Farhelm removes the file and the download fails. The draft release notes say so.

The landing leaves nothing else.

#### Checks

Checks run now, on the five plans of this round together. What lands is the content of commit 894dab9f. Merging gives
the commits new ids. Some of the large runs are from commits a little before it:

- ce57921b is the version the reviewers read. After it, the landing changed when **Export configuration…** clears an
  earlier result, with a new test, restored one comment in the code, and changed rules, a review finding and a list of
  tests.
- bad55d0a has all of that. After it, only the summary of the rule on downloads changed.

On the test worker (Linux on arm64):

- On bad55d0a: all unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6472 passed, 19 are
  ignored by design (run 332b00fd-6b63-436e-9c5e-344cc0eb43d5).
  `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings` passed. Both had also passed on
  ce57921b, with 6471 tests (run 49d8d118-7256-4700-9673-928c25fe63b6).
- On ce57921b: the two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49
  tests in the first, 48 passed, and the one that pastes is always skipped on Linux (run
  239b24f9-71aa-4659-92ac-4122a92894c6). Every step of the second passed (run 7fc93a52-f223-4764-9d0a-ada3dc614548).
  Neither exports a configuration, so the later change doesn't affect them.

On two rented cloud machines (Linux on x86_64):

- On 894dab9f: all tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`; 7928 passed,
  180 are ignored by design (run 722e4c5f-7d41-4afa-a8fe-7f93f7578e60). One of those that passed checked nothing,
  because it needs zsh and the machine had none. Two earlier attempts ended before any test started. One ran out of
  memory while compiling, and the other had a wrong option.
- On 894dab9f: the app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  a5fb3598-3590-4fa1-bce2-5a0c350b9dc8). They had also matched on ce57921b (run 5657fe06-489f-4cfd-8f4b-bbd7b169edc8).
- The tests of the export and import page, `cargo nextest run --locked -p farhelm-gui --lib` with a filter, while the
  landing fixed it: 67 passed with the fix (run 7f73a549-6a65-44d0-882b-0164fe7870fd), and the new test failed without
  it, as it should (runs 2996207b-afba-4dd7-901a-1b74d0d46cc1 and e174b114-296b-4b8f-94e6-a372500ce768). In an earlier
  run with the fix, the new test failed because the test itself scrolled too far (run
  c2e28f8d-976e-435e-9d7b-d653741e9993).

On the development machine:

- On 894dab9f, `python3 -B scripts/spec-for check` passed (0 errors).
- On bad55d0a, these passed: `python3 -B scripts/spec-for check` at each of the round's 16 commits,
  `python3 -B scripts/test-gui-agent.py` (98 tests of the tool with which agents drive the app, run
  f7ffd507-dc0b-4bcc-86cb-8d4c902fc162), `cargo fmt --all --check`, `python3 -B scripts/check-gui-lints.py`,
  `python3 scripts/check-crate-layering.py`, `python3 scripts/check-agents-md.py`,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`, `dprint check` (Markdown
  formatting) on the changed files, and `python -B scripts/check-test-sleeps.py` with the isolated interpreter.

Skipped:

- A Mac, a real network drive and a real remote container host. The tests use stand-ins for all of them.
- The project's own on-demand CI. Landing does not require it.
