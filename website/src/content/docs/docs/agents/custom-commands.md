---
title: Custom commands
description: Run any command as a session, say whether it runs in YOLO mode, and opt into restart.
sidebar:
  order: 50
---

:::caution[Subject to change]

Custom commands are among the parts of Farhelm most likely to change from one release to the next: the details of how
they work, and what is and is not supported, may change.

:::

The session launcher's **Command** tab runs any command line as a session. Use it for an agent Farhelm does not know, or
for one it does know when you want to start it your own way: through a wrapper that needs a directory argument or a
different resume command, with flags the **Agent** tab does not offer, or from a different install. For a wrapper that
only needs to run Farhelm's agent command, use the [agent tab's wrapper prefix](/docs/agents/agent-wrappers/) instead.
What Farhelm can then do for a custom-command session depends on what you tell it, and the **Command** column of the
[support matrix](/docs/agents/) sums that up.

To make your own agent a reusable choice on the **Agent** tab, register a [custom agent](/docs/agents/custom-agents/).

The command and resume command run through Bash, with the environment your login shell provides. You can use
`~/bin/tool`, `$VARIABLE`, globs, pipes, redirection and compound commands as you would in a Bash script. Bash runs
without rereading ordinary login or interactive startup files. Ordinary aliases and unexported functions from your login
shell are not inherited. If your setup exports `BASH_ENV`, Bash reads that file; exported Bash functions are available
too. A missing command prints Bash's error in the session's terminal and leaves the session **Exited**, with code 127.

## The fields

- **Agent command**: the command line to run. Write `{cwd}` as a whole unquoted argument where the command wants the
  session's directory, and Farhelm fills it in at every launch and restart.
