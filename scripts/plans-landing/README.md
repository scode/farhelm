# Landing monitor tooling

The mechanical steps of a landing round as commands, so the landing monitor runs the same guarded jj and gh sequences
every round instead of retyping them, and a session that resumes after a compaction or a reboot finds the tooling in the
checkout rather than in a scratch directory that may be gone.

NOTE: This is not the landing flow. `plans/.agents/landing.md` and `plans/.agents/reviewing.md` hold the rules (which
plans a round holds, what to review, when to block, what the notes say, when to notify), and they win over anything
here. Nothing in this directory makes a decision: conflict resolution, the cross-plan review, the choice of checks, the
notes' text and their cold read stay with the monitor.

- `landing.py`: one command per step, below. Python 3.11+, standard library only. `landing.py <command> --help` shows
  each command's arguments.
- `idle-watch.ts`: the watcher between rounds, and with `--blocks-only` the one that runs during a round (Deno).
- `notify.sh`: the plans notification send.
- `cross-review.ts`: inventory and check the independent reader's coverage in round scratch.
- `test-landing.py`: tests of `landing.py`'s log edits, round files, records pushes, claim check, notes rules and page
  escaping, and of `land` with real jj and git (a minute or two; needs `jj`).

## Arguments every command shares

`--checkout` defaults to the checkout holding the script, and `--repo` to that checkout's `origin` remote, so from the
monitor's own checkout neither is needed. The monitor log is `log.md` in the agent records' `landing` record, the
directory `cargo xtask records path landing` prints; it is never an argument. The commands that edit it expect the two
lines the monitor keeps there: `running, last checked <time>` in `## Status`, and `- Landing claim in progress: <text>`.
History entries go at the end of the file, under `## History`. How agent records work (the repository, the host files
and the records tool) is in `.agents/agent-records.md`.

Round commands take `--round <N>`, the round's number. The round's text files (`plans.txt`, `base.txt`, `prs.txt`,
`tested_commits.txt`, optional `expedite.txt` and `notes/`) live directly in the `round/<N>` record, the directory
`cargo xtask records path round/<N>` prints (`round-start` prints it too), so a resumed session reads them back from
there, and a replacement monitor finds them after a fetch, with nothing to copy or restore. Bulk never goes into a
record: `diffs` writes to `<scratch>/diffs/`, where `<scratch>` is a directory of the round's own inside the monitor's
scratch directory (for example `/tmp/farhelm-tmp/<id>/r<N>`, per `AGENTS.md`, "Agent scratch space"). `landing.py`'s
module docstring describes each file.

