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

### Landing

#### What else landed

This round landed two plans, `antigravity-acp-interface-audit` (#5845) first and then this one. The audit checks the
Antigravity adapter's assumptions against the documented interface. Both add a section to the same effort brief, the
Antigravity and direct-agent planning notes, and each removes its own TODO entry. Since this plan's stack was based,
main gained otherwise only bookkeeping: the plan queue's own files and new review feedback entries (#5846), none of
which this plan touches. The only conflict was in the brief, where both plans append a section at the end. The landing
kept both, the audit's section first and this plan's section after it, untouched by the conflict resolution (the one
wording fix below is separate). A separate reviewer compared the result with both plans as delivered and confirmed that
nothing was lost or duplicated. It also found that each plan removes only its own TODO entry. The two sections, written
independently, agree on what Farhelm does today. Their wording differed in two places, which the landing aligned in the
brief; each plan's notes describe the fix made to its own section.

#### The landing's spec review

It ran in full on the rebased change, because two plans landed in this round. It found no broken rule and nothing that
needs the maintainer. It checked every rule the brief cites against the spec on main, and checked the brief's account of
how the adapter and the terminal hook plugin behave today against the code. It found nothing inaccurate in either. The
brief changes no rule and no behavior, as planned.

#### Fixes the landing made

- **YOLO and the CLI's own permission rules.** This section said YOLO approves every tool permission request. The
  audit's section, citing Google's permission documentation, says explicit deny and ask rules still take priority over
  YOLO. Read on its own, this section suggested a YOLO session could never stop to ask. The landing added that caveat
  with a pointer to the audit's section (in #5844), as both the cross-plan reviewer and the spec reviewer suggested. No
  further spec review was needed: the fix touches no rule the full review had not already covered.

#### Left over

- **A link to check.** This section links the Codex app-server documentation at `learn.chatgpt.com/docs/app-server`,
  while the older part of the brief uses `developers.openai.com/codex/app-server/`. The landing left it because checking
  which is current means reading the vendor's live site, which is outside a landing's checks (the audit's notes record
  the same item for its section).

#### Checks

Checks run now, on both plans stacked on the latest main (the final revision that merged):

- `python3 -B scripts/spec-for check` (no errors; the only warnings naming a file these plans touched are older ones
  about rules elsewhere that mention TODO.md)
- `dprint check TODO.md efforts/direct-agent-experience.md`
- `python3 -B scripts/todo-picker.py check`
- `git diff --check` on the round's changes

After the merge, the landing confirmed that main matches the tested tree outside the plan queue's own files.

Reused: none. The executors ran the same Markdown checks on their own branches, but the landing's conflict resolution
and its two wording fixes changed the brief, so the landing ran them again.

Skipped: every runtime test, because both plans change only Markdown (the TODO list and an effort brief), with no code,
generated file or executable example. No live Antigravity trials, for the same reason. On-demand CI was skipped because
landing does not require it.
