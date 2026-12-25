# Long agent command descriptions can't be read in the slash menu

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The agent offers a dozen commands with one-sentence descriptions. The menu shows "/review" and "Review the current
branch for…". You rest the pointer on the row to read on and get "Send this command to the agent as a prompt", the same
on every row. To find out what a command does you have to run it, which spends a turn. Long names that begin alike look
the same.

## Details

Each row draws the name and description as one line cut at `COMMAND_TEXT_WIDTH`, about 275 px
(`crates/gui/farhelm-gui/src/direct_agent/slash.rs:192` and 2456). The hover help for an agent's command is a fixed
sentence (2410). The rows for models and efforts just below it repeat the whole name and ID in their help, because the
row may have cut them (`R-95RYK`), so the need is recognized there. The full text of a command reaches only assistive
technology.

A fix is to put the whole name and description in the hover help, escaped as choices do it, and to show them for the row
highlighted from the keyboard too, for example by letting that row wrap.

Confidence: confirmed from source.

Suggested bucket: `other`.

Possible cover: `R-QHC43` in `CONTRACT/direct-agents.md` says that origin labels "stay visible even when long command
descriptions clip". It accepts the cut and doesn't say that the rest may be out of reach.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
