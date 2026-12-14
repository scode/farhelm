---
title: Codex
description: "What is specific to running Codex under Farhelm."
sidebar:
  order: 10
---

The [support matrix](/docs/agents/) is the main reference for what Farhelm does with Codex. This page only adds what is
specific to Codex.

## Gotchas and quirks

- Farhelm passes `--no-daemon` so Codex runs its commands with your session's own environment and processes, even when
  its conversation hook is off. It no longer shows Codex's "Running without the shared background server" warning. This
  needs Codex 0.156.0 or later. A custom Codex command that puts `{farhelm_args}` after `exec`, passes `--remote`, or
  runs `codex agents` or `codex queue` fails because those commands cannot take this flag. Sessions started before
  Farhelm 0.22 from a typed command or a Farhelm profile (a feature since removed) retain their old behavior; recreating
  one through **Replace with** gives it the current launch arguments.
- For new [Guarded](/docs/agents/#permission-modes) sessions, Farhelm passes `--approve-for-me`, which asks Codex to
  [review approval requests for you](https://developers.openai.com/codex/agent-approvals-security/#automatic-approval-reviews)
  in its workspace sandbox. Codex applies that flag only to the conversation the launch opens or resumes, so Farhelm
  also puts the same settings (on-request approvals, the workspace-write sandbox and Codex's automatic reviewer) in the
  launch's [profile](#the-profile-farhelm-writes). That keeps a conversation you start later with `/new` or `/clear`
  Guarded too, unless a trusted project's own Codex settings override the profile. Guarded overrides a personal
  preference for manual review. Reviews can use extra model calls. Codex can still refuse or ask you, and managed
  settings can restrict who reviews requests. Earlier releases passed `-a on-request -s workspace-write` instead, plus
  `-c approvals_reviewer="auto_review"` from 0.47.0-rc.6.
- Plain [Restart and Replace](/docs/using/stop-restart-resume/) keep the saved commands, so a session started by an
  earlier release keeps its old flags. Its profile still carries Guarded's settings, though, so a Guarded session
  started before 0.47.0-rc.6 gets Codex's automatic reviewer from its next Restart or Replace: actions Codex used to ask
  you about can then be approved by the reviewer. Hover over the session's shield and check **Launched with**. To use
  the current Guarded flag and keep your conversation, choose **Restart with…**, select **Guarded** and enter the
  conversation ID under **More options**. To start fresh, choose **Replace with…** and select **Guarded**.
- **Custom** permission flags for Codex cannot include `-p` or `--profile`, in any spelling, before a bare `--`. Farhelm
  passes its own `--profile` (see [The profile Farhelm writes](#the-profile-farhelm-writes)), and Codex refuses a second
  one, so the launcher refuses yours. A session saved with such flags by an earlier release fails at its next start
  whenever Farhelm passes its own profile; remove them in **Restart with…** or **Replace with…**.
- Codex shows `⚠ --dangerously-bypass-hook-trust is enabled` above its composer in sessions Farhelm launches with its
  conversation hook, the hook that lets **Restart** resume the conversation you were in. The same bypass also lets your
  own Codex hooks, including a trusted workspace's, run without Codex's review. Turning it off means those Codex
  sessions can't be restarted. Read [what the warning means](/docs/how-it-works/agent-hook-injection/#what-you-will-see)
  and [how to turn it off](/docs/how-it-works/agent-hook-injection/#turning-it-off).
- **Restart** becomes available only after you submit your first prompt. A Codex session you never prompted cannot be
  restarted; replace it instead.
- On local hosts, SSH hosts and persistent hosts you create with **Add host**, **Answer Codex's folder-trust question**
  under **Settings → Agents → Codex** skips the question. The switch applies in any directory. Farhelm puts the trust in
  the launch's [profile](#the-profile-farhelm-writes) and leaves your own Codex configuration unchanged. See
  [workspace trust](/docs/using/start-a-session/#workspace-trust) for when the switch and the note above the terminal
  apply.
- **Restart** resumes the conversation Farhelm last learned of. After `/clear`, Farhelm learns of the new conversation
  when you send your next prompt, and restart can resume it once Codex has finished that reply. Restarting before you
  send that prompt can bring back the earlier conversation.
- If you start Codex through a [wrapper prefix](/docs/agents/agent-wrappers/) or a
  [custom command](/docs/agents/custom-commands/), Farhelm can follow its conversation even when the launcher stays
  running as Codex's parent or the executable has been renamed. Forward Farhelm's arguments and environment. A wrapper
  prefix may point `CODEX_HOME` elsewhere; a custom command should not do that in its own text
  ([why](#the-profile-farhelm-writes)). Put the launcher in the resume command too for a custom command, so **Restart**
  goes through it. Farhelm includes a prefix in the resume command itself.
- On a remote host, Codex's browser sign-in reports that it opened the link before you answer the card, so it cannot
  tell when you deny it. A sign-in that redirects back to `localhost` on the host still cannot finish from your browser.

## The profile Farhelm writes

Codex has deprecated the `-c` option Farhelm used to pass its settings on the command line, so Farhelm now writes them
into a temporary Codex profile for each launch and passes `--profile` with its name. The profile holds only what Farhelm
adds to that launch: the conversation hook that lets **Restart** resume your conversation, the reasoning effort and
workspace trust you chose, Guarded's approval and sandbox settings, and the API endpoint a
[recipe](/docs/using/tensorlake-sandboxes/#agent-api-endpoints) or
[SSH host](/docs/using/manage-hosts/#choose-credentials-for-an-ssh-host) selects. For the endpoint it names the
environment variable that holds the token, never the token itself. A launch that needs none of these gets no profile.

The file is `farhelm-<session>-<generation>.config.toml`, where `<generation>` is a number that goes up with each
restart, in Codex's configuration directory. Codex reads a profile only from that directory and quietly ignores a
profile it cannot find there, and a wrapper can change which directory it is (`env CODEX_HOME=…` as a
[wrapper prefix](/docs/agents/agent-wrappers/), or a `codex` wrapper script earlier on your `PATH`). So right before the
session starts, Farhelm asks Codex: it runs the session's own command, wrapper included, as
`codex app-server --listen stdio://`, which reports the directory without starting a model, and writes the file there.
That has costs. A wrapper runs twice for such a launch, once to answer and once for the session. Codex may create its
own state files in that directory while it answers, as the session would a moment later anyway. Asking adds up to about
a second to the start, and gives up after 30 seconds. And Codex 0.177.4 contacts GitHub each time it starts, this
question included; that is Codex's own behavior, not Farhelm's. Farhelm never reads a
[custom command](/docs/agents/custom-commands/)'s text, so for one it asks plain `codex` from the session's `PATH`
instead.

If Codex cannot be asked (it does not answer within 30 seconds, a wrapper does not pass the question on, or there is no
`codex` to ask), the session does not start: it shows error, with the reason and what to check. Farhelm does not guess
the directory instead, because a wrong guess would start Codex without the profile's settings and with no sign of it. To
fix it, make sure your wrapper prefix, or the `codex` your login shell finds, passes `app-server` on to Codex.

Only you can read the file. Writing it leaves your own `config.toml` there unchanged. Farhelm deletes the profile when
the session is restarted or deleted, or when Farhelm fails to start it; a Codex that exits on its own keeps its file
until the next Restart or Delete. A crash of Farhelm's [supervisor](/docs/how-it-works/the-pieces/), the program that
keeps a host's sessions running, only postpones that deletion. Nothing sweeps the directory, so a file whose session no
longer exists stays behind and is safe to delete.

A few things can get between Codex and the profile:

- A trusted project's own `.codex/config.toml` can override the settings the profile carries, including the reasoning
  effort, the conversation hook, the API endpoint and, for conversations after the first, Guarded's settings. This is
  how Codex 0.177.1 ranks them.
- A custom command that sets `CODEX_HOME` in its own text, such as `CODEX_HOME=~/work-codex codex {farhelm_args}`, is
  not followed. Codex then looks for the profile in a directory Farhelm did not write it to and starts without the
  profile's settings, with no error. Set `CODEX_HOME` in a `codex` wrapper script on your `PATH` or in your login shell
  instead.
- Farhelm writes the profile on the host, at the path Codex reports, so following a wrapper works only when Codex sees
  that path as the same directory the host does. A wrapper that runs Codex in a container or a sandbox with its own
  `~/.codex` makes the launch fail if Farhelm cannot write that path on the host, or start without the profile's
  settings, with no error, if it can.
- A launch that needs the profile fails to start, and the session shows error, when Codex cannot be asked where its
  configuration directory is (above) or that directory cannot be written.
- Codex 0.172.0 is the oldest version checked to read the profile, and 0.177.4 the oldest checked to answer Farhelm's
  question about its folder. Farhelm does not check the version, and a Codex that refuses `--profile`, `--enable hooks`
  or `--approve-for-me` fails to start.
