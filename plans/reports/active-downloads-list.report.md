# Downloads

## What this was about

You could switch sessions or close a tab while a download ran, but then you couldn't tell whether it was making progress
or stop it. Even in the open session, a result could fade while you were in another app, or another result could replace
it.

Open Downloads below the bell from any session with the keyboard or pointer. Each row shows the file, session title if
any, bytes received and, when the size is known, a total and progress bar. Cancel stops that download immediately and
silently. Once the whole file arrives, “Saving…” replaces Cancel. The running count gives way to a red failure count on
the narrow rail when failures are waiting. On the wide rail you see both. The button goes away when the list is empty
and closed.

## Things you should know

- As agreed, a download that finishes out of view or under the unreachable-host card still gets a banner. It doesn't
  also wait in the list. In the open terminal or chat, failures now name the file.
- For results without a banner, if the window was inactive, a dialog was open, or another result hid or replaced the
  message, Downloads keeps the result. You get the actual saved path, including any number added to avoid a collision,
  or the file and failure reason. A saved file that couldn't be opened counts as saved and says what went wrong.
- Closing the list clears results shown while it was open. Results below the fold stay until brought into view. For a
  row taller than the panel, reaching the last line counts. A reconnect preserves waiting results and ends running
  downloads. Quitting clears both.
- A file can grow during the read. The bar stops at full even if the byte count goes higher. Cancel just as the last
  bytes arrive can leave a complete file in Downloads without a message. Once the helm starts putting it in place, the
  app can still be a moment behind. No partial file is published.
- Progress alone causes no redraw with the list closed. With it open, progress can redraw other visible parts of the
  window up to ten times a second. Caching those views would risk losing accessibility information.
- The change that keeps recent chats open landed after this stack's base. At landing, check that a download finishing in
  a hidden chat still produces its banner.

## Open questions and possible follow-ups

No decision needed to use the list. I left opening or revealing a saved file and copying its path from a result for
separate work. The agreed list only reports the outcome. Copying file contents is a separate operation, so its progress
and failure messages still omit the file name. A stalled network mount still has no read deadline. Choosing a timeout
would change how long a slow download can run. These remaining issues stay in the feedback queue or the user experience
effort, where two of the original reports moved.

On Linux a configured Downloads path containing invalid UTF-8 can still display replacement characters. That's an
existing limit of how the helm reports paths. Changing the representation would need a separate decision.

## PRs

- [#6842](https://github.com/scode/farhelm/pull/6842/changes) lets the helm report progress while saving.
- [#6853](https://github.com/scode/farhelm/pull/6853/changes) adds Downloads, Cancel and file names on failures.
- [#6864](https://github.com/scode/farhelm/pull/6864/changes) keeps missed results until seen.

## Checks run, reused and skipped

Runtime checks used `python3 scripts/record-test-run.py` on Ubuntu 24.04 x86-64. Selected tests ran under
`cargo nextest run --locked` with four slots and no retries. No runtime skips in the selected tests.

- At 907908dc, 55 client transfer and Downloads panel tests passed after wording changes
  (241c3066-08ba-4d5c-bde4-437bcb4669c9).
- Reused 6751609f for the shared row width. All 281 selected download, notice and rail tests passed
  (b04fa3fd-ad30-4ae6-ad15-b123e62f6375), as did the full `python3 scripts/check-gui-goldens.py` comparison
  (740576e5-ea71-43b0-beea-a12ce17b12a4). The later copy changes affect no captured scene.
- Reused 50010b8e for the wider terminal, chat, session, transfer, focus and layer interactions, 1,496 passed
  (d44d7f23-61bf-40c3-b025-dd1ed6f00446). Later panel timing, width and text changes had focused coverage above. An
  earlier chat click test failed (392a5da5-a9c6-4144-9d02-a93ed93ad3ed) because the center of a two-line message fell
  between links. The corrected test checks a covered link directly and passed alone
  (0b28b0f9-fcdc-484d-ae20-00f61e820a2c) and in the wider selection. Interrupted syncs produced no test evidence.
- Reused 611786a8 for 74 helm, client and protocol tests including a real helm (3f7c6a04-6778-4b22-a6c9-9d62c27bb5c1)
  and e2b1eebb for the added progress interval test (1edf9373-05cb-4706-ab11-a890f766ffc7). The save and cancellation
  logic is unchanged. The client message changes were retested above.
- Rust formatting, whitespace, test delay and spec checks passed. Reran dprint, instruction links, TODO and changelog
  checks at 907908dc. They passed. No native macOS run on the Linux worker. Skipped unrelated workspace and installer
  suites because the change is confined to desktop downloads and their presentation.

## Review gate

Opus at high effort reviewed each PR. I addressed its findings, including double-click handling and keeping covered
results. The first PR's spec review had local wording corrections. The other two and the whole stack were reviewed and
then verified by independent delta reviews. The final stack review led to a fixed width for repeated text and a more
precise description of the progress bar and Cancel. Neon at high effort suggested four wording fixes. I applied and
verified them locally, including the Close tooltip and the error when the helm never confirmed whether the file was
saved.
