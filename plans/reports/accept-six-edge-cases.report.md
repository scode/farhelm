# Four accepted cases

## What this was about

On December 24 you accepted four cases where a destructive action can do more than someone might expect. The rules now
explain why each is accepted. Nothing changes for users. Two other findings from the original six moved to separate
plans for Ctrl+C and recalled slash commands.

## Things you should know

- If another Farhelm takes over a host while a Delete waits on the supervisor, the new owner gets no warning of the
  pending Delete. The original request still runs with its guards because the user already authorized it.
- If the session restarts while an agent's Stop request waits for approval, Allow stops the new program. The approval
  covers the session's main program and all its terminal tabs. It identifies no particular run. A changed host
  connection still causes refusal.
- When the list shows at least one open tab, Stop, Delete or Replace can close another tab too new to be counted. The
  app can't take input in that tab until it first appears in the list. Stop can skip the question. Delete and Replace
  still ask. When the list showed no tabs, the guard still refuses an open one.
- Uninstall on a remote Mac can delete files on a disk mounted inside Farhelm's program folder when the mount listing is
  ambiguous. Such a mount is extremely unlikely, and refusing every ambiguous line used to let unrelated disks block
  uninstall.

## Open questions and possible follow-ups

Whether an agent's Stop approval should show the session's status and tab count remains a separate feedback item. This
decision covered which run Stop can end. The plan leaves the display unchanged.

The next docs refresh can qualify the guide's statement that the host refuses extra running work, in the session and
settings guides mention that Replace still asks with tabs open, and clarify that the Mac removal plan names a folder as
a whole. The existing guides describe ordinary cases. This plan only changes the rules and review records.

## Pull requests

- [#6735](https://github.com/scode/farhelm/pull/6735/changes) covers Delete after takeover.
- [#6736](https://github.com/scode/farhelm/pull/6736/changes) covers an agent's Stop request after a restart.
- [#6737](https://github.com/scode/farhelm/pull/6737/changes) covers a terminal tab opened too recently to count.
- [#6738](https://github.com/scode/farhelm/pull/6738/changes) covers a mounted disk with an ambiguous name.

## Checks run, reused and skipped

I checked each case against the implementation. I ran `python3 -B scripts/spec-for check` and
`python3 scripts/check-agents-md.py` for rule and heading references, and `git diff --check` and targeted `dprint check`
for formatting. The full archive has older formatting differences, so I checked the appended entries separately and left
old records untouched. No prior runs reused. No runtime tests because the stack changes only rules, their history and
review records.

## Review gate

Opus reviewed each PR. I clarified authorization without a confirmation, why Stop covers a newer run, and how the tab
exception applies with several tabs open. I corrected a stale reference in the separate Stop feedback item. Each spec
review passed, then I verified the archive links locally. Both parts of the full spec review were clean at
`71a96c23f2da`. No in-app wording changed, so the user-facing text review did not apply.