The commands push the records (`landing` and the round's `round/<N>`, or `landing` alone where no round applies) right
before each GitHub-changing step they take, and a push that fails stops the command with exit 1 before that step:
`claim` before `queue start-landing`, `land` before it rebases and pushes the stack, `record` before `queue landed`,
`land-docs-prs` before each PR, and `round-end` before any reservation and at the end. `log` and every other command
only write locally. A GitHub change the monitor makes by hand (`queue block`, `queue answer`, `queue stop-landing`) and
a notification it sends need their own push first (`plans/.agents/landing.md`).

While the records repository is failing, any of these commands can take over half an hour: the records tool waits and
tries once more by itself (`.agents/agent-records.md`, "The records tool (unattended flows only)"). What it says on
stderr is passed on as it comes. Leave the command running.

A failed records push, inside `land` or any other command, leaves any landing claim held and is handled per
`plans/.agents/landing.md`, "Pushing the monitor's records": notify, leave the claim where it is, and stop. It is not a
reason to block the plan or run `queue stop-landing`; both are GitHub changes, which a failed push rules out.

NOTE: Every command that reads or edits the monitor log, `log` included, first runs `cargo xtask records path landing`,
which brings the record up to date from the records remote and so fails while that remote is unreachable. During a
records outage, write the Status line (`stopped <time>: <reason>`) by hand in `log.md`, in the directory that
`path landing` printed earlier in the session.

`round-start` and `round-end` write the round's History entries themselves, `r<n> started, head <short sha>` and
`r<n> ended`. They are the source of the round number: the next round is one more than the newest `r<n> started` entry
in the log.

## A landing round, in order

Commands run from the checkout root, and `landing.py` is short for `scripts/plans-landing/landing.py`. Placeholders:
`<n>` is the round's number, `<record>` the directory `round-start` prints for it, `<scratch>` the round's scratch
directory, `<slug>` a plan, `<claim>` the id `claim` prints.

- Apply the clean-main boundary by hand (`plans/AGENTS.md`), then
  `scripts/plans-landing/landing.py round-start --round <n>`. It refuses a round whose record already holds `plans.txt`
  (that round was started already: resume it from its record) and a dirty working copy, runs `queue status`, appends
  `r<n> started, head <short sha>` to the log, and records the `[complete]` plans (in queue order, each with its
  bookmarks, now tracked) and the status head in the round's record. The round's plans are fixed from here on.
- `landing.py bases --round <n>`: each plan's pushed base, main's non-bookkeeping commits since it, and any `plans/`
  path its stack touches (step 3).
- `landing.py stack --round <n>`: stacks the plans in queue order on `main@origin` (refusing a plan that sits on commits
  in no plan's PR) and lists each conflicted commit with its files. Resolve conflicts by hand as a careful rebase.
- For an independent read run `cross-review.ts prepare` and `cross-review.ts check` as in "Accounting for a cross-plan
  read". The optional `landing.py diffs --round <n> --scratch <scratch> --oldest-base <commit>` writes a local overview
  excluding plans from main's diff. Skip it when reading the inventory's patches.
- `landing.py pr-map --round <n>`: writes `prs.txt`, refusing a bookmark without exactly one open PR.
- `landing.py tested --round <n>` when the combined checks start, then run the checks.
- For each plan, in queue order:
  - `landing.py claim --round <n> <slug>`: step 1. Writes `starting` to the log, pushes the records, runs
    `queue start-landing` (exit 10: no longer complete, skip it) and prints the claim id.
  - `landing.py land --round <n> <slug> <claim>`: step 5. Puts the whole stack on main in one go instead of merging PR
    by PR: it pushes the records, rebases the stack onto `main@origin`, refuses a conflict or anything but one commit
    per PR, gives each commit its PR's title with `(#<n>)` and its description, confirms the claim, pushes the branches,
    waits until GitHub shows exactly those heads, confirms the claim again, and moves main up over the commits, never by
    force. Before each PR's commit it checks that GitHub shows that PR open, on main and at that commit. If only
    bookkeeping commits moved main meanwhile it starts over with what has not landed; after any other commit, one since
    the monitor's last fetch included, it stops, for the monitor to check that commit against the rest of the stack. It
    also stops when someone pushed to one of the PRs. Then it waits until GitHub shows every PR merged, and ends by
    comparing main with the tested tree. The PRs stay drafts until they show as merged. After a failure, fix the cause
    and run it again: it goes on from what GitHub shows. A failure leaves the claim held, for the monitor to block or
    stop the landing per `landing.md`, except a failed records push, which is handled as described above.
  - `landing.py claim-land --round <n> <slug>` runs the two back to back.
  - Write `<record>/notes/<slug>.md` with a `CHECKS_PLACEHOLDER` line, and the round's shared checks in
    `<record>/notes/_checks.md`, then `landing.py assemble-notes --round <n> <slug>`, which writes `<slug>.final.md`
    rewrapped by dprint. Have it cold-read.
  - `landing.py record --round <n> <slug> <claim> <pr,pr,...>`: step 7. Writes `recording`, pushes the records, and runs
    `queue landed` with the final notes.
- `landing.py round-end --round <n>`: back to a clean `main@origin`, abandons the local copies of the round's merged PR
  heads (`--skip-unmerged` keeps a blocked plan's), reserves the next claim if the expedited plan in `expedite.txt` is
  still waiting on the same ticket, appends `r<n> ended` to the log, pushes the records, and prints `jj status`, the
  checkout's size and `queue status`. Prune if the size is over 50 GB, then start the watcher with that status's head.

`landing.py verify --round <n> <top-bookmark>` repeats the comparison `land` ends with.

## Between rounds and around them

- Waiting: run `scripts/plans-landing/idle-watch.ts --baseline-from <commit> --wake-on-any-blocked` as a background
  command whose exit wakes the session (`plans/.agents/watching.md`), adding `--ignore-blocked <slug>` for each block
  left for the maintainer. It runs `scripts/plans-watch.sh --wake-for lander --max-wait 6600` and handles the `idle`
  exit itself as `landing.md`, "Waiting between rounds", says (a `queue status` check, then a restart unless a round is
  due), so the model wakes only for a change, a round the watcher missed, a flag, a block, or an error that needs it.
  After a transient watcher error it restarts with `--interval 1800 --max-wait 3600` until a watcher exits `changed` or
  `idle`. It never writes the monitor log; retries are reported on its own stderr. It prints one `wake <reason>` line.
- Waiting for blocks during a round: run `scripts/plans-landing/idle-watch.ts --blocks-only --baseline-from <commit>`
  with the round's status head, plus the same `--ignore-blocked` list, in the background once `round-start` has recorded
  plans, and stop it before `round-end`'s watcher starts (`landing.md`, "A landing round"). It runs the watcher with
  `--wake-for lander-blocks`, and its idle checks wake only for a `[blocked]` plan, never for a `[complete]` one or a
  flag.
- Logging: `echo '<entry>' | scripts/plans-landing/landing.py log` appends a History entry and refreshes the Status line
  with the same real time. It writes the log locally and pushes nothing.
- Notifying: `scripts/plans-landing/notify.sh '<one line naming the slug>'`, or with `--urgent` first when the
  maintainer asked for true blockers to stand out. It never reads the topic file other than inside the URL.
- Answering blocks, step 4: commit the TODO entries on a bookmark, write the message to a file, and run
  `landing.py land-docs-prs --jjstack <jjstack skill>/scripts/jjstack <bookmark>=<message-file>`, which opens and lands
  each PR without waiting for checks.

## Reviewing

`review-page` embeds `review.css` in the fragment. Keep that file beside `landing.py`. Serve the result as generated so
every review gets the wider layout, numbered plan dividers and aligned approval cards. The badges on each “Approve +
follow council” card show which recommendations it authorizes. They use the same colors and labels as the opinions in
the blue box. Rating the advice in that box only records feedback.

From a plain git clone of your own (never an executor's or the monitor's checkout), on a fresh `origin/main`:

- `landing.py --checkout <clone> review-page --out <dir>/page.html --monitor-status '<status line>' --total <n> --council <council.json> [--efforts <efforts.json>] <summaries.json>...`
  builds the review page's body fragment for the `interactive-artifact` skill from the readers' summaries (JSON arrays
  of `{slug, prs, summary, done, leftovers: [{text, decision_needed}]}`) and the reports in the clone. Multi-plan pages
  open with an "At a glance" summary table (plan jump links, effort, Clean/FYI/decision badges, and summary); inside
  each plan, `decision_needed` items render in a warning callout separate from FYI leftovers and clean plans omit
  leftover filler. When any plan on the page belongs to an effort, pass `--efforts <efforts.json>` mapping each effort
  slug to one of two entries. Use `{"status": "Text selection is already queued."}` when there's nothing to decide. The
  effort heading, link and plan approvals remain. Only a new decision about the broader effort gets a picker. For that,
  pass `{recommendation, choices, status?, proposed_todos?}`. Give the source of the proposal and what it changes beyond
  the individual plans in `recommendation`. In `choices`, explain `leave-as-is` (rendered first as a clickable **Leave
  as is** button, matching leaving the picker unselected with no side effects) and at least one applicable action from
  `continue`, `reconsider`, `pause` and `finish`. For example,
  `{"leave-as-is":"Leave the effort open with both experiments unscheduled.","continue":"Draft a plan for the memory experiment for your approval.","reconsider":"Discuss which experiment to run first. Neither starts yet."}`.
  Each explanation appears inside its button. Omit irrelevant actions. Supply `proposed_todos` only for work requested
  by Continue. The page looks up each brief via `python3 -B scripts/todo-picker.py efforts --review <slug>...`, groups
  plans by effort in oldest-first order and puts any shared question after the group's reports. `--council` maps each
  plan with leftovers and each open `effort:<effort-slug>` question to the product council's opinion,
  `{record, items: [{about, outcome, opinion}], why, differed}`, or to `{unavailable: <reason>}`. `record` is the
  decision record's path in the clone, from which the page copies the members' answers, and `outcome` is `confident`,
  `tentative` or `deadlocked`. The texts are shown as written, so use no Markdown. Plans with an available opinion (not
  `unavailable`) also get two council-following choices alongside `Approve` on their own plan picker
  (`approve-follow-council` and `approve-follow-council-confident`). Each opinion still gets its own `council:<key>`
  feedback picker after the plan's or effort's own, and nothing acts on that feedback picker.
- `landing.py --checkout <clone> approve <slug>...` runs `queue approve` for each, from a fresh `origin/main` each time,
  and stops at the first failure. For linked plans first land the brief update per `plans/.agents/reviewing.md`. The
  command checks for the `## Review of <plan-slug>` heading. Check the contents against the current report yourself.

## Checking changes to these files

`python3 -B scripts/plans-landing/test-landing.py`, `deno check` and `deno test -A` on `idle-watch.ts` and
`cross-review.ts`, and `shellcheck scripts/plans-landing/notify.sh` (`.agents/validation.md`).

## Accounting for a cross-plan read

Run from the checkout root. Keep bulky files in round scratch. The monitor saves the small checkpoint per
`plans/.agents/landing.md`, "A landing round". Give each stacked plan one row in RANGES, in the form `label base tip`
separated by spaces. Use unique labels like `p1`, full Git commit IDs, the parent of the bottom PR and the tip of the
top PR. Reserve `main-1`, `main-2`, etc. for intervening main. Sort the distinct pre-rebase bases and the stack's main
base in ancestry order. Add one main row per consecutive pair, skipping identical endpoints. For bases A and B and main
C that's A through B and B through C. The first plan needs both segments and the second only B through C. Check net
effects through C, including reversals. If bases diverge, use each distinct nonempty base-to-main range instead. Verify
all rows and any empty diff warnings against the round before handing it out.

```
scripts/plans-landing/cross-review.ts prepare RANGES NEW_DIR
scripts/plans-landing/cross-review.ts check RANGES LEDGER
```

The first command writes one patch per label (moves appear as deletion and addition) and an `inventory` in a new
directory. H rows give inclusive line ranges in those patches. A binary, empty file or mode change with no text hunk
still gets a row. Inspect the underlying change where the patch alone doesn't show it. J rows group ranges by shared
path or literal rule ID, including references in context. Check every applicable plan pair and plan against its main
segments. Groups containing only main segments are omitted. There can be interactions with neither in common.

Start a separate LEDGER with the inventory's first line (the snapshot digest). Append one line per completed group, e.g.
`done H1-4,H9,J2 see note on launch refusal and sign-in`. Use one physical line starting with `done`, then IDs or
inclusive spans, comma-separated without spaces, then a disposition or a reference to it. Groups may overlap. Leave open
work out. The second command regenerates the inventory and reports counts and missing spans as JSON. It exits nonzero
for any gap, malformed input or stale digest. A pass says nothing about the quality of the dispositions or whether the
caller supplied every range.
