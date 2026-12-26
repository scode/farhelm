## What this was about

Dropping a file into a session gives the agent a copy even on the same computer. A reviewer worried that edits to the
copy could disappear. You chose to keep that behavior and explain why. Attachments let people refer to text, images,
documents and audio in a prompt without making temporary files themselves.

## Things you should know

Editing the copy leaves the original alone. Stop and supervisor restarts keep attachments, except when a restart
finishes an interrupted Delete. Deleting the session removes the copies. Even if a later step fails and Farhelm reports
the failure, the files can already be gone. This change adds no warnings, labels or Save controls.

A recording has separate protection. Even after the WAV uploads, Farhelm keeps the local recording until delivery to the
terminal or chat draft, or until the user discards it. Retrying a failed upload still takes another Send.

## Open questions and possible follow-ups

No decision needed. The separate `attachment-lifetime` plan covers what Delete and Replace ask before removing files.

## PRs

- [#6948](https://github.com/scode/farhelm/pull/6948/changes) clarifies temporary prompt copies and closes
  `local-file-drop-gives-copy.md`.

## Checks run, reused and skipped

The first spec check found the attachments document over budget. After tightening the affected rules, spec checks passed
with 382 unrelated warnings. Markdown formatting for the contracts and decision history, instruction checks and diff
whitespace checks passed. Verified the archived decision against the original. No checks reused or runtime tests run
because only prose and review records changed.

Commands at the final revision, with the original stack base abbreviated

- `git diff --check 79e037bb..HEAD`
- `dprint check CONTRACT/attachments.md CONTRACT/voice-dictation.md spec-lore/HISTORY.md`
- `python3 scripts/check-agents-md.py`
- `python3 -B scripts/spec-for check --warnings --diff 79e037bb..HEAD`
- `python3 -B scripts/spec-for check`

## Review gate

Opus High confirmed the recovery guarantees and flagged the size limit, quoted rules and a heading. I shortened the
text, preserved the quoted wording and made the heading explicit. Spec review deferred to landing (#6855). Skipped
user-facing text review because no in-app or CLI wording changed.
