# Nothing shows that a queued prompt can be taken back

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

While the agent waits for an approval you send three prompts, then see that the first is wrong. The rows show each
prompt's first line and "queued", and nothing to click. Escape takes back the newest one, but nothing in the app says
so. Even if you know it, you have to take back the third and the second before you reach the first, clearing the editor
each time, and then send them again. `/clear` is no way out: it is refused while prompts wait.

## Details

`local_rows` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:9079-9103`) draws held prompts as dim lines without a
control or hover help. `escape` (4217-4246) asks for the newest held prompt only, and only when the editor has no text,
files or uploads. The strip's key hint is drawn only while nothing is queued
(`crates/gui/farhelm-gui/src/direct_agent/view/prompt_strip.rs:663`), so it is never up when there is something to take
back.

The request to the host already names the prompt by its ID (`StopTarget::Queued`), so a "Take back" control on each row
needs no protocol change. A smaller fix is to show "Esc takes it back" beside the newest row.

Confidence: confirmed from source.

Suggested bucket: `other`. This agent takes prompts during a turn at once, so queues are short and mostly arise at a
start or a request.

Possible cover: `R-ATSYP` and `R-DBDAA` specify Escape on the newest prompt. Neither discusses how a user learns of it,
or older prompts.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.

## Follow-up

Show a keyboard-reachable Stop turn on the activity line throughout a running turn, with Escape in the help. Explain
beside queued prompts that Escape takes back the newest while Stop turn leaves the queue to run next. Include both
actions in Keyboard shortcuts. The
[Stop control finding](../../review_feedback_queue/running-turn-shows-no-stop-control.md) covers the missing control
outside forms.
