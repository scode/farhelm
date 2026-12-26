# Return to recent conversations without replay

## What this was about

Switching straight back to a Farhelm conversation could mean waiting for the transcript again. The desktop now keeps the
five most recently visited conversations attached, including the open one. Replies that arrive while you're away are
there when you switch back. A connected conversation skips replay.

## Things you should know

- Visiting a terminal leaves the five alone. Visiting a sixth conversation displaces the least recently visited one.
  Background replies don't change that order. Leaving the five never stops an agent. A real disconnect can still require
  catch-up, and the list starts fresh with each UI session.
- Five limits ordinary visits. A pending send, answer or recovery note can keep more conversations attached. Only that
  protection keeps the shell viewers too. Otherwise the shells keep running and the desktop restores the chosen tab when
  you return. Memory use varies with transcript size and outstanding work.
- Filtering a conversation out keeps it attached. If a host reconnects and a conversation reappears under the same ID, a
  previous absence no longer counts against the new visit.
- The separate file transfer PR #6803 adds a test outside this stack. When the changes meet, give five other
  conversations a visit before the send settles in its parked copy cancellation test. That forces release and cancels
  the copy. Without those visits the conversation stays attached and the copy can continue after the send.

## Open questions and possible follow-ups

A shell kept for pending work can still let the shortcut change shared text size on a recovery screen. This predates
ordinary conversation retention and changing protected shells was outside the requested scope. A hidden conversation
alone no longer enables it. The next docs refresh can also correct two older claims in Work in a session. Interrupted
audio is kept and clear refuses when prompts are waiting. This code plan leaves guide pages alone.

## PRs

- [#6818](https://github.com/scode/farhelm/pull/6818/changes) keeps five recent conversations attached.

## Checks run, reused and skipped

- On Linux, recorded
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^session_pane::|^terminal::set::|^direct_agent::|^session_list::|text_size/)'`
  for the affected modules passed all 2,520 selected tests at dec066de (e06cd76c-58dd-43ad-8e97-0c26e32d082b). Fake
  streams check opens, replies, protection, eviction, host identity and reconnects. An earlier run
  (5f1c1268-0ed0-4357-9587-988acf863043) caught a filtered query proving removal without releasing the view. The focused
  repeat with `-E 'test(/a_recent_agent_returns_before_its_filtered_row_and_goes_on_proven_removal/)'` passed after the
  fix (b5462be0-2790-4c89-b137-98342c001787).
- Reused the full GUI screenshot comparison (`python3 scripts/check-gui-goldens.py --jobs 16`) at d8aae0ba
  (0c74dab1-0978-4834-982e-77579bb57669). Later changes to removal evidence, shortcut eligibility, tests and spec
  routing left the rendered scenes unchanged.
- GUI library and test Clippy, cargo fmt, dprint, changelog format, agent instructions, test delays, spec structure and
  diff whitespace checks passed. These cover GUI lint rules, formatting and repository invariants.
- Skipped benchmarks by request. No live agent turns, installer or full workspace suite. The change is confined to
  desktop ownership and input handling and the fake streams exercise the relevant transitions.

## Review gate

Opus High caught a hidden conversation enabling a shared text size change on a recovery screen and an outdated comment.
Both were corrected, with a shortcut regression test. Both spec review shards completed. A fresh delta review verified
the fix for stale removal evidence and the session pane's text size rule references. Skipped the wording review because
no in-app text changed.

### Landing

#### What else landed

Four plans landed together in this round, this one third. The others are:

