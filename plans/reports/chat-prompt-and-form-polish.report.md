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
