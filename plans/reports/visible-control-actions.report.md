## What this was about

A key press can reach a control that Farhelm has drawn but that you haven't seen yet. In Settings that could turn on
workspace trust when you meant to turn it off. In the launcher, Enter meant for a template could stop a working agent.
In the template editor, pressing Enter as Save finished could delete the next template, even permanently. A click on an
unavailable Replace button could replace a session if a template finished loading at just the wrong time.

## Things you should know

- After a failed trust save, Farhelm ignores Space until the switch shows the restored value. Press again once you see
  it. Trust stays separate for each agent.
- Trying to dismiss a busy Delete sandbox, Delete container or Remove host question still counts as moving on. If the
  request fails and focus stayed on the answer, a fresh Enter retries it. If focus moved to Cancel, Enter dismisses it.
  This was a clarification of the existing behavior, as requested.
- In Restart with, when the window narrows and hides the selected template, Enter tells you the choice went away. Once
  you see the unhighlighted field, a fresh Enter can still stop and restart the agent with your edits. Pressing Down
  just before the resize and then Enter could also submit the draft in New, Clone or Replace with. All four modes now
  ignore that Enter when the selection disappears.
- Delete in the template editor waits for an enabled button that you saw for that editor, saved name and kind of
  deletion. The label you saw still determines whether you get Undo. Someone else can still edit the template under the
  same name and Delete will remove the current version.
- Replace with waits for you to see the applied template and the enabled Replace button before accepting a press there.
  I also reproduced an early replacement by clicking “Launch without” on the hook setup question. If a template changes
  the launch while that question is up, either answer now needs a fresh press after the new settings appear. Enter on a
  choice can still select it and launch immediately, including when that choice completes the draft.

## Open questions and possible follow-ups

- New, Clone and Replace with can still ignore Enter without explaining that the selected template disappeared. That
  message has a separate fix approved in triage. Once the narrow layout appears, another Enter can submit the draft
  without that template.
- The switch for spare checkouts may have the same failed-save timing issue as workspace trust. This came up in source
  review and wasn't reproduced.
- A delayed template might also enable Restart just as you click the inactive button, stopping a working agent with
  settings you haven't seen. Review identified this separate case in the code. I haven't reproduced it.
- The spec still gives conflicting accounts of what you see if the connection breaks during template deletion. Expect
  the generic connection notice. You may need to check the list to see whether the template was deleted. This and an
  outdated description of when the launcher refreshes templates are already tracked separately.
- Keyboard selection of an unavailable recent setup can leave the reason off the screen. The choice stays disabled.
  Replace with also keeps both the original host and destination, although one template rule mentions only the host.
- The rules disagree on whether dismissing a workspace trust hint queues behind other saves. The trust switch and the
  hint have separate saves. This change leaves hint dismissal alone.

## PRs

- [#5310](https://github.com/scode/farhelm/pull/5310/changes) covers workspace trust after a refused save.
- [#5311](https://github.com/scode/farhelm/pull/5311/changes) clarifies when Enter retries a refused deletion.
- [#5320](https://github.com/scode/farhelm/pull/5320/changes) prevents accidental restarts when a resize hides the
  selected template.
- [#5324](https://github.com/scode/farhelm/pull/5324/changes) protects template Delete as Save finishes.
- [#5328](https://github.com/scode/farhelm/pull/5328/changes) waits for the corrected Replace action to appear.

## Checks run, reused and skipped

Recorded Linux GUI tests used `cargo nextest run -p farhelm-gui --lib -E …` with four slots and no retries.

- Settings on `3f41fbc0` passed 281 tests in run `2ee8390e-226f-4e21-bc45-0964b485c07d`. Only comments, spec
  dependencies and review records changed afterwards in that PR.
- Launcher search and Restart with on `b6bbdf82` passed 101 tests in run `2f14d0c4-d15a-4169-ba15-bad0307a22fa`. Only
  comments, the changelog and the outcome record changed afterwards in that PR.
- Template editing and leaving an editor on `8c8b8a43` passed 80 tests in run `8ddad1dc-c098-4a02-9ca2-5dbb6524d9e8`.
  The remaining changes in that PR were documentation and bookkeeping.
- Launcher search, choices, launch, Restart with, Replace with, hook setup and template dispatch on `7e689a6d` passed
  218 tests in run `2e1930c4-8c81-4555-a757-2a70a4a09b73`. This covers the shared launcher changes together, including a
  press on a busy button and deliberate Enter on an already selected choice. No runtime skips in these four selections.
- The isolated Linux desktop smoke test (`python3 -B scripts/gui-e2e-smoke.py`) on `018dfefe` passed 48 steps in run
  `362ac1f5-640a-4f17-ba42-addef6d4e186`. Headless Mutter can't give the app clipboard ownership, so paste was skipped.
  I reused the ordinary Restart, Replace, launcher and Settings focus results. The later change to hook answers affects
  a path the smoke test doesn't drive. The 218-test run covers it.

`python3 scripts/summarize-test-runs.py` covered 19 runs. The five cited above supply the pass evidence. Ten development
commands passed, including the smoke run with the skip above. Eight focused runs reproduced problems before their fixes.
The first resize fixture lacked a required model choice and failed before the resize. I corrected that fixture and
reproduced the unintended restart. The nine failed runs remain separate from the pass evidence.

I reused `cargo fmt -p farhelm-gui -- --check`, `cargo clippy -p farhelm-gui --all-targets -- -D warnings` and
`python -B scripts/check-test-sleeps.py` from `7e689a6d`. Only comments, specs, changelog and bookkeeping changed after
that. The rebase onto `7756243c` brought in review decisions, queue updates and release commentary tooling. I kept the
13 new archive entries before these five and compared each PR with its earlier diff. No code changed.

On `fc8c0431`, `git diff --check`, `python3 releasing/check-changelog.py format`, `python3 -B scripts/spec-for check`
and `python3 scripts/check-agents-md.py` passed. The spec checker reported 301 warnings and the instruction checker one
old heading reference. `dprint check` passed for the changed contracts, active outcomes and feedback files. It failed on
the archive. I verified that formatting the archive on main and appending the five new entries unchanged gives exactly
the formatted result here. The older entries are append-only.

The retry clarification changes no code, so I checked it against the existing prompts and skipped runtime tests for that
PR. No drawing or platform-specific changes called for pixel comparisons or a Mac run. The focused checks cover the
changed controls, so I skipped the full workspace suite and on-demand hosted CI.

## Review outcome

Each PR passed independent review by Opus 5.5 at high effort. Review turned up the extra way to submit Replace through a
hook answer. I reproduced it before the fix and added coverage for that path.

The individual spec reviews and all three parts of the final stack review passed. A review of Settings alone used to
miss the rules for the very trust request it sends. I corrected the spec dependencies for Settings, the launcher and
Templates, and narrowed the separate dependency report where it overlapped. I also brought the existing rule about
deleting the current version of a named template into its summary. No product decision changed.

Reviewers also found older summaries that omit details about protected routes, legacy template editing, sandbox
warnings, failure messages and timeouts. Those behaviors are unchanged. The full findings are in
`plan/visible-control-actions`.
