# Retrying credential delivery

## What this was about

You save a GitHub token choice for an SSH host. Farhelm saves the choice but the host doesn't receive it. Saving the
same choice again isn't available. Previously, if you reopened Host settings → Credentials, you couldn't see the problem
there and the host's Retry menu item only mentioned reconnecting.

Following the decision at review of the credential save changes, Host settings now shows the current failure and its
reason. On a connected host, both that page and Hosts details point to **Retry** in the host's menu. It reconnects and
tries delivery again. The menu explains this in both Hosts and the navigation rail. There is no separate resend button.

## Things you should know

- A save can stop waiting after 20 seconds while delivery continues. The save result stays visible and says to use Retry
  if Hosts shows **Credentials not delivered**. If the host reports a different failure, the page shows both reasons.
  Editing the form hides the old save result and leaves the current warning visible.
- The page hides the current warning during a save or if the host's identity changes. After an identity change, reopen
  Host settings to see the current host. Offline hosts get no credential Retry advice. After a failed sandbox or
  container deletion, **Retry** still means **Finish the deletion**.
- If the explanation changes under an open menu, the menu closes. Reopen it to see the current action. Credential
  storage, delivery and Save behavior are unchanged.
- The full screenshot refresh also picked up eight stale references from the sleeping-host notice in Restart and the
  Claude setup and folder guidance already on main. I checked those against the earlier changes.

## Open questions and possible follow-ups

No open decision. For the user experience effort, finish the already planned work on unseen delivery reports in Settings
before planning more credential changes. The timeout case shows why a host's current warning alone can't tell you
whether someone saw an earlier save result. That separate plan covers leaving Settings. The wording here uses delivery
for clearing a saved credential too, since the same reconnect sends the removal. Changing that terminology across the
app would be a separate wording decision.

## PRs

- [#7569](https://github.com/scode/farhelm/pull/7569/changes) — Show how to retry credential delivery in Hosts.

## Checks run, reused and skipped

The recorder ran `cargo nextest run --locked -p farhelm-gui --lib -E "test(/^hosts::/)"` and the narrow selection
`-E "test(credential_retry_changes_close_the_menu)"`. For screenshots it ran
`python3 scripts/check-gui-goldens.py --jobs 16` with `--update` for captures and without it for comparison.

- On Linux x86-64, the recorded farhelm-gui Hosts nextest selection passed all 551 tests
  (`534d4f75-10ec-4600-981f-f56fd956ac6e`). Two development runs assumed the menu still drew an empty frame
  (`9aa15ada-4ce1-42a1-bc0d-befe43310d7a`, `54a28e77-dddc-4629-b144-cc5edf541b57`). The test now checks that a push
  alone closes the menu without sending a command. It passed in isolation (`2a8b88c7-9e18-4df4-a729-ae1c5c0a1a94`) and
  in the suite.
- Inspected the light and dark screenshot update (`26d6df77-346c-4a08-a732-04e39b3c6578`). The full GUI golden
  comparison passed (`9ba208c8-14d9-48b0-a40f-77c2b5b20d2d`). No runtime skips.
- GUI all-target Clippy with warnings denied, Rust formatting, test delay checks, spec checks, TODO links and changelog
  format passed. The spec checker reported 375 warnings, none on the final amendment's paths.
- The final checks covered 3553496d, verified identical to 684fde21 after folding the changes into the PR. Skipped the
  full workspace and end-to-end suites because this changes GUI presentation only.

## Review gate

Opus high prompted the conditional wording after a save, edit and Discard coverage and comment corrections. The whole
stack was reviewed, then verified via delta reviews. Retry advice now has a stable identifier per host, so tunnel
changes don't move it to a different identifier. Gemini 4 Neon high prompted one wording fix to give the live warning
direct instructions. All required findings are resolved.

### Landing

This landed together with [#7568](https://github.com/scode/farhelm/pull/7568/changes), which makes sure you see a failed
delivery before Settings closes, and with the plan that lets an agent replace another session
([#7558](https://github.com/scode/farhelm/pull/7558/changes),
[#7560](https://github.com/scode/farhelm/pull/7560/changes),
[#7563](https://github.com/scode/farhelm/pull/7563/changes)). The report suggests finishing the Settings plan before
planning more credential changes. That plan is now on main too.

The two credential plans fit together. Settings keeps what happened during your save, and Host settings follows the
host. After a successful **Retry**, Host settings drops its warning while an open Settings window still shows the
report. Both tell you to use **Retry** in the host's menu. They share one release note, which reads well with both
changes.

Main had already refreshed the eight old screenshots that the report says this plan picked up, with the same pictures.
So this PR now only changes the two that show its own new text.

The rebase needed no decisions. An independent reader checked the rebased change against the specs and for bugs, and
found nothing to fix. The review before delivery covered the whole change, so one reader was enough this time. The
reader comparing the three plans noticed that this one also fixes an item in the review queue: no message said how to
send credentials again. I removed that item in #7569 so nobody plans it again, and shortened three others that it partly
fixes. I also removed a misleading rule reference from a code comment. There are no new leftovers.

These checks cover all three plans together, on Linux x86-64 with four test slots and no retries.

- All 17,579 tests of the workspace except the desktop wrapper passed (run `8b720672-0a62-49c2-a3ee-adb67955cf8f`). That
  was just before the last corrections, which changed only comments, spec text, review queue items that the credential
  plans fix and the ten screenshot references. One case skipped itself, because it needs zsh and the test machine has
  none.
- The screenshot comparison first failed on exactly the ten Settings pictures that the agent replace plan changed (run
  `ab9082d6-aefb-4518-9998-6573c667641d`). After the update, all 920 pictures match (run
  `1c3743a7-38a0-446f-9cab-54e46e379470`).
- Clippy passes on the combined code for every crate, the desktop wrapper included, with warnings as errors.

`cargo fmt --check`, the test delay check, the changelog format check, `python3 -B scripts/spec-for check`,
`python3 -B scripts/todo-picker.py check`, `python3 scripts/check-agents-md.py` and `dprint check` on the changed
Markdown all passed.

I skipped sessions with real agents, which need your go-ahead. I didn't repeat the user-facing text review. The landing
changed no wording in the app, only what agents read from the command line in the agent replace plan.
