### What this was about

Chat could refuse a prompt or file without explaining how to proceed. A queued prompt could look stuck while the agent
waited for permission. Long slash commands were hard to tell apart, and editing an answer could put new text at the
beginning or reject a pasted address because of a trailing space.

### Things you should know

A refused prompt now shows its approximate size and the limit. Cut the text and paste it as a file with ⌘+Shift+V on Mac
or Ctrl+Alt+V elsewhere. Dropping a file on a closed session explains why nothing was attached. A queued prompt says
when the main agent is waiting for permission. Answering can still leave it waiting for the current turn to finish.

Highlight an agent command to read up to eight lines. Hover for more, up to the height of the window. If moving the
highlight shifts a different command under the pointer, a click during that change cannot send it unseen.

Typing continues at the end of a reopened or suggested answer. Undo stops at the original answer. The editor keeps
spaces around pasted addresses, dates and timestamps, but Review and the agent get the trimmed value. Spaces alone count
as no answer in these fields. Free-form text keeps its spaces.

### Open questions and possible follow-ups

These six fixes leave six reports in Prompts and forms. I recommend one follow-up to verify how users discover that
Escape takes back the newest queued prompt when the editor is empty. Users can now see why a prompt is waiting, but the
new explanation does not tell them how to take it back. Check when Escape is available before adding a hint. The other
five reports concern failed upload wording, changing permissions, copying questions, telling batch steps apart and
reading withdrawn questions. They need separate verification on other screens or at different stages of the
conversation. Start with Escape because it affects the same queued messages we just tested. The existing editor already
scrolls long answers into view, so I see no need for another shared editing mechanism.

### PRs

- [#7438](https://github.com/scode/farhelm/pull/7438/changes) explains refused prompts, file drops and permission waits.
- [#7440](https://github.com/scode/farhelm/pull/7440/changes) expands highlighted commands and guards clicks when rows
  move.
- [#7447](https://github.com/scode/farhelm/pull/7447/changes) resumes answers at the end and trims formatted values.

### Checks run, reused and skipped

The recorded GUI run on `d5b0200d` had 1,293 passes and one failure. The new email test tried to submit before the
review frame was shown. I fixed the test and it passed alone on `1b9f0680`. I reused the other results because only that
test changed. Four screenshots changed to show the permission wait. After updating those references, the full comparison
passed on `dcd2b64c`, the same tree as `4fab19a9`.

After the wording review, all 24 size and attachment tests passed on `a77916fb`, the same tree as `ffe96f51`. The
shortcut fit at maximum zoom in a 320-pixel pane even for a 10 MiB prompt. Formatting, changelog, TODO, instruction,
spec and test-delay checks passed. I reused the screenshots because none show that warning, and GUI Clippy from
`1b9f0680` because only picture references and two strings changed. Strict Clippy stopped on a pre-existing large
protocol enum. The full GUI lint run showed the same warnings at the same locations as the base.

I skipped backend and shared editor tests because those implementations stayed unchanged. The form tests check the
submitted values and the position of the cursor before typing.

Recorded runs by ID prefix, with revisions above

- `9993abf2`, `57d61433` and `6da0041c` ran filtered `cargo nextest run --locked -p farhelm-gui --lib` for chat,
  questions and shortcuts, then the email test, then size and attachment warnings.
- `a6681433`, `8e3044ae` and `b659b672` ran `python3 scripts/check-gui-goldens.py` for comparison, update and
  verification.

### Review gate

Independent review caught a shortcut that could disappear for very large prompts. Both specification reviewers cleared
the complete stack at `4fab19a9`. The wording review flagged the shorthand in the size warning. I replaced it with plain
language and verified the wording and its test locally through `ffe96f51`. No behavior changed.

### Landing

The transcript changes on main and the permission wait changed the same paragraph. I kept the rules for thought previews
and empty or shortened tool results along with the explanation under queued prompts. Only a request from the main agent
can cause that explanation. I kept the session list changes to the outstanding issues and screenshot references too.

I clarified when a short menu leaves out its key hint and remaining line count. If a permission choice or a command that
restores permissions fits in full only without the hint, the disclosure takes priority. I also corrected a comment about
why a prompt can still wait after you answer. Neither edit changes what the user sees.

Both plans had full independent reviews after rebase. The session list and chat changes were also checked together
against main. Fresh reviewers checked the corrections across both plans and found no remaining issues. I rewrapped the
release notes for both plans. The landing edits introduced no new in-app wording, so the original wording reviews still
apply. I reused the GUI tests and screenshot checks after a change to how agents keep records. Both plan patches were
identical after rebasing.

The SSH worker was unavailable. I ran the following through `python3 scripts/record-test-run.py` on x86-64 Linux boats,
with four slots and no retries for nextest.

- `cargo nextest run --locked -p farhelm-helm -p farhelm-proto --lib` with
  `-E 'test(/^(aggregate|sessions|session_list|store|ui_channel)::/)'` passed 690 tests
  (956fb8c7-5983-4a33-b4d1-364a8b97cd0e) at 36875304. I reused this for title sorting because the later GUI and
  agent-record changes left the helm untouched.
- `cargo nextest run --locked -p farhelm-gui --lib` with
  `-E 'test(/^(session_list|session_pane|direct_agent|shortcuts|layers|prompt|components)::/)'` passed 3,414 of 3,415 at
  36875304 (607a6396-4c24-4246-9d0b-52fa2a7e2eaa). The test for returning to the fifth most recent chat still expected
  no Latest button after scrolling back. Running just that test reproduced the failure
  (c9e8ad8a-c18b-4141-a780-ea404a606b54). After correcting the expectation it passed alone
  (9d99df23-3f44-4383-a93b-ef29f5f4f30f). All 3,416 selected tests passed on the corrected stack at 17126314
  (af685b64-26a0-4f4f-a207-03905dd02280).
- `python3 scripts/check-gui-goldens.py --jobs 16` matched all 892 screenshots at 17126314
  (019ccb7f-6856-4ece-89c1-a3715cbefdf6).

`git diff --check`, `cargo fmt --all -- --check`, `dprint check` on changed Markdown, `scripts/check-test-sleeps.py`,
`scripts/check-agents-md.py`, `scripts/todo-picker.py check`, `releasing/check-changelog.py format` and
`scripts/spec-for check` passed. Two unrelated queued plans still cite an old heading. I skipped the full workspace and
on-demand CI because the risks here were list ordering, keyboard and pointer interaction, and chat layout.
