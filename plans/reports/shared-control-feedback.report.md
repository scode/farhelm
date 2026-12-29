### What this was about

A confirmation could look frozen for up to 20 seconds. Clicking a greyed-out button hid the explanation of why it was
unavailable. Several Copy buttons gave no sign that the click registered. On Linux, changing text size or copying the
folder or command could take the keyboard away from the terminal.

### Things you should know

- A question that waits for a reply now shows a spinner and “Working…”. Screen readers get one polite announcement per
  attempt. The question still waits for the reply so it can show a refusal or offer to forget a host. The wait and
  cancellation rules are unchanged.
- Pressing an unavailable control shows its help immediately, even after Tab with the mouse still. A surrounding menu
  takes precedence. Controls that answer a click themselves, such as Launch on an incomplete form, keep doing so.
- Shared Copy buttons show “✓ Copied” for 1.5 seconds. That confirms the click. Farhelm cannot verify that the system
  clipboard accepted the text. Short buttons reserve a little more room at rest so clicking leaves nearby controls in
  place. The confirmation disappears if the text to copy changes.
- On Linux, clicking the text size controls or copying the folder or command keeps typing in the terminal. Tab still
  reaches those controls.

### Open questions and possible follow-ups

No decision needed for this stack. The four reports are resolved in shared controls and removed from the effort index. I
recommend one separate follow-up. Copy table in agent replies still has its own handler that looks up the table when
clicked. It can find that the table has gone away. Check that the confirmation appears only when Farhelm actually writes
the table and that the button keeps its size. Other reports about which parts of a reply to copy need separate decisions
about content, so I would leave them for later.

### PRs

