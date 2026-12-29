## What this was about

In a built-in chat, Farhelm holds prompts you send during `/clear` until the new conversation opens. Another Farhelm
installation could take over the host, abandon that clear and start its own. Both clears would open a conversation with
the same number. When you took the host back, Farhelm could send your waiting prompts to the other conversation.

## Things you should know

The maintainer wanted a small desktop fix and asked to stop if it took more than that. The fix fits. When the desktop
learns that another installation owns the host, it marks the waiting prompts unsent in every chat on that host, even
those hidden by a filter. This includes prompts ready to send when the editor becomes active. Prompts already sent still
wait for their answers.

When the editor returns, the first prompt goes into an empty editor with its attachments. The rest go into Up history.
If you already have a draft, all returned prompts go into history and your draft stays put.

## Open questions and possible follow-ups

If another installation takes over, replaces the clear and gives back the host while your desktop is offline, the
desktop may see only an outage. It can still send your waiting prompts to the other installation’s conversation when you
reconnect. The maintainer wanted ordinary reconnects to keep sending waiting prompts automatically. Distinguishing two
clears across an unseen takeover would require a way to identify the clear across installations, outside the agreed
desktop fix.

## PRs

- Return waiting prompts after host takeover [#7283](https://github.com/scode/farhelm/pull/7283/changes)

## Checks

- On a Linux worker, `python3 scripts/record-test-run.py` wrapped
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/direct_agent::outbox::|direct_agent::tests::clear_hold::|drafts::tests::/)'`.
  Run `73567267-3465-4fc9-9d51-503c361d7aa1` exposed a test that missed the separate draft on the unavailable card. The
  corrected test passed alone with `-E 'test(/takeover_returns_even_ready_prompts_before_the_veil_lifts/)'` in
  `e0f84053-7786-4099-928f-a2cf4780efaf`. All 31 selected tests passed in `15fb2489-aeb1-41f3-ad2d-cabff03511e3`. Tests
  pushed host changes through the simulated connection. They exercised inactive editors and outboxes without views,
  without driving a real host transfer or parking a tab through the sidebar.
- `cargo clippy -p farhelm-gui --all-targets -- -D warnings` stopped at the existing warning about the size of
  `DirectAgentOutput` variants in the unchanged protocol crate. Normal Clippy passed all GUI targets with warnings only
  in unchanged files.
- `cargo fmt --check`, `python -B scripts/check-test-sleeps.py`, `python3 scripts/todo-picker.py check`,
  `python3 releasing/check-changelog.py format` and `git diff --check` against the plan base passed. `dprint check`
  passed on changed Markdown, checking just the new archive entry because older entries have formatting differences.
- `python3 -B scripts/spec-for check` and `python3 scripts/check-agents-md.py` found no errors. Existing warnings
  include history wording and unrelated references.

I reused the worker checks and local Rust, test, TODO and changelog checks from `b1317f82` because only the archive link
changed. I skipped the full suite because the change is confined to desktop chat.

## Review gate

Opus high found an ambiguous comment and two gaps in the tests. I clarified why the conversation number is insufficient,
checked that the filtered rows really disappeared and tested the connecting state during a retry. No in-app wording
changed, so I skipped the wording review. Both parts of the spec review were clean at `0e21575f`.

### Landing

If another Farhelm takes over a host while a `/clear` is still running, prompts you had waiting for the new conversation
now come back as drafts. Before, they could be sent to the wrong conversation once you took the host back.

This was the only plan in the round. Since the work began, main had gained twelve other fixes from nine plans. One of
those plans, replace-readonly-prompt-box, changed the same rule and the same draft code. I combined them by hand and
adjusted three checks it had added, because this plan changes how waiting prompts are stored. While Replace makes the
prompt box read-only, prompts returned by a takeover go into the history you reach with Up, and your draft stays as it
is.

Two independent reviewers checked the whole change again because of that repair. Another reviewer compared it with
everything main had gained. None of them found a bug. One suggested a small cleanup, which I left alone and describe
below.

**A correction to the report.** The executor left one risk open: another installation could take the host and give it
back while your desktop is offline, and your waiting prompts could still go to the wrong conversation. A reviewer looked
for a way this could happen and found none in the code. Another installation can't hand a host back by itself. You have
to take it back, and Farhelm only offers that after it has seen the other owner. By then your prompts are already
drafts. I don't think this needs a follow-up. Nobody has tried it with two real installations.

One small leftover is mine. Farhelm notes each chat's host in two places, and the reviewer pointed out that one of them
is nearly redundant. The plan asked for both and the behavior is correct, so I left it. I don't recommend a follow-up
for it either.

**Run at landing.** The tests and the lint ran on the final version, on Linux cloud machines because the test worker
couldn't be reached.

- All 7,778 of the desktop app's unit tests passed (`61ccfa4a-1a4f-4298-af53-45e1ce4d2742`). That includes the plan's
  three new tests: prompts come back after a takeover, chats hidden by a filter are found, and an ordinary network
  outage still keeps prompts waiting. Another 28 tests aren't part of a normal run and were left out. The tests simulate
  the takeover rather than using two real installations.
- The lint passed for the desktop app. I allowed three kinds of warning that main already had, because fixing them means
  changing code this plan doesn't touch.
- The specification, changelog, instruction, test delay, formatting and whitespace checks passed. I left the archive of
  triage outcomes out of the Markdown formatting check, because its older entries don't match the formatter and must
  stay as they are.

```sh
cargo nextest run --locked -p farhelm-gui --lib
cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings <3 older lints off>
python3 -B scripts/spec-for check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python -B scripts/check-test-sleeps.py
rustfmt --edition 2024 --check <changed Rust files>
dprint check <changed Markdown files>
git diff --check
```

**Reused.** Nothing. The executor's tests ran again as part of the desktop app's unit tests.

**Skipped.** I didn't run the screenshot comparison, because the change doesn't alter how anything is drawn. I skipped
the helm, supervisor and end-to-end tests because only the desktop app changed. No single test covers a takeover while
Replace makes the prompt box read-only. Each half has its own test and both use the same code to return prompts, so I
didn't add one. I ran nothing on a Mac because the change has no Mac-specific code.
