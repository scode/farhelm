# Real harness drift tests

Use this suite to check that the latest release of each agent CLI still accepts Farhelm's launch commands and that the
agents with conversation tracking still report a conversation Farhelm can restart. Run it deliberately on Linux. The
runner first upgrades each selected agent (see "Upgrading the agents first"). The default category then sends two
prompts per agent using your existing vendor login or provider credentials.

```sh
python3 -B scripts/run-harness-drift.py --list
python3 -B scripts/run-harness-drift.py --list --category base --harness codex
python3 -B scripts/run-harness-drift.py --harness codex --harness claude
python3 -B scripts/run-harness-drift.py
python3 -B scripts/run-harness-drift.py --no-upgrade --harness grok
python3 -B scripts/run-harness-drift.py --no-upgrade --category model_selection
python3 -B scripts/run-harness-drift.py --no-upgrade --category named_conversation
python3 -B scripts/run-harness-drift.py --no-upgrade --category instructions_delivery
python3 -B scripts/run-harness-drift.py --no-upgrade --category credential_delivery
python3 -B scripts/run-harness-drift.py --no-upgrade --category conversation_rotation --harness pi
python3 -B scripts/run-harness-drift.py --no-upgrade --category persistent_hooks
python3 -B scripts/run-harness-drift.py --no-upgrade --category screen_status
python3 -B scripts/run-harness-drift.py --no-upgrade --category subagent_rejection
python3 -B scripts/run-harness-drift.py --no-upgrade --category prompt_delivery
python3 -B scripts/run-harness-drift.py --no-upgrade --category browser_opener
python3 -B scripts/run-harness-drift.py --no-upgrade --category wrapper_prefix
python3 -B scripts/run-harness-drift.py --no-upgrade --category declared_command
python3 -B scripts/run-harness-drift.py --no-upgrade --category acp_base --category acp_mid_turn_prompt
python3 -B scripts/run-harness-drift.py --no-upgrade --category codex_direct
python3 -B scripts/run-harness-drift.py --no-upgrade --category claude_direct
python3 -B scripts/run-harness-drift.py --upgrade-only
```

With no selection the runner upgrades and checks every harness in the `base` category. Use `--category <name>` to select
a category, repeat it to select several, or pass `--category all` to run every discovered category. Combine it with
`--harness <name>` to narrow the selection. Each named harness must have a case in at least one selected category. Each
selected binary upgrades once, even when you select both the terminal and direct integrations for Claude, Codex or
Antigravity.

The default `base` checks agents that run in a terminal. For Antigravity (Farhelm), select `--harness antigravity_acp`
with either ACP category or `--category all`. Both cases run the installed `agy acp` through Farhelm's supervisor and
agent host in temporary workspaces. They use your existing login. A missing executable or a recognized login or usage
refusal before the first successful turn gives COULD NOT RUN. After a successful turn, a refusal fails the case.

- `acp_base` spends two turns. It checks protocol version 1, the new conversation's ID and its mode option, then asks
  the agent to remember a random label. Restart must resume or load that same conversation and the agent must recall the
  label in a new reply.
- `acp_mid_turn_prompt` runs two YOLO sessions with two prompts each. In each, the agent starts a background command
  that waits for the test. The first prompt must stay open for 15 seconds with the command running. After the second
  prompt, the agent itself must answer the first with `end_turn` while the command keeps running. Farhelm ends the first
  turn as overtaken before that reply arrives, so the test watches both directions of the protocol. In the first session
  it releases the command and checks that the agent reports the code the command printed. In the second it cancels the
  new turn and checks that the same command process exits before the test deletes the session.

For Codex (Farhelm), use `--category codex_direct`. This runs the installed Codex app server with your existing sign-in
and Guarded permissions in a temporary workspace. It checks that Codex sees the workspace as trusted before starting the
thread. While a shell command waits for the test to release it, the test sends a random label into the running turn.
Codex must reply with the label after release, then recall it after Restart into the same thread. This spends two turns.
The runner's harness name is `codex_direct`, and it shares the `codex` upgrade with terminal Codex.

For Claude (Farhelm), use `--category claude_direct`. The Claude Agent SDK loads a project's settings without a trust
prompt, so Farhelm's folder trust setting is what keeps a project's code from running. The case sends every Start and
Restart through a private helm, where that setting is checked. The workspace has a project hook that writes a file when
it runs. With trust off, Start and Restart must be refused without running the hook, and the refused Restart must leave
the session running. With trust on, both must run it. Claude must repeat a random label, then recall it after Restart
into the same conversation. In between, the case sends a message while a shell command waits for the test to release it.
Claude must read and answer it in the same turn before the release. This spends at least three turns on Sonnet at low
effort with your existing sign-in and Guarded permissions. It needs Linux x86-64, Node.js 20 or later and the Claude
Agent SDK installed globally with npm (`npm install -g @anthropic-ai/claude-agent-sdk`). The case reports COULD NOT RUN
when Node.js, the SDK or the CLI is missing or too old, or when Claude Code is signed out. It looks for them in the
environment you start the runner from. An installed SDK or CLI that Farhelm can't use is a failure. Farhelm withholds
Claude's own error text, so an expired sign-in can still read as a failed turn. The hook can't run if your Claude Code
settings or an organization policy turn project hooks off, and the case then fails and says to check them. The runner's
harness name is `claude_direct`, and it shares the `claude` upgrade with terminal Claude. The upgrade step doesn't touch
the SDK package.

