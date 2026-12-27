### What this was about

When a directly integrated agent exited while you were typing, the editor disappeared. Restart could bring your draft
back, but you couldn't copy it if Restart was unavailable. Replace opened a fresh session without the draft.

### Things you should know

You chose to keep drafts in memory and warn about losing them even with Skip session confirmations on. Copy draft now
works on the ended conversation and the recovery card. It copies the original text, including characters spelled out on
screen. Restart restores the draft without sending it. Quitting the app still clears it.

Replace warns about unsent drafts even if the agent is still running. One question covers all marked replacements and
identifies which sessions have drafts. Replace with shows the warning on its form. An attachment alone counts. A draft
can appear while a replacement waits, for example when an upload finishes. If the user hasn't seen the warning, Farhelm
holds that replacement for a fresh decision.

### Open questions and possible follow-ups

None for this plan. Warnings on quit and recovery of messages already submitted are separate plans.

### PRs

- [#6955](https://github.com/scode/farhelm/pull/6955/changes) Keep unsent drafts available after an agent exits.

### Checks run, reused and skipped

The first GUI run passed 3,539 of 3,540 selected tests. A new test focused the notices panel instead of Replace. After
switching to the existing keyboard navigation helper, the focused rerun passed. All 3,543 tests in the session list,
pane, launcher, drafts, direct agent and Settings transfer selection then passed at `9754e743`
(`7910c654-f7e0-49d1-8074-a4408048e8a6`). The full screenshot update (`48263dc9-813b-4e34-8f18-00f7c44dd580`) changed
only four Settings pictures. Inspected both themes and updated the references. Rust and Markdown formatting, GUI lints,
test delays, instruction and changelog checks passed. Reused those results at `161a7ed3` because only the four reference
IDs changed afterward. The final spec check reported 382 warnings and no errors. Skipped the wider workspace suite
because the change is local to the desktop and leaves the supervisor and wire protocol untouched.

The initial failure was `d12eeb05-e5d2-40fd-8d62-0616d65b2291`, followed by the focused pass
`a4785e44-c6c3-4ffd-b2bf-2af5312faf84`. Before the final wording edits the broader rerun
`69ded0e7-6adb-42da-a646-553871b8c0a3` and screenshot update `9fce88d7-b8c6-4650-accb-fc0966dc6b76` also passed. The
recorded commands below omit worker and output locations.

```sh
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'ended drafts' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^(session_list|session_pane|launcher|drafts|direct_agent|settings::transfer_tests)::/)'
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'draft warning focus' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^launcher::replace_with_tests::replace_with_waits_for_the_draft_warning$/)'
scripts/boat/boat-tests.ts goldens --scratch <scratch> --lease <lease> --budget 1 --type large --out <output> --update
```

### Review gate

Opus High found that an invalid launch could show a draft warning instead of explaining why Replace was unavailable.
Fixed that and tested it. Also clarified the exception for live agents, identified attachments on recovery cards and
kept each card's draft scroll position separate. Applied Gemini 4 Neon High's suggestions to shorten warnings, count
attachments and explain hidden characters only where present. Spec review deferred to landing (#6855).
