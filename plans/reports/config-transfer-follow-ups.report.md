# Configuration export and import

## What this was about

Quitting during a transfer could leave private copies of your configuration on disk, including saved credentials. A
failed Retry could also let an import go ahead after Farhelm had detected a conflict with this machine's identity. And
an export could fail below the bottom of the Settings window without you ever seeing the error.

## Things you should know

- Ordinary Quit removes active working copies and refuses new ones. A crash or force-quit can still leave one behind.
  Farhelm does no cleanup sweep at startup.
- If this machine reports a changed or duplicate identity, Farhelm refuses imports until the host connects again or you
  adopt its new identity. Removing the other host alone won't do it. Otherwise an SSH host in the file could be this
  machine and keep permissions intended for another host.
- Restarting Farhelm forgets the conflict. After the first successful connection, an ordinary outage still allows
  imports. An identity reported on a different protocol version doesn't start a refusal or clear an existing one.
- Export and Import each show progress and results under their own button. If an export fails out of view, even behind
  an approval dialog, **Export & import** gets a mark. Close and Escape show the failure before closing. Starting
  another export replaces it. Importing leaves it alone. Failed import checks don't prevent closing.
- Save and Discard still apply to the listed edits when Settings stays open for an unseen failure. If you move on while
  Save runs, Settings leaves you where you are. The next Close shows the failure. If Discard has to wait for an export
  and that export fails, you keep your drafts as before.

## Open questions and possible follow-ups

The transfer page already tells Settings directly when a pending close can resume. That conflicts with the GUI rule that
a child should send an event instead (R-0M22M). The new visibility updates use events. I left the older callback alone
because changing the order of close notifications needs a separate check of which failures the dialog remembers. The
docs refresh note covers the change to Retry. This plan leaves the public docs to that refresh.

## PRs

- [#6780](https://github.com/scode/farhelm/pull/6780/changes) removes working copies on Quit.
- [#6793](https://github.com/scode/farhelm/pull/6793/changes) keeps the import refusal through failed retries.
- [#6804](https://github.com/scode/farhelm/pull/6804/changes) keeps export failures in view.

## Checks run, reused and skipped

The runtime checks used the recorder on x86-64 Ubuntu. Nextest ran with four slots and no retries.

- Reused `cargo nextest run --locked -p farhelm-helm --lib -E 'test(/config_bundle|config_routes/)'` (61 passed,
  `8328cb1c-b0fe-4b54-b9cf-4ab52cf9597b`) and the desktop `desktop_quit|desktop_loopback` selection (2 passed,
  `17b69121-dc2e-4c25-a44c-37eadb40b59c`) from `b2fb58fa`. Quit and scratch cleanup stayed the same.
- Reused the helm selection `config_routes|^manager::|record_first_contact|retry_after_failed_setup` at `ce5f1d26` (181
  passed, `eda32a20-4976-4771-bc7e-5570c77d5197`). It covers the changed import routes, including a conflict after the
  first connection recorded an identity but setup failed. The later host message edit is covered below.
- Two earlier runs of the same Settings selection failed. In `129f349d-716c-41c3-919c-b1f851000eea`, a new test assumed
  an error fit with a warning above it. I separated the visible and clipped cases. In
  `4a858c74-e252-4596-a6aa-1d6584bf35fd`, returning focus after Cancel clipped 35 pixels off a long import refusal.
  After I corrected the scroll, the focused test passed (`a577c2af-1b58-4e07-a0dd-b3d287173edd`), then all 488 Settings
  tests passed (`cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^settings::/)'`,
  `7d5f846e-0d15-4d54-b08f-4cb9ff31a01e`).
- The full screenshot comparison passed at `ce1548ac` (`python3 scripts/check-gui-goldens.py --jobs 16`,
  `cada5e91-a560-4a15-9c96-6f7d251abc94`). The later wording changes affect a failure tooltip and a host error absent
  from the reference scenes.
- After the wording changes the combined build exited with status 143 before testing
  (`7b90fc76-ccae-4be0-a83c-7b59c6cb1cf8`, cause unknown). Separate nextest runs passed on the final tree. The helm
  selection `^manager::|config_routes` passed 177 tests (`ff44058d-17a1-42dc-a318-54081138df2c`) and the Settings
  selection passed 488 (`82a8cb40-f7de-439c-b3f5-2610a40cc08c`).
- Rust and Markdown formatting, changelog format, instruction links, spec structure and test sleep checks passed. I
  skipped the full workspace and installer suites. The targeted tests cover the desktop quit handler, the helm's import
  decisions and the Settings interactions. Installation didn't change.

## Review gate

Each PR had an independent Opus High review. The repairs included checking the recorded identity on a retry after
incomplete setup and measuring long results that don't fit beside their buttons.

The whole stack passed spec review after a delta review verified the corrections to comments about when an import locks
live state. The digest check still precedes all locks. Reading the version can take the temporary folder lock.

Gemini 4 Neon High confirmed the Save and Discard help. I applied both wording suggestions. The failure tooltip now
works even if the page is already open, and the message about a changed host uses the button's name, Take over. I
verified those edits locally against the rules. They change no behavior.
