---
kind: changed
---

In Antigravity (ACP) sessions, one line right above the prompt editor shows what the agent is doing, how far it has got
through its plan and how long the turn has taken, such as `Working (1m 5s) · run cargo test (38s) · plan 3/7`. The
second time is how long that command has been running, and appears once it exceeds five seconds. In a narrow pane the
line shortens to fit, first dropping the word Working and then the command's time. A spinner on that line starts as soon
as you send a prompt to an idle agent and keeps moving until the turn ends, even while nothing new arrives. A steady
mark takes its place while the agent waits for your answer. Between turns, when nothing waits for you, there is no such
line, and the separate `Agent ready` line is gone. A request for your answer shows there even when no turn is running.
If the connection stops and won't come back by itself, the line says so and its counts stop.
