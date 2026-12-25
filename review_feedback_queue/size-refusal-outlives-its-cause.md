# "Too long" and queue warnings stay after the cause is gone

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm says "This prompt is too long to send. Shorten it and try again." You cut it to one line, or clear it with
Ctrl+C, and the warning still stands above the short or empty editor. Likewise, after "Queued prompts exceed the size
limit" you answer the waiting request and the queue empties, but the amber line is still there, so you go on waiting.
The only way to find out is to press Enter again.

## Details

The comment on `ViewRefusal` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:1140-1145`) says that such a refusal
stays until a prompt is sent, a command runs or another refusal replaces it. `composer_changed` (4960-4990) clears the
separate refusal of a `/clear` on an edit and leaves this one. Ctrl+C (`interrupt`, 4294-4323) and a change to the queue
leave it too.

A fix is to drop the too-long refusal at the next edit, and the two queue refusals at an edit or once the queue would
take the prompt.

Confidence: confirmed from source.

Suggested bucket: `other`, a stale message with nothing lost.

Possible cover: none. Only the code comment states the lifetime.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
