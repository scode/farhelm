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