- [#7296](https://github.com/scode/farhelm/pull/7296/changes) Show progress while a confirmation waits.
- [#7301](https://github.com/scode/farhelm/pull/7301/changes) Show the reason when an unavailable control is pressed.
- [#7310](https://github.com/scode/farhelm/pull/7310/changes) Confirm copies in place and preserve keyboard focus.

### Checks run, reused and skipped

- Linux GUI tests ran with `cargo nextest run --locked -p farhelm-gui --lib`. All 175 prompt, Tensorlake and Replace
  tests passed at `e113a75f` (`a19ac2de-c17a-4af5-a7f2-63b21f58ea7b`). All 367 component, layer, focus and hover tests
  passed at `47c262c7` (`3c2f50fa-3525-4f29-81d8-cfcf52082dc1`). The combined selection added session pane, copy button,
  copy field and text size tests. All 1,034 passed on the revised stack at `ebd15d79`
  (`39635a53-e82f-42b0-a326-68070ef94234`). One earlier check ended with exit 143 before testing began. I reran the full
  selection.
- The first screenshot comparison showed 18 expected changes in nine light and dark scenes. I inspected them, including
  the narrow approval dialog. A full refresh reproduced them exactly. All 892 screenshots matched at `9eb59f76`
  (`bb03fc41-07c9-476a-9330-2bbfdfc43363`). I reused that comparison because subsequent changes affect screen reader
  announcements, their tests and the spec. The visible layout and text are unchanged.
- Rust and Markdown formatting, whitespace, spec, instruction, changelog and TODO checks passed. The test delay checker
  timed out once under load and passed on retry. Strict Clippy stopped on an existing large enum in the protocol crate.
  Ordinary all-target GUI Clippy completed with warnings only in unchanged code.
- Tests exercised both platform click policies on Linux. No native Mac run or full workspace suite. The changes concern
  shared GUI behavior and leave platform integration and host operations alone.

### Review gate

Opus reviewed each draft at high effort. I stopped hidden questions from animating and spinner ticks from refreshing the
chat, tested the surrounding menu and every affected control, and clarified who handles a copy click.

The whole stack was reviewed against the spec, then verified via delta review. A question that leaves the sidebar and
returns could repeat its announcement. It now announces progress only on the first accessible frame of each attempt. The
final user-facing text review found no wording issues.

### Landing

All three PRs merged. The round also landed chat-backend-diagnostics and chat-transcript-ergonomics.

Since the work began, main had gained session-list-nav-switcher, which changed the session list and quick switcher, and
mac-second-display-restore, which decides where a Mac window reopens. The merge conflicts were only in the to-do list
and in the index of the user experience effort. I kept every removal and corrected the index's counts.

**What I changed.** Nothing in this plan. I did correct the other two, as their own reports say.

**Reviews.** I read the whole change and found no bugs. A fresh reviewer checked it against the specification, and
another compared it with the round's other two plans and with what main had gained. Neither found anything that had to
be fixed here. The first reviewer took the half of the specification that covers shared controls and questions, plus
every rule the plan names. For the other half I relied on the executor's full review.

**Leftovers.** Reviewers found the first two by reading the code. Nobody has seen either happen, and neither is on the
to-do list.

- **Replacing a YOLO session.** If a host asks before YOLO launches, Replace shows a second question under the session
  in the list. "Start, and don't ask again on this host" keeps it open while Farhelm saves that setting. The new
  "Working…" line makes it about 26 pixels taller and the list doesn't scroll to make room, so at the bottom edge part
  of its buttons can be cut off. If the save works, the question closes. If it's refused, the question stays open with
  the reason, which could already push the buttons out of view before this plan, and you scroll the list to answer
  again. I left it because it takes a rare combination and scrolling helps, and I don't recommend a follow-up.
- **A narrow approval request.** The Copy ID button now keeps room for "✓ Copied". In a narrow window it could move to a
  line of its own when a request's ID contains many escaped characters. It still works, so I left it and recommend
  waiting to see whether it ever happens.
- **The Copy table button.** The executor left this one, and I agree with its suggestion of a small separate follow-up.
  Clicking Copy table in an agent's reply still gives no sign that anything was copied. The button has its own code
  instead of the shared Copy button this plan changed, so it was outside the plan. It's in the effort's list of findings
  but not on the to-do list.
- **Other findings about copying replies.** The report leaves these for later. One of them landed in this round with
  chat-transcript-ergonomics: a copied reply no longer includes its age. The others are still open.

**Run at landing.** The slow checks ran on Linux cloud machines, because the test worker couldn't be reached. They
covered all three plans together, on the finished version unless I say otherwise.

- All 7,831 of the desktop app's unit tests passed (`6a1e4f5a-6945-45c0-a5f9-887f715e7dab`). Another 28 tests run only
  on request. Most are speed measurements, and a few are parts of the screenshot comparison.
- The screenshot comparison passed (`8a495644-cf4c-45dc-9383-7498bb3250a2`). No executor had compared the three plans
  together.
- All 3,225 of the supervisor's tests and the end-to-end tests for chat, checkouts and launches passed
  (`8ca25aea-b732-4d24-9f5c-c7048fcb8f9f`). One of them skipped itself because the machine had no zsh. It passed in a
  second run with zsh (`2047c98c-87a0-460d-bce3-3ee7ff35a239`). The first run was before my corrections, but in the code
  these tests cover the corrections only added two blank lines.
- I also ran the two tests of the scrolling fix in chat-transcript-ergonomics with one part of the fix taken out at a
  time. Both failed without the main part. Without the part for output that has nothing after it, the test that covers
  that case failed (`9ee9a0c7-681b-47c3-909b-d12d5b9f98a8`, `e2fc2404-fbe2-4e06-a1fe-bf6038739721`).
- The lint passed for the desktop app, the supervisor and the `farhelm` command. I allowed three kinds of warning that
  main already had, because fixing them means changing code these plans don't touch.
- The tests of the script that agents use to drive the desktop app passed, all 98 of them. They also ran before my
  corrections, which don't touch what the script uses. These tests don't keep a run id.
- The specification, changelog, instruction, to-do list, test delay, formatting and whitespace checks passed.

```sh
cargo nextest run --locked -p farhelm-gui --lib
cargo nextest run --locked -p farhelm-supervisor -p farhelm --lib \
  --test spare_builder --test agent_host_entry --test e2e -E '<selection>'
cargo nextest run --locked -p farhelm-gui --lib \
  -E 'test(correcting_an_expanded_command_to_failed) | test(a_command_finishing_keeps_the_body)'
scripts/boat/boat-tests.ts goldens --lease <lease> --out <directory>
cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings <3 older lints off>
cargo clippy --locked -p farhelm-supervisor -p farhelm --all-targets -- \
  -D warnings <3 older lints off>
python3 -B scripts/test-gui-agent.py
python3 -B scripts/spec-for check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python3 -B scripts/todo-picker.py check
python -B scripts/check-test-sleeps.py
rustfmt --edition 2024 --check <changed Rust files>
dprint check <changed Markdown files>
git diff --check
```

**Reused.** Nothing. The executor's tests ran again as part of the desktop app's unit tests.

**Skipped.** I ran nothing on a Mac. The unit tests cover both platforms' click behavior, and the change has no other
Mac-specific code. I didn't run the desktop app's end-to-end tests because the unit tests press the same buttons.
