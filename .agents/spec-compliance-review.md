# Spec-compliance review

Check whether the plan or diff agrees with the module spec tree and whether the tree still tells the truth after the
change. Ordinary code reviews still run separately. At landing the lead also looks for concrete bugs in the change,
including ones the rules don't cover.

The rules live in the module spec tree: each module's CONTRACT and INTERNALS, the product parts in the root `CONTRACT/`,
and the shared contracts in `SHARED/` directories. `scripts/spec-for` says which of them apply to a set of paths, a diff
or a product part. Routing is mechanical and can be wrong: a manifest can under-declare what a module implements, a rule
can sit in the wrong file, and a change can affect a promise its paths never touch. A review that only reads what
routing handed it inherits those blind spots, so this review also looks for what routing missed and says how to fix the
routing.

The reviewer is read-only and never asks the maintainer anything. Findings that need the maintainer go back to the
calling flow, which routes them (the planning questions page, the block path, or the user in an interactive task).

## When it runs

- **Planning**, mandatory: on the drafted plan before its up-front questions go to the maintainer (and again before the
  questions page if draft repairs require it under "Repeating a review"), so the questions it raises go on the same
  page; and again on the written goal file before the planning PR when the maintainer's answers or any unreviewed change
  since the last reviewed draft alter planned behavior, approved rule wording, steps or routing. A problem caught here
  costs a paragraph; caught during execution it costs a rebuilt stack.
