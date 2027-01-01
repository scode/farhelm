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
