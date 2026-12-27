# Product council

The product council decides product questions so that fewer of them wait for the maintainer. Three models from different
families answer a question independently, debate where they differ, and end with a decision or a recommendation. Every
result is logged, and the maintainer spot-checks the log.

The council is used when the maintainer asks for it, or when a flow's own instructions say to. Nothing here changes who
decides in a flow whose instructions don't mention it.

Two flows show the maintainer the council's opinion by default: the landed-plan review, on every plan with something
left over (`plans/.agents/reviewing.md`, "The council's opinion"), and triage of review feedback, on every question it
asks (`review_feedback_queue/.agents/triage.md`, "The council's opinion"). In both, the council never acts on its own
and the `council:` feedback picker decides nothing, however confident the opinion is. In landed-plan review, the
maintainer can explicitly adopt the council's recommendations as their own decision by choosing one of the plan picker's
council-following buttons (`approve-follow-council` or `approve-follow-council-confident`).

## Files

- `product-council/PRINCIPLES.md`: what the council weighs. Every member reads it.
- `product-council/seats.json`: the exact models on the council. Move a seat to a newer model of the same line when one
  is released, in a PR of its own.
- `product-council/.agents/convening.md`: running the council. The session that convenes it (the chair) reads it.
- `product-council/.agents/member.md`: what each member is told. The script points members at it.
- `product-council/.agents/reviewing.md`: the maintainer's review of past decisions, and changing the principles.
- `product-council/decisions/`: the log, one file per question.
- `scripts/product-council.ts`: runs the members, checks records, and lists the log.

| You are                                         | Read in full, besides this file                                         |
| ----------------------------------------------- | ----------------------------------------------------------------------- |
| Putting questions to the council                | `product-council/PRINCIPLES.md`, `product-council/.agents/convening.md` |
| Going through its decisions with the maintainer | `product-council/PRINCIPLES.md`, `product-council/.agents/reviewing.md` |
| Answering as a member                           | `product-council/PRINCIPLES.md`, `product-council/.agents/member.md`    |

## Write for someone who has not seen the code

The maintainer has to be able to judge a decision without opening the code. This is the most important writing rule
here, and it covers briefs, members' answers, decision records and review pages alike.

Always lead with the product: what the user is doing, what happens, what goes wrong if something does, and what the
decision changes for them. Someone who uses Farhelm and has never read its source should be able to say from those parts
alone what the question was and what was decided. No function, type or file names, internal flags, rule IDs or private
state names belong there. If a question has no visible effect on the user, say that plainly instead of dressing up the
mechanism as one.

Implementation detail comes afterwards, and only to explain the reasoning: "this would be slightly better for the user,
but it isn't worth it, because it needs a second copy of the state that has to be kept in step." Introduce any internal
part you need by what it does.

## Outcomes

- **Confident**: all three members reached the same decision, all three are confident in it, and it has no avoidable
  limit that matters.
- **Tentative**: two of the three agree, or all three agree but at least one is unsure or the decision has an avoidable
  limit that matters.
- **Deadlocked**: no two members agree, or they agree that a missing fact decides the question and nobody can establish
  it.

A limit is anything the user would still run into, miss or be surprised by if Farhelm did what was decided. It is
avoidable when it follows only from how the code works today, or from the choices the council was given, and nothing
fundamental requires it. All three members can agree on a decision with such a hole in it, and be sure of themselves,
because each of them saw the hole and took it as given. That is why the outcome is tentative at best.

An avoidable limit matters when a typical user would plausibly run into it and be bothered by it. Almost every decision
leaves some small inconvenience behind, and those don't need the maintainer. They are still listed, so that the
maintainer can see what was considered small.

Agreement is not proof. The models share blind spots, and members can give in during a debate, so a record always shows
the first, independent answers next to the final ones.

## What the caller may do with an outcome

For a blocked plan, the maintainer delegates the product choice to the landing monitor on either a confident or a
tentative outcome, including on a reserved question. Still mark reserved questions. The exception covers only the
product choice. It grants no separate required authorization. A deadlock keeps the plan blocked and the monitor notifies
the maintainer. Follow `plans/.agents/landing.md`, "Answering blocks", including the record on main and the account in
the plan and its report. This exception does not apply to review of already landed plans or to triage.

Other callers follow these rules.

- A **confident** decision may be acted on without asking the maintainer, once its record is on main, unless the flow
  that asked says otherwise.
- **Tentative** and **deadlocked** ones go to the maintainer, with the council's recommendation or the competing
  positions.
- A **reserved** question goes to the maintainer whatever the outcome. The council may still advise on it. A question is
  reserved when its answer drops or reverses a feature or behavior the maintainer asked for, risks losing user data or
  weakens security, is irreversible or published, or needs a required authorization (`AGENTS.md`, "Unattended runs").

The council settles what the product should do. It never authorizes a step that needs its own permission, such as
publishing, releasing, deleting or merging code, and a decision that changes a spec rule still goes through the usual
spec change. In an unattended run, a question that goes to the maintainer is handled like any other (`AGENTS.md`,
"Unattended runs").

## A missing model stops the council

If a member can't be launched, fails, or returns no usable answer, stop. Don't go on with two members, substitute
another model or lower the effort. Something is wrong, and it needs to be found. Report which model failed and how.
Relaunching is fine once you know the cause and have fixed it. Only the maintainer can decide to go on without a member,
and the record then says so.

## The log

Records land on main in a PR of their own that touches only `product-council/decisions/`. Merging such a PR needs no
approval from the maintainer. That covers nothing else: changes to the principles, these instructions, the seats or the
script are ordinary PRs.

A record is history. After it lands, only the maintainer's review is added to it. If a later decision replaces it, the
new record says so. The repository is or may become public, so `plans/AGENTS.md`, "Public-repo hygiene" applies to
records.
