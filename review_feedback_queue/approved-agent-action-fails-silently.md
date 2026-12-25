# When an action the user just allowed fails, the window shows nothing

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent asks to start a session, or to open its page through a tunnel. The user presses Allow and the card goes away.
Then the action fails: the folder does not exist, the host dropped its connection, the browser could not be started. No
session or page appears, and the window says nothing. The user believes that it worked, or waits. The reason went to the
agent's command. If that command had already reached its own time limit, nobody is told at all.

## Details

Bucket: `high`. The user's own press fails silently, on ordinary causes such as a wrong folder. Nothing is lost.

The helm confirms the answer as soon as the waiting request takes it, before the action runs
(`crates/farhelm-helm/src/approvals.rs:580-600`). The later error goes to the asking command only (`outcome_of`,
`crates/farhelm-helm/src/agent_requests.rs:1026`; for links `crates/farhelm-helm/src/browser.rs:157-168`). In the
window, `settle` (`crates/gui/farhelm-gui/src/approvals/answers.rs:196-214`) reacts only when the answer itself is
refused. An approval still acts after its command was killed (`R-HFCDH`), and then no one receives the error.

Three routes already do better. The Add host dialog shows its own error, a new sandbox or container shows its progress
on the host, and an agent's Delete puts its warnings in the notices bell because "the agent may say nothing"
(`agent_requests.rs:3099-3113`). The same tunnel failing after a click in the terminal does show a notice.

A fix posts a dismissible notice or a bell entry when an action that the user allowed on a card ends in a refusal,
naming the action, the asking session and the reason. The command should still be told.

Confidence: confirmed from source.

Coverage: `R-14Z7Z` and `R-WD0ER` send failures of an allowed link to the asking command "rather than in the desktop
session notice", without a reason, so a fix for links has to change them. `R-0GZCQ` (every failed operation surfaces an
error in the client) and `R-97RYH` (an action the user started reports its outcome) ask for the opposite. `R-23SV0`
covers only refusals before approval.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
