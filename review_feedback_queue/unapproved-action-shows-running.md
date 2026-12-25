# An action still waiting for approval is listed as running

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The agent asks to change a file. Before you answer you open its work to see what led up to it, and find
`edit src/main.rs +3 -1 · running 0:45` with a running mark. It looks as if the edit had started without your
permission. If you answer after four minutes, the finished row says the edit took four minutes. The approval above the
prompt is right, so the two disagree on one screen.

## Details

When a request concerns a step the conversation hasn't seen, and brings a diff or paths, the host starts that step's row
right away (`crates/farhelm-supervisor/src/direct_agent/acp.rs:4186-4204`) and dates it (`start_tool`, 4690-4712). A
step the agent announced before asking has a row too. The app calls every step without an outcome `running` and gives it
a live clock (`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2310-2340` and `tool_stat`, 2499-2538). Nothing
connects a waiting request with its step's row, although the request can carry the step's ID.

Verify with a request that carries a diff for a new step. Fix: say `waiting for you` on that row and start its clock at
the answer.

Suggested bucket: `other`. The approval states the real situation, and the row is inside work that starts closed.
Confidence: confirmed from source for steps announced first and for requests with content or paths. Not verified: which
of these Antigravity sends.

Possible cover: R-3WY57 says to measure each tool "from its first start to its first finish" and doesn't mention a wait
for approval.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
