# Spec-compliance review

NOTE: This is not a code review. It checks one thing: whether a planned change or a diff agrees with the rules in the
module spec tree, and whether the spec tree still tells the truth after the change. Bugs, design and style belong to the
ordinary reviews, which keep running beside this one.

The rules live in the module spec tree: each module's CONTRACT and INTERNALS, the product parts in the root `CONTRACT/`,
and the shared contracts in `SHARED/` directories. `scripts/spec-for` says which of them apply to a set of paths, a diff
or a product part. Routing is mechanical and can be wrong: a manifest can under-declare what a module implements, a rule
can sit in the wrong file, and a change can affect a promise its paths never touch. A review that only reads what
routing handed it inherits those blind spots, so this review also looks for what routing missed and says how to fix the
routing.

The reviewer is read-only and never asks the maintainer anything. Findings that need the maintainer go back to the
calling flow, which routes them (the planning questions page, the block path, or the user in an interactive task).

## When it runs

- **Planning**, mandatory: on the drafted plan, before its up-front questions go to the maintainer, so the questions it
  raises go on the same page; and again on the written goal file when the maintainer's answers changed the planned
  behavior. A problem caught here costs a paragraph; caught during execution it costs a rebuilt stack.
- **Execution**: on the plan's whole stack before delivery, and on any PR that edits a spec file.
- **Landing**: once per plan after its careful rebase.
- **Any other change** that edits a spec file or changes behavior a rule describes, when its task asks for this review
  (an interactive PR, a triage outcome, a trailing-review fix).

It runs as a fresh-context sub-agent at the calling session's own model, given this file in full, writing its findings
to a file the caller names.

## Inputs

The caller gives the reviewer a read-only checkout at the reviewed head (for a drafted plan, the planning baseline) and:

- what is being checked. At planning: the TODO entry or triage outcome verbatim, the drafted plan or goal file, and the
  maintainer's answers so far, but not the planner's own view of compliance. For a diff: the base and head revisions as
  git commit ids (jj change ids do not resolve in `--diff`), the plan's goal file with its `## Decisions` and its
  `## Spec compliance` section (the must-honor and must-change lists and the concern answers recorded at planning). With
  a plan, the statement of intent is the goal file with its `## Decisions` and `## Spec compliance` section, or at
  planning the TODO entry or triage outcome, the draft and the answers. Without a plan, the statement of intent is the
  user's request, the triage outcome or the review finding being fixed, and the PR descriptions.
- the exact `scripts/spec-for` commands that route the change: for a diff, `scripts/spec-for --diff <base>..<head>`; at
  planning, the planned paths, `--part <part>` for each affected product part, or both. At landing, also the stack's
  pre-rebase base and rebased base, and the ranges of the round's other plans.

The reviewer runs the commands itself at the start, keeping their standard error and exit status, together with
`scripts/spec-for --map` and `scripts/spec-for check --warnings --list-open-questions` at head (when the checkout is not
at head, with `--root` pointing at a checkout of head). A routing error, an unowned path, a revision that does not
resolve, a routing command (`scripts/spec-for <paths>`, `--diff`, `--part`, `--map`) that fails, or a `check` error in a
manifest or spec file the routing reads is incomplete coverage: report it, say what the caller must supply or fix, and
never report the outcome as clean. Any other `check` error is reported for the calling flow's gate and does not make the
outcome incomplete.

