# Point to the selected Mac app during uninstall

## What this was about

Suppose you moved Farhelm out of Applications and ran `farhelm uninstall` from that copy. If the volume holding
Applications didn't support file locking, uninstall stopped without removing anything, but told you to delete the copy
in Applications. That could be a different installation.

As requested, the message now names the folder it couldn't lock and gives the selected app's path in the deletion step.
Removal is still manual.

## Things you should know

The path comes from the uninstall preview. The lock failed before Farhelm could check the app again, so the message
can't track a later move. The guide now says to note that path before rebooting.

Farhelm's background service can keep running after you quit the app. The message still says to quit Farhelm and
everything started from it, reboot with “Reopen windows when logging back in” off, and leave Farhelm closed until
removal is finished. Remove the Terminal command only if it belongs to this installation. Keep other links and wrappers.
If another installer holds the lock, uninstall still tells you to retry.

## Open questions and possible follow-ups

None.

## PRs

- [#7150](https://github.com/scode/farhelm/pull/7150/changes) Name the selected Mac app in manual removal advice.

## Checks run, reused and skipped

- The recorder ran `cargo nextest run --locked -p farhelm --bin farhelm -E 'test(uninstall::)'` on x86_64 Linux with
  four slots and no retries. All 62 selected tests passed with no runtime skips
  (`bb93657a-7c8a-41c8-b8a5-97de5f113910`). They check the exact refusal with a newline in the moved path, lock
  contention in Applications and the separate version refusal.
- I reused that run and passing `rustfmt --check`, `python -B scripts/check-test-sleeps.py`,
  `python3 scripts/check-agents-md.py` and `python3 releasing/check-changelog.py format` from `406cade93cd8`. Only guide
  wording changed. `dprint check` passed, including a rerun on the guide. `git diff --check` passed.
  `python3 -B scripts/spec-for check` found no errors. The only warning in the changed files concerns an unrelated TODO.
- I skipped the full workspace suite and native Mac installation tests because only the diagnostic changed. The test
  exercises the message directly. Review traced the two paths to it without a volume that lacks locks.

## Review outcome

Opus found that readers could confuse the updated guide with the separate fallback for releases without uninstall. The
guide now refers to the corrected command's message. It leaves that fallback unchanged. With an older uninstaller, check
the app path in the preview before rebooting. If the refusal gives a different path, don't delete the copy it names. The
whole-stack spec review and Neon wording review were clean at `6f4ea68e5737`.
