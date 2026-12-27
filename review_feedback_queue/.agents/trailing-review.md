# Trailing code review

This file is the trailing code review: what the request means, who reviews by default, and the procedure from pinning
the range to the review-result PR. It belongs to the "Trailing code review" reading list in
`review_feedback_queue/AGENTS.md`.

## Trigger and default reviewer

"Perform trailing code review", or similar wording around "trailing code review", means review the in-scope changes in
every commit after the last trailing-reviewed commit through the current tip of `main`, then feed the findings into this
queue's existing recording flow. "Review scope" below defines which changes are in scope. The saved checkpoint is in
`review_feedback_queue/TRAILING_REVIEW.md`; the procedure is `review_feedback_queue/.agents/trailing-review.md`,
"Procedure".

Use the `persistent-review` skill for the primary review of the pinned range. Check whether each change does what it
promises, preserves existing behavior users rely on and handles failures without losing user work. Report defects even
when the spec is silent. The consequences of a defect determine its priority, including any security impact.

Only the primary review runs under the skill; the independent drop check (`review_feedback_queue/.agents/recording.md`,
"Independent drop check") does not. Default to the current agent's backend, model and reasoning effort. Honor any
requested backend, agents, models, effort or review emphasis, subject to the skill's supported backends and
observable-delegation requirements. Do not ask the user to choose a reviewer when they have not specified one. If the
requested or default configuration cannot meet the skill's requirements, report the limitation and leave the review
incomplete rather than silently substituting.

## Unattended by default

A trailing review runs unattended from the request to the draft review-result PR, whether or not the maintainer happens
to be watching. Treat it as an unattended run under `AGENTS.md`, "Unattended runs": do not stop to ask the maintainer
anything along the way, not about buckets, coverage, filters, drops, group sizing or reviewer configuration. Decide,
write the reason into the feedback file or the completion record, and list the judgment calls in the final report so the
maintainer can revisit them at triage.

A hard blocker is the only reason to stop, and it has to be a real one: something the procedure cannot get past by
deciding, such as a missing or invalid checkpoint, a reviewer backend that cannot run, or a fenced action (merging,
publication, deletion) the request does not authorize. Even then, keep every finding already produced, report the gap,
and leave the checkpoint unchanged as "Procedure" step 4 describes. A decision that is merely uncertain is not a
blocker.

When a finding's bucket is uncertain, record the higher of the buckets in question. Write the uncertainty into the
feedback file (what would move it down, and what the bucket rests on) so triage can lower it. This is how a trailing
review surfaces bucket uncertainty to the maintainer under `review_feedback_queue/AGENTS.md`, "Priority buckets".

## Review scope

Review landed product code, product tests and their helpers and fixtures, and executable maintainer tooling, including
build, validation, provisioning and release scripts. Include build and runtime configuration that determines how that
code behaves or what is shipped, such as dependency manifests, lockfiles and CI workflows. Also review changes to the
module spec tree (its spec files, the manifests in their front matter and the shared contracts), judged for soundness as
`.agents/spec-compliance-review.md`, "Checks beyond the verdicts", judges spec edits, and changes to the separate
subdirectory contracts, such as `crates/terminal-host/SPEC.md`.

