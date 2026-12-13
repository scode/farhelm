---
title: Agent hook injection
description: How Farhelm's conversation reporters get into each agent's launch, and how to turn them off.
sidebar:
  order: 4
---

:::caution[Subject to change]

How Farhelm hooks into agents is among the parts of Farhelm most likely to change from one release to the next: the
details of how it works, and what is and is not supported, may change.

:::

Farhelm learns which conversation you are in from Claude, Codex, Muse, Goose, Pi, OMP, Grok Build 2.x and Antigravity,
so **Restart** can resume the last conversation it learned of. Restarting after `/clear` or `/new`, before Farhelm has
learned of the new conversation, can bring back the earlier one; for some agents that happens only at your next prompt
or reply. Claude, Codex, Muse, Goose, Pi, and OMP get their reporter from the launch Farhelm builds. For Grok and
Antigravity, enable hook setup in the launcher or on the agent's page under **Settings → Agents**. Farhelm installs its
hooks in that agent's configuration when it starts the agent.

For Claude and Muse, the hook arguments ride on one command line and die with the process. Codex has deprecated the
command-line option Farhelm used for that, so its hooks go into a
[temporary profile Farhelm writes for each launch](/docs/agents/codex/#the-profile-farhelm-writes) in the configuration
directory Codex reports when Farhelm asks it, named on the command line with `--profile`. Writing it leaves your own
`config.toml` unchanged, Farhelm deletes it again on Restart and Delete, and a trusted project's own
`.codex/config.toml` can override it. Beside `--profile`, a Codex launch that gets the hooks passes `--enable hooks` and
`--dangerously-bypass-hook-trust`. Codex prints one warning line about hook trust, and with that bypass in place any
hook of your own in that configuration home (`$CODEX_HOME` when it is set, `~/.codex` otherwise) that you have not
trusted runs too. Farhelm puts these flags where the launch's `{farhelm_args}` stands and never reads the rest of the
command to decide whether they fit (see [Which launches get a reporter](#which-launches-get-a-reporter)). Without a
report, Farhelm cannot offer to resume that new conversation.

Farhelm also passes Codex `--no-daemon` before the hook arguments, even when you turn its hook off. That keeps Codex's
commands in the session's own environment and processes instead of using Codex's shared background server, and removes
the "Running without the shared background server" warning. See [Codex](/docs/agents/codex/#gotchas-and-quirks) for the
minimum version and custom commands that cannot take this flag. Sessions started before Farhelm 0.22 from a typed
command or a Farhelm profile (a feature since removed) retain their old launch behavior.

Farhelm does not guess which conversation to resume from files on disk. See the harness notes for
[Goose's saved reporter and manual-resume dependency](/docs/agents/goose/),
[Pi's saved-file requirement and permission behavior](/docs/agents/pi/), and
[OMP's report-only contract and limits](/docs/agents/omp/).

[Muse 1.4.14 or later](/docs/agents/muse/#restarting-a-conversation) accepts hooks for each launch, with no plugin to
install and no changes to its saved configuration. Muse Code 1.4.24 strips Farhelm's environment variables from its
hooks. Farhelm gives each hook its report destination in the command it builds so your conversation can still be picked
up by **Restart**.

[Grok's guide](/docs/agents/grok/#setup) explains where Farhelm installs the `SessionStart`, `UserPromptSubmit`, and
`Stop` hooks, including when you set `GROK_HOME`.

[Antigravity's setup](/docs/agents/antigravity/#set-up-restart) uses `SessionStart` and `Stop` hooks. Each reports the
conversation ID that Antigravity was using.

The experimental [Antigravity (ACP)](/docs/agents/antigravity/#antigravity-acp) uses no hooks at all; see
[Antigravity (ACP) needs no hooks](#antigravity-acp-needs-no-hooks). Nothing else on this page applies to it except
`FARHELM_AGENT_INSTRUCTIONS`.

## Why hooks at all

Farhelm's job on a restart is to bring back the conversation you were in, not just the agent. Working that out from the
outside, by watching which conversation file the agent created around the time you typed your first prompt, would only
ever be a guess, and it has one blind spot nothing can fix: when you run `/clear` (Claude) or `/new` (Codex), the agent
starts a brand-new conversation with a new id, and nothing on disk says "this replaced that one". A restart would then
resume the conversation you had just thrown away. So Farhelm does not guess: it resumes only a conversation the agent
itself reported, and a session with no such report cannot be restarted.

Claude, Codex and Muse offer a session-start hook — a command they run when a conversation begins — and the hook
receives the conversation id. All three also run a `Stop` hook at the end of a turn. Claude and Muse report their
current conversation again, so Farhelm can switch back if another process of the same agent started inside the session
reported first. Codex uses it to confirm a new transcript that was not ready when `/clear` began. It cannot change an
already saved conversation. Grok's three configured lifecycle hooks split the job: `SessionStart` selects the UUID,
while `UserPromptSubmit` and `Stop` can supply or refresh the exact saved-record path for that same selection. For Codex
and Grok, Farhelm also requires the report to come from the agent process it follows in your terminal, plus vendor-owned
record evidence: another process can inherit the credential without becoming the conversation in your terminal. No
status, control operation, or extra permission rides on the identity report.

Goose exposes the same fact as `AGENT_SESSION_ID` to its MCP extensions. Pi exposes it to extensions together with its
optional persisted session file. OMP exposes it to extensions through separate session events — `session_start`,
`session_switch` (which carries the reason: a new, resumed, or forked conversation), `session_branch`, and `agent_end` —
and reports each conversation's exact id and, when one exists, its session file. Their reporters hand their reports to
Farhelm the same way the hooks do, and they never inspect or search the vendors' own state directories.

OMP's reporter is loaded the way Pi's is: Farhelm materializes a private extension under its own state directory
(`integrations/omp/`, written with exact-bytes verification and private permissions) and loads it with `-e <path>` where
the launch's `{farhelm_args}` stands. Farhelm does not inspect the command, so a command declared as OMP that cannot
take the extension (a utility subcommand, or `--trusted-extension`, which OMP refuses to combine with `-e`) is yours to
fix. The same goes for an `--append-system-prompt` of your own: OMP keeps only the last one, and Farhelm's instructions
pointer arrives as one where `{farhelm_args}` stands, so put yours after `{farhelm_args}`, or turn the pointer off with
`FARHELM_AGENT_INSTRUCTIONS=off` (see [Turning it off](#turning-it-off)). The reporter executable is named by the
`FARHELM_OMP_REPORTER_EXE` environment variable, and the extension never reads or writes OMP's own state: what it knows
comes from the session events it subscribes to.

## The no-errors policy

The reporter must never be something you notice. The Claude, Codex, Muse, Grok and Antigravity hooks, Goose's reporter,
and the Pi and OMP reporting subprocesses print nothing to your terminal, always exit successfully, and do no identity
reporting outside a Farhelm session. A report never waits for Farhelm: the reporter saves it in Farhelm's state
directory and is done in a moment, whether or not the host's supervisor is running. The supervisor picks saved reports
up within about two seconds, or when it next starts, so a report the agent makes while the host's supervisor is not
running (while it restarts for an update, say) still decides what a restart resumes (see
[Your first session](/docs/get-started/first-session/#close-farhelm-and-come-back)). The one wait left is reading what
the agent hands the reporter, which is allowed up to 30 seconds in case the agent never closes it. Pi and OMP keep their
published 2-second child timers; a reporter that only saves a file finishes well inside them. Goose is different because
its credential-free reporter declaration persists in conversation metadata: outside Farhelm it still starts as a valid
empty MCP server, but without Farhelm launch credentials it reports nothing and exposes no tools.

If a reporter fails, the session itself is unaffected. Farhelm gains no new conversation to resume. A new session whose
agent has not reported cannot be restarted until it does. The agents can still show their own hook status or warnings,
as described below.

## Which launches get a reporter

[Grok Build 2.x](/docs/agents/grok/#setup) needs `--no-leader`. Farhelm adds it when it builds the command. If you write
a custom command, pass it to Grok itself on start and resume. A wrapper that takes the option for itself leaves Farhelm
unable to verify that the process running the hooks belongs to this session.

- **Claude, Codex, Muse, Goose, Pi or OMP picked in the session launcher** always gets its reporter, unless
  [you turned it off](#turning-it-off). Farhelm builds that command itself and knows where the reporter goes. With a
  [wrapper prefix](/docs/agents/agent-wrappers/), the reporter's arguments follow the prefix, and the wrapper must pass
  them and its environment through to the agent.
- **[OpenCode](/docs/agents/opencode/#commands-opencode-runs)** gets no reporter. `{farhelm_args}` still supplies
  `--standalone` even with `FARHELM_AGENT_HOOKS=none`. It keeps commands in the session without tracking the
  conversation or enabling **Restart**.
- **A [custom command](/docs/agents/custom-commands/) that declares its agent** must contain `{farhelm_args}` exactly
  once. For an agent that gets its settings on the command line, Farhelm puts the arguments there. Farhelm does not read
  the rest of the command, so it does not notice a `--settings` of your own for Claude (Claude honors only the last
  one), Codex hook configuration or a `-p` or `--profile` of your own (Codex refuses a second profile and does not
  start), Muse's `-c hooks=…` or `-c hooks.…` settings, an `--append-system-prompt` of your own before `{farhelm_args}`
  for OMP, or a bare `--` before `{farhelm_args}` (after which the flags would become prompt text); those are yours to
  avoid. A wrapper has to forward the arguments to the agent, as [Agent wrappers](/docs/agents/agent-wrappers/)
  describes.
- **A custom command with no declared agent** gets no reporter at all, whatever its first word is: Farhelm never decides
  from a command line which agent it runs.
- **Grok** and **Antigravity** use their saved configuration. The per-agent opt-in installs Farhelm's hooks each time it
  starts that agent, including for a custom command that declares it. See [Grok setup](/docs/agents/grok/#setup) and
  [Antigravity setup](/docs/agents/antigravity/#set-up-restart).

These rules also apply inside [container sessions](/docs/agents/containerized-sessions/), where Farhelm's supervisor
runs alongside the agent.

A session started before Farhelm 0.22 from a typed command line or a profile (a feature since removed) keeps the rules
it was created under: Farhelm still adds its arguments where it used to, at the end of the command, and still leaves
them off a Claude command that passes `--settings`, a Codex or Muse command that configures hooks itself, and a command
with a bare `--`.

## What the hook does

The farhelm binary itself is the hook, invoked as `farhelm internal hook --vendor <adapter> --announce` by an absolute
path for injected session-start hooks — the announce flag is present by default; see "Turning it off" below for the
switch that removes it. Claude's, Codex's and Muse's end-of-turn commands use `--vendor claude`, `--vendor codex` and
`--vendor muse` respectively, without `--announce`. The persistent hooks use `--vendor grok` or `--vendor antigravity`
without `--announce` because those hooks also run outside Farhelm. The `--vendor` flag names which adapter this hook
invocation is (Claude, Codex or Muse from an injected command, Pi or OMP from Farhelm's extension, which runs it without
`--announce` and passes the pointer to those agents as a launch argument instead, and Grok or Antigravity from the
agent's configuration; the Goose helper supplies its own internally), so the supervisor can refuse a report addressed to
a session of another kind before consulting any vendor state. It reads one callback payload from stdin and saves the
conversation id, the vendor's `source`, and any transcript path and event name. The hook drops reports carrying a
recognized child marker. Claude uses the source for diagnostics. Its `SessionStart` and `Stop` both report the current
conversation; either can be the first report Farhelm accepts. A `Stop` from another Claude started inside the one
Farhelm already follows is acknowledged without changing the conversation or logging a refusal warning. Muse uses the
same rules: `SessionStart` and `Stop` both report the current conversation, and a nested Muse's `Stop` cannot replace
its parent's conversation. Its session-start report arrives at the first prompt, with `startup` or `resume` as its
source; its end-of-turn report has no source. Codex requires `SessionStart` with source `startup`, `resume`, `clear`,
`compact`, or `fork` to select a conversation (`fork` is a fork you make, including the one Codex offers when the
conversation is open in another app); its source-less `Stop` can confirm that same conversation after a pending
`/clear`, or correct an earlier conversation reported by a Codex process it started. Both Codex callbacks require
process attribution and exact-record validation. Grok requires `SessionStart`, `UserPromptSubmit`, or `Stop`; its
selecting event also carries source `new` or `load` and a timestamp used to reject delayed replacement reports.
Antigravity's `SessionStart` and `Stop` each report a complete conversation ID and receive an empty JSON response. The
hook still replies if the report fails or runs outside Farhelm.

The hook does not talk to the supervisor. It saves the report as a small file under `hook-reports/<session id>/` in the
supervisor's state directory, together with a record of which processes it was started by, and exits 0 — always,
including on a panic. The supervisor applies saved reports on its regular pass every two seconds, and when it starts. It
uses the record of processes to check that the report came from your session's terminal, under the launch Farhelm made
there last, so a report left over from before a restart is refused. For Claude, Codex, Muse, Grok, OMP, Antigravity and
[custom agents](/docs/agents/custom-agents/contract/#process-tree-and-nested-agent-rules) it also checks which agent
process can report for the session; see [What you will see](#what-you-will-see). Each session keeps only its newest
report, except Codex and Grok. For Claude, Muse and Antigravity, that is enough because their end-of-turn reports name
the current conversation too. Codex and Grok keep the report that starts a conversation apart from the latest report
that confirms its saved files. Codex confirms at the end of a turn; Grok can also confirm when you submit a prompt. This
keeps confirmation from overwriting the conversation it belongs to while Farhelm is closed, so the directory stays tiny
however long the supervisor is away. A hook with neither a complete launch destination nor Farhelm's session environment
exits without saving a report. The Antigravity callback still returns its empty JSON object. Other callbacks can still
output the line described below if passed `--announce`.

The hook writes diagnostics to Farhelm's log. For Claude, Codex and Muse, `--announce` adds a line to stdout telling the
agent that `$farhelm ...` in your message means the `farhelm agent` CLI and that `farhelm agent instructions` explains
it. Those agents feed a `SessionStart` hook's plain-text stdout into the model's context, which is the whole delivery
mechanism, and nothing reaches your terminal. For Claude and Muse nothing is written to disk either; Codex's hook
command, with the request described next, sits in the session's
[profile](/docs/agents/codex/#the-profile-farhelm-writes) until Farhelm deletes it. When **Ask agents to notify when
blocked** is on in [Settings → Notifications](/docs/using/settings/#notifications), a second line asks the agent to run
`farhelm agent notify` rather than stop silently when it is blocked. Goose, Pi and OMP get the same request with the
pointer, through their reporters. [Approve what agents do](/docs/using/approve-agent-requests/) covers what an agent can
do with that command, and `FARHELM_AGENT_INSTRUCTIONS` below turns the pointer and that request off.

## What you will see

Claude: the session's **Restart** button becomes available within a few seconds of launch, before you have typed
anything, because Claude fires the hook at process start. This works through
[multiple wrappers that stay running](/docs/agents/agent-wrappers/). Farhelm follows the first Claude process whose
conversation it accepts. Another Claude started inside the session cannot replace a conversation already reported by its
parent. If the nested Claude reports first, the parent's next report at the end of a turn, or at start, resume,
`/clear`, or compact, switches Farhelm to its conversation. A session notification explains what **Restart** would have
resumed before the switch. If the followed Claude exits, a fresh Claude in the same terminal can report its own
conversation. Sessions already running before end-of-turn reporting was added keep their old command until relaunch, so
their correction still waits for start, resume, `/clear`, or compact. Claude 2.1.310 can briefly display its own
`running Stop hook` line at the end of a turn even though the reporter prints nothing.

Muse: **Restart** becomes available after your first prompt. `/clear` and `/new` change the conversation, but Muse
reports the new one only at your next prompt; restarting before then can bring back the old one. Its hooks produce no
terminal output in the checked Muse 1.4.14. Muse works through multiple wrappers that stay running, and follows the same
parent-and-child rules described for Claude above. Farhelm never searches Muse's saved conversations or its index to
choose one. Older saved Muse launches keep no resume command, so recreate them through **Clone** or **Replace with** to
gain **Restart**. See [Muse](/docs/agents/muse/#restarting-a-conversation).

Codex: on the launches that get the flags, the `⚠ --dangerously-bypass-hook-trust is enabled` line above the composer,
and the resume offer only after your first prompt — Codex fires `SessionStart` at first prompt submission, not at
launch. After a `/new` the identity updates the same way, on your next prompt rather than immediately. This was verified
against Codex 0.149.0, 0.149.1, and 0.155.1. On 0.155.1, `/clear` also switches the conversation at the next prompt,
while compaction retains it. On a version that accepts the flags but does not fire the hook, the hook log stays absent
and Farhelm gains no exact Codex resume target.

Farhelm follows the process that ran the Codex hook, including through launchers that stay running above it. It verifies
the exact root transcript named by the hook, including when `CODEX_HOME` points somewhere else. A nested invocation that
reports first can supply the conversation until a verified report from the process that started it switches Farhelm to
that process's conversation. A session notification explains what **Restart** would have resumed before the switch.
Later child reports leave the parent's conversation in place. If the followed process exits, a fresh Codex in the same
terminal can report its own conversation. After an attributed `/clear`, an unwritten transcript means no resume offer
yet, not permission to resume the discarded conversation. Farhelm waits for that exact file rather than searching for
another one. Historical bare captured IDs remain stored but are not treated as verified resume targets; no transcript is
deleted or automatically selected instead.

NOTE: with the bypass flag in place, any hook you have configured in Codex's active configuration home (`$CODEX_HOME`
when it is set, `~/.codex` otherwise) but have not trusted will also run during farhelm-launched Codex sessions. If that
is not what you want, turn injection off for Codex (below). Farhelm launches it without the bypass flag and keeps
`--no-daemon`, but cannot capture new exact resume targets without an attributable report.

OMP: the resume offer follows the extension's session-event reports. Typing `/new` starts a conversation that OMP 18.2.4
persists at once, so the fresh conversation can be resumable immediately, not only after a first assistant message.
Farhelm does not scan OMP's own state directory to guess at anything; what it knows about your conversations comes from
those reports alone — with one bounded exception: before a resume, Farhelm reads a bounded prefix of the exact session
file the report named, wherever it lives (usually inside OMP's state directory), to verify it still belongs to that
conversation. The sidebar shows no waiting status for OMP — an approval prompt is the ordinary running/idle
classification.

Grok Build 2.x normally reports the conversation ID at startup. A `SessionStart` for a saved conversation can give
Farhelm the transcript path right away. For a new conversation the first `UserPromptSubmit` can still lack the path. It
normally arrives with `Stop` after the first reply. Farhelm checks the transcript and Grok's saved metadata and database
for that conversation and repeats the checks before **Restart**. A different ID needs a newer `SessionStart` timestamp,
except when the original Grok corrects a report from a nested Grok. See
[Restarting a conversation](/docs/agents/grok/#restarting-a-conversation) for what happens after a lookup error or
`/new`. [Old Grok sessions](/docs/agents/grok/#existing-grok-sessions) can still report but can't restart.

Antigravity reports after your first prompt. Farhelm checks the first line of its conversation log to give **Restart**
the main conversation. The [Antigravity guide](/docs/agents/antigravity/#find-a-conversation-id) explains how to open a
conversation by ID.

## Antigravity (ACP) needs no hooks

Farhelm drives [Antigravity (ACP)](/docs/agents/antigravity/#antigravity-acp) through the agent's protocol, and the
agent names its conversation there as soon as it opens it, so Farhelm records it without a hook, a reporter or a
directory-trust switch. There is no hook log for such a session, and the steps in
[When something goes wrong](#when-something-goes-wrong) do not apply to it.

The line about the `farhelm agent` command that the other agents get from their hooks or launch arguments reaches
Antigravity (ACP) as an addition to its instructions when Farhelm opens the conversation, together with the request to
say when it is blocked if **Blocked agents** in Settings asks for that. `FARHELM_AGENT_INSTRUCTIONS=off` leaves both
out. `FARHELM_AGENT_HOOKS` does not apply to Antigravity (ACP): there is no hook to turn off, and the conversation is
recorded whatever it says.

## Turning it off

`FARHELM_AGENT_HOOKS` in the supervisor's environment, read once when the supervisor starts:

- unset, empty, or `all` — allow all Farhelm reporters. Grok and Antigravity still need the setting on for setup.
- `none` — skip reporter setup for all agents.
- a comma-separated list of agents, `claude`, `codex`, `muse`, `goose`, `pi`, `omp`, `grok`, and/or `antigravity` —
  allow setup for those agents. Whitespace around each name is trimmed and case does not matter.

Keep using `grok` here for Grok Build 2.x. The new name `grok-build` is for the `--agent` flag.

An unrecognized value is not honored in part: the supervisor warns, names the token it did not recognize, and behaves as
if the variable were unset. An opt-out with a typo in it must not quietly become "opt out of everything".

The variable applies when the supervisor starts an agent. A Codex session launched before you switched injection off
keeps its bypass flag and keeps reporting across every `/new` until that session is restarted.

Turning injection off also silences the instructions pointer, and the request to notify when blocked, for those
launches, because every kind delivers them through the same integration that reports identity. To keep identity capture
and drop only the pointer and that request, use `FARHELM_AGENT_INSTRUCTIONS` instead: `on` (the default, and what unset
or empty means) or `off`, read once when the supervisor starts, same as above. Anything else warns, names what you
wrote, and behaves as if it were unset — a switch whose off position removes a feature must not be flipped by a typo.

Turning `FARHELM_AGENT_HOOKS` off prevents new conversations from being saved for a restart by Claude, Codex, Muse,
Goose, Pi, and OMP. A session with no saved conversation cannot be restarted. Turning the switch off does not erase a
conversation already saved for the current launch, but a **Restart with** that names another conversation forgets it,
because no report can replace it: plain **Restart** is then unavailable, and **Restart with** can still open a
conversation you name ([Stop, restart, and resume](/docs/using/stop-restart-resume/#the-headers-actions)). For Grok and
Antigravity, the variable controls future hook setup. Hooks already on disk can still report. To remove Farhelm's hooks,
follow the instructions for [Grok](/docs/agents/grok/#setup) or [Antigravity](/docs/agents/antigravity/#set-up-restart).

## When something goes wrong

The symptom is a session whose **Restart** stays greyed out when it should not, or that resumes a stale conversation.
Look in this order.

**1. The per-session hook log**, `<state dir>/hook-log/<session id>.log`, where `<state dir>` is the supervisor's state
directory (`$XDG_STATE_HOME/farhelm`, or `~/.local/state/farhelm` by default), and `<session id>` is the session's
`$FARHELM_SESSION_ID`, the part after the first colon in the full id `farhelm agent sessions` shows. Two things write
lines there, each shaped `<unix-seconds> <outcome> [<detail> ]<conversation-id> <source>`; the id and source appear only
once there is an id to name, and `<source>` is `-` when the vendor sent none or sent something that is not a string.
When the agent named the moment it reported (`Stop` at the end of a turn, Grok's `UserPromptSubmit` when you send a
prompt, or Antigravity's `SessionStart`), the `written` line ends with a tab and `event=` and that name.

The hook writes one line each time it runs, saying what it did:

- `written` — the report is saved and waiting for the supervisor. The healthy case. A `no-ancestry: <error>` detail
  means the hook could not record which processes started it; the supervisor will refuse that report, because it cannot
  tell which launch it came from.
- `write-failed` — the report could not be saved; the detail is the error. Usually a state directory that does not
  exist, which means no supervisor ever ran for this session there.
- `no-credential` — the agent was not launched by farhelm: the flags were there, the session environment was not.
- `bad-payload` — nothing usable came out of stdin. The detail says where it went wrong: `oversized` or `unreadable` for
  the read itself, `no-reader: <error>` when the reader thread could not even be started, and `unparsable`,
  `missing-session-id`, `session-id-not-a-string`, `empty-session-id`, or `oversized-session-id` for the JSON. A vendor
  renaming the field shows up as `missing-session-id` or, for Antigravity, `missing-conversation-id`. Grok adds precise
  reasons for conflicting dual spellings and malformed event, source, timestamp, path, or child fields.
  `subagent-report` means the hook recognized a child marker and dropped that report. The Antigravity CLI sends its
  subagent reports without a child marker, so Farhelm checks their conversation logs after the hook runs.
- `timeout stdin` — the agent never finished handing the hook its payload within 30 seconds.
- `panic` — a bug in the hook. Worth reporting, and harmless to the session.

The supervisor adds one line for each saved report once it has decided about it, usually within two seconds, or when it
next starts if it was not running:

- `acked` — the supervisor has finished with the report. After the tab, `committed gen=<number>` means it saved the
  reported conversation for that launch of the session. Grok can also include the full conversation ID as `id=<id>`.
  `ignored` means the report left the saved conversation unchanged. Older logs can show a bare `acked` for either
  result. Whether Restart can resume it yet depends on the agent: Codex and Grok wait for the conversation's saved
  files, and Pi and OMP for their session files (see each agent's guide).
- `refused` — the report was turned down; the detail carries the error kind and the reason, or `unreadable` and why when
  the saved file itself could not be read (that line names no conversation). A `conflict` about the session's foreground
  means the report came from something other than the agent in your terminal (a separately started or shelled-out agent)
  or from before the session's last restart, and was meant to be refused. For Antigravity, a `conflict` saying the
  transcript does not verify a main conversation is expected each time a subagent starts: Farhelm checked its
  [conversation log](/docs/agents/antigravity/#gotchas-and-quirks) and kept Restart on your main conversation. The
  refusal is final; a later event from the agent may report again.

Not every `written` line gets an answer. The supervisor keeps only the newest saved report for each purpose (Codex and
Grok keep conversation starts separate from reports confirming saved files), so a report that a newer one replaced
before the supervisor looked is never judged, which is normal. Only when the newest `written` line has no `acked` or
`refused` after it has the supervisor not looked yet: it is not running, it could not read its own records, the
session's terminal, or the saved file and will try again on its next pass, or the session is in the middle of a restart.

No file at all usually means the vendor never ran the hook. Check that the injected flags or installed hooks loaded
(step 3). For Codex, Muse or Antigravity, check whether you have typed a prompt yet. Two other things also leave no
file. The path is derived from the session id and the supervisor's socket path. A Muse hook gets them on its command
line and every other reporter from its environment, so a run missing either has nowhere to write and cannot even leave
its `no-credential` line. (A run missing only the token still writes one, which is deliberate: that is exactly the
half-configured case someone comes to this file for.) And logging is best-effort by contract — an uncreatable directory,
an unwritable path, or a full disk is ignored rather than turned into a failure. Pi and OMP can also lose the hook's
line when the agent's own two-second timer stops the reporter first.

**2. The supervisor log.** Every line here carries the session id.

- `conversation hook flags injected` — at launch, naming the kind and carrying `announce=true` or `announce=false` for
  whether `--announce` was included (`FARHELM_AGENT_INSTRUCTIONS`'s only visible effect on this log).
- `conversation hook flags not injected` — the skip and its reason, usually `disabled by FARHELM_AGENT_HOOKS`. A session
  started before Farhelm 0.22 from a typed command line or a profile can also log
  `invocation already passes --settings`, `invocation already configures codex hooks`,
  `invocation already configures muse hooks`, or `invocation contains a bare --`. A session with no declared agent logs
  nothing — no integration means there was never a hook to skip. Every one of these launches still runs. Sessions keep
  running without gaining a new conversation to resume from that launch. Apart from `disabled by FARHELM_AGENT_HOOKS`,
  which was your own choice, the session's row also shows the skip as a notification (see
  [Read the session list](/docs/using/session-list/#when-a-row-shows-a-bell)).
- `skipping persistent conversation hook setup` — the host disabled Grok or Antigravity setup with
  `FARHELM_AGENT_HOOKS`. `could not set up persistent conversation hooks` means Farhelm tried to write the files and
  failed. A write failure also appears as a session notification.
- `recorded the conversation identity this session's agent reported` — an accepted report, with the conversation and the
  vendor's `source` word. When it displaced a claim naming a DIFFERENT id, a second line says so:
  `this session's agent reported a conversation identity that replaces the one previously claimed for it`.
- `refused a conversation report`, with the reason — every refused report, the same reason the hook log's `refused` line
  carries. `could not apply a conversation report yet; will retry`,
  `could not read a conversation report yet; will retry`, and
  `could not read the session a conversation report is for; will retry` mean the supervisor could not read its own
  records, the session's terminal, or the saved file, and kept the report for its next pass.
  `discarded a conversation report that could not be read` means the saved file itself was damaged.
- `this session was launched with a conversation hook but holds no conversation identity` — the tripwire, once per
  launch, about a minute after you first submit a line in the agent's terminal if no conversation is saved. For Grok
  Build 2.x, Farhelm must have verified its hook setup for that launch. Only a missing ID report triggers this warning.
  Waiting for Grok to finish its first reply and save the conversation doesn't trigger it. A resumed session with a
  saved conversation does not warn. The same problem shows as a notification on the session's row, so you do not have to
  read this log to find out, except for Pi and OMP: they report only after their first reply, which can take as long as
  the first turn, so their line here is a hint rather than proof.

**3. Confirm the reporter is active.** Use `ps -o args= -p <agent pid>` for injected reporters. Claude's flags are
`--settings` followed by a JSON blob with `SessionStart` and `Stop` entries naming the farhelm binary; Codex's are
`--no-daemon --dangerously-bypass-hook-trust --enable hooks --profile farhelm-<session>-<generation>` (after
`--approve-for-me` on a Guarded session), and the `farhelm-<session>-<generation>.config.toml` file that profile names,
in Codex's configuration directory, holds `hooks.SessionStart` and `hooks.Stop` entries naming the farhelm binary. On a
host whose [recipe sets a Codex API endpoint](/docs/using/tensorlake-sandboxes/#agent-api-endpoints), or an SSH host
whose [own settings choose one](/docs/using/manage-hosts/#choose-credentials-for-an-ssh-host), the same file selects
that endpoint as the `farhelm` provider. The file goes away when the session is restarted or deleted, so read it while
the session runs. Muse's are `-c hooks=<JSON>` with `SessionStart` and `Stop` command entries naming the Farhelm binary
and carrying `--session-id` and `--supervisor-socket`. For Grok Build 2.x, run
`grok --no-leader --permission-mode auto inspect --json` in the session's directory on the same host with the same Grok
configuration. Check that `SessionStart`, `UserPromptSubmit` and `Stop` name the absolute Farhelm command and aren't
waiting for directory trust. For Antigravity, use `/hooks` to check for Farhelm's `SessionStart` and `Stop` hooks.

In every one of these failure cases the session keeps working. The only thing at stake is which conversation the restart
offer points at. Without an accepted report, a new session cannot be restarted, but if you know the conversation's id
(for Pi and OMP, its session file), **Restart with** can resume it
([Stop, restart, and resume](/docs/using/stop-restart-resume/#the-headers-actions)). Previously saved conversations
remain available to restart under the agent's usual rules. A failed or skipped reporter supplies no new conversation to
resume. For [Grok (old)](/docs/agents/grok/#existing-grok-sessions), neither restart action is available, even with a
working reporter.
