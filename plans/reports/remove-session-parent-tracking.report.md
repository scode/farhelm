## What this was about

When an agent starts another session with `farhelm spawn`, it could pass `--parent` to record which session started the
new one. Farhelm stored that with the session and sent it along in every session listing, but nothing showed it.
`farhelm agent create` and `farhelm agent clone` never recorded it. The only thing that read it was a filter on the
session list that no control offered.

You chose to remove the tracking everywhere rather than make it useful, and to keep `--parent` accepted as a flag that
does nothing, so that an agent that learned it doesn't break. That is done.

## Things you should know

- **`farhelm spawn --parent` still works and does nothing.** The command starts the same session, prints the same single
  ID and says nothing about the flag. `farhelm spawn --help` no longer shows it. `farhelm agent instructions` never did.
- **Any value is accepted now.** Before, Farhelm refused a spawn that named any session but the caller's own. A flag
  that does nothing has no wrong value, so an ID of a session that doesn't exist is fine too. The old check protected
  nothing else.
- **The recorded parents of your existing sessions are deleted when a host's Farhelm updates.** The planning page told
  you this. Everything else about those sessions stays. A test upgrades a database that has a session with a parent and
  one without, and compares both before and after.
- **One kind of retry is refused after the update.** An agent can give a spawn a retry key, so that repeating the
  command after a lost answer returns the same session. If a spawn used both `--parent` and a key before the update, and
  is retried after it, it is refused with an error saying that the key was already used for a different request. No
  second session is started. You were told this at planning too. Retries of spawns that had no `--parent` still return
  their session, because the stored form of those requests has not changed by a single byte. A test checks the stored
  form against a copy of the old one. An agent that hits the refusal can use a new key; if the first try did start a
  session, it is still in the session list.
- **The filter for a session's parent is gone from the helm's HTTP API**, along with the parent in its replies. A
  request that still sends the filter gets the unfiltered list, because the helm ignores parameters it doesn't know.
  Farhelm itself never sent it.
- **The version that the helm and hosts must share goes from 115 to 116**, because messages between them lost a field.
  As with every such change, a host that hasn't been updated yet shows that it needs an update. If another change takes
  116 first, this one lands with the next free number.

## Open questions and possible follow-ups

- **A finding in the review queue mentions a rule that this plan removed.** The finding is about Delete waiting while an
  agent's environment launch is still running (`delete-waits-for-agent-environment-launch.md`). It cites the removed
  rule about a spawn's parent (R-YMBBX) as background. Its argument still holds, because the wait itself comes from
  another rule that has not changed (R-MZC01). Left over because the queue's own rules let a change remove or narrow a
  finding only when it fixes it, and this change doesn't. I recommend nothing beyond knowing this when you triage it.

There are no open questions.

## PRs