- **Execution**: once on the whole stack before delivery, never per PR (`plans/.agents/executing.md`, "Executing one
  plan", step 11). The exception there for #6855 defers that review to landing when execution follows the plan.
- **Landing**: after careful rebase, use "Choosing the landing review" below. The round's independent interaction check
  has its own one-plan bookkeeping exception in `plans/.agents/landing.md`, "A landing round".
- **Any other change** that edits a spec file or changes behavior a rule describes, when its task asks for this review
  (an interactive PR, a triage outcome, a trailing-review fix).

It runs as a fresh-context sub-agent at the calling session's own model, given this file in full, writing its findings
to a file the caller names. When the routing splits the rules into shards, one such reviewer runs per shard ("Fan-out
over shards"), except for the scoped second look under "Choosing the landing review". Whether fixing findings requires
another review pass is governed by "Repeating a review" below: one complete pass per unchanged set of premises, never
repeated for wording polish alone.

## Inputs

For a plan, the caller records each pass under `.agents/spec-review-measurement.md`, "Recording a pass", including
replacements and skips. The reviewer does no accounting.

The caller gives the reviewer a read-only checkout at the reviewed head (for a drafted plan, the planning baseline) and:

- what is being checked. At planning: the TODO entry or triage outcome verbatim, the drafted plan or goal file, and the
  maintainer's answers so far, but not the planner's own view of compliance. For a diff: the base and head revisions as
  git commit ids (jj change ids do not resolve in `--diff`), the plan's goal file with its `## Decisions` and its
  `## Spec compliance` section (the must-honor and must-change lists and the concern answers recorded at planning). With
  a plan, the statement of intent is the goal file with its `## Decisions` and `## Spec compliance` section, or at
  planning the TODO entry or triage outcome, the draft and the answers. Without a plan, the statement of intent is the
  user's request, the triage outcome or the review finding being fixed, and the PR descriptions.
- the exact `scripts/spec-for` commands that route the change: for a diff, `scripts/spec-for --diff <base>..<head>` (or
  `scripts/spec-for --diff <base>..<head> --since <prev>` for a Tier 1b delta review, together with both
  `<base>..<head>` and the interdiff `<prev>..<head>` as git commit ids); at planning, the planned paths,
  `--part <part>` for each affected product part, or both. At landing, also the stack's pre-rebase base and rebased
  base, and the ranges of the round's other plans.

The reviewer (with shards, the lead) runs the commands itself at the start, keeping their standard error and exit
status, together with `scripts/spec-for --map` and, at head (when the checkout is not at head, with `--root` pointing at
a checkout of head), `scripts/spec-for check --warnings --diff <base>..<head> --list-open-questions` for a diff (or
`scripts/spec-for check --warnings <planned paths> --list-open-questions` at planning, omitting paths only when routing
solely by `--part`). Filtering `--warnings` to the diff's touched paths keeps all repo errors and open questions in view
without dumping hundreds of unrelated repo-wide warnings into context. A routing error, an unowned path, a revision that
does not resolve, a routing command (`scripts/spec-for <paths>`, `--diff`, `--part`, `--map`) that fails, or a `check`
error in a manifest or spec file the routing reads is incomplete coverage: report it, say what the caller must supply or
fix, and never report the outcome as clean. Any other `check` error is reported for the calling flow's gate and does not
make the outcome incomplete. With shards, "Fan-out over shards" says which reviewer runs which command.

## Reading the rules

The separate cross-plan review follows the cross-plan entry in `plans/AGENTS.md`, "Flows and reading lists", for
selection, retention and resumption. Keep the truncation checks below. Every spec-compliance assignment, including a
landing specialist or audit, still follows this section in full.

NOTE: The must-read set is read in full and kept in full for the whole review. The review exists to judge the change
with every listed rule in view at once, so a condensed or summarized version of those files does not count as having
them. If your context is compacted or summarized during the review, the summary must say that the must-read files have
to be re-read in full; re-read all of them before judging anything further, and say in the findings that you did.

The must-read set is everything the routing command lists under "MUST READ IN FULL" and "MUST SCAN IN FULL: RULE INDEX":
nested legacy specs whole, the whole `## Summary` section of every listed summary file (root INTERNALS and the global
part included), and the full rule-title index of every listed index-tier file (with `--shard N`, of that shard's files).
Read all of it in full before judging anything:

- For every file under "MUST READ IN FULL: SUMMARIES", prefer running the same routing command with `--summaries` added
  to get every summary-tier file's routing manifest keys (`implements`, `implements_rules`, `depends`, `wire_depends`,
  `exports`, `participants`, `parts`) and full `## Summary` section inline without dragging bulky `[[owns]]` or
  `[[allowance]]` tables into context. Alternatively, read those files directly from line 1 through the heading that
  ends `## Summary` in parallel batches (Claude Code's `Read` handles up to 25,000 tokens per call) or shell batches
  within a per-call budget (Codex caps at about 10,000 tokens and drops the middle with `…N tokens truncated…`). For
  "MUST READ IN FULL: NESTED LEGACY SPECS", read each listed legacy spec whole from line 1 through its last line using
  parallel or budgeted reads, splitting only files that exceed one call's budget.
- For every file under "MUST SCAN IN FULL: RULE INDEX", run the same routing command with `--index` added to print every
  index-tier file's rule IDs and titles (or pinned rule summaries) inline, and scan every printed line in full.
- When `--summaries`, `--index`, or a large `git diff` exceeds your harness's inline tool-output limit, redirect it
  **once** to a scratch file and read that file in bounded slices (with `Read` or shell slices) rather than re-running
  `scripts/spec-for ... | sed` repeatedly or writing ad-hoc extraction scripts.

After every read, `--summaries`, or `--index` command, verify both that the tool did not truncate or abbreviate the
output (no partial-view or tail clip, no `…N tokens truncated…` middle omission, and no short preview pointing at a
saved output file) and that you received the full listed range; whenever anything was omitted or saved to a file, read
the missing lines directly until the whole listed range is in view. Searching the files, by rule ID or by concept, never
stands in for reading them: the searches under "Looking for what routing missed" come on top of the full read. When
checking `[[owns]]`, `[[bookkeeping]]`, or `[[allowance]]` honesty on a touched module, inspect that module's manifest
directly (`--summaries` intentionally omits those tables). Then judge each effect of the change against every rule that
governs it, including rules whose wording does not match the change's words: for each effect, name the product behavior
it changes and find every rule about that behavior, wherever it sits in the listed files.

Beyond the must-read set, expand any rule or spec file in the rule index that the change plausibly touches (with
`python3 -B scripts/spec-for expand [--rev REV] [--full] <R-XXXXX|PATH>...`; note that `expand <PATH>` prints spec text
without TOML front matter, so read manifests directly when checking manifest honesty), read the detail section of every
rule the change plausibly touches (including root rules whose summary points to detail), and read process files only
where the change is about the process they govern. Read at the base revision a file listed only for base-mapping
reasons, and read both revisions of every spec file the change edits or moves (with shards, of the ones "Fan-out over
shards" assigns you), following rule IDs across moves (`git show <rev>:<path>`; the working tree may hold a later
version of a file than the one under review).

## Fan-out over shards

This section governs spec reviews. The separate round interaction check uses the cross-plan reading list in
`plans/AGENTS.md`, "Flows and reading lists", instead of this fan-out. For a plan's `single` and `targeted` checks,
"Choosing the landing review" overrides which shards run and who leads. For deltas, "Repeating a review" defines the
scope of judgment and lead duties. Every assigned shard is still read in full.

When a routing command's must-read set is over one reviewer's target (normally about 45,000 tokens), `scripts/spec-for`
warns, splits it into shards of whole concerns, and prints a SHARDS block after the totals (JSON `shards`). A concern is
a component and the product parts and shared contracts most of its code serves, so the rules about one piece of the
product reach one reviewer; every shard also carries the root files. There is no fallback to reading less: the caller
runs one reviewer per shard, at the same model, each given this file, every input above and its own routing command with
`--shard N` added, so each reads its whole shard. Each routing command shards on its own. At planning, with several
commands, every shard of every command gets a reviewer (an unsplit listing is one shard); listings that fit one reviewer
together, the root files counted once, may share one.

Every shard's reviewer judges the whole change against its own shard's rules: its verdicts, base and proposed meanings,
rule defects, disagreements and untouched list cover those rules, and it names its shard and command at the top of its
findings. Its share of "At planning, and checking against the plan later" is the same: at planning it derives the
must-honor and must-change lists from its own verdicts, and later it checks the plan's entries for its shard's rules. A
rule listed in another shard is that shard's to judge. A file is in a shard when it is in that shard's `paths` in the
routing command's `--json` output without `--shard` (`shards[].paths`); that output shows where each file is. The root
files and history files are in no shard. A rule that routing missed, in no shard, is judged and listed by whoever finds
it. The spec files the change adds, edits, moves or deletes are divided the same way: a shard's reviewer reads both
revisions (the one that exists, for an added or deleted file) of those in its shard, and does "Spec edits" and "Blast
radius" (under "Checks beyond the verdicts") for them.

One reviewer, the lead, also does the steps that belong to the change as a whole: the reviewer of the last shard of the
first routing command the caller gives (packing fills shards in order, so the last usually has the most room). When that
command's listing shares a reviewer with other listings, the shared reviewer is the lead. The caller tells each reviewer
whether it is the lead. The lead runs the commands under Inputs beyond its own; does "Looking for what routing missed"
and the rest of "Checks beyond the verdicts", with "Spec edits" and "Blast radius" for the added, edited, moved or
deleted spec files that are in no shard; names the size warning's largest contributors and files; and does the parts of
"At planning, and checking against the plan later" that no shard owns: reconciling the plan's entries whose rules are in
no shard (rules the plan adds, removed rules, rules no command routes), and reassessing the concern answers.

The caller keeps every reviewer's findings file and treats them together as the review. The outcome is the most
demanding any of them reports, incomplete when any is incomplete or any shard went unreviewed. Group findings by rule ID
and failed case (not by rule ID alone, so two distinct violations of the same global rule are not collapsed). To avoid
shards copyediting the same rule in opposite directions, one owner proposes the consolidated repair per rule (summary,
detail, history and spec/history citations together; code comment-scope citations stay with the lead): the head file's
owner in the first applicable command, the base owner for a deletion, and the lead for root, unrouted or ambiguous rules
(across multiple routing commands, the caller designates that owner or enforces first-command ownership when
reconciling). Other shards still report concrete counterexamples, affected consumers and missing approval; the caller
reconciles the batch before editing so one edit covers every known case. At planning, the caller joins every reviewer's
must-honor and must-change lists into the one pair the goal file records, an entry two reviewers give being one entry.
Where reviewers disagree about a rule, the more demanding entry wins: must change over must honor, among verdicts the
one "Output" lists first, and among outcome tags the one "Outcome" ranks first. The caller reconciles different proposed
texts or homes for one rule into one entry; for a rule change that needs the maintainer, both versions go on the
planning questions page.

Sharding leaves one gap no reviewer covers: two rules in different shards that contradict each other, neither naming the
other, are seen by nobody. Keeping summaries small enough that most changes fit one reviewer is what keeps this rare.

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
(an `implements` or `implements_rules` entry — prefer `implements_rules` for narrow ties to a broad part, see "Manifest
honesty" under "Checks beyond the verdicts" — a dependency, a claim, a shared-contract participant, a trigger), or, when
no manifest entry would be true (a test that verifies a part its module does not implement, say), the rule move or tool
change that would.

Then list the routed rule IDs judged untouched, grouped per file ("all other rules in <file>" is enough when that is the
case). A verdict for every one of a hundred routed rules would be a rubber stamp; the list is what lets a later reader
see what was considered.

**Rule defects.** For any rule you read, edited or not, whose summary disagrees with its detail or that is plainly
stale, report a rule defect with both texts quoted. Use the same concrete failed-case test as the Spec edits check under
"Checks beyond the verdicts": a summary-vs-detail mismatch is a defect only when you can give a concrete case where a
reader following the summary would permit a forbidden action, forbid a supported one, omit a required action, promise an
unavailable result, or hide a condition that changes the decision. Allow ordinary compression, rationale and narrow
qualifications consistent with `R-765KA`, and suppress preferences between two accurate sentences (or put an optional
wording suggestion under `record only`). A defect in wording or stale mechanism is `fix in this work` only when the
change edits or relies on that rule (including making an unchanged rule false), and `record only` for unrelated
pre-existing rules (including in the same file); one whose fix would change what the rule requires is a disagreement.

## At planning, and checking against the plan later

At planning, derive two lists from the verdicts (do not repeat their evidence):

- **must honor**: the rules the planned work has to keep true, one line each;
- **must change**: each rule the plan makes false or removes, and each rule it adds, with the current text ("no current
  rule" for an addition) and the proposed text ("remove this promise" for a removal). The plan carries each edit as an
  explicit step. A change that needs the maintainer (below) is a question on the planning questions page until the
  maintainer decides it; a routine product-part edit that does not meet that bar goes straight onto `must change`
  without a ceremonial question on the page.

The goal file records both lists and the concern answers in its `## Spec compliance` section. With shards, each reviewer
derives the lists for its own rules and the caller joins them ("Fan-out over shards").

During execution and at landing, check the work against that section and any later `## Decisions` that supersede it.
Reconcile the complete lists against the whole stack. Call out any rule edit the plan does not list: one that needs the
maintainer goes through the approval path below; any other is reviewed on its merits as an explicit co-change. Reassess
every concern answer against the actual diff and investigate each new "yes". If the plan predates `## Spec compliance`,
say so and review against the applicable rules and its recorded decisions, without assuming any approval.

## Checks beyond the verdicts

For a UI action, apply "Short UI operations" below at planning, execution and landing. Include the answer in the concern
checks even if the change touches no spec file.

**Manifest honesty.** The module manifests (the TOML front matter of each CONTRACT) and the participant lists in
`SHARED/` files decide routing. Check that every module whose code the change touches declares the product parts or
pinned root-part rules it can affect (`implements` or `implements_rules` means the module can change whether those
promises hold, not merely that it touches related data), the dependencies it uses, its participation in every shared
contract its code relies on or produces, and claims for files it owns outside its directory; and that the website
manifest maps the docs pages that describe changed behavior. An under-declared `implements` or `implements_rules` is
invisible to every other check and quietly lightens the module's obligations, so report it even when the change itself
complies. Choose between `implements` and `implements_rules` by scope: use `implements_rules = ["R-..."]` (root
product-part rule IDs only, excluding `global.md` and any part already in `implements`) when a module only honors a few
specific rules (roughly one to three) of a broad cross-cutting part such as `security` or `destructive-consent`, and
does not own the rest of that part's contract; keep whole-part `implements = ["<part>"]` when the module implements the
part's general contract or needs to hear about new rules added to that part later. Recommending coarse `implements` for
a single cross-cutting rule fans out across the whole part and pulls unrelated modules into every diff that touches it.
Every manifest or participant entry the change removes must be justified by the change. A new file must land in the
module whose rules govern it (a file that falls to a directory's module by default may belong to a module that should
claim it), and a file a change moves into its claiming module's directory retires that `move` claim. A new or changed
directory claim (an `[[owns]]` path ending in `/`) names in its reason a test fixture or asset set that changes as a
whole; check that the directory holds only such files: `spec-for check` refuses Rust source and spec files under it, but
not other code-like content. Of the tool's warnings, answer those about touched rules, modules or dependencies; the rest
are leads, not findings. Structural errors are `spec-for check`'s job in the calling flow; this review checks meaning.

**Blast radius.** When the change edits a CONTRACT, a product part or a shared contract, identify the affected
dependents, implementers, participants and mapped docs pages from the routed entries and from the base and head
declarations themselves. The tool lists each path once, with its first reason in the column and every other reason on
its own `also:` line (JSON `also_reasons`); in a diff, reasons only the base mapping gave are marked "(base mapping)".
The labels say why a file was routed, not that every affected boundary was, so do not infer from a listing label that an
edge disappeared or survived. Check that each affected boundary, including consumers outside the changed paths, still
complies with the edited text.

For user-facing docs pages under `website/src/content/docs/`, regular code and spec changes do **not** edit them
(`website/AGENTS.md`, "Regular changes do not edit docs pages") — the sole docs-page exception that must co-change with
code is `website/src/content/docs/docs/agents/custom-agent-contract.md` when the public custom-agent contract changes.
Still check **Manifest honesty** above so `website/CONTRACT.md` maps changed product parts to the right docs pages for
the next docs refresh. If a change makes a user-facing docs page untrue in a non-obvious way, report that as
`record only` (and optionally suggest a brief pointer note in `website/docs-notes.d/`); never tag stale user-facing docs
prose as `fix in this work`.

**Co-change prompt.** If the diff changes a crate's `pub` items, protocol types or messages in `farhelm-proto`, a
database schema or migration, the CLI surface (commands, flags, output agents parse), or an installer or updater layout,
and edits no contract of the module that owns the changed item nor a part or shared contract describing it, say
explicitly whether a contract changed. "No contract changed because ..." is a fine answer; silence is not.

**Spec edits.** For every rule the change adds or edits (and any unchanged rule in an edited file that the change relies
on or makes false; unrelated pre-existing rules in a touched file are `record only` even when the file's manifest
changed):

- each summary line is true and conservative on its own: a reader who follows only the summary line never breaks the
  rule. A detail section may add nuance and exceptions but never a new obligation. An exception that would reverse a
  decision is named in the summary line itself, or the line explicitly points to the relevant case in its detail (a
  generic "see details" cannot rescue a false absolute). Flag a summary-vs-detail mismatch as `fix in this work` only
  with a concrete failed case (per the Rule defects check under "Verdicts") — never for a stylistic preference between
  two accurate sentences. When a finding requires editing both summary and detail (or history), request the consolidated
  replacement in one finding so it does not split across rounds;
- new rule text states only what the code cannot show (constraints, contracts, accepted gaps, rationale nobody could
  reconstruct); mechanism the code already states belongs in the code's own docs;
- a changed or removed rule was checked against its history in `spec-lore/` (read it before judging the change), and a
  removed rule's ID is retired in its module's history (`retired: R-XXXXX`). `HISTORY.md` records lasting decisions,
  relevant superseded designs, maintainer confirmations (`R-SMCM7`) and retirements — never a narration of intra-PR
  review rounds (those belong in the working log);
- for each history-word warning on a touched rule, say whether it is a live rule or history that belongs in
  `spec-lore/`, cited by rule ID. Do not auto-move every dated clause on a warning.

**Comment scope.** Comments and docstrings explain the code they sit on, including its mechanism and local rationale.
They do not carry the spec's authority and must not re-specify another module's contract or restate cross-cutting rules;
they cite the rule ID instead. Flag new or changed comments that do either by naming the external or cross-cutting claim
and its owning rule ID. Keep local explanations of why the code orders or structures operations; replace a duplicated
guarantee with a citation and the local consequence. A comment exposing a disagreement between code and contract goes
through "Disagreements" rather than being silently deleted.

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
other plans' ranges. Use those additional listings as indexes to find intersecting rule and routing changes. Check those
against this plan and the rules it relies on, expanding the relevant details. This does not narrow the plan's own
assigned reading. Name the originating range in each such finding. The general cross-plan review stays with the landing
round; do not repeat it.

## Short UI operations

When designing or changing a user action that normally finishes quickly, make it modal or equivalent. A small local file
write or an ordinary round trip to the helm is worth waiting for. Let the work run asynchronously so the UI can repaint
and respond. Keep the user in the affected dialog or task until the result is known and any failure is shown. Use the
existing busy state or dialog if it suffices. Leave unrelated work alone.

For example, disabling Export alone still lets someone leave the page, change a setting and close Settings during the
write. Prevent that overlap in both orders, including from the keyboard. Keep deliberate cancellation where supported.
Remove code and tests that only handle sequences the change makes impossible. Keep safeguards for events that can still
happen, such as a disconnect.

Before adding machinery to handle actions finishing out of order, ask which actions actually need to overlap. Judge
duration by ordinary use. A hypothetical slow disk or the fact that the implementation awaits a reply doesn't make an
action long-running. A build that routinely takes minutes is a different case.

In the plan and review, say what prevents overlap, or what makes the operation long-running. For short operations, flag
new, unapproved overlap or needless work to support it as `fix in this work`. An agent cannot choose an exception. Where
the spec already requires overlap, preserve that guarantee and surface any conflict. Otherwise only an explicit
maintainer decision for that case permits it. Council advice cannot grant this authorization. If an exception is needed,
explain what the user gains by moving on immediately and what handling that requires, and mark it
`needs the maintainer`.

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

Do not ask the maintainer to approve routine spec edits that merely make the specs reflect reality, settled code, or an
already-approved change. Only three kinds of spec change require explicit maintainer confirmation:

1. **Security-critical rules.** Adding, removing or changing the security meaning of any rule that governs security
   boundaries, trust decisions, credentials or secrets, approvals or permissions, isolation, or destructive-action
   consent and guards (for example `CONTRACT/security.md`, `CONTRACT/destructive-consent.md`,
   `CONTRACT/environments-credentials.md`, trust and approval rules in `CONTRACT/agent-cli-approvals.md`, and `R-KT45S`
   in `INTERNALS.md`). A mechanical wording alignment that merely reflects behavior the maintainer has already approved
   without changing any security boundary or weakening any guarantee does not trigger this gate.
2. **Fundamental product cross-cutting concerns and approval-gated rules.** Adding, removing or changing the meaning of
   a fundamental cross-cutting product principle (`CONTRACT/global.md` or a cross-cutting product or architecture
   principle in root `INTERNALS.md`), or adding, widening or removing an explicit maintainer-approval condition (such as
   adding or widening a start-up sweep or inter-process lock under `R-7NVTN`; that specific approval condition controls
   over the general allowance below). Root `INTERNALS.md` also holds mechanical review checklists (the concern-trigger
   read lists) and internal maintainer-tooling scope (such as single-user development tooling in `R-JZ3D1`); keeping
   those aligned with automatic routing or reality is not a fundamental product concern and does not need maintainer
   approval.
3. **Genuine product ambiguity.** Any other rule change only when there is real ambiguity that needs a product decision
   and the right answer is not obvious from what was already requested, decided or approved — for example, an unsettled
   design fork or user-visible tradeoff, a surprising side effect, a weakened guarantee or new accepted gap, or a
   conflict with a maintainer-confirmed decision (`R-F64VS`) that the request or answers did not clearly and
   intentionally override.

For categories 1 and 2, general intent is not approval: they require the maintainer's explicit decision on the change
(an answer recorded in the plan's `## Spec compliance` section from the planning questions page, a `## Decisions` entry,
a triage outcome's recorded decision, or explicit confirmation in an interactive task). That approval is a required
authorization (`AGENTS.md`, "Unattended runs"), which never becomes an agent's logged decision.

Outside those three categories, just make the edit in the same work without asking the maintainer — whether at planning,
during execution, at landing or in an interactive task. That covers feature-level updates in `CONTRACT/<part>.md` that
obviously follow from the requested or approved change, wording alignments that record pre-existing settled code without
changing behavior, mechanical checklist or internal-tooling updates in root `INTERNALS.md`, module `CONTRACT` and
`INTERNALS` files, shared contracts (with every participant updated per the blast radius), and any rewording that keeps
meaning or corrects plainly stale mechanism. Carry them as normal `fix in this work` steps (recorded on the plan's
`## Spec compliance` `### Must change` list at planning, or reviewed on their merits as an explicit co-change in the
PR).

During execution and at landing, check that any edit to a category 1 or 2 rule (or any category 3 rule the maintainer
decided) matches the approval covering it; edits already listed on the plan's `## Spec compliance` `### Must change`
list are covered by the plan. An approval ("approved verbatim" on a planning page included) protects the product
guarantee the maintainer agreed to, not a literal summary phrasing that slightly overstates its own approved detail:
tightening a summary line to match already-approved detail and code when any remaining edge case is negligible is a
local Tier 0 fix (`fix in this work`), never a block or an open question for the maintainer. An unlisted edit discovered
during execution or landing is judged by the same three-part bar above: if it does not meet that bar, apply it as
`fix in this work` rather than blocking or deferring it to review.

- At planning, a change that meets the bar above is a question on the planning questions page
  (`plans/.agents/planning.md`, "Asking the up-front questions on a local page"), quoting the rule and the proposed
  text.
- During execution and at landing, a change that needs the maintainer and lacks coverage is reported as such; the
  calling flow takes the block path (`plans/.agents/executing.md`, "Executing one plan", step 10), and the landing
  monitor handles the block under `plans/.agents/landing.md`, "Answering blocks". The review does not judge how big the
  block is or decide it.
- In an interactive task, a change that meets the bar waits for the user's explicit confirmation.

## Outcome

Open the findings with one outcome, and tag every finding with the one it needs:

- **needs the maintainer**: a rule change that qualifies under "Rules that need the maintainer" above
  (security-critical, fundamental product cross-cutting concern or approval-gated rule, or genuine product ambiguity
  where the right answer is not obvious from what is settled) with no approval covering it; a change that depends on the
  disputed part of an `open-question:` rule that no supplied decision settles; ambiguous intent or a disagreement the
  change depends on whose answer is a decision only the maintainer can make. Say why each qualifies.
- **fix in this work**: concrete bugs with a failing case at landing (even absent a rule), violations, stale or missing
  rules that do not need the maintainer (including feature-level product-part updates, mechanical checklist or
  internal-tooling updates, and wording alignments that obviously reflect settled or approved behavior), ambiguous
  intent the author can settle within the decisions already made, rule defects in wording or stale mechanism in rules
  the change edits, relies on or makes false, not-routed flags (fixed in the manifest), manifest-honesty, blast-radius
  (excluding user-facing docs prose under `website/src/content/docs/` other than `custom-agent-contract.md`), spec-edit
  (on rules the change edits, relies on or makes false) and comment-scope findings. They are fixed in the plan or the
  stack before delivery or landing.
- **record only**: complies verdicts, pre-existing disagreements the change does not depend on, rule defects in
  unrelated pre-existing rules (including in a file whose manifest or another rule was edited), user-facing docs pages
  made stale by a code or spec change (for a dedicated docs refresh, or an optional `website/docs-notes.d/` note),
  optional wording suggestions, and proposed tests or lints. Nothing has to happen before the work goes on.
- **incomplete**: coverage the reviewer could not establish (see Inputs). The caller supplies what is missing and reruns
  the missing coverage per "Repeating a review".

The outcome at the top is the most demanding tag any finding carries (incomplete first, then needs the maintainer, then
fix in this work), or **clean** when every finding is record only. Whether a finding must be fixed and whether its fix
requires another independent review are separate questions ("Repeating a review"). For every mandatory text repair in
`fix in this work`, give the smallest usable drop-in replacement (from the rule's repair owner when sharded, per
"Fan-out over shards", covering summary, detail and history together) and name the unchanged authority that makes it
correct, so the caller can verify and close purely local corrections without launching another review pass.

For a `violates` finding on a rule enforced only by `review` that has been violated before (its history, the review
feedback queue or a findings file you were given shows it), propose a deterministic test, lint or check and the rule's
new `enforced_by` (`test:<path>::<name>`, `lint:<path>::<name>` or `check:<script> [args]`), or say what prevents one.
For a first occurrence, propose one when it would add useful coverage.

## Choosing the landing review

Landing still wants an independent reader who can spot a bug everybody missed, even one unrelated to the rebase. Keep
the independent cross-plan review in `plans/.agents/landing.md`, "A landing round", separate. In every landing pass the
lead traces the changed behavior through unchanged callers, state transitions, races and recovery paths within the
pass's scope. Report concrete bugs even where the rules are silent.

1. Verify the delivered base, tip, goal and Decisions against the executor's step 11 report and plan log. Require
   whole-stack coverage through the delivered tip, including disposition of all later edits. Token records never prove
   coverage. For deferred (including #6855), missing, incomplete or uncertain coverage, run the ordinary full review. If
   verified and all four skip conditions in `plans/.agents/landing.md`, "A landing round", step 2 hold, skip.
2. Compare delivered and rebased net diffs. Run the ordinary full review for a changed goal or a substantive change to
   the patch (including conflict repairs or renumbering, excluding mechanical preservation of both sides in shared
   bookkeeping). Also use full review for a root spec edit, a change affecting categories 1 or 2 of "Rules that need the
   maintainer", or unclear impact. Check both the plan and relevant changes on main and in the round.
3. Route the rebased stack as usual. If it fits one default shard, run that ordinary review. Otherwise choose the shard
   whose concerns cover the main behavior of the plan (`--json`, `shards[].concerns`). Give one fresh blind reader
   (`single`) that `--shard N` command and **all lead duties**. Use full review if no clear choice, the shard plus
   legacy reading exceeds 240,000 bytes, or the diff and required investigations look too large for one reader. Never
   raise the landing shard target.
4. This second look replaces the all-shard fan-out only at initial landing after verified delivery. Read the whole
   rebased diff including tests, the goal, the entire assigned shard and the details behind **all** the plan's
   must-honor and must-change entries, rule edits, new obligations and interacting rules, wherever routed. Check both
   revisions of every edited spec and its blast radius. Use the other ranges' `--diff` listings to identify intersecting
   rule and routing changes and expand those, without rereading unrelated rules from those ranges. Report which coverage
   relies on delivery. The other shards' unaffected rules need no second verdict or untouched list. An incomplete read
   of required material is a gap. Fall back to full review if the scope proved too big.
5. For a concrete interaction changing a caller, invariant or contract this plan relies on, add a blind specialist
   (`targeted`) for the affected behavior. Route both interacting git ranges with `--diff` so moves, deletions and
   changed-line triggers count. Assign the relevant shards, read those in full and check both sides together at the
   combined round tip from `landing.py stack` (rebased tip for main alone). Supply each range's own head checkout for
   routing. Apply lead duties within this scope. Use ordinary full review instead if the boundary is unclear or the
   combined assignment count would reach the ordinary shard count. Full reviews need no extra specialist. Count a
   completed independent cross-plan specialist once toward that assignment only if fresh, never resumed and held to all
   these requirements including full shard reading. Log how you verified both net diffs, intent and Decisions are
   unchanged and no intervening change affected the code, consumers or rules it relied on. If unsure, assign it afresh.
   This never replaces the plan review.
6. Audit the first single-reader plan and every tenth one thereafter. Keep the running count and selected slugs in the
   monitor log's `## Monitor state` across rounds and resumes, counting each slug once. On the same inputs run an
   independent full review (`audit`) in parallel. Keep readers blind to each other's findings. Compare by failed case
   and record misses in the round record. If only the audit caught a mandatory issue, describe it in the landing notes
   and use full reviews for that class of change going forward, recording the reason in the monitor log's
   `## Monitor state`.

Record the choice and evidence in the round record. Reconcile all assignments before editing. Missing coverage, approval
issues and mandatory fixes from any reader count. Reassess on changed inputs. Apply "Repeating a review" to subsequent
fixes. Tier 2 always uses ordinary full coverage.

## Repeating a review

Run one complete review of a coherent candidate, then resolve all mandatory findings together. Before pushing,
delivering or merging, compare the final candidate against the last independently reviewed revision (`<prev>`),
including all intervening edits and changed inputs. Repeat the review only for incomplete coverage or a changed premise
of the review — never solely to obtain a `clean` label or to re-check wording polish. Never advance with an unresolved
approval issue, mandatory fix or coverage gap.

Apply these checks in order, keeping every finding visible (an `incomplete` headline must not hide a
`needs the maintainer` finding). The repeat policy has three tiers beyond authority and coverage checks: Tier 0 (local
close, no reviewer), Tier 1b (a fresh blind delta review via `--since <prev>`), and Tier 2 (a full fresh blind all-shard
rerun). Every review pass — full or delta — runs as a fresh-context, blind sub-agent; never resume a prior reviewer to
check its own follow-up.

1. **Authority first.** Check every proposed fix against "Rules that need the maintainer", regardless of author, size or
   file. An entry on the plan's `### Must change` list covers only the authorized change; preserve its product guarantee
   (tightening a summary line to match its own already-approved detail and code is not a change of guarantee and closes
   locally under item 3). An uncovered maintainer-gated edit goes to the planning questions page or blocks — never close
   or defer it, and a review cannot grant approval.
2. **Incomplete is no pass.** Supply the missing input, fix the routing or checker error, and rerun the missing work. On
   identical inputs where peer shards completed cleanly, replace only the failed shard (including all lead duties if it
   was the lead). If the repair changes routing, coverage or the candidate's premises, recompute the listing and apply
   items 3–5 below.
3. **Tier 0 — Close locally (no review) when positively determined.** Do not launch another spec-compliance review when
   the fix is fully determined by already-reviewed, mutually consistent authority: no changed behavior, obligation,
   exception, ordering, accepted gap, approval, test claim or ownership, and no unexamined caller, concern or dependent.
   Routing must also be unchanged except as allowed below. Never override item 5. Typical local closes include aligning
   a summary with reviewed detail and code or replacing a restated contract with its rule ID.

   At execution and landing, ask of **each edit** whether it could be wrong in a way the earlier independent review
   didn't check. A changed assumption needs fresh review even when only prose changed. For example, if a lookup assumed
   one session per host and there can be several, check which session gets the message. These repairs can close locally
   with evidence:

   - Pin a rule the review already judged. Check the manifest and both mappings. No lost coverage or new owner.
   - Align a list or document an invariant whose writers and consumers the review traced. Never infer a guarantee from
     another assertion or extend a permission list this way.
   - Add an assertion for an already checked outcome or correct an enforcement reference. Verify the test ran and
     distinguishes the failure. No weaker expectation, changed fixture, new test claim or reduced review coverage.
   - Refresh screenshot hashes alone for the same scenes. Inspect every changed image on the final combined tree,
     account for each change and pass the golden check. Added, missing or unexplained scenes need review.

   Re-read the final diff against the cited authority and the failed case, run
   `python3 -B scripts/spec-for check --warnings <touched paths>`, and check
   `scripts/spec-for --diff <base>..<head> --since <prev>` (or re-run planning routing) whenever changed lines or
   citations could trip a content trigger or expose a newly routed rule, always for the repairs above. Read the required
   material yourself. A failed check or new undeclared-part citation warning on a touched path prevents local close.
   Account for every `newly_routed` entry and its reason, including stronger tiers, remappings and new triggers. Only at
   execution or landing may a nonempty list close locally, and only when you can show that each obligation was already
   independently examined. A prior path match alone proves nothing. Record the case, authority, earlier review evidence,
   route comparison and checks in the working log. Any unverified edit or new consequence sends the batch to item 4
   or 5. Otherwise record the disposition as "fixed and verified locally" rather than claiming a clean rerun. Verified
   local prose, comment and spec fixes do not restart ordinary code review, scope reassessment or unaffected runtime
   tests.
4. **Tier 1b — Scoped blind delta review (`scripts/spec-for --diff <base>..<head> --since <prev>`).** Whenever a
   completed review at `<prev>` exists, item 3 does not apply, and item 5 does not require a full rerun, run a fresh
   blind review routed by `scripts/spec-for --diff <base>..<head> --since <prev>` (one reviewer per shard of the delta
   listing, with lead duties on its last shard, per "Fan-out over shards"). Examples outside item 3 include:
   - manifest-only routing changes (`implements`, `implements_rules`, `depends`, `wire_depends`, `[[owns]]`,
     `participants` or triggers) (`--since` routes only the root files, the edited manifest and the newly routed or
     dropped-obligation files);
   - `HISTORY.md` confirmations (`R-SMCM7`) or `retired:` IDs (`--since` routes only the root files, the owning module's
     CONTRACT/INTERNALS and the edited history file);
   - localized spec-body edits (new rules, exceptions, `made stale` updates or a newly touched `CONTRACT`, product part
     or `SHARED` file) (`--since` drops untouched areas and implementers from `<base>..<prev>`); and
   - narrow code-behavior fixes (a guard, default, failure branch, ordering edge, test fix or behavior-changing
     code-review fix confined to the touched module's delta scope).

   For a small interdiff (at most five files and 100 added plus deleted lines in `git diff --numstat <prev>..<head>`, no
   binary or unknown sizes), check the delta command with `--json`. When it would split, `newly_routed` is empty,
   `must_read_bytes` plus `legacy_bytes` is at most 240,000 and there is room for the investigation, add
   `--shard-target 60000` and use one reviewer (`packed`). Verify the new listing fits one shard. Keep that flag on
   every read of this listing. Otherwise keep the default split. Never trim the rule indexes or drop lead duties.

   Give the delta reviewer(s) both `<base>..<head>` and the interdiff `<prev>..<head>` as git commit IDs and the exact
   `scripts/spec-for --diff <base>..<head> --since <prev>` command including any target override. Each delta reviewer
   reads its delta must-read set in full, checks `<prev>..<head>` against its delta rules, checks `<base>..<head>`
   against every file marked `(newly routed since <prev>)`, and verifies manifest honesty and `HISTORY.md` accuracy for
   the touched files. At execution and landing the caller gives the reviewer the changed premise as a neutral question,
   without earlier verdicts or proposed answers. Read every interdiff hunk. Scope judgment and lead duties to those
   changes, their consequences and newly routed obligations. Trace assumptions through the code that creates, changes
   and consumes the state, including unchanged callers. Expand the relevant details and route any missing paths. Report
   incomplete coverage if another area needs review. The caller assigns that work or uses item 5 if earlier conclusions
   no longer hold. Do not reopen unrelated parts of the stack.

   If `<prev>` no longer resolves in git (for example, an unpushed rewritten commit after a cross-host handoff), fall
   back to item 5.
5. **Tier 2 — Full fresh blind all-shard rerun (`scripts/spec-for --diff <base>..<head>`).** Require a full rerun over
   the whole candidate whenever:
   - `<prev>..<head>` edits a root spec (`INTERNALS.md`, `CONTRACT/global.md`) or changes the meaning of a category 1 or
     2 rule under "Rules that need the maintainer";
   - `<prev>..<head>` broadly redesigns behavior across multiple areas or amends an earlier PR in a way that invalidates
     conclusions across the stack;
   - prior coverage was broken across shards, or `<prev>` cannot be resolved; or
   - the review is at planning (which routes planned paths or `--part` rather than a git diff) and draft or goal-file
     changes alter planned behavior, obligations, approved rule wording, steps or routing.

   Before launching a third substantive pass (Tier 1b or Tier 2) on the same candidate, state in the working log the
   specific case or changed premise the previous review no longer covers and batch all pending repairs first; no
   identifiable changed premise means no launch.

Whenever a later independent review runs (including Tier 1b delta passes and across stages such as landing after step
11), keep the fresh reviewer blind to prior conclusions. Afterwards the caller compares the new findings against earlier
settled wording and reopens a settled wording choice only on a new concrete failed case, a changed premise or evidence
that the repair failed — never on a phrasing preference alone, never dismissing a `needs the maintainer` finding or a
new substantive finding just because the rule ID appeared before, and always recording the finding and comparison basis
in the working log when declining to reopen settled wording.

Record the review state briefly in the plan's working log (or the landing round record): reviewed base and head as git
commit IDs, scope and completed shards, resulting head after fixes, and the disposition — local verification (Tier 0),
delta review since `<prev>` (Tier 1b), or the concrete changed premise that triggered a full rerun (Tier 2). In public
reports, distinguish "reviewed clean at this revision", "reviewed, then verified via delta review", and "reviewed, then
corrected locally".

## Output

At landing include "Bugs outside the rules" with the failing case, evidence, impact and smallest fix for each such bug.

Write the findings file in this order: the outcome and a one-paragraph reason; the reviewed range (`base..head`, plus
interdiff `prev..head` for a `--since` delta review), intent revision (or draft path at planning), scope, commands run
and anything incomplete; findings grouped by verdict, most severe first (violates, made stale, missing, then complies),
each with the rule ID (or the proposed home for a missing rule), the file it lives in, the quoted evidence, its outcome
tag, the not-routed flag if any, the originating range at landing, and the smallest drop-in fix (from the rule's repair
owner when sharded, per "Fan-out over shards", with the unchanged authority that determines it when local); the rule
changes the work makes, each with its ID, base and new text, whether it needs the maintainer, the approval or settled
intent that covers it (or none), and whether the plan lists it; at planning, the must-honor and must-change lists; the
searches for unrouted rules and what they found; the manifest-honesty, blast-radius, co-change, spec-edit and
comment-scope results; the concern answers; the size warning's largest contributors and files, when the routing warned;
rule defects; disagreements; proposed tests or lints; and the untouched list. A shard's reviewer opens with its shard
number and command. Only the lead gives the searches for unrouted rules, the manifest-honesty, co-change and
comment-scope results, the concern answers and the size warning's contributors. Every other section is per shard: each
reviewer gives it for its own shard's rules and spec files (the rule changes the work makes among them), and the lead's
also covers the spec files and plan entries in no shard. Write a section with nothing to report as "None" rather than
leaving it out. Apart from the findings file, change nothing and touch no version-control state.
