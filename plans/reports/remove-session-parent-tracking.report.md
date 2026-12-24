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
