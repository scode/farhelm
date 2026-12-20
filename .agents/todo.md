# TODO.md: the board, tldr todo and the todo flow

For an effort, also read `efforts/AGENTS.md`. Apply the TODO freshness rules below to briefs and their links too.

> NOTE: In an unattended run (plan executor, landing monitor, delegate), an instruction here to ask, confirm with, or
> propose to the maintainer follows `AGENTS.md`, "Unattended runs".

## TODO.md

`TODO.md` is the maintainer's running list of wanted fixes and features. When a PR addresses an entry, remove that entry
in the same PR — the file only ever describes what is still wanted. Do not add entries on your own initiative; they are
the maintainer's. Four exceptions: a deflake run (`deflake/AGENTS.md`) records the flakes it finds as Deflake entries,
recording a newly established open flake in `FLAKES.md` adds its Deflake entry, the plans landing monitor records each
call it makes for the maintainer on a blocked plan in "Plan decisions to revisit" (`plans/.agents/landing.md`,
"Answering blocks"), and a drift run files real drift in "Immediate" (`docs/harness-drift-tests.md`). When a Deflake
entry is removed, remove the matching line in `deflake/known-flakes.txt` in the same PR: the deflake sweep reads that
file as its exclusion list, so a stale line is a test that never runs again.

Only the final ``Plan: `plans/queue/<slug>.md`.`` assigns work. Record origins as ``From plan `<slug>`.`` so the picker
can still offer the item. Run `python3 -B scripts/todo-picker.py check` to find dangling assignments.

"tldr todo", "what's in the todo", and similar requests mean the FULL list, grouped under the file's own bucket
headings, in the file's order, one to two sentences per entry: what it is and, when the entry says so, why or the first
step. Every entry, not a selection — the point is to see the whole board at a glance. Bold a short handle at the start
of each line so an entry can be referred to by name afterwards.

For linked entries, name the effort. Also run `python3 -B scripts/todo-picker.py efforts` and show a separate short list
of open and paused efforts, including those without any TODO. Say what's unplanned, queued (call out held and blocked
plans), awaiting review, ready for reassessment or awaiting source repair. Include finished efforts only on request or
when any of their reports still await approval.

### Todo flow

A message starting with "todo flow," makes the session a todo-capturing session for the rest of the session. The point
is that captured entries land on main without the maintainer having to remember to ask: a TODO edit left sitting in a
working copy is easy to forget, and a forgotten one is lost the next time the workspace is reused.

In such a session, each TODO or effort capture carries an implied "jjstack make a PR and merge it" once discussion is
done, meaning the entry is written and nothing about it is waiting on the maintainer's answer. Load the `jjstack` skill,
put the change on the latest main, open the draft PR, and land it per that skill. A later revision of an entry that
already landed is a new PR of its own. Run `dprint check` on changed files, `python3 -B scripts/todo-picker.py check`
and, for a new file, `python3 -B scripts/spec-for check`. Report unrelated pre-existing dangling assignments and
continue with unaffected captures. These commits and PRs skip the `scode-commit-msg-reviewer` cold read, even where
standing instructions say to always use it: for a one-line TODO capture it is not worth the wait.

Capturing is verbatim by default: write the issue down in the maintainer's own words and add nothing else. No up-front
investigation, no reproduction attempt, no reading the code to check or refine the claim, and no findings appended after
it. A pasted screenshot is the one thing to interpret, because it has to become words. Investigate, reproduce or
interpret the issue first only when the same request asks for it; the job of a capture is to get the item onto main
before it is forgotten, and the diagnosis belongs to whatever work later addresses it. The file's own shape is the only
other addition for an ordinary TODO. For an effort, also capture the agreed brief and any requested links.

Before adding or revising an entry, and before answering any question about what TODO.md currently holds (a "tldr todo"
included), fetch and rebase the working copy onto the latest main per jjstack: `jj git fetch`, then rebase the
working-copy change onto `main@origin`. Other sessions land TODO.md changes throughout the day, so a checkout that was
current when the session started goes stale within it, and an answer read from it can miss entries or list ones that are
already gone. In a stack (a deflake run, plan or triage execution), fetch and read main's `TODO.md` instead of rebasing
mid-run, and keep both sides when the stack's own rebase meets a `TODO.md` conflict.

NOTE: The implied merge applies ONLY to pure capture in TODO.md and/or `efforts/<slug>.md` briefs. It never covers
`efforts/AGENTS.md`. If anything else has been touched — code, specs, other documentation, even an unrelated edit still
in the working copy — do not commit or merge anything automatically. Say so and ask how to proceed. The implied merge is
for pure TODO capture; it is not a way to land other work without review.
