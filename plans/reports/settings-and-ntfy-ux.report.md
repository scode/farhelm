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

### Landing

An ntfy server address that fits when pasted can grow past 2048 bytes when encoded. Saving it could leave a setting that
a later save or import refused. Farhelm checks both sizes and explains the limit in Server URL help. A refusal
containing only spaces, including nonbreaking spaces, now falls back to the command and status. A trailing Unicode line
separator still gets a visible spelling. The shared error display also serves other dialogs. I checked the affected
settings and import rules and added missing references to them.

I ran a full independent spec review in three parts. Independent reviewers checked the later fixes against the affected
rules. I kept the size limit in help because the agreed Save error has fixed wording.

This round covers launch and Trash errors, Settings and ntfy, dictation, approval dialogs and startup. I checked the
combined changes against each other and intervening changes on main with an independent reader. The launcher and SSH
changes on main preserve the same failure and retry boundaries. The plans share Settings, the session pane, screenshot
references and the effort index. I kept the entries from each plan and checked the result together. Two fixes to the
spec checker let reports quote a question from a plan whose rule is still in draft. The checker still checks goals and
decisions immediately.

`python3 -B scripts/spec-for check` passed on the rebased stack. The draft terminal rule no longer caused an error. On
the combined tree I checked Rust formatting, test delays and spec warnings. I reused the preceding instruction,
changelog and TODO checks because the later edits only changed Trash diagnostics, their tests and a test reference. I
skipped a full workspace run and on-demand CI because the changes since delivery are covered by the targeted checks
below and the executor checks above.

The SSH test worker was unreachable. On x86-64 Ubuntu 24.04 boats I used the test recorder with
`cargo nextest run --locked -p <crate> --lib -E 'test(/<selection>/)'` with four slots and no retries. These combined
checks passed without runtime skips.

- `farhelm-supervisor` at 2986c70c, `^launch::|spare_take|checkout|trash`, 259 passed
  (5659f5b9-e615-46ba-8b44-953958dba06d). I reused the unchanged launch coverage and checked the later checkout changes
  at e85015f7 with `spare_take|checkout_trash|trash_remover|fast_forward|ready_checkout`, 68 passed
  (62ad9af7-b741-4aa7-b563-4182c2a998d9). For the last recovery change I ran `trash_remover|checkout_trash` at f5c1e6cc,
  44 passed (4ce5d0e8-6343-49e7-b27d-4aeeb42d9300). I repeated that selection at 4ac9bdc6 after separating relative
  names from older errors, 44 passed (9c58e137-c9c8-4aef-b54b-2f666941850e).
- `farhelm-helm` at 2c81bccf, `ntfy|config_bundle`, 114 passed (b035d068-1611-4312-b6ed-bc0d4eb38b29). No later edit
  changed how the helm checks or saves those settings.
- `farhelm-gui` at e85015f7, `voice|dictat|ntfy|approvals::|operations::|a_keyless_sends_answer`, 449 passed
  (1945f83a-7858-4d35-a368-8680b5f904c7). Later GUI edits only changed Trash notices. I ran `rail_notices::|trash::` at
  4ac9bdc6, 119 passed (de6ca710-4e8e-4a62-b622-1ae05dd47d86).
- After the final wording correction I reran `startup_identity_failure` in `farhelm-supervisor`
  (82c78485-f0a4-4501-bf82-4c30cdddbd9d) and `old_cleanup_reasons` in `farhelm-gui`
  (14af8828-efe3-403b-8baf-a0bce0947914) at 43833b6d. Only line wrapping in those assertions changed afterwards.
- `python3 scripts/check-gui-goldens.py --jobs 16` passed at 38369135 (328da727-dc1f-437e-8dc3-bc7e76d15b30). The last
  changes handle older saved errors and folder verification failures. The notice scene uses a plain permission error,
  which still renders unchanged.

I reused the desktop updater tests at 31293306 because the landing fixes leave the updater untouched.