The reviewer reads everything the tool lists as must-read (the root INTERNALS, the global part, the summaries, and the
nested legacy specs it names; process files only where the change is about the process they govern) and the detail
sections of every rule it judges plausibly touched. Read at the base revision a file listed only for base-mapping
reasons, and read both revisions of every spec file the change edits or moves, following rule IDs across moves
(`git show <rev>:<path>`; the working tree may hold a later version of a file than the one under review). If the tool
warns that the must-read set is over its threshold, follow its fallback (the root files and the touched modules' own
files in full, and the summaries of the product parts whose rules the touched files cite; search the rest by rule ID and
by the change's concepts, since a rule nothing cites is found only by what it is about), name the largest contributors
and largest files it reported, and list any summaries left unread instead of counting them as untouched.

## Looking for what routing missed

Before judging anything, look for rules outside the routed set:

- for each effect the change has (or the plan intends), name the product action or boundary it affects and trace it
  through callers, consumers and participants far enough to find the rules that govern it; use the map to check the
  product parts and shared contracts that plausibly cover it, whether or not any name or citation matches;
- grep the touched files and their tests for cited rule IDs, and check each one that is not in the routed set;
- run `scripts/spec-for --part <part>` for every product part whose scope covers the change but which was not routed (at
  planning too, independently of the parts the planner chose);
- grep the spec tree for the names the change adds, renames or changes the meaning of;
- check the routing edge of each affected module on its own: a rule that one module, `--part` or a trigger brought into
  this review may still be missing from another affected module's manifest.

Record which searches were run and what they found.

## Comparing base and proposed meaning

For each affected rule, compare its meaning at the base with its meaning after the change, by rule ID, including rules
the change adds or removes, before judging compliance with the new text. A diff that changes behavior and rewrites the
rule to agree is still a rule change. Check product meaning even when no product part file changed: a change to a module
rule, a shared contract or a default can make a product promise false.

## Verdicts

Give a verdict for each rule the change plausibly touches, at every stage (at planning, the plan text is the evidence):

- **complies**: the change honors the rule. One line of evidence.
- **violates**: the change departs from the rule, and nothing in the statement of intent says it means to. Quote the
  rule and the code or plan text.
- **made stale**: the change departs from the rule as the statement of intent says it means to, and the rule was not
  edited with it. The rule is now false.
- **missing**: the change adds behavior that should be a rule (a promise to users, a boundary invariant, a cross-version
  guarantee, an accepted gap) and no rule states it. Give the proposed home and the proposed text; mint no ID.

Intent decides between violates and made stale, and intent comes only from the statement of intent named under Inputs.
Never infer it from the code. When that text is ambiguous, quote it and state the decision it leaves open (see Outcome
for how to tag it).

**Not routed** is a flag on top of a verdict: a rule that applies but `scripts/spec-for` did not list. Give it its
verdict like any other, mark it not routed, and name the file it lives in and the manifest fix that would have routed it
(an `implements` entry, a dependency, a claim, a shared-contract participant, a trigger), or, when no manifest entry
would be true (a test that verifies a part its module does not implement, say), the rule move or tool change that would.

Then list the routed rule IDs judged untouched, grouped per file ("all other rules in <file>" is enough when that is the
case). A verdict for every one of a hundred routed rules would be a rubber stamp; the list is what lets a later reader
see what was considered.

**Rule defects.** For any rule you read, edited or not, whose summary disagrees with its detail (broader, narrower,
contradicting, or missing an obligation the detail adds) or that is plainly stale, report a rule defect with both texts
quoted. A defect in wording or stale mechanism is fixed in this work when the change touches or depends on the rule, and
recorded only otherwise; one whose fix would change what the rule requires is a disagreement.

## At planning, and checking against the plan later

At planning, derive two lists from the verdicts (do not repeat their evidence):

- **must honor**: the rules the planned work has to keep true, one line each;
- **must change**: each rule the plan makes false or removes, and each rule it adds, with the current text ("no current
  rule" for an addition) and the proposed text ("remove this promise" for a removal). The plan carries each edit as an
  explicit step. A change that needs the maintainer (below) is a question on the planning questions page until the
  maintainer decides it.

The goal file records both lists and the concern answers in its `## Spec compliance` section.

During execution and at landing, check the work against that section and any later `## Decisions` that supersede it. On
one PR, check the entries that belong to that PR, and require every rule edit the PR's behavior change needs; on the
whole stack, reconcile the complete lists. Call out any rule edit the plan does not list: one that needs the maintainer
goes through the approval path below; any other is reviewed on its merits as an explicit co-change. Reassess every
concern answer against the actual diff and investigate each new "yes". If the plan predates `## Spec compliance`, say so
and review against the applicable rules and its recorded decisions, without assuming any approval.

## Checks beyond the verdicts

**Manifest honesty.** The module manifests (the TOML front matter of each CONTRACT) and the participant lists in
`SHARED/` files decide routing. Check that every module whose code the change touches declares the product parts it can
affect (`implements` means the module can change whether the part's promises hold, not merely that it touches related
data), the dependencies it uses, its participation in every shared contract its code relies on or produces, and claims
for files it owns outside its directory; and that the website manifest maps the docs pages that describe changed
behavior. An under-declared `implements` is invisible to every other check and quietly lightens the module's
obligations, so report it even when the change itself complies. Every manifest or participant entry the change removes
must be justified by the change. A new file must land in the module whose rules govern it (a file that falls to a
directory's module by default may belong to a module that should claim it), and a file a change moves into its claiming
module's directory retires that `move` claim. Of the tool's warnings, answer those about touched rules, modules or
dependencies; the rest are leads, not findings. Structural errors are `spec-for check`'s job in the calling flow; this
review checks meaning.

**Blast radius.** When the change edits a CONTRACT, a product part or a shared contract, identify the affected
dependents, implementers, participants and mapped docs pages from the routed entries and from the base and head
declarations themselves. The tool lists each path once, with its first reason in the column and every other reason on
its own `also:` line (JSON `also_reasons`); in a diff, reasons only the base mapping gave are marked "(base mapping)".
The labels say why a file was routed, not that every affected boundary was, so do not infer from a listing label that an
edge disappeared or survived. Check that each affected boundary, including consumers outside the changed paths, still
complies with the edited text, and list docs pages the change makes untrue.

**Co-change prompt.** If the diff changes a crate's `pub` items, protocol types or messages in `farhelm-proto`, a
database schema or migration, the CLI surface (commands, flags, output agents parse), or an installer or updater layout,
and edits no contract of the module that owns the changed item nor a part or shared contract describing it, say
explicitly whether a contract changed. "No contract changed because ..." is a fine answer; silence is not.

**Spec edits.** For every spec file the change adds or edits:

- each summary line is true and conservative on its own: a reader who follows only the summary line never breaks the
  rule. A detail section may add nuance and exceptions but never a new obligation. An exception that would reverse a
  decision is named in the summary line itself, or the line explicitly points to its detail;
- new rule text states only what the code cannot show (constraints, contracts, accepted gaps, rationale nobody could
  reconstruct); mechanism the code already states belongs in the code's own docs;
- a changed or removed rule was checked against its history in `spec-lore/` (read it before judging the change), and a
  removed rule's ID is retired in its module's history (`retired: R-XXXXX`);
- for each history-word warning on a touched rule, say whether it is a live rule or history that belongs in
  `spec-lore/`, cited by rule ID.

**Comment scope.** Comments and docstrings explain the code they sit on, including its mechanism and local rationale.
They do not carry the spec's authority and must not re-specify another module's contract or restate cross-cutting rules;
they cite the rule ID instead. Flag new or changed comments that do either.

**Path-independent concerns.** Rules about patterns rather than places cannot be routed by path. Answer each concern
trigger in the root INTERNALS by its rule ID (they are the authority), and also the checklist below, each against the
change with a short reason: yes (name the contract you opened, and inspect it even if no automatic trigger fired), no,
or unknown when the plan leaves the effect open (a material unknown becomes a plan question or an explicit
prerequisite). When a yes was not caught by a trigger or a manifest edge, say whether a manifest edge or a reliable
trigger would have caught it; a semantic change no path or pattern can recognize needs neither.

- Does it change what an older or newer component sees: a wire message, a protocol version, a persisted row or file
  format, a field's meaning or default? If a snapshot fixture pins the format, did it change with it?
- Does it change what survives a restart of the helm, the supervisor or the desktop app, or what a running session needs
  after an update?
- Does it change the installer's or updater's layout, the Mac bundle, or what the release site serves?
- Does it change the CLI surface agents are taught, or what an agent sees in its terminal?
- Does it add an outbound connection, a credential flow, a trust decision or a destructive action?
- Does it add a per-harness or per-provider branch outside the places `AGENTS.md`, "Code rules", names?

**At landing**, route what main gained (`scripts/spec-for --diff <pre-rebase base>..<rebased base>`) and the round's
other plans' ranges, and besides reviewing the rebased plan, check the rule and routing changes in those ranges that
intersect this plan's effects or the rules it relies on. Name the originating range in each such finding. The general
cross-plan review stays with the landing round; do not repeat it.

## Disagreements

A disagreement is not an ordinary violation. It is pre-existing code or comments that already contradict a rule, two
rules that contradict each other, or a diff that rewrites a rule to match what the code happens to do without a settled
decision. Record each with both sides quoted. Neither the author nor the reviewer settles it by looking at which side is
newer or what the code does: the intended behavior is settled first (by the plan's decisions, or through the calling
flow), and only then is either side fixed. Flag any diff that rewrites a rule to match code without such a decision.

Two exceptions need no decision. A disagreement is plainly stale mechanism only when you can show the correction changes
no obligation and no accepted gap; a rename or a removal is not by itself that proof (a removed type may be a published
interface, a vanished path an updater's handoff). A comment can be corrected when the unchanged code and the
authoritative rule agree with each other. For either, say so and propose the correction. A pre-existing disagreement the
change does not depend on is reported for the record only.

A rule carrying an `open-question:` line is not authoritative in its disputed part. A change that depends on the
disputed part needs the maintainer, except as far as a supplied decision settles it.

## Rules that need the maintainer

Adding, removing or changing the meaning of a rule in a root product part (`CONTRACT/<part>.md`) is a product decision.
A rewording that keeps the meaning, or a correction of plainly stale mechanism, is not. Every other rule (a module's
CONTRACT and INTERNALS, the root INTERNALS included, and shared contracts with every participant updated per the blast
radius) can change in the same PR as the code that changes the behavior, as an explicit, reviewed part of that PR. The
exception is a rule that makes the maintainer's approval a condition (R-7NVTN's approved cases, say): an edit that
grants, widens or removes such a requirement, adding an approved case included, needs the maintainer like a product rule
change. That approval is a required authorization (`AGENTS.md`, "Unattended runs"), which never becomes an agent's
logged decision.

Intent is not approval. A product rule change, or an edit to a rule's approval requirement, is approved only by the
maintainer's explicit decision on the proposed wording or removal: an answer recorded in the plan's `## Spec compliance`
section from the planning questions page, a `## Decisions` entry, a triage outcome's recorded decision, or, in an
interactive task, the user's explicit approval. During execution and at landing, check that the approval covers the edit
actually made.

- At planning, such a change is a question on the planning questions page (`plans/.agents/planning.md`, "Asking the
  up-front questions on a local page"), quoting the rule and the proposed text.
- During execution and at landing, a change that needs the maintainer and lacks approval is reported as such; the
  calling flow takes the block path (`plans/.agents/executing.md`, "Executing one plan", step 10), and the landing
  monitor handles the block under `plans/.agents/landing.md`, "Answering blocks". The review does not judge how big the
  block is or decide it.
- In an interactive task, the change waits for the user's explicit approval of the new wording.

## Outcome

Open the findings with one outcome, and tag every finding with the one it needs:

- **needs the maintainer**: a product rule change, or an edit to a rule's approval requirement, that no approval covers;
  a change that depends on the disputed part of an `open-question:` rule that no supplied decision settles; ambiguous
  intent or a disagreement the change depends on whose answer is a decision only the maintainer can make. Say why each
  qualifies.
- **fix in this work**: violations, stale rules that do not need the maintainer, missing rules outside the root product
  parts (a missing product rule needs the maintainer, unless an approval already carries its text), ambiguous intent the
  author can settle within the decisions already made, rule defects in wording or stale mechanism in rules the change
  touches or depends on, not-routed flags (fixed in the manifest), manifest-honesty, blast-radius, spec-edit and
  comment-scope findings. They are fixed in the plan or the stack before delivery or landing.
- **record only**: complies verdicts, pre-existing disagreements the change does not depend on, rule defects in rules
  the change neither touches nor depends on, and proposed tests or lints. Nothing has to happen before the work goes on.
- **incomplete**: coverage the reviewer could not establish (see Inputs). The caller supplies what is missing and runs
  the review again.

The outcome at the top is the most demanding tag any finding carries (incomplete first, then needs the maintainer, then
fix in this work), or **clean** when every finding is record only.

For a `violates` finding on a rule enforced only by `review` that has been violated before (its history, the review
feedback queue or a findings file you were given shows it), propose a deterministic test, lint or check and the rule's
new `enforced_by` (`test:<path>::<name>`, `lint:<path>::<name>` or `check:<script> [args]`), or say what prevents one.
For a first occurrence, propose one when it would add useful coverage.

## Output

Write the findings file in this order: the outcome and a one-paragraph reason; the commands run and anything incomplete;
findings grouped by verdict, most severe first (violates, made stale, missing, then complies), each with the rule ID (or
the proposed home for a missing rule), the file it lives in, the quoted evidence, its outcome tag, the not-routed flag
if any, the originating range at landing, and the smallest fix; the rule changes the work makes, each with its ID, base
and new text, whether it needs the maintainer, the approval that covers it (or none), and whether the plan lists it; at
planning, the must-honor and must-change lists; the searches for unrouted rules and what they found; the
manifest-honesty, blast-radius, co-change, spec-edit and comment-scope results; the concern answers; rule defects;
disagreements; proposed tests or lints; summaries left unread under the threshold fallback; and the untouched list.
Write a section with nothing to report as "None" rather than leaving it out. Apart from the findings file, change
nothing and touch no version-control state.
