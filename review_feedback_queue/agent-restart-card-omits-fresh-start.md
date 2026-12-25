# An agent's Restart card shows only the resume command, though approving it can start a new conversation

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

An agent asks to restart a Claude session. The card says "Restart a session, resuming its conversation" and shows one
command, the resume command. If Claude's saved conversation file is missing (it never saved one, or the file was cleaned
up), Allow runs the session's start command and begins a new conversation. The card shows neither that command nor that
possibility.

Narrower since plan `restart-finds-the-conversation`: the fresh start now happens only when no finished turn is recorded
and the file is missing, and the session's bell then names the dropped conversation. The quotes of R-KFY26 and R-NWSAY
below are the older texts.

## Details

Bucket: `other`. The card misstates what Allow does in one narrow case, but both commands are the session's own stored
ones and the start command has already run once. If an approval that runs a command not shown on the card is a security
matter, this is higher.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-approvals-2/f6`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-KFY26 and R-NWSAY accept the silent fresh start itself but do not mention approval
cards. R-6CE4M ("What a card shows is what an approval does") points the other way.

Location: `crates/gui/farhelm-gui/src/approvals/model.rs:821`

for Runs::Restart, launch_facts (model.rs, the Agent, Command and Legacy arms) adds the start command only for
Runs::Start or for agents that resume over their protocol, and otherwise only resume(launch); the enum's doc says 'Show
only the command it runs'. summary() words every Restart as resuming the conversation. CONTRACT/sessions-restart.md
R-KFY26: 'When Claude's reported transcript file is missing after stop, Restart runs the start command and clears
capture silently'. The helm carries an approved agent restart to that same Restart: agent_requests.rs
ParsedAgentVerb::Restart builds the card from the cached launch, then calls do_restart_session with expected_launch.
That guard compares the whole stored launch, so it does not catch which of its two commands runs. This disagrees with
the helm approvals CONTRACT's R-6CE4M, 'What a card shows is what an approval does'. For a command launch declared as
Claude the two commands are separate free text, so the unshown one can differ in more than its resume arguments. Limits:
both commands are the session's stored ones, and the start command already ran when the session was started, so this
gives an agent nothing new to run. The Permissions chip covers the same stored launch. Tests: 'with a separate resume
command, Restart shows only that command' is what the test at model_tests.rs:877-934 pins, so the current tests hold the
omission in place.

Verify: compare the facts of a Restart card for a Claude agent launch with the command run in
claude_restart.rs::a_restart_before_claude_saved_anything_runs_the_start_command. Fix: on a Restart card for a launch
whose agent can fall back this way, also show the start command, labelled as what runs if no saved conversation is
found, and qualify the heading.

Reviewer's bucket suggestion: other. The commands were already run once and the case is narrow; the user is told the
wrong thing about what Allow does. Confidence: confirmed from source and spec for the card and the helm's route; the
supervisor's fallback was then traced too (crates/farhelm-supervisor/src/service/core.rs:13548 prepares the start
command, :13713 picks it once the transcript is found missing after the stop, with only a log line). Possible cover:
R-KFY26 and R-NWSAY ('Restart starts fresh, without telling the user') accept the silent fresh start itself but do not
mention approval cards. R-PQBQ7 says a plain Restart 'normally runs what this card shows', about the launch card, which
does show both commands.