- [#6086](https://github.com/scode/farhelm/pull/6086/changes): Farhelm stops recording which session started another,
  and `--parent` becomes a hidden flag that does nothing. It touches about 60 files, most of them only to delete one
  line from test data.
- [#6087](https://github.com/scode/farhelm/pull/6087/changes): the stored parents are dropped from each host's session
  database. The TODO entry is removed.

## Checks

Run on Linux and passed:

- For the first PR, all tests of the messages between the helm and a host, and the helm's tests of session creation, the
  session list and its filters, requests from agents, and stored session rows:
  `cargo nextest run -p farhelm-proto -p farhelm-helm --lib --locked`, limited to those, 1019 passed (run
  `dcfbee1f-fb24-40eb-b1aa-6b0ac9b43dfb`).
- For the first PR, the supervisor tests of its session database, creates, retries and requests; the unit tests of the
  `farhelm` command; its `spawn` and `agent` command tests; and the end-to-end tests that run the real commands through
  a real helm and supervisor, `farhelm spawn --parent` among them:
  `cargo nextest run -p farhelm-supervisor -p farhelm --lib --bins --test spawn_cli --test agent_cli --test e2e --locked`,
  limited to those, 824 passed (run `0ccdfa66-60f0-496f-ae40-083584a8fcdc`). None of them reported that it skipped
  itself.
- For the second PR, the supervisor's tests of its session database, upgrades, session creation and retries, and all
  tests of the messages: `cargo nextest run -p farhelm-proto -p farhelm-supervisor --lib --locked`, limited to those,
  876 passed (run `d2f55c13-a4d6-4291-bf79-44ec29b944df`).
- On the final version of both PRs together, the same `spawn` and `agent` command tests and end-to-end tests:
  `cargo nextest run -p farhelm --test spawn_cli --test agent_cli --test e2e --locked`, limited to those, 112 passed
  (run `0085fd1b-9231-43e1-918d-2d597dedc04a`). None of them reported that it skipped itself.
- After the error for a create whose text is too large was reworded in the first PR (see "Review gate"), on both PRs
  together, all tests of the messages and the supervisor tests of request handling:
  `cargo nextest run -p farhelm-proto -p farhelm-supervisor --lib --locked`, limited to those, 508 passed (run
  `68757d70-c97c-4221-871e-62d5b09838db`).
- `cargo clippy --workspace --all-targets --locked -- -D warnings` for the first PR, the desktop app and its tests
  included, and the same for the message and supervisor code (`-p farhelm-proto -p farhelm-supervisor`), the only code
  that the second PR changes.
- `cargo fmt --check`, the test-sleep check, `scripts/spec-for check`, `scripts/check-agents-md.py`, the changelog
  format check and `scripts/todo-picker.py check`, on both PRs together.

Edits made to the first PR after its runs started were to comments, to the written rules, and to that one error message,
which the 508-test run covers. In the second PR, only comments changed after its run.

Failed: one trial run of the second PR, before it was finished (run `428e7174-f01d-4d89-850c-f74cf0e78c59`, 1 of 159
failed). A test that upgrades a very old database compared the parent column, which no longer exists after the upgrade.
The plan had not listed that test. I left the column out of its comparison, and out of a similar test's, as both already
do for other columns that later versions dropped. A narrower rerun with the failed test in it passed (run
`e3b0e3da-f88a-423c-a9dc-2b052dcf3b0a`, 36 passed), and both tests passed in the second PR's run of 876 tests above.

One more run failed on purpose (run `883ecf13-9e61-42db-bed8-bed160c48e56`). It printed the old code's stored form of a
request, so that a new test could compare with it.

Reused: none.

Skipped:

- The helm's tests and the unit tests of the `farhelm` command on the second PR. They ran on the first only, because the
  second changes only how a host stores its sessions.
- On both PRs, the helm, supervisor, command and end-to-end tests outside the areas named above, because they don't
  exercise anything that changed.
- The desktop app's own tests and its screens. The app never showed a parent, so nothing it draws changed. Clippy checks
  that no use of the removed field is left.
- The installer's tests, because neither PR changes the installer.
- Anything on a Mac, as the plan said, because nothing in this change depends on the operating system.

## Review gate

- **Code review** (Opus, high effort, one per PR): no defects. It asked for four small comment changes, all made.
- **Review against the written rules**: reviewed, then corrected locally. The first PR and then both PRs together were
  reviewed, and neither contradicted a rule or needs a decision from you. One rule was already incomplete before this
  plan: Farhelm refuses a keyed `farhelm agent create` retry whose details differ from the first request, and the rule's
  list of those details left out `--conversation`, which the code already compared (R-SCFE9). I added it. I also
  corrected two comments and an outdated count of rules.
- **Review of the user-facing wording** (Gemini 4 Neon, high effort): one fix applied. The error for a create whose text
  is too large used to start "parent, cwd, launch, title". The plan asked only for the parent to be dropped from it; the
  review also replaced the internal names. It now reads "The folder, launch settings, title, initial prompt, and managed
  checkout fields together are … bytes, exceeding the …-byte limit".

### Landing

#### The shared version is now 117

The report says that the version the helm and hosts must share goes from 115 to 116, or to the next free number if
another change takes 116 first. That happened: the higher limit on tunnel connections (#6078) took 116, so #6086 now
raises the version from 116 to 117. For you nothing else changes. A host that hasn't been updated shows that it needs an
update, and it doesn't connect until then.

#### What else landed

This plan landed together with `sandbox-launcher-polish` (#6075, #6083), which changes the desktop app's launcher,
templates and keyboard focus. The two don't affect each other.

While this plan was being built and waiting to land, main gained eight other changes: the note about returned prompts
(#6074), the tunnel changes (#6076 to #6079), Git using a host's GitHub token (#6080, #6082) and a change to the release
tests on Macs (#6088). None of them uses the record of which session started another. Apart from the version number, the
conflicts were in the history of the written rules, where every entry is kept, and in bookkeeping.

#### What the landing fixed

- The version number, as above, in the code, its test and comments, and the history of the written rules.
- Farhelm stores each request to create a session, so that a retry finds the session it already started. If an update
  changed how a request is stored, the retry would be refused. An entry in the review feedback queue said that the tests
  guard against this for only one kind of request. This plan added the check for a second kind, opening a named
  conversation, so the entry now asks only for the kind that is left, a request with a first message.

Neither fix changes what the plan does.

#### The landing's review

Four reviewers shared the written rules between them, checked the rebased plan, version 117 included, and read its code
and tests for bugs. They found no bug, and only the queue entry above to fix. I corrected that entry myself afterwards.
They worked by reading and ran no tests.

One of them looked specifically at the step that deletes the stored parents and at retries. From reading the code, it
concluded that if a host's update is interrupted during that step, the database stays complete in its old form and the
step runs again. It also concluded that retries of requests made without `--parent` still find their session, which the
tests check too.

#### Leftovers

- Another finding in the review queue, about Delete waiting for an agent's environment launch
  (`delete-waits-for-agent-environment-launch.md`), still mentions, as background, the rule about a spawn's parent that
  this plan removed. The executor left it because this change doesn't fix that finding, and I left it for the same
  reason. The finding's argument holds without that sentence.

I left nothing else over.

#### Checks

Checks run now, on Linux, on both of this round's plans together, rebased. The tests and `cargo clippy` ran on the test
worker (Linux on arm64), on commit 240dedff, everything else on the development machine. After the worker's run started,
the two new reference pictures of the launcher and the entry in the review queue changed, and main gained #6088, which
only changes the release tests on Macs and their instructions. Farhelm's own code is the same as what the worker tested,
though its commits on main have other ids.

- All unit tests of the messages between the helm and a host, the helm, the supervisor, the `farhelm` command and the
  test stand-ins,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-helm -p farhelm-helm-client -p farhelm-supervisor -p farhelm-fixtures -p farhelm --lib --bins`;
  5329 passed, and the 15 others are ignored by design (run 833414e7-10aa-4428-9b4c-33a470bace39). They include the
  upgrade that deletes the stored parents and the checks of the stored retry forms. Three of the 5329 count as passed
  but checked nothing, because they didn't find a built `farhelm` program where they look for it: installing Farhelm on
  a host over SSH, installing it on the same machine, and uninstalling while a terminal is running. They did that before
  these plans too, and neither plan changes installing or uninstalling.
- The tests of the `farhelm spawn` and `farhelm agent` commands,
  `cargo nextest run --locked -p farhelm --test spawn_cli --test agent_cli`; 70 passed (run
  b83721b6-e1c4-48d9-82a9-14580bce3a8a).
- The end-to-end tests of session listings, requests from agents, new sessions, retries, stopping and restarting,
  checkouts and launch settings, `cargo nextest run --locked -p farhelm --test e2e` limited to those; 179 passed (run
  4d3a4862-1051-46a6-a7bc-4f44f66c0fd3).
- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 5182 passed, and the 4 others
  are ignored by design (run aa694fad-2087-48ad-a1cc-809fb49e2a0a).
- The tests of the desktop package, `cargo nextest run --locked -p farhelm-desktop`; 189 passed (run
  f89b8a52-93f0-4557-acd0-d99eaeb381a6).
- The app's reference pictures, `python3 scripts/check-gui-goldens.py`. A first run that renders every picture again
  (run 34bb74db-7f44-4deb-8278-2fef07592765) showed differences only in the launcher with New container chosen. After
  those two pictures were published, all matched (run 1c76c5b2-c802-49a9-a426-63c3fc97dd99).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- These passed too, those that main's last change could affect again after it: `cargo fmt --all --check`,
  `python3 -B scripts/spec-for check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/check-gui-lints.py`, `python3 scripts/check-agents-md.py`, `python3 -B scripts/test-gui-agent.py`
  and `dprint check` (Markdown formatting) on the documents that the plans change.

Reused: the executors' reviews of the on-screen and command-line wording. The rebase left the words of both plans
unchanged.

Skipped:

- A real Tensorlake account, as in the launcher plan's report. The tests use stand-in answers.
- The end-to-end tests of areas that neither plan changes, such as terminal tabs, tunnels and file transfers, and the
  desktop app's end-to-end smoke test. The app's unit tests and pictures cover what the launcher plan changes there.
- The installer's tests. Neither plan changes the installer.
- A Mac. Nothing in either plan depends on the operating system.
- On-demand CI. Landing does not require it.
