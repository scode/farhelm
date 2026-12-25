# The slash menu offers /model and /effort when the agent has neither

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You type `/` in a session whose current model takes no effort setting. The menu lists `/effort`, "Choose the agent's
reasoning effort", like any other command. You pick it and are told that this agent doesn't have an effort setting.
Nothing beforehand hinted at it.

## Details

`entries` (`crates/gui/farhelm-gui/src/direct_agent/slash.rs:364`) filters Farhelm's commands by name alone, and the
comment on the row type (about 325) says that they are listed whether or not the agent offers what they change. The
refusal comes only when the row is run (683-689).

A fix, once the agent is ready and has reported its settings, is to leave such a row out or to dim it with the reason in
its words. The refusal should stay for a name typed by hand.

Confidence: confirmed from source.

Suggested bucket: `other`, an annoyance with a clear message.

Possible cover: none. `R-QHC43` in `CONTRACT/direct-agents.md` and `R-51AQN` describe the menu and don't say that an
unusable command is listed on purpose.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
