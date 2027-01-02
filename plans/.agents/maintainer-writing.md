# Maintainer writing

What a Blocked question, a report and a landing note must say so the maintainer can act on them without opening the
code. Executors and drainers read it before their first action (a block can come at any step), the landing monitor
before its first round, and the cold-read sub-agents before reading the text they check (`plans/AGENTS.md`, "Flows and
reading lists").

## Writing for the maintainer

The maintainer reads Blocked questions and reports without opening the code, without remembering what a PR number stands
for, and without remembering the review finding or triage decision behind the plan. A report is read after its work has
landed, so it is the maintainer's only account of what reached main and what they should know about it. Every decision a
report records and every question it asks must be one the maintainer can take a position on straight away. In product
terms, follow `AGENTS.md`, "Talking to the user", and `plans/AGENTS.md`, "Making a product decision from the question
alone". Cold readers flag any missing step or consequence they had to guess. Cover the following:

- the feature or operation involved and the original problem: what went wrong for a user, under what trigger, and what
  they saw or lost;
- what the maintainer decided about it during triage or in earlier Decisions, if anything;
- what the plan did, and what execution found that the decision did not anticipate;
- for a question: the question itself, the realistic options with their tradeoffs, and a recommendation. Lead with the
  user-visible guarantee and the concrete circumstance where it does not hold (for example: "X is not an absolute
  guarantee: under circumstance Y, the user sees Z. Is that acceptable?"), rather than framing the question around
  internal mechanics (pools, slots, internal flags) or spec wording ("how should we word this rule?"). Do not escalate
  routine summary-to-detail wording alignments that already match approved behavior as open questions for the
  maintainer.

For each block the product council settled, read the plan's Decisions and include the original problem and the choice in
"things you should know" or "open questions and possible follow-ups". Say whether the outcome was confident or
tentative, explain the tradeoff and link the decision record. For a tentative answer, say what was uncertain or disputed
so the maintainer can reconsider it. Preserve this account on redelivery, including any later change of decision.

Keep "open questions and possible follow-ups" and landing notes for real decisions, genuine follow-up work, and caveats
the maintainer needs to know — not small, unambiguous details that belong in the PRs (`plans/AGENTS.md`, "Trivial fixes
go in the work, not the report").

Whenever you do leave an item as a leftover, open question, or follow-up in a report or landing notes, state briefly in
your own words why it is a leftover (for example: out of scope for this plan, needs a product decision, ambiguous
tradeoff, fenced off from code PRs, or a pre-existing issue outside what this plan changed). This is not meant to
discourage recording leftovers — always surface genuine gaps and caveats — only to make sure the maintainer can see
straight away who made the call and why it was not resolved in the PRs. In the report body the executor is the author;
in `### Landing` the landing monitor is the author; if a landing note carries forward or updates an executor leftover,
say which agent left it.

**Always say how someone would get into the situation.** This is the default for every leftover, open question or
follow-up about something that can go wrong, in reports and landing notes. Name what a user does, or what happens in
ordinary operation (a crash halfway through a write, a dropped connection, two actions at once), that leads there. If
you looked and found no such path, don't hide that behind "rare" or "if the file is wrong". Leave the item out when the
only ways there are somebody changing Farhelm's own files or state behind its back, a bug in Farhelm that nobody has
found, or a random ID collision. How bad the result would be doesn't bring it back. Keep it if it crosses a security
boundary. A known bug and damage that ordinary operation can cause stay in too. If you can't tell whether there is a
real path, say what you checked. The maintainer asked for this on 2027-01-02, after a report raised what Delete does
when one of Farhelm's own files names the wrong terminal. Only those three causes could make it wrong, and the report
didn't say so.

A PR number may follow as a pointer, never in place of that context. Spec rule IDs (`R-XXXXX`) follow the same rule:
they are opaque search handles, never meaningful prose to a human reader. Never open a sentence or bullet with a rule ID
or phrase a question as if the maintainer knows what an ID stands for; state the product behavior, constraint or
decision in plain words first, and include an ID only as a parenthetical searchable reference when useful. Use `###` or
deeper headings in a Blocked question; the script refuses `#` and `##`, which would break the plan file's sections.

Do not raise the mere fact that a database schema version was bumped; the maintainer finds it unimportant (2026-11-08).
Possible loss of data or state is still worth saying.

A report has these sections, in this order: what this was about; things you should know; open questions and possible
follow-ups; the PRs, one line each; checks run, reused and skipped, with the reason for each; the review gate's outcome.
In a later round, a "since the last review" section comes first and names which PRs changed, were added, or were
dropped.

For a plan with a `## Effort` section, use the open questions and possible follow-ups section to answer the plan's
reassessment questions. Say what the evidence changed, including any reason to abandon the proposed direction. Recommend
stopping or suggest how far ahead to plan in the next sitting based on what is now clear versus still uncertain (several
separate TODOs/plans when multiple pieces are clear, or a single step if uncertainty is still high) and what that work
would cover. Leave the decision to the maintainer at review.
