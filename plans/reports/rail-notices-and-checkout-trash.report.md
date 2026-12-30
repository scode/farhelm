### What this was about

A session limit could hide running sessions without telling you how to find them. The notice now explains which list is
limited and how to see what is missing. When a checkout cleanup fails, both Notifications and Checkout Trash show a
retry in progress and explain why Retry now might be unavailable.

Delete and Replace could leave a folder behind without enough context to find it. The warning now names the session and
host when known and offers Copy path for each recorded location. Notifications show how long ago each notice arrived,
with the full local time on hover.

### Things you should know

If a move may have succeeded, the notice can give both possible locations. Copy path preserves the whole path. Farhelm
keeps up to 16 distinct paths of at most 4,095 bytes each and skips overlong ones. Older notices and replies from older
hosts have no separate paths to copy. The app still offers the paths in the immediate warning if saving to Notifications
fails.

Checkout Trash says “Size unknown” when it has no measurement. When it has some, it labels the measured subtotal as
partial. The scan still stops at two seconds or 100,000 entries, so large folders can stay unmeasured. A refusal to
delete a folder now names a session using it and counts any others. Only a recorded exit warrants calling a session
stopped. The checks that protect folders are unchanged.

### Open questions and possible follow-ups

I recommend stopping here for the seven reports. Sharing the retry decision across both views and the path controls
across both warnings addressed the repeated problems. The next useful step is one review of the Trash header while hosts
are answering. It can still show zero checkouts before the first reply and suggest a partial measurement during a
refresh. The plan deliberately left that distinction queued because it concerns whether the listing is complete,
independently of whether sizes are known.

The separate request to identify and copy paths for ordinary trashed checkouts remains open. These warnings concern
folders that cleanup left behind. Showing recovery details for an already trashed folder needs a separate decision about
what information to retain and display.

### PRs

