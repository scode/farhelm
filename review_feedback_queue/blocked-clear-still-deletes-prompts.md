# A /clear that can't run still deletes the queued prompts

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The agent asks for permission. Instead of answering you type two long follow-ups, which wait in the queue. Then you
decide to start over and run `/clear`. Farhelm answers that it discarded 2 waiting prompts and that the conversation
stays open because the agent is waiting for an answer. You did not get the fresh conversation, and both prompts are
gone. Up does not bring them back, although it brings back a draft cleared with Ctrl+C.

## Details

`AcpDriver::clear` (`crates/farhelm-supervisor/src/direct_agent/acp.rs:3097-3145`) first works out whether a new
conversation can start. If not, and prompts are waiting, it still takes the whole queue and reports success with the
reason added to the notice. Only an empty queue gives a plain refusal. The notice has counts alone (1428-1444), while
prompts dropped at an agent's end are at least quoted.

This agent takes prompts during an ordinary turn, so prompts wait mostly while a permission request or a form is open,
after a cancel, or during an earlier `/clear`. Those are the moments when `/clear` cannot start a conversation, so in
practice the discard nearly always comes without one. In the app, `history_entries`
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:4826-4858`) lists sent prompts, kept drafts, prompts the host still
holds and those on their way. A discarded prompt is in none of them.

Tests pin the behavior: `a_busy_clear_discards_without_ending_the_turn` in the supervisor's `direct_agent/acp/tests.rs`
and `clear_leaves_the_count_to_the_host` in the app's `direct_agent/tests.rs`.

A fix is either to refuse the whole command without touching the queue when no conversation can start, or to put the
discarded texts in the prompt history and say so. `efforts/direct-agent-slash-and-clear.md` says that the maintainer has
not decided whether `/clear` on a busy agent should leave the queue alone. An open planning branch,
`plans/chat-message-redesign`, proposes that. It is not on main.

Confidence: confirmed from source on both sides.

Suggested bucket: `highest`, with doubt. Written prompts are lost for good by an ordinary command that did not do what
was asked. The menu row does warn about the discard, though it is cut short, and a short prompt is soon typed again,
which would make it `high`.

Possible cover: `R-QHC43` in `CONTRACT/direct-agents.md` ("The discard still stands") and `R-BWGME` in the supervisor's
direct agent contract specify this. Neither gives a reason or calls it accepted.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
