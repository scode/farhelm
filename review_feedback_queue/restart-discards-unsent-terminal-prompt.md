# Restart throws away an instruction typed into an idle terminal agent but not sent

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user has written a long instruction in the input box of Claude or Codex and has not sent it. They decide to restart
the agent first, for instance to pick up an update, and press Restart. The agent is idle, so Farhelm asks nothing. The
conversation comes back with an empty input box, and scrolling up does not show the text. It has to be written again.

## Details

`asks` in `crates/gui/farhelm-gui/src/session_list/restart.rs` opens a question only while the agent reads as working,
and the host's check (`crates/farhelm-supervisor/src/service/core.rs:4114-4128`) follows the same rule. The hover text
says "restarting resumes this conversation". The new terminal is seeded with the old one's history only
(`crates/farhelm-terminal-emulator/src/snapshot/mod.rs:546`): whatever was on the visible screen, the input box
included, is dropped. I found nothing in the Restart path that looks for typed text. The chat view takes more care:
Restart is refused while a clear holds prompts, and waiting prompts are named afterwards (R-TK73X).

A small fix says in the hover text and the documentation that text not yet sent is lost. A better one asks when the user
has typed into the agent since its last turn ended, which Farhelm can tell from the input it forwards.

Confidence: likely. The unverified premise is that the agents do not restore an unsent draft when they resume. If they
do, the finding falls for those agents. To verify, type into each supported agent without sending, press Restart and
look at the input box. Suggested bucket: other, because it is one instruction and the user chose to restart.

R-ZHVGQ explains why an idle agent is restarted without a question. R-YHMHC says that losing a full-screen program's
final frame is accepted because it was never in the scrollback. Neither mentions text that the user typed. This came
from the whole-product user-experience review.
