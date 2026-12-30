### What this was about

When a recipe couldn't be deleted, Farhelm could give you a host number and tell you to remove containers without saying
which ones. Settings gave little feedback during cleanup, and old failures could look current. A saved recipe that
disappeared showed up as “Unavailable recipe” without its name.

### Things you should know

If containers still use the recipe's images, the refusal names up to five per host and counts the rest. A container
without a name appears by ID. The host uses its display name, including any alias. If its entry is gone or the host list
can't be read, you still get the cleanup error. Farhelm leaves images in use alone.

Both Refresh buttons in Settings → Containers check the hosts and list leftover containers. You see “Checking…” while
the previous rows stay visible. A complete empty result shows the local time of the check. Only the confirmed row says
“Deleting…”. If Tensorlake reports cleanup running before Delete answers, “Cleaning up…” takes over and focus moves to
Refresh.

Recipes show how long ago preparation failed and the local date and time of a failed snapshot build. The launcher and
template editor keep the saved recipe name visible while loading and explain a failed read. Only a successful list that
omits the recipe marks it unavailable. You can then choose another or recreate it in Settings → Recipes.

### Open questions and possible follow-ups

All six findings fit the information Farhelm already had. I recommend one next step for the user experience effort.
Decide whether to let launcher messages that say to refresh a container host open Settings → Containers. That would take
users straight to the buttons, but extends the approved set of shortcuts. This plan left that choice open. Keep
Tensorlake CLI setup guidance separate until the external links and documentation scope are settled.

The launcher already looks up the cached time zone for each offered build, although the rule calls for one lookup per
draw (R-Y3VKS). The failure timestamp uses the zone it receives. I left the lookup frequency alone because changing how
the launcher gathers all builds is separate from showing the time of a failure.

### PRs

- [#7458](https://github.com/scode/farhelm/pull/7458/changes) identifies hosts and containers blocking recipe deletion.
- [#7459](https://github.com/scode/farhelm/pull/7459/changes) shows cleanup progress, refresh status and failure times.
- [#7461](https://github.com/scode/farhelm/pull/7461/changes) keeps missing recipe names visible.

### Checks run, reused and skipped

All 63 selected helm tests and 165 Settings and launcher tests passed. I reused these for unchanged behavior and reran
the strengthened refresh test. It passed across a simulated minute boundary and a later redraw.

Of 154 picker, launcher and editor tests, 152 passed. Two new tests sent changes before the client had a recipe list, so
the test store ignored them. I retained the 152 unaffected results and split the two fixtures into four independent
cases for loading and failed reads. All four passed. Some local wrappers exited early. I checked the worker's own
records for each result.

I inspected ten changed screenshots in light and dark themes. All 892 matched after the picker change. After the wording
review, a combined build stopped during compilation. Separate builds passed all 13 selected helm tests and 321 GUI
tests. I inspected the four updated screenshots of the launcher and Recipes in both themes. Only the reference hashes
changed after this run. Formatting, instruction links, spec, TODO, changelog and test-delay checks passed with warnings.
I skipped the full platform matrix and live deletion because the tests simulate provider replies and exercise the
affected screens.

#### Linux worker evidence

Ran `python3 scripts/record-test-run.py` around `cargo nextest run --locked -p PACKAGE --lib -E FILTER` for the groups
below and `python3 scripts/check-gui-goldens.py --jobs 16 --update` for screenshots. Revisions identify the tested
trees.

- `707dc501` helm recipe deletion and image retirement · `440ffc7d-e275-48b9-8a0d-f02ef1eab217`
- `9db947d5` GUI Settings and launcher builds · `2a2752e2-7a8d-4234-b7fe-f5c62b5999f3`
- `f0479f85` GUI refresh time · `d060d82d-6067-44f4-a483-fce0ebe91fec`
- `f0479f85` Settings screenshots · `12766112-a8b1-4a4b-bb75-23a80121d13e`
- `8628dbbb` GUI picker, launcher and editor, two fixture failures · `1b75c7da-1369-4da9-8feb-c3eac535f9e2`
- `8ab989f1` GUI corrected fixtures · `8fd621ed-8a91-4ba6-874e-0af46d54e850`
- `8ab989f1` picker screenshots · `efa0dcd8-01a2-4326-bf26-c8707077b747`
- `15cfc71a` combined build interrupted · `df2c54ce-b6d3-4d22-8a7a-3e94d7cc3170`
- `15cfc71a` helm deletion messages, 13 passed · `14a87666-7c6f-4051-aff1-85c5e8ca20c9`
- `15cfc71a` GUI final wording · `016beed6-fe56-4c38-9a3a-312c07ccb02d`
- `15cfc71a` final screenshots · `2d6b4e5c-2ae8-4745-80d4-324dafcd9cfa`

### Review gate

Astra reviewed each draft at medium effort. I strengthened the refresh time test after that review. The combined spec
review led to three corrections. I documented the host and container name fallbacks in the summary, declared the time
helper dependency and clarified the test setup. The independent follow-up review passed.

Gemini 4 Neon reviewed the stack at high effort. I applied all six wording improvements and checked them locally. They
clarify which containers to delete, describe ongoing deletions in both tooltips, introduce absolute times with “at” and
avoid assuming a missing recipe ever existed on this machine.

### Landing

I fixed the time zone lookup the report left open. Two failed builds in New sandbox now use the same local time zone
even if a refresh comes due between rows. Pressing a build button in Settings or the launcher and receiving a build
update no longer refresh the zone. The next draw can pick up a change. I also clarified that Farhelm looks up the host
name only after cleanup fails and keeps the original error if the lookup fails.

This was the only plan in the round. Since it started, main changed session lists, prompts, approvals and environment
labels. A late Delete failure can still reach Notifications after Settings stops showing progress. The notification gets
the host name independently. Neither the new labels nor session sorting changes which container you delete. I kept the
adjacent TODO removals from both sides.

The independent interaction review and full three-part spec review covered the rebased stack. Two independent follow-up
reviews checked the corrections. The first caught the refresh outside a draw. The last passed at `2f118125`. Only the
queue index changed on the final rebase. The existing wording review still applies because the fixes changed no
displayed text.

The SSH worker was unreachable. On an x86-64 Linux worker, `python3 scripts/record-test-run.py` ran these checks.

- `python3 scripts/check-gui-goldens.py --jobs 16` matched 892 pictures before the time zone fixes at `5428054f` (run
  `8d223f2d-94b3-402e-8a1d-a5e0c476a5bf`).
- `cargo nextest run --locked -p farhelm-gui --lib -E FILTER` passed 313 tests at `2f118125` covering recipe builds,
  Settings, the launcher, template editor and picker (run `c5486a5e-253b-4072-bee8-cd652c2d301d`).
- After the fixes,
  `python3 scripts/check-gui-goldens.py --jobs 16 --scene launcher-new-sandbox-builds --scene 'settings-recipes*'`
  matched all ten affected pictures (run `0571624e-47a1-4596-86f1-4677c1127fdb`).

I reused the 13 helm deletion tests from `15cfc71a` above because the rebase preserved cleanup and host display names. I
checked the timing of zone reads by tracing the callers. The GUI tests check the displayed time and button behavior. I
skipped live deletion, unrelated suites and manual CI because the changes at landing affect only display timing and the
written cleanup rule.

`git diff --check`, `cargo fmt --all -- --check`, `dprint check` on changed Markdown, the test delay check, instruction
links, spec structure, TODO and changelog checks passed. Two unrelated queued plans cite an old heading.
