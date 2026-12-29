### What this was about

Saving a template could appear to do nothing because the reason it failed was below the visible part of the window.
Adding a field left the keyboard on the menu. A list of similarly named templates could hide which machine and folder
each would use. After a quick launch, the naming dialog left it unclear whether the session had started.

### Things you should know

Save progress and refusals now stay in view. Templates puts the latest message first. Adding a field takes you to its
control. The lists show the host and folder or repository before the prompt. The naming dialog explains that the session
is already running and you can close the dialog without naming or stopping it.

When a template cannot apply, Farhelm names the template and setting and explains what you can change. The app uses the
form's labels. The command line uses the options and values it accepts. The earlier block ended when the command-line
advice landed, and these changes preserve that advice.

### Open questions and possible follow-ups

No decision needed. All six findings and their TODO are gone. The two save surfaces had the same visibility problem, but
one already had a place for launcher messages and the other needed the newest message first. Both now use the existing
dialog controls. I see no reason to replace the shared controls. Stop here and reassess after the queued template editor
and shortcuts work. A later click on empty space can still take the caret away, so the next keystrokes go nowhere. In
short windows the last shortcut numbers can be out of reach. Those need separate changes to click handling and menu
scrolling, both already assigned to that next plan.

### PRs

- [#7364](https://github.com/scode/farhelm/pull/7364/changes) keeps save messages visible and focuses added fields.
- [#7371](https://github.com/scode/farhelm/pull/7371/changes) shows destinations and explains optional naming.
- [#7388](https://github.com/scode/farhelm/pull/7388/changes) explains which template setting prevented launch.

### Checks run, reused and skipped

Recorded Linux nextest runs on the final tree passed all 337 selected protocol and helm tests
(`a057980c-f42a-4b76-81ed-e12737213962`) and all 1,153 selected GUI tests (`1f2f3c51-70e4-4353-8b1b-b3af58f51f40`).
These covered template application, CLI requests, launcher controls, template editing, Rename and the quick switcher. No
runtime skips. Earlier runs caught clipped controls, stale expectations and test launches interrupted by a concurrent
rebuild. We corrected the layout and tests and ran builds one at a time. We skipped unrelated suites because the changes
are confined to these flows.

The recorder ran these commands, in the same order as the results above.

```sh
cargo nextest run --locked -p farhelm-proto -p farhelm-helm --lib -E 'test(/^launcher::/) | test(/^agent_(launch|requests)::/) | test(/^launches::/)'
cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^launcher::(search_view_tests|view_tests)::/) | test(/^templates::/) | test(/^components::/) | test(/^session_list::(rename|quick_switcher)::/)'
```

The earlier failures were the layout and click run (`c3d76cb2-b3e0-4eb8-9cb1-5061b4b24ec5`), summary expectations and
interrupted launches (`4f0f077b-3199-4ef1-9858-af31ad5d95a3`), a screenshot filter with no matching scene
(`fae1d158-f201-4220-8afb-90ec9203362a`) and a stale expectation for the visible spelling of a hidden character after
Redo (`7313c46b-8000-40de-93a3-bc0dc734b5fc`).

Reviewed and published 16 changed screenshots. Reused the full 892-picture comparison
(`42361d91-1b16-426a-ad35-dcdb31427dd5`) and 120 GUI lint demonstrations from `e586d717`. Later edits changed only
refusal wording outside those scenes and matching assertions. Formatting, test-delay, TODO and changelog checks passed.
The agent instructions check passed with two unrelated heading warnings.

Strict Clippy stopped on an existing enum size warning. A run on the same tree as `e586d717` treating three lints as
warnings found only unchanged files affected by enum sizes, error extraction and redundant clones. The spec checker also
reports two references to a missing rule in the separate terminal input and scroll plan, identical to the base. Those
issues are outside the template changes.

### Review gate

Opus reviewed each draft at high effort. Findings were addressed. The three-part review of the combined stack found two
wording issues, corrected and verified locally. Shells are no longer called agents in these refusals, and the CLI gives
the accepted spelling for an incompatible session type. The Gemini Neon High review led to six wording fixes, including
pointing to an existing host without naming an editor-only control and avoiding a claim that loading failed while the
recipe list might still be loading.

### Landing

Since this work started, main gained the command-line guidance the plan was waiting for. I checked that applying a
template still uses the same validation for the app and command line. Settings can change whether quick launches ask for
a name. The dialog reads the saved preference, so a refused change doesn't switch the behavior. Dictation uses separate
focus and message handling.

The three-part independent review found that the shared text field rules left out a case. Pressing Enter to save a
template can leave less room for the name when the progress line appears. I documented the existing one-time scroll to
show the name. Clicking Save or receiving the reply doesn't do that. Independent review of the change confirmed the
correction.

I reused the 337 protocol and helm tests in the report from the delivered stack at `3e230f7b`
(a057980c-f42a-4b76-81ed-e12737213962). The intervening changes and landing repairs leave template application and CLI
remedies intact. The missing rule references reported at delivery are resolved on main.

I checked templates, Settings and dictation against one another and intervening changes on main. A separate review
reached the same conclusions. All three stacks had full independent spec reviews followed by reviews of the landing
fixes. I kept the other plans' changes in the task list, effort index and spec history.

The SSH worker was unreachable. The recorder ran these checks on x86-64 Ubuntu boats with no runtime skips.

- `cargo nextest run --locked -p farhelm-gui --lib` passed 8,022 tests on 4ad530ed
  (2645a623-9754-46eb-84de-fc97d0da1b72). Nextest skipped 28. I reused that run outside the Settings and voice changes.
  Adding `-E 'test(settings::) | test(voice::) | test(voice_final_minute_fits_above_the_draft)'` passed 878 tests twice
  (974688bb-5c79-4308-a485-685b526b653d and 351f430d-4ff8-42b2-a5bd-1c44177aa634) and 879 with the extra Delete case on
  ececf3c4 (53727183-24d3-44c3-bba0-314bd02b9317).
- `python3 scripts/check-gui-goldens.py --update` produced the same four altered approval scenes on both runs
  (4dadbe2e-fa36-4f03-9e18-db5ce046eed7 and 3fb7bb16-287d-4d8f-b84a-8d0930c327f2). I inspected them, published the
  second set and ran the full comparison without `--update`. All 892 matched on ececf3c4
  (bab78dc4-137e-4090-a752-a9190d33fb72).

Rust and Markdown formatting, test delay rationales, changelog, task assignments and instruction links passed with two
unrelated missing heading warnings in earlier plans. `python3 -B scripts/spec-for check` passed on the rebased stack. I
skipped workspace-wide tests and manual CI because the selected checks cover the interactions and fixes. The earlier
strict Clippy failures were in unchanged code.