- **Runs in YOLO mode**: Select **Yes (YOLO)** or **No**. Declaring **Custom** or a registered custom agent sets **Yes
  (YOLO)** automatically. Guarded can approve actions automatically through a classifier, AI reviewer or sandbox, so no
  prompt by itself does not mean YOLO ([Permission modes](/docs/agents/#permission-modes)). Farhelm never reads the
  command to work out which; it takes your answer, and asks you to
  [confirm a YOLO launch](/docs/using/start-a-session/#confirm-a-yolo-launch) on hosts that ask. An agent cannot give
  this answer for you, so an agent cannot start a command at all on a host that asks before YOLO launches
  ([Approve what agents do](/docs/using/approve-agent-requests/#yolo-sessions-and-custom-commands)).
- **Agent type**, optional: the agent the command ends up running. Leave it at **None** for anything that is not one of
  the agents Farhelm knows or you have registered. Choose **Custom** to declare an unregistered agent that reports its
  own conversation. A command cannot declare the experimental
  [Antigravity (ACP)](/docs/agents/antigravity/#antigravity-acp): Farhelm talks to that agent through its protocol,
  which it cannot do with whatever a command line starts, so start it from the launcher's **Agent** tab instead.
- **Resume**, which appears once you declare an agent type, and the **Resume command** it reveals: how to start the
  command again on the same conversation, so the session can be restarted.

## Declaring the agent

Declaring the agent type gives the session what Farhelm does for that agent, as far as the agent allows: Claude's,
Codex's and Muse's reading of the screen, including showing when the agent waits for you (for Muse, only at its
directory-trust question), and conversation tracking for Claude, Codex, Muse, Goose, OMP, Pi,
[Grok Build 2.x](/docs/agents/grok/#setup) and [Antigravity](/docs/agents/antigravity/#set-up-restart). Grok and
Antigravity use the hook setup switch on their own Settings pages. Farhelm can't track
[OpenCode](/docs/agents/opencode/) conversations. A declared custom agent uses the
[custom-agent reporter](/docs/agents/custom-agents/contract/#3-reporting-the-active-conversation) and always counts as
YOLO. The command's declaration enables its reporter directly, even if the registered agent has reporting disabled.

A declared agent needs `{farhelm_args}` in the command, once, as a whole argument, where that agent's own arguments go.
Farhelm fills it in with the arguments that agent needs, including any arguments for conversation tracking. Your command
has to pass them on. For [Codex](/docs/agents/codex/#gotchas-and-quirks), they include `--no-daemon` even with
conversation tracking off. The `--no-daemon` flag keeps Codex's commands in the session's own environment. With
conversation tracking on, or on a host whose recipe or
[own settings](/docs/using/manage-hosts/#choose-credentials-for-an-ssh-host) select a Codex
[API endpoint](/docs/using/tensorlake-sandboxes/#agent-api-endpoints), they also include `--profile`, naming the
[profile Farhelm writes for the launch](/docs/agents/codex/#the-profile-farhelm-writes) that carries those settings.
Before such a launch Farhelm asks Codex which configuration directory it will read, so the profile lands there. It does
not read your command for that, so it asks plain `codex` from the session's `PATH`: a `codex` wrapper script on your
`PATH` that sets `CODEX_HOME` is followed, but `CODEX_HOME=…` written into the command itself is not, and Codex then
starts without the profile's settings. If there is no `codex` on that `PATH`, or it does not answer, the session does
not start and shows error, even when your command runs Codex under another name. Codex refuses a second profile, so a
Codex command that passes its own `-p` or `--profile` fails to start whenever Farhelm adds one; Farhelm does not read
your command to warn you first. [Agent wrappers](/docs/agents/agent-wrappers/) shows how to write a wrapper that passes
Farhelm's arguments on. For **Custom** or a registered custom agent, keep the placeholder in the command. It expands to
zero arguments.

With **Agent type** set to [OpenCode](/docs/agents/opencode/#commands-opencode-runs), `opencode {farhelm_args}` becomes
`opencode --standalone` on an updated host. This keeps OpenCode's commands in your session even with hooks off. Put the
placeholder before any `--` and leave out `--server`, which OpenCode refuses with `--standalone`. With **Agent type**
set to **None**, Farhelm adds no flag, even if the command starts with `opencode`.

Leave the placeholders unquoted and separate from other text: `{cwd}`, rather than `"{cwd}"` or `--dir={cwd}`. Farhelm
quotes the value for you, so a directory or conversation containing spaces stays one argument and cannot turn into
another shell command.

## Making it restartable

A command can be restarted only when it declares an agent Farhelm can track, ticks **Resume**, and has a resume command
with `{conversation}` and `{farhelm_args}` in it, each once, as a whole argument. Farhelm puts the tracked conversation
where `{conversation}` stands. Without all of that, **Restart** stays greyed out and replace is how you start over.

The resume command is usually the start command plus the agent's own way of picking a conversation:

| Agent       | Resume command, after your start command's options                                                                                     |
| ----------- | -------------------------------------------------------------------------------------------------------------------------------------- |
| Claude      | `--resume {conversation} {farhelm_args}`                                                                                               |
| Antigravity | `--conversation {conversation} {farhelm_args}`                                                                                         |
| Codex, Muse | `resume {conversation} {farhelm_args}`                                                                                                 |
| Goose       | `--resume --session-id {conversation} {farhelm_args}`, on `goose session`                                                              |
| OMP, Grok   | `--resume {conversation} {farhelm_args}`                                                                                               |
| Pi          | `--session {conversation} {farhelm_args}`                                                                                              |
| Custom      | `--resume {conversation} {farhelm_args}`, for a program that follows the [custom agent contract](/docs/agents/custom-agents/contract/) |

So `claude --model sonnet {farhelm_args}` resumes as `claude --model sonnet --resume {conversation} {farhelm_args}`.
**Runs in YOLO mode** applies to the resume command too, including fixed **Yes (YOLO)** for custom declarations.

For [Grok Build 2.x](/docs/agents/grok/#launching), you're responsible for running the unified CLI. Farhelm doesn't run
your command to check its version. Give Grok itself `--no-leader` before any `--` on both commands. For example, to use
auto-review, start with `grok --no-leader --permission-mode auto {farhelm_args}` and resume with
`grok --no-leader --permission-mode auto --resume {conversation} {farhelm_args}`.

## Opening links

Commands in remote sessions can open links in your browser when they open them through the `BROWSER` environment
variable, as most programs do. A `BROWSER` you set yourself wins; see
[Open links from a remote session](/docs/using/approve-agent-requests/#open-links-from-a-remote-session) for approvals
and the limitations of remote login callbacks. A command can ask explicitly with `farhelm agent open-url -- <url>`.

## Reusing a command

Save a command and its fields as a [launch template](/docs/using/launch-templates/) to start it again without typing it,
or choose **Clone** on a session started from it. If you declared [Cursor](/docs/agents/cursor/#start-another-session)
or [Grok (old)](/docs/agents/grok/#existing-grok-sessions) in an earlier release, change or clear the declaration before
launching again. Farhelm keeps the command text you wrote.
