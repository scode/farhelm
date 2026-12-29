## What this was about

Choosing a recent setup could hide the alternatives. An empty Recipe menu gave no way forward, and New could look broken
while a launch was already underway. Farhelm now keeps the other recent choices visible, explains missing prerequisites
and shows what it's waiting for.

## Things you should know

- Clicking through recent setups keeps the original list until you change a launch choice such as the agent or folder.
  Editing the name or prompt keeps the list. Applying a template resets it. Usable choices come first in the three-row
  list. Search keeps its existing order, but a setup missing a recipe or container host cannot take the default
  selection. When all matching setups are unavailable, Enter explains the first refusal and keeps the draft.
- With the search box empty, Enter in Replace starts a new session and deletes the old one. The box offers agent, model,
  effort, permission and session name. In Restart, Enter restarts the same session, stopping it first if it’s working.
  For an agent, the box offers model, effort and permission. For a command, edit the command below the box. Both modes
  keep the host and folder fixed.
- The Recipe menu distinguishes loading, a failed read and an empty list. If no recipe fits a new sandbox or container,
  open Recipes in Settings without losing the draft. After creating a recipe and returning, focus falls on Cancel for a
  container or the Settings button for a sandbox. Neither starts a session by accident.
- New and Start a session explain why they can't start another launch. Cmd+N on Mac gives the same reason without hiding
  progress. A quick launch that takes about two seconds shows preparation and then launch time, including checkout
  preparation. Waking a host keeps its own message. The timer starts over when Farhelm sends the launch after wake.

## Open questions and possible follow-ups

I recommend keeping the remaining search work separate. The six issues here concerned choosing between visible setups,
understanding the form and seeing progress. The list still shows at most three setups and doesn't advertise `recent:`.
Searching for words like the permission printed on a row can still miss it. Those findings remain in the user experience
effort because they need decisions about discoverability and matching. Neither requires changing which setup Enter
chooses here.

## PRs