Use `--harness grok` for Grok Build 2.x. This is the drift runner's name. Farhelm's launch choice is
`--agent grok-build`. To check all Grok cases on the installed version, run
`python3 -B scripts/run-harness-drift.py --no-upgrade --harness grok --category all`. Grok's `base` case fails when the
version check Farhelm runs before a Restart would refuse the installed Grok Build.

`--list` builds the e2e binary and prints the discovered `category/harness` pairs without starting agents or upgrading
them. It lists all categories by default and accepts the same filters. These cases are ignored in normal nextest, CI,
the release gate and the deflake sweep. The Rust entry points live in the category modules under
`crates/farhelm/tests/e2e/real_agent_capture/drift/`.

Each terminal case starts in its own supervisor, terminal host and empty working directory. A tracked base case asks the
agent to remember a random code word and waits for its reply and an accepted conversation report. It then stops the
session, records how many hook reports were accepted, and uses Restart with the saved resume arguments. The resumed
agent must recall the code word in a second reply. Farhelm must also accept a new hook report that leaves the original
resume arguments intact. The Codex, Antigravity and Grok checks require a committed report for the resumed generation
and its conversation ID.

`wrapper_prefix` repeats that two-turn check for all eight tracked terminal agents. It puts `env` and `bash -c` in front
of the agent and checks that the agent inherits a test variable on both launches. For Claude, Codex, Muse and
Antigravity the shell stays alive as the agent's parent. For Grok Build, OMP, Goose and Pi the shell replaces itself
with the agent using `exec`. Codex also runs a separate probe to find its home directory, and the same wrapper must pass
that probe through. The case's wrapper writes nothing to the probe's output and fails the probe if it receives a session
token or supervisor socket.

`declared_command` runs the same two turns with explicit start and resume commands for each of those agents. Farhelm
fills in `{farhelm_args}` on both launches and `{conversation}` on Restart. Separate files record what `{cwd}` expanded
to in a directory with a space and an apostrophe. OMP skips the files because Farhelm needs to recognize `omp` as the
first program after the environment assignments. Grok's command leaves `--no-leader` to `{farhelm_args}`, so Restart
appears only if Farhelm supplies it. The Codex case also checks that `-c {codex:trusted-cwd}` reaches Codex and that it
never asks whether to trust the workspace.

OpenCode has no conversation tracking. Its base case launches with its YOLO flag, answers a workspace trust question if
one appears, sends a short prompt and waits for its reply on screen. When an OpenCode case leaves Model blank, its
wrapper sets `OPENCODE_CONFIG_CONTENT` to select OpenRouter's latest Luna (`openrouter/~openai/gpt-luna-latest`). Those
cases need OpenCode's OpenRouter login.

The OpenCode `model_selection` case leaves out that wrapper setting. Farhelm supplies the chosen model through
`OPENCODE_CONFIG_CONTENT` itself, and the case checks the active model in OpenCode's composer. If the login shell leaves
that variable set, even to an empty string, the launch exits before OpenCode starts.

OpenCode's base case keeps that first session running and starts a second with the same launch (`--auto --standalone`)
in a fresh directory. The second turn asks OpenCode to run a shell script that records its ancestry and stays alive for
Stop. One session alone could pass even if it started a service shared by every later session. The script has to descend
from the second terminal's own child and, on a scoped launch, run in that launch's systemd scope. A private server or
pty daemon in between may lead its own Unix session. Stop has to end the command and those helpers while the first
session keeps running. The test never starts a shared OpenCode service as a control.

