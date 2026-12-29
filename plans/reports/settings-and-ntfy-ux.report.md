# Settings, updates and ntfy alerts

## What this was about

Turn on ntfy without entering a topic and click **Save**. The reason the save failed used to be easy to miss below the
window. Settings now scrolls to the error without moving focus. If you already moved on, it leaves your page, search and
edits alone. Select a section marked **!** to see its error.

**New recipe** now puts the cursor in **Name**. Saved recipe names remain read-only. Settings → Hosts explains how to
reach the **Hosts** panel in the main window to manage individual hosts.

**Check for updates** in Settings → App used to leave you looking in the sidebar for the result. Look under **Version**
for the outcome, any recovery advice and whether a restart is waiting. The result stays there while the updater reports
it, even after it disappears from the sidebar. To restart, close Settings and select the version at the top of the
sidebar and choose **Restart to update**, or quit and reopen Farhelm.

## Things you should know

Farhelm trims spaces around the ntfy server URL and topic. If you paste a URL ending in the same path segment as the
topic, Settings warns under **Server URL**. As decided during planning, you can still save it because a self-hosted
server can legitimately use that path.

Turning on blocked alerts and asking agents to report blocks remain separate choices. If only the first is on, Settings
explains beside **Send test** that Farhelm won't request those reports on future starts or restarts. Unsaved changes and
disabled alerts take precedence there.

**Send test** keeps the HTTP status and suggests what to check for common failures. It skips redirect and HTML bodies
and uses the error message from a standard ntfy JSON reply. Background alerts still omit reply bodies.

## Open questions and possible follow-ups

The stack removes the seven tracked findings and their TODO. The evidence supports keeping the usability effort open.
Plan one focused check next. When closing Settings after an on/off setting fails to save automatically, focus recovery
can still scroll past the error. That separate report concerns closing the dialog, outside the page Save and sidebar
actions here. Reproduce it with focus inside the departing page and check both closing Settings and pressing the page’s
**Save** button before changing their shared scroll helper.

Two container identity errors in Settings → Containers still say “from Hosts” or “in Hosts”. The plan explicitly left
container checks out. When revisiting those messages, name the main window's Hosts panel.

The plan keeps a plain-text fallback for malformed, truncated or nonstandard replies. Masking finds literal tokens and
topics there. An unusual server that encodes a secret differently could still show that encoded text. Deciding whether
to omit such replies entirely would change how much diagnostic information users get.

## PRs

- [#7330](https://github.com/scode/farhelm/pull/7330/changes) reveals refused saves, focuses new names and clarifies
  Hosts.
- [#7340](https://github.com/scode/farhelm/pull/7340/changes) shows the update result in Settings.
- [#7351](https://github.com/scode/farhelm/pull/7351/changes) explains ntfy setup and test failures.

## Checks run, reused and skipped

The full screenshot comparison at afcdb69d found two expected differences in Settings search
(42e7d3aa-9816-4336-a944-521f7a1cccba). A reboot cleared temporary evidence. The replacement Linux worker's full
`check-gui-goldens.py --update` run rendered 892 images on the same source tree (0b0d092c-1286-4a16-a7b7-a21716518994).
Both changed images removed obsolete sidebar advice. I inspected and published the light and dark references.

After the wording review, 699 selected GUI tests passed on 2c7a385e with `cargo nextest run -p farhelm-gui --lib`
filtered to Settings, recipe editing and update readouts (80fb7798-ba34-43ab-8aa7-0615822042c1). A second full
screenshot update (f8a9f091-dd1e-4969-ae00-7f4f3016acfc) rendered 892 images. The only changes were the light and dark
Hosts instructions naming the navigation rail. The 892 published files matched the captures byte for byte. An
interrupted comparison stopped before reaching the worker. The retry passed the full screenshot comparison at 9cee3e18
(ff095e06-9f65-43f1-ad7c-33faa680da99).

Reused two recorded passing selections from before the reboot. The later changes were confined to the GUI, documentation
and screenshot references. The reboot erased the earlier raw logs and exact command lines. The plan log retains the
scope, revisions, counts and run IDs.

- Helm configuration and ntfy at c0e0e573, 84 passed (762d9bfd-9f2c-44b6-a8e9-fb578afb20d9).
- Desktop updater at 31293306, 93 passed (ebc5cbf6-6d0a-4ac2-9249-0c0d29e09ca7).

Earlier interrupted builds provided no pass evidence. Formatting, diff whitespace, changelog format, TODO links and spec
checks passed. The spec checker reported 364 warnings and no errors. Skipped unrelated suites because the targeted runs
cover the changed behavior.

## Review outcome

Each PR had an independent Opus review at high effort. Corrections included avoiding duplicate advice for a failed
update that already has a warning. The whole-stack spec review found missing update guidance and unclear summaries and
comments. Both follow-up reviewers verified the corrections, including installer documentation coverage.

The final Gemini 4 Neon wording review led to four changes. The app now names the navigation rail and the version number
at the top of the sidebar, clarifies which sessions get blocked-alert instructions and explains the repeated topic in
the URL. I kept the planned invalid-URL message verbatim so punctuation wouldn't look like part of the address.
