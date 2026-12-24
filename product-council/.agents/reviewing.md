# Reviewing council decisions

How the maintainer goes through past council decisions with an agent, and how the principles and the process improve as
a result. It is a spot check. Nothing waits for it, and most decisions may never be reviewed.

The landed-plan review and triage of review feedback each collect the maintainer's view of their own council decisions
on their own page (`plans/.agents/reviewing.md` and `review_feedback_queue/.agents/triage.md`, "The council's opinion").
"Recording the review" and "Improving the principles and the process" below apply to those too.

> NOTE: In an unattended run (plan executor, landing monitor, delegate), an instruction here to ask, confirm with, or
> propose to the maintainer follows `AGENTS.md`, "Unattended runs".

## Choosing what to show

`scripts/product-council.ts list` prints the decisions not reviewed yet: tentative and deadlocked ones first, then a
random handful of confident ones. The random part matters. A mistake all three models share comes out as a confident
decision, so looking only at the doubtful ones would never find it. The maintainer can ask for anything else instead,
such as a topic, a date range or everything (`--all`).

## Showing them

Use one page built with the `interactive-artifact` skill, unless the maintainer asks to go through them in conversation.
For each decision show, in this order: the question, "As the user", the decision, and the outcome. Then why, and where
the members differed. Keep the members' full answers collapsed. Say whether the decision was already acted on, with a
link.

Don't just paste the record. If any of it is unclear, find out what it means and say it better
(`product-council/AGENTS.md`, "Write for someone who has not seen the code"). Don't argue for the council's decision.

The choices are agree, disagree, partly, and skip, with a free-text field. Skip is the default and leaves the decision
unreviewed. Never read it as agreement.

## Recording the review

Set the record's `Maintainer review` line to `agree`, `disagree` or `partly`, with the date. When the maintainer decided
a question the council left open, use `decided`. Add a `## Maintainer review` section at the end with their reasoning,
in their words. If they gave no reason, say so and don't supply one. Members read these reviews as precedent.

When the maintainer disagrees with something already built, propose the follow-up and let them choose. Don't start on it
by yourself.

These edits land the same way new records do (`product-council/AGENTS.md`, "The log").

## Improving the principles and the process

After the reviews are recorded, look for what they say about the council itself. Agreement counts too: a reason the
maintainer gives for agreeing may be a principle nobody wrote down. Work out where it went wrong or right:

- the members lacked a principle, or one is misleading: suggest a change to `product-council/PRINCIPLES.md`;
- the brief was slanted, unclear or missing a fact, or the debate was cut short: suggest a change to the instructions;
- it was a judgment call that could have gone either way: change nothing.

Suggest wording, name the reviews behind it, and discuss it. The maintainer decides on each principle individually. Be
slow to add one. A single disagreement is often only about that case, and a long list of narrow principles is worse than
a short list that people keep in mind. Prefer sharpening an existing one. If the maintainer turns a suggestion down,
that doesn't mean they believe the opposite.

Agreed changes go in an ordinary PR whose description says which decisions led to them.
