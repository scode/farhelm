# Nothing shows that a queued prompt can be taken back

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

While the agent waits for an approval you send three prompts, then see that the first is wrong. The rows show each
prompt's first line and "queued", and nothing to click. Escape takes back the newest one, but nothing in the app says
so. Even if you know it, you have to take back the third and the second before you reach the first, clearing the editor
each time, and then send them again. The one alternative you can see is `/clear`, which deletes them all.

## Details

`local_rows` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:9079-9103`) draws held prompts as dim lines without a
control or hover help. `escape` (4217-4246) asks for the newest held prompt only, and only when the editor has no text,
files or uploads. The strip's key hint is drawn only while nothing is queued
(`crates/gui/farhelm-gui/src/direct_agent/view/prompt_strip.rs:663`), so it is never up when there is something to take
back.

The request to the host already names the prompt by its ID (`RetractQueued { id }`, view.rs:4283), so a "Take back"
control on each row needs no protocol change. A smaller fix is to show "Esc takes it back" beside the newest row.

Confidence: confirmed from source.

Suggested bucket: `other`. This agent takes prompts during a turn at once, so queues are short and mostly arise at a
start or a request.

Possible cover: `R-ATSYP` and `R-DBDAA` specify Escape on the newest prompt. Neither discusses how a user learns of it,
or older prompts.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
