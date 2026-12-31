### What this was about

After a host reported a Farhelm ID that another entry held, a failed operation could still name that entry long after
the ID changed hands. Some messages showed an internal number or said both entries were the same machine. The requested
follow-up was to check the current holder and send users to Hosts to sort out the conflict.

### Things you should know

Uninstall, session operations, checkout cache cleanup and container checks now name an entry only when Farhelm can
confirm it still holds the ID. Otherwise they explain the conflict without guessing. Spaces and control characters in
the ID appear the same way as in Hosts. Uninstall still offers to remove the selected entry from Hosts.

Review caught two ways a conflict could appear after an operation started. If it appears during SSH sign-in, Uninstall
stops before removal and keeps the explanation. If it appears partway through stopping a group, the affected session
gets the explanation and other sessions keep their own results.

### Open questions and possible follow-ups

The completed TODO is gone. I recommend stopping here for duplicate IDs. The same lookup works across these operations
without changing how Farhelm connects or retries.

One separate follow-up is worth considering. When a host reports a different ID from the one saved for it during
Uninstall sign-in, removal still stops, but Farhelm can give generic reconnect advice. That pre-existing case needs
guidance about checking the address or adopting the new identity. I left it separate because it involves a changed ID
rather than a duplicate.

### PRs

- [#7532](https://github.com/scode/farhelm/pull/7532/changes) checks the current holder and carries the ID with the
  refusal.
- [#7536](https://github.com/scode/farhelm/pull/7536/changes) shows the ID consistently and preserves it through late
  failures.

### Checks run, reused and skipped

- The first draft passed 36 focused tests at 135a8886 after the wording changes. At 12168f8c (the same tree as d3209373)
  the combined stack passed 181 selected tests, including conflicts that appear while connected and disconnected hosts
  wait for sign-in, grouped Stop replies and container guidance. Formatting, test delay checks, TODO and changelog
  checks, instruction checks and spec validation passed. Spec validation reported 373 warnings.
- I reused the 203 selected tests at 931d4e34 for the unchanged holder lookup and desktop behavior and the 555 at
  fd632811 for unchanged GUI and helm paths. The later runs covered the amended paths. Earlier builds failed on missing
  test fields and a stale tuple index. I fixed those before rerunning.
- I skipped the unrelated workspace suite. No screenshot scene shows these refusals, so I checked the displayed text in
  focused tests and left the screenshots alone.

On Linux I ran `python3 scripts/record-test-run.py … -- cargo nextest run --locked … --lib -E …` with focused
selections. Recorder IDs by selection follow.

- Helm wording and combined stack, respectively — `6aa9151c-a3d5-484a-a00d-3f1c3fbe0261` and
  `189577d2-3434-401a-add5-407b9daed105`.
- Reused holder and GUI checks, respectively — `2c37245a-da77-4910-9548-80316559e26b` and
  `c6178640-d6a2-43cf-843b-8099e625b012`.
- Failed builds before tests ran — `3096879a-2aec-48e1-b83d-beb8e0aaa99c`, `5d8f2236-1620-4ff2-968d-c9db1eaa7ce1` and
  `42faf75f-010a-4066-9f15-241a4f610a2f`.

Static checks included `cargo fmt --all -- --check`, `dprint check …`, `python -B scripts/check-test-sleeps.py`,
`python3 -B scripts/spec-for check`, `python3 -B scripts/todo-picker.py check`, `python3 scripts/check-agents-md.py` and
`python3 releasing/check-changelog.py format`.

### Review

Each PR had an Opus High review. The reviewers covered the changes but read only part of the spec material. The separate
whole-stack spec review covered all five groups of rules. I fixed the late failures and clipped recipe help, then
verified the changes through two rounds of focused spec review. I corrected one stale test comment locally.

The whole-stack wording review led to three changes. The messages now say which IDs matched and identify the session’s
host in file transfer and terminal errors. I kept the full direction to the Hosts panel in the main window for Uninstall
as requested.
