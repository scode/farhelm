## What this was about

Dismissing a Delete banner could lose the only copy of the path to a checkout left behind. Delete and Replace now save
cleanup notices in Notifications, even when the operation returns immediately or an agent requested it. Dismiss marks
the saved copy read. That includes notices about containers whose stop Farhelm couldn't confirm. Saving and marking are
best effort. Neither failure changes the result of the operation.

## Things you should know

- When an approved agent launch fails and cleanup removes the sandbox or container, Notifications gives the recipe,
  destination and reason if the helm has stopped waiting for the agent. This covers deleting or replacing the asking
  session, losing its host connection and reaching the helm's 30-minute limit. The helm can miss a killed command, an
  earlier timeout at the agent or a disconnect while delivering the answer. Check host progress and logs in those cases.
  A launch crash or helm exit can also leave no notice. If cleanup failed, look in Hosts.
- A session Delete still pending after 20 seconds stays visible on the row, in its menu and at the top of the session,
  including after bulk Delete. As agreed, this matches ordinary session Deletes. The row keeps the 20-second reply even
  if Delete later fails, so it can still say it's running. Check Notifications for the failure reason. The line clears
  when another action starts, the session leaves the list, its host disappears or starts deleting, or the window resets.
- When deleting a whole sandbox or container fails late, check Notifications and delete again if needed. If the helm
  already knew that the machine was sealed against new sessions, Hosts has the reason and Retry instead. Ordinary SSH
  host removal still logs late failures only. Ship late deletion notices (#6834) in the same release as failed agent
  launch notices (#6820). Cutting a release between them would require a separate database upgrade in #6834 to keep
  older helms from trying to read the new notices.
- One failed discard can produce two notices. One records the Delete outcome. The Checkout Trash entry gives the move
  error and offers Retry. A new move failure updates that reason without ringing again.
- The session bell can copy a dropped Claude conversation ID or the first four container IDs named by a Podman warning,
  separated by spaces. Older notices remain text-only. Copy requires a valid conversation ID using ASCII letters,
  digits, hyphens and underscores, or full hexadecimal container IDs. If you scroll the focused button out of view,
  Enter or Space brings it back. Press again to copy.

## Open questions and possible follow-ups

A Retry that fails before trying the move (for example, a database failure) can leave the previous reason on the entry.
I left that case alone because this change covers the move itself. The next docs refresh should correct the session list
and deletion guides on which notices reach the bell and when Hosts offers Retry. Code plans leave those pages to the
docs workflow.

## PRs

- [#6816](https://github.com/scode/farhelm/pull/6816/changes) keeps cleanup notices after Dismiss.
- [#6820](https://github.com/scode/farhelm/pull/6820/changes) reports failed agent launches after the wait ends.
- [#6825](https://github.com/scode/farhelm/pull/6825/changes) keeps slow session Deletes visible.
- [#6834](https://github.com/scode/farhelm/pull/6834/changes) reports late sandbox and container deletion failures.
- [#6837](https://github.com/scode/farhelm/pull/6837/changes) shows the move error in Checkout Trash.
- [#6843](https://github.com/scode/farhelm/pull/6843/changes) copies IDs from the session bell.

## Checks run, reused and skipped

I ran recorded `cargo nextest run --locked` selections on Linux with four slots and no retries. I reused the following
results for unchanged behavior. Later edits to the same paths changed wording, test expectations, comments and spec
routing. The wording checks below cover the changed strings.

- Delete, Replace, Stop and notices passed 771 tests at `0e0d9069` (`380eee2d-1e17-4a90-bc57-21167b6c726e`). An earlier
  run failed to compile a test borrowing the window (`2a90b698-9ec7-430b-ba06-b59a4163dfa9`).
- Agent launches and notices passed 76 at `95759b48` (`91f006f9-b5ae-432e-bd5d-9799bd7d1597`). I exercised the receiver
  going away without waiting 30 minutes for the same path.
- Slow Delete and related GUI tests passed 938 at `a2245a60` (`133137cd-df5a-4596-8316-e29071d4d0d9`), then 61 covering
  Stop refusals at `10f05795` (`e5ddb8af-2976-4e7d-ab73-59293d48e991`).
- Late deletion and related notices passed 540 at `b808a7aa` (`af2408bf-2f78-429b-88c3-73b65431c18b`). Discard, Trash
  and notices passed 64 at `d19a4a96` (`22d37503-e3ea-499d-b6b0-eff4e7a6f1a3`).
- The first combined bell run stopped during compilation (`6265807d-195f-4d75-a422-ce9875b815d9`). I split it and
  reduced build concurrency. A regression test reproduced hidden Enter overwriting the clipboard
  (`d6c77135-90cd-4c04-93bb-c70cb5e545aa`). With the fix at `8fe8bdaa`, 27 GUI tests
  (`537af7aa-02b6-4613-a9a3-3a91371b6d94`), 49 backend tests (`9f4830ab-8119-449f-afb8-bdec1cc22d00`) and the
  failed-stop integration test with real systemd and a Podman stand-in (`b402b8d2-e5a4-4f77-9065-b3517786ad35`) passed.
  The full GUI screenshot comparison passed there too (`38d74bfb-1f51-43a3-a3a5-009d2c9cb394`).
- Clippy caught an unnecessary clone in a launch test. After removal, that test passed at `30bebfb1`
  (`baa87fee-0962-4bbc-8c62-c89ae6fe4ff7`) and `cargo clippy --locked --all-targets -- -D warnings` passed with existing
  manifest warnings, also on the final wording at `e455b2e0`.
- After the wording edits, all 154 selected notification, Delete and Trash tests passed at `e455b2e0`
  (`a6a0a74a-e720-4326-955f-7096e2572417`). I reused the screenshot comparison because those strings don't appear in the
  reference scenes. Formatting, test delays, instruction links, spec, TODO and changelog checks passed with existing
  instruction and spec warnings. I skipped the full workspace suite and real cloud provisioning. The targeted tests
  exercise both sides of the reply deadline and the failure cases with controlled hosts.

## Review gate

Each draft received a separate Opus High review. I addressed the findings, including skipped actions erasing the slow
Delete line. Some code reviewers read only part of the specs. The independent spec reviews covered all assigned rules
and caught a notice identity collision and the hidden Copy issue. The whole-stack review found a missing dependency
between Podman cleanup and notification rules. A fresh delta review verified the correction at `8df1bf10`. Gemini 4 Neon
High reviewed the wording. I addressed all seven findings, keeping the unanswered container request explicit, and
verified the wording corrections locally at `e455b2e0`.
