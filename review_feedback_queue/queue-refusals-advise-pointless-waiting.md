# Queue-full refusals say to wait when the queue waits for the user

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The agent is waiting for you to approve a command. You send a few prompts with long pasted logs, which wait in the
queue. The next one is refused with "Queued prompts exceed the size limit. Try again once the current turn finishes."
You wait, but the turn can't finish until you answer the request above. The refusal for too many waiting prompts gives
the same kind of advice: "Wait for some to finish and try again."

## Details

The two sentences are fixed (`crates/gui/farhelm-gui/src/direct_agent/view.rs:917-924`) and chosen in
`queue_would_refuse` (3870-3905), which knows only that the queue's bounds of 16 prompts and 128 KiB would be passed.
Antigravity (Farhelm) takes prompts during an ordinary turn (`R-7SXR6` in `CONTRACT/harness-antigravity.md`), so its
prompts wait only while the agent starts, while a request waits, after a cancel, or during a `/clear`. The advice is
therefore wrong in the main case. The size refusal names no limit either.

A fix is to word the refusal by what the prompts wait for: answer the request above first, or try again once the agent
has started.

Confidence: confirmed from source.

Suggested bucket: `other`. It takes 16 waiting prompts or several very large ones, and the draft is kept.

Possible cover: `R-ATSYP` in `CONTRACT/direct-agents.md` says that the app keeps the draft "and says why". It doesn't
accept wrong advice.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
