# The /clear row is cut before it says that it ends the conversation

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You type `/` in a session with no prompts waiting. The first row, already highlighted, reads roughly `/clear` and
"Discard queued prompts and…". Nothing is queued, so it looks harmless, and you press Enter. The whole conversation is
replaced by an empty one. The full sentence appears only when the pointer rests on the row, which someone using the
keyboard never does.

## Details

The description is "Discard queued prompts and start a new conversation if idle"
(`crates/gui/farhelm-gui/src/direct_agent/slash.rs:240`). Command rows are cut at `COMMAND_TEXT_WIDTH` (192), which
works out at 275 px, while the row's text is 68 characters long. The comment beside the text says that the queue loss
was put first on purpose, so that it survives the cut. The larger consequence is what gets cut.

The test `the_clear_menu_warns_about_discard_before_the_cut` accepts any cut after "Discard queued prompts". The words
"if idle" are cut as well, and even in full they do not say that while the agent waits for an answer the prompts are
deleted and the conversation stays.

To verify: draw the menu with the real text system and read the row. A fix is a shorter text that names both effects
before the cut, for example "New conversation, drops queued prompts", or a second line for this row, with the test
requiring both facts.

Confidence: likely. The width, the text and the hover help are confirmed from source. The exact place of the cut was
computed from the constants.

Suggested bucket: `high`. It hides the main effect of the most destructive command in the menu, which is also the one
highlighted at first. A queued finding on that default is separate, since either fix would leave the other problem.

Possible cover: `R-QHC43` in `CONTRACT/direct-agents.md` says "The menu row warns about the discard", which covers the
queue only. The open planning branch `plans/chat-message-redesign` proposes new words for the row. It is not on main.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