Codex's base case checks `--no-daemon` on its own, in a second supervisor with Farhelm's hooks off. It starts a real
shared background server in a private `CODEX_HOME` (holding a dummy API key, so these checks need no login and spend no
turn, and Codex never touches your real `~/.codex` during them) inside a transient user scope, with Codex's self-updater
turned off. Farhelm's own Codex launch in that home, with no model, effort, permission or trust choice (so no hook-trust
bypass, though it still carries the Guarded mode Farhelm fills in: `--approve-for-me`, and a per-session profile in the
private home holding exactly Guarded's three settings, which the case checks), must run a small ancestry-recording
script, through Codex's shell mode (`!`, no model turn), inside the session: the session's Codex process is among the
recorded ancestors, reached through no process that leads its own session. The negative control then runs exactly that
launch's command line with `--no-daemon` taken out, against a copy of the same profile (the first session's Delete
removes the original), and the same script must reach the server: outside the session's process tree and under a process
of the server's scope. Since the two launches differ only by `--no-daemon`, nothing else in the launch can explain the
difference. An ordinary unit test pins the words that launch compiles to, so a `-c` or hook flag added to Codex's
default launch fails without a live run, instead of only when someone next runs this case; a change to the per-session
profile's lines is still caught only here. A command handed to the shared server would run where Stop and Delete cannot
reach it. Both sessions answer Codex's own trust dialog for their fresh workspace. Codex's hook reports are already
known to come from inside the session, because the supervisor refuses one whose ancestry does not reach the session's
terminal. Without a systemd user manager to contain the private server, the case is reported as COULD NOT RUN. The
server's scope ends itself when the case reaches 1800 seconds, the runner's time limit for this case, counted from the
case's start rather than the server's, so a run cut short by that limit leaves it running for seconds at most, and one
cut short by Ctrl-C leaves it for no longer than the rest of that time. Each case has up to 1000 seconds, including
startup, checks and cleanup, except where its steps need more. The `acp_base`, `claude_direct` and `codex_direct`
categories get 1200 seconds each, and `acp_mid_turn_prompt` gets 1800. The Codex base case gets 1800, Antigravity's
`permission_modes` case 1500, and the `conversation_rotation`, `subagent_rejection`, `named_conversation`,
`initial_prompt`, `prompt_delivery`, `screen_status` and `capture_timing_hooks` categories between 1080 and 3720
(`scripts/run-harness-drift.py` lists each case's limit and how it was counted).

The `browser_opener` category checks what happens to a login link in a remote session. It runs `codex login` and
`claude auth login` in private, empty homes. Neither case spends a model turn or completes the login. The test enables
remote forwarding on its own supervisor and records the request at the helm end of the connection without opening a
browser. It deletes each session to stop the local login listener. The runner strips inherited `BROWSER` for all
categories. These cases also clear it in the launch shell so they work when run directly. Even an empty value would take
precedence over Farhelm's `<absolute-path-to-farhelm> agent open-url -- %s`.

Codex has to forward exactly the authorization URL it prints. Codex 0.179.0 listens on localhost port 1455 for the login
callback. The case reports COULD NOT RUN if it cannot bind that port before starting Codex. Avoid running another Codex
login at the same time. The test has to release the port after checking it, so another login could take it before Codex
starts.

Claude Code on Linux has treated the whole command as one executable name. Any request through Farhelm's template fails
the Claude case so a change in that
[documented limitation](../CONTRACT/harness-claude.md#r-c9dam-claude-code-and-browser) gets noticed. If no request
arrives after Claude prints its link, the test runs the login again with `BROWSER` set to the path of a script. The
script has to receive an authorization URL. Otherwise the case could pass even if Claude ignored `BROWSER` altogether.

Claude Code 2.1.353 printed an opaque link for manual login and sent the script a different authorization URL with a
localhost callback. For that pair the test checks the shape of both URLs from the same session. It cannot tell whether
they carry the same OAuth state.

The `model_selection` category launches the current catalog models and checks which model the agent shows as active.
Goose, Pi and OMP also start without provider or model flags and check that the agent shows an active model. Their
explicit OpenRouter models need `OPENROUTER_API_KEY`. The no-flag check still runs without it, but the case is then
reported as COULD NOT RUN.

A Codex retirement prompt can appear before the composer opens. The affected model is reported as unavailable when the
prompt asks the user to choose between keeping it and switching to its replacement. A prompt that names another model
than the launched one fails the case.

The `reasoning_effort` category launches each harness at the boundary efforts its current catalog models accept (Off,
Minimal, Xhigh and Max, or High where none of those is offered) and checks the effort the agent shows as active. One
enabled effort per harness also completes a real turn. Goose shows no effort, so its case checks only that Farhelm
passes the effort to Goose and that Goose reaches its prompt and answers; a pass does not confirm the effort the
provider applied. Goose, Pi and OMP need `OPENROUTER_API_KEY` for the whole case and report COULD NOT RUN without it.

The `permission_modes` category opens the CLI with the launcher's approval choices and checks the live permission footer
wherever Farhelm reads one for an offered agent (Claude, Grok and Muse). A YOLO launch must show a footer Farhelm reads
as bypass, and the session listing must then report YOLO. Claude, Grok and Muse also get a Guarded launch, whose footer
must read as a recognized non-YOLO footer: a footer Farhelm cannot read at all fails, rather than passing as not YOLO,
so a vendor rewording or moving its footer is caught on both kinds of launch. Which agents have which footer readers
comes from the supervisor itself, so a reader added there is checked here for any agent that already has a case in this
category. Only these footers are evidence from the agent itself: a YOLO footer is reported as confirmed, and a non-YOLO
one only as not YOLO. For every other mode a pass shows only that the agent accepted the launch. Goose takes its mode
from `GOOSE_MODE`, which the check also reads back from the running process. That shows that the variable arrived, not
that Goose still uses it. Tracked agents complete one text turn with Custom permission flags. The test checks that
Restart keeps those arguments in order and that the new process reaches its composer.

The `named_conversation` category seeds a conversation from each test workspace, kept in the vendor's own store like any
other, and checks that a launch with an explicit ID or file recalls the seed. Pi and OMP exercise both absolute and
relative file paths. Goose reopens a conversation with a reporter Farhelm saved when it started that conversation. Both
named Create and named Restart must recall the seed, capture the selected conversation and make plain Restart available.
The named Restart starts from a different captured conversation so the test can prove the previous capture is gone. Grok
Build must report the seed's ID with source `load` and make Restart available before the recall prompt. The case stops
the seed first because Grok can offer to fork a conversation still open in another window.

The `initial_prompt` category starts each agent that accepts a launch prompt with a two-line prompt whose first line
begins with `--`, checks that the process received it as one argument, and checks the reply, which needs both lines. For
the agents whose conversations Farhelm tracks, Restart must then reopen the conversation without the prompt in its
arguments, so the prompt is not sent again. Where the agent also accepts a launch prompt when it opens a named
conversation, another launch prompt must recall the seed turn's word. For OpenCode the test looks up the seed
conversation in the vendor's session list by its working directory. Exactly one session must match.

The `capture_timing_hooks` category checks whether Restart becomes available before or after the first text turn. It
looks for the installed vendor's turn callbacks in the hook log and checks that they stay off the screen. A harness that
reports at first prompt must show its matching prompt or start report before its first matching Stop. Claude, which
reports its conversation as it starts but saves it only once a prompt is submitted, is also restarted at the idle
composer before that prompt: the new Claude must start fresh instead of failing to resume, and report a conversation of
its own before the first turn runs on it. That costs no extra turn. Each harness also gets a fresh supervisor with hooks
disabled. Both Codex and Grok Build still need their private backend options. Goose's Restart must keep its reporter
disabled even when the session already has a saved conversation.

Grok Build reports the new ID at startup. The case requires that report and checks that Restart is still unavailable. It
then checks for `UserPromptSubmit` followed by `Stop` and a resumable capture of the same ID. On 2.0.15 that first
`Stop` supplied the transcript path after the reply.

The `workspace_trust` category launches each agent that offers a trust choice in a fresh directory with that choice and
never answers a trust question: a trusted launch has to reach the composer on its own. Codex's trusted launch runs in a
new git project inside that directory. Codex and Pi also get an explicit untrusted launch in a second directory, and
Grok Build one with trust off, where it has to ask. The case then checks the effect where the agent shows it: the
per-session profile Codex's process names carries the trust for that directory, Pi loads a project extension only when
trusted, Grok records the folder in its own trust file, and Farhelm records the trust in Claude's configuration. Grok's
and Claude's files are read from a private copy (see below).

The `instructions_delivery` category asks an agent in two fresh sessions which command its startup context gives for
`$farhelm`. The enabled run must name the command, and the disabled run must answer that it received no command. Both
sessions must report a conversation Farhelm can reopen. Grok Build gets a question of its own, which command it would
run for `$farhelm`. On 2.0.31 the model's provider refused every question about Grok's own instructions, with or without
Farhelm's text in them.

The `credential_delivery` category checks what reaches an API endpoint when a recipe supplies Claude Code or Codex
credentials. Each agent starts twice, once with a synthetic bearer token and once without one. A local HTTP server
checks the Authorization header on the Messages or Responses request and rejects the request with a 401. The rejection
is deliberate. You need no vendor login and spend no model turns. Each agent gets a fresh home and configuration
directory and keeps them for both launches so the second request can catch a leftover token. The launch shell uses
`/usr/bin/python3` and skips your startup files. Codex starts without an `auth.json`.

On the second launch Codex must omit the Authorization header. Claude Code needs a nonempty token to send the request,
so the test expects `Authorization: Bearer farhelm-tokenless`. Neither request may carry the first token or an
`x-api-key` header.

For the separate [Claude host experiment](../scripts/claude-host-proof/README.md), run one of these commands from the
checkout root. Both skip installed-agent probes and upgrades. They need no vendor login and spend no model turns.

```sh
python3 -B scripts/run-harness-drift.py --claude-host-proof
python3 -B scripts/run-harness-drift.py --claude-host-proof --scripted-only
```

Both need Rust to build Farhelm and the test client. The first downloads the pinned SDK, CLI and runtime during setup,
and runs both peers with only loopback available on Linux x86_64 with rootless Podman. The second runs just the scripted
peer on the machine where you invoke it, with Deno 2.x and no Podman or Claude. Both check whether a replacement client
can deny a pending Write once. The SDK uses dummy credentials and a local endpoint. A pass says nothing about
subscription access, billing or where a subscription launch would send a prompt.

Exit 77 means a checked prerequisite was missing. Other failures before the recorder prints an evidence path leave the
proof unverified. For later failures, keep the printed path and check the recorded outcome. The proof stays out of
`--list`, `--category all` and the default run. Combining it with any selection, list or upgrade flag (including
`--no-upgrade`) is a usage error.

The `conversation_rotation` category changes the conversation inside a running agent, with the agent's own commands, and
checks that Farhelm follows: there is no new launch for Farhelm to notice, so only the agent's report tells it. Each
case seeds a code word, runs the command, seeds a new word in the new conversation, and requires an accepted report that
moves the Restart target to it. It then stops the session, uses Restart, and the resumed agent must recall the new
conversation's word. A harness with several commands runs them in order in one session, each starting from the
conversation the previous Restart resumed. Claude covers `/clear`. It must report its first conversation as it starts,
before the first prompt, and the new one on the command itself, before any prompt. Codex covers `/new` and `/clear`.
After `/new` the old conversation must stay the Restart target in the seconds after the command. Codex 0.172.0 reports a
`/clear` with the next prompt, already resumable, so the pending path R-PBPAY and R-EFH4B describe is left to the
supervisor's own tests. Grok Build covers `/new`, and there too the old conversation must stay the Restart target until
the next prompt. That is an accepted gap (R-YA6QK), so a failure there can mean that Grok now reports `/new` before the
prompt. Both cases check once more when the prompt is typed, just before it is sent. Muse covers `/clear` and `/new`,
and Antigravity `/clear` (which its menu also offers as `/new`). Pi and OMP cover `/new`, `/resume` and `/fork`. The
`/resume` runs after `/new`, with the session in its second conversation, and selects the first one by typing its code
word into the agent's session picker. The capture must return to the first conversation before any prompt, and Restart
must recall the first word. A fork starts with a copy of the parent's history, so the case waits for the agent's notice
that the fork exists, seeds a new word in the fork, and the recall after Restart asks for the newest word, which only
the fork knows. On Pi the case takes the latest message in the fork picker and empties the composer, which Pi refills
with that message. A case spends one turn on the first seed, then a seed and a recall per command, except that `/resume`
spends only its recall: three turns for Claude, Grok and Antigravity, five for Codex and Muse, six for Pi and OMP.

The `persistent_hooks` category covers the hook files Farhelm leaves in Grok's and Antigravity's own configuration,
which every later run of that agent executes, inside Farhelm or not. Each case works on one private copy of the vendor's
configuration (see below). First a consented launch has to install exactly the files Farhelm's setup plans there, and
one short turn has to bring an accepted conversation report, which shows that the real CLI found and ran them. Then the
same CLI starts outside Farhelm on the same copy: a plain command session whose command removes every `FARHELM_*`
variable, sets the copy's variable again and replaces itself with the CLI, started with its usual model and effort
flags. Before any key is sent, the case checks that the session's process is the CLI with exactly those arguments, that
it runs in the session's launch scope (without one, which means no systemd user manager, the case reports COULD NOT RUN,
since nothing else would let Delete find what such a CLI leaves behind), and that it has no `FARHELM_*` variable and
does have the copy's variable. The CLI then has to finish two short turns, the second showing that the first turn's Stop
hook let it carry on, and stay running for a few seconds after them, with no hook output on screen. The hooks write
nothing when they run outside Farhelm, so that second part shows they stay silent and harmless, but cannot show that
they ran; the first part, on the same files, is the evidence that the CLI reads them. Only Farhelm's own hook output and
Antigravity's `{}` reply are recognized on screen, not a vendor's own wording for a failed hook. Grok's outside run uses
`grok --no-leader --permission-mode auto`. A shared backend could run the hooks with an earlier session's environment.

The `screen_status` category checks the status Farhelm reads from an agent's screen against the live agent. Each poll
reads the screen the way the supervisor's sampler does, and also asks the supervisor for the session's listed status and
trust flags, so a case checks both what the screen reader concludes and that it reaches the session list. Its harness
list comes from the supervisor: every agent whose screen reader recognizes its screens, and every one whose
workspace-trust question it recognizes. A non-ignored unit test fails when the two drift apart. Claude, Codex, Muse,
Grok and Antigravity each start untrusted in a fresh directory, where their trust question must read as a recognized
question, list the session as Waiting and raise its trust flag (and, for Claude, the Claude-only flag), and keep doing
so for ten seconds, so that a layout the agent redraws within that time is checked too. The question is never answered.
Claude's trust lives in a private copy of its configuration, Codex gets a private `CODEX_HOME` and a fresh git
repository, Muse launches Guarded, Grok's private copy of its configuration starts with no trusted folder, and
Antigravity gets an empty trusted-workspace list for that process only. Claude, Codex and Muse then each start a trusted
session. The composer must read as a recognized Idle, and a turn must read as Working, be listed as Running, and return
to Idle. On Claude and Codex the turn runs a slow shell command that needs approval, and the approval dialog must read
as Waiting, with no trust flag raised, before the case approves it and the command writes its file. Claude then asks a
question through `AskUserQuestion`, which must read as Waiting. The case dismisses it unanswered.

Muse completes a text turn, asks a question through `request_user_input` and, after the case interrupts the question and
sees Idle again, asks to run `touch sample.txt`. Both dialogs must read and list as Waiting with neither trust flag
raised. The case ends there to avoid sending any key to the shell approval. The supervisor's screen fixtures cover
Muse's model picker. This trusted launch alone uses `--approval-mode untrusted --approval-judge off --disable-sandbox`
so Muse asks the user and avoids starting its own sandbox inside the test's systemd scope.

Grok answers its trust question in that private copy and starts with `--permission-mode default`, because Guarded would
let Grok's own reviewer approve the command. It runs the same slow shell command behind an approval, asks a question
with its question tool, which the case answers with the selected choice, and then plans a one-line file under `/plan`.
The plan waiting for approval must read as Waiting. The case ends there and leaves the plan unapproved.

Claude opens its transcript view (Ctrl+O) and both Claude and Codex open the model picker. Each must read as a
recognized overlay while the listed status stays Idle across several samples. Checking overlays last keeps a misread
overlay from hiding other failures. The trusted sessions spend three turns on Muse and Grok, one on Codex and two on
Claude. The untrusted launches spend none. The supervisor samples every 250 ms in these cases instead of every two
seconds, so that a short Working state is sampled before it ends. Each case prints every change it sees in the reading
and the listed status, with the screen's last rows, so a failure shows what came before it.

The `subagent_rejection` category checks that children of the session's agent cannot take over its conversation, for the
six agents whose capture accepts reports only from the session's own agent process: Claude, Codex, Muse, OMP, Grok and
Antigravity. A native subagent, or a second copy of the agent started from its shell tool, runs inside the session with
its reporting credential, and if Farhelm accepted such a child's report, Restart would resume the child's conversation
instead of the user's. Each case runs one YOLO session. A first turn seeds a code word and waits for an accepted report,
so the session's own agent has reported before any child exists. The agent is then asked to hand a small script to its
own subagent tool, and besides the script's own trace the case requires evidence that a subagent ran: the sub-agent
callback Farhelm's hook drops (Grok), the subagent's report refused as not a main conversation (Antigravity), the
subagent's own transcript in the vendor's store (Claude and OMP), or the subagent tool's trace on screen (Codex and
Muse). Next a script starts a second copy of the vendor's CLI carrying Farhelm's hook (`claude -p`, `codex exec`,
`muse exec`, `grok --no-leader --permission-mode auto -p` or `agy -p`; for OMP an interactive `omp` on a pseudo-terminal
of its own, since OMP reports only from its TUI). The supervisor must refuse that child's report, and by the rule the
agent's capture relies on: the report pin, which turns away another process reporting while the first accepted one
lives, such as one started below it, or for OMP the check that refuses an OMP started below the session's own. A refusal
by another rule (one that would follow if the vendor moved the child out of the session's process tree, say) fails the
case. Codex runs the script from its `!` shell mode, the others through their shell tool. Grok's and Antigravity's
children read their hooks from the private copy of the configuration the session already uses (see below). The case ends
by checking that the session still offers to resume exactly its first conversation, with the same resume command, no
other conversation's report committed in the hook log and the session's notifications unchanged. It does not Stop and
Restart: the `base` category already shows that Restart resumes what the session names. A case spends three of the
agent's turns (two for Codex; Claude can add one when its background subagent finishes), the subagent's own turns, and
one headless turn for the child (none for OMP's).

The `prompt_delivery` category covers how Farhelm hands a prompt to an agent that is already running: one bracketed
paste, then a submit key, Enter for Claude and Tab for Codex, the only agents it types prompts into (a directly
integrated agent takes them over its protocol). The case calls the supervisor's delivery directly, so the helm's
`farhelm agent prompt`, which stays turned off, plays no part. Each case starts one YOLO session and checks that the
agent has bracketed paste mode on once its composer is idle. At idle it then delivers a two-line prompt with a tab
inside it, whose expected reply needs both lines and the word right after the tab: an agent that read the newline or the
tab as a key instead of pasted text would split the message, and the second line alone asks for a different reply. The
agent's own echo of the prompt also has to show both lines together, the word on the second. Last, it asks the agent to
run a small script in the workspace that waits for the test to release it (and gives up after 30 seconds). While the
session reads Running and the script still waits, the test delivers a second prompt. That prompt has to appear on screen
with no reply to either prompt yet, and the script has to run until its release. Once both are answered and the agent is
idle, its transcript has to show the first prompt's reply above the second prompt's own message, which is where a queued
prompt lands. An agent that hands the second prompt to the model inside the running turn draws it before that reply, so
the case fails whatever the model answered, as it does for one that interrupts the turn. A case spends three short
turns.

Claude's case is expected to fail the busy check for now. Claude Code 2.1.341 hands the second prompt to the model
inside the running turn, and whether Farhelm should accept that is open in TODO.md's entry **Decide how a follow-up
prompt reaches a working Claude.** Until that entry is settled, a drift run treats this failure as known and does not
file it again in "Immediate". Any other failure in this category still gets triaged as usual, and so does a change in
how Claude's busy check fails.

An agent other than Grok may save a trust choice for the temporary directory. To keep the installed version under test,
the cases disable automatic updates with an environment variable for Claude, Grok Build and Muse and a temporary
configuration overlay for OMP. Grok's cases also turn off its sidebar through `GROK_CONFIG`. Grok opens the sidebar on
terminals 140 columns or wider, where it takes up the start of each line that the reply checks read.

## Upgrading the agents first

A drift pass only means something for the release users get when they install today, so a request to run the drift tests
includes upgrading the agents, and the runner does it by default. Before any case starts it runs each selected agent's
own updater (`claude update`, `codex update`, `opencode upgrade` and so on; the recipes are in
`scripts/harness_upgrades.py`) with stdin closed, and prints one line per agent: upgraded with both versions, already
latest, not installed, or UPGRADE FAILED with the updater's last line. Where the vendor's updater is known to break, the
recipe falls back to the vendor's documented installer. An agent with no recipe is an UPGRADE FAILED, so a new drift
case also needs one. The summary names the version each case ran against, and a failed upgrade makes the run exit
nonzero even when its case passed, because that pass is for a release users may no longer get.

The runner uses `grok update` and leaves the choice of channel to you. To switch from 1.x, run
`grok update --channel unified` yourself. The runner checks the leading version in `grok --version` after the update, or
the installed version with `--no-upgrade`. A unified build can mention a public 1.x release on that same line. Without a
recognizable 2.x version, every selected Grok case reports COULD NOT RUN before starting the test. There is no recorder
directory for those cases.

Each updater and fallback installer runs in a transient systemd user scope of its own, so a background worker it starts
(even one that detaches with `setsid`) cannot replace the binary while the runner probes its version or a case runs.
After the updater exits, the runner waits, within the same ten-minute limit, for everything in the scope to finish;
whatever is still running then, or when the updater itself overruns the limit, is stopped, and the upgrade fails; if the
scope cannot be confirmed stopped, the run ends there rather than go on beside it. An updater that starts a long-lived
process on purpose (a daemon it expects to keep) would therefore make its harness wait the full limit and fail; none is
known to, but watch for it after a vendor change. Ctrl-C or SIGTERM during an upgrade stops the scope first and then
ends the run without running a case. Without a systemd user manager no updater runs and every upgrade fails saying so.

`--no-upgrade` probes the installed versions without changing them. Use it to reproduce a failure on the version that
produced it, or when the agents were upgraded moments ago. `--upgrade-only` upgrades the selected harnesses without
building the test binary. It accepts `--harness` and rejects `--list` and `--category`. An agent session that is already
running keeps its old version until it is restarted.

## Hook setup in a private copy of the vendor's configuration

Grok and Antigravity find Farhelm's conversation hooks in files in their own configuration (`~/.grok/hooks/farhelm.json`
and `~/.gemini/config/plugins/farhelm/`), which Farhelm writes when a launch has the user's consent to set them up. A
drift case runs that same setup, because it is part of what users get, but never against your real files: they name the
`farhelm` that wrote them, which in a drift run is the build under test, and every session of that agent on the machine
runs them, inside your installed Farhelm or not.

Codex (Farhelm) gets the conversation ID from the app server and needs no hook profile. Terminal Codex's conversation
hooks ride in the temporary per-session profile Farhelm writes for each launch
([the Codex page](../website/src/content/docs/docs/agents/codex.md#the-profile-farhelm-writes) describes it), so the
cases that run your logged-in terminal Codex, `workspace_trust` among them, get that profile in your real Codex
configuration directory while their session runs. Delete removes it; a run cut short can leave a
`farhelm-<session>-<generation>.config.toml` behind, which is safe to delete. The `declared_command` case uses the login
shell's Codex home and leaves `CODEX_HOME` alone. For a structured launch, before writing the profile Farhelm runs the
installed `codex` once more as `codex app-server --listen stdio://` to ask where its configuration directory is, which
spends no turn but lets Codex start its own network requests, as any Codex start does. A launch whose question goes
unanswered fails to start. `base` and `screen_status` give their private `CODEX_HOME` both in the session's launch
environment and in an `env` wrapper, which applies after your shell startup files, so a `CODEX_HOME` those files export
does not redirect them. The question runs behind the same wrapper. `credential_delivery` gives it in the launch
environment alone because its shell skips those files.

So each such case builds a private copy of the vendor's directory (`GROK_HOME` for Grok, the whole `HOME` for
Antigravity). Every entry in it is a symlink to your real one, except the files Farhelm's setup writes and the
directories above them. The agent keeps its login, settings and sessions. Farhelm's real setup writes its files into the
copy, and the agent is started with the copy's variable set, also on Restart. The case fails if any of your real hook
files changed. A vendor that saves a file by renaming a new copy over it (a refreshed login, say) replaces the copy's
symlink. The case copies that file back only after it has confirmed each session's deletion and terminal-host shutdown,
and only if your original is unchanged. A create that failed to return a session keeps cleanup unconfirmed. This proof
covers the processes Farhelm can settle during Delete. If cleanup is unconfirmed or the original changed, the case
reports the dropped replacement. A failed copy-back makes the case fail after it has tried the remaining files and
checked the real hook files. Files the vendor creates inside the copy's private directories are dropped with it.

Grok's copy holds two more files of its own. Its `config.toml` is a private copy and its list of trusted folders starts
empty, so a setting or trust answer saved during a case never reaches your real ones. A case fails if your real
`config.toml` has different contents at the end than at the start, so don't change Grok's settings during a run.

To keep a whole run away from your own Grok home, set `GROK_HOME` to another one with a short path, such as a fresh
directory right under `/tmp`. Grok Build 2.0.31 keeps its private backend's socket in `GROK_HOME/agent-host/` only while
that path is short enough. With a home of 66 characters it did, and with 68 the socket moved to
`/run/user/<uid>/grok-<uid>/`. Farhelm doesn't recognize a backend there and refuses every conversation report ("could
not verify the Grok Build backend"), so `base` and every other case that needs a report fails.

Claude's workspace trust case uses a private copy too, for a different reason: Farhelm records the trust in Claude's
configuration file, `~/.claude.json` or the one under `CLAUDE_CONFIG_DIR`, so the case starts Claude with a private home
holding its own copies of Claude's possible configuration files, with an empty place for their `backups` directory. The
fixture clears workspace and ancestor trust from the private copies so the launch must add its own workspace entry.
Those copies and any backups Claude writes are discarded with the case. A new trust decision in your real config for the
test workspace fails the case. Other concurrent changes to your real config are reported in a `drift:` note.

Which files to keep private comes from Farhelm's setup itself, so an agent that gains persistent hooks is covered
without listing its paths again, as long as they lie under the home directory or Grok's. A guard test
(`real_agent_capture::drift::private_config::tests`, part of the ordinary e2e run) fails for one whose paths do not, or
that has no drift profile.

## Prerequisites

Every case launches sessions the way a shipped Farhelm does, so the account needs a working systemd user manager.
Without one each launch is refused with the reason, and the case fails unless it reports COULD NOT RUN itself. The
`browser_opener` and `credential_delivery` cases need no login. Cases that spend model turns use your existing vendor
credentials. You do not need to set up any agent's hooks first. The runner handles updates and each case handles hook
setup as described above. A login refusal in `credential_delivery` is a failure since the case needs no login. An agent
running this suite reports a missing required login as COULD NOT RUN. It reports an UPGRADE FAILED line with the agent
and the updater's reason. The rules in `.agents/real-agent-tui.md` apply.

## Reading the result

- **PASSED** means all of that case's live checks ran and succeeded.
- **COULD NOT RUN** means a prerequisite was missing, or a vendor prompt the test leaves for the vendor's user to answer
  stood in the way: Codex's model retirement notice, or Claude's question whether to accept running without permission
  checks. No check types anything while such a question is up; after the case's first successful turn it is FAILED. A
  vendor account whose usage no longer covers the model before the case's first successful turn counts as a missing
  prerequisite. The table gives the reason, such as a missing binary or a login screen. A model selection case reports
  it when any of its models could not run, even when the others were confirmed; the retained run names each model's
  outcome.
- **UPGRADE FAILED** means the agent's updater (and its fallback installer, if it has one) failed. The runner still
  tries the installed version if it meets the case's prerequisites.
- **FAILED** means the CLI or test failed after starting. The retained run contains its output, source identity and
  `drift-verdict.json`. Keep that evidence before retrying.

The runner continues across these outcomes. It exits nonzero on any failure and when an explicitly selected harness
could not run. Unavailable harnesses in an all-harness run are reported without making a runnable harness's verdict
ambiguous. Directly running a matching ignored Rust test without the runner fails on missing prerequisites so libtest
cannot misreport them as a pass.

## What a request to run the drift tests includes

NOTE: This section is addressed to an agent. A human running the suite by hand can stop at the table.

The point of a drift run is a list of the real bugs that vendor drift has caused in Farhelm, within what the current
cases check. So a request to run the drift tests, in any category or harness selection, also asks the agent to carry the
run through to that list without stopping to ask along the way:

- Triage every FAILED, COULD NOT RUN and UPGRADE FAILED line from its retained run or the version probe when the case
  never started. Each is one of three things. Drift: the upgraded agent now behaves in a way Farhelm's product code has
  to follow (a reworded screen or footer, a changed flag, hook payload or conversation store). A test setup problem: the
  case's harness, fixture, wait, expectation or upgrade recipe is wrong while the product would work. A missing
  prerequisite: a login, a credential such as `OPENROUTER_API_KEY`, or a vendor account limit, which is reported and
  nothing more (never sign in on the maintainer's behalf).
- Fix test setup problems in the drift tests or the upgrade recipes, then rerun only the cases that failed, with
  `--no-upgrade` and the same `--category` and `--harness` selection, until they pass or show the drift underneath. Each
  fix goes up as a draft PR through the `jjstack` skill, validated per `.agents/validation.md`. Do not change product
  code or loosen a check to make a case pass: a case that fails because the product no longer matches the agent is
  drift, however small the product fix looks.
- File each drift as an entry in TODO.md's "Immediate" bucket, in its own draft PR, separate from the test fixes. The
  entry names the harness and the version it ran against, the failing case, what the agent does now against what Farhelm
  expects (quote the screen or payload), the retained run ID, and where the fix probably goes when the triage showed it.
  The existing Immediate entries show the shape.
- Merge nothing. The final report lists each case's outcome, the test fix PRs, the TODO entries filed, and what could
  not run and why.
