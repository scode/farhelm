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