Repository workflow metadata is not a review target: plans and their reports, the review feedback queue, triage and
decision ledgers, TODO and flake records, agent instructions, historical records, and similar descriptions of how work
on the repository is organized. Ordinary documentation, release prose and other prose specifications are also excluded.
In particular, do not file findings that a code or spec change failed to update user-facing docs pages under
`website/src/content/docs/` or `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit docs pages");
stale user-facing docs are handled by dedicated docs refreshes, not per-PR edits (only `custom-agent-contract.md` when
the CLI custom-agent contract changes, or a missing `website/CONTRACT.md` `[[docs]]` mapping, is in scope). These
exclusions apply even when a metadata file contains code examples; they do not exclude executable maintainer scripts
merely because those scripts operate the planning, review or release workflows. Classify changes by their purpose, not
just their file extension or top-level directory.

Excluded material may still be read selectively as context needed to judge an in-scope change, interpret its contract,
or apply the recording coverage checks. Do not assign it mandatory review ranges, create review groups for it, or search
it for independent findings. Reading instructions and checking existing coverage remain required; those reads do not
expand the review targets.

Inventory every commit in the pinned range, but assign only its in-scope changes to reviewers. Preserve each selected
commit's patch rather than replacing the history with an aggregate endpoint diff. Record excluded paths and their scope
reasons so coverage is auditable. Deliberately excluded changes are not unread coverage gaps and do not block the
checkpoint. If the entire range is excluded, launch no reviewers: record that no in-scope changes were present and
prepare the checkpoint proposal through the normal result PR procedure.

## The script

`scripts/trailing-review.ts` does the mechanical steps; the comment at its top lists the commands. Use it rather than
writing your own versions. When it is wrong for the review at hand, work around it in your scratch space and say so in
the final report; the review does not authorize changing it. It decides nothing: grouping, judging turns, buckets, drops
and what gets queued are yours. Its run directory goes in your agent scratch space.

- `start` pins the range, checks the checkpoint and inventories every changed path (step 1 and the path part of step 2).
  Its path rules are the usual reading of "Review scope", which classifies by purpose, so skim the in-scope list it
  prints and override a wrong call with `--include` or `--exclude`. It refuses to let a path it does not know pass.
- `groups` takes your grouping as JSON (an array of `name`, `purpose`, `interfaces` and `changes`, where a change is a
  PR number or commit hash, optionally with `:<path prefix>` to split a large commit). It refuses a plan that leaves an
  in-scope change out or assigns one twice, and writes each reviewer's pinned text and brief.
- `turn` queues a reviewer's next turn; pass questions and cross-group input with `--extra`. `status` shows the turns
  waiting for your judgment, with one line per new record, and `record` prints one record in full.
- `dispose`, `usage` and `publish` record your decisions, total the token use for the completion record, and write the
  queue files, `INDEX.md`, the checkpoint and the history.

`turn` launches Claude Code reviewers only. For another backend, write each turn's launch script from the
`scode-harness-shellout` skill and queue it with the `persistent-review` scheduler; `usage` does not cover those turns
either.

## Keeping the coordinating session small

Everything the coordinating session reads or prints is paid for again on each of its later turns, and a review takes
dozens. In the review through `02a74e95` that session filled its context before the review was over, mostly with whole
indexes, whole records and scripts it wrote. So:

- Decide from summaries. Print a record's detail only when its summary does not settle the decision, or when you are
  about to write its queue file or register entry. A candidate that could be `highest` always gets its detail read.
- Do not print a queue file list, `INDEX.md`, `TRAILING_REVIEW_HISTORY.md`, a findings log, a patch, an audit report or
  a previous run's files. Search them for the line you need.
- Send a command's long output to a file in the run directory and print its count or its failures. That includes
  formatters and checks: run them on the files you changed, not on the repository.
- Reviewers' replies are at most 15 lines; what does not fit belongs in the findings log or `progress.md`. `turn` and
  the brief say so. The limit never justifies leaving out an unread range or a question.
- Keep `current-state.md` in the run directory to what the `persistent-review` skill asks for and what you would need
  after a compaction, and rewrite it instead of appending to it.

None of this narrows the review. When a decision needs text you have not read, read it.

## Coverage check

Whether a finding is already covered or filtered is judged by one fresh agent, not by the coordinating session: it takes
the whole index, the filters and the plans, which are much larger than the findings. Run it once the reviewers' findings
are final, and again only for findings that arrive or change later.

Give it a file with every open finding's full record, and every candidate you may retain, plus the reading list in
`review_feedback_queue/AGENTS.md`, "Coverage agent of a trailing review (the instructions it is given)". Do not tell it
what you expect. For each finding it returns one of these, and writes the answers to a file in the run directory:

- not covered, naming the closest existing items it compared, if any;
- covered, partly covered or filtered, with the source's path and heading, the exact text it relies on, and how the
  trigger, consequence and scope match or differ;
- extends an existing queue item, naming the item and what is new;
- unclear, naming what might cover it.

Its answer is a proposal. You read the quoted text and decide, treating unclear as not covered. A drop it proposes goes
through the register like one of your own, and the independent drop check is always a different agent. An answer that
quotes nothing for a claimed cover counts as not covered.

## Procedure

`review_feedback_queue/.agents/trailing-review.md`, "Trigger and default reviewer", defines the trigger and default
reviewer. A trailing review covers `last-reviewed..review-tip`: the saved commit is excluded, and the pinned tip of
`main` is included. Requesting this review authorizes recording findings and updating the checkpoint; it does not start
triage, fixes, or execution of triage outcomes.

1. Fetch `origin/main` and pin its full commit hash as `review-tip`. Read `TRAILING_REVIEW.md` from that commit so a
   stale checkout cannot supply an older checkpoint. Verify that the saved full hash exists and is an ancestor of
   `review-tip`. If the checkpoint is missing or invalid, or the ancestry check fails, report the problem without
   inventing a replacement. If the two commits are equal, report that there is nothing new to review.
2. Apply "Review scope" to every commit's changed paths before grouping or launching reviewers. Use `persistent-review`
   to pin the selected inputs and divide them into bounded functional groups, mapping every in-scope change to those
   groups. Include the surrounding code and specification context needed to judge them. A net diff between the endpoints
   is not sufficient: it can hide changes introduced and later reverted within the range. Use the pinned revisions
   rather than an unrelated or dirty working tree. Give each reviewer the two full hashes, the complete commit list, its
   assigned scope, the `scripts/spec-for` command that routes that scope, and the instructions in
   `review_feedback_queue/.agents/recording.md`, "Running an agent review that feeds this queue". Also tell each
   reviewer to record every proposed drop of a finding in its findings log, whatever bucket it suggests, with the
   proposed basis and whatever text it cites; a drop mentioned only in prose is not recorded. The skill's findings log
   and progress files are required and stay in the agent scratch space; they are not the report files the queue's
   reviewer instructions forbid.
3. Run the groups under `persistent-review`, including concurrent launches, immediate findings logs, delivery audits,
   same-session continuation and later-turn synthesis. Monitor them as described under "Monitoring reviewers" below.
   Keep the skill's manifests, logs and completion evidence in the session's agent scratch space. Each reviewer's
   findings log is the authoritative record of its findings, candidates and leads, including `proposed_drop`,
   `possible_cover`, bucket and confidence. Tell reviewers that a continuation reply reports only what changed since
   their previous reply, and that they do not write out the three-part record in
   `review_feedback_queue/.agents/recording.md`, "Running an agent review that feeds this queue". After a reviewer's
   last turn, you render that record once from its findings log with the skill's tooling. The delivery audit reports
   supply the files and ranges read within the assigned scope; anything the reviewer itself reported as unread comes
   from its log. Every lead still open at the end is resolved into a finding or a refuted candidate, or recorded as a
   finding that keeps its uncertainty. Reconcile the logs, including withdrawn findings, with the replies so candidates
   cannot disappear before the queue's independent drop check. A drop that appears only in a reply's prose goes back to
   its reviewer to be recorded in its log: in its existing synthesis or discovery turn, or, when its turns are over, in
   one continuation that asks only for that and starts no new discovery. Apply the usual coverage, deduplication and
   filtering requirements, as "Coverage check" above describes. Then build the check's register: every withdrawn
   finding, every finding with `proposed_drop` and every finding whose latest event lowers its consequence gets an entry
   regardless of bucket (do not filter this register by bucket), along with every drop you proposed while applying those
   requirements. Run the check as `review_feedback_queue/.agents/recording.md`, "Independent drop check", describes,
   outside `persistent-review`. Until its verdicts are back, close no reviewer as `complete` in the scheduler: a closed
   reviewer cannot take another turn. When the check does not agree with a drop that a reviewer recorded, send the
   verdict to that reviewer in one continuation that asks it only to record the finding, with any disagreement in the
   record's detail, and starts no new discovery. The finding is recorded whatever the reviewer answers. If the reviewer
   cannot be continued, write the finding from the verdict yourself and say so in the feedback file and the final
   report. Record retained findings in feedback files and `INDEX.md`, preserving their reviewed commits and provenance.
   A trailing review is an automated review of committed code for the purposes of `FILTER.md`.
4. Only after every group meets `persistent-review`'s completion requirements, every commit has been inventoried and
   every in-scope change reviewed, every finding and proposed drop has been handled, and all retained findings have been
   recorded, update `TRAILING_REVIEW.md` to `review-tip` in the same change as the queue updates. Findings need not be
   fixed for the review to be complete. An incomplete persistent review, unread scope, or an unresolved recording step
   or independent drop check leaves the checkpoint unchanged; retain findings already produced and report the gap. Do
   not advance to commits that landed after the pinned tip, and do not overwrite a checkpoint another run has advanced
   without reconciling its coverage and queue changes. Besides its heading and preamble, `TRAILING_REVIEW.md` holds only
   the `Last reviewed commit:` line, whose format step 1 relies on, and the latest run's completion record. Before
   writing this run's record there, move the record already there to the top of
   `review_feedback_queue/TRAILING_REVIEW_HISTORY.md`, below its NOTE. The history file is not read during a review.
   When rebasing over another run's review result, reconcile the history file so that each record appears in it once.
5. Use `jjstack` to put the checkpoint update, the move into the history file and any queue updates in one review-result
   commit and draft PR, including when there are no retained findings. The checkpoint on `main` advances when that PR is
   merged; preparing the result alone does not advance it there. Merging is a separate manual step for the maintainer.
   Do not merge automatically.

Report the exact range reviewed, the selected scope and deliberate exclusions, any coverage gaps within that scope, the
findings recorded or extended, and whether the checkpoint update is pending in a draft PR or has reached `main`. Include
the compact completion record required by `persistent-review`, with references to the retained evidence.

Close the findings report with the total number of new queue items and a summary grouped by priority bucket, in order:
`highest`, `high`, `other`. Show each bucket's count, including zero, and give a short user-facing TLDR for every new
item under its bucket. Count only newly recorded items; describe extensions to existing items separately before this
summary. Preserve material uncertainty in each TLDR so a conditional lead does not read as a confirmed bug.

Put the review-result draft PR's diff link immediately after the grouped summary. If no draft PR was created, put that
fact and the reason there instead; do not imply that an interrupted review completed or create a PR when there were no
new commits to review. The closing status banner below, when required, comes after the link or explanation.

## Monitoring reviewers

Monitor every running reviewer for stalled progress and blocked turns, including cybersecurity refusals. Start with job
state and exit status, file timestamps and growth, compact delivery audits, findings counts and short progress notes.
Silence alone does not establish a stall. Use the persistent-review and shellout skills' monitoring and continuation
rules; inspect findings and final replies when they need a decision.

Keep whole transcripts and routine activity out of the orchestrator's context. Delivery audits use the evidence helper,
not manual transcript reading. When metadata cannot explain a suspected stall, use a separate diagnostic agent with only
the job handle and artifact paths. Have it inspect execution metadata and narrowly relevant errors or refusal text, then
return the failure category, last observed progress and next permitted step. It must not read implementation payloads,
reproduce a bug, perform the review, or return source or transcript dumps. This diagnosis earns no review coverage.
Targeted transcript inspection still needs the permission required by `persistent-review`.

If a reviewer encounters a cybersecurity block, continue its original identity only with permitted defensive work.
Narrow the instructions as needed: source inspection and documented contracts, with no bug reproduction, exploit or
payload construction, runtime or network experiments, process operations, or live-install actions. Do not use a helper,
another identity, concealed summaries or repeated requests to bypass a safety control. A narrower continuation does not
establish coverage of work it omits. If the reviewer still cannot complete its assigned scope, preserve its findings and
evidence, report the exact gap, and leave the checkpoint unchanged under the completion rule above.

## Closing status banner

Trailing-review result and merge reports end with a loud Markdown banner only when the review is incomplete or
checkpoint handling is exceptional; an ordinary draft PR awaiting merge needs no banner.

Use the banner for unread scope, unmet review or recording requirements, a result that omits the checkpoint advance to
the pinned tip, a requested merge that fails to land that advance, or an explicitly authorized advance despite an
incomplete review. A completed review with its checkpoint proposal in the draft PR is the normal outcome. The marker
reaches main when the PR merges; report that publication state plainly without the banner. If the checkpoint already
equals the tip and there is nothing new to review, no banner is needed.

An investigated uncertainty retained under `persistent-review`'s completion rules does not itself make the review
incomplete or trigger the banner.

Use this standalone level-two heading, followed by bold status text, as the final block of the response:

```markdown
## TRAILING REVIEW NOT FULLY COMPLETE

**Review: <complete or incomplete, with any remaining gap>. Checkpoint: <the exception, actual saved hash on main and
any proposed or explicitly authorized advance>. Next review starts after <actual saved hash on main>.**
```

State the actual review and checkpoint status separately. An explicitly authorized checkpoint advance does not turn an
incomplete review into a completed one. Keep the banner outside code fences in the actual response, and put nothing
after it: no PR link, validation note, or sign-off. An ordinary sentence elsewhere in the response is not a substitute.