- `slash-menu-keeps-the-pick` (#6812 and #6821)
- `returned-prompt-missing-file-row` (#6823)
- `launcher-and-template-form-polish` (#6811, #6814, #6817 and #6826)

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `container-host-and-lifecycle-follow-ups` (#6788, #6795, #6798 and #6808), `config-transfer-follow-ups` (#6780, #6793
  and #6804), `file-transfer-errors-and-banners` (#6785, #6794, #6803 and #6806), `template-validation-and-stacking`
  (#6801, #6807 and #6810) and `atomic-template-rename` (#6805 and #6809).
- `ignore-remote-shell-startup-banners` (#6776, #6784, #6797 and #6800) and `tensorlake-snapshot-and-setup-follow-ups`
  (#6777, #6783 and #6802).

The plan on file transfers changed what happens to a file copy when you leave a session, and this plan changes when a
conversation is really left. The landing joined the two, as described below.

#### The landing's review

Two reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read the four plans against each other and against what main gained. They found no bug and nothing that
needs a decision from you. They read the joined version.

What the landing did, all in #6818:

- **Copying a file's contents.** On main, leaving a conversation cancelled such a copy, unless the conversation still
  had unfinished work, such as a message on its way, an answer being sent or a note about an unsent message. Now a copy
  started in the chat goes on while the conversation is one of the recent five. It can then replace your clipboard while
  you look at another session. It is cancelled, with a notice, when the conversation drops out of the five and has no
  unfinished work of its own. A copy started in one of its shell tabs is still cancelled when you leave, unless
  unfinished work keeps the tabs. This follows from the two plans together, and the rules now say it.
- The test the report asks about now visits five other conversations first. A new test checks that a copy survives a
  switch and is cancelled when the conversation drops out of the five.
- The rule on when a hidden conversation is let go now also names a Delete or Replace from the same window, which the
  plan's code already handles. Four comments no longer say that every switch closes the chat.
- A finding that waits for triage says that opening another session cancels an upload. It now says that this no longer
  happens in the recent conversations. In terminals it still does.
- The draft release note now also mentions the file copies.

The first two were part of what the reviewers read. The others came after it. These are changes to comments, rules,
release notes and records only. I checked them against the code myself, and nobody else reviewed them.

#### What changed in the report

- The report asks for a change to a test of #6803 when the two meet. That is done.
- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PRs are no longer drafts.
- The rest still holds.

#### Leftovers

From the report:

- While a session shows its recovery screen, the shortcut for the text size can still change the size, if another
  conversation keeps its shells for unfinished work. The executor left it because main already did this and it is
  outside the plan. Nothing tracks it.
- The page Work in a session has two older mistakes: it says that interrupted audio is lost, and that `/clear` drops
  waiting messages. Only a docs refresh may edit that page, so the plan and the landing left it. A note for the next
  docs refresh already covers the audio. Nothing tracks the mistake about `/clear`.

The landing leaves nothing else.

#### Checks

Checks run now, on the four plans of this round together. What lands is the content of commit c9127fb9. Merging gives
the commits new ids. Commit 348c726b is the version the reviewers read. After it, the landing changed only comments in
the code, rules, two draft release notes and four findings that wait for triage, so the runs on it still count.

On the test worker (Linux on arm64):

- On c9127fb9: all unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6538 passed, 19 are
  ignored by design (run c212ddd0-7033-4ed3-8c91-90d471f14749).
  `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings` passed. Both had also passed on
  348c726b, with 6538 tests (run 79570152-6ea2-4c8c-ba29-89754b32a3d8).
- On 348c726b: the two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49
  tests in the first, 48 passed, and the one that pastes is always skipped on Linux (run
  c15018fc-2fe2-456e-bd3e-8de53cfc2d5f). Every step of the second passed (run d2b84c06-57bf-4688-a68a-1a2c2488f158).

On two rented cloud machines (Linux on x86_64):

- On 348c726b: the app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  894fcd4f-7210-487f-b6ca-f9c36026ff6a).
- On 348c726b: the unit tests of the areas the plans touch, `cargo nextest run --locked -p farhelm-gui --lib` with a
  filter; 3992 passed (run d049cd36-dc37-4e25-a86d-f40da8da172e).
- On c9127fb9 with a temporary change to one test, which does not land: the trial behind a leftover of
  `returned-prompt-missing-file-row`, a form in a very small pane beside a failed upload. It failed on the button that
  is out of view (run bad3283a-ec5b-42f0-9ae7-c323d39130e4). Three earlier attempts never got that far, because the
  trial itself was wrong (runs 3fb06a04-8ea1-45aa-89f7-2d7ffb2c74da, 4367a583-1e4d-4d13-ab96-c89942e595cd and
  dc331fe6-8104-4c41-889e-51af86b23cd3).

On the development machine, on c9127fb9, these passed: `python3 -B scripts/spec-for check` (0 errors) at each of the
round's 8 commits, `python3 -B scripts/test-gui-agent.py` (98 tests of the tool with which agents drive the app, run
4aaceb34-e39d-4dd8-9da9-4e9d7e2ae3c7), `cargo fmt --all --check`, `python3 -B scripts/check-gui-lints.py`,
`python3 scripts/check-crate-layering.py`, `python3 scripts/check-agents-md.py`,
`python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`, `dprint check` (Markdown
formatting) on the changed files, and `python -B scripts/check-test-sleeps.py` with the isolated interpreter. The
archive of triage decisions is left out of the formatting check, because it already fails that check on main.

Reused:

- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`, from the last round, on
  commit 894dab9f (7928 passed, 180 are ignored by design, run 722e4c5f-7d41-4afa-a8fe-7f93f7578e60). One of those that
  passed checked nothing, because it needs zsh and the machine had none. The run still counts because main changed only
  plan files after that commit, and outside the app the four plans change only one comment in the code.

Skipped:

- A Mac, a real agent and a real screen reader. The tests use stand-ins.
- The project's own on-demand CI. Landing does not require it.