- [#7467](https://github.com/scode/farhelm/pull/7467/changes) explains session limits and shows cleanup retries.
- [#7477](https://github.com/scode/farhelm/pull/7477/changes) dates notices and makes leftover paths copyable.
- [#7481](https://github.com/scode/farhelm/pull/7481/changes) distinguishes unknown sizes from zero and identifies
  sessions preventing deletion.

### Checks run, reused and skipped

I ran targeted tests on Ubuntu 24.04 x86-64 through
`python3 scripts/record-test-run.py --kind development --runner nextest … -- cargo nextest run --locked` with four
threads and no retries. I kept the two unsuccessful runs separately. Their archived records cover only those attempts.

- Rail and Trash passed 123/123 at ae6c9096 (eb8e8dfc-43cc-4cfb-b2cf-4bbf29df11ff).
- The combined build at 46ed4df1 ended with signal 15 before tests ran (fef8372d-a6b6-47b9-9849-87c9fac7a2ec). I split
  it by crate. Helm sessions, notices, client and requests passed 478/479 at 7623fa51
  (da7b712f-0fa4-4f29-828c-916aa353ed44). The late Delete assertion expected the ID despite the fixture setting a title.
  With the title expectation it passed at fce9ee9c (a99cf30c-43c7-4d54-9c76-b8227a7c2f0b).
- Protocol and supervisor cleanup passed 350/350 (6d0b67bd-ef64-4f1f-a033-29f8c6c74184) and GUI notices, Delete, Replace
  and bulk operations passed 1,088/1,088 (1758b4d3-63fc-4009-82d9-7af92c74327a) at fce9ee9c. Both agent CLI and relay
  cases passed at c883e397 (4b2fc79a-3524-46aa-adbe-12f103584f91).
- Supervisor Trash, store, teardown and working copies passed 331/331 at 6a4fd760
  (df6205fa-ad14-4e4e-a256-70d13c5413d4). After marking shortened names, Checkout Trash passed 34/34
  (1b54247f-cdf9-4cd9-ba02-9cae2ed46998) and GUI Trash and notices passed 127/127 (a1664159-568b-4a4c-a25c-7f8cdac2d295)
  at a9ad3ba5.
- Full Linux GUI comparisons at ae6c9096 (36e9fa8d-394b-4fd3-b88f-e2d627e343f5) and c883e397
  (07b33dc9-60b8-4e0f-830c-efb771be0463) updated two themes each for retry advice and announcement age. The first age
  capture (8e46b3a0-d40c-4e1c-a639-a75091ddbbb9) exposed a placeholder date, so I set it relative to the test clock. All
  892 pictures matched at a9ad3ba5 (99e4d797-0f36-4b5f-a963-7e1e3cbec695).
- At b2034d8f I reran Checkout Trash on the supervisor (34/34, f34e982d-dca6-4011-84c5-7fbdc77890b9) and Trash and rail
  notices in the GUI (127/127, b6bbe932-2836-4228-bef3-7519ffc43223). I reused the a9ad3ba5 screenshot and lint results
  because the final edits only affect summaries, rule references, a tooltip and refusal text absent from these scenes,
  and test expectations.
- I reused the earlier passes where only fixtures or screenshot references changed, and reran the affected Trash and
  notice tests for the final changes. I skipped the full workspace suite because the selected tests exercise the changed
  interfaces and UI.
- Formatting, test sleep checks, instruction links, specs, changelog, TODO and whitespace checks passed. Strict
  `cargo clippy --locked … --all-targets -- -D warnings` stopped on each PR at the existing size difference between
  variants of `DirectAgentOutput`. All-target Clippy without promoting warnings to errors completed on the affected
  packages with no new warnings. Changing that unrelated protocol type is outside this plan.

### Review gate

Independent review caught missing session labels if a filter hid a row before confirmation, weak checks for the saved
title and an ambiguous cutoff in long names. I fixed all three and the reviewers verified the corrections.

The whole stack received a spec review, then I corrected and verified the summaries and rule references locally. Retry
progress needs a connected host, session-limit remedies apply while the problem is active, and deleting an entire
environment leaves no paths to copy from it. The shared Copy path control now lists the Delete rule it implements.

The wording review led to clearer update advice for older hosts and a distinct “Folder left untouched” label before a
refusal. I kept “Raised” on timestamps as the plan specifies.

### Landing

The switcher and session card plan landed first. Both plans touched Delete and Replace. The first changed how the
confirmation describes a command. This one retains the session title for the warning in case cleanup fails. The two
changes leave the confirmation rules intact.

Main also gained the Hosts panel and terminal changes and test fixes. The terminal's file actions and the new Copy path
buttons in cleanup warnings use the same clipboard, but each copies only what you selected. The changes to how hosts
with matching names appear in filters don't change which host owns a checkout.

One correction to the report above. An exit in a restored database can belong to a previous launch. If Farhelm can't
reach the newer one, it can't say the session is stopped. The warning now names the session and explains that stopped
sessions still need their folders when all the saved records show exits. It makes no claim about what's running now. The
deletion checks are unchanged.

Independent readers compared both plans with main. Five reviewers checked this stack against the specifications. One
found the stale exit case. Three reviewers checked the correction and the wording review cleared the message. I also
corrected the running count of session issues after both plans removed entries.

I reused the executor's `cargo nextest run --locked` coverage for protocol and cleanup at `fce9ee9c`
(`6d0b67bd-ef64-4f1f-a033-29f8c6c74184`) and the agent CLI and relay cases at `c883e397`
(`4b2fc79a-3524-46aa-adbe-12f103584f91`). The data sent with cleanup warnings didn't change in landing. I reused the
`python3 scripts/check-gui-goldens.py` comparison at `a9ad3ba5` (`99e4d797-0f36-4b5f-a963-7e1e3cbec695`) for the notice
scenes. The other changes affect different scenes and the revised refusal isn't pictured.

For both plans I ran `git diff --check`, `cargo fmt --all -- --check`, `dprint check` on changed Markdown,
`python3 -B scripts/spec-for check`, `python -B scripts/check-test-sleeps.py`, `python3 scripts/check-agents-md.py`,
`python3 -B scripts/todo-picker.py check` and `python3 releasing/check-changelog.py format`. I joined wrapped lines in
the release drafts. I skipped another strict Clippy run because of the existing protocol warning and the full workspace
tests because the changes overlap in the session list and host controls.

The first combined build ended with exit 143 before testing (`451ca1db`, run `70411148-ecc8-407f-b7bf-d743c6b03433`). I
couldn't establish why. After the corrections, I used one build job on Linux. The recorder ran
`cargo nextest run --locked -p farhelm-gui -p farhelm-supervisor --lib -E 'test(/^session_pane::/) | test(/^session_list::/) | test(/^hosts::/) | test(/^notices::/) | test(/^launcher::search::/) | test(trash) | test(waiting) | test(switcher) | test(delete_notice)'`
at `93206710` (run `011c1b54-ae1f-4a28-9eb5-01b78976cf63`). All 2,690 selected tests passed with no runtime skips. The
static checks passed at `d94fdb5e`, which differs only by removing a rule reference from a comment. The instruction
checker flagged two unrelated references and the specification checker reported existing warnings.
