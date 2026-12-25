# An agent's Stop card does not say whether the session is working or how many tabs will close

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent asks to stop another session. The card shows that session's title, ID and host under the heading "Stop a
session's agent and close its terminal tabs". The user believes that the session is idle and presses Allow. Its agent
was in the middle of a task, or a terminal tab was running a build or a server, and both are ended. The heading is the
same when there are no tabs and the agent has already finished, so the user learns to read nothing into it.

The app's own Stop question does count: "Stop the agent and close 3 terminal tabs?".

## Details

Bucket: `high`. Running work ends and cannot be brought back, by a press the user makes without the facts. It could be
argued into `highest` for that reason. It is not put there because the card does say that the agent stops and its tabs
close, and the user can look at the session first.

For Stop the card shows only the session (`crates/gui/farhelm-gui/src/approvals/model.rs:563`), because
`ApprovalAction::Stop` carries only the target. The helm reads the session's information to build the request
(`crates/farhelm-helm/src/agent_requests.rs:617-679`, `describe_stop_target`). After the Allow it stops the session with
every guard off, so tabs opened while the card waited are closed too. The app's own question counts the tabs. If the
session had none when the user pressed Stop, it refuses to close one that has opened since
(`crates/gui/farhelm-gui/src/session_list/stop.rs:68-74` and `119-130`).

A fix sends the target's state and tab count and shows them, such as "Now: working" and "Closes 3 terminal tabs". The
state can change while the card waits, so the card should follow it, or the stop should be refused when it closes more
than the card said.

Confidence: confirmed from source.

Coverage: `R-1K60C` says that an approved stop closes all tabs and that the heading names both. A planned change to that
rule in `plans/queue/accept-six-edge-cases.md` would add "It shows no status and no particular run, and that is what
happens", which describes the missing state without mentioning the tab count. Triage should settle this together with
`agent-stop-approval-ends-newer-run.md`, which is about a different run being stopped.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
