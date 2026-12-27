### What this was about

Several session controls left out what would happen or gave advice that was hard to follow. The maintainer asked for
small wording fixes only. All nine examples still applied. The actions, permissions and limits stay the same.

### Things you should know

- `mute-does-not-mention-waiting-alerts.md` — Mute explains that waiting alerts and approval sounds still get through.
  The full help also covers unread status and ordering. Putting everything on the row made Replace unreachable in the
  smallest window, so the row gives the short version.
- `feedback-length-limit-hides-count.md` — Overlong messages and contact details show their character count and limit.
- `effort-refusal-blames-agent-not-model.md` — When effort is unavailable, the message explains that some models don't
  offer it. Farhelm doesn't know why a particular agent omitted it.
- `take-over-advice-names-open-dialog.md` — If an agent asked to add a host that another Farhelm manages, the refusal
  tells you to close the dialog and choose Add host from Hosts yourself.
- `unavailable-card-lowercases-farhelm.md` — The unavailable session heading keeps the capital F in Farhelm.
- `cmd-w-listed-twice-unexplained.md` — On Mac, Cmd+W closes a visible extra terminal tab. Otherwise it invokes Delete
  for the session. Both shortcut rows now explain the distinction.
- `replace-question-omits-folder-stays.md` — Replace says the new session keeps the folder and settings.
- `marked-menu-mixes-marked-and-selected.md` — Session actions now refers to marked sessions consistently. The open
  session can be outside that set.
- `replace-refusal-uses-unexplained-terms.md` — When Farhelm can't check whether a conversation can resume, check the
  list for a replacement before retrying. The new session may already exist. The message explains that Restart keeps the
  conversation and Replace discards it.

### Open questions and possible follow-ups

I recommend stopping here for this group. The fixes use existing controls and don't resolve other reports in full. Quiet
hours can silence phone alerts while the computer still chimes. That separate Settings report remains queued because
this plan covers only the session menu. When you add a host yourself and switch away during the check, the advice to
press Add again was already fixed separately.

Replace still removes temporary prompt attachments. The folder wording avoids promising that every file survives. A
warning about attachments was outside the nine selected changes.

### PRs

