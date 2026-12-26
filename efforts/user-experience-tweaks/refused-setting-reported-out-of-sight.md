# A refused model or effort change is reported out of sight

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The agent has asked a question, and you have put its form away and scrolled up to read back. You type `/model`, get the
full list, pick a stronger model and press Enter. The editor empties. The host has refused, because the agent is waiting
for an answer, but that line was added at the end of the conversation, below what you are reading. You go on believing
that the stronger model is in use. The strip above the prompt still names the old one, if you look.

## Details

`run_slash` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:5355-5387`) empties the editor when the command leaves.
For `/clear` it also scrolls to the end, and for a setting it doesn't. The host refuses while a form waits or when the
choice is no longer offered (`crates/farhelm-supervisor/src/direct_agent/acp.rs:5285-5312`), and the agent can refuse
later (3834-3842). All of these arrive as ordinary lines in the conversation. A refused prompt, by contrast, returns to
the editor with a note beside it.

The app already knows that a form is waiting, yet the menu lists the choices anyway. A fix is to refuse there and keep
the draft, and to show a later refusal of a setting beside the editor, or at least to scroll to it.

Confidence: confirmed from source.

Suggested bucket: `other`. The reason is written down and the strip shows the truth.

Possible cover: `R-QHC43` in `CONTRACT/direct-agents.md` says that a model or effort change while a form waits is
"refused with that reason", and `R-51AQN` that the menu still lists the choices. Neither says where the user sees the
reason.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