- [#7314 Keep recent setups visible and clarify the command box](https://github.com/scode/farhelm/pull/7314/changes)
- [#7317 Explain an empty Recipe menu](https://github.com/scode/farhelm/pull/7317/changes)
- [#7324 Explain launch waits and show quick launch progress](https://github.com/scode/farhelm/pull/7324/changes)

## Checks

- On the Linux worker, `python3 scripts/record-test-run.py` wrapped
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/launcher::|templates::|session_list::order::tests::|session_pane::tests::|help_menu::tests::|welcome::|actions_tests::cmd_n/)'`.
  All 1,966 selected tests passed at `ba93273f` in `a2aa869d-a34a-4673-bb52-8e994399e8d9`.
- Earlier launcher run `85514922-8deb-4ca8-9134-479ead7d44fc` caught fixtures missing a host and stale row positions.
  All 183 affected tests passed in `8adf1b11-72d1-4349-819b-acafc2f6274e`. Recipe and template runs passed 204 and then
  206 tests in `242622c1-5d42-4843-9034-e1e2b473aa37` and `a5c420df-51e8-4ac7-9dc3-2a462e54a20c`. Run
  `b66b7c4d-f229-4036-8743-473db02b8341` caught a stale tooltip and a test that pressed a key while expecting
  uninterrupted focus. The three focused checks passed in `15590a13-296e-41fb-ab34-5a3f578fd9aa`.
- At `ba93273f`,
  `scripts/boat/boat-tests.ts goldens --scratch <scratch> --budget 1 --type large --lease <lease> --out <output> --update`
  completed the full screenshot update. Run `b21dd91f-6d8a-4204-82ef-9b7116eab660` passed. I inspected all 12 changed
  pictures of Restart and Replace in light and dark themes. The later changes to search selection, hover help and
  applying an empty template do not affect these scenes, which show the command fields without a search or a command
  tooltip. The extended `restart_setup_save_holds_open_settings` passed with empty and populated catalogs in
  `2f64a20b-85e1-4de1-915a-553daae86797`. I skipped the full product suite because these changes are confined to the
  GUI.
- Three targeted search checks passed in `c4dbe892-907f-4d34-96bd-4c3b8bf1e694`. The broader run
  `373731d4-86ed-46e2-9211-274393b5f8b2` passed 1,965 of 1,967 tests. Two still expected a retired first result to be
  preselected. I kept the ordering checks and updated the expected selection. Both passed in
  `c684ef52-1d9e-4325-87b7-5ef67fd07e37` and all 147 search tests passed in `7e98c448-b8ff-4093-9fcd-ee59112cef33`. The
  empty template check passed in `071f55ab-f61f-4882-8287-06bf4b509fd9`. **All 1,968 tests in the broader rerun passed**
  in `682e9a82-e653-4498-8e1f-5a9dbd6a9665` at `dcda0dbe`.
- After the wording review, all 498 tests covering Restart, environment and recipe views, search, the session pane, Help
  and Welcome passed at `2d847322` in `587168bd-cf16-4ea5-bc55-1752b6a24e0e`. I ran the same recorded command with those
  module filters and rechecked Rust formatting, whitespace and specs. I reused the other checks from `dcda0dbe` because
  only two tooltips and the command restart placeholder changed. None appears in the reference pictures.
- `cargo clippy --locked -p farhelm-gui --all-targets` passed with warnings in unchanged files. Rust formatting, dprint
  on changed Markdown, diff whitespace, TODO picker, changelog format, instruction links, test sleep and spec checks
  passed. The last complete static run replaced two interrupted attempts. Existing warnings include two unrelated
  heading references and 364 spec warnings.

## Review gate

Opus high reviewed each draft. I addressed the silent refusal when Enter has no usable default, repeated explanations,
focus and keyboard coverage, timing boundaries and outdated comments. The three-part spec review found that a retired
setup could still take Enter ahead of a usable setup in a `recent:` search and that Restart help incorrectly said the
command was fixed. I corrected both and aligned the specs. Follow-up review found that applying a template with no
fields left the old list active. I fixed that case. Independent review of the final changes passed. Gemini 4 Neon
reviewed the wording. I applied three fixes to the Recipes and Start tooltips and the Restart placeholder. I kept the
shared recipe description the plan calls for and the live Enter hint so it stays in sync with the action.

### Landing

All three PRs merged. The round also landed host-ssh-error-clarity, container-recipe-diagnostics and
agent-cli-ergonomics, which don't affect how this plan's changes behave.

**One conflict merged by hand.** Since the work began, main had gained session-list-nav-switcher, which changed what
happens when you open a session that has just started. Both plans had edited that code. The merged version does both
things. Opening the session still scrolls the list to it and still says when a filter hides it, and the message now uses
this plan's wording for how long the launch took. The other conflicts were only in the index of the user experience
effort, where I kept every removal and corrected the counts.

**What I changed.** Nothing in how the app behaves. I wrapped a few long comment lines, used the same apostrophe as the
surrounding text in one search message, and added missing tests to the specification's lists of what enforces two of its
rules. I checked these myself without a new review.

**Reviews.** I read the whole change. Three fresh reviewers checked it against the specification, and another compared
all four plans with each other and with what main had gained. None found a problem in this plan.

**Leftovers.** None beyond the report's.

**Run at landing.** Everything ran on one Linux machine, because the test worker couldn't be reached. The machine
restarted once during the round, and I ran everything it interrupted again from the start. The checks covered all four
plans together, on the finished version unless I say otherwise.

- All 7,860 of the desktop app's unit tests passed (`9b2b5613-897b-4317-b18e-b8d76f33dd75`). Another 28 tests run only
  on request. Most are speed measurements, and a few are parts of the screenshot comparison.
- Of 6,925 tests of the protocol, helm, supervisor and `farhelm` command, 6,924 passed
  (`f5dd68a9-5141-4826-81e2-c83317d0328c`). These included the end-to-end tests for host connections, restarts and
  restored backups. The one failure was a test that still expected host-ssh-error-clarity's old wording. After I
  corrected it, all 30 sign-in, grouped Stop and error text tests passed (`eac2352d-dc6b-467f-aa7b-560580e7350e`).
- These two runs were just before my last corrections. Those changed only that test, a type's name, two reference
  pictures and some notes.
- The first screenshot comparison found one picture out of date (`86717a75-a123-42ba-b5f6-d58f267b1bd9`). It showed the
  Hosts page with an unreachable host. Host-ssh-error-clarity had drawn it before main made copy buttons a little wider
  to fit "Copied". I refreshed it in both themes, and the full comparison then passed
  (`c30cea82-ce15-4b6d-b6e5-d8ebd0b6207d`).
- The lint passed for the desktop app, protocol, helm, supervisor and `farhelm` command after I gave one long type a
  name. I allowed three kinds of warning that main already had (`large_enum_variant`, `err_expect` and
  `cloned_ref_to_slice_refs`), because fixing them means changing code these plans don't touch.
- The changelog, instruction, test delay, formatting and whitespace checks passed. The specification check reports one
  error that isn't from this round. The queued plan terminal-input-and-scroll cites a rule that it will add itself. The
  error goes away when that plan lands.

```sh
cargo nextest run --locked -p farhelm-gui --lib
cargo nextest run --locked -p farhelm-proto -p farhelm-helm -p farhelm-supervisor -p farhelm \
  --lib --bins --test e2e --test agent_cli --test spawn_cli \
  -E 'not binary(e2e) | test(host_connection::) | test(restart) | test(restored_backup)'
cargo nextest run --locked -p farhelm-helm --lib \
  -E 'test(grouped::) | test(ssh_sign_in::) | test(/^diagnostic::/)'
python3 scripts/check-gui-goldens.py
cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings <3 older lints off>
cargo clippy --locked -p farhelm-proto -p farhelm-helm -p farhelm-supervisor -p farhelm \
  --all-targets -- -D warnings <3 older lints off>
python3 -B scripts/spec-for check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python -B scripts/check-test-sleeps.py
rustfmt --edition 2024 --check <changed Rust files>
dprint check <changed Markdown files>
git diff --check
```

**Reused.** Nothing from the executor. Its test selections ran again as part of the desktop app's full unit tests.

**Skipped.** None of the end-to-end tests above cover this plan, because it only changes the desktop app's launcher and
session list.
