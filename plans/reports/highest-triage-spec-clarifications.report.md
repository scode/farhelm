## What this was about

Ten triage decisions accepted limits in existing behavior. The specifications now say when those limits matter and why
they’re accepted. The drafts also archive the ten decisions. No product behavior changes.

## Things you should know

- Remote uninstall can check one supervisor and stop another if someone redirects a running service’s state folder
  symlink and starts a second supervisor on the new target. The original assessment assumed sessions would survive. On
  Linux the service stop ends the first supervisor’s terminal and agent hosts. On macOS those hosts survive. Verifying
  live locks remotely across platforms was judged too complex for this unsupported setup.
- A recipe can lose its base if someone copies an unfinished Tensorlake snapshot into another recipe before Farhelm
  records it. A later rebuild, preparation or deletion can delete that recorded snapshot. Keeping it could leave
  untracked charges.
- Removing a live terminal tab’s private socket can hide the tab. A Stop that requires zero tabs still checks for it. A
  Stop that counted another tab can end the hidden shell too. Automatic cleanup can end an already adopted shell in this
  case. Removing private files is unsupported.
- Codex can show Waiting while the main turn works if only a child needs permission and no other background work is
  running. The main turn alone then triggers no work question on Stop, Restart or Suspend and doesn’t prevent automatic
  suspension. Tracking that turn separately across all work checks was judged too complex.
- After restoring an older supervisor database, a second supervisor restart before a recovered chat’s first report can
  leave a helm that missed the first update showing stale status. With Skip session confirmations on, Delete and Replace
  can then proceed without asking. The unsupported restore case didn’t warrant persisting another status.
- Restart checks a recovered chat without a live connection for input once before verifying the conversation. Work
  starting after that reading can be stopped without asking. A second check would narrow the gap but add a possible
  connection failure during recovery.
- After a reboot, refusing a retry can remove a session that ran but left no launch evidence. The same record can
  describe a session that never started. Removing it lets Farhelm settle the retry.
- Manually starting Farhelm inside a session is unsupported. On Linux even closing the shell tab used to start it can
  end the nested app, supervisor and hosts in that tab’s scope. Sessions in separate scopes survive and reconnect. The
  policy calls for a clear refusal where it’s trivial to detect.
- Development tools may signal process numbers recorded in the same run. If the process exits and the OS reuses its
  number, cleanup can stop an unrelated process. Reuse is unlikely in a short test. Longer runs accept more risk to keep
  the tools simple.

## Open questions and possible follow-ups

The Tensorlake sandboxes guide says rebuilding preserves a snapshot another recipe uses as a base. It needs the
unfinished-snapshot exception above. The Restart guide says only Running triggers a work question and promises a check
at the moment of restart. It should cover confirmed background work while Waiting, the Codex child permission exception
and the earlier check on recovered chats. Both guides need a separate docs update because this plan excludes website
pages.

## PRs

- Remote uninstall and redirected state folders [#7243](https://github.com/scode/farhelm/pull/7243/changes)
- Recipe bases copied during a build [#7244](https://github.com/scode/farhelm/pull/7244/changes)
- Hidden tabs on Stop [#7245](https://github.com/scode/farhelm/pull/7245/changes)
- Automatic cleanup of adopted tabs [#7246](https://github.com/scode/farhelm/pull/7246/changes)
- Codex child permission waits [#7247](https://github.com/scode/farhelm/pull/7247/changes)
- Restored status after a second restart [#7248](https://github.com/scode/farhelm/pull/7248/changes)
- Restart of recovered chats [#7249](https://github.com/scode/farhelm/pull/7249/changes)
- Refused retries after reboot [#7250](https://github.com/scode/farhelm/pull/7250/changes)
- Nested Farhelm on Linux [#7251](https://github.com/scode/farhelm/pull/7251/changes)
- Process numbers in development tools [#7252](https://github.com/scode/farhelm/pull/7252/changes)

## Checks

- `python3 -B scripts/spec-for check` and `python3 -B scripts/spec-for check --warnings --diff <base>..<tip>` checked
  rule references, ownership and coverage. There were 365 warnings and no errors. The history wording warnings predate
  the edits.
- `python3 scripts/check-agents-md.py` checked references after moving headings and deleting feedback files. It found
  two unrelated heading warnings and no errors.
- `dprint check <changed Markdown>` passed except for pre-existing formatting in frozen archive entries. To isolate the
  additions I extracted only added lines from `git diff -U0 <base> HEAD -- TRIAGE_OUTCOMES_ARCHIVE.md` and ran
  `dprint check --config dprint.json <appended-entries.md>`. It passed.
- `git diff --check <base> HEAD` passed. I checked the order, draft status and commit IDs with
  `gh pr view <branch> --json number,headRefOid,baseRefName,isDraft,state` and compared each pair of revisions with
  `git diff -U0 <original> <amended>` to verify that only archive links changed.

No checks were reused from other work. This is prose only, so I skipped runtime tests.

## Review gate

Each draft had a separate Opus high review. I addressed the findings, including which tabs Stop protects, when a cached
status survives and when Restart last checks for work. No in-app text changed, so I skipped the user-facing text review.
The four-part spec review found no required changes at this revision.
