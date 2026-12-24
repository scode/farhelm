# An upload that finishes while the agent asks a permission question types its path into it

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user pastes a screenshot, and while it uploads the agent starts asking for permission. When the upload finishes,
Farhelm types the file's path into the terminal by itself, with the question now on screen. If the agent reads any of
those characters as an answer, it acts on a choice the user never made; whether a supported agent does is not known.

## Details

Bucket: `other`. By the established-route rule: it is confirmed that a path is typed into an open question, but nobody
has shown that a supported agent takes it as an answer. It moves to `highest` once one is shown to, since that approves
an action without consent.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-terminal-files-2/f10`. Source and contract analysis only, unless the text
says otherwise.

Coverage check when recorded: `R-FSQB0` and `R-PGWZB` specify insertion at the current cursor and give no exception for
a waiting agent, but do not accept the risk. `FILTER.md`, "Harm whose route is not established in shipped code", covers
only the stronger consequence (the path taken as an answer). What is established stays: Farhelm types into an open
question by itself, which its own voice path refuses to do.

Location: `crates/gui/farhelm-gui/src/terminal/attached.rs:1864`

upload_input() (attached.rs, about 1864) returns pasted_text(uploaded.typed()) for every upload without a voice
preamble, before it reads the session's status. attachment_uploaded() sends that whenever the terminal is live and not
inert. The voice branch below it types nothing for SessionStatus::Waiting, and the function's own comment says 'A
waiting agent might treat even the paste as an answer. Leave the path in the strip as for a changed destination.' The
supervisor wraps the paste in markers only if the program has bracketed paste on at that moment; otherwise the
characters arrive as typed (crates/farhelm-supervisor/src/grid_input.rs:231).

Rules: R-FSQB0 and R-PGWZB say the path is inserted at the cursor current when the transfer completes and give no
exception for a waiting agent. R-D30DP and R-4MQ7F make that exception for voice only. R-6Z7RJ refuses a waiting target
for agent prompts, 'rather than risk answering a dialog', and says it never gates the user's own typing. No rule accepts
the risk for ordinary uploads.

Sources read for the premise:

- .agents/real-agent-tui.md: text and Enter sent in one burst can read as a paste at Codex's composer. Nothing about a
  paste into a question.
- docs/agent-screen-fixtures.md: how the screens are captured. Nothing about pasted text or paste mode.
- The voice code (upload_input) and the commit that added its check (2c9ee4687, title only): states the risk with
  'might', cites no observation.
- The agent prompt code (prompt_session in crates/farhelm-supervisor/src/service/core.rs, about 12945-13070) and its
  tests (about 22120-22425): refuses a waiting target, and separately refuses when bracketed paste is off because 'the
  program would read the prompt as typed keys, and its newlines as submits'. The tests use a raw cat recorder with
  injected activity, not an agent.
- The waiting screens under crates/farhelm-supervisor/tests/fixtures/screens for claude, codex and muse: text only, with
  no record of terminal modes or of any input's effect. They do show what the questions advertise: Codex 0.159.0 and
  0.166.0 label choices '1. Yes, proceed (y)' and '2. Yes, and don't ask again for commands that start with ... (p)';
  Muse 1.5.1 labels '1. Allow this stage once (y)' and '2. Always allow in this workspace (p)'; Claude numbers its
  choices. An inserted path normally contains such letters or digits, for example the p in pasted-1.png.
- scripts/capture-agent-screens.py, codex_composer: with a Codex menu open, 'text typed then lands in the menu (which
  can navigate away to its Agent Command Center)'. That is about typed keys, not a marked paste, and about the trust
  menu, not a permission question.

Missing premise: whether a supported agent's permission question has bracketed paste off, or acts on characters inside a
marked paste when it is on.

What would settle it: observing one agent's permission question, its paste mode included, while a path is pasted into
it. That needs a real agent run, which this review does not do.

How to verify the established part: hold an ordinary upload's answer, set the session to Waiting, answer the upload; the
path is sent. No test covers that order.

Fix: use the voice rule here too, showing the path in the strip for a Waiting agent.

Confidence: the typing is confirmed from source, not executed; the harm is unverified.

Possible cover: R-FSQB0 specifies insertion at the current cursor.
