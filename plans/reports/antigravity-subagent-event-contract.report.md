## What this was about

When you come back to an Antigravity (ACP) session, can Farhelm show which subagents are still working and which need
you? A delegation call can finish while a child keeps working. Treating the end of that call as the end of the job would
hide active work.

You asked for a documentation check before planning pinned rows. The findings and sources are in
`efforts/direct-agent-experience.md`, under “Subagent event contract findings”. This changes no session behavior.

## Things you should know

Keep the delegation visible as a tool call. Antigravity CLI 1.6.1 can keep a turn open after a reply for non-daemon
work. That tells us why the session might still show Running, but doesn't identify an active child. ACP v1 lets a client
opt into child updates. Farhelm doesn't currently opt in, and Google doesn't promise to send them even if we do.

Google describes forwarding child requests in two modes, including Guarded's fallback. It doesn't specify the child
identity on those requests or promise the same forwarding in Guarded's preferred mode or YOLO. Show the actual
permission request without guessing who asked. A hook event gives no authority to approve anything.

Hooks can identify distinct conversations under one root. They can miss events, can't reliably link a child to an
assignment and offer no way to recover the current set after a disconnect. The existing terminal plugin can run in ACP
too, but its capture store keeps only the latest report and direct sessions refuse hook capture.

## Open questions and possible follow-ups

I recommend stopping at the tool call for Antigravity subagents. Revisit pinned rows when Google documents current child
state and recovery. A confirmed child could have a neutral label even if the assignment is unavailable. An alternative
would be a record of activity seen so far. I'd skip it because a missed stop could leave a misleading impression of
ongoing work. Any new hook setup needs your approval first. Terminal hook opt-in doesn't cover ACP.

Continue the separate transcript and timing plans where the interface audit supports them. Neither needs a live child
list. Leave direct Codex work until the shared display is ready to assess. Codex can expose child threads independently
of calls, so this limitation needn't carry over.

## PRs

- [#5844](https://github.com/scode/farhelm/pull/5844/changes) records the evidence and removes the investigation TODO.

## Checks run, reused and skipped

- Passed `python3 -B scripts/todo-picker.py check` for the effort and remaining assignments.
- Passed `dprint check TODO.md efforts/direct-agent-experience.md` and `git diff --check` for formatting and whitespace.
- Passed `python3 -B scripts/spec-for check` for rule references and structure (425 warnings, zero errors).
- Reused no checks. Skipped runtime tests because only Markdown changed. No live probes or hook installation.

## Review gate

Opus 5.5 at high effort reviewed the sources and code references. I corrected the findings, including the limits on
forwarded requests, what a held turn means, and which recovery features depend on provider versions. The combined PR and
whole-stack spec review was clean at `b03dafaf57ee`. No warning concerned this change. Skipped the in-app wording review
because no app or CLI text changed.
