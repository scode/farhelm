### What this was about

When you return to an Antigravity (ACP) session, a folded command can hide a failure and a new prompt can make ongoing
work look finished. The audit checked what Farhelm can tell from the documented interface. It records the evidence and
decisions for review in [the effort brief](../../efforts/direct-agent-experience.md#interface-audit-findings). No
behavior or rules changed.

### Things you should know

- Keep command results expanded. A completed execution means the tool succeeded. Neither
  [ACP v1](https://agentclientprotocol.com/protocol/v1/tool-calls) nor
  [Google](https://antigravity.google/docs/ide/extensions/acp/) guarantees exit zero or a usable exit field for this
  integration.
- Google says another prompt steers the same turn. Farhelm starts a new one, ignores the earlier reply and carries
  active tools forward. It can miss an error or reset the clock too early. The rolling docs don't establish reply order
  or background process survival across supported CLI versions.
- Guarded prefers Auto, which can approve edits and safe commands. Google documents both Auto and Default. It gives no
  guarantee that looking for words like “skip” in a label identifies a permission bypass. A mode change reported only
  through configuration can escape detection.
- A question in chat doesn't trigger Waiting. Only a permission request does. Google supports separate question forms
  that Farhelm doesn't request.

### Open questions and possible follow-ups

The maintainer asked for evidence before changing the adapter. The following choices affect permissions, interaction or
recovery and were left for review.

- Plan permission handling and prompt handling separately in the next sitting. Prefer exact documented mode IDs through
  configuration, pausing prompts on unknown modes even if fewer switches work. Queue prompts until the previous reply
  for now. Immediate steering preserves responsiveness but needs documented rules for matching replies.
- Reject incompatible protocol versions. Refuse to reopen if the returned conversation ID differs from the saved one.
  Otherwise later prompts could go to a different conversation. A new conversation can work live yet have an ID Farhelm
  can't save. Prefer warning that Restart can't recover it over refusing live use.
- Use documented setting IDs and leave missing values unconfirmed even if a choice can't carry over. Send instructions
  only with negotiated append support. That may leave sessions without Farhelm guidance, but the current custom field
  has no verified delivery guarantee.
- The transcript plan can proceed with command results open and without the conditional command outcome change. Defer
  timing that needs reliable turn boundaries. Consider separate question indicators later because they need a product
  decision on how to distinguish them from approvals. The separate investigation covers whether Antigravity reliably
  identifies active subagents so they can stay visible above the prompt. This audit covered the parent session only.
  Defer direct Codex support until the Antigravity surface shows current work and pending approvals clearly across
  reconnects.

### PRs

- [#5845](https://github.com/scode/farhelm/pull/5845/changes) records the interface audit and removes its TODO.

### Checks run, reused and skipped

- Passed `dprint check efforts/direct-agent-experience.md TODO.md` for formatting,
  `python3 -B scripts/todo-picker.py check` for assignments and `python3 -B scripts/spec-for check` for structural
  checks (zero errors, 425 warnings across the repository).
- No checks reused. No executable changes, so no runtime tests. No opt-in live trials. Observations alone can't
  establish support.

### Review gate

Opus 5.5 at high effort reviewed the audit. Corrections cover the older mode interface, question forms, permission
rules, configuration and version caveats. The combined PR and whole-stack spec review was clean at `7c23143bb2b7`. It
recorded the existing gaps described above. The in-app wording review was skipped because no in-app text changed.

### Landing

#### What else landed

This round landed two plans, this one first and then `antigravity-subagent-event-contract` (#5844), which records
whether Antigravity reliably reports its subagents. Both add a section to the same effort brief, the Antigravity and
direct-agent planning notes, and each removes its own TODO entry. Since this plan's stack was based, main gained only
plan queue bookkeeping. This plan's change merged exactly as delivered apart from the one fix below. A separate reviewer
read the two plans against each other. Each removes only its own TODO entry. The two sections, written independently,
agree on what Farhelm does today. Their wording differed in two places, which the landing aligned in the brief; each
plan's notes describe the fix made to its own section.

#### The landing's spec review

It ran in full on the rebased change, because two plans landed in this round. It found no broken rule and nothing that
needs the maintainer. It checked every rule the brief cites against the spec on main, and spot-checked the brief's
account of how the adapter behaves today against the code. It found nothing inaccurate in either. The brief changes no
rule and no behavior, as planned.

#### Fixes the landing made

- **Where Waiting comes from.** The brief said only a pending permission request puts an Antigravity session in Waiting.
  The other plan's section adds that the app also shows a blocked session as Waiting. The landing now says the
  permission request is the only cause "at the supervisor", so the two sections agree (in #5845). No further spec review
  was needed: the fix touches no rule the full review had not already covered.

#### Left over

- **Two code comments the audit contradicts.** The spec reviewer noted that two comments in the Antigravity adapter
  state things the audit found unsupported. One says ACP requires every agent to ignore unknown extension fields, which
  Farhelm relies on to send its instructions. The other says every supported Antigravity version accepts a prompt
  mid-turn. The landing left them as they are, because the right wording depends on your answers to the audit's
  "Decisions for review" (whether to keep sending instructions that way, and how to handle prompts during a turn). The
  plan that acts on those decisions should correct them. This is not recorded in the brief or TODO.md; ask for a plan
  follow-up entry if you want it tracked.
- **A link to check.** Both new sections link the Codex app-server documentation at `learn.chatgpt.com/docs/app-server`,
  while the older part of the brief uses `developers.openai.com/codex/app-server/`. A reviewer noticed and did not check
  which is current. The landing left both, because checking means reading the vendor's live site, which is outside a
  landing's checks. It is worth a glance when you next revise the brief.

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
