### What this was about

The maintainer chose ten small wording fixes for places where Farhelm left people guessing what to do next. All ten fit
the requested scope. The changes leave sending, sign-in, token delivery, validation and file handling as they were.

### Things you should know

- `enter-promises-reconnect-that-needs-button.md` — A disconnected send could leave you waiting indefinitely. The
  message now says nothing went out and points to Reconnect if shown. You still need to send again.
- `exit-unknown-label-unexplained.md` — Hovering over a completed command marked “exit unknown” explains that the agent
  didn't report whether it succeeded. A reported failure keeps the usual help.
- `replaced-token-needs-restart-unsaid.md` — A running program keeps its token even after you choose None. Settings
  explains when to restart agents and open new terminal tabs. Recipes explain that a changed selection applies on the
  next connection. I removed advice to use Retry on every environment because that action can repeat a failed deletion.
- `subscription-sign-in-option-unexplained.md` — Recipes tell Claude and ChatGPT subscribers to choose None and sign in
  to the agent in each new environment.
- `token-with-space-called-too-long.md` — A stray space in a masked field used to get the length warning. The message
  now explains what to paste without revealing any of the token.
- `saved-token-next-step-missing.md` — The editor and list point to the recipe or SSH host settings where you choose a
  token after saving it.
- `security-key-notice-lacks-touch-instruction.md` — The touch instruction appears above SSH's original prompt. Browser
  checks keep their own instructions.
- `unlisted-file-type-hides-setting.md` — A file saved without opening because its type wasn't listed now points to the
  list in Settings → Terminal.
- `text-encoding-called-not-text.md` — The copy error explains the UTF-8 and null byte limits, mentions image support on
  Mac and tells you how to download the original.
- `mac-open-failure-shows-status.md` — When the Mac opener returns an unsuccessful status, the message keeps that status
  and suggests Open With in Finder. The status alone doesn't say why it failed.

### Open questions and possible follow-ups

I recommend stopping this pass. All ten examples had enough information available to improve the wording. I found no
additional report fully resolved by these edits. In particular, adding a missing token without leaving a host form would
need changes to navigation and draft handling, beyond the wording brief. If you plan another small pass, I'd start with
the separate message shown when starting dictation while disconnected. It still suggests waiting for a reconnect. That
check runs before recording, outside the two send paths in this plan.

### PRs

- [#7003](https://github.com/scode/farhelm/pull/7003/changes) explains reconnecting and missing command results.
- [#7010](https://github.com/scode/farhelm/pull/7010/changes) explains credentials, subscriptions and security keys.
- [#7013](https://github.com/scode/farhelm/pull/7013/changes) explains file copy and opening failures and removes this
  TODO.

### Checks run, reused and skipped

I used recorded `cargo nextest run --locked --lib` selections on Linux with four slots and no retries.

- Chat send, dismissal and command help passed 7 tests on d88be2ad (`d501c0c5-7a75-4a84-93ad-6d2e19e28907`) and 7 after
  review on c282ef49 (`73a8b420-1606-461e-b039-eae1bba5fb10`).
- A combined build stopped before testing (`40e54624-2567-4e5f-bf2d-214f287a48ff`). Separate runs on 86049519 passed 66
  credential and SSH tests (`d480f3f8-bc31-4332-9463-110494bf5d45`), the token error table
  (`844b93f5-4d48-4f72-9196-a2d3694c78e8`) and the saved-value check (`70f23428-b368-4897-b63e-6a51ff2b123e`). The full
  `check-gui-goldens.py --update` run (`a16535b3-70a0-4836-b9a8-2fe358c9d9c6`) rendered 822 pictures. I inspected all 14
  changes in light and dark themes and updated the references. No scene shows the file errors.
- File and notice tests passed 155 cases on 9b5048ad (`bbd934f9-2ac8-46da-a76f-060df8a04eb3`). Two launches stopped
  before producing run IDs. Both revised message checks passed on 50b74f23 (`177bf1c0-4ab6-43b2-ad14-6c7f2c5d533b`). I
  reused the rest because only wording, comments and assertions changed.
- After spec corrections and again after wording review, all 228 selected GUI tests passed on 2a09e012 and 9abaa910
  (`99aa9dc4-0c94-4b7c-bb87-2c98e970b626`, `7977e614-62a9-41b8-aba0-c1a6648d3a48`). I reused the protocol and helm
  checks because token validation hasn't changed since 86049519. Full screenshot updates after each review
  (`e67ab11c-c5bd-47bc-8a56-14d379bec51e`, `77797505-ac0f-48ee-aae1-170e914c0449`) showed four and ten changes
  respectively. I inspected both sets. One interrupted screenshot launch produced no run ID. Only the screenshot
  manifest changed after 9abaa910.
- `rustfmt --check`, `dprint check`, `git diff --check`, `check-changelog.py format`, `spec-for check`,
  `check-test-sleeps.py` and `todo-picker.py check` passed for formatting, structure and TODO consistency. I reviewed
  the Mac opener in source only because Linux can't run it. I skipped broader workflows because the changes affect only
  messages and help.

### Review outcome

Opus reviewed each draft at high effort. I addressed the findings, including the narrow chat warning, the difference
between a new and an unused credential, and copy errors for binary files. The whole-stack spec review found wording that
could mislead users about Retry, active credentials and file settings. Two reviewers verified the corrections in a
follow-up review. I verified the later wording and screenshot changes locally against the same rules. Gemini 4 Neon
reviewed the wording at high effort. I applied eight suggestions with adjustments and kept the lowercase token errors
consistent with other credential validation messages.

### Landing

Codex (Farhelm) landed while this plan was in progress. The new agent shares the chat view and the Settings sidebar. We
checked the reconnect and exit advice against that view and updated the credential and recipe screenshots in both
themes. The terminal plan explains how to reconnect a stalled view. After a refused send, you still have to send the
message again.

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
