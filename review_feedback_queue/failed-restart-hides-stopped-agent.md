# A Restart that fails halfway does not say that the agent was stopped

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user presses Restart on a heavily loaded machine, or one whose disk fills up at that moment. Farhelm stops the old
agent and then cannot start the new one. The session shows something like "Restart: relaunching session 3f2c… in a new
terminal host: the terminal host did not start". A "host" is a machine everywhere else in Farhelm. The message does not
say that the agent has been stopped, that the conversation is kept, or that pressing Restart again is the way on. Other
refused Restarts change nothing, so the user may believe that the old agent is still working. The session's status then
reads "stopped by user", although the user asked for a restart.

## Details

All in `crates/farhelm-supervisor/src/service/core/`. Errors after the old agent was stopped that do not say so:

- Terminal agents: "publishing this restart's launch spec" (`host_restart.rs`, about 300), "relaunching session {} in a
  new terminal host" (783-789), and "opening a new launch generation for this restart" (`../core.rs`, about
  14087-14118).
- The chat view's agents: "opening a new launch generation for this restart" (`direct_agents.rs`, about 3671), the
  changed offer (3673-3678: "nothing was relaunched"), and "starting the restarted agent's host" (3862).

Good wording is already nearby: "the agent's processes were stopped, but …; try again" (`direct_agents.rs`, about 3646)
and "this session's agent, now stopped, was not restarted; restart it again once Farhelm is running" (`restart_seed` in
`host_restart.rs`). The texts reach the app unchanged. Through Restart with, the launcher shows "Restart error." in
front of them. If the user had moved on, a notice says "Session didn't start" and does not say which session, or that
its agent was stopped (`crates/gui/farhelm-gui/src/notices.rs:71-75`).

A fix starts every failure after the stop with one sentence: "The agent was stopped, but the new one could not be
started (<cause>). Its conversation is kept. Try Restart again." Recording an outcome that names the failed restart
would let the session explain itself later, also when the reply is lost.
`crates/farhelm/tests/e2e/host_relaunches.rs:633-659` and 745-748 pin the present wording and the "stopped by user"
status.

Confidence: confirmed from source, not observed running. How often a start fails after the stop is not known. A disk
that is already full is caught before the stop. Suggested bucket: other, because it is uncommon and Restart can be
pressed again.

The plan `failed-restart-keeps-conversation.md` works on the same path but changes the words only for an undo that could
not be saved. R-KZ016 keeps the previous terminal with its agent stopped and R-DCCV6 accepts failures from a full disk.
Neither covers the message, and R-0GZCQ asks for an actionable one. A start that times out usually never reports its
reason at all: see `late-restart-launch-failure-only-logged.md`. This came from the whole-product user-experience
review.
