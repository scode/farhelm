# After /clear, Up no longer recalls the prompts sent before it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You send a carefully written prompt and the agent goes off in the wrong direction. You run `/clear` to start over and
press Up to get the prompt back and improve it. Nothing happens, or an old draft you had discarded appears. The
conversation that showed the prompt has gone from the screen too, so there is nothing to copy. You write it again from
memory.

## Details

`history_entries` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:4826-4833`) takes sent prompts from the conversation
on screen. Once the agent opens a new conversation, the host replaces that transcript, and every sent prompt leaves the
history at the same moment. `run_slash` (5300-5387) keeps nothing of it. The entries that survive are drafts that were
never sent and prompts that were handed back.

To verify: send a prompt, let the agent finish, run `/clear`, press Up. A fix is to carry the texts of the old
conversation's prompts into the kept history when the app sees its own `/clear` replace the transcript, or to keep the
session's sent prompts apart from the transcript.

`plans/queue/keep-typed-messages.md` records a maintainer decision that a `/clear` also removes the messages the agent
never read. That is about undelivered prompts. Prompts that were sent and answered are not mentioned, but whoever fixes
this should confirm that the decision doesn't extend to them.

Confidence: confirmed from source that Up cannot reach them.

Suggested bucket: `high`. Trying a request again in a fresh conversation is one of the main reasons to run `/clear`. For
short prompts it could be argued as `other`.

Possible cover: `R-BWGME` says that a fresh transcript carries no old conversation text. That governs the conversation,
not the app's prompt history. `R-F8PMQ` and `R-QHC43` are silent.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
