# Search rules in the session launcher

## What this was about

Someone changing the session launcher could miss four search rules. Looking up the rules for the main view showed an
empty search contract even though the view implements part of each rule.

## Things you should know

The view's reading list now covers where the command field sits, how results fit in wide and narrow windows, what Tab,
Escape and outside clicks dismiss first, and when the form remembers the last template or setup. The wording and both
references to tests for holding Escape are unchanged. This doesn't change how the launcher works.

## Open questions and possible follow-ups

A separate feedback item covers Reset choices in Restart with. It restores the session's settings, while the general
rule describes remembered values. I left that item open because this plan only moves the existing rules and leaves their
meaning intact.

## PRs

- [#7075](https://github.com/scode/farhelm/pull/7075/changes) Show the four search rules when reviewing the launcher
  view.

## Checks run, reused and skipped

- Compared `scripts/spec-for --index` on `launcher/view.rs` alone before and after. The search contract now lists all
  four rules. `scripts/spec-for --summaries` on `launcher/search.rs` still shows all eight, including four private ones.
  I checked history and references and verified each moved summary and detail against the original byte for byte.
- `dprint check` on the four remaining edited files, `git diff --check` and `python3 scripts/check-agents-md.py` passed.
  `python3 -B scripts/spec-for check` reported 371 warnings and no errors.
- No checks reused. I skipped runtime tests because only documentation and the feedback queue changed.

## Review outcome

Opus found no issues. The whole-stack spec review passed at `5e8808cac600`. I skipped user-facing text review because no
in-app wording changed.
