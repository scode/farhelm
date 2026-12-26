# Should advice that risks work or weakens protection always give a safer route first?

- Outcome: confident
- Reserved: yes, possible loss of work or unintended access
- Asked by: triage of `agent-yolo-refusal-only-offers-loosening.md`, `spawn-recipe-template-advice-drops-sandbox.md`,
  `agent-advised-to-delete-unreadable-template.md`, `uninstall-lsof-lists-harmless-sessions.md`
- Commit: 0ec6dee808d0d9e7eda02aabd11fdcc698bd45f0
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-26

## The question

Should advice that risks work or weakens protection always give a safer route first? On Dec 24 you chose “Fix them all”
for misleading messages. The current refusal may still need to explain the host setting.

## As the user

After refusing a request, Farhelm can suggest loosening permissions, deleting a template, leaving a sandbox or quitting
a process that backs a live session.

## Decision

Correct all four messages. Give safer launch choices first, keep sandbox launches isolated, direct the user to edit
private commands, and distinguish session processes from possible Mac uninstall blockers.

## Why

A refusal should not steer someone into removing a protection or losing work. Some agents have no guarded mode.
Identifying an actual blocker can still take investigation.

## Where the members differed

All three agreed immediately. They differed on whether finding the exact blocking process could be automated.

## Members' answers

### A, first answer

#### As the user

I ask an agent to start a helper and Farhelm refuses. The agent passes on the only advice it got: turn off a safety
question, drop the sandbox, or delete my template. I assume Farhelm knows best, so I do it. Afterwards I have less
protection, or a command I wrote is gone. I'd want the safe route first and the reason I was refused.

#### Decision

Correct all four. Each message says what caused the refusal and offers the route that keeps my protection and work, with
a looser setting last and only where it's needed.

#### Why

You already chose to fix every misleading message, and these cost more than confusion.

- **YOLO refusal (6):** Farhelm knows which cause applies but lists all three. Goose, for example, has safer modes the
  message never mentions. The manual's "Nothing you pass changes that" is wrong there too.
- **Sandbox template (8):** the message says the template "sets a host", which it doesn't.
- **Hidden command (9):** the manual says agents can't copy such a template, yet also advises recreating it. Its advice
  for removing a field needs the same correction.
- **Uninstall (37):** the source confirms that session processes don't block uninstall. Saying how to recognize them is
  harmless even if a Mac never lists them, so waiting for evidence gains nothing.

These are mostly wording changes.

#### What the user would still run into

- Agents that only run in YOLO, such as Pi and OpenCode, still need the host setting. This is necessary, because they
  offer no safer mode.
- I have to edit a template with a hidden command myself. This is avoidable by showing agents the command, but commands
  can hold private details. It's small, because the message sends me to Templates.

#### Doubts

Mac output for item 37 is unobserved, so the wording should say "may also list".

Option: A Confidence: confident Limits: small

### B, first answer

#### As the user

I ask my agent to start a helper or change the model in a template. If Farhelm refuses, I expect the suggested remedy to
preserve the rest of my setup. I wouldn't expect to give every agent on a machine more freedom, lose my sandbox, or have
to reconstruct a command I wrote months ago.

Likewise, if uninstall tells me which program to quit, I'd trust that advice with my running sessions.

#### Decision

Correct all four messages. Give the safest applicable remedy first, explain when the host setting really is required,
and distinguish possible uninstall blockers from processes keeping sessions alive.

#### Why

The remedy should fit the refusal. Goose offers safer modes. A copied command Farhelm cannot verify may be replaceable
with a fresh launch using the same choices. A recipe needs a create without a host or retry key. A command template
needs editing in Templates, where the user can see both commands.

The Mac case deserves the same treatment. Session processes deliberately take no version lock. The suggested `lsof`
command doesn't filter for lock holders. That's enough reason to qualify the advice even without observing Mac output.
Explain how to recognize the session processes by their full command.

These are small corrections consistent with the maintainer's decision on misleading messages.

#### What the user would still run into

Some launches have no safer equivalent. An agent also cannot reconstruct command text it was never given. Both are
necessary limits.

Identifying an uninstall blocker may still take investigation. Automating lock-owner identification would help, but this
inconvenience requires both a blocked uninstall and ambiguous results.

#### Doubts

The exact Mac output remains unverified. The advice should say session processes _may_ appear.

Option: A Confidence: confident Limits: small

### C, first answer

#### As the user

An agent's launch is refused and the only remedy tells me to turn on YOLO for the whole machine, even when a safer
option or fresh launch would work. Another agent tries to spawn from my sandbox template and is told to launch on a host
instead, dropping the sandbox. A third follows advice to delete and recreate a template whose command it cannot see,
wiping out my saved command. On a Mac, the command uninstall gives to find blockers also lists my live sessions, so
following "Quit it" kills active work without unblocking uninstall.

#### Decision

Fix all four. Name the actual cause and safer launch choices first; tell agents to launch sandbox templates without a
host; tell users to edit command templates in Templates instead of telling agents to delete and recreate them; and warn
in uninstall's refusal that the listed processes include running sessions that do not block uninstall.

#### Why

Users follow error advice closely, so wrong advice turns safe refusals into lost work or weaker host security, matching
the Dec 24 "fix them all" ruling. All four are small wording changes where the code already knows the cause
(`check_agent_wrapper`, `resolve_with`, `changes_launch_kind`, `hold_versions`), plus manual updates. Discarding 37
(Option B) leaves a real trap: `hold_own_version` confirms `internal terminal-host` and `internal agent-host` run from
the version binary without locking it, so warning users to ignore those entries in full command lines is safe without
Mac-specific `lsof` flags.

#### What the user would still run into

- Uninstall still cannot name the exact blocking process, because OS file locks do not expose the holder (necessary).
- Agents still cannot edit command templates' commands or switch their launch kind, because command text is
  intentionally withheld from agents (necessary).
- Copying pre-update sessions still requires a fresh create rather than cloning directly, since Farhelm cannot verify
  old command lines (necessary).

#### Doubts

Actual macOS `lsof` output was not observed, so 37's text should rely on checking full command lines rather than
unverified `lsof` flags.

Option: A Confidence: confident Limits: necessary

## Maintainer review

The maintainer agreed and gave no reason. In triage they chose all four message corrections. No part of the
recommendation was excluded.
