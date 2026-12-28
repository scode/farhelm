# Convening the council

How to put questions to the product council and log the result. You are the chair: you prepare the questions, run the
rounds, check facts and write the records. You don't vote, and you don't tell the members what you would do.

> NOTE: In an unattended run (plan executor, landing monitor, delegate), an instruction here to ask or tell the
> maintainer follows `AGENTS.md`, "Unattended runs".

## Choosing the questions

Bring questions about what the product should do. Drop what already has an answer: a spec rule that settles it in so
many words, a fact you can look up, or a bug whose fix involves no choice. Check that the problem is real first. A
council that debates a wrong claim wastes everyone's time.

Mark each question that is reserved (`product-council/AGENTS.md`, "What the caller may do with an outcome").

Put related questions together, up to eight in one brief, so members can read the same code once. Keep unrelated ones in
separate briefs, which can run at the same time.

## Writing the brief

Make a run directory inside your scratch directory (`AGENTS.md`, "Agent scratch space") and write `brief.md` in it. Each
question gets:

```
## Q1: <the question, in the user's terms>

What the user is doing, what happens today, and what goes wrong or could be better. How often this would really come up,
if you know.

Options:

- A: what the user would get, and roughly what it costs.
- B: ...

Evidence: what you checked and what you couldn't. File paths and other pointers for members go here, not above.
```

Before you write the options, find out what the question is really about. If something isn't working well, trace why it
happens. If it's about something new, work out what the user is trying to get done. Then make sure at least one option
deals with that directly, even when it means changing a part of Farhelm that the question didn't mention. Options that
only extend whatever code the question came up in are how a council ends up agreeing on the wrong fix. If there is no
such option, say why in the evidence.

Look for what the maintainer has already ruled on the same subject, and put it in the evidence with its date and their
words. Search `TRIAGE_OUTCOMES.md`, `TRIAGE_OUTCOMES_ARCHIVE.md` and the maintainer reviews in
`product-council/decisions/` by subject. Without it, the council may recommend reversing a ruling without knowing it.

Follow `product-council/AGENTS.md`, "Write for someone who has not seen the code". Include doing nothing as an option
where it is one. Describe every option fairly, and don't hint at a favorite: no recommendation, no "simple" next to one
option and "invasive" next to another unless you checked it. If a reviewer or a plan recommended something, leave that
out too.

## Running the rounds

```
scripts/product-council.ts round <run-dir> --commit <rev>
```

The first call makes a private copy of the repository at that commit and asks all three members at once, without showing
them each other's answers. It writes each answer to the run directory and prints where each question stands. Run it in
the background and wait for it to exit. It removes unreviewed council decisions from the copy, so that the council
doesn't end up citing itself.

A failure stops the council (`product-council/AGENTS.md`, "A missing model stops the council").

After each round:

- Read every answer. The script compares option letters only. Two members who picked `other` may mean the same thing or
  not, and two who picked the same letter may want different things. The outcome depends on what they decided, so
  correct the script's view where it is wrong and say so in the record.
- Look at every limit the members name, and at the ones they missed. If a member calls a limit necessary and the reason
  is only how the code works today, treat it as avoidable. If a member calls a limit small, check that against how
  people really use Farhelm. Losing something the user made is not small just because it's only text; weigh how much is
  lost and how often.
- A question where all three agree, all are confident and there is no avoidable limit that matters is finished,
  including after the first round.
- For the rest, check any fact the members disagree about yourself. Write `debate-2.md` (then `debate-3.md`) in the run
  directory, naming the questions still open, the point of disagreement or the avoidable limit that matters, and the
  facts you established. State facts only, never which side they favor. Then run the same command again. It resumes the
  same three members and gives each of them the others' latest answers.

There are at most two debate rounds. Stop earlier when a round moved nobody and there is no new fact to add. Then settle
the outcome from the final answers, per `product-council/AGENTS.md`, "Outcomes".

## Writing the record

Write one file per question, `product-council/decisions/<YYYY-MM-DD>-<short-name>.md`. Start it with
`scripts/product-council.ts draft <run-dir> <question> <short-name>`, which fills in the header and the members' exact
answers. Questions that will be judged as one can share a record: name them all, separated by commas. In a shared record
every part covers each question in turn, Decision gives each its own outcome, and the `Outcome` line is the least
certain of them. The finished file looks like this:

```
# <the question, in the user's terms>

- Outcome: confident | tentative | deadlocked
- Reserved: no | yes, <which part of the test it meets>
- Asked by: <the flow or request it came from>
- Commit: <the commit the members read>
- Members: A <model> <effort>; B <model> <effort>; C <model> <effort>
- Maintainer review: not reviewed

## The question

## As the user

## Decision

## Why

## Where the members differed

## Members' answers

### A, first answer

### A, final answer
```

- **The question**, **As the user** and **Decision** are for a reader who has never seen the code. They describe what
  the user is doing and the choices the council had, the realistic situation, and what the user gets. Decision also
  names every limit the user would run into, says whether it is avoidable and whether it is small, and says why an
  obviously nicer alternative was turned down. For a tentative outcome, Decision is the recommendation. For a deadlock,
  it is the competing positions, one line each.
- **Why** starts with the effect on the user and then gets to cost. Implementation detail is fine from here on.
- **Where the members differed** says how they first answered, what moved during the debate and what didn't, and the
  best argument against the decision. When they agreed from the start, say that in a line. Include any correction you
  made to the script's comparison.
- **Members' answers** holds their answers to this question word for word, one heading level down from how they wrote
  them (or more, to stay below these headings). Skip the final answer when there was no debate. Remove only what
  public-repo hygiene requires, and mark the spot.

Then have a sub-agent that knows nothing about the work read only the first three sections of each record. Ask it what
the user is doing, what the problem is, and what was decided. If it can't say, or has to guess, rewrite and ask a new
one. This step is not optional: agent jargon is what makes these decisions impossible to check.

Run `dprint fmt` on the records and `scripts/product-council.ts check`. Then land them in a PR of their own, titled
`chore(council): record <what was decided>`. You may mark it ready and merge it yourself.

## Reporting back

Tell the caller or the maintainer what was decided, starting with anything that needs the maintainer. Give each decision
one or two sentences in user terms, its outcome, and a link to the record. Then delete the run directory.