- [#7011](https://github.com/scode/farhelm/pull/7011/changes) Clarify session actions and alerts.

### Checks run, reused and skipped

I reused the Linux results from 0dbf8a0f. All 462 selected tests ran and passed
(`c99994af-8fc6-4d8e-a13e-02c4f3d5c65e`). The screenshot run (`246d9a81-6e85-4d9a-98ea-b226b5ed94eb`) changed only the
Mute row in four light and dark menus. I checked those images and published the references. The rebase and comment
corrections left those results intact. The rebase picked up three plan reports and a records fetch fix. I compared the
patches byte for byte. Main changed no application or test code in the meantime. After wording review I reran and passed
the two tests that exercise the revised notices at 81455d85 (`6b569a1e-fef5-497a-b5ca-0096c220b161`). Neither notice
appears in the four menu images.

The first build stopped before tests ran. With one build job, two small-window tests exposed the Mute row height problem
and one test still expected the old heading. I shortened the row and corrected that expectation before the successful
run. The interrupted build was `a79c5cd4-7ac8-428e-bd95-9aa70df362ec`. The failures were in
`62f2c316-af75-4789-a141-d6f2494bb304` and the narrow repeat `609011fe-09d0-4c31-a82c-0153ef1b5239`.

```sh
env CARGO_BUILD_JOBS=1 python3 scripts/record-test-run.py --kind development --runner nextest --selection 'Session wording' --concurrency 'one build job, nextest default' -- cargo nextest run --locked -p farhelm-helm -p farhelm-supervisor --lib -E 'test(/bulk_replace_keeps_the_source|takeover_discovery/)'
env CARGO_BUILD_JOBS=1 python3 scripts/record-test-run.py --kind development --runner nextest --selection 'Session wording' --concurrency 'one build job, nextest default' -- cargo nextest run --locked -p farhelm-gui -p farhelm-proto -p farhelm-helm -p farhelm-supervisor --lib -E 'test(/feedback::|shortcuts::|bulk_replace_keeps_the_source|takeover_discovery|the_card_words_the_remaining_host_states|session_list::(replace|delete|lifecycle_tests|bulk_start_tests|menu_tests|marking)|session_pane::(header_tests|card_tests)|direct_agent::.*(effort|slash|a_setting_the_agent|a_value_command)/)'
python3 scripts/record-test-run.py --kind development --selection 'GPUI app goldens' --concurrency 'one renderer process per CPU' --keep-farhelm-env FARHELM_GOLDENS_DIR -- python3 scripts/check-gui-goldens.py --jobs 16 --update
```

Formatting, TODO, changelog, test delay and spec checks passed. The repository-wide spec check reported 376 warnings and
no errors. The two citation warnings in scope concern unrelated text in TODO and provisioning. The Linux tests exercise
both shortcut lists. I skipped a native Mac run and the full workspace suite because the change leaves key handling and
session behavior alone.

### Review gate

Opus high caught the risk of advising a second replacement, a two-sentence feedback error shared by two callers,
unreachable code, two outdated comments and two omissions in shorter wording. I addressed all seven.

Three readers reviewed the full change against the spec. I corrected one outdated comment about Cmd+W when the session
recovery screen is open and verified it locally against the shortcut handler and test. The final wording review
suggested seven changes. I used the name Hosts from the screen and made the Replace warning explicit about losing the
conversation. I kept the short Mute and Replace wording for small windows, the conditional wording about sounds, and
“visible” for Cmd+W because a recovery screen can hide the current tab.

### Landing

We checked the updated menu and shortcuts alongside the new Codex conversation view on main. The recovery screen can
hide a tab, so “visible” still matters in the shortcut description. Ordinary Restart leaves the agent running during the
one-minute retry after a failed conversation report read. Other pending reports do not trigger that refusal. Replace can
have created a new session before it reports a problem, so the advice to check the list still applies. The host plan
changes separate update and uninstall messages. No landing edit was needed here.

We reviewed all six plans together against main. Independent readers checked every rebased plan in full. Three more
readers checked the corrections to the probe, Restart, command guidance and Trash. We verified the two relay comments
against the call path and checked the screenshot references locally.

We ran the Linux tests through `python3 scripts/record-test-run.py`. The first arm64 SSH worker build stopped before
tests because the Grok change removed a type the Codex probe needs and a new test still used the previous Restart
signature (`288ec250-72e9-40bb-95e4-ea5bc31e5b6b`). Review also caught a caller missing the new advice argument. After
those fixes, `cargo nextest run --locked --lib` passed all 7,947 selected CLI, protocol, supervisor, helm and GUI cases
with four slots and no retries (`97ed0a0a-1077-4e94-8f70-96ce890a5548`, `ab497acc`). Later changes outside Trash were
comments and reference images. All 88 Trash tests passed with the label fix on x86-64
(`cargo nextest run --locked -p farhelm-gui --lib -E 'test(/trash::/)'`, `f0004900-9472-4929-84ec-e01bcc945d10`).

On x86-64, `python3 scripts/check-gui-goldens.py --update` captured 822 scenes (`cd320afb-239d-4978-b91a-9b20dd0800a6`,
`b457b398`). We reviewed and published 32 changed Settings pictures. The later alias correction only affects Trash when
an alias is present or two names would coincide. The captured fixtures don't have that collision.

`python3 -B scripts/spec-for check` passed each plan with 370 to 379 warnings. Rust formatting, shell syntax,
ShellCheck, instruction links, changelog format, TODOs and the test delay check passed. Repository-wide dprint flagged
six unchanged files. The changed Markdown passed separately. We skipped unrelated suites and hosted Mac reruns because
these landing edits didn't change the Mac process checks or installer. CI runs only on demand.

The additional x86-64 run passed all 252 selected process, report, probe and cleanup tests
(`cargo nextest run --locked -p farhelm-supervisor --lib`, `d699a2b3-28bd-4f92-99c8-6a79b84526b7`). Gemini 4 Neon High
found no wording issues in the landing corrections.
