# Conversation reports from agents

## What this was about

When reviewing how an agent reports the conversation to resume, a reviewer could miss the shared rules for accepting
that report. They were in the capture module's private notes, outside the reading list for agent-specific checks.

## Things you should know

The shared contract now includes the five admission steps, the guarantee that rejection before the write changes
nothing, and the rule that a slow wait for exclusive access is logged without timing out. Farhelm accepts and rejects
the same reports as before. Refresh and Restart still have their own rules.

## Open questions and possible follow-ups

Two older comments in `store.rs` describe checking the process chain twice. Farhelm checks the recorded chain once. I
left those comments alone because the plan expressly excludes edits to admission code and tests.

## PRs

- [#7072](https://github.com/scode/farhelm/pull/7072/changes) Make the report rules visible when reviewing agent checks.

## Checks run, reused and skipped

Each rule has one summary and one detail, both byte-for-byte identical to the originals. I checked the history and
references. `scripts/spec-for --summaries` on capture and `scripts/spec-for --index` separately on `core.rs` and each of
the five vendor files showed all three rules. I reused those checks from `c033f7cb` because only the introductory
paragraph changed afterward. `dprint check` on the five edited files, `git diff --check` and
`python3 scripts/check-agents-md.py` passed. `python3 -B scripts/spec-for check` reported 371 warnings and no errors. I
skipped runtime tests because only documentation changed.

## Review outcome

Opus found no blocking issues. I clarified which checks remain in the private notes and verified that edit locally. Both
shards of the whole-stack spec review passed at `3ca6f4ac41ba`. I skipped the user-facing text review because no in-app
wording changed.
