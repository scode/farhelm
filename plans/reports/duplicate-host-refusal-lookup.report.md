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

### Landing

This was the only plan in the round. While it was being built, main gained three small changes. One disables
Restart/Replace for a group of marked sessions once every one that can start is already starting (#7529). One makes the
launcher ask you to press again when its YOLO answer would wake a host that fell asleep after the question was drawn
(#7531). The third lets only one save run at a time in Settings (#7530, #7535). I read all of them against this plan,
and so did an independent reader. None of them affects it. During the landing main also got the faster way of landing a
plan’s PRs (#7510), which this landing used. It changes no product code.

The rebase conflicted only in `TODO.md`, where this plan and main removed neighboring finished entries. I removed both.
Everything else in the plan came through the rebase unchanged.

Because of those changes on main, and because this plan touches the rule about showing IDs that come from hosts, I had
the whole rebased change reviewed again for spec compliance by five independent readers. They found no functional bugs.
The rule still protects what it did before. The landing fixed these things.

- The rule says these refusals show the conflicting Farhelm ID, with a short list of messages that may leave it out and
  just send you to Hosts. The list was incomplete, so I added four (#7536). Three are a refused terminal or chat
  connection, a notice about a session action that failed after Farhelm stopped waiting for it, and a failed launch into
  a new Tensorlake sandbox. They leave the ID out on purpose, since they carry only plain text and the app would garble
  a space in the ID there. The fourth is Checkout Trash (below). The code is unchanged. In these cases you have to look
  up the conflicting ID in Hosts. The plan didn’t name these exceptions, so tell me if you want the ID in any of them.
- When an agent asks for a container and is refused, the message no longer reads “window.; nothing was started”. That
  slip was older than this plan (#7532).
- I removed a review queue item because this plan already fixes what it described, a message claiming that a removed
  entry still holds the ID (#7532).
- I filled in two missing links between the rules, the code that has to follow them and their tests (#7532, #7536).
- The plan had made one of the app’s internal error types large enough for Clippy to complain in four places. I fixed
  that with a small change that doesn’t affect behavior (#7536).

Two fresh readers checked the fixes to the rules, the agent message and the review queue, and agreed with them. Checkout
Trash was their one addition. The Clippy fix came later and I checked it with Clippy and the app’s tests.

One leftover. If a host turns out to share its Farhelm ID with another entry just as you list or delete its Checkout
Trash, Trash now says “Farhelm ID conflict. Check the Hosts panel in the main window.” It doesn’t show the ID or name
the other entry. Before this plan it did name an entry, though that could be the wrong one. The plan changed this
message only as a side effect of a shared change. The advice is right and the case is rare. Showing the ID there means
changing how Trash keeps its errors, so I left it out of the landing.

On Linux x86-64 I ran the libraries of every crate this plan changes on the rebased tree with the landing's fixes, plus
the agent command tests and the end-to-end tests for host connections and merged hosts. All 12,223 selected tests passed
with no runtime skips (run `7bebdd16-ef55-4132-9d56-297b3a2e5881`,
`cargo nextest run --locked --workspace --exclude farhelm-desktop -E …`). The desktop shell's 224 tests also passed (run
`6c5d917d-43eb-4acd-9fe6-2bde81958385`, `cargo nextest run --locked -p farhelm-desktop --lib`). An earlier attempt ran
out of memory while compiling, before any test started (run `d9357744-d704-47c6-b802-8cb306e1031c`).

The report lists no Clippy run, so I ran it on every crate this plan changes, with all targets. It found the four
warnings described above. After fixing them I ran Clippy again on the desktop app and shell, and the app’s whole library
suite. All 8,462 tests passed with no runtime skips (run `968de594-cfd6-48f9-bd36-2534161537b5`). The fix touched only
the app, so the other results above still hold.

Nine other Clippy warnings are in code this plan didn’t write. They are already on main, where
`cargo clippy … -- -D warnings` fails because of them. I left them alone.

`cargo fmt --check`, the test delay check, the changelog format check, `python3 -B scripts/spec-for check`,
`python3 -B scripts/todo-picker.py check`, `python3 scripts/check-agents-md.py` and `dprint check` on the Markdown the
landing changed all passed.

I skipped the screenshot comparison, since no screenshot scene shows these refusals.
